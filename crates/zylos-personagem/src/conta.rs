//! Vetor, giro e pose: a pouca conta que o personagem usa.

use crate::{Osso, Quadro};
use std::ops::{Add, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3 { x, y, z }
}

impl Add for Vec3 {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        v(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl Sub for Vec3 {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        v(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl Mul<f32> for Vec3 {
    type Output = Self;
    fn mul(self, k: f32) -> Self {
        v(self.x * k, self.y * k, self.z * k)
    }
}
impl Neg for Vec3 {
    type Output = Self;
    fn neg(self) -> Self {
        self * -1.0
    }
}

impl Vec3 {
    pub fn dot(self, o: Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: Self) -> Self {
        v(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    pub fn tamanho(self) -> f32 {
        self.dot(self).sqrt()
    }
    /// Vetor de tamanho 1; o nulo continua nulo.
    pub fn unitario(self) -> Self {
        let t = self.tamanho();
        if t > 1e-12 {
            self * (1.0 / t)
        } else {
            Self::default()
        }
    }
    /// Mistura: 0 dá `self`, 1 dá `o`.
    pub fn ate(self, o: Self, t: f32) -> Self {
        self + (o - self) * t
    }
}

/// Giro unitário, na ordem do glTF (x, y, z, w).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Quat {
    pub const PARADO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    };

    /// Giro de `angulo` radianos em torno de `eixo`, pela regra da mão direita.
    pub fn eixo(eixo: Vec3, angulo: f32) -> Self {
        let (s, c) = (angulo * 0.5).sin_cos();
        let e = eixo.unitario() * s;
        Self {
            x: e.x,
            y: e.y,
            z: e.z,
            w: c,
        }
    }
    /// Primeiro `o`, depois `self`.
    pub fn vezes(self, o: Self) -> Self {
        let (a, b) = (v(self.x, self.y, self.z), v(o.x, o.y, o.z));
        let p = b * self.w + a * o.w + a.cross(b);
        Self {
            x: p.x,
            y: p.y,
            z: p.z,
            w: self.w * o.w - a.dot(b),
        }
    }
    /// O giro que desfaz este.
    pub fn inverso(self) -> Self {
        Self {
            x: -self.x,
            y: -self.y,
            z: -self.z,
            w: self.w,
        }
    }
    pub fn dot(self, o: Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z + self.w * o.w
    }
    /// Mistura pelo caminho curto: 0 dá `self`, 1 dá `o`.
    pub fn ate(self, o: Self, t: f32) -> Self {
        let k = if self.dot(o) < 0.0 { -t } else { t };
        let m = |a: f32, b: f32| a * (1.0 - t) + b * k;
        let q = Self {
            x: m(self.x, o.x),
            y: m(self.y, o.y),
            z: m(self.z, o.z),
            w: m(self.w, o.w),
        };
        let n = q.dot(q).sqrt().max(1e-9);
        Self {
            x: q.x / n,
            y: q.y / n,
            z: q.z / n,
            w: q.w / n,
        }
    }
    pub fn gira(self, p: Vec3) -> Vec3 {
        let q = v(self.x, self.y, self.z);
        let t = q.cross(p) * 2.0;
        p + t * self.w + q.cross(t)
    }
}

/// Onde cada osso foi parar: giro e posição do início, no mundo.
pub fn pose(ossos: &[Osso], quadro: &Quadro) -> Vec<(Quat, Vec3)> {
    let mut saida: Vec<(Quat, Vec3)> = Vec::with_capacity(ossos.len());
    for (osso, &giro) in ossos.iter().zip(&quadro.giros) {
        let item = match osso.pai {
            Some(p) => {
                let (gp, ip) = saida[p];
                (gp.vezes(giro), ip + gp.gira(osso.inicio - ossos[p].inicio))
            }
            None => (giro, osso.inicio + quadro.raiz),
        };
        saida.push(item);
    }
    saida
}

/// Um ponto da malha na pose dada.
pub fn deforma(
    ossos: &[Osso],
    pose: &[(Quat, Vec3)],
    p: Vec3,
    quais: [u16; 4],
    pesos: [f32; 4],
) -> Vec3 {
    quais
        .iter()
        .zip(pesos)
        .filter(|(_, w)| *w > 0.0)
        .fold(Vec3::default(), |soma, (&o, w)| {
            let (giro, inicio) = pose[usize::from(o)];
            soma + (inicio + giro.gira(p - ossos[usize::from(o)].inicio)) * w
        })
}
