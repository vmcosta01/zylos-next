//! O número único de processo (F66.2), no formato da Resolução CNJ 65/2008:
//! `NNNNNNN-DD.AAAA.J.TR.OOOO` (sequencial, dígito verificador, ano, segmento da Justiça,
//! tribunal, origem).
//!
//! - **dígito verificador** (módulo 97, ISO 7064): `NNNNNNNAAAAJTROOOODD` mod 97 tem de dar 1;
//! - **tribunal** pelo segmento e pelo código do tribunal (`8.26` é o TJSP, `4.01` o TRF1);
//! - o apelido do índice no DataJud (`api_publica_tjsp`), usado pelo `zylos processo` (66.3).
//!
//! Quem detecta número de processo para o sigilo é `zylos_egress::sigilo`: lá qualquer número
//! com a forma conta (melhor esconder um número com dígito errado do que deixá-lo sair).

use serde::Serialize;

/// UFs na ordem do código de tribunal da Justiça Estadual e Eleitoral (01 = AC ... 27 = TO).
const UFS: [&str; 27] = [
    "AC", "AL", "AP", "AM", "BA", "CE", "DF", "ES", "GO", "MA", "MT", "MS", "MG", "PA", "PB", "PR",
    "PE", "PI", "RJ", "RN", "RS", "RO", "RR", "SC", "SE", "SP", "TO",
];

/// Um número de processo lido.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Numero {
    pub sequencial: String,
    pub digito: String,
    pub ano: String,
    pub segmento: u8,
    pub tribunal: String,
    pub origem: String,
}

/// O resto da divisão por 97 de um número em texto (de qualquer tamanho).
fn mod97(digitos: &str) -> Option<u32> {
    digitos
        .chars()
        .try_fold(0u32, |r, c| Some((r * 10 + c.to_digit(10)?) % 97))
}

/// O dígito verificador para as outras partes.
pub fn digito(
    sequencial: &str,
    ano: &str,
    segmento: u8,
    tribunal: &str,
    origem: &str,
) -> Option<String> {
    let r = mod97(&format!("{sequencial}{ano}{segmento}{tribunal}{origem}00"))?;
    Some(format!("{:02}", 98 - r))
}

/// Lê o número no formato com máscara ou nos 20 dígitos crus. `None` se a forma não bate.
pub fn ler(texto: &str) -> Option<Numero> {
    let d: String = texto.chars().filter(char::is_ascii_digit).collect();
    let tem_so_o_formato = texto
        .trim()
        .chars()
        .all(|c| c.is_ascii_digit() || c == '-' || c == '.');
    if d.len() != 20 || !tem_so_o_formato {
        return None;
    }
    Some(Numero {
        sequencial: d[0..7].into(),
        digito: d[7..9].into(),
        ano: d[9..13].into(),
        segmento: d[13..14].parse().ok()?,
        tribunal: d[14..16].into(),
        origem: d[16..20].into(),
    })
}

/// Os números de processo de um texto, na ordem em que aparecem. Aceita o número quebrado entre
/// linhas, colado a "Processo:" e, se o dígito confere, escrito sem pontuação.
pub fn no_texto(texto: &str) -> Vec<Numero> {
    static R: std::sync::OnceLock<Option<regex::Regex>> = std::sync::OnceLock::new();
    let re = R.get_or_init(|| {
        regex::Regex::new(
            r"\b\d{7}\s?-\s?\d{2}\s?\.\s?\d{4}\s?\.\s?\d\s?\.\s?\d{2}\s?\.\s?\d{4}\b|\b\d{20}\b",
        )
        .ok()
    });
    let Some(re) = re else { return Vec::new() };
    re.find_iter(texto)
        .filter_map(|m| {
            let junto: String = m.as_str().chars().filter(|c| !c.is_whitespace()).collect();
            let numero = ler(&junto)?;
            (junto.contains('-') || numero.valido()).then_some(numero)
        })
        .collect()
}

impl Numero {
    /// O dígito verificador confere?
    pub fn valido(&self) -> bool {
        mod97(&format!(
            "{}{}{}{}{}{}",
            self.sequencial, self.ano, self.segmento, self.tribunal, self.origem, self.digito
        )) == Some(1)
    }

    /// Com a máscara: `0000000-00.0000.0.00.0000`.
    pub fn formatado(&self) -> String {
        format!(
            "{}-{}.{}.{}.{}.{}",
            self.sequencial, self.digito, self.ano, self.segmento, self.tribunal, self.origem
        )
    }

