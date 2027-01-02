//! Parado, andar, correr e pular. Os pés mandam: a trajetória deles no chão é dada, e as pernas
//! saem por cinemática inversa, para o pé apoiado não afundar, não flutuar e não escorregar.

use crate::conta::{Quat, Vec3, pose, v};
use crate::{Corpo, Especie, Movimento, Osso, Quadro};
use std::f32::consts::TAU;

const POR_SEGUNDO: f32 = 24.0;
const X: Vec3 = v(1.0, 0.0, 0.0);
const Y: Vec3 = v(0.0, 1.0, 0.0);
const Z: Vec3 = v(0.0, 0.0, 1.0);

pub fn todos(especie: Especie, corpo: &Corpo) -> Vec<Movimento> {
    let e = Esqueleto::novo(corpo, especie);
    let bicho = especie == Especie::Quadrupede;
    vec![
        e.movimento("parado", 3.0, true, |t| {
            if bicho {
                e.bicho_parado(t)
            } else {
                e.parado(t)
            }
        }),
        e.movimento("andar", 1.0, true, |t| {
            if bicho {
                e.bicho_passo(t, &TROTE)
            } else {
                e.passo(t, &ANDAR)
            }
        }),
        e.movimento("correr", if bicho { 0.5 } else { 0.64 }, true, |t| {
            if bicho {
                e.bicho_passo(t, &GALOPE)
            } else {
                e.passo(t, &CORRER)
            }
        }),
        e.movimento("pular", 1.25, false, |t| e.pulo(t, bicho)),
    ]
}

/// O movimento no instante dado. Fora do tempo, prende nas pontas.
pub fn amostra(movimento: &Movimento, tempo: f32) -> Quadro {
    let quadros = &movimento.quadros;
    let depois = quadros.partition_point(|q| q.tempo <= tempo);
    match (
        depois.checked_sub(1).and_then(|i| quadros.get(i)),
        quadros.get(depois),
    ) {
        (Some(a), Some(b)) => {
            let t = (tempo - a.tempo) / (b.tempo - a.tempo);
            let giros = a
                .giros
                .iter()
                .zip(&b.giros)
                .map(|(&p, &q)| p.ate(q, t))
                .collect();
            Quadro {
                tempo,
                giros,
                raiz: a.raiz.ate(b.raiz, t),
            }
        }
        (Some(ponta), None) | (None, Some(ponta)) => ponta.clone(),
        (None, None) => Quadro {
            tempo,
            giros: Vec::new(),
            raiz: Vec3::default(),
        },
    }
}

/// Como as pernas andam. Ângulos em graus, tamanhos em fração da perna ou da altura.
struct Marcha {
    /// Parte do ciclo com o pé no chão.
    apoio: f32,
    /// Meio passo, em fração da perna.
    alcance: f32,
    /// Quanto o pé sobe no balanço, em fração da perna.
    sobe: f32,
    calcanhar: f32,
    ponta: f32,
    /// Sobe e desce do quadril, em fração da altura, e a hora em que ele está mais alto.
    bob: f32,
    alto_em: f32,
    /// Quanto os pés sobem, em fração da altura, enquanto nenhum toca o chão.
    voo: f32,
    inclina: f32,
    braco: f32,
    cotovelo: f32,
    /// Fase de cada perna, na ordem de `Esqueleto::pernas`.
    fases: [f32; 4],
}

