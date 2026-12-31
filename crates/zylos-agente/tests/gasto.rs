//! F35.2: ferramenta paga só roda com gasto aprovado, e para no valor aprovado.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::pedidos::TipoPedido;
use zylos_agente::*;
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro, Saida};
use zylos_pensar::bots::SecaoAprovacao;
use zylos_pensar::conversa::{
    ChamadaFerramenta, DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa,
};
use zylos_pensar::linguas::ErroProvedor;

/// Cérebro que pede a busca paga `n` vezes (com termos diferentes) e depois responde.
struct Insistente {
    respostas: Mutex<VecDeque<RespostaConversa>>,
}

fn busca(id: &str, nome: &str, termo: &str) -> RespostaConversa {
    RespostaConversa {
        partes: vec![],
        chamadas: vec![ChamadaFerramenta {
            id: id.into(),
            nome: nome.into(),
            argumentos: json!({ "termo": termo }),
        }],
        motivo_parada: MotivoParada::Ferramenta,
        uso: None,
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

impl Insistente {
    fn novo(nome: &str, n: usize) -> Arc<Self> {
        let mut v: VecDeque<_> = (0..n)
            .map(|i| busca(&format!("b{i}"), nome, &format!("termo {i}")))
            .collect();
        v.push_back(texto("pronto"));
        Arc::new(Insistente {
            respostas: Mutex::new(v),
        })
    }
}

#[async_trait]
impl Cerebro for Insistente {
    fn provedor(&self) -> &str {
        "falso"
    }
    fn modelo(&self) -> &str {
        "m"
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
            .unwrap_or_else(|| texto("fim")))
    }
}

/// Ferramenta paga que conta quantas vezes rodou de verdade.
struct Paga {
    perfil: Perfil,
    rodou: Arc<AtomicU32>,
    custo_real: Option<f64>,
}

#[async_trait]
impl Ferramenta for Paga {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        self.rodou.fetch_add(1, Ordering::SeqCst);
        let s = Saida::texto(format!(
            "artigos sobre {}",
            a["termo"].as_str().unwrap_or("")
        ));
        Ok(match self.custo_real {
            Some(c) => s.com_dados(json!({ "custo_usd": c })),
            None => s,
        })
    }
}

fn registro(nome: &str, efeito: Efeito, custo_real: Option<f64>) -> (Registro, Arc<AtomicU32>) {
    registro_com_custo(nome, efeito, custo_real, Some(0.10))
}

fn registro_com_custo(
    nome: &str,
    efeito: Efeito,
    custo_real: Option<f64>,
    custo_perfil: Option<f64>,
) -> (Registro, Arc<AtomicU32>) {
    let rodou = Arc::new(AtomicU32::new(0));
    let mut r = Registro::com_embutidas();
    let mut perfil = Perfil::novo(
        nome,
        "busca paga",
        json!({"type": "object", "properties": {"termo": {"type": "string"}}}),
        efeito,
    );
    if let Some(c) = custo_perfil {
        perfil = perfil.com_custo(c);
    }
    r.registrar(Paga {
        perfil,
        rodou: rodou.clone(),
        custo_real,
    })
    .unwrap();
    (r, rodou)
}

fn pedido() -> PedidoExecucao {
    PedidoExecucao {
        bot: "pesquisador".into(),
        sistema: "teste".into(),
        tarefa: "pesquise".into(),
        historico: vec![],
        limites: Limites::default(),
        aprovacao: SecaoAprovacao::default(),
        conversa_id: None,
        espaco_modo: Default::default(),
    }
}

fn aprovar(valor: Option<f64>) -> Decisao {
    Decisao {
        aprovar: true,
        quem: Some("victor".into()),
        valor_usd: valor,
        pedido: None,
        ..Default::default()
    }
}

#[tokio::test]
async fn sem_aprovacao_nenhuma_chamada_paga_roda() {
    let (r, rodou) = registro("busca.paga", Efeito::Rede, None);
    let a = Agente::novo(Insistente::novo("busca.paga", 1), r);
    let mut e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::AguardandoAprovacao);
    let p = e.pedido.clone().unwrap();
    assert_eq!(p.tipo, TipoPedido::Gasto);
    assert!(p.titulo.contains("US$ 0,10"), "{}", p.titulo);
    assert_eq!(rodou.load(Ordering::SeqCst), 0);

    // Negar: continua sem rodar nada.
    a.retomar(
        &mut e,
        Decisao {
            aprovar: false,
            motivo: Some("caro".into()),
            ..Default::default()
        },
        CancellationToken::new(),
    )
    .await
    .unwrap();
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    assert_eq!(rodou.load(Ordering::SeqCst), 0);
    assert_eq!(e.gasto_aprovado.gasto_usd, 0.0);
}

#[tokio::test]
async fn ferramenta_marcada_paga_no_bot_pede_gasto() {
    // Ferramenta SEM custo declarado no perfil, marcada como paga no bot.toml.
    let (r, rodou) = registro_com_custo("busca.web", Efeito::Rede, None, None);
    let a = Agente::novo(Insistente::novo("busca.web", 1), r);
    let mut ped = pedido();
    ped.aprovacao.custos.insert("busca.web".into(), 0.10);
    let mut e = a.executar(ped, CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::AguardandoAprovacao);
    let p = e.pedido.clone().unwrap();
    assert_eq!(p.tipo, TipoPedido::Gasto);
    assert!(p.titulo.contains("US$ 0,10"), "{}", p.titulo);
    assert_eq!(rodou.load(Ordering::SeqCst), 0);

    // Negar: continua sem rodar nada.
    a.retomar(
        &mut e,
        Decisao {
            aprovar: false,
            motivo: Some("caro".into()),
            ..Default::default()
        },
        CancellationToken::new(),
    )
    .await
    .unwrap();
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    assert_eq!(rodou.load(Ordering::SeqCst), 0);
    assert_eq!(e.gasto_aprovado.gasto_usd, 0.0);
}

