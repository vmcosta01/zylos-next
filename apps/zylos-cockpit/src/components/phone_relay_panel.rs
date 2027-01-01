//! Painel do celular (F29, 29.B6) — pareamento em dois passos com o PC.
//!
//! Consome o gateway (`apps/zylos-gateway/src/relay_api.rs`):
//! - `GET    /api/v1/hermes/desktop/relay/celular` — a porta do celular está ligada? endereços
//! - `POST   /api/v1/hermes/desktop/relay/pair-code` — código de 5 min + QR em SVG
//! - `GET    /api/v1/hermes/desktop/relay/devices` — aparelhos (pendentes com o número)
//! - `POST   /api/v1/hermes/desktop/relay/devices/:id/confirmar|recusar`
//! - `DELETE /api/v1/hermes/desktop/relay/tokens/revoke` — revoga um aparelho
//! - `POST   /api/v1/hermes/desktop/relay/trocar-identidade` — certificado novo, zera aparelhos
//!
//! Estados (APP_FLOW §1): carregando, vazio, erro, porta desligada (Parear desabilitado com
//! o motivo), código vencido, pendente com número de conferência, revogar com confirmação.
//!
//! ## CSS Classes
//! - `phone-relay-panel` — container raiz
//! - `qr-placeholder` — área do QR code
//! - `device-list` / `device-card` — lista e card de dispositivo
//! - `device-pendente` — card de pedido de pareamento
//! - `pair-btn` — botões de ação

use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::{Deserialize, Serialize};

use crate::gateway_http::{delete_json, get_json, post_json, post_json_http};
use crate::ui_error::user_message;

const BASE: &str = "/api/v1/hermes/desktop/relay";

/// Aparelho, como devolvido pelo gateway.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PairedDevice {
    pub id: String,
    pub name: String,
    pub platform: String,
    /// Unix seconds.
    pub paired_at: u64,
    /// Unix seconds.
    pub last_seen: u64,
    /// `pendente`, `ativo`, `vencido` ou `legado`.
    #[serde(default = "estado_ativo")]
    pub estado: String,
    /// Número de conferência (só pendente).
    #[serde(default)]
    pub conferencia: Option<String>,
    /// O app está aberto e ligado a este PC agora.
    #[serde(default)]
    pub online: bool,
    /// Controle ligado no próprio celular.
    #[serde(default)]
    pub controle_ligado: bool,
    /// Este PC deixa os bots usarem o celular.
    #[serde(default)]
    pub controle_permitido: bool,
    /// Aprovações travadas por PIN errado no celular.
    #[serde(default)]
    pub travado: bool,
    /// Já conectou de um endereço da internet: a porta do celular pode estar exposta.
    #[serde(default)]
    pub origem_publica: bool,
    /// O que o celular pode fazer no zylos: `leitor`, `aprovador` ou `operador`.
    #[serde(default)]
    pub papel: String,
    /// O que a tela deste PC permite ao celular: `nenhuma`, `ver` ou `mexer` (vazio = `nenhuma`).
    #[serde(default)]
    pub tela: String,
}

fn estado_ativo() -> String {
    "ativo".into()
}

impl PairedDevice {
    /// Ícone da plataforma.
    pub fn icon(&self) -> &'static str {
        match self.platform.as_str() {
            "android" => "\u{1f916}",
            "ios" => "\u{1f4f1}",
            _ => "\u{1f4df}",
        }
    }

    /// Está esperando a confirmação no PC.
    pub fn pendente(&self) -> bool {
        self.estado == "pendente"
    }

    /// Rótulo do estado para a lista.
    pub fn rotulo_estado(&self) -> &'static str {
        match self.estado.as_str() {
            "ativo" => "Ligado",
            "pendente" => "Esperando confirmação",
            "vencido" => "Vencido (30 dias sem uso): pareie de novo",
            _ => "Pareado antes da versão nova: revogue e pareie de novo",
        }
    }
}

/// Código de pareamento emitido pelo gateway.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PairCode {
    pub code: String,
    pub expires_at: u64,
    pub payload: String,
    pub qr_svg: String,
}

