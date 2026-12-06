use image::{Rgb, RgbImage};
use std::collections::BTreeMap;
use zylos_visual_qa::*;

/// Cria um PNG em memória a partir de uma RgbImage.
fn png_da_imagem(img: &RgbImage) -> Vec<u8> {
    let mut buf = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)
        .expect("falha ao codificar PNG de teste");
    buf
}

#[test]
fn imagens_iguais_sem_faixas_nota_100() {
    let img = RgbImage::from_pixel(200, 200, Rgb([255, 255, 255]));
    let png = png_da_imagem(&img);

    let faixas = faixas_diferentes(&png, &png, 50, 16, 0.01).unwrap();
    assert!(faixas.is_empty(), "imagens iguais não devem ter faixas");

    let rel = comparar(&png, &png, &[], &[]).unwrap();
    assert_eq!(rel.nota, 100.0);
    assert!(rel.faixas.is_empty());
    assert!(rel.diferencas.is_empty());
}

#[test]
fn retangulo_preto_detecta_faixa() {
    let orig = RgbImage::from_pixel(200, 200, Rgb([255, 255, 255]));
    let mut clone = RgbImage::from_pixel(200, 200, Rgb([255, 255, 255]));

    // Desenha retângulo preto em y=60..90 no clone
    for y in 60..90 {
        for x in 0..200 {
            clone.put_pixel(x, y, Rgb([0, 0, 0]));
        }
    }

    let png_orig = png_da_imagem(&orig);
    let png_clone = png_da_imagem(&clone);

    let faixas = faixas_diferentes(&png_orig, &png_clone, 50, 16, 0.01).unwrap();
    assert!(!faixas.is_empty(), "deve detectar pelo menos uma faixa");

    // Todas as faixas devem cobrir a região 50..100 (faixas de 50px: 50-100 inclui 60-90)
    for f in &faixas {
        assert!(
            f.y0 < 100 && f.y1 > 50,
            "faixa {:?} deveria sobrepor y=60..90",
            f
        );
        assert!(f.fracao_diferente > 0.0);
    }

    // Nenhuma faixa fora de 0..100 deveria aparecer (tudo branco acima e abaixo)
    for f in &faixas {
        assert!(
            f.y1 <= 100,
            "faixa {:?} não deveria existir além de y=100",
            f
        );
    }
}

#[test]
fn tamanhos_diferentes_faixa_excedente() {
    let img200 = RgbImage::from_pixel(200, 200, Rgb([255, 255, 255]));
    let img260 = RgbImage::from_pixel(200, 260, Rgb([255, 255, 255]));

    let png200 = png_da_imagem(&img200);
    let png260 = png_da_imagem(&img260);

    let faixas = faixas_diferentes(&png200, &png260, 50, 16, 0.01).unwrap();

    // Deve haver faixa(s) cobrindo y=200..260 com fração 1.0
    let tem_excedente = faixas
        .iter()
        .any(|f| f.y0 >= 200 && f.fracao_diferente == 1.0);
    assert!(
        tem_excedente,
        "deve haver faixa excedente com 100% de diferença"
    );
}

#[test]
fn diferencas_de_estilo_ordenadas_por_impacto() {
    let mut estilos_orig = BTreeMap::new();
    estilos_orig.insert("font-size".to_string(), "32px".to_string());
    estilos_orig.insert("color".to_string(), "rgb(0, 0, 0)".to_string());

    let mut estilos_clone = BTreeMap::new();
    estilos_clone.insert("font-size".to_string(), "28px".to_string());
    estilos_clone.insert("color".to_string(), "rgb(255, 0, 0)".to_string());

    let orig = vec![NoEstilo {
        caminho: "body>h1:nth-of-type(1)".to_string(),
        tag: "h1".to_string(),
        texto: "Título".to_string(),
        caixa: [10.0, 20.0, 300.0, 40.0],
        estilos: estilos_orig,
    }];

    let clone = vec![NoEstilo {
        caminho: "body>h1:nth-of-type(1)".to_string(),
        tag: "h1".to_string(),
        texto: "Título".to_string(),
        caixa: [10.0, 20.0, 300.0, 36.0], // altura diferente → Geometria
        estilos: estilos_clone,
    }];

    let (diffs, so_orig, so_clone) = diferencas_de_estilo(&orig, &clone, None);

    // Deve ter pelo menos 3 diferenças: caixa.altura, font-size, color
    assert!(
        diffs.len() >= 3,
        "esperado >=3 diferenças, obtido {}",
        diffs.len()
    );
    assert!(so_orig.is_empty());
    assert!(so_clone.is_empty());

    // Verifica ordem: primeira deve ser Geometria
    assert_eq!(diffs[0].impacto, Impacto::Geometria);

    // Depois Tipografia antes de Cor
    let idx_tipografia = diffs.iter().position(|d| d.impacto == Impacto::Tipografia);
    let idx_cor = diffs.iter().position(|d| d.impacto == Impacto::Cor);
    assert!(
        idx_tipografia.is_some(),
        "deve haver diferença de Tipografia"
    );
    assert!(idx_cor.is_some(), "deve haver diferença de Cor");
    assert!(
        idx_tipografia.unwrap() < idx_cor.unwrap(),
        "Tipografia deve vir antes de Cor"
    );
}

