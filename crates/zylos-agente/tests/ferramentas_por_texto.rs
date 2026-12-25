//! F28.3 e F28.4: um provedor local SEM chave e SEM chamada de ferramentas nativa (como um
//! Ollama com modelo sem template de ferramentas) completa uma tarefa com `calcular`
//! pelo modo "ferramentas por texto", depois de a sondagem `"auto"` descobrir que não há
//! suporte nativo. O bloco quebrado da primeira resposta é consertado numa nova tentativa.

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
use zylos_pensar::chaves::Segredo;
use zylos_pensar::provedores::{Lingua, Provedor, SuporteFerramentas};
use zylos_pensar::BotPronto;

#[derive(Clone, Default)]
struct Estado {
    corpos: Arc<Mutex<Vec<Value>>>,
}

fn texto(t: &str) -> (StatusCode, Json<Value>) {
    (
        StatusCode::OK,
        Json(json!({
            "choices": [{"message": {"role": "assistant", "content": t}, "finish_reason": "stop"}],
            "usage": {"prompt_tokens": 10, "completion_tokens": 5}
        })),
    )
}

/// Igual ao Ollama com um modelo sem ferramentas: `tools` no pedido → 400.
async fn ollama_sem_ferramentas(
    State(s): State<Estado>,
    cab: HeaderMap,
    Json(corpo): Json<Value>,
) -> (StatusCode, Json<Value>) {
    assert!(
        cab.get("authorization").is_none(),
        "provedor sem chave não recebe Authorization"
    );
    s.corpos.lock().unwrap().push(corpo.clone());
    if corpo.get("tools").is_some() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "registry.ollama.ai/library/pequeno:1b does not support tools"})),
        );
    }
    let msgs = corpo["messages"].as_array().unwrap();
    let ultima = msgs.last().unwrap()["content"].as_str().unwrap_or("");
    let sistema = msgs[0]["content"].as_str().unwrap_or("");
    assert!(
        sistema.contains("`calcular`"),
        "as ferramentas vão descritas no sistema"
    );
    if ultima.starts_with("Resultado da ferramenta `calcular`:") {
        let r = ultima.lines().nth(1).unwrap_or("").trim().to_string();
        return texto(&format!("Dá {r}."));
    }
    if ultima.starts_with("Seu bloco de ferramenta veio com problema") {
        return texto(
            "```json\n{\"ferramenta\": \"calcular\", \"argumentos\": {\"expressao\": \"(17*23)+sqrt(144)\"}}\n```",
        );
    }
    // Primeira tentativa: JSON quebrado (falta fechar).
    texto("{\"ferramenta\": \"calcular\", \"argumentos\": {\"expressao\": \"(17*23)+sqrt(144)\"")
}

