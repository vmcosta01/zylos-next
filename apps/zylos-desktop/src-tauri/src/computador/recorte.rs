//! Print só da janela-alvo (F65.11).
//!
//! Antes de o print ir ao modelo, tudo o que não é a janela em foco vira preto: o resto da
//! área de trabalho e os pedaços de outras janelas que estão na frente dela (uma notificação,
//! um chat aberto por cima). A imagem mantém o tamanho, então as coordenadas de clique não
//! mudam. Se o recorte não der certo, o print não sai.

use super::regras::Janela;

const PRETO: image::Rgba<u8> = image::Rgba([0, 0, 0, 255]);

/// Pedaço da tela pedido pelo modelo, nas coordenadas da imagem inteira que ele vê (as de
/// `computador.clicar`), para ler de perto o que encolheu (76.6).
pub struct Regiao {
    pub x: u32,
    pub y: u32,
    largura: u32,
    /// O mesmo pedaço em pontos da tela: x, y, largura e altura.
    na_tela: (u32, u32, u32, u32),
}

impl Regiao {
    const MINIMO: u32 = 8;

    pub fn ler(v: &serde_json::Value, (w, h): (u32, u32)) -> Result<Self, String> {
        let campo = |nome: &str| {
            v[nome]
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .ok_or_else(|| format!("regiao: falta {nome} (inteiro, a partir de 0)"))
        };
        let (x, y) = (campo("x")?, campo("y")?);
        let (largura, altura) = (campo("largura")?, campo("altura")?);
        let e = super::regras::escala(w);
        let tela = |n: u32| (f64::from(n) / e).round() as u32;
        let na_tela = (tela(x), tela(y), tela(largura), tela(altura));
        let cabe = |ini: u32, tam: u32, max: u32| ini.checked_add(tam).is_some_and(|f| f <= max);
        if largura < Self::MINIMO
            || altura < Self::MINIMO
            || !cabe(na_tela.0, na_tela.2, w)
            || !cabe(na_tela.1, na_tela.3, h)
        {
            return Err("regiao pequena demais ou fora da imagem".into());
        }
        Ok(Self {
            x,
            y,
            largura,
            na_tela,
        })
    }

    pub fn cortar(&self, img: &image::RgbaImage) -> image::RgbaImage {
        let (x, y, l, a) = self.na_tela;
        image::imageops::crop_imm(img, x, y, l, a).to_image()
    }

    /// Quanto cada ponto do pedaço enviado, com `enviada` de largura, vale na imagem inteira.
    pub fn escala(&self, enviada: u32) -> f64 {
        f64::from(self.largura) / f64::from(enviada.max(1))
    }
}

/// Retângulo [x0, x1) × [y0, y1) em coordenadas da imagem, já cortado nas bordas.
fn na_imagem(j: &Janela, origem: (i32, i32), w: u32, h: u32) -> Option<(u32, u32, u32, u32)> {
    let corta = |v: i64, max: u32| v.clamp(0, i64::from(max)) as u32;
    let x = i64::from(j.x) - i64::from(origem.0);
    let y = i64::from(j.y) - i64::from(origem.1);
    let x0 = corta(x, w);
    let y0 = corta(y, h);
    let x1 = corta(x + i64::from(j.largura), w);
    let y1 = corta(y + i64::from(j.altura), h);
    (x0 < x1 && y0 < y1).then_some((x0, y0, x1, y1))
}

/// Deixa visível só a parte de `alvo` que não está coberta por outra janela. `origem` é a
/// posição da imagem na área de trabalho virtual (a mesma de [`Janela::x`]/[`Janela::y`]).
/// Erro = não dá para garantir o recorte; quem chama não manda o print.
pub fn so_a_janela(
    img: &mut image::RgbaImage,
    origem: (i32, i32),
    alvo: &Janela,
    janelas: &[Janela],
) -> Result<(), String> {
    let (w, h) = img.dimensions();
    if alvo.minimizada {
        return Err(format!("\"{}\" está minimizada", alvo.titulo));
    }
    let Some(r) = na_imagem(alvo, origem, w, h) else {
        return Err(format!("\"{}\" está fora da tela capturada", alvo.titulo));
    };
    let mut visivel = vec![false; (w as usize) * (h as usize)];
    let marcar = |v: &mut [bool], (x0, y0, x1, y1): (u32, u32, u32, u32), sim: bool| {
        for y in y0..y1 {
            let linha = (y as usize) * (w as usize);
            v[linha + x0 as usize..linha + x1 as usize].fill(sim);
        }
    };
    marcar(&mut visivel, r, true);
    for j in janelas {
        if j.id == alvo.id || j.minimizada || j.z <= alvo.z {
            continue;
        }
        if let Some(c) = na_imagem(j, origem, w, h) {
            marcar(&mut visivel, c, false);
        }
    }
    if !visivel.iter().any(|&v| v) {
        return Err(format!(
            "\"{}\" está toda coberta por outras janelas",
            alvo.titulo
        ));
    }
    for (i, px) in img.pixels_mut().enumerate() {
        if !visivel[i] {
            *px = PRETO;
        }
    }
    // Conferência: nenhum pixel fora da janela-alvo sobrou.
    let (x0, y0, x1, y1) = r;
    let vazou = img
        .enumerate_pixels()
        .any(|(x, y, px)| (x < x0 || x >= x1 || y < y0 || y >= y1) && *px != PRETO);
    if vazou {
        return Err("o recorte deixou pixel fora da janela".into());
    }
    Ok(())
}

