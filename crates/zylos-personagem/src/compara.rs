//! Mede a diferença entre o personagem e um desenho de frente, e procura a ficha mais parecida.

use crate::foto::{Tela, desenhar};
use crate::malha::{gerar_em, visiveis};
use crate::{Cabelo, Camada, Cor, Ficha, ParteDeBaixo, ParteDeCima, corpo};
use image::RgbaImage;

/// A figura é comparada numa grade deste lado, com a altura dela ocupando tudo.
const N: usize = 128;
const CAMADAS: [Camada; 5] = [
    Camada::Pele,
    Camada::Baixo,
    Camada::Cima,
    Camada::Sapato,
    Camada::Cabelo,
];

/// O desenho recortado do fundo, na grade comum.
pub struct Alvo {
    pontos: Vec<Option<Cor>>,
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
pub struct Nota {
    /// Parte da silhueta que coincide, de 0 a 1.
    pub forma: f32,
    /// Quanto as cores batem, de 0 a 1.
    pub cor: f32,
}

impl Alvo {
    /// Recorta a figura: pela transparência ou, sem ela, tirando o fundo liso a partir da borda.
    pub fn novo(imagem: &RgbaImage) -> Result<Self, String> {
        let menor = image::imageops::thumbnail(
            imagem,
            imagem.width().min(512),
            (u64::from(imagem.height()) * u64::from(imagem.width().min(512))
                / u64::from(imagem.width().max(1)))
            .clamp(1, 2048) as u32,
        );
        let (w, h) = (menor.width() as usize, menor.height() as usize);
        let em = |i: usize| menor.get_pixel((i % w) as u32, (i / w) as u32).0;
        let cor = |i: usize| -> Cor { std::array::from_fn(|k| f32::from(em(i)[k]) / 255.0) };
        let borda: Vec<usize> = (0..w * h)
            .filter(|i| i % w == 0 || i % w == w - 1 || i / w == 0 || i / w == h - 1)
            .collect();
        let transparente = borda.iter().filter(|&&i| em(i)[3] < 128).count() * 2 > borda.len();
        let fundo = mediana(borda.iter().map(|&i| cor(i)));
        let de_fundo = |i: usize| {
            if transparente {
                em(i)[3] < 128
            } else {
                distancia(cor(i), fundo) < 0.12
            }
        };
        // Só é fundo o que se liga à borda: camisa branca em papel branco continua inteira.
        let fora = ligados(w, h, borda.into_iter().filter(|&i| de_fundo(i)), de_fundo);
        let mut figura = vec![false; w * h];
        let mut visto = fora.clone();
        let mut maior = 0;
        for i in 0..w * h {
            if !visto[i] {
                let parte = ligados(w, h, std::iter::once(i), |j| !fora[j]);
                let n = parte.iter().filter(|x| **x).count();
                visto.iter_mut().zip(&parte).for_each(|(v, p)| *v |= p);
                if n > maior {
                    (maior, figura) = (n, parte);
                }
            }
        }
        let parte = maior as f32 / (w * h) as f32;
        if !(0.02..0.95).contains(&parte) {
            return Err("Não consegui separar o personagem do fundo. Use uma imagem dele inteiro, de frente e em pé, com fundo liso ou transparente.".into());
        }
        Ok(Self {
            pontos: na_grade(w, h, |i| figura[i].then(|| cor(i))),
        })
    }
}

fn distancia(a: Cor, b: Cor) -> f32 {
    (a.iter().zip(b).map(|(x, y)| (x - y).powi(2)).sum::<f32>() / 3.0).sqrt()
}

fn mediana(cores: impl Iterator<Item = Cor>) -> Cor {
    let cores: Vec<Cor> = cores.collect();
    std::array::from_fn(|k| {
        let mut canal: Vec<f32> = cores.iter().map(|c| c[k]).collect();
        canal.sort_by(f32::total_cmp);
        canal.get(canal.len() / 2).copied().unwrap_or(0.0)
    })
}

fn ligados(
    w: usize,
    h: usize,
    sementes: impl Iterator<Item = usize>,
    serve: impl Fn(usize) -> bool,
) -> Vec<bool> {
    let mut dentro = vec![false; w * h];
    let mut fila: Vec<usize> = sementes.collect();
    fila.iter().for_each(|&i| dentro[i] = true);
    while let Some(i) = fila.pop() {
        let (x, y) = (i % w, i / w);
        let vizinhos = [
            (x > 0, i.wrapping_sub(1)),
            (x + 1 < w, i + 1),
            (y > 0, i.wrapping_sub(w)),
            (y + 1 < h, i + w),
        ];
        for (_, j) in vizinhos.into_iter().filter(|(existe, _)| *existe) {
            if !dentro[j] && serve(j) {
                dentro[j] = true;
                fila.push(j);
            }
        }
    }
    dentro
}

/// Encaixa a figura na grade: a altura dela enche a grade e o meio dela fica no meio.
fn na_grade<T: Copy>(w: usize, h: usize, em: impl Fn(usize) -> Option<T>) -> Vec<Option<T>> {
    let (mut x0, mut x1, mut y0, mut y1) = (w, 0, h, 0);
    for i in (0..w * h).filter(|&i| em(i).is_some()) {
        (x0, x1, y0, y1) = (
            x0.min(i % w),
            x1.max(i % w + 1),
            y0.min(i / w),
            y1.max(i / w + 1),
        );
    }
    if y1 <= y0 {
        return vec![None; N * N];
    }
    let passo = (y1 - y0) as f32 / N as f32;
    let meio = (x0 + x1) as f32 * 0.5;
    (0..N * N)
        .map(|i| {
            let x = meio + ((i % N) as f32 + 0.5 - N as f32 * 0.5) * passo;
            let y = y0 as f32 + ((i / N) as f32 + 0.5) * passo;
            if x < 0.0 || x >= w as f32 {
                None
            } else {
                em((y as usize).min(h - 1) * w + x as usize)
            }
        })
        .collect()
}

/// O personagem de frente, parado, na grade comum.
fn de_frente(ficha: &Ficha, grossura: f32) -> Result<Vec<Option<(Camada, Cor)>>, String> {
    let corpo = corpo::montar(ficha)?;
    let malhas = gerar_em(&corpo, grossura);
    let visto: Vec<_> = malhas.iter().map(|m| visiveis(&corpo, m)).collect();
    let Tela {
        largura,
        altura,
        pontos,
    } = desenhar(
        &corpo.ossos,
        &malhas,
        &visto,
        None,
        0.0,
        [N * 2, N * 2],
        N as f32 * 1.8 / ficha.altura,
    );
    Ok(na_grade(largura, altura, |i| pontos[i]))
}

fn forma(nosso: &[Option<(Camada, Cor)>], alvo: &Alvo) -> f32 {
    let (mut e, mut ou) = (0, 0);
    for (a, b) in nosso.iter().zip(&alvo.pontos) {
        e += usize::from(a.is_some() && b.is_some());
        ou += usize::from(a.is_some() || b.is_some());
    }
    e as f32 / ou.max(1) as f32
}

/// As cores do desenho debaixo de uma camada do personagem.
fn debaixo<'a>(
    nosso: &'a [Option<(Camada, Cor)>],
    alvo: &'a Alvo,
    camada: Camada,
) -> impl Iterator<Item = Cor> + 'a {
    nosso
        .iter()
        .zip(&alvo.pontos)
        .filter(move |(a, _)| a.is_some_and(|a| a.0 == camada))
        .filter_map(|(_, b)| *b)
}

