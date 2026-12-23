//! Números automáticos das cláusulas, como o Word mostra (F83.1).

use crate::xml::Elemento;
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Debug, Clone)]
pub(crate) struct Nivel {
    pub inicio: u32,
    pub formato: String,
    pub texto: String,
    pub legal: bool,
    pub reinicia: Option<usize>,
    pub estilo: Option<String>,
}

pub(crate) const NIVEIS: usize = 9;

#[derive(Debug, Clone)]
pub(crate) struct Lista {
    pub abstrata: String,
    pub niveis: BTreeMap<usize, Nivel>,
    pub inicios: BTreeMap<usize, u32>,
}

#[derive(Debug, Clone, Default)]
pub struct Numeracao {
    pub(crate) listas: HashMap<String, Lista>,
    estilos: HashMap<String, Estilo>,
    padrao: Option<String>,
}

#[derive(Debug, Clone)]
struct Estilo {
    base: Option<String>,
    num: Option<String>,
    nivel: Option<usize>,
    titulo: Option<usize>,
}

impl Numeracao {
    /// Lê as definições de numeração e os estilos de parágrafo.
    pub fn ler(numbering: Option<&Elemento>, styles: Option<&Elemento>) -> Self {
        let mut numeracao = Numeracao::default();
        if let Some(styles) = styles {
            numeracao.ler_estilos(styles);
        }
        if let Some(numbering) = numbering {
            numeracao.ler_numbering(numbering);
        }
        numeracao
    }

    /// A lista (numId) e o nível de um parágrafo, a partir do seu pPr.
    pub fn lista_de(&self, ppr: Option<&Elemento>) -> Option<(String, usize)> {
        let direto = ppr.and_then(|p| p.filho("w:numPr"));
        let nivel_direto = direto.and_then(|n| numero(n, "w:ilvl"));
        let cadeia = self.cadeia_estilo(ppr);
        let num_direto = direto.and_then(|n| valor(n, "w:numId"));
        let (num, nivel) = match num_direto {
            Some(num) => (num, nivel_direto.unwrap_or(0)),
            None => {
                let estilos: Vec<&Estilo> = cadeia
                    .iter()
                    .filter_map(|id| self.estilos.get(id))
                    .collect();
                let num = estilos.iter().find_map(|e| e.num.clone())?;
                let nivel = nivel_direto
                    .or_else(|| estilos.iter().find_map(|e| e.nivel))
                    .unwrap_or_else(|| self.nivel_por_estilo(&num, &cadeia));
                (num, nivel)
            }
        };
        // numId "0" é o jeito do Word de dizer "sem número".
        if num == "0" || !self.listas.contains_key(&num) {
            return None;
        }
        Some((num, nivel.min(NIVEIS - 1)))
    }

    /// O nível de título (1 a 9) de um parágrafo, a partir do seu pPr.
    pub fn titulo_de(&self, ppr: Option<&Elemento>) -> Option<usize> {
        if let Some(n) = ppr.and_then(|p| numero(p, "w:outlineLvl")) {
            return (n <= 8).then_some(n + 1);
        }
        self.cadeia_estilo(ppr)
            .iter()
            .find_map(|id| match self.estilos.get(id) {
                Some(estilo) => estilo.titulo,
                None => titulo_do_nome(id),
            })
    }

    fn ler_estilos(&mut self, styles: &Elemento) {
        for elemento in styles.elementos() {
            if elemento.nome != "w:style" {
                continue;
            }
            if elemento.attr("w:type").as_deref() != Some("paragraph") {
                continue;
            }
            let id = match elemento.attr("w:styleId") {
                Some(id) => id,
                None => continue,
            };
            let nome = elemento
                .filho("w:name")
                .and_then(|n| n.attr("w:val"))
                .unwrap_or_default();
            let base = elemento.filho("w:basedOn").and_then(|b| b.attr("w:val"));
            let ppr = elemento.filho("w:pPr");
            let numpr = ppr.and_then(|p| p.filho("w:numPr"));
            let num = numpr.and_then(|n| valor(n, "w:numId"));
            let nivel = numpr.and_then(|n| numero(n, "w:ilvl"));
            let titulo = ppr
                .and_then(|p| numero(p, "w:outlineLvl"))
                .filter(|n| *n <= 8)
                .map(|n| n + 1)
                .or_else(|| titulo_do_nome(&nome));
            if matches!(
                elemento.attr("w:default").as_deref(),
                Some("1" | "true" | "on")
            ) {
                self.padrao = Some(id.clone());
            }
            self.estilos.insert(
                id,
                Estilo {
                    base,
                    num,
                    nivel,
                    titulo,
                },
            );
        }
    }

