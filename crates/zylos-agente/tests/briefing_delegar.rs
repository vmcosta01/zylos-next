//! F65.6: `agente.delegar` com briefing incompleto é recusado antes de a filha nascer; com
//! briefing completo e `ZYLOS_BRIEFING=1`, o supervisor roda o "pronto quando" de novo no fim
//! e vê se passou.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::*;
use zylos_ferramentas::Registro;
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
            .unwrap_or(RespostaConversa {
                partes: vec![Parte::texto("fim")],
                chamadas: vec![],
                motivo_parada: MotivoParada::Fim,
                uso: Some(UsoConversa::default()),
            }))
    }
}

fn delegar(id: &str, briefing: Value) -> RespostaConversa {
    RespostaConversa {
        partes: vec![],
        chamadas: vec![ChamadaFerramenta {
            id: id.into(),
            nome: "agente.delegar".into(),
            argumentos: json!({"tarefa": "ajuste o arquivo", "briefing": briefing}),
        }],
        motivo_parada: MotivoParada::Ferramenta,
        uso: Some(UsoConversa::default()),
    }
}

/// A filha escreve o que a tarefa manda em `saida.txt` da pasta do pai.
struct Filha {
    pasta: std::path::PathBuf,
    conteudo: &'static str,
    pedidos: Mutex<Vec<subagentes::PedidoDelegacao>>,
}

#[async_trait]
impl subagentes::Delegador for Filha {
    async fn iniciar(&self, p: subagentes::PedidoDelegacao) -> Result<String, String> {
        std::fs::write(self.pasta.join("saida.txt"), self.conteudo).unwrap();
        let mut l = self.pedidos.lock().unwrap();
        l.push(p);
        Ok(format!("filha-{}", l.len()))
    }
    async fn esperar(&self, id: &str, _: CancellationToken) -> subagentes::Delegado {
        subagentes::Delegado {
            execucao_id: id.into(),
            estado: EstadoExecucao::Concluida,
            resposta: Some("feito, está pronto".into()),
            erro: None,
            gasto: Gasto::default(),
            segundos_parado: 0.0,
            sem_testar: false,
            fontes_lidas: Vec::new(),
        }
    }
}

fn resultado(e: &Execucao, id: &str) -> String {
    e.mensagens
        .iter()
        .find_map(|m| match m {
            Mensagem::ResultadoFerramenta {
                id_chamada, partes, ..
            } if id_chamada == id => Some(format!("{partes:?}")),
            _ => None,
        })
        .unwrap()
}

fn completo() -> Value {
    json!({
        "estado_inicial": "saida.txt não existe ainda na pasta",
        "estado_alvo": "saida.txt existe e contém a palavra pronto",
        "arquivos": ["saida.txt"],
        "pronto_quando": "verify: grep -q pronto saida.txt"
    })
}

async fn rodar(roteiro: Vec<RespostaConversa>, conteudo: &'static str) -> (Execucao, Arc<Filha>) {
    let d = tempfile::tempdir().unwrap().keep();
    let filha = Arc::new(Filha {
        pasta: d.clone(),
        conteudo,
        pedidos: Mutex::new(vec![]),
    });
    let a = Agente::novo(
        Arc::new(Roteiro(Mutex::new(roteiro.into()))),
        Registro::com_embutidas(),
    )
    .com_pasta_fixa(&d)
    .com_delegador(filha.clone(), 0);
    let p = PedidoExecucao {
        bot: "teste".into(),
        sistema: "s".into(),
        tarefa: "divida".into(),
        historico: vec![],
        limites: Limites::default(),
        aprovacao: SecaoAprovacao::default(),
        conversa_id: None,
        espaco_modo: Default::default(),
    };
    (a.executar(p, CancellationToken::new()).await, filha)
}

#[tokio::test]
async fn quatro_briefings_incompletos_sao_recusados_sem_filha() {
    let mut faltando = Vec::new();
    for (campo, valor) in [
        ("estado_inicial", json!("tbd")),
        ("estado_alvo", json!("")),
        ("arquivos", json!([])),
        ("pronto_quando", json!("quando estiver bom")),
    ] {
        let mut b = completo();
        b[campo] = valor;
        faltando.push((campo, b));
    }
    let roteiro = faltando
        .iter()
        .enumerate()
        .map(|(i, (_, b))| delegar(&format!("d{i}"), b.clone()))
        .collect();
    let (e, filha) = rodar(roteiro, "pronto").await;
    for (i, (campo, _)) in faltando.iter().enumerate() {
        let t = resultado(&e, &format!("d{i}"));
        assert!(
            t.contains("briefing incompleto") && t.contains(campo),
            "{campo}: {t}"
        );
    }
    assert!(
        filha.pedidos.lock().unwrap().is_empty(),
        "nenhuma filha nasceu"
    );
}

#[cfg(unix)]
#[tokio::test]
async fn pronto_quando_roda_de_novo_no_fim() {
    // O operador liga a conferência (rodar o comando escolhido pelo modelo).
    std::env::set_var("ZYLOS_BRIEFING", "1");
    // A filha diz "pronto" e é verdade.
    let (e, filha) = rodar(vec![delegar("ok", completo())], "pronto\n").await;
    let t = resultado(&e, "ok");
    assert!(t.contains("conferido pelo supervisor"), "{t}");
    let tarefa = filha.pedidos.lock().unwrap()[0].tarefa.clone();
    assert!(
        tarefa.contains("grep -q pronto saida.txt"),
        "a filha recebe o briefing: {tarefa}"
    );

    // A filha diz "pronto" e não é: a conferência pega.
    let (e, _) = rodar(vec![delegar("meia", completo())], "pela metade\n").await;
    let t = resultado(&e, "meia");
    assert!(t.contains("NÃO passou"), "{t}");
}
