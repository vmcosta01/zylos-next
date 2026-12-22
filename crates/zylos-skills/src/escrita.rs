//! F44.9 — Lint de escrita de skills (`SKILL.md`).
//!
//! Regras (`autoconferencia`, `numero_sem_rotulo` e `cabecalho_no_corpo` recusam a skill;
//! as outras são avisos):
//!
//! | Regra | O que pede |
//! |---|---|
//! | `autoconferencia` | a última seção `##` é a autoconferência (conferir, checklist, verificação) |
//! | `numero_sem_rotulo` | todo número de afirmação (`72%`, `3x`, `10×`) leva o rótulo de origem na mesma linha: `(fonte: …)`, `[medido]`, `[estimado]`, `[exemplo]` ou `[regra]` |
//! | `regras_no_topo` | se há seção de regras invioláveis, ela vem entre as três primeiras |
//! | `referencias` | links ficam numa seção de referências, com crédito (`origem` ou `author` no cabeçalho) |
//! | `cabecalho_no_corpo` | o corpo não traz linha de cabeçalho (`allowed-tools:`, `hooks:`, `model:`, `permission-mode:`, `permissions:`) fora de bloco de código (F39.94) |
//! | `diagnostico` | skill de diagnóstico lista um conjunto fechado de causas e pede citação literal |

use std::sync::OnceLock;

use regex::Regex;
use serde::Serialize;

/// Um problema achado pelo lint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Achado {
    pub regra: &'static str,
    /// `true` = a skill é recusada.
    pub bloqueia: bool,
    pub detalhe: String,
}

/// Rótulos de origem aceitos para números.
const ROTULOS: [&str; 5] = ["fonte:", "medido", "estimado", "exemplo", "regra"];

fn numero_de_afirmacao() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\b\d+(?:[.,]\d+)?\s?(?:%|[x×]\b|vezes\b)").expect("regex fixa"))
}

fn link() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"https?://").expect("regex fixa"))
}

/// Cabeçalho (entre `---`) e corpo.
fn partes(md: &str) -> (&str, &str) {
    let t = md.trim_start_matches('\u{feff}');
    if let Some(resto) = t.strip_prefix("---") {
        if let Some(fim) = resto.find("\n---") {
            let corpo = &resto[fim + 4..];
            return (&resto[..fim], corpo.strip_prefix('\n').unwrap_or(corpo));
        }
    }
    ("", t)
}

/// As linhas do corpo fora de blocos de código, com o número da linha (1 = primeira do corpo).
fn linhas_de_texto(corpo: &str) -> Vec<(usize, &str)> {
    let mut em_codigo = false;
    let mut v = Vec::new();
    for (i, l) in corpo.lines().enumerate() {
        if l.trim_start().starts_with("```") || l.trim_start().starts_with("~~~") {
            em_codigo = !em_codigo;
            continue;
        }
        if !em_codigo {
            v.push((i + 1, l));
        }
    }
    v
}

/// Títulos `##` (nível 2) do corpo, em minúsculas, na ordem.
fn secoes(corpo: &str) -> Vec<String> {
    linhas_de_texto(corpo)
        .into_iter()
        .filter_map(|(_, l)| l.strip_prefix("## "))
        .map(|t| t.trim().to_lowercase())
        .collect()
}

fn contem(t: &str, palavras: &[&str]) -> bool {
    palavras.iter().any(|p| t.contains(p))
}

