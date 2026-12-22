//! Pesquisa profunda e instantâneos do espaço (F25.1d), com modelo e web falsos nesta máquina.
//!
//! - O bot `pesquisa` (`[pesquisa] min_fontes = 20`) divide a pergunta em 4 temas e delega cada
//!   um a um subagente, que busca, lê 5 páginas e devolve só os achados. O primeiro relatório
//!   cita uma URL inventada e 19 fontes; a conferência devolve ao modelo, e o segundo passa com
//!   20 fontes lidas de verdade. O contexto dos subagentes (o texto das páginas) nunca chega ao
//!   modelo do pai.
//! - O bot `escritor` escreve e edita um arquivo; a API lista os instantâneos por passo, mostra
//!   o arquivo em cada um, o diff, e volta o espaço ao estado inicial.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::Body;
use axum::extract::Query;
use axum::http::{header, Method, Request};
use axum::response::Html;
use axum::routing::get;
use axum::{routing::post, Json, Router};
use serde_json::{json, Value};
use tower::ServiceExt;
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

async fn subir(app: Router) -> String {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://{}", l.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

/// SearXNG falso (`/search?format=json`) e 20 páginas com um marcador no texto.
async fn subir_web() -> String {
    let base = Arc::new(Mutex::new(String::new()));
    let b2 = base.clone();
    let app = Router::new()
        .route(
            "/search",
            get(move |Query(q): Query<std::collections::HashMap<String, String>>| {
                let base = b2.lock().unwrap().clone();
                async move {
                    let k: usize = q["q"]
                        .trim_start_matches("tema ")
                        .parse()
                        .unwrap_or(1);
                    let r: Vec<Value> = (0..5)
                        .map(|j| {
                            let n = (k - 1) * 5 + j + 1;
                            json!({"title": format!("Página {n}"), "url": format!("{base}/p/{n}"), "content": format!("trecho {n}")})
                        })
                        .collect();
                    Json(json!({"results": r}))
                }
            }),
        )
        .route(
            "/p/:n",
            get(|axum::extract::Path(n): axum::extract::Path<u32>| async move {
                Html(format!(
                    "<html><head><title>Página {n}</title></head><body><article><h1>Estudo {n}</h1>\
                     <p>CONTEUDO-INTEGRAL-{n}: o estudo número {n} mediu o efeito com cuidado e \
                     registrou todos os números num apêndice longo que só interessa a quem leu.</p>\
                     <p>O resultado principal do estudo {n} é que o efeito existe e vale {n} por cento, \
                     com intervalo de confiança apertado e amostra grande.</p></article></body></html>"
                ))
            }),
        );
    let end = subir(app).await;
    *base.lock().unwrap() = end.clone();
    end
}

fn chamadas(cs: Vec<(String, &str, Value)>) -> Json<Value> {
    let tc: Vec<Value> = cs
        .into_iter()
        .map(|(id, nome, a)| {
            json!({"id": id, "type": "function", "function": {"name": nome, "arguments": a.to_string()}})
        })
        .collect();
    Json(json!({
        "choices": [{"message": {"content": null, "tool_calls": tc}, "finish_reason": "tool_calls"}],
        "usage": {"prompt_tokens": 100, "completion_tokens": 20}
    }))
}

fn texto(t: &str) -> Json<Value> {
    Json(json!({
        "choices": [{"message": {"content": t}, "finish_reason": "stop"}],
        "usage": {"prompt_tokens": 100, "completion_tokens": 20}
    }))
}

/// O nome da ferramenta como o provedor vê (pode vir encurtado pela economia de tokens).
fn nome(c: &Value, fim: &str) -> String {
    c["tools"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|t| t["function"]["name"].as_str())
        .find(|n| n.ends_with(fim))
        .unwrap_or(fim)
        .to_string()
}

fn relatorio(urls: &[String], extra: Option<&str>) -> String {
    let mut s = String::from("# Relatório\n\n");
    for (i, _) in urls.iter().enumerate() {
        s.push_str(&format!(
            "O estudo {} confirma o efeito [{}].\n",
            i + 1,
            i + 1
        ));
    }
    let mut lista: Vec<String> = urls.to_vec();
    if let Some(x) = extra {
        s.push_str(&format!("Outro achado [{}].\n", urls.len() + 1));
        lista.push(x.to_string());
    }
    s.push_str("\n## Fontes\n\n");
    for (i, u) in lista.iter().enumerate() {
        s.push_str(&format!("[{}] Estudo — {u}\n", i + 1));
    }
    s
}

/// Modelo falso. `vazou` marca se o texto das páginas chegou ao modelo do pai.
async fn subir_modelo(vazou: Arc<Mutex<bool>>) -> String {
    let app = Router::new().route(
        "/v1/chat/completions",
        post(move |Json(c): Json<Value>| {
            let vazou = vazou.clone();
            async move {
                let msgs = c["messages"].as_array().unwrap().clone();
                let sistema = msgs[0]["content"].as_str().unwrap_or("").to_string();
                let ultima = msgs.last().unwrap().clone();
                let conteudo = ultima["content"].as_str().unwrap_or("").to_string();
                let tudo = serde_json::to_string(&msgs).unwrap();
                // Segunda checagem de injeção (F65.10): lê o conteúdo de fora de propósito.
                if sistema.contains("classificador de segurança") {
                    return texto("L");
                }
                if sistema.contains("Você escreve arquivos") {
                    let n = msgs.iter().filter(|m| m["role"] == "tool").count();
                    let ed = nome(&c, "editar");
                    let es = nome(&c, "escrever");
                    return match n {
                        0 => chamadas(vec![("w1".into(), es.as_str(), json!({"caminho": "notas.md", "conteudo": "# Notas\nversão um\n"}))]),
                        1 => chamadas(vec![("w2".into(), ed.as_str(), json!({"caminho": "notas.md", "antigo": "versão um", "novo": "versão dois"}))]),
                        _ => texto("Escrevi as notas."),
                    };
                }
                if sistema.contains("subagente de pesquisa") {
                    if msgs.iter().any(|m| m["role"] == "tool" && m["content"].as_str().unwrap_or("").contains("CONTEUDO-INTEGRAL")) {
                        let urls: Vec<String> = msgs
                            .iter()
                            .filter_map(|m| m["content"].as_str())
                            .filter_map(|t| t.lines().find_map(|l| l.strip_prefix("Fonte: ").map(str::to_string)))
                            .collect();
                        let achados: Vec<String> = urls.iter().map(|u| format!("- o efeito existe ({u})")).collect();
                        return texto(&format!("Achados:\n{}", achados.join("\n")));
                    }
                    if ultima["role"] == "tool" {
                        let ler = nome(&c, "ler");
                        let urls: Vec<String> = conteudo
                            .lines()
                            .map(str::trim)
                            .filter(|l| l.starts_with("http"))
                            .map(str::to_string)
                            .collect();
                        assert_eq!(urls.len(), 5, "{conteudo}");
                        return chamadas(
                            urls.iter()
                                .enumerate()
                                .map(|(i, u)| (format!("l{i}-{}", u.len()), ler.as_str(), json!({"url": u})))
                                .collect(),
                        );
                    }
                    let tema = conteudo.trim_start_matches("Pesquise o ").to_string();
                    let buscar = nome(&c, "buscar");
                    return chamadas(vec![("b1".into(), buscar.as_str(), json!({"consulta": tema}))]);
                }
                // Pai.
                if tudo.contains("CONTEUDO-INTEGRAL") {
                    *vazou.lock().unwrap() = true;
                }
                if ultima["role"] == "user" && conteudo.contains("Conferi as citações") {
                    let urls = urls_dos_achados(&msgs);
                    return texto(&relatorio(&urls, None));
                }
                if ultima["role"] == "user" {
                    let d = nome(&c, "delegar");
                    return chamadas(
                        (1..=4)
                            .map(|k| (format!("d{k}"), d.as_str(), json!({"perfil": "pesquisador-web", "tarefa": format!("Pesquise o tema {k}")})))
                            .collect(),
                    );
                }
                let urls = urls_dos_achados(&msgs);
                assert_eq!(urls.len(), 20, "{urls:?}");
                // Primeira versão: esquece uma fonte e inventa outra.
                texto(&relatorio(&urls[..19], Some("https://inventada.example/estudo")))
            }
        }),
    );
    subir(app).await
}

fn urls_dos_achados(msgs: &[Value]) -> Vec<String> {
    let mut v: Vec<String> = msgs
        .iter()
        .filter(|m| m["role"] == "tool")
        .filter_map(|m| m["content"].as_str())
        .flat_map(|t| {
            t.lines()
                .filter_map(|l| {
                    l.split_once('(')
                        .map(|(_, r)| r.trim_end_matches(')').to_string())
                })
                .filter(|u| u.contains("/p/"))
                .collect::<Vec<_>>()
        })
        .collect();
    v.sort();
    v.dedup();
    v
}

async fn pedir(app: &Router, metodo: Method, uri: &str, corpo: Option<Value>) -> (u16, String) {
    let mut r = Request::builder().method(metodo).uri(uri);
    if corpo.is_some() {
        r = r.header(header::CONTENT_TYPE, "application/json");
    }
    let r = r
        .body(Body::from(corpo.map(|c| c.to_string()).unwrap_or_default()))
        .unwrap();
    let resp = app.clone().oneshot(r).await.unwrap();
    let s = resp.status().as_u16();
    let b = axum::body::to_bytes(resp.into_body(), 1 << 22)
        .await
        .unwrap();
    (s, String::from_utf8_lossy(&b).into_owned())
}

async fn json_de(app: &Router, metodo: Method, uri: &str, corpo: Option<Value>) -> Value {
    serde_json::from_str(&pedir(app, metodo, uri, corpo).await.1).unwrap_or(Value::Null)
}

fn montar(d: &std::path::Path, modelo: &str, web: &str) -> Router {
    std::fs::write(
        d.join("provedores.toml"),
        format!("[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{modelo}/v1\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n"),
    )
    .unwrap();
    std::fs::write(d.join(".env"), "FALSA_KEY=sk-falsa\n").unwrap();
    let bot = |nome: &str, toml: &str, alma: &str| {
        let b = d.join("bots").join(nome);
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(
            b.join("bot.toml"),
            format!("provedor = \"falso\"\nmodelo = \"m\"\n\n{toml}"),
        )
        .unwrap();
        std::fs::write(b.join("ALMA.md"), alma).unwrap();
    };
    bot(
        "pesquisa",
        "[ferramentas]\npermitidas = [\"agente.delegar\", \"web.*\"]\n\n[pesquisa]\nmin_fontes = 20\nmax_rodadas = 2\n",
        "Você coordena uma pesquisa profunda e escreve o relatório citado.",
    );
    bot(
        "pesquisador-web",
        "[ferramentas]\npermitidas = [\"web.*\"]\n",
        "Você é um subagente de pesquisa: busca, lê e devolve só os achados com a URL.",
    );
    bot(
        "escritor",
        "[ferramentas]\npermitidas = [\"arquivos.*\"]\n",
        "Você escreve arquivos.",
    );
    let web = web.to_string();
    let amb = move |k: &str| match k {
        "ZYLOS_SEARXNG_URL" => Some(web.clone()),
        "ZYLOS_BUSCA_PROVEDORES" => Some("searxng".into()),
        "ZYLOS_WEB_PERMITIR_PRIVADOS" => Some("1".into()),
        _ => None,
    };
    let st = ExecucoesState::novo(
        Config {
            pasta_bots: d.join("bots"),
            arquivo_chaves: d.join(".env"),
            provedores_extra: Some(d.join("provedores.toml")),
            tempo_limite: Duration::from_secs(60),
        },
        Precos::de_json("{\"modelos\":{}}").unwrap(),
        Registro::padrao_do_ambiente(&amb),
    )
    .com_espacos(d.join("espacos"));
    Router::new().nest(
        "/api/v1",
        create_execucoes_router(st).layer(axum::middleware::from_fn(
            zylos_gateway::identidade::modo_local,
        )),
    )
}

async fn rodar(app: &Router, bot: &str, tarefa: &str) -> Value {
    let r = json_de(
        app,
        Method::POST,
        &format!("/api/v1/bots/{bot}/executar"),
        Some(json!({"tarefa": tarefa})),
    )
    .await;
    let id = r["execucao_id"]
        .as_str()
        .unwrap_or_else(|| panic!("{r}"))
        .to_string();
    for _ in 0..500 {
        let e = json_de(app, Method::GET, &format!("/api/v1/execucoes/{id}"), None).await;
        if matches!(
            e["estado"].as_str().unwrap_or_default(),
            "concluida" | "falhou" | "cancelada" | "aguardando_aprovacao"
        ) {
            return e;
        }
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
    panic!("não terminou");
}

#[tokio::test]
async fn pesquisa_com_subagentes_e_citacoes_conferidas() {
    let vazou = Arc::new(Mutex::new(false));
    let modelo = subir_modelo(vazou.clone()).await;
    let web = subir_web().await;
    let d = tempfile::tempdir().unwrap();
    let app = montar(d.path(), &modelo, &web);
    let e = rodar(
        &app,
        "pesquisa",
        "O efeito existe? Faça uma pesquisa profunda.",
    )
    .await;
    assert_eq!(e["estado"], "concluida", "{e}");
    let c = &e["citacoes"];
    assert_eq!(c["ok"], true, "{c}");
    assert_eq!(c["fontes_validas"], 20, "{c}");
    assert_eq!(c["rodadas"], 1, "a primeira versão voltou uma vez: {c}");
    let resposta = e["resposta"].as_str().unwrap();
    assert!(!resposta.contains("inventada.example"), "{resposta}");
    assert!(resposta.contains("[20] Estudo"), "{resposta}");
    assert!(
        !*vazou.lock().unwrap(),
        "o texto das páginas lidas pelos subagentes chegou ao pai"
    );
    // Quatro subagentes, cada um com as próprias 5 leituras.
    let delegacoes = e["passos"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["detalhe"]["nome"] == "agente.delegar")
        .count();
    assert_eq!(delegacoes, 4, "{e}");
}

#[tokio::test]
async fn instantaneos_por_passo_e_restaurar() {
    let modelo = subir_modelo(Arc::default()).await;
    let d = tempfile::tempdir().unwrap();
    let app = montar(d.path(), &modelo, "http://127.0.0.1:9");
    let e = rodar(&app, "escritor", "Escreva as notas.").await;
    assert_eq!(e["estado"], "concluida", "{e}");
    let id = e["id"].as_str().unwrap().to_string();
    let l = json_de(
        &app,
        Method::GET,
        &format!("/api/v1/execucoes/{id}/instantaneos"),
        None,
    )
    .await;
    let passos: Vec<u64> = l["instantaneos"]
        .as_array()
        .unwrap_or_else(|| panic!("{l}"))
        .iter()
        .map(|i| i["passo"].as_u64().unwrap())
        .collect();
    assert_eq!(
        passos.len(),
        3,
        "o estado inicial (vazio), escrever e editar: {l}"
    );
    assert_eq!(passos[0], 0);
    assert_eq!(l["instantaneos"][0]["arquivos"], 0);
    let (p1, p2) = (passos[1], passos[2]);
    // O passo da edição aponta o instantâneo.
    let passo_ed = e["passos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["detalhe"]["id_chamada"] == "w2")
        .unwrap();
    assert_eq!(
        passo_ed["detalhe"]["instantaneo"]["alterados"],
        json!(["notas.md"])
    );
    let (s, v1) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/execucoes/{id}/instantaneos/{p1}/arquivo?caminho=notas.md"),
        None,
    )
    .await;
    assert_eq!((s, v1.as_str()), (200, "# Notas\nversão um\n"));
    let (_, v2) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/execucoes/{id}/instantaneos/{p2}/arquivo?caminho=notas.md"),
        None,
    )
    .await;
    assert_eq!(v2, "# Notas\nversão dois\n");
    let (_, df) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/execucoes/{id}/instantaneos/diff?de={p1}&ate={p2}"),
        None,
    )
    .await;
    assert!(df.contains("-versão um\n+versão dois\n"), "{df}");
    let (s, _) = pedir(
        &app,
        Method::GET,
        &format!("/api/v1/execucoes/{id}/instantaneos/0/arquivo?caminho=notas.md"),
        None,
    )
    .await;
    assert_eq!(s, 404);
    // Volta ao primeiro instantâneo: a edição some do disco.
    let r = json_de(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/instantaneos/{p1}/restaurar"),
        None,
    )
    .await;
    assert_eq!(r["regravados"], 1, "{r}");
    let arq = d.path().join("espacos").join(&id).join("notas.md");
    assert_eq!(
        std::fs::read_to_string(&arq).unwrap(),
        "# Notas\nversão um\n"
    );
    // E ao estado inicial: o espaço fica vazio de novo.
    let r = json_de(
        &app,
        Method::POST,
        &format!("/api/v1/execucoes/{id}/instantaneos/0/restaurar"),
        None,
    )
    .await;
    assert_eq!(r["apagados"], 1, "{r}");
    assert!(!arq.exists());
    let (s, _) = pedir(
        &app,
        Method::GET,
        "/api/v1/execucoes/nao-existe/instantaneos",
        None,
    )
    .await;
    assert_eq!(s, 404);
}
