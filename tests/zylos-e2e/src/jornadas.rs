//! F12 — Jornadas de ponta a ponta pela API HTTP de verdade.
//!
//! Cada teste sobe o gateway inteiro numa porta local (o mesmo roteador do binário), um
//! provedor de IA falso que segue um roteiro por bot e, quando precisa, um site falso. O
//! cliente fala só HTTP e SSE, como o cockpit, a CLI ou outro sistema falariam.
//!
//! O provedor falso escolhe o roteiro pelo `cenario=...` da ALMA do bot e pela quantidade de
//! resultados de ferramenta que já recebeu.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::routing::{get, post};
use axum::{Json, Router};
use futures::StreamExt;
use reqwest::{Client, StatusCode};
use serde_json::{json, Value};
use zylos_ferramentas::Registro;
use zylos_gateway::execucoes_api::{create_execucoes_router, ExecucoesState};
use zylos_gateway::precos::Precos;
use zylos_pensar::Config;

const SEGREDO_CANAL: &str = "segredo-das-jornadas-e2e";

async fn servir(app: Router) -> String {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let end = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    end
}

/// O resultado sem a linha "recibo zylos: r-..." que o agente acrescenta (F35.1).
fn sem_recibo(t: &str) -> String {
    t.lines()
        .filter(|l| !l.trim_start().starts_with("recibo zylos: "))
        .collect::<Vec<_>>()
        .join("\n")
}

fn texto(t: impl Into<String>) -> Json<Value> {
    Json(json!({
        "choices": [{"message": {"content": t.into()}, "finish_reason": "stop"}],
        "usage": {"prompt_tokens": 100, "completion_tokens": 10}
    }))
}

fn chamar(nome: &str, args: Value) -> Json<Value> {
    Json(json!({
        "choices": [{"message": {"content": null, "tool_calls": [{
            "id": format!("c-{nome}"), "type": "function",
            "function": {"name": nome, "arguments": args.to_string()}
        }]}, "finish_reason": "tool_calls"}],
        "usage": {"prompt_tokens": 100, "completion_tokens": 10}
    }))
}

fn conteudo(m: &Value) -> String {
    match &m["content"] {
        Value::String(s) => s.clone(),
        Value::Array(partes) => partes
            .iter()
            .filter_map(|p| p["text"].as_str())
            .collect::<Vec<_>>()
            .join(""),
        _ => String::new(),
    }
}

/// O provedor falso: um roteiro por cenário.
async fn modelo(Json(c): Json<Value>) -> Json<Value> {
    let msgs = c["messages"].as_array().cloned().unwrap_or_default();
    let sistema: String = msgs
        .iter()
        .filter(|m| m["role"] == "system")
        .map(conteudo)
        .collect();
    let pergunta = msgs
        .iter()
        .find(|m| m["role"] == "user")
        .map(conteudo)
        .unwrap_or_default();
    let resultados: Vec<String> = msgs
        .iter()
        .filter(|m| m["role"] == "tool")
        .map(conteudo)
        .map(|t| sem_recibo(&t))
        .collect();
    let ultimo = resultados.last().cloned();
    let cenario = ["pesquisa", "grafico", "chefe", "lento"]
        .into_iter()
        .find(|n| sistema.contains(&format!("cenario={n}")))
        .unwrap_or("conta");
    match (cenario, ultimo) {
        ("lento", _) => {
            tokio::time::sleep(Duration::from_secs(60)).await;
            texto("tarde demais")
        }
        ("pesquisa", None) => chamar(
            "documentos__buscar",
            json!({"consulta": pergunta, "colecao": "produto", "limite": 3}),
        ),
        ("pesquisa", Some(r)) => {
            let trecho: String = r.chars().take(600).collect();
            texto(format!("Segundo a documentação: {trecho}"))
        }
        ("grafico", None) => chamar(
            "grafico__criar",
            json!({"tipo": "barra", "x": "mes", "y": "vendas", "titulo": "Vendas",
                   "dados": [{"mes": "jan", "vendas": 10}, {"mes": "fev", "vendas": 25}]}),
        ),
        ("grafico", Some(_)) => texto("O gráfico está acima."),
        ("chefe", None) => chamar(
            "agente__delegar",
            json!({"tarefa": "(17*23)+sqrt(144)", "perfil": "calc"}),
        ),
        ("chefe", Some(r)) => texto(format!("Relatório: {r}")),
        (_, None) => chamar(
            "matematica__calcular",
            json!({"expressao": "(17*23)+sqrt(144)"}),
        ),
        (_, Some(r)) if r.contains("negou") => texto("Tudo bem, não fiz a conta."),
        (_, Some(r)) => texto(format!("Dá {r}.")),
    }
}