async fn subir(s: Estado) -> String {
    let app = Router::new()
        .route("/v1/chat/completions", post(ollama_sem_ferramentas))
        .with_state(s);
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://{}/v1", l.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

fn bot(endereco: &str) -> BotPronto {
    let provedor = Provedor::novo("ollama", Lingua::OpenaiChat, endereco, None);
    assert_eq!(provedor.suporta_ferramentas, SuporteFerramentas::Auto);
    BotPronto {
        bot: zylos_pensar::bots::Bot {
            nome: "calc".into(),
            provedor: "ollama".into(),
            modelo: Some("pequeno:1b".into()),
            nome_exibicao: None,
            alma: "Você calcula.".into(),
            agente: Default::default(),
        },
        provedor,
        modelo: "pequeno:1b".into(),
        chave: Segredo::nenhum(),
        chaves_extra: Vec::new(),
        tempo_limite: Duration::from_secs(5),
    }
}

#[tokio::test]
async fn modelo_sem_tool_calling_usa_matematica_por_texto() {
    let s = Estado::default();
    let end = subir(s.clone()).await;
    let c = CerebroProvedor::novo(reqwest::Client::new(), &bot(&end));
    assert_eq!(c.modo_ferramentas(), "auto");
    let c = Arc::new(c);
    let a = Agente::novo(c.clone(), Registro::com_embutidas());
    let e = a
        .executar(
            PedidoExecucao {
                bot: "calc".into(),
                sistema: "Você calcula.".into(),
                tarefa: "Quanto é (17*23)+sqrt(144)?".into(),
                historico: vec![],
                limites: Limites::default(),
                aprovacao: SecaoAprovacao::default(),
                conversa_id: None,
                espaco_modo: Default::default(),
            },
            CancellationToken::new(),
        )
        .await;
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
    assert_eq!(e.resposta.as_deref(), Some("Dá 403."));
    assert_eq!(c.modo_ferramentas(), "texto", "a sondagem ficou guardada");
    let corpos = s.corpos.lock().unwrap();
    // sondagem (400) + bloco quebrado + conserto + resposta final.
    assert_eq!(corpos.len(), 4, "{corpos:#?}");
    assert!(
        corpos[0].get("tools").is_some(),
        "a sondagem oferece a ferramenta eco"
    );
    assert!(corpos[1..].iter().all(|c| c.get("tools").is_none()));
    // O histórico mandado ao modelo não tem tool_calls nem role "tool".
    let ultima = corpos[3]["messages"].as_array().unwrap();
    assert!(ultima
        .iter()
        .all(|m| m["role"] != "tool" && m.get("tool_calls").is_none()));
}

#[tokio::test]
async fn bot_toml_forca_modo_texto_sem_sondar() {
    let s = Estado::default();
    let end = subir(s.clone()).await;
    let c = CerebroProvedor::novo(reqwest::Client::new(), &bot(&end))
        .com_suporte_ferramentas(SuporteFerramentas::Nao);
    assert_eq!(c.modo_ferramentas(), "texto");
    let a = Agente::novo(Arc::new(c), Registro::com_embutidas());
    let e = a
        .executar(
            PedidoExecucao {
                bot: "calc".into(),
                sistema: String::new(),
                tarefa: "Quanto é (17*23)+sqrt(144)?".into(),
                historico: vec![],
                limites: Limites::default(),
                aprovacao: SecaoAprovacao::default(),
                conversa_id: None,
                espaco_modo: Default::default(),
            },
            CancellationToken::new(),
        )
        .await;
    assert_eq!(e.resposta.as_deref(), Some("Dá 403."), "{:?}", e.erro);
    let corpos = s.corpos.lock().unwrap();
    assert!(
        corpos.iter().all(|c| c.get("tools").is_none()),
        "sem sondagem"
    );
}

/// Provedor com tool calling que, na sondagem, chama outra ferramenta em vez da `eco`.
async fn nativo_desobediente(Json(corpo): Json<Value>) -> (StatusCode, Json<Value>) {
    if corpo.get("tools").is_none() {
        return texto("veio sem ferramentas");
    }
    let tem_resultado = corpo["messages"]
        .as_array()
        .unwrap()
        .iter()
        .any(|m| m["role"] == "tool");
    if tem_resultado {
        return texto("pronto");
    }
    (
        StatusCode::OK,
        Json(json!({
            "choices": [{"message": {"role": "assistant", "content": null, "tool_calls": [{
                "id": "c1", "type": "function",
                "function": {"name": "matematica.calcular", "arguments": "{\"expressao\":\"1+1\"}"}
            }]}, "finish_reason": "tool_calls"}],
            "usage": {"prompt_tokens": 10, "completion_tokens": 5}
        })),
    )
}

#[tokio::test]
async fn sondagem_aceita_chamada_nativa_de_outra_ferramenta() {
    // Achado pelos testes de caos (F13.8 + F28A): só aceitar a `eco` mandava para o modo
    // texto um provedor que chama ferramentas nativamente.
    let app = Router::new().route("/v1/chat/completions", post(nativo_desobediente));
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://{}/v1", l.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    let c = Arc::new(CerebroProvedor::novo(reqwest::Client::new(), &bot(&end)));
    let a = Agente::novo(c.clone(), Registro::com_embutidas());
    let e = a
        .executar(
            PedidoExecucao {
                bot: "calc".into(),
                sistema: "Você calcula.".into(),
                tarefa: "1+1?".into(),
                historico: vec![],
                limites: Limites::default(),
                aprovacao: SecaoAprovacao::default(),
                conversa_id: None,
                espaco_modo: Default::default(),
            },
            CancellationToken::new(),
        )
        .await;
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
    assert_eq!(e.resposta.as_deref(), Some("pronto"));
    assert_eq!(c.modo_ferramentas(), "nativo");
}

/// Na primeira sondagem responde em texto; na segunda chama a ferramenta.
async fn chama_na_segunda(
    State(s): State<Estado>,
    Json(corpo): Json<Value>,
) -> (StatusCode, Json<Value>) {
    let vez = {
        let mut c = s.corpos.lock().unwrap();
        c.push(corpo.clone());
        c.len()
    };
    if vez == 1 {
        return texto("ok");
    }
    nativo_desobediente(Json(corpo)).await
}

#[tokio::test]
async fn uma_sondagem_em_texto_nao_condena_o_modelo() {
    // Rodada 6, item 73: uma resposta em texto por acaso deixava o modelo no modo por texto
    // até reiniciar o gateway.
    let s = Estado::default();
    let app = Router::new()
        .route("/v1/chat/completions", post(chama_na_segunda))
        .with_state(s.clone());
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://{}/v1", l.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    let c = Arc::new(CerebroProvedor::novo(reqwest::Client::new(), &bot(&end)));
    let a = Agente::novo(c.clone(), Registro::com_embutidas());
    let e = a
        .executar(
            PedidoExecucao {
                bot: "calc".into(),
                sistema: "Você calcula.".into(),
                tarefa: "1+1?".into(),
                historico: vec![],
                limites: Limites::default(),
                aprovacao: SecaoAprovacao::default(),
                conversa_id: None,
                espaco_modo: Default::default(),
            },
            CancellationToken::new(),
        )
        .await;
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
    assert_eq!(c.modo_ferramentas(), "nativo");
}

/// Modelo que raciocina: na sondagem gasta o teto de saída pensando e para por limite, sem
/// chamar a ferramenta. Isso não prova falta de suporte: a execução segue no nativo e a
/// sondagem não fica guardada (sonda de novo na próxima).
async fn raciocina_e_corta(
    State(s): State<Estado>,
    Json(corpo): Json<Value>,
) -> (StatusCode, Json<Value>) {
    s.corpos.lock().unwrap().push(corpo.clone());
    if corpo.get("tools").is_some() && corpo["messages"].as_array().unwrap().len() == 1 {
        return (
            StatusCode::OK,
            Json(json!({
                "choices": [{"message": {"role": "assistant", "content": ""}, "finish_reason": "length"}],
                "usage": {"prompt_tokens": 10, "completion_tokens": 64}
            })),
        );
    }
    texto("Pronto.")
}

#[tokio::test]
async fn sondagem_cortada_por_limite_fica_no_nativo() {
    let s = Estado::default();
    let app = Router::new()
        .route("/v1/chat/completions", post(raciocina_e_corta))
        .with_state(s.clone());
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://{}/v1", l.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    let c = Arc::new(CerebroProvedor::novo(reqwest::Client::new(), &bot(&end)));
    let a = Agente::novo(c.clone(), Registro::com_embutidas());
    let e = a
        .executar(
            PedidoExecucao {
                bot: "calc".into(),
                sistema: String::new(),
                tarefa: "Diga pronto.".into(),
                historico: vec![],
                limites: Limites::default(),
                aprovacao: SecaoAprovacao::default(),
                conversa_id: None,
                espaco_modo: Default::default(),
            },
            CancellationToken::new(),
        )
        .await;
    assert_eq!(e.resposta.as_deref(), Some("Pronto."), "{:?}", e.erro);
    assert_eq!(
        c.modo_ferramentas(),
        "auto",
        "sondagem inconclusiva não fica guardada"
    );
    let corpos = s.corpos.lock().unwrap();
    let teto = corpos[0]["max_tokens"]
        .as_u64()
        .or_else(|| corpos[0]["max_completion_tokens"].as_u64());
    assert!(
        teto.unwrap_or(0) >= 1024,
        "sondagem com teto curto: {:?}",
        corpos[0]
    );
    assert!(
        corpos[1].get("tools").is_some(),
        "depois da sondagem, ferramentas nativas"
    );
}