const ANDAR: Marcha = Marcha {
    apoio: 0.62,
    alcance: 0.40,
    sobe: 0.13,
    calcanhar: 20.0,
    ponta: 38.0,
    bob: 0.010,
    alto_em: 0.31,
    voo: 0.0,
    inclina: 3.0,
    braco: 26.0,
    cotovelo: 16.0,
    fases: [0.0, 0.5, 0.0, 0.0],
};
const CORRER: Marcha = Marcha {
    apoio: 0.33,
    alcance: 0.46,
    sobe: 0.42,
    calcanhar: 6.0,
    ponta: 42.0,
    bob: 0.024,
    alto_em: 0.415,
    voo: 0.045,
    inclina: 13.0,
    braco: 42.0,
    cotovelo: 88.0,
    fases: [0.0, 0.5, 0.0, 0.0],
};
const TROTE: Marcha = Marcha {
    apoio: 0.58,
    alcance: 0.30,
    sobe: 0.16,
    calcanhar: 0.0,
    ponta: 24.0,
    bob: 0.008,
    alto_em: 0.29,
    voo: 0.0,
    inclina: 0.0,
    braco: 0.0,
    cotovelo: 0.0,
    fases: [0.0, 0.5, 0.5, 0.0],
};
const GALOPE: Marcha = Marcha {
    apoio: 0.26,
    alcance: 0.42,
    sobe: 0.28,
    calcanhar: 0.0,
    ponta: 30.0,
    bob: 0.030,
    alto_em: 0.34,
    voo: 0.05,
    inclina: 0.0,
    braco: 0.0,
    cotovelo: 0.0,
    fases: [0.0, 0.08, 0.50, 0.58],
};

struct Perna {
    coxa: usize,
    perna: usize,
    pe: usize,
    /// Joelho de gente e de pata de trás vai para a frente; o da pata da frente, para trás.
    dobra: f32,
}

/// Onde o tornozelo deve estar e quanto a sola está inclinada (positivo levanta o calcanhar).
type Alvo = (Vec3, f32);

/// Pose sem as pernas, mais o que cada pé pede.
struct Cena {
    giros: Vec<Quat>,
    raiz: Vec3,
    alvos: Vec<Alvo>,
}

struct Esqueleto<'a> {
    ossos: &'a [Osso],
    altura: f32,
    pernas: Vec<Perna>,
}

