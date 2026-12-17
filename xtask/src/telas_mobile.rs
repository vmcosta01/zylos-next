//! `cargo xtask telas-mobile`: gera as telas de avaliação do F29 (29.D1).
//!
//! Lê `evals/mobile/telas/telas.yaml` e grava, ao lado, `<nome>.xml` (árvore no formato do
//! `uiautomator dump`) e `<nome>.png` (a imagem). Elementos com `na_arvore: false` só aparecem
//! na imagem (WebView, canvas, Flutter). `--fonte` troca a fonte TTF; `--conferir` não grava e
//! falha se algum arquivo estiver diferente do que seria gerado.
//! Rascunho: claude-sonnet-5-5 via GhostCLI; o desenho do texto foi refeito pelo coordenador.

use std::collections::BTreeSet;
use std::path::Path;

use ab_glyph::{point, Font, FontArc, PxScale, ScaleFont};
use anyhow::{bail, ensure, Context, Result};
use image::{Rgb, RgbImage};
use serde::Deserialize;

const YAML: &str = "evals/mobile/telas/telas.yaml";
const FONTE_PADRAO: &str = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf";

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Espec {
    pub largura: u32,
    pub altura: u32,
    pub telas: Vec<Tela>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Tela {
    pub nome: String,
    // Lidos pela medida (crates/zylos-ferramentas/tests/localizacao_telas.rs), não aqui.
    #[serde(default)]
    #[allow(dead_code, reason = "campo lido por quem consome a tela, não aqui")]
    pub descricao: String,
    #[allow(dead_code, reason = "campo lido por quem consome a tela, não aqui")]
    pub alvo: String,
    pub caixa: [i32; 4],
    #[serde(default)]
    pub fundo: Option<String>,
    pub elementos: Vec<ElementoTela>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct ElementoTela {
    #[serde(default)]
    pub classe: Option<String>,
    #[serde(default)]
    pub texto: String,
    #[serde(default)]
    pub descricao: String,
    #[serde(default)]
    pub id: String,
    pub limites: [i32; 4],
    #[serde(default)]
    pub clicavel: bool,
    #[serde(default = "sim")]
    pub na_arvore: bool,
    #[serde(default)]
    pub desenho: Option<String>,
    #[serde(default)]
    pub cor: Option<String>,
    #[serde(default)]
    pub preenchimento: Option<String>,
    #[serde(default)]
    pub tamanho: Option<f32>,
}

fn sim() -> bool {
    true
}

pub(crate) fn ler(texto: &str) -> Result<Espec> {
    let e: Espec = serde_yaml::from_str(texto).context("telas.yaml inválido")?;
    validar(&e)?;
    Ok(e)
}

fn dentro(l: [i32; 4], e: &Espec) -> bool {
    l[0] >= 0
        && l[1] >= 0
        && l[2] > l[0]
        && l[3] > l[1]
        && l[2] <= e.largura as i32
        && l[3] <= e.altura as i32
}

fn validar(e: &Espec) -> Result<()> {
    let mut nomes = BTreeSet::new();
    for t in &e.telas {
        ensure!(
            !t.nome.is_empty()
                && t.nome
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'),
            "tela {:?}: o nome só pode ter a-z, 0-9 e -",
            t.nome
        );
        ensure!(
            nomes.insert(t.nome.clone()),
            "tela {}: nome repetido",
            t.nome
        );
        ensure!(
            dentro(t.caixa, e),
            "tela {}: caixa fora da tela ou vazia",
            t.nome
        );
        for (i, el) in t.elementos.iter().enumerate() {
            ensure!(
                dentro(el.limites, e),
                "tela {}: elemento {i} fora da tela ou vazio",
                t.nome
            );
            for c in [&el.cor, &el.preenchimento].into_iter().flatten() {
                cor(c).with_context(|| format!("tela {}: elemento {i}", t.nome))?;
            }
        }
        if let Some(f) = &t.fundo {
            cor(f).with_context(|| format!("tela {}: fundo", t.nome))?;
        }
        let iguais = t
            .elementos
            .iter()
            .filter(|el| el.limites == t.caixa)
            .count();
        ensure!(
            iguais == 1,
            "tela {}: a caixa do alvo precisa ser os limites de exatamente um elemento (achei {iguais})",
            t.nome
        );
    }
    Ok(())
}

fn cor(s: &str) -> Result<Rgb<u8>> {
    let h = s
        .strip_prefix('#')
        .filter(|h| h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()));
    let Some(h) = h else {
        bail!("cor inválida {s:?} (use #rrggbb)");
    };
    let v = u32::from_str_radix(h, 16)?;
    Ok(Rgb([(v >> 16) as u8, (v >> 8) as u8, v as u8]))
}

fn escapar(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[allow(
    clippy::too_many_arguments,
    reason = "cada argumento vira um atributo do XML da tela"
)]
fn no(
    index: usize,
    texto: &str,
    id: &str,
    classe: &str,
    desc: &str,
    clicavel: bool,
    l: [i32; 4],
    fim: &str,
) -> String {
    format!(
        "<node index=\"{index}\" text=\"{}\" resource-id=\"{}\" class=\"{}\" package=\"dev.zylos.telas\" \
         content-desc=\"{}\" checkable=\"false\" checked=\"false\" clickable=\"{clicavel}\" enabled=\"true\" \
         focusable=\"{clicavel}\" focused=\"false\" scrollable=\"false\" long-clickable=\"false\" \
         password=\"false\" selected=\"false\" bounds=\"[{},{}][{},{}]\"{fim}\n",
        escapar(texto),
        escapar(id),
        escapar(classe),
        escapar(desc),
        l[0],
        l[1],
        l[2],
        l[3]
    )
}

/// A árvore no formato do `uiautomator dump`: uma raiz FrameLayout e um nó por elemento da árvore.
pub(crate) fn gerar_xml(e: &Espec, t: &Tela) -> String {
    let mut x = String::from(
        "<?xml version='1.0' encoding='UTF-8' standalone='yes' ?>\n<hierarchy rotation=\"0\">\n",
    );
    let tela = [0, 0, e.largura as i32, e.altura as i32];
    x.push_str(&no(
        0,
        "",
        "",
        "android.widget.FrameLayout",
        "",
        false,
        tela,
        ">",
    ));
    for (i, el) in t.elementos.iter().filter(|el| el.na_arvore).enumerate() {
        let classe = el.classe.as_deref().unwrap_or("android.view.View");
        x.push_str(&no(
            i,
            &el.texto,
            &el.id,
            classe,
            &el.descricao,
            el.clicavel,
            el.limites,
            " />",
        ));
    }
    x.push_str("</node>\n</hierarchy>\n");
    x
}

fn misturar(fundo: Rgb<u8>, frente: Rgb<u8>, a: f32) -> Rgb<u8> {
    let a = a.clamp(0.0, 1.0);
    let m = |f: u8, b: u8| (f32::from(f) * a + f32::from(b) * (1.0 - a)).round() as u8;
    Rgb([
        m(frente[0], fundo[0]),
        m(frente[1], fundo[1]),
        m(frente[2], fundo[2]),
    ])
}

/// Desenha o texto a 12 px da borda esquerda, centralizado na vertical, cortado na caixa.
fn desenhar_texto(
    img: &mut RgbImage,
    fonte: &FontArc,
    texto: &str,
    l: [i32; 4],
    px: f32,
    c: Rgb<u8>,
) {
    let f = fonte.as_scaled(PxScale::from(px));
    let base = (l[1] + l[3]) as f32 / 2.0 + (f.ascent() + f.descent()) / 2.0;
    let mut x = (l[0] + 12) as f32;
    let mut anterior = None;
    for ch in texto.chars() {
        let id = f.glyph_id(ch);
        if let Some(a) = anterior {
            x += f.kern(a, id);
        }
        let g = id.with_scale_and_position(PxScale::from(px), point(x, base));
        x += f.h_advance(id);
        anterior = Some(id);
        let Some(o) = fonte.outline_glyph(g) else {
            continue;
        };
        let b = o.px_bounds();
        o.draw(|gx, gy, cobertura| {
            let xi = b.min.x as i32 + gx as i32;
            let yi = b.min.y as i32 + gy as i32;
            if cobertura <= 0.0 || xi < l[0] || yi < l[1] || xi >= l[2] || yi >= l[3] {
                return;
            }
            let p = img.get_pixel_mut(xi as u32, yi as u32);
            *p = misturar(*p, c, cobertura);
        });
    }
}

/// A imagem da tela (determinística: mesma entrada, mesmos pixels).
pub(crate) fn gerar_png(e: &Espec, t: &Tela, fonte: &FontArc) -> Result<RgbImage> {
    let fundo = cor(t.fundo.as_deref().unwrap_or("#ffffff"))?;
    let mut img = RgbImage::from_pixel(e.largura, e.altura, fundo);
    for el in &t.elementos {
        let l = el.limites;
        if let Some(p) = &el.preenchimento {
            let p = cor(p)?;
            for y in l[1]..l[3] {
                for x in l[0]..l[2] {
                    img.put_pixel(x as u32, y as u32, p);
                }
            }
        }
        let texto = el.desenho.as_deref().unwrap_or(&el.texto);
        if !texto.is_empty() {
            let c = cor(el.cor.as_deref().unwrap_or("#202124"))?;
            desenhar_texto(&mut img, fonte, texto, l, el.tamanho.unwrap_or(26.0), c);
        }
    }
    Ok(img)
}

fn png_bytes(img: &RgbImage) -> Result<Vec<u8>> {
    let mut v = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut v), image::ImageFormat::Png)?;
    Ok(v)
}

