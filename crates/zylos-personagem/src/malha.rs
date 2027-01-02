//! Da lista de formas à superfície: distância com sinal, Surface Nets e pesos dos ossos.

use crate::conta::{Vec3, v};
use crate::{Camada, Corpo, Forma, Malha, Tinta};
use std::collections::HashMap;

const CAMADAS: [Camada; 6] = [
    Camada::Pele,
    Camada::Baixo,
    Camada::Cima,
    Camada::Sapato,
    Camada::Cabelo,
    Camada::Olho,
];
const BLOCO: usize = 8;
const MAX_AMOSTRAS: usize = 40_000_000;

/// Uma malha por camada que tenha alguma forma. A pele vem primeiro: a roupa copia os pesos dela,
/// para dobrar junto e não deixar o corpo atravessar.
pub fn gerar(corpo: &Corpo) -> Vec<Malha> {
    gerar_em(corpo, 1.0)
}

/// O mesmo, com células `grossura` vezes maiores: a silhueta sai rápido, para procurar medidas.
pub fn gerar_em(corpo: &Corpo, grossura: f32) -> Vec<Malha> {
    let dedos = corpo.ossos.iter().any(|o| o.nome.starts_with("dedos"));
    let mut malhas: Vec<Malha> = Vec::new();
    for camada in CAMADAS {
        let formas = da_camada(corpo, camada);
        if formas.iter().all(|f| f.corta) {
            continue;
        }
        let (pontos, triangulos) = superficie(
            &formas,
            celula(camada, corpo.altura, dedos) * grossura,
            camada != Camada::Olho,
        );
        if triangulos.is_empty() {
            continue;
        }
        let normais = pontos
            .iter()
            .map(|&p| gradiente(&formas, p, corpo.altura * 5e-4).unitario())
            .collect();
        let pele = malhas.iter().find(|m| m.camada == Camada::Pele);
        let brutos = match (camada, pele) {
            (Camada::Cabelo | Camada::Olho, _) => rigidos(&formas, &pontos),
            (Camada::Pele, _) | (_, None) => por_distancia(corpo, &formas, &pontos),
            (Camada::Baixo, Some(_)) if saia(corpo, &formas) => {
                da_saia(corpo, &pontos).unwrap_or_else(|| rigidos(&formas, &pontos))
            }
            (_, Some(pele)) => da_pele(pele, &pontos, corpo.altura * 0.02),
        };
        let voltas = match camada {
            Camada::Cabelo | Camada::Olho => 0,
            Camada::Baixo => 12,
            Camada::Cima => 24,
            _ => 5,
        };
        let (ossos, pesos) = alisar(brutos, &triangulos, corpo.ossos.len(), voltas);
        let cor = corpo.cores.iter().find(|(c, _)| *c == camada).map_or(
            Tinta {
                cor: [0.8; 3],
                listras: None,
            },
            |(_, cor)| *cor,
        );
        malhas.push(Malha {
            camada,
            cor,
            pontos,
            normais,
            ossos,
            pesos,
            triangulos,
        });
    }
    malhas
}

/// Triângulos que alguém pode ver. A pele logo abaixo da roupa sai do arquivo: pesa no jogo e é
/// ela que aparece quando a roupa dobra. Dentro da saia, que é
/// aberta embaixo, a pele longe do pano fica.
pub fn visiveis(corpo: &Corpo, malha: &Malha) -> Vec<[u32; 3]> {
    if malha.camada == Camada::Baixo && saia(corpo, &da_camada(corpo, Camada::Baixo)) {
        // A superfície nasce fechada; a saia de verdade não tem tampa embaixo.
        let tampa = |t: &[u32; 3]| t.iter().all(|&i| malha.normais[i as usize].y < -0.7);
        return malha
            .triangulos
            .iter()
            .filter(|t| !tampa(t))
            .copied()
            .collect();
    }
    if malha.camada != Camada::Pele {
        return malha.triangulos.clone();
    }
    let roupas: Vec<(Vec<&Forma>, f32)> = [Camada::Baixo, Camada::Cima, Camada::Sapato]
        .into_iter()
        .map(|c| da_camada(corpo, c))
        .filter(|f| f.iter().any(|f| !f.corta))
        .map(|f| {
            let aberta = saia(corpo, &f);
            (
                f,
                if aberta {
                    -0.03 * corpo.altura
                } else {
                    f32::NEG_INFINITY
                },
            )
        })
        .collect();
    let raso = -0.004 * corpo.altura;
    let coberto: Vec<bool> = malha
        .pontos
        .iter()
        .map(|&p| {
            roupas
                .iter()
                .any(|(r, fundo)| (*fundo..raso).contains(&distancia(r, p)))
        })
        .collect();
    malha
        .triangulos
        .iter()
        .filter(|t| !t.iter().all(|&i| coberto[i as usize]))
        .copied()
        .collect()
}

