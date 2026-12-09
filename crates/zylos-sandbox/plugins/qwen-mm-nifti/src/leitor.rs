//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615) e de trechos do nibabel (MIT) / numpy (BSD-3). Este arquivo foi modificado: reescrito em Rust para o zylos (F39.109).
use crate::cabecalho::Cru;
use serde_json::{Map, Value};
use crate::py::{self, PyErr};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TipoVoxel {
    U8, I8, I16, U16, I32, U32, I64, U64,
    F32, F64, F128, C64, C128, C256, Rgb24, Rgba32,
}

#[derive(Clone, Debug)]
pub struct Campos {
    pub n2: bool,
    pub dim: [i64; 8],
    pub pixdim: [f64; 8],
    pub qform_code: i64,
    pub sform_code: i64,
    pub quatern: [f64; 3],
    pub qoffset: [f64; 3],
    pub srow: [[f64; 4]; 3],
}

pub struct Imagem {
    pub campos: Campos,
    pub ndim: usize,
    pub forma: Vec<usize>,
    pub tipo: TipoVoxel,
    pub itemsize: usize,
    pub big_endian: bool,
    pub dtype_nome: String,
    pub zooms: Vec<f64>,
    pub unidade_espaco: String,
    pub unidade_tempo: String,
    pub afim: [[f64; 4]; 4],
    pub slope_inter: (Option<f64>, Option<f64>),
    pub vox_offset: usize,
    pub dados: Vec<u8>,
}

pub fn ler_arquivo(d: &Map<String, Value>) -> Result<(String, Vec<u8>), PyErr> {
    crate::cabecalho::ler_arquivo(d)
}

fn tipo_de_codigo(codigo: i64) -> Result<(TipoVoxel, usize), PyErr> {
    match codigo {
        2 => Ok((TipoVoxel::U8, 1)),
        4 => Ok((TipoVoxel::I16, 2)),
        8 => Ok((TipoVoxel::I32, 4)),
        16 => Ok((TipoVoxel::F32, 4)),
        32 => Ok((TipoVoxel::C64, 8)),
        64 => Ok((TipoVoxel::F64, 8)),
        128 => Ok((TipoVoxel::Rgb24, 3)),
        256 => Ok((TipoVoxel::I8, 1)),
        512 => Ok((TipoVoxel::U16, 2)),
        768 => Ok((TipoVoxel::U32, 4)),
        1024 => Ok((TipoVoxel::I64, 8)),
        1280 => Ok((TipoVoxel::U64, 8)),
        1536 => Ok((TipoVoxel::F128, 16)),
        1792 => Ok((TipoVoxel::C128, 16)),
        2048 => Ok((TipoVoxel::C256, 32)),
        2304 => Ok((TipoVoxel::Rgba32, 4)),
        _ => Err(py::err(
            "nibabel.spatialimages.HeaderDataError",
            &format!("data code {} not recognized", codigo),
        )),
    }
}

fn nome_dtype(t: TipoVoxel, big_endian: bool) -> String {
    let (base, curto) = match t {
        TipoVoxel::U8 => ("uint8", "u1"),
        TipoVoxel::I8 => ("int8", "i1"),
        TipoVoxel::I16 => ("int16", "i2"),
        TipoVoxel::U16 => ("uint16", "u2"),
        TipoVoxel::I32 => ("int32", "i4"),
        TipoVoxel::U32 => ("uint32", "u4"),
        TipoVoxel::I64 => ("int64", "i8"),
        TipoVoxel::U64 => ("uint64", "u8"),
        TipoVoxel::F32 => ("float32", "f4"),
        TipoVoxel::F64 => ("float64", "f8"),
        TipoVoxel::F128 => ("float128", "f16"),
        TipoVoxel::C64 => ("complex64", "c8"),
        TipoVoxel::C128 => ("complex128", "c16"),
        TipoVoxel::C256 => ("complex256", "c32"),
        TipoVoxel::Rgb24 => ("uint8", "u1"),
        TipoVoxel::Rgba32 => ("uint8", "u1"),
    };
    let prefixo = match t {
        TipoVoxel::U8 | TipoVoxel::I8 | TipoVoxel::Rgb24 | TipoVoxel::Rgba32 => "",
        _ => if big_endian { ">" } else { "<" },
    };
    if big_endian && !prefixo.is_empty() {
        format!(">{}", curto)
    } else {
        base.to_string()
    }
}

fn unidades(xyzt: i64) -> (String, String) {
    let xyz = xyzt % 8;
    let t = xyzt - xyz;
    let espaco = match xyz {
        1 => "meter".to_string(),
        2 => "mm".to_string(),
        3 => "micron".to_string(),
        _ => "unknown".to_string(),
    };
    let tempo = match t {
        8 => "sec".to_string(),
        16 => "msec".to_string(),
        24 => "usec".to_string(),
        32 => "hz".to_string(),
        _ => "unknown".to_string(),
    };
    (espaco, tempo)
}

fn zooms(c: &crate::cabecalho::Cru) -> Vec<f64> {
    let ndim = c.dim[0];
    (1..=ndim as usize).map(|i| c.pixdim[i]).collect()
}

