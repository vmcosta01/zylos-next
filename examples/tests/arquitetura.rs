//! F24.3: nenhum crate do workspace sem dono.
//!
//! Um crate tem dono quando algum ponto de entrada depende dele (direto ou por outro crate),
//! seguindo só dependências normais e de build. Pontos de entrada: tudo em `apps/`, `tests/`,
//! `examples/` e `xtask/`, e qualquer crate que gera um binário (ex.: `zylos-verificar`).
//!
//! Exceção: [`RESERVADOS`], crates que ainda não têm dono mas já têm tarefa marcada no
//! docs/TRACKRECORD.md para ligá-los. O teste também falha quando um reservado ganha dono
//! (tire-o da lista) ou quando a tarefa dona já está ✅ e o crate continua solto.
//!
//! Código sem dono e sem tarefa vai para `arquivo/` (fora do workspace): ver arquivo/README.md.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::process::Command;

/// (crate, tarefa dona, motivo). A meta é esta lista vazia.
const RESERVADOS: &[(&str, &str, &str)] = &[
    (
        "zylos-router",
        "25.1k",
        "escolha de modelo por tarefa e canais Discord/WhatsApp (AnyModelBot/grok-bot)",
    ),
    (
        "zylos-panel",
        "25.1e",
        "juiz de segunda opinião como critério de avaliação e checagem antes de efeito externo",
    ),
    (
        "zylos-hermes-adapter",
        "27.7",
        "perfil Hermes do servidor MCP real (ou fundir no servidor MCP e apagar)",
    ),
    (
        "zylos-mobile",
        "25.3",
        "celular: PWA e pareamento (25.3) e o app Android pareado com o desktop (F29, decisão do Victor de 2026-12-01)",
    ),
    (
        "zylos-fatos",
        "F39.62",
        "grafo de fatos com tempo (F39.62) e perfil com origem (F39.16): falta ligar ao laço do agente, ao curador 32.6 e ao trace 14.5/14.6 (linhas F39 entram no TRACKRECORD com o PR #141)",
    ),
];

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .canonicalize()
        .unwrap()
}

struct Pacote {
    caminho: String,
    tem_binario: bool,
    deps: Vec<String>,
}

fn workspace() -> BTreeMap<String, Pacote> {
    let r = raiz();
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let saida = Command::new(cargo)
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
        ])
        .current_dir(&r)
        .output()
        .expect("rodar cargo metadata");
    assert!(
        saida.status.success(),
        "cargo metadata falhou: {}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let m: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    let mut ws = BTreeMap::new();
    for p in m["packages"].as_array().unwrap() {
        let manifesto = PathBuf::from(p["manifest_path"].as_str().unwrap());
        // canonicalize dos dois lados: no Windows ele devolve `\\?\C:\...` e o metadata não.
        let pasta = manifesto.parent().unwrap().canonicalize().unwrap();
        let caminho = pasta
            .strip_prefix(&r)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let tem_binario = p["targets"].as_array().unwrap().iter().any(|t| {
            t["kind"]
                .as_array()
                .unwrap()
                .iter()
                .any(|k| k.as_str() == Some("bin"))
        });
        let deps = p["dependencies"]
            .as_array()
            .unwrap()
            .iter()
            // kind null = normal; "build" também conta; "dev" não dá dono.
            .filter(|d| d["kind"].is_null() || d["kind"].as_str() == Some("build"))
            .map(|d| d["name"].as_str().unwrap().to_string())
            .collect();
        ws.insert(
            p["name"].as_str().unwrap().to_string(),
            Pacote {
                caminho,
                tem_binario,
                deps,
            },
        );
    }
    ws
}

fn e_entrada(p: &Pacote) -> bool {
    let c = p.caminho.as_str();
    c.starts_with("apps/")
        || c.starts_with("tests/")
        || c == "examples"
        || c == "xtask"
        || p.tem_binario
}

fn com_dono(ws: &BTreeMap<String, Pacote>) -> BTreeSet<String> {
    let mut vistos = BTreeSet::new();
    let mut pilha: Vec<String> = ws
        .iter()
        .filter(|(_, p)| e_entrada(p))
        .map(|(n, _)| n.clone())
        .collect();
    while let Some(n) = pilha.pop() {
        if !vistos.insert(n.clone()) {
            continue;
        }
        for d in &ws[&n].deps {
            if ws.contains_key(d) {
                pilha.push(d.clone());
            }
        }
    }
    vistos
}