/// A parte de baixo que não veste perna nenhuma.
fn saia(corpo: &Corpo, formas: &[&Forma]) -> bool {
    formas
        .iter()
        .all(|f| f.camada == Camada::Baixo && !corpo.ossos[f.osso].nome.starts_with("coxa"))
}

/// A saia passa do quadril para as duas coxas aos poucos, de cima para baixo e de um lado ao
/// outro. Copiar o peso da pele rasgaria o pano no meio, onde uma perna acaba e a outra começa.
fn da_saia(corpo: &Corpo, pontos: &[Vec3]) -> Option<Pesos> {
    let acha = |nome: &str| corpo.ossos.iter().position(|o| o.nome == nome);
    let (e, d) = (acha("coxa_e")?, acha("coxa_d")?);
    let quadril = corpo.ossos[e].pai?;
    let (alto, baixo) = (corpo.ossos[e].inicio.y, corpo.ossos[e].fim.y);
    let macio = |t: f32| t.clamp(0.0, 1.0).powi(2) * (3.0 - 2.0 * t.clamp(0.0, 1.0));
    let meia = corpo.ossos[e].inicio.x * 0.6;
    Some(
        pontos
            .iter()
            .map(|p| {
                let desce = macio((alto + corpo.altura * 0.03 - p.y) / ((alto - baixo) * 0.5));
                let lado = macio(0.5 + 0.5 * p.x / meia);
                vec![
                    (quadril, 1.0 - desce),
                    (e, desce * lado),
                    (d, desce * (1.0 - lado)),
                ]
            })
            .collect(),
    )
}

pub fn da_camada(corpo: &Corpo, camada: Camada) -> Vec<&Forma> {
    corpo.formas.iter().filter(|f| f.camada == camada).collect()
}

fn celula(camada: Camada, altura: f32, dedos: bool) -> f32 {
    altura
        / match camada {
            Camada::Olho => 300.0,
            // Dedo de gente pede malha fina; pata, não.
            Camada::Pele if dedos => 220.0,
            Camada::Pele => 110.0,
            Camada::Cabelo => 130.0,
            _ => 130.0,
        }
}

/// Distância com sinal (negativa dentro) da união suave das formas, menos as que cortam.
pub fn distancia(formas: &[&Forma], p: Vec3) -> f32 {
    let soma = formas
        .iter()
        .filter(|f| !f.corta)
        .fold(f32::INFINITY, |d, f| suave(d, de_uma(f, p), f.fusao));
    formas
        .iter()
        .filter(|f| f.corta)
        .fold(soma, |d, f| -suave(-d, de_uma(f, p), f.fusao))
}

/// Mínimo suave polinomial: só mexe onde as duas distâncias diferem menos que `k`.
fn suave(a: f32, b: f32, k: f32) -> f32 {
    let h = if k > 0.0 {
        (k - (a - b).abs()).max(0.0) / k
    } else {
        0.0
    };
    a.min(b) - h * h * k * 0.25
}

/// Cone de pontas redondas (Inigo Quilez) no espaço achatado da forma. Multiplicar pela menor
/// escala faz a conta errar só para menos, e isso a grade por blocos aguenta.
fn de_uma(f: &Forma, p: Vec3) -> f32 {
    let e = f.escala;
    let leva = |q: Vec3| {
        v(
            (q.x - f.a.x) / e.x,
            (q.y - f.a.y) / e.y,
            (q.z - f.a.z) / e.z,
        )
    };
    let (pa, ba) = (leva(p), leva(f.b));
    let menor = e.x.min(e.y).min(e.z);
    let (l2, rr) = (ba.dot(ba), f.ra - f.rb);
    let a2 = l2 - rr * rr;
    if a2 <= 1e-12 {
        // Uma ponta engole a outra: sobra a esfera maior.
        let d = if rr >= 0.0 {
            pa.tamanho() - f.ra
        } else {
            (pa - ba).tamanho() - f.rb
        };
        return d * menor;
    }
    let il2 = 1.0 / l2;
    let y = pa.dot(ba);
    let z = y - l2;
    let fora = pa * l2 - ba * y;
    let x2 = fora.dot(fora);
    let (y2, z2) = (y * y * l2, z * z * l2);
    let k = rr.signum() * rr * rr * x2;
    let d = if z.signum() * a2 * z2 > k {
        (x2 + z2).sqrt() * il2 - f.rb
    } else if y.signum() * a2 * y2 < k {
        (x2 + y2).sqrt() * il2 - f.ra
    } else {
        ((x2 * a2 * il2).sqrt() + y * rr) * il2 - f.ra
    };
    d * menor
}