    fn ler_numbering(&mut self, numbering: &Elemento) {
        for elemento in numbering.elementos() {
            if elemento.nome != "w:num" {
                continue;
            }
            let numid = match elemento.attr("w:numId") {
                Some(id) => id,
                None => continue,
            };
            let abstrata = match elemento
                .filho("w:abstractNumId")
                .and_then(|a| a.attr("w:val"))
            {
                Some(a) => a,
                None => continue,
            };
            let mut niveis = niveis_de(numbering, &abstrata);
            let mut inicios = BTreeMap::new();
            for sobreposicao in elemento.elementos() {
                if sobreposicao.nome != "w:lvlOverride" {
                    continue;
                }
                let ilvl = match sobreposicao
                    .attr("w:ilvl")
                    .and_then(|v| v.parse::<usize>().ok())
                {
                    Some(i) => i,
                    None => continue,
                };
                if let Some(inicio) = sobreposicao
                    .filho("w:startOverride")
                    .and_then(|s| s.attr("w:val"))
                    .and_then(|v| v.parse::<u32>().ok())
                {
                    inicios.insert(ilvl, inicio);
                }
                if let Some(lvl) = sobreposicao.filho("w:lvl") {
                    if let Some((_, nivel)) = ler_nivel(lvl) {
                        niveis.insert(ilvl, nivel);
                    }
                }
            }
            self.listas.insert(
                numid,
                Lista {
                    abstrata,
                    niveis,
                    inicios,
                },
            );
        }
    }

    fn cadeia_estilo(&self, ppr: Option<&Elemento>) -> Vec<String> {
        let mut cadeia = Vec::new();
        let mut atual = ppr.and_then(|p| valor(p, "w:pStyle"));
        if atual.is_none() {
            atual = self.padrao.clone();
        }
        let mut passos = 0;
        while let Some(id) = atual {
            if passos >= 20 || cadeia.contains(&id) {
                break;
            }
            passos += 1;
            cadeia.push(id.clone());
            atual = self.estilos.get(&id).and_then(|e| e.base.clone());
        }
        cadeia
    }

    fn nivel_por_estilo(&self, numid: &str, cadeia: &[String]) -> usize {
        if let Some(lista) = self.listas.get(numid) {
            for (ilvl, nivel) in &lista.niveis {
                if let Some(estilo) = &nivel.estilo {
                    if cadeia.contains(estilo) {
                        return *ilvl;
                    }
                }
            }
        }
        0
    }
}

fn ligado(elemento: &Elemento) -> bool {
    match elemento.attr("w:val") {
        None => true,
        Some(v) => !matches!(v.as_str(), "0" | "false" | "off"),
    }
}

fn titulo_do_nome(nome: &str) -> Option<usize> {
    let minusculo = nome.to_lowercase();
    if minusculo == "title" || minusculo == "título" {
        return Some(1);
    }
    for prefixo in ["heading", "título", "titulo", "ttulo"] {
        if let Some(resto) = minusculo.strip_prefix(prefixo) {
            if let Ok(n) = resto.trim().parse::<usize>() {
                if (1..=9).contains(&n) {
                    return Some(n);
                }
            }
        }
    }
    None
}