/// As duas listas têm as mesmas janelas nos mesmos lugares e na mesma ordem de cima para
/// baixo (o título pode mudar). Lida antes e depois da captura: se algo mexeu no meio, o
/// recorte com a lista velha poderia mostrar outra janela.
pub fn mesmo_lugar(antes: &[Janela], depois: &[Janela]) -> bool {
    let lugar = |j: &Janela| (j.id, j.x, j.y, j.largura, j.altura, j.z, j.minimizada);
    antes.len() == depois.len() && antes.iter().zip(depois).all(|(a, d)| lugar(a) == lugar(d))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn janela(id: u32, x: i32, y: i32, l: u32, a: u32, z: i32) -> Janela {
        Janela {
            id,
            pid: id,
            app: format!("app{id}"),
            programa: String::new(),
            titulo: format!("janela {id}"),
            x,
            y,
            largura: l,
            altura: a,
            foco: id == 1,
            minimizada: false,
            z,
        }
    }

    fn branca(w: u32, h: u32) -> image::RgbaImage {
        image::RgbaImage::from_pixel(w, h, image::Rgba([255, 255, 255, 255]))
    }

    #[test]
    fn nada_fora_da_janela_alvo_sobra_no_print() {
        let alvo = janela(1, 100, 50, 300, 200, 1);
        let por_cima = janela(2, 350, 100, 200, 100, 5);
        let atras = janela(3, 0, 0, 1000, 600, 0);
        let mut img = branca(800, 500);
        so_a_janela(&mut img, (0, 0), &alvo, &[alvo.clone(), por_cima, atras]).unwrap();
        for (x, y, px) in img.enumerate_pixels() {
            let dentro = (100..400).contains(&x) && (50..250).contains(&y);
            let coberto = (350..550).contains(&x) && (100..200).contains(&y);
            let esperado = if dentro && !coberto { 255 } else { 0 };
            assert_eq!(px.0[0], esperado, "pixel ({x},{y})");
        }
    }

    #[test]
    fn origem_negativa_de_segundo_monitor_conta() {
        let alvo = janela(1, -1900, 10, 100, 100, 1);
        let mut img = branca(1920, 1080);
        so_a_janela(&mut img, (-1920, 0), &alvo, &[]).unwrap();
        assert_eq!(img.get_pixel(20, 10).0[0], 255);
        assert_eq!(img.get_pixel(19, 10).0[0], 0);
        assert_eq!(img.get_pixel(120, 10).0[0], 0);
    }

    #[test]
    fn sem_recorte_possivel_o_print_nao_sai() {
        let mut img = branca(800, 600);
        let fora = janela(1, 5000, 5000, 100, 100, 1);
        assert!(so_a_janela(&mut img, (0, 0), &fora, &[]).is_err());
        let mut min = janela(1, 0, 0, 100, 100, 1);
        min.minimizada = true;
        assert!(so_a_janela(&mut img, (0, 0), &min, &[]).is_err());
        let alvo = janela(1, 0, 0, 100, 100, 1);
        let tampa = janela(2, 0, 0, 200, 200, 9);
        let erro = so_a_janela(&mut img, (0, 0), &alvo, &[tampa]).unwrap_err();
        assert!(erro.contains("coberta"), "{erro}");
    }

    #[test]
    fn janela_que_mexeu_durante_a_captura_conta() {
        let a = janela(1, 0, 0, 100, 100, 1);
        let mut b = a.clone();
        b.titulo = "outro título".into();
        assert!(mesmo_lugar(
            std::slice::from_ref(&a),
            std::slice::from_ref(&b)
        ));
        b.x = 5;
        assert!(!mesmo_lugar(std::slice::from_ref(&a), &[b]));
        assert!(!mesmo_lugar(&[a], &[]));
    }
}