fn gradiente(formas: &[&Forma], p: Vec3, h: f32) -> Vec3 {
    let d = |o: Vec3| distancia(formas, p + o) - distancia(formas, p - o);
    v(d(v(h, 0.0, 0.0)), d(v(0.0, h, 0.0)), d(v(0.0, 0.0, h))) * (0.5 / h)
}

/// Surface Nets: um ponto por célula que a superfície cruza, um quadrado por aresta cruzada.
fn superficie(formas: &[&Forma], celula: f32, tira_soltos: bool) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let (min, max) = caixa(formas);
    let mut passo = celula;
    let (min, n) = loop {
        let base = min - v(passo, passo, passo) * 2.0;
        let conta =
            |a: f32, b: f32| (((b - a) / passo).ceil() as usize + 3).div_ceil(BLOCO) * BLOCO + 1;
        let n = [
            conta(base.x, max.x),
            conta(base.y, max.y),
            conta(base.z, max.z),
        ];
        if n[0].saturating_mul(n[1]).saturating_mul(n[2]) <= MAX_AMOSTRAS {
            break (base, n);
        }
        passo *= 1.25;
    };
    let lugar = |i: usize, j: usize, k: usize| min + v(i as f32, j as f32, k as f32) * passo;
    let idx = |i: usize, j: usize, k: usize| (i * n[1] + j) * n[2] + k;

    // Só calcula os blocos que a superfície pode tocar; nos outros basta o sinal do centro.
    let mut campo = vec![passo; n[0] * n[1] * n[2]];
    let meia = passo * BLOCO as f32 * 0.5 * 3.0_f32.sqrt();
    for bi in (0..n[0] - 1).step_by(BLOCO) {
        for bj in (0..n[1] - 1).step_by(BLOCO) {
            for bk in (0..n[2] - 1).step_by(BLOCO) {
                let m = passo * BLOCO as f32 * 0.5;
                let centro = distancia(formas, lugar(bi, bj, bk) + v(m, m, m));
                let longe = centro.abs() > meia * 1.01;
                for i in bi..=bi + BLOCO {
                    for j in bj..=bj + BLOCO {
                        for k in bk..=bk + BLOCO {
                            campo[idx(i, j, k)] = if longe {
                                centro
                            } else {
                                distancia(formas, lugar(i, j, k))
                            };
                        }
                    }
                }
            }
        }
    }

    let mut vertice: HashMap<usize, u32> = HashMap::new();
    let mut pontos = Vec::new();
    for i in 0..n[0] - 1 {
        for j in 0..n[1] - 1 {
            for k in 0..n[2] - 1 {
                if let Some(c) = meio_da_celula(&campo, |a, b, c| idx(i + a, j + b, k + c)) {
                    vertice.insert(idx(i, j, k), pontos.len() as u32);
                    pontos.push(lugar(i, j, k) + c * passo);
                }
            }
        }
    }
    for p in &mut pontos {
        puxar(formas, p, passo);
    }

    let mut triangulos = Vec::new();
    for i in 1..n[0] - 1 {
        for j in 1..n[1] - 1 {
            for k in 1..n[2] - 1 {
                let aqui = campo[idx(i, j, k)] < 0.0;
                let eixos = [
                    (
                        idx(i + 1, j, k),
                        [
                            idx(i, j - 1, k - 1),
                            idx(i, j, k - 1),
                            idx(i, j, k),
                            idx(i, j - 1, k),
                        ],
                    ),
                    (
                        idx(i, j + 1, k),
                        [
                            idx(i - 1, j, k - 1),
                            idx(i - 1, j, k),
                            idx(i, j, k),
                            idx(i, j, k - 1),
                        ],
                    ),
                    (
                        idx(i, j, k + 1),
                        [
                            idx(i - 1, j - 1, k),
                            idx(i, j - 1, k),
                            idx(i, j, k),
                            idx(i - 1, j, k),
                        ],
                    ),
                ];
                for (outro, celulas) in eixos {
                    if aqui == (campo[outro] < 0.0) {
                        continue;
                    }
                    let mut q = celulas.map(|c| vertice[&c]);
                    if !aqui {
                        q.reverse();
                    }
                    let lado = |a: u32, b: u32| (pontos[a as usize] - pontos[b as usize]).tamanho();
                    // Corta o quadrado pela diagonal curta, que dobra melhor.
                    if lado(q[0], q[2]) <= lado(q[1], q[3]) {
                        triangulos.extend([[q[0], q[1], q[2]], [q[0], q[2], q[3]]]);
                    } else {
                        triangulos.extend([[q[1], q[2], q[3]], [q[1], q[3], q[0]]]);
                    }
                }
            }
        }
    }
    if tira_soltos {
        triangulos = sem_soltos(pontos.len(), triangulos);
    }
    compactar(&pontos, &triangulos, |p| *p)
}

