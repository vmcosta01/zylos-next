//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615) e de trechos do nibabel (MIT) / numpy (BSD-3). Este arquivo foi modificado: reescrito em Rust para o zylos (F39.109).
use serde_json::{Map, Value};

use crate::py::{self, PyErr};

fn b64_estrito(s: &str) -> Option<Vec<u8>> {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut tabela = [255u8; 256];
    let mut i = 0;
    while i < 64 {
        tabela[T[i] as usize] = i as u8;
        i += 1;
    }
    let b = s.as_bytes();
    let mut fim = b.len();
    while fim > 0 && b[fim - 1] == b'=' {
        fim -= 1;
    }
    let n_pad = b.len() - fim;
    if n_pad > 2 || (b.len() % 4) != 0 {
        return None;
    }
    for k in fim..b.len() {
        if b[k] != b'=' {
            return None;
        }
    }
    let mut saida = Vec::with_capacity(b.len() / 4 * 3);
    let mut acc: u32 = 0;
    let mut nbits = 0u32;
    for k in 0..fim {
        let v = tabela[b[k] as usize];
        if v == 255 {
            return None;
        }
        acc = (acc << 6) | v as u32;
        nbits += 6;
        if nbits >= 8 {
            nbits -= 8;
            saida.push((acc >> nbits) as u8);
            acc &= (1 << nbits) - 1;
        }
    }
    let esperado = b.len() / 4 * 3 - n_pad;
    if saida.len() != esperado {
        return None;
    }
    Some(saida)
}

pub fn ler_arquivo(d: &Map<String, Value>) -> Result<(String, Vec<u8>), PyErr> {
    let a = match d.get("arquivo") {
        Some(Value::Object(o)) => o,
        _ => return Err(py::err("EntradaInvalidaError", "arquivo precisa ser {nome, b64}")),
    };
    let nome_v = a.get("nome");
    let b64_v = a.get("b64");
    let (nome, b64) = match (nome_v, b64_v) {
        (Some(Value::String(n)), Some(Value::String(b))) => (n, b),
        _ => return Err(py::err("EntradaInvalidaError", "arquivo precisa ser {nome, b64}")),
    };
    let nome = match nome.rsplit('/').next() {
        Some(n) if !n.is_empty() && n != "." && n != ".." => n.to_string(),
        _ => return Err(py::err("EntradaInvalidaError", "nome inválido")),
    };
    let dados = match b64_estrito(b64) {
        Some(v) => v,
        None => return Err(py::err("EntradaInvalidaError", "b64 inválido")),
    };
    Ok((nome, dados))
}

fn extensao_valida(nome: &str) -> bool {
    let baixo = nome.to_ascii_lowercase();
    baixo.ends_with(".nii") || baixo.ends_with(".nii.gz")
}

fn magic_nifti1(b: &[u8]) -> bool {
    if b.len() < 348 {
        return false;
    }
    let tam = i32::from_le_bytes([b[0], b[1], b[2], b[3]]) == 348 || i32::from_be_bytes([b[0], b[1], b[2], b[3]]) == 348;
    let m = &b[344..348];
    let magic = m == b"ni1\0" || m == b"n+1\0";
    tam && magic
}

fn magic_nifti2(b: &[u8]) -> bool {
    if b.len() < 4 {
        return false;
    }
    let lidos = i32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    let trocados = i32::from_be_bytes([b[0], b[1], b[2], b[3]]);
    if lidos == 540 || trocados == 540 {
        return b.len() >= 540;
    }
    false
}

pub fn reconhecer(nome: &str, bytes: &[u8]) -> Result<Vec<u8>, PyErr> {
    if bytes.is_empty() {
        return Err(py::err("nibabel.filebasedimages.ImageFileError", format!("Empty file: '{}'", nome)));
    }
    let msg_erro = format!("Cannot work out file type of \"{}\"", nome);
    if !extensao_valida(nome) {
        return Err(py::err("nibabel.filebasedimages.ImageFileError", &msg_erro));
    }
    let baixo = nome.to_ascii_lowercase();
    let mut dados: Vec<u8> = bytes.to_vec();
    if baixo.ends_with(".gz") {
        if bytes.len() < 2 || bytes[0] != 0x1f || bytes[1] != 0x8b {
            return Err(py::err(
                "nibabel.filebasedimages.ImageFileError",
                &format!("File {} is not a gzip file", nome),
            ));
        }
        let flg = *bytes.get(3).unwrap_or(&0);
        let mut hpos = 10usize;
        if flg & 4 != 0 {
            if bytes.len() < hpos + 2 { return Err(py::err("nibabel.filebasedimages.ImageFileError", &msg_erro)); }
            hpos += 2 + u16::from_le_bytes([bytes[hpos], bytes[hpos + 1]]) as usize;
        }
        if flg & 8 != 0 { while hpos < bytes.len() && bytes[hpos] != 0 { hpos += 1; } hpos += 1; }
        if flg & 16 != 0 { while hpos < bytes.len() && bytes[hpos] != 0 { hpos += 1; } hpos += 1; }
        if flg & 2 != 0 { hpos += 8; }
        if hpos > bytes.len() { return Err(py::err("nibabel.filebasedimages.ImageFileError", &msg_erro)); }
        dados = match miniz_oxide::inflate::decompress_to_vec(&bytes[hpos..]) {
            Ok(v) if !v.is_empty() => v,
            _ => match miniz_oxide::inflate::decompress_to_vec_zlib(bytes) {
                Ok(v) if !v.is_empty() => v,
                _ => {
                    return Err(py::err(
                        "nibabel.filebasedimages.ImageFileError",
                        &msg_erro,
                    ))
                }
            },
        };
    }
    if dados.is_empty() {
        return Err(py::err("nibabel.filebasedimages.ImageFileError", &msg_erro));
    }
    if magic_nifti1(&dados) || magic_nifti2(&dados) {
        return Ok(dados);
    }
    Err(py::err("nibabel.filebasedimages.ImageFileError", &msg_erro))
}