pub fn comparar(ficha: &Ficha, alvo: &Alvo) -> Result<Nota, String> {
    let nosso = de_frente(ficha, 2.0)?;
    let (mut soma, mut n) = (0.0, 0);
    for (a, b) in nosso.iter().zip(&alvo.pontos) {
        if let (Some((_, a)), Some(b)) = (a, b) {
            soma += distancia(*a, *b);
            n += 1;
        }
    }
    Ok(Nota {
        forma: forma(&nosso, alvo),
        cor: 1.0 - soma / n.max(1) as f32,
    })
}

/// Quanto a ficha explica mal o desenho, sem olhar a cor escolhida: se a manga, a calça e o cabelo
/// caem no lugar certo, cada camada cobre uma cor só do desenho.
fn custo(ficha: &Ficha, alvo: &Alvo) -> Result<f32, String> {
    let nosso = de_frente(ficha, 4.0)?;
    let (mut resto, mut n) = (0.0, 0);
    for camada in CAMADAS {
        let meio = mediana(debaixo(&nosso, alvo, camada));
        for c in debaixo(&nosso, alvo, camada) {
            // Traço preto e dobra do desenho não podem mandar na conta.
            resto += distancia(c, meio).min(0.35);
            n += 1;
        }
    }
    Ok(1.0 - forma(&nosso, alvo) + 1.5 * resto / n.max(1) as f32)
}

