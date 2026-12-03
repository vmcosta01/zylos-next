//! Regras de merge sem perguntar, aprovadas antes pelo Victor (ex.: "só documentação").
//!
//! A regra confere o diff de verdade, arquivo por arquivo: qualquer arquivo fora dos caminhos
//! permitidos tira o PR da regra e volta a pedir o sim. Alguns caminhos nunca entram sozinhos,
//! nem com uma regra `**`: workflows, cofre, permissões, aprovações, limites de gasto, scripts,
//! as configurações do workspace e o próprio código da fila.

use crate::modelo::{ArquivoMudado, Origem, StatusArquivo};
use serde::{Deserialize, Serialize};

/// Uma regra aprovada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RegraAutoMerge {
    pub nome: String,
    /// Globs: `docs/**`, `*.md`, `docs/**/x.md`.
    pub caminhos: Vec<String>,
    /// Soma de linhas adicionadas e removidas.
    #[serde(default)]
    pub max_linhas: Option<u32>,
    /// Vazio = qualquer origem permitida na fila.
    #[serde(default)]
    pub origens: Vec<Origem>,
    /// Quando o Victor aprovou (registro).
    pub aprovada_em: String,
}

/// O que a regra decidiu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decisao {
    PorRegra { regra: String },
    PedirSim { motivos: Vec<String> },
}

/// Segmentos de caminho que nunca entram sem o sim (comparação sem maiúsculas, por trecho).
const TRECHOS_PROIBIDOS: &[&str] = &[
    "vault",
    "cofre",
    "approval",
    "aprovac",
    "permiss",
    "orcamento",
    "limites",
    "segredo",
    "secret",
];

/// Caminhos exatos ou globs que nunca entram sem o sim.
const GLOBS_PROIBIDOS: &[&str] = &[
    ".github/**",
    "**/Cargo.lock",
    "**/Cargo.toml",
    "**/deny.toml",
    "**/rust-toolchain.toml",
    "**/.cargo/**",
    "scripts/**",
    "**/*.sh",
    "**/*.ps1",
    "**/*.bat",
    "**/*.cmd",
    "**/build.rs",
    "crates/zylos-prs/**",
];

/// Por que o caminho nunca entra sozinho (`None` = pode, se a regra permitir).
pub fn proibido(caminho: &str) -> Option<String> {
    if caminho.is_empty()
        || caminho.starts_with('/')
        || caminho.contains('\\')
        || caminho.contains(':')
        || caminho
            .split('/')
            .any(|s| s == ".." || s == "." || s.is_empty())
    {
        return Some(format!("caminho estranho: {caminho}"));
    }
    if let Some(g) = GLOBS_PROIBIDOS.iter().find(|g| casa(g, caminho)) {
        return Some(format!(
            "{caminho} está numa área que sempre pede o seu sim ({g})"
        ));
    }
    let min = caminho.to_lowercase();
    if let Some(t) = TRECHOS_PROIBIDOS
        .iter()
        .find(|t| min.split('/').any(|s| s.contains(*t)))
    {
        return Some(format!(
            "{caminho} mexe em área sensível ({t}) e sempre pede o seu sim"
        ));
    }
    None
}

