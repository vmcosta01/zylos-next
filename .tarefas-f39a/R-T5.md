Você é revisor de código Rust do projeto zylos-next (agente de IA em Rust). Um OUTRO modelo escreveu o arquivo abaixo a partir da especificação abaixo. Revise em duas etapas, nesta ordem:

1. Conformidade com a especificação: liste cada requisito da especificação e diga se o código cumpre (SIM/NÃO/PARCIAL), citando a função. Requisito faltando ou diferente é problema.
2. Qualidade: bugs (off-by-one, pânico possível, overflow, fatias de string em byte que não é limite de char, laços infinitos, divisão por zero), testes que não testam o que dizem, código que não compila com rustc estável ou que falha no `cargo clippy -- -D warnings`, desempenho ruim óbvio.

Formato da resposta:
- Primeira linha exatamente: `VEREDITO: APROVADO` ou `VEREDITO: CORRIGIR`.
- Depois a lista de conformidade (curta).
- Depois os problemas, numerados, cada um com: gravidade (alta/média/baixa), onde (função), o que está errado, e a correção exata (trecho de código substituto).
Não reescreva o arquivo inteiro. Não invente problemas: se estiver bom, aprove.

## Especificação

# Tarefa T5 (F39.92): arquivo `crates/zylos-ferramentas/src/orcamento_imagem.rs`

Contexto: ferramentas (cliente MCP, navegador, computador) devolvem imagens em base64 que entram inteiras no contexto do modelo. Uma captura de 10 MB ou 50 capturas estouram contexto e custo. Este módulo aplica um orçamento de imagem ao resultado de uma ferramenta (inspirado no Qwen-MM-Plugins): redimensiona para múltiplos de uma grade de patch, impõe teto de bytes, e reduz a quantidade de imagens uniformemente mantendo a primeira e a última, com um texto-resumo do que foi cortado.

Dependências permitidas: `image = { version = "0.25", default-features = false, features = ["png", "jpeg"] }` e `base64 = "0.22"` (`use base64::Engine; base64::engine::general_purpose::STANDARD`). Nada mais.

Especificação:
- `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct Orcamento { pub grade: u32, pub lado_max: u32, pub bytes_max_imagem: usize, pub bytes_max_total: usize, pub max_imagens: usize }` com `Default`: grade 28, lado_max 1568, bytes_max_imagem 1_500_000 (em base64), bytes_max_total 6_000_000, max_imagens 20. `pub fn do_ambiente(get: &dyn Fn(&str) -> Option<String>) -> Orcamento` lendo `ZYLOS_IMAGEM_LADO_MAX`, `ZYLOS_IMAGEM_BYTES_MAX`, `ZYLOS_IMAGEM_MAX` (inválido = padrão).
- `#[derive(Debug, Clone, PartialEq, Eq)] pub struct ImagemB64 { pub mime: String, pub base64: String }`.
- `#[derive(Debug, Clone, PartialEq, Eq, Default)] pub struct RelatorioCorte { pub recebidas: usize, pub mantidas: usize, pub descartadas: Vec<usize> /* índices originais */, pub reduzidas: usize, pub ilegiveis: usize, pub bytes_antes: usize, pub bytes_depois: usize }` com `pub fn resumo(&self) -> Option<String>`: None se nada mudou; senão uma frase em português, ex.: "[imagens: 50 recebidas, 20 mantidas (1ª e última incluídas); 30 descartadas (índices 2, 3, …); 12 reduzidas; 31,4 MB → 5,8 MB]" (liste no máximo 10 índices, base 1).
- `pub fn indices_uniformes(n: usize, k: usize) -> Vec<usize>`: k índices de 0..n espalhados uniformemente, sempre incluindo 0 e n-1 quando k >= 2; k >= n devolve todos; k == 1 devolve [0]; k == 0 devolve [].
- `pub fn dimensoes_alvo(largura: u32, altura: u32, o: &Orcamento) -> (u32, u32)`: mantém proporção; o lado maior não passa de lado_max; arredonda cada lado para baixo ao múltiplo de `grade` (mínimo `grade`); se já cabe e já é múltiplo, devolve igual.
- `pub fn reduzir_imagem(img: &ImagemB64, o: &Orcamento) -> Result<ImagemB64, String>`: decodifica base64 e a imagem; redimensiona para dimensoes_alvo (filtro Triangle); se a codificação PNG passar de bytes_max_imagem (medido em base64), recodifica como JPEG qualidade 80, depois 60, depois reduz o lado pela metade (respeitando a grade) até caber (máx. 6 tentativas; não coube = Err). Imagem já dentro do orçamento e com dimensões já na grade volta idêntica (sem recodificar).
- `pub fn aplicar(imagens: Vec<ImagemB64>, o: &Orcamento) -> (Vec<ImagemB64>, RelatorioCorte)`: 1) se mais que max_imagens, escolhe com indices_uniformes; 2) reduz cada uma (ilegível = descartada e contada em ilegiveis); 3) se a soma passar de bytes_max_total, descarta uniformemente do meio (mantendo primeira e última) até caber. Ordem original preservada.

