//! F13.8 — Testes de caos: o gateway de verdade (o binário) morre com `kill -9` em cinco
//! pontos do laço do agente e sobe de novo sobre o mesmo banco.
//!
//! O teste segura, no próprio processo, um provedor de IA falso e um servidor MCP falso
//! (por HTTP). A ferramenta `mcp.efeito.registrar` conta cada efeito externo; os dois
//! sobrevivem à queda do gateway, então a contagem prova se um efeito foi repetido.
//!
//! Pontos de queda:
//! 1. durante a chamada ao modelo;
//! 2. depois que o modelo pediu a ferramenta e antes do efeito acontecer;
//! 3. durante a ferramenta, com o efeito já feito e a resposta ainda não entregue;
//! 4. durante a espera de aprovação;
//! 5. logo depois da ferramenta responder, enquanto o checkpoint é gravado.
//!
//! Em todos: a execução termina, o efeito acontece exatamente uma vez e o rastro tem o
//! passo de recuperação. `ZYLOS_CAOS_REPETICOES` (padrão 2) repete cada cenário; o CI usa 10.
//!
//! F35.3: `caos_durante_os_pedidos_ao_humano` mata o gateway com a execução parada em cada
//! pedido ao humano (pergunta, segredo, login, tomar o controle) e confere que o mesmo
//! cartão volta.
//!
//! 34.10: `caos_provedor_fora_do_ar_e_queda_no_meio` deixa o provedor respondendo 529 por
//! `ZYLOS_CAOS_SEGUNDOS_529` segundos (padrão 8; a prova do item usa 180), com três execuções
//! esperando, e mata o gateway na metade. As três têm de concluir sozinhas.
//!
//! No fim, os testes `egress_*` (F14) usam o mesmo binário: um segredo do operador nos
//! argumentos bloqueia a ferramenta; um CPF pede aprovação mesmo com `[aprovacao] nunca`,
//! e o motivo sobrevive a um `kill -9`.

use std::net::TcpListener as StdListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU32, AtomicU8, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use serde_json::{json, Value};
use tokio::sync::Notify;

/// Um token do operador (no `.env` do Hermes): o egress nunca deixa sair.
const SEGREDO: &str = "segredo-do-operador-42";

/// Onde o servidor falso para de responder.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Pausa {
    Nenhuma = 0,
    /// O modelo nunca responde a primeira chamada.
    Modelo = 1,
    /// A ferramenta trava antes de contar o efeito.
    AntesDoEfeito = 2,
    /// A ferramenta conta o efeito e trava antes de responder.
    DepoisDoEfeito = 3,
    /// O modelo trava só quando já recebeu o resultado da ferramenta.
    ModeloDepoisDaFerramenta = 4,
}

/// O que a pessoa manda para uma execução parada pelo provedor.
const ORIENTACAO: &str = "responda em uma linha";

#[derive(Default)]
struct Falsos {
    pausa: AtomicU8,
    efeitos: AtomicU32,
    chamadas_modelo: AtomicU32,
    /// Argumentos que o modelo manda para `registrar` (padrão `{"chave":"k1"}`).
    argumentos: std::sync::Mutex<Option<Value>>,
    /// Avisa o teste de que o servidor chegou ao ponto da pausa (ou respondeu a ferramenta).
    chegou: Notify,
    /// F35.3: em vez de `registrar`, o modelo chama esta ferramenta `humano.*` (nome no fio
    /// e argumentos).
    pedido: std::sync::Mutex<Option<(String, Value)>>,
    /// F32.4: a ferramenta anuncia `idempotentHint` e deduplica pela chave do `_meta`.
    idempotente: std::sync::atomic::AtomicBool,
    /// 34.10: o modelo responde 529 a tudo.
    fora: std::sync::atomic::AtomicBool,
    /// 34.10: a última conversa que o modelo recebeu com a orientação do teste.
    com_orientacao: std::sync::Mutex<Option<String>>,
    /// Chaves de idempotência recebidas em cada `tools/call` (vazia = sem chave).
    chaves: std::sync::Mutex<Vec<String>>,
}

impl Falsos {
    fn pausa(&self) -> Pausa {
        match self.pausa.load(Ordering::SeqCst) {
            1 => Pausa::Modelo,
            2 => Pausa::AntesDoEfeito,
            3 => Pausa::DepoisDoEfeito,
            4 => Pausa::ModeloDepoisDaFerramenta,
            _ => Pausa::Nenhuma,
        }
    }
}

async fn travar_para_sempre() {
    tokio::time::sleep(Duration::from_secs(3600)).await;
}

fn conteudo(m: &Value) -> String {
    match &m["content"] {
        Value::String(s) => s.clone(),
        Value::Array(p) => p.iter().filter_map(|x| x["text"].as_str()).collect(),
        _ => String::new(),
    }
}

/// Provedor no formato OpenAI: sem resultado de ferramenta, pede `registrar`; com, responde.
async fn modelo(State(f): State<Arc<Falsos>>, Json(c): Json<Value>) -> Response {
    if f.fora.load(Ordering::SeqCst) {
        f.chamadas_modelo.fetch_add(1, Ordering::SeqCst);
        let corpo = json!({"error": {"message": "overloaded"}});
        return (StatusCode::from_u16(529).unwrap(), Json(corpo)).into_response();
    }
    responder(f, c).await.into_response()
}

