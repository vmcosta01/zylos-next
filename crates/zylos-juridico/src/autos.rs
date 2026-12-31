//! Estrutura dos autos (F64.4): separa o PDF do processo em peças e classifica as remissões
//! internas ("fls. 32", "evento 15", "id 12345678"). Só texto por página: quem extrai o texto do
//! PDF é quem chama (leitor de PDF, OCR...).
//!
//! - **PJe**: cada página traz no rodapé `Num. <id> - Pág. <n>`; o índice no começo dá título e
//!   tipo de cada documento. Peça que o índice perdeu é recuperada pelo rodapé.
//! - **eproc**: cada evento começa numa `PÁGINA DE SEPARAÇÃO` com `Evento <n>`.
//!
//! A remissão segue uma escada de confiança: só o número exato do evento ou do documento é
//! `interna`; "fls." exato vira `ambigua` (a folha física não é a página do PDF); número perto
//! (±2) também é `ambigua`; o resto é `quebrada`. Menção a lei é `legal`, não remissão.

use std::collections::{BTreeMap, HashSet};
use std::sync::OnceLock;

use regex::Regex;
use serde::Serialize;

use crate::normas::sem_acento;

/// O sistema que gerou os autos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Sistema {
    Pje,
    Eproc,
    Desconhecido,
}

/// Uma peça dos autos. As páginas contam de 1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Peca {
    /// `id-<documento>` (PJe) ou `ev-<evento>` (eproc).
    pub id: String,
    /// peticao, certidao, despacho, decisao, laudo, ata, oficio, anexo ou outro.
    pub tipo: &'static str,
    pub titulo: Option<String>,
    pub pagina_inicio: usize,
    pub pagina_fim: usize,
    /// O número do documento (PJe) ou do evento (eproc).
    pub numero: u64,
}

/// O grau de confiança de uma remissão.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Confianca {
    Interna,
    Ambigua,
    Quebrada,
    Legal,
}

/// Uma remissão achada numa peça.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Remissao {
    pub origem: String,
    pub citado: String,
    pub confianca: Confianca,
    /// A peça citada, só quando `interna`.
    pub alvo: Option<String>,
}

struct Padroes {
    rodape_pje: Regex,
    evento: Regex,
    citacao: Regex,
    alvo: Regex,
    legal: Regex,
}

fn padroes() -> Option<&'static Padroes> {
    static P: OnceLock<Option<Padroes>> = OnceLock::new();
    P.get_or_init(|| {
        Some(Padroes {
            rodape_pje: Regex::new(r"Num\. (\d{7,10}) - Pág").ok()?,
            evento: Regex::new(r"Evento (\d+)").ok()?,
            citacao: Regex::new(
                r"fls?\.\s?\d+|[Ii][Dd]\.?\s?\d{7,9}|[Ee]vento\s\d+|EVENTO\s\d+|[Ee][Vv]\.\s?\d+",
            )
            .ok()?,
            alvo: Regex::new(r"(?i)\b(evento|ev\.|fls?\.?|anexo|id\.?)\s*(\d+)").ok()?,
            legal: Regex::new(
                r"\barts?\.?\s*\d+|\bartigos?\s*\d+|\bsumula\b|\bresp\s*\d+\b|\bcf/88\b|\bcodigo (?:civil|penal|de processo)\b|lei\s+n?º?\.?\s*\d|decreto(?:-lei)?\s+n?º?\.?\s*\d|\bmp\s+\d|medida\s+provisoria",
            )
            .ok()?,
        })
    })
    .as_ref()
}

const TIPOS: &[(&str, &str)] = &[
    ("peticao", "peticao"),
    ("certidao", "certidao"),
    ("despacho", "despacho"),
    ("decisao", "decisao"),
    ("sentenca", "decisao"),
    ("acordao", "decisao"),
    ("liminar", "decisao"),
    ("julgamento", "decisao"),
    ("laudo", "laudo"),
    ("pericia", "laudo"),
    ("audiencia", "ata"),
    ("oficio", "oficio"),
    ("mandado", "anexo"),
    ("aviso de recebimento", "anexo"),
    ("documento de comprova", "anexo"),
];

