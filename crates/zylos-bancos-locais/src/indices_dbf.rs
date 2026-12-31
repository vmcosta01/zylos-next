//! Índices de dBase (`.ndx`) e FoxPro (`.cdx`). Só pista de como o programa procura: um índice
//! velho ou estragado não muda o que se lê da tabela.

use std::io::Read;
use std::path::Path;

use crate::erro::{ClasseErro, ErroBanco, Resultado};
use crate::Indice;

const PAGINA: usize = 512;
const ETIQUETA: usize = 1024;
const TETO: u64 = 256 * 1024 * 1024;

fn malformado() -> ErroBanco {
    ErroBanco::novo(
        ClasseErro::Malformado,
        "índice estragado",
        "reindexe no próprio programa",
    )
}

fn le<const N: usize>(b: &[u8], em: usize) -> Resultado<[u8; N]> {
    em.checked_add(N)
        .and_then(|fim| b.get(em..fim))
        .and_then(|b| b.try_into().ok())
        .ok_or_else(malformado)
}

fn u16_em(b: &[u8], em: usize) -> Resultado<usize> {
    Ok(usize::from(u16::from_le_bytes(le(b, em)?)))
}

/// Texto até o zero; expressão só vale se der para ler.
fn texto(b: &[u8]) -> Resultado<String> {
    let t = b.split(|b| *b == 0).next().unwrap_or_default();
    let t = String::from_utf8_lossy(t).trim().to_string();
    if t.is_empty() || t.chars().any(char::is_control) {
        return Err(malformado());
    }
    Ok(t)
}

fn ndx(b: &[u8]) -> Resultado<Indice> {
    if !(1..=100).contains(&u16_em(b, 12)?) {
        return Err(malformado());
    }
    let [unico] = le(b, 23)?;
    Ok(Indice {
        nome: String::new(),
        expressao: texto(b.get(24..PAGINA).ok_or_else(malformado)?)?,
        filtro: None,
        unico: unico != 0,
        garantido: false,
    })
}

/// Um `.cdx` é um índice de etiquetas: a chave é o nome e o "registro" é onde está o cabeçalho.
fn cdx(b: &[u8]) -> Resultado<Vec<Indice>> {
    let chave = u16_em(b, 12)?;
    if !(1..=240).contains(&chave) {
        return Err(malformado());
    }
    let pagina = |em: u32| {
        let em = em as usize;
        em.checked_add(PAGINA)
            .and_then(|fim| b.get(em..fim))
            .ok_or_else(malformado)
    };
    // Cada página só pode ser vista uma vez: passou disso, há um ciclo.
    let mut resta = b.len() / PAGINA;
    let mut proxima = |em: u32| {
        resta = resta.checked_sub(1).ok_or_else(malformado)?;
        pagina(em)
    };
    let mut p = proxima(u32::from_le_bytes(le(b, 0)?))?;
    while u16_em(p, 0)? & 2 == 0 {
        // Nó interno: chave, registro e filho, os dois últimos com o byte alto primeiro.
        p = proxima(u32::from_be_bytes(le(p, 12 + chave + 4)?))?;
    }
    let mut achados = Vec::new();
    loop {
        achados.extend(folha(b, p, chave)?);
        match u32::from_le_bytes(le(p, 8)?) {
            u32::MAX => return Ok(achados),
            irma => p = proxima(irma)?,
        }
    }
}

/// As entradas são compactadas: quantas letras repetem da anterior e quantos brancos sobram.
/// Os pedaços novos das chaves vêm do fim da página para o começo.
fn folha(b: &[u8], p: &[u8], chave: usize) -> Resultado<Vec<Indice>> {
    let mascara = u64::from(u32::from_le_bytes(le(p, 14)?));
    let [mascara_dup, mascara_sobra, bits_reg, bits_dup, _, largura] = le(p, 18)?;
    let largura = usize::from(largura);
    if !(1..=8).contains(&largura) || u32::from(bits_reg) + u32::from(bits_dup) >= 64 {
        return Err(malformado());
    }
    let mut achados = Vec::new();
    let mut anterior: Vec<u8> = Vec::new();
    let mut fim = PAGINA;
    for i in 0..u16_em(p, 2)? {
        let em = 24 + i * largura;
        let mut bruto = [0u8; 8];
        bruto[..largura].copy_from_slice(p.get(em..em + largura).ok_or_else(malformado)?);
        let v = u64::from_le_bytes(bruto);
        let dup = (v >> bits_reg) as usize & usize::from(mascara_dup);
        let sobra = (v >> (bits_reg + bits_dup)) as usize & usize::from(mascara_sobra);
        let novos = chave.checked_sub(dup + sobra).ok_or_else(malformado)?;
        let inicio = fim.checked_sub(novos).ok_or_else(malformado)?;
        let mut nome = anterior.get(..dup).ok_or_else(malformado)?.to_vec();
        nome.extend(&p[inicio..fim]);
        fim = inicio;
        achados.push(etiqueta(b, (v & mascara) as usize, &nome)?);
        // As letras repetidas contam também os brancos do fim.
        nome.resize(chave, b' ');
        anterior = nome;
    }
    Ok(achados)
}