/// Decide se o PR entra por alguma regra.
pub fn avaliar(origem: &Origem, arquivos: &[ArquivoMudado], regras: &[RegraAutoMerge]) -> Decisao {
    if arquivos.is_empty() {
        return Decisao::PedirSim {
            motivos: vec!["o diff está vazio ou não foi lido".into()],
        };
    }
    if matches!(origem, Origem::Outro(_)) {
        return Decisao::PedirSim {
            motivos: vec!["autor de fora do zylos e do Victor".into()],
        };
    }
    // Regras fixas primeiro: valem para qualquer regra.
    let mut fixos = vec![];
    for a in arquivos {
        let mut caminhos = vec![a.caminho.as_str()];
        if let StatusArquivo::Renomeado { de } = &a.status {
            caminhos.push(de.as_str());
        }
        for c in caminhos {
            if let Some(m) = proibido(c) {
                fixos.push(m);
            }
        }
    }
    if !fixos.is_empty() {
        fixos.dedup();
        return Decisao::PedirSim { motivos: fixos };
    }
    if regras.is_empty() {
        return Decisao::PedirSim {
            motivos: vec!["nenhuma regra de merge automático aprovada".into()],
        };
    }
    let linhas: u32 = arquivos
        .iter()
        .map(|a| a.adicionadas.saturating_add(a.removidas))
        .fold(0u32, u32::saturating_add);
    let mut motivos = vec![];
    for r in regras {
        let mut falhas = vec![];
        if !r.origens.is_empty() && !r.origens.contains(origem) {
            falhas.push(format!("a regra \"{}\" não vale para esta origem", r.nome));
        }
        for a in arquivos {
            let mut caminhos = vec![a.caminho.as_str()];
            if let StatusArquivo::Renomeado { de } = &a.status {
                caminhos.push(de.as_str());
            }
            for c in caminhos {
                if !r.caminhos.iter().any(|g| casa(g, c)) {
                    falhas.push(format!(
                        "{c} fica fora da regra \"{}\" ({})",
                        r.nome,
                        r.caminhos.join(", ")
                    ));
                }
            }
        }
        if let Some(max) = r.max_linhas {
            if linhas > max {
                falhas.push(format!(
                    "{linhas} linhas mudadas; a regra \"{}\" permite {max}",
                    r.nome
                ));
            }
        }
        if falhas.is_empty() {
            return Decisao::PorRegra {
                regra: r.nome.clone(),
            };
        }
        motivos.extend(falhas);
    }
    motivos.truncate(6);
    Decisao::PedirSim { motivos }
}

/// Glob por segmento: `**` casa zero ou mais segmentos, `*` qualquer coisa dentro de um
/// segmento, `?` um caractere. Um glob sem `/` (ex.: `*.md`) casa só na raiz.
pub fn casa(glob: &str, caminho: &str) -> bool {
    let g: Vec<&str> = glob.split('/').collect();
    let c: Vec<&str> = caminho.split('/').collect();
    casa_segmentos(&g, &c)
}

fn casa_segmentos(g: &[&str], c: &[&str]) -> bool {
    match g.split_first() {
        None => c.is_empty(),
        Some((&"**", resto)) => (0..=c.len()).any(|i| casa_segmentos(resto, &c[i..])),
        Some((p, resto)) => match c.split_first() {
            Some((s, cresto)) => {
                casa_segmento(p.as_bytes(), s.as_bytes()) && casa_segmentos(resto, cresto)
            }
            None => false,
        },
    }
}

