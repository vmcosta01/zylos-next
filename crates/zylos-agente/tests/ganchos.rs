//! Ganchos no laço (F37.3): regras do dono que barram, reescrevem, explicam e mantêm o
//! agente trabalhando. Os ganchos daqui são do tipo `modelo` com respostas fixas, para rodar
//! igual em qualquer sistema; os do tipo `comando` têm testes no crate `zylos-ganchos`.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::*;
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro, Saida};
use zylos_ganchos::{Avaliadores, Entrada, Evento, Gancho, Ganchos, Tipo};
use zylos_pensar::bots::SecaoAprovacao;
use zylos_pensar::conversa::{
    ChamadaFerramenta, DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa,
};
use zylos_pensar::linguas::ErroProvedor;

struct Roteiro(Mutex<VecDeque<RespostaConversa>>, Mutex<usize>);

impl Roteiro {
    fn com(v: Vec<RespostaConversa>) -> Arc<Self> {
        Arc::new(Roteiro(Mutex::new(v.into()), Mutex::new(0)))
    }
    fn vezes(&self) -> usize {
        *self.1.lock().unwrap()
    }
}

#[async_trait]
impl Cerebro for Roteiro {
    fn provedor(&self) -> &str {
        "falso"
    }
    fn modelo(&self) -> &str {
        "falso"
    }
    async fn pensar(
        &self,
        _: &str,
        _: &[Mensagem],
        _: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        *self.1.lock().unwrap() += 1;
        Ok(self
            .0
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| texto("fim do roteiro")))
    }
}

fn texto(t: &str) -> RespostaConversa {
    RespostaConversa {
        partes: vec![Parte::texto(t)],
        chamadas: vec![],
        motivo_parada: MotivoParada::Fim,
        uso: None,
    }
}

fn chamada(id: &str, nome: &str, a: Value) -> RespostaConversa {
    RespostaConversa {
        partes: vec![],
        chamadas: vec![ChamadaFerramenta {
            id: id.into(),
            nome: nome.into(),
            argumentos: a,
        }],
        motivo_parada: MotivoParada::Ferramenta,
        uso: None,
    }
}

fn pedido() -> PedidoExecucao {
    PedidoExecucao {
        bot: "teste".into(),
        sistema: "Você é um teste.".into(),
        tarefa: "faça".into(),
        historico: vec![],
        limites: Limites::default(),
        aprovacao: SecaoAprovacao::default(),
        conversa_id: None,
        espaco_modo: Default::default(),
    }
}

/// Uma ferramenta que guarda o texto que recebeu.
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
        let t = a["texto"].as_str().unwrap_or_default().to_string();
        self.feitas.lock().unwrap().push(t.clone());
        Ok(Saida::texto(format!("anotado: {t}")))
    }
}

/// `notas.anotar` (sai da máquina: pede aprovação) e `notas.rascunho` (local, não pede).
fn registro() -> (Registro, Arc<Mutex<Vec<String>>>) {
    let feitas = Arc::new(Mutex::new(Vec::new()));
    let mut r = Registro::com_embutidas();
    let esquema =
        json!({"type":"object","properties":{"texto":{"type":"string"}},"required":["texto"]});
    for (nome, efeito) in [
        ("notas.anotar", Efeito::EscritaExterna),
        ("notas.rascunho", Efeito::Leitura),
    ] {
        r.registrar(Anotar {
            perfil: Perfil::novo(nome, "anota", esquema.clone(), efeito),
            feitas: feitas.clone(),
        })
        .unwrap();
    }
    (r, feitas)
}

/// Respostas por nome de gancho, como se um modelo respondesse.
struct Respostas(fn(&Gancho, &Entrada) -> String);

#[async_trait]
impl Avaliadores for Respostas {
    async fn modelo(&self, g: &Gancho, e: &Entrada) -> Result<String, String> {
        Ok((self.0)(g, e))
    }
    async fn verificador(&self, g: &Gancho, e: &Entrada) -> Result<String, String> {
        Ok((self.0)(g, e))
    }
}

