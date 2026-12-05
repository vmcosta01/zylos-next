//! herdr e Orca como ferramentas, com binários falsos (scripts) que gravam os argumentos e
//! respondem como as CLIs de verdade. Confere os argumentos, o `abrir` em dois passos do
//! herdr, a aprovação, o erro da CLI e o tempo limite.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};
use zylos_ferramentas::{Contexto, ErroFerramenta, Registro};

fn falso(pasta: &Path, nome: &str, corpo: &str) -> PathBuf {
    let p = pasta.join(nome);
    let log = pasta.join(format!("{nome}.log"));
    let script = format!(
        "#!/bin/sh\nfor a in \"$@\"; do printf '%s\\n' \"$a\" >> '{}'; done\necho '---' >> '{}'\n{corpo}\n",
        log.display(),
        log.display()
    );
    std::fs::write(&p, script).unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    p
}

fn chamadas(pasta: &Path, nome: &str) -> Vec<Vec<String>> {
    let t = std::fs::read_to_string(pasta.join(format!("{nome}.log"))).unwrap_or_default();
    t.split("---\n")
        .filter(|c| !c.trim().is_empty())
        .map(|c| c.lines().map(str::to_string).collect())
        .collect()
}

const HERDR: &str = r#"case "$1 $2" in
  "workspace create") echo '{"result":{"workspace":{"workspace_id":"w1"},"root_pane":{"pane_id":"p7"}}}' ;;
  "agent start") echo '{"result":{"agent":"revisor"}}' ;;
  "agent prompt") echo '{"result":{"status":"done"}}' ;;
  "agent list") echo '{"result":{"agents":[{"name":"revisor","status":"blocked"}]}}' ;;
  "agent read") case "$*" in *nada*) echo '{"error":{"code":"not_found"}}' >&2; exit 1 ;; *) printf 'linha 1\nlinha 2\n' ;; esac ;;
  "agent wait") sleep 30 ;;
  *) echo '{}' ;;
esac"#;

const ORCA: &str = r#"case "$1 $2" in
  "worktree create") echo '{"worktree":{"id":"wt1"},"terminal":"t9"}' ;;
  "terminal send") echo '{"ok":true}' ;;
  *) echo '{"ok":true}' ;;
esac"#;

struct Cena {
    dir: tempfile::TempDir,
    reg: Registro,
}

fn cena() -> Cena {
    let dir = tempfile::tempdir().unwrap();
    let herdr = falso(dir.path(), "herdr", HERDR);
    let orca = falso(dir.path(), "orca", ORCA);
    let (h, o) = (
        herdr.to_string_lossy().into_owned(),
        orca.to_string_lossy().into_owned(),
    );
    let amb = move |k: &str| match k {
        "ZYLOS_HERDR_BIN" => Some(h.clone()),
        "ZYLOS_ORCA_BIN" => Some(o.clone()),
        _ => None,
    };
    let mut reg = Registro::novo();
    for f in zylos_ferramentas::orquestradores::ferramentas(&amb) {
        reg.registrar_arc(f).unwrap();
    }
    Cena { dir, reg }
}

fn ctx(c: &Cena) -> Contexto {
    Contexto {
        pasta_trabalho: Some(c.dir.path().to_path_buf()),
        ..Default::default()
    }
}

async fn chamar(c: &Cena, nome: &str, a: Value) -> Result<Value, ErroFerramenta> {
    c.reg
        .chamar(nome, a, &ctx(c))
        .await
        .map(|s| s.dados.unwrap_or(Value::Null))
}