/// Estado da porta do celular.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct EstadoPorta {
    #[serde(default)]
    pub ligada: bool,
    #[serde(default)]
    pub enderecos: Vec<String>,
    #[serde(default)]
    pub erro: Option<String>,
    /// SHA-256 do certificado, em hexadecimal.
    #[serde(default)]
    pub impressao: Option<String>,
    #[serde(default)]
    pub fora: bool,
    #[serde(default)]
    pub erro_fora: Option<String>,
}

impl EstadoPorta {
    /// Igual ao que o app do celular mostra antes de enviar um código digitado:
    /// 20 dígitos em grupos de 4.
    pub fn impressao_curta(&self) -> Option<String> {
        let letras: Vec<char> = self
            .impressao
            .as_ref()?
            .to_ascii_uppercase()
            .chars()
            .take(20)
            .collect();
        let grupos: Vec<String> = letras.chunks(4).map(String::from_iter).collect();
        Some(grupos.join("-"))
    }

    /// Por que o botão Parear está desabilitado; `None` quando pode parear.
    pub fn motivo_sem_parear(&self) -> Option<String> {
        if self.ligada {
            return None;
        }
        Some(match &self.erro {
            Some(e) => format!("O acesso do celular não ligou: {e}"),
            None => "Ligue \"Permitir acesso do celular\" nas Preferências para parear".into(),
        })
    }

    /// "Acesso ligado em 192.168.0.10" (só o IP do primeiro endereço).
    pub fn resumo(&self) -> Option<String> {
        let primeiro = self.enderecos.first()?;
        let ip = primeiro
            .rsplit_once(':')
            .map(|(h, _)| h.trim_matches(|c| c == '[' || c == ']'))
            .unwrap_or(primeiro);
        let fora = if self.fora { " e fora de casa" } else { "" };
        Some(format!("Acesso ligado em {ip}{fora}"))
    }
}

#[derive(Deserialize)]
struct DevicesResponse {
    devices: Vec<PairedDevice>,
}

/// "há N min" a partir de dois instantes em segundos.
pub fn relative_time(then: u64, now: u64) -> String {
    let d = now.saturating_sub(then);
    match d {
        0..=59 => "agora".to_string(),
        60..=3599 => crate::tf!("há {} min", "{} min ago", d / 60),
        3600..=86_399 => format!("há {} h", d / 3600),
        _ => crate::tf!("há {} dias", "{} days ago", d / 86_400),
    }
}

/// Segundos restantes até `expires_at`.
pub fn remaining_secs(expires_at: u64, now: u64) -> u64 {
    expires_at.saturating_sub(now)
}

fn now_secs() -> u64 {
    (js_sys::Date::now() / 1000.0) as u64
}

/// Uma chave de preferência do desktop: reinicia o gateway embutido ao mudar.
#[component]
fn Chave(
    nome: &'static str,
    campo_config: &'static str,
    comando: &'static str,
    teste: &'static str,
    ligada: RwSignal<bool>,
    /// A chave só pode ser mexida com esta outra ligada.
    #[prop(optional)]
    depende_de: Option<RwSignal<bool>>,
) -> impl IntoView {
    let ocupado = RwSignal::new(false);
    let msg = RwSignal::new(None::<String>);
    spawn_local(async move {
        if let Ok(v) =
            crate::nativo::invocar::<serde_json::Value>("config_desktop", serde_json::json!({}))
                .await
        {
            ligada.set(v["config"][campo_config].as_bool().unwrap_or(false));
        }
    });
    let mudar = move |ev: leptos::ev::Event| {
        let ligar = event_target_checked(&ev);
        ocupado.set(true);
        msg.set(Some(if ligar {
            "Ligando…".into()
        } else {
            "Desligando…".into()
        }));
        spawn_local(async move {
            match crate::nativo::invocar::<()>(comando, serde_json::json!({ "ligar": ligar })).await
            {
                Ok(()) => {
                    crate::nativo::esperar_gateway_voltar().await;
                    ligada.set(ligar);
                    msg.set(None);
                }
                Err(e) => msg.set(Some(e)),
            }
            ocupado.set(false);
        });
    };
    view! {
        <label style="display:flex;gap:8px;align-items:center;min-height:44px">
            <input type="checkbox" data-teste=teste aria-label=nome
                prop:checked=move || ligada.get()
                disabled=move || ocupado.get() || depende_de.is_some_and(|d| !d.get())
                on:change=mudar />
            {nome}
        </label>
        {move || msg.get().map(|m| view! { <p role="status" style="margin:0">{m}</p> })}
    }
}

