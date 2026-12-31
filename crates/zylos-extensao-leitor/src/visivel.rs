//! O que a pessoa enxerga. Texto escondido é o lugar preferido de quem quer dar ordens ao
//! modelo sem a pessoa ver, então só entra o que aparece na tela.
//!
//! Dois casos passam: texto atrás de outro elemento e texto da cor de uma imagem de fundo. Por
//! isso a resposta sobre página anexada roda sem ferramenta nenhuma no zylos.

use wasm_bindgen::JsCast;
use web_sys::{CssStyleDeclaration, DomRect, Element, ShadowRoot, Text, Window};

/// Fonte menor que isto, em px, não se lê.
const FONTE_MINIMA: f64 = 2.0;
const OPACIDADE_MINIMA: f64 = 0.05;
/// Pedaço com um lado até isto, em px, não se vê.
const CAIXA_MINIMA: f64 = 1.0;
/// Diferença de cor, por canal, que ainda deixa o texto igual ao fundo.
const CONTRASTE_MINIMO: f64 = 8.0;

/// Vermelho, verde e azul, de 0 a 255.
type Cor = [f64; 3];

/// O que os ancestrais impõem ao que está dentro deles.
#[derive(Clone, Copy)]
pub(crate) struct Visao {
    /// Algum ancestral some com tudo dentro dele.
    sumido: bool,
    opacidade: f64,
    /// O próprio texto do elemento não se lê (um filho pode mudar o estilo).
    ilegivel: bool,
    /// Cor atrás do texto; `None` quando há imagem ou não dá para saber.
    fundo: Option<Cor>,
    /// Área em que os ancestrais deixam aparecer.
    recorte: Area,
    /// A mesma, só dos ancestrais posicionados: é a que vale para `position: absolute`.
    recorte_dos_posicionados: Area,
}

impl Visao {
    /// Como a página começa: fundo branco e nada escondido.
    pub(crate) fn da_pagina(janela: &Window, raiz: &Element) -> Self {
        // No tema escuro do navegador o fundo que a página não define é escuro.
        let escuro = janela
            .get_computed_style(raiz)
            .ok()
            .flatten()
            .is_some_and(|e| valor(&e, "color-scheme").contains("dark"));
        Self {
            sumido: false,
            opacidade: 1.0,
            ilegivel: false,
            fundo: (!escuro).then_some([255.0; 3]),
            recorte: Area::TUDO,
            recorte_dos_posicionados: Area::TUDO,
        }
    }

    /// A visão dentro de `elemento`, descendo da raiz do documento dele.
    pub(crate) fn de(janela: &Window, elemento: &Element) -> Option<Self> {
        let mut caminho = vec![elemento.clone()];
        while let Some(pai) = caminho.last().and_then(pai_de) {
            caminho.push(pai);
        }
        let mut visao = Self::da_pagina(janela, caminho.last()?);
        for elemento in caminho.iter().rev() {
            let estilo = janela.get_computed_style(elemento).ok()??;
            visao = visao.dentro(elemento, &estilo);
        }
        Some(visao)
    }

    /// A visão dentro de `elemento`.
    pub(crate) fn dentro(self, elemento: &Element, estilo: &CssStyleDeclaration) -> Self {
        let valor = |nome: &str| valor(estilo, nome);
        let fundo = if valor("background-image") == "none" {
            misturar(self.fundo, cor(&valor("background-color")))
        } else {
            None
        };
        let posicao = valor("position");
        let mut recorte = match posicao.as_str() {
            "fixed" => Area::TUDO,
            "absolute" => self.recorte_dos_posicionados,
            _ => self.recorte,
        };
        if corta_o_que_sobra(elemento, estilo) {
            recorte = recorte.comum(Area::de(&elemento.get_bounding_client_rect()));
        }
        let solto = matches!(posicao.as_str(), "absolute" | "fixed");
        Self {
            sumido: self.sumido
                || recorte_total(&valor("clip-path"))
                || (solto && clip_vazio(&valor("clip"))),
            opacidade: self.opacidade * valor("opacity").parse().unwrap_or(1.0),
            ilegivel: valor("visibility") != "visible"
                || numero(&valor("font-size")).is_some_and(|px| px < FONTE_MINIMA)
                || cor_some(&valor("color"), fundo),
            fundo,
            recorte,
            recorte_dos_posicionados: if posicao == "static" {
                self.recorte_dos_posicionados
            } else {
                recorte
            },
        }
    }

