//! F56.9: rodízio das chaves de um provedor contra um servidor falso. Quando uma chave bate no
//! limite, a próxima entra na hora; com todas em espera, nenhum pedido sai e o erro diz até quando.
//! Cada teste usa chaves próprias: o rodízio vale para o processo inteiro.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use axum::{Json, Router};
use serde_json::{json, Value};
use zylos_agente::cerebro::CerebroComReserva;
use zylos_agente::{Cerebro, CerebroProvedor};
use zylos_pensar::chaves::{ler_chave, Segredo};
use zylos_pensar::conversa::Mensagem;
use zylos_pensar::linguas::ErroProvedor;
use zylos_pensar::provedores::{Lingua, Provedor};
use zylos_pensar::BotPronto;

/// As chaves que chegaram ao servidor, na ordem.
#[derive(Clone, Default)]
struct Vistas(Arc<Mutex<Vec<String>>>);

/// Chave com "limite" no nome recebe 429; as outras, uma resposta normal. Com "volte0", o 429 pede
/// zero segundos de espera; com "volte1", pede 1 s e demora mais do que isso para chegar.
async fn servidor(State(v): State<Vistas>, cab: HeaderMap) -> (StatusCode, HeaderMap, Json<Value>) {
    let chave = cab
        .get("authorization")
        .and_then(|h| h.to_str().ok())
        .unwrap_or_default()
        .trim_start_matches("Bearer ")
        .to_string();
    let limite = chave.contains("limite");
    let mut volta = HeaderMap::new();
    if let Some((_, s)) = chave.split_once("volte") {
        volta.insert("retry-after", s.parse().unwrap());
    }
    let demora = chave.contains("volte1");
    v.0.lock().unwrap().push(chave);
    if demora {
        tokio::time::sleep(Duration::from_millis(1100)).await;
    }
    if limite {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            volta,
            Json(json!({"error": "devagar"})),
        );
    }
    (
        StatusCode::OK,
        volta,
        Json(json!({
            "choices": [{"message": {"role": "assistant", "content": "ok"}, "finish_reason": "stop"}],
            "usage": {"prompt_tokens": 1, "completion_tokens": 1}
        })),
    )
}