Critério de aceite (testes; gere imagens em memória com `image::RgbImage` e codifique em PNG): imagem 4000x3000 de ruído (gere pixels com LCG) vira algo com lado <= 1568, ambos lados múltiplos de 28 e base64 <= bytes_max_imagem; 50 imagens pequenas viram 20 com a 1ª e a última; resumo menciona descartadas; imagem pequena já na grade volta idêntica; base64 inválido conta como ilegível; indices_uniformes casos 0,1,2,n; dimensoes_alvo mantém proporção (±grade).

## Arquivo (crates/zylos-ferramentas/src/orcamento_imagem.rs)
```rust
//! Orçamento de imagem (F39.92): imagens em base64 devolvidas por ferramentas entram inteiras
//! no contexto do modelo. Aqui elas são redimensionadas para a grade de patch, recebem teto de
//! bytes e, quando são muitas, são reduzidas uniformemente mantendo a primeira e a última, com um
//! resumo do que foi cortado. Ideia do Qwen-MM-Plugins (Apache-2.0).

use base64::Engine;
use image::{codecs::jpeg::JpegEncoder, DynamicImage, ImageEncoder};
use std::io::Cursor;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Orcamento {
    pub grade: u32,
    pub lado_max: u32,
    pub bytes_max_imagem: usize,
    pub bytes_max_total: usize,
    pub max_imagens: usize,
}

impl Default for Orcamento {
    fn default() -> Self {
        Self {
            grade: 28,
            lado_max: 1568,
            bytes_max_imagem: 1_500_000,
            bytes_max_total: 6_000_000,
            max_imagens: 20,
        }
    }
}

impl Orcamento {
    pub fn do_ambiente(get: &dyn Fn(&str) -> Option<String>) -> Orcamento {
        let mut o = Orcamento::default();
        if let Some(v) = get("ZYLOS_IMAGEM_LADO_MAX") {
            if let Ok(n) = v.parse::<u32>() {
                o.lado_max = n;
            }
        }
        if let Some(v) = get("ZYLOS_IMAGEM_BYTES_MAX") {
            if let Ok(n) = v.parse::<usize>() {
                o.bytes_max_imagem = n;
            }
        }
        if let Some(v) = get("ZYLOS_IMAGEM_MAX") {
            if let Ok(n) = v.parse::<usize>() {
                o.max_imagens = n;
            }
        }
        o
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImagemB64 {
    pub mime: String,
    pub base64: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RelatorioCorte {
    pub recebidas: usize,
    pub mantidas: usize,
    pub descartadas: Vec<usize>,
    pub reduzidas: usize,
    pub ilegiveis: usize,
    pub bytes_antes: usize,
    pub bytes_depois: usize,
}

impl RelatorioCorte {
    pub fn resumo(&self) -> Option<String> {
        if self.recebidas == self.mantidas
            && self.descartadas.is_empty()
            && self.reduzidas == 0
            && self.ilegiveis == 0
            && self.bytes_antes == self.bytes_depois
        {
            return None;
        }
        let mb = |b: usize| format!("{:.1}", b as f64 / 1_000_000.0).replace('.', ",");
        let mut indices_str = String::new();
        let limite = self.descartadas.len().min(10);
        for (i, idx) in self.descartadas.iter().take(limite).enumerate() {
            if i > 0 {
                indices_str.push_str(", ");
            }
            indices_str.push_str(&(idx + 1).to_string());
        }
        if self.descartadas.len() > 10 {
            indices_str.push_str(", ...");
        }
        let primeira_ultima = if self.mantidas >= 2 {
            " (1ª e última incluídas)"
        } else {
            ""
        };
        Some(format!(
            "[imagens: {} recebidas, {} mantidas{}; {} descartadas (índices {}); {} reduzidas; {} MB → {} MB]",
            self.recebidas,
            self.mantidas,
            primeira_ultima,
            self.descartadas.len(),
            indices_str,
            self.reduzidas,
            mb(self.bytes_antes),
            mb(self.bytes_depois),
        ))
    }
}

pub fn indices_uniformes(n: usize, k: usize) -> Vec<usize> {
    if k == 0 || n == 0 {
        return Vec::new();
    }
    if k >= n {
        return (0..n).collect();
    }
    if k == 1 {
        return vec![0];
    }
    let mut resultado = Vec::with_capacity(k);
    for i in 0..k {
        let idx = (i * (n - 1)) / (k - 1);
        resultado.push(idx);
    }
    resultado
}

pub fn dimensoes_alvo(largura: u32, altura: u32, o: &Orcamento) -> (u32, u32) {
    if largura == 0 || altura == 0 {
        return (o.grade, o.grade);
    }
    let lado_maior = largura.max(altura);
    let (mut nova_l, mut nova_a) = if lado_maior > o.lado_max {
        if largura >= altura {
            let escala = o.lado_max as f64 / largura as f64;
            let nl = o.lado_max;
            let na = ((altura as f64 * escala).floor() as u32).max(1);
            (nl, na)
        } else {
            let escala = o.lado_max as f64 / altura as f64;
            let nl = ((largura as f64 * escala).floor() as u32).max(1);
            let na = o.lado_max;
            (nl, na)
        }
    } else {
        (largura, altura)
    };
    nova_l = (nova_l / o.grade).max(1) * o.grade;
    nova_a = (nova_a / o.grade).max(1) * o.grade;
    (nova_l, nova_a)
}

fn codificar_png(img: &DynamicImage) -> Result<Vec<u8>, String> {
    let mut buf = Vec::new();
    img.write_to(&mut Cursor::new(&mut buf), image::ImageFormat::Png)
        .map_err(|e| format!("erro ao codificar PNG: {e}"))?;
    Ok(buf)
}

fn codificar_jpeg(img: &DynamicImage, qualidade: u8) -> Result<Vec<u8>, String> {
    let rgb = img.to_rgb8();
    let mut buf = Vec::new();
    let enc = JpegEncoder::new_with_quality(&mut buf, qualidade);
    enc.write_image(
        rgb.as_raw(),
        rgb.width(),
        rgb.height(),
        image::ExtendedColorType::Rgb8,
    )
    .map_err(|e| format!("erro ao codificar JPEG: {e}"))?;
    Ok(buf)
}

fn b64_len(bytes: &[u8]) -> usize {
    let engine = base64::engine::general_purpose::STANDARD;
    engine.encode(bytes).len()
}

pub fn reduzir_imagem(img: &ImagemB64, o: &Orcamento) -> Result<ImagemB64, String> {
    let engine = base64::engine::general_purpose::STANDARD;
    let dados = engine
        .decode(&img.base64)
        .map_err(|e| format!("base64 invalido: {e}"))?;
    let dyn_img = image::load_from_memory(&dados).map_err(|e| format!("imagem invalida: {e}"))?;
    let largura = dyn_img.width();
    let altura = dyn_img.height();
    let (alvo_l, alvo_a) = dimensoes_alvo(largura, altura, o);
    let precisa_redimensionar = alvo_l != largura || alvo_a != altura;
    let tamanho_b64 = img.base64.len();
    let dentro_orcamento = tamanho_b64 <= o.bytes_max_imagem;
    if !precisa_redimensionar && dentro_orcamento {
        return Ok(img.clone());
    }
    let mut atual = if precisa_redimensionar {
        dyn_img.resize_exact(alvo_l, alvo_a, image::imageops::FilterType::Triangle)
    } else {
        dyn_img
    };
    let mut cur_l = alvo_l;
    let mut cur_a = alvo_a;
    let png_bytes = codificar_png(&atual)?;
    if b64_len(&png_bytes) <= o.bytes_max_imagem {
        return Ok(ImagemB64 {
            mime: "image/png".to_string(),
            base64: engine.encode(&png_bytes),
        });
    }
    for qualidade in [80, 60] {
        let jpeg_bytes = codificar_jpeg(&atual, qualidade)?;
        if b64_len(&jpeg_bytes) <= o.bytes_max_imagem {
            return Ok(ImagemB64 {
                mime: "image/jpeg".to_string(),
                base64: engine.encode(&jpeg_bytes),
            });
        }
    }
    for tentativa in 0..6 {
        let novo_l = (cur_l / 2).max(o.grade);
        let novo_a = (cur_a / 2).max(o.grade);
        let novo_l = (novo_l / o.grade).max(1) * o.grade;
        let novo_a = (novo_a / o.grade).max(1) * o.grade;
        if novo_l == cur_l && novo_a == cur_a && tentativa > 0 {
            break;
        }
        atual = atual.resize_exact(novo_l, novo_a, image::imageops::FilterType::Triangle);
        cur_l = novo_l;
        cur_a = novo_a;
        let jpeg_bytes = codificar_jpeg(&atual, 60)?;
        if b64_len(&jpeg_bytes) <= o.bytes_max_imagem {
            return Ok(ImagemB64 {
                mime: "image/jpeg".to_string(),
                base64: engine.encode(&jpeg_bytes),
            });
        }
    }
    Err("imagem nao coube no orcamento apos 6 tentativas".to_string())
}

pub fn aplicar(imagens: Vec<ImagemB64>, o: &Orcamento) -> (Vec<ImagemB64>, RelatorioCorte) {
    let recebidas = imagens.len();
    let bytes_antes: usize = imagens.iter().map(|i| i.base64.len()).sum();
    let mut descartadas = Vec::new();
    let mut selecionadas = Vec::new();
    let mut orig_indices = Vec::new();
    if recebidas > o.max_imagens {
        let indices = indices_uniformes(recebidas, o.max_imagens);
        let mut conjunto = vec![false; recebidas];
        for idx in &indices {
            conjunto[*idx] = true;
        }
        for (i, img) in imagens.into_iter().enumerate() {
            if conjunto[i] {
                selecionadas.push(img);
                orig_indices.push(i);
            } else {
                descartadas.push(i);
            }
        }
    } else {
        for (i, img) in imagens.into_iter().enumerate() {
            selecionadas.push(img);
            orig_indices.push(i);
        }
    }
    let mut resultado = Vec::new();
    let mut reduzidas = 0;
    let mut ilegiveis = 0;
    let mut descartadas_reducao = Vec::new();
    for (pos, img) in selecionadas.into_iter().enumerate() {
        match reduzir_imagem(&img, o) {
            Ok(reduzida) => {
                if reduzida != img {
                    reduzidas += 1;
                }
                resultado.push((orig_indices[pos], reduzida));
            }
            Err(_) => {
                ilegiveis += 1;
                descartadas_reducao.push(orig_indices[pos]);
            }
        }
    }
    descartadas.extend(&descartadas_reducao);
    descartadas.sort_unstable();
    descartadas.dedup();
    let mut total_bytes: usize = resultado.iter().map(|(_, i)| i.base64.len()).sum();
    while total_bytes > o.bytes_max_total && resultado.len() > 2 {
        let meio = resultado.len() / 2;
        let removido = resultado.remove(meio);
        total_bytes -= removido.1.base64.len();
        descartadas.push(removido.0);
    }
    if total_bytes > o.bytes_max_total && resultado.len() == 2 {
        let removido = resultado.remove(1);
        total_bytes -= removido.1.base64.len();
        descartadas.push(removido.0);
    }
    if total_bytes > o.bytes_max_total && resultado.len() == 1 {
        let removido = resultado.remove(0);
        descartadas.push(removido.0);
    }
    descartadas.sort_unstable();
    descartadas.dedup();
    resultado.sort_by_key(|(idx, _)| *idx);
    let mantidas = resultado.len();
    let bytes_depois: usize = resultado.iter().map(|(_, i)| i.base64.len()).sum();
    let imgs: Vec<ImagemB64> = resultado.into_iter().map(|(_, i)| i).collect();
    let relatorio = RelatorioCorte {
        recebidas,
        mantidas,
        descartadas,
        reduzidas,
        ilegiveis,
        bytes_antes,
        bytes_depois,
    };
    (imgs, relatorio)
}

#[cfg(test)]
mod testes {
    use super::*;
    use image::{ImageBuffer, Rgb};

    fn gerar_imagem_teste(largura: u32, altura: u32) -> ImagemB64 {
        let mut img: ImageBuffer<Rgb<u8>, Vec<u8>> = ImageBuffer::new(largura, altura);
        let mut estado: u64 = 12345;
        for pixel in img.pixels_mut() {
            estado = estado.wrapping_mul(6364136223846793005).wrapping_add(1);
            let r = ((estado >> 24) & 0xFF) as u8;
            estado = estado.wrapping_mul(6364136223846793005).wrapping_add(1);
            let g = ((estado >> 24) & 0xFF) as u8;
            estado = estado.wrapping_mul(6364136223846793005).wrapping_add(1);
            let b = ((estado >> 24) & 0xFF) as u8;
            *pixel = Rgb([r, g, b]);
        }
        let dyn_img = DynamicImage::ImageRgb8(img);
        let mut buf = Vec::new();
        dyn_img
            .write_to(&mut Cursor::new(&mut buf), image::ImageFormat::Png)
            .expect("falha ao codificar PNG de teste");
        let engine = base64::engine::general_purpose::STANDARD;
        ImagemB64 {
            mime: "image/png".to_string(),
            base64: engine.encode(&buf),
        }
    }

    #[test]
    fn imagem_grande_respeita_limites() {
        let img = gerar_imagem_teste(4000, 3000);
        let o = Orcamento::default();
        let resultado = reduzir_imagem(&img, &o).expect("deve reduzir com sucesso");
        let engine = base64::engine::general_purpose::STANDARD;
        let dados = engine.decode(&resultado.base64).expect("base64 valido");
        let decodificada = image::load_from_memory(&dados).expect("imagem valida");
        let (l, a) = (decodificada.width(), decodificada.height());
        assert!(l <= o.lado_max, "largura {l} > {}", o.lado_max);
        assert!(a <= o.lado_max, "altura {a} > {}", o.lado_max);
        assert_eq!(l % o.grade, 0, "largura {l} nao eh multiplo de {}", o.grade);
        assert_eq!(a % o.grade, 0, "altura {a} nao eh multiplo de {}", o.grade);
        assert!(
            resultado.base64.len() <= o.bytes_max_imagem,
            "base64 {} > {}",
            resultado.base64.len(),
            o.bytes_max_imagem
        );
    }

    #[test]
    fn cinquenta_imagens_viram_vinte() {
        let o = Orcamento::default();
        let imgs: Vec<ImagemB64> = (0..50).map(|_| gerar_imagem_teste(56, 56)).collect();
        let (resultado, relatorio) = aplicar(imgs, &o);
        assert_eq!(resultado.len(), 20);
        assert_eq!(relatorio.recebidas, 50);
        assert_eq!(relatorio.mantidas, 20);
        assert_eq!(relatorio.descartadas.len(), 30);
    }

    #[test]
    fn resumo_menciona_descartadas() {
        let o = Orcamento::default();
        let imgs: Vec<ImagemB64> = (0..50).map(|_| gerar_imagem_teste(56, 56)).collect();
        let (_, relatorio) = aplicar(imgs, &o);
        let resumo = relatorio.resumo().expect("deve ter resumo");
        assert!(resumo.contains("descartadas"));
    }

    #[test]
    fn imagem_na_grade_volta_identica() {
        let img = gerar_imagem_teste(56, 56);
        let o = Orcamento::default();
        let resultado = reduzir_imagem(&img, &o).expect("deve processar");
        assert_eq!(resultado, img);
    }

    #[test]
    fn base64_invalido_eh_ilegivel() {
        let img = ImagemB64 {
            mime: "image/png".to_string(),
            base64: "nao-e-base64!!!".to_string(),
        };
        let o = Orcamento::default();
        let (resultado, relatorio) = aplicar(vec![img], &o);
        assert!(resultado.is_empty());
        assert_eq!(relatorio.ilegiveis, 1);
    }

    #[test]
    fn indices_uniformes_casos() {
        assert_eq!(indices_uniformes(10, 0), Vec::<usize>::new());
        assert_eq!(indices_uniformes(10, 1), vec![0]);
        assert_eq!(indices_uniformes(10, 2), vec![0, 9]);
        assert_eq!(indices_uniformes(5, 5), vec![0, 1, 2, 3, 4]);
        assert_eq!(indices_uniformes(5, 9), vec![0, 1, 2, 3, 4]);
        let v = indices_uniformes(50, 20);
        assert_eq!(v.len(), 20);
        assert_eq!((v[0], v[19]), (0, 49));
        assert!(v.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn dimensoes_alvo_mantem_proporcao() {
        let o = Orcamento::default();
        let (l, a) = dimensoes_alvo(4000, 3000, &o);
        assert!(l <= o.lado_max && a <= o.lado_max);
        assert_eq!((l % 28, a % 28), (0, 0));
        let esperado = l as f64 * 3.0 / 4.0;
        assert!((a as f64 - esperado).abs() <= o.grade as f64);
        assert_eq!(dimensoes_alvo(56, 84, &o), (56, 84));
        assert_eq!(dimensoes_alvo(10, 10, &o), (28, 28));
    }

    #[test]
    fn cinquenta_mantem_primeira_e_ultima() {
        let o = Orcamento::default();
        let imgs: Vec<ImagemB64> = (0..50).map(|_| gerar_imagem_teste(56, 56)).collect();
        let (_, r) = aplicar(imgs, &o);
        assert!(!r.descartadas.contains(&0) && !r.descartadas.contains(&49));
        assert!(r.resumo().unwrap_or_default().contains("1ª e última"));
    }

    #[test]
    fn total_acima_do_teto_corta_do_meio() {
        let img = gerar_imagem_teste(56, 56);
        let um = img.base64.len();
        let o = Orcamento {
            bytes_max_total: um * 3,
            ..Orcamento::default()
        };
        let (res, r) = aplicar(vec![img; 6], &o);
        assert_eq!(res.len(), 3);
        assert!(!r.descartadas.contains(&0) && !r.descartadas.contains(&5));
        assert!(r.bytes_depois <= o.bytes_max_total);
    }

    #[test]
    fn nada_mudou_sem_resumo() {
        let o = Orcamento::default();
        let (_, r) = aplicar(vec![gerar_imagem_teste(56, 56)], &o);
        assert_eq!(r.resumo(), None);
    }

    #[test]
    fn ambiente_invalido_fica_no_padrao() {
        let o = Orcamento::do_ambiente(&|n| match n {
            "ZYLOS_IMAGEM_MAX" => Some("5".into()),
            "ZYLOS_IMAGEM_LADO_MAX" => Some("x".into()),
            _ => None,
        });
        assert_eq!(o.max_imagens, 5);
        assert_eq!(o.lado_max, 1568);
    }
}
```
