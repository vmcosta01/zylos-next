//! A tela do PC dentro do app do celular (F95): ver, e mexer com o dedo.
//!
//! A rede e a fila ficam em [`crate::pc_ligacao`], os gestos em [`crate::gestos_pc`].

use std::cell::Cell;
use std::time::Duration;

use leptos::html::{Canvas, Div, Textarea};
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::Deserialize;
use serde_json::json;
use wasm_bindgen::JsCast;
use zylos_tela::mensagem::Mensagem;

use crate::gateway_http::{get_json, post_json_http};
use crate::gestos_pc::{Camera, Evento, Gestos, Ponto};
use crate::pc_ligacao::{desenhar, ler_quadros, Fila, FimDoStream};
use crate::pc_video::{sabe_abrir, Filme};

const RELOGIO: Duration = Duration::from_millis(30);
/// Com o app escondido por mais que isto, a sessão fecha.
const ESCONDIDO: f64 = 30_000.0;
const TEXTO_POR_EVENTO: usize = 500;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
struct Permitido {
    permissao: String,
    #[serde(default)]
    ocupada: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
struct TelaAberta {
    sessao: String,
    modo: String,
    segundos: u64,
}

#[derive(Deserialize)]
struct Situacao {
    modo: String,
    segundos: u64,
}

#[component]
pub fn PcTela() -> impl IntoView {
    let permitido = RwSignal::new(None::<Permitido>);
    let aviso = RwSignal::new(None::<String>);
    let aberta = RwSignal::new(None::<TelaAberta>);
    let abrindo = RwSignal::new(false);

    let ler = move || {
        spawn_local(async move {
            match get_json::<Permitido>("/api/v1/celular/tela").await {
                Ok(p) => drop(permitido.try_set(Some(p))),
                Err(e) => drop(aviso.try_set(Some(e))),
            }
        });
    };
    ler();

    let abrir = Callback::new(move |modo: &'static str| {
        if abrindo.get_untracked() {
            return;
        }
        abrindo.set(true);
        aviso.set(None);
        spawn_local(async move {
            if crate::nativo::pedir_confirmacao().await {
                let r = crate::nativo::invocar("tela_abrir", json!({ "modo": modo })).await;
                match r {
                    Ok(t) => drop(aberta.try_set(Some(t))),
                    Err(e) => drop(aviso.try_set(Some(e))),
                }
            }
            abrindo.try_set(false);
        });
    });
    let ao_fechar = Callback::new(move |frase: Option<String>| {
        aberta.set(None);
        aviso.set(frase);
        ler();
    });

    view! {
        <section class="cel-controle">
            <h3>{crate::t!("Tela do PC", "PC screen")}</h3>
            {move || aviso.get().map(|a| view! { <p class="cel-erro" role="alert">{a}</p> })}
            {move || permitido.get().map(|p| view! { <Entrada p abrindo abrir reler=ler /> })}
            {move || aberta.get().map(|tela| view! { <TelaCheia tela ao_fechar /> })}
        </section>
    }
}

/// O que aparece com a tela fechada.
#[component]
fn Entrada(
    p: Permitido,
    abrindo: RwSignal<bool>,
    abrir: Callback<&'static str>,
    reler: impl Fn() + Copy + 'static,
) -> impl IntoView {
    let botao = move |modo: &'static str, classe: &'static str, texto: &'static str| {
        view! {
            <button class=classe disabled=move || abrindo.get() on:click=move |_| abrir.run(modo)>
                {texto}
            </button>
        }
    };
    if p.permissao == "nenhuma" {
        return view! {
            <p>{crate::t!(
                "Para ver a tela do PC aqui, libere este celular no PC, em Celular.",
                "To see the PC screen here, allow this phone on the PC, under Phone."
            )}</p>
            <button class="btn" on:click=move |_| reler()>
                {crate::t!("Já liberei", "I allowed it")}
            </button>
        }
        .into_any();
    }
    if p.ocupada {
        return view! {
            <p>{crate::t!(
                "Outro celular está com a tela do PC.",
                "Another phone is using the PC screen."
            )}</p>
            <button class="btn" on:click=move |_| reler()>
                {crate::t!("Tentar de novo", "Try again")}
            </button>
        }
        .into_any();
    }
    view! {
        {(p.permissao == "mexer").then(|| botao(
            "mexer",
            "btn btn-primary cel-grande",
            crate::t!("Ver e mexer no PC", "View and use the PC"),
        ))}
        {botao("ver", "btn cel-grande", crate::t!("Só ver a tela do PC", "Only view the PC screen"))}
    }
    .into_any()
}