#[tokio::test]
async fn herdr_abre_agente_em_dois_passos_e_pede() {
    let c = cena();
    let p = c.reg.perfil("orquestrador.herdr.agir").unwrap();
    assert_eq!(p.aprovacao_por_padrao, Some(true));
    assert!(p.envia_para_fora);
    assert_ne!(
        c.reg
            .perfil("orquestrador.herdr.ver")
            .unwrap()
            .aprovacao_por_padrao,
        Some(true)
    );

    let d = chamar(
        &c,
        "orquestrador.herdr.agir",
        json!({"acao": "abrir", "nome": "revisor", "agente": "claude"}),
    )
    .await
    .unwrap();
    assert_eq!(d["resultado"]["painel"], "p7");
    let v = chamadas(c.dir.path(), "herdr");
    assert_eq!(v[0][..3], ["workspace", "create", "--no-focus"]);
    assert!(v[0].contains(&format!("--cwd={}", c.dir.path().display())));
    assert_eq!(
        v[1],
        [
            "agent",
            "start",
            "--kind=claude",
            "--pane=p7",
            "--",
            "revisor"
        ]
    );

    chamar(
        &c,
        "orquestrador.herdr.agir",
        json!({"acao": "pedir", "alvo": "revisor", "texto": "--revise o README", "segundos": 60}),
    )
    .await
    .unwrap();
    let v = chamadas(c.dir.path(), "herdr");
    assert_eq!(
        v[2],
        [
            "agent",
            "prompt",
            "--wait",
            "--timeout=60000",
            "--",
            "revisor",
            "--revise o README"
        ]
    );

    let d = chamar(&c, "orquestrador.herdr.ver", json!({"acao": "agentes"}))
        .await
        .unwrap();
    assert_eq!(d["resultado"]["result"]["agents"][0]["status"], "blocked");
    let d = chamar(
        &c,
        "orquestrador.herdr.ver",
        json!({"acao": "ler", "alvo": "revisor", "linhas": 50}),
    )
    .await
    .unwrap();
    assert!(d["resultado"].as_str().unwrap().contains("linha 2"));
}

#[tokio::test]
async fn erros_da_cli_e_acoes_trocadas() {
    let c = cena();
    let e = chamar(
        &c,
        "orquestrador.herdr.ver",
        json!({"acao": "ler", "alvo": "nada"}),
    )
    .await
    .unwrap_err();
    assert!(e.to_string().contains("not_found"), "{e}");
    // Ação de agir na ferramenta de ver: recusada antes de rodar.
    let antes = chamadas(c.dir.path(), "herdr").len();
    assert!(chamar(
        &c,
        "orquestrador.herdr.ver",
        json!({"acao": "fechar", "alvo": "p7"})
    )
    .await
    .is_err());
    assert_eq!(chamadas(c.dir.path(), "herdr").len(), antes);
    // Pasta relativa é recusada.
    assert!(chamar(
        &c,
        "orquestrador.herdr.agir",
        json!({"acao": "abrir", "nome": "x", "agente": "claude", "pasta": "relativa"})
    )
    .await
    .is_err());
}

#[tokio::test]
async fn espera_respeita_o_tempo() {
    let c = cena();
    let t = std::time::Instant::now();
    // `segundos` 1 + 30 de folga não cabe no teste: a espera do herdr falso é de 30 s, e o
    // limite do processo é segundos + 30. Cancelar corta antes.
    let ctx = ctx(&c);
    let cancelar = ctx.cancelar.clone();
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        cancelar.cancel();
    });
    let e = c
        .reg
        .chamar(
            "orquestrador.herdr.ver",
            json!({"acao": "esperar", "alvo": "revisor", "segundos": 1}),
            &ctx,
        )
        .await
        .unwrap_err();
    assert!(e.to_string().contains("cancelada"), "{e}");
    assert!(t.elapsed().as_secs() < 10);
}

#[tokio::test]
async fn orca_cria_worktree_com_agente_e_envia() {
    let c = cena();
    chamar(
        &c,
        "orquestrador.orca.agir",
        json!({"acao": "criar", "nome": "fix-login", "agente": "codex", "texto": "--conserte o login"}),
    )
    .await
    .unwrap();
    chamar(
        &c,
        "orquestrador.orca.agir",
        json!({"acao": "enviar", "terminal": "t9", "texto": "continue"}),
    )
    .await
    .unwrap();
    let d = chamar(&c, "orquestrador.orca.ver", json!({"acao": "status"}))
        .await
        .unwrap();
    assert_eq!(d["resultado"]["ok"], true);
    let v = chamadas(c.dir.path(), "orca");
    assert_eq!(
        v[0],
        [
            "worktree",
            "create",
            "--json",
            "--setup=run",
            "--name=fix-login",
            "--agent=codex",
            "--prompt=--conserte o login"
        ]
    );
    assert_eq!(
        v[1],
        [
            "terminal",
            "send",
            "--json",
            "--enter",
            "--terminal=t9",
            "--text=continue"
        ]
    );
    assert_eq!(v[2], ["status", "--json"]);
}
