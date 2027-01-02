//! Da ficha aos ossos e às formas. Os números são frações da altura ou da cabeça, para a mesma
//! ficha servir a um boneco de 30 cm e a um gigante.

use crate::conta::{Vec3, v};
use crate::malha::distancia;
use crate::{Cabelo, Camada, Corpo, Especie, Ficha, Forma, Osso, ParteDeBaixo, ParteDeCima, Tinta};

pub fn montar(ficha: &Ficha) -> Result<Corpo, String> {
    conferir(ficha)?;
    let mut m = Montagem {
        altura: ficha.altura,
        ..Montagem::default()
    };
    match ficha.especie {
        Especie::Pessoa => pessoa(ficha, &mut m),
        Especie::Quadrupede => quadrupede(ficha, &mut m),
    }
    let lisa = |cor| Tinta { cor, listras: None };
    let cores = vec![
        (Camada::Pele, lisa(ficha.pele)),
        (
            Camada::Baixo,
            Tinta {
                cor: ficha.cor_baixo,
                listras: ficha.listras_baixo,
            },
        ),
        (
            Camada::Cima,
            Tinta {
                cor: ficha.cor_cima,
                listras: ficha.listras_cima,
            },
        ),
        (Camada::Sapato, lisa(ficha.cor_sapato)),
        (Camada::Cabelo, lisa(ficha.cor_cabelo)),
        (Camada::Olho, lisa(ficha.olhos)),
    ];
    Ok(Corpo {
        ossos: m.ossos,
        formas: m.formas,
        cores,
        altura: ficha.altura,
    })
}

fn conferir(f: &Ficha) -> Result<(), String> {
    let medidas = [
        ("altura", f.altura, 0.2, 4.0),
        ("cabecas", f.cabecas, 3.0, 8.0),
        ("largura", f.largura, 0.0, 1.0),
    ];
    for (nome, valor, min, max) in medidas {
        // Escrito assim, NaN também cai fora.
        if !(min..=max).contains(&valor) {
            return Err(format!(
                "`{nome}` precisa ficar entre {min} e {max}, e veio {valor}."
            ));
        }
    }
    let cores = [
        ("pele", f.pele),
        ("olhos", f.olhos),
        ("cor_cabelo", f.cor_cabelo),
        ("cor_cima", f.cor_cima),
        ("cor_baixo", f.cor_baixo),
        ("cor_sapato", f.cor_sapato),
        ("listras_cima", f.listras_cima.unwrap_or_default()),
        ("listras_baixo", f.listras_baixo.unwrap_or_default()),
    ];
    match cores
        .iter()
        .find(|(_, c)| c.iter().any(|x| !(0.0..=1.0).contains(x)))
    {
        Some((nome, _)) => Err(format!(
            "`{nome}` é vermelho, verde e azul, cada um de 0 a 1."
        )),
        None => Ok(()),
    }
}

#[derive(Default)]
struct Montagem {
    altura: f32,
    ossos: Vec<Osso>,
    formas: Vec<Forma>,
}

const CHEIA: Vec3 = v(1.0, 1.0, 1.0);

impl Montagem {
    fn osso(&mut self, nome: &'static str, pai: Option<usize>, inicio: Vec3, fim: Vec3) -> usize {
        self.ossos.push(Osso {
            nome,
            pai,
            inicio,
            fim,
        });
        self.ossos.len() - 1
    }

    fn poe(
        &mut self,
        camada: Camada,
        osso: usize,
        (a, ra): (Vec3, f32),
        (b, rb): (Vec3, f32),
        escala: Vec3,
        fusao: f32,
    ) {
        self.formas.push(Forma {
            camada,
            osso,
            a,
            b,
            ra,
            rb,
            escala,
            fusao,
            corta: false,
        });
    }

    fn corta(&mut self, camada: Camada, osso: usize, centro: Vec3, raio: f32, escala: Vec3) {
        let (a, b) = (centro, centro);
        self.formas.push(Forma {
            camada,
            osso,
            a,
            b,
            ra: raio,
            rb: raio,
            escala,
            fusao: 0.006 * self.altura,
            corta: true,
        });
    }

    /// Veste as formas de pele escolhidas: a mesma forma, mais larga, em outra camada.
    fn veste(
        &mut self,
        camada: Camada,
        folga: f32,
        fusao: f32,
        serve: impl Fn(&Forma, &str) -> bool,
    ) {
        let novas: Vec<Forma> = self
            .formas
            .iter()
            .filter(|f| f.camada == Camada::Pele && serve(f, self.ossos[f.osso].nome))
            .map(|f| {
                // Nas formas achatadas, a folga no eixo mais fino é que precisa bastar.
                let folga = folga / f.escala.x.min(f.escala.z).min(1.0);
                Forma {
                    camada,
                    ra: f.ra + folga,
                    rb: f.rb + folga,
                    fusao: f.fusao.min(fusao),
                    ..f.clone()
                }
            })
            .collect();
        self.formas.extend(novas);
    }