fn casa_segmento(p: &[u8], s: &[u8]) -> bool {
    // Casamento clássico com volta para o último `*`.
    let (mut i, mut j) = (0usize, 0usize);
    let (mut estrela, mut marca) = (None::<usize>, 0usize);
    while j < s.len() {
        if i < p.len() && (p[i] == b'?' || p[i] == s[j]) {
            i += 1;
            j += 1;
        } else if i < p.len() && p[i] == b'*' {
            estrela = Some(i);
            marca = j;
            i += 1;
        } else if let Some(e) = estrela {
            i = e + 1;
            marca += 1;
            j = marca;
        } else {
            return false;
        }
    }
    while i < p.len() && p[i] == b'*' {
        i += 1;
    }
    i == p.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(c: &str, linhas: u32) -> ArquivoMudado {
        ArquivoMudado {
            caminho: c.into(),
            adicionadas: linhas,
            removidas: 0,
            status: StatusArquivo::Modificado,
        }
    }

    fn so_docs() -> RegraAutoMerge {
        RegraAutoMerge {
            nome: "só documentação".into(),
            caminhos: vec!["docs/**".into()],
            max_linhas: Some(50),
            origens: vec![],
            aprovada_em: "2026-12-03".into(),
        }
    }

    #[test]
    fn globs() {
        assert!(casa("docs/**", "docs/a.md"));
        assert!(casa("docs/**", "docs/x/y/z.md"));
        assert!(casa("docs/**/x.md", "docs/x.md"));
        assert!(casa("docs/**/x.md", "docs/a/b/x.md"));
        assert!(!casa("docs/**/x.md", "docs/a/b/y.md"));
        assert!(casa("*.md", "README.md"));
        assert!(!casa("*.md", "docs/README.md"));
        assert!(casa("**/*.md", "docs/README.md"));
        assert!(casa("crates/*/src/?.rs", "crates/zylos-x/src/a.rs"));
        assert!(!casa("docs/**", "docsx/a.md"));
    }

    #[test]
    fn so_docs_passa() {
        let d = avaliar(
            &Origem::TrilhaD,
            &[a("docs/a.md", 10), a("docs/b/c.md", 5)],
            &[so_docs()],
        );
        assert_eq!(
            d,
            Decisao::PorRegra {
                regra: "só documentação".into()
            }
        );
    }

    #[test]
    fn um_arquivo_fora_tira_da_regra() {
        let d = avaliar(
            &Origem::TrilhaD,
            &[a("docs/a.md", 1), a("src/main.rs", 1)],
            &[so_docs()],
        );
        match d {
            Decisao::PedirSim { motivos } => assert!(motivos[0].contains("src/main.rs")),
            _ => panic!("devia pedir sim"),
        }
    }

    #[test]
    fn workflow_nunca_passa_nem_com_regra_total() {
        let tudo = RegraAutoMerge {
            caminhos: vec!["**".into()],
            max_linhas: None,
            ..so_docs()
        };
        for c in [
            ".github/workflows/ci.yml",
            "crates/zylos-vault/src/lib.rs",
            "crates/zylos-approval/src/regras.rs",
            "scripts/x.sh",
            "Cargo.lock",
            "crates/zylos-x/Cargo.toml",
            ".cargo/config.toml",
            "crates/zylos-prs/src/regras.rs",
            "apps/zylos-gateway/src/Limites.rs",
            "crates/x/build.rs",
        ] {
            assert!(
                matches!(
                    avaliar(&Origem::Victor, &[a(c, 1)], std::slice::from_ref(&tudo)),
                    Decisao::PedirSim { .. }
                ),
                "{c} não podia passar"
            );
        }
        assert!(matches!(
            avaliar(&Origem::Victor, &[a("src/x.rs", 1)], &[tudo]),
            Decisao::PorRegra { .. }
        ));
    }

    #[test]
    fn limite_de_linhas_e_origem() {
        let d = avaliar(&Origem::TrilhaD, &[a("docs/a.md", 51)], &[so_docs()]);
        assert!(matches!(d, Decisao::PedirSim { ref motivos } if motivos[0].contains("51 linhas")));
        let so_trilha = RegraAutoMerge {
            origens: vec![Origem::TrilhaD],
            ..so_docs()
        };
        assert!(matches!(
            avaliar(
                &Origem::Bot("docs".into()),
                &[a("docs/a.md", 1)],
                std::slice::from_ref(&so_trilha)
            ),
            Decisao::PedirSim { .. }
        ));
        assert!(matches!(
            avaliar(&Origem::TrilhaD, &[a("docs/a.md", 1)], &[so_trilha]),
            Decisao::PorRegra { .. }
        ));
    }

    #[test]
    fn renomeado_de_area_proibida_e_caminho_estranho() {
        let r = ArquivoMudado {
            caminho: "docs/ci.md".into(),
            adicionadas: 0,
            removidas: 0,
            status: StatusArquivo::Renomeado {
                de: ".github/workflows/ci.yml".into(),
            },
        };
        assert!(matches!(
            avaliar(&Origem::TrilhaD, &[r], &[so_docs()]),
            Decisao::PedirSim { .. }
        ));
        for c in [
            "docs/../src/a.rs",
            "/etc/x",
            "docs\\a.md",
            "docs//a.md",
            "C:/x",
        ] {
            assert!(proibido(c).is_some(), "{c}");
        }
    }

    #[test]
    fn diff_vazio_e_autor_de_fora() {
        assert!(matches!(
            avaliar(&Origem::TrilhaD, &[], &[so_docs()]),
            Decisao::PedirSim { .. }
        ));
        assert!(matches!(
            avaliar(
                &Origem::Outro("x".into()),
                &[a("docs/a.md", 1)],
                &[so_docs()]
            ),
            Decisao::PedirSim { .. }
        ));
    }
}
