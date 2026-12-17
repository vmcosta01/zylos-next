//! F45.3, bloco portão. Ideia do método ICM do RinDig/icm-architect (MIT),
//! sem código copiado: cada etapa grava `check.md` cuja primeira linha é
//! `pass` ou `fail: motivo`; o portão lê isso e `fail` para o fluxo ali.

/// O resultado de ler uma checagem.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(tag = "veredito", content = "motivo", rename_all = "snake_case")]
pub enum Veredito {
    Passou,
    Reprovou(String),
}

pub const ARQUIVO_PADRAO: &str = "check.md";

/// Lê a primeira linha não vazia do texto (tira espaços e um BOM `\u{feff}` do começo):
/// - `pass` (sem diferenciar maiúsculas; aceita `pass.` ou `pass:` sem nada depois) → Passou
/// - `fail` ou `fail: motivo` / `fail - motivo` / `fail motivo` → Reprovou(motivo aparado);
///   motivo vazio vira "sem motivo escrito"
/// - texto vazio ou outra coisa → Err com a linha cortada em 80 caracteres
///
/// `passou`, `failed`, `passageiro` NÃO são pass/fail: a palavra tem de ser exatamente
/// pass/fail, seguida de fim, espaço, `:`, `-` ou `.`.
pub fn avaliar(texto: &str) -> Result<Veredito, String> {
    let texto = texto.trim_start_matches('\u{feff}');
    let linha = texto
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("");
    let corte = linha.find([' ', ':', '-', '.']).unwrap_or(linha.len());
    let palavra = linha[..corte].to_lowercase();
    let resto = linha[corte..]
        .trim_start_matches([':', '-', '.', ' '])
        .trim();

    match palavra.as_str() {
        "pass" if resto.is_empty() => Ok(Veredito::Passou),
        "fail" if resto.is_empty() => Ok(Veredito::Reprovou("sem motivo escrito".into())),
        "fail" => Ok(Veredito::Reprovou(resto.to_string())),
        _ => {
            let cortada: String = linha.chars().take(80).collect();
            Err(format!(
                "a primeira linha da checagem precisa ser pass ou fail: motivo; veio: {cortada}"
            ))
        }
    }
}

/// O caminho do arquivo de checagem dentro da pasta do projeto do fluxo. Recusa caminho
/// vazio, absoluto (`/`, `\`, ou letra+`:`) e com componente `..`. Aceita `\` como
/// separador e devolve o caminho relativo normalizado com `/` (sem `./` do começo).
pub fn caminho_relativo(arquivo: &str) -> Result<String, String> {
    let bytes = arquivo.as_bytes();
    let com_letra = bytes.len() >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic();
    if arquivo.starts_with(['/', '\\']) || com_letra {
        return Err(format!("{arquivo} é um caminho absoluto"));
    }
    let partes: Vec<&str> = arquivo
        .split(['/', '\\'])
        .filter(|p| !p.is_empty() && *p != ".")
        .collect();
    if partes.is_empty() {
        return Err("caminho vazio".into());
    }
    if partes.contains(&"..") {
        return Err(format!("{arquivo} sai da pasta do fluxo"));
    }
    Ok(partes.join("/"))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn reprovou(motivo: &str) -> Result<Veredito, String> {
        Ok(Veredito::Reprovou(motivo.to_string()))
    }

    #[test]
    fn avaliar_aceita_pass_e_fail() {
        assert_eq!(avaliar("pass"), Ok(Veredito::Passou));
        assert_eq!(avaliar("PASS\nresto"), Ok(Veredito::Passou));
        assert_eq!(avaliar("\u{feff}  pass  "), Ok(Veredito::Passou));
        assert_eq!(avaliar("\n  \npass."), Ok(Veredito::Passou));
        assert_eq!(avaliar("fail: faltou a fonte"), reprovou("faltou a fonte"));
        assert_eq!(avaliar("Fail - sem data"), reprovou("sem data"));
        assert_eq!(avaliar("fail"), reprovou("sem motivo escrito"));
    }

    #[test]
    fn avaliar_recusa_palavra_parecida() {
        for texto in ["passou", "failed", "passageiro", "", "pass: mas nem tanto"] {
            assert!(avaliar(texto).is_err(), "{texto}");
        }
    }

    #[test]
    fn caminho_relativo_fica_na_pasta() {
        assert_eq!(
            caminho_relativo("etapas/02/check.md"),
            Ok("etapas/02/check.md".into())
        );
        assert_eq!(caminho_relativo("./a\\b.md"), Ok("a/b.md".into()));
        for ruim in ["../x", "/etc/x", "C:\\x", ""] {
            assert!(caminho_relativo(ruim).is_err(), "{ruim}");
        }
    }
}