    /// Onde a pele começa, vindo da frente, na altura e no lado dados.
    fn frente(&self, x: f32, y: f32) -> f32 {
        let pele: Vec<&Forma> = self
            .formas
            .iter()
            .filter(|f| f.camada == Camada::Pele)
            .collect();
        let mut z = self.altura;
        for _ in 0..200 {
            let d = distancia(&pele, v(x, y, z));
            if d < self.altura * 1e-4 || z < -self.altura {
                break;
            }
            z -= d;
        }
        z
    }
}

fn mistura(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn pessoa(f: &Ficha, m: &mut Montagem) {
    use Camada::{Baixo, Cima, Pele, Sapato};
    let h = f.altura;
    let adulto = (f.cabecas - 3.0) / 5.0;
    let c = h / f.cabecas;
    let largo = mistura(0.82, 1.28, f.largura);
    // Boneco de cabeça grande pede membro mais grosso, senão vira palito.
    let grosso = mistura(1.35, 0.95, adulto) * mistura(0.88, 1.16, f.largura);

    let queixo = h - c;
    let ombro_y = queixo - mistura(0.030, 0.045, adulto) * h;
    let virilha = h * mistura(0.27, 0.475, adulto);
    let quadril_y = virilha + 0.035 * h;
    let tronco = ombro_y - quadril_y;
    let tornozelo_y = 0.042 * h * grosso.max(1.0);
    let joelho_y = tornozelo_y + (quadril_y - tornozelo_y) * 0.5;
    let cintura_y = quadril_y + tronco * 0.36;
    let costela_y = quadril_y + tronco * 0.62;
    // Joelhos com folga para a calça não colar uma perna na outra.
    let perna_x = h * (0.048 * largo).max(0.037 * grosso + 0.013);
    let ombro_x = 0.098 * h * largo;

    let meio = |y: f32, z: f32| v(0.0, y * 1.0, z * h);
    let quadril = m.osso("quadril", None, meio(quadril_y, 0.0), meio(cintura_y, 0.0));
    let coluna = m.osso(
        "coluna",
        Some(quadril),
        meio(cintura_y, 0.0),
        meio(costela_y, 0.0),
    );
    let peito = m.osso(
        "peito",
        Some(coluna),
        meio(costela_y, 0.0),
        meio(ombro_y, -0.004),
    );
    let pescoco = m.osso(
        "pescoco",
        Some(peito),
        meio(ombro_y, -0.004),
        meio(queixo + 0.12 * c, 0.0),
    );
    let cabeca = m.osso(
        "cabeca",
        Some(pescoco),
        meio(queixo + 0.12 * c, 0.0),
        meio(h, 0.0),
    );

    // Tronco.
    // Formas em fila já se cobrem: fusão larga entre elas faria um calombo em cada junta.
    let f_tronco = 0.010 * h;
    let r = h * largo * mistura(1.12, 1.0, adulto);
    m.poe(
        Pele,
        quadril,
        (meio(quadril_y + 0.005 * h, -0.004), 0.066 * r),
        (meio(cintura_y, 0.0), 0.052 * r),
        v(1.28, 1.0, 1.0),
        f_tronco,
    );
    m.poe(
        Pele,
        coluna,
        (meio(cintura_y, 0.0), 0.052 * r),
        (meio(costela_y, 0.002), 0.060 * r),
        v(1.26, 1.0, 0.98),
        f_tronco,
    );
    m.poe(
        Pele,
        peito,
        (meio(costela_y, 0.002), 0.060 * r),
        (meio(ombro_y - 0.045 * h, 0.0), 0.062 * r),
        v(1.34, 1.0, 1.0),
        f_tronco,
    );
    let rp = (0.26 * c).min(0.043 * h);
    m.poe(
        Pele,
        pescoco,
        (meio(ombro_y - 0.02 * h, -0.004), rp * 1.1),
        (meio(queixo + 0.15 * c, -0.002), rp),
        CHEIA,
        0.022 * h,
    );

    // Braços e pernas: lado esquerdo (+X) e depois o direito.
    let (sen, cos) = 20_f32.to_radians().sin_cos();
    let braco = (ombro_y - virilha) * 0.47;
    let mao = 0.095 * h * mistura(1.15, 1.0, adulto);
    for (s, nomes) in [
        (
            1.0,
            [
                "ombro_e",
                "braco_e",
                "antebraco_e",
                "mao_e",
                "dedos_e",
                "polegar_e",
            ],
        ),
        (
            -1.0,
            [
                "ombro_d",
                "braco_d",
                "antebraco_d",
                "mao_d",
                "dedos_d",
                "polegar_d",
            ],
        ),
    ] {
        let desce = v(s * sen, -cos, 0.0);
        let junta = v(s * ombro_x, ombro_y - 0.034 * h, -0.004 * h);
        let cotovelo = junta + desce * braco;
        let punho = cotovelo + desce * (braco * 0.92) + v(0.0, 0.0, 0.006 * h);
        let palma = punho + desce * (mao * 0.46);
        let base = v(s * 0.02 * h, ombro_y - 0.018 * h, -0.004 * h);
        let ombro = m.osso(nomes[0], Some(peito), base, junta);
        let osso_braco = m.osso(nomes[1], Some(ombro), junta, cotovelo);
        let ante = m.osso(nomes[2], Some(osso_braco), cotovelo, punho);
        let osso_mao = m.osso(nomes[3], Some(ante), punho, palma);
        let dedos = m.osso(nomes[4], Some(osso_mao), palma, palma + desce * (mao * 0.5));
        let raiz = punho + desce * (mao * 0.12) + v(0.0, 0.0, mao * 0.16);
        let ponta = raiz + desce * (mao * 0.34) + v(0.0, 0.0, mao * 0.22);
        let polegar = m.osso(nomes[5], Some(osso_mao), raiz, ponta);

        let g = h * grosso;
        let fus = 0.018 * h;
        m.poe(
            Pele,
            ombro,
            (base, 0.030 * g),
            (junta, 0.029 * g),
            CHEIA,
            0.026 * h,
        );
        m.poe(
            Pele,
            osso_braco,
            (junta, 0.030 * g),
            (cotovelo, 0.021 * g),
            CHEIA,
            fus,
        );
        let meio_ante = cotovelo.ate(punho, 0.3);
        m.poe(
            Pele,
            ante,
            (cotovelo, 0.021 * g),
            (meio_ante, 0.022 * g),
            CHEIA,
            fus,
        );
        m.poe(
            Pele,
            ante,
            (meio_ante, 0.022 * g),
            (punho, 0.0145 * g),
            CHEIA,
            fus,
        );
        m.poe(
            Pele,
            osso_mao,
            (punho + desce * (mao * 0.16), mao * 0.20),
            (palma - desce * (mao * 0.06), mao * 0.24),
            v(0.5, 1.0, 1.0),
            0.010 * h,
        );
        for (k, (comprido, lado)) in [(0.44, 1.5), (0.50, 0.5), (0.47, -0.5), (0.37, -1.5)]
            .into_iter()
            .enumerate()
        {
            let z = v(0.0, 0.0, lado * mao * 0.135);
            let inicio = palma + z * 0.92 - desce * (mao * 0.08);
            let fim = palma + z * 1.12 + desce * (mao * comprido) + v(-s * mao * 0.05, 0.0, 0.0);
            let fino = if k == 3 { 0.88 } else { 1.0 };
            m.poe(
                Pele,
                dedos,
                (inicio, mao * 0.072 * fino),
                (fim, mao * 0.058 * fino),
                CHEIA,
                0.0035 * h,
            );
        }
        m.poe(
            Pele,
            polegar,
            (raiz, mao * 0.095),
            (ponta, mao * 0.066),
            CHEIA,
            0.008 * h,
        );
    }

    let pe = 0.088 * h * mistura(1.12, 1.0, adulto);
    for (s, nomes) in [
        (1.0, ["coxa_e", "perna_e", "pe_e"]),
        (-1.0, ["coxa_d", "perna_d", "pe_d"]),
    ] {
        let g = h * grosso;
        let junta = v(s * perna_x, quadril_y, 0.0);
        // O joelho um nada à frente diz para que lado ele dobra.
        let joelho = v(s * perna_x, joelho_y, 0.006 * h);
        let tornozelo = v(s * perna_x * 0.98, tornozelo_y, -0.008 * h);
        let ponta = v(s * perna_x * 1.02, 0.0, tornozelo.z + pe);
        let coxa = m.osso(nomes[0], Some(quadril), junta, joelho);
        let perna = m.osso(nomes[1], Some(coxa), joelho, tornozelo);
        let osso_pe = m.osso(nomes[2], Some(perna), tornozelo, ponta);

        let fus = 0.022 * h;
        m.poe(
            Pele,
            coxa,
            (junta - v(0.0, 0.01 * h, 0.0), 0.047 * g),
            (joelho, 0.030 * g),
            CHEIA,
            fus,
        );
        let panturrilha = joelho.ate(tornozelo, 0.28) - v(0.0, 0.0, 0.008 * h);
        m.poe(
            Pele,
            perna,
            (joelho, 0.029 * g),
            (panturrilha, 0.031 * g),
            CHEIA,
            0.010 * h,
        );
        m.poe(
            Pele,
            perna,
            (panturrilha, 0.031 * g),
            (tornozelo, 0.019 * g),
            CHEIA,
            0.010 * h,
        );
        // A pele do pé fica acima do chão o tanto da sola.
        let (sola, rc, rt) = (0.011 * h, 0.020 * g, 0.015 * g);
        let calcanhar = v(tornozelo.x, rc + sola, tornozelo.z - 0.010 * h);
        let dedos = v(ponta.x, rt * 0.8 + sola, ponta.z - rt * 1.25 - 0.008 * h);
        m.poe(
            Pele,
            osso_pe,
            (calcanhar, rc),
            (dedos, rt),
            v(1.25, 0.9, 1.0),
            0.014 * h,
        );
    }

    rosto(f, m, cabeca, c);
    cabelo(f, m, cabeca, c, ombro_y);

    // Roupa: a mesma forma da pele, um pouco mais larga, cortada nas barras.
    let (folga_baixo, folga_cima) = (0.008 * h, 0.014 * h);
    let barra = match f.baixo {
        ParteDeBaixo::Calca => tornozelo_y + 0.004 * h,
        ParteDeBaixo::Bermuda => joelho_y + 0.035 * h,
        _ => joelho_y + 0.045 * h,
    };
    match f.baixo {
        ParteDeBaixo::Nenhuma => {}
        ParteDeBaixo::Saia => {
            m.veste(Baixo, folga_baixo, h, |_, nome| nome == "quadril");
            let (alto, baixo) = (
                meio(quadril_y + 0.025 * h, 0.0),
                meio(barra - 0.05 * h, 0.0),
            );
            // Meia largura que passa por fora das duas coxas, e abre até a barra.
            let meia = perna_x + 0.047 * h * grosso + folga_baixo * 1.5;
            m.poe(
                Baixo,
                quadril,
                (alto, meia / 1.2),
                (baixo, (meia + 0.035 * h) / 1.2),
                v(1.2, 1.0, 1.12),
                0.02 * h,
            );
        }
        _ => {
            m.veste(Baixo, folga_baixo, 0.008 * h, |_, nome| {
                nome == "quadril" || nome.starts_with("coxa") || nome.starts_with("perna")
            });
            // Um cone por cima deixa a calça cair reta, sem marcar a panturrilha.
            for i in 0..m.ossos.len() {
                let Osso {
                    nome, inicio, fim, ..
                } = m.ossos[i];
                if nome.starts_with("perna") {
                    let g = h * grosso;
                    m.poe(
                        Baixo,
                        i,
                        (inicio, 0.031 * g + folga_baixo),
                        (fim - v(0.0, 0.0, 0.004 * h), 0.030 * g + folga_baixo),
                        CHEIA,
                        0.012 * h,
                    );
                }
            }
        }
    }
    if f.baixo != ParteDeBaixo::Nenhuma {
        corte_reto(m, Baixo, quadril, cintura_y + 0.012 * h, 1.0);
        corte_reto(m, Baixo, quadril, barra, -1.0);
    }
    if f.cima != ParteDeCima::Nenhuma {
        let longa = f.cima == ParteDeCima::MangaLonga;
        m.veste(Cima, folga_cima, h, |_, nome| {
            matches!(
                nome,
                "quadril"
                    | "coluna"
                    | "peito"
                    | "pescoco"
                    | "ombro_e"
                    | "ombro_d"
                    | "braco_e"
                    | "braco_d"
                    | "coxa_e"
                    | "coxa_d"
            ) || (longa && nome.starts_with("antebraco"))
        });
        corte_reto(m, Cima, quadril, quadril_y + 0.012 * h, -1.0);
        corte_reto(m, Cima, peito, ombro_y + 0.014 * h, 1.0);
        for i in 0..m.ossos.len() {
            let Osso {
                nome, inicio, fim, ..
            } = m.ossos[i];
            let fica = if longa { 0.93 } else { 0.58 };
            if nome.starts_with(if longa { "antebraco" } else { "braco" }) {
                let raio = 0.075 * h;
                let centro = inicio.ate(fim, fica) + (fim - inicio).unitario() * raio;
                m.corta(Cima, i, centro, raio, CHEIA);
            }
        }
    }
    m.veste(Sapato, 0.009 * h, h, |_, nome| nome.starts_with("pe_"));
    for s in ["pe_e", "pe_d"] {
        let Some(i) = m.ossos.iter().position(|o| o.nome == s) else {
            continue;
        };
        let (a, b) = (m.ossos[i].inicio, m.ossos[i].fim);
        let (rs, rc) = (0.008 * h, 0.021 * h * grosso);
        // Cano curto e sola, que é o ponto mais baixo do corpo.
        m.poe(
            Sapato,
            i,
            (a - v(0.0, 0.006 * h, 0.0), rc),
            (a - v(0.0, 0.014 * h, 0.0), rc),
            CHEIA,
            0.012 * h,
        );
        let tras = v(a.x, rs, a.z - 0.014 * h);
        let frente = v(b.x, rs, b.z - 0.030 * h);
        m.poe(
            Sapato,
            i,
            (tras, rs),
            (frente, rs),
            v(0.030 * grosso / 0.008, 1.0, 1.6),
            0.008 * h,
        );
    }
}

/// Esfera tão grande que corta quase reto. `lado` 1 tira o que está acima de `y`; -1, o de baixo.
fn corte_reto(m: &mut Montagem, camada: Camada, osso: usize, y: f32, lado: f32) {
    let raio = m.altura * 3.0;
    m.corta(camada, osso, v(0.0, y + lado * raio, 0.0), raio, CHEIA);
}

fn rosto(f: &Ficha, m: &mut Montagem, cabeca: usize, c: f32) {
    use Camada::{Olho, Pele};
    let h = f.altura;
    let em = |x: f32, y: f32, z: f32| v(x * c, h - y * c, z * c);
    let cranio = em(0.0, 0.42, -0.02);
    m.poe(
        Pele,
        cabeca,
        (cranio, 0.42 * c),
        (cranio, 0.42 * c),
        v(0.86, 1.0, 0.98),
        0.02 * c,
    );
    m.poe(
        Pele,
        cabeca,
        (em(0.0, 0.60, 0.06), 0.31 * c),
        (em(0.0, 0.84, 0.15), 0.155 * c),
        CHEIA,
        0.10 * c,
    );
    for s in [-1.0, 1.0] {
        let orelha = em(s * 0.365, 0.55, -0.02);
        m.poe(
            Pele,
            cabeca,
            (orelha, 0.095 * c),
            (orelha, 0.095 * c),
            v(0.45, 1.0, 0.7),
            0.03 * c,
        );
    }
    let y_nariz = h - 0.64 * c;
    let z = m.frente(0.0, y_nariz);
    m.poe(
        Pele,
        cabeca,
        (v(0.0, y_nariz + 0.08 * c, z - 0.02 * c), 0.028 * c),
        (v(0.0, y_nariz, z + 0.02 * c), 0.045 * c),
        CHEIA,
        0.05 * c,
    );

    // Cabeça grande em relação ao corpo combina com olho grande.
    let olho = c * mistura(0.082, 0.052, (f.cabecas - 3.0) / 5.0);
    for s in [-1.0, 1.0] {
        let (x, y) = (s * 0.155 * c, h - 0.52 * c);
        let centro = v(x, y, m.frente(x, y) - olho * 0.12);
        m.poe(
            Olho,
            cabeca,
            (centro, olho),
            (centro, olho),
            v(0.72, 1.0, 0.4),
            0.0,
        );
        let sobrancelha = |x: f32, y: f32| v(x, y, m.frente(x, y));
        let (a, b) = (
            sobrancelha(x - s * 0.055 * c, y + olho + 0.045 * c),
            sobrancelha(x + s * 0.075 * c, y + olho + 0.035 * c),
        );
        m.poe(Olho, cabeca, (a, 0.018 * c), (b, 0.012 * c), CHEIA, 0.0);
    }
    let boca = |x: f32, y: f32| v(x * c, h - y * c, m.frente(x * c, h - y * c));
    let pontos = [
        boca(-0.095, 0.765),
        boca(-0.05, 0.785),
        boca(0.0, 0.792),
        boca(0.05, 0.785),
        boca(0.095, 0.765),
    ];
    for par in pontos.windows(2) {
        m.poe(
            Olho,
            cabeca,
            (par[0], 0.010 * c),
            (par[1], 0.010 * c),
            CHEIA,
            0.004 * c,
        );
    }
}

fn cabelo(f: &Ficha, m: &mut Montagem, cabeca: usize, c: f32, ombro_y: f32) {
    use Camada::Cabelo as Fio;
    let h = f.altura;
    let em = |x: f32, y: f32, z: f32| v(x * c, h - y * c, z * c);
    if f.cabelo == Cabelo::Careca {
        return;
    }
    let mut corpo_do_cabelo = Montagem {
        altura: h,
        ..Montagem::default()
    };
    let t = &mut corpo_do_cabelo;
    let touca = em(0.0, 0.425, -0.03);
    t.poe(
        Fio,
        cabeca,
        (touca, 0.45 * c),
        (touca, 0.45 * c),
        v(0.90, 0.98, 0.99),
        0.05 * c,
    );
    // Franja de lado: o que tira o cabelo de parecer um capacete.
    t.poe(
        Fio,
        cabeca,
        (em(-0.16, 0.14, 0.27), 0.10 * c),
        (em(0.17, 0.20, 0.30), 0.065 * c),
        v(1.0, 0.8, 0.8),
        0.08 * c,
    );
    match f.cabelo {
        Cabelo::Careca | Cabelo::Curto => {}
        Cabelo::Medio | Cabelo::Longo => {
            let longo = f.cabelo == Cabelo::Longo;
            let fim = if longo {
                ombro_y - 0.05 * h
            } else {
                h - 0.98 * c
            };
            for s in [-1.0, 1.0] {
                t.poe(
                    Fio,
                    cabeca,
                    (em(s * 0.33, 0.45, -0.08), 0.12 * c),
                    (v(s * 0.35 * c, h - 0.95 * c, -0.10 * c), 0.085 * c),
                    v(0.8, 1.0, 1.5),
                    0.08 * c,
                );
            }
            let y_base = fim + 0.12 * c;
            t.poe(
                Fio,
                cabeca,
                (em(0.0, 0.50, -0.20), 0.30 * c),
                (
                    v(0.0, y_base, -0.27 * c - if longo { 0.03 * h } else { 0.0 }),
                    0.19 * c,
                ),
                v(1.25, 1.0, 0.7),
                0.10 * c,
            );
        }
    }
    // Abre o rosto; o curto abre também as orelhas.
    t.corta(
        Fio,
        cabeca,
        em(0.0, 0.74, 0.47),
        0.44 * c,
        v(0.82, 1.1, 1.0),
    );
    if f.cabelo == Cabelo::Curto {
        for s in [-1.0, 1.0] {
            t.corta(
                Fio,
                cabeca,
                em(s * 0.42, 0.66, 0.02),
                0.17 * c,
                v(1.0, 1.25, 1.0),
            );
        }
    }
    m.formas.extend(corpo_do_cabelo.formas);
}

fn quadrupede(f: &Ficha, m: &mut Montagem) {
    use Camada::{Olho, Pele, Sapato};
    let h = f.altura;
    let largo = mistura(0.82, 1.25, f.largura);
    let c = h * mistura(0.46, 0.30, (f.cabecas - 3.0) / 5.0);
    let (lombo, tornozelo) = (0.50 * h, 0.075 * h);
    let ponto = |y: f32, z: f32| v(0.0, y * h, z * h);
    let quadril = m.osso("quadril", None, ponto(0.52, -0.30), ponto(0.53, -0.10));
    let coluna = m.osso(
        "coluna",
        Some(quadril),
        ponto(0.53, -0.10),
        ponto(0.53, 0.08),
    );
    let peito = m.osso("peito", Some(coluna), ponto(0.53, 0.08), ponto(0.55, 0.26));
    let centro = v(0.0, h - 0.43 * c, 0.40 * h);
    let pescoco = m.osso(
        "pescoco",
        Some(peito),
        ponto(0.56, 0.24),
        centro - v(0.0, 0.2 * c, 0.1 * c),
    );
    let cabeca = m.osso(
        "cabeca",
        Some(pescoco),
        centro - v(0.0, 0.2 * c, 0.1 * c),
        centro + v(0.0, 0.43 * c, 0.0),
    );
    let boca = centro + v(0.0, -0.13 * c, 0.34 * c);
    let focinho = m.osso(
        "focinho",
        Some(cabeca),
        boca,
        boca + v(0.0, -0.02 * c, 0.30 * c),
    );

    let fus = 0.008 * h;
    let r = h * largo;
    m.poe(
        Pele,
        quadril,
        (ponto(0.52, -0.30), 0.110 * r),
        (ponto(0.52, -0.10), 0.112 * r),
        v(0.95, 1.0, 1.0),
        fus,
    );
    m.poe(
        Pele,
        coluna,
        (ponto(0.52, -0.10), 0.112 * r),
        (ponto(0.52, 0.08), 0.125 * r),
        v(0.95, 1.0, 1.0),
        fus,
    );
    m.poe(
        Pele,
        peito,
        (ponto(0.52, 0.08), 0.125 * r),
        (ponto(0.54, 0.23), 0.122 * r),
        v(0.95, 1.0, 1.0),
        fus,
    );
    m.poe(
        Pele,
        pescoco,
        (ponto(0.57, 0.24), 0.095 * r),
        (centro - v(0.0, 0.12 * c, 0.1 * c), 0.24 * c),
        CHEIA,
        0.035 * h,
    );
    m.poe(
        Pele,
        cabeca,
        (centro, 0.43 * c),
        (centro, 0.43 * c),
        v(0.95, 1.0, 0.95),
        0.03 * h,
    );
    m.poe(
        Pele,
        focinho,
        (boca - v(0.0, 0.03 * c, 0.06 * c), 0.21 * c),
        (boca + v(0.0, -0.05 * c, 0.20 * c), 0.145 * c),
        v(1.1, 0.9, 1.0),
        0.03 * h,
    );
    let nariz = boca + v(0.0, 0.03 * c, 0.335 * c);
    m.poe(
        Sapato,
        focinho,
        (nariz, 0.062 * c),
        (nariz, 0.062 * c),
        v(1.25, 0.85, 0.8),
        0.0,
    );

    for (s, nome) in [(1.0, "orelha_e"), (-1.0, "orelha_d")] {
        // Orelha caída: o alto da cabeça continua sendo o ponto mais alto.
        let base = centro + v(s * 0.34 * c, 0.24 * c, -0.02 * c);
        let ponta = base + v(s * 0.13 * c, -0.42 * c, 0.02 * c);
        let osso = m.osso(nome, Some(cabeca), base, ponta);
        m.poe(
            Pele,
            osso,
            (base, 0.11 * c),
            (ponta, 0.13 * c),
            v(0.5, 1.0, 1.0),
            0.05 * c,
        );
    }
    let mut pai = quadril;
    let mut onde = ponto(0.58, -0.385);
    for (i, nome) in ["rabo1", "rabo2", "rabo3"].into_iter().enumerate() {
        let sobe = [0.05, 0.075, 0.085][i];
        let fim = onde + ponto(sobe, [-0.075, -0.05, -0.015][i]);
        pai = m.osso(nome, Some(pai), onde, fim);
        let grosso = |k: usize| (0.034 - 0.006 * k as f32) * h;
        m.poe(
            Pele,
            pai,
            (onde, grosso(i)),
            (fim, grosso(i + 1)),
            CHEIA,
            0.02 * h,
        );
        onde = fim;
    }
    for (z, joelho_z, grossa, nomes) in [
        (
            -0.30,
            0.035,
            0.068,
            [
                ["coxa_te", "perna_te", "pe_te"],
                ["coxa_td", "perna_td", "pe_td"],
            ],
        ),
        (
            0.20,
            -0.020,
            0.054,
            [
                ["coxa_fe", "perna_fe", "pe_fe"],
                ["coxa_fd", "perna_fd", "pe_fd"],
            ],
        ),
    ] {
        for (s, nomes) in [1.0, -1.0].into_iter().zip(nomes) {
            let x = s * 0.072 * r;
            let junta = v(x, lombo - 0.02 * h, z * h);
            let joelho = v(x, 0.27 * h, (z + joelho_z) * h);
            let pulso = v(x, tornozelo, z * h);
            let coxa = m.osso(
                nomes[0],
                Some(if z < 0.0 { quadril } else { peito }),
                junta,
                joelho,
            );
            let perna = m.osso(nomes[1], Some(coxa), joelho, pulso);
            let pe = m.osso(nomes[2], Some(perna), pulso, v(x, 0.0, pulso.z + 0.07 * h));
            let g = mistura(0.9, 1.15, f.largura) * h;
            m.poe(
                Pele,
                coxa,
                (junta, grossa * g),
                (joelho, 0.040 * g),
                v(0.85, 1.0, 1.0),
                0.03 * h,
            );
            m.poe(
                Pele,
                perna,
                (joelho, 0.040 * g),
                (pulso, 0.032 * g),
                CHEIA,
                0.02 * h,
            );
            let rp = 0.040 * g;
            m.poe(
                Pele,
                pe,
                (v(x, rp * 0.8, pulso.z), rp),
                (v(x, rp * 0.8, pulso.z + 0.038 * h), rp),
                v(1.0, 0.8, 1.0),
                0.015 * h,
            );
        }
    }
    let olho = 0.068 * c;
    for s in [-1.0, 1.0] {
        let (x, y) = (s * 0.17 * c, centro.y + 0.07 * c);
        let lugar = v(x, y, m.frente(x, y) - olho * 0.2);
        m.poe(
            Olho,
            cabeca,
            (lugar, olho),
            (lugar, olho),
            v(0.85, 1.0, 0.5),
            0.0,
        );
    }
    if f.cabelo != Cabelo::Careca {
        let alto = centro + v(0.0, 0.30 * c, 0.02 * c);
        m.poe(
            Camada::Cabelo,
            cabeca,
            (alto, 0.13 * c),
            (alto + v(0.0, -0.02 * c, 0.22 * c), 0.06 * c),
            v(1.0, 0.95, 1.0),
            0.0,
        );
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn fichas() -> Vec<Ficha> {
        let mut saida = Vec::new();
        for especie in [Especie::Pessoa, Especie::Quadrupede] {
            for cabelo in [Cabelo::Careca, Cabelo::Curto, Cabelo::Medio, Cabelo::Longo] {
                for (cima, baixo) in [
                    (ParteDeCima::Nenhuma, ParteDeBaixo::Nenhuma),
                    (ParteDeCima::Camiseta, ParteDeBaixo::Bermuda),
                    (ParteDeCima::MangaLonga, ParteDeBaixo::Calca),
                    (ParteDeCima::Camiseta, ParteDeBaixo::Saia),
                ] {
                    for (largura, cabecas, altura) in
                        [(0.0, 3.0, 0.4), (0.5, 5.0, 1.7), (1.0, 8.0, 3.0)]
                    {
                        saida.push(Ficha {
                            especie,
                            cabelo,
                            cima,
                            baixo,
                            largura,
                            cabecas,
                            altura,
                            ..Ficha::default()
                        });
                    }
                }
            }
        }
        saida
    }

    #[test]
    fn toda_combinacao_monta_com_osso_em_ordem_e_altura_certa() {
        for ficha in fichas() {
            let c = montar(&ficha).unwrap();
            assert!(
                c.ossos
                    .iter()
                    .enumerate()
                    .all(|(i, o)| o.pai.map_or(i == 0, |p| p < i)),
                "{ficha:?}"
            );
            assert!(c.formas.iter().all(|f| f.osso < c.ossos.len()));
            let alto = |y: f32| {
                c.formas.iter().filter(|f| !f.corta).any(|f| {
                    distancia(&[f], v(f.a.x, y, f.a.z)).min(distancia(&[f], v(f.b.x, y, f.b.z)))
                        < 0.0
                })
            };
            let h = ficha.altura;
            assert!(
                alto(h * 0.99) && !alto(h * 1.02),
                "alto da cabeça: {ficha:?}"
            );
            assert!(alto(h * 0.015) && !alto(-h * 0.01), "chão: {ficha:?}");
        }
    }

    #[test]
    fn lados_espelhados() {
        for ficha in fichas() {
            let c = montar(&ficha).unwrap();
            for o in &c.ossos {
                let Some(base) = o.nome.strip_suffix('e') else {
                    continue;
                };
                let Some(par) = c
                    .ossos
                    .iter()
                    .find(|p| p.nome.strip_suffix('d') == Some(base))
                else {
                    continue;
                };
                assert!(
                    (o.inicio.x + par.inicio.x).abs() < 1e-5
                        && (o.inicio.y - par.inicio.y).abs() < 1e-5,
                    "{}",
                    o.nome
                );
                assert!(o.inicio.x > 0.0, "a esquerda dele é +X: {}", o.nome);
            }
        }
    }

    #[test]
    fn recusa_medida_sem_pe_nem_cabeca() {
        let base = Ficha::default();
        for (ficha, campo) in [
            (
                Ficha {
                    altura: 9.0,
                    ..base.clone()
                },
                "altura",
            ),
            (
                Ficha {
                    altura: f32::NAN,
                    ..base.clone()
                },
                "altura",
            ),
            (
                Ficha {
                    cabecas: 2.0,
                    ..base.clone()
                },
                "cabecas",
            ),
            (
                Ficha {
                    largura: 1.5,
                    ..base.clone()
                },
                "largura",
            ),
            (
                Ficha {
                    pele: [0.5, 2.0, 0.5],
                    ..base.clone()
                },
                "pele",
            ),
        ] {
            assert!(montar(&ficha).unwrap_err().contains(campo));
        }
    }
}