    /// A sigla do tribunal (TJSP, TRF1, TRT2, TRE-MG, STJ...). `None` se o código não existe.
    pub fn sigla(&self) -> Option<String> {
        let tr: usize = self.tribunal.parse().ok()?;
        let uf = || UFS.get(tr.checked_sub(1)?).copied();
        Some(match self.segmento {
            1 => "STF".into(),
            2 => "CNJ".into(),
            3 => "STJ".into(),
            4 if (1..=6).contains(&tr) => format!("TRF{tr}"),
            5 if tr == 0 => "TST".into(),
            5 if (1..=24).contains(&tr) => format!("TRT{tr}"),
            6 if tr == 0 => "TSE".into(),
            6 => format!("TRE-{}", uf()?),
            // 1 a 12 são as circunscrições do 1º grau, que é da Justiça Militar da União, como o STM.
            7 if tr <= 12 => "STM".into(),
            8 => match uf()? {
                "DF" => "TJDFT".into(),
                u => format!("TJ{u}"),
            },
            9 => match uf()? {
                // Só três estados têm Tribunal de Justiça Militar.
                u @ ("MG" | "RS" | "SP") => format!("TJM{u}"),
                _ => return None,
            },
            _ => return None,
        })
    }

    /// O apelido do índice público do tribunal no DataJud (ex.: `api_publica_tjsp`).
    pub fn indice_datajud(&self) -> Option<String> {
        Some(format!("api_publica_{}", self.sigla()?.to_lowercase()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numero(seq: &str, ano: &str, j: u8, tr: &str, orig: &str) -> String {
        let dv = digito(seq, ano, j, tr, orig).unwrap_or_default();
        format!("{seq}-{dv}.{ano}.{j}.{tr}.{orig}")
    }

    #[test]
    fn digito_verificador() {
        let n = numero("0001234", "2026", 8, "26", "0100");
        let lido = ler(&n);
        assert!(lido.as_ref().is_some_and(Numero::valido), "{n}");
        assert_eq!(lido.map(|x| x.formatado()), Some(n.clone()));
        // Um dígito trocado é pego.
        let errado = n.replacen("0001234", "0001235", 1);
        assert!(ler(&errado).is_some_and(|x| !x.valido()));
        // Os 20 dígitos crus também valem.
        let cru: String = n.chars().filter(char::is_ascii_digit).collect();
        assert!(ler(&cru).is_some_and(|x| x.valido()));
        assert!(ler("processo 123").is_none());
        // O exemplo público da documentação do DataJud confere.
        let doc = ler("0000832-35.2018.4.01.3202");
        assert!(doc.as_ref().is_some_and(Numero::valido));
        assert_eq!(doc.and_then(|n| n.sigla()).as_deref(), Some("TRF1"));
    }

    #[test]
    fn tribunal_pelo_numero() {
        let sigla = |j, tr| ler(&numero("0000001", "2026", j, tr, "0001")).and_then(|n| n.sigla());
        assert_eq!(sigla(8, "26").as_deref(), Some("TJSP"));
        assert_eq!(sigla(8, "08").as_deref(), Some("TJES"));
        assert_eq!(sigla(8, "07").as_deref(), Some("TJDFT"));
        assert_eq!(sigla(4, "01").as_deref(), Some("TRF1"));
        assert_eq!(sigla(5, "02").as_deref(), Some("TRT2"));
        assert_eq!(sigla(5, "00").as_deref(), Some("TST"));
        assert_eq!(sigla(6, "13").as_deref(), Some("TRE-MG"));
        assert_eq!(sigla(9, "26").as_deref(), Some("TJMSP"));
        assert_eq!(sigla(9, "05"), None);
        // 281: a 1ª instância da Justiça Militar da União.
        assert_eq!(sigla(7, "00").as_deref(), Some("STM"));
        assert_eq!(sigla(7, "01").as_deref(), Some("STM"));
        assert_eq!(sigla(7, "12").as_deref(), Some("STM"));
        assert_eq!(sigla(7, "13"), None);
        assert_eq!(sigla(8, "28"), None);
        assert_eq!(
            ler(&numero("0000001", "2026", 8, "26", "0001")).and_then(|n| n.indice_datajud()),
            Some("api_publica_tjsp".into())
        );
    }
}
