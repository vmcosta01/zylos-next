//! `--ligar`: um zylos de verdade (gateway e painel), isolado numa pasta, para usar e tentar
//! quebrar. O modelo é de mentira e segue `<pasta>/roteiro.json`, lido a cada pedido.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use axum::extract::State;
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};

use crate::servidores::{comando_do_gateway, porta_livre};

/// O roteiro visto por último e quantos passos dele já foram usados.
#[derive(Default)]
struct Roteiro {
    texto: String,
    usados: usize,
}

impl Roteiro {
    /// O passo deste pedido. Texto diferente do anterior recomeça; lista no fim dá "Feito.".
    fn proximo(&mut self, texto: &str) -> Result<Value> {
        if self.texto != texto {
            self.texto = texto.to_string();
            self.usados = 0;
        }
        let passos: Vec<Value> =
            serde_json::from_str(texto).context("roteiro.json não é uma lista JSON de passos")?;
        let passo = passos.get(self.usados).cloned();
        self.usados += 1;
        Ok(passo.unwrap_or_else(|| json!({"texto": "Feito."})))
    }

    /// O passo da vez, se ele responde à pergunta à parte `nome`: `{"escolhas": "- estilo"}`.
    fn a_parte(&mut self, texto: &str, nome: &str) -> Result<Value> {
        let antes = if self.texto == texto { self.usados } else { 0 };
        let passo = self.proximo(texto)?;
        Ok(match passo[nome].as_str() {
            Some(resposta) => json!({"texto": resposta}),
            None => {
                self.usados = antes;
                json!({"texto": "nenhuma"})
            }
        })
    }
}

/// As perguntas que o agente faz à parte, antes e depois do trabalho (F103), e o passo do roteiro
/// que responde a cada uma. Sem esse passo na vez, a resposta é "nenhuma" e o roteiro não anda.
const PERGUNTAS_A_PARTE: [(&str, &str); 2] = [
    ("quais escolhas da pessoa ele teria de inventar", "escolhas"),
    ("Compare a entrega com o que foi combinado", "faltas"),
];

/// O nome do passo que responde a este pedido, se ele for uma das perguntas à parte.
fn pergunta_a_parte(pedido: &Value) -> Option<&'static str> {
    let ultima = pedido["messages"].as_array()?.last()?["content"].to_string();
    let (_, passo) = PERGUNTAS_A_PARTE
        .iter()
        .find(|(frase, _)| ultima.contains(frase))?;
    Some(passo)
}

struct Modelo {
    pasta: PathBuf,
    roteiro: Mutex<Roteiro>,
}

impl Modelo {
    /// Escolhe o passo e anota o pedido em `pedidos.jsonl`.
    fn passo(&self, pedido: &Value) -> Result<Value> {
        // A trava também ordena as linhas de `pedidos.jsonl`.
        let mut roteiro = self
            .roteiro
            .lock()
            .map_err(|_| anyhow::anyhow!("roteiro travado"))?;
        let passo = match std::fs::read_to_string(self.pasta.join("roteiro.json")) {
            Ok(texto) => match pergunta_a_parte(pedido) {
                Some(nome) => roteiro.a_parte(&texto, nome)?,
                None => roteiro.proximo(&texto)?,
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => json!({"texto": "Feito."}),
            Err(e) => return Err(e).context("ler roteiro.json"),
        };
        let mut anotados = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.pasta.join("pedidos.jsonl"))?;
        writeln!(anotados, "{}", json!({"pedido": pedido, "resposta": passo}))?;
        Ok(passo)
    }
}

fn erro(status: StatusCode, mensagem: &str) -> Response {
    (status, Json(json!({"error": {"message": mensagem}}))).into_response()
}

async fn conversar(State(modelo): State<Arc<Modelo>>, Json(pedido): Json<Value>) -> Response {
    let passo = match modelo.passo(&pedido) {
        Ok(p) => p,
        Err(e) => return erro(StatusCode::INTERNAL_SERVER_ERROR, &format!("{e:#}")),
    };
    if let Some(s) = passo["espera"].as_u64() {
        tokio::time::sleep(Duration::from_secs(s)).await;
    }
    if let Some(s) = passo["status"].as_u64() {
        let status = u16::try_from(s)
            .ok()
            .and_then(|s| StatusCode::from_u16(s).ok())
            .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        return erro(status, "erro de mentira");
    }
    responder(&passo, pedido["stream"] == true)
}

