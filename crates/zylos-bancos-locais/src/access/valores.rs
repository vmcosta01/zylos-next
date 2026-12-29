//! De um registro do Access para valores.

use chrono::{Datelike, Duration, NaiveDate, Timelike};

use super::arquivo::{le, malformado, u16_em, u32_em, u8_em, Arquivo, Versao, TETO_LONGO};
use super::definicao::{Campo, DECIMAL, LOGICO};
use crate::erro::{ErroBanco, Resultado};
use crate::Valor;

/// Um valor por campo, na ordem deles.
pub(super) fn linha(a: &Arquivo, campos: &[Campo], registro: &[u8]) -> Resultado<Vec<Valor>> {
    let r = Registro::novo(a.versao(), campos, registro)?;
    campos
        .iter()
        .map(|c| {
            valor(a, c, &r).map_err(|e| ErroBanco {
                mensagem: format!("campo {}: {}", c.nome, e.mensagem),
                ..e
            })
        })
        .collect()
}

struct Registro<'r> {
    bytes: &'r [u8],
    /// Campos que existiam quando o registro foi gravado.
    campos: u16,
    /// Um bit por campo, 1 = tem valor.
    marcas: &'r [u8],
    /// Onde cada variável começa; a última é o fim deles.
    variaveis: Vec<usize>,
    /// Bytes antes do primeiro campo fixo.
    inicio: usize,
}

impl<'r> Registro<'r> {
    fn novo(v: Versao, campos: &[Campo], bytes: &'r [u8]) -> Resultado<Self> {
        let (total, inicio) = match v {
            Versao::Jet3 => (u16::from(u8_em(bytes, 0)?), 1),
            Versao::Jet4 => (u16_em(bytes, 0)?, 2),
        };
        let fim = bytes
            .len()
            .checked_sub(usize::from(total).div_ceil(8))
            .filter(|fim| *fim >= inicio)
            .ok_or_else(|| malformado("registro menor que a marca de nulos dele"))?;
        let (dados, marcas) = bytes.split_at(fim);
        // Tabela só de campos fixos não guarda a lista.
        let variaveis = if campos.iter().all(|c| c.fixo || c.tipo == LOGICO) {
            Vec::new()
        } else {
            match v {
                Versao::Jet3 => variaveis_jet3(dados, bytes.len())?,
                Versao::Jet4 => variaveis_jet4(dados)?,
            }
        };
        Ok(Self {
            bytes,
            campos: total,
            marcas,
            variaveis,
            inicio,
        })
    }

    fn marcado(&self, c: &Campo) -> bool {
        // Campo criado depois do registro não tem marca.
        c.numero < self.campos
            && self
                .marcas
                .get(usize::from(c.numero / 8))
                .is_some_and(|m| m >> (c.numero % 8) & 1 == 1)
    }

    /// `None` = o registro não tem lugar para este campo variável.
    fn bruto(&self, c: &Campo) -> Resultado<Option<&'r [u8]>> {
        let (de, ate) = if c.fixo {
            let de = self.inicio + usize::from(c.deslocamento);
            (de, de + usize::from(c.tamanho))
        } else {
            let k = usize::from(c.posicao_variavel);
            let Some(&[de, ate]) = self.variaveis.get(k..k + 2) else {
                return Ok(None);
            };
            (de, ate)
        };
        self.bytes
            .get(de..ate)
            .map(Some)
            .ok_or_else(|| malformado("o valor passa do registro"))
    }
}

fn fora() -> ErroBanco {
    malformado("a lista de campos variáveis não cabe no registro")
}

/// Do fim para o começo: quantos são, e a posição de cada um, em 2 bytes.
fn variaveis_jet4(dados: &[u8]) -> Resultado<Vec<usize>> {
    let v = dados.len().checked_sub(2).ok_or_else(fora)?;
    let quantos = usize::from(u16_em(dados, v)?);
    (0..=quantos)
        .map(|k| {
            let em = v.checked_sub(2 * (k + 1)).ok_or_else(fora)?;
            Ok(usize::from(u16_em(dados, em)?))
        })
        .collect()
}

/// Como no Jet 4, mas a posição tem 1 byte. Em registro de mais de 256 bytes, uma tabela de
/// saltos diz a partir de qual variável somar mais 256.
fn variaveis_jet3(dados: &[u8], tamanho: usize) -> Resultado<Vec<usize>> {
    let v = dados.len().checked_sub(1).ok_or_else(fora)?;
    let quantos = usize::from(u8_em(dados, v)?);
    let mut saltos = (tamanho - 1) / 256;
    let base = v.checked_sub(saltos + 1).ok_or_else(fora)?;
    // O último salto pode ser falso: o tamanho conta a lista, e a posição não.
    if base.checked_sub(quantos).ok_or_else(fora)? / 256 < saltos {
        saltos -= 1;
    }
    let mut usados = 0;
    (0..=quantos)
        .map(|k| {
            while usados < saltos && usize::from(u8_em(dados, v - 1 - usados)?) == k {
                usados += 1;
            }
            Ok(usize::from(u8_em(dados, base - k)?) + usados * 256)
        })
        .collect()
}