/// Média dos pontos onde a superfície corta as 12 arestas da célula, em coordenadas de 0 a 1.
fn meio_da_celula(campo: &[f32], idx: impl Fn(usize, usize, usize) -> usize) -> Option<Vec3> {
    let canto = |c: usize| (c & 1, (c >> 1) & 1, (c >> 2) & 1);
    let valor: [f32; 8] = std::array::from_fn(|c| {
        let (a, b, d) = canto(c);
        campo[idx(a, b, d)]
    });
    let ponto = |c: usize| {
        let (a, b, d) = canto(c);
        v(a as f32, b as f32, d as f32)
    };
    let (mut soma, mut quantos) = (Vec3::default(), 0.0);
    for c in 0..8 {
        for bit in [1, 2, 4] {
            let o = c | bit;
            if o == c || (valor[c] < 0.0) == (valor[o] < 0.0) {
                continue;
            }
            soma = soma + ponto(c).ate(ponto(o), valor[c] / (valor[c] - valor[o]));
            quantos += 1.0;
        }
    }
    (quantos > 0.0).then(|| soma * (1.0 / quantos))
}

/// Leva o ponto até a superfície, sem sair de perto da célula dele.
fn puxar(formas: &[&Forma], p: &mut Vec3, passo: f32) {
    let origem = *p;
    for _ in 0..2 {
        let g = gradiente(formas, *p, passo * 0.1);
        let novo = *p - g * (distancia(formas, *p) / g.dot(g).max(0.05));
        if (novo - origem).tamanho() < passo * 0.5 {
            *p = novo;
        }
    }
}

fn caixa(formas: &[&Forma]) -> (Vec3, Vec3) {
    let (mut min, mut max) = (
        v(f32::MAX, f32::MAX, f32::MAX),
        v(f32::MIN, f32::MIN, f32::MIN),
    );
    for f in formas.iter().filter(|f| !f.corta) {
        for (p, r) in [(f.a, f.ra), (f.b, f.rb)] {
            let r = f.escala * (r + f.fusao * 0.25);
            min = v(
                min.x.min(p.x - r.x),
                min.y.min(p.y - r.y),
                min.z.min(p.z - r.z),
            );
            max = v(
                max.x.max(p.x + r.x),
                max.y.max(p.y + r.y),
                max.z.max(p.z + r.z),
            );
        }
    }
    (min, max)
}

/// Tira pedaço solto com menos de 1% dos triângulos.
fn sem_soltos(pontos: usize, triangulos: Vec<[u32; 3]>) -> Vec<[u32; 3]> {
    fn raiz(pai: &mut [usize], mut i: usize) -> usize {
        while pai[i] != i {
            pai[i] = pai[pai[i]];
            i = pai[i];
        }
        i
    }
    let mut pai: Vec<usize> = (0..pontos).collect();
    for t in &triangulos {
        for i in [t[1], t[2]] {
            let (a, b) = (raiz(&mut pai, t[0] as usize), raiz(&mut pai, i as usize));
            pai[a] = b;
        }
    }
    let mut tamanho = vec![0usize; pontos];
    for t in &triangulos {
        tamanho[raiz(&mut pai, t[0] as usize)] += 1;
    }
    let corte = triangulos.len() / 100;
    triangulos
        .into_iter()
        .filter(|t| tamanho[raiz(&mut pai, t[0] as usize)] >= corte)
        .collect()
}

