//! Foto do personagem sem abrir programa: serve para o bot olhar e para comparar com um desenho.

use crate::conta::{Vec3, deforma, pose, v};
use crate::malha::visiveis;
use crate::movimento::amostra;
use crate::{Camada, Cor, Malha, Osso, Personagem, Quadro};
use image::{Rgb, RgbImage};

const FUNDO: Cor = [0.86, 0.89, 0.92];

/// Um ponto da foto: a camada que aparece ali e a cor já com sombra.
pub type Ponto = Option<(Camada, Cor)>;

pub struct Tela {
    pub largura: usize,
    pub altura: usize,
    pub pontos: Vec<Ponto>,
}

/// Frente, lado, costas, andando, correndo e pulando, lado a lado.
pub fn prancha(p: &Personagem, altura: u32) -> RgbImage {
    let meio = |nome: &str, parte: f32| {
        let m = p.movimentos.iter().find(|m| m.nome == nome)?;
        Some(amostra(m, m.quadros.last()?.tempo * parte))
    };
    let vistas = [
        (0.0, meio("parado", 0.0)),
        (90.0, meio("parado", 0.0)),
        (180.0, meio("parado", 0.0)),
        (55.0, meio("andar", 0.0)),
        (55.0, meio("correr", 0.4)),
        (35.0, meio("pular", 0.5)),
    ];
    let visto: Vec<Vec<[u32; 3]>> = p.malhas.iter().map(|m| visiveis(&p.corpo, m)).collect();
    let comprido = p
        .corpo
        .ossos
        .iter()
        .map(|o| o.inicio.z.abs().max(o.fim.z.abs()))
        .fold(0.0, f32::max);
    // Sobra espaço em cima para o pulo; o bicho comprido pede quadro mais largo.
    let h = altura.max(16) as usize;
    let lado = (altura as f32 * (comprido / p.corpo.altura * 1.6).clamp(0.74, 1.4)) as usize;
    let escala = h as f32 / (p.corpo.altura * 1.32);
    let mut foto = RgbImage::from_pixel((lado * vistas.len()) as u32, h as u32, rgb(FUNDO));
    for (i, (graus, quadro)) in vistas.into_iter().enumerate() {
        // O dobro do tamanho, juntando de quatro em quatro, tira o serrilhado.
        let tela = desenhar(
            &p.corpo.ossos,
            &p.malhas,
            &visto,
            quadro.as_ref(),
            graus,
            [lado * 2, h * 2],
            escala * 2.0,
        );
        for y in 0..h {
            for x in 0..lado {
                let quatro = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(a, b)| {
                    tela.pontos[(y * 2 + b) * tela.largura + x * 2 + a].map_or(FUNDO, |p| p.1)
                });
                let media = std::array::from_fn(|k| quatro.iter().map(|c| c[k]).sum::<f32>() / 4.0);
                foto.put_pixel((i * lado + x) as u32, y as u32, rgb(media));
            }
        }
    }
    foto
}

fn rgb(cor: Cor) -> Rgb<u8> {
    Rgb(cor.map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8))
}

/// Vista reta, sem perspectiva, com o chão perto da borda de baixo. `graus` vira o personagem.
pub fn desenhar(
    ossos: &[Osso],
    malhas: &[Malha],
    visto: &[Vec<[u32; 3]>],
    quadro: Option<&Quadro>,
    graus: f32,
    [largura, altura]: [usize; 2],
    escala: f32,
) -> Tela {
    let mundo = quadro.map(|q| pose(ossos, q));
    let (sen, cos) = graus.to_radians().sin_cos();
    let vira = |p: Vec3| v(p.x * cos + p.z * sen, p.y, p.z * cos - p.x * sen);
    let chao = altura as f32 * 0.96;
    let topo = malhas
        .iter()
        .flat_map(|m| &m.pontos)
        .map(|p| p.y)
        .fold(0.1, f32::max);
    let luz = v(0.35, 0.55, 0.76).unitario();
    let mut tela = Tela {
        largura,
        altura,
        pontos: vec![None; largura * altura],
    };
    let mut fundo = vec![f32::MIN; largura * altura];
    for (m, triangulos) in malhas.iter().zip(visto) {
        let pontos: Vec<Vec3> = (0..m.pontos.len())
            .map(|i| {
                let p = vira(mundo.as_ref().map_or(m.pontos[i], |w| {
                    deforma(ossos, w, m.pontos[i], m.ossos[i], m.pesos[i])
                }));
                v(
                    largura as f32 * 0.5 + p.x * escala,
                    chao - p.y * escala,
                    p.z * escala,
                )
            })
            .collect();
        for t in triangulos {
            let [a, b, c] = t.map(|i| pontos[i as usize]);
            let area = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
            if area.abs() < 1e-9 {
                continue;
            }
            // A face dá a sombra; na tela o Y desce, por isso o sinal trocado.
            let n = (b - a).cross(c - a).unitario();
            let claro = 0.62 + 0.42 * v(n.x, -n.y, n.z).dot(luz).abs().min(1.0);
            let y_de = |i: usize| m.pontos[t[i] as usize].y / topo;
            let faixa = |k: fn(Vec3) -> f32, max: usize| {
                let (x, y, z) = (k(a), k(b), k(c));
                let de = x.min(y).min(z).floor().max(0.0) as usize;
                let ate = (x.max(y).max(z).ceil().max(0.0) as usize).min(max);
                de..ate
            };
            for y in faixa(|p| p.y, altura) {
                for x in faixa(|p| p.x, largura) {
                    let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                    let wb = ((px - a.x) * (c.y - a.y) - (py - a.y) * (c.x - a.x)) / area;
                    let wc = ((b.x - a.x) * (py - a.y) - (b.y - a.y) * (px - a.x)) / area;
                    let wa = 1.0 - wb - wc;
                    let z = a.z * wa + b.z * wb + c.z * wc;
                    let i = y * largura + x;
                    if wa >= 0.0 && wb >= 0.0 && wc >= 0.0 && z > fundo[i] {
                        fundo[i] = z;
                        let cor = m.cor.em(y_de(0) * wa + y_de(1) * wb + y_de(2) * wc);
                        tela.pontos[i] = Some((m.camada, cor.map(|c| c * claro)));
                    }
                }
            }
        }
    }
    tela
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::Ficha;

    #[test]
    fn prancha_mostra_o_rosto_de_frente_e_o_cabelo_de_costas() {
        let ficha = Ficha {
            pele: [1.0, 0.0, 0.0],
            cor_cabelo: [0.0, 1.0, 0.0],
            olhos: [0.0, 0.0, 1.0],
            ..Ficha::default()
        };
        let p = Personagem::criar(&ficha).unwrap();
        let foto = prancha(&p, 200);
        let lado = foto.width() / 6;
        let conta = |vista: u32, canal: usize| {
            let pontos =
                (0..80).flat_map(|y| (vista * lado..(vista + 1) * lado).map(move |x| (x, y)));
            pontos
                .filter(|&(x, y)| {
                    let c = foto.get_pixel(x, y).0;
                    c[canal] > 90 && (0..3).all(|k| k == canal || c[k] < 40)
                })
                .count()
        };
        assert!(
            conta(0, 0) > 50 && conta(0, 1) > 30,
            "{} {}",
            conta(0, 0),
            conta(0, 1)
        );
        assert!(
            conta(2, 1) > 2 * conta(2, 0),
            "{} {}",
            conta(2, 1),
            conta(2, 0)
        );
    }
}