    /// Nada aparece aqui dentro?
    pub(crate) fn some(self) -> bool {
        self.sumido || self.opacidade < OPACIDADE_MINIMA || !self.recorte.aparece()
    }

    /// O elemento aparece na tela? Serve para campo e botão.
    pub(crate) fn mostra(self, janela: &Window, elemento: &Element) -> bool {
        self.mostra_caixa(janela, &elemento.get_bounding_client_rect())
    }

    /// O texto aparece na tela? A caixa é a das letras, não a do elemento: pega também letra
    /// empurrada para fora com `text-indent`.
    pub(crate) fn mostra_texto(self, janela: &Window, texto: &Text) -> bool {
        let letras = texto
            .owner_document()
            .and_then(|d| d.create_range().ok())
            .filter(|r| r.select_node_contents(texto).is_ok());
        letras.is_some_and(|r| self.mostra_caixa(janela, &r.get_bounding_client_rect()))
    }

    fn mostra_caixa(self, janela: &Window, caixa: &DomRect) -> bool {
        if self.some() || self.ilegivel {
            return false;
        }
        // Antes do começo da página não há rolagem que chegue.
        let pagina = Area {
            esquerda: -janela.scroll_x().unwrap_or(0.0),
            topo: -janela.scroll_y().unwrap_or(0.0),
            ..Area::TUDO
        };
        Area::de(caixa).comum(self.recorte).comum(pagina).aparece()
    }
}

/// O elemento de cima; de dentro de uma sombra, o dono dela.
fn pai_de(elemento: &Element) -> Option<Element> {
    elemento.parent_element().or_else(|| {
        let sombra = elemento.parent_node()?.dyn_into::<ShadowRoot>().ok()?;
        Some(sombra.host())
    })
}

/// Retângulo na tela, em px.
#[derive(Clone, Copy)]
struct Area {
    esquerda: f64,
    topo: f64,
    direita: f64,
    base: f64,
}

impl Area {
    const TUDO: Self = Self {
        esquerda: f64::NEG_INFINITY,
        topo: f64::NEG_INFINITY,
        direita: f64::INFINITY,
        base: f64::INFINITY,
    };

    fn de(caixa: &DomRect) -> Self {
        Self {
            esquerda: caixa.left(),
            topo: caixa.top(),
            direita: caixa.right(),
            base: caixa.bottom(),
        }
    }

    fn comum(self, outra: Self) -> Self {
        Self {
            esquerda: self.esquerda.max(outra.esquerda),
            topo: self.topo.max(outra.topo),
            direita: self.direita.min(outra.direita),
            base: self.base.min(outra.base),
        }
    }

    fn aparece(self) -> bool {
        self.direita - self.esquerda > CAIXA_MINIMA && self.base - self.topo > CAIXA_MINIMA
    }
}

pub(crate) fn valor(estilo: &CssStyleDeclaration, nome: &str) -> String {
    estilo.get_property_value(nome).unwrap_or_default()
}

/// O que passa da caixa do elemento some, sem rolagem que mostre?
fn corta_o_que_sobra(elemento: &Element, estilo: &CssStyleDeclaration) -> bool {
    // Em `html` e `body` quem corta é a janela; caixa `inline` ou `contents` não corta.
    if matches!(elemento.local_name().as_str(), "html" | "body")
        || matches!(valor(estilo, "display").as_str(), "inline" | "contents")
    {
        return false;
    }
    let caixa = Area::de(&elemento.get_bounding_client_rect());
    ["overflow-x", "overflow-y"]
        .iter()
        .any(|eixo| match valor(estilo, eixo).as_str() {
            "hidden" | "clip" => true,
            "auto" | "scroll" => !caixa.aparece(),
            _ => false,
        })
}

