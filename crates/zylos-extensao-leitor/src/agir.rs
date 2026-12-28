//! Um passo na página. O controle é achado de novo e conferido na hora: nada do que a pessoa viu
//! antes é tomado como certo.

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde::Deserialize;
use wasm_bindgen::JsCast;
use web_sys::{
    Document, Element, HtmlElement, HtmlInputElement, ScrollBehavior, ScrollIntoViewOptions,
    ScrollLogicalPosition, ShadowRoot, Window,
};
use zylos_extensao_nucleo::acao::{conferir_passo, Controle, Desfecho, Passo};

use crate::anexo::{self, Conteudo};
use crate::campos::{self, esperar, Barreira, OUTRO_TIPO};
use crate::{pdf, tela_de};

const MUDOU: &str = "a página mudou; olhe de novo";

#[derive(Deserialize)]
pub(crate) struct Pedido {
    passo: Passo,
    /// Num clique, a tela inteira tem de ser a mesma que a pessoa viu.
    #[serde(default)]
    impressao: Option<String>,
    #[serde(default)]
    conteudos: Vec<Conteudo>,
}

pub(crate) async fn agir(janela: &Window, documento: &Document, pedido: &Pedido) -> Desfecho {
    if let Passo::Clicar { .. } = pedido.passo {
        return desfecho(clicar(janela, documento, pedido));
    }
    let barreira = match Barreira::erguer(janela) {
        Ok(barreira) => barreira,
        Err(motivo) => return Desfecho::NaoFeito { motivo },
    };
    let mut feito = match achar(janela, documento, pedido) {
        Ok((elemento, controle)) => mexer(janela, documento, &elemento, &controle, pedido).await,
        Err(motivo) => Desfecho::NaoFeito { motivo },
    };
    if barreira.pegou() {
        let (Desfecho::Feito { lido: texto }
        | Desfecho::NaoFeito { motivo: texto }
        | Desfecho::Incerto { motivo: texto }) = &mut feito;
        texto.push_str("; a página tentou enviar o formulário e eu barrei");
    }
    feito
}

async fn mexer(
    janela: &Window,
    documento: &Document,
    elemento: &Element,
    controle: &Controle,
    pedido: &Pedido,
) -> Desfecho {
    let agora = || depois_de_reagir(janela, documento, elemento, &controle.selo);
    let feito = async {
        match &pedido.passo {
            Passo::Preencher { valor, .. } => {
                let certo = campos::preencher(elemento, valor)?;
                campos::conferir_texto(&agora().await?, &certo)
            }
            Passo::Escolher { valor, .. } => {
                campos::escolher(elemento, valor)?;
                campos::conferir_escolha(&agora().await?, valor)
            }
            Passo::Marcar { marcado, .. } => {
                campos::marcar(elemento, *marcado)?;
                campos::conferir_marca(&agora().await?, *marcado)
            }
            Passo::Baixar { .. } => baixar(janela, &controle.destino).await,
            Passo::Anexar { .. } | Passo::Clicar { .. } => Err(OUTRO_TIPO.to_string()),
        }
    };
    match (&pedido.passo, elemento.dyn_ref::<HtmlInputElement>()) {
        (Passo::Anexar { arquivos, .. }, Some(campo)) => {
            anexo::anexar(janela, campo, arquivos, &pedido.conteudos).await
        }
        _ => desfecho(feito.await),
    }
}

/// O controle depois de a página reagir. Há página que redesenha o campo a cada mudança: vale o
/// novo, com o mesmo selo.
async fn depois_de_reagir(
    janela: &Window,
    documento: &Document,
    elemento: &Element,
    selo: &str,
) -> Result<Element, String> {
    esperar(janela).await;
    if elemento.is_connected() {
        return Ok(elemento.clone());
    }
    let (tela, elementos) = tela_de(janela, documento);
    let mut pares = elementos.into_iter().zip(tela.controles);
    pares
        .find(|(_, controle)| controle.selo == selo)
        .map(|(novo, _)| novo)
        .ok_or_else(|| "a página tirou o campo; confira".to_string())
}

fn desfecho(resultado: Result<String, String>) -> Desfecho {
    match resultado {
        Ok(lido) => Desfecho::Feito { lido },
        Err(motivo) => Desfecho::NaoFeito { motivo },
    }
}