fn ler_nivel(elemento: &Elemento) -> Option<(usize, Nivel)> {
    let ilvl = elemento
        .attr("w:ilvl")
        .and_then(|v| v.parse::<usize>().ok())?;
    let inicio = elemento
        .filho("w:start")
        .and_then(|s| s.attr("w:val"))
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(1);
    let formato = elemento
        .filho("w:numFmt")
        .and_then(|f| f.attr("w:val"))
        .unwrap_or_else(|| "decimal".to_string());
    let texto = elemento
        .filho("w:lvlText")
        .and_then(|t| t.attr("w:val"))
        .unwrap_or_default();
    let legal = elemento.filho("w:isLgl").map(ligado).unwrap_or(false);
    let reinicia = elemento
        .filho("w:lvlRestart")
        .and_then(|r| r.attr("w:val"))
        .and_then(|v| v.parse::<usize>().ok());
    let estilo = elemento.filho("w:pStyle").and_then(|p| p.attr("w:val"));
    Some((
        ilvl,
        Nivel {
            inicio,
            formato,
            texto,
            legal,
            reinicia,
            estilo,
        },
    ))
}

/// Os níveis da abstrata ou, se ela só aponta para um estilo de lista, os da abstrata desse estilo.
fn niveis_de(numbering: &Elemento, id: &str) -> BTreeMap<usize, Nivel> {
    let abstratas = || numbering.elementos().filter(|e| e.nome == "w:abstractNum");
    let Some(propria) = abstratas().find(|e| e.attr("w:abstractNumId").as_deref() == Some(id))
    else {
        return BTreeMap::new();
    };
    let alvo = valor(propria, "w:numStyleLink")
        .and_then(|l| abstratas().find(|e| valor(e, "w:styleLink").as_ref() == Some(&l)))
        .unwrap_or(propria);
    alvo.elementos()
        .filter(|e| e.nome == "w:lvl")
        .filter_map(ler_nivel)
        .collect()
}

/// O `w:val` do filho `nome`.
fn valor(e: &Elemento, nome: &str) -> Option<String> {
    e.filho(nome)?.attr("w:val")
}

fn numero(e: &Elemento, nome: &str) -> Option<usize> {
    valor(e, nome)?.parse().ok()
}

/// As contagens de um documento, na ordem em que as cláusulas aparecem.
#[derive(Debug, Clone, Default)]
pub struct Contador {
    contas: HashMap<String, BTreeMap<usize, u32>>,
    usadas: HashSet<String>,
}
impl Contador {
    /// O número do próximo parágrafo da lista `num` no `nivel`, como o Word escreve.
    pub fn proximo(&mut self, n: &Numeracao, num: &str, nivel: usize) -> Option<String> {
        let lista = n.listas.get(num)?;
        let atual = lista.niveis.get(&nivel)?;
        let contas = self.contas.entry(lista.abstrata.clone()).or_default();
        if self.usadas.insert(num.to_string()) {
            for i in lista.inicios.keys() {
                contas.remove(i);
            }
        }
        let inicio = |i: usize| {
            let do_nivel = lista.niveis.get(&i).map_or(1, |v| v.inicio);
            lista.inicios.get(&i).copied().unwrap_or(do_nivel)
        };
        let valor = match contas.get(&nivel) {
            Some(x) => x.saturating_add(1),
            None => inicio(nivel),
        };
        contas.insert(nivel, valor);
        // Os níveis de dentro recomeçam, salvo os que o documento manda continuar.
        contas.retain(|i, _| {
            let reinicia = lista.niveis.get(i).and_then(|v| v.reinicia);
            *i <= nivel || reinicia.is_some_and(|r| r == 0 || nivel >= r)
        });
        for i in 0..nivel {
            contas.entry(i).or_insert_with(|| inicio(i));
        }
        if atual.formato == "bullet" {
            return Some("•".to_string());
        }
        let mut texto = atual.texto.clone();
        for i in 0..=nivel {
            let formato = match lista.niveis.get(&i) {
                Some(v) if !atual.legal => v.formato.as_str(),
                _ => "decimal",
            };
            let valor = contas.get(&i).copied().unwrap_or(1);
            texto = texto.replace(&format!("%{}", i + 1), &formatar(valor, formato));
        }
        let texto = texto.trim();
        (!texto.is_empty()).then(|| texto.to_string())
    }
}