fn gx(graus: f32) -> Quat {
    Quat::eixo(X, graus.to_radians())
}
fn gy(graus: f32) -> Quat {
    Quat::eixo(Y, graus.to_radians())
}
fn gz(graus: f32) -> Quat {
    Quat::eixo(Z, graus.to_radians())
}
/// Ângulo em X que leva quem aponta para baixo até a direção dada, no plano YZ.
fn angulo(d: Vec3) -> f32 {
    (-d.z).atan2(-d.y)
}
fn suave(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Passa pelos valores nas horas dadas, sem quina.
fn curva(chaves: &[(f32, f32)], t: f32) -> f32 {
    let i = chaves.partition_point(|c| c.0 <= t);
    match (i.checked_sub(1).and_then(|i| chaves.get(i)), chaves.get(i)) {
        (Some(a), Some(b)) => a.1 + (b.1 - a.1) * suave((t - a.0) / (b.0 - a.0)),
        (Some(c), None) | (None, Some(c)) => c.1,
        (None, None) => 0.0,
    }
}
fn onda(t: f32, fase: f32) -> f32 {
    ((t - fase) * TAU).cos()
}

impl<'a> Esqueleto<'a> {
    fn novo(corpo: &'a Corpo, especie: Especie) -> Self {
        let acha = |nome: String| corpo.ossos.iter().position(|o| o.nome == nome);
        let lados: &[(&str, f32)] = match especie {
            Especie::Pessoa => &[("e", 1.0), ("d", 1.0)],
            Especie::Quadrupede => &[("te", 1.0), ("td", 1.0), ("fe", -1.0), ("fd", -1.0)],
        };
        let pernas = lados
            .iter()
            .filter_map(|(l, dobra)| {
                let (coxa, perna) = (acha(format!("coxa_{l}"))?, acha(format!("perna_{l}"))?);
                Some(Perna {
                    coxa,
                    perna,
                    pe: acha(format!("pe_{l}"))?,
                    dobra: *dobra,
                })
            })
            .collect();
        Self {
            ossos: &corpo.ossos,
            altura: corpo.altura,
            pernas,
        }
    }

    /// Quadros de 0 a 1 do ciclo. O corpo todo desce o mesmo tanto, o bastante para a perna mais
    /// esticada alcançar o chão: descer só no quadro que falta daria tranco.
    fn movimento(
        &self,
        nome: &'static str,
        segundos: f32,
        laco: bool,
        cena: impl Fn(f32) -> Cena,
    ) -> Movimento {
        let n = (segundos * POR_SEGUNDO).round().max(2.0) as usize;
        let mut cenas: Vec<Cena> = (0..n).map(|i| cena(i as f32 / n as f32)).collect();
        cenas.push(cena(if laco { 0.0 } else { 1.0 }));
        if laco {
            let falta = cenas.iter().map(|c| self.falta(c)).fold(0.0, f32::max);
            cenas.iter_mut().for_each(|c| c.raiz.y -= falta);
        }
        let quadros = cenas
            .into_iter()
            .enumerate()
            .map(|(i, mut c)| {
                self.pernas_no_lugar(&mut c);
                Quadro {
                    tempo: segundos * i as f32 / n as f32,
                    giros: c.giros,
                    raiz: c.raiz,
                }
            })
            .collect();
        Movimento {
            nome,
            laco,
            quadros,
        }
    }

    fn neutra(&self) -> Cena {
        let alvos = self
            .pernas
            .iter()
            .map(|p| (self.ossos[p.pe].inicio, 0.0))
            .collect();
        Cena {
            giros: vec![Quat::PARADO; self.ossos.len()],
            raiz: Vec3::default(),
            alvos,
        }
    }

    fn gira(&self, cena: &mut Cena, nome: &str, giro: Quat) {
        if let Some(i) = self.ossos.iter().position(|o| o.nome == nome) {
            cena.giros[i] = giro;
        }
    }

    fn no_mundo(&self, cena: &Cena) -> Vec<(Quat, Vec3)> {
        pose(
            self.ossos,
            &Quadro {
                tempo: 0.0,
                giros: cena.giros.clone(),
                raiz: cena.raiz,
            },
        )
    }

    /// Deixa a cabeça olhando para a frente, mais o giro dado, apesar do balanço do tronco.
    fn olha(&self, cena: &mut Cena, giro: Quat) {
        let Some(i) = self.ossos.iter().position(|o| o.nome == "cabeca") else {
            return;
        };
        if let Some(pai) = self.ossos[i].pai {
            let pescoco = self.no_mundo(cena)[pai].0;
            cena.giros[i] = pescoco.inverso().vezes(giro);
        }
    }

    fn comprimentos(&self, p: &Perna) -> (Vec3, Vec3) {
        let plano = |d: Vec3| v(0.0, d.y, d.z);
        let (a, b, c) = (
            self.ossos[p.coxa].inicio,
            self.ossos[p.perna].inicio,
            self.ossos[p.pe].inicio,
        );
        (plano(b - a), plano(c - b))
    }

    fn falta(&self, cena: &Cena) -> f32 {
        let mundo = self.no_mundo(cena);
        self.pernas
            .iter()
            .zip(&cena.alvos)
            .fold(0.0, |pior, (p, (alvo, _))| {
                let (coxa, perna) = self.comprimentos(p);
                let alcance = (coxa.tamanho() + perna.tamanho()) * 0.992;
                let junta = mundo[p.coxa].1;
                let dz = alvo.z - junta.z;
                pior.max(junta.y - alvo.y - (alcance * alcance - dz * dz).max(0.0).sqrt())
            })
    }

    fn pernas_no_lugar(&self, cena: &mut Cena) {
        let mundo = self.no_mundo(cena);
        for (p, &(alvo, sola)) in self.pernas.iter().zip(&cena.alvos) {
            let (coxa, perna) = self.comprimentos(p);
            let (l1, l2) = (coxa.tamanho(), perna.tamanho());
            let ate = alvo - mundo[p.coxa].1;
            // Abre a perna o tanto que o quadril andou de lado em relação ao pé.
            let de_lado = self.ossos[p.pe].inicio.x - self.ossos[p.coxa].inicio.x;
            let abre = Quat::eixo(Z, ((ate.x - de_lado) / (l1 + l2)).clamp(-0.5, 0.5).asin());
            let ate = v(0.0, ate.y, ate.z);
            let d = ate
                .tamanho()
                .clamp((l1 - l2).abs() * 1.01 + 1e-5, (l1 + l2) * 0.9995);
            let cos = (l1 * l1 + d * d - l2 * l2) / (2.0 * l1 * d);
            let giro_coxa = angulo(ate) - p.dobra * cos.clamp(-1.0, 1.0).acos();
            let joelho = v(0.0, -giro_coxa.cos(), -giro_coxa.sin()) * l1;
            let giro_perna = angulo(ate.unitario() * d - joelho);

            let w_coxa = abre.vezes(Quat::eixo(X, giro_coxa - angulo(coxa)));
            let w_perna = abre.vezes(Quat::eixo(X, giro_perna - angulo(perna)));
            let pai = self.ossos[p.coxa].pai.map_or(Quat::PARADO, |i| mundo[i].0);
            cena.giros[p.coxa] = pai.inverso().vezes(w_coxa);
            cena.giros[p.perna] = w_coxa.inverso().vezes(w_perna);
            cena.giros[p.pe] = w_perna.inverso().vezes(gx(sola));
        }
    }

    /// Tornozelo com a sola inclinada: apoia na ponta ou no calcanhar, sem furar o chão.
    fn pisa(&self, p: &Perna, z: f32, sobe: f32, sola: f32) -> Alvo {
        let pe = &self.ossos[p.pe];
        let comprido = pe.fim.z - pe.inicio.z;
        let apoio = v(
            0.0,
            0.008 * self.altura - pe.inicio.y,
            comprido * if sola > 0.0 { 0.66 } else { -0.16 },
        );
        (
            pe.inicio + v(0.0, sobe, z) + apoio - gx(sola).gira(apoio),
            sola,
        )
    }

    fn passadas(&self, t: f32, m: &Marcha) -> Vec<Alvo> {
        // Quanto falta para o primeiro pé pousar e há quanto tempo o último saiu do chão.
        let fases = || {
            m.fases
                .iter()
                .take(self.pernas.len())
                .map(|f| (t + f).fract())
        };
        let pousa = fases().map(|u| 1.0 - u).fold(1.0, f32::min);
        let saiu = fases().map(|u| u - m.apoio).fold(1.0, f32::min);
        let voo = if saiu > 0.0 {
            4.0 * saiu * pousa / (saiu + pousa).powi(2) * m.voo * self.altura
        } else {
            0.0
        };
        self.pernas
            .iter()
            .zip(m.fases)
            .map(|(p, fase)| {
                let u = (t + fase).fract();
                let (coxa, perna) = self.comprimentos(p);
                let tamanho = coxa.tamanho() + perna.tamanho();
                let s = m.alcance * tamanho;
                let sola = curva(
                    &[
                        (0.0, -m.calcanhar),
                        (m.apoio * 0.25, 0.0),
                        (m.apoio * 0.60, 0.0),
                        (m.apoio, m.ponta),
                        (m.apoio + (1.0 - m.apoio) * 0.75, -m.calcanhar * 0.8),
                        (1.0, -m.calcanhar),
                    ],
                    u,
                );
                if u < m.apoio {
                    return self.pisa(p, s * (1.0 - 2.0 * u / m.apoio), 0.0, sola);
                }
                // Sai e chega na velocidade do chão, para o pé não dar tranco ao pousar.
                let w = (u - m.apoio) / (1.0 - m.apoio);
                let tangente = -2.0 * s / m.apoio * (1.0 - m.apoio);
                let (w2, w3) = (w * w, w * w * w);
                let z = s * (4.0 * w3.mul_add(-1.0, 1.5 * w2) - 1.0)
                    + tangente * (2.0 * w3 - 3.0 * w2 + w);
                // O pé sobe cedo, com o joelho dobrado atrás, e chega baixo.
                let arco = (w.powf(0.8) * TAU * 0.5).sin().powi(2);
                self.pisa(p, z, arco * m.sobe * tamanho + voo, sola)
            })
            .collect()
    }

    fn bracos(
        &self,
        cena: &mut Cena,
        balanco: [f32; 2],
        fecha: f32,
        cotovelo: [f32; 2],
        dedos: f32,
    ) {
        for (i, (lado, s)) in [("e", 1.0), ("d", -1.0)].into_iter().enumerate() {
            self.gira(
                cena,
                &format!("braco_{lado}"),
                gx(balanco[i]).vezes(gz(-s * fecha)),
            );
            self.gira(cena, &format!("antebraco_{lado}"), gx(-cotovelo[i]));
            self.gira(cena, &format!("dedos_{lado}"), gz(-s * dedos));
            self.gira(cena, &format!("polegar_{lado}"), gz(-s * dedos * 0.5));
        }
    }

    fn parado(&self, t: f32) -> Cena {
        let mut c = self.neutra();
        let (lado, ar) = (onda(t, 0.25), onda(t, 0.4));
        c.raiz = v(0.010 * lado, -0.002 * (1.0 - ar), 0.0) * self.altura;
        self.gira(&mut c, "quadril", gz(1.6 * lado));
        self.gira(&mut c, "coluna", gz(-2.2 * lado).vezes(gx(0.8)));
        self.gira(&mut c, "peito", gx(-1.6 * ar).vezes(gy(1.5 * lado)));
        for (osso, s) in [("ombro_e", 1.0), ("ombro_d", -1.0)] {
            self.gira(&mut c, osso, gz(s * (1.0 + 1.2 * ar)));
        }
        let b = 1.5 * onda(t, 0.55);
        self.bracos(&mut c, [b, -b], 10.0, [12.0 - b, 12.0 + b], 22.0);
        self.olha(
            &mut c,
            gy(5.0 * onda(t, 0.1)).vezes(gx(1.5 * (2.0 * TAU * t).sin())),
        );
        c
    }

    fn passo(&self, t: f32, m: &Marcha) -> Cena {
        let mut c = self.neutra();
        c.alvos = self.passadas(t, m);
        c.raiz = v(
            0.006 * onda(t, m.apoio * 0.5),
            m.bob * onda(2.0 * t, 2.0 * m.alto_em),
            0.0,
        ) * self.altura;
        let corre = m.cotovelo > 45.0;
        let gira = onda(t, 0.0);
        self.gira(
            &mut c,
            "quadril",
            gy(-7.0 * gira)
                .vezes(gz(2.5 * onda(t, m.apoio * 0.5)))
                .vezes(gx(m.inclina * 0.4)),
        );
        self.gira(
            &mut c,
            "coluna",
            gy(8.0 * gira)
                .vezes(gz(-2.0 * onda(t, m.apoio * 0.5)))
                .vezes(gx(m.inclina * 0.3)),
        );
        self.gira(&mut c, "peito", gy(6.0 * gira).vezes(gx(m.inclina * 0.3)));
        let solta = |s: f32| m.cotovelo - s * gira * if corre { 12.0 } else { 9.0 };
        let atras = if corre { 8.0 } else { 0.0 };
        self.bracos(
            &mut c,
            [atras + m.braco * gira, atras - m.braco * gira],
            if corre { 5.0 } else { 9.0 },
            [solta(1.0), solta(-1.0)],
            if corre { 55.0 } else { 24.0 },
        );
        self.olha(&mut c, gx(m.inclina * 0.25));
        c
    }

    /// Serve à pessoa e ao bicho: no bicho, o corpo empina na subida e mergulha na descida.
    fn pulo(&self, t: f32, bicho: bool) -> Cena {
        let (agacha, sai, pousa, amortece) = (0.24, 0.35, 0.69, 0.80);
        let mut c = self.neutra();
        let h = self.altura;
        let ar = ((t - sai) / (pousa - sai)).clamp(0.0, 1.0);
        let voo = 4.0 * ar * (1.0 - ar);
        let fundo = if bicho { 0.10 } else { 0.13 };
        let quadril = if t < agacha {
            -fundo * suave(t / agacha)
        } else if t < sai {
            -fundo * (1.0 - ((t - agacha) / (sai - agacha)).powi(2))
        } else if t < pousa {
            0.21 * voo
        } else if t < amortece {
            let w = (t - pousa) / (amortece - pousa);
            -fundo * 0.75 * w * (2.0 - w)
        } else {
            -fundo * 0.75 * (1.0 - suave((t - amortece) / (1.0 - amortece)))
        };
        let encosta = if t < pousa {
            suave((t - agacha) / (sai - agacha))
        } else {
            1.0 - suave((t - pousa) / 0.05)
        };
        let ponta = if bicho { 0.0 } else { 0.022 * encosta };
        c.raiz = v(
            0.0,
            (quadril + ponta) * h,
            if bicho {
                0.0
            } else {
                0.02 * h * quadril.min(0.0) / fundo
            },
        );
        let sola = if bicho {
            0.0
        } else {
            curva(
                &[
                    (agacha, 0.0),
                    (sai, 36.0),
                    (sai + 0.12, 28.0),
                    (pousa, 10.0),
                    (pousa + 0.04, 0.0),
                ],
                t,
            )
        };
        let encolhe = 0.24 * voo * if bicho { 1.15 } else { 1.30 };
        c.alvos = self
            .pernas
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let solto = if bicho {
                    [-0.05, -0.05, 0.05, 0.05][i]
                } else {
                    [0.05, -0.02][i]
                };
                self.pisa(p, solto * voo * h, encolhe * h, sola)
            })
            .collect();
        let dobra = (-quadril).max(0.0) / fundo;
        if bicho {
            let empina = curva(
                &[(agacha, 0.0), (sai, -14.0), (pousa, 10.0), (amortece, 0.0)],
                t,
            );
            self.gira(&mut c, "quadril", gx(empina));
            self.gira(&mut c, "pescoco", gx(8.0 * dobra));
            self.rabo(&mut c, -18.0 * voo, 0.0);
            self.orelhas(&mut c, 30.0 * voo);
        } else {
            self.gira(&mut c, "quadril", gx(18.0 * dobra));
            self.gira(&mut c, "coluna", gx(14.0 * dobra + 4.0 * voo));
            self.gira(&mut c, "peito", gx(6.0 * dobra - 4.0 * voo));
            let braco = curva(
                &[
                    (0.0, 0.0),
                    (agacha, 42.0),
                    (sai, -64.0),
                    (0.5, -74.0),
                    (pousa, -46.0),
                    (amortece + 0.04, 8.0),
                    (1.0, 0.0),
                ],
                t,
            );
            let cotovelo = curva(
                &[
                    (0.0, 12.0),
                    (agacha, 30.0),
                    (sai, 35.0),
                    (pousa, 40.0),
                    (1.0, 12.0),
                ],
                t,
            );
            self.bracos(&mut c, [braco; 2], 10.0 - 10.0 * voo, [cotovelo; 2], 22.0);
        }
        self.olha(&mut c, gx(6.0 * dobra - 8.0 * voo));
        c
    }

    fn rabo(&self, c: &mut Cena, sobe: f32, abana: f32) {
        for (i, osso) in ["rabo1", "rabo2", "rabo3"].into_iter().enumerate() {
            self.gira(c, osso, gy(abana * (1.0 + 0.3 * i as f32)).vezes(gx(sobe)));
        }
    }

    fn orelhas(&self, c: &mut Cena, abre: f32) {
        self.gira(c, "orelha_e", gz(abre));
        self.gira(c, "orelha_d", gz(-abre));
    }

    fn bicho_parado(&self, t: f32) -> Cena {
        let mut c = self.neutra();
        let ar = onda(2.0 * t, 0.3);
        c.raiz = v(0.006 * onda(t, 0.2), -0.003 * (1.0 - ar), 0.0) * self.altura;
        self.gira(&mut c, "coluna", gx(0.6 * ar));
        self.gira(&mut c, "pescoco", gx(2.0 * ar));
        self.rabo(&mut c, 0.0, 14.0 * onda(6.0 * t, 0.0));
        self.orelhas(&mut c, 2.0 + 2.0 * onda(t, 0.7));
        self.olha(&mut c, gy(9.0 * onda(t, 0.1)).vezes(gz(4.0 * onda(t, 0.4))));
        c
    }

    fn bicho_passo(&self, t: f32, m: &Marcha) -> Cena {
        let mut c = self.neutra();
        c.alvos = self.passadas(t, m);
        let galope = m.fases[1] < 0.3;
        let ritmo = if galope { 1.0 } else { 2.0 };
        c.raiz = Y * (m.bob * onda(ritmo * t, ritmo * m.alto_em) * self.altura);
        if galope {
            // A coluna fecha com as patas juntas e abre com elas esticadas.
            let arco = onda(t, 0.05);
            self.gira(&mut c, "quadril", gx(5.0 * arco));
            self.gira(&mut c, "coluna", gx(-4.0 * arco));
            self.gira(&mut c, "peito", gx(-4.0 * arco));
            self.rabo(&mut c, 14.0 + 8.0 * onda(t, 0.3), 0.0);
        } else {
            self.gira(&mut c, "quadril", gy(-3.0 * onda(t, 0.0)));
            self.gira(&mut c, "coluna", gy(5.0 * onda(t, 0.0)));
            self.rabo(&mut c, 0.0, 10.0 * onda(t, 0.1));
        }
        self.orelhas(
            &mut c,
            if galope {
                16.0 + 14.0 * onda(t, 0.55)
            } else {
                6.0 + 5.0 * onda(2.0 * t, 0.7)
            },
        );
        self.olha(&mut c, gx(2.0 * onda(ritmo * t, 0.2)));
        c
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::{Ficha, corpo};

    fn cada(f: impl Fn(Especie, &Corpo, &Movimento)) {
        for especie in [Especie::Pessoa, Especie::Quadrupede] {
            for (altura, cabecas, largura) in [(0.4, 3.0, 1.0), (1.7, 6.0, 0.5), (3.0, 8.0, 0.0)] {
                let c = corpo::montar(&Ficha {
                    especie,
                    altura,
                    cabecas,
                    largura,
                    ..Ficha::default()
                })
                .unwrap();
                todos(especie, &c).iter().for_each(|m| f(especie, &c, m));
            }
        }
    }

    /// Altura do ponto mais baixo da sola (calcanhar ou ponta), em fração da altura do corpo.
    fn solas(c: &Corpo, q: &Quadro) -> Vec<f32> {
        let mundo = pose(&c.ossos, q);
        let pes = c
            .ossos
            .iter()
            .enumerate()
            .filter(|(_, o)| o.nome.starts_with("pe_"));
        pes.map(|(i, o)| {
            let comprido = o.fim.z - o.inicio.z;
            [-0.16, 0.66].map(|k| {
                (mundo[i].1 + mundo[i].0.gira(v(0.0, -o.inicio.y, comprido * k))).y / c.altura
            })
        })
        .map(|[a, b]| a.min(b))
        .collect()
    }

    #[test]
    fn quadros_completos_unitarios_e_laco_sem_emenda() {
        cada(|_, c, m| {
            assert!(m.quadros.windows(2).all(|q| q[0].tempo < q[1].tempo));
            for q in &m.quadros {
                assert_eq!(q.giros.len(), c.ossos.len());
                assert!(
                    q.giros.iter().all(|g| (g.dot(*g) - 1.0).abs() < 1e-3),
                    "{}",
                    m.nome
                );
            }
            let (a, b) = (&m.quadros[0], &m.quadros[m.quadros.len() - 1]);
            assert!(!m.laco || (a.giros == b.giros && a.raiz == b.raiz));
        });
    }

    #[test]
    fn pe_apoiado_nao_afunda_nem_flutua() {
        cada(|_, c, m| {
            for q in &m.quadros {
                let s = solas(c, q);
                let baixo = s.iter().copied().fold(f32::MAX, f32::min);
                assert!(baixo > -0.012, "{} {} afunda {baixo}", m.nome, q.tempo);
                assert!(
                    !matches!(m.nome, "parado" | "andar") || baixo < 0.012,
                    "{} {} flutua {baixo}",
                    m.nome,
                    q.tempo
                );
            }
        });
    }

    #[test]
    fn joelho_dobra_para_o_lado_certo() {
        cada(|_, c, m| {
            for q in &m.quadros {
                let mundo = pose(&c.ossos, q);
                for (i, o) in c
                    .ossos
                    .iter()
                    .enumerate()
                    .filter(|(_, o)| o.nome.starts_with("coxa_"))
                {
                    let (a, j, t) = (mundo[i].1, mundo[i + 1].1, mundo[i + 2].1);
                    let dobra =
                        (t - a).cross(j - a).x * if o.nome.contains("_f") { -1.0 } else { 1.0 };
                    assert!(
                        dobra < 1e-4 * c.altura * c.altura,
                        "{} {} {}",
                        m.nome,
                        q.tempo,
                        o.nome
                    );
                }
            }
        });
    }

    #[test]
    fn corrida_e_pulo_saem_do_chao() {
        cada(|especie, c, m| {
            let no_ar = m
                .quadros
                .iter()
                .filter(|q| solas(c, q).iter().all(|s| *s > 0.01))
                .count();
            match m.nome {
                "correr" => assert!(no_ar >= 2, "{especie:?} {no_ar}"),
                "pular" => {
                    let alto = m.quadros.iter().map(|q| q.raiz.y).fold(0.0, f32::max);
                    assert!(
                        no_ar >= 5 && alto > 0.10 * c.altura,
                        "{especie:?} {no_ar} {alto}"
                    );
                }
                _ => {}
            }
        });
    }

    #[test]
    fn braco_vai_com_a_perna_do_outro_lado() {
        let c = corpo::montar(&Ficha::default()).unwrap();
        let movimentos = todos(Especie::Pessoa, &c);
        for m in &movimentos[1..3] {
            let mundo = pose(&c.ossos, &m.quadros[0]);
            let z = |nome: &str| {
                mundo[c.ossos.iter().position(|o| o.nome == nome).unwrap()]
                    .1
                    .z
            };
            assert!(
                z("pe_e") > z("pe_d") && z("mao_e") < z("mao_d"),
                "{}",
                m.nome
            );
        }
    }

    #[test]
    fn amostra_fica_no_meio_e_prende_nas_pontas() {
        let q = |tempo, graus| Quadro {
            tempo,
            giros: vec![gx(graus)],
            raiz: Y * tempo,
        };
        let m = Movimento {
            nome: "x",
            laco: false,
            quadros: vec![q(0.0, 0.0), q(1.0, 60.0)],
        };
        let meio = amostra(&m, 0.5);
        assert!(meio.giros[0].dot(gx(30.0)) > 0.99999 && (meio.raiz.y - 0.5).abs() < 1e-6);
        assert_eq!(amostra(&m, -1.0), m.quadros[0]);
        assert_eq!(amostra(&m, 9.0), m.quadros[1]);
    }
}
