//! Sigilo processual (F64.3): reconhece o texto que não deveria sair da máquina sem alguém
//! saber, antes que ele vá para um modelo na nuvem.
//!
//! Dois sinais, nesta ordem:
//! 1. **número de processo no padrão CNJ** (pontuado, abreviado, antigo ou os 20 dígitos crus,
//!    inclusive quebrado por espaço ou linha);
//! 2. **menção a segredo de justiça ou a matéria que corre em segredo** (CPC, art. 189: família,
//!    filiação, alimentos, guarda; violência doméstica; infância; saúde).
//!
//! A menção só conta como afirmação: um texto com forma de código-fonte (`const sigilo = ...`)
//! usa a palavra como nome e não dispara. O número CNJ dispara sempre.
//!
//! O motivo devolvido nunca inclui o trecho que casou: o aviso não vaza o que protege.
//!
//! A decisão fica com a [`Politica`]: `avisar` (padrão: segue, com aviso e registro) ou
//! `bloquear` (para antes de qualquer saída). `ZYLOS_SIGILO=bloquear` liga o bloqueio.

use std::sync::OnceLock;

use regex::Regex;

/// O que fazer quando o texto tem sinal de sigilo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Politica {
    /// Segue, com aviso alto e registro.
    Avisar,
    /// Para antes de qualquer saída.
    Bloquear,
}

impl Politica {
    /// A política da variável `ZYLOS_SIGILO` (`bloquear` ou `avisar`; o resto vale `avisar`).
    pub fn do_ambiente() -> Self {
        match std::env::var("ZYLOS_SIGILO")
            .unwrap_or_default()
            .trim()
            .to_lowercase()
            .as_str()
        {
            "bloquear" | "abortar" => Self::Bloquear,
            _ => Self::Avisar,
        }
    }
}

/// Por que o texto é sigiloso (sem o trecho).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motivo {
    NumeroDeProcesso,
    SegredoDeJustica,
}

impl Motivo {
    /// A frase do motivo, sem o trecho que casou.
    pub fn descricao(self) -> &'static str {
        match self {
            Self::NumeroDeProcesso => "número de processo no padrão CNJ",
            Self::SegredoDeJustica => "menção a segredo de justiça ou a matéria sigilosa",
        }
    }
}

/// A decisão para um texto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decisao {
    pub motivo: Motivo,
    pub bloquear: bool,
    /// A frase para mostrar e registrar.
    pub aviso: String,
}

const MARCADORES: &[&str] = &[
    r"segredo d[ae] justica",
    r"segredo (?:processual|judicial)",
    r"(?:em|sob) segredo",
    r"sigilo\w*",
    r"acessos? restritos?",
    r"autos? restritos?",
    r"confidencia(?:l|is|lidade)",
    r"dados? (?:pessoa(?:l|is) )?sensiv(?:el|eis)",
    r"separac(?:ao|oes) de corpos",
    r"uni(?:ao|oes) estav(?:el|eis)",
    r"paternidades?",
    r"maternidades?",
    r"filiac\w+ socioafetivas?",
    r"pens(?:ao|oes) alimentici[ao]s?",
    r"alimentos gravidicos",
    r"poder(?:es)? familiar(?:es)?",
    r"alienac(?:ao|oes) parent(?:al|ais)",
    r"(?:varas?|juizados?|juizos?) d[ae] infancia",
    r"infancia e juventude",
    r"violencias? domesticas?",
    r"maria da penha",
    r"medidas? protetivas?",
    r"dados? de saude",
    r"prontuarios? medicos?",
    r"classificad[ao]s? como reservad[ao]s?",
    r"documentos? reservados?",
];

struct Padroes {
    cnj: Regex,
    marcadores: Regex,
    codigo: Regex,
}

fn padroes() -> Option<&'static Padroes> {
    static P: OnceLock<Option<Padroes>> = OnceLock::new();
    P.get_or_init(|| {
        Some(Padroes {
            // PDF quebra a linha no meio do número, depois de um ponto ou do traço.
            // Cercado por não-dígito (ou borda): "12345678901234567890123" não é CNJ.
            cnj: Regex::new(
                r"(?:^|\D)(\d{7}-\s{0,8}\d{2}\.\s{0,8}\d{4}\.\s{0,8}\d\.\s{0,8}\d{2}\.\s{0,8}\d{4}|\d{7}-\d{2}/\d{4}|\d{4}\.\d{3}\.\d{6}-\d|\d{20})(?:\D|$)",
            )
            .ok()?,
            marcadores: Regex::new(&format!(r"\b(?:{})\b", MARCADORES.join("|"))).ok()?,
            codigo: Regex::new(
                r"^\s*(?:import|export|const|let|var|fn|pub|use|function|class|return|if|for|while|match|switch|try|catch|await|async)\b|^\s*[)}\]];?\s*$|=>|^\s*[\w.$:]+\([^)]*\)\s*;\s*$",
            )
            .ok()?,
        })
    })
    .as_ref()
}

fn sem_acento(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            outro => outro,
        })
        .collect()
}

/// Tem número de processo no padrão CNJ (também quando quebrado por espaço ou linha).
pub fn tem_numero_cnj(texto: &str) -> bool {
    let Some(p) = padroes() else {
        // Sem os padrões, não dá para dizer que não há: trata como sigiloso.
        return true;
    };
    let junto: String = texto.chars().filter(|c| !c.is_whitespace()).collect();
    p.cnj.is_match(texto) || p.cnj.is_match(&junto)
}

