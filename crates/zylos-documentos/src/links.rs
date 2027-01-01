//! Links relativos quebrados em markdown (F45.5): o `cargo xtask links` do repositório e o
//! `zylos-cli documentos links` de qualquer pasta (projeto ICM) usam a mesma checagem.

use std::path::Path;

use crate::catalogo::arquivos_md;

/// Tira blocos de código (``` e ~~~) e código inline: link dentro de exemplo não é link.
pub fn sem_codigo(md: &str) -> String {
    let mut saida = String::with_capacity(md.len());
    // Cerca aberta: o caractere e o tamanho. Fecha com uma linha só da mesma cerca, de
    // tamanho igual ou maior (CommonMark), então ```` aceita ``` dentro.
    let mut cerca: Option<(char, usize)> = None;
    for linha in md.lines() {
        let t = linha.trim_start();
        let corrida = |c: char| t.chars().take_while(|&x| x == c).count();
        if let Some((c, n)) = cerca {
            if corrida(c) >= n && t.trim_start_matches(c).trim().is_empty() {
                cerca = None;
            }
            saida.push('\n');
            continue;
        }
        if let Some(c) = ['`', '~'].into_iter().find(|&c| corrida(c) >= 3) {
            cerca = Some((c, corrida(c)));
            saida.push('\n');
            continue;
        }
        let mut dentro = false;
        for ch in linha.chars() {
            if ch == '`' {
                dentro = !dentro;
            } else if !dentro {
                saida.push(ch);
            }
        }
        saida.push('\n');
    }
    saida
}

/// O destino sem o título: `a.md "título"` e `<meu arquivo.md> "título"`.
fn destino(bruto: &str) -> Option<String> {
    let bruto = bruto.trim();
    let dest = match bruto.strip_prefix('<').and_then(|r| r.split_once('>')) {
        Some((entre_sinais, _)) => entre_sinais,
        None => bruto.split_whitespace().next()?,
    };
    (!dest.is_empty()).then(|| dest.to_string())
}

/// Destinos dos links `[texto](destino)` e `[ref]: destino` de um markdown.
pub fn destinos(md: &str) -> Vec<String> {
    let texto = sem_codigo(md);
    let mut v = Vec::new();
    let b = texto.as_bytes();
    let mut i = 0;
    while i + 1 < b.len() {
        if b[i] == b']' && b[i + 1] == b'(' {
            let ini = i + 2;
            let mut fim = ini;
            let mut nivel = 0usize;
            // `[x](<meu (arquivo).md>)`: entre os sinais, o parêntese é do nome.
            let sinais = &texto[ini..];
            if sinais.starts_with('<') {
                let linha = sinais.lines().next().unwrap_or_default();
                fim += linha.find('>').unwrap_or(0);
            }
            while fim < b.len() && b[fim] != b'\n' {
                match b[fim] {
                    b'(' => nivel += 1,
                    b')' if nivel == 0 => break,
                    b')' => nivel -= 1,
                    _ => {}
                }
                fim += 1;
            }
            if fim < b.len() && b[fim] == b')' {
                v.extend(destino(&texto[ini..fim]));
            }
            i = fim.max(i + 1);
            continue;
        }
        i += 1;
    }
    for linha in texto.lines() {
        let t = linha.trim_start();
        if let Some(resto) = t.strip_prefix('[') {
            if let Some((rotulo, depois)) = resto.split_once("]:") {
                if !rotulo.is_empty() && !rotulo.starts_with('^') {
                    v.extend(destino(depois));
                }
            }
        }
    }
    v
}

pub fn externo(d: &str) -> bool {
    let d = d.to_ascii_lowercase();
    d.starts_with('#')
        || d.contains("://")
        || d.starts_with("mailto:")
        || d.starts_with("tel:")
        || d.starts_with("data:")
}

/// Decodifica `%XX` (espaços e acentos em nomes de arquivo).
pub fn decodificar(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Um link relativo que não leva a lugar nenhum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quebrado {
    pub arquivo: String,
    pub destino: String,
}

/// Nota de rascunho: frontmatter YAML no começo (`---` ... `---`) com `status: stub`
/// (sem diferenciar maiúsculas, com ou sem aspas). Fora do frontmatter é só texto.
pub fn e_stub(md: &str) -> bool {
    let mut linhas = md.lines();
    if linhas.next().map(str::trim_end) != Some("---") {
        return false;
    }
    // Só vale o frontmatter fechado: `---` aberto sem fim não é frontmatter.
    let mut stub = false;
    for linha in linhas {
        let linha = linha.trim();
        if linha == "---" {
            return stub;
        }
        let Some((chave, valor)) = linha.split_once(':') else {
            continue;
        };
        if chave.trim().eq_ignore_ascii_case("status") {
            let valor = valor.trim().trim_matches(['"', '\'']);
            stub = valor.eq_ignore_ascii_case("stub");
        }
    }
    false
}

/// Um caminho citado fora de link markdown, com a posição em bytes dentro do texto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Referencia {
    pub inicio: usize,
    pub fim: usize,
    pub valor: String,
}