#[test]
fn normalizacao_css_evita_falsos_positivos() {
    let mut estilos_orig = BTreeMap::new();
    estilos_orig.insert("color".to_string(), "rgb(0, 0, 0)".to_string());
    estilos_orig.insert("margin".to_string(), "0px".to_string());

    let mut estilos_clone = BTreeMap::new();
    estilos_clone.insert("color".to_string(), "rgb(0,0,0)".to_string());
    estilos_clone.insert("margin".to_string(), "0".to_string());

    let orig = vec![NoEstilo {
        caminho: "body>div:nth-of-type(1)".to_string(),
        tag: "div".to_string(),
        texto: "".to_string(),
        caixa: [0.0, 0.0, 100.0, 100.0],
        estilos: estilos_orig,
    }];

    let clone = vec![NoEstilo {
        caminho: "body>div:nth-of-type(1)".to_string(),
        tag: "div".to_string(),
        texto: "".to_string(),
        caixa: [0.0, 0.0, 100.0, 100.0],
        estilos: estilos_clone,
    }];

    let (diffs, _, _) = diferencas_de_estilo(&orig, &clone, None);
    assert!(
        diffs.is_empty(),
        "normalização deveria eliminar diferenças espúrias, mas obteve {:?}",
        diffs
    );
}

#[test]
fn nos_so_em_um_lado_aparecem_nas_listas() {
    let orig = vec![NoEstilo {
        caminho: "body>p:nth-of-type(1)".to_string(),
        tag: "p".to_string(),
        texto: "Original".to_string(),
        caixa: [0.0, 0.0, 100.0, 20.0],
        estilos: BTreeMap::new(),
    }];

    let clone = vec![NoEstilo {
        caminho: "body>span:nth-of-type(1)".to_string(),
        tag: "span".to_string(),
        texto: "Clone".to_string(),
        caixa: [0.0, 0.0, 100.0, 20.0],
        estilos: BTreeMap::new(),
    }];

    let (_, so_orig, so_clone) = diferencas_de_estilo(&orig, &clone, None);
    assert_eq!(so_orig, vec!["body>p:nth-of-type(1)"]);
    assert_eq!(so_clone, vec!["body>span:nth-of-type(1)"]);
}

#[test]
fn so_faixas_filtra_nos_fora() {
    let mut estilos = BTreeMap::new();
    estilos.insert("color".to_string(), "red".to_string());

    let no_dentro = NoEstilo {
        caminho: "body>div:nth-of-type(1)".to_string(),
        tag: "div".to_string(),
        texto: "".to_string(),
        caixa: [0.0, 60.0, 100.0, 20.0], // y=60..80
        estilos: estilos.clone(),
    };

    let no_fora = NoEstilo {
        caminho: "body>div:nth-of-type(2)".to_string(),
        tag: "div".to_string(),
        texto: "".to_string(),
        caixa: [0.0, 200.0, 100.0, 20.0], // y=200..220
        estilos: estilos.clone(),
    };

    let orig = vec![no_dentro.clone(), no_fora.clone()];

    let mut estilos_clone = BTreeMap::new();
    estilos_clone.insert("color".to_string(), "blue".to_string());

    let clone = vec![
        NoEstilo {
            caminho: "body>div:nth-of-type(1)".to_string(),
            tag: "div".to_string(),
            texto: "".to_string(),
            caixa: [0.0, 60.0, 100.0, 20.0],
            estilos: estilos_clone.clone(),
        },
        NoEstilo {
            caminho: "body>div:nth-of-type(2)".to_string(),
            tag: "div".to_string(),
            texto: "".to_string(),
            caixa: [0.0, 200.0, 100.0, 20.0],
            estilos: estilos_clone,
        },
    ];

    let faixa = Faixa {
        y0: 50,
        y1: 100,
        fracao_diferente: 0.5,
    };

    let (diffs, _, _) = diferencas_de_estilo(&orig, &clone, Some(&[faixa]));

    // Apenas o nó dentro da faixa deve gerar diferença
    assert_eq!(diffs.len(), 1);
    assert_eq!(diffs[0].caminho, "body>div:nth-of-type(1)");
}

#[test]
fn relatorio_markdown_contem_nota_e_geometria() {
    let rel = Relatorio {
        faixas: vec![Faixa {
            y0: 0,
            y1: 50,
            fracao_diferente: 0.2,
        }],
        diferencas: vec![Diferenca {
            caminho: "body>h1:nth-of-type(1)".to_string(),
            propriedade: "height".to_string(),
            original: "40px".to_string(),
            clone: "36px".to_string(),
            impacto: Impacto::Geometria,
            y: 20.0,
        }],
        so_no_original: vec![],
        so_no_clone: vec![],
        nota: 80.0,
    };

    let md = relatorio_markdown(&rel);
    assert!(md.contains("Nota"), "markdown deve conter 'Nota'");
    assert!(md.contains("Geometria"), "markdown deve conter 'Geometria'");
    assert!(md.contains("80.0"), "markdown deve conter a nota");
}

#[test]
fn script_captura_contem_getcomputedstyle_e_nth_of_type() {
    assert!(
        SCRIPT_CAPTURA.contains("getComputedStyle"),
        "SCRIPT_CAPTURA deve usar getComputedStyle"
    );
    assert!(
        SCRIPT_CAPTURA.contains("nth-of-type"),
        "SCRIPT_CAPTURA deve gerar caminhos com nth-of-type"
    );
}