async fn subir_provedor() -> String {
    let app = Router::new()
        .route("/v1/chat/completions", post(modelo))
        .route(
            "/fora/chat/completions",
            post(|| async {
                (
                    axum::http::StatusCode::SERVICE_UNAVAILABLE,
                    Json(json!({"error": {"message": "fora do ar"}})),
                )
            }),
        );
    servir(app).await
}

/// A documentação de um produto, com duas páginas ligadas pela raiz.
async fn subir_site() -> String {
    fn pagina(titulo: &str, corpo: &str, links: &str) -> axum::response::Html<String> {
        axum::response::Html(format!(
            "<html><head><title>{titulo}</title></head><body><nav>{links}</nav><article>\
             <h1>{titulo}</h1><p>{corpo}</p></article></body></html>"
        ))
    }
    let app = Router::new()
        .route(
            "/",
            get(|| async {
                pagina(
                    "Central de ajuda",
                    "Bem-vindo à central de ajuda do Plano Fácil. Aqui você encontra respostas sobre a conta, os preços e o cancelamento do serviço.",
                    "<a href='/cancelamento'>Cancelamento</a> <a href='/precos'>Preços</a>",
                )
            }),
        )
        .route(
            "/cancelamento",
            get(|| async {
                pagina(
                    "Como cancelar",
                    "Para cancelar a assinatura, abra Configurações, toque em Encerrar plano e confirme. O reembolso proporcional cai na fatura em até 7 dias úteis.",
                    "<a href='/'>Início</a>",
                )
            }),
        )
        .route(
            "/precos",
            get(|| async {
                pagina(
                    "Preços",
                    "O plano básico custa 19 reais por mês e o plano completo custa 49 reais por mês, com cobrança mensal no cartão.",
                    "<a href='/'>Início</a>",
                )
            }),
        );
    servir(app).await
}

struct Gateway {
    url: String,
    livro: Arc<zylos_gateway::livro::LivroGateway>,
    http: Client,
    _pasta: tempfile::TempDir,
}

