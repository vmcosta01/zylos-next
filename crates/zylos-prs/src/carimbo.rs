//! Carimbo só na hora do merge (54.11). Os PRs não mexem em `CHANGELOG.md` nem em
//! `docs/TRACKRECORD.md`: cada um escreve o seu registro em `docs/trackrecord.d/<número>.md`.
//! Depois que a fila faz o merge de um lote, ela abre UM PR de carimbo que junta os registros
//! no fim do TRACKRECORD (apagando os arquivos copiados) e põe uma linha por PR na seção
//! `## [Não lançado]` do CHANGELOG. Assim dois PRs nunca brigam pelo fim do mesmo arquivo.
//!
//! Aqui só se montam os textos (funções puras); quem publica é a [`crate::git::GitLocal`].

/// Seção do CHANGELOG que recebe as entradas até a próxima versão.
const NAO_LANCADO: &str = "## [Não lançado]";
/// O ramo publicado e os arquivos que ele escreve (caminho e conteúdo novo).
pub type RamoDeCarimbo = (String, Vec<(String, String)>);

/// Prefixo dos ramos de carimbo.
const PREFIXO_RAMO: &str = "zylos/carimbo/";

/// Acrescenta ao fim do TRACKRECORD cada registro, na ordem dada, separados por uma linha em
/// branco. Registro vazio é ignorado; registro que já está no texto não entra de novo.
pub fn juntar_trackrecord(trackrecord: &str, registros: &[(u64, String)]) -> String {
    let mut saida = trackrecord.trim_end_matches('\n').to_string();
    for (_, texto) in registros {
        let t = texto.trim();
        if t.is_empty() || saida.contains(t) {
            continue;
        }
        if !saida.is_empty() {
            saida.push_str("\n\n");
        }
        saida.push_str(t);
    }
    saida.push('\n');
    saida
}

/// Corta em no máximo `max` bytes sem quebrar um caractere.
fn cortar_utf8(texto: &str, max: usize) -> &str {
    let mut fim = max.min(texto.len());
    while !texto.is_char_boundary(fim) {
        fim -= 1;
    }
    &texto[..fim]
}

/// Cria `## [Não lançado]` antes da primeira versão (ou no fim) e devolve o índice da linha.
fn inserir_secao(linhas: &mut Vec<String>) -> usize {
    let antes = linhas
        .iter()
        .position(|l| l.starts_with("## ["))
        .unwrap_or(linhas.len());
    let mut novo = vec![NAO_LANCADO.to_string(), String::new()];
    if antes > 0 && !linhas[antes - 1].trim().is_empty() {
        novo.insert(0, String::new());
    }
    let i = antes + novo.len() - 2;
    linhas.splice(antes..antes, novo);
    i
}
/// Garante a seção `## [Não lançado]` (antes da primeira versão, ou no fim) e acrescenta,
/// depois dos itens que já estão nela, uma linha `- #<n> <título>` por entrada nova. Entrada
/// cujo `#<n> ` já está na seção é pulada. Sem entrada nova, devolve o texto igual.
pub fn changelog_com(changelog: &str, entradas: &[(u64, String)]) -> String {
    let mut linhas: Vec<String> = changelog.lines().map(String::from).collect();
    let inicio = match linhas.iter().position(|l| l.trim() == NAO_LANCADO) {
        Some(i) => i,
        None => inserir_secao(&mut linhas),
    };
    let fim_secao = linhas[inicio + 1..]
        .iter()
        .position(|l| l.starts_with("## "))
        .map_or(linhas.len(), |p| inicio + 1 + p);
    let secao = linhas[inicio + 1..fim_secao].join("\n");
    let novas: Vec<String> = entradas
        .iter()
        .filter(|(n, _)| {
            let marca = format!("- #{n} ");
            !secao.lines().any(|l| l.trim_start().starts_with(&marca))
        })
        .map(|(n, t)| {
            let t = t.replace("\r\n", " ").replace(['\n', '\r'], " ");
            format!("- #{n} {}", cortar_utf8(t.trim(), 120))
        })
        .collect();
    if novas.is_empty() {
        return changelog.to_string();
    }
    // Entra depois do último item não vazio da seção (antes das linhas em branco do fim dela).
    let mut pos = fim_secao;
    while pos > inicio + 1 && linhas[pos - 1].trim().is_empty() {
        pos -= 1;
    }
    let mut bloco = novas;
    if pos == inicio + 1 {
        bloco.insert(0, String::new());
    }
    if linhas.get(pos).is_some_and(|l| l.starts_with("## ")) {
        bloco.push(String::new());
    }
    linhas.splice(pos..pos, bloco);
    while linhas.last().is_some_and(|l| l.trim().is_empty()) {
        linhas.pop();
    }
    let mut saida = linhas.join("\n");
    saida.push('\n');
    saida
}

