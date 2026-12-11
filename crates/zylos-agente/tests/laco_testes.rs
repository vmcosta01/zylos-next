//! Modo programador (F25.1l): o laço "testa, corrige, testa" antes de aceitar a resposta, e
//! o diff das edições na aprovação, com um cérebro de roteiro e testes falsos.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::*;
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro, Saida};
use zylos_pensar::bots::{SecaoAprovacao, SecaoProgramador};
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

fn chamar(id: &str, nome: &str, a: Value) -> RespostaConversa {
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

/// Testes falsos: passam quando `soma.py` tem `a + b`.
struct TestesFalsos(Perfil);

#[async_trait]
impl Ferramenta for TestesFalsos {
    fn perfil(&self) -> &Perfil {
        &self.0
    }
    async fn executar(&self, _a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let p = ctx.pasta_trabalho.as_ref().unwrap().join("soma.py");
        let t = std::fs::read_to_string(p).unwrap_or_default();
        let passou = t.contains("a + b");
        Ok(Saida::texto(if passou {
            "1 passed".to_string()
        } else {
            "FAILED test_soma: assert soma(2, 3) == 5".to_string()
        })
        .com_dados(json!({"passou": passou})))
    }
}

fn registro() -> Registro {
    let mut r = Registro::com_nativas();
    r.registrar_arc(Arc::new(TestesFalsos(Perfil::novo(
        "testes.falsos",
        "Roda os testes.",
        json!({"type": "object", "properties": {}, "additionalProperties": false}),
        Efeito::EscritaLocal,
    ))))
    .unwrap();
    r
}

fn pedido(aprovacao: SecaoAprovacao) -> PedidoExecucao {
    PedidoExecucao {
        bot: "dev".into(),
        sistema: "Você programa.".into(),
        tarefa: "Conserte soma.py".into(),
        historico: vec![],
        limites: Limites::default(),
        aprovacao,
        conversa_id: None,
        espaco_modo: Default::default(),
    }
}

fn escrever(id: &str, conteudo: &str) -> RespostaConversa {
    chamar(
        id,
        "arquivos.escrever",
        json!({"caminho": "soma.py", "conteudo": conteudo}),
    )
}

async fn rodar(c: Arc<Roteiro>, pasta: &std::path::Path, max: Option<u32>) -> Execucao {
    let a = Agente::novo(c, registro()).com_pasta_fixa(pasta);
    let mut e = Execucao::nova(pedido(SecaoAprovacao::default()));
    e.programador = Some(SecaoProgramador {
        testar: Some("testes.falsos".into()),
        max_rodadas: max,
        revisar_edicoes: false,
        ..Default::default()
    });
    a.executar_existente(&mut e, CancellationToken::new()).await;
    e
}

fn passos_de_teste(e: &Execucao) -> Vec<bool> {
    e.passos
        .iter()
        .filter(|p| p.detalhe["nome"] == "testes.falsos")
        .map(|p| p.detalhe["passou"].as_bool().unwrap())
        .collect()
}

#[tokio::test]
async fn testa_corrige_e_testa_antes_de_aceitar() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        d.path().join("soma.py"),
        "def soma(a, b):\n    return a - b\n",
    )
    .unwrap();
    let c = roteiro(vec![
        escrever("e1", "def soma(a, b):\n    return a * b\n"),
        texto("Pronto, consertei."),
        escrever("e2", "def soma(a, b):\n    return a + b\n"),
        texto("Agora sim."),
    ]);
    let e = rodar(c.clone(), d.path(), None).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
    assert_eq!(e.resposta.as_deref(), Some("Agora sim."));
    // O agente rodou os testes sozinho duas vezes: falhou e depois passou.
    assert_eq!(passos_de_teste(&e), vec![false, true]);
    assert_eq!(e.laco_testes.rodadas, 2);
    assert!(!e.laco_testes.pendente);
    // O modelo viu a falha e o pedido para corrigir.
    let vistos = c.vistos.lock().unwrap();
    let terceira = &vistos[2];
    let ultima = serde_json::to_string(terceira.last().unwrap()).unwrap();
    assert!(ultima.contains("os testes falharam"), "{ultima}");
    assert!(
        serde_json::to_string(terceira)
            .unwrap()
            .contains("FAILED test_soma"),
        "a falha precisa estar no histórico"
    );
    // Cada edição deixou o diff no passo.
    let diff = e
        .passos
        .iter()
        .find(|p| p.detalhe["id_chamada"] == "e2")
        .unwrap()
        .detalhe["diff"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(
        diff.contains("-    return a * b\n+    return a + b\n"),
        "{diff}"
    );
}

