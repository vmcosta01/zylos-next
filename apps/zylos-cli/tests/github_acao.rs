//! F34.5 de ponta a ponta: os scripts da Action (`integracoes/github-action`), o
//! `zylos-gateway` e o `zylos-cli` de verdade, com o GitHub e o modelo falsos e um repositório
//! git no disco no lugar do github.com.
//!
//! Só em Linux x86_64, o único sistema em que a Action roda.
#![cfg(all(target_os = "linux", target_arch = "x86_64"))]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::{Arc, Mutex};

use axum::extract::{Path as Caminho, State};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use serde_json::{json, Value};

const REPO: &str = "dona/loja";
const CHAVE: &str = "sk-falsa-da-action";
const TOKEN: &str = "token-falso-do-github";

/// O que o GitHub falso guardou e o que o modelo falso recebeu.
#[derive(Default)]
struct Mundo {
    sha: Mutex<String>,
    /// O repositório de onde o PR vem; vazio é o próprio.
    fork: Mutex<String>,
    comentarios: Mutex<Vec<String>>,
    pedidos: Mutex<Vec<String>>,
}

type Estado = State<Arc<Mundo>>;

async fn modelo(State(m): Estado, Json(c): Json<Value>) -> Json<Value> {
    m.pedidos.lock().unwrap().push(c.to_string());
    let ferramentas = c["tools"].as_array().cloned().unwrap_or_default();
    let nomes = || {
        ferramentas
            .iter()
            .filter_map(|t| t["function"]["name"].as_str())
    };
    let usadas = c["messages"].as_array().into_iter().flatten();
    let usadas = usadas.filter(|m| m["role"] == "tool").count();
    let chamar = |nome: &str, args: Value| {
        let funcao = json!({"name": nome, "arguments": args.to_string()});
        json!({"content": null, "tool_calls": [{"id": format!("c{usadas}"), "type": "function", "function": funcao}]})
    };
    // As ferramentas de arquivo só aparecem depois que o modelo abre a categoria.
    let escrever = nomes().find(|n| n.starts_with("arquivos") && n.ends_with("escrever"));
    let mensagem = match (escrever, usadas) {
        (_, 0) if nomes().any(|n| n == "abrir") => {
            chamar("abrir", json!({"categorias": ["arquivos"]}))
        }
        (Some(nome), 1) => chamar(
            nome,
            json!({"caminho": "soma.txt", "conteudo": "2 + 2 = 4\n"}),
        ),
        _ => json!({"content": "A conta estava errada; agora dá 4."}),
    };
    let fim = if mensagem["content"].is_null() {
        "tool_calls"
    } else {
        "stop"
    };
    Json(json!({
        "choices": [{"message": mensagem, "finish_reason": fim}],
        "usage": {"prompt_tokens": 10, "completion_tokens": 5},
    }))
}

async fn permissao(Caminho(login): Caminho<String>) -> Json<Value> {
    Json(json!({"permission": if login == "ana" { "write" } else { "read" }}))
}

async fn pr(State(m): Estado) -> Json<Value> {
    let repo = json!({"full_name": REPO});
    let fork = m.fork.lock().unwrap().clone();
    let origem = if fork.is_empty() {
        repo.clone()
    } else {
        json!({"full_name": fork})
    };
    Json(json!({
        "number": 7, "title": "Somar", "user": {"login": "ana"}, "body": "",
        "head": {"ref": "somar", "sha": *m.sha.lock().unwrap(), "repo": origem},
        "base": {"ref": "main", "repo": repo},
    }))
}

async fn listar(State(m): Estado) -> Json<Value> {
    let cs = m.comentarios.lock().unwrap();
    let robo = |(id, corpo)| json!({"id": id, "body": corpo, "user": {"login": "github-actions[bot]", "type": "Bot"}});
    Json(cs.iter().enumerate().map(robo).collect())
}

async fn comentar(State(m): Estado, Json(c): Json<Value>) -> Json<Value> {
    let mut cs = m.comentarios.lock().unwrap();
    cs.push(c["body"].as_str().unwrap().to_string());
    Json(json!({"id": cs.len() - 1}))
}

async fn editar(
    State(m): Estado,
    Caminho(id): Caminho<usize>,
    Json(c): Json<Value>,
) -> Json<Value> {
    m.comentarios.lock().unwrap()[id] = c["body"].as_str().unwrap().to_string();
    Json(json!({"id": id}))
}

