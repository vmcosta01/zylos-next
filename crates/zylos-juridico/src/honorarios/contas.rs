//! Contas de honorários: conversão de texto para centavos, minutos e percentuais.
//!
//! As funções de leitura aceitam os formatos usados no dia a dia e devolvem
//! valores inteiros; as de escrita formatam de volta para exibição.

use thiserror::Error;

/// Erros das contas de honorários.
#[derive(Debug, Error)]
pub enum ErroHonorarios {
    /// Regra de formato ou de valor violada.
    #[error("{0}")]
    Regra(String),
    /// Falha ao ler ou gravar no banco.
    #[error("banco de honorários: {0}")]
    Banco(#[from] rusqlite::Error),
    /// Falha ao serializar ou desserializar um registro.
    #[error(transparent)]
    Registro(#[from] serde_json::Error),
}

/// Lê um valor em reais e devolve centavos.
///
/// Aceita "R$ 1.234,56", "1234,56", "1234", "1.234" (ponto com três casas
/// é milhar) e "0,05". Recusa vazio, negativo, mais de duas casas
/// decimais, agrupamento errado e estouro.
pub fn ler_reais(t: &str) -> Result<i64, ErroHonorarios> {
    let texto = t.trim();
    if texto.is_empty() {
        return Err(ErroHonorarios::Regra("valor vazio".to_string()));
    }
    let texto = texto.strip_prefix("R$").map(str::trim).unwrap_or(texto);
    if texto.is_empty() || texto.starts_with('-') || texto.starts_with('+') {
        return Err(ErroHonorarios::Regra(format!("valor inválido: {t:?}")));
    }
    let (inteiro, fracao) = match texto.split_once(',') {
        Some((a, b)) => (a, Some(b)),
        None => (texto, None),
    };
    if let Some(f) = fracao {
        if f.is_empty() || !f.bytes().all(|b| b.is_ascii_digit()) || f.len() > 2 {
            return Err(ErroHonorarios::Regra(format!(
                "casas decimais inválidas: {t:?}"
            )));
        }
    }
    let inteiro = inteiro.replace('.', "");
    if inteiro.is_empty() || !inteiro.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ErroHonorarios::Regra(format!(
            "parte inteira inválida: {t:?}"
        )));
    }
    // O ponto só é milhar quando cada grupo depois do primeiro tem 3 casas.
    if texto.contains('.') && !agrupamento_valido(texto.split(',').next().unwrap_or("")) {
        return Err(ErroHonorarios::Regra(format!(
            "agrupamento inválido: {t:?}"
        )));
    }
    let inteiro: i128 = inteiro
        .parse()
        .map_err(|_| ErroHonorarios::Regra(format!("valor grande demais: {t:?}")))?;
    let fracao_centavos: i128 = match fracao {
        Some(f) if f.len() == 2 => f.parse().unwrap_or(0),
        Some(f) if f.len() == 1 => f.parse::<i128>().unwrap_or(0) * 10,
        _ => 0,
    };
    let total = inteiro * 100 + fracao_centavos;
    i64::try_from(total).map_err(|_| ErroHonorarios::Regra(format!("valor grande demais: {t:?}")))
}

fn agrupamento_valido(parte: &str) -> bool {
    let grupos: Vec<&str> = parte.split('.').collect();
    if grupos.len() < 2 {
        return false;
    }
    if grupos[0].is_empty() || grupos[0].len() > 3 || !grupos[0].bytes().all(|b| b.is_ascii_digit())
    {
        return false;
    }
    grupos[1..]
        .iter()
        .all(|g| g.len() == 3 && g.bytes().all(|b| b.is_ascii_digit()))
}

/// Formata centavos como "R$ 1.234,56" (5 centavos vira "R$ 0,05").
pub fn reais(centavos: i64) -> String {
    let sinal = if centavos < 0 { "-" } else { "" };
    let absoluto = centavos.unsigned_abs();
    let (reais, resto) = (absoluto / 100, absoluto % 100);
    format!("{sinal}R$ {},{resto:02}", agrupar(reais))
}