/// Status da linha `| tarefa | ... | status | ...` no TRACKRECORD, se existir.
fn status_no_trackrecord(tarefa: &str) -> Option<String> {
    let t = std::fs::read_to_string(raiz().join("docs/TRACKRECORD.md")).unwrap();
    let prefixo = format!("| {tarefa} |");
    t.lines()
        .find(|l| l.starts_with(&prefixo))
        .and_then(|l| l.split('|').nth(3).map(|s| s.trim().to_string()))
}

#[test]
fn nenhum_crate_sem_dono() {
    let ws = workspace();
    let dono = com_dono(&ws);
    let reservados: BTreeMap<&str, (&str, &str)> =
        RESERVADOS.iter().map(|(c, t, m)| (*c, (*t, *m))).collect();
    let mut erros = Vec::new();

    for (nome, p) in &ws {
        if p.caminho.starts_with("arquivo/") {
            erros.push(format!("{nome} está em arquivo/ mas é membro do workspace"));
        }
        if !dono.contains(nome) && !reservados.contains_key(nome.as_str()) {
            erros.push(format!(
                "{nome} ({}) não tem dono: ligue a um app, reserve com tarefa em RESERVADOS ou mova para arquivo/crates/",
                p.caminho
            ));
        }
    }
    for (c, (tarefa, _)) in &reservados {
        match ws.get(*c) {
            None => erros.push(format!(
                "reservado {c} não está no workspace: tire da lista"
            )),
            Some(_) if dono.contains(*c) => erros.push(format!(
                "reservado {c} já tem dono: tire da lista RESERVADOS"
            )),
            Some(_) => {}
        }
        // Tarefas no formato do TRACKRECORD (ex.: 25.1k) precisam existir e não estar ✅.
        if tarefa.starts_with(|ch: char| ch.is_ascii_digit()) {
            match status_no_trackrecord(tarefa) {
                None => erros.push(format!(
                    "reservado {c}: tarefa {tarefa} não existe no docs/TRACKRECORD.md"
                )),
                Some(s) if s.contains('✅') => erros.push(format!(
                    "reservado {c}: tarefa {tarefa} está ✅ mas o crate continua sem dono"
                )),
                Some(_) => {}
            }
        }
    }
    assert!(erros.is_empty(), "arquitetura:\n{}", erros.join("\n"));
}

fn pastas_com_manifesto(dir: &std::path::Path, saida: &mut Vec<PathBuf>) {
    let Ok(ls) = std::fs::read_dir(dir) else {
        return;
    };
    for e in ls.flatten() {
        let p = e.path();
        let nome = e.file_name().to_string_lossy().to_string();
        if !p.is_dir() || matches!(nome.as_str(), "target" | "node_modules" | "dist" | ".git") {
            continue;
        }
        if p.join("Cargo.toml").is_file() {
            saida.push(p.clone());
        }
        pastas_com_manifesto(&p, saida);
    }
}

#[test]
fn toda_pasta_de_crate_e_membro() {
    let ws = workspace();
    let membros: BTreeSet<&str> = ws.values().map(|p| p.caminho.as_str()).collect();
    let r = raiz();
    let mut achadas = Vec::new();
    for base in ["crates", "apps", "tests"] {
        pastas_com_manifesto(&r.join(base), &mut achadas);
    }
    let soltos: Vec<String> = achadas
        .iter()
        .map(|p| {
            p.canonicalize()
                .unwrap()
                .strip_prefix(&r)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/")
        })
        .filter(|rel| !membros.contains(rel.as_str()))
        // Plugins de skill são guests WebAssembly com workspace próprio: `cargo xtask plugins`
        // compila cada um para wasm32 e o componente fica versionado em zylos-sandbox/tests.
        .filter(|rel| !rel.starts_with("crates/zylos-sandbox/plugins/"))
        .collect();
    assert!(
        soltos.is_empty(),
        "pastas com Cargo.toml fora do workspace (mover para arquivo/crates/ ou incluir): {soltos:?}"
    );
}
