//! Porte em Rust de QwenLM/Qwen-MM-Plugins (Apache-2.0, commit eea01615) e de trechos do nibabel (MIT) / numpy (BSD-3). Este arquivo foi modificado: reescrito em Rust para o zylos (F39.109).


use crate::py::{self, PyErr};

pub type Afim = [[f64; 4]; 4];

fn svd_jacobi_3x3(a: &[[f64; 3]; 3]) -> ([[f64; 3]; 3], [f64; 3], [[f64; 3]; 3]) {
    // Jacobi one-sided SVD in f64: returns (U, S, V) with U^T a V = diag(S), S descending.
    let mut u = *a;
    let mut v = [[1.0f64, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..64 {
        let mut off = 0.0;
        for i in 0..3 {
            for j in (i + 1)..3 {
                off += u[i][i * 0 + j] * u[i][j];
            }
        }
        // convergence: sum of squares of off-diagonal inner products
        let mut norm = 0.0;
        for i in 0..3 {
            for j in 0..3 {
                norm += u[i][j] * u[i][j];
            }
        }
        if norm == 0.0 {
            break;
        }
        let mut done = true;
        for p in 0..3 {
            for q in (p + 1)..3 {
                let mut app = 0.0;
                let mut aqq = 0.0;
                let mut apq = 0.0;
                for i in 0..3 {
                    app += u[i][p] * u[i][p];
                    aqq += u[i][q] * u[i][q];
                    apq += u[i][p] * u[i][q];
                }
                if apq == 0.0 {
                    continue;
                }
                done = false;
                let tau = (aqq - app) / (2.0 * apq);
                let t = if tau >= 0.0 {
                    1.0 / (tau + (1.0 + tau * tau).sqrt())
                } else {
                    1.0 / (tau - (1.0 + tau * tau).sqrt())
                };
                let c = 1.0 / (1.0 + t * t).sqrt();
                let s = t * c;
                for i in 0..3 {
                    let up = u[i][p];
                    let uq = u[i][q];
                    u[i][p] = c * up - s * uq;
                    u[i][q] = s * up + c * uq;
                }
                for i in 0..3 {
                    let vp = v[i][p];
                    let vq = v[i][q];
                    v[i][p] = c * vp - s * vq;
                    v[i][q] = s * vp + c * vq;
                }
            }
        }
        if done {
            break;
        }
        let _ = off;
    }
    let mut s = [0.0f64; 3];
    for j in 0..3 {
        let mut n = 0.0;
        for i in 0..3 {
            n += u[i][j] * u[i][j];
        }
        s[j] = n.sqrt();
    }
    // normalize columns of u
    for j in 0..3 {
        if s[j] > 0.0 {
            for i in 0..3 {
                u[i][j] /= s[j];
            }
        } else {
            for i in 0..3 {
                u[i][j] = if i == j { 1.0 } else { 0.0 };
            }
        }
    }
    // sort descending by singular value
    let mut idx = [0usize, 1, 2];
    idx.sort_by(|&x, &y| s[y].partial_cmp(&s[x]).unwrap_or(std::cmp::Ordering::Equal));
    let mut su = [[0.0f64; 3]; 3];
    let mut sv = [[0.0f64; 3]; 3];
    let mut ss = [0.0f64; 3];
    for (k, &j) in idx.iter().enumerate() {
        ss[k] = s[j];
        for i in 0..3 {
            su[i][k] = u[i][j];
            sv[i][k] = v[i][j];
        }
    }
    (su, ss, sv)
}

/// nibabel.orientations.io_orientation(affine) com tol=None.
pub fn io_orientation(afim: &Afim) -> Vec<[f64; 2]> {
    // extract the underlying rotation, zoom, shear matrix
    let mut rzs = [[0.0f64; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            rzs[i][j] = afim[i][j];
        }
    }
    let mut zooms = [0.0f64; 3];
    for j in 0..3 {
        let mut n = 0.0;
        for i in 0..3 {
            n += rzs[i][j] * rzs[i][j];
        }
        zooms[j] = n.sqrt();
    }
    // Zooms can be zero, in which case all elements in the column are zero
    for z in zooms.iter_mut() {
        if *z == 0.0 {
            *z = 1.0;
        }
    }
    let mut rs = [[0.0f64; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            rs[i][j] = rzs[i][j] / zooms[j];
        }
    }
    let (_p, s, qs) = svd_jacobi_3x3(&rs);
    // Threshold the singular values to determine the rank.
    let tol = s.iter().cloned().fold(f64::NEG_INFINITY, f64::max) * 3.0 * f64::EPSILON;
    let keep = [s[0] > tol, s[1] > tol, s[2] > tol];
    // R = P[:, keep] @ Qs[keep]
    let mut r = [[0.0f64; 3]; 3];
    let mut k = 0usize;
    for j in 0..3 {
        if !keep[j] {
            continue;
        }
        for i in 0..3 {
            for l in 0..3 {
                r[i][l] += _p[i][j] * qs[l][j];
            }
        }
        k += 1;
    }
    let _ = k;
    let mut ornt = [[f64::NAN, f64::NAN]; 3];
    // Process input axes from strongest to weakest (stable on ties)
    let mut strengths = [0.0f64; 3];
    for j in 0..3 {
        let mut m = f64::INFINITY;
        for i in 0..3 {
            m = m.min(-(r[i][j] * r[i][j]));
        }
        strengths[j] = m;
    }
    let mut in_axes = [0usize, 1, 2];
    in_axes.sort_by(|&x, &y| {
        strengths[x]
            .partial_cmp(&strengths[y])
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    for &in_ax in in_axes.iter() {
        let col = [r[0][in_ax], r[1][in_ax], r[2][in_ax]];
        // np.allclose(col, 0)
        let allclose0 = col
            .iter()
            .all(|&c| (c - 0.0).abs() <= 1e-8 + 1e-5 * c.abs());
        if !allclose0 {
            // np.argmax(np.abs(col)) - first maximum
            let mut out_ax = 0usize;
            let mut best = col[0].abs();
            for i in 1..3 {
                if col[i].abs() > best {
                    best = col[i].abs();
                    out_ax = i;
                }
            }
            ornt[in_ax][0] = out_ax as f64;
            if col[out_ax] < 0.0 {
                ornt[in_ax][1] = -1.0;
            } else {
                ornt[in_ax][1] = 1.0;
            }
            for j in 0..3 {
                r[out_ax][j] = 0.0;
            }
        }
    }
    ornt.to_vec()
}

fn ornt2axcodes(ornt: &[[f64; 2]]) -> Vec<Option<char>> {
    let labels = [('L', 'R'), ('P', 'A'), ('I', 'S')];
    let mut axcodes = Vec::new();
    for row in ornt {
        let (axno, direction) = (row[0], row[1]);
        if axno.is_nan() {
            axcodes.push(None);
            continue;
        }
        let axint = axno.round() as i64;
        if (axint as f64) != axno {
            panic!("Non integer axis number");
        } else if direction == 1.0 {
            axcodes.push(Some(labels[axint as usize].1));
        } else if direction == -1.0 {
            axcodes.push(Some(labels[axint as usize].0));
        }
    }
    axcodes
}

/// nibabel.orientations.aff2axcodes(aff) com labels padrao.
pub fn aff2axcodes(afim: &Afim) -> Vec<Option<char>> {
    let ornt = io_orientation(afim);
    ornt2axcodes(&ornt)
}

/// nibabel.orientations.inv_ornt_aff(ornt, shape)
pub fn inv_ornt_aff(ornt: &[[f64; 2]], forma: &[usize]) -> Result<Afim, PyErr> {
    if ornt.iter().any(|r| r[0].is_nan() || r[1].is_nan()) {
        return Err(py::err(
            "nibabel.orientations.OrientationError",
            "We cannot invert orientation transform",
        ));
    }
    let p = ornt.len();
    let shape: Vec<f64> = forma.iter().take(p).map(|&x| x as f64).collect();
    // undo_reorder = np.eye(p + 1)[axis_transpose + [p], :]
    let mut undo_reorder = [[0.0f64; 4]; 4];
    for i in 0..p {
        let src = ornt[i][0] as usize;
        undo_reorder[i][src] = 1.0;
    }
    undo_reorder[p][p] = 1.0;
    let mut undo_flip = [[0.0f64; 4]; 4];
    for i in 0..p {
        undo_flip[i][i] = ornt[i][1];
    }
    undo_flip[p][p] = 1.0;
    for i in 0..p {
        let center_trans = -(shape[i] - 1.0) / 2.0;
        undo_flip[i][p] = (ornt[i][1] * center_trans) - center_trans;
    }
    let mut out = [[0.0f64; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            let mut acc = 0.0;
            for k in 0..4 {
                acc += undo_flip[i][k] * undo_reorder[k][j];
            }
            out[i][j] = acc;
        }
    }
    Ok(out)
}

fn voxel_sizes(afim: &Afim) -> [f64; 3] {
    let mut vs = [0.0f64; 3];
    for j in 0..3 {
        let mut n = 0.0;
        for i in 0..3 {
            n += afim[i][j] * afim[i][j];
        }
        vs[j] = n.sqrt();
    }
    vs
}

/// nibabel.affines.obliquity(affine), em radianos
pub fn obliquity(afim: &Afim) -> [f64; 3] {
    let vs = voxel_sizes(afim);
    let mut out = [0.0f64; 3];
    for i in 0..3 {
        let mut best = f64::NEG_INFINITY;
        for j in 0..3 {
            let c = (afim[i][j] / vs[j]).abs();
            if c > best {
                best = c;
            }
        }
        out[i] = best.acos();
    }
    out
}

/// produto de matrizes 4x4 como affine.dot(outra) do numpy
pub fn matmul(a: &Afim, b: &Afim) -> Afim {
    let mut out = [[0.0f64; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            let mut acc = 0.0;
            for k in 0..4 {
                acc += a[i][k] * b[k][j];
            }
            out[i][j] = acc;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ex1() -> Afim {
        [
            [1.0, 0.0, 0.0, -68.41000366210938],
            [0.0, 1.0, 0.0, -96.01000213623048],
            [0.0, 0.0, 1.0, 6.760000228881836],
            [0.0, 0.0, 0.0, 1.0],
        ]
    }

    fn ex3() -> Afim {
        [
            [0.0, -0.8059999942779541, 0.0, -4.119999885559082],
            [0.0, 0.0, -0.6970000267028809, -78.68000030517578],
            [2.5510001182556152, 0.0, 0.0, -97.76000213623048],
            [0.0, 0.0, 0.0, 1.0],
        ]
    }

    fn ex9() -> Afim {
        [
            [-2.390000104904175, 0.0, 0.0, 5.975000262260437],
            [0.0, 1.6089999675750732, 0.0, -3.2179999351501465],
            [0.0, 0.0, 0.6629999876022339, -0.9944999814033508],
            [0.0, 0.0, 0.0, 1.0],
        ]
    }

    fn ex_oblique() -> Afim {
        [
            [2.1194369792938232, -1.3724164962768557, 0.0, 87.77999877929688],
            [1.582406997680664, 1.838180899620056, 0.0, -66.58000183105469],
            [0.0, 0.0, 0.8460000157356262, -98.3499984741211],
            [0.0, 0.0, 0.0, 1.0],
        ]
    }

    fn canonical(a: &Afim) -> String {
        let ornt = io_orientation(a);
        let inv = inv_ornt_aff(&ornt, &[6, 5, 4]).unwrap();
        let disp = matmul(a, &inv);
        aff2axcodes(&disp)
            .into_iter()
            .map(|c| c.map(|x| x.to_string()).unwrap_or("?".to_string()))
            .collect()
    }

    #[test]
    fn test_io_orientation() {
        let o = io_orientation(&ex1());
        assert_eq!(o, vec![[0.0, 1.0], [1.0, 1.0], [2.0, 1.0]]);
        let o = io_orientation(&ex3());
        assert_eq!(o, vec![[2.0, 1.0], [0.0, -1.0], [1.0, -1.0]]);
        let o = io_orientation(&ex9());
        assert_eq!(o, vec![[0.0, -1.0], [1.0, 1.0], [2.0, 1.0]]);
    }

    #[test]
    fn test_axcodes() {
        let c = aff2axcodes(&ex1());
        assert_eq!(c, vec![Some('R'), Some('A'), Some('S')]);
        let c = aff2axcodes(&ex3());
        assert_eq!(c, vec![Some('S'), Some('L'), Some('P')]);
        let c = aff2axcodes(&ex9());
        assert_eq!(c, vec![Some('L'), Some('A'), Some('S')]);
    }

    #[test]
    fn test_canonical() {
        for a in [ex1(), ex3(), ex9()] {
            assert_eq!(canonical(&a), "RAS");
        }
    }

    #[test]
    fn test_obliquity() {
        let o = obliquity(&ex1());
        assert!(o.iter().all(|&x| x == 0.0));
        let deg: f64 = obliquity(&ex_oblique())
            .iter()
            .map(|x| x.to_degrees())
            .fold(f64::NEG_INFINITY, f64::max);
        assert!((deg - 36.745632004802054).abs() < 1e-9);
    }

    #[test]
    fn test_matmul() {
        let i = matmul(&ex1(), &ex1());
        assert_eq!(i[3][3], 1.0);
        assert_eq!(i[0][3], -68.41000366210938 + -68.41000366210938);
    }
}
