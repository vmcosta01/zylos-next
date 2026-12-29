//! F80.1: o erro no fim de uma saída longa de comando chega ao modelo.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::{ccr, *};
use zylos_ferramentas::{
    corte, Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro, Saida,
};
use zylos_pensar::bots::SecaoAprovacao;
use zylos_pensar::conversa::{
    ChamadaFerramenta, DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa,
};
use zylos_pensar::linguas::ErroProvedor;

/// As respostas, e as ferramentas oferecidas em cada volta.
struct Roteiro(Mutex<VecDeque<RespostaConversa>>, Mutex<Vec<Vec<String>>>);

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
        ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        let nomes = ferramentas.iter().map(|d| d.nome.clone()).collect();
        self.1.lock().unwrap().push(nomes);
        Ok(self.0.lock().unwrap().pop_front().unwrap_or(resposta(None)))
    }
}

/// Uma chamada de ferramenta, ou o fim da conversa.
fn resposta(chamada: Option<(&str, Value)>) -> RespostaConversa {
    RespostaConversa {
        partes: vec![Parte::texto("pronto")],
        motivo_parada: match chamada {
            Some(_) => MotivoParada::Ferramenta,
            None => MotivoParada::Fim,
        },
        chamadas: chamada
            .into_iter()
            .map(|(nome, argumentos)| ChamadaFerramenta {
                id: nome.to_string(),
                nome: nome.to_string(),
                argumentos,
            })
            .collect(),
        uso: None,
    }
}

/// Ferramenta que devolve sempre a mesma saída.
struct Fixa(Perfil, Saida);

#[async_trait]
impl Ferramenta for Fixa {
    fn perfil(&self) -> &Perfil {
        &self.0
    }
    async fn executar(&self, _: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        Ok(self.1.clone())
    }
}

/// O que o modelo recebeu da ferramenta `comando` e da chamada `depois`, se houver.
async fn rodar(
    registro: Registro,
    saida: Saida,
    depois: Option<(&str, Value)>,
    ajustar: impl FnOnce(Agente, &mut PedidoExecucao) -> Agente,
) -> Vec<String> {
    rodar_vendo_ofertas(registro, saida, depois, ajustar)
        .await
        .0
}