/// O controle do passo, na página de agora.
fn achar(
    janela: &Window,
    documento: &Document,
    pedido: &Pedido,
) -> Result<(Element, Controle), String> {
    let (tela, elementos) = tela_de(janela, documento);
    match &pedido.impressao {
        Some(impressao) if *impressao != tela.impressao => return Err(MUDOU.to_string()),
        None if matches!(pedido.passo, Passo::Clicar { .. }) => {
            return Err("falta a impressão da tela".to_string());
        }
        _ => {}
    }
    conferir_passo(&tela, &pedido.passo)?;
    let mut pares = elementos.into_iter().zip(tela.controles);
    pares
        .find(|(_, controle)| controle.selo == pedido.passo.selo())
        .ok_or_else(|| MUDOU.to_string())
}

/// Sem nenhuma espera no meio: a página não tem como trocar o botão entre a conferência e o clique.
fn clicar(janela: &Window, documento: &Document, pedido: &Pedido) -> Result<String, String> {
    let (elemento, _) = achar(janela, documento, pedido)?;
    let opcoes = ScrollIntoViewOptions::new();
    opcoes.set_block(ScrollLogicalPosition::Center);
    opcoes.set_behavior(ScrollBehavior::Instant);
    elemento.scroll_into_view_with_scroll_into_view_options(&opcoes);
    let (agora, controle) = achar(janela, documento, pedido)?;
    if agora != elemento {
        return Err(MUDOU.to_string());
    }
    if !descoberto(janela, documento, &elemento) {
        return Err("tem outra coisa na frente deste botão".to_string());
    }
    let botao = elemento.dyn_ref::<HtmlElement>().ok_or(OUTRO_TIPO)?;
    botao.click();
    Ok(controle.rotulo)
}

/// O meio do elemento é dele mesmo, e não de algo posto por cima? Vale também para cada quadro
/// em volta.
fn descoberto(janela: &Window, documento: &Document, elemento: &Element) -> bool {
    let caixa = elemento.get_bounding_client_rect();
    let mut x = caixa.left() + caixa.width() / 2.0;
    let mut y = caixa.top() + caixa.height() / 2.0;
    let achado = match elemento.get_root_node().dyn_ref::<ShadowRoot>() {
        Some(sombra) => sombra.element_from_point(x as f32, y as f32),
        None => documento.element_from_point(x as f32, y as f32),
    };
    if !achado.is_some_and(|a| elemento.contains(Some(&a))) {
        return false;
    }
    let mut janela = janela.clone();
    while let Ok(Some(pai)) = janela.parent() {
        if pai == janela {
            return true;
        }
        let Ok(Some(quadro)) = janela.frame_element() else {
            return false;
        };
        let caixa = quadro.get_bounding_client_rect();
        x += caixa.left() + f64::from(quadro.client_left());
        y += caixa.top() + f64::from(quadro.client_top());
        let achado = pai
            .document()
            .and_then(|d| d.element_from_point(x as f32, y as f32));
        // Quadro dentro de sombra: quem aparece é o dono dela.
        if achado.is_none_or(|a| a != quadro && !dona_da_sombra(&a, &quadro)) {
            return false;
        }
        janela = pai;
    }
    false
}

fn dona_da_sombra(dona: &Element, dentro: &Element) -> bool {
    let mut raiz = dentro.get_root_node();
    while let Some(sombra) = raiz.dyn_ref::<ShadowRoot>() {
        if sombra.host() == *dona {
            return true;
        }
        raiz = sombra.host().get_root_node();
    }
    false
}

/// O arquivo de um link da própria página, com a sessão da pessoa.
async fn baixar(janela: &Window, url: &str) -> Result<String, String> {
    let (bytes, tipo) = pdf::buscar(janela, url).await?;
    let caminho = url.split(['?', '#']).next().unwrap_or_default();
    let nome = caminho.rsplit('/').next().filter(|n| n.contains('.'));
    let conteudo = Conteudo {
        nome: nome.unwrap_or("arquivo").to_string(),
        tipo,
        sha256: anexo::resumo(&bytes),
        base64: STANDARD.encode(&bytes),
    };
    serde_json::to_string(&conteudo).map_err(|e| e.to_string())
}
