//! Reação do laço a resposta vazia, cortada e modelo desconhecido (F79.3).

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::*;
use zylos_ferramentas::Registro;
use zylos_pensar::bots::SecaoAprovacao;
use zylos_pensar::chaves::ler_chave;
use zylos_pensar::provedores::{Lingua, Provedor};
use zylos_pensar::BotPronto;

const CHAVE: &str = "sk-teste-segredo-1234567890";

#[derive(Clone, Default)]
struct Estado {
    vez: Arc<AtomicUsize>,
    corpos: Arc<Mutex<Vec<Value>>>,
}

async fn anthropic(State(s): State<Estado>, Json(v): Json<Value>) -> axum::response::Response {
    use axum::response::IntoResponse;
    let n = s.vez.fetch_add(1, Ordering::SeqCst);
    s.corpos.lock().unwrap().push(v);
    if n == 0 {
        return Json(json!({
         "type": "message",
         "role": "assistant",
         "content": [{"type": "text", "text": "começo"}],
         "stop_reason": "max_tokens",
        "usage": {"input_tokens": 10, "output_tokens": 5}
        }))
        .into_response();
    }
    Json(json!({
     "type": "message",
    "role": "assistant",
    "content": [{"type": "text", "text": "fim"}],
     "stop_reason": "end_turn",
    "usage": {"input_tokens": 10, "output_tokens": 5}
    }))
    .into_response()
}

async fn openai_reserva(State(s): State<Estado>, Json(v): Json<Value>) -> Json<Value> {
    s.vez.fetch_add(1, Ordering::SeqCst);
    s.corpos.lock().unwrap().push(v);
    Json(json!({
        "choices": [{
            "message": {"role": "assistant", "content": "resposta da reserva"},
            "finish_reason": "stop"
        }]
    }))
}

async fn openai_vazia_sempre(
    State(s): State<Estado>,
    Json(v): Json<Value>,
) -> axum::response::Response {
    use axum::response::IntoResponse;
    s.vez.fetch_add(1, Ordering::SeqCst);
    s.corpos.lock().unwrap().push(v);
    Json(json!({
    "choices": [{
    "message": {"role": "assistant", "content": ""},
    "finish_reason": "stop"
    }]
    }))
    .into_response()
}

async fn openai_desconhecido(
    State(s): State<Estado>,
    Json(v): Json<Value>,
) -> axum::response::Response {
    use axum::response::IntoResponse;
    s.vez.fetch_add(1, Ordering::SeqCst);
    s.corpos.lock().unwrap().push(v);
    (StatusCode::NOT_FOUND, "model_not_found: unknown model 'm'").into_response()
}

async fn modelos_falsos() -> Json<Value> {
    Json(json!({
     "object": "list",
    "data": [
      {"id": "gpt-4o-mini"},
     {"id": "gpt-4o"},
      {"id": "claude-sonnet-4-5"}
    ]
    }))
}

async fn openai_contexto_cheio(State(s): State<Estado>) -> (StatusCode, &'static str) {
    s.vez.fetch_add(1, Ordering::SeqCst);
    (
        StatusCode::BAD_REQUEST,
        "prompt is too long: 40000 tokens > 32768 maximum",
    )
}

