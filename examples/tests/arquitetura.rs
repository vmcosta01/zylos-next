//! F56.15: regras de arquitetura (quem pode depender de quem) do `arquitetura.toml` na raiz,
//! conferidas sobre o `cargo metadata` do workspace. PR com dependência proibida falha
//! citando o nome e o motivo da regra.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::Command;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Arquivo {
    regra: Vec<Regra>,
}

#[derive(Debug, Deserialize)]
struct Regra {
    nome: String,
    motivo: String,
    de: Vec<String>,
    nao_pode: Vec<String>,
    #[serde(default)]
    exceto: Vec<String>,
}

/// Um pacote do workspace: pasta relativa à raiz e dependências internas (normais e de build).
#[derive(Debug, Clone)]
struct Pacote {
    pasta: String,
    deps: Vec<String>,
}

/// "apps/" casa pela pasta; sem "/" casa pelo nome do pacote.
fn casa(padrao: &str, nome: &str, pacote: &Pacote) -> bool {
    if padrao.ends_with('/') {
        pacote.pasta.starts_with(padrao)
    } else {
        padrao == nome
    }
}

fn violacoes(regras: &[Regra], pacotes: &BTreeMap<String, Pacote>) -> Vec<String> {
    let mut saida = Vec::new();
    for r in regras {
        for (nome, p) in pacotes {
            if !r.de.iter().any(|d| casa(d, nome, p)) {
                continue;
            }
            for dep in &p.deps {
                let Some(alvo) = pacotes.get(dep) else {
                    continue;
                };
                let proibido = r.nao_pode.iter().any(|n| casa(n, dep, alvo));
                let liberado = r.exceto.iter().any(|e| casa(e, dep, alvo));
                if proibido && !liberado && dep != nome {
                    saida.push(format!(
                        "{nome} depende de {dep}: quebra a regra \"{}\" ({})",
                        r.nome, r.motivo
                    ));
                }
            }
        }
    }
    saida
}

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("examples/ fica na raiz")
        .to_path_buf()
}

fn pacotes_do_workspace() -> BTreeMap<String, Pacote> {
    let raiz = raiz();
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let saida = Command::new(cargo)
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
        ])
        .current_dir(&raiz)
        .output()
        .expect("rodar cargo metadata");
    assert!(
        saida.status.success(),
        "cargo metadata falhou: {}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let m: serde_json::Value = serde_json::from_slice(&saida.stdout).expect("json do metadata");
    let pacotes = m["packages"].as_array().expect("lista de pacotes");
    let nomes: Vec<&str> = pacotes.iter().filter_map(|p| p["name"].as_str()).collect();
    let mut mapa = BTreeMap::new();
    for p in pacotes {
        let nome = p["name"].as_str().unwrap_or_default().to_string();
        let manifesto = PathBuf::from(p["manifest_path"].as_str().unwrap_or_default());
        let pasta = manifesto
            .parent()
            .and_then(|d| d.strip_prefix(&raiz).ok())
            .map(|d| format!("{}/", d.to_string_lossy().replace('\\', "/")))
            .unwrap_or_default();
        let mut deps: Vec<String> = p["dependencies"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|d| d["kind"].is_null() || d["kind"] == "build")
            .filter_map(|d| d["name"].as_str())
            .filter(|d| nomes.contains(d))
            .map(String::from)
            .collect();
        deps.sort();
        deps.dedup();
        mapa.insert(nome, Pacote { pasta, deps });
    }
    mapa
}

fn regras() -> Vec<Regra> {
    let texto = std::fs::read_to_string(raiz().join("arquitetura.toml")).expect("arquitetura.toml");
    let a: Arquivo = toml::from_str(&texto).expect("arquitetura.toml válido");
    a.regra
}

#[test]
fn arquitetura_respeitada() {
    let regras = regras();
    let pacotes = pacotes_do_workspace();
    // Regra que cita pacote que não existe está velha: falha para alguém atualizar.
    for r in &regras {
        for nome in r.de.iter().chain(&r.nao_pode).chain(&r.exceto) {
            assert!(
                nome.ends_with('/') || pacotes.contains_key(nome),
                "a regra \"{}\" cita o pacote {nome}, que não existe mais",
                r.nome
            );
        }
    }
    let v = violacoes(&regras, &pacotes);
    assert!(
        v.is_empty(),
        "dependências proibidas (veja arquitetura.toml):\n{}",
        v.join("\n")
    );
}

#[test]
fn dependencia_proibida_falha_citando_a_regra() {
    let regras = regras();
    let mut pacotes = pacotes_do_workspace();
    // Simula um PR que faz o sandbox depender do agente.
    pacotes
        .get_mut("zylos-sandbox")
        .expect("zylos-sandbox existe")
        .deps
        .push("zylos-agente".into());
    // E outro que faz uma biblioteca depender do gateway (app).
    pacotes
        .get_mut("zylos-rag")
        .expect("zylos-rag existe")
        .deps
        .push("zylos-gateway".into());
    let v = violacoes(&regras, &pacotes);
    assert!(
        v.iter()
            .any(|l| l.starts_with("zylos-sandbox depende de zylos-agente")
                && l.contains("guarda-nao-depende-do-cerebro")),
        "{v:#?}"
    );
    assert!(
        v.iter()
            .any(|l| l.starts_with("zylos-rag depende de zylos-gateway")
                && l.contains("biblioteca-nao-depende-de-app")),
        "{v:#?}"
    );
    assert_eq!(v.len(), 2, "{v:#?}");
}
