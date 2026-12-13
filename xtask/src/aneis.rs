//! `cargo xtask aneis`: anéis de confiança entre crates (F58.6).
//!
//! Os crates do anel 0 (sandbox, aprovação, escudo, risco de comando, egress, armadilhas de
//! repositório) guardam o resto do sistema. Este comando lê `cargo metadata --locked`, anda pelo
//! grafo a partir deles (arestas normais e de build; as de dev ficam de fora) e falha quando:
//! - um crate do workspace fora do anel 0 e da `base` entra no grafo;
//! - alguma dependência vem de git;
//! - aparece um proc-macro ou um `build.rs` que não está na lista aceita.
//!
//! Com `--base`, regrava as listas aceitas de `aneis.toml` com o que o grafo tem hoje (só quando
//! não há erro de workspace ou de git). Rascunho do GPTAstra (GhostCLI), revisado e ajustado.

use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

const ARQUIVO: &str = "aneis.toml";

const CABECALHO: &str = "\
# Anéis de confiança entre crates (F58.6). Conferido por `cargo xtask aneis` no CI.
# anel0: crates que guardam o sistema. base: crates do workspace que o anel 0 pode usar.
# proc_macros e build: o que o anel 0 já aceita; `cargo xtask aneis --base` regrava as duas.
# Mudar este arquivo é superfície: o PR precisa explicar no bloco \"o que olhar\" (F58.3).