fn responder(passo: &Value, em_partes: bool) -> Response {
    let (mensagem, fim) = match passo["ferramenta"].as_str() {
        Some(nome) => {
            let args = passo.get("args").cloned().unwrap_or_else(|| json!({}));
            let chamada = json!([{"index": 0, "id": "c1", "type": "function", "function": {
                "name": nome.replace('.', "__"), "arguments": args.to_string()}}]);
            (
                json!({"role": "assistant", "content": null, "tool_calls": chamada}),
                "tool_calls",
            )
        }
        None => {
            let texto = passo["texto"].as_str().unwrap_or("Feito.");
            (json!({"role": "assistant", "content": texto}), "stop")
        }
    };
    let uso = json!({"prompt_tokens": 100, "completion_tokens": 10, "total_tokens": 110});
    if !em_partes {
        return Json(
            json!({"id": "x", "object": "chat.completion", "model": "falso", "usage": uso,
            "choices": [{"index": 0, "message": mensagem, "finish_reason": fim}]}),
        )
        .into_response();
    }
    let parte = |delta: Value, fim: Value| {
        json!({"id": "x", "object": "chat.completion.chunk", "model": "falso",
            "choices": [{"index": 0, "delta": delta, "finish_reason": fim}]})
    };
    let primeira = parte(mensagem, Value::Null);
    let mut ultima = parte(json!({}), json!(fim));
    ultima["usage"] = uso;
    let corpo = format!("data: {primeira}\n\ndata: {ultima}\n\ndata: [DONE]\n\n");
    ([(header::CONTENT_TYPE, "text/event-stream")], corpo).into_response()
}

/// Sobe o modelo de mentira e devolve o endereço dele.
async fn subir_modelo(pasta: &Path) -> Result<String> {
    let modelo = Arc::new(Modelo {
        pasta: pasta.to_path_buf(),
        roteiro: Mutex::default(),
    });
    let lista = json!({"object": "list", "data": [{"id": "falso", "object": "model"}]});
    let app = Router::new()
        .route("/v1/chat/completions", post(conversar))
        .route("/v1/models", get(|| async move { Json(lista) }))
        .with_state(modelo);
    let ouvinte = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let endereco = ouvinte.local_addr()?;
    tokio::spawn(async move {
        let _ = axum::serve(ouvinte, app).await;
    });
    Ok(format!("http://{endereco}"))
}

/// Escreve o bot, o provedor e as pastas. O que já existe fica, menos o `provedores.toml`: a
/// porta do modelo muda a cada vez.
fn preparar(pasta: &Path, modelo: &str) -> Result<()> {
    let (bot, projeto) = (pasta.join("bots/teste"), pasta.join("projeto"));
    for p in [&bot, &projeto, &pasta.join("hermes")] {
        std::fs::create_dir_all(p)?;
    }
    let espaco = serde_json::to_string(&projeto.to_string_lossy())?;
    let bot_toml = format!(
        "provedor = \"falso\"\nmodelo = \"falso\"\n\n[ferramentas]\n\
         permitidas = [\"arquivos.*\", \"matematica.*\"]\n\n[espaco]\npasta = {espaco}\n"
    );
    for (arquivo, texto) in [
        (bot.join("bot.toml"), bot_toml.as_str()),
        (bot.join("ALMA.md"), "Você é um bot de teste.\n"),
        (pasta.join("hermes/.env"), "FALSA_KEY=sk-falsa\n"),
    ] {
        if !arquivo.exists() {
            std::fs::write(arquivo, texto)?;
        }
    }
    std::fs::write(
        pasta.join("provedores.toml"),
        format!(
            "[[provedor]]\nnome = \"falso\"\nlingua = \"openai_chat\"\nendereco = \"{modelo}/v1\"\n\
             nome_chave = \"FALSA_KEY\"\nmodelo_padrao = \"falso\"\nsuporta_ferramentas = true\n"
        ),
    )?;
    Ok(())
}

/// Entre aspas simples, para o shell.
fn aspas(p: &Path) -> String {
    format!("'{}'", p.to_string_lossy().replace('\'', r"'\''"))
}

/// Um `zylos-cli` na pasta que só fala com este zylos, sem mudar o ambiente de quem chama.
fn escrever_cli(pasta: &Path, cli: &Path, url: &str) -> Result<PathBuf> {
    let p = |resto: &str| aspas(&pasta.join(resto));
    let casa = aspas(pasta);
    let texto = format!(
        "#!/bin/sh\ncd {casa} || exit 1\nexec env HOME={casa} USERPROFILE={casa} \
         ZYLOS_DADOS={casa} ZYLOS_GATEWAY_URL={url} ZYLOS_BOTS_DIR={} ZYLOS_PROVEDORES={} \
         HERMES_HOME={} {} \"$@\"\n",
        p("bots"),
        p("provedores.toml"),
        p("hermes"),
        aspas(cli)
    );
    let arquivo = pasta.join("zylos-cli");
    std::fs::write(&arquivo, texto)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(&arquivo, std::fs::Permissions::from_mode(0o755))?;
    }
    Ok(arquivo)
}

fn fim_do_log(pasta: &Path) -> String {
    let log = std::fs::read(pasta.join("gateway.log")).unwrap_or_default();
    String::from_utf8_lossy(&log[log.len().saturating_sub(2000)..]).into_owned()
}

