//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615) e de trechos do nibabel (MIT) / numpy (BSD-3). Este arquivo foi modificado: reescrito em Rust para o zylos (F39.109).
use crate::py::{self, PyErr};
use crate::leitor::{Imagem, TipoVoxel};

pub struct Vol3 {
    pub forma: [usize; 3],
    pub v: Vec<f64>,
}

fn ler_f32(b: &[u8], be: bool) -> f64 {
    let a: [u8; 4] = [b[0], b[1], b[2], b[3]];
    let x = if be { f32::from_be_bytes(a) } else { f32::from_le_bytes(a) };
    x as f64
}

fn ler_f64(b: &[u8], be: bool) -> f64 {
    let mut a = [0u8; 8];
    a.copy_from_slice(&b[0..8]);
    if be { f64::from_be_bytes(a) } else { f64::from_le_bytes(a) }
}

fn ler_i64(b: &[u8], be: bool, largura: usize, sem_sinal: bool) -> f64 {
    let mut v: u64 = 0;
    for k in 0..largura {
        let byte = if be { b[k] } else { b[largura - 1 - k] };
        v = (v << 8) | byte as u64;
    }
    let desl = 64 - 8 * largura as u32;
    if sem_sinal {
        v as f64
    } else {
        (((v << desl) as i64) >> desl) as f64
    }
}

pub fn ler_volume(img: &Imagem, volume: Option<usize>) -> Result<Vol3, PyErr> {
    let tipo_err = || py::err("TypeError", "tipo de voxel sem suporte");
    match img.tipo {
        TipoVoxel::F128 | TipoVoxel::C256 | TipoVoxel::Rgb24 | TipoVoxel::Rgba32 => {
            return Err(tipo_err());
        }
        _ => {}
    }
    let forma4 = img.forma.len() == 4;
    let forma: [usize; 3] = [
        img.forma[0],
        img.forma[1],
        img.forma[2],
    ];
    let nv = if forma4 { img.forma[3] } else { 1 };
    let volume = match volume {
        None => 0,
        Some(v) => {
            if !forma4 && v != 0 {
                return Err(py::err(
                    "IndexError",
                    "too many indices for array",
                ));
            }
            if v >= nv {
                return Err(py::err(
                    "IndexError",
                    "index out of bounds for axis 3 with size",
                ));
            }
            v
        }
    };
    let f0 = forma[0];
    let f1 = forma[1];
    let f2 = forma[2];
    let n_vox = f0 * f1 * f2;
    let item = img.itemsize;
    let base = img.vox_offset + volume * n_vox * item;
    let (slope, inter) = match img.slope_inter {
        (None, _) => (1.0, 0.0),
        (_, None) => (1.0, 0.0),
        (Some(s), Some(i)) => (s, i),
    };
    let cru_igual = slope == 1.0 && inter == 0.0;
    let dados = &img.dados;
    let total = base.checked_add(n_vox.checked_mul(item).ok_or_else(|| py::err("MemoryError", "volume muito grande"))?).ok_or_else(|| py::err("MemoryError", "volume muito grande"))?;
    if total > dados.len() {
        return Err(py::err("OSError", "dados insuficientes no arquivo"));
    }
    let mut v = Vec::with_capacity(n_vox);
    let be = img.big_endian;
    let complexo = matches!(img.tipo, TipoVoxel::C64 | TipoVoxel::C128);
    let escala_complexa = complexo && !cru_igual;
    let mut i = 0usize;
    while i < n_vox {
        let off = base + i * item;
        let b = &dados[off..off + item];
        let x: f64 = match img.tipo {
            TipoVoxel::C64 => {
                let re = ler_f32(b, be);
                let im = ler_f32(&b[4..], be);
                if cru_igual {
                    ((re * re + im * im).sqrt() as f32) as f64
                } else {
                    (re * slope + inter).hypot(im * slope)
                }
            }
            TipoVoxel::C128 => {
                let re = ler_f64(b, be);
                let im = ler_f64(&b[8..], be);
                if cru_igual {
                    re.hypot(im)
                } else {
                    (re * slope + inter).hypot(im * slope)
                }
            }
            _ => {
                let cru = match img.tipo {
                    TipoVoxel::U8 => b[0] as f64,
                    TipoVoxel::I8 => (b[0] as i8) as f64,
                    TipoVoxel::I16 | TipoVoxel::U16 | TipoVoxel::I32 | TipoVoxel::U32 | TipoVoxel::I64 | TipoVoxel::U64 => {
                        let sem = matches!(img.tipo, TipoVoxel::U16 | TipoVoxel::U32 | TipoVoxel::U64);
                        ler_i64(b, be, item, sem)
                    }
                    TipoVoxel::F32 => ler_f32(b, be),
                    TipoVoxel::F64 => ler_f64(b, be),
                    _ => return Err(tipo_err()),
                };
                if cru_igual {
                    cru
                } else {
                    let mut x = cru;
                    if slope != 1.0 {
                        x = x * slope;
                    }
                    if inter != 0.0 {
                        x = x + inter;
                    }
                    x
                }
            }
        };
        v.push(if complexo || !escala_complexa { x } else { x });
        i += 1;
    }
    Ok(Vol3 { forma, v })
}