/// O tipo da peça pelo nome que o sistema deu.
pub fn tipo_da_peca(bruto: &str) -> &'static str {
    let t = sem_acento(bruto);
    if t.split(|c: char| !c.is_alphanumeric()).any(|p| p == "ata") {
        return "ata";
    }
    TIPOS
        .iter()
        .find(|(k, _)| t.contains(k))
        .map_or("outro", |(_, v)| *v)
}

/// PJe ou eproc, pelas marcas das páginas.
pub fn sistema(paginas: &[String]) -> Sistema {
    let Some(p) = padroes() else {
        return Sistema::Desconhecido;
    };
    if paginas.iter().any(|t| p.rodape_pje.is_match(t)) {
        Sistema::Pje
    } else if paginas.iter().any(|t| t.contains("PÁGINA DE SEPARAÇÃO")) {
        Sistema::Eproc
    } else {
        Sistema::Desconhecido
    }
}

struct EntradaIndice {
    id: String,
    data: Option<String>,
    titulo: Option<String>,
    tipo_bruto: String,
}

/// Uma linha do índice do PJe: consta dali, tenha ou não página no PDF.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstaDoIndice {
    /// `id-<documento>`, como em [`Peca::id`].
    pub id: String,
    /// `DD/MM/AAAA HH:MM`, como no índice.
    pub data: Option<String>,
    pub titulo: Option<String>,
}

/// O índice do PJe: id em duas linhas (5 + 3 dígitos), depois "DD/MM/AAAA HH:MM título" e o
/// tipo na última linha da entrada.
fn indice_pje(texto: &str) -> Vec<EntradaIndice> {
    let linhas: Vec<&str> = texto.lines().map(str::trim).collect();
    let eh = |l: &str, n: usize| l.len() == n && l.bytes().all(|b| b.is_ascii_digit());
    let inicio_de_entrada =
        |i: usize| i + 1 < linhas.len() && eh(linhas[i], 5) && eh(linhas[i + 1], 3);
    let mut out = Vec::new();
    let mut i = 0;
    while i + 1 < linhas.len() {
        if !inicio_de_entrada(i) {
            i += 1;
            continue;
        }
        let id = format!("{}{}", linhas[i], linhas[i + 1]);
        let mut j = i + 2;
        let mut pedaco = Vec::new();
        while j < linhas.len() && !inicio_de_entrada(j) {
            if !linhas[j].is_empty() {
                pedaco.push(linhas[j]);
            }
            j += 1;
        }
        if let Some((primeira, resto)) = pedaco.split_first() {
            // "DD/MM/AAAA HH:MM título": o título é o que vem depois da hora.
            let tem_data = primeira.len() >= 16
                && primeira.bytes().take(16).enumerate().all(|(k, b)| match k {
                    2 | 5 => b == b'/',
                    10 => b == b' ',
                    13 => b == b':',
                    _ => b.is_ascii_digit(),
                });
            let titulo_1 = tem_data
                .then(|| primeira.get(16..))
                .flatten()
                .map(str::trim)
                .filter(|t| !t.is_empty());
            let (meio, tipo) = match resto.split_last() {
                Some((tipo, meio)) => (meio, *tipo),
                None => (&[][..], ""),
            };
            let titulo: Vec<&str> = titulo_1.into_iter().chain(meio.iter().copied()).collect();
            out.push(EntradaIndice {
                id,
                data: tem_data
                    .then(|| primeira.get(..16))
                    .flatten()
                    .map(str::to_string),
                titulo: (!titulo.is_empty()).then(|| titulo.join(" ")),
                tipo_bruto: tipo.to_string(),
            });
        }
        i = j;
    }
    out
}

