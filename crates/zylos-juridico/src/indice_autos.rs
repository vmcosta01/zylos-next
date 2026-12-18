//! Índice dos autos página a página e busca de trecho com página e linha (F66.13).
use crate::autos::Peca;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Entrada {
    pub peca: String,
    pub tipo: &'static str,
    pub titulo: Option<String>,
    pub pagina: usize,
    pub linhas: usize,
    pub abertura: Vec<String>,
}

/// Aparada e cortada em 120 chars, contados por char.
fn linha_curtas(linha: &str) -> String {
    let ap = linha.trim();
    ap.chars().take(120).collect()
}

/// As 3 primeiras linhas não vazias da página.
fn abertura(texto: &str) -> Vec<String> {
    texto
        .lines()
        .filter(|l| !l.trim().is_empty())
        .take(3)
        .map(linha_curtas)
        .collect()
}

fn peca_da(pecas: &[Peca], pagina: usize) -> Option<&Peca> {
    pecas
        .iter()
        .find(|p| pagina >= p.pagina_inicio && pagina <= p.pagina_fim)
}

/// Uma entrada por página; página fora de peça tem peca "-" e tipo "outro".
pub fn indice(pecas: &[Peca], paginas: &[String]) -> Vec<Entrada> {
    paginas
        .iter()
        .enumerate()
        .map(|(i, texto)| {
            let pagina = i + 1; // páginas contam de 1
            let (peca, tipo, titulo) = match peca_da(pecas, pagina) {
                Some(p) => (p.id.clone(), p.tipo, p.titulo.clone()),
                None => ("-".to_string(), "outro", None),
            };
            Entrada {
                peca,
                tipo,
                titulo,
                pagina,
                linhas: texto.lines().count(),
                abertura: abertura(texto),
            }
        })
        .collect()
}

fn norm(s: &str) -> String {
    crate::normas::sem_acento(s)
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Um lugar dos autos onde o trecho apareceu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Local {
    pub pagina: usize,
    pub linha: usize,
    pub peca: String,
    pub texto: String,
}

/// Onde o trecho aparece, sem acento, sem caixa e com espaços compactados; acha dentro de uma
/// linha ou atravessando para a seguinte. Página e linha contam de 1.
pub fn achar(pecas: &[Peca], paginas: &[String], trecho: &str) -> Vec<Local> {
    // trecho normalizado vazio não casa nada
    let t = norm(trecho);
    let mut saida = Vec::new();
    if t.is_empty() {
        return saida;
    }
    for (i, pag) in paginas.iter().enumerate() {
        let pagina = i + 1;
        let peca = peca_da(pecas, pagina).map_or_else(|| "-".to_string(), |p| p.id.clone());
        let linhas: Vec<&str> = pag.split('\n').collect();
        for (j, linha) in linhas.iter().enumerate() {
            if norm(linha).contains(t.as_str()) {
                saida.push(Local {
                    pagina,
                    linha: j + 1,
                    peca: peca.clone(),
                    texto: linha.trim().to_string(),
                });
            } else if let Some(&prox) = linhas.get(j + 1) {
                // casa só se atravessa a linha seguinte e ela sozinha não contém
                let lp = norm(prox);
                if !lp.contains(t.as_str()) && norm(&format!("{linha} {prox}")).contains(t.as_str())
                {
                    saida.push(Local {
                        pagina,
                        linha: j + 1,
                        peca: peca.clone(),
                        texto: format!("{} {}", linha.trim(), prox.trim()),
                    });
                }
            }
        }
    }
    saida
}

#[cfg(test)]
mod testes {
    use super::*;
    // peça "peticao", número 1, cobrindo as páginas ini..=fim
    fn peca(id: &str, ini: usize, fim: usize) -> Peca {
        Peca {
            id: id.to_string(),
            tipo: "peticao",
            titulo: None,
            pagina_inicio: ini,
            pagina_fim: fim,
            numero: 1,
        }
    }
    #[test]
    fn indice_um_entry_por_pagina_com_peca_certa_e_traco_fora() {
        let pecas = vec![peca("p1", 2, 3)];
        let autos: Vec<String> = ["texto da pagina 1", "linha a\nlinha b", "pagina tres"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let saida = indice(&pecas, &autos);
        assert_eq!(saida.len(), 3);
        assert_eq!(saida[0].peca, "-");
        assert_eq!(saida[0].tipo, "outro");
        assert_eq!(saida[1].peca, "p1");
        assert_eq!(saida[1].pagina, 2);
        assert_eq!(saida[1].linhas, 2);
        assert_eq!(saida[2].peca, "p1");
    }
    #[test]
    fn abertura_pula_linhas_vazias_e_para_em_tres() {
        let autos = vec!["\n primeira \n\nsegunda\nterceira\nquarta".to_string()];
        let e = indice(&[], &autos);
        assert_eq!(
            e[0].abertura,
            vec![
                "primeira".to_string(),
                "segunda".to_string(),
                "terceira".to_string()
            ]
        );
        assert_eq!(indice(&[], &["a\n\nb".to_string()])[0].abertura.len(), 2);
    }
    #[test]
    fn achar_ignora_acento_caixa_e_espacos_repetedos() {
        let autos: Vec<String> = ["primeira pagina", "Cabeçalho\nNão   há PROVAS"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let achados = achar(&[], &autos, "não ha provas");
        assert_eq!(achados.len(), 1);
        assert_eq!(achados[0].pagina, 2);
        assert_eq!(achados[0].linha, 2);
    }
    #[test]
    fn trecho_partido_entre_linhas_acha_na_primeira() {
        let autos: Vec<String> = ["autos abertos\no réu\nconfessou o fato"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let achados = achar(&[], &autos, "o réu confessou");
        assert_eq!(achados.len(), 1);
        assert_eq!(achados[0].pagina, 1);
        assert_eq!(achados[0].linha, 2);
    }
}