/// Procura a ficha mais parecida com o desenho, mexendo só no que não está em `fixos` (nomes dos
/// campos). A altura em metros não se vê num desenho e nunca muda.
pub fn aproximar(ficha: &Ficha, alvo: &Alvo, fixos: &[&str]) -> Result<Ficha, String> {
    let livre = |campo: &str| !fixos.contains(&campo);
    let mut melhor = ficha.clone();
    let mut menor = custo(ficha, alvo)?;
    for volta in 0..2 {
        for campo in ["cabecas", "largura", "cabelo", "baixo", "cima"]
            .into_iter()
            .filter(|c| livre(c))
        {
            for nova in variacoes(&melhor, campo, volta == 0) {
                let c = custo(&nova, alvo)?;
                if c < menor - 1e-4 {
                    (menor, melhor) = (c, nova);
                }
            }
        }
    }
    let nosso = de_frente(&melhor, 2.0)?;
    let cores = [
        ("pele", Camada::Pele, &mut melhor.pele),
        ("cor_baixo", Camada::Baixo, &mut melhor.cor_baixo),
        ("cor_cima", Camada::Cima, &mut melhor.cor_cima),
        ("cor_sapato", Camada::Sapato, &mut melhor.cor_sapato),
        ("cor_cabelo", Camada::Cabelo, &mut melhor.cor_cabelo),
    ];
    for (campo, camada, cor) in cores {
        if livre(campo) && debaixo(&nosso, alvo, camada).next().is_some() {
            *cor = mediana(debaixo(&nosso, alvo, camada)).map(|c| (c * 100.0).round() / 100.0);
        }
    }
    Ok(melhor)
}

