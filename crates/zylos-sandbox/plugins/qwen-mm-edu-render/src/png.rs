//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615). Este arquivo foi
//! modificado: reescrito em Rust para o zylos (F39.109, lote 9c).
use crate::py::*;
use serde_json::{Map, Value};

pub type Quadro = (u32, u32, Vec<u8>);

/// O laço do adaptador sobre `quadros` (já sabemos que é objeto): chave → None (null) ou Some(png_rgb(b64decode(v))).
pub fn decodificar_quadros(q: &Map<String, Value>) -> Result<Vec<(String, Option<Quadro>)>, PyErr> {
    let mut decodificados = Vec::new();
    for (k, v) in q.iter() {
        if v.is_null() {
            decodificados.push((k.clone(), None));
            continue;
        }
        let texto = match v.as_str() {
            Some(t) => t,
            None => {
                return Err(err(
                    "EntradaInvalidaError",
                    "quadro precisa ser texto base64 ou null",
                ))
            }
        };
        let bruto = match b64_estrito(texto) {
            Some(b) => b,
            None => {
                return Err(err(
                    "EntradaInvalidaError",
                    "quadro com base64 inv\u{e1}lido",
                ))
            }
        };
        decodificados.push((k.clone(), Some(png_rgb(&bruto)?)));
    }
    Ok(decodificados)
}

/// base64.b64decode(s, validate=True): alfabeto padrão, padding '=' obrigatório e correto,
/// nenhum outro caractere, nada depois do padding, só ASCII. None em qualquer falha.
pub fn b64_estrito(s: &str) -> Option<Vec<u8>> {
    if !s.is_ascii() || s.len() % 4 != 0 {
        return None;
    }
    let bytes = s.as_bytes();
    let mut pad = 0usize;
    if bytes.len() > 0 && bytes[bytes.len() - 1] == b'=' {
        pad += 1;
        if bytes.len() > 1 && bytes[bytes.len() - 2] == b'=' {
            pad += 1;
        }
    }
    for &b in bytes.iter() {
        let ok = b.is_ascii_uppercase()
            || b.is_ascii_lowercase()
            || b.is_ascii_digit()
            || b == b'+'
            || b == b'/'
            || b == b'=';
        if !ok {
            return None;
        }
    }
    for i in 0..bytes.len() - pad {
        if bytes[i] == b'=' {
            return None;
        }
    }
    if bytes.is_empty() {
        return Some(Vec::new());
    }
    if pad == bytes.len() {
        return None;
    }
    let mut tabela = [255u8; 256];
    let alfabeto = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    for (i, &c) in alfabeto.iter().enumerate() {
        tabela[c as usize] = i as u8;
    }
    let mut out = Vec::with_capacity(bytes.len() / 4 * 3);
    let grupos = bytes.len() / 4;
    for g in 0..grupos {
        let quad = &bytes[g * 4..g * 4 + 4];
        let ultimo = g == grupos - 1;
        let n_data = if ultimo { 4 - pad } else { 4 };
        for i in 0..4 {
            if i >= n_data {
                break;
            }
            if quad[i] == b'=' {
                return None;
            }
        }
        let mut acc: u32 = 0;
        for i in 0..4 {
            let v = if i >= n_data {
                0
            } else {
                tabela[quad[i] as usize]
            };
            if i < n_data && v == 255 {
                return None;
            }
            acc = (acc << 6) | v as u32;
        }
        out.push(((acc >> 16) & 0xFF) as u8);
        if n_data >= 2 {
            out.push(((acc >> 8) & 0xFF) as u8);
        }
        if n_data >= 3 {
            out.push((acc & 0xFF) as u8);
        }
    }
    Some(out)
}

