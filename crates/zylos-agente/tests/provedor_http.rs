//! O laço inteiro contra um provedor falso via HTTP (língua OpenAI e Anthropic).

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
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
    recusa: bool,
}

async fn openai(
    State(s): State<Estado>,
    cab: HeaderMap,
    Json(corpo): Json<Value>,
) -> (StatusCode, Json<Value>) {
    assert_eq!(
        cab.get("authorization").unwrap().to_str().unwrap(),
        format!("Bearer {CHAVE}")
    );
    s.corpos.lock().unwrap().push(corpo);
    match s.vez.fetch_add(1, Ordering::SeqCst) {
        0 => (
            StatusCode::TOO_MANY_REQUESTS,
            Json(json!({"error": "devagar"})),
        ),
        1 => (
            StatusCode::OK,
            Json(json!({
                "choices": [{
                    "message": {
                        "role": "assistant",
                        "content": null,
                        "tool_calls": [{
                            "id": "call_1",
                            "type": "function",
                            "function": {
                                "name": "matematica__calcular",
                                "arguments": "{\"expressao\":\"(17*23)+sqrt(144)\"}"
                            }
                        }]
                    },
                    "finish_reason": "tool_calls"
                }],
                "usage": {"prompt_tokens": 50, "completion_tokens": 10}
            })),
        ),
        _ => (
            StatusCode::OK,
            Json(json!({
                "choices": [{
                    "message": {"role": "assistant", "content": "Dá 403."},
                    "finish_reason": "stop"
                }],
                "usage": {"prompt_tokens": 80, "completion_tokens": 5}
            })),
        ),
    }
}

async fn anthropic(
    State(s): State<Estado>,
    cab: HeaderMap,
    Json(corpo): Json<Value>,
) -> (StatusCode, Json<Value>) {
    assert_eq!(cab.get("x-api-key").unwrap().to_str().unwrap(), CHAVE);
    s.corpos.lock().unwrap().push(corpo);
    match s.vez.fetch_add(1, Ordering::SeqCst) {
        0 => (
            StatusCode::OK,
            Json(json!({
                "content": [
                    {"type": "text", "text": "Vou calcular."},
                    {"type": "tool_use", "id": "toolu_1", "name": "matematica__calcular",
                     "input": {"expressao": "(17*23)+sqrt(144)"}}
                ],
                "stop_reason": "tool_use",
                "usage": {"input_tokens": 50, "output_tokens": 10}
            })),
        ),
        _ => (
            StatusCode::OK,
            Json(json!({
                "content": [{"type": "text", "text": "Dá 403."}],
                "stop_reason": "end_turn",
                "usage": {"input_tokens": 80, "output_tokens": 5}
            })),
        ),
    }
}

async fn pensador(
    State(s): State<Estado>,
    cab: HeaderMap,
    Json(corpo): Json<Value>,
) -> (StatusCode, Json<Value>) {
    assert_eq!(
        cab.get("authorization").unwrap().to_str().unwrap(),
        format!("Bearer {CHAVE}")
    );
    let tem_tool = corpo["messages"]
        .as_array()
        .map(|ms| ms.iter().any(|m| m["role"] == "tool"))
        .unwrap_or(false);
    let tem_raciocinio = corpo["messages"]
        .as_array()
        .map(|ms| ms.iter().any(|m| m.get("reasoning_content").is_some()))
        .unwrap_or(false);
    s.corpos.lock().unwrap().push(corpo);
    if tem_raciocinio && s.recusa {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "unknown field"})),
        );
    }
    if tem_tool {
        return (
            StatusCode::OK,
            Json(json!({
             "choices": [{
              "message": { "role": "assistant", "content": "Dá 403." },
            "finish_reason": "stop"
            }]
             })),
        );
    }
    (
        StatusCode::OK,
        Json(json!({
        "choices": [{
        "message": {
        "role": "assistant",
         "content": null,
        "reasoning_content": "preciso calcular",
        "tool_calls": [{
          "id": "chamada-1",
           "type": "function",
          "function": { "name": "matematica__calcular", "arguments": "{\"expressao\": \"2+2\"}" }
         }]
        },
         "finish_reason": "tool_calls"
          }]
         })),
    )
}

