//! Tabela cortada sem perder o nome das colunas (F74.4): cada pedaço repete a legenda e o
//! cabeçalho. Vale para tabela Markdown e para as linhas ` | ` que `formatos` gera de CSV e XLSX;
//! tabela HTML vira Markdown na leitura. Ideia do `TableChunker` do feyninc/chonkie (MIT).

use crate::regras::{Medir, Regras};

fn e_linha(l: &str) -> bool {
    l.replace("\\|", "").contains('|')
}

fn e_separador(l: &str) -> bool {
    l.contains('-') && l.contains('|') && l.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
}

/// `(início, linhas do cabeçalho, fim)` da primeira tabela do bloco.
fn achar(ls: &[&str]) -> Option<(usize, usize, usize)> {
    let fim =
        |i: usize, vale: &dyn Fn(&str) -> bool| i + ls[i..].iter().take_while(|l| vale(l)).count();
    let markdown = ls
        .windows(2)
        .position(|w| e_linha(w[0]) && e_separador(w[1]));
    if let Some(i) = markdown {
        return Some((i, 2, fim(i, &e_linha)));
    }
    let campos = |l: &str| l.contains(" | ");
    let i = ls.windows(3).position(|w| w.iter().all(|l| campos(l)))?;
    Some((i, 1, fim(i, &campos)))
}

/// O bloco tem uma tabela (Markdown, ou 3 linhas seguidas de campos separados por ` | `)?
pub fn e_tabela(bloco: &str) -> bool {
    achar(&bloco.lines().collect::<Vec<_>>()).is_some()
}

/// Cabeçalho com as células encurtadas até caber em `max`; vazio se nem assim.
fn encurtar(cab: &[&str], max: usize, medir: Medir) -> String {
    let inteiro = cab.join("\n");
    if medir(&inteiro) <= max {
        return inteiro;
    }
    let nomes = cab
        .first()
        .copied()
        .unwrap_or_default()
        .trim()
        .trim_matches('|');
    let nomes: Vec<&str> = nomes.split('|').map(str::trim).collect();
    for n in [24, 12, 6, 3] {
        let curtos: Vec<String> = nomes.iter().map(|c| c.chars().take(n).collect()).collect();
        let mut t = curtos.join(" | ");
        if cab.len() > 1 {
            t = format!("| {t} |\n|{}", "---|".repeat(nomes.len()));
        }
        if medir(&t) <= max {
            return t;
        }
    }
    String::new()
}

fn unir(a: &str, b: &str) -> String {
    match (a.is_empty(), b.is_empty()) {
        (true, _) => b.to_string(),
        (_, true) => a.to_string(),
        _ => format!("{a}\n{b}"),
    }
}

/// Corta a tabela em partes de até `max`; cada uma começa com a legenda (o texto antes da
/// tabela, se for curto) e o cabeçalho, e tem pelo menos um pedaço de linha.
pub fn partir_tabela(bloco: &str, max: usize, medir: Medir) -> Vec<String> {
    let regras = Regras::padrao();
    let soltas = |t: &str| -> Vec<String> {
        let ps = regras.partir(t, max, medir);
        let ps = ps.iter().map(|p| p.trim().to_string());
        ps.filter(|p| !p.is_empty()).collect()
    };
    if medir(bloco) <= max {
        return vec![bloco.to_string()];
    }
    let ls: Vec<&str> = bloco.lines().collect();
    let Some((ini, cab, fim)) = achar(&ls) else {
        return soltas(bloco);
    };
    let mut out = Vec::new();
    let legenda = ls[..ini].join("\n");
    let mut topo = unir(&legenda, &ls[ini..ini + cab].join("\n"));
    if medir(&topo) > max / 2 {
        out.extend(soltas(&legenda));
        topo = encurtar(&ls[ini..ini + cab], max / 2, medir);
    }
    let mut atual = String::new();
    for l in &ls[ini + cab..fim] {
        let com = unir(if atual.is_empty() { &topo } else { &atual }, l);
        if medir(&com) <= max {
            atual = com;
            continue;
        }
        if !atual.is_empty() {
            out.push(std::mem::take(&mut atual));
        }
        let so = unir(&topo, l);
        if medir(&so) <= max {
            atual = so;
            continue;
        }
        // Linha que não cabe inteira: em partes, cada uma com o cabeçalho.
        let espaco = max.saturating_sub(medir(&topo) + 2);
        out.extend(
            regras
                .partir(l, espaco, medir)
                .iter()
                .map(|p| unir(&topo, p.trim())),
        );
    }
    if !atual.is_empty() {
        out.push(atual);
    } else if out.is_empty() {
        out.push(topo);
    }
    out.extend(soltas(&ls[fim..].join("\n")));
    out
}