#[tokio::test]
async fn com_aprovacao_de_x_para_em_x_e_pede_de_novo_dizendo_o_que_obteve() {
    let (r, rodou) = registro("busca.paga", Efeito::Rede, None);
    let a = Agente::novo(Insistente::novo("busca.paga", 5), r);
    let mut e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.pedido.as_ref().unwrap().tipo, TipoPedido::Gasto);

    // Aprova US$ 0,25: cabem 2 chamadas de US$ 0,10.
    a.retomar(&mut e, aprovar(Some(0.25)), CancellationToken::new())
        .await
        .unwrap();
    assert_eq!(rodou.load(Ordering::SeqCst), 2);
    assert_eq!(e.estado, EstadoExecucao::AguardandoAprovacao);
    let p = e.pedido.clone().unwrap();
    assert_eq!(p.tipo, TipoPedido::Gasto);
    assert!(
        p.detalhe.contains("Já gastou US$ 0,20 dos US$ 0,25"),
        "{}",
        p.detalhe
    );
    assert!(p.detalhe.contains("artigos sobre termo 0"), "{}", p.detalhe);
    assert!(p.detalhe.contains("artigos sobre termo 1"), "{}", p.detalhe);
    assert!((e.gasto_aprovado.gasto_usd - 0.20).abs() < 1e-9);
    assert!((e.gasto.custo_ferramentas_usd - 0.20).abs() < 1e-9);
    assert!((e.gasto.custo_usd.unwrap() - 0.20).abs() < 1e-9);

    // Aprovar sem valor = o que falta para esta volta (US$ 0,05): roda mais uma.
    a.retomar(&mut e, aprovar(None), CancellationToken::new())
        .await
        .unwrap();
    assert_eq!(rodou.load(Ordering::SeqCst), 3);
    assert_eq!(e.pedido.as_ref().unwrap().tipo, TipoPedido::Gasto);
    // Aprova bastante: termina.
    a.retomar(&mut e, aprovar(Some(1.0)), CancellationToken::new())
        .await
        .unwrap();
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    assert_eq!(rodou.load(Ordering::SeqCst), 5);
    assert!(e.gasto_aprovado.gasto_usd <= e.gasto_aprovado.aprovado_usd + 1e-9);
    assert_eq!(e.gasto_aprovado.aprovacoes.len(), 3);
}

#[tokio::test]
async fn custo_real_da_ferramenta_vale_mais_que_a_estimativa() {
    let (r, rodou) = registro("busca.paga", Efeito::Rede, Some(0.03));
    let a = Agente::novo(Insistente::novo("busca.paga", 1), r);
    let mut e = a.executar(pedido(), CancellationToken::new()).await;
    a.retomar(&mut e, aprovar(Some(0.10)), CancellationToken::new())
        .await
        .unwrap();
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    assert_eq!(rodou.load(Ordering::SeqCst), 1);
    assert!((e.gasto_aprovado.gasto_usd - 0.03).abs() < 1e-9);
    let passo = e
        .passos
        .iter()
        .find(|p| p.tipo == TipoPasso::Ferramenta)
        .unwrap();
    assert_eq!(passo.custo_usd, Some(0.03));
    assert_eq!(passo.detalhe["pago"]["estimado_usd"], 0.10);
}

#[tokio::test]
async fn paga_e_com_efeito_pede_gasto_e_depois_aprovacao() {
    let (r, rodou) = registro("compra.fazer", Efeito::EscritaExterna, None);
    let a = Agente::novo(Insistente::novo("compra.fazer", 1), r);
    let mut e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.pedido.as_ref().unwrap().tipo, TipoPedido::Gasto);
    a.retomar(&mut e, aprovar(Some(0.10)), CancellationToken::new())
        .await
        .unwrap();
    // O gasto foi aprovado, mas a ação ainda pede a aprovação comum.
    assert_eq!(e.estado, EstadoExecucao::AguardandoAprovacao);
    assert_eq!(e.pedido.as_ref().unwrap().tipo, TipoPedido::Aprovar);
    assert_eq!(rodou.load(Ordering::SeqCst), 0);
    a.retomar(&mut e, aprovar(None), CancellationToken::new())
        .await
        .unwrap();
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    assert_eq!(rodou.load(Ordering::SeqCst), 1);
}

/// Depois de uma queda, a leitura paga que ficou sem resultado não roda sozinha sem saldo.
#[tokio::test]
async fn retomada_de_queda_nao_gasta_sem_saldo() {
    let (r, rodou) = registro("busca.paga", Efeito::Rede, None);
    let a = Agente::novo(Insistente::novo("busca.paga", 0), r);
    let mut e = Execucao::nova(pedido());
    e.estado = EstadoExecucao::Rodando;
    e.mensagens.push(Mensagem::Assistente {
        partes: vec![],
        chamadas: vec![ChamadaFerramenta {
            id: "b0".into(),
            nome: "busca.paga".into(),
            argumentos: json!({"termo": "x"}),
        }],
    });
    a.recuperar(&mut e, CancellationToken::new()).await;
    assert_eq!(rodou.load(Ordering::SeqCst), 0);
    let recusada = e.mensagens.iter().any(|m| {
        matches!(m, Mensagem::ResultadoFerramenta { erro: true, partes, .. }
            if matches!(&partes[0], Parte::Texto { texto } if texto.contains("gasto aprovado não cobre")))
    });
    assert!(recusada);
}