async fn recusa_ecoando_chave(cab: HeaderMap) -> (StatusCode, String) {
    let k = cab
        .get("authorization")
        .map(|v| v.to_str().unwrap().to_string())
        .unwrap_or_default();
    (StatusCode::UNAUTHORIZED, format!("chave inválida: {k}"))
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

#[tokio::test]
async fn raciocinio_volta_ao_servico_que_aceita() {
    let s = Estado::default();
    let end = subir(
        Router::new()
            .route("/v1/chat/completions", post(pensador))
            .with_state(s.clone()),
    )
    .await;
    let mut pronto = bot(end, Lingua::OpenaiChat);
    pronto.provedor.devolve_raciocinio = Some(true);
    let c = CerebroProvedor::novo(reqwest::Client::new(), &pronto);
    let a = Agente::novo(Arc::new(c), Registro::com_embutidas());
    let e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
    let corpos = s.corpos.lock().unwrap();
    assert_eq!(corpos.len(), 2, "duas voltas");
    let mensagens = corpos[1]["messages"].as_array().unwrap();
    let assistente = mensagens
        .iter()
        .find(|m| m["role"] == "assistant")
        .expect("mensagem do assistente");
    assert_eq!(assistente["reasoning_content"], "preciso calcular");
}

#[tokio::test]
async fn raciocinio_recusado_e_refeito_sem_ele() {
    let s = Estado {
        recusa: true,
        ..Default::default()
    };
    let end = subir(
        Router::new()
            .route("/v1/chat/completions", post(pensador))
            .with_state(s.clone()),
    )
    .await;
    let mut pronto = bot(end, Lingua::OpenaiChat);
    pronto.provedor.devolve_raciocinio = Some(true);
    let c = CerebroProvedor::novo(reqwest::Client::new(), &pronto);
    let a = Agente::novo(Arc::new(c), Registro::com_embutidas());
    let e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
    assert_eq!(e.resposta.as_deref(), Some("Dá 403."));
    let corpos = s.corpos.lock().unwrap();
    assert_eq!(corpos.len(), 3, "primeira, recusa e refazer");
    let segundo = &corpos[1];
    let terceiro = &corpos[2];
    let mensagens = segundo["messages"].as_array().unwrap();
    let assistente = mensagens
        .iter()
        .find(|m| m["role"] == "assistant")
        .expect("mensagem do assistente");
    assert_eq!(assistente["reasoning_content"], "preciso calcular");
    let mensagens_terceiro = terceiro["messages"].as_array().unwrap();
    let assistente_terceiro = mensagens_terceiro
        .iter()
        .find(|m| m["role"] == "assistant")
        .expect("mensagem do assistente");
    assert!(assistente_terceiro.get("reasoning_content").is_none());
}

/// 304: a temperatura da ficha vai no pedido; sem ela, nada é mandado.
#[tokio::test]
async fn temperatura_da_ficha_vai_no_pedido() {
    for temperatura in [None, Some(0.5)] {
        let s = Estado::default();
        let end = subir(
            Router::new()
                .route("/v1/chat/completions", post(pensador))
                .with_state(s.clone()),
        )
        .await;
        let mut pronto = bot(end, Lingua::OpenaiChat);
        pronto.provedor.temperatura = temperatura;
        let c = CerebroProvedor::novo(reqwest::Client::new(), &pronto);
        let a = Agente::novo(Arc::new(c), Registro::com_embutidas());
        a.executar(pedido(), CancellationToken::new()).await;
        let corpos = s.corpos.lock().unwrap();
        let esperado = temperatura.map(|t| json!(t));
        assert!(!corpos.is_empty());
        for corpo in corpos.iter() {
            assert_eq!(corpo.get("temperature"), esperado.as_ref());
        }
    }
}

#[tokio::test]
async fn raciocinio_nao_volta_sem_o_campo_ligado() {
    let s = Estado::default();
    let end = subir(
        Router::new()
            .route("/v1/chat/completions", post(pensador))
            .with_state(s.clone()),
    )
    .await;
    let c = CerebroProvedor::novo(reqwest::Client::new(), &bot(end, Lingua::OpenaiChat));
    let a = Agente::novo(Arc::new(c), Registro::com_embutidas());
    let e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
    let corpos = s.corpos.lock().unwrap();
    assert_eq!(corpos.len(), 2, "duas voltas");
    assert!(!corpos[1].to_string().contains("preciso calcular"));
}

/// Modelo que não enxerga: lê uma imagem do disco e o serviço recusa a imagem.
async fn cego(State(s): State<Estado>, Json(corpo): Json<Value>) -> (StatusCode, Json<Value>) {
    let mensagens = corpo["messages"].as_array().unwrap();
    let leu = mensagens.iter().any(|m| m["role"] == "tool");
    let viu = corpo.to_string().contains("image_url");
    s.corpos.lock().unwrap().push(corpo);
    if viu && s.recusa {
        let e = json!({"error": "this model does not support image input"});
        return (StatusCode::BAD_REQUEST, Json(e));
    }
    let mensagem = if leu {
        json!({"role": "assistant", "content": "li"})
    } else {
        let funcao = json!({"name": "arquivos__ler", "arguments": "{\"caminho\":\"a.png\"}"});
        let chamada = json!({"id": "c1", "type": "function", "function": funcao});
        json!({"role": "assistant", "content": null, "tool_calls": [chamada]})
    };
    let motivo = if leu { "stop" } else { "tool_calls" };
    let corpo = json!({"choices": [{"message": mensagem, "finish_reason": motivo}]});
    (StatusCode::OK, Json(corpo))
}

async fn ler_imagem_com(recusa: bool) -> Vec<Value> {
    let s = Estado {
        recusa,
        ..Default::default()
    };
    let rota = post(cego);
    let end = subir(
        Router::new()
            .route("/v1/chat/completions", rota)
            .with_state(s.clone()),
    )
    .await;
    let pasta = tempfile::tempdir().unwrap();
    std::fs::write(pasta.path().join("a.png"), b"\x89PNG\r\n\x1a\nresto").unwrap();
    let c = CerebroProvedor::novo(reqwest::Client::new(), &bot(end, Lingua::OpenaiChat));
    let a = Agente::novo(Arc::new(c), Registro::com_nativas()).com_pasta_fixa(pasta.path());
    let e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
    let corpos = s.corpos.lock().unwrap().clone();
    corpos
}

#[tokio::test]
async fn imagem_lida_chega_ao_modelo_com_o_nome() {
    let corpos = ler_imagem_com(false).await;
    assert_eq!(corpos.len(), 2);
    let m = corpos[1]["messages"].as_array().unwrap();
    let [.., resultado, imagem] = m.as_slice() else {
        panic!("{m:?}")
    };
    assert!(resultado["content"].as_str().unwrap().contains("a.png"));
    assert_eq!(imagem["role"], "user");
    assert_eq!(imagem["content"][1]["type"], "image_url");
}

#[tokio::test]
async fn modelo_que_nao_enxerga_recebe_o_aviso() {
    let corpos = ler_imagem_com(true).await;
    assert_eq!(corpos.len(), 3, "a imagem recusada é refeita sem ela");
    let texto = corpos[2].to_string();
    assert!(!texto.contains("image_url"));
    assert!(
        texto.contains("imagem que você não consegue ver"),
        "{texto}"
    );
}

fn pedido() -> PedidoExecucao {
    PedidoExecucao {
        bot: "calc".into(),
        sistema: "Você calcula.".into(),
        tarefa: "Quanto é (17*23)+sqrt(144)?".into(),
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
async fn openai_com_429_e_ferramenta() {
    let s = Estado::default();
    let end = subir(
        Router::new()
            .route("/v1/chat/completions", post(openai))
            .with_state(s.clone()),
    )
    .await;
    let c = CerebroProvedor::novo(reqwest::Client::new(), &bot(end, Lingua::OpenaiChat))
        .com_repeticao(rapido());
    let a = Agente::novo(Arc::new(c), Registro::com_embutidas());
    let e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
    assert_eq!(e.resposta.as_deref(), Some("Dá 403."));
    assert_eq!(e.gasto.tokens_entrada, 130);
    let corpos = s.corpos.lock().unwrap();
    assert_eq!(corpos.len(), 3, "429 + duas voltas");
    // Ferramentas foram oferecidas com o nome do fio (curto quando não há ambiguidade, F25.2).
    let nomes: Vec<&str> = corpos[1]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["function"]["name"].as_str().unwrap())
        .collect();
    assert!(nomes.contains(&"calcular"), "{nomes:?}");
    // A terceira chamada leva o resultado da ferramenta.
    let ultima = corpos[2]["messages"].as_array().unwrap().last().unwrap();
    assert_eq!(ultima["role"], "tool");
    assert_eq!(ultima["tool_call_id"], "call_1");
    assert_eq!(ultima["content"], "403");
}

#[tokio::test]
async fn anthropic_com_ferramenta() {
    let s = Estado::default();
    let end = subir(
        Router::new()
            .route("/v1/messages", post(anthropic))
            .with_state(s.clone()),
    )
    .await;
    let c = CerebroProvedor::novo(reqwest::Client::new(), &bot(end, Lingua::AnthropicMessages));
    let a = Agente::novo(Arc::new(c), Registro::com_embutidas());
    let e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
    let corpos = s.corpos.lock().unwrap();
    let ultima = corpos[1]["messages"].as_array().unwrap().last().unwrap();
    assert_eq!(ultima["role"], "user");
    assert_eq!(ultima["content"][0]["type"], "tool_result");
    assert_eq!(ultima["content"][0]["tool_use_id"], "toolu_1");
}

#[tokio::test]
async fn chave_nunca_aparece_no_erro() {
    let end = subir(Router::new().route("/v1/chat/completions", post(recusa_ecoando_chave))).await;
    let c = CerebroProvedor::novo(reqwest::Client::new(), &bot(end, Lingua::OpenaiChat))
        .com_repeticao(rapido());
    let a = Agente::novo(Arc::new(c), Registro::com_embutidas());
    let e = a.executar(pedido(), CancellationToken::new()).await;
    assert_eq!(e.motivo_fim, Some(MotivoFim::ErroProvedor));
    let tudo = serde_json::to_string(&e).unwrap();
    assert!(!tudo.contains(CHAVE), "a chave vazou: {tudo}");
    assert!(e.erro.unwrap().contains("401"));
}

/// F34.10: uma recusa por vez, com o cabeçalho que o pedido de teste mandar; depois responde.
#[derive(Clone, Default)]
struct Recusas {
    vez: Arc<AtomicUsize>,
    /// (status, corpo, retry-after) das recusas antes da resposta boa.
    roteiro: Arc<Vec<(u16, &'static str, Option<&'static str>)>>,
}

async fn recusa_e_responde(State(s): State<Recusas>) -> axum::response::Response {
    use axum::response::IntoResponse;
    let n = s.vez.fetch_add(1, Ordering::SeqCst);
    match s.roteiro.get(n) {
        Some((status, corpo, retry)) => {
            let mut r = (StatusCode::from_u16(*status).unwrap(), corpo.to_string()).into_response();
            if let Some(v) = retry {
                r.headers_mut().insert("retry-after", v.parse().unwrap());
            }
            r
        }
        None => Json(json!({
            "choices": [{
                "message": {"role": "assistant", "content": "voltei"},
                "finish_reason": "stop"
            }]
        }))
        .into_response(),
    }
}

async fn cerebro_com(
    roteiro: Vec<(u16, &'static str, Option<&'static str>)>,
) -> (Recusas, CerebroProvedor) {
    let s = Recusas {
        roteiro: Arc::new(roteiro),
        ..Default::default()
    };
    let end = subir(
        Router::new()
            .route("/v1/chat/completions", post(recusa_e_responde))
            .with_state(s.clone()),
    )
    .await;
    let c = CerebroProvedor::novo(reqwest::Client::new(), &bot(end, Lingua::OpenaiChat))
        .com_repeticao(rapido());
    (s, c)
}

#[tokio::test]
async fn espera_ate_o_reset_do_cabecalho() {
    let (s, c) = cerebro_com(vec![(429, "devagar", Some("1"))]).await;
    let t = std::time::Instant::now();
    let r = c.pensar("s", &[], &[]).await;
    assert!(r.is_ok(), "{r:?}");
    // O backoff seria 10 ms; o provedor mandou esperar 1 s.
    assert!(
        t.elapsed() >= Duration::from_millis(900),
        "{:?}",
        t.elapsed()
    );
    assert_eq!(s.vez.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn cota_esgotada_nao_martela_o_provedor() {
    let (s, c) = cerebro_com(vec![
        (429, "{\"error\":{\"code\":\"insufficient_quota\"}}", None),
        (429, "{\"error\":{\"code\":\"insufficient_quota\"}}", None),
        (429, "{\"error\":{\"code\":\"insufficient_quota\"}}", None),
    ])
    .await;
    let r = c.pensar("s", &[], &[]).await;
    assert!(r.is_err());
    assert_eq!(s.vez.load(Ordering::SeqCst), 1, "repetiu a recusa de cota");
    // O conselho (F34.11) vê o provedor como sem cota.
    assert!(cerebro::capacidades().sem_cota_ate("falso").is_some());
}

#[tokio::test]
async fn sem_saldo_vira_cartao_e_429_nao() {
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let (_, c) = cerebro_com(vec![
        (429, "rate limit", Some("0")),
        (402, "{\"error\":\"payment required\"}", Some("0")),
    ])
    .await;
    let r = cerebro::AVISOS_ESPERA
        .scope(tx, c.pensar("s", &[], &[]))
        .await;
    assert!(r.is_ok(), "{r:?}");
    let mut avisos = Vec::new();
    while let Ok(a) = rx.try_recv() {
        avisos.push(a);
    }
    let saldo: Vec<_> = avisos.iter().filter(|a| a.motivo == "sem_saldo").collect();
    assert_eq!(saldo.len(), 1, "só o 402 marca, o 429 não");
    assert!(saldo[0].desde.as_deref().is_some_and(|d| d.contains(':')));
}

#[tokio::test]
async fn reset_longe_demais_sobe_na_hora() {
    let (s, c) = cerebro_com(vec![(429, "devagar", Some("3600"))]).await;
    let t = std::time::Instant::now();
    let r = c.pensar("s", &[], &[]).await;
    match r {
        Err(zylos_pensar::linguas::ErroProvedor::Recusou { espera_s, .. }) => {
            assert_eq!(espera_s, Some(3600))
        }
        outro => panic!("esperava recusa, veio {outro:?}"),
    }
    assert!(t.elapsed() < Duration::from_secs(2));
    assert_eq!(s.vez.load(Ordering::SeqCst), 1);
}

/// F39.95: o provedor recusou o conteúdo uma vez; o mesmo conteúdo não vai de novo à rede.
#[tokio::test]
async fn conteudo_recusado_nao_vai_de_novo_ao_provedor() {
    let vezes = Arc::new(AtomicUsize::new(0));
    let v = vezes.clone();
    let app = Router::new().route(
        "/v1/chat/completions",
        post(move || {
            let v = v.clone();
            async move {
                v.fetch_add(1, Ordering::SeqCst);
                Json(json!({
                    "choices": [{
                        "message": {"role": "assistant", "content": ""},
                        "finish_reason": "content_filter"
                    }],
                    "usage": {"prompt_tokens": 30, "completion_tokens": 0}
                }))
            }
        }),
    );
    let end = subir(app).await;
    let c = CerebroProvedor::novo(reqwest::Client::new(), &bot(end, Lingua::OpenaiChat));
    let pedido = |extra: &str| {
        vec![
            zylos_pensar::conversa::Mensagem::usuario(extra),
            zylos_pensar::conversa::Mensagem::usuario(
                "um conteúdo que este provedor recusa sempre",
            ),
        ]
    };
    let r1 = c
        .pensar("s", &pedido("primeira conversa"), &[])
        .await
        .unwrap();
    assert_eq!(
        r1.motivo_parada,
        zylos_pensar::conversa::MotivoParada::Recusa
    );
    assert_eq!(vezes.load(Ordering::SeqCst), 1);
    let r2 = c.pensar("s", &pedido("outra conversa"), &[]).await.unwrap();
    assert_eq!(
        r2.motivo_parada,
        zylos_pensar::conversa::MotivoParada::Recusa
    );
    assert!(r2.texto().contains("já recusou"), "{}", r2.texto());
    assert_eq!(vezes.load(Ordering::SeqCst), 1, "não podia ter ido à rede");
    // Conteúdo novo vai normalmente.
    c.pensar(
        "s",
        &[zylos_pensar::conversa::Mensagem::usuario(
            "outra pergunta qualquer, bem diferente",
        )],
        &[],
    )
    .await
    .unwrap();
    assert_eq!(vezes.load(Ordering::SeqCst), 2);
}