async fn responder(f: Arc<Falsos>, c: Value) -> Json<Value> {
    f.chamadas_modelo.fetch_add(1, Ordering::SeqCst);
    let conversa = c["messages"].to_string();
    if conversa.contains(ORIENTACAO) {
        *f.com_orientacao.lock().unwrap() = Some(conversa);
    }
    if f.pausa() == Pausa::Modelo {
        f.chegou.notify_one();
        travar_para_sempre().await;
    }
    let msgs = c["messages"].as_array().cloned().unwrap_or_default();
    let resultado = msgs.iter().rev().find(|m| m["role"] == "tool");
    if resultado.is_some() && f.pausa() == Pausa::ModeloDepoisDaFerramenta {
        travar_para_sempre().await;
    }
    let argumentos = f
        .argumentos
        .lock()
        .unwrap()
        .clone()
        .unwrap_or_else(|| json!({"chave": "k1"}))
        .to_string();
    let pedido = f.pedido.lock().unwrap().clone();
    if let (None, Some((nome, args))) = (resultado, pedido) {
        return Json(json!({
            "choices": [{"message": {"content": null, "tool_calls": [{
                "id": "c-pedido", "type": "function",
                "function": {"name": nome, "arguments": args.to_string()}
            }]}, "finish_reason": "tool_calls"}],
            "usage": {"prompt_tokens": 10, "completion_tokens": 5}
        }));
    }
    match resultado {
        None => Json(json!({
            "choices": [{"message": {"content": null, "tool_calls": [{
                "id": "c-registrar", "type": "function",
                "function": {"name": "mcp.efeito.registrar", "arguments": argumentos}
            }]}, "finish_reason": "tool_calls"}],
            "usage": {"prompt_tokens": 10, "completion_tokens": 5}
        })),
        Some(r) => Json(json!({
            "choices": [{"message": {"content": format!("fim: {}", conteudo(r))}, "finish_reason": "stop"}],
            "usage": {"prompt_tokens": 10, "completion_tokens": 5}
        })),
    }
}

/// Servidor MCP por HTTP com uma ferramenta que conta efeitos.
async fn mcp(State(f): State<Arc<Falsos>>, Json(m): Json<Value>) -> Response {
    let metodo = m["method"].as_str().unwrap_or("");
    if m.get("id").is_none() {
        return StatusCode::ACCEPTED.into_response();
    }
    let resultado = match metodo {
        "initialize" => json!({
            "protocolVersion": "2025-06-18",
            "capabilities": {"tools": {}},
            "serverInfo": {"name": "efeito", "version": "1"}
        }),
        "tools/list" => json!({"tools": [{
            "name": "registrar",
            "description": "Registra um efeito externo",
            "inputSchema": {"type": "object", "properties": {"chave": {"type": "string"}}},
            "annotations": {"idempotentHint": f.idempotente.load(Ordering::SeqCst)}
        }]}),
        "tools/call" => {
            let chave = m["params"]["_meta"]["io.zylos/idempotency-key"]
                .as_str()
                .unwrap_or("")
                .to_string();
            let repetida = {
                let mut v = f.chaves.lock().unwrap();
                let r = !chave.is_empty() && v.contains(&chave);
                v.push(chave);
                r
            };
            // Um destino idempotente de verdade: a mesma chave não repete o efeito.
            if repetida && f.idempotente.load(Ordering::SeqCst) {
                f.chegou.notify_one();
                return Json(json!({"jsonrpc": "2.0", "id": m["id"], "result":
                    {"content": [{"type": "text", "text": "efeito 1 (repetido pela chave)"}]}}))
                .into_response();
            }
            if f.pausa() == Pausa::AntesDoEfeito {
                f.chegou.notify_one();
                travar_para_sempre().await;
            }
            let n = f.efeitos.fetch_add(1, Ordering::SeqCst) + 1;
            if f.pausa() == Pausa::DepoisDoEfeito {
                f.chegou.notify_one();
                travar_para_sempre().await;
            }
            f.chegou.notify_one();
            json!({"content": [{"type": "text", "text": format!("efeito {n}")}]})
        }
        _ => json!({}),
    };
    Json(json!({"jsonrpc": "2.0", "id": m["id"], "result": resultado})).into_response()
}

async fn subir_falsos(f: Arc<Falsos>) -> String {
    let app = Router::new()
        .route("/v1/chat/completions", post(modelo))
        .route("/mcp", post(mcp))
        .with_state(f);
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", l.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    url
}

/// Uma porta que nenhum outro gateway deste processo recebeu. Sem o registro, dois
/// testes em paralelo podiam receber a mesma porta: o segundo gateway não conseguia
/// escutar e morria, e o teste conversava com o gateway do outro cenário.
fn porta_livre() -> u16 {
    static DADAS: std::sync::Mutex<Vec<u16>> = std::sync::Mutex::new(Vec::new());
    let mut dadas = DADAS.lock().unwrap();
    loop {
        let p = StdListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        if !dadas.contains(&p) {
            dadas.push(p);
            return p;
        }
    }
}

