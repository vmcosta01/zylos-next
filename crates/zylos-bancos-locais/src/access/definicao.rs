//! A definição de uma tabela do Access: campos, índices e as páginas dela.

use super::arquivo::{malformado, u16_em, u32_em, u8_em, Arquivo, Versao};
use crate::erro::Resultado;

/// O Access para em 255 campos e 32 índices; as relações acrescentam índices.
const MAX_CAMPOS: usize = 255;
const MAX_INDICES: usize = 1000;
const MAX_PAGINAS: usize = 256;
const CAMPOS_POR_INDICE: usize = 10;

pub(super) const LOGICO: u8 = 0x01;
pub(super) const DECIMAL: u8 = 0x10;

#[derive(Debug, Clone)]
pub(super) struct Campo {
    pub(super) nome: String,
    pub(super) tipo: u8,
    /// Conta os campos já apagados; é a posição na marca de nulos.
    pub(super) numero: u16,
    pub(super) fixo: bool,
    /// Onde o valor começa no registro, se é fixo.
    pub(super) deslocamento: u16,
    /// Posição entre os variáveis, se não é.
    pub(super) posicao_variavel: u16,
    pub(super) tamanho: u16,
    /// Casas do decimal.
    pub(super) escala: u8,
}

#[derive(Debug)]
pub(super) struct IndiceDaTabela {
    pub(super) nome: String,
    pub(super) campos: Vec<String>,
    pub(super) unico: bool,
    pub(super) ignora_nulos: bool,
    pub(super) primario: bool,
}

#[derive(Debug)]
pub(super) struct Definicao {
    pub(super) linhas: u32,
    pub(super) campos: Vec<Campo>,
    pub(super) indices: Vec<IndiceDaTabela>,
    pub(super) paginas: Vec<u32>,
}

pub(super) fn ler(a: &Arquivo, pagina: u32) -> Resultado<Definicao> {
    let b = &juntar(a, pagina)?;
    let v = a.versao();
    let total = usize::from(u16_em(b, v.escolher(25, 45))?);
    let logicos = u32_em(b, v.escolher(27, 47))? as usize;
    let fisicos = u32_em(b, v.escolher(31, 51))? as usize;
    if total > MAX_CAMPOS || logicos > MAX_INDICES || fisicos > MAX_INDICES {
        return Err(malformado(
            "a definição da tabela tem contagens impossíveis",
        ));
    }
    let mut em = v.escolher(43 + fisicos * 8, 63 + fisicos * 12);

    let mut campos = Vec::with_capacity(total);
    for _ in 0..total {
        campos.push(ler_campo(b, em, v)?);
        em += v.escolher(18, 25);
    }
    for campo in &mut campos {
        campo.nome = ler_nome(a, b, &mut em)?;
    }
    let inicio_fisicos = em;
    let tamanho_fisico = v.escolher(39, 52);
    em += fisicos * tamanho_fisico;

    let mut indices = Vec::new();
    for _ in 0..logicos {
        let bloco = em + v.escolher(0, 4);
        em += v.escolher(20, 28);
        let fisico = u32_em(b, bloco + 4)? as usize;
        // O tipo 2 é das relações entre tabelas, e repete um índice que já está aqui.
        let tipo = u8_em(b, bloco + 19)?;
        if tipo == 2 {
            indices.push(None);
            continue;
        }
        if fisico >= fisicos {
            return Err(malformado("um índice aponta para o vazio"));
        }
        let onde = inicio_fisicos + fisico * tamanho_fisico;
        indices.push(Some(ler_indice(b, onde, v, &campos, tipo == 1)?));
    }
    for indice in &mut indices {
        let nome = ler_nome(a, b, &mut em)?;
        if let Some(i) = indice {
            i.nome = nome;
        }
    }
    Ok(Definicao {
        linhas: u32_em(b, v.escolher(12, 16))?,
        campos,
        indices: indices.into_iter().flatten().collect(),
        paginas: a.paginas_do_mapa(u32_em(b, v.escolher(35, 55))?)?,
    })
}

/// Definição grande continua em outras páginas, cada uma com 8 bytes de cabeçalho.
fn juntar(a: &Arquivo, pagina: u32) -> Resultado<Vec<u8>> {
    let mut junto = Vec::new();
    let mut proxima = pagina;
    for i in 0..MAX_PAGINAS {
        let p = a.pagina(proxima)?;
        if p[0] != 2 {
            return Err(malformado(format!(
                "a página {proxima} não é a definição de uma tabela"
            )));
        }
        junto.extend_from_slice(if i == 0 { &p } else { &p[8..] });
        proxima = u32_em(&p, 4)?;
        if proxima == 0 {
            return Ok(junto);
        }
    }
    Err(malformado("a definição da tabela não acaba"))
}

fn ler_campo(b: &[u8], em: usize, v: Versao) -> Resultado<Campo> {
    let tipo = u8_em(b, em)?;
    Ok(Campo {
        nome: String::new(),
        tipo,
        numero: u16_em(b, em + v.escolher(1, 5))?,
        posicao_variavel: u16_em(b, em + v.escolher(3, 7))?,
        escala: match tipo {
            DECIMAL => u8_em(b, em + 12)?,
            _ => 0,
        },
        fixo: u8_em(b, em + v.escolher(13, 15))? & 1 == 1,
        deslocamento: u16_em(b, em + v.escolher(14, 21))?,
        tamanho: u16_em(b, em + v.escolher(16, 23))?,
    })
}

fn ler_nome(a: &Arquivo, b: &[u8], em: &mut usize) -> Resultado<String> {
    let (tamanho, inicio) = match a.versao() {
        Versao::Jet3 => (usize::from(u8_em(b, *em)?), *em + 1),
        Versao::Jet4 => (usize::from(u16_em(b, *em)?), *em + 2),
    };
    *em = inicio + tamanho;
    b.get(inicio..*em)
        .map(|nome| a.texto(nome))
        .ok_or_else(|| malformado("um nome não cabe na definição da tabela"))
}

fn ler_indice(
    b: &[u8],
    em: usize,
    v: Versao,
    campos: &[Campo],
    primario: bool,
) -> Resultado<IndiceDaTabela> {
    let inicio = em + v.escolher(0, 4);
    let mut nomes = Vec::new();
    for i in 0..CAMPOS_POR_INDICE {
        let numero = u16_em(b, inicio + i * 3)?;
        if numero == 0xFFFF {
            continue;
        }
        let campo = campos
            .iter()
            .find(|c| c.numero == numero)
            .ok_or_else(|| malformado("um índice usa um campo que não existe"))?;
        nomes.push(campo.nome.clone());
    }
    let marcas = u8_em(b, em + v.escolher(38, 46))?;
    Ok(IndiceDaTabela {
        nome: String::new(),
        campos: nomes,
        unico: marcas & 1 != 0,
        ignora_nulos: marcas & 2 != 0,
        primario,
    })
}
