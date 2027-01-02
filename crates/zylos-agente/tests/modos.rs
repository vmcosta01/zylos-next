//! Modos de permissão e modo plano no laço (37.4), com um cérebro de roteiro fixo.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::*;
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro, Saida};
use zylos_pensar::bots::SecaoAprovacao;
use zylos_pensar::conversa::{
    ChamadaFerramenta, DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa,
};
use zylos_pensar::linguas::ErroProvedor;
use zylos_pensar::supervisao::PassoGrave;

/// Cérebro de roteiro: devolve as respostas em ordem e guarda o sistema que recebeu.
#[derive(Default)]
struct Roteiro {
    respostas: Mutex<VecDeque<RespostaConversa>>,
    sistemas: Mutex<Vec<String>>,
}

#[async_trait]
impl Cerebro for Roteiro {
    fn provedor(&self) -> &str {
        "falso"
    }
    fn modelo(&self) -> &str {
        "modelo-falso"
    }
    async fn pensar(
        &self,
        sistema: &str,
        _: &[Mensagem],
        _: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        self.sistemas.lock().unwrap().push(sistema.to_string());
        Ok(self
            .respostas
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| texto("fim do roteiro")))
    }
}

fn roteiro(r: Vec<RespostaConversa>) -> Arc<Roteiro> {
    Arc::new(Roteiro {
        respostas: Mutex::new(r.into()),
        ..Default::default()
    })
}

fn texto(t: &str) -> RespostaConversa {
    RespostaConversa {
        partes: vec![Parte::texto(t)],
        chamadas: vec![],
        motivo_parada: MotivoParada::Fim,
        uso: None,
    }
}

fn chamadas(cs: &[(&str, &str, Value)]) -> RespostaConversa {
    RespostaConversa {
        partes: vec![],
        chamadas: cs
            .iter()
            .map(|(id, nome, a)| ChamadaFerramenta {
                id: id.to_string(),
                nome: nome.to_string(),
                argumentos: a.clone(),
            })
            .collect(),
        motivo_parada: MotivoParada::Ferramenta,
        uso: None,
    }
}

struct Anotar {
    perfil: Perfil,
    feitas: Arc<Mutex<Vec<String>>>,
}

#[async_trait]
impl Ferramenta for Anotar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        self.feitas
            .lock()
            .unwrap()
            .push(format!("{} {}", self.perfil.nome, a["caminho"]));
        Ok(Saida::texto("feito"))
    }
}

/// Embutidas + `arquivos.ler` (leitura), `arquivos.escrever` (escrita local) e
/// `email.enviar` (escrita externa). Tudo o que roda fica em `feitas`.
fn registro() -> (Registro, Arc<Mutex<Vec<String>>>) {
    let feitas = Arc::new(Mutex::new(Vec::new()));
    let mut r = Registro::com_embutidas();
    let esquema = json!({"type":"object","properties":{"caminho":{"type":"string"}}});
    for (nome, efeito) in [
        ("arquivos.ler", Efeito::Leitura),
        ("arquivos.escrever", Efeito::EscritaLocal),
        ("email.enviar", Efeito::EscritaExterna),
    ] {
        r.registrar(Anotar {
            perfil: Perfil::novo(nome, "teste", esquema.clone(), efeito),
            feitas: feitas.clone(),
        })
        .unwrap();
    }
    (r, feitas)
}

fn pedido(modo: ModoPermissao) -> PedidoExecucao {
    PedidoExecucao {
        bot: "teste".into(),
        sistema: "Você é um teste.".into(),
        tarefa: "arrume o README".into(),
        historico: vec![],
        limites: Limites::default(),
        aprovacao: SecaoAprovacao {
            modo,
            ..Default::default()
        },
        conversa_id: None,
        espaco_modo: Default::default(),
    }
}

fn decisao(aprovar: bool) -> Decisao {
    Decisao {
        valor_usd: None,
        pedido: None,
        aprovar,
        motivo: (!aprovar).then(|| "faltou o teste".into()),
        quem: Some("victor".into()),
        resposta: None,
        automatica: false,
    }
}

fn resultado(e: &Execucao, id: &str) -> (String, bool) {
    e.mensagens
        .iter()
        .find_map(|m| match m {
            Mensagem::ResultadoFerramenta {
                id_chamada,
                partes,
                erro,
            } if id_chamada == id => Some((
                partes
                    .iter()
                    .filter_map(|p| match p {
                        Parte::Texto { texto } => Some(texto.as_str()),
                        _ => None,
                    })
                    .collect::<String>(),
                *erro,
            )),
            _ => None,
        })
        .unwrap_or_else(|| panic!("sem resultado para {id}"))
}