fn formatar(n: u32, formato: &str) -> String {
    match formato {
        "none" => String::new(),
        "decimalZero" => format!("{:02}", n),
        "lowerLetter" => letra(n, false),
        "upperLetter" => letra(n, true),
        "lowerRoman" => romano(n, false),
        "upperRoman" => romano(n, true),
        "ordinal" => format!("{n}º"),
        "cardinalText" => por_extenso(n, &CARDINAIS),
        "ordinalText" => por_extenso(n, &ORDINAIS),
        _ => n.to_string(),
    }
}
/// a, b, ... z, aa, bb, ... (a letra se repete, como no Word).
fn letra(n: u32, maiuscula: bool) -> String {
    let Some(i) = n.checked_sub(1) else {
        return String::new();
    };
    let base = if maiuscula { b'A' } else { b'a' };
    let c = char::from(base + (i % 26) as u8);
    c.to_string().repeat((i / 26 + 1).min(30) as usize)
}

fn romano(n: u32, maiuscula: bool) -> String {
    if n == 0 || n > 3999 {
        return n.to_string();
    }
    let pares: &[(u32, &str)] = &[
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut s = String::new();
    let mut v = n;
    for (val, sym) in pares {
        while v >= *val {
            s.push_str(sym);
            v -= val;
        }
    }
    if maiuscula {
        s
    } else {
        s.to_lowercase()
    }
}
const CARDINAIS: [&str; 20] = [
    "um",
    "dois",
    "três",
    "quatro",
    "cinco",
    "seis",
    "sete",
    "oito",
    "nove",
    "dez",
    "onze",
    "doze",
    "treze",
    "catorze",
    "quinze",
    "dezesseis",
    "dezessete",
    "dezoito",
    "dezenove",
    "vinte",
];

const ORDINAIS: [&str; 20] = [
    "primeiro",
    "segundo",
    "terceiro",
    "quarto",
    "quinto",
    "sexto",
    "sétimo",
    "oitavo",
    "nono",
    "décimo",
    "décimo primeiro",
    "décimo segundo",
    "décimo terceiro",
    "décimo quarto",
    "décimo quinto",
    "décimo sexto",
    "décimo sétimo",
    "décimo oitavo",
    "décimo nono",
    "vigésimo",
];

fn por_extenso(n: u32, nomes: &[&str]) -> String {
    let nome = (n as usize).checked_sub(1).and_then(|i| nomes.get(i));
    nome.map_or_else(|| n.to_string(), |s| s.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// O LibreOffice não segue o `w:lvlRestart`, então este caso vem da norma (ECMA-376, 17.9.10).
    #[test]
    fn nivel_que_nao_recomeca_e_marcador() {
        let xml = r#"<w:numbering><w:abstractNum w:abstractNumId="0">
            <w:lvl w:ilvl="0"><w:numFmt w:val="upperRoman"/><w:lvlText w:val="%1"/></w:lvl>
            <w:lvl w:ilvl="1"><w:lvlRestart w:val="0"/><w:lvlText w:val="Art. %2"/></w:lvl>
            <w:lvl w:ilvl="2"><w:numFmt w:val="bullet"/><w:lvlText w:val="x"/></w:lvl>
            </w:abstractNum><w:num w:numId="7"><w:abstractNumId w:val="0"/></w:num></w:numbering>"#;
        let raiz = crate::xml::ler(xml.as_bytes()).unwrap().raiz;
        let n = Numeracao::ler(Some(&raiz), None);
        let mut c = Contador::default();
        let lidos: Vec<_> = [0, 1, 0, 1, 2]
            .into_iter()
            .map(|nivel| c.proximo(&n, "7", nivel).unwrap())
            .collect();
        assert_eq!(lidos, ["I", "Art. 1", "II", "Art. 2", "•"]);
        assert_eq!(c.proximo(&n, "8", 0), None);
    }

    #[test]
    fn formatos_de_numero() {
        for (n, formato, esperado) in [
            (28, "lowerLetter", "bb"),
            (1994, "upperRoman", "MCMXCIV"),
            (3, "ordinal", "3º"),
            (12, "ordinalText", "décimo segundo"),
            (21, "cardinalText", "21"),
            (0, "ordinalText", "0"),
        ] {
            assert_eq!(formatar(n, formato), esperado);
        }
    }
}