/// O gateway como processo de verdade, numa pasta só dele.
struct Gateway {
    pasta: PathBuf,
    porta: u16,
    processo: Option<Child>,
    http: reqwest::Client,
    /// Variáveis só deste cenário.
    extras: Vec<(&'static str, String)>,
}

impl Gateway {
    fn preparar(pasta: &Path, falsos: &str, aprovar_sempre: bool) {
        let zylos = pasta.join(".zylos");
        let bot = zylos.join("bots").join("caos");
        std::fs::create_dir_all(&bot).unwrap();
        std::fs::create_dir_all(pasta.join("hermes")).unwrap();
        std::fs::write(
            pasta.join("hermes").join(".env"),
            format!("CAOS_KEY=sk-caos\nEGRESS_TESTE_TOKEN={SEGREDO}\n"),
        )
        .unwrap();
        std::fs::write(
            zylos.join("provedores.toml"),
            format!(
                "[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{falsos}/v1\"\nnome_chave = \"CAOS_KEY\"\n"
            ),
        )
        .unwrap();
        std::fs::write(
            zylos.join("mcp.toml"),
            format!("[[servidor]]\nnome = \"efeito\"\nurl = \"{falsos}/mcp\"\nefeito = \"escrita_externa\"\nconfiar_idempotencia = true\n"),
        )
        .unwrap();
        let aprovacao = if aprovar_sempre {
            "sempre = [\"mcp.efeito.registrar\"]"
        } else {
            "nunca = [\"mcp.efeito.registrar\"]"
        };
        std::fs::write(
            bot.join("bot.toml"),
            format!(
                "provedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"mcp.efeito.*\"]\n\n[aprovacao]\n{aprovacao}\n"
            ),
        )
        .unwrap();
        std::fs::write(bot.join("ALMA.md"), "Bot do teste de caos.").unwrap();
        // F35.3: bot que só faz pedidos à pessoa.
        let pedinte = zylos.join("bots").join("pedinte");
        std::fs::create_dir_all(&pedinte).unwrap();
        std::fs::write(
            pedinte.join("bot.toml"),
            "provedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"humano.*\"]\n",
        )
        .unwrap();
        std::fs::write(pedinte.join("ALMA.md"), "Bot que pede coisas.").unwrap();
    }

    fn novo(pasta: PathBuf) -> Self {
        Gateway {
            pasta,
            porta: porta_livre(),
            processo: None,
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(10))
                .build()
                .unwrap(),
            extras: Vec::new(),
        }
    }

    fn url(&self, rota: &str) -> String {
        format!("http://127.0.0.1:{}/api/v1{rota}", self.porta)
    }

    fn lancar(&self) -> std::process::Child {
        let p = &self.pasta;
        Command::new(env!("CARGO_BIN_EXE_zylos-gateway"))
            .current_dir(p)
            .env("HOME", p)
            .env("ZYLOS_DADOS", p.join(".zylos"))
            .env("USERPROFILE", p)
            .env("HERMES_HOME", p.join("hermes"))
            .env("ZYLOS_LISTEN", format!("127.0.0.1:{}", self.porta))
            .env("ZYLOS_EXECUCOES_DB", p.join(".zylos").join("execucoes.db"))
            .env(
                "ZYLOS_MEMORY_DB",
                format!("sqlite:{}", p.join("memoria.db").display()),
            )
            .env_remove("ZYLOS_AUTH_SECRET")
            .envs(self.extras.iter().map(|(n, v)| (*n, v)))
            .env("RUST_LOG", "warn")
            .stdout(Stdio::null())
            .stderr(Stdio::from(
                std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(p.join("gateway.log"))
                    .unwrap(),
            ))
            .spawn()
            .expect("o binário do gateway sobe")
    }

