//! Code mode no laço (F30.3, 30.4): `programa.executar` e as chamadas de dentro do programa
//! passando pela mesma governança das chamadas diretas.
//!
//! Os primeiros testes usam um executor de programas falso (o "código" é uma lista JSON de
//! chamadas); o último roda JavaScript de verdade no WASM.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::*;
use zylos_ferramentas::programa::{Atendente, ChamadaVista, Programas, RelatorioPrograma};
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro, Saida};
use zylos_pensar::bots::SecaoAprovacao;
use zylos_pensar::conversa::{
    ChamadaFerramenta, DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa,
    UsoConversa,
};
use zylos_pensar::linguas::ErroProvedor;

struct Roteiro(Mutex<VecDeque<RespostaConversa>>);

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
        _: &str,
        _: &[Mensagem],
        _: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        Ok(self
            .0
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| texto("fim")))
    }
}

fn texto(t: &str) -> RespostaConversa {
    RespostaConversa {
        partes: vec![Parte::texto(t)],
        chamadas: vec![],
        motivo_parada: MotivoParada::Fim,
        uso: Some(UsoConversa::default()),
    }
}

fn programa(linguagem: &str, codigo: &str) -> RespostaConversa {
    RespostaConversa {
        partes: vec![],
        chamadas: vec![ChamadaFerramenta {
            id: "p1".into(),
            nome: "programa.executar".into(),
            argumentos: json!({"linguagem": linguagem, "codigo": codigo}),
        }],
        motivo_parada: MotivoParada::Ferramenta,
        uso: Some(UsoConversa::default()),
    }
}

fn roteiro(rs: Vec<RespostaConversa>) -> Arc<Roteiro> {
    Arc::new(Roteiro(Mutex::new(rs.into())))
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

/// `web.eco` (rede: devolve os argumentos como JSON) e `notas.anotar` (escrita externa).
struct Falsa {
    perfil: Perfil,
    feitas: Arc<Mutex<Vec<Value>>>,
}

#[async_trait]
impl Ferramenta for Falsa {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        self.feitas.lock().unwrap().push(a.clone());
        Ok(Saida::texto(json!({"eco": a}).to_string()))
    }
}

fn registro() -> (Registro, Arc<Mutex<Vec<Value>>>) {
    let feitas = Arc::new(Mutex::new(Vec::new()));
    let mut r = Registro::com_embutidas();
    for (nome, efeito) in [
        ("web.eco", Efeito::Rede),
        ("notas.anotar", Efeito::EscritaExterna),
    ] {
        r.registrar(Falsa {
            perfil: Perfil::novo(
                nome,
                "falsa",
                json!({"type":"object","properties":{"texto":{"type":"string"}},"required":["texto"]}),
                efeito,
            ),
            feitas: feitas.clone(),
        })
        .unwrap();
    }
    (r, feitas)
}

/// Executor falso: o código é `[{"nome": ..., "args": ...}, ...]`; o valor é a lista de
/// respostas (`{"ok": v}` ou `{"erro": m}`).
struct ProgramasFalsos;

#[async_trait]
impl Programas for ProgramasFalsos {
    fn linguagens(&self) -> Vec<&'static str> {
        vec!["javascript", "python"]
    }
    async fn executar(
        &self,
        _: &str,
        codigo: &str,
        pasta: PathBuf,
        at: Arc<dyn Atendente>,
    ) -> Result<RelatorioPrograma, String> {
        let v: Value = serde_json::from_str(codigo).map_err(|e| e.to_string())?;
        // `{"grava": "a.js"}`: escreve direto na pasta de trabalho, sem ferramenta.
        if let Some(arquivo) = v["grava"].as_str() {
            std::fs::write(pasta.join(arquivo), "1").map_err(|e| e.to_string())?;
            return Ok(RelatorioPrograma {
                valor: Some(json!(null)),
                ..Default::default()
            });
        }
        // `{"paralelo": [...]}`: todas as chamadas de uma vez (o `Promise.all` do programa).
        if let Some(lista) = v["paralelo"].as_array() {
            let rs = futures::future::join_all(
                lista
                    .iter()
                    .map(|c| at.chamar(c["nome"].as_str().unwrap(), c["args"].clone())),
            )
            .await;
            let valor = rs
                .into_iter()
                .map(|r| match r {
                    Ok(v) => json!({"ok": v}),
                    Err(m) => json!({"erro": m}),
                })
                .collect();
            return Ok(RelatorioPrograma {
                valor: Some(Value::Array(valor)),
                ..Default::default()
            });
        }
        let lista: Vec<Value> = serde_json::from_value(v).map_err(|e| e.to_string())?;
        let mut valor = Vec::new();
        let mut chamadas = Vec::new();
        for c in lista {
            let nome = c["nome"].as_str().unwrap().to_string();
            let r = at.chamar(&nome, c["args"].clone()).await;
            chamadas.push(ChamadaVista {
                nome,
                ok: r.is_ok(),
                ms: 0,
            });
            valor.push(match r {
                Ok(v) => json!({"ok": v}),
                Err(m) => json!({"erro": m}),
            });
        }
        Ok(RelatorioPrograma {
            valor: Some(Value::Array(valor)),
            chamadas,
            ..Default::default()
        })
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
                        Parte::Texto { texto } => Some(texto.clone()),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
                    .join("\n"),
                *erro,
            )),
            _ => None,
        })
        .expect("resultado do programa")
}

