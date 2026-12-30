//! Põe cada tabela, figura e equação num bloco marcado, junto da legenda (34.7). O texto
//! guardado no índice leva as marcas: cortar de novo não perde nada.

use crate::pdf_xml::junto;
use crate::tabela::e_tabela;

#[derive(Debug, Clone, Default)]
pub struct Figura {
    pub mime: String,
    pub bytes: Vec<u8>,
    /// Texto alternativo do arquivo.
    pub alternativo: String,
    /// Lido pelo OCR.
    pub lido: String,
    /// Nome do modelo e o que ele disse.
    pub descrita: Option<(String, String)>,
}

pub const FIGURA: &str = "[Figura]";
pub const TABELA: &str = "[Tabela]";
pub const EQUACAO: &str = "[Equação]";

/// Do que uma legenda fala.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Legenda {
    Tabela,
    Figura,
}

/// Vaga de figura: `\u{FFFC}N\u{FFFC}`.
pub fn vaga(n: usize) -> String {
    format!("\u{FFFC}{n}\u{FFFC}")
}

/// O parágrafo é a legenda de quê? "Tabela 3: Prazos" é; "Tabela 3 mostra que" não.
pub fn legenda(paragrafo: &str) -> Option<Legenda> {
    let t = sem_enfeite(paragrafo.trim());
    if t.contains('\n') || t.chars().count() > 300 {
        return None;
    }
    let (nome, resto) = t.split_once(' ')?;
    let tipo = match nome.trim_end_matches('.').to_lowercase().as_str() {
        "tabela" | "quadro" | "table" => Legenda::Tabela,
        "figura" | "fig" | "figure" | "gráfico" | "imagem" | "foto" | "fotografia"
        | "ilustração" | "diagrama" | "fluxograma" | "mapa" => Legenda::Figura,
        _ => return None,
    };
    let resto = resto.trim_start();
    let fim = resto
        .find(|c: char| !c.is_alphanumeric())
        .unwrap_or(resto.len());
    let (numero, depois) = resto.split_at(fim);
    let algarismos = numero.chars().all(|c| c.is_ascii_digit());
    let romano = numero.chars().all(|c| "IVXLCDM".contains(c));
    let vale = !numero.is_empty() && (algarismos || romano || numero.chars().count() == 1);
    // "Figura 2.1: Planta" também numera.
    let depois = depois
        .trim_start_matches(|c: char| c == '.' || c.is_ascii_digit())
        .trim_start();
    let separado = depois.starts_with([':', '-', '–', '—', ')']);
    let ponto = resto[fim..].starts_with(". ");
    (vale && (depois.is_empty() || separado || ponto)).then_some(tipo)
}

fn sem_enfeite(t: &str) -> &str {
    t.trim_start_matches(['#', '*', ' '])
}

/// Transforma tabelas, figuras e equações em blocos marcados; o resto sai igual.
pub fn marcar(texto: &str, figuras: &[Figura]) -> String {
    let paginas: Vec<String> = texto
        .split('\x0c')
        .map(|p| marcar_pagina(p, figuras))
        .collect();
    paginas.join("\x0c")
}

/// O que um parágrafo é, antes de juntar as legendas.
enum Tipo {
    Comum,
    Legenda(Legenda),
    Tabela,
    Equacao,
    Figura(usize),
}

fn marcar_pagina(pagina: &str, figuras: &[Figura]) -> String {
    let blocos = blocos(pagina);
    if blocos.iter().all(|(t, _)| matches!(t, Tipo::Comum)) {
        return pagina.to_string();
    }
    let mut livre = vec![true; blocos.len()];
    let mut legendas: Vec<Option<String>> = vec![None; blocos.len()];
    for (i, (tipo, _)) in blocos.iter().enumerate() {
        // A legenda da tabela costuma vir em cima; a da figura, embaixo.
        let (quer, lados) = match tipo {
            Tipo::Tabela => (Legenda::Tabela, [i.checked_sub(1), Some(i + 1)]),
            Tipo::Figura(_) => (Legenda::Figura, [Some(i + 1), i.checked_sub(1)]),
            _ => continue,
        };
        let achada = lados.into_iter().flatten().find(|&j| {
            livre.get(j) == Some(&true) && matches!(&blocos[j].0, Tipo::Legenda(l) if *l == quer)
        });
        if let Some(j) = achada {
            livre[j] = false;
            legendas[i] = Some(sem_enfeite(&blocos[j].1).to_string());
        }
    }
    let mut out: Vec<String> = Vec::new();
    for (i, (tipo, texto)) in blocos.iter().enumerate() {
        let l = legendas[i].as_deref().unwrap_or_default();
        match tipo {
            _ if !livre[i] => {}
            Tipo::Comum | Tipo::Legenda(Legenda::Tabela) => out.push(texto.clone()),
            // Gráfico desenhado no PDF não tem imagem: fica a legenda.
            Tipo::Legenda(Legenda::Figura) => {
                out.push(format!("{FIGURA} {}", sem_enfeite(texto)));
            }
            Tipo::Tabela => {
                let marca = format!("{TABELA} {l}");
                out.push(format!("{}\n{}", marca.trim_end(), em_markdown(texto)));
            }
            Tipo::Equacao => out.push(format!("{EQUACAO} {}", texto.trim())),
            Tipo::Figura(n) => out.extend(figuras.get(*n).and_then(|f| bloco_figura(f, l))),
        }
    }
    out.join("\n\n")
}