fn agrupar(valor: u64) -> String {
    let digitos = valor.to_string();
    let mut saida = String::new();
    for (i, c) in digitos.chars().enumerate() {
        if i > 0 && (digitos.len() - i) % 3 == 0 {
            saida.push('.');
        }
        saida.push(c);
    }
    saida
}

/// Lê uma duração e devolve minutos.
///
/// Aceita "1h30", "1h 30min", "1h", "1:30", "90min", "90 min", "1,5h" e
/// "0,25h". Recusa número sem unidade, zero, fração que não dá minuto
/// inteiro, minuto maior ou igual a 60 depois de hora e mais de 24 horas.
pub fn ler_minutos(t: &str) -> Result<i64, ErroHonorarios> {
    ler_minutos_ate(t, 24 * 60)
}

/// O mesmo que [`ler_minutos`], com outro máximo: franquia e teto passam de um dia.
pub fn ler_minutos_ate(t: &str, maximo: i64) -> Result<i64, ErroHonorarios> {
    let texto = t.trim();
    if texto.is_empty() {
        return Err(ErroHonorarios::Regra("duração vazia".to_string()));
    }
    if let Some((h, m)) = texto.split_once(':') {
        let horas = numero_inteiro(h, t)?;
        let minutos = numero_inteiro(m, t)?;
        if minutos >= 60 {
            return Err(ErroHonorarios::Regra(format!("minutos inválidos: {t:?}")));
        }
        return somar_horas_minutos(horas, minutos, t, maximo);
    }
    let texto = texto.replace(' ', "");
    if let Some(restante) = texto.strip_suffix('h') {
        return horas_com_fracao(restante, t, maximo);
    }
    if let Some((h, m)) = texto.split_once('h') {
        let horas = numero_inteiro(h, t)?;
        let minutos = numero_inteiro(m.strip_suffix("min").unwrap_or(m), t)?;
        if minutos >= 60 {
            return Err(ErroHonorarios::Regra(format!("minutos inválidos: {t:?}")));
        }
        return somar_horas_minutos(horas, minutos, t, maximo);
    }
    if let Some(minutos) = texto.strip_suffix("min") {
        return somar_horas_minutos(0, numero_inteiro(minutos, t)?, t, maximo);
    }
    Err(ErroHonorarios::Regra(format!("duração sem unidade: {t:?}")))
}

fn numero_inteiro(s: &str, original: &str) -> Result<i64, ErroHonorarios> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ErroHonorarios::Regra(format!(
            "número inválido: {original:?}"
        )));
    }
    s.parse()
        .map_err(|_| ErroHonorarios::Regra(format!("número grande demais: {original:?}")))
}

fn somar_horas_minutos(
    horas: i64,
    minutos: i64,
    original: &str,
    maximo: i64,
) -> Result<i64, ErroHonorarios> {
    let total = horas
        .checked_mul(60)
        .and_then(|h| h.checked_add(minutos))
        .ok_or_else(|| ErroHonorarios::Regra(format!("duração grande demais: {original:?}")))?;
    if total <= 0 || total > maximo {
        return Err(ErroHonorarios::Regra(format!(
            "duração fora do permitido: {original:?}"
        )));
    }
    Ok(total)
}

fn horas_com_fracao(s: &str, original: &str, maximo: i64) -> Result<i64, ErroHonorarios> {
    let (inteiro, fracao) = match s.split_once(',') {
        Some((a, b)) => (a, Some(b)),
        None => (s, None),
    };
    let horas = i128::from(numero_inteiro(inteiro, original)?);
    let mut minutos: i128 = horas * 60;
    if let Some(f) = fracao {
        if f.is_empty() || f.len() > 6 || !f.bytes().all(|b| b.is_ascii_digit()) {
            return Err(ErroHonorarios::Regra(format!(
                "fração inválida: {original:?}"
            )));
        }
        let escala: i128 = 10_i128.pow(f.len() as u32);
        let numerador = f.parse::<i128>().unwrap_or(0) * 60;
        if numerador % escala != 0 {
            return Err(ErroHonorarios::Regra(format!(
                "fração não dá minuto inteiro: {original:?}"
            )));
        }
        minutos += numerador / escala;
    }
    if minutos <= 0 || minutos > i128::from(maximo) {
        return Err(ErroHonorarios::Regra(format!(
            "duração fora do permitido: {original:?}"
        )));
    }
    Ok(minutos as i64)
}

