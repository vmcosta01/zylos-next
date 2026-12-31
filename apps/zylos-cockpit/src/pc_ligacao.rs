//! A ligação do app com a tela do PC (F95): lê o stream, desenha e manda os gestos.

use std::collections::HashSet;
use std::future::Future;

use serde::Serialize;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use zylos_tela::mensagem::{Leitor, Mensagem};
use zylos_tela::quadro::Quadro;

use crate::gestos_pc::Evento;

/// Teto de eventos por pedido, o mesmo do gateway.
pub const MAX_EVENTOS: usize = 32;
/// Menor intervalo entre pedidos, em milissegundos.
const INTERVALO: f64 = 60.0;
/// O PC solta o botão depois de 5 segundos sem notícia; um pedido vazio antes disso o segura.
const SEGURAR: f64 = 2000.0;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Pedido {
    pub visto: Option<u32>,
    pub eventos: Vec<Evento>,
}

/// O que espera para ir ao PC. No máximo um pedido no ar, e nada volta depois de uma falha:
/// repetir um clique seria pior que perdê-lo.
#[derive(Default)]
pub struct Fila {
    eventos: Vec<Evento>,
    visto: Option<u32>,
    visto_enviado: Option<u32>,
    ultimo: Option<f64>,
    no_ar: bool,
    apertados: HashSet<&'static str>,
}

impl Fila {
    pub fn juntar(&mut self, eventos: Vec<Evento>) {
        for evento in eventos {
            if matches!(evento, Evento::Mover { .. })
                && matches!(self.eventos.last(), Some(Evento::Mover { .. }))
            {
                self.eventos.pop();
            }
            self.eventos.push(evento);
        }
    }

    /// Último quadro desenhado.
    pub fn visto(&mut self, numero: u32) {
        self.visto = Some(numero);
    }

    /// O PC deixou de aceitar gestos.
    pub fn esvaziar(&mut self) {
        self.eventos.clear();
        self.apertados.clear();
    }

    pub fn proximo(&mut self, ms: f64) -> Option<Pedido> {
        let passou = self.ultimo.map_or(f64::INFINITY, |u| ms - u);
        if self.no_ar || passou < INTERVALO {
            return None;
        }
        let segurar = !self.apertados.is_empty() && passou >= SEGURAR;
        if self.eventos.is_empty() && self.visto == self.visto_enviado && !segurar {
            return None;
        }
        let quantos = self.eventos.len().min(MAX_EVENTOS);
        let eventos: Vec<Evento> = self.eventos.drain(..quantos).collect();
        for evento in &eventos {
            if let Evento::Botao { botao, apertado } = evento {
                if *apertado {
                    self.apertados.insert(botao);
                } else {
                    self.apertados.remove(botao);
                }
            }
        }
        self.visto_enviado = self.visto;
        self.ultimo = Some(ms);
        self.no_ar = true;
        Some(Pedido {
            visto: self.visto,
            eventos,
        })
    }

    /// O pedido no ar acabou, bem ou mal.
    pub fn terminou(&mut self) {
        self.no_ar = false;
    }
}

pub enum FimDoStream {
    /// Rede ou resposta estragada: vale tentar de novo.
    Caiu,
    /// 410: a sessão não existe mais.
    Acabou,
    Recusado(u16),
}

/// Lê `GET /celular/tela/quadros` até acabar, entregando uma mensagem de cada vez. Quem recebe
/// devolve `false` para largar este stream e abrir outro.
pub async fn ler_quadros<F, Fut>(
    sessao: &str,
    video: bool,
    sinal: &web_sys::AbortSignal,
    ao_chegar: F,
) -> FimDoStream
where
    F: Fn(Mensagem) -> Fut,
    Fut: Future<Output = bool>,
{
    let resposta = match pedir_stream(sessao, video, sinal).await {
        Ok(r) => r,
        Err(_) => return FimDoStream::Caiu,
    };
    match resposta.status() {
        200 => {}
        410 => return FimDoStream::Acabou,
        outro => return FimDoStream::Recusado(outro),
    }
    // Qualquer erro no meio é queda: quem chama tenta de novo com a mesma sessão.
    let _ = consumir(&resposta, ao_chegar).await;
    FimDoStream::Caiu
}

