//! F62.13: confere que os crates que o `deny.toml` deixa usar um dublê de teste
//! (`wrappers` do ban) só o puxam em `[dev-dependencies]`.
//!
//! O `cargo deny` sozinho não basta: um wrapper pode depender do crate banido em qualquer
//! tabela. Este teste fecha a brecha. Roda no CI via `cargo test -p xtask`.

#[cfg(test)]
mod testes {
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::{Path, PathBuf};

    use toml::Value;

    /// Tabelas de dependência que vão para o programa de verdade.
    const TABELAS_DE_PRODUCAO: [&str; 2] = ["dependencies", "build-dependencies"];

    /// Ferramentas do repositório que nunca vão para o zylos instalado e podem puxar o
    /// dublê em `[dependencies]`. O `xtask` usa o modelo de mentira no teste de carga
    /// (F101, `xtask/src/orcamento/carga.rs`); aprovado pelo Victor em 02/01/2027.
    const FERRAMENTAS_DO_REPOSITORIO: [&str; 1] = ["xtask"];

    fn ler(caminho: &Path) -> Value {
        let texto = fs::read_to_string(caminho).unwrap_or_else(|e| panic!("{caminho:?}: {e}"));
        toml::from_str(&texto).unwrap_or_else(|e| panic!("{caminho:?}: {e}"))
    }

    /// Nome do dublê → crates autorizados (wrappers), lidos do `deny.toml`.
    fn dubles(deny: &Value) -> BTreeMap<String, Vec<String>> {
        let mut mapa = BTreeMap::new();
        let lista = deny["bans"]["deny"].as_array().cloned().unwrap_or_default();
        for item in lista {
            let Some(nome) = item.get("crate").and_then(Value::as_str) else {
                continue;
            };
            let wrappers = item
                .get("wrappers")
                .and_then(Value::as_array)
                .map(|ws| {
                    ws.iter()
                        .filter_map(Value::as_str)
                        .map(String::from)
                        .collect()
                })
                .unwrap_or_default();
            mapa.insert(nome.to_string(), wrappers);
        }
        mapa
    }

    /// Nome do pacote → caminho do Cargo.toml, para todos os membros do workspace.
    fn membros(raiz: &Path) -> BTreeMap<String, PathBuf> {
        let ws = ler(&raiz.join("Cargo.toml"));
        let mut mapa = BTreeMap::new();
        for membro in ws["workspace"]["members"].as_array().expect("members") {
            let manifesto = raiz
                .join(membro.as_str().expect("membro"))
                .join("Cargo.toml");
            let nome = ler(&manifesto)["package"]["name"]
                .as_str()
                .expect("package.name")
                .to_string();
            mapa.insert(nome, manifesto);
        }
        mapa
    }

    /// Tabelas de produção do manifesto que citam `dep`, inclusive as de `[target.*]`.
    fn usos_em_producao(manifesto: &Value, dep: &str) -> Vec<String> {
        let mut usos = Vec::new();
        let mut olhar = |prefixo: &str, tabela: &Value| {
            for nome in TABELAS_DE_PRODUCAO {
                if tabela.get(nome).and_then(|t| t.get(dep)).is_some() {
                    usos.push(format!("{prefixo}{nome}"));
                }
            }
        };
        olhar("", manifesto);
        if let Some(alvos) = manifesto.get("target").and_then(Value::as_table) {
            for (alvo, tabela) in alvos {
                olhar(&format!("target.{alvo}."), tabela);
            }
        }
        usos
    }

    #[test]
    fn dubles_so_em_teste() {
        let raiz = crate::raiz();
        let dubles = dubles(&ler(&raiz.join("deny.toml")));
        assert!(
            dubles.contains_key("zylos-modelo-falso"),
            "deny.toml perdeu o ban do zylos-modelo-falso (F62.13)"
        );
        let membros = membros(&raiz);
        let mut erros = Vec::new();
        for (duble, wrappers) in &dubles {
            for wrapper in wrappers {
                let Some(manifesto) = membros.get(wrapper) else {
                    erros.push(format!(
                        "{wrapper}: wrapper de {duble} não é membro do workspace"
                    ));
                    continue;
                };
                if FERRAMENTAS_DO_REPOSITORIO.contains(&wrapper.as_str()) {
                    continue;
                }
                for uso in usos_em_producao(&ler(manifesto), duble) {
                    erros.push(format!(
                        "{wrapper} puxa {duble} em [{uso}]; só [dev-dependencies]"
                    ));
                }
            }
        }
        assert!(erros.is_empty(), "{}", erros.join("\n"));
    }

    #[test]
    fn acha_uso_em_tabela_de_alvo() {
        let manifesto: Value = toml::from_str(
            "[dev-dependencies]\nfalso = \"1\"\n[target.'cfg(windows)'.dependencies]\nfalso = \"1\"\n",
        )
        .unwrap();
        assert_eq!(
            usos_em_producao(&manifesto, "falso"),
            vec!["target.cfg(windows).dependencies".to_string()]
        );
    }
}