/// Estado da sessão aberta, partilhado entre as peças da tela cheia.
#[derive(Clone, Copy)]
struct Sessao {
    id: StoredValue<String>,
    mexer: RwSignal<bool>,
    falta: RwSignal<u64>,
    sem_imagem: RwSignal<bool>,
    aviso: RwSignal<Option<&'static str>>,
    camera: RwSignal<Camera>,
    cursor: RwSignal<(f64, f64)>,
    area: RwSignal<(f64, f64)>,
    imagem: RwSignal<(f64, f64)>,
    gestos: StoredValue<Gestos>,
    fila: StoredValue<Fila>,
    fim_ms: StoredValue<f64>,
    acabou: StoredValue<bool>,
    ao_fechar: Callback<Option<String>>,
}

impl Sessao {
    fn nova(tela: TelaAberta, ao_fechar: Callback<Option<String>>) -> Self {
        let gestos = Gestos::novo();
        let s = Self {
            id: StoredValue::new(tela.sessao),
            mexer: RwSignal::new(tela.modo == "mexer"),
            falta: RwSignal::new(tela.segundos),
            sem_imagem: RwSignal::new(false),
            aviso: RwSignal::new(None),
            camera: RwSignal::new(*gestos.camera()),
            cursor: RwSignal::new(gestos.cursor()),
            area: RwSignal::new((0.0, 0.0)),
            imagem: RwSignal::new((0.0, 0.0)),
            gestos: StoredValue::new(gestos),
            fila: StoredValue::new(Fila::default()),
            fim_ms: StoredValue::new(agora() + tela.segundos as f64 * 1000.0),
            acabou: StoredValue::new(false),
            ao_fechar,
        };
        s.gestos.update_value(|g| g.so_ver = tela.modo != "mexer");
        s
    }

    /// `false` depois de fechada: os laços param e o que chega é ignorado.
    fn viva(self) -> bool {
        self.acabou.try_get_value() == Some(false)
    }

    fn acabar(self, frase: Option<String>) {
        if self.viva() {
            self.acabou.set_value(true);
            self.ao_fechar.run(frase);
        }
    }

    fn mandar(self, eventos: Vec<Evento>) {
        if self.viva() && self.mexer.get_untracked() {
            self.fila.update_value(|f| f.juntar(eventos));
        }
    }

    /// O PC contou em que modo está e quanto falta.
    fn situar(self, modo: &str, segundos: u64) {
        if !self.viva() {
            return;
        }
        self.fim_ms.set_value(agora() + segundos as f64 * 1000.0);
        if self.mexer.get_untracked() && modo == "ver" {
            self.mexer.set(false);
            self.gestos.update_value(|g| {
                g.cancelou();
                g.so_ver = true;
            });
            self.fila.update_value(Fila::esvaziar);
            self.avisar(crate::t!(
                "Alguém mexeu no mouse do PC. Agora este celular só vê a tela.",
                "Someone moved the PC mouse. This phone can now only view the screen."
            ));
        }
    }

    fn avisar(self, frase: &'static str) {
        if self.viva() {
            self.aviso.set(Some(frase));
        }
    }

    /// O quadro `numero` está na tela: confirma ao PC e ajusta o tamanho, se mudou.
    fn desenhado(self, numero: u32, largura: u16, altura: u16) {
        if !self.viva() {
            return;
        }
        let tamanho = (f64::from(largura), f64::from(altura));
        if self.imagem.get_untracked() != tamanho {
            self.imagem.set(tamanho);
            self.medir();
        }
        self.fila.update_value(|f| f.visto(numero));
    }

    fn medir(self) {
        let (area, imagem) = (self.area.get_untracked(), self.imagem.get_untracked());
        self.gestos.update_value(|g| g.tamanho(area, imagem));
    }

    /// Escala e canto da imagem dentro da área.
    fn encaixe(self) -> (f64, f64, f64) {
        encaixe(self.area.get(), self.imagem.get(), self.camera.get())
    }
}