/// Joga fora os itens que nenhum triângulo usa e renumera o resto.
pub fn compactar<T, U>(
    itens: &[T],
    triangulos: &[[u32; 3]],
    copia: impl Fn(&T) -> U,
) -> (Vec<U>, Vec<[u32; 3]>) {
    let mut novo = vec![u32::MAX; itens.len()];
    let mut saida = Vec::new();
    let triangulos = triangulos
        .iter()
        .map(|t| {
            t.map(|i| {
                let i = i as usize;
                if novo[i] == u32::MAX {
                    novo[i] = saida.len() as u32;
                    saida.push(copia(&itens[i]));
                }
                novo[i]
            })
        })
        .collect();
    (saida, triangulos)
}

type Pesos = Vec<Vec<(usize, f32)>>;

/// Olho e cabelo não dobram: seguem o osso da forma mais próxima.
fn rigidos(formas: &[&Forma], pontos: &[Vec3]) -> Pesos {
    pontos
        .iter()
        .map(|&p| {
            let perto = formas
                .iter()
                .filter(|f| !f.corta)
                .min_by(|a, b| de_uma(a, p).total_cmp(&de_uma(b, p)));
            vec![(perto.map_or(0, |f| f.osso), 1.0)]
        })
        .collect()
}

/// O osso mais próximo manda, e divide com quem está ligado a ele, para a perna não puxar a outra.
fn por_distancia(corpo: &Corpo, formas: &[&Forma], pontos: &[Vec3]) -> Pesos {
    let s = corpo.altura * 0.02;
    pontos
        .iter()
        .map(|&p| {
            let mut perto = vec![f32::INFINITY; corpo.ossos.len()];
            for f in formas.iter().filter(|f| !f.corta) {
                perto[f.osso] = perto[f.osso].min(de_uma(f, p));
            }
            let dono = (0..perto.len())
                .min_by(|&a, &b| perto[a].total_cmp(&perto[b]))
                .unwrap_or(0);
            (0..perto.len())
                .filter(|&o| {
                    let ligado = o == dono
                        || corpo.ossos[o].pai == Some(dono)
                        || corpo.ossos[dono].pai == Some(o);
                    ligado && perto[o].is_finite()
                })
                .map(|o| (o, (-((perto[o] - perto[dono]) / s).powi(2) * 0.5).exp()))
                .collect()
        })
        .collect()
}

/// A roupa copia o peso do ponto de pele mais próximo.
fn da_pele(pele: &Malha, pontos: &[Vec3], lado: f32) -> Pesos {
    let grade = Grade::nova(&pele.pontos, lado);
    pontos
        .iter()
        .map(|&p| {
            let i = grade.perto(&pele.pontos, p);
            pele.ossos[i]
                .iter()
                .zip(pele.pesos[i])
                .filter(|(_, w)| *w > 0.0)
                .map(|(&o, w)| (usize::from(o), w))
                .collect()
        })
        .collect()
}

/// Espalha os pesos pelos vizinhos, para a junta dobrar sem quina, e guarda os quatro maiores.
fn alisar(
    brutos: Pesos,
    triangulos: &[[u32; 3]],
    ossos: usize,
    voltas: usize,
) -> (Vec<[u16; 4]>, Vec<[f32; 4]>) {
    let n = brutos.len();
    let mut peso = vec![0.0_f32; n * ossos];
    for (i, lista) in brutos.iter().enumerate() {
        let soma: f32 = lista.iter().map(|(_, w)| w).sum();
        for &(o, w) in lista {
            peso[i * ossos + o] = w / soma;
        }
    }
    for _ in 0..voltas {
        let mut novo = peso.clone();
        let mut vizinhos = vec![1.0_f32; n];
        for t in triangulos {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                let (a, b) = (a as usize, b as usize);
                vizinhos[a] += 1.0;
                for o in 0..ossos {
                    novo[a * ossos + o] += peso[b * ossos + o];
                }
            }
        }
        for (i, linha) in novo.chunks_exact_mut(ossos).enumerate() {
            for w in linha {
                *w /= vizinhos[i];
            }
        }
        peso = novo;
    }
    peso.chunks_exact(ossos)
        .map(|linha| {
            let mut ordem: Vec<usize> = (0..ossos).filter(|&o| linha[o] > 1e-4).collect();
            ordem.sort_by(|&a, &b| linha[b].total_cmp(&linha[a]).then(a.cmp(&b)));
            ordem.truncate(4);
            let soma: f32 = ordem.iter().map(|&o| linha[o]).sum();
            let (mut quais, mut pesos) = ([0_u16; 4], [0.0_f32; 4]);
            for (k, &o) in ordem.iter().enumerate() {
                (quais[k], pesos[k]) = (o as u16, linha[o] / soma);
            }
            (quais, pesos)
        })
        .unzip()
}