async fn pediram_para_parar() {
    #[cfg(unix)]
    if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
        tokio::select! {
            _ = s.recv() => {}
            _ = tokio::signal::ctrl_c() => {}
        }
        return;
    }
    let _ = tokio::signal::ctrl_c().await;
}

/// Liga e fica no ar até Ctrl+C. Sem `pasta`, usa uma temporária, que some ao sair.
pub async fn ligar(gateway: &Path, dist: &Path, pasta: Option<PathBuf>) -> Result<()> {
    let temporaria = tempfile::tempdir()?;
    let pasta = pasta.unwrap_or_else(|| temporaria.path().to_path_buf());
    std::fs::create_dir_all(&pasta)?;
    let pasta = std::path::absolute(&pasta)?;
    preparar(&pasta, &subir_modelo(&pasta).await?)?;

    let porta = porta_livre()?;
    let log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(pasta.join("gateway.log"))?;
    let mut filho = comando_do_gateway(gateway, &pasta, porta)
        .env("ZYLOS_COCKPIT_DIR", dist)
        .env("ZYLOS_DISCO_MIN_PCT", "0")
        .env("ZYLOS_MEMORIA_MIN_PCT", "0")
        .env("RUST_LOG", "info")
        .stdout(log.try_clone()?)
        .stderr(log)
        .spawn()
        .with_context(|| format!("rodar {} (compile o zylos-gateway)", gateway.display()))?;
    let url = format!("http://127.0.0.1:{porta}");
    let saude = format!("{url}/api/v1/health");
    let http = reqwest::Client::builder().no_proxy().build()?;
    let prazo = Instant::now() + Duration::from_secs(90);
    while !matches!(http.get(&saude).send().await, Ok(r) if r.status().is_success()) {
        if let Some(saida) = filho.try_wait()? {
            bail!("o gateway caiu ao ligar ({saida}):\n{}", fim_do_log(&pasta));
        }
        if Instant::now() >= prazo {
            bail!("o gateway não respondeu em 90 s:\n{}", fim_do_log(&pasta));
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
    }

    let cli = escrever_cli(&pasta, &gateway.with_file_name("zylos-cli"), &url)?;
    // Compilação que falha deixa o programa antigo no lugar: a idade mostra isso.
    let minutos = std::fs::metadata(gateway)?.modified()?.elapsed()?.as_secs() / 60;
    println!("Gateway compilado há {minutos} min");
    println!("Painel: {url}/");
    println!("Linha de comando: {} --help", cli.display());
    println!(
        "Roteiro do modelo: {}",
        pasta.join("roteiro.json").display()
    );
    println!(
        "O que o modelo recebeu: {}",
        pasta.join("pedidos.jsonl").display()
    );
    println!("Log: {}", pasta.join("gateway.log").display());
    println!("PRONTO (Ctrl+C desliga)");
    std::io::stdout().flush()?;

    tokio::select! {
        () = pediram_para_parar() => {
            filho.kill().await?;
            Ok(())
        }
        saida = filho.wait() => bail!("o gateway caiu sozinho ({}):\n{}", saida?, fim_do_log(&pasta)),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn roteiro_segue_a_ordem_e_recomeca_quando_muda() -> Result<()> {
        let mut r = Roteiro::default();
        let dois = r#"[{"texto":"um"},{"texto":"dois"}]"#;
        for esperado in ["um", "dois", "Feito.", "Feito."] {
            assert_eq!(r.proximo(dois)?["texto"], esperado);
        }
        assert_eq!(r.proximo(r#"[{"texto":"novo"}]"#)?["texto"], "novo");
        assert!(r.proximo("{quebrado").is_err());
        Ok(())
    }

    #[test]
    fn pergunta_a_parte_so_gasta_o_passo_dela() -> Result<()> {
        let mut r = Roteiro::default();
        let t = r#"[{"texto":"um"},{"escolhas":"- estilo"},{"texto":"dois"}]"#;
        assert_eq!(r.a_parte(t, "escolhas")?["texto"], "nenhuma");
        assert_eq!(r.proximo(t)?["texto"], "um");
        assert_eq!(r.a_parte(t, "faltas")?["texto"], "nenhuma");
        assert_eq!(r.a_parte(t, "escolhas")?["texto"], "- estilo");
        assert_eq!(r.proximo(t)?["texto"], "dois");
        let p = pedido_com("quais escolhas da pessoa ele teria de inventar");
        assert_eq!(pergunta_a_parte(&p), Some("escolhas"));
        assert_eq!(pergunta_a_parte(&pedido_com("oi")), None);
        Ok(())
    }

    fn pedido_com(texto: &str) -> Value {
        json!({"messages": [{"role": "user", "content": texto}]})
    }

    #[test]
    fn aspas_protegem_o_shell() {
        assert_eq!(aspas(Path::new("/tmp/d'água")), r"'/tmp/d'\''água'");
    }
}
