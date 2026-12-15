//! Instruções de revisão por pasta (48.1): o arquivo `.zylos/revisao.toml` do repositório diz
//! o que o revisor deve olhar em cada área, e os guias `AGENTS.md`/`CLAUDE.md` das pastas dos
//! arquivos mudados entram junto, da raiz para a pasta mais funda.

use serde::{Deserialize, Serialize};

/// Caminho do arquivo de instruções dentro do repositório.
pub const ARQUIVO: &str = ".zylos/revisao.toml";

/// Teto total de caracteres das instruções que vão para o revisor.
pub const TETO: usize = 12_000;

const MARCA_CORTE: &str = "\n[instruções cortadas]";

/// Uma instrução: vale para os arquivos que casam com o glob.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstrucaoPasta {
    /// Glob por segmento (ex.: `crates/**`), casado com [`crate::regras::casa`].
    pub glob: String,
    /// O que o revisor deve saber sobre essa área.
    pub texto: String,
}

/// O conteúdo do `.zylos/revisao.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ArquivoInstrucoes {
    #[serde(default)]
    pub caminho: Vec<InstrucaoPasta>,
}

/// Lê o toml de instruções; erro vira `Err` com o motivo.
pub fn ler_toml(texto: &str) -> Result<ArquivoInstrucoes, String> {
    toml::from_str(texto).map_err(|e| e.to_string())
}

/// Textos das instruções cujo glob casa com pelo menos um arquivo mudado, na ordem do
/// arquivo, sem repetidos, cada um prefixado com o glob que o trouxe.
pub fn para_arquivos(cfg: &ArquivoInstrucoes, mudados: &[&str]) -> Vec<String> {
    let mut saida = Vec::new();
    for i in &cfg.caminho {
        let linha = format!("[{}] {}", i.glob, i.texto);
        if mudados.iter().any(|m| crate::regras::casa(&i.glob, m)) && !saida.contains(&linha) {
            saida.push(linha);
        }
    }
    saida
}

/// Guias `AGENTS.md` e `CLAUDE.md` candidatos: um par para a raiz e um par para cada pasta
/// ancestral dos arquivos mudados, da mais rasa à mais funda, sem repetidos.
pub fn guias_candidatos(mudados: &[&str]) -> Vec<String> {
    let mut pastas = vec![String::new()];
    for m in mudados {
        let trechos: Vec<&str> = m.split('/').collect();
        for fim in 1..trechos.len() {
            let pasta = trechos[..fim].join("/");
            if !pastas.contains(&pasta) {
                pastas.push(pasta);
            }
        }
    }
    let mut saida = Vec::new();
    for pasta in &pastas {
        for guia in ["AGENTS.md", "CLAUDE.md"] {
            let caminho = if pasta.is_empty() {
                guia.to_string()
            } else {
                format!("{pasta}/{guia}")
            };
            if !saida.contains(&caminho) {
                saida.push(caminho);
            }
        }
    }
    saida
}

/// Instruções para o revisor: as de pasta (toml ausente não gera nada; inválido gera um
/// aviso) mais o conteúdo de cada guia que existir. Teto de [`TETO`] caracteres somados,
/// cortado no limite de um caractere, com a marca de corte na última entrada.
pub fn montar(ler: &dyn Fn(&str) -> Option<String>, mudados: &[&str]) -> Vec<String> {
    let mut partes = Vec::new();
    if let Some(texto) = ler(ARQUIVO) {
        match ler_toml(&texto) {
            Ok(cfg) => partes.extend(para_arquivos(&cfg, mudados)),
            Err(e) => partes.push(format!("[{ARQUIVO}] arquivo inválido: {e}")),
        }
    }
    for guia in guias_candidatos(mudados) {
        if let Some(texto) = ler(&guia) {
            partes.push(format!("[{guia}] {texto}"));
        }
    }
    cortar(partes)
}