/// Chaves "Permitir acesso do celular" e "Usar fora de casa" (só no desktop).
#[component]
pub fn ChaveDoCelular() -> impl IntoView {
    let em_casa = RwSignal::new(false);
    let fora = RwSignal::new(false);
    view! {
        <Chave
            nome=crate::t!("Permitir acesso do celular", "Allow phone access")
            campo_config="celular"
            comando="definir_celular"
            teste="chave-celular"
            ligada=em_casa
        />
        <p style="color:var(--ink-2);margin:0">
            {crate::t!(
                "Abre a porta 3918 com conexão cifrada só para celulares pareados, na rede de casa.",
                "Opens port 3918 with an encrypted connection for paired phones only, on the home network."
            )}
        </p>
        <Chave
            nome=crate::t!("Usar fora de casa", "Use away from home")
            campo_config="celular_fora"
            comando="definir_celular_fora"
            teste="chave-celular-fora"
            ligada=fora
            depende_de=em_casa
        />
        <p style="color:var(--ink-2);margin:0">
            {crate::t!(
                "Liga o celular ao PC pela internet, sem abrir porta no roteador. A ligação passa cifrada por uma ponte pública do projeto iroh, que vê os endereços de internet e o volume, mas não o conteúdo. Abra o app em casa uma vez depois de ligar.",
                "Connects the phone to the PC over the internet, without opening a port on the router. The connection is encrypted through a public iroh relay, which sees the internet addresses and the volume, but not the content. Open the app at home once after turning it on."
            )}
        </p>
    }
}