/// As entradas do índice, que vai até a primeira página com rodapé de documento.
fn entradas_do_indice(p: &Padroes, paginas: &[String]) -> Vec<EntradaIndice> {
    let indice: String = paginas
        .iter()
        .take_while(|t| !p.rodape_pje.is_match(t))
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join("\n");
    indice_pje(&indice)
}

/// O que o índice do PJe lista, com a data de cada documento.
pub fn indice_dos_autos(paginas: &[String]) -> Vec<ConstaDoIndice> {
    let Some(p) = padroes() else {
        return Vec::new();
    };
    entradas_do_indice(p, paginas)
        .into_iter()
        .map(|e| ConstaDoIndice {
            id: format!("id-{}", e.id),
            data: e.data,
            titulo: e
                .titulo
                .or((!e.tipo_bruto.is_empty()).then_some(e.tipo_bruto)),
        })
        .collect()
}

/// As peças de autos do PJe (`paginas[0]` é a página 1).
pub fn pecas_pje(paginas: &[String]) -> Vec<Peca> {
    let Some(p) = padroes() else {
        return Vec::new();
    };
    let entradas = entradas_do_indice(p, paginas);
    let mut paginas_por_id: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for (i, t) in paginas.iter().enumerate() {
        for c in p.rodape_pje.captures_iter(t) {
            if let Some(id) = c.get(1) {
                let e = paginas_por_id
                    .entry(id.as_str().to_string())
                    .or_insert((i + 1, i + 1));
                e.0 = e.0.min(i + 1);
                e.1 = e.1.max(i + 1);
            }
        }
    }
    let mut pecas = Vec::new();
    let mut do_indice = HashSet::new();
    for e in entradas {
        // Entrada do índice sem nenhuma página no PDF não é peça que dê para citar.
        if let Some(&(ini, fim)) = paginas_por_id.get(&e.id) {
            do_indice.insert(e.id.clone());
            pecas.push(Peca {
                id: format!("id-{}", e.id),
                tipo: tipo_da_peca(&e.tipo_bruto),
                titulo: e.titulo,
                pagina_inicio: ini,
                pagina_fim: fim,
                numero: e.id.parse().unwrap_or(0),
            });
        }
    }
    // Recupera pelo rodapé o que o índice perdeu (o índice em duas colunas engole entradas).
    for (id, &(ini, fim)) in &paginas_por_id {
        if !do_indice.contains(id) {
            pecas.push(Peca {
                id: format!("id-{id}"),
                tipo: "outro",
                titulo: None,
                pagina_inicio: ini,
                pagina_fim: fim,
                numero: id.parse().unwrap_or(0),
            });
        }
    }
    pecas.sort_by_key(|p| p.pagina_inicio);
    pecas
}

/// As peças de autos do eproc: cada `PÁGINA DE SEPARAÇÃO` abre um evento, que vai até a página
/// antes da próxima separação.
pub fn pecas_eproc(paginas: &[String]) -> Vec<Peca> {
    let Some(p) = padroes() else {
        return Vec::new();
    };
    let mut eventos: Vec<(u64, String, usize)> = Vec::new();
    let mut vistos = HashSet::new();
    for (i, t) in paginas.iter().enumerate() {
        if !t.contains("PÁGINA DE SEPARAÇÃO") {
            continue;
        }
        let Some(n) = p
            .evento
            .captures(t)
            .and_then(|c| c.get(1)?.as_str().parse::<u64>().ok())
        else {
            continue;
        };
        if !vistos.insert(n) {
            continue;
        }
        let linhas: Vec<&str> = t.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        let descricao = linhas
            .iter()
            .position(|l| {
                let s = sem_acento(l);
                s == "sequencia evento:"
            })
            .and_then(|k| linhas.get(k + 1))
            .map(|s| s.to_string())
            .unwrap_or_default();
        eventos.push((n, descricao, i + 1));
    }
    let total = paginas.len();
    (0..eventos.len())
        .map(|k| {
            let (n, ref desc, ini) = eventos[k];
            let fim = eventos.get(k + 1).map_or(total, |e| e.2.saturating_sub(1));
            Peca {
                id: format!("ev-{n}"),
                tipo: tipo_da_peca(desc),
                titulo: (!desc.is_empty()).then(|| desc.chars().take(120).collect()),
                pagina_inicio: ini,
                pagina_fim: fim.max(ini),
                numero: n,
            }
        })
        .collect()
}