fn encaixe(area: (f64, f64), imagem: (f64, f64), c: Camera) -> (f64, f64, f64) {
    if imagem.0 <= 0.0 || imagem.1 <= 0.0 {
        return (0.0, 0.0, 0.0);
    }
    let escala = (area.0 / imagem.0).min(area.1 / imagem.1) * c.zoom;
    (
        escala,
        (area.0 - imagem.0 * escala) / 2.0 + c.dx,
        (area.1 - imagem.1 * escala) / 2.0 + c.dy,
    )
}

fn agora() -> f64 {
    web_sys::window()
        .and_then(|w| w.performance())
        .map_or(0.0, |p| p.now())
}

fn escondido() -> bool {
    web_sys::window()
        .and_then(|w| w.document())
        .is_some_and(|d| d.visibility_state() == web_sys::VisibilityState::Hidden)
}

/// Frase para o motivo que veio do PC.
fn frase_do_fim(motivo: &str) -> String {
    match motivo {
        "prazo" => crate::t!(
            "O tempo da tela do PC acabou.",
            "The PC screen time is over."
        ),
        "parada no PC" => crate::t!(
            "Pararam a tela do PC no próprio PC.",
            "The PC screen was stopped on the PC."
        ),
        _ => crate::t!("A tela do PC foi fechada.", "The PC screen was closed."),
    }
    .into()
}

/// O que o stream guarda entre uma mensagem e outra.
#[derive(Default)]
struct Leitura {
    chegou: Cell<bool>,
    filme: Cell<Option<Filme>>,
    /// O celular não deu conta do vídeo: o resto da sessão vai em JPEG.
    sem_video: Cell<bool>,
}

/// `false` larga este stream, para abrir outro sem vídeo.
async fn tratar(s: Sessao, canvas: NodeRef<Canvas>, l: &Leitura, m: Mensagem) -> bool {
    if !s.viva() {
        return true;
    }
    match m {
        Mensagem::Quadro { numero, quadro } => {
            let Some(tela) = canvas.try_get_untracked().flatten() else {
                return true;
            };
            // Um pedaço estragado não pode parar a confirmação, senão o PC para de mandar.
            let _ = desenhar(&tela, &quadro).await;
            s.desenhado(numero, quadro.largura, quadro.altura);
            l.chegou.set(true);
        }
        Mensagem::Video {
            numero,
            largura,
            altura,
            chave,
            h264,
        } => {
            let Some(tela) = canvas.try_get_untracked().flatten() else {
                return true;
            };
            let filme = l.filme.take().map_or_else(|| Filme::novo(tela), Ok);
            let mostrado = match filme {
                Ok(mut f) => f.mostrar(numero, chave, &h264).await.map(|()| f),
                Err(e) => Err(e),
            };
            let Ok(f) = mostrado else {
                l.sem_video.set(true);
                return false;
            };
            l.filme.set(Some(f));
            s.desenhado(numero, largura, altura);
            l.chegou.set(true);
        }
        Mensagem::Cursor { x, y } => s.gestos.update_value(|g| {
            g.definir_cursor(f64::from(x) / 65535.0, f64::from(y) / 65535.0);
        }),
        Mensagem::Estado(v) => {
            if let Some(motivo) = v["fim"].as_str() {
                s.acabar(Some(frase_do_fim(motivo)));
                return true;
            }
            let sem_imagem = v["sem_imagem"].as_bool().unwrap_or(false);
            if s.sem_imagem.get_untracked() != sem_imagem {
                s.sem_imagem.set(sem_imagem);
            }
            if let (Some(modo), Some(segundos)) = (v["modo"].as_str(), v["segundos"].as_u64()) {
                s.situar(modo, segundos);
            }
        }
        Mensagem::Vazia | Mensagem::Outra(_) => {}
    }
    true
}