/// Procura do ponto mais próximo por células.
pub struct Grade {
    lado: f32,
    celulas: HashMap<[i32; 3], Vec<usize>>,
}

impl Grade {
    pub fn nova(pontos: &[Vec3], lado: f32) -> Self {
        let mut celulas: HashMap<[i32; 3], Vec<usize>> = HashMap::new();
        for (i, &p) in pontos.iter().enumerate() {
            celulas.entry(Self::chave(p, lado)).or_default().push(i);
        }
        Self { lado, celulas }
    }

    fn chave(p: Vec3, lado: f32) -> [i32; 3] {
        [p.x, p.y, p.z].map(|c| (c / lado).floor() as i32)
    }

    /// O mais próximo a até `aneis` células de distância.
    pub fn perto_ate(&self, pontos: &[Vec3], p: Vec3, aneis: i32) -> Option<usize> {
        let c = Self::chave(p, self.lado);
        let mut melhor: Option<(f32, usize)> = None;
        for anel in 0..=aneis {
            for x in -anel..=anel {
                for y in -anel..=anel {
                    for z in -anel..=anel {
                        if x.abs().max(y.abs()).max(z.abs()) != anel {
                            continue;
                        }
                        for &i in self
                            .celulas
                            .get(&[c[0] + x, c[1] + y, c[2] + z])
                            .into_iter()
                            .flatten()
                        {
                            let d = (pontos[i] - p).tamanho();
                            if melhor.is_none_or(|(m, j)| (d, i) < (m, j)) {
                                melhor = Some((d, i));
                            }
                        }
                    }
                }
            }
            // O anel seguinte só tem ponto mais longe que isto.
            if melhor.is_some_and(|(d, _)| d <= anel as f32 * self.lado) {
                break;
            }
        }
        melhor.map(|(_, i)| i)
    }

    fn perto(&self, pontos: &[Vec3], p: Vec3) -> usize {
        self.perto_ate(pontos, p, 12).unwrap_or_else(|| {
            let d = |i: usize| (pontos[i] - p).tamanho();
            (0..pontos.len())
                .min_by(|&a, &b| d(a).total_cmp(&d(b)))
                .unwrap_or(0)
        })
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::Osso;

    fn forma(a: Vec3, b: Vec3, r: f32, osso: usize) -> Forma {
        Forma {
            camada: Camada::Pele,
            osso,
            a,
            b,
            ra: r,
            rb: r,
            escala: v(1.0, 1.0, 1.0),
            fusao: 0.05,
            corta: false,
        }
    }
    fn corpo(formas: Vec<Forma>) -> Corpo {
        let osso = |nome, pai, y: f32| Osso {
            nome,
            pai,
            inicio: v(0.0, y, 0.0),
            fim: v(0.0, y + 0.5, 0.0),
        };
        Corpo {
            ossos: vec![osso("a", None, 0.0), osso("b", Some(0), 0.5)],
            formas,
            cores: vec![],
            altura: 1.0,
        }
    }
    fn volume(m: &Malha) -> f32 {
        let p = |i: u32| m.pontos[i as usize];
        m.triangulos
            .iter()
            .map(|t| p(t[0]).dot(p(t[1]).cross(p(t[2]))) / 6.0)
            .sum()
    }
    fn fechada(m: &Malha) -> bool {
        let mut saldo: HashMap<(u32, u32), i32> = HashMap::new();
        for t in &m.triangulos {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                *saldo.entry((a.min(b), a.max(b))).or_default() += if a < b { 1 } else { -1 };
            }
        }
        saldo.values().all(|s| *s == 0)
    }

