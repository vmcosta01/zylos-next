//! Bloco "o que o Victor precisa olhar" no topo do PR (F58.3, ideia do google/anneal).
//!
//! A pessoa revisa só uma superfície pequena e declarada (regras, políticas, specs,
//! configurações, afrouxamentos); o resto é conferido por máquina. Todo PR que muda um arquivo
//! de superfície precisa do bloco explicando cada um em linguagem simples; PR aberto pelo
//! próprio zylos sempre traz o bloco (pode dizer que não há superfície). O CI confere com
//! `cargo xtask olhar`.
//!
//! ```text
//! <!-- zylos:olhar -->
//! ### O que o Victor precisa olhar
//! - `AGENTS.md`: muda a regra X para Y
//! <!-- /zylos:olhar -->
//! ```

pub const INICIO: &str = "<!-- zylos:olhar -->";
pub const FIM: &str = "<!-- /zylos:olhar -->";

/// Explicação mais curta que isto não conta.
const MIN_EXPLICACAO: usize = 10;

/// Nomes de arquivo que são superfície em qualquer pasta.
const NOMES: &[&str] = &[
    "AGENTS.md",
    "AGENTS.override.md",
    "CLAUDE.md",
    "ZYLOS.md",
    "SECURITY.md",
    "CODEOWNERS",
    "SKILL.md",
    "deny.toml",
    "quarentena.toml",
    "aneis.toml",
    "rust-toolchain",
    "rust-toolchain.toml",
    ".gitattributes",
    ".gitmodules",
];

/// Pastas da raiz que são superfície inteiras.
const PASTAS: &[&str] = &[".github/", "specs/", ".zylos/"];