async fn subir(app: Router) -> String {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://{}/v1", l.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

fn bot(endereco: String, lingua: Lingua) -> BotPronto {
    let chave = ler_chave(Path::new("/nao/existe/.env"), "K", &|_| {
        Some(CHAVE.to_string())
    })
    .unwrap();
    let mut provedor = Provedor::novo("falso", lingua, &endereco, Some("K"));
    provedor.suporta_ferramentas = zylos_pensar::provedores::SuporteFerramentas::Sim;
    BotPronto {
        bot: zylos_pensar::bots::Bot {
            nome: "calc".into(),
            provedor: "falso".into(),
            modelo: Some("m".into()),
            nome_exibicao: None,
            alma: "Você calcula.".into(),
            agente: Default::default(),
        },
        provedor,
        modelo: "m".into(),
        chave,
        chaves_extra: Vec::new(),
        tempo_limite: Duration::from_secs(5),
    }
}

fn pedido() -> PedidoExecucao {
    PedidoExecucao {
        bot: "calc".into(),
        sistema: "Você calcula.".into(),
        tarefa: "oi".into(),
        historico: vec![],
        limites: Limites::default(),
        aprovacao: SecaoAprovacao::default(),
        conversa_id: None,
        espaco_modo: Default::default(),
    }
}

fn rapido() -> Repeticao {
    Repeticao {
        tentativas: 3,
        espera_inicial: Duration::from_millis(10),
        espera_maxima: Duration::from_secs(120),
    }
}

#[tokio::test]
async fn cortada_sobe_o_teto_da_ficha() {
    let s = Estado::default();
    let end = subir(
        Router::new()
            .route("/v1/messages", post(anthropic))
            .with_state(s.clone()),
    )
    .await;
    let mut b = bot(end, Lingua::AnthropicMessages);
    b.provedor.max_saida = Some(9_000);
    let c = CerebroProvedor::novo(reqwest::Client::new(), &b).com_repeticao(rapido());
    let a = Agente::novo(Arc::new(c), Registro::com_embutidas());
    let e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
    let corpos = s.corpos.lock().unwrap();
    assert_eq!(corpos.len(), 2);
    assert_eq!(corpos[1]["max_tokens"], 9_000);
}

#[tokio::test]
async fn vazia_duas_vezes_usa_a_reserva() {
    let s1 = Estado::default();
    let end1 = subir(
        Router::new()
            .route("/v1/chat/completions", post(openai_vazia_sempre))
            .with_state(s1.clone()),
    )
    .await;
    let s2 = Estado::default();
    let end2 = subir(
        Router::new()
            .route("/v1/chat/completions", post(openai_reserva))
            .with_state(s2.clone()),
    )
    .await;
    let principal = CerebroProvedor::novo(reqwest::Client::new(), &bot(end1, Lingua::OpenaiChat))
        .com_repeticao(rapido())
        .em_arc();
    let reserva = CerebroProvedor::novo(reqwest::Client::new(), &bot(end2, Lingua::OpenaiChat))
        .com_repeticao(rapido())
        .em_arc();
    let a = Agente::novo(
        Arc::new(CerebroComReserva::novo(vec![principal, reserva])),
        Registro::com_embutidas(),
    );
    let e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
    assert_eq!(e.resposta.as_deref(), Some("resposta da reserva"));
    assert_eq!(s1.vez.load(Ordering::SeqCst), 2);
    assert_eq!(s2.vez.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn tudo_vazio_falha_com_resposta_vazia() {
    let s = Estado::default();
    let end = subir(
        Router::new()
            .route("/v1/chat/completions", post(openai_vazia_sempre))
            .with_state(s.clone()),
    )
    .await;
    let c = CerebroProvedor::novo(reqwest::Client::new(), &bot(end, Lingua::OpenaiChat))
        .com_repeticao(rapido());
    let a = Agente::novo(Arc::new(c), Registro::com_embutidas());
    let e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Falhou);
    assert_eq!(e.motivo_fim, Some(MotivoFim::RespostaVazia));
    assert_eq!(s.vez.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn modelo_desconhecido_cita_nome_parecido() {
    let s = Estado::default();
    let end = subir(
        Router::new()
            .route("/v1/chat/completions", post(openai_desconhecido))
            .route("/v1/models", get(modelos_falsos))
            .with_state(s.clone()),
    )
    .await;
    let mut b = bot(end, Lingua::OpenaiChat);
    b.modelo = "gpt-4o-min".into();
    let c = CerebroProvedor::novo(reqwest::Client::new(), &b).com_repeticao(rapido());
    let a = Agente::novo(Arc::new(c), Registro::com_embutidas());
    let e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.motivo_fim, Some(MotivoFim::ErroProvedor));
    let erro = e.erro.unwrap();
    assert!(erro.contains("gpt-4o-mini"), "{erro}");
}

#[tokio::test]
async fn contexto_cheio_aprende_a_janela() {
    let s = Estado::default();
    let end = subir(
        Router::new()
            .route("/v1/chat/completions", post(openai_contexto_cheio))
            .with_state(s.clone()),
    )
    .await;
    let aprendidas: Arc<Mutex<Vec<(String, String, u32)>>> = Arc::new(Mutex::new(Vec::new()));
    let guard = aprendidas.clone();
    let c = CerebroProvedor::novo(reqwest::Client::new(), &bot(end, Lingua::OpenaiChat))
        .com_repeticao(rapido())
        .com_ao_aprender_janela(Arc::new(move |p: &str, m: &str, limite: u32| {
            guard
                .lock()
                .unwrap()
                .push((p.to_string(), m.to_string(), limite));
        }));
    let a = Agente::novo(Arc::new(c), Registro::com_embutidas());
    let e = a.executar(pedido(), CancellationToken::new()).await;
    // Não há o que compactar num pedido de uma linha: falha dizendo por quê, mas aprende.
    assert_eq!(e.estado, EstadoExecucao::Falhou);
    assert_eq!(s.vez.load(Ordering::SeqCst), 1);
    assert_eq!(e.limites.max_tokens_contexto, 32_768);
    let achados = aprendidas.lock().unwrap();
    assert_eq!(achados.len(), 1);
    assert_eq!(achados[0].2, 32_768);
}