pub struct Cru { pub n2: bool, pub big_endian: bool, pub sizeof_hdr: i64, pub datatype: i64, pub bitpix: i64, pub dim: [i64; 8], pub pixdim: [f64; 8], pub vox_offset: f64, pub scl_slope: f64, pub scl_inter: f64, pub xyzt_units: i64, pub qform_code: i64, pub sform_code: i64, pub quatern: [f64; 3], pub qoffset: [f64; 3], pub srow: [[f64; 4]; 3], pub magic: [u8; 4] }

fn i16_em(b: &[u8], be: bool) -> i64 { let a = if be { [b[1], b[0]] } else { [b[0], b[1]] }; i16::from_le_bytes(a) as i64 }
fn i32_em(b: &[u8], be: bool) -> i64 { let a = if be { [b[3], b[2], b[1], b[0]] } else { [b[0], b[1], b[2], b[3]] }; i32::from_le_bytes(a) as i64 }
fn i64_em(b: &[u8], be: bool) -> i64 { let mut a = [0u8; 8]; for i in 0..8 { a[i] = if be { b[7 - i] } else { b[i] } } i64::from_le_bytes(a) }
fn f32_em(b: &[u8], be: bool) -> f64 { let a = if be { [b[3], b[2], b[1], b[0]] } else { [b[0], b[1], b[2], b[3]] }; f32::from_le_bytes(a) as f64 }
fn f64_em(b: &[u8], be: bool) -> f64 { let mut a = [0u8; 8]; for i in 0..8 { a[i] = if be { b[7 - i] } else { b[i] } } f64::from_le_bytes(a) }

pub fn ler_cru(dados: &[u8]) -> Result<Cru, PyErr> {
    let n1 = magic_nifti1(dados);
    if !n1 && !magic_nifti2(dados) {
        return Err(py::err("nibabel.filebasedimages.ImageFileError", "Cannot work out file type"));
    }
    let n2 = !n1;
    let tam: i64 = if n2 { 540 } else { 348 };
    let dim0 = if n2 { i64_em(&dados[16..24], false) } else { i16_em(&dados[40..42], false) };
    let be = if dim0 == 0 {
        i32_em(&dados[0..4], true) == tam
    } else {
        !(1..=7).contains(&dim0)
    };
    let mut c = Cru { n2, big_endian: be, sizeof_hdr: if n2 { 540 } else { 348 }, datatype: 0, bitpix: 0, dim: [0; 8], pixdim: [0.0; 8], vox_offset: 0.0, scl_slope: 0.0, scl_inter: 0.0, xyzt_units: 0, qform_code: 0, sform_code: 0, quatern: [0.0; 3], qoffset: [0.0; 3], srow: [[0.0; 4]; 3], magic: [0; 4] };
    if !n2 {
        c.datatype = i16_em(&dados[70..72], be);
        c.bitpix = i16_em(&dados[72..74], be);
        for i in 0..8 { c.dim[i] = i16_em(&dados[40 + 2 * i..42 + 2 * i], be); }
        for i in 0..8 { c.pixdim[i] = f32_em(&dados[76 + 4 * i..80 + 4 * i], be); }
        c.vox_offset = f32_em(&dados[108..112], be);
        c.scl_slope = f32_em(&dados[112..116], be);
        c.scl_inter = f32_em(&dados[116..120], be);
        c.xyzt_units = dados[123] as i64;
        c.qform_code = i16_em(&dados[252..254], be);
        c.sform_code = i16_em(&dados[254..256], be);
        for i in 0..3 { c.quatern[i] = f32_em(&dados[256 + 4 * i..260 + 4 * i], be); }
        for i in 0..3 { c.qoffset[i] = f32_em(&dados[268 + 4 * i..272 + 4 * i], be); }
        for r in 0..3 { for i in 0..4 { c.srow[r][i] = f32_em(&dados[280 + 16 * r + 4 * i..284 + 16 * r + 4 * i], be); } }
        c.magic.copy_from_slice(&dados[344..348]);
    } else {
        c.datatype = i16_em(&dados[12..14], be);
        c.bitpix = i16_em(&dados[14..16], be);
        for i in 0..8 { c.dim[i] = i64_em(&dados[16 + 8 * i..24 + 8 * i], be); }
        for i in 0..8 { c.pixdim[i] = f64_em(&dados[104 + 8 * i..112 + 8 * i], be); }
        c.vox_offset = i64_em(&dados[168..176], be) as f64;
        c.scl_slope = f64_em(&dados[176..184], be);
        c.scl_inter = f64_em(&dados[184..192], be);
        c.qform_code = i32_em(&dados[344..348], be);
        c.sform_code = i32_em(&dados[348..352], be);
        for i in 0..3 { c.quatern[i] = f64_em(&dados[352 + 8 * i..360 + 8 * i], be); }
        for i in 0..3 { c.qoffset[i] = f64_em(&dados[376 + 8 * i..384 + 8 * i], be); }
        for r in 0..3 { for i in 0..4 { c.srow[r][i] = f64_em(&dados[400 + 32 * r + 8 * i..408 + 32 * r + 8 * i], be); } }
        c.xyzt_units = i32_em(&dados[500..504], be);
        c.magic.copy_from_slice(&dados[4..8]);
    }
    Ok(c)
}