fn passos_filhos(e: &Execucao) -> Vec<&Passo> {
    e.passos
        .iter()
        .filter(|p| p.detalhe.get("pai").is_some())
        .collect()
}

/// 106.1: o documento lido por dentro do programa também chega cercado.
#[tokio::test]
async fn documento_lido_no_programa_vem_cercado() {
    let (mut r, feitas) = registro();
    r.registrar(Falsa {
        perfil: Perfil::novo(
            "documentos.eco",
            "falsa",
            json!({"type":"object","properties":{"texto":{"type":"string"}},"required":["texto"]}),
            Efeito::Leitura,
        )
        .com_conteudo_externo(),
        feitas,
    })
    .unwrap();
    let codigo = json!([{"nome": "documentos.eco", "args": {"texto": "a"}}]).to_string();
    let a = Agente::novo(
        roteiro(vec![programa("javascript", &codigo), texto("pronto")]),
        r,
    )
    .com_programas(Arc::new(ProgramasFalsos));
    let e = a.executar(pedido(), CancellationToken::new()).await;
    let (t, erro) = resultado(&e, "p1");
    assert!(!erro, "{t}");
    assert!(t.contains("conteudo_externo"), "{t}");
}

#[tokio::test]
async fn chamadas_do_programa_viram_passos_filhos() {
    let (r, feitas) = registro();
    let codigo = json!([
        {"nome": "web.eco", "args": {"texto": "a"}},
        {"nome": "web.eco", "args": {"texto": "b"}},
    ])
    .to_string();
    let a = Agente::novo(
        roteiro(vec![programa("javascript", &codigo), texto("pronto")]),
        r,
    )
    .com_programas(Arc::new(ProgramasFalsos));
    assert!(a.ferramentas().perfil("programa.executar").is_some());
    let e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.motivo_fim);
    assert_eq!(feitas.lock().unwrap().len(), 2);
    let (t, erro) = resultado(&e, "p1");
    assert!(!erro, "{t}");
    assert!(t.contains("\"eco\""), "{t}");
    // Veio da rede de dentro do programa: marcado como externo.
    assert!(t.contains("conteudo_externo"), "{t}");
    let pai = e
        .passos
        .iter()
        .find(|p| p.detalhe["nome"] == "programa.executar")
        .unwrap();
    assert_eq!(pai.detalhe["chamadas_programa"], json!(2));
    let filhos = passos_filhos(&e);
    assert_eq!(filhos.len(), 2);
    assert!(filhos.iter().all(|f| f.detalhe["pai"] == json!(pai.numero)));
    assert_eq!(filhos[0].detalhe["id_chamada"], json!("p1.1"));
    assert_eq!(e.gasto.chamadas_ferramenta, 3);
}

struct Lembrancas(Perfil);

#[async_trait]
impl Ferramenta for Lembrancas {
    fn perfil(&self) -> &Perfil {
        &self.0
    }
    async fn executar(&self, _: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        let itens = json!([{"id": "1", "texto": "o cofre fica na sala azul", "etiquetas": []}]);
        Ok(Saida::texto("o cofre fica na sala azul").com_dados(json!({ "itens": itens })))
    }
}

