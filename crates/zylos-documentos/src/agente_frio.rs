//! F45.12: o teste do "agente frio". Um agente que chega sem contexto precisa se orientar só
//! lendo os arquivos: uma entrada curta na raiz, um contrato por etapa, o status de cada etapa
//! legível, nenhum link quebrado e nenhum fato repetido (F45.13).

use std::path::Path;

/// Arquivos que valem como entrada da raiz.
const ENTRADAS: [&str; 4] = ["README.md", "AGENTS.md", "CLAUDE.md", "ZYLOS.md"];
const MAX_LINHAS_DA_ENTRADA: usize = 300;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Relatorio {
    /// Cada um impede o agente frio de se orientar: o comando sai com erro.
    pub problemas: Vec<String>,
    /// Só para saber (ex.: etapa ainda não conferida).
    pub notas: Vec<String>,
}

fn rel(raiz: &Path, p: &Path) -> String {
    crate::catalogo::relativo(raiz, p)
}

/// Pasta de etapa: tem `output/` ou `check.md`, ou o nome é `NN-algo`.
fn e_etapa(pasta: &Path) -> bool {
    let nome = pasta
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let b = nome.as_bytes();
    let nome_de_etapa =
        b.len() > 3 && b[0].is_ascii_digit() && b[1].is_ascii_digit() && b[2] == b'-';
    nome_de_etapa || pasta.join("output").is_dir() || pasta.join("check.md").is_file()
}

/// A primeira linha não vazia do check.md é `pass` ou `fail: motivo` (mesma regra do portão
/// dos fluxos, F45.3).
fn status_legivel(check: &str) -> bool {
    let linha = check
        .trim_start_matches('\u{feff}')
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("")
        .to_lowercase();
    let fim_da_palavra = |resto: &str| resto.is_empty() || resto.starts_with([' ', ':', '-', '.']);
    let pass = linha
        .strip_prefix("pass")
        .is_some_and(|r| r.trim_matches([':', '.', ' ']).is_empty());
    let fail = linha.strip_prefix("fail").is_some_and(fim_da_palavra);
    pass || fail
}

fn conferir_etapa(raiz: &Path, pasta: &Path, r: &mut Relatorio) {
    let nome = rel(raiz, pasta);
    if !pasta.join("CONTEXT.md").is_file() {
        r.problemas.push(format!("{nome}: etapa sem CONTEXT.md"));
    }
    let Ok(check) = std::fs::read_to_string(pasta.join("check.md")) else {
        r.notas
            .push(format!("{nome}: não conferida (sem check.md)"));
        return;
    };
    if !status_legivel(&check) {
        r.problemas.push(format!(
            "{nome}/check.md: a primeira linha precisa ser pass ou fail: motivo"
        ));
    }
}

fn andar(raiz: &Path, pasta: &Path, r: &mut Relatorio) {
    let Ok(entradas) = std::fs::read_dir(pasta) else {
        return;
    };
    let mut subpastas: Vec<_> = entradas
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .filter(|p| {
            let nome = p
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            !nome.starts_with('.')
                && nome != "output"
                && !crate::catalogo::IGNORADAS.contains(&nome.as_str())
        })
        .collect();
    subpastas.sort();
    for sub in subpastas {
        if e_etapa(&sub) {
            conferir_etapa(raiz, &sub, r);
        }
        andar(raiz, &sub, r);
    }
}

/// Confere se um agente sem contexto consegue se orientar só lendo `raiz`.
pub fn frio(raiz: &Path) -> Relatorio {
    let mut r = Relatorio::default();
    // Basta uma entrada curta; se só há entradas longas, aponta a primeira.
    let entradas: Vec<(&str, usize)> = ENTRADAS
        .iter()
        .filter_map(|e| {
            std::fs::read_to_string(raiz.join(e))
                .ok()
                .map(|t| (*e, t.lines().count()))
        })
        .collect();
    let tem_curta = entradas
        .iter()
        .any(|(_, linhas)| *linhas <= MAX_LINHAS_DA_ENTRADA);
    match entradas.first() {
        None => r
            .problemas
            .push(format!("sem entrada na raiz ({})", ENTRADAS.join(", "))),
        Some((nome, _)) if !tem_curta => r.problemas.push(format!(
            "{nome} passa de {MAX_LINHAS_DA_ENTRADA} linhas: a entrada precisa ser curta"
        )),
        Some(_) => {}
    }
    andar(raiz, raiz, &mut r);
    for q in crate::links::conferir(raiz).quebrados {
        r.problemas
            .push(format!("{}: link quebrado para {}", q.arquivo, q.destino));
    }
    for d in crate::fatos::fatos(raiz) {
        r.problemas
            .push(format!("fato repetido em {}", d.lugares_texto()));
    }
    r
}

#[cfg(test)]
mod testes {
    use super::*;

    fn escrever(raiz: &Path, rel: &str, texto: &str) -> std::io::Result<()> {
        let p = raiz.join(rel);
        if let Some(pai) = p.parent() {
            std::fs::create_dir_all(pai)?;
        }
        std::fs::write(p, texto)
    }

    #[test]
    fn projeto_bem_feito_passa() -> std::io::Result<()> {
        let d = tempfile::tempdir()?;
        let r = d.path();
        escrever(
            r,
            "README.md",
            "# Projeto\n\nComece por [etapas](etapas/01-pesquisa/CONTEXT.md).\n",
        )?;
        escrever(
            r,
            "etapas/01-pesquisa/CONTEXT.md",
            "## Processo\nPesquise.\n\n## Checagem\nConfira.\n",
        )?;
        escrever(r, "etapas/01-pesquisa/check.md", "pass\n")?;
        escrever(r, "etapas/02-texto/CONTEXT.md", "## Entradas\n- ../01-pesquisa/check.md\n\n## Processo\nEscreva.\n\n## Checagem\nConfira.\n")?;
        assert_eq!(
            frio(r),
            Relatorio {
                problemas: vec![],
                notas: vec!["etapas/02-texto: não conferida (sem check.md)".into()],
            }
        );
        Ok(())
    }

    #[test]
    fn projeto_malfeito_aponta_os_tres_problemas() -> std::io::Result<()> {
        let d = tempfile::tempdir()?;
        let r = d.path();
        escrever(r, "etapas/01-pesquisa/notas.md", "# Notas\n")?;
        escrever(
            r,
            "etapas/02-texto/CONTEXT.md",
            "## Processo\nEscreva.\n\n## Checagem\nConfira.\n",
        )?;
        escrever(r, "etapas/02-texto/check.md", "talvez\n")?;
        let relatorio = frio(r);
        assert_eq!(relatorio.problemas.len(), 3, "{relatorio:?}");
        assert!(relatorio.problemas[0].starts_with("sem entrada na raiz"));
        assert_eq!(
            relatorio.problemas[1],
            "etapas/01-pesquisa: etapa sem CONTEXT.md"
        );
        assert!(relatorio.problemas[2].starts_with("etapas/02-texto/check.md: "));
        Ok(())
    }
}