fn cortar(partes: Vec<String>) -> Vec<String> {
    let mut resto = TETO;
    let mut saida = Vec::new();
    for parte in partes {
        let tamanho = parte.chars().count();
        if tamanho <= resto {
            resto -= tamanho;
            saida.push(parte);
            continue;
        }
        // A marca cabe dentro do teto: o total nunca passa de TETO.
        let cabe = resto.saturating_sub(MARCA_CORTE.chars().count());
        let mut cortada: String = parte.chars().take(cabe).collect();
        cortada.push_str(MARCA_CORTE);
        saida.push(cortada);
        break;
    }
    saida
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn cfg(pares: &[(&str, &str)]) -> ArquivoInstrucoes {
        ArquivoInstrucoes {
            caminho: pares
                .iter()
                .map(|(g, t)| InstrucaoPasta {
                    glob: (*g).into(),
                    texto: (*t).into(),
                })
                .collect(),
        }
    }

    fn ler_de(mapa: HashMap<&'static str, String>) -> impl Fn(&str) -> Option<String> {
        move |c: &str| mapa.get(c).cloned()
    }

    #[test]
    fn pr_de_crate_recebe_so_a_instrucao_de_crates() {
        let c = cfg(&[("crates/**", "nada de unwrap"), ("docs/**", "tom curto")]);
        assert_eq!(
            para_arquivos(&c, &["crates/zylos-prs/src/a.rs"]),
            vec!["[crates/**] nada de unwrap"]
        );
    }

    #[test]
    fn pr_so_de_docs_recebe_so_a_de_docs() {
        let c = cfg(&[("crates/**", "nada de unwrap"), ("docs/**", "tom curto")]);
        assert_eq!(
            para_arquivos(&c, &["docs/x.md"]),
            vec!["[docs/**] tom curto"]
        );
    }

    #[test]
    fn instrucao_repetida_sai_uma_vez() {
        let c = cfg(&[("docs/**", "tom curto"), ("docs/**", "tom curto")]);
        assert_eq!(
            para_arquivos(&c, &["docs/x.md"]),
            vec!["[docs/**] tom curto"]
        );
    }

    #[test]
    fn guias_da_raiz_para_a_pasta_mais_funda() {
        assert_eq!(
            guias_candidatos(&["crates/a/src/x.rs"]),
            vec![
                "AGENTS.md",
                "CLAUDE.md",
                "crates/AGENTS.md",
                "crates/CLAUDE.md",
                "crates/a/AGENTS.md",
                "crates/a/CLAUDE.md",
                "crates/a/src/AGENTS.md",
                "crates/a/src/CLAUDE.md",
            ]
        );
    }

    #[test]
    fn guias_sem_repetidos_para_dois_arquivos_na_mesma_pasta() {
        assert_eq!(
            guias_candidatos(&["docs/x.md", "docs/y.md"]),
            vec!["AGENTS.md", "CLAUDE.md", "docs/AGENTS.md", "docs/CLAUDE.md"]
        );
    }

    #[test]
    fn montar_le_toml_e_guias_da_raiz_e_do_crate() {
        let ler = ler_de(HashMap::from([
            (
                ARQUIVO,
                "[[caminho]]\nglob = \"crates/**\"\ntexto = \"regra do crate\"\n".to_string(),
            ),
            ("AGENTS.md", "guia da raiz".to_string()),
            ("crates/zylos-prs/AGENTS.md", "guia do crate".to_string()),
        ]));
        assert_eq!(
            montar(&ler, &["crates/zylos-prs/src/a.rs"]),
            vec![
                "[crates/**] regra do crate",
                "[AGENTS.md] guia da raiz",
                "[crates/zylos-prs/AGENTS.md] guia do crate",
            ]
        );
    }

    #[test]
    fn toml_invalido_vira_aviso_e_nao_impede_os_guias() {
        let ler = ler_de(HashMap::from([
            (ARQUIVO, "isto não é toml [[".to_string()),
            ("AGENTS.md", "guia da raiz".to_string()),
        ]));
        let r = montar(&ler, &["src/a.rs"]);
        assert_eq!(r.len(), 2);
        assert!(r[0].starts_with("[.zylos/revisao.toml] arquivo inválido: "));
        assert_eq!(r[1], "[AGENTS.md] guia da raiz");
    }

    #[test]
    fn sem_arquivos_nao_ha_instrucoes() {
        assert!(montar(&ler_de(HashMap::new()), &["src/a.rs"]).is_empty());
    }

    #[test]
    fn teto_corta_sem_partir_caractere_multibyte() {
        let ler = ler_de(HashMap::from([("AGENTS.md", "çã".repeat(10_000))]));
        let r = montar(&ler, &["a.rs"]);
        assert_eq!(r.len(), 1);
        let sem_marca = r[0].strip_suffix("\n[instruções cortadas]").unwrap_or("");
        assert_eq!(r[0].chars().count(), 12_000);
        assert!(sem_marca.chars().count() < 12_000);
        assert!(sem_marca.starts_with("[AGENTS.md] çãçã"));
    }
}