fn slope_inter(c: &crate::cabecalho::Cru) -> Result<(Option<f64>, Option<f64>), PyErr> {
    let slope = if c.n2 { c.scl_slope } else { c.scl_slope as f32 as f64 };
    let inter = if c.n2 { c.scl_inter } else { c.scl_inter as f32 as f64 };
    if slope == 0.0 || !slope.is_finite() {
        return Ok((None, None));
    }
    if !inter.is_finite() {
        return Err(py::err(
            "nibabel.spatialimages.HeaderDataError",
            &format!("Valid slope but invalid intercept {}", py::repr_float(inter)),
        ));
    }
    Ok((Some(slope), Some(inter)))
}

fn conferir(c: &Cru) -> Result<(), PyErr> {
    let sizeof_esperado = if c.n2 { 540 } else { 348 };
    if c.sizeof_hdr != sizeof_esperado {
        return Err(py::err("nibabel.spatialimages.HeaderDataError",
            &format!("sizeof_hdr should be {}", sizeof_esperado)));
    }
    if tipo_de_codigo(c.datatype).is_err() {
        return Err(py::err("nibabel.spatialimages.HeaderDataError",
            &format!("data code {} not recognized", c.datatype)));
    }
    if !c.n2 {
        let magia = String::from_utf8_lossy(&c.magic[..3]).into_owned();
        let ok = c.magic[0..4] == *b"n+1\x00" || c.magic[0..4] == *b"ni1\x00";
        if !ok {
            return Err(py::err("nibabel.spatialimages.HeaderDataError",
                &format!("magic string '{}' is not valid", magia)));
        }
        let offset = c.vox_offset;
        if offset != 0.0 {
            if c.magic[0..4] == *b"n+1\x00" && (offset as i64) < 352 {
                return Err(py::err("nibabel.spatialimages.HeaderDataError",
                    &format!("vox offset {} too low for single file nifti1", offset as i64)));
            }
            if (offset as i64) % 16 != 0 {
                return Err(py::err("nibabel.spatialimages.HeaderDataError",
                    &format!("vox offset (={}) not divisible by 16, not SPM compatible",
                        py::fmt_g(offset, 6))));
            }
        }
    }
    for (campo, codigo) in [("qform_code", c.qform_code), ("sform_code", c.sform_code)] {
        if !(0..=5).contains(&codigo) {
            return Err(py::err("nibabel.spatialimages.HeaderDataError",
                &format!("{} {} not valid", campo, codigo)));
        }
    }
    let zero = c.pixdim[1..4].iter().any(|&p| p == 0.0);
    let neg = c.pixdim[1..4].iter().any(|&p| p < 0.0);
    if zero || neg {
        let mut msgs = Vec::new();
        if zero { msgs.push("pixdim[1,2,3] should be non-zero"); }
        if neg { msgs.push("pixdim[1,2,3] should be positive"); }
        return Err(py::err("nibabel.spatialimages.HeaderDataError", &msgs.join(" and ")));
    }
    Ok(())
}
pub fn carregar(nome: &str, bytes: &[u8]) -> Result<Imagem, PyErr> {
    let dados = crate::cabecalho::reconhecer(nome, bytes)?;
    let c = crate::cabecalho::ler_cru(&dados)?;
    conferir(&c)?;
    let (tipo, itemsize) = tipo_de_codigo(c.datatype)?;
    let ndim_i = c.dim[0];
    if !(3..=4).contains(&ndim_i) {
        let forma: Vec<String> = c.dim[1..=(ndim_i.max(0) as usize).min(7)].iter().map(|d| d.to_string()).collect();
        return Err(py::err("ValueError", &format!(
            "NIfTI supports 3D or 4D images, got {}D shape {}", ndim_i, if forma.len() == 1 { format!("({},)", forma[0]) } else { format!("({})", forma.join(", ")) })));
    }
    let ndim = ndim_i as usize;
    let forma: Vec<usize> = c.dim[1..=ndim].iter().map(|&d| d as usize).collect();
    if c.dim[1..=ndim].iter().any(|&d| d < 1) {
        let fs: Vec<String> = c.dim[1..=ndim].iter().map(|d| d.to_string()).collect();
        return Err(py::err("ValueError",
            &format!("NIfTI image has an empty dimension: ({})", fs.join(", "))));
    }
    let (unidade_espaco, unidade_tempo) = unidades(c.xyzt_units);
    let slope_inter = slope_inter(&c)?;
    let campos = Campos {
        n2: c.n2, dim: c.dim, pixdim: c.pixdim,
        qform_code: c.qform_code, sform_code: c.sform_code,
        quatern: c.quatern, qoffset: c.qoffset, srow: c.srow,
    };
    let afim = crate::afim::melhor_afim(&campos)?;
    Ok(Imagem {
        campos, ndim, forma, tipo, itemsize,
        big_endian: c.big_endian,
        dtype_nome: nome_dtype(tipo, c.big_endian),
        zooms: zooms(&c),
        unidade_espaco, unidade_tempo, afim, slope_inter,
        vox_offset: c.vox_offset as usize,
        dados,
    })
}
impl Imagem {
    pub fn conferir_tamanho(&self, nome: &str) -> Result<(), PyErr> {
        let esperado: usize = self.forma.iter().product::<usize>() * self.itemsize;
        let obtido = self.dados.len().saturating_sub(self.vox_offset);
        if obtido != esperado {
            return Err(py::err("OSError", &format!(
                "Expected {} bytes, got {} bytes from {}", esperado, obtido, nome)));
        }
        Ok(())
    }
}