/// Formata minutos como "1h30" (60 vira "1h00", 5 vira "0h05").
pub fn horas(minutos: i64) -> String {
    format!(
        "{}h{:02}",
        minutos.div_euclid(60),
        minutos.rem_euclid(60).unsigned_abs()
    )
}

/// Lê um percentual e devolve centésimos de ponto (20% vira 2000).
///
/// Aceita "20%", "20", "12,5%" e "33,33". Recusa zero, acima de 100 e
/// mais de duas casas decimais.
pub fn ler_percentual(t: &str) -> Result<i64, ErroHonorarios> {
    let texto = t
        .trim()
        .strip_suffix('%')
        .map(str::trim)
        .unwrap_or(t.trim());
    if texto.is_empty() || texto.starts_with('-') || texto.starts_with('+') {
        return Err(ErroHonorarios::Regra(format!("percentual inválido: {t:?}")));
    }
    let (inteiro, fracao) = match texto.split_once(',') {
        Some((a, b)) => (a, Some(b)),
        None => (texto, None),
    };
    if let Some(f) = fracao {
        if f.is_empty() || !f.bytes().all(|b| b.is_ascii_digit()) || f.len() > 2 {
            return Err(ErroHonorarios::Regra(format!(
                "casas decimais inválidas: {t:?}"
            )));
        }
    }
    if inteiro.is_empty() || !inteiro.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ErroHonorarios::Regra(format!("percentual inválido: {t:?}")));
    }
    let inteiro: i128 = inteiro
        .parse()
        .map_err(|_| ErroHonorarios::Regra(format!("percentual grande demais: {t:?}")))?;
    let fracao_centavos: i128 = match fracao {
        Some(f) if f.len() == 2 => f.parse().unwrap_or(0),
        Some(f) if f.len() == 1 => f.parse::<i128>().unwrap_or(0) * 10,
        _ => 0,
    };
    let total = inteiro * 100 + fracao_centavos;
    if total <= 0 || total > 10_000 {
        return Err(ErroHonorarios::Regra(format!(
            "percentual fora do permitido: {t:?}"
        )));
    }
    i64::try_from(total)
        .map_err(|_| ErroHonorarios::Regra(format!("percentual grande demais: {t:?}")))
}

/// Formata centésimos de ponto como "20%" (1250 vira "12,5%").
pub fn percentual(centesimos: i64) -> String {
    let sinal = if centesimos < 0 { "-" } else { "" };
    let absoluto = centesimos.unsigned_abs();
    let (inteiro, resto) = (absoluto / 100, absoluto % 100);
    if resto == 0 {
        format!("{sinal}{inteiro}%")
    } else if resto % 10 == 0 {
        format!("{sinal}{inteiro},{}%", resto / 10)
    } else {
        format!("{sinal}{inteiro},{resto:02}%")
    }
}

/// Valor das horas: `minutos * centavos_hora / 60`, arredondado ao centavo
/// mais próximo, com meio centavo para cima. Só inteiros (i128 no meio).
pub fn valor_das_horas(minutos: i64, centavos_hora: i64) -> Result<i64, ErroHonorarios> {
    let numerador = (minutos as i128) * (centavos_hora as i128);
    let (quociente, resto) = (numerador / 60, numerador.rem_euclid(60));
    let arredondado = if resto * 2 >= 60 {
        quociente + 1
    } else {
        quociente
    };
    i64::try_from(arredondado)
        .map_err(|_| ErroHonorarios::Regra("valor das horas grande demais".to_string()))
}