/// `<table>` do HTML em Markdown. `None` quando não é tabela de dados: outra tabela dentro, ou
/// uma coluna só (tabela usada como moldura).
pub fn html_para_markdown(tabela: &str) -> Option<String> {
    // Só ASCII muda de caixa: as posições valem nos dois textos.
    let baixo = tabela.to_ascii_lowercase();
    if baixo.matches("<table").count() != 1 {
        return None;
    }
    let abre = |t: &str, nome: &str| {
        t.strip_prefix(nome)
            .is_some_and(|r| r.starts_with(|c: char| c == '>' || c.is_whitespace()))
    };
    let mut linhas: Vec<Vec<String>> = Vec::new();
    let mut na_celula = false;
    for (i, _) in baixo.match_indices('<') {
        let tag = &baixo[i + 1..];
        let Some(f) = tag.find('>') else { break };
        let texto = tabela[i + f + 2..].split('<').next().unwrap_or_default();
        if abre(tag, "tr") {
            linhas.push(vec![]);
            na_celula = false;
        } else if abre(tag, "td") || abre(tag, "th") {
            let vazias = tag[..f]
                .split_once("colspan=")
                .map(|(_, r)| r.trim_start_matches(['"', '\'']))
                .map(|r| {
                    r.chars()
                        .take_while(char::is_ascii_digit)
                        .collect::<String>()
                })
                .and_then(|n| n.parse::<usize>().ok())
                .map_or(0, |n| n.clamp(1, 50) - 1);
            if linhas.is_empty() {
                linhas.push(vec![]);
            }
            if let Some(l) = linhas.last_mut() {
                l.push(texto.to_string());
                l.extend(std::iter::repeat_n(String::new(), vazias));
                na_celula = vazias == 0;
            }
        } else if tag.starts_with("/t") {
            na_celula = false;
        } else if na_celula {
            if let Some(c) = linhas.last_mut().and_then(|l| l.last_mut()) {
                c.push(' ');
                c.push_str(texto);
            }
        }
    }
    linhas.retain(|l| l.iter().any(|c| !c.trim().is_empty()));
    let colunas = linhas.iter().map(Vec::len).max().filter(|n| *n > 1)?;
    let mut out = String::new();
    for (n, l) in linhas.iter().enumerate() {
        out.push('|');
        for c in 0..colunas {
            let c = l.get(c).map(String::as_str).unwrap_or_default();
            let c = c.split_whitespace().collect::<Vec<_>>().join(" ");
            out.push_str(&format!(" {} |", c.replace('|', "\\|")));
        }
        out.push('\n');
        if n == 0 {
            out.push_str(&format!("|{}\n", "---|".repeat(colunas)));
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn letras(t: &str) -> usize {
        t.chars().count()
    }

    #[test]
    fn cada_pedaco_leva_legenda_e_cabecalho() {
        let linhas: Vec<String> = (0..30).map(|i| format!("| item {i} | é {i} |")).collect();
        let t = format!(
            "Preços:\n| Nome | Valor |\n|---|---|\n{}\nFim da tabela.",
            linhas.join("\n")
        );
        let ps = partir_tabela(&t, 120, &letras);
        assert!(ps.len() > 3 && ps.iter().all(|p| letras(p) <= 120));
        let (fim, tabelas) = ps.split_last().unwrap();
        assert_eq!(fim, "Fim da tabela.");
        for p in tabelas {
            assert!(
                p.starts_with("Preços:\n| Nome | Valor |\n|---|---|\n| item"),
                "{p}"
            );
        }
        assert!(linhas.iter().all(|l| ps.iter().any(|p| p.contains(l))));
        assert_eq!(partir_tabela(&t, 5000, &letras), [t]);
    }

    #[test]
    fn planilha_e_linha_gigante() {
        let t = format!(
            "## Aba: Vendas\nMês | Total\njan | 10\nfev | {}\nmar | 30",
            "muito texto ".repeat(20)
        );
        assert!(e_tabela(&t));
        let ps = partir_tabela(&t, 90, &letras);
        assert!(ps.iter().all(|p| letras(p) <= 90));
        assert!(ps
            .iter()
            .all(|p| p.starts_with("## Aba: Vendas\nMês | Total\n")));
        assert!(!e_tabela("a | b\ntexto comum\nc | d"));
        assert!(!e_tabela("só \\| escapado\n---|---"));
    }

    #[test]
    fn cabecalho_enorme_encurta_e_legenda_sai_uma_vez() {
        let cab = format!("| {} | b |\n|---|---|", "coluna comprida ".repeat(10));
        let t = format!(
            "{}\n{cab}\n| 1 | 2 |\n| 3 | 4 |",
            "Legenda longa. ".repeat(12)
        );
        let ps = partir_tabela(&t, 100, &letras);
        assert!(ps.iter().all(|p| letras(p) <= 100), "{ps:?}");
        assert!(ps.last().unwrap().contains("| 3 | 4 |"));
        assert!(ps.last().unwrap().starts_with("| coluna"));
    }

    #[test]
    fn html_vira_markdown() {
        let h = "<TABLE><tr><th>Nome</th><th colspan=\"2\">A|B</th></tr><tr><td><b>x</b> y</td><td>1</td></tr></TABLE>";
        assert_eq!(
            html_para_markdown(h).unwrap(),
            "| Nome | A\\|B |  |\n|---|---|---|\n| x y | 1 |  |\n"
        );
        assert!(html_para_markdown("<table><tr><td>só uma</td></tr></table>").is_none());
        assert!(html_para_markdown("<table><tr><td><table></table></td></tr></table>").is_none());
    }
}