async fn acompanhar(s: Sessao, canvas: NodeRef<Canvas>, sinal: web_sys::AbortSignal) {
    let id = s.id.get_value();
    let l = Leitura::default();
    l.sem_video.set(!sabe_abrir().await);
    let mut quedas = 0_u32;
    while s.viva() {
        let fim = ler_quadros(&id, !l.sem_video.get(), &sinal, |m| {
            tratar(s, canvas, &l, m)
        })
        .await;
        // Cada stream começa um vídeo novo.
        l.filme.set(None);
        match fim {
            FimDoStream::Acabou => s.acabar(Some(frase_do_fim(""))),
            FimDoStream::Recusado(status) => s.acabar(Some(crate::tf!(
                "O PC não abriu a tela (erro {status}).",
                "The PC did not open the screen (error {status})."
            ))),
            FimDoStream::Caiu => {
                if l.chegou.take() {
                    quedas = 0;
                }
                if quedas == 3 {
                    s.acabar(Some(
                        crate::t!(
                            "A ligação com o PC caiu. Abra a tela de novo.",
                            "The connection to the PC dropped. Open the screen again."
                        )
                        .into(),
                    ));
                }
                gloo_timers::future::sleep(Duration::from_secs(1 << quedas)).await;
                quedas += 1;
            }
        }
    }
}

/// Toque longo, envio, contagem do tempo e tamanho da área.
async fn relogio(s: Sessao, area: NodeRef<Div>) {
    let mut escondido_desde = None;
    while s.viva() {
        let ms = agora();
        if escondido() {
            if ms - *escondido_desde.get_or_insert(ms) > ESCONDIDO {
                s.acabar(None);
                return;
            }
        } else {
            escondido_desde = None;
        }
        if let Some(d) = area.get_untracked() {
            let tamanho = (f64::from(d.client_width()), f64::from(d.client_height()));
            if s.area.get_untracked() != tamanho {
                s.area.set(tamanho);
                s.medir();
            }
        }
        let eventos = s.gestos.try_update_value(|g| g.passou(ms));
        s.mandar(eventos.unwrap_or_default());
        publicar(s);
        let falta = ((s.fim_ms.get_value() - ms) / 1000.0).max(0.0).ceil() as u64;
        if s.falta.get_untracked() != falta {
            s.falta.set(falta);
        }
        if let Some(pedido) = s.fila.try_update_value(|f| f.proximo(ms)).flatten() {
            spawn_local(enviar(s, pedido));
        }
        gloo_timers::future::sleep(RELOGIO).await;
    }
}

/// Copia a câmera e o cursor dos gestos para a tela, só quando mudaram.
fn publicar(s: Sessao) {
    let (camera, cursor) = s.gestos.with_value(|g| (*g.camera(), g.cursor()));
    if s.camera.get_untracked() != camera {
        s.camera.set(camera);
    }
    if s.cursor.get_untracked() != cursor {
        s.cursor.set(cursor);
    }
}

async fn enviar(s: Sessao, pedido: crate::pc_ligacao::Pedido) {
    let corpo = json!({
        "sessao": s.id.get_value(),
        "visto": pedido.visto,
        "eventos": pedido.eventos,
    });
    let r = post_json_http::<_, Situacao>("/api/v1/celular/tela/acoes", &corpo).await;
    if !s.viva() {
        return;
    }
    s.fila.update_value(Fila::terminou);
    match r {
        Ok(agora) => s.situar(&agora.modo, agora.segundos),
        Err(e) if e.status == Some(410) => s.acabar(Some(frase_do_fim(""))),
        // Uma falha solta só perde aqueles gestos; se a rede caiu, o stream avisa.
        Err(_) => {}
    }
}

#[component]
fn TelaCheia(tela: TelaAberta, ao_fechar: Callback<Option<String>>) -> impl IntoView {
    let sessao = tela.sessao.clone();
    let s = Sessao::nova(tela, ao_fechar);
    let canvas = NodeRef::<Canvas>::new();
    let area = NodeRef::<Div>::new();
    let digitando = RwSignal::new(false);
    let atalhos = RwSignal::new(false);

    let corte = StoredValue::new_local(web_sys::AbortController::new().ok());
    if let Some(c) = corte.get_value() {
        spawn_local(acompanhar(s, canvas, c.signal()));
    }
    spawn_local(relogio(s, area));
    on_cleanup(move || {
        if let Some(c) = corte.try_get_value().flatten() {
            c.abort();
        }
        spawn_local(async move {
            let corpo = json!({ "sessao": sessao });
            let _ =
                post_json_http::<_, serde_json::Value>("/api/v1/celular/tela/fechar", &corpo).await;
        });
    });

    view! {
        <div class="pc-tela" role="dialog" aria-modal="true" aria-label=crate::t!("Tela do PC", "PC screen")>
            <Area s area canvas />
            <Avisos s />
            {move || (s.mexer.get() && atalhos.get()).then(|| view! { <Atalhos s /> })}
            {move || (s.mexer.get() && digitando.get()).then(|| view! { <Teclado s /> })}
            <Barra s digitando atalhos />
        </div>
    }
}