async fn servir(m: Arc<Mundo>) -> String {
    let r = format!("/repos/{REPO}");
    let app = Router::new()
        .route("/v1/chat/completions", post(modelo))
        .route(
            &format!("{r}/collaborators/:login/permission"),
            get(permissao),
        )
        .route(&format!("{r}/pulls/7"), get(pr))
        .route(
            &format!("{r}/issues/7/comments"),
            get(listar).post(comentar),
        )
        .route(&format!("{r}/issues/comments/:id"), patch(editar))
        .with_state(m);
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endereco = format!("http://{}", l.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    endereco
}

fn git(pasta: &Path, args: &[&str]) -> String {
    let s = Command::new("git")
        .args(["-c", "user.name=ana", "-c", "user.email=ana@exemplo.com"])
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "protocol.file.allow=always",
        ])
        .args(args)
        .current_dir(pasta)
        .output()
        .unwrap();
    assert!(
        s.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&s.stderr)
    );
    String::from_utf8(s.stdout).unwrap().trim().to_string()
}

/// O repositório "no GitHub", com o PR 7 no ramo `somar`, e o checkout raso que o Actions faz.
fn repositorio(raiz: &Path) -> String {
    let nuvem = raiz.join(format!("nuvem/{REPO}.git"));
    let autora = raiz.join("autora");
    std::fs::create_dir_all(&nuvem).unwrap();
    std::fs::create_dir_all(&autora).unwrap();
    git(&nuvem, &["init", "-q", "--bare", "-b", "main"]);
    git(&autora, &["init", "-q", "-b", "main"]);
    let remoto = format!("file://{}", nuvem.display());
    let commit = |arquivo: &str, texto: &str, ramo: &str| {
        std::fs::write(autora.join(arquivo), texto).unwrap();
        git(&autora, &["add", "."]);
        git(&autora, &["commit", "-q", "-m", arquivo]);
        git(&autora, &["push", "-q", &remoto, &format!("HEAD:{ramo}")]);
    };
    commit("leia.md", "loja\n", "refs/heads/main");
    git(&autora, &["checkout", "-q", "-b", "somar"]);
    commit("soma.txt", "2 + 2 = 5\n", "refs/heads/somar");
    let sha = git(&autora, &["rev-parse", "HEAD"]);
    git(&nuvem, &["update-ref", "refs/pull/7/head", &sha]);
    // O main andou depois que o PR nasceu: o ponto comum fica fora do checkout raso.
    git(&autora, &["checkout", "-q", "main"]);
    commit("leia.md", "loja nova\n", "refs/heads/main");
    git(raiz, &["clone", "-q", "--depth=1", &remoto, "copia"]);
    sha
}

fn binario(nome: &str) -> PathBuf {
    let cli = PathBuf::from(env!("CARGO_BIN_EXE_zylos-cli"));
    let caminho = cli.with_file_name(nome);
    if !caminho.exists() {
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
        let s = Command::new(cargo)
            .args(["build", "-p", nome, "--bin", nome])
            .status()
            .unwrap();
        assert!(s.success(), "não compilei o {nome}");
    }
    caminho
}

fn log(r: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&r.stdout),
        String::from_utf8_lossy(&r.stderr)
    )
}