/// A cor de `cima` sobre `baixo`.
fn misturar(baixo: Option<Cor>, cima: Option<(Cor, f64)>) -> Option<Cor> {
    let (cima, alfa) = cima?;
    if alfa >= 1.0 {
        return Some(cima);
    }
    let baixo = baixo?;
    let canal = |i: usize| cima[i] * alfa + baixo[i] * (1.0 - alfa);
    Some([canal(0), canal(1), canal(2)])
}

/// `inset()` de metade para cima ou círculo sem raio.
fn recorte_total(clip_path: &str) -> bool {
    if clip_path.starts_with("circle(0") || clip_path.starts_with("ellipse(0") {
        return true;
    }
    clip_path
        .strip_prefix("inset(")
        .and_then(|r| r.split(['%', ' ', ')']).next())
        .and_then(|n| n.parse::<f64>().ok())
        .is_some_and(|n| n >= 50.0 && clip_path.contains('%'))
}

/// `rect(topo, direita, base, esquerda)` sem área.
fn clip_vazio(clip: &str) -> bool {
    let Some(lados) = clip.strip_prefix("rect(").and_then(|r| r.strip_suffix(')')) else {
        return false;
    };
    let lados: Vec<Option<f64>> = lados
        .split([',', ' '])
        .filter(|l| !l.is_empty())
        .map(numero)
        .collect();
    match lados.as_slice() {
        [Some(topo), Some(direita), Some(base), Some(esquerda)] => {
            base - topo <= CAIXA_MINIMA || direita - esquerda <= CAIXA_MINIMA
        }
        _ => false,
    }
}

fn cor_some(texto: &str, fundo: Option<Cor>) -> bool {
    let Some((cor, alfa)) = cor(texto) else {
        return false;
    };
    alfa < 0.05
        || fundo.is_some_and(|f| {
            cor.iter()
                .zip(f)
                .all(|(a, b)| (a - b).abs() <= CONTRASTE_MINIMO)
        })
}

/// `rgb(1, 2, 3)` ou `rgba(1, 2, 3, 0.5)`, como o navegador devolve a cor calculada.
fn cor(texto: &str) -> Option<(Cor, f64)> {
    let dentro = texto
        .strip_prefix("rgba(")
        .or_else(|| texto.strip_prefix("rgb("))?;
    let mut partes = dentro.strip_suffix(')')?.split(',').map(str::trim);
    let mut canal = || partes.next()?.parse::<f64>().ok();
    let cor = [canal()?, canal()?, canal()?];
    match partes.next() {
        Some(alfa) => Some((cor, alfa.parse().ok()?)),
        None => Some((cor, 1.0)),
    }
}

fn numero(px: &str) -> Option<f64> {
    px.strip_suffix("px").unwrap_or(px).parse().ok()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn recorte_que_some_com_tudo() {
        for some in [
            "inset(50%)",
            "inset(100%)",
            "inset(100% 0px 0px)",
            "circle(0px at 50% 50%)",
        ] {
            assert!(recorte_total(some), "{some}");
        }
        for mostra in [
            "none",
            "inset(0px)",
            "inset(60px)",
            "inset(10% 5%)",
            "circle(40%)",
        ] {
            assert!(!recorte_total(mostra), "{mostra}");
        }
        assert!(clip_vazio("rect(0px, 0px, 0px, 0px)"));
        assert!(clip_vazio("rect(1px, 1px, 1px, 1px)"));
        assert!(!clip_vazio("rect(0px, 200px, 50px, 0px)"));
        assert!(!clip_vazio("auto"));
    }

    #[test]
    fn texto_da_cor_do_fundo_ou_transparente_some() {
        let branco = Some([255.0; 3]);
        assert!(cor_some("rgb(255, 255, 255)", branco));
        assert!(cor_some("rgb(250, 250, 250)", branco));
        assert!(cor_some("rgba(0, 0, 0, 0)", branco));
        assert!(!cor_some("rgb(0, 0, 0)", branco));
        assert!(!cor_some("rgb(255, 255, 255)", Some([0.0, 0.0, 120.0])));
        let quase_branco = misturar(branco, Some(([255.0; 3], 0.5)));
        assert!(cor_some("rgb(255, 255, 255)", quase_branco));
        // Fundo com imagem: não dá para saber, então vale como visível.
        assert!(!cor_some("rgb(255, 255, 255)", None));
    }
}
