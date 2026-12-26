//! Testes de ponta a ponta do modo sem tela (`zylos-cli -p`): o binário fala com um
//! gateway falso (axum) e o teste controla quando a execução vira terminal.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::process::Command;

const ESPERA: Duration = Duration::from_secs(30);

/// O que `GET /api/v1/execucoes/:id` devolve agora; `None` devolve HTTP 500.
type Estado = Arc<Mutex<Option<Value>>>;

fn estado(valor: Value) -> Estado {
    Arc::new(Mutex::new(Some(valor)))
}

/// Execução `rodando` com uma mensagem, ainda sem fim.
fn rodando() -> Value {
    json!({
        "id": "e1",
        "bot": "bot-teste",
        "estado": "rodando",
        "motivo_fim": Value::Null,
        "resposta": Value::Null,
        "erro": Value::Null,
        "resposta_estruturada": Value::Null,
        "passos": [],
        "gasto": Value::Null,
        "atualizada_em": Value::Null,
        "mensagens": [
            {
                "papel": "assistente",
                "partes": [{ "tipo": "texto", "texto": "primeira mensagem" }]
            }
        ]
    })
}

/// Execução terminal: `estado` e `motivo_fim` vêm do caso; `resposta` só existe
/// quando o estado é `concluida`.
fn terminal(estado: &str, motivo_fim: Option<&str>, resposta: Option<&str>) -> Value {
    let mut v = rodando();
    v["estado"] = json!(estado);
    v["motivo_fim"] = json!(motivo_fim);
    v["resposta"] = match resposta {
        Some(r) => json!(r),
        None => Value::Null,
    };
    v["mensagens"] = json!([
        {
            "papel": "assistente",
            "partes": [{ "tipo": "texto", "texto": "primeira mensagem" }]
        },
        {
            "papel": "assistente",
            "partes": [{ "tipo": "texto", "texto": "segunda mensagem" }]
        }
    ]);
    v
}

async fn buscar_execucao(State(estado): State<Estado>) -> Result<Json<Value>, StatusCode> {
    let atual = estado.lock().unwrap_or_else(|e| e.into_inner()).clone();
    atual.map(Json).ok_or(StatusCode::INTERNAL_SERVER_ERROR)
}

/// Sobe o gateway falso numa porta efêmera e devolve a base da URL.
async fn subir_gateway(estado: Estado) -> String {
    let app = Router::new()
        .route(
            "/api/v1/bots/:nome/executar",
            post(|| async { Json(json!({ "execucao_id": "e1" })) }),
        )
        .route("/api/v1/execucoes/:id", get(buscar_execucao))
        .with_state(estado);
    let porta = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("porta efêmera");
    let endereco = porta.local_addr().expect("endereço local");
    tokio::spawn(async move { axum::serve(porta, app).await });
    format!("http://{endereco}")
}

/// Processo do binário com stdout/stderr em modo linha.
struct Processo {
    child: tokio::process::Child,
    stdout: BufReader<tokio::process::ChildStdout>,
    stderr: BufReader<tokio::process::ChildStderr>,
}

impl Processo {
    /// Lê uma linha de stdout com teto de 30 s; `None` se o processo fechou o stdout.
    async fn linha(&mut self) -> Option<String> {
        let mut linha = String::new();
        match tokio::time::timeout(ESPERA, self.stdout.read_line(&mut linha)).await {
            Ok(Ok(0)) => None,
            Ok(Ok(_)) => Some(linha),
            Ok(Err(e)) => panic!("falha lendo stdout: {e}"),
            Err(_) => panic!("sem linha de stdout em 30 s"),
        }
    }

    /// Espera o processo terminar e devolve o código de saída.
    async fn terminar(&mut self) -> i32 {
        let status = tokio::time::timeout(ESPERA, self.child.wait())
            .await
            .expect("processo não terminou em 30 s")
            .expect("falha esperando o processo");
        status.code().expect("processo sem código de saída")
    }

    /// Lê todo o stderr até o processo fechar o pipe.
    async fn stderr_todo(&mut self) -> String {
        let mut texto = String::new();
        tokio::time::timeout(ESPERA, self.stderr.read_to_string(&mut texto))
            .await
            .expect("stderr não fechou em 30 s")
            .expect("falha lendo stderr");
        texto
    }
}