/// A tabela do Word chega como `a | b` por linha: ganha as barras e o traço do cabeçalho, para o
/// corte repetir o cabeçalho em cada parte.
fn em_markdown(tabela: &str) -> String {
    if e_tabela(tabela) {
        return tabela.to_string();
    }
    let fileiras: Vec<Vec<&str>> = tabela
        .lines()
        .map(|l| l.split(" | ").map(str::trim).collect())
        .collect();
    let colunas = fileiras.iter().map(Vec::len).max().unwrap_or_default();
    let mut out = Vec::with_capacity(fileiras.len() + 1);
    for mut f in fileiras {
        f.resize(colunas, "");
        out.push(format!("| {} |", f.join(" | ")));
        if out.len() == 1 {
            out.push(format!("|{}", "---|".repeat(colunas)));
        }
    }
    out.join("\n")
}

/// Os parágrafos da página; as vagas saem do meio do texto e vêm logo depois dele.
fn blocos(pagina: &str) -> Vec<(Tipo, String)> {
    let mut out = Vec::new();
    let mut atual = String::new();
    let mut em_cerca = false;
    for linha in pagina.lines().chain([""]) {
        let cerca = linha.trim_start().starts_with("```");
        if linha.trim().is_empty() && !em_cerca {
            classificar(std::mem::take(&mut atual), &mut out);
            continue;
        }
        em_cerca ^= cerca;
        if !atual.is_empty() {
            atual.push('\n');
        }
        atual.push_str(linha);
    }
    // Cerca que ninguém fechou.
    classificar(atual, &mut out);
    out
}

fn classificar(bloco: String, out: &mut Vec<(Tipo, String)>) {
    if bloco.contains("```") {
        out.push((Tipo::Comum, bloco));
        return;
    }
    // Pares de U+FFFC cercam o número da figura: as partes ímpares são vagas.
    let partes: Vec<&str> = bloco.split('\u{FFFC}').collect();
    let texto = if partes.len() == 1 {
        bloco.trim_end().to_string()
    } else {
        let t: Vec<&str> = partes.iter().step_by(2).map(|p| p.trim()).collect();
        t.join(" ").trim().to_string()
    };
    let linhas = || texto.lines();
    let tipo = if e_tabela(&texto) || (linhas().count() > 1 && linhas().all(|l| l.contains(" | ")))
    {
        Tipo::Tabela
    } else if texto.len() > 4 && texto.starts_with("$$") && texto.ends_with("$$") {
        Tipo::Equacao
    } else {
        legenda(&texto).map_or(Tipo::Comum, Tipo::Legenda)
    };
    // Legenda no mesmo parágrafo da imagem: a imagem vem antes, para as duas se acharem.
    let vagas = partes.iter().skip(1).step_by(2);
    let vagas = vagas.filter_map(|n| Some((Tipo::Figura(n.parse().ok()?), String::new())));
    if texto.trim_matches(['|', ' ', '\n']).is_empty() {
        out.extend(vagas);
    } else if matches!(tipo, Tipo::Legenda(Legenda::Figura)) {
        out.extend(vagas);
        out.push((tipo, texto));
    } else {
        out.push((tipo, texto));
        out.extend(vagas);
    }
}