#[tokio::test]
async fn modo_plano_le_mas_nao_escreve_ate_aprovar_o_plano() {
    let c = roteiro(vec![
        chamadas(&[
            ("l1", "arquivos.ler", json!({"caminho": "README.md"})),
            ("w1", "arquivos.escrever", json!({"caminho": "README.md"})),
        ]),
        chamadas(&[(
            "p1",
            "plano.escrever",
            json!({"itens": [{"descricao": "reescrever a introdução"}]}),
        )]),
        chamadas(&[(
            "a1",
            "plano.apresentar",
            json!({"resumo": "Vou reescrever a introdução do README."}),
        )]),
        chamadas(&[("w2", "arquivos.escrever", json!({"caminho": "README.md"}))]),
        texto("pronto"),
    ]);
    let (r, feitas) = registro();
    let a = Agente::novo(c.clone(), r);
    let mut e = a
        .executar(pedido(ModoPermissao::Plano), CancellationToken::new())
        .await;

    // Leu, não escreveu, e parou esperando a pessoa aprovar o plano.
    assert_eq!(e.estado, EstadoExecucao::AguardandoAprovacao);
    assert_eq!(e.pendentes[0].nome, "plano.apresentar");
    assert_eq!(*feitas.lock().unwrap(), vec!["arquivos.ler \"README.md\""]);
    let (msg, erro) = resultado(&e, "w1");
    assert!(erro && msg.contains("Modo plano"), "{msg}");
    assert!(
        c.sistemas.lock().unwrap()[0].contains("plano.apresentar"),
        "o modelo não foi avisado do modo plano"
    );

    a.retomar(&mut e, decisao(true), CancellationToken::new())
        .await
        .unwrap();
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    assert_eq!(e.aprovacao.modo, ModoPermissao::AceitarEdicoes);
    assert!(resultado(&e, "a1").0.contains("aceitar_edicoes"));
    assert_eq!(
        feitas.lock().unwrap().len(),
        2,
        "a escrita depois do plano não rodou"
    );
    let troca = e
        .passos
        .iter()
        .find(|p| p.tipo == TipoPasso::Modo)
        .expect("sem passo de troca de modo");
    assert_eq!(troca.detalhe["de"], "plano");
    assert_eq!(troca.detalhe["quem"], "victor");
}

#[tokio::test]
async fn plano_recusado_continua_no_modo_plano() {
    let c = roteiro(vec![
        chamadas(&[("a1", "plano.apresentar", json!({"resumo": "plano A"}))]),
        chamadas(&[("w1", "arquivos.escrever", json!({"caminho": "x"}))]),
        chamadas(&[("a2", "plano.apresentar", json!({"resumo": "plano A"}))]),
    ]);
    let (r, feitas) = registro();
    let a = Agente::novo(c, r);
    let mut e = a
        .executar(pedido(ModoPermissao::Plano), CancellationToken::new())
        .await;
    a.retomar(&mut e, decisao(false), CancellationToken::new())
        .await
        .unwrap();
    assert_eq!(e.aprovacao.modo, ModoPermissao::Plano);
    assert!(resultado(&e, "a1").0.contains("faltou o teste"));
    assert!(resultado(&e, "w1").1, "escreveu depois do plano recusado");
    // O mesmo resumo de novo volta para a pessoa (não vale a aprovação anterior).
    assert_eq!(e.estado, EstadoExecucao::AguardandoAprovacao);
    assert_eq!(e.pendentes[0].id, "a2");
    assert!(feitas.lock().unwrap().is_empty());
}

#[tokio::test]
async fn escrita_junto_do_plano_nao_roda_quando_o_plano_e_aprovado() {
    let c = roteiro(vec![
        chamadas(&[
            ("a1", "plano.apresentar", json!({"resumo": "plano"})),
            ("w1", "arquivos.escrever", json!({"caminho": "x"})),
        ]),
        texto("ok"),
    ]);
    let (r, feitas) = registro();
    let a = Agente::novo(c, r);
    let mut e = a
        .executar(pedido(ModoPermissao::Plano), CancellationToken::new())
        .await;
    a.retomar(&mut e, decisao(true), CancellationToken::new())
        .await
        .unwrap();
    let (msg, erro) = resultado(&e, "w1");
    assert!(
        erro && msg.contains("antes de o plano ser aprovado"),
        "{msg}"
    );
    assert!(feitas.lock().unwrap().is_empty());
}