/// As linhas do frontmatter; vazio se o `---` do começo não fecha.
fn linhas_do_frontmatter(md: &str) -> Vec<&str> {
    let mut linhas = md.lines();
    if linhas.next().map(str::trim_end) != Some("---") {
        return Vec::new();
    }
    let mut dentro = Vec::new();
    for linha in linhas {
        if linha.trim_end() == "---" {
            return dentro;
        }
        dentro.push(linha);
    }
    Vec::new()
}

/// As referências que não são link: `consumes`/`produces` do frontmatter e, num `CONTEXT.md`,
/// os itens de `## Entradas` e `## Saídas`.
pub(crate) fn referencias(rel: &str, md: &str) -> Vec<Referencia> {
    let mut brutas: Vec<&str> = Vec::new();
    let mut no_bloco = false;
    for linha in linhas_do_frontmatter(md) {
        let valor = ["consumes:", "produces:"]
            .iter()
            .find_map(|chave| linha.strip_prefix(chave));
        if let Some(valor) = valor {
            let valor = valor.trim();
            no_bloco = valor.is_empty();
            brutas.extend(valor.trim_matches(['[', ']']).split(','));
            continue;
        }
        match linha.trim_start().strip_prefix("- ") {
            Some(item) if no_bloco => brutas.push(item),
            // Linha em branco não fecha a lista no YAML.
            _ if linha.trim().is_empty() => {}
            _ => no_bloco = false,
        }
    }
    if rel.rsplit('/').next() == Some("CONTEXT.md") {
        let mut na_secao = false;
        for linha in md.lines() {
            if linha.starts_with('#') {
                na_secao = linha.strip_prefix("## ").is_some_and(|t| {
                    matches!(
                        t.trim().to_lowercase().as_str(),
                        "entradas" | "saídas" | "saidas"
                    )
                });
                continue;
            }
            let linha = linha.trim();
            let item = linha
                .strip_prefix("- ")
                .or_else(|| linha.strip_prefix("* "));
            brutas.extend(item.filter(|_| na_secao));
        }
    }
    brutas
        .into_iter()
        .map(|b| b.trim().trim_matches(['`', '"', '\'']))
        .filter(|v| !v.is_empty())
        .map(|v| {
            // `v` é sempre um pedaço de `md`: a diferença dos endereços é a posição.
            let inicio = v.as_ptr() as usize - md.as_ptr() as usize;
            Referencia {
                inicio,
                fim: inicio + v.len(),
                valor: v.to_string(),
            }
        })
        .collect()
}

/// Os itens `- caminho` da seção `## Entradas` de um contrato de etapa (`CONTEXT.md`).
fn entradas_do_contrato(md: &str) -> Vec<String> {
    let mut na_secao = false;
    let mut entradas = Vec::new();
    for linha in md.lines() {
        // Qualquer título (inclusive `###`) fecha a seção; só `## Entradas` abre.
        if linha.starts_with('#') {
            let titulo = linha.strip_prefix("## ").map(str::trim);
            na_secao = titulo.is_some_and(|t| t.eq_ignore_ascii_case("entradas"));
            continue;
        }
        let linha = linha.trim();
        let item = linha
            .strip_prefix("- ")
            .or_else(|| linha.strip_prefix("* "));
        if let (true, Some(item)) = (na_secao, item) {
            entradas.push(item.trim().trim_matches('`').to_string());
        }
    }
    entradas
}

/// O resultado de conferir uma pasta de markdown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relatorio {
    pub quebrados: Vec<Quebrado>,
    /// Notas em rascunho (`status: stub`), relativas à raiz: os links delas não contam.
    pub stubs: Vec<String>,
    pub arquivos: usize,
}

/// Confere links relativos de todos os `.md` e as entradas dos contratos de etapa.
pub fn conferir(raiz: &Path) -> Relatorio {
    let arquivos = arquivos_md(raiz);
    let mut relatorio = Relatorio {
        quebrados: Vec::new(),
        stubs: Vec::new(),
        arquivos: arquivos.len(),
    };
    for rel in arquivos {
        let caminho = raiz.join(&rel);
        let Ok(md) = std::fs::read_to_string(&caminho) else {
            continue;
        };
        if e_stub(&md) {
            relatorio.stubs.push(rel);
            continue;
        }
        let pasta = caminho.parent().map(Path::to_path_buf).unwrap_or_default();
        let mut quebrado = |destino: String| {
            relatorio.quebrados.push(Quebrado {
                arquivo: rel.clone(),
                destino,
            })
        };
        for d in destinos(&md) {
            if externo(&d) {
                continue;
            }
            let sem_ancora = d.split(['#', '?']).next().unwrap_or("");
            if sem_ancora.is_empty() {
                continue;
            }
            let alvo = decodificar(sem_ancora);
            let alvo = if let Some(abs) = alvo.strip_prefix('/') {
                raiz.join(abs)
            } else {
                pasta.join(alvo)
            };
            if !alvo.exists() {
                quebrado(d);
            }
        }
        if caminho.file_name().is_some_and(|n| n == "CONTEXT.md") {
            for entrada in entradas_do_contrato(&md) {
                if !pasta.join(&entrada).exists() {
                    quebrado(entrada);
                }
            }
        }
    }
    relatorio
}