/// Componente principal do painel do celular.
#[component]
pub fn PhoneRelayPanel() -> impl IntoView {
    let devices = RwSignal::new(Vec::<PairedDevice>::new());
    let porta = RwSignal::new(EstadoPorta::default());
    let loading = RwSignal::new(true);
    let error = RwSignal::new(None::<String>);
    let aviso = RwSignal::new(None::<String>);
    let pair_code = RwSignal::new(None::<PairCode>);
    let enviando = RwSignal::new(None::<String>);
    let revogar_qual = RwSignal::new(None::<String>);
    let trocar_confirma = RwSignal::new(false);
    let now = RwSignal::new(now_secs());

    let show_err = move |e: String| {
        web_sys::console::warn_1(&format!("celular: {e}").into());
        error.set(Some(user_message(&e)));
    };

    let reload = move || {
        spawn_local(async move {
            if let Ok(p) = get_json::<EstadoPorta>(&format!("{BASE}/celular")).await {
                porta.set(p);
            }
            match get_json::<DevicesResponse>(&format!("{BASE}/devices")).await {
                Ok(r) => {
                    error.set(None);
                    // Chegou um pedido enquanto o QR estava na tela: o QR some.
                    if r.devices.iter().any(PairedDevice::pendente) {
                        pair_code.set(None);
                    }
                    devices.set(r.devices);
                }
                Err(e) => show_err(e),
            }
            loading.set(false);
        });
    };
    reload();

    // Relógio da contagem regressiva; com QR ou pedido na tela, a lista atualiza a cada 2 s.
    let ticks = StoredValue::new(0u32);
    let interval = set_interval_with_handle(
        move || {
            now.set(now_secs());
            let t = ticks.get_value() + 1;
            ticks.set_value(t);
            let atento = pair_code.with_untracked(Option::is_some)
                || devices.with_untracked(|d| d.iter().any(PairedDevice::pendente));
            if t.is_multiple_of(if atento { 2 } else { 10 }) {
                reload();
            }
        },
        std::time::Duration::from_secs(1),
    );
    on_cleanup(move || {
        if let Ok(h) = interval {
            h.clear();
        }
    });

    let new_code = move |_| {
        spawn_local(async move {
            match post_json::<_, PairCode>(&format!("{BASE}/pair-code"), &serde_json::json!({}))
                .await
            {
                Ok(c) => {
                    error.set(None);
                    pair_code.set(Some(c));
                }
                Err(e) => show_err(e),
            }
        });
    };

    let decidir = move |id: String, acao: &'static str| {
        enviando.set(Some(id.clone()));
        spawn_local(async move {
            match post_json_http::<_, serde_json::Value>(
                &format!("{BASE}/devices/{id}/{acao}"),
                &serde_json::json!({}),
            )
            .await
            {
                Ok(_) => aviso.set(Some(if acao == "confirmar" {
                    "Celular pareado".into()
                } else {
                    "Pedido recusado".into()
                })),
                Err(e) if e.status == Some(409) => aviso.set(Some("O pedido venceu".into())),
                Err(e) => show_err(e.into()),
            }
            enviando.set(None);
            reload();
        });
    };

    let revoke = move |id: String| {
        enviando.set(Some(id.clone()));
        spawn_local(async move {
            let body = serde_json::json!({ "device_id": id });
            match delete_json::<_, serde_json::Value>(&format!("{BASE}/tokens/revoke"), &body).await
            {
                Ok(_) => {
                    devices.update(|d| d.retain(|x| x.id != id));
                    aviso.set(Some("Revogado".into()));
                }
                Err(e) => show_err(e),
            }
            revogar_qual.set(None);
            enviando.set(None);
        });
    };

    let mudar_controle = move |id: String, ev: leptos::ev::Event| {
        let permitido = event_target_checked(&ev);
        let chave = event_target::<web_sys::HtmlInputElement>(&ev);
        spawn_local(async move {
            match post_json::<_, serde_json::Value>(
                &format!("{BASE}/devices/{id}/controle"),
                &serde_json::json!({ "permitido": permitido }),
            )
            .await
            {
                Ok(_) => reload(),
                Err(e) => {
                    chave.set_checked(!permitido);
                    show_err(e);
                }
            }
        });
    };

    let mudar_papel = move |id: String, de: String, ev: leptos::ev::Event| {
        let papel = event_target_value(&ev);
        let campo = event_target::<web_sys::HtmlSelectElement>(&ev);
        spawn_local(async move {
            match post_json::<_, serde_json::Value>(
                &format!("{BASE}/devices/{id}/papel"),
                &serde_json::json!({ "papel": papel }),
            )
            .await
            {
                Ok(_) => reload(),
                Err(e) => {
                    campo.set_value(&de);
                    show_err(e);
                }
            }
        });
    };

    let mudar_tela = move |id: String, de: String, ev: leptos::ev::Event| {
        let permissao = event_target_value(&ev);
        let campo = event_target::<web_sys::HtmlSelectElement>(&ev);
        spawn_local(async move {
            match post_json::<_, serde_json::Value>(
                &format!("{BASE}/devices/{id}/tela"),
                &serde_json::json!({ "permissao": permissao }),
            )
            .await
            {
                Ok(_) => reload(),
                Err(e) => {
                    campo.set_value(&de);
                    show_err(e);
                }
            }
        });
    };

    let destravar = move |id: String| {
        spawn_local(async move {
            match post_json::<_, serde_json::Value>(
                &format!("{BASE}/devices/{id}/destravar"),
                &serde_json::json!({}),
            )
            .await
            {
                Ok(_) => reload(),
                Err(e) => show_err(e),
            }
        });
    };

    let trocar = move |_| {
        trocar_confirma.set(false);
        enviando.set(Some("identidade".into()));
        spawn_local(async move {
            match post_json::<_, serde_json::Value>(
                &format!("{BASE}/trocar-identidade"),
                &serde_json::json!({}),
            )
            .await
            {
                Ok(_) => {
                    pair_code.set(None);
                    aviso.set(Some(
                        "Identidade trocada: gere um QR novo para cada celular".into(),
                    ));
                    if crate::nativo::no_desktop() {
                        let _ = crate::nativo::invocar::<()>(
                            "reiniciar_gateway",
                            serde_json::json!({}),
                        )
                        .await;
                        crate::nativo::esperar_gateway_voltar().await;
                    }
                }
                Err(e) => show_err(e),
            }
            enviando.set(None);
            reload();
        });
    };

    view! {
            <div class="phone-relay-panel">
                <header class="panel-header">
                    <h2>{crate::t!("\u{1f4f2} Celular", "\u{1f4f2} Phone")}</h2>
                    <p class="panel-subtitle">
                        {move || porta.get().resumo().unwrap_or_else(|| crate::t!("Celulares pareados com este PC", "Phones paired with this PC").into())}
                    </p>
                </header>
                {move || error.get().map(|e| view! {
                    <div class="relay-error" role="alert">{e}" "
                        <button class="pair-btn" on:click=move |_| reload()>{"Tentar de novo"}</button>
                    </div>
                })}
                {move || aviso.get().map(|a| view! { <div class="relay-ok" role="status">{a}</div> })}
                {move || porta.get().erro_fora.map(|e| view! {
                    <p role="status" style="margin:0">{crate::t!("O acesso fora de casa não ligou: ", "Away-from-home access did not turn on: ")}{e}</p>
                })}

                <section class="qr-section">
                    <h3>{crate::t!("Parear um celular", "Pair a phone")}</h3>
                    {move || {
                        let n = now.get();
                        match pair_code.get() {
                            Some(c) if remaining_secs(c.expires_at, n) > 0 => {
                                let left = remaining_secs(c.expires_at, n);
                                view! {
                                    <div class="qr-placeholder">
                                        <div class="qr-inner">
                                            <div class="qr-svg" inner_html=c.qr_svg.clone()></div>
                                            <code class="qr-code">{c.code.clone()}</code>
                                            <p class="qr-hint">
                                                {crate::tf!("Leia com o app zylos no celular ou digite o código — vence em {}:{:02}", "Scan with the zylos app on your phone or type the code — expires in {}:{:02}", left / 60, left % 60)}
                                            </p>
                                            {porta.get().impressao_curta().map(|i| view! {
                                                <p class="qr-hint">
                                                    {crate::t!("Ao digitar o código, confira se o celular mostra esta impressão:", "When typing the code, check that the phone shows this fingerprint:")}
                                                    <br/>
                                                    <code data-teste="impressao">{i}</code>
                                                </p>
                                            })}
                                        </div>
                                    </div>
                                }.into_any()
                            }
                            Some(_) => view! {
                                <div class="qr-placeholder"><div class="qr-inner">
                                    <p class="qr-hint">{crate::t!("O código venceu", "The code expired")}</p>
                                    <button class="pair-btn" on:click=new_code>{crate::t!("Gerar outro", "Generate another")}</button>
                                </div></div>
                            }.into_any(),
                            None => {
                                let motivo = porta.get().motivo_sem_parear();
                                let desabilitado = motivo.is_some();
                                view! {
                                    <div class="qr-placeholder"><div class="qr-inner">
                                        <p class="qr-hint">
                                            {motivo.unwrap_or_else(|| "Gere um código para parear um celular (vale 5 minutos).".into())}
                                        </p>
                                        <button class="pair-btn" data-teste="parear" on:click=new_code disabled=desabilitado>
                                            {"Parear"}
                                        </button>
                                    </div></div>
                                }.into_any()
                            }
                        }
                    }}
                </section>

                <section class="devices-section">
                    <h3>{crate::t!("Aparelhos", "Devices")}</h3>
                    {move || {
                        if loading.get() {
                            view! { <p class="relay-loading">{crate::t!("Carregando aparelhos...", "Loading devices...")}</p> }.into_any()
                        } else if devices.with(|d| d.is_empty()) {
                            view! { <p class="relay-empty">{crate::t!("Nenhum celular pareado", "No paired phones")}</p> }.into_any()
                        } else {
                            ().into_any()
                        }
                    }}
                    <div class="device-list">
                        <For each=move || devices.get()
                             key=|d| (d.id.clone(), d.estado.clone(), d.online, d.controle_ligado, d.controle_permitido, d.travado, d.origem_publica, d.papel.clone())
                             children=move |dev| {
                                 let id = dev.id.clone();
                                 let last_seen = dev.last_seen;
                                 let ocupado = { let id = id.clone(); move || enviando.get().as_deref() == Some(id.as_str()) };
                                 if dev.pendente() {
                                     let conf = dev.conferencia.clone().unwrap_or_default();
                                     let (a, b) = (id.clone(), id.clone());
                                     let ocupado2 = ocupado.clone();
                                     return view! {
                                         <div class="device-card device-pendente" data-teste="aparelho-pendente">
                                             <p>{format!("{} quer parear — confira o número {conf} no celular", dev.name)}</p>
                                             <div class="device-actions">
                                                 <button class="pair-btn" data-teste="confirmar" disabled=ocupado
                                                     on:click=move |_| decidir(a.clone(), "confirmar")>{"Confirmar"}</button>
                                                 <button class="pair-btn" disabled=ocupado2
                                                     on:click=move |_| decidir(b.clone(), "recusar")>{"Recusar"}</button>
                                             </div>
                                         </div>
                                     }.into_any();
                                 }
                                 let (pedir, fazer, cancelar) = (id.clone(), id.clone(), id.clone());
                                 let mostrar = move || revogar_qual.get().as_deref() == Some(cancelar.as_str());
                                 view! {
                                     <div class="device-card">
                                         <div class="device-header">
                                             <span class="device-platform">{dev.icon()}</span>
                                             <span class="device-name">{dev.name.clone()}</span>
                                         </div>
                                         <div class="device-meta">
                                             <span class="device-status-label">{dev.rotulo_estado()}</span>
                                             <span class="device-last-seen">
                                                 {move || crate::tf!("Última vez: {}", "Last seen: {}", relative_time(last_seen, now.get()))}
                                             </span>
                                             {(dev.estado == "ativo").then(|| view! {
                                                 <span>{if dev.online {
                                                     crate::t!("Conectado agora", "Connected now")
                                                 } else {
                                                     crate::t!("Sem conexão", "Not connected")
                                                 }}</span>
                                             })}
                                         </div>
                                         {(dev.estado == "ativo").then(|| {
                                             let id_tela = dev.id.clone();
    let id = dev.id.clone();
                                             let (id_papel, papel) = (dev.id.clone(), dev.papel.clone());
                                             view! {
                                                 <label style="display:flex;flex-wrap:wrap;gap:8px;align-items:center;min-height:44px">
                                                     {crate::t!("Este celular pode", "This phone can")}
                                                     <select data-teste="papel" on:change=move |ev| mudar_papel(id_papel.clone(), papel.clone(), ev)>
                                                         {[
                                                             ("leitor", crate::t!("só ver", "only view")),
                                                             ("aprovador", crate::t!("ver e aprovar pedidos", "view and approve requests")),
                                                             ("operador", crate::t!("ver, aprovar e mandar trabalho", "view, approve and send work")),
                                                         ].map(|(valor, texto)| view! {
                                                             <option value=valor selected=dev.papel == valor>{texto}</option>
                                                         }).collect_view()}
                                                     </select>
                                                 </label>
                                                 <label style="display:flex;flex-wrap:wrap;gap:8px;align-items:center;min-height:44px">
                                                     {crate::t!("Com a tela deste PC, este celular pode", "With this PC's screen, this phone can")}
                                                     <select data-teste="tela" on:change=move |ev| mudar_tela(id_tela.clone(), dev.tela.clone(), ev)>
                                                         {[
                                                             ("nenhuma", crate::t!("nada", "nothing")),
                                                             ("ver", crate::t!("só ver", "only view")),
                                                             ("mexer", crate::t!("ver e mexer", "view and use")),
                                                         ].map(|(valor, texto)| view! {
                                                             <option value=valor selected=dev.tela == valor>{texto}</option>
                                                         }).collect_view()}
                                                     </select>
                                                 </label>
                                                 <p style="color:var(--ink-2);margin:0">{
                                                     crate::t!("O celular pede o PIN ou a digital, e um aviso aparece neste PC enquanto a tela estiver aberta. Se você mexer no mouse, ele passa a só ver.", "The phone asks for the PIN or fingerprint, and a notice appears on this PC while the screen is open. If you move the mouse, it becomes view-only.")
                                                 }</p>
                                                 <label style="display:flex;gap:8px;align-items:center;min-height:44px">
                                                     <input type="checkbox" data-teste="controle-permitido"
                                                         prop:checked=dev.controle_permitido
                                                         on:change=move |ev| mudar_controle(id.clone(), ev) />
                                                     {crate::t!("Bots podem usar este celular", "Bots can use this phone")}
                                                 </label>
                                                 <p style="color:var(--ink-2);margin:0">{
                                                     if dev.controle_permitido && !dev.controle_ligado {
                                                         crate::t!("Falta ligar o controle na aba Celular do app, no próprio celular.", "Control still has to be turned on in the app's Phone tab, on the phone itself.")
                                                     } else {
                                                         crate::t!("Os bots veem a tela e tocam nela. O botão Parar fica no celular.", "Bots see the screen and tap on it. The Stop button is on the phone.")
                                                     }
                                                 }</p>
                                             }
                                         })}
                                         {dev.origem_publica.then(|| view! {
                                             <p role="alert">{crate::t!("Este celular já conectou de um endereço da internet. Se a porta do zylos foi aberta no roteador, feche: fora de casa, use uma VPN.", "This phone has connected from an internet address. If the zylos port was opened on the router, close it: away from home, use a VPN.")}</p>
                                         })}
                                         {dev.travado.then(|| {
                                             let id = dev.id.clone();
                                             view! {
                                                 <p role="status">{crate::t!("Aprovações travadas: o PIN foi errado várias vezes neste celular.", "Approvals locked: the PIN was entered wrong several times on this phone.")}</p>
                                                 <button class="pair-btn" data-teste="destravar" on:click=move |_| destravar(id.clone())>
                                                     {crate::t!("Destravar", "Unlock")}
                                                 </button>
                                             }
                                         })}
                                         <div class="device-actions">
                                             <Show when=move || !mostrar() fallback=move || {
                                                 let f = fazer.clone();
                                                 view! {
                                                     <span>{crate::t!("Revogar este celular?", "Revoke this phone?")}</span>
                                                     <button class="pair-btn" disabled=ocupado.clone() on:click=move |_| revoke(f.clone())>{crate::t!("Revogar", "Revoke")}</button>
                                                     <button class="pair-btn" on:click=move |_| revogar_qual.set(None)>{crate::t!("Cancelar", "Cancel")}</button>
                                                 }
                                             }>
                                                 {let p = pedir.clone(); view! {
                                                     <button class="pair-btn" on:click=move |_| revogar_qual.set(Some(p.clone()))>{crate::t!("Revogar", "Revoke")}</button>
                                                 }}
                                             </Show>
                                         </div>
                                     </div>
                                 }.into_any()
                             }
                        />
                    </div>
                </section>

                <super::pc_arquivos::PastaDoCelular />

                <section class="relay-section">
                    <h3>{crate::t!("Identidade deste PC", "This PC's identity")}</h3>
                    <Show when=move || trocar_confirma.get() fallback=move || view! {
                        <button class="pair-btn" on:click=move |_| trocar_confirma.set(true)
                            disabled=move || enviando.get().is_some()>{crate::t!("Trocar identidade do PC", "Change PC identity")}</button>
                    }>
                        <p>{crate::t!("Todos os celulares vão precisar de QR novo.", "Every phone will need a new QR code.")}</p>
                        <button class="pair-btn" on:click=trocar>{crate::t!("Trocar", "Change")}</button>
                        <button class="pair-btn" on:click=move |_| trocar_confirma.set(false)>{crate::t!("Cancelar", "Cancel")}</button>
                    </Show>
                </section>
            </div>
        }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_devices_payload() {
        let raw = r#"{"total":1,"devices":[{"id":"dev-1","name":"Pixel","platform":"android","paired_at":10,"last_seen":20}]}"#;
        let r: DevicesResponse = serde_json::from_str(raw).unwrap();
        assert_eq!(r.devices.len(), 1);
        assert_eq!(r.devices[0].icon(), "\u{1f916}");
    }

    #[test]
    fn test_parse_pair_code_payload() {
        let raw = r#"{"code":"ABCD-EFGH","expires_at":300,"payload":"zylos://parear?c=ABCD-EFGH","qr_svg":"<svg/>"}"#;
        let c: PairCode = serde_json::from_str(raw).unwrap();
        assert_eq!(c.code, "ABCD-EFGH");
        assert_eq!(remaining_secs(c.expires_at, 100), 200);
        assert_eq!(remaining_secs(c.expires_at, 400), 0);
    }

    #[test]
    fn aparelho_pendente_e_estados() {
        let raw = r#"{"total":1,"devices":[{"id":"dev-1","name":"Pixel","platform":"android","paired_at":10,"last_seen":20,"estado":"pendente","conferencia":"4821"}]}"#;
        let r: DevicesResponse = serde_json::from_str(raw).unwrap();
        assert!(r.devices[0].pendente());
        assert_eq!(r.devices[0].conferencia.as_deref(), Some("4821"));
        let mut d = r.devices[0].clone();
        d.estado = "vencido".into();
        assert!(d.rotulo_estado().contains("30 dias"));
    }

    #[test]
    fn porta_desligada_desabilita_parear_com_motivo() {
        let p = EstadoPorta::default();
        assert!(p.motivo_sem_parear().unwrap().contains("Preferências"));
        let p = EstadoPorta {
            erro: Some("a porta 3918 está em uso por outro programa".into()),
            ..Default::default()
        };
        assert!(p.motivo_sem_parear().unwrap().contains("3918"));
        let p: EstadoPorta = serde_json::from_str(
            r#"{"ligada":true,"enderecos":["192.168.0.10:3918","[fd7a::1]:3918"]}"#,
        )
        .unwrap();
        assert!(p.motivo_sem_parear().is_none());
        assert_eq!(p.resumo().unwrap(), "Acesso ligado em 192.168.0.10");
        // Sem `fora`/`erro_fora` no JSON, os campos novos leem como desligado.
        assert!(!p.fora);
        assert_eq!(p.erro_fora, None);
        let p: EstadoPorta = serde_json::from_str(
            r#"{"ligada":true,"enderecos":["192.168.0.10:3918"],"fora":true}"#,
        )
        .unwrap();
        assert_eq!(
            p.resumo().unwrap(),
            "Acesso ligado em 192.168.0.10 e fora de casa"
        );
    }

    #[test]
    fn test_relative_time() {
        assert_eq!(relative_time(100, 120), "agora");
        assert_eq!(relative_time(0, 180), "há 3 min");
        assert_eq!(relative_time(0, 7200), "há 2 h");
        assert_eq!(relative_time(0, 3 * 86_400), "há 3 dias");
        assert_eq!(relative_time(500, 100), "agora");
    }

    #[test]
    fn impressao_curta_em_grupos() {
        let porta = |i: Option<&str>| EstadoPorta {
            impressao: i.map(str::to_string),
            ..Default::default()
        };
        assert_eq!(
            porta(Some(&"ab12".repeat(16))).impressao_curta().as_deref(),
            Some("AB12-AB12-AB12-AB12-AB12")
        );
        assert_eq!(porta(None).impressao_curta(), None);
    }

    #[test]
    fn test_platform_icons() {
        let mut d = PairedDevice {
            id: "x".into(),
            name: "n".into(),
            platform: "ios".into(),
            paired_at: 0,
            last_seen: 0,
            estado: "ativo".into(),
            conferencia: None,
            online: false,
            controle_ligado: false,
            controle_permitido: false,
            travado: false,
            origem_publica: false,
            tela: "ver".into(),
            papel: "leitor".into(),
        };
        assert_eq!(d.icon(), "\u{1f4f1}");
        d.platform = "other".into();
        assert_eq!(d.icon(), "\u{1f4df}");
    }
}