#[tokio::test]
async fn modo_manual_pergunta_ate_escrita_local() {
    let c = roteiro(vec![
        chamadas(&[("w1", "arquivos.escrever", json!({"caminho": "x"}))]),
        texto("ok"),
    ]);
    let (r, feitas) = registro();
    let e = Agente::novo(c, r)
        .executar(pedido(ModoPermissao::Manual), CancellationToken::new())
        .await;
    assert_eq!(e.estado, EstadoExecucao::AguardandoAprovacao);
    assert!(feitas.lock().unwrap().is_empty());
}

#[tokio::test]
async fn aceitar_edicoes_e_o_padrao_de_sempre() {
    let c = roteiro(vec![
        chamadas(&[("w1", "arquivos.escrever", json!({"caminho": "x"}))]),
        chamadas(&[("m1", "email.enviar", json!({"caminho": "x"}))]),
        texto("ok"),
    ]);
    let (r, feitas) = registro();
    let e = Agente::novo(c, r)
        .executar(pedido(ModoPermissao::default()), CancellationToken::new())
        .await;
    // Escrita local passa sozinha; escrita externa pede a pessoa.
    assert_eq!(e.estado, EstadoExecucao::AguardandoAprovacao);
    assert_eq!(e.pendentes[0].nome, "email.enviar");
    assert_eq!(feitas.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn sem_perguntar_nega_sem_parar_a_execucao() {
    let c = roteiro(vec![
        chamadas(&[
            ("m1", "email.enviar", json!({"caminho": "x"})),
            ("w1", "arquivos.escrever", json!({"caminho": "x"})),
        ]),
        chamadas(&[(
            "q1",
            "humano.perguntar",
            json!({"pergunta": "posso mandar?"}),
        )]),
        texto("terminei sem mandar o e-mail"),
    ]);
    let (r, feitas) = registro();
    let a = Agente::novo(c.clone(), r);
    let e = a
        .executar(
            pedido(ModoPermissao::SemPerguntar),
            CancellationToken::new(),
        )
        .await;
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    let (msg, erro) = resultado(&e, "m1");
    assert!(erro && msg.contains("sem perguntar"), "{msg}");
    assert!(resultado(&e, "q1").1, "a pergunta não foi negada");
    assert_eq!(*feitas.lock().unwrap(), vec!["arquivos.escrever \"x\""]);
    assert!(c.sistemas.lock().unwrap()[0].contains("negad"));
}

#[tokio::test]
async fn regra_negar_com_argumento_vale_em_qualquer_modo() {
    let c = roteiro(vec![
        chamadas(&[
            ("w1", "arquivos.escrever", json!({"caminho": "src/main.rs"})),
            ("w2", "arquivos.escrever", json!({"caminho": "docs/a.md"})),
        ]),
        texto("ok"),
    ]);
    let (r, feitas) = registro();
    let mut p = pedido(ModoPermissao::AceitarEdicoes);
    p.aprovacao.negar = vec!["arquivos.escrever(caminho: src/**)".into()];
    let e = Agente::novo(c, r)
        .executar(p, CancellationToken::new())
        .await;
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    let (msg, erro) = resultado(&e, "w1");
    assert!(erro && msg.contains("negar"), "{msg}");
    assert_eq!(
        *feitas.lock().unwrap(),
        vec!["arquivos.escrever \"docs/a.md\""]
    );
}

#[tokio::test]
async fn regra_nunca_com_argumento_libera_so_aquela_pasta_no_manual() {
    let c = roteiro(vec![
        chamadas(&[("w1", "arquivos.escrever", json!({"caminho": "docs/a.md"}))]),
        chamadas(&[("w2", "arquivos.escrever", json!({"caminho": "src/a.rs"}))]),
        texto("ok"),
    ]);
    let (r, feitas) = registro();
    let mut p = pedido(ModoPermissao::Manual);
    p.aprovacao.nunca = vec!["arquivos.escrever(caminho: docs/**)".into()];
    let e = Agente::novo(c, r)
        .executar(p, CancellationToken::new())
        .await;
    assert_eq!(e.estado, EstadoExecucao::AguardandoAprovacao);
    assert_eq!(e.pendentes[0].id, "w2");
    assert_eq!(
        *feitas.lock().unwrap(),
        vec!["arquivos.escrever \"docs/a.md\""]
    );
}

#[tokio::test]
async fn trocar_modo_grava_passo_e_ignora_o_mesmo_modo() {
    let mut e = Execucao::nova(pedido(ModoPermissao::Plano));
    assert!(!e.trocar_modo(ModoPermissao::Plano, None));
    assert!(e.trocar_modo(ModoPermissao::Manual, Some("victor")));
    assert_eq!(e.aprovacao.modo, ModoPermissao::Manual);
    assert_eq!(
        e.passos
            .iter()
            .filter(|p| p.tipo == TipoPasso::Modo)
            .count(),
        1
    );
}

#[test]
fn programa_nao_ve_escrita_no_modo_plano_nem_no_manual() {
    let (r, _) = registro();
    let escrever = r.perfil("arquivos.escrever").unwrap();
    let mut cfg = SecaoAprovacao::default();
    assert!(!precisa_aprovacao(escrever, &cfg));
    cfg.modo = ModoPermissao::Plano;
    assert!(precisa_aprovacao(escrever, &cfg));
    cfg.modo = ModoPermissao::Manual;
    assert!(precisa_aprovacao(escrever, &cfg));
    cfg.nunca = vec!["arquivos.escrever".into()];
    assert!(!precisa_aprovacao(escrever, &cfg));
    cfg.negar = vec!["arquivos.*".into()];
    assert!(precisa_aprovacao(escrever, &cfg));
    // Regra com argumentos vale para a ferramenta inteira dentro de um programa.
    let mut cfg = SecaoAprovacao {
        negar: vec!["arquivos.escrever(caminho: src/**)".into()],
        ..Default::default()
    };
    assert!(precisa_aprovacao(escrever, &cfg));
    cfg.negar.clear();
    cfg.sempre = vec!["arquivos.escrever(caminho: .github/**)".into()];
    assert!(precisa_aprovacao(escrever, &cfg));
}

/// Revisão da 37.4: desvios no argumento não escapam de uma regra `negar`.
#[tokio::test]
async fn regra_negar_casa_na_duvida() {
    let c = roteiro(vec![
        chamadas(&[
            ("w1", "arquivos.escrever", json!({"caminho": "SRC/main.rs"})),
            (
                "w2",
                "arquivos.escrever",
                json!({"caminho": "docs/../src/x.rs"}),
            ),
            ("w3", "arquivos.escrever", json!({"caminho": ["src/a.rs"]})),
            (
                "w4",
                "arquivos.escrever",
                json!({"caminho": ".\\src\\b.rs"}),
            ),
        ]),
        texto("ok"),
    ]);
    let (r, feitas) = registro();
    let mut p = pedido(ModoPermissao::AceitarEdicoes);
    p.aprovacao.negar = vec!["arquivos.escrever(caminho: src/**)".into()];
    let e = Agente::novo(c, r)
        .executar(p, CancellationToken::new())
        .await;
    for id in ["w1", "w2", "w3", "w4"] {
        let (msg, erro) = resultado(&e, id);
        assert!(erro && msg.contains("negar"), "{id}: {msg}");
    }
    assert!(feitas.lock().unwrap().is_empty());
}

/// Revisão da 37.4: trocar o modo enquanto o plano espera não libera a escrita que veio junto.
#[tokio::test]
async fn trocar_modo_antes_de_aprovar_o_plano_nao_libera_escrita() {
    let c = roteiro(vec![
        chamadas(&[
            ("a1", "plano.apresentar", json!({"resumo": "plano"})),
            ("w1", "arquivos.escrever", json!({"caminho": "x"})),
        ]),
        texto("ok"),
    ]);
    let (r, feitas) = registro();
    let a = Agente::novo(c, r);
    let mut e = a
        .executar(pedido(ModoPermissao::Plano), CancellationToken::new())
        .await;
    assert!(e.trocar_modo(ModoPermissao::AceitarEdicoes, Some("ana")));
    a.retomar(&mut e, decisao(true), CancellationToken::new())
        .await
        .unwrap();
    let (msg, erro) = resultado(&e, "w1");
    assert!(erro, "{msg}");
    assert!(feitas.lock().unwrap().is_empty());
}

/// 80.4: a regra vale para o arquivo, com qualquer nome de campo, e dois valores são recusados.
#[tokio::test]
async fn argumentos_traduzidos_antes_da_regra() {
    let c = roteiro(vec![
        chamadas(&[
            (
                "w1",
                "arquivos.escrever",
                json!({"file_path": "src/a.rs", "content": "x"}),
            ),
            (
                "w2",
                "arquivos.escrever",
                json!({"file_path": "livre.txt", "content": "x"}),
            ),
            (
                "w3",
                "arquivos.escrever",
                json!({"caminho": "livre2.txt", "path": "src/b.rs", "conteudo": "x"}),
            ),
        ]),
        texto("ok"),
    ]);
    let (r, feitas) = registro();
    let mut p = pedido(ModoPermissao::AceitarEdicoes);
    p.aprovacao.negar = vec!["arquivos.escrever(caminho: src/**)".into()];
    let e = Agente::novo(c, r)
        .executar(p, CancellationToken::new())
        .await;
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    let (msg, erro) = resultado(&e, "w1");
    assert!(erro && msg.contains("negar"), "{msg}");
    assert_eq!(
        *feitas.lock().unwrap(),
        vec!["arquivos.escrever \"livre.txt\""]
    );
    let (msg, erro) = resultado(&e, "w3");
    assert!(erro, "{msg}");
}

/// 56.7: no modo plano de um projeto com `especificacoes/`, o modelo é avisado de que o plano
/// vira uma mudança revisável (`zylos spec`); fora do modo plano ou sem a pasta, não.
#[tokio::test]
async fn modo_plano_com_especificacoes_pede_mudanca_revisavel() {
    let com = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(com.path().join("especificacoes")).unwrap();
    let sem = tempfile::tempdir().unwrap();
    for (pasta, modo, espera) in [
        (com.path(), ModoPermissao::Plano, true),
        (sem.path(), ModoPermissao::Plano, false),
        (com.path(), ModoPermissao::Manual, false),
    ] {
        let c = roteiro(vec![texto("ok")]);
        let a = Agente::novo(c.clone(), registro().0).com_pasta_fixa(pasta);
        a.executar(pedido(modo), CancellationToken::new()).await;
        let sistema = c.sistemas.lock().unwrap()[0].clone();
        assert_eq!(
            sistema.contains("zylos spec validar"),
            espera,
            "{modo:?} em {}",
            pasta.display()
        );
    }
}

/// Sem supervisão, com estes passos graves já liberados pela pessoa.
fn sem_supervisao(liberados: &[PassoGrave]) -> PedidoExecucao {
    let mut p = pedido(ModoPermissao::SemSupervisao);
    p.aprovacao.liberados = liberados.to_vec();
    p
}

#[tokio::test]
async fn sem_supervisao_grava_sozinho_e_para_no_passo_grave() {
    let (r, feitas) = registro();
    let c = roteiro(vec![
        chamadas(&[("1", "arquivos.escrever", json!({"caminho": "a.md"}))]),
        chamadas(&[("2", "email.enviar", json!({"caminho": "x"}))]),
    ]);
    // Pasta de verdade: cada escrita local entra em `sempre`, e mesmo assim não pergunta.
    let mut p = sem_supervisao(&[]);
    p.aprovacao.sempre = vec!["arquivos.escrever".into()];
    p.aprovacao.sempre_pasta_real = vec!["arquivos.escrever".into()];
    let e = Agente::novo(c, r)
        .executar(p, CancellationToken::new())
        .await;
    assert_eq!(e.estado, EstadoExecucao::AguardandoAprovacao);
    assert_eq!(e.pendentes[0].nome, "email.enviar");
    assert_eq!(*feitas.lock().unwrap(), ["arquivos.escrever \"a.md\""]);
}

#[tokio::test]
async fn sem_supervisao_so_solta_o_passo_liberado() {
    for (liberado, roda) in [(PassoGrave::Enviar, true), (PassoGrave::Apagar, false)] {
        let (r, feitas) = registro();
        let c = roteiro(vec![
            chamadas(&[("1", "email.enviar", json!({"caminho": "x"}))]),
            texto("pronto"),
        ]);
        let e = Agente::novo(c, r)
            .executar(sem_supervisao(&[liberado]), CancellationToken::new())
            .await;
        assert_eq!(e.estado == EstadoExecucao::Concluida, roda, "{liberado}");
        assert_eq!(feitas.lock().unwrap().len(), usize::from(roda));
    }
}

#[tokio::test]
async fn sem_supervisao_regra_da_pessoa_ainda_vale() {
    let regra = || vec!["email.enviar".to_string()];
    for negar in [true, false] {
        let (r, feitas) = registro();
        let c = roteiro(vec![
            chamadas(&[("1", "email.enviar", json!({"caminho": "x"}))]),
            texto("pronto"),
        ]);
        let mut p = sem_supervisao(&PassoGrave::TODOS);
        if negar {
            p.aprovacao.negar = regra();
        } else {
            p.aprovacao.sempre = regra();
        }
        let e = Agente::novo(c, r)
            .executar(p, CancellationToken::new())
            .await;
        assert!(feitas.lock().unwrap().is_empty());
        let esperado = if negar {
            EstadoExecucao::Concluida
        } else {
            EstadoExecucao::AguardandoAprovacao
        };
        assert_eq!(e.estado, esperado);
    }
}

#[tokio::test]
async fn sem_supervisao_a_pergunta_volta_para_o_bot_decidir() {
    let (r, _) = registro();
    let c = roteiro(vec![
        chamadas(&[(
            "1",
            "humano.perguntar",
            json!({"pergunta": "Azul ou verde?"}),
        )]),
        texto("Escolhi azul."),
    ]);
    let e = Agente::novo(c, r)
        .executar(sem_supervisao(&[]), CancellationToken::new())
        .await;
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    assert!(resultado(&e, "1").0.contains("escolha você"));
}

#[tokio::test]
async fn sem_supervisao_codigo_depois_de_gravar_pede_o_sim() {
    for (liberados, estado) in [
        (&[][..], EstadoExecucao::AguardandoAprovacao),
        (&[PassoGrave::SemConferir][..], EstadoExecucao::Concluida),
    ] {
        let (mut r, feitas) = registro();
        r.registrar(Anotar {
            perfil: Perfil::novo(
                "terminal.executar",
                "teste",
                json!({"type":"object","properties":{"comando":{"type":"string"}}}),
                Efeito::EscritaExterna,
            )
            .que_roda_codigo(),
            feitas: feitas.clone(),
        })
        .unwrap();
        let rodar = |id| chamadas(&[(id, "terminal.executar", json!({"comando": "cargo build"}))]);
        let c = roteiro(vec![
            rodar("1"),
            chamadas(&[("2", "arquivos.escrever", json!({"caminho": "build.rs"}))]),
            rodar("3"),
            texto("pronto"),
        ]);
        let e = Agente::novo(c, r)
            .executar(sem_supervisao(liberados), CancellationToken::new())
            .await;
        assert_eq!(e.estado, estado);
    }
}

/// Roteiro da prova no PC: o bot grava, e com "apagar" liberado apaga o que gravou sem perguntar;
/// rodar o que gravou ainda pede.
#[tokio::test]
async fn sem_supervisao_apagar_liberado_apaga_o_que_o_bot_gravou() {
    for (comando, liberados, estado) in [
        ("rm a.txt", &[][..], EstadoExecucao::AguardandoAprovacao),
        (
            "rm a.txt",
            &[PassoGrave::Apagar][..],
            EstadoExecucao::Concluida,
        ),
        (
            "rm a.txt && python a.py",
            &[PassoGrave::Apagar][..],
            EstadoExecucao::AguardandoAprovacao,
        ),
    ] {
        let (mut r, feitas) = registro();
        r.registrar(Anotar {
            perfil: Perfil::novo(
                "terminal.executar",
                "teste",
                json!({"type":"object","properties":{"comando":{"type":"string"}}}),
                Efeito::EscritaExterna,
            )
            .que_roda_codigo(),
            feitas: feitas.clone(),
        })
        .unwrap();
        let c = roteiro(vec![
            chamadas(&[("1", "arquivos.escrever", json!({"caminho": "a.txt"}))]),
            chamadas(&[("2", "terminal.executar", json!({ "comando": comando }))]),
            texto("pronto"),
        ]);
        let e = Agente::novo(c, r)
            .executar(sem_supervisao(liberados), CancellationToken::new())
            .await;
        assert_eq!(e.estado, estado, "{comando}");
    }
}

// F103: perguntar e planejar antes de trabalho complexo.

const PEDIDO_GRANDE: &str = "crie um site para a minha padaria";

fn com_plateia(tarefa: &str, modo: ModoPermissao, plateia: preparo::Plateia) -> Execucao {
    let mut e = Execucao::nova(PedidoExecucao {
        tarefa: tarefa.into(),
        ..pedido(modo)
    });
    e.preparo.plateia = plateia;
    e
}

fn pergunta_de_campos(id: &str) -> RespostaConversa {
    let campos = json!([{"nome": "estilo", "rotulo": "Que estilo?", "tipo": "escolha",
        "opcoes": ["Sóbrio", "Alegre"], "recomendada": "Alegre"}]);
    let args = json!({"pergunta": "Sobre o site:", "campos": campos});
    chamadas(&[(id, "humano.perguntar", args)])
}

fn respondida(resposta: &str) -> Decisao {
    Decisao {
        resposta: Some(resposta.into()),
        ..decisao(true)
    }
}

#[tokio::test]
async fn preparo_pergunta_em_rodadas_mostra_o_plano_e_volta_ao_modo_de_antes() {
    let (r, feitas) = registro();
    let escrever = json!({"caminho": "index.html"});
    let c = roteiro(vec![
        texto("- estilo do site\n- produtos da padaria\nassunto: site"),
        chamadas(&[("w1", "arquivos.escrever", escrever.clone())]),
        pergunta_de_campos("p1"),
        // Opções com recomendada: fora do preparo, o bot seguiria sem esperar.
        chamadas(&[(
            "p2",
            "humano.perguntar",
            json!({"pergunta": "Com fotos?", "opcoes": ["Sim", "Não"], "recomendada": 0}),
        )]),
        chamadas(&[(
            "a1",
            "plano.apresentar",
            json!({"resumo": "Site alegre, com fotos."}),
        )]),
        chamadas(&[("w2", "arquivos.escrever", escrever)]),
        texto("Site pronto, sem fotos."),
        texto("- as fotos"),
        texto("Site pronto, com fotos."),
        texto("nenhuma"),
    ]);
    let a = Agente::novo(c.clone(), r).com_preparo();
    let mut e = com_plateia(
        PEDIDO_GRANDE,
        ModoPermissao::Automatico,
        preparo::Plateia::Pessoa,
    );
    a.executar_existente(&mut e, CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::AguardandoResposta, "{:?}", e.erro);
    assert!(feitas.lock().unwrap().is_empty());
    assert!(e.sistema.contains("- produtos da padaria"));
    assert!(e.sistema.contains("360 px"), "o guia do assunto foi junto");
    a.retomar(
        &mut e,
        respondida(r#"{"estilo":"decida por mim"}"#),
        CancellationToken::new(),
    )
    .await
    .unwrap();
    assert!(resultado(&e, "p1").0.contains("Alegre (a pessoa deixou"));
    assert_eq!(e.estado, EstadoExecucao::AguardandoResposta);
    a.retomar(&mut e, respondida("Sim"), CancellationToken::new())
        .await
        .unwrap();
    assert_eq!(e.estado, EstadoExecucao::AguardandoAprovacao);
    a.retomar(&mut e, decisao(true), CancellationToken::new())
        .await
        .unwrap();
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
    assert_eq!(e.aprovacao.modo, ModoPermissao::Automatico);
    assert_eq!(e.preparo.plano.as_deref(), Some("Site alegre, com fotos."));
    assert_eq!(feitas.lock().unwrap().len(), 1);
    // A entrega sem as fotos combinadas voltou uma vez.
    assert_eq!(e.resposta.as_deref(), Some("Site pronto, com fotos."));
    assert_eq!(e.preparo.conferencias, 2);
}

#[tokio::test]
async fn preparo_avisa_a_pessoa_do_que_ficou_diferente() {
    let c = roteiro(vec![
        texto("- estilo"),
        texto("Pronto."),
        texto("- falta dizer o que assumi"),
        texto("Pronto de novo."),
        texto("- falta dizer o que assumi"),
    ]);
    let a = Agente::novo(c, registro().0).com_preparo();
    let mut e = com_plateia(
        PEDIDO_GRANDE,
        ModoPermissao::AceitarEdicoes,
        preparo::Plateia::Ninguem,
    );
    a.executar_existente(&mut e, CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    let r = e.resposta.unwrap();
    assert!(
        r.starts_with("Pronto de novo.") && r.contains("- falta dizer"),
        "{r}"
    );
}

#[tokio::test]
async fn preparo_cobra_a_pergunta_antes_do_plano_uma_vez() {
    let plano = json!({"resumo": "Um site."});
    let c = roteiro(vec![
        texto("- estilo"),
        chamadas(&[("a1", "plano.apresentar", plano.clone())]),
        chamadas(&[("a2", "plano.apresentar", plano)]),
    ]);
    let a = Agente::novo(c, registro().0).com_preparo();
    let mut e = com_plateia(
        PEDIDO_GRANDE,
        ModoPermissao::AceitarEdicoes,
        preparo::Plateia::Pessoa,
    );
    a.executar_existente(&mut e, CancellationToken::new()).await;
    assert_eq!(
        resultado(&e, "a1"),
        (preparo::MSG_FALTA_PERGUNTAR.to_string(), true)
    );
    assert_eq!(e.estado, EstadoExecucao::AguardandoAprovacao);
}

#[tokio::test]
async fn preparo_nao_deixa_entregar_no_texto_sem_o_plano() {
    let c = roteiro(vec![
        texto("- fatos do caso"),
        texto("EXCELENTÍSSIMO SENHOR..."),
        pergunta_de_campos("p1"),
    ]);
    let a = Agente::novo(c, registro().0).com_preparo();
    let mut e = com_plateia(
        "faça uma petição de alimentos",
        ModoPermissao::AceitarEdicoes,
        preparo::Plateia::Pessoa,
    );
    a.executar_existente(&mut e, CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::AguardandoResposta);
    assert_eq!(e.preparo.cobrancas_plano, 1);
}

#[tokio::test]
async fn preparo_deixa_o_simples_passar_e_so_vale_com_plateia() {
    // (pedido, plateia, respostas): em todos, o bot responde direto.
    let casos = [
        (PEDIDO_GRANDE, preparo::Plateia::Fora, vec![texto("ok")]),
        (
            "que horas são agora?",
            preparo::Plateia::Pessoa,
            vec![texto("ok")],
        ),
        (
            "crie um site, faça direto",
            preparo::Plateia::Pessoa,
            vec![texto("ok")],
        ),
        (
            "mande um oi para a Ana",
            preparo::Plateia::Pessoa,
            vec![texto("nenhuma"), texto("ok")],
        ),
        // Modelo que não entendeu a pergunta: o pedido curto segue como antes.
        (
            PEDIDO_GRANDE,
            preparo::Plateia::Pessoa,
            vec![texto("claro!"), texto("ok")],
        ),
    ];
    for (tarefa, plateia, respostas) in casos {
        let a = Agente::novo(roteiro(respostas), registro().0).com_preparo();
        let mut e = com_plateia(tarefa, ModoPermissao::AceitarEdicoes, plateia);
        a.executar_existente(&mut e, CancellationToken::new()).await;
        assert_eq!(e.estado, EstadoExecucao::Concluida, "{tarefa}");
        assert_eq!(e.resposta.as_deref(), Some("ok"), "{tarefa}");
        assert_eq!(e.aprovacao.modo, ModoPermissao::AceitarEdicoes, "{tarefa}");
    }
}

#[tokio::test]
async fn preparo_planeje_antes_vale_ate_sem_escolhas() {
    let c = roteiro(vec![
        texto("nenhuma"),
        chamadas(&[("a1", "plano.apresentar", json!({"resumo": "Aviso curto."}))]),
    ]);
    let a = Agente::novo(c, registro().0).com_preparo();
    let mut e = com_plateia(
        "planeje antes: um aviso para a porta",
        ModoPermissao::AceitarEdicoes,
        preparo::Plateia::Pessoa,
    );
    a.executar_existente(&mut e, CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::AguardandoAprovacao);
}

#[tokio::test]
async fn preparo_sem_ninguem_segue_e_conta_o_que_assumiu() {
    for (modo, plateia) in [
        (ModoPermissao::AceitarEdicoes, preparo::Plateia::Ninguem),
        (ModoPermissao::SemSupervisao, preparo::Plateia::Pessoa),
    ] {
        let c = roteiro(vec![
            texto("- estilo"),
            texto("O que assumi: ..."),
            texto("nenhuma"),
        ]);
        let a = Agente::novo(c, registro().0).com_preparo();
        let mut e = com_plateia(PEDIDO_GRANDE, modo, plateia);
        a.executar_existente(&mut e, CancellationToken::new()).await;
        assert_eq!(e.estado, EstadoExecucao::Concluida);
        assert_eq!(e.aprovacao.modo, modo);
        assert!(e.sistema.contains("O que assumi") && e.sistema.contains("- estilo"));
    }
}

#[tokio::test]
async fn preparo_sair_do_modo_plano_pela_tela_vale_como_sim() {
    let c = roteiro(vec![
        texto("- estilo"),
        pergunta_de_campos("p1"),
        texto("Pronto."),
    ]);
    let a = Agente::novo(c, registro().0).com_preparo();
    let mut e = com_plateia(
        PEDIDO_GRANDE,
        ModoPermissao::AceitarEdicoes,
        preparo::Plateia::Pessoa,
    );
    a.executar_existente(&mut e, CancellationToken::new()).await;
    e.trocar_modo(ModoPermissao::Automatico, Some("pessoa"));
    a.retomar(&mut e, respondida("Alegre"), CancellationToken::new())
        .await
        .unwrap();
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    assert_eq!(e.resposta.as_deref(), Some("Pronto."));
}
