//! Ponte entre o cockpit e o app desktop (F19).
//!
//! No desktop, o Tauri injeta `window.__ZYLOS__ = { gateway, token, desktop: true, versao }`
//! antes do cockpit carregar e expõe `window.__TAURI__.core.invoke` para os comandos do app
//! (`apps/zylos-desktop/src-tauri/src/comandos.rs`). No navegador nada disso existe e tudo
//! aqui cai para o comportamento normal: `injetado` devolve `None` e `PartidaDesktop`
//! só mostra o cockpit.

use leptos::prelude::*;
use serde::de::DeserializeOwned;
use serde::Deserialize;

/// O que o desktop injeta em `window.__ZYLOS__`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Injetado {
    pub gateway: Option<String>,
    pub token: Option<String>,
    #[serde(default)]
    pub desktop: bool,
    /// O app do celular (29.E3).
    #[serde(default)]
    pub celular: bool,
    /// O PC pareado com o celular ([`marcar_pc`]).
    #[serde(default)]
    pub pc: Option<String>,
    pub versao: Option<String>,
}

/// `window.__ZYLOS__`, se o cockpit está dentro do desktop.
#[cfg(target_arch = "wasm32")]
pub fn injetado() -> Option<Injetado> {
    let w = web_sys::window()?;
    let v = js_sys::Reflect::get(&w, &"__ZYLOS__".into()).ok()?;
    if v.is_undefined() || v.is_null() {
        return None;
    }
    let txt = js_sys::JSON::stringify(&v).ok()?.as_string()?;
    serde_json::from_str(&txt).ok()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn injetado() -> Option<Injetado> {
    None
}

/// `true` quando o cockpit roda dentro do app desktop.
pub fn no_desktop() -> bool {
    injetado().is_some_and(|i| i.desktop)
}

/// `true` quando o cockpit roda dentro do app do celular.
pub fn no_celular() -> bool {
    injetado().is_some_and(|i| i.celular)
}

/// Guarda em `window.__ZYLOS__` com qual PC o celular está pareado: os módulos principal e
/// extras leem do mesmo lugar.
pub fn marcar_pc(pc: Option<&str>) {
    #[cfg(target_arch = "wasm32")]
    if let Some(w) = web_sys::window() {
        if let Ok(v) = js_sys::Reflect::get(&w, &"__ZYLOS__".into()) {
            let pc = pc.map_or(wasm_bindgen::JsValue::NULL, Into::into);
            let _ = js_sys::Reflect::set(&v, &"pc".into(), &pc);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = pc;
}

/// Chama um comando do desktop (`#[tauri::command]`) e lê a resposta como JSON.
#[cfg(target_arch = "wasm32")]
pub async fn invocar<T: DeserializeOwned>(
    comando: &str,
    argumentos: serde_json::Value,
) -> Result<T, String> {
    use wasm_bindgen::JsCast;
    let w = web_sys::window().ok_or("sem janela")?;
    let core = js_sys::Reflect::get(&w, &"__TAURI__".into())
        .and_then(|t| js_sys::Reflect::get(&t, &"core".into()))
        .map_err(|_| "fora do desktop".to_string())?;
    let invoke: js_sys::Function = js_sys::Reflect::get(&core, &"invoke".into())
        .ok()
        .and_then(|f| f.dyn_into().ok())
        .ok_or("fora do desktop")?;
    let args = js_sys::JSON::parse(&argumentos.to_string()).map_err(|_| "argumentos inválidos")?;
    let promessa: js_sys::Promise = invoke
        .call2(&core, &comando.into(), &args)
        .map_err(texto_do_erro)?
        .dyn_into()
        .map_err(|_| "o desktop não devolveu uma promessa".to_string())?;
    let r = wasm_bindgen_futures::JsFuture::from(promessa)
        .await
        .map_err(texto_do_erro)?;
    let txt = if r.is_undefined() {
        "null".to_string()
    } else {
        js_sys::JSON::stringify(&r)
            .ok()
            .and_then(|s| s.as_string())
            .unwrap_or_else(|| "null".into())
    };
    serde_json::from_str(&txt).map_err(|e| format!("resposta do desktop ilegível: {e}"))
}

#[cfg(target_arch = "wasm32")]
fn texto_do_erro(e: wasm_bindgen::JsValue) -> String {
    e.as_string()
        .or_else(|| js_sys::JSON::stringify(&e).ok().and_then(|s| s.as_string()))
        .unwrap_or_else(|| "erro do desktop".into())
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn invocar<T: DeserializeOwned>(
    _comando: &str,
    _argumentos: serde_json::Value,
) -> Result<T, String> {
    Err("fora do desktop".into())
}

/// `estado_gateway` do desktop (campos de `gateway::Situacao` + log).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Partida {
    pub fase: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub embutido: bool,
    pub mensagem: Option<String>,
    #[serde(default)]
    pub quedas_seguidas: u32,
    #[serde(default)]
    pub log_final: Vec<String>,
    #[serde(default)]
    pub pasta_logs: String,
}

/// O que a tela mostra enquanto o desktop sobe o gateway.
#[derive(Debug, Clone, PartialEq)]
pub enum Tela {
    Iniciando(Option<String>),
    Cockpit,
    Erro(Partida),
}

/// Decide a tela a partir do estado do gateway. Depois que o cockpit abriu uma vez, ele fica
/// (uma queda depois disso aparece no próprio cockpit como "desconectado" e o desktop reinicia).
pub fn tela(atual: &Tela, p: &Partida) -> Tela {
    if *atual == Tela::Cockpit {
        return Tela::Cockpit;
    }
    match p.fase.as_str() {
        "pronto" => Tela::Cockpit,
        "falhou" => Tela::Erro(p.clone()),
        "reiniciando" => Tela::Iniciando(p.mensagem.clone()),
        _ => Tela::Iniciando(None),
    }
}

/// Pedido do desktop para abrir algo (notificação, menu da bandeja ou link `zylos://`):
/// `(destino, id)`, com destino `aprovacoes`, `execucao`, `chat` (id = bot), `fluxo` ou
/// `instalar-persona`.
pub type PedidoAbrir = Option<(String, String)>;

thread_local! {
    static PEDIDO: std::cell::OnceCell<ArcRwSignal<PedidoAbrir>> = const { std::cell::OnceCell::new() };
}

/// Sinal global com o último pedido de abertura vindo do desktop. É `Arc` (não pertence a
/// nenhum dono reativo): criado dentro de um `Effect`, um `RwSignal` seria descartado quando o
/// efeito rodasse de novo.
pub fn pedido_abrir() -> ArcRwSignal<PedidoAbrir> {
    PEDIDO.with(|c| c.get_or_init(|| ArcRwSignal::new(None)).clone())
}

/// Nome do evento de janela com que um painel pede para abrir outra tela.
pub const EVENTO_ABRIR: &str = "zylos-abrir";

/// Pede ao app para abrir `destino` (ex.: `execucao` com o id, ou `chat-texto` com o texto).
///
/// Vai por um evento da janela, e não direto no sinal de [`pedido_abrir`]: os painéis do
/// módulo `extras` (outro wasm) têm a sua própria cópia do sinal, que o app não vê.
pub fn pedir_abertura(destino: &str, id: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        let detalhe = serde_json::json!({ "destino": destino, "execucao_id": id }).to_string();
        disparar(EVENTO_ABRIR, &detalhe);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        pedido_abrir().set(Some((destino.to_string(), id.to_string())));
    }
}

/// Devolve `true` se alguém atendeu, isto é, chamou `prevent_default`.
pub(crate) fn disparar(evento: &str, detalhe: &str) -> bool {
    let init = web_sys::CustomEventInit::new();
    init.set_cancelable(true);
    init.set_detail(&wasm_bindgen::JsValue::from_str(detalhe));
    if let (Some(w), Ok(ev)) = (
        web_sys::window(),
        web_sys::CustomEvent::new_with_event_init_dict(evento, &init),
    ) {
        return w.dispatch_event(&ev) == Ok(false);
    }
    false
}

fn detalhe_do_evento(ev: &web_sys::Event) -> Option<String> {
    use wasm_bindgen::JsCast;
    ev.dyn_ref::<web_sys::CustomEvent>()?.detail().as_string()
}

const EVENTO_CONFIRMAR: &str = "zylos-confirmar";
const EVENTO_CONFIRMADO: &str = "zylos-confirmado";

/// 29.E2: pede o PIN ou a biometria a quem mostra a folha ([`atender_confirmacoes`]).
/// Vai por eventos da janela porque a folha vive no `extras`, que é outro wasm. Sem ninguém
/// para mostrar a folha em 5 s (o `extras` não carregou), a resposta é não.
pub async fn pedir_confirmacao() -> bool {
    use std::{cell::Cell, rc::Rc};
    let id = uuid::Uuid::new_v4().to_string();
    let resposta = Rc::new(Cell::new(None));
    let ouvinte = window_event_listener_untyped(EVENTO_CONFIRMADO, {
        let (id, resposta) = (id.clone(), resposta.clone());
        move |ev| match detalhe_do_evento(&ev).as_deref().map(|d| d.split_once(' ')) {
            Some(Some((de, certo))) if de == id => resposta.set(Some(certo == "sim")),
            _ => {}
        }
    });
    let mut atendido = false;
    // A liberação do PIN dura pouco: não adianta esperar para sempre.
    for vez in 0..3000 {
        atendido = atendido || disparar(EVENTO_CONFIRMAR, &id);
        if resposta.get().is_some() || (!atendido && vez >= 50) {
            break;
        }
        gloo_timers::future::sleep(std::time::Duration::from_millis(100)).await;
    }
    ouvinte.remove();
    resposta.get().unwrap_or(false)
}

/// Responde aos [`pedir_confirmacao`] com o resultado de `confirmar`, enquanto o componente
/// que chamou existir.
pub fn atender_confirmacoes<F>(confirmar: impl Fn() -> F + 'static)
where
    F: std::future::Future<Output = bool> + 'static,
{
    let ouvinte = window_event_listener_untyped(EVENTO_CONFIRMAR, move |ev| {
        let Some(id) = detalhe_do_evento(&ev) else {
            return;
        };
        ev.prevent_default();
        let resposta = confirmar();
        leptos::task::spawn_local(async move {
            let certo = if resposta.await { "sim" } else { "nao" };
            disparar(EVENTO_CONFIRMADO, &format!("{id} {certo}"));
        });
    });
    on_cleanup(move || ouvinte.remove());
}

const EVENTO_VINCULO: &str = "zylos-vinculo";

/// Avisa o módulo principal de que o vínculo do celular pode ter mudado.
pub fn avisar_vinculo() {
    disparar(EVENTO_VINCULO, "");
}

/// Chama `ao_mudar` a cada [`avisar_vinculo`], enquanto o componente existir.
pub fn ouvir_vinculo(ao_mudar: impl Fn() + 'static) {
    let ouvinte = window_event_listener_untyped(EVENTO_VINCULO, move |_| ao_mudar());
    on_cleanup(move || ouvinte.remove());
}

/// Lê o evento `zylos:abrir` (`{ destino, execucao_id }`), aceitando só destinos conhecidos.
pub fn ler_pedido(v: &serde_json::Value) -> PedidoAbrir {
    let p = v.get("payload").unwrap_or(v);
    let destino = p["destino"].as_str()?;
    let id = p["execucao_id"].as_str().unwrap_or("");
    let precisa_id = matches!(
        destino,
        "chat" | "fluxo" | "sessao" | "instalar-persona" | "projeto"
    );
    // Os do menu da aplicação do macOS (19.B11) não levam id.
    let conhecido = precisa_id
        || matches!(
            destino,
            "aprovacoes" | "execucao" | "preferencias" | "nova-conversa" | "paleta" | "recarregar"
        );
    (conhecido && !(precisa_id && id.is_empty())).then(|| (destino.to_string(), id.to_string()))
}

/// Assina o evento `zylos:abrir` do desktop (só dentro do app).
fn ouvir_pedidos() {
    ouvir_tauri("zylos:abrir", |v| {
        if let Some(p) = ler_pedido(&v) {
            pedido_abrir().set(Some(p));
        }
    });
}

/// O que pediram para abrir antes de a página ouvir eventos.
async fn pegar_pedido() {
    let r: Result<Option<serde_json::Value>, String> =
        invocar("pedido_pendente", serde_json::json!({})).await;
    if let Some(p) = r.ok().flatten().and_then(|v| ler_pedido(&v)) {
        pedido_abrir().set(Some(p));
    }
}

/// 35.12: texto vindo do "Compartilhar" ou do assistente do Android vira rascunho no chat.
/// Nunca é enviado sozinho; o app entrega cada texto uma vez.
async fn pegar_rascunho() {
    let r: Result<serde_json::Value, String> =
        invocar("rascunho_pegar", serde_json::json!({})).await;
    if let Some(t) = r.ok().and_then(|v| v["texto"].as_str().map(str::to_string)) {
        pedido_abrir().set(Some(("chat-texto".into(), t)));
    }
}

/// No app do celular os eventos só dizem que há algo; o conteúdo vem do comando.
pub fn ouvir_celular() {
    fn ouvir<F: std::future::Future<Output = ()> + 'static>(evento: &str, pegar: fn() -> F) {
        ouvir_tauri(evento, move |_| leptos::task::spawn_local(pegar()));
        leptos::task::spawn_local(pegar());
    }
    ouvir("zylos:abrir", pegar_pedido);
    ouvir("rascunho", pegar_rascunho);
}

/// F95: bytes que já chegaram e o total do arquivo que o app está baixando do PC.
pub fn baixando() -> ArcRwSignal<Option<(u64, u64)>> {
    thread_local! {
        static BAIXANDO: std::cell::OnceCell<ArcRwSignal<Option<(u64, u64)>>> =
            const { std::cell::OnceCell::new() };
    }
    BAIXANDO.with(|c| {
        c.get_or_init(|| {
            let sinal = ArcRwSignal::new(None);
            let s = sinal.clone();
            ouvir_tauri("zylos:baixando", move |v| {
                let p = v.get("payload").unwrap_or(&v);
                if let (Some(feito), Some(total)) = (p["feito"].as_u64(), p["total"].as_u64()) {
                    s.set(Some((feito, total)));
                }
            });
            sinal
        })
        .clone()
    })
}

/// Chama `ao_chegar` a cada evento do Tauri com esse nome, enquanto a página viver.
fn ouvir_tauri(evento: &str, ao_chegar: impl Fn(serde_json::Value) + 'static) {
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (evento, ao_chegar);
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::prelude::*;
        use wasm_bindgen::JsCast;
        let Some(w) = web_sys::window() else { return };
        let listen = js_sys::Reflect::get(&w, &"__TAURI__".into())
            .and_then(|t| js_sys::Reflect::get(&t, &"event".into()))
            .and_then(|e| js_sys::Reflect::get(&e, &"listen".into()))
            .ok()
            .and_then(|f| f.dyn_into::<js_sys::Function>().ok());
        let Some(listen) = listen else { return };
        let cb = Closure::<dyn FnMut(JsValue)>::new(move |ev: JsValue| {
            let txt = js_sys::JSON::stringify(&ev)
                .ok()
                .and_then(|s| s.as_string())
                .unwrap_or_default();
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt) {
                ao_chegar(v);
            }
        });
        let _ = listen.call2(&JsValue::NULL, &evento.into(), cb.as_ref());
        // Vive enquanto a página viver.
        cb.forget();
    }
}