/// As peças, pelo sistema que gerou os autos.
pub fn pecas(paginas: &[String]) -> (Sistema, Vec<Peca>) {
    match sistema(paginas) {
        Sistema::Pje => (Sistema::Pje, pecas_pje(paginas)),
        Sistema::Eproc => (Sistema::Eproc, pecas_eproc(paginas)),
        Sistema::Desconhecido => (Sistema::Desconhecido, Vec::new()),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Campo {
    Numero,
    Folha,
    Qualquer,
}

/// Classifica o texto citado contra as peças (a escada de confiança do módulo).
pub fn classificar(citado: &str, pecas: &[Peca]) -> (Confianca, Option<String>) {
    let Some(p) = padroes() else {
        return (Confianca::Quebrada, None);
    };
    if p.legal.is_match(&sem_acento(citado)) {
        return (Confianca::Legal, None);
    }
    let Some(c) = p.alvo.captures(citado) else {
        return (Confianca::Quebrada, None);
    };
    let prefixo = c
        .get(1)
        .map(|m| m.as_str().to_lowercase())
        .unwrap_or_default();
    let Some(valor) = c.get(2).and_then(|m| m.as_str().parse::<u64>().ok()) else {
        return (Confianca::Quebrada, None);
    };
    let campo = if prefixo.starts_with("ev") || prefixo.starts_with("id") {
        Campo::Numero
    } else if prefixo.starts_with("fl") {
        Campo::Folha
    } else {
        Campo::Qualquer
    };
    let posicoes = |pc: &Peca| -> Vec<u64> {
        match campo {
            Campo::Numero => vec![pc.numero],
            Campo::Folha => vec![pc.pagina_inicio as u64],
            Campo::Qualquer => vec![pc.numero, pc.pagina_inicio as u64],
        }
    };
    if let Some(pc) = pecas.iter().find(|pc| posicoes(pc).contains(&valor)) {
        // Folha ou anexo "exatos" ainda não apontam com certeza (folha física ≠ página do PDF).
        return if campo == Campo::Numero {
            (Confianca::Interna, Some(pc.id.clone()))
        } else {
            (Confianca::Ambigua, None)
        };
    }
    let minimo = if campo == Campo::Numero { 1 } else { 0 };
    let perto = pecas.iter().any(|pc| {
        posicoes(pc)
            .iter()
            .any(|&x| (minimo..=2).contains(&x.abs_diff(valor)))
    });
    if perto {
        (Confianca::Ambigua, None)
    } else {
        (Confianca::Quebrada, None)
    }
}

/// As remissões de cada peça, sem repetir (peça, texto citado) e sem a peça citar a si mesma.
pub fn remissoes(pecas: &[Peca], paginas: &[String]) -> Vec<Remissao> {
    let Some(p) = padroes() else {
        return Vec::new();
    };
    let mut vistos = HashSet::new();
    let mut out = Vec::new();
    for (i, t) in paginas.iter().enumerate() {
        let n = i + 1;
        let Some(origem) = pecas
            .iter()
            .find(|pc| (pc.pagina_inicio..=pc.pagina_fim).contains(&n))
        else {
            continue;
        };
        for m in p.citacao.find_iter(t) {
            let citado = m.as_str().split_whitespace().collect::<Vec<_>>().join(" ");
            let digitos: String = citado.chars().filter(char::is_ascii_digit).collect();
            if origem.id == format!("id-{digitos}") || origem.id == format!("ev-{digitos}") {
                continue;
            }
            if !vistos.insert((origem.id.clone(), citado.clone())) {
                continue;
            }
            let (confianca, alvo) = classificar(&citado, pecas);
            out.push(Remissao {
                origem: origem.id.clone(),
                citado,
                confianca,
                alvo,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pje() -> Vec<String> {
        vec![
            // Índice (sem rodapé de documento): duas entradas, a segunda sem página no PDF.
            "Índice\n12345\n678\n01/02/2026 10:00 Petição Inicial\nPetição\n\
             22222\n222\n02/02/2026 11:00 Procuração\nDocumento de Comprovação"
                .into(),
            "Petição... ver fls. 3 e o Evento 99. Num. 12345678 - Pág. 1".into(),
            "continua... art. 186 do CC. Num. 12345678 - Pág. 2".into(),
            "Despacho: cite-se. Num. 87654321 - Pág. 1".into(),
            "Decisão: vide id. 12345678 e id. 12345680. Num. 55555555 - Pág. 1".into(),
        ]
    }

    #[test]
    fn separa_o_pje_pelo_indice_e_pelo_rodape() {
        let (s, p) = pecas(&pje());
        assert_eq!(s, Sistema::Pje);
        let ids: Vec<&str> = p.iter().map(|x| x.id.as_str()).collect();
        assert_eq!(ids, ["id-12345678", "id-87654321", "id-55555555"]);
        assert_eq!((p[0].pagina_inicio, p[0].pagina_fim), (2, 3));
        assert_eq!(p[0].tipo, "peticao");
        assert_eq!(p[0].titulo.as_deref(), Some("Petição Inicial"));
        // Recuperada pelo rodapé, sem título.
        assert_eq!((p[1].tipo, p[1].titulo.as_ref()), ("outro", None));
    }

    #[test]
    fn separa_o_eproc_pelos_eventos() {
        let pags: Vec<String> = vec![
            "PÁGINA DE SEPARAÇÃO\nEvento 1\nSequência Evento:\nPETIÇÃO INICIAL".into(),
            "texto".into(),
            "PÁGINA DE SEPARAÇÃO\nEvento 5\nSequência Evento:\nSENTENÇA".into(),
            "texto".into(),
            "texto".into(),
        ];
        let (s, p) = pecas(&pags);
        assert_eq!(s, Sistema::Eproc);
        assert_eq!(p.len(), 2);
        assert_eq!(
            (p[0].id.as_str(), p[0].pagina_inicio, p[0].pagina_fim),
            ("ev-1", 1, 2)
        );
        assert_eq!(
            (p[1].id.as_str(), p[1].pagina_fim, p[1].tipo),
            ("ev-5", 5, "decisao")
        );
        // O evento citando o próprio número (na página de separação) não é remissão.
        assert!(remissoes(&p, &pags)
            .iter()
            .all(|r| r.citado != "Evento 1" && r.citado != "Evento 5"));
    }

    #[test]
    fn escada_das_remissoes() {
        let pags = pje();
        let (_, p) = pecas(&pags);
        let r = remissoes(&p, &pags);
        let de = |c: &str| {
            r.iter()
                .find(|x| x.citado == c)
                .map(|x| (x.confianca, x.alvo.clone()))
        };
        assert_eq!(
            de("id. 12345678"),
            Some((Confianca::Interna, Some("id-12345678".into())))
        );
        // Dois números acima de uma peça existente: perto, mas não certo.
        assert_eq!(de("id. 12345680"), Some((Confianca::Ambigua, None)));
        // Folha perto de uma página: ambígua (e mesmo a exata seria, pois folha não é página).
        assert_eq!(de("fls. 3"), Some((Confianca::Ambigua, None)));
        assert_eq!(de("Evento 99"), Some((Confianca::Quebrada, None)));
        assert_eq!(classificar("art. 186", &p).0, Confianca::Legal);
    }

    #[test]
    fn tipos() {
        assert_eq!(tipo_da_peca("ATA DE AUDIÊNCIA"), "ata");
        assert_eq!(tipo_da_peca("Sentença"), "decisao");
        assert_eq!(tipo_da_peca("Contrato social"), "outro");
        assert_eq!(sistema(&["nada".into()]), Sistema::Desconhecido);
    }
}
