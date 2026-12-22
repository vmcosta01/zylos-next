//! F35.3: catálogo tipado de pedidos ao humano e o estado "aguardando humano".

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::duravel::{Banco, Gravador};
use zylos_agente::pedidos::TipoPedido;
use zylos_agente::*;
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro, Saida};
use zylos_pensar::bots::SecaoAprovacao;
use zylos_pensar::conversa::{
    ChamadaFerramenta, DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa,
};
use zylos_pensar::linguas::ErroProvedor;

#[derive(Default)]
struct Roteiro {
    respostas: Mutex<VecDeque<RespostaConversa>>,
}

impl Roteiro {
    fn com(respostas: Vec<RespostaConversa>) -> Arc<Self> {
        Arc::new(Roteiro {
            respostas: Mutex::new(respostas.into()),
        })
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
        _: &str,
        _: &[Mensagem],
        _: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        Ok(self
            .respostas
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

fn pedido(tarefa: &str) -> PedidoExecucao {
    PedidoExecucao {
        bot: "ana".into(),
        sistema: "Você é um teste.".into(),
        tarefa: tarefa.into(),
        historico: vec![],
        limites: Limites::default(),
        aprovacao: SecaoAprovacao::default(),
        conversa_id: None,
        espaco_modo: Default::default(),
    }
}

fn resultados(e: &Execucao) -> Vec<(String, bool)> {
    e.mensagens
        .iter()
        .filter_map(|m| match m {
            Mensagem::ResultadoFerramenta { partes, erro, .. } => match &partes[0] {
                Parte::Texto { texto } => Some((texto.clone(), *erro)),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

fn responder(resposta: Option<&str>) -> Decisao {
    Decisao {
        aprovar: true,
        quem: Some("victor".into()),
        resposta: resposta.map(str::to_string),
        ..Default::default()
    }
}

/// Ferramenta de efeito com nome configurável (para `computador.*` e `email.*`).
struct Efeitosa(Perfil);

#[async_trait]
impl Ferramenta for Efeitosa {
    fn perfil(&self) -> &Perfil {
        &self.0
    }
    async fn executar(&self, _: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        Ok(Saida::texto("feito"))
    }
}

fn registro_com(nomes: &[&str]) -> Registro {
    let mut r = Registro::com_embutidas();
    for n in nomes {
        r.registrar(Efeitosa(Perfil::novo(
            *n,
            "age",
            json!({"type": "object"}),
            Efeito::EscritaExterna,
        )))
        .unwrap();
    }
    r
}

#[tokio::test]
async fn as_quatro_ferramentas_de_pedido_pausam_com_o_tipo_certo() {
    let casos = [
        (
            zylos_ferramentas::PERGUNTA,
            json!({"pergunta": "Qual cidade?"}),
            TipoPedido::Perguntar,
            "Recife",
            "Resposta de victor: Recife",
        ),
        (
            zylos_ferramentas::LOGIN,
            json!({"servidor": "notion", "motivo": "ler a página"}),
            TipoPedido::LoginMcp,
            "Já entrei",
            "victor concluiu o login em notion",
        ),
        (
            zylos_ferramentas::CONTROLE,
            json!({"onde": "navegador", "motivo": "captcha"}),
            TipoPedido::TomarControle,
            "resolvi o captcha",
            "victor devolveu o controle. Nota: resolvi o captcha",
        ),
    ];
    for (nome, args, tipo, resposta, esperado) in casos {
        let a = Agente::novo(
            Roteiro::com(vec![chamada("h1", nome, args), texto("ok")]),
            Registro::com_embutidas(),
        );
        let mut e = a.executar(pedido("x"), CancellationToken::new()).await;
        assert_eq!(e.estado, EstadoExecucao::AguardandoResposta, "{nome}");
        let p = e.pedido.clone().expect("pedido tipado");
        assert_eq!(p.tipo, tipo);
        assert_eq!(p.id_chamada.as_deref(), Some("h1"));
        a.retomar(&mut e, responder(Some(resposta)), CancellationToken::new())
            .await
            .unwrap();
        assert_eq!(e.estado, EstadoExecucao::Concluida, "{nome}");
        assert!(e.pedido.is_none(), "o pedido some depois de atendido");
        let r = resultados(&e);
        assert!(r[0].0.starts_with(esperado), "{nome}: {r:?}");
        assert!(!r[0].1, "{nome}: atendido não é erro");
    }
}

#[tokio::test]
async fn login_recusado_pela_opcao_negativa_vira_erro() {
    let a = Agente::novo(
        Roteiro::com(vec![
            chamada(
                "h1",
                zylos_ferramentas::LOGIN,
                json!({"servidor": "notion", "motivo": "ler"}),
            ),
            texto("ok"),
        ]),
        Registro::com_embutidas(),
    );
    let mut e = a.executar(pedido("x"), CancellationToken::new()).await;
    a.retomar(
        &mut e,
        responder(Some("Não vou entrar")),
        CancellationToken::new(),
    )
    .await
    .unwrap();
    let r = resultados(&e);
    assert!(r[0].0.contains("não fez o login"), "{r:?}");
    assert!(r[0].1);
}

#[tokio::test]
async fn segredo_nunca_entra_no_historico_nem_no_rastro() {
    const VALOR: &str = "ghp_VALOR_SECRETO_123456";
    let a = Agente::novo(
        Roteiro::com(vec![
            chamada(
                "s1",
                zylos_ferramentas::SEGREDO,
                json!({"nome": "GITHUB_TOKEN", "motivo": "abrir o PR"}),
            ),
            texto("ok"),
        ]),
        Registro::com_embutidas(),
    );
    let mut e = a.executar(pedido("x"), CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::AguardandoResposta);
    let p = e.pedido.clone().unwrap();
    assert_eq!(p.tipo, TipoPedido::Segredo);
    assert_eq!(p.dados["nome"], "GITHUB_TOKEN");
    // Mesmo que o valor chegue por engano na decisão, ele não vai a lugar nenhum.
    a.retomar(&mut e, responder(Some(VALOR)), CancellationToken::new())
        .await
        .unwrap();
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    let tudo = serde_json::to_string(&e).unwrap();
    assert!(!tudo.contains(VALOR), "o segredo vazou para a execução");
    let r = resultados(&e);
    assert!(r[0].0.contains("guardou o segredo GITHUB_TOKEN no cofre"));
    assert!(!r[0].1);
}

#[tokio::test]
async fn aprovacao_e_acesso_ao_computador_tem_tipos_proprios() {
    for (nome, tipo) in [
        ("email.enviar", TipoPedido::Aprovar),
        ("computador.clicar", TipoPedido::AcessoComputador),
    ] {
        let a = Agente::novo(
            Roteiro::com(vec![chamada("c1", nome, json!({})), texto("ok")]),
            registro_com(&[nome]),
        );
        let mut e = a.executar(pedido("x"), CancellationToken::new()).await;
        assert_eq!(e.estado, EstadoExecucao::AguardandoAprovacao);
        let p = e.pedido.clone().unwrap();
        assert_eq!(p.tipo, tipo, "{nome}");
        assert_eq!(p.dados["chamadas"][0]["nome"], nome);
        a.retomar(&mut e, responder(None), CancellationToken::new())
            .await
            .unwrap();
        assert_eq!(e.estado, EstadoExecucao::Concluida);
        assert!(e.pedido.is_none());
    }
}

#[tokio::test]
async fn so_um_pedido_por_vez() {
    let a = Agente::novo(
        Roteiro::com(vec![
            RespostaConversa {
                partes: vec![],
                chamadas: vec![
                    ChamadaFerramenta {
                        id: "p1".into(),
                        nome: zylos_ferramentas::PERGUNTA.into(),
                        argumentos: json!({"pergunta": "A?"}),
                    },
                    ChamadaFerramenta {
                        id: "s1".into(),
                        nome: zylos_ferramentas::SEGREDO.into(),
                        argumentos: json!({"nome": "X", "motivo": "y"}),
                    },
                ],
                motivo_parada: MotivoParada::Ferramenta,
                uso: None,
            },
            texto("ok"),
        ]),
        Registro::com_embutidas(),
    );
    let mut e = a.executar(pedido("x"), CancellationToken::new()).await;
    assert_eq!(e.pedido.as_ref().unwrap().tipo, TipoPedido::Perguntar);
    a.retomar(&mut e, responder(Some("sim")), CancellationToken::new())
        .await
        .unwrap();
    let r = resultados(&e);
    assert_eq!(r[0].0, "Resposta de victor: sim");
    assert!(r[1].0.contains("só um pedido à pessoa por vez"), "{r:?}");
}

/// A execução parada num pedido vai inteira para o banco; um processo novo carrega o mesmo
/// pedido e consegue continuar (o teste de caos com `kill -9` faz o mesmo com o binário).
#[tokio::test]
async fn pedido_sobrevive_ao_processo() {
    let pasta = tempfile::tempdir().unwrap();
    let caminho = pasta.path().join("execucoes.db");
    let id = {
        let banco = Arc::new(Banco::abrir(&caminho).unwrap());
        let a = Agente::novo(
            Roteiro::com(vec![chamada(
                "c1",
                zylos_ferramentas::CONTROLE,
                json!({"onde": "navegador", "motivo": "captcha"}),
            )]),
            Registro::com_embutidas(),
        )
        .com_observador(Arc::new(Gravador(banco)));
        let e = a.executar(pedido("x"), CancellationToken::new()).await;
        assert_eq!(e.estado, EstadoExecucao::AguardandoResposta);
        e.id
    };
    // "Processo novo": abre o banco do zero.
    let banco = Banco::abrir(&caminho).unwrap();
    let mut e = banco
        .carregar(10)
        .unwrap()
        .into_iter()
        .find(|g| g.execucao.id == id)
        .unwrap()
        .execucao;
    assert_eq!(e.estado, EstadoExecucao::AguardandoResposta);
    let p = e.pedido.clone().expect("o pedido voltou do banco");
    assert_eq!(p.tipo, TipoPedido::TomarControle);
    assert_eq!(p.dados["onde"], "navegador");
    let a = Agente::novo(Roteiro::com(vec![texto("ok")]), Registro::com_embutidas());
    a.retomar(&mut e, responder(Some("feito")), CancellationToken::new())
        .await
        .unwrap();
    assert_eq!(e.estado, EstadoExecucao::Concluida);
}