#[tokio::test]
async fn sem_edicao_nao_testa_e_para_no_limite() {
    // Só texto: nada para testar.
    let d = tempfile::tempdir().unwrap();
    let e = rodar(roteiro(vec![texto("Nada a fazer.")]), d.path(), None).await;
    assert_eq!(e.resposta.as_deref(), Some("Nada a fazer."));
    assert!(passos_de_teste(&e).is_empty());

    // Sempre errado: depois de 2 rodadas aceita a resposta.
    let d = tempfile::tempdir().unwrap();
    let c = roteiro(vec![
        escrever("e1", "return a * b\n"),
        texto("Feito."),
        escrever("e2", "return a / b\n"),
        texto("Feito de novo."),
        escrever("e3", "return b - a\n"),
        texto("Desisto."),
    ]);
    let e = rodar(c, d.path(), Some(2)).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    assert_eq!(passos_de_teste(&e), vec![false, false]);
    assert_eq!(e.resposta.as_deref(), Some("Desisto."));
}

#[tokio::test]
async fn modelo_que_testa_sozinho_nao_repete() {
    let d = tempfile::tempdir().unwrap();
    let c = roteiro(vec![
        escrever("e1", "return a + b\n"),
        chamar("t1", "testes.falsos", json!({})),
        texto("Testei e passou."),
    ]);
    let e = rodar(c, d.path(), None).await;
    assert_eq!(e.resposta.as_deref(), Some("Testei e passou."));
    assert_eq!(passos_de_teste(&e), vec![true]);
    assert_eq!(e.laco_testes.rodadas, 0);
}

#[tokio::test]
async fn revisao_mostra_o_diff_antes_de_gravar() {
    let d = tempfile::tempdir().unwrap();
    let original = "def soma(a, b):\n    return a - b\n";
    std::fs::write(d.path().join("soma.py"), original).unwrap();
    let c = roteiro(vec![
        chamar(
            "ed",
            "arquivos.editar",
            json!({"caminho": "soma.py", "antigo": "a - b", "novo": "a + b"}),
        ),
        texto("Editei."),
    ]);
    let a = Agente::novo(c, registro()).com_pasta_fixa(d.path());
    let e = a
        .executar(
            pedido(SecaoAprovacao {
                sempre: vec!["arquivos.editar".into()],
                ..Default::default()
            }),
            CancellationToken::new(),
        )
        .await;
    assert_eq!(e.estado, EstadoExecucao::AguardandoAprovacao);
    let previa = e.previas.get("ed").expect("prévia do diff");
    assert!(
        previa.contains("-    return a - b\n+    return a + b\n"),
        "{previa}"
    );
    // Nada mudou no disco antes da aprovação.
    assert_eq!(
        std::fs::read_to_string(d.path().join("soma.py")).unwrap(),
        original
    );
}

#[tokio::test]
async fn teste_do_laco_respeita_a_aprovacao() {
    let d = tempfile::tempdir().unwrap();
    let c = roteiro(vec![escrever("e1", "return a * b\n"), texto("Pronto.")]);
    let a = Agente::novo(c, registro()).com_pasta_fixa(d.path());
    let mut e = Execucao::nova(pedido(SecaoAprovacao {
        sempre: vec!["testes.falsos".into()],
        ..Default::default()
    }));
    e.programador = Some(SecaoProgramador {
        testar: Some("testes.falsos".into()),
        max_rodadas: None,
        revisar_edicoes: false,
        ..Default::default()
    });
    a.executar_existente(&mut e, CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::AguardandoAprovacao);
    assert_eq!(e.pendentes.len(), 1);
    assert_eq!(e.pendentes[0].nome, "testes.falsos");
    assert!(
        passos_de_teste(&e).is_empty(),
        "não pode rodar antes da aprovação"
    );
}