/// Arquivo que uma pessoa precisa ler (caminho relativo com `/`).
pub fn e_superficie(caminho: &str) -> bool {
    let nome = caminho.rsplit('/').next().unwrap_or(caminho);
    caminho == "Cargo.toml"
        || NOMES.contains(&nome)
        || PASTAS.iter().any(|p| caminho.starts_with(p))
        || caminho.split('/').any(|parte| parte == ".cargo")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub caminho: String,
    pub explicacao: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Bloco {
    pub itens: Vec<Item>,
    /// A linha "nada de superfície".
    pub nada: bool,
}

/// O primeiro bloco do corpo; `None` sem bloco ou sem o fim.
pub fn ler(corpo: &str) -> Option<Bloco> {
    let depois = &corpo[corpo.find(INICIO)? + INICIO.len()..];
    let conteudo = &depois[..depois.find(FIM)?];
    let mut bloco = Bloco::default();
    for linha in conteudo.lines().map(str::trim) {
        if linha.to_lowercase().starts_with("- nada de superfície") {
            bloco.nada = true;
            continue;
        }
        let Some((caminho, explicacao)) = linha
            .strip_prefix("- `")
            .and_then(|resto| resto.split_once("`:"))
        else {
            continue;
        };
        bloco.itens.push(Item {
            caminho: caminho.to_string(),
            explicacao: explicacao.trim().to_string(),
        });
    }
    Some(bloco)
}

/// Item com caminho igual, ou pasta terminada em `/` que contém o arquivo.
fn cobre(item: &str, arquivo: &str) -> bool {
    item == arquivo || (item.ends_with('/') && arquivo.starts_with(item))
}

/// Problemas, um por linha (vazio = ok).
pub fn conferir(corpo: &str, mudados: &[String], exigir_bloco: bool) -> Vec<String> {
    let superficie: Vec<&String> = mudados.iter().filter(|m| e_superficie(m)).collect();
    let Some(bloco) = ler(corpo) else {
        if corpo.contains(INICIO) {
            return vec![format!(
                "o bloco \"o que olhar\" abre mas não fecha (falta {FIM})"
            )];
        }
        if exigir_bloco || !superficie.is_empty() {
            return vec![format!(
                "falta o bloco \"o que o Victor precisa olhar\" ({INICIO})"
            )];
        }
        return vec![];
    };
    if bloco.nada {
        return superficie
            .iter()
            .map(|m| format!("o bloco diz que não há superfície, mas `{m}` mudou"))
            .collect();
    }
    let mut problemas = vec![];
    for item in &bloco.itens {
        if item.explicacao.chars().count() < MIN_EXPLICACAO {
            problemas.push(format!(
                "`{}`: explique em linguagem simples o que muda",
                item.caminho
            ));
        }
    }
    for m in superficie {
        if !bloco.itens.iter().any(|item| cobre(&item.caminho, m)) {
            problemas.push(format!("`{m}` é superfície e não está no bloco"));
        }
    }
    problemas
}

/// Bloco para PR aberto pelo zylos: um item por arquivo de superfície mudado, ou "nada de
/// superfície". Termina com uma linha em branco, para ir no topo do corpo.
pub fn gerar(mudados: &[String]) -> String {
    gerar_com_tela(mudados, &[])
}

/// Como [`gerar`], dizendo também quais dos arquivos mudam o que a pessoa vê (`tela`).
pub fn gerar_com_tela(mudados: &[String], tela: &[String]) -> String {
    let mut linhas = vec![
        INICIO.to_string(),
        "### O que o Victor precisa olhar".to_string(),
    ];
    let superficie: Vec<&String> = mudados.iter().filter(|m| e_superficie(m)).collect();
    if superficie.is_empty() && tela.is_empty() {
        linhas.push("- nada de superfície: só código, conferido por testes e CI.".into());
    }
    for m in superficie {
        linhas.push(format!(
            "- `{m}`: arquivo de regra, política ou configuração mudou; leia o diff dele antes do sim."
        ));
    }
    if !tela.is_empty() {
        let mut nomes = tela
            .iter()
            .take(3)
            .map(|t| format!("`{t}`"))
            .collect::<Vec<_>>()
            .join(", ");
        if tela.len() > 3 {
            nomes.push_str(&format!(" e mais {}", tela.len() - 3));
        }
        linhas.push(format!(
            "- tela: muda o que você vê ({nomes}); olhe as fotos de antes e depois neste PR."
        ));
    }
    linhas.push(FIM.to_string());
    linhas.join("\n") + "\n\n"
}

#[cfg(test)]
mod testes {
    use super::*;

    fn bloco(itens: &str) -> String {
        format!("texto antes\n{INICIO}\n### O que o Victor precisa olhar\n{itens}\n{FIM}\nresto")
    }

    fn v(xs: &[&str]) -> Vec<String> {
        xs.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn o_que_e_superficie() {
        for sim in [
            "AGENTS.md",
            "crates/a/AGENTS.md",
            "Cargo.toml",
            ".github/workflows/ci.yml",
            "skills/a/SKILL.md",
            "crates/x/.cargo/config.toml",
            "specs/DESIGN.md",
        ] {
            assert!(e_superficie(sim), "{sim}");
        }
        for nao in [
            "docs/x.md",
            "crates/a/Cargo.toml",
            "src/main.rs",
            "docs/specs/a.md",
        ] {
            assert!(!e_superficie(nao), "{nao}");
        }
    }

    #[test]
    fn sem_fim_nao_e_bloco() {
        assert_eq!(
            ler(&format!("{INICIO}\n- `AGENTS.md`: muda bastante coisa")),
            None
        );
    }

    #[test]
    fn regra_mudada_sem_estar_no_bloco_e_recusada() {
        let p = conferir("só um PR", &v(&["AGENTS.md"]), false);
        assert_eq!(p.len(), 1);
        assert!(p[0].contains("falta o bloco"), "{p:?}");
        let aberto = format!("{INICIO}\n- `AGENTS.md`: muda a regra de revisão");
        let p = conferir(&aberto, &["AGENTS.md".to_string()], false);
        assert!(p[0].contains("não fecha"), "{p:?}");
        let p = conferir(
            &bloco("- `deny.toml`: libera uma licença nova"),
            &v(&["AGENTS.md", "deny.toml"]),
            false,
        );
        assert_eq!(
            p,
            vec!["`AGENTS.md` é superfície e não está no bloco".to_string()]
        );
    }

    #[test]
    fn bloco_bom_e_pasta_cobrem() {
        let corpo = bloco(
            "- `AGENTS.md`: muda a regra de revisão para exigir dois modelos\n- `.github/`: novo job que confere o bloco",
        );
        let mudados = v(&["AGENTS.md", ".github/workflows/ci.yml", "src/a.rs"]);
        assert!(conferir(&corpo, &mudados, true).is_empty());
    }

    #[test]
    fn explicacao_curta_e_recusada() {
        let p = conferir(&bloco("- `AGENTS.md`: muda"), &v(&["AGENTS.md"]), false);
        assert_eq!(
            p,
            vec!["`AGENTS.md`: explique em linguagem simples o que muda".to_string()]
        );
    }

    #[test]
    fn nada_de_superficie_com_superficie_mudada_e_recusado() {
        let corpo = bloco("- Nada de superfície: só código.");
        assert_eq!(
            conferir(&corpo, &v(&["CLAUDE.md"]), true),
            vec!["o bloco diz que não há superfície, mas `CLAUDE.md` mudou".to_string()]
        );
        assert!(conferir(&corpo, &v(&["src/a.rs"]), true).is_empty());
    }

    #[test]
    fn bloco_so_e_exigido_com_superficie_ou_quando_pedido() {
        assert!(conferir("PR", &v(&["src/main.rs"]), false).is_empty());
        assert_eq!(conferir("PR", &v(&["src/main.rs"]), true).len(), 1);
    }

    #[test]
    fn mudanca_de_tela_aparece_no_bloco() {
        let css = v(&["apps/zylos-cockpit/styles.css"]);
        let g = gerar_com_tela(&css, &css);
        assert!(!g.contains("nada de superfície"), "{g}");
        assert!(g.contains("(`apps/zylos-cockpit/styles.css`)"), "{g}");
        assert!(conferir(&g, &css, true).is_empty(), "{g}");
        let muitos = v(&["AGENTS.md", "a.css", "b.css", "c.css", "d.css"]);
        let g = gerar_com_tela(&muitos, &muitos[1..]);
        assert!(
            g.contains("- `AGENTS.md`") && g.contains("`c.css` e mais 1)"),
            "{g}"
        );
        assert!(conferir(&g, &muitos, true).is_empty(), "{g}");
    }

    #[test]
    fn bloco_gerado_passa_na_conferencia() {
        for mudados in [
            v(&["AGENTS.md", "src/main.rs"]),
            v(&["src/main.rs"]),
            v(&[]),
        ] {
            let g = gerar(&mudados);
            assert!(g.starts_with(INICIO) && g.ends_with("\n\n"));
            assert!(conferir(&g, &mudados, true).is_empty(), "{g}");
        }
    }
}