";

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
pub(crate) struct Config {
    pub(crate) anel0: Vec<String>,
    #[serde(default)]
    pub(crate) base: Vec<String>,
    #[serde(default)]
    pub(crate) proc_macros: Vec<String>,
    #[serde(default)]
    pub(crate) build: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Resultado {
    /// Erros que nem `--base` resolve (workspace fora do anel, git).
    pub(crate) erros_fixos: Vec<String>,
    /// Proc-macros e build.rs novos: `--base` os aceita.
    pub(crate) novos: Vec<String>,
    pub(crate) proc_macros: Vec<String>,
    pub(crate) build: Vec<String>,
    pub(crate) alcancados: usize,
}

impl Resultado {
    pub(crate) fn erros(&self) -> impl Iterator<Item = &String> {
        self.erros_fixos.iter().chain(&self.novos)
    }
}

pub fn rodar(args: Vec<String>) -> Result<()> {
    let regravar = args.iter().any(|a| a == "--base");
    let raiz = crate::raiz();

    let saida =
        std::process::Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
            .args(["metadata", "--format-version", "1", "--locked"])
            .current_dir(&raiz)
            .output()
            .context("rodar cargo metadata")?;
    if !saida.status.success() {
        bail!(
            "cargo metadata falhou:\n{}",
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    let meta: Value =
        serde_json::from_slice(&saida.stdout).context("ler o JSON do cargo metadata")?;

    let caminho = raiz.join(ARQUIVO);
    let texto = std::fs::read_to_string(&caminho)
        .with_context(|| format!("ler {ARQUIVO} (crie com anel0 e base antes)"))?;
    let cfg: Config = toml::from_str(&texto).with_context(|| format!("analisar {ARQUIVO}"))?;
    if cfg.anel0.is_empty() {
        bail!("{ARQUIVO}: anel0 está vazio");
    }

    let res = conferir(&meta, &cfg);

    if regravar {
        if !res.erros_fixos.is_empty() {
            for e in &res.erros_fixos {
                eprintln!("{e}");
            }
            bail!("erros de workspace ou de git impedem regravar a base");
        }
        let nova = Config {
            proc_macros: res.proc_macros,
            build: res.build,
            ..cfg
        };
        let corpo = toml::to_string_pretty(&nova).context("serializar aneis.toml")?;
        std::fs::write(&caminho, format!("{CABECALHO}{corpo}"))
            .with_context(|| format!("gravar {ARQUIVO}"))?;
        println!(
            "aneis: base regravada ({} pacotes alcançados pelo anel 0)",
            res.alcancados
        );
        return Ok(());
    }

    let erros: Vec<&String> = res.erros().collect();
    if erros.is_empty() {
        println!(
            "aneis: ok ({} pacotes alcançados pelo anel 0)",
            res.alcancados
        );
        return Ok(());
    }
    for e in &erros {
        eprintln!("{e}");
    }
    bail!(
        "{} problema(s) nos anéis de confiança (F58.6). Se a mudança for intencional, rode \
         `cargo xtask aneis --base` e explique no bloco \"o que olhar\" do PR.",
        erros.len()
    )
}

fn tem_alvo(pkg: &Value, tipo: &str) -> bool {
    pkg["targets"].as_array().is_some_and(|alvos| {
        alvos.iter().any(|a| {
            a["kind"]
                .as_array()
                .is_some_and(|ks| ks.iter().any(|k| k.as_str() == Some(tipo)))
        })
    })
}

/// Aresta que entra no binário: normal (`kind` nulo) ou de build. Só-dev fica de fora.
fn aresta_conta(dep: &Value) -> bool {
    dep["dep_kinds"].as_array().is_some_and(|ks| {
        ks.iter()
            .any(|k| matches!(k["kind"].as_str(), None | Some("build")))
    })
}

pub(crate) fn conferir(meta: &Value, cfg: &Config) -> Resultado {
    let membros: HashSet<&str> = meta["workspace_members"]
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let mut pacotes: HashMap<&str, &Value> = HashMap::new();
    let mut membro_por_nome: HashMap<&str, &str> = HashMap::new();
    for p in meta["packages"].as_array().into_iter().flatten() {
        let (Some(id), Some(nome)) = (p["id"].as_str(), p["name"].as_str()) else {
            continue;
        };
        pacotes.insert(id, p);
        if membros.contains(id) {
            membro_por_nome.insert(nome, id);
        }
    }
    let mut arestas: HashMap<&str, Vec<&str>> = HashMap::new();
    for no in meta["resolve"]["nodes"].as_array().into_iter().flatten() {
        let Some(id) = no["id"].as_str() else {
            continue;
        };
        let filhos = no["deps"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|d| aresta_conta(d))
            .filter_map(|d| d["pkg"].as_str());
        arestas.entry(id).or_default().extend(filhos);
    }

    let aceito = |lista: &[String], nome: &str| lista.iter().any(|x| x == nome);
    let mut fixos = BTreeSet::new();
    let mut novos = BTreeSet::new();
    let mut proc_macros = BTreeSet::new();
    let mut build = BTreeSet::new();
    let mut vistos: HashSet<&str> = HashSet::new();
    let mut fila: VecDeque<(&str, String)> = VecDeque::new();

    for nome in &cfg.anel0 {
        match membro_por_nome.get(nome.as_str()) {
            Some(&id) => {
                if vistos.insert(id) {
                    fila.push_back((id, String::from("(anel 0)")));
                }
            }
            None => {
                fixos.insert(format!("{nome}: crate do anel 0 não está no workspace"));
            }
        }
    }

    while let Some((id, pai)) = fila.pop_front() {
        let Some(pkg) = pacotes.get(id) else { continue };
        let nome = pkg["name"].as_str().unwrap_or("?");
        if pkg["source"]
            .as_str()
            .is_some_and(|s| s.starts_with("git+"))
        {
            fixos.insert(format!("{pai} -> {nome}: dependência vinda de git"));
            continue;
        }
        if membros.contains(id) && !aceito(&cfg.anel0, nome) && !aceito(&cfg.base, nome) {
            fixos.insert(format!(
                "{pai} -> {nome}: crate do workspace fora do anel 0 e da base"
            ));
            continue;
        }
        if tem_alvo(pkg, "proc-macro") {
            proc_macros.insert(nome.to_string());
            if !aceito(&cfg.proc_macros, nome) {
                novos.insert(format!("{pai} -> {nome}: proc-macro novo no anel 0"));
            }
        }
        if tem_alvo(pkg, "custom-build") {
            build.insert(nome.to_string());
            if !aceito(&cfg.build, nome) {
                novos.insert(format!("{pai} -> {nome}: build.rs novo no anel 0"));
            }
        }
        for &filho in arestas.get(id).into_iter().flatten() {
            if vistos.insert(filho) {
                fila.push_back((filho, nome.to_string()));
            }
        }
    }

    Resultado {
        erros_fixos: fixos.into_iter().collect(),
        novos: novos.into_iter().collect(),
        proc_macros: proc_macros.into_iter().collect(),
        build: build.into_iter().collect(),
        alcancados: vistos.len(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    fn meta() -> Value {
        json!({
            "packages": [
                {"id": "a", "name": "a", "source": null, "targets": [{"kind": ["lib"]}]},
                {"id": "b", "name": "b", "source": null, "targets": [{"kind": ["lib"]}]},
                {"id": "c", "name": "c", "source": null, "targets": [{"kind": ["lib"]}]},
                {"id": "d", "name": "d", "source": "git+https://x", "targets": []},
                {"id": "e", "name": "e", "source": "registry+r", "targets": [{"kind": ["proc-macro"]}]},
                {"id": "f", "name": "f", "source": "registry+r", "targets": [{"kind": ["lib"]}, {"kind": ["custom-build"]}]},
                {"id": "g", "name": "g", "source": "registry+r", "targets": [{"kind": ["lib"]}]},
                {"id": "h", "name": "h", "source": "git+https://y", "targets": []}
            ],
            "resolve": {"nodes": [
                {"id": "a", "deps": [
                    {"pkg": "b", "dep_kinds": [{"kind": null}]},
                    {"pkg": "c", "dep_kinds": [{"kind": "dev"}]},
                    {"pkg": "e", "dep_kinds": [{"kind": null}]},
                    {"pkg": "f", "dep_kinds": [{"kind": "build"}]},
                    {"pkg": "g", "dep_kinds": [{"kind": null}]}
                ]},
                {"id": "b", "deps": [{"pkg": "d", "dep_kinds": [{"kind": null}]}]},
                {"id": "c", "deps": [{"pkg": "h", "dep_kinds": [{"kind": null}]}]},
                {"id": "d", "deps": []}, {"id": "e", "deps": []}, {"id": "f", "deps": []},
                {"id": "g", "deps": []}, {"id": "h", "deps": []}
            ]},
            "workspace_members": ["a", "b", "c"]
        })
    }

    fn cfg() -> Config {
        Config {
            anel0: vec!["a".into()],
            base: vec!["b".into()],
            proc_macros: vec!["e".into()],
            build: vec!["f".into()],
        }
    }

    fn sem_git(mut m: Value) -> Value {
        m["resolve"]["nodes"][1]["deps"] = json!([]);
        m
    }

    #[test]
    fn grafo_limpo_passa() {
        let r = conferir(&sem_git(meta()), &cfg());
        assert_eq!(r.erros().count(), 0, "{:?}", r.erros_fixos);
        assert_eq!(r.alcancados, 5, "a, b, e, f, g (c só por dev)");
    }

    #[test]
    fn crate_do_workspace_fora_da_base_e_barrado() {
        let c = Config {
            base: vec![],
            ..cfg()
        };
        let r = conferir(&sem_git(meta()), &c);
        assert!(r
            .erros_fixos
            .iter()
            .any(|e| e.contains("a -> b") && e.contains("fora do anel 0")));
    }

    #[test]
    fn dependencia_de_git_e_barrada_com_a_aresta() {
        let r = conferir(&meta(), &cfg());
        assert!(
            r.erros_fixos
                .iter()
                .any(|e| e == "b -> d: dependência vinda de git"),
            "{:?}",
            r.erros_fixos
        );
    }

    #[test]
    fn aresta_so_de_dev_nao_conta() {
        let r = conferir(&meta(), &cfg());
        assert!(!r.erros().any(|e| e.contains("-> c") || e.contains("-> h")));
    }

    #[test]
    fn proc_macro_e_build_novos_sao_apontados_e_base_os_aceita() {
        let c = Config {
            proc_macros: vec![],
            build: vec![],
            ..cfg()
        };
        let r = conferir(&sem_git(meta()), &c);
        assert!(r.erros_fixos.is_empty());
        assert!(r
            .novos
            .iter()
            .any(|e| e == "a -> e: proc-macro novo no anel 0"));
        assert!(r
            .novos
            .iter()
            .any(|e| e == "a -> f: build.rs novo no anel 0"));
        assert_eq!(r.proc_macros, vec!["e"]);
        assert_eq!(r.build, vec!["f"]);
    }

    #[test]
    fn crate_do_anel_que_nao_existe_e_erro() {
        let c = Config {
            anel0: vec!["a".into(), "zz".into()],
            ..cfg()
        };
        let r = conferir(&sem_git(meta()), &c);
        assert!(r.erros_fixos.iter().any(|e| e.starts_with("zz:")));
    }

    #[test]
    fn crate_externo_com_mesmo_nome_de_membro_nao_engana() {
        // Um pacote do registro chamado "a" não pode ocupar o lugar do membro "a".
        let mut m = sem_git(meta());
        m["packages"].as_array_mut().unwrap().push(json!(
            {"id": "a-falso", "name": "a", "source": "registry+r", "targets": []}
        ));
        let r = conferir(&m, &cfg());
        assert_eq!(r.erros().count(), 0);
        assert_eq!(r.alcancados, 5);
    }
}
