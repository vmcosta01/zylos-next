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
        let e = super::regras::escala(w, h);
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

/// Algum pedaço de `j` está à vista na imagem? Falso se minimizada, fora da imagem ou
/// toda coberta pela união das janelas não minimizadas com `z` maior. Subtrai os
/// retângulos um a um (cada corte gera até quatro restos), sem máscara de pixels.
pub fn a_vista(j: &Janela, origem: (i32, i32), tamanho: (u32, u32), janelas: &[Janela]) -> bool {
    if j.minimizada {
        return false;
    }
    let Some(inicial) = na_imagem(j, origem, tamanho.0, tamanho.1) else {
        return false;
    };
    let mut restos: Vec<(u32, u32, u32, u32)> = vec![inicial];
    for outro in janelas {
        if outro.minimizada || outro.atravessa || outro.z <= j.z {
            continue;
        }
        let Some(cobertura) = na_imagem(outro, origem, tamanho.0, tamanho.1) else {
            continue;
        };
        let mut novos = Vec::new();
        for (x0, y0, x1, y1) in restos {
            let (cx0, cy0, cx1, cy1) = cobertura;
            if cx1 <= x0 || cx0 >= x1 || cy1 <= y0 || cy0 >= y1 {
                novos.push((x0, y0, x1, y1));
                continue;
            }
            if cx0 > x0 {
                novos.push((x0, y0, cx0, y1));
            }
            if cx1 < x1 {
                novos.push((cx1, y0, x1, y1));
            }
            if cy0 > y0 {
                novos.push((x0.max(cx0), y0, x1.min(cx1), cy0));
            }
            if cy1 < y1 {
                novos.push((x0.max(cx0), cy1, x1.min(cx1), y1));
            }
        }
        restos = novos;
        if restos.is_empty() {
            return false;
        }
    }
    !restos.is_empty()
}

/// Deixa visível só a parte dos `alvos` que não está coberta por outra janela. O primeiro
/// alvo é a janela principal; os outros são donas dela. `origem` é a posição da imagem na
/// área de trabalho virtual (a mesma de [`Janela::x`]/[`Janela::y`]). Erro = não dá para
/// garantir o recorte; quem chama não manda o print.
pub fn so_a_janela(
    img: &mut image::RgbaImage,
    origem: (i32, i32),
    alvos: &[Janela],
    janelas: &[Janela],
) -> Result<(), String> {
    let (w, h) = img.dimensions();
    let Some(alvo) = alvos.first() else {
        return Err("sem janela para recortar".into());
    };
    if alvo.minimizada {
        return Err(format!("\"{}\" está minimizada", alvo.titulo));
    }
    if na_imagem(alvo, origem, w, h).is_none() {
        return Err(format!("\"{}\" está fora da tela capturada", alvo.titulo));
    }
    // De quem é cada pixel: a janela mais alta ali. No empate de altura, o alvo ganha.
    #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    enum Dono {
        Outra,
        Extra,
        Principal,
    }
    let de_quem = |j: &Janela| match alvos.iter().position(|a| a.id == j.id) {
        Some(0) => Dono::Principal,
        Some(_) => Dono::Extra,
        None => Dono::Outra,
    };
    let mut ordem: Vec<(&Janela, Dono)> = janelas
        .iter()
        .map(|j| (j, de_quem(j)))
        .filter(|(_, d)| *d == Dono::Outra)
        .chain(alvos.iter().map(|a| (a, de_quem(a))))
        .filter(|(j, _)| !j.minimizada)
        .collect();
    ordem.sort_by_key(|(j, d)| (j.z, *d));
    let mut dono = vec![Dono::Outra; (w as usize) * (h as usize)];
    for (j, d) in ordem {
        let Some((x0, y0, x1, y1)) = na_imagem(j, origem, w, h) else {
            continue;
        };
        for y in y0..y1 {
            let linha = (y as usize) * (w as usize);
            dono[linha + x0 as usize..linha + x1 as usize].fill(d);
        }
    }
    if !dono.contains(&Dono::Principal) {
        return Err(format!(
            "\"{}\" está toda coberta por outras janelas",
            alvo.titulo
        ));
    }
    for (px, d) in img.pixels_mut().zip(&dono) {
        if *d == Dono::Outra {
            *px = PRETO;
        }
    }
    // Conferência: nenhum pixel fora da união dos retângulos dos alvos sobrou.
    let lugares: Vec<_> = alvos
        .iter()
        .filter_map(|a| na_imagem(a, origem, w, h))
        .collect();
    let vazou = img.enumerate_pixels().any(|(x, y, px)| {
        *px != PRETO
            && !lugares
                .iter()
                .any(|&(x0, y0, x1, y1)| (x0..x1).contains(&x) && (y0..y1).contains(&y))
    });
    if vazou {
        return Err("o recorte deixou pixel fora da janela".into());
    }
    Ok(())
}

