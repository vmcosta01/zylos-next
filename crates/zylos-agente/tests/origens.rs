//! F89.5: a resposta que saiu da busca única passa pela conferência das origens no laço.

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

struct Roteiro {
    falas: Mutex<VecDeque<RespostaConversa>>,
    /// O último pedido que chegou ao modelo.
    ultimo: Mutex<String>,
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
        _: &str,
        msgs: &[Mensagem],
        _: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        *self.ultimo.lock().unwrap() = format!("{:?}", msgs.last());
        Ok(self
            .falas
            .lock()
            .unwrap()
            .pop_front()
            .expect("o roteiro acabou"))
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

fn busca() -> RespostaConversa {
    RespostaConversa {
        partes: vec![],
        chamadas: vec![ChamadaFerramenta {
            id: "c1".into(),
            nome: "cerebro.buscar".into(),
            argumentos: json!({"pergunta": "reajuste"}),
        }],
        motivo_parada: MotivoParada::Ferramenta,
        uso: None,
    }
}

/// Busca que devolve estes trechos: marca, documento e texto.
struct Busca(Perfil, Vec<[&'static str; 3]>);

#[async_trait]
impl Ferramenta for Busca {
    fn perfil(&self) -> &Perfil {
        &self.0
    }
    async fn executar(&self, _: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        let fontes: Vec<Value> = self
            .1
            .iter()
            .map(|[marca, documento, trecho]| {
                json!({
                    "marca": marca, "colecao": "caderno", "documento": documento,
                    "data": "2026-03-10", "trecho": trecho,
                })
            })
            .collect();
        Ok(Saida::texto("achei").com_dados(json!({"marcas": true, "fontes": fontes})))
    }
}

async fn rodar(falas: Vec<RespostaConversa>) -> (Execucao, String) {
    rodar_com(falas, None).await
}

const REAJUSTE: [&str; 3] = ["c-aaaaaa", "Aluguel", "O reajuste ficou em 5%."];

async fn rodar_com(
    falas: Vec<RespostaConversa>,
    conferente: Option<Vec<RespostaConversa>>,
) -> (Execucao, String) {
    rodar_sobre(vec![REAJUSTE], falas, conferente).await
}

async fn rodar_sobre(
    trechos: Vec<[&'static str; 3]>,
    falas: Vec<RespostaConversa>,
    conferente: Option<Vec<RespostaConversa>>,
) -> (Execucao, String) {
    perguntar("qual foi o reajuste?", trechos, falas, conferente).await
}

async fn perguntar(
    tarefa: &str,
    trechos: Vec<[&'static str; 3]>,
    falas: Vec<RespostaConversa>,
    conferente: Option<Vec<RespostaConversa>>,
) -> (Execucao, String) {
    let mut r = Registro::com_embutidas();
    let perfil = Perfil::novo(
        "cerebro.buscar",
        "busca",
        json!({"type": "object", "properties": {"pergunta": {"type": "string"}}}),
        Efeito::Leitura,
    );
    r.registrar(Busca(perfil, trechos)).unwrap();
    let roteiro = |falas: Vec<RespostaConversa>| {
        Arc::new(Roteiro {
            falas: Mutex::new(falas.into()),
            ultimo: Mutex::default(),
        })
    };
    let modelo = roteiro(falas);
    let pedido = PedidoExecucao {
        bot: "ana".into(),
        sistema: "teste".into(),
        tarefa: tarefa.into(),
        historico: vec![],
        limites: Limites::default(),
        aprovacao: SecaoAprovacao::default(),
        conversa_id: None,
        espaco_modo: Default::default(),
    };
    let mut agente = Agente::novo(modelo.clone(), r);
    if let Some(c) = conferente {
        agente = agente.com_conferente(roteiro(c));
    }
    let e = agente.executar(pedido, CancellationToken::new()).await;
    let ultimo = modelo.ultimo.lock().unwrap().clone();
    (e, ultimo)
}

#[tokio::test]
async fn resposta_com_origem_sai_com_a_lista() {
    let (e, _) = rodar(vec![busca(), texto("Foi de 5% [c-aaaaaa].")]).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
    assert_eq!(
        e.resposta.as_deref(),
        Some("Foi de 5% [1].\n\nDe onde veio:\n\n- [1] Aluguel · caderno · 10/03/2026: “O reajuste ficou em 5%.”")
    );
}

#[tokio::test]
async fn origem_inventada_volta_ao_modelo_e_a_corrigida_e_entregue() {
    let falas = vec![
        busca(),
        texto("Foi de 9% [c-ffffff]."),
        texto("Foi de 5% [c-aaaaaa]."),
    ];
    let (e, ultimo) = rodar(falas).await;
    assert!(ultimo.contains("c-ffffff"), "{ultimo}");
    assert!(e.resposta.unwrap().starts_with("Foi de 5% [1]."));
}

#[tokio::test]
async fn modelo_teimoso_nao_entrega_origem_inventada() {
    let falas = vec![
        busca(),
        texto("Foi de 9% [c-ffffff]."),
        texto("Foi de 9% [c-ffffff]."),
    ];
    let (e, _) = rodar(falas).await;
    let r = e.resposta.unwrap();
    assert!(
        !r.contains("c-ffffff") && !r.contains("De onde veio"),
        "{r}"
    );
    assert!(r.contains("Aviso"), "{r}");
}

fn juizo(j: &str) -> RespostaConversa {
    texto(&format!(
        "[{{\"n\": 1, \"diferenca\": \"x\", \"juizo\": \"{j}\"}}]"
    ))
}

#[tokio::test]
async fn frase_que_diz_mais_que_o_trecho_volta_e_depois_sai_com_aviso() {
    let exagero = "O dono já aceitou os 5% [c-aaaaaa].";
    // Corrigida na volta: sai sem aviso.
    let falas = vec![busca(), texto(exagero), texto("Foi de 5% [c-aaaaaa].")];
    let juizos = vec![juizo("exagera"), juizo("confirma")];
    let (e, ultimo) = rodar_com(falas, Some(juizos)).await;
    assert!(ultimo.contains("“O dono já aceitou os 5%”"), "{ultimo}");
    let r = e.resposta.unwrap();
    assert!(
        r.starts_with("Foi de 5% [1].") && !r.contains("Aviso"),
        "{r}"
    );
    // Repetida: sai com o aviso.
    let falas = vec![busca(), texto(exagero), texto(exagero)];
    let juizos = vec![juizo("exagera"), juizo("exagera")];
    let (e, _) = rodar_com(falas, Some(juizos)).await;
    let r = e.resposta.unwrap();
    assert!(r.contains("⚠️ Aviso: confira no trecho citado"), "{r}");
}

#[tokio::test]
async fn frase_que_o_trecho_nao_diz_sai_da_resposta() {
    let inventada = "O dono perdoou a dívida [c-aaaaaa].";
    let falas = vec![busca(), texto(inventada), texto(inventada)];
    let juizos = vec![juizo("nao_esta"), juizo("nao_esta")];
    let (e, _) = rodar_com(falas, Some(juizos)).await;
    let r = e.resposta.unwrap();
    assert!(r.starts_with("Não achei a resposta nos trechos"), "{r}");
    let (corpo, aviso) = r.split_once("⚠️ Aviso: tirei").expect("com aviso");
    assert!(
        !corpo.contains("perdoou") && aviso.contains("perdoou"),
        "{r}"
    );
    assert!(!r.contains("De onde veio"), "{r}");
    // A cópia ao lado dela fica, com a origem.
    let duas = format!("{} [c-aaaaaa]\n- {inventada}", REAJUSTE[2]);
    let falas = vec![busca(), texto(&duas), texto(&duas)];
    let juizos = vec![juizo("nao_esta"), juizo("nao_esta")];
    let (e, _) = rodar_com(falas, Some(juizos)).await;
    let r = e.resposta.unwrap();
    let corpo = "O reajuste ficou em 5%. [1]\n- (tirei daqui uma frase que a fonte não diz).";
    assert!(r.starts_with(corpo) && r.contains("De onde veio"), "{r}");
}

#[tokio::test]
async fn fato_que_os_registros_nao_trazem_sai_como_nao_achei() {
    let quando = "em que ano o contrato foi assinado?";
    let chute = "Foi assinado em 2019.";
    // A busca não trouxe nada.
    let falas = vec![busca(), texto(chute), texto(chute)];
    let (e, ultimo) = perguntar(quando, vec![], falas, None).await;
    assert!(ultimo.contains("[origem da resposta]"), "{ultimo}");
    let r = e.resposta.unwrap();
    assert!(r.starts_with("Não achei a resposta nos registros"), "{r}");
    assert!(r.ends_with("\n\n> Foi assinado em 2019."), "{r}");
    // Trouxe outra coisa, e o segundo modelo diz que a resposta não está lá.
    for (j, nao_achou) in [("nao_esta", true), ("confirma", false)] {
        let falas = vec![busca(), texto(chute), texto(chute)];
        let (e, _) = perguntar(quando, vec![REAJUSTE], falas, Some(vec![juizo(j)])).await;
        let r = e.resposta.unwrap();
        assert_eq!(r.starts_with("Não achei"), nao_achou, "{r}");
        assert!(r.contains("⚠️ Aviso"), "{r}");
    }
    // A pessoa já tinha dito o ano: não é chute.
    let dito = "o contrato é de 2019. em que ano ele foi assinado?";
    let falas = vec![busca(), texto(chute), texto(chute)];
    let (e, _) = perguntar(dito, vec![], falas, None).await;
    let r = e.resposta.unwrap();
    assert!(r.starts_with(chute), "{r}");
}

#[tokio::test]
async fn copia_nao_se_confere_e_conferente_mudo_nao_segura_a_resposta() {
    // Sem fala no roteiro: chamar o conferente derrubaria o teste.
    let falas = vec![busca(), texto("O reajuste ficou em 5%. [c-aaaaaa]")];
    let (e, _) = rodar_com(falas, Some(vec![])).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
    let falas = vec![busca(), texto("Foi de 5% [c-aaaaaa].")];
    let (e, _) = rodar_com(falas, Some(vec![texto("não sei")])).await;
    let mut passos = e.passos.iter().map(|p| &p.detalhe["sentido"]["erro"]);
    assert!(passos.any(Value::is_string));
    let r = e.resposta.unwrap();
    assert!(
        r.starts_with("Foi de 5% [1].") && !r.contains("Aviso"),
        "{r}"
    );
}

#[tokio::test]
async fn outro_valor_com_outras_palavras_so_vira_aviso_se_o_segundo_modelo_confirma() {
    let sala = [
        "c-bbbbbb",
        "Imobiliária",
        "A locação da sala sobe 7% em abril.",
    ];
    let copia = "O reajuste ficou em 5%. [c-aaaaaa]";
    let rodar = |falas, juizos| rodar_sobre(vec![REAJUSTE, sala], falas, Some(juizos));
    // Volta uma vez e, repetida, sai com o aviso e a frase do outro registro.
    let juizos = vec![juizo("nao_batem"), juizo("nao_batem")];
    let (e, ultimo) = rodar(vec![busca(), texto(copia), texto(copia)], juizos).await;
    assert!(
        ultimo.contains("[c-bbbbbb] 2026-03-10: “A locação da sala"),
        "{ultimo}"
    );
    let r = e.resposta.unwrap();
    assert!(
        r.contains("⚠️ Aviso: outro registro traz outro valor"),
        "{r}"
    );
    assert!(
        r.contains("sobe 7% em abril.” (Imobiliária, 10/03/2026)"),
        "{r}"
    );
    // É outra coisa, o valor já mudou ou o modelo não soube dizer: sai limpa, de primeira.
    for j in [juizo("outra_coisa"), juizo("substituido"), texto("não sei")] {
        let (e, _) = rodar(vec![busca(), texto(copia)], vec![j]).await;
        let r = e.resposta.unwrap();
        assert!(r.starts_with(REAJUSTE[2]) && !r.contains("Aviso"), "{r}");
    }
}