/// O texto tem forma de código-fonte? Só então a palavra "sigilo" é nome, não afirmação. Erra
/// para o lado de não isentar: pede 12 linhas e pelo menos 1 em 6 com forma de código.
pub fn eh_codigo_fonte(texto: &str) -> bool {
    let Some(p) = padroes() else {
        return false;
    };
    let linhas: Vec<&str> = texto.lines().collect();
    if linhas.len() < 12 {
        return false;
    }
    let com_forma = linhas.iter().filter(|l| p.codigo.is_match(l)).count();
    com_forma >= 5 && com_forma * 6 >= linhas.len()
}

/// O motivo de sigilo do texto, se houver.
pub fn motivo(texto: &str) -> Option<Motivo> {
    if tem_numero_cnj(texto) {
        return Some(Motivo::NumeroDeProcesso);
    }
    let p = padroes()?;
    (p.marcadores.is_match(&sem_acento(texto)) && !eh_codigo_fonte(texto))
        .then_some(Motivo::SegredoDeJustica)
}

/// O texto diz que o processo corre em segredo (ou trata de matéria que corre em segredo)?
/// Diferente de [`motivo`], o número de processo sozinho não conta: ele é público.
pub fn em_segredo(texto: &str) -> bool {
    padroes().is_none_or(|p| p.marcadores.is_match(&sem_acento(texto)) && !eh_codigo_fonte(texto))
}

/// Onde estão os números de processo (início e fim em bytes, só o número).
pub fn numeros_cnj(texto: &str) -> Vec<(usize, usize)> {
    let Some(p) = padroes() else {
        return Vec::new();
    };
    // Recomeça logo depois de cada número (não depois do separador que o padrão consome), para
    // não perder dois números separados por um só espaço.
    let mut out = Vec::new();
    let mut pos = 0;
    while let Some(m) = p.cnj.captures_at(texto, pos).and_then(|c| c.get(1)) {
        out.push((m.start(), m.end()));
        pos = m.end();
    }
    out
}

/// A decisão para o texto com a política dada; `None` quando não há sinal de sigilo.
pub fn decidir(texto: &str, politica: Politica) -> Option<Decisao> {
    let motivo = motivo(texto)?;
    let bloquear = politica == Politica::Bloquear;
    let aviso = if bloquear {
        format!(
            "SIGILO ({}): bloqueado antes de sair da máquina.",
            motivo.descricao()
        )
    } else {
        format!(
            "SIGILO ({}): seguindo, com registro. Para bloquear: ZYLOS_SIGILO=bloquear.",
            motivo.descricao()
        )
    };
    Some(Decisao {
        motivo,
        bloquear,
        aviso,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numero_cnj_em_todas_as_formas() {
        assert!(tem_numero_cnj(
            "Processo 0000000-00.2026.8.99.0000 em curso"
        ));
        assert!(tem_numero_cnj("autos 0000000-00/2026"));
        assert!(tem_numero_cnj("antigo 2026.001.234567-8"));
        assert!(tem_numero_cnj("cru 00000000020268990000."));
        assert!(tem_numero_cnj("quebrado 0000000-00.2026.\n8.99.0000"));
        assert!(!tem_numero_cnj("telefone 99999-0000 e CEP 00000-000"));
        assert!(!tem_numero_cnj("21 dígitos 000000000202689900001"));
    }

    #[test]
    fn mencao_a_segredo() {
        assert_eq!(
            motivo("Este processo corre em segredo de justiça."),
            Some(Motivo::SegredoDeJustica)
        );
        assert_eq!(
            motivo("ação de PENSÃO ALIMENTÍCIA com medidas protetivas"),
            Some(Motivo::SegredoDeJustica)
        );
        assert_eq!(motivo("Contrato de compra e venda de imóvel."), None);
        // Prioridade: o número vem primeiro.
        assert_eq!(
            motivo("Sigilo. 0000000-00.2026.8.99.0000"),
            Some(Motivo::NumeroDeProcesso)
        );
    }

    #[test]
    fn codigo_fonte_usa_a_palavra_como_nome() {
        let codigo = (0..12)
            .map(|i| format!("let sigilo_{i} = ler();"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(eh_codigo_fonte(&codigo));
        assert_eq!(motivo(&codigo), None);
        // Mas número de processo no código ainda dispara.
        assert_eq!(
            motivo(&format!("{codigo}\n// 0000000-00.2026.8.99.0000")),
            Some(Motivo::NumeroDeProcesso)
        );
    }

    #[test]
    fn politica_decide_e_o_aviso_nao_vaza_o_trecho() {
        let t = "Processo 0000000-00.2026.8.99.0000 sob segredo";
        let d = decidir(t, Politica::Bloquear);
        assert!(d.as_ref().is_some_and(|d| d.bloquear));
        let d = decidir(t, Politica::Avisar);
        assert!(d.as_ref().is_some_and(|d| !d.bloquear));
        assert!(d.is_some_and(|d| !d.aviso.contains("0000000")));
        assert_eq!(decidir("bom dia", Politica::Bloquear), None);
    }
}