/// Roda os dois passos do `action.yml` como o Actions rodaria para um comentário de `autor`.
fn rodar_action(raiz: &Path, api: &str, autor: &str, corrigir: &str) -> (Output, String) {
    let acao = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../integracoes/github-action");
    let evento = json!({
        "action": "created",
        "repository": {"full_name": REPO, "default_branch": "main"},
        "issue": {"number": 7, "title": "Somar", "pull_request": {}, "user": {"login": "ana"}},
        "comment": {"id": 42, "body": "@zylos conserte a conta", "user": {"login": autor, "type": "User"}},
    });
    std::fs::write(raiz.join("evento.json"), evento.to_string()).unwrap();
    let saida = raiz.join(format!("saida-{autor}"));
    let gateway = binario("zylos-gateway");
    let bash = |script: &str| {
        let mut c = Command::new("bash");
        c.arg(acao.join(script))
            .current_dir(raiz.join("copia"))
            .env("GITHUB_ACTION_PATH", &acao)
            .env("RUNNER_TEMP", raiz.join("temp"))
            .env("TOKEN", TOKEN);
        c
    };
    std::fs::create_dir_all(raiz.join("temp")).unwrap();
    let instalar = bash("instalar.sh")
        .env("BINARIOS", gateway.parent().unwrap())
        .env("VERSAO", "")
        .output()
        .unwrap();
    assert!(instalar.status.success(), "{}", log(&instalar));
    let r = bash("atender.sh")
        .envs([
            ("PROVEDOR", "proprio"),
            ("ENDERECO", &format!("{api}/v1")),
            ("CHAVE", CHAVE),
            ("MODELO", "m"),
            ("BOT", ""),
            ("PASTA_BOTS", ""),
            ("GATILHO", "@zylos"),
            ("CORRIGIR", corrigir),
            ("MAX_USD", "1"),
            ("MAX_PASSOS", "10"),
            ("MAX_SEGUNDOS", "60"),
            ("GITHUB_REPOSITORY", REPO),
            ("GITHUB_API_URL", api),
            ("GITHUB_RUN_ID", "99"),
            ("GITHUB_EVENT_NAME", "issue_comment"),
        ])
        .env(
            "GITHUB_SERVER_URL",
            format!("file://{}", raiz.join("nuvem").display()),
        )
        .env("GITHUB_WORKSPACE", raiz.join("copia"))
        .env("GITHUB_EVENT_PATH", raiz.join("evento.json"))
        .env("GITHUB_OUTPUT", &saida)
        .output()
        .unwrap();
    (r, std::fs::read_to_string(saida).unwrap_or_default())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn comentario_vira_correcao_no_ramo_do_pr() {
    let d = tempfile::tempdir().unwrap();
    let raiz = d.path().canonicalize().unwrap();
    let mundo = Arc::new(Mundo::default());
    *mundo.sha.lock().unwrap() = repositorio(&raiz);
    let api = servir(mundo.clone()).await;
    let atender = |autor: &'static str, corrigir: &'static str| {
        let (raiz, api) = (raiz.clone(), api.clone());
        tokio::task::spawn_blocking(move || rodar_action(&raiz, &api, autor, corrigir))
    };

    // Quem não escreve no repositório não gasta modelo nem ganha resposta.
    let (r, saida) = atender("curioso", "sim").await.unwrap();
    assert!(r.status.success(), "{}", log(&r));
    assert!(saida.contains("ignorado"), "{saida}");
    assert!(mundo.pedidos.lock().unwrap().is_empty());
    assert!(mundo.comentarios.lock().unwrap().is_empty());

    // PR de fork: responde pelo diff, sem trazer o código para o disco nem mudar o ramo.
    let nuvem = raiz.join(format!("nuvem/{REPO}.git"));
    *mundo.fork.lock().unwrap() = "curioso/loja".into();
    let (r, saida) = atender("ana", "sim").await.unwrap();
    assert!(r.status.success(), "{}", log(&r));
    assert!(saida.contains("respondido"), "{saida}");
    assert!(!raiz.join("copia/soma.txt").exists());
    assert_eq!(git(&nuvem, &["rev-list", "--count", "main..somar"]), "1");
    let pedidos = std::mem::take(&mut *mundo.pedidos.lock().unwrap()).join("\n");
    assert!(pedidos.contains("2 + 2 = 5") && !pedidos.contains(TOKEN));
    let comentarios = std::mem::take(&mut *mundo.comentarios.lock().unwrap());
    assert!(comentarios[0].contains("vem de um fork"), "{comentarios:?}");
    mundo.fork.lock().unwrap().clear();

    let (r, saida) = atender("ana", "sim").await.unwrap();
    let texto = log(&r);
    assert!(r.status.success(), "{texto}");
    assert!(saida.contains("corrigido"), "{saida}\n{texto}");
    assert_eq!(git(&nuvem, &["show", "somar:soma.txt"]), "2 + 2 = 4");
    assert_eq!(git(&nuvem, &["rev-list", "--count", "main..somar"]), "2");
    assert!(saida.contains(&git(&nuvem, &["rev-parse", "somar"])));

    let comentarios = mundo.comentarios.lock().unwrap().clone();
    assert_eq!(
        comentarios.len(),
        1,
        "o andamento é um comentário só: {comentarios:?}"
    );
    assert!(comentarios[0].contains("agora dá 4"), "{}", comentarios[0]);
    assert!(!comentarios[0].contains('⏳'), "{}", comentarios[0]);

    // O bot viu o diff do PR e nunca o token; a chave e o token não aparecem em lugar nenhum
    // além da ordem que manda o Actions esconder a chave.
    let pedidos = mundo.pedidos.lock().unwrap().join("\n");
    assert!(pedidos.contains("2 + 2 = 5"));
    assert!(!pedidos.contains(TOKEN) && !comentarios[0].contains(TOKEN));
    let sem_mascara = texto.replace(&format!("::add-mask::{CHAVE}"), "");
    assert!(
        !sem_mascara.contains(CHAVE) && !sem_mascara.contains(TOKEN),
        "{texto}"
    );
}