/// `None` quando não há nada a dizer da figura.
fn bloco_figura(figura: &Figura, legenda: &str) -> Option<String> {
    let mut linhas = vec![format!("{FIGURA} {legenda}").trim_end().to_string()];
    let mut dizer = |quem: &str, texto: &str| {
        let texto = junto(texto);
        if !texto.is_empty() && !legenda.contains(&texto) {
            linhas.push(format!("{quem}: {texto}"));
        }
    };
    dizer(
        "Descrição no documento",
        &alternativo_util(&figura.alternativo),
    );
    dizer("Texto lido na imagem", &figura.lido);
    if let Some((nome, texto)) = &figura.descrita {
        dizer(&format!("Descrição feita por {nome}"), texto);
    }
    (linhas.len() > 1 || !legenda.is_empty()).then(|| linhas.join("\n"))
}

/// O texto alternativo sem o que o Word põe sozinho; vazio se é só um nome.
fn alternativo_util(t: &str) -> String {
    let t = junto(t)
        .replace("Descrição gerada automaticamente", "")
        .replace("Description automatically generated", "");
    let t = t.trim();
    let baixo = t.to_lowercase();
    let arquivo = [
        ".png", ".jpg", ".jpeg", ".gif", ".bmp", ".emf", ".wmf", ".tif", ".tiff",
    ];
    let numerada = baixo.split_once(' ').is_some_and(|(nome, n)| {
        ["imagem", "picture", "image"].contains(&nome) && n.chars().all(|c| c.is_ascii_digit())
    });
    if numerada || arquivo.iter().any(|a| baixo.ends_with(a)) {
        return String::new();
    }
    t.to_string()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn figura(alternativo: &str, lido: &str) -> Figura {
        Figura {
            mime: "image/png".to_string(),
            bytes: vec![1, 2, 3],
            alternativo: alternativo.to_string(),
            lido: lido.to_string(),
            descrita: None,
        }
    }

    #[test]
    fn tabela_com_legenda_em_cima() {
        let texto = "Tabela 1: Prazos\n\nA | B\n--- | ---\n1 | 2";
        let saida = marcar(texto, &[]);
        assert_eq!(saida, "[Tabela] Tabela 1: Prazos\nA | B\n--- | ---\n1 | 2");
    }

    #[test]
    fn figura_com_legenda_em_baixo() {
        let texto = format!("{}\n\nFigura 2: Planta do prédio", vaga(0));
        let f = figura("Corte do 2º andar", "Texto lido");
        let saida = marcar(&texto, &[f]);
        assert_eq!(
            saida,
            "[Figura] Figura 2: Planta do prédio\nDescrição no documento: Corte do 2º andar\nTexto lido na imagem: Texto lido"
        );
    }

    #[test]
    fn vaga_no_meio_da_frase() {
        let texto = format!("Antes {} depois", vaga(0));
        assert_eq!(marcar(&texto, &[figura("Imagem 3", "")]), "Antes depois");
        let com = marcar(&texto, &[figura("", "SAÍDA")]);
        assert_eq!(com, "Antes depois\n\n[Figura]\nTexto lido na imagem: SAÍDA");
    }

    #[test]
    fn tabela_3_mostra_que_intocado() {
        let texto = "Tabela 3 mostra que os prazos mudaram.";
        assert_eq!(marcar(texto, &[]), texto);
        for sim in [
            "Figura 2.1 – Planta",
            "FIG. 3",
            "Quadro IV: Custos",
            "# Tabela 1. Prazos",
            "Table 4: Results",
            "Figure 2: (left) Attention",
        ] {
            assert!(legenda(sim).is_some(), "{sim}");
        }
        for nao in [
            "Figura do contrato",
            "Mapa mental: ideias",
            "Tabela 3, abaixo",
        ] {
            assert!(legenda(nao).is_none(), "{nao}");
        }
    }

    #[test]
    fn texto_comum_identico() {
        let texto = "Primeiro parágrafo.\n\nSegundo parágrafo.\n\nTerceiro.";
        assert_eq!(marcar(texto, &[]), texto);
    }

    #[test]
    fn paginas_mantidas() {
        let texto = "Página um.\n\nTabela 1: X\n\nA | B\n--- | ---\n1 | 2\x0cPágina dois.";
        let saida = marcar(texto, &[]);
        assert_eq!(
            saida,
            "Página um.\n\n[Tabela] Tabela 1: X\nA | B\n--- | ---\n1 | 2\x0cPágina dois."
        );
    }
}