    #[test]
    fn capsula_tem_volume_certo_fechada_e_com_a_frente_para_fora() {
        let r = 0.2_f32;
        let m = &gerar(&corpo(vec![forma(
            v(0.0, 0.0, 0.0),
            v(0.0, 1.0, 0.0),
            r,
            0,
        )]))[0];
        let esperado = std::f32::consts::PI * (r * r + 4.0 / 3.0 * r * r * r);
        assert!(
            (volume(m) / esperado - 1.0).abs() < 0.01,
            "{} {esperado}",
            volume(m)
        );
        assert!(fechada(m));
        let fora = m
            .pontos
            .iter()
            .zip(&m.normais)
            .all(|(p, n)| (*p - v(0.0, p.y.clamp(0.0, 1.0), 0.0)).unitario().dot(*n) > 0.99);
        assert!(fora);
    }

    #[test]
    fn cone_achatado_acerta_a_ponta_e_o_lado() {
        let mut f = forma(v(0.0, 0.0, 0.0), v(0.0, 1.0, 0.0), 0.2, 0);
        (f.rb, f.escala) = (0.1, v(2.0, 1.0, 0.5));
        for (p, na_superficie) in [
            (v(0.4, 0.0, 0.0), true),
            (v(0.0, 0.5, 0.0), false),
            (v(0.0, 1.1, 0.0), true),
            (v(0.0, -0.2, 0.0), true),
        ] {
            assert_eq!(
                de_uma(&f, p).abs() < 1e-3,
                na_superficie,
                "{p:?} {}",
                de_uma(&f, p)
            );
        }
        assert!(de_uma(&f, v(0.0, 0.5, 0.0)) < 0.0 && de_uma(&f, v(0.0, 0.5, 0.2)) > 0.0);
    }

    #[test]
    fn corte_tira_volume_e_deixa_fechada() {
        let cheia = forma(v(0.0, 0.0, 0.0), v(0.0, 1.0, 0.0), 0.2, 0);
        let mut faca = forma(v(0.0, 1.5, 0.0), v(0.0, 1.5, 0.0), 0.7, 0);
        (faca.corta, faca.fusao) = (true, 0.0);
        let inteira = volume(&gerar(&corpo(vec![cheia.clone()]))[0]);
        let m = &gerar(&corpo(vec![cheia, faca]))[0];
        assert!(volume(m) < inteira * 0.9 && fechada(m));
        assert!(m.pontos.iter().all(|p| p.y < 0.85));
    }

    #[test]
    fn pesos_somam_um_e_mudam_aos_poucos_na_junta() {
        let c = corpo(vec![
            forma(v(0.0, 0.0, 0.0), v(0.0, 0.5, 0.0), 0.1, 0),
            forma(v(0.0, 0.5, 0.0), v(0.0, 1.0, 0.0), 0.1, 1),
        ]);
        let m = &gerar(&c)[0];
        assert!(
            m.pesos
                .iter()
                .all(|w| (w.iter().sum::<f32>() - 1.0).abs() < 1e-4)
        );
        let do_segundo = |y: f32| {
            let i = (0..m.pontos.len())
                .min_by(|&a, &b| {
                    (m.pontos[a].y - y)
                        .abs()
                        .total_cmp(&(m.pontos[b].y - y).abs())
                })
                .unwrap();
            m.ossos[i]
                .iter()
                .zip(m.pesos[i])
                .filter(|(o, _)| **o == 1)
                .map(|(_, w)| w)
                .sum::<f32>()
        };
        assert!(do_segundo(0.1) < 0.05 && do_segundo(0.9) > 0.95);
        assert!((0.3..0.7).contains(&do_segundo(0.5)), "{}", do_segundo(0.5));
        assert_eq!(gerar(&c), gerar(&c));
    }

    #[test]
    fn grade_acha_o_mesmo_que_a_busca_bruta() {
        let pontos: Vec<Vec3> = (0..200)
            .map(|i| {
                v(
                    (i * 37 % 101) as f32,
                    (i * 53 % 97) as f32,
                    (i * 71 % 89) as f32,
                ) * 0.01
            })
            .collect();
        let grade = Grade::nova(&pontos, 0.07);
        for q in [v(0.5, 0.5, 0.5), v(0.0, 0.0, 0.0), v(1.3, 0.2, 0.9)] {
            let d = |i: usize| (pontos[i] - q).tamanho();
            let bruto = (0..pontos.len()).map(d).fold(f32::MAX, f32::min);
            assert!((d(grade.perto(&pontos, q)) - bruto).abs() < 1e-6);
        }
    }
}