fn etiqueta(b: &[u8], em: usize, nome: &[u8]) -> Resultado<Indice> {
    let t = em
        .checked_add(ETIQUETA)
        .and_then(|fim| b.get(em..fim))
        .ok_or_else(malformado)?;
    let opcoes = u16_em(t, 14)?;
    let (filtro, expressao) = (u16_em(t, 506)?, u16_em(t, 510)?);
    let meio = PAGINA + expressao;
    Ok(Indice {
        nome: texto(nome)?,
        expressao: texto(t.get(PAGINA..meio).ok_or_else(malformado)?)?,
        // Um filtro de um byte é só o zero do fim.
        filtro: (filtro > 1)
            .then(|| texto(t.get(meio..meio + filtro).ok_or_else(malformado)?))
            .transpose()?,
        unico: opcoes & 1 != 0,
        garantido: opcoes & 4 != 0,
    })
}

/// Os índices que dá para ler ao lado da tabela: `<nome>.cdx` e `<nome>.ndx`.
pub(crate) fn ao_lado(dbf: &Path) -> Vec<Indice> {
    let (Some(pasta), Some(base)) = (dbf.parent(), dbf.file_stem()) else {
        return Vec::new();
    };
    let mut achados = Vec::new();
    for e in std::fs::read_dir(pasta).into_iter().flatten().flatten() {
        let caminho = e.path();
        let ext = caminho
            .extension()
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();
        let do_mesmo = caminho
            .file_stem()
            .is_some_and(|b| b.eq_ignore_ascii_case(base));
        // `file_type` não segue link: um link sairia da pasta autorizada.
        if !do_mesmo || (ext != "cdx" && ext != "ndx") || !e.file_type().is_ok_and(|t| t.is_file())
        {
            continue;
        }
        let mut b = Vec::new();
        let lido = std::fs::File::open(&caminho).and_then(|f| f.take(TETO).read_to_end(&mut b));
        if lido.is_err() {
            continue;
        }
        if ext == "cdx" {
            achados.extend(cdx(&b).unwrap_or_default());
        } else {
            achados.extend(ndx(&b));
        }
    }
    achados
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;

    /// Um `.cdx` com CODIGO (garantido) e CODNOME (filtro), folha apontada por um nó interno.
    pub(crate) fn montar_cdx() -> Vec<u8> {
        let mut b = vec![0u8; 4096];
        b[0..4].copy_from_slice(&3072u32.to_le_bytes());
        b[12] = 10;
        let mut etiqueta = |em: usize, opcoes: u8, expressao: &str, filtro: &str| {
            b[em + 14] = opcoes;
            b[em + 506] = filtro.len() as u8 + 1;
            b[em + 510] = expressao.len() as u8 + 1;
            let texto = format!("{expressao}\0{filtro}\0");
            b[em + 512..em + 512 + texto.len()].copy_from_slice(texto.as_bytes());
        };
        etiqueta(1024, 4, "CODIGO", "");
        etiqueta(2048, 1, "UPPER(NOME)", "ATIVO");
        let no = &mut b[3072..3584];
        no[0] = 1;
        no[2] = 1;
        no[12 + 14..12 + 18].copy_from_slice(&3584u32.to_be_bytes());
        let folha = &mut b[3584..4096];
        folha[0] = 2;
        folha[2] = 2;
        folha[4..12].fill(0xFF);
        folha[14..18].copy_from_slice(&0xFFFFu32.to_le_bytes());
        folha[18..24].copy_from_slice(&[0x0F, 0x0F, 16, 4, 4, 3]);
        // CODIGO: 6 letras novas, 4 brancos. CODNOME: repete COD, 4 novas, 3 brancos.
        folha[24..27].copy_from_slice(&[0x00, 0x04, 0x40]);
        folha[27..30].copy_from_slice(&[0x00, 0x08, 0x33]);
        folha[506..512].copy_from_slice(b"CODIGO");
        folha[502..506].copy_from_slice(b"NOME");
        b
    }

    #[test]
    fn cdx_com_duas_etiquetas() {
        let i = cdx(&montar_cdx()).unwrap();
        let nomes: Vec<_> = i
            .iter()
            .map(|i| (i.nome.as_str(), i.expressao.as_str()))
            .collect();
        assert_eq!(nomes, [("CODIGO", "CODIGO"), ("CODNOME", "UPPER(NOME)")]);
        assert!(i[0].garantido && !i[0].unico && i[0].filtro.is_none());
        assert!(!i[1].garantido && i[1].unico);
        assert_eq!(i[1].filtro.as_deref(), Some("ATIVO"));
    }

    #[test]
    fn ndx_simples() {
        let mut b = vec![0u8; 1024];
        b[12] = 6;
        b[23] = 1;
        b[24..30].copy_from_slice(b"CODIGO");
        let i = ndx(&b).unwrap();
        assert!(i.unico && i.expressao == "CODIGO");
        assert!(ndx(&b[..100]).is_err());
    }

    #[test]
    fn ciclo_corte_e_lixo_dao_erro() {
        let bom = montar_cdx();
        let mut ciclo = bom.clone();
        ciclo[3584 + 8..3584 + 12].copy_from_slice(&3584u32.to_le_bytes());
        assert!(cdx(&ciclo).is_err());
        for n in 0..bom.len() {
            assert!(cdx(&bom[..n]).is_err());
            // Um byte trocado não pode derrubar o leitor.
            let mut b = bom.clone();
            b[n] = 0xFF;
            let _ = cdx(&b);
        }
    }
}