/// Inicia o binário em modo sem tela contra o gateway falso.
fn iniciar(base: &str, saida: &str, dados: &std::path::Path) -> Processo {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_zylos-cli"));
    cmd.arg("-p")
        .arg("faça o teste")
        .arg("--bot")
        .arg("bot-teste")
        .arg("--saida")
        .arg(saida)
        .env("ZYLOS_DADOS", dados)
        .env("ZYLOS_SEM_TELA", "1")
        .env("ZYLOS_GATEWAY_URL", base)
        .env_remove("ZYLOS_BOT")
        .env_remove("ZYLOS_TOKEN")
        .stdin(std::process::Stdio::null())
        .kill_on_drop(true)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let mut child = cmd.spawn().expect("falha iniciando o binário");
    let stdout = child.stdout.take().expect("stdout do processo");
    let stderr = child.stderr.take().expect("stderr do processo");
    Processo {
        child,
        stdout: BufReader::new(stdout),
        stderr: BufReader::new(stderr),
    }
}

/// Espera uma linha de stdout e devolve o JSON dela.
async fn linha_json(p: &mut Processo) -> Value {
    let linha = p.linha().await.expect("stdout fechou sem a linha esperada");
    serde_json::from_str(&linha).unwrap_or_else(|e| panic!("linha não é JSON: {linha:?}: {e}"))
}

/// Troca o estado do gateway falso para o valor dado.
fn definir_estado(estado: &Estado, valor: Value) {
    *estado.lock().unwrap_or_else(|e| e.into_inner()) = Some(valor);
}

/// Caso 1: `--saida fluxo` mostra `inicio` e `mensagem` antes do fim, sem
/// duplicar mensagens depois, e termina com `fim` e código 0.
#[tokio::test(flavor = "multi_thread")]
async fn fluxo_mostra_inicio_e_mensagem_antes_do_fim() {
    let estado = estado(rodando());
    let base = subir_gateway(estado.clone()).await;
    let dados = tempfile::tempdir().expect("tempdir");
    let mut p = iniciar(&base, "fluxo", dados.path());

    // Antes de liberar o fim: exatamente `inicio` e `mensagem`, e o processo vive.
    let inicio = linha_json(&mut p).await;
    assert_eq!(inicio["tipo"], json!("inicio"));
    assert_eq!(inicio["id"], json!("e1"));
    assert_eq!(inicio["bot"], json!("bot-teste"));
    let mensagem = linha_json(&mut p).await;
    assert_eq!(mensagem["tipo"], json!("mensagem"));
    assert_eq!(mensagem["texto"], json!("primeira mensagem"));
    assert!(p.child.try_wait().expect("try_wait").is_none());

    // Libera o fim: saem só as mensagens novas, uma única vez, e o `fim`.
    definir_estado(&estado, terminal("concluida", None, Some("resposta final")));
    let segunda = linha_json(&mut p).await;
    assert_eq!(segunda["tipo"], json!("mensagem"));
    assert_eq!(segunda["texto"], json!("segunda mensagem"));
    let fim = linha_json(&mut p).await;
    assert_eq!(fim["tipo"], json!("fim"));
    assert_eq!(fim["estado"], json!("concluida"));
    assert_eq!(fim["codigo_saida"], json!(0));
    assert_eq!(p.terminar().await, 0);
    assert_eq!(p.stderr_todo().await, "");
}

/// Caso 2: `--saida json` não imprime nada antes do fim e, depois, um único JSON.
#[tokio::test(flavor = "multi_thread")]
async fn json_nada_antes_do_fim_e_um_unico_json() {
    let estado = estado(rodando());
    let base = subir_gateway(estado.clone()).await;
    let dados = tempfile::tempdir().expect("tempdir");
    let mut p = iniciar(&base, "json", dados.path());

    // Nada no stdout antes do fim: o processo vive e o stdout está vazio.
    let cedo = tokio::time::timeout(Duration::from_millis(900), p.stdout.fill_buf()).await;
    assert!(cedo.is_err(), "saiu algo antes do fim: {cedo:?}");

    definir_estado(&estado, terminal("concluida", None, Some("resposta final")));
    let mut texto = String::new();
    tokio::time::timeout(ESPERA, p.stdout.read_to_string(&mut texto))
        .await
        .expect("stdout não fechou em 30 s")
        .expect("falha lendo stdout");
    let valor: Value = serde_json::from_str(&texto).expect("stdout deve ser um JSON");
    assert_eq!(valor["codigo_saida"], json!(0));
    assert_eq!(valor["estado"], json!("concluida"));
    assert_eq!(valor["resposta"], json!("resposta final"));
    assert_eq!(p.terminar().await, 0);
    assert_eq!(p.stderr_todo().await, "");
}