impl Gateway {
    async fn subir() -> Gateway {
        std::env::set_var("ZYLOS_CANAIS_SEGREDO", SEGREDO_CANAL);
        let prov = subir_provedor().await;
        // O governo de provedores (75.4) é um por processo e guarda a espera pelo nome: com o
        // mesmo nome, a falha provocada numa jornada faria a outra esperar por ela.
        let fora = format!("fora-{}", prov.rsplit(':').next().unwrap());
        let d = tempfile::tempdir().unwrap();
        let p = d.path();
        std::fs::write(
            p.join("provedores.toml"),
            format!(
                "[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{prov}/v1\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n\n\
                 [[provedor]]\nnome = \"{fora}\"\nlingua = \"openai_chat\"\nendereco = \"{prov}/fora\"\nnome_chave = \"FALSA_KEY\"\nsuporta_ferramentas = true\n"
            ),
        )
        .unwrap();
        std::fs::write(p.join(".env"), "FALSA_KEY=sk-falsa-e2e\n").unwrap();
        let base = "provedor = \"falso\"\nmodelo = \"m\"\n";
        let bots = [
            ("calc", "conta", format!("{base}\n[ferramentas]\npermitidas = [\"matematica.*\"]\n")),
            (
                "cuidadoso",
                "conta",
                format!("{base}\n[ferramentas]\npermitidas = [\"matematica.*\"]\n\n[aprovacao]\nsempre = [\"matematica.calcular\"]\n"),
            ),
            ("pesquisador", "pesquisa", format!("{base}\n[ferramentas]\npermitidas = [\"documentos.*\"]\n")),
            ("analista", "grafico", format!("{base}\n[ferramentas]\npermitidas = [\"grafico.*\"]\n")),
            ("chefe", "chefe", format!("{base}\n[ferramentas]\npermitidas = [\"agente.delegar\"]\n")),
            ("lerdo", "lento", base.to_string()),
            (
                "resiliente",
                "conta",
                format!("provedor = \"{fora}\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"matematica.*\"]\n\n[modelos]\nreserva = [\"falso/m\"]\n"),
            ),
        ];
        for (nome, cenario, toml) in bots {
            let b = p.join("bots").join(nome);
            std::fs::create_dir_all(&b).unwrap();
            std::fs::write(b.join("bot.toml"), toml).unwrap();
            std::fs::write(
                b.join("ALMA.md"),
                format!("Você é um bot de teste. cenario={cenario}"),
            )
            .unwrap();
        }
        let cfg = Config {
            pasta_bots: p.join("bots"),
            arquivo_chaves: p.join(".env"),
            provedores_extra: Some(p.join("provedores.toml")),
            tempo_limite: Duration::from_secs(30),
        };
        let precos = Precos::de_json(
            r#"{"modelos": {"m": {"entrada_por_milhao_usd": 3.0, "saida_por_milhao_usd": 15.0}}}"#,
        )
        .unwrap();
        // As ferramentas de documentos abrem o mesmo índice que a API de documentos.
        let mut reg = Registro::com_nativas();
        std::fs::create_dir_all(p.join("documentos")).unwrap();
        let indice = Arc::new(
            zylos_rag::Indice::abrir(
                &p.join("documentos").join("indice.db"),
                Arc::new(zylos_rag::Hash::default()),
            )
            .unwrap(),
        );
        for f in zylos_ferramentas::documentos::ferramentas(indice) {
            reg.registrar_arc(f).unwrap();
        }
        let st = ExecucoesState::novo(cfg, precos, reg)
            .com_espacos(p.join("espacos"))
            .com_rastreios(p.join("rastreios"), true)
            .com_documentos(p.join("documentos"))
            .com_avaliacoes(p.join("avaliacoes"))
            .com_fluxos(p.join("fluxos"))
            .com_vinculos(zylos_gateway::vinculos::em(p.join("vinculos.db")));
        // F14: o livro de evidências fica ligado como no gateway de verdade.
        let livro = Arc::new(zylos_gateway::livro::LivroGateway::em_memoria().await);
        let st = st.com_livro(livro.clone());
        let url = servir(Router::new().nest(
            "/api/v1",
            create_execucoes_router(st).layer(axum::middleware::from_fn(
                zylos_gateway::identidade::modo_local,
            )),
        ))
        .await;
        Gateway {
            url,
            livro,
            http: Client::builder()
                .timeout(Duration::from_secs(60))
                .build()
                .unwrap(),
            _pasta: d,
        }
    }

    async fn pedir(
        &self,
        metodo: reqwest::Method,
        rota: &str,
        corpo: Option<Value>,
    ) -> (StatusCode, Value) {
        let mut r = self
            .http
            .request(metodo, format!("{}/api/v1{rota}", self.url));
        if let Some(c) = corpo {
            r = r.json(&c);
        }
        let r = r.send().await.unwrap();
        let s = r.status();
        (s, r.json().await.unwrap_or(Value::Null))
    }

    async fn get(&self, rota: &str) -> Value {
        let (s, v) = self.pedir(reqwest::Method::GET, rota, None).await;
        assert!(s.is_success(), "GET {rota}: {s} {v}");
        v
    }

    async fn post(&self, rota: &str, corpo: Value) -> (StatusCode, Value) {
        self.pedir(reqwest::Method::POST, rota, Some(corpo)).await
    }

    async fn executar(&self, bot: &str, tarefa: &str) -> String {
        let (s, v) = self
            .post(&format!("/bots/{bot}/executar"), json!({"tarefa": tarefa}))
            .await;
        assert_eq!(s, StatusCode::ACCEPTED, "{v}");
        v["execucao_id"].as_str().unwrap().to_string()
    }