/// Os valores a tentar num campo: todos na primeira volta, só os vizinhos depois.
fn variacoes(f: &Ficha, campo: &str, largo: bool) -> Vec<Ficha> {
    let perto =
        |x: f32, passo: f32, min: f32, max: f32| [x - passo, x + passo].map(|x| x.clamp(min, max));
    match campo {
        "cabecas" if largo => (6..=16)
            .map(|i| Ficha {
                cabecas: i as f32 * 0.5,
                ..f.clone()
            })
            .collect(),
        "cabecas" => perto(f.cabecas, 0.25, 3.0, 8.0)
            .map(|cabecas| Ficha {
                cabecas,
                ..f.clone()
            })
            .into(),
        "largura" if largo => (0..=4)
            .map(|i| Ficha {
                largura: i as f32 * 0.25,
                ..f.clone()
            })
            .collect(),
        "largura" => perto(f.largura, 0.12, 0.0, 1.0)
            .map(|largura| Ficha {
                largura,
                ..f.clone()
            })
            .into(),
        "cabelo" => [Cabelo::Careca, Cabelo::Curto, Cabelo::Medio, Cabelo::Longo]
            .map(|cabelo| Ficha {
                cabelo,
                ..f.clone()
            })
            .into(),
        "baixo" => [
            ParteDeBaixo::Nenhuma,
            ParteDeBaixo::Calca,
            ParteDeBaixo::Bermuda,
            ParteDeBaixo::Saia,
        ]
        .map(|baixo| Ficha { baixo, ..f.clone() })
        .into(),
        _ => [
            ParteDeCima::Nenhuma,
            ParteDeCima::Camiseta,
            ParteDeCima::MangaLonga,
        ]
        .map(|cima| Ficha { cima, ..f.clone() })
        .into(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::malha::gerar;

    /// Um "desenho": o próprio personagem, cru, sobre um papel quase branco.
    fn desenho(ficha: &Ficha) -> RgbaImage {
        let corpo = corpo::montar(ficha).unwrap();
        let malhas = gerar(&corpo);
        let visto: Vec<_> = malhas.iter().map(|m| visiveis(&corpo, m)).collect();
        let t = desenhar(
            &corpo.ossos,
            &malhas,
            &visto,
            None,
            0.0,
            [300, 400],
            360.0 / ficha.altura,
        );
        RgbaImage::from_fn(300, 400, |x, y| {
            let c = t.pontos[(y * 300 + x) as usize].map_or([0.97, 0.96, 0.95], |p| p.1);
            image::Rgba([
                (c[0] * 255.0) as u8,
                (c[1] * 255.0) as u8,
                (c[2] * 255.0) as u8,
                255,
            ])
        })
    }

    #[test]
    fn acha_proporcao_roupa_e_cores_do_desenho() {
        let certa = Ficha {
            cabecas: 4.0,
            largura: 0.25,
            cabelo: Cabelo::Longo,
            cima: ParteDeCima::MangaLonga,
            baixo: ParteDeBaixo::Saia,
            pele: [0.50, 0.33, 0.24],
            cor_cima: [0.95, 0.85, 0.35],
            cor_baixo: [0.80, 0.15, 0.15],
            ..Ficha::default()
        };
        let alvo = Alvo::novo(&desenho(&certa)).unwrap();
        let partida = Ficha::default();
        let achada = aproximar(&partida, &alvo, &[]).unwrap();
        assert!(
            (achada.cabecas - 4.0).abs() <= 0.5 && (achada.largura - 0.25).abs() <= 0.25,
            "{achada:?}"
        );
        assert_eq!(
            (achada.cabelo, achada.cima, achada.baixo),
            (certa.cabelo, certa.cima, certa.baixo)
        );
        assert!(
            distancia(achada.cor_baixo, certa.cor_baixo) < 0.12
                && distancia(achada.pele, certa.pele) < 0.12,
            "{achada:?}"
        );
        let (antes, depois) = (
            comparar(&partida, &alvo).unwrap(),
            comparar(&achada, &alvo).unwrap(),
        );
        assert!(
            depois.forma > 0.9 && depois.forma > antes.forma && depois.cor > antes.cor + 0.1,
            "{antes:?} {depois:?}"
        );
    }

    #[test]
    fn campo_pedido_nao_muda() {
        let alvo = Alvo::novo(&desenho(&Ficha {
            cabecas: 4.0,
            cor_cima: [1.0, 0.0, 0.0],
            ..Ficha::default()
        }))
        .unwrap();
        let fixos = ["cabecas", "largura", "cabelo", "cima", "baixo", "cor_cima"];
        let achada = aproximar(&Ficha::default(), &alvo, &fixos).unwrap();
        assert_eq!(
            (achada.cabecas, achada.cor_cima),
            (6.0, Ficha::default().cor_cima)
        );
    }

    #[test]
    fn recusa_imagem_sem_figura() {
        assert!(
            Alvo::novo(&RgbaImage::from_pixel(
                64,
                64,
                image::Rgba([200, 200, 200, 255])
            ))
            .is_err()
        );
    }
}