fn valor(a: &Arquivo, c: &Campo, r: &Registro) -> Resultado<Valor> {
    // O sim/não mora na própria marca.
    if c.tipo == LOGICO {
        return Ok(Valor::Logico(r.marcado(c)));
    }
    if !r.marcado(c) {
        return Ok(Valor::Nulo);
    }
    let Some(b) = r.bruto(c)? else {
        return Ok(Valor::Nulo);
    };
    Ok(match c.tipo {
        0x02 => Valor::Inteiro(u8_em(b, 0)?.to_string()),
        0x03 => Valor::Inteiro(i16::from_le_bytes(le(b, 0)?).to_string()),
        0x04 => Valor::Inteiro(i32::from_le_bytes(le(b, 0)?).to_string()),
        0x05 => {
            let n = i64::from_le_bytes(le(b, 0)?);
            Valor::Decimal(com_casas(n < 0, u128::from(n.unsigned_abs()), 4))
        }
        0x06 => Valor::Decimal(f32::from_le_bytes(le(b, 0)?).to_string()),
        0x07 => Valor::Decimal(f64::from_le_bytes(le(b, 0)?).to_string()),
        0x08 => data(f64::from_le_bytes(le(b, 0)?)),
        0x0A if c.fixo => Valor::Texto(a.texto(b).trim_end_matches([' ', '\0']).to_string()),
        0x0A => Valor::Texto(a.texto(b)),
        0x0B | 0x0C if b.is_empty() => Valor::Nulo,
        0x0B | 0x0C => {
            let longo = a.valor_longo(b)?;
            if c.tipo == 0x0C && longo.bytes <= TETO_LONGO as u64 {
                Valor::Texto(a.texto(&longo.comeco))
            } else {
                binario(&longo.comeco, longo.bytes)
            }
        }
        0x0F => guid(&le(b, 0)?),
        DECIMAL => {
            // Quatro grupos de 32 bits, o mais alto primeiro.
            let mut n = 0u128;
            for i in 0..4 {
                n = n << 32 | u128::from(u32_em(b, 1 + i * 4)?);
            }
            Valor::Decimal(com_casas(b[0] != 0 && n != 0, n, usize::from(c.escala)))
        }
        _ => binario(b, b.len() as u64),
    })
}

fn binario(comeco: &[u8], bytes: u64) -> Valor {
    Valor::Binario {
        hex: hex::encode(&comeco[..comeco.len().min(32)]),
        bytes,
    }
}

fn com_casas(negativo: bool, n: u128, casas: usize) -> String {
    let sinal = if negativo { "-" } else { "" };
    let digitos = format!("{n:0>largura$}", largura = casas + 1);
    let (inteiro, resto) = digitos.split_at(digitos.len() - casas);
    let ponto = if casas > 0 { "." } else { "" };
    format!("{sinal}{inteiro}{ponto}{resto}")
}

/// Dias desde 30/12/1899. A fração é a hora, e conta para a frente até em dia negativo.
/// Número que não é data fica como texto, à vista.
fn data(dias: f64) -> Valor {
    let segundos = (dias.fract().abs() * 86_400.0).round();
    let quando = NaiveDate::from_ymd_opt(1899, 12, 30)
        .and_then(|d| d.and_hms_opt(0, 0, 0))
        .zip(Duration::try_days(dias.trunc() as i64))
        .and_then(|(base, dias)| base.checked_add_signed(dias))
        .and_then(|d| d.checked_add_signed(Duration::seconds(segundos as i64)))
        .filter(|d| dias.is_finite() && (100..=9999).contains(&d.year()));
    match quando {
        None => Valor::Texto(dias.to_string()),
        Some(d) if d.num_seconds_from_midnight() == 0 => {
            Valor::Data(d.format("%Y-%m-%d").to_string())
        }
        Some(d) => Valor::Data(d.format("%Y-%m-%dT%H:%M:%S").to_string()),
    }
}

fn guid(b: &[u8; 16]) -> Valor {
    let ordem = [3, 2, 1, 0, 5, 4, 7, 6, 8, 9, 10, 11, 12, 13, 14, 15];
    let h = hex::encode_upper(ordem.map(|i: usize| b[i]));
    Valor::Texto(format!(
        "{{{}-{}-{}-{}-{}}}",
        &h[..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..]
    ))
}