#[component]
fn Avisos(s: Sessao) -> impl IntoView {
    let texto = move || {
        if s.sem_imagem.get() {
            Some(crate::t!(
                "O PC está sem imagem agora. Ele pode estar bloqueado.",
                "The PC has no image right now. It may be locked."
            ))
        } else if s.imagem.get().0 <= 0.0 {
            Some(crate::t!("Abrindo a tela do PC…", "Opening the PC screen…"))
        } else {
            s.aviso.get()
        }
    };
    view! { {move || texto().map(|t| view! { <p class="pc-aviso" role="status">{t}</p> })} }
}

/// A imagem do PC e os dedos.
#[component]
fn Area(s: Sessao, area: NodeRef<Div>, canvas: NodeRef<Canvas>) -> impl IntoView {
    let tocar = move |ev: web_sys::TouchEvent, f: fn(&mut Gestos, &[Ponto], f64) -> Vec<Evento>| {
        ev.prevent_default();
        let Some(d) = area.get_untracked() else {
            return;
        };
        let pontos = pontos(&ev, &d.get_bounding_client_rect());
        let eventos = s.gestos.try_update_value(|g| f(g, &pontos, agora()));
        s.mandar(eventos.unwrap_or_default());
        publicar(s);
    };
    let imagem = move || {
        let (escala, x, y) = s.encaixe();
        format!("transform: translate({x}px, {y}px) scale({escala})")
    };
    let cursor = move || {
        let (escala, x, y) = s.encaixe();
        let ((l, a), (cx, cy)) = (s.imagem.get(), s.cursor.get());
        format!(
            "transform: translate({}px, {}px)",
            x + cx * l * escala,
            y + cy * a * escala
        )
    };
    view! {
        <div class="pc-area" node_ref=area
            on:touchstart=move |ev| tocar(ev, Gestos::desceu)
            on:touchmove=move |ev| tocar(ev, Gestos::moveu)
            on:touchend=move |ev| tocar(ev, Gestos::subiu)
            on:touchcancel=move |ev| tocar(ev, |g, _, _| g.cancelou())
        >
            <canvas node_ref=canvas width="0" height="0" style=imagem></canvas>
            <span class="pc-cursor" aria-hidden="true" style=cursor></span>
        </div>
    }
}

/// Os dedos que estão na tela, relativos à área.
fn pontos(ev: &web_sys::TouchEvent, area: &web_sys::DomRect) -> Vec<Ponto> {
    let toques = ev.touches();
    (0..toques.length())
        .filter_map(|i| toques.item(i))
        .map(|t| Ponto {
            id: t.identifier(),
            x: f64::from(t.client_x()) - area.left(),
            y: f64::from(t.client_y()) - area.top(),
        })
        .collect()
}

#[component]
fn Barra(s: Sessao, digitando: RwSignal<bool>, atalhos: RwSignal<bool>) -> impl IntoView {
    let direto = RwSignal::new(false);
    Effect::new(move |_| {
        let touchpad = !direto.get();
        s.gestos.update_value(|g| g.modo_touchpad = touchpad);
    });
    let chave = |ligado: RwSignal<bool>, texto: &'static str| {
        view! {
            <button class="btn" aria-pressed=move || ligado.get().to_string()
                on:click=move |_| ligado.update(|v| *v = !*v)>{texto}</button>
        }
    };
    view! {
        <div class="pc-barra">
            {move || s.mexer.get().then(|| view! {
                {chave(digitando, crate::t!("Teclado", "Keyboard"))}
                {chave(atalhos, crate::t!("Atalhos", "Shortcuts"))}
                {chave(direto, crate::t!("Toque direto", "Direct touch"))}
            })}
            <span class="pc-tempo">{move || frase_do_tempo(s.falta.get())}</span>
            <button class="btn cel-parar" on:click=move |_| s.acabar(None)>
                {crate::t!("Fechar", "Close")}
            </button>
        </div>
    }
}

fn frase_do_tempo(segundos: u64) -> String {
    if segundos >= 60 {
        format!("{} min", segundos.div_ceil(60))
    } else {
        format!("{segundos} s")
    }
}