/// Valor do êxito: `base * centesimos / 10_000`, com o mesmo arredondamento.
pub fn valor_do_exito(base_centavos: i64, centesimos: i64) -> Result<i64, ErroHonorarios> {
    let numerador = (base_centavos as i128) * (centesimos as i128);
    let (quociente, resto) = (numerador / 10_000, numerador.rem_euclid(10_000));
    let arredondado = if resto * 2 >= 10_000 {
        quociente + 1
    } else {
        quociente
    };
    i64::try_from(arredondado)
        .map_err(|_| ErroHonorarios::Regra("valor do êxito grande demais".to_string()))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ler_reais_aceita() {
        for (entrada, esperado) in [
            ("R$ 1.234,56", 123_456),
            ("1234,56", 123_456),
            ("1234", 123_400),
            ("1.234", 123_400),
            ("0,05", 5),
            ("R$1.234,56", 123_456),
            ("  12,5 ", 1_250),
        ] {
            assert_eq!(ler_reais(entrada).unwrap(), esperado, "{entrada}");
        }
    }

    #[test]
    fn ler_reais_recusa() {
        for entrada in [
            "",
            "   ",
            "-1,00",
            "1,234",
            "1.23",
            "12.34,5x",
            "1.234,567",
            "R$",
            "1..234",
            "12,",
        ] {
            assert!(ler_reais(entrada).is_err(), "{entrada}");
        }
    }

    #[test]
    fn reais_formata() {
        assert_eq!(reais(123_456), "R$ 1.234,56");
        assert_eq!(reais(5), "R$ 0,05");
        assert_eq!(reais(0), "R$ 0,00");
        assert_eq!(reais(100_000), "R$ 1.000,00");
    }

    #[test]
    fn ler_minutos_aceita() {
        for (entrada, esperado) in [
            ("1h30", 90),
            ("1h 30min", 90),
            ("1h", 60),
            ("1:30", 90),
            ("90min", 90),
            ("90 min", 90),
            ("1,5h", 90),
            ("0,25h", 15),
            ("24h", 1_440),
        ] {
            assert_eq!(ler_minutos(entrada).unwrap(), esperado, "{entrada}");
        }
    }

    #[test]
    fn ler_minutos_recusa() {
        for entrada in [
            "90", "0h", "0min", "0:00", "0,33h", "1h75", "1h60", "25h", "24h01", "1,5", "h30",
            "1h30x",
        ] {
            assert!(ler_minutos(entrada).is_err(), "{entrada}");
        }
    }

    #[test]
    fn horas_formata() {
        assert_eq!(horas(90), "1h30");
        assert_eq!(horas(60), "1h00");
        assert_eq!(horas(5), "0h05");
        assert_eq!(horas(0), "0h00");
    }

    #[test]
    fn ler_percentual_aceita() {
        for (entrada, esperado) in [
            ("20%", 2_000),
            ("20", 2_000),
            ("12,5%", 1_250),
            ("33,33", 3_333),
            ("100%", 10_000),
            ("0,01", 1),
        ] {
            assert_eq!(ler_percentual(entrada).unwrap(), esperado, "{entrada}");
        }
    }

    #[test]
    fn ler_percentual_recusa() {
        for entrada in [
            "", "0", "0%", "100,01", "101", "12,345", "-5", "20%%", "abc",
        ] {
            assert!(ler_percentual(entrada).is_err(), "{entrada}");
        }
    }

    #[test]
    fn percentual_formata() {
        assert_eq!(percentual(2_000), "20%");
        assert_eq!(percentual(1_250), "12,5%");
        assert_eq!(percentual(3_333), "33,33%");
        assert_eq!(percentual(1), "0,01%");
    }

    #[test]
    fn valores_arredondam_meio_para_cima() {
        assert_eq!(valor_das_horas(90, 30_000).unwrap(), 45_000);
        assert_eq!(valor_das_horas(50, 20_000).unwrap(), 16_667);
        assert_eq!(valor_das_horas(1, 30).unwrap(), 1);
        assert_eq!(valor_do_exito(100_003, 2_000).unwrap(), 20_001);
        assert_eq!(valor_do_exito(4, 1_250).unwrap(), 1);
    }
}