    async fn esperar(&self, id: &str, estados: &[&str]) -> Value {
        let mut v = Value::Null;
        for _ in 0..400 {
            v = self.get(&format!("/execucoes/{id}")).await;
            if estados.contains(&v["estado"].as_str().unwrap_or("")) {
                return v;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        panic!("a execução {id} não chegou a {estados:?}: {v}");
    }

    /// F14: toda chamada de ferramenta de toda execução tem a sua entrada no livro, e a
    /// cadeia inteira confere.
    async fn auditar_livro(&self) {
        let lista = self.get("/execucoes?limite=100").await;
        assert!(
            lista["execucoes"].as_array().is_some_and(|l| !l.is_empty()),
            "a jornada não deixou execução: {lista}"
        );
        for r in lista["execucoes"].as_array().into_iter().flatten() {
            let id = r["id"].as_str().unwrap();
            let mut e = self.get(&format!("/execucoes/{id}")).await;
            for _ in 0..200 {
                if e["estado"] != "rodando" {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(25)).await;
                e = self.get(&format!("/execucoes/{id}")).await;
            }
            let passos: Vec<&Value> = e["passos"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|p| p["tipo"] == "ferramenta")
                .collect();
            let entradas = self.livro.ledger.list_by_tag(id, 0, 1000).await.unwrap();
            assert_eq!(
                entradas.len(),
                passos.len(),
                "execução {id} ({}): {} passos de ferramenta e {} evidências",
                e["bot"],
                passos.len(),
                entradas.len()
            );
            for p in &passos {
                assert!(
                    p["detalhe"]["evidencia"]["id"].is_string(),
                    "passo sem evidência: {p}"
                );
            }
        }
        let todas = self.livro.ledger.list_entries(0, u64::MAX).await.unwrap();
        eprintln!("livro: {} evidências", todas.len());
        assert!(
            zylos_evidence_ledger::verificar_cadeia(&todas, &self.livro.chave_publica())
                .iter()
                .all(|v| v.valid)
        );
    }

    /// Lê o SSE do AG-UI até o fim da execução, guardando os eventos em `saida`.
    fn ouvir(&self, id: &str, saida: Arc<Mutex<Vec<Value>>>) -> tokio::task::JoinHandle<()> {
        let url = format!("{}/api/v1/execucoes/{id}/eventos", self.url);
        let http = self.http.clone();
        tokio::spawn(async move {
            let r = http.get(url).send().await.unwrap();
            assert!(r.status().is_success());
            let mut corpo = r.bytes_stream();
            let mut resto = String::new();
            while let Some(pedaco) = corpo.next().await {
                resto.push_str(&String::from_utf8_lossy(&pedaco.unwrap()));
                while let Some(fim) = resto.find('\n') {
                    let linha = resto[..fim].trim_end_matches('\r').to_string();
                    resto.drain(..=fim);
                    let Some(dado) = linha.strip_prefix("data:") else {
                        continue;
                    };
                    let Ok(ev) = serde_json::from_str::<Value>(dado.trim()) else {
                        continue;
                    };
                    let terminou =
                        matches!(ev["type"].as_str(), Some("RUN_FINISHED" | "RUN_ERROR"));
                    saida.lock().unwrap().push(ev);
                    if terminou {
                        return;
                    }
                }
            }
        })
    }
}

fn custom<'a>(eventos: &'a [Value], nome: &str) -> Option<&'a Value> {
    eventos
        .iter()
        .find(|e| e["type"] == "CUSTOM" && e["name"] == nome)
}

// ---------------------------------------------------------------------------------------