fn tecla(nome: &str) -> Vec<Evento> {
    [true, false]
        .map(|apertada| Evento::Tecla {
            tecla: nome.into(),
            apertada,
        })
        .into()
}

#[derive(Deserialize)]
struct Copiado {
    texto: String,
}

/// O WebView do Android recusa `clipboard.writeText`; nele, só a cópia de um
/// campo selecionado funciona.
async fn copiar_no_celular(texto: &str) -> bool {
    let Some(janela) = web_sys::window() else {
        return false;
    };
    let promessa = janela.navigator().clipboard().write_text(texto);
    if wasm_bindgen_futures::JsFuture::from(promessa).await.is_ok() {
        return true;
    }
    let documento = janela.document();
    documento.is_some_and(|d| copiar_por_campo(&d, texto).unwrap_or(false))
}

fn copiar_por_campo(
    documento: &web_sys::Document,
    texto: &str,
) -> Result<bool, wasm_bindgen::JsValue> {
    let campo: web_sys::HtmlTextAreaElement =
        documento.create_element("textarea")?.unchecked_into();
    campo.set_value(texto);
    // Só leitura, para o teclado do celular não abrir.
    campo.set_read_only(true);
    campo.set_attribute("style", "position:fixed;top:0;left:0;opacity:0")?;
    let corpo = documento.body().ok_or("página sem corpo")?;
    corpo.append_child(&campo)?;
    campo.select();
    let copiou = documento
        .unchecked_ref::<web_sys::HtmlDocument>()
        .exec_command("copy");
    campo.remove();
    copiou
}

/// O texto copiado no PC vai para a área de transferência do celular.
async fn copiar_do_pc(s: Sessao) {
    let id = crate::auth::url_encode(&s.id.get_value());
    let rota = format!("/api/v1/celular/tela/copiado?sessao={id}");
    let frase = match crate::gateway_http::get_json_detalhado_http::<Copiado>(&rota).await {
        Err(e) if e.status == Some(413) => crate::t!(
            "O texto copiado no PC é grande demais para o celular. Copie um trecho menor.",
            "The text copied on the PC is too long for the phone. Copy a shorter part."
        ),
        Err(e) => {
            web_sys::console::warn_1(&format!("copiado: {}", String::from(e)).into());
            crate::t!(
                "O PC não entregou o texto copiado.",
                "The PC did not hand over the copied text."
            )
        }
        Ok(c) if c.texto.is_empty() => crate::t!(
            "Não há texto copiado no PC.",
            "There is no copied text on the PC."
        ),
        Ok(c) => {
            if copiar_no_celular(&c.texto).await {
                crate::t!(
                    "O texto do PC foi copiado para o celular.",
                    "The PC text was copied to the phone."
                )
            } else {
                crate::t!(
                    "O celular não deixou copiar o texto.",
                    "The phone did not allow copying the text."
                )
            }
        }
    };
    s.avisar(frase);
}

/// Um texto grande é colado de uma vez, em vez de digitado letra por letra.
async fn colar_no_pc(s: Sessao, texto: String) {
    let corpo = json!({ "sessao": s.id.get_value(), "texto": texto });
    let r = post_json_http::<_, serde_json::Value>("/api/v1/celular/tela/copiado", &corpo).await;
    if r.is_ok() {
        s.mandar(vec![Evento::Atalho { nome: "colar" }]);
    } else {
        s.avisar(crate::t!(
            "O texto não chegou ao PC. Ele pode ser grande demais.",
            "The text did not reach the PC. It may be too long."
        ));
    }
}