/// Se o caminho é coberto pela lista de carimbo: igual a um item, ou dentro de um item
/// terminado em `/` (pasta inteira).
pub fn arquivo_de_carimbo(caminho: &str, lista: &[String]) -> bool {
    lista
        .iter()
        .any(|c| caminho == c || (c.ends_with('/') && caminho.starts_with(c.as_str())))
}

/// Ramo do PR de carimbo, preso ao master depois do lote.
pub fn ramo_do_carimbo(sha_principal: &str) -> String {
    let pedaco: String = sha_principal.chars().take(12).collect();
    format!("{PREFIXO_RAMO}{pedaco}")
}

/// O ramo é de um PR de carimbo (que não gera outro carimbo).
pub fn e_carimbo(ramo: &str) -> bool {
    ramo.starts_with(PREFIXO_RAMO)
}

/// Título do PR de carimbo.
pub fn titulo(prs: &[u64]) -> String {
    let lista: Vec<String> = prs.iter().map(|p| format!("#{p}")).collect();
    format!("carimbo: registro e CHANGELOG de {}", lista.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHANGELOG: &str = "# Changelog\n\nFormato.\n\n## [1.0.0] - 2026-11-29\n\n- antigo\n";

    #[test]
    fn secao_criada_antes_da_primeira_versao() {
        let r = changelog_com(CHANGELOG, &[(42, "Nova função".into())]);
        assert_eq!(
            r,
            "# Changelog\n\nFormato.\n\n## [Não lançado]\n\n- #42 Nova função\n\n## [1.0.0] - 2026-11-29\n\n- antigo\n"
        );
    }

    #[test]
    fn secao_existente_recebe_o_novo_depois_do_antigo() {
        let c = "# C\n\n## [Não lançado]\n\n- #10 Antigo\n\n## [1.0.0]\n\n- x\n";
        let r = changelog_com(c, &[(20, "Novo".into())]);
        assert_eq!(
            r,
            "# C\n\n## [Não lançado]\n\n- #10 Antigo\n- #20 Novo\n\n## [1.0.0]\n\n- x\n"
        );
    }

    #[test]
    fn secao_vazia_colada_na_versao() {
        let r = changelog_com(
            "# C\n\n## [Não lançado]\n## [1.0.0]\n",
            &[(3, "Três".into())],
        );
        assert_eq!(r, "# C\n\n## [Não lançado]\n\n- #3 Três\n\n## [1.0.0]\n");
    }

    #[test]
    fn sem_versao_vai_para_o_fim() {
        let r = changelog_com("# C\n\nTexto.\n", &[(1, "Um".into())]);
        assert_eq!(r, "# C\n\nTexto.\n\n## [Não lançado]\n\n- #1 Um\n");
    }

    #[test]
    fn changelog_e_idempotente() {
        let um = changelog_com(CHANGELOG, &[(42, "Nova".into())]);
        assert_eq!(changelog_com(&um, &[(42, "Nova".into())]), um);
        assert_eq!(changelog_com(CHANGELOG, &[]), CHANGELOG);
        // Citar "#42 " no título de outro PR não conta como já registrado.
        let cita = changelog_com(CHANGELOG, &[(7, "corrige o #42 de novo".into())]);
        assert!(changelog_com(&cita, &[(42, "Nova".into())]).contains("- #42 Nova\n"));
    }

    #[test]
    fn titulo_com_acento_e_quebras_de_linha() {
        let r = changelog_com(CHANGELOG, &[(1, "á".repeat(65)), (5, "A\nB\r\nC".into())]);
        let l = r.lines().find(|l| l.starts_with("- #1 ")).unwrap();
        assert_eq!(l.strip_prefix("- #1 ").unwrap().chars().count(), 60);
        assert!(r.contains("- #5 A B C\n"));
    }

    #[test]
    fn trackrecord_junta_na_ordem_sem_repetir() {
        let r = juntar_trackrecord(
            "# T\n\n### antigo",
            &[
                (1, "### um\n".into()),
                (2, "  ".into()),
                (3, "### antigo".into()),
            ],
        );
        assert_eq!(r, "# T\n\n### antigo\n\n### um\n");
        assert_eq!(juntar_trackrecord(&r, &[(1, "### um".into())]), r);
    }

    #[test]
    fn ramo_e_titulo() {
        assert_eq!(
            ramo_do_carimbo("caf7c22abcde1234"),
            "zylos/carimbo/caf7c22abcde"
        );
        assert_eq!(ramo_do_carimbo("abc"), "zylos/carimbo/abc");
        assert!(e_carimbo("zylos/carimbo/abc"));
        assert!(!e_carimbo("zylos/docs/abc"));
        assert_eq!(titulo(&[1, 2]), "carimbo: registro e CHANGELOG de #1, #2");
    }
}