/// Decodifica PNG RGB 8 bits sem entrelaçamento: (largura, altura, bytes rgb24).
pub fn png_rgb(dados: &[u8]) -> Result<Quadro, PyErr> {
    if dados.len() < 8 || dados[..8] != [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A] {
        return Err(err("EntradaInvalidaError", "quadro n\u{e3}o \u{e9} PNG"));
    }
    let mut pos: u64 = 8;
    let mut ihdr: Option<[u32; 7]> = None;
    let mut idat: Vec<u8> = Vec::new();
    let total: u64 = dados.len() as u64;
    while pos + 8 <= total {
        let cab = &dados[pos as usize..(pos + 8) as usize];
        let n = ((cab[0] as u64) << 24)
            | ((cab[1] as u64) << 16)
            | ((cab[2] as u64) << 8)
            | (cab[3] as u64);
        let tipo = [cab[4], cab[5], cab[6], cab[7]];
        let fim = pos + 8 + n;
        let corpo: &[u8] = if fim <= total {
            &dados[(pos + 8) as usize..fim as usize]
        } else {
            &dados[(pos + 8) as usize..]
        };
        if &tipo == b"IHDR" {
            if corpo.len() != 13 {
                return Err(err("error", "unpack requires a buffer of 13 bytes"));
            }
            let u32be = |b: &[u8]| {
                ((b[0] as u32) << 24) | ((b[1] as u32) << 16) | ((b[2] as u32) << 8) | (b[3] as u32)
            };
            ihdr = Some([
                u32be(&corpo[0..4]),
                u32be(&corpo[4..8]),
                corpo[8] as u32,
                corpo[9] as u32,
                corpo[10] as u32,
                corpo[11] as u32,
                corpo[12] as u32,
            ]);
        } else if &tipo == b"IDAT" {
            idat.extend_from_slice(corpo);
        } else if &tipo == b"IEND" {
            break;
        }
        pos += 12 + n;
    }
    let hdr = match ihdr {
        Some(h) => h,
        None => {
            return Err(err(
                "EntradaInvalidaError",
                "quadro precisa ser PNG RGB 8 bits sem entrela\u{e7}amento",
            ))
        }
    };
    if hdr[2] != 8 || hdr[3] != 2 || hdr[6] != 0 {
        return Err(err(
            "EntradaInvalidaError",
            "quadro precisa ser PNG RGB 8 bits sem entrela\u{e7}amento",
        ));
    }
    let w = hdr[0];
    let h = hdr[1];
    let cru = match miniz_oxide::inflate::decompress_to_vec_zlib(&idat) {
        Ok(c) => c,
        Err(_) => return Err(err("EntradaInvalidaError", "quadro PNG corrompido")),
    };
    let linha: u64 = (w as u64) * 3;
    let esperado: u64 = h as u64 * (linha + 1);
    if cru.len() as u64 != esperado {
        return Err(err("EntradaInvalidaError", "quadro PNG corrompido"));
    }
    let linha_us = linha as usize;
    let mut out = vec![0u8; (h as u64 * linha) as usize];
    let mut ant = vec![0u8; linha_us];
    for y in 0..h as usize {
        let base = y * (linha_us + 1);
        let f = cru[base];
        let mut lin = cru[base + 1..base + linha_us + 1].to_vec();
        if f == 0 {
            out[y * linha_us..(y + 1) * linha_us].copy_from_slice(&lin);
            ant = lin;
            continue;
        }
        for i in 0..linha_us {
            let a = if i >= 3 { lin[i - 3] } else { 0 };
            let b = ant[i];
            let c = if i >= 3 { ant[i - 3] } else { 0 };
            let p: u8 = match f {
                1 => a,
                2 => b,
                3 => (((a as u32) + (b as u32)) / 2) as u8,
                4 => {
                    let ai = a as i16;
                    let bi = b as i16;
                    let ci = c as i16;
                    let pa = (bi - ci).abs();
                    let pb = (ai - ci).abs();
                    let pc = (ai + bi - 2 * ci).abs();
                    if pa <= pb && pa <= pc {
                        a
                    } else if pb <= pc {
                        b
                    } else {
                        c
                    }
                }
                _ => return Err(err("EntradaInvalidaError", "quadro PNG corrompido")),
            };
            lin[i] = lin[i].wrapping_add(p);
        }
        out[y * linha_us..(y + 1) * linha_us].copy_from_slice(&lin);
        ant = lin;
    }
    Ok((w, h, out))
}