async fn pedir_stream(
    sessao: &str,
    video: bool,
    sinal: &web_sys::AbortSignal,
) -> Result<web_sys::Response, JsValue> {
    let rota = format!(
        "/api/v1/celular/tela/quadros?sessao={}&video={}",
        crate::auth::url_encode(sessao),
        u8::from(video)
    );
    let init = web_sys::RequestInit::new();
    init.set_signal(Some(sinal));
    let url = crate::gateway_http::api_url(&rota)?;
    let req = web_sys::Request::new_with_str_and_init(&url, &init)?;
    crate::auth::authed_web_request(&req);
    let janela = web_sys::window().ok_or(JsValue::NULL)?;
    JsFuture::from(janela.fetch_with_request(&req))
        .await?
        .dyn_into()
}

async fn consumir<F, Fut>(resposta: &web_sys::Response, ao_chegar: F) -> Result<(), JsValue>
where
    F: Fn(Mensagem) -> Fut,
    Fut: Future<Output = bool>,
{
    let corpo = resposta.body().ok_or(JsValue::NULL)?;
    let leitor: web_sys::ReadableStreamDefaultReader = corpo.get_reader().dyn_into()?;
    let mut mensagens = Leitor::default();
    loop {
        let parte = JsFuture::from(leitor.read()).await?;
        if js_sys::Reflect::get(&parte, &"done".into())?.is_truthy() {
            return Ok(());
        }
        let bytes: js_sys::Uint8Array =
            js_sys::Reflect::get(&parte, &"value".into())?.dyn_into()?;
        mensagens.juntar(&bytes.to_vec());
        while let Some(m) = mensagens.proxima()? {
            if !ao_chegar(m).await {
                // Sem cancelar, o PC seguiria mandando para um stream que ninguém lê.
                let _ = JsFuture::from(leitor.cancel()).await;
                return Ok(());
            }
        }
    }
}

