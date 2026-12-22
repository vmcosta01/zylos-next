//! Ganchos do ciclo de vida (F25.1h): antes e depois de ferramenta e ao concluir, com um
//! cérebro de roteiro e uma verificação falsa.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::*;
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro, Saida};
use zylos_pensar::bots::{Gancho, QuandoGancho, SecaoAprovacao};
use zylos_pensar::conversa::{
    ChamadaFerramenta, DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa,
};
use zylos_pensar::linguas::ErroProvedor;

struct Roteiro {
    respostas: Mutex<VecDeque<RespostaConversa>>,
    vistos: Mutex<Vec<Vec<Mensagem>>>,
}

#[async_trait]
impl Cerebro for Roteiro {
    fn provedor(&self) -> &str {
        "falso"
    }
    fn modelo(&self) -> &str {
        "m"
    }
    async fn pensar(
        &self,
        _s: &str,
        m: &[Mensagem],
        _f: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        self.vistos.lock().unwrap().push(m.to_vec());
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
        vistos: Mutex::default(),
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

fn escrever(id: &str, conteudo: &str) -> RespostaConversa {
    RespostaConversa {
        partes: vec![],
        chamadas: vec![ChamadaFerramenta {
            id: id.into(),
            nome: "arquivos.escrever".into(),
            argumentos: json!({"caminho": "soma.py", "conteudo": conteudo}),
        }],
        motivo_parada: MotivoParada::Ferramenta,
        uso: None,
    }
}

/// Verificação falsa: passa quando `soma.py` tem `a + b`; guarda os argumentos recebidos.
struct Verificar(Perfil, Arc<Mutex<Vec<Value>>>);

#[async_trait]
impl Ferramenta for Verificar {
    fn perfil(&self) -> &Perfil {
        &self.0
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        self.1.lock().unwrap().push(a);
        let p = ctx.pasta_trabalho.as_ref().unwrap().join("soma.py");
        let passou = std::fs::read_to_string(p)
            .unwrap_or_default()
            .contains("a + b");
        Ok(Saida::texto(if passou {
            "verificação ok"
        } else {
            "lint: soma.py não soma"
        })
        .com_dados(json!({"passou": passou})))
    }
}

fn agente(c: Arc<Roteiro>, pasta: &std::path::Path) -> (Agente, Arc<Mutex<Vec<Value>>>) {
    let vistos = Arc::new(Mutex::new(Vec::new()));
    let mut r = Registro::com_nativas();
    r.registrar_arc(Arc::new(Verificar(
        Perfil::novo(
            "verificar.falso",
            "Confere o código.",
            json!({"type": "object", "properties": {"motivo": {"type": "string"}}}),
            Efeito::Leitura,
        ),
        vistos.clone(),
    )))
    .unwrap();
    (Agente::novo(c, r).com_pasta_fixa(pasta), vistos)
}

fn execucao(ganchos: Vec<Gancho>) -> Execucao {
    let mut e = Execucao::nova(PedidoExecucao {
        bot: "dev".into(),
        sistema: "Você programa.".into(),
        tarefa: "Conserte soma.py".into(),
        historico: vec![],
        limites: Limites::default(),
        aprovacao: SecaoAprovacao::default(),
        conversa_id: None,
        espaco_modo: Default::default(),
    });
    e.ganchos = ganchos;
    e
}

fn gancho(quando: QuandoGancho, ferramentas: &[&str], bloquear: bool) -> Gancho {
    Gancho {
        quando,
        ferramentas: ferramentas.iter().map(|s| s.to_string()).collect(),
        executar: Some("verificar.falso".into()),
        argumentos: Some(json!({"motivo": "depois de {{ferramenta}}"})),
        aviso: None,
        bloquear,
    }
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
async fn depois_da_ferramenta_a_falha_volta_como_erro() {
    let d = tempfile::tempdir().unwrap();
    let c = roteiro(vec![
        escrever("e1", "def soma(a, b):\n    return a - b\n"),
        escrever("e2", "def soma(a, b):\n    return a + b\n"),
        texto("Pronto."),
    ]);
    let (a, vistos) = agente(c, d.path());
    let mut e = execucao(vec![gancho(
        QuandoGancho::DepoisFerramenta,
        &["arquivos.*"],
        true,
    )]);
    a.executar_existente(&mut e, CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
    let r = resultados(&e);
    assert_eq!(r.len(), 2);
    assert!(r[0].1 && r[0].0.contains("lint: soma.py não soma"), "{r:?}");
    assert!(!r[1].1 && !r[1].0.contains("gancho"), "{r:?}");
    // O argumento do gancho recebeu o nome da chamada; o passo registra o gancho.
    assert_eq!(
        vistos.lock().unwrap()[0]["motivo"],
        "depois de arquivos.escrever"
    );
    let p = e
        .passos
        .iter()
        .find(|p| p.detalhe["nome"] == "arquivos.escrever")
        .unwrap();
    assert_eq!(p.detalhe["ganchos"][0]["executar"], "verificar.falso");
    assert_eq!(p.detalhe["ganchos"][0]["falhou"], true);
}

#[tokio::test]
async fn antes_da_ferramenta_um_aviso_que_bloqueia_impede_a_chamada() {
    let d = tempfile::tempdir().unwrap();
    let c = roteiro(vec![
        escrever("e1", "def soma(a, b):\n    return a + b\n"),
        texto("Entendi, não vou escrever."),
    ]);
    let (a, vistos) = agente(c, d.path());
    let mut e = execucao(vec![Gancho {
        quando: QuandoGancho::AntesFerramenta,
        ferramentas: vec!["arquivos.escrever".into()],
        executar: None,
        argumentos: None,
        aviso: Some("Este bot só lê; peça a outro para escrever.".into()),
        bloquear: true,
    }]);
    a.executar_existente(&mut e, CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    assert!(
        !d.path().join("soma.py").exists(),
        "a escrita não podia rodar"
    );
    let r = resultados(&e);
    assert!(r[0].1 && r[0].0.contains("só lê"), "{r:?}");
    assert!(vistos.lock().unwrap().is_empty());

    // Gancho que chama ferramenta que o bot não tem falha (e, bloqueando, barra).
    let c = roteiro(vec![escrever("e1", "x"), texto("ok")]);
    let (a, _) = agente(c, d.path());
    let mut g = gancho(QuandoGancho::AntesFerramenta, &[], true);
    g.executar = Some("nao.existe".into());
    let mut e = execucao(vec![g]);
    a.executar_existente(&mut e, CancellationToken::new()).await;
    let r = resultados(&e);
    assert!(r[0].1 && r[0].0.contains("que este bot não tem"), "{r:?}");

    // Gancho não pula a aprovação: ferramenta que pede aprovação não roda pelo gancho.
    let c = roteiro(vec![escrever("e1", "x"), texto("ok")]);
    let (a, vistos) = agente(c, d.path());
    let mut e = execucao(vec![gancho(QuandoGancho::DepoisFerramenta, &[], true)]);
    e.aprovacao.sempre = vec!["verificar.falso".into()];
    a.executar_existente(&mut e, CancellationToken::new()).await;
    let r = resultados(&e);
    assert!(r[0].1 && r[0].0.contains("pede aprovação"), "{r:?}");
    assert!(vistos.lock().unwrap().is_empty());
}

#[tokio::test]
async fn ao_concluir_devolve_a_resposta_ate_a_verificacao_passar() {
    let d = tempfile::tempdir().unwrap();
    let c = roteiro(vec![
        escrever("e1", "def soma(a, b):\n    return a - b\n"),
        texto("Terminei."),
        escrever("e2", "def soma(a, b):\n    return a + b\n"),
        texto("Agora sim."),
    ]);
    let (a, vistos) = agente(c.clone(), d.path());
    let mut g = gancho(QuandoGancho::AoConcluir, &[], true);
    g.argumentos = Some(json!({"motivo": "{{resposta}}"}));
    let mut e = execucao(vec![g]);
    a.executar_existente(&mut e, CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
    assert_eq!(e.resposta.as_deref(), Some("Agora sim."));
    assert_eq!(e.rodadas_ganchos, 1);
    let v = vistos.lock().unwrap();
    assert_eq!(v.len(), 2);
    assert_eq!(v[0]["motivo"], "Terminei.");
    // O modelo viu o pedido de correção com a saída do gancho.
    let m = c.vistos.lock().unwrap();
    let pedido = serde_json::to_string(m[2].last().unwrap()).unwrap();
    assert!(
        pedido.contains("ganchos de conclusão") && pedido.contains("não soma"),
        "{pedido}"
    );
    let passos: Vec<_> = e
        .passos
        .iter()
        .filter(|p| p.detalhe["gancho"] == "ao_concluir")
        .map(|p| p.detalhe["erro"].as_bool().unwrap())
        .collect();
    assert_eq!(passos, vec![true, false]);
}

fn pagina(id: &str, html: &str) -> RespostaConversa {
    RespostaConversa {
        partes: vec![],
        chamadas: vec![ChamadaFerramenta {
            id: id.into(),
            nome: "arquivos.escrever".into(),
            argumentos: json!({"caminho": "site/index.html", "conteudo": html}),
        }],
        motivo_parada: MotivoParada::Ferramenta,
        uso: None,
    }
}

/// F25.1n: o `design.conferir` (piso do Hallmark em Rust) como gancho de conclusão: a página
/// com gradiente roxo-azul e sem `viewport` volta para o modelo; a corrigida passa.
#[tokio::test]
async fn design_conferir_como_gancho_barra_a_pagina_com_vicio() {
    let d = tempfile::tempdir().unwrap();
    let ruim = "<!doctype html><html><head><style>.hero { background: linear-gradient(90deg, #7c3aed, #3b82f6); }</style></head><body><h1>Oi</h1></body></html>";
    let boa = "<!doctype html><html lang=\"pt\"><head><meta name=\"viewport\" content=\"width=device-width\"><style>:root { --fundo: #f4efe6; } .hero { background: var(--fundo); }</style></head><body><h1>Oi</h1></body></html>";
    let c = roteiro(vec![
        pagina("p1", ruim),
        texto("Página pronta."),
        pagina("p2", boa),
        texto("Página corrigida."),
    ]);
    let (a, _) = agente(c.clone(), d.path());
    let g = Gancho {
        quando: QuandoGancho::AoConcluir,
        ferramentas: vec![],
        executar: Some("design.conferir".into()),
        argumentos: Some(json!({"caminho": "site"})),
        aviso: None,
        bloquear: true,
    };
    let mut e = execucao(vec![g]);
    a.executar_existente(&mut e, CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
    assert_eq!(e.resposta.as_deref(), Some("Página corrigida."));
    let m = c.vistos.lock().unwrap();
    let pedido = serde_json::to_string(m[2].last().unwrap()).unwrap();
    assert!(
        pedido.contains("gradiente-roxo-azul") && pedido.contains("sem-viewport"),
        "{pedido}"
    );
}