/// Caso 3: `--saida texto` imprime exatamente a resposta e uma quebra de linha.
#[tokio::test(flavor = "multi_thread")]
async fn texto_imprime_so_a_resposta() {
    let estado = estado(rodando());
    let base = subir_gateway(estado.clone()).await;
    let dados = tempfile::tempdir().expect("tempdir");
    let mut p = iniciar(&base, "texto", dados.path());

    definir_estado(&estado, terminal("concluida", None, Some("resposta final")));
    let linha = p.linha().await.expect("stdout fechou sem a resposta");
    assert_eq!(linha, "resposta final\n");
    assert_eq!(p.terminar().await, 0);
    assert_eq!(p.stderr_todo().await, "");
}

/// Caso 4: tabela dos códigos de saída fixos (0 a 5) e do stderr exato.
#[tokio::test(flavor = "multi_thread")]
async fn tabela_de_codigos_de_saida() {
    let casos = [
        ("concluida", None, Some("resposta final"), 0, ""),
        ("falhou", Some("erro"), None, 1, "execução e1: erro\n"),
        ("falhou", Some("limite_passos"), None, 3, "execução e1: limite_passos\n"),
        ("falhou", Some("limite_tempo"), None, 3, "execução e1: limite_tempo\n"),
        ("falhou", Some("orcamento"), None, 3, "execução e1: orcamento\n"),
        (
            "aguardando_aprovacao",
            None,
            None,
            2,
            "a execução e1 parou à espera de uma pessoa: use `zylos bot decidir e1` ou `zylos bot responder e1 ...`\n",
        ),
        (
            "aguardando_resposta",
            None,
            None,
            2,
            "a execução e1 parou à espera de uma pessoa: use `zylos bot decidir e1` ou `zylos bot responder e1 ...`\n",
        ),
        (
            "travada",
            None,
            None,
            2,
            "a execução e1 parou à espera de uma pessoa: use `zylos bot decidir e1` ou `zylos bot responder e1 ...`\n",
        ),
        ("cancelada", None, None, 4, "execução e1: ?\n"),
        ("estado_desconhecido", None, None, 1, "execução e1: ?\n"),
    ];
    for (estado, motivo_fim, resposta, codigo, stderr_esperado) in casos {
        let estado_falso = self::estado(rodando());
        let base = subir_gateway(estado_falso.clone()).await;
        let dados = tempfile::tempdir().expect("tempdir");
        let mut p = iniciar(&base, "texto", dados.path());
        definir_estado(&estado_falso, terminal(estado, motivo_fim, resposta));
        let linha = p.linha().await;
        assert_eq!(linha, resposta.map(|r| format!("{r}\n")), "{estado}");
        assert_eq!(p.terminar().await, codigo, "estado {estado}");
        assert_eq!(p.stderr_todo().await, stderr_esperado, "estado {estado}");
    }
}

/// Caso 5: HTTP 500 no meio da espera vira a última linha `erro` e código 5.
#[tokio::test(flavor = "multi_thread")]
async fn http_500_no_meio_vira_erro_de_uso() {
    let estado = estado(rodando());
    let base = subir_gateway(estado.clone()).await;
    let dados = tempfile::tempdir().expect("tempdir");
    let mut p = iniciar(&base, "fluxo", dados.path());

    let inicio = linha_json(&mut p).await;
    assert_eq!(inicio["tipo"], json!("inicio"));
    let mensagem = linha_json(&mut p).await;
    assert_eq!(mensagem["tipo"], json!("mensagem"));

    // O próximo GET devolve 500; a CLI para com a linha `erro` e código 5.
    *estado.lock().unwrap_or_else(|e| e.into_inner()) = None;
    let erro = linha_json(&mut p).await;
    assert_eq!(erro["tipo"], json!("erro"));
    assert_eq!(erro["estado"], json!("erro"));
    assert!(erro["erro"]
        .as_str()
        .is_some_and(|s| s.contains("HTTP 500")));
    assert_eq!(p.terminar().await, 5);
    assert_eq!(p.stderr_todo().await, "");
}