/// Atalhos do desktop que o cockpit trata: `Ctrl+Q` (ou `Cmd+Q`) sai de verdade.
pub fn atalho_sair(ctrl_ou_cmd: bool, tecla: &str) -> bool {
    ctrl_ou_cmd && tecla.eq_ignore_ascii_case("q")
}

/// Tira o esqueleto de carregamento do `index.html`.
pub fn tirar_splash() {
    #[cfg(target_arch = "wasm32")]
    if let Some(el) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id("app-splash"))
    {
        el.remove();
    }
}

/// Envolve o cockpit: no navegador mostra direto; no desktop espera o gateway ficar pronto,
/// mostrando "iniciando" ou a tela de erro de partida (F19.A7) com a causa, o fim do log e
/// os botões "Tentar de novo" e "Abrir pasta de logs".
#[component]
pub fn PartidaDesktop(children: ChildrenFn) -> impl IntoView {
    if !no_desktop() {
        return children().into_any();
    }

    let estado = RwSignal::new(Tela::Iniciando(None));
    let ocupado = RwSignal::new(false);
    // A janela de pergunta rápida não recebe pedidos de abertura nem o link da partida
    // (esses são da janela principal).
    let rapida = crate::components::pergunta_rapida::na_rapida();
    if !rapida {
        ouvir_pedidos();
    }

    let _atalhos = window_event_listener(leptos::ev::keydown, move |ev| {
        if atalho_sair(ev.ctrl_key() || ev.meta_key(), &ev.key()) {
            ev.prevent_default();
            leptos::task::spawn_local(async {
                let _: Result<(), String> = invocar("sair", serde_json::json!({})).await;
            });
        }
    });

    leptos::task::spawn_local(async move {
        loop {
            if let Ok(p) = invocar::<Partida>("estado_gateway", serde_json::json!({})).await {
                let nova = tela(&estado.get_untracked(), &p);
                if nova != estado.get_untracked() {
                    estado.set(nova);
                }
            }
            if estado.get_untracked() == Tela::Cockpit {
                if rapida {
                    break;
                }
                // Link `zylos://` que abriu o app antes de o cockpit existir.
                pegar_pedido().await;
                break;
            }
            gloo_timers::future::sleep(std::time::Duration::from_millis(400)).await;
        }
    });

    let tentar = move |_| {
        ocupado.set(true);
        estado.set(Tela::Iniciando(Some(
            crate::t!("tentando de novo…", "trying again…").into(),
        )));
        leptos::task::spawn_local(async move {
            let _: Result<(), String> = invocar("reiniciar_gateway", serde_json::json!({})).await;
            ocupado.set(false);
        });
    };
    let abrir_logs = move |_| {
        leptos::task::spawn_local(async {
            let _: Result<(), String> = invocar("abrir_pasta_logs", serde_json::json!({})).await;
        });
    };

    view! {
        {move || match estado.get() {
            Tela::Cockpit => children().into_any(),
            Tela::Iniciando(msg) => {
                tirar_splash();
                view! {
                    <main class="partida-desktop" role="status" aria-live="polite"
                        style="min-height:100vh;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:12px;background:var(--paper);color:var(--ink);font-family:'Geist',system-ui,sans-serif">
                        <h1 style="font-size:22px;font-weight:600">{crate::t!("Iniciando o Zylos…", "Starting Zylos…")}</h1>
                        <p style="color:var(--ink-2)">{crate::t!("Subindo o gateway neste computador.", "Starting the gateway on this computer.")}</p>
                        {msg.map(|m| view! { <p style="color:var(--ink-2);font-size:14px">{m}</p> })}
                    </main>
                }
                .into_any()
            }
            Tela::Erro(p) => {
                tirar_splash();
                let log = p.log_final.join("\n");
                view! {
                    <main class="partida-desktop erro-partida" role="alert"
                        style="min-height:100vh;max-width:900px;margin:0 auto;padding:32px 24px;display:flex;flex-direction:column;gap:16px;background:var(--paper);color:var(--ink);font-family:'Geist',system-ui,sans-serif">
                        <h1 style="font-size:22px;font-weight:600;color:var(--err)">{crate::t!("O gateway do Zylos não subiu", "The Zylos gateway did not start")}</h1>
                        <p data-teste="causa">{p.mensagem.clone().unwrap_or_else(|| "causa desconhecida".into())}</p>
                        <p style="color:var(--ink-2);font-size:14px">
                            {crate::t!("Causas comuns: outra cópia usando a porta, antivírus bloqueando o gateway, banco de dados corrompido. Os logs ficam em ", "Common causes: another copy using the port, antivirus blocking the gateway, corrupted database. Logs are in ")}
                            <code>{p.pasta_logs.clone()}</code>"."
                        </p>
                        <div style="display:flex;gap:8px;flex-wrap:wrap">
                            <button class="cta-retry" data-teste="tentar" on:click=tentar disabled=move || ocupado.get()
                                style="border:1px solid var(--ink);border-radius:6px;padding:10px 20px;background:var(--ink);color:var(--paper);cursor:pointer">
                                {crate::t!("Tentar de novo", "Try again")}
                            </button>
                            <button data-teste="logs" on:click=abrir_logs
                                style="border:1px solid var(--border);border-radius:6px;padding:10px 20px;background:var(--surface);color:var(--ink);cursor:pointer">
                                {crate::t!("Abrir pasta de logs", "Open logs folder")}
                            </button>
                        </div>
                        <details open>
                            <summary>{crate::t!("Fim do log do gateway", "End of the gateway log")}</summary>
                            <pre data-teste="log" style="white-space:pre-wrap;font-family:'Geist Mono',monospace;font-size:12px;background:var(--surface);border:1px solid var(--border);border-radius:8px;padding:12px;max-height:50vh;overflow:auto">{log}</pre>
                        </details>
                    </main>
                }
                .into_any()
            }
        }}
    }
    .into_any()
}