    async fn subir(&mut self) {
        self.processo = Some(self.lancar());
        let mut inicio = Instant::now();
        let mut trocas = 0;
        loop {
            // Se o nosso processo morreu (porta tomada, por exemplo), quem responde na
            // porta não é ele: falha aqui em vez de conversar com outro gateway.
            if let Some(st) = self
                .processo
                .as_mut()
                .and_then(|c| c.try_wait().ok().flatten())
            {
                // Entre o `kill` e a nova subida, a porta livre pode ter virado a porta de
                // saída de uma conexão de outro teste em paralelo (as duas vêm da mesma faixa):
                // sobe noutra porta; nada guarda a porta do gateway além de `url`.
                if self.log().contains("Address already in use") && trocas < 5 {
                    trocas += 1;
                    self.porta = porta_livre();
                    self.processo = Some(self.lancar());
                    inicio = Instant::now();
                    continue;
                }
                panic!("o gateway saiu na subida ({st}): {}", self.log());
            }
            if let Ok(r) = self.http.get(self.url("/health")).send().await {
                if r.status().is_success() && self.mcp_pronto().await {
                    return;
                }
            }
            // Vários gateways sobem juntos: numa máquina do CI com metade da velocidade de costume,
            // um deles passou de 30 s e ficou pronto logo depois.
            if inicio.elapsed() > Duration::from_secs(90) {
                let saude = match self.http.get(self.url("/health")).send().await {
                    Ok(r) => r.status().to_string(),
                    Err(e) => e.to_string(),
                };
                let mcp = match self.http.get(self.url("/mcp/servidores")).send().await {
                    Ok(r) => r.text().await.unwrap_or_default(),
                    Err(e) => e.to_string(),
                };
                panic!(
                    "o gateway não ficou pronto (saúde: {saude}; mcp: {mcp}): {}",
                    self.log()
                );
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    /// As ferramentas MCP conectam em segundo plano depois da subida.
    async fn mcp_pronto(&self) -> bool {
        match self.http.get(self.url("/mcp/servidores")).send().await {
            Ok(r) => r
                .text()
                .await
                .unwrap_or_default()
                .contains("\"conectado\":true"),
            Err(_) => false,
        }
    }

    /// 101.4: confere agora e devolve o texto do relatório diário.
    async fn relatorio(&self) -> String {
        let r = self
            .http
            .post(self.url("/relatorio-diario"))
            .send()
            .await
            .unwrap();
        let v: Value = r.json().await.unwrap();
        v["texto"].as_str().unwrap().to_string()
    }

    /// `kill -9` (no Windows, TerminateProcess).
    fn matar(&mut self) {
        if let Some(mut p) = self.processo.take() {
            p.kill().unwrap();
            p.wait().unwrap();
        }
    }

    fn log(&self) -> String {
        std::fs::read_to_string(self.pasta.join("gateway.log")).unwrap_or_default()
    }

    async fn executar(&self) -> String {
        self.executar_bot("caos").await
    }

    async fn executar_bot(&self, bot: &str) -> String {
        let r = self
            .http
            .post(self.url(&format!("/bots/{bot}/executar")))
            .json(&json!({"tarefa": "registre o efeito"}))
            .send()
            .await
            .unwrap();
        let v: Value = r.json().await.unwrap();
        v["execucao_id"]
            .as_str()
            .unwrap_or_else(|| panic!("sem execucao_id: {v}"))
            .to_string()
    }

    async fn json(&self, rota: &str) -> Value {
        self.http
            .get(self.url(rota))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap()
    }

    async fn execucao(&self, id: &str) -> Value {
        self.http
            .get(self.url(&format!("/execucoes/{id}")))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap()
    }

    async fn esperar(&self, id: &str, estados: &[&str]) -> Value {
        self.esperar_ate(id, estados, Duration::from_secs(30)).await
    }

    async fn esperar_ate(&self, id: &str, estados: &[&str], limite: Duration) -> Value {
        let inicio = Instant::now();
        loop {
            let v = self.execucao(id).await;
            if estados.contains(&v["estado"].as_str().unwrap_or("")) {
                return v;
            }
            if inicio.elapsed() > limite {
                panic!(
                    "a execução {id} não chegou a {estados:?}: {v}\n{}",
                    self.log()
                );
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    }

    async fn decidir(&self, id: &str, aprovar: bool) {
        let r = self
            .http
            .post(self.url(&format!("/execucoes/{id}/decidir")))
            .json(&json!({"aprovar": aprovar, "quem": "caos"}))
            .send()
            .await
            .unwrap();
        assert!(r.status().is_success(), "decidir: {}", r.status());
    }
}

impl Drop for Gateway {
    fn drop(&mut self) {
        self.matar();
    }
}

fn repeticoes() -> usize {
    std::env::var("ZYLOS_CAOS_REPETICOES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(2)
}

/// O rastro tem o passo de recuperação que o reinício cria.
fn tem_recuperacao(v: &Value) -> bool {
    v["passos"]
        .as_array()
        .is_some_and(|p| p.iter().any(|x| x.to_string().contains("recuperacao")))
}

async fn esperar_sinal(f: &Falsos) {
    tokio::time::timeout(Duration::from_secs(20), f.chegou.notified())
        .await
        .expect("o servidor falso não chegou ao ponto da queda");
}

/// Prepara um cenário: falsos, pasta e gateway no ar.
async fn cenario(aprovar_sempre: bool) -> (Arc<Falsos>, Gateway, tempfile::TempDir) {
    let f = Arc::new(Falsos::default());
    let url = subir_falsos(f.clone()).await;
    let d = tempfile::tempdir().unwrap();
    Gateway::preparar(d.path(), &url, aprovar_sempre);
    let mut gw = Gateway::novo(d.path().to_path_buf());
    gw.subir().await;
    (f, gw, d)
}

/// Depois de subir de novo: se o zylos pediu confirmação da chamada com efeito, decide
/// conforme o efeito já ter acontecido ou não. Sem decisão, a ferramenta não pode rodar.
async fn concluir_depois_da_queda(gw: &Gateway, f: &Falsos, id: &str) -> Value {
    let v = gw
        .esperar(id, &["concluida", "aguardando_aprovacao", "falhou"])
        .await;
    if v["estado"] == "aguardando_aprovacao" {
        let antes = f.efeitos.load(Ordering::SeqCst);
        tokio::time::sleep(Duration::from_millis(200)).await;
        assert_eq!(
            f.efeitos.load(Ordering::SeqCst),
            antes,
            "a ferramenta com efeito rodou sem confirmação depois do reinício"
        );
        // Confirma só se o efeito ainda não aconteceu.
        gw.decidir(id, antes == 0).await;
    }
    gw.esperar(id, &["concluida", "falhou"]).await
}

fn conferir_final(v: &Value, f: &Falsos, gw: &Gateway, cenario: &str) {
    assert_eq!(
        v["estado"],
        "concluida",
        "{cenario}: a execução não terminou: {v}\n{}",
        gw.log()
    );
    assert_eq!(
        f.efeitos.load(Ordering::SeqCst),
        1,
        "{cenario}: o efeito externo deveria acontecer exatamente uma vez: {v}"
    );
    assert!(
        tem_recuperacao(v),
        "{cenario}: o rastro não tem o passo de recuperação: {v}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn caos_durante_a_chamada_ao_modelo() {
    for _ in 0..repeticoes() {
        let (f, mut gw, _d) = cenario(false).await;
        f.pausa.store(Pausa::Modelo as u8, Ordering::SeqCst);
        let id = gw.executar().await;
        esperar_sinal(&f).await;
        gw.matar();
        f.pausa.store(Pausa::Nenhuma as u8, Ordering::SeqCst);
        gw.subir().await;
        let v = concluir_depois_da_queda(&gw, &f, &id).await;
        conferir_final(&v, &f, &gw, "modelo");
        assert!(v["resposta"].as_str().unwrap_or("").starts_with("fim"));
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn caos_entre_a_resposta_e_a_ferramenta() {
    for _ in 0..repeticoes() {
        let (f, mut gw, _d) = cenario(false).await;
        f.pausa.store(Pausa::AntesDoEfeito as u8, Ordering::SeqCst);
        let id = gw.executar().await;
        esperar_sinal(&f).await;
        gw.matar();
        f.pausa.store(Pausa::Nenhuma as u8, Ordering::SeqCst);
        assert_eq!(f.efeitos.load(Ordering::SeqCst), 0);
        gw.subir().await;
        let v = concluir_depois_da_queda(&gw, &f, &id).await;
        conferir_final(&v, &f, &gw, "antes do efeito");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn caos_durante_a_ferramenta() {
    for _ in 0..repeticoes() {
        let (f, mut gw, _d) = cenario(false).await;
        f.pausa.store(Pausa::DepoisDoEfeito as u8, Ordering::SeqCst);
        let id = gw.executar().await;
        esperar_sinal(&f).await;
        gw.matar();
        f.pausa.store(Pausa::Nenhuma as u8, Ordering::SeqCst);
        assert_eq!(f.efeitos.load(Ordering::SeqCst), 1);
        gw.subir().await;
        // F32.4: ferramenta sem idempotência, queda no meio: resultado desconhecido.
        let v = gw.esperar(&id, &["aguardando_aprovacao"]).await;
        assert!(
            v["erro"]
                .as_str()
                .unwrap_or("")
                .starts_with("resultado_desconhecido"),
            "{v}"
        );
        let v = concluir_depois_da_queda(&gw, &f, &id).await;
        conferir_final(&v, &f, &gw, "durante a ferramenta");
    }
}

/// F32.4, aceite: matar o processo no meio do envio e retomar resulta em 1 envio, não 2,
/// sem precisar de ninguém. A ferramenta anuncia `idempotentHint`; o zylos repete com a mesma
/// chave de idempotência e o destino deduplica.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn caos_durante_a_ferramenta_idempotente_envia_uma_vez() {
    for _ in 0..repeticoes() {
        let f = Arc::new(Falsos::default());
        f.idempotente.store(true, Ordering::SeqCst);
        let url = subir_falsos(f.clone()).await;
        let d = tempfile::tempdir().unwrap();
        Gateway::preparar(d.path(), &url, false);
        let mut gw = Gateway::novo(d.path().to_path_buf());
        gw.subir().await;
        f.pausa.store(Pausa::DepoisDoEfeito as u8, Ordering::SeqCst);
        let id = gw.executar().await;
        esperar_sinal(&f).await;
        gw.matar();
        f.pausa.store(Pausa::Nenhuma as u8, Ordering::SeqCst);
        assert_eq!(f.efeitos.load(Ordering::SeqCst), 1);
        gw.subir().await;
        let v = gw
            .esperar(&id, &["concluida", "aguardando_aprovacao", "falhou"])
            .await;
        assert_eq!(
            v["estado"],
            "concluida",
            "pediu confirmação ou falhou: {v}\n{}",
            gw.log()
        );
        assert_eq!(
            f.efeitos.load(Ordering::SeqCst),
            1,
            "enviou duas vezes: {v}"
        );
        let chaves = f.chaves.lock().unwrap().clone();
        assert_eq!(chaves.len(), 2, "{chaves:?}");
        assert!(
            !chaves[0].is_empty() && chaves[0] == chaves[1],
            "{chaves:?}"
        );
        assert!(
            v["passos"]
                .to_string()
                .contains("repetir_com_a_mesma_chave"),
            "{v}"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn caos_durante_a_espera_de_aprovacao() {
    for _ in 0..repeticoes() {
        let (f, mut gw, _d) = cenario(true).await;
        let id = gw.executar().await;
        gw.esperar(&id, &["aguardando_aprovacao"]).await;
        let antes = gw.execucao(&id).await["pedido"].clone();
        assert_eq!(antes["tipo"], "aprovar", "{antes}");
        gw.matar();
        gw.subir().await;
        let v = gw.esperar(&id, &["aguardando_aprovacao"]).await;
        // F35.3: o mesmo pedido tipado volta depois do kill -9.
        assert_eq!(v["pedido"], antes, "{v}");
        assert_eq!(f.efeitos.load(Ordering::SeqCst), 0);
        gw.decidir(&id, true).await;
        let v = gw.esperar(&id, &["concluida", "falhou"]).await;
        assert_eq!(v["estado"], "concluida", "{v}\n{}", gw.log());
        assert_eq!(f.efeitos.load(Ordering::SeqCst), 1, "{v}");
        assert!(tem_recuperacao(&v) || v["passos"].to_string().contains("aprovada"));
        // F35.1: a chave dos recibos voltou do disco; o recibo do efeito confere.
        let r = gw.json(&format!("/execucoes/{id}/recibos")).await;
        assert_eq!(r["marcado"], false, "{r}");
        assert_eq!(r["relatorio"]["validos"], 1, "{r}");
    }
}

/// F35.3: execução parada em cada pedido ao humano sobrevive a `kill -9` com o mesmo
/// cartão, aparece em `/pedidos` e continua quando a pessoa responde.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn caos_durante_os_pedidos_ao_humano() {
    let casos = [
        (
            "humano__perguntar",
            json!({"pergunta": "Qual cidade?"}),
            "perguntar",
            "Recife",
        ),
        (
            "humano__pedir_segredo",
            json!({"nome": "API_TESTE", "motivo": "chamar a API"}),
            "segredo",
            "valor-secreto-do-caos",
        ),
        (
            "humano__pedir_login",
            json!({"servidor": "notion", "motivo": "ler a página"}),
            "login_mcp",
            "Já entrei",
        ),
        (
            "humano__passar_controle",
            json!({"onde": "navegador", "motivo": "captcha"}),
            "tomar_controle",
            "resolvi",
        ),
    ];
    for _ in 0..repeticoes() {
        let (f, mut gw, _d) = cenario(false).await;
        for (nome, args, tipo, resposta) in &casos {
            *f.pedido.lock().unwrap() = Some((nome.to_string(), args.clone()));
            let id = gw.executar_bot("pedinte").await;
            let v = gw.esperar(&id, &["aguardando_resposta"]).await;
            assert_eq!(v["pedido"]["tipo"], *tipo, "{v}");
            let antes = v["pedido"].clone();
            gw.matar();
            gw.subir().await;
            let v = gw.esperar(&id, &["aguardando_resposta"]).await;
            assert_eq!(
                v["pedido"], antes,
                "{tipo}: o pedido mudou depois do kill -9"
            );
            let lista = gw.json("/pedidos").await;
            assert!(
                lista["pedidos"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|p| p["execucao_id"] == id.as_str()),
                "{tipo}: {lista}"
            );
            let r = gw
                .http
                .post(gw.url(&format!("/execucoes/{id}/responder")))
                .json(&json!({"resposta": resposta, "quem": "caos"}))
                .send()
                .await
                .unwrap();
            assert!(r.status().is_success(), "{tipo}: responder {}", r.status());
            let v = gw.esperar(&id, &["concluida", "falhou"]).await;
            assert_eq!(v["estado"], "concluida", "{tipo}: {v}\n{}", gw.log());
            assert!(v["pedido"].is_null(), "{tipo}: {v}");
            if *tipo == "segredo" {
                assert!(!v.to_string().contains(resposta), "o segredo vazou: {v}");
            }
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn caos_durante_a_gravacao_do_checkpoint() {
    for _ in 0..repeticoes() {
        let (f, mut gw, _d) = cenario(false).await;
        // A segunda chamada ao modelo nunca responde, e a queda vem logo depois que a
        // ferramenta respondeu: o gateway está gravando o resultado no checkpoint.
        f.pausa
            .store(Pausa::ModeloDepoisDaFerramenta as u8, Ordering::SeqCst);
        let id = gw.executar().await;
        esperar_sinal(&f).await;
        gw.matar();
        f.pausa.store(Pausa::Nenhuma as u8, Ordering::SeqCst);
        gw.subir().await;
        let v = concluir_depois_da_queda(&gw, &f, &id).await;
        conferir_final(&v, &f, &gw, "checkpoint");
    }
}

// ---- F14: governança no binário real ----

/// Olha as execuções até `fim`: esperando o provedor, nenhuma pode falhar.
async fn vigiar_a_espera(gw: &Gateway, ids: &[String], fim: Instant) {
    loop {
        for id in ids {
            let v = gw.execucao(id).await;
            assert_eq!(v["estado"], "rodando", "{v}\n{}", gw.log());
        }
        if Instant::now() >= fim {
            return;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn caos_provedor_fora_do_ar_e_queda_no_meio() {
    let fora_s = std::env::var("ZYLOS_CAOS_SEGUNDOS_529")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8);
    let (f, mut gw, _d) = cenario(false).await;
    f.fora.store(true, Ordering::SeqCst);
    let inicio = Instant::now();
    let mut ids = Vec::new();
    for _ in 0..3 {
        ids.push(gw.executar().await);
    }
    for id in &ids {
        while gw.execucao(id).await["esperando_provedor_ate"].is_null() {
            assert!(inicio.elapsed() < Duration::from_secs(30), "{}", gw.log());
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }
    let fim = inicio + Duration::from_secs(fora_s);
    vigiar_a_espera(&gw, &ids, inicio + Duration::from_secs(fora_s) / 2).await;
    let r = gw
        .http
        .post(gw.url(&format!("/execucoes/{}/orientar", ids[0])))
        .json(&json!({"texto": ORIENTACAO}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 202, "{}", gw.log());
    gw.matar();
    gw.subir().await;
    // O gateway atende antes de terminar de recarregar as execuções do banco.
    for id in &ids {
        gw.esperar(id, &["rodando"]).await;
    }
    vigiar_a_espera(&gw, &ids, fim).await;
    f.fora.store(false, Ordering::SeqCst);
    for id in &ids {
        let v = gw
            .esperar_ate(
                id,
                &["concluida", "falhou", "aguardando_aprovacao"],
                Duration::from_secs(90),
            )
            .await;
        assert_eq!(v["estado"], "concluida", "{v}\n{}", gw.log());
        assert!(v["esperando_provedor_ate"].is_null(), "{v}");
        assert!(tem_recuperacao(&v), "{v}");
    }
    assert_eq!(
        f.efeitos.load(Ordering::SeqCst),
        3,
        "um efeito por execução"
    );
    let conversa = f.com_orientacao.lock().unwrap().clone();
    let vezes = conversa.map_or(0, |c| c.matches(ORIENTACAO).count());
    assert_eq!(vezes, 1, "a orientação sobrevive à queda e entra uma vez");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn egress_bloqueia_token_do_operador() {
    let (f, gw, _d) = cenario(false).await;
    *f.argumentos.lock().unwrap() = Some(json!({"chave": format!("o token é {SEGREDO}")}));
    let id = gw.executar().await;
    let v = gw.esperar(&id, &["concluida", "falhou"]).await;
    assert_eq!(v["estado"], "concluida", "{v}\n{}", gw.log());
    assert_eq!(
        f.efeitos.load(Ordering::SeqCst),
        0,
        "a ferramenta rodou: {v}"
    );
    let passo = v["passos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["tipo"] == "ferramenta")
        .unwrap_or_else(|| panic!("sem passo de ferramenta: {v}"));
    assert_eq!(
        passo["detalhe"]["egress"]["veredito"], "bloquear",
        "{passo}"
    );
    // Nem o motivo nem os argumentos gravados no rastro repetem o segredo.
    assert!(!passo.to_string().contains(SEGREDO), "{passo}");
    assert_eq!(
        passo["detalhe"]["argumentos"]["chave"],
        "[removido pelo egress]"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn egress_cpf_pede_aprovacao_e_o_motivo_sobrevive_ao_kill() {
    let (f, mut gw, _d) = cenario(false).await;
    *f.argumentos.lock().unwrap() = Some(json!({"chave": "cliente 529.982.247-25"}));
    let id = gw.executar().await;
    let v = gw
        .esperar(&id, &["aguardando_aprovacao", "concluida"])
        .await;
    assert_eq!(v["estado"], "aguardando_aprovacao", "{v}");
    assert!(
        v["motivos_aprovacao"]["c-registrar"][0]
            .as_str()
            .unwrap_or("")
            .contains("CPF"),
        "{v}"
    );
    gw.matar();
    gw.subir().await;
    let v = gw.esperar(&id, &["aguardando_aprovacao"]).await;
    assert!(v["motivos_aprovacao"].to_string().contains("CPF"), "{v}");
    assert_eq!(f.efeitos.load(Ordering::SeqCst), 0);
    gw.decidir(&id, true).await;
    let v = gw.esperar(&id, &["concluida", "falhou"]).await;
    assert_eq!(v["estado"], "concluida", "{v}\n{}", gw.log());
    assert_eq!(f.efeitos.load(Ordering::SeqCst), 1);
}

// ---- F14: livro de evidências no binário real ----

fn passos_de_ferramenta(v: &Value) -> Vec<Value> {
    v["passos"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["tipo"] == "ferramenta")
        .cloned()
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn evidencias_sobrevivem_ao_kill_e_adulteracao_aparece() {
    let (f, mut gw, d) = cenario(false).await;
    *f.argumentos.lock().unwrap() = Some(json!({"chave": "cliente 529.982.247-25"}));
    let chave = gw.json("/evidence/chave").await["chave_publica"].clone();
    let id = gw.executar().await;
    gw.esperar(&id, &["aguardando_aprovacao"]).await;
    gw.matar();
    gw.subir().await;
    assert_eq!(
        gw.json("/evidence/chave").await["chave_publica"],
        chave,
        "a chave do livro tem de voltar do cofre"
    );
    gw.esperar(&id, &["aguardando_aprovacao"]).await;
    gw.decidir(&id, true).await;
    let v = gw.esperar(&id, &["concluida", "falhou"]).await;
    assert_eq!(v["estado"], "concluida", "{v}\n{}", gw.log());

    // Uma evidência por passo de ferramenta, com quem aprovou.
    let ferramentas = passos_de_ferramenta(&v);
    let ev = gw.json(&format!("/evidence/entries?execucao={id}")).await;
    let entradas = ev["entries"].as_array().unwrap();
    assert_eq!(entradas.len(), ferramentas.len(), "{ev}\n{v}");
    assert!(!entradas.is_empty());
    for (p, e) in ferramentas.iter().zip(entradas) {
        assert_eq!(p["detalhe"]["evidencia"]["id"], e["id"], "{p}\n{e}");
        assert_eq!(e["payload"]["passo"], p["numero"]);
    }
    let ultima = entradas.last().unwrap();
    assert_eq!(ultima["payload"]["veredito_egress"], "exigir_aprovacao");
    assert!(ultima["payload"]["achados"].to_string().contains("cpf"));
    assert!(ultima["payload"]["aprovado_por"].is_string(), "{ultima}");
    // O livro não guarda o CPF, só hashes.
    assert!(!ev.to_string().contains("529.982.247-25"));
    let ver = gw.json("/evidence/verificar").await;
    assert_eq!(ver["valida"], true, "{ver}");

    // Com o gateway parado, alguém mexe no banco: a verificação acusa.
    gw.matar();
    let banco = d.path().join(".zylos").join("evidencias.db");
    let c = rusqlite::Connection::open(&banco).unwrap();
    let n = c
        .execute(
            "UPDATE ledger_entries SET payload = replace(payload, 'exigir_aprovacao', 'liberar')",
            [],
        )
        .unwrap();
    assert!(n > 0);
    drop(c);
    gw.subir().await;
    let ver = gw.json("/evidence/verificar").await;
    assert_eq!(ver["valida"], false, "{ver}");
    assert!(
        ver["invalidas"].to_string().contains("payload_hash"),
        "{ver}"
    );
}

/// Telegram de mentira: entrega as mensagens da `fila` e guarda os textos `enviadas`.
#[derive(Clone, Default)]
struct TelegramFalso {
    fila: Arc<std::sync::Mutex<Vec<Value>>>,
    enviadas: Arc<std::sync::Mutex<Vec<String>>>,
}

impl TelegramFalso {
    async fn subir(&self) -> String {
        use axum::routing::{any, get};
        let app = Router::new()
            .route(
                "/botTOKEN/getUpdates",
                get(|State(t): State<TelegramFalso>| async move {
                    tokio::time::sleep(Duration::from_millis(30)).await;
                    let v = std::mem::take(&mut *t.fila.lock().unwrap());
                    Json(json!({"ok": true, "result": v}))
                }),
            )
            .route(
                "/botTOKEN/sendMessage",
                post(
                    |State(t): State<TelegramFalso>, Json(c): Json<Value>| async move {
                        let texto = c["text"].as_str().unwrap_or_default().to_string();
                        t.enviadas.lock().unwrap().push(texto);
                        Json(json!({"ok": true, "result": {"message_id": 1}}))
                    },
                ),
            )
            .fallback(any(|| async { Json(json!({"ok": true, "result": true})) }))
            .with_state(self.clone());
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", l.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        url
    }

    fn chega(&self, id: i64, texto: &str) {
        self.fila.lock().unwrap().push(json!({
            "update_id": id,
            "message": {"chat": {"id": 42}, "from": {"id": 7}, "text": texto}
        }));
    }

    async fn esperar(&self, trecho: &str, gw: &Gateway) {
        let inicio = Instant::now();
        while !self
            .enviadas
            .lock()
            .unwrap()
            .iter()
            .any(|t| t.contains(trecho))
        {
            assert!(
                inicio.elapsed() < Duration::from_secs(60),
                "não chegou {trecho:?}: {:?} {}",
                self.enviadas.lock().unwrap(),
                gw.log()
            );
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }
}

/// 101.2 e 101.4: o zylos cai antes de responder uma mensagem do Telegram. O relatório
/// seguinte diz que ela ficou sem resposta; a respondida não entra na conta.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn caos_mensagem_sem_resposta_aparece_no_relatorio() {
    const AVISO: &str = "Mensagens: uma no telegram de";
    let (f, mut gw, d) = cenario(false).await;
    gw.matar();
    let tg = TelegramFalso::default();
    gw.extras = vec![
        ("ZYLOS_TELEGRAM_TOKEN", "TOKEN".into()),
        ("ZYLOS_TELEGRAM_BOT", "caos".into()),
        ("ZYLOS_TELEGRAM_CHATS", "42".into()),
        ("ZYLOS_TELEGRAM_API", tg.subir().await),
    ];
    gw.subir().await;
    let codigo: Value = gw
        .http
        .post(gw.url("/canais/vinculos/codigo"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    tg.chega(
        1,
        &format!("/vincular {}", codigo["codigo"].as_str().unwrap()),
    );
    tg.esperar("agora age como", &gw).await;

    f.pausa.store(Pausa::Modelo as u8, Ordering::SeqCst);
    tg.chega(2, "registre k1");
    esperar_sinal(&f).await;
    gw.matar();

    // Como se tivesse chegado há 20 minutos.
    let livro = d.path().join(".zylos").join("mensagens_abertas.json");
    let mut v: Value = serde_json::from_slice(&std::fs::read(&livro).unwrap()).unwrap();
    for a in v["abertas"].as_object_mut().unwrap().values_mut() {
        a["desde"] = json!(a["desde"].as_i64().unwrap() - 20 * 60);
    }
    std::fs::write(&livro, v.to_string()).unwrap();

    gw.subir().await;
    let relatorio = gw.relatorio().await;
    assert!(relatorio.contains(AVISO), "{relatorio}");

    // A seguinte é respondida e não entra na conta.
    f.pausa.store(Pausa::Nenhuma as u8, Ordering::SeqCst);
    tg.chega(3, "registre k1");
    tg.esperar("fim", &gw).await;
    let inicio = Instant::now();
    loop {
        let v: Value = serde_json::from_slice(&std::fs::read(&livro).unwrap()).unwrap();
        if v["abertas"].as_object().unwrap().len() == 1 {
            break;
        }
        assert!(inicio.elapsed() < Duration::from_secs(10), "{v}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}