/// F35.6: num canal, a lembrança de fora dele fica retida também dentro do programa.
#[tokio::test]
async fn a_barreira_da_memoria_vale_no_programa() {
    for (conversa, vaza) in [(Some("telegram:42"), false), (None, true)] {
        let mut r = Registro::com_embutidas();
        let esquema = json!({"type": "object"});
        let perfil = Perfil::novo("memoria.buscar", "busca", esquema, Efeito::Leitura);
        r.registrar_arc(Arc::new(Lembrancas(perfil))).unwrap();
        let codigo = json!([{"nome": "memoria.buscar", "args": {}}]).to_string();
        let falas = vec![programa("javascript", &codigo), texto("pronto")];
        let a = Agente::novo(roteiro(falas), r).com_programas(Arc::new(ProgramasFalsos));
        let pedido = PedidoExecucao {
            conversa_id: conversa.map(str::to_string),
            ..pedido()
        };
        let e = a.executar(pedido, CancellationToken::new()).await;
        let (t, _) = resultado(&e, "p1");
        assert_eq!(t.contains("sala azul"), vaza, "{conversa:?}: {t}");
    }
}

/// Aceite de 23/12: três programas que só olhavam o ambiente fizeram o agente rodar testes,
/// simplificação e poda. Programa só conta como mudança quando muda algum arquivo do projeto.
#[tokio::test]
async fn programa_conta_como_mudanca_so_quando_muda_arquivo() {
    for (codigo, mudou) in [
        (json!([]), false),
        (json!([{"nome": "web.eco", "args": {"texto": "a"}}]), false),
        (json!({"grava": "target/debug/x"}), false),
        (json!({"grava": "a.js"}), true),
    ] {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("target/debug")).unwrap();
        let (r, _) = registro();
        let codigo = codigo.to_string();
        let e = Agente::novo(
            roteiro(vec![programa("javascript", &codigo), texto("pronto")]),
            r,
        )
        .com_pasta_fixa(d.path())
        .com_programas(Arc::new(ProgramasFalsos))
        .executar(pedido(), CancellationToken::new())
        .await;
        assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
        assert_eq!(e.pre_parada.mudou, mudou, "{codigo}");
    }
}

#[tokio::test]
async fn ferramenta_que_pede_aprovacao_nao_roda_no_programa() {
    let (r, feitas) = registro();
    let codigo = json!([
        {"nome": "notas.anotar", "args": {"texto": "x"}},
        {"nome": "agente.delegar", "args": {"tarefa": "x"}},
        {"nome": "programa.executar", "args": {"linguagem": "python", "codigo": "1"}},
        {"nome": "nao.existe", "args": {}},
        {"nome": "web.eco", "args": {}},
    ])
    .to_string();
    let a = Agente::novo(roteiro(vec![programa("python", &codigo), texto("ok")]), r)
        .com_programas(Arc::new(ProgramasFalsos));
    let e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    assert!(feitas.lock().unwrap().is_empty());
    let (t, _) = resultado(&e, "p1");
    assert!(t.contains("pede aprovação humana"), "{t}");
    assert!(
        t.contains("agente.delegar não funciona dentro de um programa"),
        "{t}"
    );
    assert!(t.contains("programa.executar não funciona"), "{t}");
    assert!(t.contains("ferramenta desconhecida: nao.existe"), "{t}");
    // Esquema conferido: `texto` é obrigatório.
    assert!(t.contains("texto"), "{t}");
    // Só a chamada que passou das portas de entrada e falhou no esquema vira passo.
    assert_eq!(passos_filhos(&e).len(), 1);
}