pub fn rodar(mut args: Vec<String>) -> Result<()> {
    let fonte = crate::opcao(&mut args, "--fonte")?.unwrap_or_else(|| FONTE_PADRAO.to_string());
    let conferir = crate::chave(&mut args, "--conferir");
    if let Some(a) = args.first() {
        bail!("argumento desconhecido: {a}");
    }
    let espec = ler(&std::fs::read_to_string(YAML).with_context(|| format!("lendo {YAML}"))?)?;
    let bytes = std::fs::read(&fonte).with_context(|| format!("lendo a fonte {fonte}"))?;
    let fonte = FontArc::try_from_vec(bytes).context("fonte TTF inválida")?;
    let pasta = Path::new(YAML).parent().unwrap_or(Path::new("."));
    let mut diferentes = Vec::new();
    for t in &espec.telas {
        let xml = gerar_xml(&espec, t);
        let img = gerar_png(&espec, t, &fonte)?;
        let (cx, cp) = (
            pasta.join(format!("{}.xml", t.nome)),
            pasta.join(format!("{}.png", t.nome)),
        );
        if conferir {
            let xml_ok = std::fs::read_to_string(&cx).is_ok_and(|a| a == xml);
            let png_ok = image::open(&cp).is_ok_and(|a| a.to_rgb8() == img);
            if !xml_ok || !png_ok {
                diferentes.push(t.nome.clone());
            }
        } else {
            std::fs::write(&cx, xml)?;
            std::fs::write(&cp, png_bytes(&img)?)?;
        }
    }
    if !diferentes.is_empty() {
        bail!(
            "telas desatualizadas (rode `cargo xtask telas-mobile`): {}",
            diferentes.join(", ")
        );
    }
    println!(
        "{} telas {}",
        espec.telas.len(),
        if conferir { "conferidas" } else { "geradas" }
    );
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    const EXEMPLO: &str = r##"
largura: 540
altura: 1200
telas:
  - nome: "01-teste"
    alvo: "Menu & opções"
    caixa: [40, 100, 500, 200]
    elementos:
      - {classe: android.widget.Button, texto: "Menu & opções", id: "app:id/menu", limites: [40, 100, 500, 200], clicavel: true, preenchimento: "#1a73e8", cor: "#ffffff"}
      - {texto: fantasma, limites: [0, 300, 300, 400], na_arvore: false}
"##;

    #[test]
    fn xml_so_tem_os_elementos_da_arvore() {
        let e = ler(EXEMPLO).unwrap();
        let x = gerar_xml(&e, &e.telas[0]);
        assert!(x.contains("text=\"Menu &amp; opções\""));
        assert!(x.contains("bounds=\"[40,100][500,200]\""));
        assert!(x.contains("clickable=\"true\""));
        assert!(!x.contains("fantasma"));
        assert_eq!(x.matches("<node ").count(), 2);
    }

    #[test]
    fn png_tem_o_tamanho_e_as_cores() {
        if !Path::new(FONTE_PADRAO).exists() {
            eprintln!("sem {FONTE_PADRAO}; teste do desenho pulado");
            return;
        }
        let fonte = FontArc::try_from_vec(std::fs::read(FONTE_PADRAO).unwrap()).unwrap();
        let e = ler(EXEMPLO).unwrap();
        let img = gerar_png(&e, &e.telas[0], &fonte).unwrap();
        assert_eq!(img.dimensions(), (540, 1200));
        assert_eq!(*img.get_pixel(480, 110), Rgb([0x1a, 0x73, 0xe8]));
        let claros = (100..200)
            .flat_map(|y| (40..300).map(move |x| (x, y)))
            .filter(|&(x, y)| img.get_pixel(x, y)[0] > 200)
            .count();
        assert!(claros > 50, "o texto branco foi desenhado no botão");
        let escuros = (300..400)
            .flat_map(|y| (0..300).map(move |x| (x, y)))
            .filter(|&(x, y)| img.get_pixel(x, y)[0] < 100)
            .count();
        assert!(escuros > 50, "o texto fora da árvore também é desenhado");
        assert_eq!(
            img,
            gerar_png(&e, &e.telas[0], &fonte).unwrap(),
            "determinístico"
        );
    }

    #[test]
    fn valida_nome_cor_e_limites() {
        let dup = EXEMPLO.replace(
            "telas:\n",
            "telas:\n  - {nome: \"01-teste\", alvo: x, caixa: [0, 0, 10, 10], elementos: [{limites: [0, 0, 10, 10]}]}\n",
        );
        assert!(ler(&dup).unwrap_err().to_string().contains("repetido"));
        let sem_alvo = EXEMPLO.replace("caixa: [40, 100, 500, 200]", "caixa: [40, 100, 500, 201]");
        assert!(ler(&sem_alvo)
            .unwrap_err()
            .to_string()
            .contains("exatamente um"));
        assert!(ler(&EXEMPLO.replace("#1a73e8", "azul")).is_err());
        assert!(ler(&EXEMPLO.replace("[0, 300, 300, 400]", "[0, 300, 600, 400]")).is_err());
    }

    #[test]
    fn o_yaml_do_repositorio_e_valido() {
        let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(YAML);
        let e = ler(&std::fs::read_to_string(raiz).unwrap()).unwrap();
        assert_eq!(e.telas.len(), 20);
        for t in &e.telas {
            let n = t
                .elementos
                .iter()
                .filter(|el| el.limites == t.caixa)
                .count();
            assert_eq!(n, 1, "tela {}: um elemento é o alvo", t.nome);
        }
    }
}