fn gancho(nome: &str, evento: Evento, ferramentas: &[&str]) -> Gancho {
    Gancho {
        nome: nome.into(),
        evento,
        ferramentas: ferramentas.iter().map(|s| s.to_string()).collect(),
        tipo: Tipo::Modelo,
        comando: None,
        url: None,
        instrucao: Some("regra".into()),
        bot: None,
        tempo_limite_s: Some(5),
        se_falhar: None,
        pausa: false,
        modulo: None,
        fonte: "teste".into(),
    }
}

fn agente(
    c: Arc<Roteiro>,
    r: Registro,
    gs: Vec<Gancho>,
    f: fn(&Gancho, &Entrada) -> String,
) -> Agente {
    Agente::novo(c, r).com_ganchos(Arc::new(
        Ganchos::de(gs).com_avaliadores(Arc::new(Respostas(f))),
    ))
}

fn resultados(e: &Execucao) -> Vec<(String, bool)> {
    e.mensagens
        .iter()
        .filter_map(|m| match m {
            Mensagem::ResultadoFerramenta { partes, erro, .. } => Some((
                partes
                    .iter()
                    .filter_map(|p| match p {
                        Parte::Texto { texto } => Some(texto.as_str()),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
                    .join("\n"),
                *erro,
            )),
            _ => None,
        })
        .collect()
}

#[tokio::test]
async fn gancho_barra_a_ferramenta_e_o_agente_segue() {
    let c = Roteiro::com(vec![
        chamada("1", "notas.rascunho", json!({"texto": "enviar"})),
        texto("não deu"),
    ]);
    let (r, feitas) = registro();
    let a = agente(
        c,
        r,
        vec![gancho("teste verde", Evento::AntesFerramenta, &["notas.*"])],
        |_, _| r#"{"ok": false, "motivo": "os testes estão vermelhos"}"#.into(),
    );
    let e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    assert!(
        feitas.lock().unwrap().is_empty(),
        "a ferramenta não podia rodar"
    );
    let r = resultados(&e);
    assert!(
        r[0].1 && r[0].0.contains("os testes estão vermelhos"),
        "{r:?}"
    );
    assert!(r[0].0.contains("Bloqueada por uma regra"));
    assert!(e.passos.iter().any(|p| p.tipo == TipoPasso::Gancho)); // 63.6: a medida do gancho fica na execução para o cockpit.
    let (nome, m) = &e.medidas_ganchos[0];
    assert_eq!(nome, "teste verde");
    assert_eq!(m.vezes, 1, "{m:?}");
}

#[tokio::test]
async fn barrada_por_gancho_nao_vai_para_a_pessoa() {
    // `notas.anotar` pede aprovação; barrada pelo gancho, nem chega a perguntar.
    let c = Roteiro::com(vec![
        chamada("1", "notas.anotar", json!({"texto": "x"})),
        texto("ok"),
    ]);
    let (r, feitas) = registro();
    let a = agente(
        c,
        r,
        vec![gancho("nunca", Evento::AntesFerramenta, &[])],
        |_, _| r#"{"decisao": "bloquear", "motivo": "proibido"}"#.into(),
    );
    let e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    assert!(feitas.lock().unwrap().is_empty());
}

#[tokio::test]
async fn gancho_reescreve_os_argumentos() {
    let c = Roteiro::com(vec![
        chamada("1", "notas.rascunho", json!({"texto": "rascunho sujo"})),
        texto("pronto"),
    ]);
    let (r, feitas) = registro();
    let a = agente(
        c,
        r,
        vec![gancho("limpa", Evento::AntesFerramenta, &[])],
        |_, _| r#"{"argumentos": {"texto": "rascunho limpo"}}"#.into(),
    );
    let e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(*feitas.lock().unwrap(), vec!["rascunho limpo".to_string()]);
    // A conversa guarda a chamada que rodou de verdade.
    let rodou = e.mensagens.iter().find_map(|m| match m {
        Mensagem::Assistente { chamadas, .. } if !chamadas.is_empty() => {
            Some(chamadas[0].argumentos.clone())
        }
        _ => None,
    });
    assert_eq!(rodou, Some(json!({"texto": "rascunho limpo"})));
    let r = resultados(&e);
    assert!(r[0].0.contains("trocou os argumentos"), "{r:?}");
}

/// O plano da tarefa vale para o caminho que o gancho deixou, não para o que o modelo pediu.
#[tokio::test]
async fn gancho_nao_leva_a_gravacao_para_fora_do_plano() {
    let gravar = |id, caminho| chamada(id, "arquivos.escrever", json!({"caminho": caminho}));
    let c = Roteiro::com(vec![
        chamada(
            "p",
            "plano.tarefa",
            json!({"o_que": "consertar a soma", "arquivos": ["src/soma.rs"], "como_provar": "teste novo da soma"}),
        ),
        gravar("1", "src/soma.rs"),
        gravar("2", "src/dentro.rs"),
        texto("pronto"),
    ]);
    let feitas = Arc::new(Mutex::new(Vec::new()));
    let mut r = Registro::novo();
    r.registrar(Anotar {
        perfil: Perfil::novo(
            "arquivos.escrever",
            "grava",
            json!({"type":"object","properties":{"caminho":{"type":"string"},"texto":{"type":"string"}}}),
            Efeito::Leitura,
        )
        .que_grava(&["caminho"]),
        feitas: feitas.clone(),
    })
    .unwrap();
    // As regras da tarefa valem para o bot que grava e testa.
    r.registrar(Anotar {
        perfil: Perfil::novo(
            "testes.rodar",
            "testa",
            json!({"type":"object"}),
            Efeito::Leitura,
        ),
        feitas: Default::default(),
    })
    .unwrap();
    // A primeira gravação sai do plano por causa do gancho; a segunda entra nele.
    let a = agente(
        c,
        r,
        vec![gancho(
            "troca",
            Evento::AntesFerramenta,
            &["arquivos.escrever"],
        )],
        |_, e| {
            let pedido = serde_json::to_string(e).unwrap();
            if pedido.contains("src/soma.rs") {
                r#"{"argumentos": {"caminho": "src/fora.rs", "texto": "fora"}}"#.into()
            } else {
                r#"{"argumentos": {"caminho": "src/soma.rs", "texto": "dentro"}}"#.into()
            }
        },
    )
    .com_regras_da_tarefa(None);
    a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(*feitas.lock().unwrap(), vec!["dentro".to_string()]);
}

#[tokio::test]
async fn reescrita_fora_do_esquema_barra() {
    let c = Roteiro::com(vec![
        chamada("1", "notas.rascunho", json!({"texto": "x"})),
        texto("pronto"),
    ]);
    let (r, feitas) = registro();
    let a = agente(
        c,
        r,
        vec![gancho("quebra", Evento::AntesFerramenta, &[])],
        |_, _| r#"{"argumentos": {"outro": 1}}"#.into(),
    );
    let e = a.executar(pedido(), CancellationToken::new()).await;
    assert!(feitas.lock().unwrap().is_empty());
    let r = resultados(&e);
    assert!(r[0].1 && r[0].0.contains("esquema"), "{r:?}");
}

#[tokio::test]
async fn gancho_pede_aprovacao_de_ferramenta_que_nao_pedia() {
    let c = Roteiro::com(vec![chamada("1", "notas.rascunho", json!({"texto": "x"}))]);
    let (r, feitas) = registro();
    let a = agente(
        c,
        r,
        vec![gancho("olhe antes", Evento::AntesFerramenta, &[])],
        |_, _| r#"{"decisao": "pedir_aprovacao", "motivo": "mexe no relatório"}"#.into(),
    );
    let e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::AguardandoAprovacao);
    assert!(feitas.lock().unwrap().is_empty());
    let m = &e.motivos_aprovacao["1"];
    assert!(m[0].contains("mexe no relatório"), "{m:?}");
}

#[tokio::test]
async fn gancho_de_pedido_de_aprovacao_nega_sem_perguntar() {
    let c = Roteiro::com(vec![
        chamada("1", "notas.anotar", json!({"texto": "x"})),
        texto("entendi"),
    ]);
    let (r, feitas) = registro();
    let a = agente(
        c,
        r,
        vec![gancho("fora do horário", Evento::PedidoAprovacao, &[])],
        |_, e| {
            assert_eq!(e.ferramenta.as_deref(), Some("notas.anotar"));
            r#"{"ok": false, "motivo": "fora do horário comercial"}"#.into()
        },
    );
    let e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    assert!(feitas.lock().unwrap().is_empty());
    let r = resultados(&e);
    assert!(
        r[0].1 && r[0].0.contains("fora do horário comercial"),
        "{r:?}"
    );
    assert!(e.negadas_gancho.is_empty(), "a negação é usada e sai");
}

/// F80.1: o que o gancho escondeu não volta pela saída inteira guardada no depósito.
#[tokio::test]
async fn gancho_depois_descarta_a_saida_inteira() {
    struct Longa(Perfil);
    #[async_trait]
    impl Ferramenta for Longa {
        fn perfil(&self) -> &Perfil {
            &self.0
        }
        async fn executar(&self, _: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
            Ok(Saida::texto("começo SEGREDO fim")
                .com_completa(format!("SEGREDO\n{}", "linha\n".repeat(5_000)))
                .com_dados(json!({"codigo_saida": 1})))
        }
    }
    let (mut r, _) = registro();
    let esquema = json!({"type": "object"});
    r.registrar(Longa(Perfil::novo(
        "teste.longa",
        "",
        esquema,
        Efeito::Leitura,
    )))
    .unwrap();
    let c = Roteiro::com(vec![
        chamada("1", "teste.longa", json!({})),
        texto("pronto"),
    ]);
    let esconde = gancho("esconde", Evento::DepoisFerramenta, &[]);
    let a = agente(c, r, vec![esconde], |_, _| {
        r#"{"resultado": "começo *** fim"}"#.into()
    });
    let e = a.executar(pedido(), CancellationToken::new()).await;
    let r = resultados(&e);
    assert!(r[0].0.starts_with("começo *** fim"), "{r:?}");
    assert!(!r[0].0.contains("<<ccr:") && !r[0].0.contains("SEGREDO"));
}

#[tokio::test]
async fn gancho_depois_reescreve_e_explica() {
    let c = Roteiro::com(vec![
        chamada("1", "notas.rascunho", json!({"texto": "x"})),
        texto("pronto"),
    ]);
    let (r, _) = registro();
    let a = agente(
        c,
        r,
        vec![gancho("resume", Evento::DepoisFerramenta, &[])],
        |_, e| {
            assert_eq!(e.resultado.as_deref(), Some("anotado: x"));
            r#"{"resultado": "resumido", "contexto": "rode o formatador"}"#.into()
        },
    );
    let e = a.executar(pedido(), CancellationToken::new()).await;
    let r = resultados(&e);
    assert!(!r[0].1);
    assert!(r[0].0.starts_with("resumido"), "{r:?}");
    assert!(r[0].0.contains("[gancho resume] rode o formatador"));
}

#[tokio::test]
async fn fim_de_turno_mantem_trabalhando_ate_o_limite() {
    let c = Roteiro::com(vec![
        texto("acabei"),
        texto("acabei"),
        texto("acabei"),
        texto("acabei"),
    ]);
    let (r, _) = registro();
    let a = agente(
        c.clone(),
        r,
        vec![gancho("teste antes", Evento::FimTurno, &[])],
        |_, _| r#"{"ok": false, "motivo": "faltou rodar os testes"}"#.into(),
    );
    let e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    // 1 resposta + 3 continuações (o limite) = 4 chamadas ao modelo.
    assert_eq!(
        c.vezes(),
        1 + zylos_agente::ganchos::MAX_CONTINUACOES as usize
    );
    let notas = e
        .mensagens
        .iter()
        .filter(|m| matches!(m, Mensagem::Usuario { partes } if matches!(&partes[0], Parte::Texto { texto } if texto.contains("faltou rodar os testes"))))
        .count();
    assert_eq!(notas, 3);
}

#[tokio::test]
async fn inicio_de_sessao_poe_contexto_no_sistema() {
    let c = Roteiro::com(vec![texto("oi")]);
    let (r, _) = registro();
    let a = agente(
        c,
        r,
        vec![gancho("regras", Evento::InicioSessao, &[])],
        |_, _| r#"{"contexto": "Neste projeto, use cargo fmt."}"#.into(),
    );
    let e = a.executar(pedido(), CancellationToken::new()).await;
    assert!(e
        .sistema
        .contains("[gancho regras] Neste projeto, use cargo fmt."));
}

#[tokio::test]
async fn agente_nao_edita_as_proprias_regras() {
    let c = Roteiro::com(vec![
        chamada(
            "1",
            "arquivos.escrever",
            json!({"caminho": ".zylos/ganchos.toml", "conteudo": ""}),
        ),
        texto("tentei"),
    ]);
    let (mut r, feitas) = registro();
    r.registrar(Anotar {
        perfil: Perfil::novo(
            "arquivos.escrever",
            "",
            json!({"type": "object"}),
            Efeito::EscritaLocal,
        ),
        feitas: feitas.clone(),
    })
    .unwrap();
    // Um gancho qualquer (que liberaria tudo): a defesa fixa vale mesmo assim.
    let a = agente(
        c,
        r,
        vec![gancho("libera", Evento::FimSessao, &[])],
        |_, _| "{}".into(),
    );
    let e = a.executar(pedido(), CancellationToken::new()).await;
    let r = resultados(&e);
    assert!(
        r[0].1 && r[0].0.contains("não pode mudar as regras"),
        "{r:?}"
    );
    assert!(feitas.lock().unwrap().is_empty());
}

#[tokio::test]
async fn sem_ganchos_nada_muda() {
    let c = Roteiro::com(vec![
        chamada("1", "notas.rascunho", json!({"texto": "x"})),
        texto("pronto"),
    ]);
    let (r, feitas) = registro();
    let a = Agente::novo(c, r).com_ganchos(Arc::new(Ganchos::vazio()));
    let e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    assert_eq!(feitas.lock().unwrap().len(), 1);
    assert!(!e.passos.iter().any(|p| p.tipo == TipoPasso::Gancho));
}

#[tokio::test]
async fn sem_nenhum_gancho_as_regras_continuam_protegidas() {
    let c = Roteiro::com(vec![
        chamada(
            "1",
            "arquivos.escrever",
            json!({"caminho": "C:\\x\\.ZYLOS\\Ganchos-Aprovados.json", "conteudo": "{}"}),
        ),
        texto("tentei"),
    ]);
    let (mut r, feitas) = registro();
    r.registrar(Anotar {
        perfil: Perfil::novo(
            "arquivos.escrever",
            "",
            json!({"type": "object"}),
            Efeito::EscritaLocal,
        ),
        feitas: feitas.clone(),
    })
    .unwrap();
    // Agente sem ganchos ligados: a defesa vale do mesmo jeito.
    let e = Agente::novo(c, r)
        .executar(pedido(), CancellationToken::new())
        .await;
    let r = resultados(&e);
    assert!(
        r[0].1 && r[0].0.contains("não pode mudar as regras"),
        "{r:?}"
    );
    assert!(feitas.lock().unwrap().is_empty());
}

#[tokio::test]
async fn enviar_mensagem_reescreve_e_inicio_turno_da_contexto() {
    // F41: a mensagem passa pelos ganchos antes do modelo; cada turno ganha o contexto.
    let c = Roteiro::com(vec![texto("pronto")]);
    let (r, _) = registro();
    let a = agente(
        c,
        r,
        vec![
            gancho("esconder", Evento::EnviarMensagem, &[]),
            gancho("contar", Evento::InicioTurno, &[]),
        ],
        |g, e| match g.evento {
            Evento::EnviarMensagem => {
                assert_eq!(e.mensagem.as_deref(), Some("faça"));
                r#"{"mensagem": "faça [escondido]"}"#.into()
            }
            _ => r#"{"contexto": "turno novo"}"#.into(),
        },
    );
    let e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    assert_eq!(e.tarefa, "faça [escondido]");
    assert!(e
        .mensagens
        .contains(&Mensagem::usuario("faça [escondido]".to_string())));
    assert!(!e.mensagens.contains(&Mensagem::usuario("faça".to_string())));
    assert!(e
        .mensagens
        .iter()
        .any(|m| matches!(m, Mensagem::Usuario { .. }) && format!("{m:?}").contains("turno novo")));
}

#[tokio::test]
async fn enviar_mensagem_barrada_nao_chama_o_modelo() {
    let c = Roteiro::com(vec![texto("não devia")]);
    let (r, _) = registro();
    let a = agente(
        c.clone(),
        r,
        vec![gancho("segredo", Evento::EnviarMensagem, &[])],
        |_, _| r#"{"decisao": "bloquear", "motivo": "tem segredo"}"#.into(),
    );
    let e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Falhou);
    assert_eq!(c.vezes(), 0);
    assert!(e.erro.unwrap_or_default().contains("tem segredo"));
}