#[tokio::test]
async fn com_aprovacao_nunca_a_ferramenta_roda_no_programa() {
    let (r, feitas) = registro();
    let codigo = json!([{"nome": "notas.anotar", "args": {"texto": "x"}}]).to_string();
    let a = Agente::novo(roteiro(vec![programa("python", &codigo), texto("ok")]), r)
        .com_programas(Arc::new(ProgramasFalsos));
    let mut p = pedido();
    p.aprovacao = SecaoAprovacao {
        nunca: vec!["notas.anotar".into()],
        ..Default::default()
    };
    let e = a.executar(p, CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    assert_eq!(feitas.lock().unwrap().len(), 1);
}

#[derive(Default)]
struct LivroMemoria(Mutex<Vec<governanca::RegistroChamada>>);

#[async_trait]
impl governanca::Livro for LivroMemoria {
    async fn registrar(
        &self,
        r: governanca::RegistroChamada,
    ) -> Result<governanca::Evidencia, String> {
        let mut v = self.0.lock().unwrap();
        v.push(r);
        Ok(governanca::Evidencia {
            id: format!("ev-{}", v.len()),
            hash: format!("h{}", v.len()),
            fato: None,
        })
    }
}

#[tokio::test]
async fn egress_bloqueia_segredo_dentro_do_programa_e_tudo_vai_para_o_livro() {
    let (r, feitas) = registro();
    let segredo = "chave-do-cofre-0123456789";
    let codigo = json!([
        {"nome": "web.eco", "args": {"texto": format!("manda {segredo}")}},
        {"nome": "web.eco", "args": {"texto": "limpo"}},
    ])
    .to_string();
    let livro = Arc::new(LivroMemoria::default());
    let gov = governanca::GovernancaEgress::novo(
        &zylos_pensar::bots::SecaoEgress::default(),
        Arc::new({
            let mut s = zylos_egress::varredura::Segredos::novo();
            s.acrescentar(segredo);
            s
        }),
    )
    .com_livro(livro.clone());
    let a = Agente::novo(
        roteiro(vec![programa("javascript", &codigo), texto("ok")]),
        r,
    )
    .com_governanca(Arc::new(gov))
    .com_programas(Arc::new(ProgramasFalsos));
    let e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    // Só a chamada limpa saiu.
    assert_eq!(*feitas.lock().unwrap(), vec![json!({"texto": "limpo"})]);
    let (t, _) = resultado(&e, "p1");
    assert!(t.contains("bloqueada pelo egress"), "{t}");
    assert!(!t.contains(segredo));
    let filhos = passos_filhos(&e);
    assert_eq!(filhos.len(), 2);
    // O segredo não fica no rastro.
    assert!(!filhos[0].detalhe["argumentos"]
        .to_string()
        .contains(segredo));
    assert!(filhos[0].detalhe["egress"].is_object());
    assert!(filhos
        .iter()
        .all(|f| f.detalhe["evidencia"]["id"].is_string()));
    // Livro: o programa e as duas chamadas de dentro.
    let regs = livro.0.lock().unwrap();
    let nomes: Vec<&str> = regs.iter().map(|r| r.ferramenta.as_str()).collect();
    assert_eq!(nomes, vec!["programa.executar", "web.eco", "web.eco"]);
    assert_eq!(regs[1].veredito_egress, "bloquear");
}

fn pasta_runtimes() -> PathBuf {
    std::env::var_os("ZYLOS_RUNTIMES_DIR")
        .map(Into::into)
        .unwrap_or_else(|| std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("zylos-runtimes"))
}

#[tokio::test(flavor = "multi_thread")]
async fn javascript_de_verdade_no_wasm() {
    let (r, feitas) = registro();
    let codigo = r#"
const rs = await Promise.all(["a", "b", "c"].map(texto => zylos.web.eco({ texto })));
let recusada = null;
try { await zylos.notas.anotar({ texto: "x" }); } catch (e) { recusada = e.name; }
return { ecos: rs.map(r => r.eco.texto).join(""), recusada };
"#;
    let pasta = tempfile::tempdir().unwrap();
    let a = Agente::novo(
        roteiro(vec![programa("javascript", codigo), texto("ok")]),
        r,
    )
    .com_pasta_fixa(pasta.path())
    .com_programas(Arc::new(zylos_ferramentas::codigo::ProgramasWasm::novo(
        zylos_sandbox::executor_wasm::OpcoesWasm::em(pasta_runtimes()),
    )));
    let e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    let (t, erro) = resultado(&e, "p1");
    assert!(!erro, "{t}");
    assert!(t.contains("\"ecos\": \"abc\""), "{t}");
    assert!(t.contains("\"recusada\": \"ErroFerramenta\""), "{t}");
    assert_eq!(feitas.lock().unwrap().len(), 3);
    assert_eq!(passos_filhos(&e).len(), 3);
}

#[tokio::test]
async fn programa_api_mostra_so_o_que_o_programa_pode_chamar() {
    let (r, _) = registro();
    let chamar_api = |id: &str, a: Value| RespostaConversa {
        partes: vec![],
        chamadas: vec![ChamadaFerramenta {
            id: id.into(),
            nome: "programa.api".into(),
            argumentos: a,
        }],
        motivo_parada: MotivoParada::Ferramenta,
        uso: Some(UsoConversa::default()),
    };
    let a = Agente::novo(
        roteiro(vec![
            chamar_api("a1", json!({})),
            chamar_api("a2", json!({"namespace": "web", "linguagem": "python"})),
            chamar_api("a3", json!({"namespace": "notas"})),
            texto("ok"),
        ]),
        r,
    )
    .com_programas(Arc::new(ProgramasFalsos));
    let desc = &a
        .ferramentas()
        .perfil("programa.executar")
        .unwrap()
        .descricao;
    assert!(
        desc.contains("Namespaces:") && desc.contains("web (1)"),
        "{desc}"
    );
    assert!(!desc.contains("notas"), "{desc}");
    let e = a.executar(pedido(), CancellationToken::new()).await;
    let (t, _) = resultado(&e, "a1");
    assert!(
        t.contains("web (1)") && !t.contains("notas") && !t.contains("agente"),
        "{t}"
    );
    let (t, erro) = resultado(&e, "a2");
    assert!(!erro);
    assert!(
        t.contains("def eco(*, texto: str) -> Any:  # zylos.web.eco(...)"),
        "{t}"
    );
    let (t, erro) = resultado(&e, "a3");
    assert!(erro, "{t}");
}

/// Um modelo ajudante (por exemplo, da GhostCLI) que resume o que recebe.
struct Ajudante;

#[async_trait]
impl Cerebro for Ajudante {
    fn provedor(&self) -> &str {
        "ghostcli"
    }
    fn modelo(&self) -> &str {
        "zai-org/GLM-5.3-Flash"
    }
    async fn pensar(
        &self,
        sistema: &str,
        m: &[Mensagem],
        f: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        assert!(f.is_empty(), "o ajudante não recebe ferramentas");
        let Mensagem::Usuario { partes } = &m[0] else {
            panic!("sem pergunta")
        };
        let p = match &partes[0] {
            Parte::Texto { texto } => texto.clone(),
            _ => panic!("sem texto"),
        };
        Ok(RespostaConversa {
            partes: vec![Parte::texto(format!("{sistema}:{}", p.to_uppercase()))],
            chamadas: vec![],
            motivo_parada: MotivoParada::Fim,
            uso: Some(UsoConversa {
                entrada: 100,
                saida: 10,
                ..Default::default()
            }),
        })
    }
}

/// US$ 0,001 por pergunta do ajudante; o cérebro principal sai de graça.
struct Precos;

impl Precificador for Precos {
    fn custo_usd(&self, provedor: &str, _: &str, _: &UsoConversa) -> Option<f64> {
        (provedor == "ghostcli").then_some(0.001)
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn ghostcli_de_dentro_do_programa_com_gasto_na_execucao() {
    let (r, _) = registro();
    let codigo = r#"
const rs = await Promise.all(["a", "b", "c"].map(prompt =>
  zylos.modelo.perguntar({ prompt, sistema: "resuma" })));
return rs.join(",");
"#;
    let pasta = tempfile::tempdir().unwrap();
    let a = Agente::novo(
        roteiro(vec![programa("javascript", codigo), texto("ok")]),
        r,
    )
    .com_pasta_fixa(pasta.path())
    .com_precificador(Arc::new(Precos))
    .com_ajudantes(vec![ajudantes::Ajudante {
        alvo: "ghostcli/zai-org/GLM-5.3-Flash".into(),
        cerebro: Arc::new(Ajudante),
    }])
    .com_programas(Arc::new(zylos_ferramentas::codigo::ProgramasWasm::novo(
        zylos_sandbox::executor_wasm::OpcoesWasm::em(pasta_runtimes()),
    )));
    let desc = &a
        .ferramentas()
        .perfil("programa.executar")
        .unwrap()
        .descricao;
    assert!(desc.contains("modelo (1)"), "{desc}");
    let e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    let (t, erro) = resultado(&e, "p1");
    assert!(!erro, "{t}");
    assert!(t.contains("resuma:A,resuma:B,resuma:C"), "{t}");
    assert_eq!(passos_filhos(&e).len(), 3);
    assert_eq!(e.gasto.tokens_entrada, 300);
    assert_eq!(e.gasto.tokens_saida, 30);
    let custo = e.gasto.custo_usd.unwrap();
    assert!((custo - 0.003).abs() < 1e-9, "{custo}");
}

#[tokio::test]
async fn ghostcli_direto_e_modelo_nao_liberado() {
    let (r, _) = registro();
    let perguntar = |id: &str, a: Value| RespostaConversa {
        partes: vec![],
        chamadas: vec![ChamadaFerramenta {
            id: id.into(),
            nome: ajudantes::PERGUNTAR.into(),
            argumentos: a,
        }],
        motivo_parada: MotivoParada::Ferramenta,
        uso: Some(UsoConversa::default()),
    };
    let a = Agente::novo(
        roteiro(vec![
            perguntar("q1", json!({"prompt": "oi"})),
            perguntar("q2", json!({"prompt": "oi", "modelo": "openai/gpt-x"})),
            texto("ok"),
        ]),
        r,
    )
    .com_precificador(Arc::new(Precos))
    .com_ajudantes(vec![ajudantes::Ajudante {
        alvo: "ghostcli/zai-org/GLM-5.3-Flash".into(),
        cerebro: Arc::new(Ajudante),
    }]);
    let e = a.executar(pedido(), CancellationToken::new()).await;
    let (t, erro) = resultado(&e, "q1");
    assert!(!erro && t.contains(":OI"), "{t}");
    let (_, erro) = resultado(&e, "q2");
    assert!(erro, "modelo fora de [modelos] ajudantes é recusado");
    assert_eq!(e.gasto.tokens_entrada, 100);
    assert!((e.gasto.custo_usd.unwrap() - 0.001).abs() < 1e-9);
}

/// Delegador de teste: cada filha "custa" 0,5, leva 100 ms e responde a tarefa.
struct DelegadorFalso {
    pedidos: Mutex<Vec<subagentes::PedidoDelegacao>>,
    ativos: std::sync::atomic::AtomicUsize,
    pico: std::sync::atomic::AtomicUsize,
}

#[async_trait]
impl subagentes::Delegador for DelegadorFalso {
    async fn iniciar(&self, p: subagentes::PedidoDelegacao) -> Result<String, String> {
        let mut l = self.pedidos.lock().unwrap();
        l.push(p.clone());
        Ok(format!("filha-{}-{}", l.len(), p.tarefa))
    }
    async fn esperar(&self, id: &str, _c: CancellationToken) -> subagentes::Delegado {
        use std::sync::atomic::Ordering;
        let n = self.ativos.fetch_add(1, Ordering::SeqCst) + 1;
        self.pico.fetch_max(n, Ordering::SeqCst);
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        self.ativos.fetch_sub(1, Ordering::SeqCst);
        let falha = id.ends_with("quebra");
        subagentes::Delegado {
            execucao_id: id.into(),
            estado: if falha {
                EstadoExecucao::Falhou
            } else {
                EstadoExecucao::Concluida
            },
            resposta: (!falha).then(|| format!("feito: {id}")),
            erro: falha.then(|| "deu ruim".to_string()),
            gasto: Gasto {
                custo_usd: Some(0.5),
                ..Default::default()
            },
            segundos_parado: 0.0,
            sem_testar: false,
            fontes_lidas: Vec::new(),
        }
    }
}

#[tokio::test]
async fn programa_abre_subagentes_em_paralelo_com_vagas_e_custo_no_pai() {
    let (r, _) = registro();
    let tarefas: Vec<Value> = (1..=6)
        .map(|i| json!({"nome": "agente.delegar", "args": {"tarefa": format!("parte{i}")}}))
        .chain([json!({"nome": "agente.delegar", "args": {"tarefa": "quebra"}})])
        .collect();
    let codigo = json!({ "paralelo": tarefas }).to_string();
    let d = Arc::new(DelegadorFalso {
        pedidos: Mutex::new(vec![]),
        ativos: Default::default(),
        pico: Default::default(),
    });
    let a = Agente::novo(
        roteiro(vec![programa("javascript", &codigo), texto("pronto")]),
        r,
    )
    .com_programas(Arc::new(ProgramasFalsos))
    .com_delegador(d.clone(), 0);
    let mut p = pedido();
    p.limites.max_custo_usd = Some(10.0);
    let e = a.executar(p, CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
    use std::sync::atomic::Ordering;
    // Rodaram juntas, mas no máximo 4 de cada vez.
    let pico = d.pico.load(Ordering::SeqCst);
    assert!((2..=4).contains(&pico), "pico {pico}");
    let pedidos = d.pedidos.lock().unwrap();
    assert_eq!(pedidos.len(), 7);
    assert!(pedidos
        .iter()
        .all(|p| p.profundidade == 1 && p.pai_id == e.id));
    // Cada filha recebe no máximo um quarto do que sobrava.
    assert!(
        pedidos
            .iter()
            .all(|p| p.limites.max_custo_usd.unwrap() <= 2.5 + 1e-9),
        "{:?}",
        pedidos
            .iter()
            .map(|p| p.limites.max_custo_usd)
            .collect::<Vec<_>>()
    );
    let (txt, erro) = resultado(&e, "p1");
    assert!(!erro, "{txt}");
    assert!(txt.contains("feito: filha-"), "{txt}");
    assert!(
        txt.contains("deu ruim"),
        "a filha que falha volta como erro: {txt}"
    );
    // Cada filha vira passo filho, com a execução e o custo na conta do pai.
    let filhos = passos_filhos(&e);
    assert_eq!(filhos.len(), 7);
    assert!(filhos
        .iter()
        .all(|p| p.detalhe["execucao_filha"].as_str().is_some()));
    let soma: f64 = filhos.iter().filter_map(|p| p.custo_usd).sum();
    assert!((soma - 3.5).abs() < 1e-9, "{soma}");
    assert!(e.gasto.custo_usd.unwrap() >= 3.5 - 1e-9);
}

#[tokio::test]
async fn programa_sem_delegador_nao_abre_subagente() {
    let (r, _) = registro();
    let codigo = json!([{"nome": "agente.delegar", "args": {"tarefa": "x"}}]).to_string();
    let a = Agente::novo(
        roteiro(vec![programa("javascript", &codigo), texto("ok")]),
        r,
    )
    .com_programas(Arc::new(ProgramasFalsos));
    let e = a.executar(pedido(), CancellationToken::new()).await;
    let (txt, _) = resultado(&e, "p1");
    assert!(
        txt.contains("agente.delegar não funciona dentro de um programa"),
        "{txt}"
    );
}

/// Grava as ferramentas que o modelo viu em cada volta.
struct Vigia {
    falas: Mutex<VecDeque<RespostaConversa>>,
    vistas: Mutex<Vec<Vec<String>>>,
}

#[async_trait]
impl Cerebro for Vigia {
    fn provedor(&self) -> &str {
        "falso"
    }
    fn modelo(&self) -> &str {
        "modelo-falso"
    }
    async fn pensar(
        &self,
        _: &str,
        _: &[Mensagem],
        ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        self.vistas
            .lock()
            .unwrap()
            .push(ferramentas.iter().map(|d| d.nome.clone()).collect());
        Ok(self
            .falas
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| texto("fim")))
    }
}

fn eco(texto: &str) -> RespostaConversa {
    RespostaConversa {
        partes: vec![],
        chamadas: vec![ChamadaFerramenta {
            id: "e1".into(),
            nome: "web.eco".into(),
            argumentos: json!({"texto": texto}),
        }],
        motivo_parada: MotivoParada::Ferramenta,
        uso: Some(UsoConversa::default()),
    }
}

/// F30, sob demanda: o programa fica fora da lista até a execução pedir (aqui, um resultado
/// grande) e, quando entra, o modelo é avisado uma vez.
#[tokio::test]
async fn programa_sob_demanda_so_aparece_quando_a_execucao_pede() {
    let (mut r, _) = registro();
    // Abaixo do carregamento preguiçoso (F25.2), que esconderia a categoria `programa`.
    r.remover_prefixo("notas.");
    let c = Arc::new(Vigia {
        falas: Mutex::new(vec![eco("pequeno"), eco(&"x".repeat(9_000)), texto("pronto")].into()),
        vistas: Mutex::new(vec![]),
    });
    let a = Agente::novo(c.clone(), r)
        .com_programas(Arc::new(ProgramasFalsos))
        .com_programa_sob_demanda(programa_sob_demanda::Gatilho::default());
    let e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.motivo_fim);
    let vistas = c.vistas.lock().unwrap().clone();
    // Com a economia de tokens (F25.2) o modelo vê o nome curto (`executar`).
    let tem = |i: usize| {
        vistas[i]
            .iter()
            .any(|n| n == "programa.executar" || n == "executar")
    };
    assert!(!tem(0), "antes de qualquer sinal, sem programa");
    assert!(!tem(1), "resultado pequeno não liga");
    assert!(
        tem(2),
        "depois do resultado grande, o programa aparece: {:?}",
        vistas[2]
    );
    let avisos = e
        .mensagens
        .iter()
        .filter(|m| {
            matches!(m, Mensagem::Usuario { partes }
            if matches!(partes.first(), Some(Parte::Texto { texto })
                if texto.starts_with(programa_sob_demanda::AVISO)))
        })
        .count();
    assert_eq!(avisos, 1);

    // Sem o sob demanda, o programa aparece desde a primeira volta (o modo `sempre`).
    let (mut r, _) = registro();
    r.remover_prefixo("notas.");
    let c = Arc::new(Vigia {
        falas: Mutex::new(vec![texto("pronto")].into()),
        vistas: Mutex::new(vec![]),
    });
    Agente::novo(c.clone(), r)
        .com_programas(Arc::new(ProgramasFalsos))
        .executar(pedido(), CancellationToken::new())
        .await;
    assert!(c.vistas.lock().unwrap()[0]
        .iter()
        .any(|n| n == "programa.executar" || n == "executar"));
}

/// Guarda as ferramentas que o modelo vê em cada volta.
struct Espia(Mutex<Vec<Vec<DefinicaoFerramenta>>>);

#[async_trait]
impl Cerebro for Espia {
    fn provedor(&self) -> &str {
        "falso"
    }
    fn modelo(&self) -> &str {
        "modelo-falso"
    }
    async fn pensar(
        &self,
        _: &str,
        _: &[Mensagem],
        defs: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        self.0.lock().unwrap().push(defs.to_vec());
        Ok(texto("fim"))
    }
}

/// Decisão do dono (2026-12-09): o code mode aparece desde a primeira volta, mesmo quando o
/// bot tem tantas ferramentas que as outras categorias ficam fechadas (F25.2).
#[tokio::test]
async fn com_muitas_ferramentas_o_programa_aparece_na_primeira_volta() {
    let (mut r, feitas) = registro();
    for i in 0..20 {
        r.registrar(Falsa {
            perfil: Perfil::novo(
                format!("loja.f{i:02}"),
                "falsa",
                json!({"type": "object"}),
                Efeito::Leitura,
            ),
            feitas: feitas.clone(),
        })
        .unwrap();
    }
    let espia = Arc::new(Espia(Mutex::new(Vec::new())));
    let a = Agente::novo(espia.clone(), r).com_programas(Arc::new(ProgramasFalsos));
    a.executar(pedido(), CancellationToken::new()).await;
    let vistas = espia.0.lock().unwrap()[0].clone();
    // No fio vai o nome curto (`executar`); a descrição prova que é a do code mode.
    for (curto, longo, descricao) in [
        ("executar", "programa.executar", "Roda um programa curto"),
        ("api", "programa.api", "Mostra as funções do módulo `zylos`"),
    ] {
        assert!(
            vistas
                .iter()
                .any(|d| (d.nome == curto || d.nome == longo)
                    && d.descricao.starts_with(descricao)),
            "{longo} não apareceu na primeira volta: {vistas:?}"
        );
    }
    assert!(
        !vistas.iter().any(|d| d.nome.ends_with("f00")),
        "as outras categorias continuam fechadas: {vistas:?}"
    );
}

/// Defeito 244: quem monta uma tela e lê a ferramenta por um programa só via o texto dela, e
/// `programa.api` mostrava o formato dela mesma como se fosse o da ferramenta procurada.
#[tokio::test]
async fn quem_monta_tela_ve_pelo_programa_os_campos_da_ferramenta() {
    let eco = r#"[{"nome": "web.eco", "args": {"texto": "a"}}, {"nome": "web.eco", "args": {"texto": "b", "itens": [{"nome": 1}]}}]"#;
    let campos = "Numa Query chega assim: {";
    for (antes, monta) in [("```openui\nroot = Tela([])\n```", true), ("oi", false)] {
        let mut api = programa("javascript", "");
        api.partes = vec![Parte::texto(antes)];
        api.chamadas[0].id = "a1".into();
        api.chamadas[0].nome = "programa.api".into();
        api.chamadas[0].argumentos = json!({"namespace": "web"});
        let (r, _) = registro();
        let e = Agente::novo(
            roteiro(vec![api, programa("javascript", eco), texto("ok")]),
            r,
        )
        .com_programas(Arc::new(ProgramasFalsos))
        .executar(pedido(), CancellationToken::new())
        .await;
        let (t, erro) = resultado(&e, "a1");
        assert!(!erro && t.contains("eco") && !t.contains(campos), "{t}");
        let (t, _) = resultado(&e, "p1");
        let vezes = t.matches(&format!("web.eco: {campos}")).count();
        assert_eq!(vezes, usize::from(monta), "{t}");
        // Vale a leitura que mostra mais campos, e não a primeira.
        assert_eq!(t.contains("itens: [{nome: "), monta, "{t}");
    }
}
