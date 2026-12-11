//! F29 D3: modo cuidadoso no laço, com modelo falso e ferramentas `mobile.*` falsas.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::*;
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro, Saida};
use zylos_pensar::bots::{ModoMobile, SecaoAprovacao};
use zylos_pensar::conversa::{
    ChamadaFerramenta, DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa,
};
use zylos_pensar::linguas::ErroProvedor;

/// Modelo falso que responde conforme um roteiro e guarda o que viu.
#[derive(Default)]
struct Roteiro {
    respostas: Mutex<VecDeque<RespostaConversa>>,
    vistos: Mutex<Vec<Vec<Mensagem>>>,
}

impl Roteiro {
    fn com(respostas: Vec<RespostaConversa>) -> Arc<Self> {
        Arc::new(Roteiro {
            respostas: Mutex::new(respostas.into()),
            ..Default::default()
        })
    }
    fn vistos(&self) -> Vec<Vec<Mensagem>> {
        self.vistos.lock().unwrap().clone()
    }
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
        _sistema: &str,
        m: &[Mensagem],
        _f: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        self.vistos.lock().unwrap().push(m.to_vec());
        Ok(self
            .respostas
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

fn chamadas(cs: &[(&str, &str, Value)]) -> RespostaConversa {
    RespostaConversa {
        partes: vec![],
        chamadas: cs
            .iter()
            .map(|(id, nome, args)| ChamadaFerramenta {
                id: (*id).into(),
                nome: (*nome).into(),
                argumentos: args.clone(),
            })
            .collect(),
        motivo_parada: MotivoParada::Ferramenta,
        uso: None,
    }
}

fn pedido(t: &str) -> PedidoExecucao {
    PedidoExecucao {
        bot: "teste".into(),
        sistema: "Você é um teste.".into(),
        tarefa: t.into(),
        historico: vec![],
        limites: Limites::default(),
        aprovacao: SecaoAprovacao::default(),
        conversa_id: None,
        espaco_modo: Default::default(),
    }
}

/// Ferramenta falsa que devolve sempre o mesmo texto.
struct Fixa {
    perfil: Perfil,
    saida: &'static str,
}

#[async_trait]
impl Ferramenta for Fixa {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, _a: Value, _c: &Contexto) -> Result<Saida, ErroFerramenta> {
        Ok(Saida::texto(self.saida))
    }
}

fn registro() -> Registro {
    let mut r = Registro::com_embutidas();
    r.registrar(Fixa {
        perfil: Perfil::novo(
            "mobile.tela",
            "lê a tela",
            json!({"type": "object"}),
            Efeito::Leitura,
        ),
        saida: "tela: botão Enviar",
    })
    .unwrap();
    // Leitura só no teste: o modo cuidadoso olha o nome, e assim não pausa por aprovação.
    r.registrar(Fixa {
        perfil: Perfil::novo(
            "mobile.tocar",
            "toca num elemento",
            json!({"type": "object", "properties": {"alvo": {"type": "string"}}}),
            Efeito::Leitura,
        ),
        saida: "Toquei em Enviar pela árvore. Depois: tela não mudou.",
    })
    .unwrap();
    r
}

/// Texto das mensagens da pessoa e dos resultados de ferramenta.
fn texto_de(mensagens: &[Mensagem]) -> String {
    mensagens
        .iter()
        .flat_map(|m| match m {
            Mensagem::Usuario { partes } | Mensagem::ResultadoFerramenta { partes, .. } => {
                partes.as_slice()
            }
            _ => &[],
        })
        .filter_map(|p| match p {
            Parte::Texto { texto } => Some(texto.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn agente(principal: Arc<Roteiro>, modo: ModoMobile, verificador: Arc<Roteiro>) -> Agente {
    Agente::novo(principal, registro()).com_modo_mobile(
        modo,
        Arc::new(cuidadoso::VerificadorModelo::novo(verificador)),
    )
}

fn olhar_e_tocar() -> Arc<Roteiro> {
    Roteiro::com(vec![
        chamadas(&[("a1", "mobile.tela", json!({}))]),
        chamadas(&[("a2", "mobile.tocar", json!({"alvo": "Enviar"}))]),
        texto("pronto"),
    ])
}

#[tokio::test]
async fn modo_rapido_nao_chama_o_verificador() {
    let principal = olhar_e_tocar();
    let verificador = Roteiro::com(vec![texto(r#"{"veredito":"OK"}"#)]);
    let a = agente(principal, ModoMobile::Rapido, verificador.clone());
    let e = a
        .executar(pedido("toque em Enviar"), CancellationToken::new())
        .await;
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    assert!(verificador.vistos().is_empty());
    assert!(!texto_de(&e.mensagens).contains("Verificador (modo cuidadoso)"));
}

#[tokio::test]
async fn modo_cuidadoso_chama_e_o_veredito_entra_na_conversa() {
    let principal = olhar_e_tocar();
    let verificador = Roteiro::com(vec![texto(
        r#"{"veredito":"REPETIR","motivo":"o botão continua lá"}"#,
    )]);
    let a = agente(
        principal.clone(),
        ModoMobile::Cuidadoso,
        verificador.clone(),
    );
    let e = a
        .executar(pedido("toque em Enviar"), CancellationToken::new())
        .await;
    assert_eq!(e.estado, EstadoExecucao::Concluida);

    // Uma vez só: no tocar, não no tela.
    let vistos = verificador.vistos();
    assert_eq!(vistos.len(), 1);
    let p = texto_de(&vistos[0]);
    assert!(p.contains("TELA ANTES:\ntela: botão Enviar"), "{p}");
    assert!(p.contains("TELA DEPOIS:\ntela: botão Enviar"), "{p}");
    assert!(p.contains("mobile.tocar"));

    // A terceira chamada ao modelo principal já vê o veredito junto do resultado.
    let terceira = texto_de(&principal.vistos()[2]);
    assert!(terceira.contains("Verificador (modo cuidadoso): REPETIR. o botão continua lá"));

    assert!(e.passos.iter().any(|p| {
        p.detalhe["verificador_acao"]["veredito"] == json!("REPETIR")
            && p.detalhe["verificador_acao"]["quem"] == json!("verificador_acao:falso/modelo-falso")
    }));
}

#[tokio::test]
async fn cuidadoso_ignora_outras_ferramentas() {
    let principal = Roteiro::com(vec![
        chamadas(&[("a1", "mobile.tela", json!({}))]),
        texto("fim"),
    ]);
    let verificador = Roteiro::com(vec![texto(r#"{"veredito":"OK"}"#)]);
    let a = agente(principal, ModoMobile::Cuidadoso, verificador.clone());
    a.executar(pedido("olhe a tela"), CancellationToken::new())
        .await;
    assert!(verificador.vistos().is_empty());
}
