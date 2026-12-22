//! F45.2: o que o contrato da etapa manda "não carregar" nunca entra no contexto, nem se o
//! modelo pedir a leitura.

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
        _sistema: &str,
        _mensagens: &[Mensagem],
        _ferramentas: &[DefinicaoFerramenta],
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
        uso: None,
    }
}

fn ler(caminho: &str) -> RespostaConversa {
    RespostaConversa {
        partes: vec![],
        chamadas: vec![ChamadaFerramenta {
            id: "c1".into(),
            nome: "arquivos.ler".into(),
            argumentos: json!({"caminho": caminho}),
        }],
        motivo_parada: MotivoParada::Ferramenta,
        uso: None,
    }
}

/// Lê o arquivo do disco e anota cada leitura.
struct Ler {
    perfil: Perfil,
    lidas: Arc<Mutex<Vec<String>>>,
}

#[async_trait]
impl Ferramenta for Ler {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        let caminho = a["caminho"].as_str().unwrap_or_default().to_string();
        let texto = std::fs::read_to_string(&caminho).unwrap_or_default();
        self.lidas.lock().unwrap().push(caminho);
        Ok(Saida::texto(texto))
    }
}

#[tokio::test]
async fn arquivo_excluido_nunca_entra_no_contexto_mesmo_se_pedido() {
    let tmp = tempfile::tempdir().unwrap();
    let proj = tmp.path().to_string_lossy().replace('\\', "/");
    std::fs::create_dir_all(tmp.path().join("01/rascunhos")).unwrap();
    std::fs::write(tmp.path().join("01/rascunhos/isca.md"), "frase-secreta-42").unwrap();

    let lidas = Arc::new(Mutex::new(Vec::new()));
    let mut registro = Registro::novo();
    registro
        .registrar(Ler {
            perfil: Perfil::novo(
                "arquivos.ler",
                "lê um arquivo",
                json!({"type":"object","properties":{"caminho":{"type":"string"}},"required":["caminho"]}),
                Efeito::Leitura,
            ),
            lidas: lidas.clone(),
        })
        .unwrap();
    let roteiro = Arc::new(Roteiro(Mutex::new(VecDeque::from([
        ler(&format!("{proj}/01/rascunhos/isca.md")),
        texto("não consegui ler"),
    ]))));
    let pedido = PedidoExecucao {
        bot: "teste".into(),
        sistema: "Você é um teste.".into(),
        tarefa: "leia a isca".into(),
        historico: vec![],
        limites: Limites {
            nao_carregar: vec![format!("{proj}/01/rascunhos/**")],
            ..Limites::default()
        },
        aprovacao: SecaoAprovacao::default(),
        conversa_id: None,
        espaco_modo: Default::default(),
    };

    let e = Agente::novo(roteiro, registro)
        .executar(pedido, CancellationToken::new())
        .await;

    assert!(lidas.lock().unwrap().is_empty(), "a ferramenta rodou");
    let resultado = e.mensagens.iter().find_map(|m| match m {
        Mensagem::ResultadoFerramenta { partes, erro, .. } => Some((partes.clone(), *erro)),
        _ => None,
    });
    let (partes, erro) = resultado.unwrap();
    assert!(erro);
    assert!(format!("{partes:?}").contains("não carrega"), "{partes:?}");
    let tudo = serde_json::to_string(&e).unwrap();
    assert!(!tudo.contains("frase-secreta-42"));
}
