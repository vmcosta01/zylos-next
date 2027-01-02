//! Visor quadro a quadro (F25.1m). Aceite do plano: uma execução com 20 capturas é navegável
//! quadro a quadro. Uma ferramenta de teste devolve uma imagem por chamada; o modelo falso a
//! chama 4 vezes por volta, em 5 voltas. A API lista os 20 quadros em ordem, cada um com o passo
//! e o instante, as métricas dos passos no mesmo eixo, e serve cada imagem.
//!
//! De fábrica as imagens não ficam depois da tarefa (defeito 334); este binário liga a opção
//! de guardar por 7 dias, que é o caso em que o visor tem o que mostrar.

#![allow(
    unsafe_code,
    reason = "set_var no processo deste binário, que tem um teste só"
)]

use std::time::Duration;

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{header, Method, Request};
use axum::{routing::post, Json, Router};
use base64::Engine;
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro, Saida};
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::conversa::Parte;
use zylos_pensar::Config;

struct Foto(Perfil);

fn png_falso(n: u64) -> Vec<u8> {
    let mut v = b"\x89PNG\r\n\x1a\nquadro-".to_vec();
    v.extend(n.to_string().bytes());
    v
}

#[async_trait]
impl Ferramenta for Foto {
    fn perfil(&self) -> &Perfil {
        &self.0
    }
    async fn executar(&self, a: Value, _ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let n = a["n"].as_u64().unwrap_or(0);
        Ok(Saida {
            partes: vec![
                Parte::texto(format!("foto {n}")),
                Parte::Imagem {
                    mime: "image/png".into(),
                    base64: base64::engine::general_purpose::STANDARD.encode(png_falso(n)),
                },
            ],
            dados: None,
            completa: None,
        })
    }
}