pub struct Estat {
    pub metodo_exato: bool,
    pub finitos: Vec<f64>,
    pub grade: usize,
    pub voxels: usize,
    pub passo: usize,
    pub min: Option<f64>,
    pub max: Option<f64>,
}

fn passo(forma: [usize; 3], max_amostras: u64) -> usize {
    let total = forma[0] as f64 * forma[1] as f64 * forma[2] as f64;
    let mut passo = ((total / max_amostras as f64).powf(1.0 / 3.0).ceil() as usize).max(1);
    while ((forma[0] as f64 / passo as f64).ceil()
        * (forma[1] as f64 / passo as f64).ceil()
        * (forma[2] as f64 / passo as f64).ceil()) as u64
        > max_amostras
    {
        passo += 1;
    }
    passo
}

fn eh_complexo(t: crate::leitor::TipoVoxel) -> bool {
    matches!(
        t,
        crate::leitor::TipoVoxel::C64
            | crate::leitor::TipoVoxel::C128
            | crate::leitor::TipoVoxel::C256
    )
}

pub fn estatisticas(
    img: &crate::leitor::Imagem,
    vol: &Vol3,
    limite_exato: u64,
    max_amostras: u64,
) -> Estat {
    let voxel_count: u64 = (vol.forma[0] * vol.forma[1] * vol.forma[2]) as u64;
    let (slope, inter) = img.slope_inter;
    let escalado = match (slope, inter) {
        (None, _) => false,
        (Some(s), i) => {
            !(s == 1.0 && matches!(i, None | Some(0.0)))
        }
    };
    let itemsize = if escalado {
        if eh_complexo(img.tipo) {
            16
        } else {
            8
        }
    } else {
        img.itemsize
    };
    let estimado = voxel_count * (2 * itemsize as u64 + 1);
    let exato = estimado <= limite_exato;
    let passo = if exato { 1 } else { passo(vol.forma, max_amostras) };

    let selecao = |tamanho: usize| -> Vec<usize> {
        if exato {
            (0..tamanho).collect()
        } else {
            let inicio = ((passo / 2).min(tamanho.saturating_sub(1))) as i64;
            (inicio as usize..tamanho).step_by(passo).collect()
        }
    };
    let eixos = [
        selecao(vol.forma[0]),
        selecao(vol.forma[1]),
        selecao(vol.forma[2]),
    ];
    let mut grade = 1usize;
    for e in eixos.iter() {
        grade *= e.len();
    }
    let mut finitos: Vec<f64> = Vec::new();
    let mut min_v: Option<f64> = None;
    let mut max_v: Option<f64> = None;
    for &i in eixos[0].iter() {
        for &j in eixos[1].iter() {
            for &k in eixos[2].iter() {
                let x = vol.v[i + vol.forma[0] * (j + vol.forma[1] * k)];
                if x.is_finite() {
                    min_v = Some(match min_v {
                        Some(m) => m.min(x),
                        None => x,
                    });
                    max_v = Some(match max_v {
                        Some(m) => m.max(x),
                        None => x,
                    });
                    finitos.push(x);
                }
            }
        }
    }
    Estat {
        metodo_exato: exato,
        finitos,
        grade,
        voxels: voxel_count as usize,
        passo,
        min: min_v,
        max: max_v,
    }
}