#[component]
fn Atalhos(s: Sessao) -> impl IntoView {
    let atalhos = [
        ("copiar", crate::t!("Copiar", "Copy")),
        ("colar", crate::t!("Colar", "Paste")),
        ("recortar", crate::t!("Recortar", "Cut")),
        ("desfazer", crate::t!("Desfazer", "Undo")),
        ("salvar", crate::t!("Salvar", "Save")),
        (
            "selecionar_tudo",
            crate::t!("Selecionar tudo", "Select all"),
        ),
        ("trocar_janela", crate::t!("Trocar janela", "Switch window")),
        ("inicio", crate::t!("Menu Iniciar", "Start menu")),
    ];
    let teclas = [
        ("Escape", "Esc"),
        ("Tab", "Tab"),
        ("Enter", "Enter"),
        ("Backspace", crate::t!("Apagar", "Backspace")),
        ("Delete", "Del"),
        ("ArrowLeft", "←"),
        ("ArrowUp", "↑"),
        ("ArrowDown", "↓"),
        ("ArrowRight", "→"),
    ];
    view! {
        <div class="pc-atalhos">
            <button class="btn" on:click=move |_| spawn_local(copiar_do_pc(s))>
                {crate::t!("Trazer texto copiado", "Get copied text")}
            </button>
            {atalhos.map(|(nome, texto)| view! {
                <button class="btn" on:click=move |_| s.mandar(vec![Evento::Atalho { nome }])>{texto}</button>
            }).collect_view()}
            {teclas.map(|(nome, texto)| view! {
                <button class="btn" on:click=move |_| s.mandar(tecla(nome))>{texto}</button>
            }).collect_view()}
        </div>
    }
}

/// O texto digitado vira `Texto`, e cada quebra de linha vira Enter.
fn eventos_do_texto(texto: &str) -> Vec<Evento> {
    let mut saida = Vec::new();
    for (i, linha) in texto.split('\n').enumerate() {
        if i > 0 {
            saida.extend(tecla("Enter"));
        }
        let limpa: Vec<char> = linha.chars().filter(|c| !c.is_control()).collect();
        saida.extend(limpa.chunks(TEXTO_POR_EVENTO).map(|parte| Evento::Texto {
            texto: parte.iter().collect(),
        }));
    }
    saida
}

#[component]
fn Teclado(s: Sessao) -> impl IntoView {
    let campo = NodeRef::<Textarea>::new();
    Effect::new(move |_| {
        if let Some(c) = campo.get() {
            let _ = c.focus();
        }
    });
    let mandar = move || {
        if let Some(c) = campo.get_untracked() {
            let texto = c.value();
            c.set_value("");
            if texto.chars().count() > TEXTO_POR_EVENTO {
                spawn_local(colar_no_pc(s, texto));
            } else {
                s.mandar(eventos_do_texto(&texto));
            }
        }
    };
    view! {
        <label class="pc-teclado">
            {crate::t!("O que você digita aqui vai para o PC", "What you type here goes to the PC")}
            <textarea node_ref=campo rows="1" autocomplete="off" autocapitalize="off"
                // No meio de uma palavra o teclado do Android ainda pode trocá-la.
                on:input=move |ev: web_sys::Event| {
                    let compondo = ev.dyn_ref::<web_sys::InputEvent>().is_some_and(|e| e.is_composing());
                    if !compondo {
                        mandar();
                    }
                }
                on:compositionend=move |_| mandar()
                on:keydown=move |ev: web_sys::KeyboardEvent| {
                    if ev.key() == "Backspace" && campo.get_untracked().is_some_and(|c| c.value().is_empty()) {
                        s.mandar(tecla("Backspace"));
                    }
                }
            ></textarea>
        </label>
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn encaixe_centra_amplia_e_desloca() {
        let c = |zoom, dx| Camera { zoom, dx, dy: 0.0 };
        let (area, imagem) = ((400.0, 800.0), (1600.0, 900.0));
        assert_eq!(encaixe(area, imagem, c(1.0, 0.0)), (0.25, 0.0, 287.5));
        assert_eq!(encaixe(area, imagem, c(2.0, 30.0)), (0.5, -170.0, 175.0));
        assert_eq!(encaixe(area, (0.0, 0.0), c(1.0, 0.0)).0, 0.0);
    }

    #[test]
    fn texto_vira_texto_e_enter_sem_caractere_de_controle() {
        let mut esperado = vec![Evento::Texto {
            texto: "ação".into(),
        }];
        esperado.extend(tecla("Enter"));
        esperado.push(Evento::Texto { texto: "b".into() });
        assert_eq!(eventos_do_texto("ação\nb\u{7}"), esperado);
        assert!(eventos_do_texto("").is_empty());
        assert_eq!(eventos_do_texto(&"a".repeat(501)).len(), 2);
    }

    #[test]
    fn tempo_em_minutos_e_no_fim_em_segundos() {
        assert_eq!(frase_do_tempo(900), "15 min");
        assert_eq!(frase_do_tempo(61), "2 min");
        assert_eq!(frase_do_tempo(59), "59 s");
    }
}