async fn subir(v: &Vistas) -> String {
    let app = Router::new()
        .route("/v1/chat/completions", post(servidor))
        .with_state(v.clone());
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://{}/v1", l.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

fn segredo(v: &str) -> Segredo {
    ler_chave(Path::new("/nao/existe/.env"), "K", &|_| Some(v.to_string())).unwrap()
}

fn cerebro(endereco: &str, chaves: &[&str]) -> CerebroProvedor {
    cerebro_de("falso-rodizio", endereco, chaves)
}

fn cerebro_de(nome: &str, endereco: &str, chaves: &[&str]) -> CerebroProvedor {
    let mut provedor = Provedor::novo(nome, Lingua::OpenaiChat, endereco, Some("K"));
    provedor.suporta_ferramentas = zylos_pensar::provedores::SuporteFerramentas::Sim;
    let bot = BotPronto {
        bot: zylos_pensar::bots::Bot {
            nome: "rodizio".into(),
            provedor: nome.into(),
            modelo: Some("m".into()),
            nome_exibicao: None,
            alma: "a".into(),
            agente: Default::default(),
        },
        provedor,
        modelo: "m".into(),
        chave: segredo(chaves[0]),
        chaves_extra: chaves[1..].iter().map(|c| segredo(c)).collect(),
        tempo_limite: Duration::from_secs(5),
    };
    CerebroProvedor::novo(reqwest::Client::new(), &bot)
}

async fn pensar(c: &CerebroProvedor) -> Result<String, ErroProvedor> {
    c.pensar("", &[Mensagem::usuario("oi")], &[])
        .await
        .map(|r| r.texto())
}

#[tokio::test]
async fn limite_na_primeira_chave_passa_a_segunda_sem_erro() {
    let v = Vistas::default();
    let end = subir(&v).await;
    let c = cerebro(&end, &["t1-limite-a", "t1-ok-b", "t1-ok-c"]);
    assert_eq!(pensar(&c).await.unwrap(), "ok");
    assert_eq!(*v.0.lock().unwrap(), ["t1-limite-a", "t1-ok-b"]);
}

#[tokio::test]
async fn tres_chaves_esgotadas_param_sem_cascata() {
    let v = Vistas::default();
    let end = subir(&v).await;
    let c = cerebro(&end, &["t2-limite-a", "t2-limite-b", "t2-limite-c"]);
    let Err(ErroProvedor::Recusou {
        status,
        trecho,
        espera_s,
        ..
    }) = pensar(&c).await
    else {
        panic!("devia recusar com as 3 chaves em espera");
    };
    assert_eq!(status, 429);
    assert!(trecho.contains("todas as 3 chaves"), "{trecho}");
    assert!(espera_s.is_some_and(|s| s >= 1));
    assert_eq!(v.0.lock().unwrap().len(), 3, "um pedido por chave");
    // De novo, logo em seguida: nenhum pedido sai.
    assert!(pensar(&c).await.is_err());
    assert_eq!(v.0.lock().unwrap().len(), 3);
}

/// Defeito 273: "espere zero segundos" fazia o pedido insistir na mesma chave sem parar.
#[tokio::test]
async fn espera_zero_passa_a_proxima_chave_e_para() {
    let v = Vistas::default();
    let end = subir(&v).await;
    let c = cerebro(&end, &["t3-limite-volte0", "t3-ok-b"]);
    assert_eq!(pensar(&c).await.unwrap(), "ok");
    assert_eq!(v.0.lock().unwrap().len(), 2);

    let c = cerebro(&end, &["t4-limite-volte0", "t4-outra-limite-volte0"]);
    let r = tokio::time::timeout(Duration::from_secs(4), pensar(&c)).await;
    assert!(r.expect("não parou").is_err());
    assert_eq!(v.0.lock().unwrap().len(), 4, "um pedido por chave");
}

/// O mesmo sem fim, com provedor lento: quando a última chave recusa, a primeira já voltou.
#[tokio::test]
async fn espera_mais_curta_que_a_resposta_nao_da_voltas_sem_fim() {
    let v = Vistas::default();
    let end = subir(&v).await;
    let c = cerebro(&end, &["t5-limite-volte1", "t5-outra-limite-volte1"]);
    let r = tokio::time::timeout(Duration::from_secs(10), pensar(&c)).await;
    assert!(r.expect("não parou").is_err());
    assert!(v.0.lock().unwrap().len() <= 3);
}

/// Outros pedidos já ouviram várias recusas do provedor, e a fila dele passa de 1 s. Quem tem
/// modelo reserva vai direto a ele, sem mandar nada ao que está fora do ar.
#[tokio::test]
async fn com_reserva_nao_fica_na_fila_do_provedor_fora_do_ar() {
    use zylos_pensar::governo::{Desfecho, Governo};
    let v = Vistas::default();
    let end = subir(&v).await;
    for _ in 0..4 {
        Governo::global().anotar("fora-fila", Desfecho::Cota, std::time::Instant::now(), 1.0);
    }
    let c = CerebroComReserva::novo(vec![
        Arc::new(cerebro_de("fora-fila", &end, &["principal"])),
        Arc::new(cerebro_de("reserva-fila", &end, &["reserva"])),
    ]);
    let pergunta = [Mensagem::usuario("oi")];
    tokio::time::timeout(Duration::from_secs(5), c.pensar("", &pergunta, &[]))
        .await
        .expect("não esperou a fila")
        .unwrap();
    assert_eq!(c.provedor(), "reserva-fila");
    assert_eq!(*v.0.lock().unwrap(), ["reserva"]);
}