pub fn percentil(ordenados: &[f64], p: f64) -> f64 {
    let n = ordenados.len();
    let q = p / 100.0;
    let virtual_ = n as f64 * q + (1.0 + q * (-1.0)) - 1.0;
    if virtual_ >= (n - 1) as f64 {
        return ordenados[n - 1];
    }
    if virtual_ < 0.0 {
        return ordenados[0];
    }
    let prev = virtual_.floor();
    let g = virtual_ - prev;
    let a = ordenados[prev as usize];
    let b = ordenados[prev as usize + 1];
    let diff = b - a;
    let mut r = a + diff * g;
    if g >= 0.5 {
        r = b - diff * (1.0 - g);
    }
    r
}



pub fn plano(
    vol: &Vol3,
    orientacao: &[[f64; 2]],
    eixo: usize,
    indice: usize,
) -> (usize, usize, Vec<f64>) {
    let restantes: Vec<usize> = (0..3).filter(|&a| a != eixo).collect();
    let d0 = vol.forma[restantes[0]];
    let d1 = vol.forma[restantes[1]];

    let mut plane = vec![0.0f64; d0 * d1];
    for i in 0..d0 {
        for j in 0..d1 {
            let mut idx = [0usize; 3];
            idx[restantes[0]] = i;
            idx[restantes[1]] = j;
            idx[eixo] = indice;
            plane[i * d1 + j] = vol.v[idx[0] + vol.forma[0] * (idx[1] + vol.forma[1] * idx[2])];
        }
    }

    let mut exibir = restantes.clone();
    exibir.sort_by(|&a, &b| {
        let ka = orientacao[a][0] as i64;
        let kb = orientacao[b][0] as i64;
        ka.cmp(&kb)
    });
    let transpose: Vec<usize> = exibir
        .iter()
        .map(|&a| restantes.iter().position(|&x| x == a).unwrap())
        .collect();
    let (mut d0, mut d1) = (d0, d1);
    if transpose != vec![0, 1] {
        let mut trocado = vec![0.0f64; d0 * d1];
        for i in 0..d0 {
            for j in 0..d1 {
                trocado[j * d0 + i] = plane[i * d1 + j];
            }
        }
        plane = trocado;
        std::mem::swap(&mut d0, &mut d1);
    }

    for (eixo_plano, &eixo_restante) in exibir.iter().enumerate() {
        if orientacao[eixo_restante][1] < 0.0 {
            if eixo_plano == 0 {
                let mut flip = vec![0.0f64; d0 * d1];
                for i in 0..d0 {
                    for j in 0..d1 {
                        flip[i * d1 + j] = plane[(d0 - 1 - i) * d1 + j];
                    }
                }
                plane = flip;
            } else {
                for i in 0..d0 {
                    let linha = &mut plane[i * d1..(i + 1) * d1];
                    linha.reverse();
                }
            }
        }
    }

    (d0, d1, plane)
}

pub fn cinza(
    linhas: usize,
    colunas: usize,
    valores: &[f64],
    low: f64,
    high: f64,
) -> (usize, usize, Vec<u8>) {
    let altura = colunas;
    let largura = linhas;

    let mut pixels = vec![0u8; altura * largura];
    if high > low {
        for i in 0..altura {
            for j in 0..largura {
                let x = valores[j * colunas + (colunas - 1 - i)];
                if x.is_finite() {
                    let mut s = (x - low) / (high - low);
                    if s < 0.0 {
                        s = 0.0;
                    }
                    if s > 1.0 {
                        s = 1.0;
                    }
                    pixels[i * largura + j] = (s * 255.0).round_ties_even() as u8;
                }
            }
        }
    }
    (altura, largura, pixels)
}

pub fn base64(bytes: &[u8]) -> String {
    const TABELA: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABELA[(n >> 18) as usize & 63] as char);
        out.push(TABELA[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            TABELA[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABELA[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