/// 1. Pergunta com ferramenta: resposta, custo, rastro e painel de custos.
#[tokio::test]
async fn pergunta_usa_ferramenta_e_deixa_rastro_e_custo() {
    let gw = Gateway::subir().await;
    let id = gw.executar("calc", "Quanto é (17*23)+sqrt(144)?").await;
    let v = gw.esperar(&id, &["concluida", "falhou"]).await;
    assert_eq!(v["estado"], "concluida", "{v}");
    assert_eq!(v["resposta"], "Dá 403.");
    assert_eq!(v["gasto"]["chamadas_ferramenta"], 1);
    let rastro = gw.get(&format!("/execucoes/{id}/rastro")).await;
    let spans = rastro["spans"].as_array().unwrap();
    assert!(spans.iter().any(|s| s["tipo"] == "ferramenta"
        && s["atributos"]["gen_ai.tool.name"] == "matematica.calcular"));
    let custos = gw.get("/custos?dias=1").await;
    assert_eq!(custos["por_bot"][0]["bot"], "calc");
    assert!(custos["total_usd"].as_f64().unwrap() > 0.0, "{custos}");
    assert!(!v.to_string().contains("sk-falsa-e2e"), "a chave vazou");
    gw.auditar_livro().await;
}

/// 2. Aprovação humana acompanhada ao vivo pelo SSE do AG-UI.
#[tokio::test]
async fn aprovacao_ao_vivo_pelo_stream() {
    let gw = Gateway::subir().await;
    let id = gw.executar("cuidadoso", "Faça a conta").await;
    let eventos = Arc::new(Mutex::new(Vec::new()));
    let leitor = gw.ouvir(&id, eventos.clone());
    let mut pediu = false;
    for _ in 0..400 {
        if custom(&eventos.lock().unwrap(), "zylos.aprovacao_pendente").is_some() {
            pediu = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert!(pediu, "o stream não mostrou o pedido de aprovação");
    assert_eq!(
        gw.get(&format!("/execucoes/{id}")).await["estado"],
        "aguardando_aprovacao"
    );
    let (s, v) = gw
        .post(
            &format!("/execucoes/{id}/decidir"),
            json!({"aprovar": true, "quem": "ana"}),
        )
        .await;
    assert!(s.is_success(), "{v}");
    tokio::time::timeout(Duration::from_secs(20), leitor)
        .await
        .expect("o stream não terminou")
        .unwrap();
    let ev = eventos.lock().unwrap().clone();
    assert!(custom(&ev, "zylos.decidido").is_some(), "{ev:?}");
    assert_eq!(ev.last().unwrap()["type"], "RUN_FINISHED");
    let texto: String = ev
        .iter()
        .filter(|e| e["type"] == "TEXT_MESSAGE_CONTENT")
        .filter_map(|e| e["delta"].as_str())
        .collect();
    assert!(texto.contains("Dá 403."), "{texto}");
    gw.auditar_livro().await;
}

/// 3. Recusar: a ferramenta não roda e o modelo segue com a recusa.
#[tokio::test]
async fn recusa_nao_executa_e_o_modelo_segue() {
    let gw = Gateway::subir().await;
    let id = gw.executar("cuidadoso", "Faça a conta").await;
    gw.esperar(&id, &["aguardando_aprovacao"]).await;
    let (s, _) = gw
        .post(
            &format!("/execucoes/{id}/decidir"),
            json!({"aprovar": false, "motivo": "agora não"}),
        )
        .await;
    assert!(s.is_success());
    let v = gw.esperar(&id, &["concluida", "falhou"]).await;
    assert_eq!(v["resposta"], "Tudo bem, não fiz a conta.", "{v}");
    assert_eq!(v["gasto"]["chamadas_ferramenta"], 0, "{v}");
    gw.auditar_livro().await;
}

/// 4. Cancelar uma execução presa no provedor.
#[tokio::test]
async fn cancela_execucao_lenta() {
    let gw = Gateway::subir().await;
    let id = gw.executar("lerdo", "pense bastante").await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    let (s, v) = gw
        .post(&format!("/execucoes/{id}/cancelar"), json!({}))
        .await;
    assert!(s.is_success(), "{v}");
    let v = gw.esperar(&id, &["cancelada", "falhou", "concluida"]).await;
    assert_eq!(v["estado"], "cancelada", "{v}");
    gw.auditar_livro().await;
}

/// 5. O provedor cai e o modelo reserva termina o trabalho.
#[tokio::test]
async fn provedor_fora_do_ar_usa_a_reserva() {
    let gw = Gateway::subir().await;
    let id = gw
        .executar("resiliente", "Quanto é (17*23)+sqrt(144)?")
        .await;
    let v = gw.esperar(&id, &["concluida", "falhou"]).await;
    assert_eq!(v["estado"], "concluida", "{v}");
    assert_eq!(v["resposta"], "Dá 403.");
    gw.auditar_livro().await;
}

/// 6. Rastrear um site, indexar e o bot responder com a documentação.
#[tokio::test]
async fn rastreia_indexa_e_responde_com_a_documentacao() {
    let gw = Gateway::subir().await;
    let site = subir_site().await;
    let (s, v) = gw
        .post(
            "/crawl",
            json!({"url": format!("{site}/"), "profundidade": 1, "max_paginas": 10, "por_segundo": 50}),
        )
        .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let crawl = v["crawl_id"].as_str().unwrap().to_string();
    let mut fim = Value::Null;
    for _ in 0..200 {
        fim = gw.get(&format!("/crawl/{crawl}")).await;
        if fim["situacao"] == "concluido" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(fim["paginas"], 3, "{fim}");
    let (s, v) = gw
        .post(
            "/documentos/colecoes/produto/importar-rastreio",
            json!({"crawl_id": crawl}),
        )
        .await;
    assert!(s.is_success(), "{v}");
    let (s, busca) = gw
        .post(
            "/documentos/colecoes/produto/buscar",
            json!({"consulta": "cancelar assinatura", "limite": 2}),
        )
        .await;
    assert!(s.is_success(), "{busca}");
    assert!(busca.to_string().contains("Encerrar plano"), "{busca}");

    let id = gw
        .executar("pesquisador", "como cancelar a assinatura")
        .await;
    let v = gw.esperar(&id, &["concluida", "falhou"]).await;
    assert_eq!(v["estado"], "concluida", "{v}");
    let r = v["resposta"].as_str().unwrap();
    assert!(r.starts_with("Segundo a documentação:"), "{r}");
    assert!(
        r.contains("Encerrar plano"),
        "a resposta não usou a página certa: {r}"
    );
    gw.auditar_livro().await;
}

/// 7. O gráfico criado pelo agente chega ao cliente como componente.
#[tokio::test]
async fn grafico_chega_como_componente_no_stream() {
    let gw = Gateway::subir().await;
    let id = gw.executar("analista", "mostre as vendas").await;
    let eventos = Arc::new(Mutex::new(Vec::new()));
    tokio::time::timeout(Duration::from_secs(20), gw.ouvir(&id, eventos.clone()))
        .await
        .expect("o stream não terminou")
        .unwrap();
    let ev = eventos.lock().unwrap().clone();
    let i = custom(&ev, "zylos.interface").expect("sem componente no stream");
    let c = i["value"]["componente"].to_string();
    assert!(c.contains("vendas") && c.contains("fev"), "{c}");
    assert_eq!(
        gw.get(&format!("/execucoes/{id}")).await["resposta"],
        "O gráfico está acima."
    );
    gw.auditar_livro().await;
}

/// 8. Um bot chefe delega para outro bot, e a conta vem do subagente.
#[tokio::test]
async fn chefe_delega_para_subagente() {
    let gw = Gateway::subir().await;
    let id = gw.executar("chefe", "Peça a conta para o calc").await;
    let v = gw.esperar(&id, &["concluida", "falhou"]).await;
    assert_eq!(v["estado"], "concluida", "{v}");
    let r = v["resposta"].as_str().unwrap();
    assert!(r.starts_with("Relatório:") && r.contains("403"), "{r}");
    let lista = gw.get("/execucoes?bot=calc").await;
    assert!(
        !lista["execucoes"].as_array().unwrap().is_empty(),
        "o subagente devia aparecer como execução: {lista}"
    );
    gw.auditar_livro().await;
}

/// 9. Avaliação A/B: dataset, experimento e nota.
#[tokio::test]
async fn avaliacao_ab_da_nota_aos_bots() {
    let gw = Gateway::subir().await;
    let (s, v) = gw
        .post(
            "/datasets",
            json!({"nome": "contas", "casos": [
                {"entrada": "quanto é (17*23)+sqrt(144)?", "criterios": [{"tipo": "contem", "valor": "403"}]}
            ]}),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let ds = v["id"].as_str().unwrap();
    let (s, v) = gw
        .post(
            "/experimentos",
            json!({"dataset": ds, "lados": [{"bot": "calc", "rotulo": "A"}, {"bot": "resiliente", "rotulo": "B"}]}),
        )
        .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let ex = v["experimento_id"].as_str().unwrap().to_string();
    let mut v = Value::Null;
    for _ in 0..400 {
        v = gw.get(&format!("/experimentos/{ex}")).await;
        if v["estado"] == "concluido" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert_eq!(v["estado"], "concluido", "{v}");
    for lado in v["resumo"].as_array().unwrap() {
        assert_eq!(lado["nota_media"].as_f64(), Some(1.0), "{lado}");
    }
    gw.auditar_livro().await;
}

/// 10. Um fluxo visual com um bloco de agente.
#[tokio::test]
async fn fluxo_visual_com_agente() {
    let gw = Gateway::subir().await;
    let fluxo = json!({
        "id": "conta", "nome": "Conta pelo bot",
        "nos": [
            {"id": "inicio", "tipo": "entrada"},
            {"id": "bot", "tipo": "agente", "config": {"bot": "calc", "tarefa": "{{entrada.pergunta}}"}},
            {"id": "fim", "tipo": "saida", "config": {"valor": "{{bot.resposta}}"}}
        ],
        "arestas": [{"de": "inicio", "para": "bot"}, {"de": "bot", "para": "fim"}]
    });
    let (s, v) = gw.post("/fluxos", fluxo).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (s, r) = gw
        .post(
            "/fluxos/conta/executar",
            json!({"entradas": {"pergunta": "quanto é (17*23)+sqrt(144)?"}, "esperar": true}),
        )
        .await;
    assert!(s.is_success(), "{r}");
    assert_eq!(r["saidas"]["fim"], "Dá 403.", "{r}");
    gw.auditar_livro().await;
}

/// 11. Um canal externo conversa pelo webhook, com aprovação por mensagem.
#[tokio::test]
async fn canal_por_webhook_com_aprovacao() {
    let gw = Gateway::subir().await;
    let enviar = |texto: &str| {
        gw.http
            .post(format!("{}/api/v1/canais/webhook/cuidadoso", gw.url))
            .header("x-zylos-segredo", SEGREDO_CANAL)
            .json(&json!({"conversa": "whats-5511", "texto": texto}))
            .send()
    };
    // F15 15.8: a conta do canal só conversa depois de vinculada a uma pessoa do zylos.
    let v: Value = enviar("oi").await.unwrap().json().await.unwrap();
    assert!(
        v["respostas"][0]["texto"]
            .as_str()
            .unwrap()
            .contains("/vincular"),
        "{v}"
    );
    let (s, c) = gw.post("/canais/vinculos/codigo", json!({})).await;
    assert_eq!(s, StatusCode::CREATED, "{c}");
    let codigo = c["codigo"].as_str().unwrap().to_string();
    let v: Value = enviar(&format!("/vincular {codigo}"))
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(
        !v["respostas"][0]["texto"]
            .as_str()
            .unwrap()
            .contains("ainda não"),
        "{v}"
    );
    let v: Value = enviar("quanto é (17*23)+sqrt(144)?")
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(v["respostas"][0]["tipo"], "aprovacao", "{v}");
    let v: Value = enviar("sim").await.unwrap().json().await.unwrap();
    assert_eq!(v["respostas"][0]["texto"], "Dá 403.", "{v}");
    let r = gw
        .http
        .post(format!("{}/api/v1/canais/webhook/cuidadoso", gw.url))
        .header("x-zylos-segredo", "errado")
        .json(&json!({"conversa": "x", "texto": "oi"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::UNAUTHORIZED);
    gw.auditar_livro().await;
}
