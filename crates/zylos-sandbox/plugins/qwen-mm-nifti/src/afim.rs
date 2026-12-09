//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615) e de trechos do nibabel (MIT) / numpy (BSD-3). Este arquivo foi modificado: reescrito em Rust para o zylos (F39.109).
use crate::leitor::Campos;

const FLOAT_EPS: f64 = 1.1920929e-07; // np.finfo(np.float32).eps
const W2_THRESH_F32: f64 = 3.0 * FLOAT_EPS; // 3 * np.finfo(np.float32).eps

/// fillpositive do nibabel: computa w de unit quaternion a partir de (x, y, z).
fn fillpositive(xyz: [f64; 3]) -> Result<[f64; 4], crate::py::PyErr> {
    let w2 = 1.0 - (xyz[0] * xyz[0] + xyz[1] * xyz[1] + xyz[2] * xyz[2]);
    let w = if w2.abs() < W2_THRESH_F32.abs() {
        0.0
    } else if w2 < 0.0 {
        return Err(crate::py::err(
            "ValueError",
            &{
                let s = format!("{:.6e}", w2);
                let (m, e) = match s.split_once('e') {
                    Some((m, e)) => (m.to_string(), e.to_string()),
                    None => (s.clone(), "+0".to_string()),
                };
                let (sg, d) = if let Some(d) = e.strip_prefix('-') {
                    ("-", d)
                } else {
                    ("+", e.as_str())
                };
                format!("w2 should be positive, but is {}e{}{:0>2}", m, sg, d)
            },
        ));
    } else {
        w2.sqrt()
    };
    Ok([w, xyz[0], xyz[1], xyz[2]])
}

/// quat2mat do nibabel.
fn quat2mat(q: [f64; 4]) -> [[f64; 3]; 3] {
    let (w, x, y, z) = (q[0], q[1], q[2], q[3]);
    let nq = w * w + x * x + y * y + z * z;
    if nq < FLOAT_EPS {
        return [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    }
    let s = 2.0 / nq;
    let (bx, by, bz) = (x * s, y * s, z * s);
    let (wx, wy, wz) = (w * bx, w * by, w * bz);
    let (xx, xy, xz) = (x * bx, x * by, x * bz);
    let (yy, yz, zz) = (y * by, y * bz, z * bz);
    [
        [1.0 - (yy + zz), xy - wz, xz + wy],
        [xy + wz, 1.0 - (xx + zz), yz - wx],
        [xz - wy, yz + wx, 1.0 - (xx + yy)],
    ]
}

/// get_qform do nibabel (com code != 0 garantido pelo chamador).
fn get_qform(c: &Campos) -> Result<[[f64; 4]; 4], crate::py::PyErr> {
    let bcd = [c.quatern[0], c.quatern[1], c.quatern[2]];
    let quat = fillpositive(bcd)?;
    let r = quat2mat(quat);
    let vox = [c.pixdim[1], c.pixdim[2], c.pixdim[3]];
    if vox.iter().any(|&v| v < 0.0) {
        return Err(crate::py::err(
            "nibabel.spatialimages.HeaderDataError",
            "pixdims[1,2,3] should be positive",
        ));
    }
    let qfac_raw = c.pixdim[0];
    let qfac = if qfac_raw == 0.0 { 1.0 } else { qfac_raw };
    if qfac != 1.0 && qfac != -1.0 {
        return Err(crate::py::err(
            "nibabel.spatialimages.HeaderDataError",
            "qfac (pixdim[0]) should be 1 or -1",
        ));
    }
    let sv = [vox[0], vox[1], vox[2] * qfac];
    let mut out = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    for i in 0..3 {
        for j in 0..3 {
            // np.dot(R, S) com S diagonal: R[:, j] * S[j, j]
            out[i][j] = r[i][j] * sv[j];
        }
    }
    out[0][3] = c.qoffset[0];
    out[1][3] = c.qoffset[1];
    out[2][3] = c.qoffset[2];
    Ok(out)
}

/// get_sform do nibabel.
fn get_sform(c: &Campos) -> [[f64; 4]; 4] {
    let mut out = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    for i in 0..3 {
        for j in 0..4 {
            out[i][j] = c.srow[i][j];
        }
    }
    out
}

/// shape_zoom_affine do nibabel (com default_x_flip = True).
fn shape_zoom_affine(shape: &[f64], zooms: &[f64]) -> [[f64; 4]; 4] {
    let mut sh = [1.0f64; 3];
    let mut zm = [1.0f64; 3];
    let n = shape.len().min(3);
    for i in 0..n {
        sh[i] = shape[i];
        zm[i] = zooms[i];
    }
    zm[0] = -zm[0];
    let origin = [(sh[0] - 1.0) / 2.0, (sh[1] - 1.0) / 2.0, (sh[2] - 1.0) / 2.0];
    let mut out = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    for i in 0..3 {
        out[i][i] = zm[i];
        out[i][3] = -origin[i] * zm[i];
    }
    out
}

/// get_base_affine do nibabel.
fn get_base_affine(c: &Campos) -> Result<[[f64; 4]; 4], crate::py::PyErr> {
    let ndim = c.dim[0];
    let n = if ndim < 0 { 0usize } else { (ndim as usize).min(7) };
    let shape: Vec<f64> = c.dim[1..n + 1].iter().map(|&x| x as f64).collect();
    let zooms: Vec<f64> = c.pixdim[1..n + 1].to_vec();
    Ok(shape_zoom_affine(&shape, &zooms))
}

/// header.get_best_affine(): sform se sform_code > 0, senao qform se qform_code > 0, senao base.
pub fn melhor_afim(c: &Campos) -> Result<[[f64; 4]; 4], crate::py::PyErr> {
    if c.sform_code != 0 {
        return Ok(get_sform(c));
    }
    if c.qform_code != 0 {
        return get_qform(c);
    }
    get_base_affine(c)
}