async fn subir_modelo() -> String {
    let app = Router::new().route(
        "/v1/chat/completions",
        post(|Json(c): Json<Value>| async move {
            let msgs = c["messages"].as_array().unwrap();
            let feitas = msgs.iter().filter(|m| m["role"] == "tool").count() as u64;
            let nome = c["tools"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|t| t["function"]["name"].as_str())
                .find(|n| n.ends_with("foto"))
                .unwrap_or("tela.foto")
                .to_string();
            if feitas >= 20 {
                return Json(json!({
                    "choices": [{"message": {"content": "Tirei as 20 fotos."}, "finish_reason": "stop"}],
                    "usage": {"prompt_tokens": 50, "completion_tokens": 5}
                }));
            }
            let tc: Vec<Value> = (1..=4)
                .map(|k| {
                    let n = feitas + k;
                    json!({"id": format!("c{n}"), "type": "function", "function": {"name": nome, "arguments": json!({"n": n}).to_string()}})
                })
                .collect();
            Json(json!({
                "choices": [{"message": {"content": null, "tool_calls": tc}, "finish_reason": "tool_calls"}],
                "usage": {"prompt_tokens": 100 + feitas * 10, "completion_tokens": 20}
            }))
        }),
    );
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://{}", l.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

async fn pedir(
    app: &Router,
    metodo: Method,
    uri: &str,
    corpo: Option<Value>,
) -> (u16, Vec<u8>, String) {
    let mut r = Request::builder().method(metodo).uri(uri);
    if corpo.is_some() {
        r = r.header(header::CONTENT_TYPE, "application/json");
    }
    let r = r
        .body(Body::from(corpo.map(|c| c.to_string()).unwrap_or_default()))
        .unwrap();
    let resp = app.clone().oneshot(r).await.unwrap();
    let s = resp.status().as_u16();
    let tipo = resp
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_string();
    let b = axum::body::to_bytes(resp.into_body(), 1 << 22)
        .await
        .unwrap();
    (s, b.to_vec(), tipo)
}

async fn json_de(app: &Router, metodo: Method, uri: &str, corpo: Option<Value>) -> Value {
    serde_json::from_slice(&pedir(app, metodo, uri, corpo).await.1).unwrap_or(Value::Null)
}

#[tokio::test]
async fn execucao_com_20_capturas_e_navegavel_quadro_a_quadro() {
    // SAFETY: binário com um teste só; nenhuma outra thread lê o ambiente neste ponto.
    unsafe { std::env::set_var("ZYLOS_GUARDAR_IMAGENS_DIAS", "7") };
    let modelo = subir_modelo().await;
    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        d.path().join("provedores.toml"),
        format!("[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{modelo}/v1\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n"),
    )
    .unwrap();
    std::fs::write(d.path().join(".env"), "FALSA_KEY=sk-falsa\n").unwrap();
    let b = d.path().join("bots").join("fotografo");
    std::fs::create_dir_all(&b).unwrap();
    std::fs::write(
        b.join("bot.toml"),
        "provedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"tela.*\"]\n",
    )
    .unwrap();
    std::fs::write(b.join("ALMA.md"), "Você tira fotos da tela.").unwrap();
    let mut reg = Registro::padrao_do_ambiente(&|_| None);
    reg.registrar(Foto(Perfil::novo(
        "tela.foto",
        "Tira uma foto da tela.",
        json!({"type": "object", "properties": {"n": {"type": "integer"}}, "required": ["n"], "additionalProperties": false}),
        Efeito::Leitura,
    )))
    .unwrap();
    let st = ExecucoesState::novo(
        Config {
            pasta_bots: d.path().join("bots"),
            arquivo_chaves: d.path().join(".env"),
            provedores_extra: Some(d.path().join("provedores.toml")),
            tempo_limite: Duration::from_secs(60),
        },
        Precos::de_json("{\"modelos\":{}}").unwrap(),
        reg,
    )
    .com_espacos(d.path().join("espacos"));
    let app = Router::new().nest(
        "/api/v1",
        create_execucoes_router(st).layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        )),
    );

    let r = json_de(
        &app,
        Method::POST,
        "/api/v1/bots/fotografo/executar",
        Some(json!({"tarefa": "Tire 20 fotos."})),
    )
    .await;
    let id = r["execucao_id"]
        .as_str()
        .unwrap_or_else(|| panic!("{r}"))
        .to_string();
    let mut e = Value::Null;
    for _ in 0..500 {
        e = json_de(&app, Method::GET, &format!("/api/v1/execucoes/{id}"), None).await;
        if matches!(
            e["estado"].as_str().unwrap_or_default(),
            "concluida" | "falhou" | "cancelada"
        ) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
    assert_eq!(e["estado"], "concluida", "{e}");

    let q = json_de(
        &app,
        Method::GET,
        &format!("/api/v1/execucoes/{id}/quadros"),
        None,
    )
    .await;
    let quadros = q["quadros"].as_array().unwrap_or_else(|| panic!("{q}"));
    assert_eq!(quadros.len(), 20, "{q}");
    // Em ordem: índice, passo e instante crescentes; cada passo de ferramenta tem uma captura.
    let mut ultimo = (-1i64, 0u64, 0i64);
    for (i, x) in quadros.iter().enumerate() {
        assert_eq!(x["indice"], i);
        assert!(x["ferramenta"].as_str().unwrap().ends_with("foto"), "{x}");
        let (p, t) = (x["passo"].as_u64().unwrap(), x["t_ms"].as_i64().unwrap());
        assert!(p > ultimo.1 && t >= ultimo.2, "{x}");
        ultimo = (i as i64, p, t);
    }
    // Quadro a quadro: cada imagem é a da chamada certa (a n-ésima foto no n-ésimo quadro).
    let mut vistos = Vec::new();
    for x in quadros {
        let arq = x["arquivo"].as_str().unwrap();
        let (s, corpo, tipo) = pedir(
            &app,
            Method::GET,
            &format!("/api/v1/execucoes/{id}/quadros/{arq}"),
            None,
        )
        .await;
        assert_eq!((s, tipo.as_str()), (200, "image/png"), "{arq}");
        vistos.push(corpo);
    }
    let mut esperados: Vec<Vec<u8>> = (1..=20).map(png_falso).collect();
    let mut v2 = vistos.clone();
    v2.sort();
    esperados.sort();
    assert_eq!(v2, esperados, "as 20 imagens, sem repetir nem faltar");
    assert_eq!(vistos[0], png_falso(1));
    assert_eq!(vistos[19], png_falso(20));
    // As métricas cobrem todos os passos no mesmo eixo (pensamentos com tokens).
    let m = q["metricas"].as_array().unwrap();
    assert_eq!(m.len(), e["passos"].as_array().unwrap().len());
    assert!(m
        .iter()
        .any(|x| x["tipo"] == "pensamento" && x["tokens_entrada"].as_u64().unwrap() >= 100));
    assert_eq!(m.iter().filter(|x| x["tipo"] == "ferramenta").count(), 20);
    assert!(q["duracao_ms"].as_i64().unwrap() >= ultimo.2);
    // O passo guarda o nome do arquivo; nome forjado e quadro que não existe são recusados.
    let (s, _, _) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/execucoes/{id}/quadros/..%2F..%2Fsegredo.png"),
        None,
    )
    .await;
    assert_eq!(s, 400);
    let (s, _, _) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/execucoes/{id}/quadros/99999-1.png"),
        None,
    )
    .await;
    assert_eq!(s, 404);
    let (s, _, _) = pedir(
        &app,
        Method::GET,
        "/api/v1/execucoes/nao-existe/quadros",
        None,
    )
    .await;
    assert_eq!(s, 404);

    // F109.3: e vira aula quando o professor passa na tarefa e o aluno não.
    let tentativa = |quem: &str, passou: bool| json!({"tarefa": "fotos", "origem": "inventada", "quem": quem, "passou": passou, "execucao": id});
    let tentativas = [
        vec![tentativa("professor", true); 3],
        vec![tentativa("aluno", false); 3],
    ]
    .concat();
    let corpo = json!({"tentativas": tentativas, "prova": 0.0});
    let a = json_de(&app, Method::POST, "/api/v1/trajetorias/aulas", Some(corpo)).await;
    let ultima = a["treino"].as_array().unwrap().last().unwrap();
    assert_eq!(ultima["momento"], "encerramento", "{a}");
    assert_eq!(a["fora"], json!([]));

    // F25.1n: a mesma execução vira um exemplo de ajuste fino (formato de chat com ferramentas).
    let t = json_de(&app, Method::GET, "/api/v1/trajetorias?validacao=0", None).await;
    assert_eq!(t["descartadas"], json!([]), "{t}");
    let ex = &t["treino"][0];
    let msgs = ex["messages"].as_array().unwrap();
    assert_eq!(msgs.iter().filter(|m| m["role"] == "tool").count(), 20);
    assert_eq!(msgs.last().unwrap()["content"], "Tirei as 20 fotos.");
    assert!(
        msgs.iter()
            .all(|m| !m.to_string().contains("iVBOR") && !m.to_string().contains("quadro-")),
        "sem imagem no treino"
    );
    assert_eq!(
        ex["tools"][0]["function"]["description"],
        "Tira uma foto da tela."
    );
    assert_eq!(t["manifesto"][0]["execucao"]["id"], id);
}