/// Confere um `SKILL.md`. Lista vazia = passa.
pub fn lint(md: &str) -> Vec<Achado> {
    let (cabecalho, corpo) = partes(md);
    let cab = cabecalho.to_lowercase();
    let secoes = secoes(corpo);
    let mut v = Vec::new();
    let mut achou = |regra, bloqueia, detalhe: String| {
        v.push(Achado {
            regra,
            bloqueia,
            detalhe,
        })
    };

    let conferencia = [
        "autoconfer",
        "confer",
        "checklist",
        "verifica",
        "self-check",
    ];
    if !secoes.last().is_some_and(|s| contem(s, &conferencia)) {
        achou(
            "autoconferencia",
            true,
            "a última seção (##) deveria ser a autoconferência (ex.: \"## Autoconferência\")"
                .into(),
        );
    }

    for (n, l) in linhas_de_texto(corpo) {
        let baixo = l.to_lowercase();
        if numero_de_afirmacao().is_match(l) && !contem(&baixo, &ROTULOS) {
            let m = numero_de_afirmacao()
                .find(l)
                .map(|m| m.as_str())
                .unwrap_or_default();
            achou(
                "numero_sem_rotulo",
                true,
                format!("linha {n}: \"{m}\" sem rótulo de origem (fonte:, medido, estimado, exemplo, regra)"),
            );
        }
    }

    // F39.94: rascunho gerado não esconde linha de cabeçalho no corpo.
    const CHAVES_DE_CABECALHO: [&str; 5] = [
        "allowed-tools:",
        "hooks:",
        "model:",
        "permission-mode:",
        "permissions:",
    ];
    for (n, l) in linhas_de_texto(corpo) {
        let l = l.trim_start().to_lowercase();
        if let Some(chave) = CHAVES_DE_CABECALHO.iter().find(|c| l.starts_with(**c)) {
            achou(
                "cabecalho_no_corpo",
                true,
                format!(
                    "linha {n}: o corpo tem uma linha de cabeçalho (`{}`); skills geradas não declaram ferramentas, modelo, hooks ou permissões",
                    chave.trim_end_matches(':')
                ),
            );
        }
    }

    let regras = ["regra", "rules", "inviol", "nunca", "obrigat"];
    if let Some(i) = secoes.iter().position(|s| contem(s, &regras)) {
        if i > 2 {
            achou(
                "regras_no_topo",
                false,
                format!(
                    "a seção de regras é a {}ª; deveria estar entre as três primeiras",
                    i + 1
                ),
            );
        }
    }

    let refs = ["referênc", "referenc", "fontes", "créditos", "creditos"];
    let mut na_secao_refs = false;
    let mut links_fora = 0;
    for (_, l) in linhas_de_texto(corpo) {
        if let Some(t) = l.strip_prefix("## ") {
            na_secao_refs = contem(&t.to_lowercase(), &refs);
        } else if link().is_match(l) && !na_secao_refs {
            links_fora += 1;
        }
    }
    if links_fora > 0 {
        achou(
            "referencias",
            false,
            format!("{links_fora} link(s) fora de uma seção de referências"),
        );
    }
    let tem_refs = secoes.iter().any(|s| contem(s, &refs));
    if (tem_refs || links_fora > 0) && !contem(&cab, &["origem:", "author:", "autor:"]) {
        achou(
            "referencias",
            false,
            "há referências mas o cabeçalho não dá crédito (origem: ou author:)".into(),
        );
    }

    let diagnostico = ["diagnóst", "diagnost", "triagem", "debug", "depura"];
    let nome_desc: String = cab
        .lines()
        .filter(|l| l.starts_with("name:") || l.starts_with("description:"))
        .collect();
    if contem(&nome_desc, &diagnostico) {
        if !secoes.iter().any(|s| contem(s, &["causa", "causes"])) {
            achou(
                "diagnostico",
                false,
                "skill de diagnóstico sem seção com o conjunto fechado de causas".into(),
            );
        }
        if !contem(
            &corpo.to_lowercase(),
            &[
                "citação literal",
                "citar literal",
                "cite literal",
                "trecho literal",
            ],
        ) {
            achou(
                "diagnostico",
                false,
                "skill de diagnóstico não pede citação literal da evidência".into(),
            );
        }
    }
    v
}

/// A skill passa se nenhum achado bloqueia.
pub fn aprovada(md: &str) -> bool {
    lint(md).iter().all(|a| !a.bloqueia)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOA: &str =
        "---\nname: resumo\ndescription: resume textos\norigem: autoria própria\n---\n\
        # Resumo\n\n## Regras invioláveis\n- Nunca invente.\n\n## Passos\n1. Leia.\n\
        Corta cerca de 70% do texto [estimado].\n\n```\n100% dentro de código não conta\n```\n\n\
        ## Referências\n- https://exemplo.org\n\n## Autoconferência\n- Conferi cada fato?\n";

    #[test]
    fn skill_bem_escrita_passa_sem_achados() {
        assert_eq!(lint(BOA), Vec::<Achado>::new());
        assert!(aprovada(BOA));
    }

    #[test]
    fn sem_autoconferencia_ou_numero_sem_rotulo_e_recusada() {
        let sem_conferencia = BOA.replace("## Autoconferência", "## Fim");
        assert!(!aprovada(&sem_conferencia));
        assert_eq!(lint(&sem_conferencia)[0].regra, "autoconferencia");
        let sem_rotulo = BOA.replace(" [estimado]", "");
        let a = lint(&sem_rotulo);
        assert!(!aprovada(&sem_rotulo));
        assert!(a[0].detalhe.contains("70%"), "{a:?}");
        // Também "3x" e "10 vezes".
        assert_eq!(
            lint(&BOA.replace("[estimado]", "e é 3x mais rápido")).len(),
            1
        );
    }

    #[test]
    fn avisos_nao_recusam() {
        let md = "---\nname: depurar-api\ndescription: diagnóstico de falhas da API\n---\n\
            ## Passos\nVeja https://x.org\n\n## A\n\n## B\n\n## Regras\n- nunca\n\n## Conferir\n- ok\n";
        let a = lint(md);
        let regras: Vec<&str> = a.iter().map(|x| x.regra).collect();
        assert_eq!(
            regras,
            [
                "regras_no_topo",
                "referencias",
                "referencias",
                "diagnostico",
                "diagnostico"
            ]
        );
        assert!(aprovada(md));
    }

    #[test]
    fn linha_de_cabecalho_no_corpo_recusa_menos_em_bloco_de_codigo() {
        let com = BOA.replace("1. Leia.", "1. Leia.\nallowed-tools: [codigo.executar]");
        let a = lint(&com);
        assert!(a
            .iter()
            .any(|a| a.regra == "cabecalho_no_corpo" && a.bloqueia));
        let em_bloco = BOA.replace("1. Leia.", "1. Leia.\n```txt\nhooks: x\n```");
        assert_eq!(lint(&em_bloco), Vec::<Achado>::new());
    }
}