/// As duas listas têm as mesmas janelas nos mesmos lugares e na mesma ordem de cima para
/// baixo (o título pode mudar). O `z` não entra: a ordem da lista já diz quem está por
/// cima, e uma janela a mais muda o `z` de todas. Lida antes e depois da captura: se algo
/// mexeu no meio, o recorte com a lista velha poderia mostrar outra janela.
pub fn mesmo_lugar(antes: &[Janela], depois: &[Janela]) -> bool {
    let lugar = |j: &Janela| (j.id, j.x, j.y, j.largura, j.altura, j.minimizada);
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
            atravessa: false,
            dono: None,
            loja: String::new(),
            z,
        }
    }

    #[test]
    fn a_vista_detecta_cobertura_parcial_e_total() {
        let alvo = janela(1, 0, 0, 100, 100, 1);
        let origem = (0, 0);
        let tamanho = (200, 200);
        // À vista, sem nada por cima.
        assert!(a_vista(&alvo, origem, tamanho, std::slice::from_ref(&alvo)));
        // Parte coberta por duas janelas: sobra um pedaço.
        let c1 = janela(2, 0, 0, 50, 100, 2);
        let c2 = janela(3, 50, 0, 25, 100, 3);
        assert!(a_vista(&alvo, origem, tamanho, &[alvo.clone(), c1, c2]));
        // Toda coberta por duas janelas lado a lado.
        let c1 = janela(2, 0, 0, 50, 100, 2);
        let c2 = janela(3, 50, 0, 50, 100, 3);
        assert!(!a_vista(&alvo, origem, tamanho, &[alvo.clone(), c1, c2]));
        // Toda coberta só por uma que atravessa: continua à vista.
        let mut t = janela(2, 0, 0, 100, 100, 2);
        t.atravessa = true;
        assert!(a_vista(&alvo, origem, tamanho, &[alvo.clone(), t]));
        // Minimizada não está à vista.
        let mut m = alvo.clone();
        m.minimizada = true;
        assert!(!a_vista(&m, origem, tamanho, std::slice::from_ref(&m)));
        // Fora da imagem.
        let fora = janela(4, 300, 300, 50, 50, 1);
        assert!(!a_vista(
            &fora,
            origem,
            tamanho,
            std::slice::from_ref(&fora)
        ));
    }

    fn branca(w: u32, h: u32) -> image::RgbaImage {
        image::RgbaImage::from_pixel(w, h, image::Rgba([255, 255, 255, 255]))
    }

    #[test]
    fn dona_atras_da_janelinha_aparece_e_outro_programa_continua_preto() {
        let janelinha = janela(1, 100, 50, 300, 200, 10);
        let mut dono = janela(2, 0, 0, 1000, 600, 1);
        dono.pid = 1;
        let mut outro = janela(3, 200, 100, 200, 200, 5);
        outro.pid = 99;
        let mut img = branca(800, 500);
        so_a_janela(
            &mut img,
            (0, 0),
            &[janelinha.clone(), dono.clone()],
            &[janelinha, dono, outro],
        )
        .unwrap();
        // Dentro da janelinha: visível.
        assert_eq!(img.get_pixel(150, 100).0[0], 255);
        // Dentro da dona, fora da janelinha e fora do outro programa: visível.
        assert_eq!(img.get_pixel(50, 50).0[0], 255);
        // Dentro do outro programa, fora da janelinha: preto.
        assert_eq!(img.get_pixel(250, 270).0[0], 0);
        // A janelinha toda coberta: sem print, mesmo com a dona à vista.
        let janelinha = janela(1, 100, 50, 300, 200, 10);
        let dona = janela(2, 0, 0, 1000, 600, 1);
        let tampa = janela(3, 100, 50, 300, 200, 11);
        let erro = so_a_janela(&mut img, (0, 0), &[janelinha, dona], &[tampa]).unwrap_err();
        assert!(erro.contains("coberta"), "{erro}");
    }

    #[test]
    fn nada_fora_da_janela_alvo_sobra_no_print() {
        let alvo = janela(1, 100, 50, 300, 200, 1);
        let por_cima = janela(2, 350, 100, 200, 100, 5);
        let atras = janela(3, 0, 0, 1000, 600, 0);
        let mut img = branca(800, 500);
        so_a_janela(
            &mut img,
            (0, 0),
            std::slice::from_ref(&alvo),
            &[alvo.clone(), por_cima, atras],
        )
        .unwrap();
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
        so_a_janela(&mut img, (-1920, 0), std::slice::from_ref(&alvo), &[]).unwrap();
        assert_eq!(img.get_pixel(20, 10).0[0], 255);
        assert_eq!(img.get_pixel(19, 10).0[0], 0);
        assert_eq!(img.get_pixel(120, 10).0[0], 0);
    }

    #[test]
    fn sem_recorte_possivel_o_print_nao_sai() {
        let mut img = branca(800, 600);
        let fora = janela(1, 5000, 5000, 100, 100, 1);
        assert!(so_a_janela(&mut img, (0, 0), std::slice::from_ref(&fora), &[]).is_err());
        let mut min = janela(1, 0, 0, 100, 100, 1);
        min.minimizada = true;
        assert!(so_a_janela(&mut img, (0, 0), std::slice::from_ref(&min), &[]).is_err());
        let alvo = janela(1, 0, 0, 100, 100, 1);
        let tampa = janela(2, 0, 0, 200, 200, 9);
        let erro =
            so_a_janela(&mut img, (0, 0), std::slice::from_ref(&alvo), &[tampa]).unwrap_err();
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