/// Desenha o quadro. Abre todas as imagens antes, para o quadro aparecer de uma vez.
pub async fn desenhar(tela: &web_sys::HtmlCanvasElement, quadro: &Quadro) -> Result<(), JsValue> {
    let janela = web_sys::window().ok_or(JsValue::NULL)?;
    let tipo = web_sys::BlobPropertyBag::new();
    tipo.set_type("image/jpeg");
    let mut imagens = Vec::with_capacity(quadro.pedacos.len());
    for p in &quadro.pedacos {
        let partes = js_sys::Array::of1(&js_sys::Uint8Array::from(p.jpeg.as_slice()));
        let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&partes, &tipo)?;
        let imagem: web_sys::ImageBitmap =
            JsFuture::from(janela.create_image_bitmap_with_blob(&blob)?)
                .await?
                .dyn_into()?;
        imagens.push((imagem, f64::from(p.x), f64::from(p.y)));
    }
    let (l, a) = (u32::from(quadro.largura), u32::from(quadro.altura));
    // Mudar o tamanho apaga o canvas, mesmo que seja para o mesmo valor.
    if (tela.width(), tela.height()) != (l, a) {
        tela.set_width(l);
        tela.set_height(a);
    }
    let pincel: web_sys::CanvasRenderingContext2d =
        tela.get_context("2d")?.ok_or(JsValue::NULL)?.dyn_into()?;
    for (imagem, x, y) in imagens {
        pincel.draw_image_with_image_bitmap(&imagem, x, y)?;
        imagem.close();
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn sem_eventos_sem_visto_sem_botao_nao_pede() {
        let mut fila = Fila::default();
        assert_eq!(fila.proximo(0.0), None);
    }

    #[test]
    fn com_evento_pede() {
        let mut fila = Fila::default();
        fila.juntar(vec![Evento::Rolar { passos: 1 }]);
        let pedido = fila.proximo(0.0).expect("pedido");
        assert_eq!(pedido.eventos, vec![Evento::Rolar { passos: 1 }]);
        assert_eq!(pedido.visto, None);
    }

    #[test]
    fn visto_mudado_pede_sem_eventos() {
        let mut fila = Fila::default();
        fila.visto(7);
        let pedido = fila.proximo(0.0).expect("pedido");
        assert_eq!(pedido.visto, Some(7));
        assert!(pedido.eventos.is_empty());
    }

    #[test]
    fn visto_igual_ao_ultimo_nao_pede() {
        let mut fila = Fila::default();
        fila.visto(7);
        let _ = fila.proximo(0.0);
        fila.terminou();
        fila.visto(7);
        assert_eq!(fila.proximo(100.0), None);
    }

    #[test]
    fn no_ar_nao_pede() {
        let mut fila = Fila::default();
        fila.juntar(vec![Evento::Rolar { passos: 1 }]);
        let _ = fila.proximo(0.0);
        fila.juntar(vec![Evento::Rolar { passos: 2 }]);
        assert_eq!(fila.proximo(100.0), None);
    }

    #[test]
    fn menos_de_60ms_do_anterior_nao_pede() {
        let mut fila = Fila::default();
        fila.juntar(vec![Evento::Rolar { passos: 1 }]);
        let _ = fila.proximo(1000.0);
        fila.terminou();
        fila.juntar(vec![Evento::Rolar { passos: 2 }]);
        assert_eq!(fila.proximo(1059.0), None);
        assert!(fila.proximo(1060.0).is_some());
    }

    #[test]
    fn apos_terminou_pede_de_novo() {
        let mut fila = Fila::default();
        fila.juntar(vec![Evento::Rolar { passos: 1 }]);
        let _ = fila.proximo(0.0);
        fila.terminou();
        fila.juntar(vec![Evento::Rolar { passos: 2 }]);
        let pedido = fila.proximo(200.0).expect("pedido");
        assert_eq!(pedido.eventos, vec![Evento::Rolar { passos: 2 }]);
    }

    #[test]
    fn mover_substitui_mover_anterior() {
        let mut fila = Fila::default();
        fila.juntar(vec![
            Evento::Mover { x: 1.0, y: 1.0 },
            Evento::Mover { x: 2.0, y: 2.0 },
        ]);
        let pedido = fila.proximo(0.0).expect("pedido");
        assert_eq!(pedido.eventos, vec![Evento::Mover { x: 2.0, y: 2.0 }]);
    }

    #[test]
    fn mover_nao_substitui_quando_ha_outro_no_meio() {
        let mut fila = Fila::default();
        fila.juntar(vec![
            Evento::Mover { x: 1.0, y: 1.0 },
            Evento::Rolar { passos: 1 },
            Evento::Mover { x: 2.0, y: 2.0 },
        ]);
        let pedido = fila.proximo(0.0).expect("pedido");
        assert_eq!(
            pedido.eventos,
            vec![
                Evento::Mover { x: 1.0, y: 1.0 },
                Evento::Rolar { passos: 1 },
                Evento::Mover { x: 2.0, y: 2.0 },
            ]
        );
    }

    #[test]
    fn no_maximo_32_eventos() {
        let mut fila = Fila::default();
        fila.juntar((0..40).map(|i| Evento::Rolar { passos: i }).collect());
        let pedido = fila.proximo(0.0).expect("pedido");
        assert_eq!(pedido.eventos.len(), MAX_EVENTOS);
        assert_eq!(pedido.eventos[0], Evento::Rolar { passos: 0 });
        assert_eq!(pedido.eventos[31], Evento::Rolar { passos: 31 });
    }

    #[test]
    fn botao_apertado_pede_vazio_apos_2000ms() {
        let mut fila = Fila::default();
        fila.juntar(vec![Evento::Botao {
            botao: "esquerdo",
            apertado: true,
        }]);
        let _ = fila.proximo(0.0);
        fila.terminou();
        assert_eq!(fila.proximo(1999.0), None);
        let pedido = fila.proximo(2000.0).expect("pedido");
        assert!(pedido.eventos.is_empty());
    }

    #[test]
    fn botao_soltado_nao_pede_vazio() {
        let mut fila = Fila::default();
        fila.juntar(vec![Evento::Botao {
            botao: "esquerdo",
            apertado: true,
        }]);
        let _ = fila.proximo(0.0);
        fila.terminou();
        fila.juntar(vec![Evento::Botao {
            botao: "esquerdo",
            apertado: false,
        }]);
        let _ = fila.proximo(100.0);
        fila.terminou();
        assert_eq!(fila.proximo(2100.0), None);
    }

    #[test]
    fn nao_repete_depois_de_falha() {
        let mut fila = Fila::default();
        fila.juntar(vec![Evento::Rolar { passos: 1 }]);
        let _ = fila.proximo(0.0);
        fila.terminou();
        assert_eq!(fila.proximo(100.0), None);
    }
}