/// Como [`rodar`], com as ferramentas que o modelo viu em cada volta.
async fn rodar_vendo_ofertas(
    mut registro: Registro,
    saida: Saida,
    depois: Option<(&str, Value)>,
    ajustar: impl FnOnce(Agente, &mut PedidoExecucao) -> Agente,
) -> (Vec<String>, Vec<Vec<String>>) {
    let perfil = Perfil::novo(
        "teste.comando",
        "",
        json!({"type": "object"}),
        Efeito::Leitura,
    );
    registro.registrar(Fixa(perfil, saida)).unwrap();
    let mut roteiro = VecDeque::from([resposta(Some(("teste.comando", json!({}))))]);
    roteiro.extend(depois.map(|d| resposta(Some(d))));
    let mut pedido = PedidoExecucao {
        bot: "teste".into(),
        sistema: "Você é um teste.".into(),
        tarefa: "x".into(),
        historico: vec![],
        limites: Limites::default(),
        aprovacao: SecaoAprovacao::default(),
        conversa_id: None,
        espaco_modo: Default::default(),
    };
    let roteiro = Arc::new(Roteiro(Mutex::new(roteiro), Mutex::default()));
    let agente = Agente::novo(roteiro.clone(), registro);
    let agente = ajustar(agente, &mut pedido);
    let e = agente.executar(pedido, CancellationToken::new()).await;
    let resultados = e
        .mensagens
        .iter()
        .filter_map(|m| match m {
            Mensagem::ResultadoFerramenta { partes, .. } => Some(
                partes
                    .iter()
                    .filter_map(|p| match p {
                        Parte::Texto { texto } => Some(texto.as_str()),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
                    .join("\n"),
            ),
            _ => None,
        })
        .collect();
    let ofertas = roteiro.1.lock().unwrap().clone();
    (resultados, ofertas)
}

async fn visto(registro: Registro, saida: Saida) -> String {
    rodar(registro, saida, None, |a, _| a).await.remove(0)
}

const FALHA: &str = "FALHA: esperado 5, veio 4";

/// Registro de 65 mil caracteres com a falha na última linha.
fn registro_longo() -> String {
    let mut t: String = (1..=4_100).map(|i| format!("passo {i:05}: ok\n")).collect();
    t.push_str(FALHA);
    t
}

/// Como `codigo.executar` devolve: começo e fim, com a saída inteira ao lado.
fn comando(inteira: &str, codigo: i64) -> Saida {
    let s = match corte::meio(inteira, 20_000) {
        Some(curta) => Saida::texto(curta).com_completa(inteira),
        None => Saida::texto(inteira),
    };
    s.com_dados(json!({"codigo_saida": codigo, "falhou": codigo != 0}))
}

#[tokio::test]
async fn a_falha_no_fim_aparece_e_o_meio_se_recupera() {
    let t = registro_longo();
    let chave = ccr::chave(&t);
    let r = rodar(
        Registro::com_embutidas(),
        comando(&t, 1),
        Some((
            "contexto.recuperar",
            json!({"chave": chave, "busca": "passo 01500"}),
        )),
        |a, _| a,
    )
    .await;
    assert!(r[0].contains(FALHA) && r[0].contains("passo 00001: ok"));
    assert!(r[0].contains(&ccr::marcador(&chave)), "{}", r[0]);
    assert!(!r[0].contains("passo 01500"));
    assert!(r[0].chars().count() < 21_500);
    assert!(r[1].contains("passo 01500: ok"), "{}", r[1]);
}

/// Defeito 304: com mais de 16 ferramentas, o modelo gastava voltas só para abrir a categoria
/// que o marcador da saída guardada manda usar, e o dinheiro acabava antes da resposta.
#[tokio::test]
async fn saida_guardada_ja_mostra_as_ferramentas_de_busca() {
    let muitas = || {
        let mut r = Registro::com_embutidas();
        for i in 0..20 {
            let p = Perfil::novo(
                format!("loja.f{i:02}"),
                "",
                json!({"type": "object"}),
                Efeito::Leitura,
            );
            r.registrar(Fixa(p, Saida::texto("ok"))).unwrap();
        }
        r
    };
    let busca = |ofertas: &[Vec<String>]| -> Vec<bool> {
        ofertas
            .iter()
            .map(|v| v.iter().any(|n| n == "contexto.buscar" || n == "buscar"))
            .collect()
    };
    let (_, ofertas) =
        rodar_vendo_ofertas(muitas(), comando(&registro_longo(), 0), None, |a, _| a).await;
    assert_eq!(busca(&ofertas), [false, true], "{ofertas:?}");
    let abriu_o_resto = ofertas[1].iter().any(|n| n.ends_with("f00"));
    assert!(!abriu_o_resto, "{ofertas:?}");
    // Saída curta não traz marcador, e a categoria continua fechada.
    let (_, ofertas) = rodar_vendo_ofertas(muitas(), Saida::texto("ok"), None, |a, _| a).await;
    assert_eq!(busca(&ofertas), [false, false], "{ofertas:?}");
}

#[tokio::test]
async fn comando_que_deu_certo_e_resumido_a_partir_da_saida_inteira() {
    let t = registro_longo();
    let r = visto(Registro::com_embutidas(), comando(&t, 0)).await;
    assert!(
        r.contains("saída grande guardada sem perda: 4101 linhas"),
        "{r}"
    );
    assert!(r.contains(&ccr::marcador(&ccr::chave(&t))));
}

#[tokio::test]
async fn quase_tudo_erro_mostra_o_fim_e_guarda_o_resto() {
    let t = registro_longo().replace("ok", "warning");
    let r = visto(Registro::com_embutidas(), comando(&t, 0)).await;
    assert!(r.contains(FALHA) && r.contains(&ccr::marcador(&ccr::chave(&t))));
}

#[tokio::test]
async fn falha_que_cabe_no_limite_chega_inteira() {
    let t = format!("{}\n{FALHA}", "passo ok\n".repeat(1_700));
    assert!(t.len() > 15_000);
    let r = visto(Registro::com_embutidas(), comando(&t, 1)).await;
    assert!(r.contains(&t) && !r.contains("<<ccr:"));
}

#[tokio::test]
async fn sem_deposito_a_falha_aparece_e_a_nota_ensina_a_gravar() {
    let r = visto(Registro::novo(), comando(&registro_longo(), 1)).await;
    assert!(r.contains(FALHA) && r.contains("gravando a saída num arquivo"));
    assert!(!r.contains("<<ccr:"));
}

#[tokio::test]
async fn o_limite_da_execucao_e_a_politica_da_ferramenta_valem() {
    let t = registro_longo();
    let r = rodar(Registro::com_embutidas(), comando(&t, 1), None, |a, p| {
        p.limites.max_caracteres_resultado = 5_000;
        a
    })
    .await;
    assert!(r[0].contains(FALHA) && r[0].chars().count() < 6_200);
    let com = |regra: &'static str| {
        move |a: Agente, _: &mut PedidoExecucao| {
            a.com_retencao(retencao::Regras::de_texto(regra).unwrap())
        }
    };
    let cortar = com("teste.comando=cortar:3000");
    let r = rodar(Registro::com_embutidas(), comando(&t, 1), None, cortar).await;
    assert!(r[0].contains(FALHA) && r[0].chars().count() < 3_500);
    let integral = com("teste.comando=integral");
    let r = rodar(Registro::com_embutidas(), comando(&t, 1), None, integral).await;
    assert!(r[0].contains(&t));
}