/// Depois de um comando que reinicia o gateway embutido (chave nova, pasta ligada, busca):
/// espera ele sair do ar e voltar pronto (até ~30 s). No navegador volta na hora.
pub async fn esperar_gateway_voltar() {
    if !no_desktop() {
        return;
    }
    let fase = || async {
        invocar::<Partida>("estado_gateway", serde_json::json!({}))
            .await
            .map(|p| p.fase)
            .unwrap_or_default()
    };
    for _ in 0..15 {
        if fase().await != "pronto" {
            break;
        }
        gloo_timers::future::sleep(std::time::Duration::from_millis(200)).await;
    }
    for _ in 0..100 {
        if fase().await == "pronto" {
            return;
        }
        gloo_timers::future::sleep(std::time::Duration::from_millis(300)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(fase: &str) -> Partida {
        Partida {
            fase: fase.into(),
            mensagem: Some("m".into()),
            ..Default::default()
        }
    }

    #[test]
    fn telas_da_partida() {
        let ini = Tela::Iniciando(None);
        assert_eq!(tela(&ini, &p("iniciando")), Tela::Iniciando(None));
        assert_eq!(
            tela(&ini, &p("reiniciando")),
            Tela::Iniciando(Some("m".into()))
        );
        assert_eq!(tela(&ini, &p("pronto")), Tela::Cockpit);
        assert!(matches!(tela(&ini, &p("falhou")), Tela::Erro(_)));
        // Depois de abrir, o cockpit fica mesmo que o gateway caia.
        assert_eq!(tela(&Tela::Cockpit, &p("falhou")), Tela::Cockpit);
        // Da tela de erro, "tentar de novo" volta para o cockpit quando fica pronto.
        assert_eq!(tela(&Tela::Erro(p("falhou")), &p("pronto")), Tela::Cockpit);
    }

    #[test]
    fn le_o_json_do_desktop() {
        let j = r#"{"fase":"falhou","url":"http://127.0.0.1:3917","embutido":true,"pid":null,
            "mensagem":"o gateway fechou logo ao iniciar","quedas_seguidas":0,"pronto_desde":null,
            "log_final":["a","b"],"pasta_logs":"/x/logs"}"#;
        let p: Partida = serde_json::from_str(j).unwrap();
        assert_eq!(p.fase, "falhou");
        assert_eq!(p.log_final, vec!["a", "b"]);
        let i: Injetado = serde_json::from_str(
            r#"{"gateway":"http://127.0.0.1:3917","token":null,"desktop":true,"versao":"1.0.0"}"#,
        )
        .unwrap();
        assert!(i.desktop);
        assert_eq!(i.token, None);
    }

    #[test]
    fn pedido_de_abrir_so_aceita_destinos_conhecidos() {
        let ev = serde_json::json!({"event": "zylos:abrir", "id": 1,
            "payload": {"destino": "aprovacoes", "execucao_id": "e1"}});
        assert_eq!(ler_pedido(&ev), Some(("aprovacoes".into(), "e1".into())));
        let ev =
            serde_json::json!({"payload": {"destino": "javascript:alert(1)", "execucao_id": "e1"}});
        assert_eq!(ler_pedido(&ev), None);
        // Links: chat, fluxo e persona precisam de id; o resposta de `pedido_pendente` vem sem
        // o envelope do evento.
        let v = serde_json::json!({"destino": "chat", "execucao_id": "pesquisador"});
        assert_eq!(ler_pedido(&v), Some(("chat".into(), "pesquisador".into())));
        let v = serde_json::json!({"destino": "fluxo", "execucao_id": ""});
        assert_eq!(ler_pedido(&v), None);
        for d in ["preferencias", "nova-conversa", "paleta", "recarregar"] {
            let v = serde_json::json!({"destino": d, "execucao_id": ""});
            assert_eq!(ler_pedido(&v), Some((d.to_string(), String::new())), "{d}");
        }
        let v = serde_json::json!({"destino": "instalar-persona", "execucao_id": "revisor"});
        assert!(ler_pedido(&v).is_some());
        let v = serde_json::json!({"destino": "projeto", "execucao_id": "site"});
        assert_eq!(ler_pedido(&v), Some(("projeto".into(), "site".into())));
        let v = serde_json::json!({"destino": "projeto", "execucao_id": ""});
        assert_eq!(ler_pedido(&v), None);
    }

    #[test]
    fn ctrl_q_sai() {
        assert!(atalho_sair(true, "q"));
        assert!(atalho_sair(true, "Q"));
        assert!(!atalho_sair(false, "q"));
        assert!(!atalho_sair(true, "w"));
    }
}
