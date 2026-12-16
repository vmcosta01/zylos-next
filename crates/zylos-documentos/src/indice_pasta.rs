//! F45.9: um `_index.md` por pasta, gerado do frontmatter das notas e nunca editado à mão.
//! `gerar` é puro, `aplicar` grava só os que mudaram e `conferir` lista os desatualizados (CI).

use std::path::{Path, PathBuf};

use crate::catalogo::{titulo, IGNORADAS};

pub const NOME: &str = "_index.md";
const CABECALHO: &str = "<!-- gerado por zylos-cli documentos indice: não edite à mão -->";

/// `title` e `description` do frontmatter (`---` no começo), sem aspas em volta.
fn campos_do_frontmatter(md: &str) -> (Option<String>, Option<String>) {
    let mut linhas = md.lines();
    if linhas.next().map(str::trim_end) != Some("---") {
        return (None, None);
    }
    let (mut title, mut description) = (None, None);
    for linha in linhas {
        if linha.trim() == "---" {
            return (title, description);
        }
        let Some((chave, valor)) = linha.split_once(':') else {
            continue;
        };
        let valor = valor.trim().trim_matches(['"', '\'']).to_string();
        match chave.trim() {
            "title" => title = Some(valor),
            "description" => description = Some(valor),
            _ => {}
        }
    }
    (None, None)
}

/// A linha do índice para uma nota.
fn linha_da_nota(nome: &str, md: &str) -> String {
    let (title, description) = campos_do_frontmatter(md);
    let rotulo = title
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| titulo(md, nome));
    let mut linha = format!("- [{rotulo}]({nome})");
    if let Some(d) = description.filter(|d| !d.is_empty()) {
        linha.push_str(&format!(" — {d}"));
    }
    if crate::links::e_stub(md) {
        linha.push_str(" (rascunho)");
    }
    linha
}

fn ignorada(nome: &str) -> bool {
    IGNORADAS.contains(&nome)
}

/// O índice de `pasta` (e o das subpastas, antes): `None` se ela não tem nota.
fn gerar_em(pasta: &Path, saida: &mut Vec<(PathBuf, String)>) -> Option<String> {
    let Ok(entradas) = std::fs::read_dir(pasta) else {
        return None;
    };
    let mut notas = Vec::new();
    let mut subpastas = Vec::new();
    for entrada in entradas.flatten() {
        let nome = entrada.file_name().to_string_lossy().into_owned();
        let caminho = entrada.path();
        if ignorada(&nome) || nome.starts_with('.') {
            continue;
        }
        if caminho.is_dir() {
            subpastas.push(nome);
        } else if nome.ends_with(".md") && nome != NOME {
            let md = std::fs::read_to_string(&caminho).unwrap_or_default();
            notas.push((nome, md));
        }
    }
    notas.sort();
    subpastas.sort();
    let mut com_indice = Vec::new();
    for sub in subpastas {
        if gerar_em(&pasta.join(&sub), saida).is_some() {
            com_indice.push(sub);
        }
    }
    if notas.is_empty() {
        return None;
    }
    let nome_da_pasta = pasta
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut texto = format!("{CABECALHO}\n\n# {nome_da_pasta}\n\n");
    for (nome, md) in &notas {
        texto.push_str(&linha_da_nota(nome, md));
        texto.push('\n');
    }
    for sub in com_indice {
        texto.push_str(&format!("- [{sub}/]({sub}/{NOME})\n"));
    }
    saida.push((pasta.join(NOME), texto.clone()));
    Some(texto)
}

/// Os `_index.md` de todas as pastas com nota, com o texto que eles devem ter.
pub fn gerar(raiz: &Path) -> Vec<(PathBuf, String)> {
    let mut saida = Vec::new();
    gerar_em(raiz, &mut saida);
    saida.sort();
    saida
}

/// Os índices que faltam ou que não batem com o gerado (inclusive os editados à mão).
pub fn conferir(raiz: &Path) -> Vec<PathBuf> {
    gerar(raiz)
        .into_iter()
        .filter(|(caminho, texto)| std::fs::read_to_string(caminho).ok().as_ref() != Some(texto))
        .map(|(caminho, _)| caminho)
        .collect()
}

/// Grava os índices desatualizados; devolve quantos gravou.
pub fn aplicar(raiz: &Path) -> std::io::Result<usize> {
    let mut gravados = 0;
    for (caminho, texto) in gerar(raiz) {
        if std::fs::read_to_string(&caminho).ok().as_ref() == Some(&texto) {
            continue;
        }
        std::fs::write(&caminho, texto)?;
        gravados += 1;
    }
    Ok(gravados)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn projeto() -> tempfile::TempDir {
        let d = tempfile::tempdir().expect("tempdir");
        let raiz = d.path().join("notas");
        std::fs::create_dir_all(raiz.join("sub")).expect("pastas");
        std::fs::write(
            raiz.join("b.md"),
            "---\ntitle: \"Nota B\"\ndescription: o que B diz\n---\n# Outro título\n",
        )
        .expect("b");
        std::fs::write(raiz.join("a.md"), "# Nota A\n\ntexto").expect("a");
        std::fs::write(raiz.join("sub/c.md"), "---\nstatus: stub\n---\n# C\n").expect("c");
        d
    }

    #[test]
    fn gera_notas_em_ordem_e_a_subpasta() {
        let d = projeto();
        let raiz = d.path().join("notas");
        let gerados = gerar(&raiz);
        assert_eq!(gerados.len(), 2);
        assert_eq!(
            gerados[0],
            (
                raiz.join(NOME),
                format!(
                    "{CABECALHO}\n\n# notas\n\n- [Nota A](a.md)\n- [Nota B](b.md) — o que B diz\n- [sub/](sub/_index.md)\n"
                )
            )
        );
        assert_eq!(
            gerados[1].1,
            format!("{CABECALHO}\n\n# sub\n\n- [C](c.md) (rascunho)\n")
        );
    }

    #[test]
    fn conferir_acusa_o_velho_e_aplicar_sobrescreve_edicao_manual() -> std::io::Result<()> {
        let d = projeto();
        let raiz = d.path().join("notas");
        assert_eq!(conferir(&raiz).len(), 2);
        assert_eq!(aplicar(&raiz)?, 2);
        assert_eq!(conferir(&raiz), Vec::<PathBuf>::new());

        std::fs::write(raiz.join(NOME), "editado à mão")?;
        assert_eq!(conferir(&raiz), vec![raiz.join(NOME)]);
        assert_eq!(aplicar(&raiz)?, 1);
        assert!(std::fs::read_to_string(raiz.join(NOME))?.contains("- [Nota A](a.md)"));
        Ok(())
    }
}