/// Links relativos quebrados em todos os `.md` do repositório.
pub fn quebrados(raiz: &Path) -> Vec<Quebrado> {
    conferir(raiz).quebrados
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn acha_links_inline_e_de_referencia() {
        let md = "Veja [a](PRD.md) e [b](docs/x.md#sec \"t\").\n\n[ref]: ../y.md\n";
        assert_eq!(destinos(md), vec!["PRD.md", "docs/x.md#sec", "../y.md"]);
    }

    #[test]
    fn linha_em_branco_nao_fecha_a_lista_do_frontmatter() {
        let md = "---\nconsumes:\n\n  - a.md\n\n  - b.md\ntitulo:\n  - fora.md\n---\n";
        let achadas: Vec<String> = referencias("x.md", md)
            .into_iter()
            .map(|r| r.valor)
            .collect();
        assert_eq!(achadas, ["a.md", "b.md"]);
    }

    #[test]
    fn ignora_codigo() {
        let md = "```\n[a](nao.md)\n```\nTexto `[b](nem.md)` e [c](sim.md)\n";
        assert_eq!(destinos(md), vec!["sim.md"]);
    }

    #[test]
    fn cerca_com_linguagem_e_cerca_longa() {
        let md = "```rust\n[a](nao.md)\n```\n````md\n```\n[b](nem.md)\n```\n````\n[c](sim.md)\n";
        assert_eq!(destinos(md), vec!["sim.md"]);
    }

    #[test]
    fn parenteses_no_destino() {
        assert_eq!(destinos("[a](x_(1).md)"), vec!["x_(1).md"]);
    }

    #[test]
    fn destino_entre_sinais_pode_ter_espaco() {
        let md =
            "[a](<meu arquivo.md>) [b](<x (1.md> \"t\") [c](<b.md>)\n[r]: <outro nome.md> 't'\n";
        assert_eq!(
            destinos(md),
            ["meu arquivo.md", "x (1.md", "b.md", "outro nome.md"]
        );
    }

    #[test]
    fn externos_ficam_de_fora() {
        assert!(externo("https://x.y"));
        assert!(externo("#sec"));
        assert!(externo("mailto:a@b"));
        assert!(!externo("docs/a.md"));
    }

    #[test]
    fn detecta_link_quebrado() {
        let d = tempfile::tempdir().expect("tempdir");
        std::fs::write(
            d.path().join("a.md"),
            "[ok](b.md) [ruim](nada.md) [x](b.md#s)",
        )
        .expect("a");
        std::fs::write(d.path().join("b.md"), "# B").expect("b");
        let q = quebrados(d.path());
        assert_eq!(
            q,
            vec![Quebrado {
                arquivo: "a.md".into(),
                destino: "nada.md".into()
            }]
        );
    }

    #[test]
    fn stub_so_no_frontmatter() {
        assert!(e_stub("---\nstatus: stub\n---\n# A"));
        assert!(e_stub("---\ntitulo: x\nStatus: \"STUB\"\n---\n"));
        assert!(!e_stub("---\nstatus: pronto\n---\n"));
        assert!(!e_stub("# A\n\nstatus: stub\n"));
        assert!(!e_stub("---\ntitulo: x\n---\nstatus: stub\n"));
        assert!(!e_stub("---\nstatus: stub\n# sem fechar o frontmatter\n"));
    }

    #[test]
    fn stub_nao_conta_quebrado_e_link_para_ele_vale() {
        let d = tempfile::tempdir().expect("tempdir");
        std::fs::write(d.path().join("a.md"), "[r](rascunho.md)").expect("a");
        std::fs::write(
            d.path().join("rascunho.md"),
            "---\nstatus: 'stub'\n---\n[ainda](nada.md)",
        )
        .expect("rascunho");
        let r = conferir(d.path());
        assert_eq!(r.quebrados, vec![]);
        assert_eq!(r.stubs, vec!["rascunho.md".to_string()]);
        assert_eq!(r.arquivos, 2);
    }

    #[test]
    fn entrada_de_contrato_inexistente_e_quebrada() {
        let d = tempfile::tempdir().expect("tempdir");
        let etapa = d.path().join("etapas/02");
        std::fs::create_dir_all(&etapa).expect("pasta");
        std::fs::write(d.path().join("etapas/notas.md"), "# N").expect("notas");
        std::fs::write(
            etapa.join("CONTEXT.md"),
            "## Entradas\n- ../notas.md\n- `../01/falta.md`\n### Observações\n- nem conta\n\n## Processo\n- ../nem_conta.md\n",
        )
        .expect("contrato");
        assert_eq!(
            quebrados(d.path()),
            vec![Quebrado {
                arquivo: "etapas/02/CONTEXT.md".into(),
                destino: "../01/falta.md".into()
            }]
        );
    }
}
