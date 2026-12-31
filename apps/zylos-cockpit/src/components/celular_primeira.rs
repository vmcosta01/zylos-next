//! App do celular (29.E2, 29.E3): primeira tela (ler o QR ou digitar o código, conferir
//! com o PC, criar o PIN) e a folha que confirma uma aprovação com PIN ou biometria.
//! O cockpit só aparece depois do pareamento confirmado no PC e do PIN criado.
//!
//! No módulo principal fica só [`PartidaCelular`]; as telas ([`PrimeiraTela`]) e a folha
//! ([`FolhaConfirmar`]) vêm do módulo extras, porque o principal está perto de 1 MB gzip.

use std::time::Duration;

use leptos::prelude::*;
use serde::Deserialize;
use serde_json::json;

use super::extra_host::ExtraPorChave;
use crate::nativo::{
    atender_confirmacoes, avisar_vinculo, invocar, marcar_pc, no_celular, ouvir_vinculo,
    tirar_splash,
};

/// Resposta de `vinculo_estado`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct EstadoVinculo {
    pub fase: String,
    #[serde(default)]
    pub conferencia: Option<String>,
    #[serde(default)]
    pub nome_pc: Option<String>,
    /// Qual é o PC, para a anotação guardada aqui não ir a outro (F89.12).
    #[serde(default)]
    pub pc: Option<String>,
    /// PIN errado demais: o PC recusa aprovações deste celular até ser destravado lá.
    #[serde(default)]
    pub travado: bool,
}

#[derive(Debug, Deserialize)]
struct ConteudoQr {
    content: String,
}

#[derive(Debug, Deserialize)]
struct Permissao {
    camera: String,
}

#[derive(Debug, Deserialize)]
struct ImpressaoCurta {
    impressao_curta: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PinConferido {
    pub certo: bool,
    #[serde(default)]
    pub restam: u8,
    #[serde(default)]
    pub travado: bool,
}

#[derive(Debug, Deserialize)]
struct Biometria {
    certo: bool,
}

/// Onde a pessoa está dentro da tela de parear, que é só da página.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Passo {
    Inicio,
    Camera,
    Digitar,
    Conferir,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TelaCelular {
    Carregando,
    Parear,
    EsperandoPc,
    CriarPin,
    Pronto,
    /// Não foi possível nem ler o estado do app.
    SemEstado(String),
}

/// A tela sai do último estado lido; uma leitura que falha não tira a tela já montada.
pub fn tela_atual(fase: Option<&str>, falha: Option<&str>) -> TelaCelular {
    match (fase, falha) {
        (Some("sem_par"), _) => TelaCelular::Parear,
        (Some("esperando_pc"), _) => TelaCelular::EsperandoPc,
        (Some("sem_pin"), _) => TelaCelular::CriarPin,
        (Some("pronto"), _) => TelaCelular::Pronto,
        (_, Some(e)) => TelaCelular::SemEstado(e.to_string()),
        _ => TelaCelular::Carregando,
    }
}

pub fn pin_valido(pin: &str) -> bool {
    pin.len() == 6 && pin.bytes().all(|b| b.is_ascii_digit())
}

/// Aviso sob o segundo campo do PIN; só depois de os dois estarem completos.
pub fn pins_diferentes(um: &str, outro: &str) -> bool {
    pin_valido(um) && pin_valido(outro) && um != outro
}

/// Modelo do aparelho no user agent do WebView (`...; Pixel 8 Build/...`), se houver.
pub fn modelo_do_aparelho(user_agent: &str) -> Option<String> {
    let dentro = user_agent.split_once('(')?.1.split_once(')')?.0;
    let modelo = dentro
        .split(';')
        .map(str::trim)
        .skip_while(|p| !p.starts_with("Android"))
        .nth(1)?
        .split(" Build/")
        .next()?
        .trim();
    // O Chromium recente manda só "K" no lugar do modelo.
    (modelo.len() > 1 && modelo != "wv").then(|| modelo.to_string())
}

fn nome_sugerido() -> String {
    #[cfg(target_arch = "wasm32")]
    let agente = web_sys::window().and_then(|w| w.navigator().user_agent().ok());
    #[cfg(not(target_arch = "wasm32"))]
    let agente = None::<String>;
    agente
        .and_then(|a| modelo_do_aparelho(&a))
        .unwrap_or_else(|| crate::t!("Meu celular", "My phone").to_string())
}

/// Durante a leitura do QR a página fica transparente: a câmera aparece por trás dela.
fn pagina_transparente(sim: bool) {
    if let Some(raiz) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
    {
        let classes = raiz.class_list();
        let _ = if sim {
            classes.add_1("cel-lendo-qr")
        } else {
            classes.remove_1("cel-lendo-qr")
        };
    }
}

/// O leitor de QR do Tauri só tem comandos para a página, nenhum para o Rust do app.
async fn ler_qr() -> Result<String, String> {
    let p: Permissao = invocar("plugin:barcode-scanner|request_permissions", json!({})).await?;
    if p.camera != "granted" {
        return Err(crate::t!(
            "Sem acesso à câmera. Libere a câmera para o zylos nos ajustes do Android ou digite o código.",
            "No camera access. Allow the camera for zylos in Android settings or enter the code."
        )
        .into());
    }
    let qr: ConteudoQr = invocar(
        "plugin:barcode-scanner|scan",
        json!({ "formats": ["QR_CODE"], "windowed": true }),
    )
    .await?;
    Ok(qr.content)
}

/// Relê o vínculo enquanto o componente existir: a cada 2 s, ou 5 s depois de pronto.
/// Devolve o último estado lido, a falha da última leitura e o pedido de reler já.
fn acompanhar_vinculo() -> (
    RwSignal<Option<EstadoVinculo>>,
    RwSignal<Option<String>>,
    Callback<()>,
) {
    let estado = RwSignal::new(None::<EstadoVinculo>);
    let falha = RwSignal::new(None::<String>);
    // Muda a cada comando que altera o vínculo: leitura começada antes dele não vale mais.
    let geracao = RwSignal::new(0_u32);

    let ler = move || async move {
        let antes = geracao.try_get_untracked();
        let lido = invocar::<EstadoVinculo>("vinculo_estado", json!({})).await;
        if antes.is_none() || geracao.try_get_untracked() != antes {
            return;
        }
        match lido {
            Ok(e) => {
                falha.set(None);
                marcar_pc(e.pc.as_deref());
                if estado.get_untracked().as_ref() != Some(&e) {
                    estado.set(Some(e));
                }
            }
            Err(e) => falha.set(Some(e)),
        }
    };
    let reler = Callback::new(move |()| {
        geracao.update(|g| *g += 1);
        leptos::task::spawn_local(ler());
    });

    leptos::task::spawn_local(async move {
        while !estado.is_disposed() {
            ler().await;
            let lido = estado.try_get_untracked().flatten();
            let segundos = if lido.is_some_and(|e| e.fase == "pronto") {
                5
            } else {
                2
            };
            gloo_timers::future::sleep(Duration::from_secs(segundos)).await;
        }
    });
    (estado, falha, reler)
}

/// Envolve o cockpit no app do celular; fora dele, devolve os filhos sem mudança.
#[component]
pub fn PartidaCelular(children: ChildrenFn) -> impl IntoView {
    if !no_celular() {
        return view! {
            <super::aviso_tela_celular::AvisoTelaCelular />
            {children()}
        }
        .into_any();
    }
    tirar_splash();

    let (estado, _, reler) = acompanhar_vinculo();
    ouvir_vinculo(move || reler.run(()));
    // Uma leitura que falha não tira o cockpit já montado.
    let pronto = Memo::new(move |_| estado.get().is_some_and(|e| e.fase == "pronto"));
    let travado = Memo::new(move |_| estado.get().is_some_and(|e| e.travado));

    view! {
        {move || if pronto.get() {
            view! {
                <Show when=move || travado.get()>
                    <p class="cel-faixa" role="status">
                        {crate::t!(
                            "Aprovações travadas: destrave este celular no app do PC.",
                            "Approvals locked: unlock this phone in the PC app."
                        )}
                    </p>
                </Show>
                {children()}
                <div class="cel-folha-host"><ExtraPorChave chave="celular-confirmar" /></div>
            }.into_any()
        } else {
            view! { <ExtraPorChave chave="celular-primeira" /> }.into_any()
        }}
    }
    .into_any()
}

/// Da primeira abertura até o PIN criado. Quando o vínculo fica pronto, [`PartidaCelular`]
/// troca esta tela pelo cockpit.
#[component]
pub fn PrimeiraTela() -> impl IntoView {
    let (estado, falha, ler_ja) = acompanhar_vinculo();
    let passo = RwSignal::new(Passo::Inicio);
    let reler = Callback::new(move |()| {
        ler_ja.run(());
        avisar_vinculo();
    });
    let tela = Memo::new(move |_| {
        let e = estado.get();
        tela_atual(e.as_ref().map(|e| e.fase.as_str()), falha.get().as_deref())
    });

    move || match tela.get() {
        TelaCelular::Carregando | TelaCelular::Pronto => view! {
            <main class="cel-tela" role="status">
                <p>{crate::t!("Carregando…", "Loading…")}</p>
            </main>
        }
        .into_any(),
        TelaCelular::SemEstado(e) => view! {
            <main class="cel-tela">
                <p class="cel-erro" role="alert">{e}</p>
                <button class="btn btn-primary" on:click=move |_| reler.run(())>
                    {crate::t!("Tentar de novo", "Try again")}
                </button>
            </main>
        }
        .into_any(),
        TelaCelular::Parear => view! { <Parear passo reler /> }.into_any(),
        TelaCelular::EsperandoPc => view! { <EsperandoPc estado reler passo /> }.into_any(),
        TelaCelular::CriarPin => view! { <CriarPin reler /> }.into_any(),
    }
}

/// Ler o QR ou digitar endereço e código, com a conferência da impressão do PC.
#[component]
fn Parear(passo: RwSignal<Passo>, reler: Callback<()>) -> impl IntoView {
    let nome = RwSignal::new(nome_sugerido());
    let endereco = RwSignal::new(String::new());
    let codigo = RwSignal::new(String::new());
    let impressao = RwSignal::new(String::new());
    let erro = RwSignal::new(None::<String>);
    let ocupado = RwSignal::new(false);

    // `None` = convite lido do QR; `Some` = código digitado depois de conferir a impressão.
    let parear = move |codigo: Option<String>| async move {
        let mut args = json!({ "nome": nome.get_untracked().trim() });
        if let Some(c) = codigo {
            args["codigo"] = json!(c);
        }
        invocar::<serde_json::Value>("parear", args).await?;
        passo.set(Passo::Inicio);
        reler.run(());
        Ok::<(), String>(())
    };

    let pelo_qr = move |_| {
        erro.set(None);
        ocupado.set(true);
        leptos::task::spawn_local(async move {
            passo.set(Passo::Camera);
            pagina_transparente(true);
            let lido = ler_qr().await;
            pagina_transparente(false);
            // Fora da câmera = a pessoa cancelou: a recusa do leitor não é um erro.
            let cancelou = passo.get_untracked() != Passo::Camera;
            passo.set(Passo::Inicio);
            let r = match lido {
                _ if cancelou => Ok(()),
                Ok(texto) => {
                    match invocar::<serde_json::Value>("convite_ler", json!({ "texto": texto }))
                        .await
                    {
                        Ok(_) => parear(None).await,
                        Err(e) => Err(e),
                    }
                }
                Err(e) => Err(e),
            };
            erro.try_set(r.err());
            ocupado.try_set(false);
        });
    };
    let cancelar_camera = move |_| {
        passo.set(Passo::Inicio);
        leptos::task::spawn_local(async move {
            let _ = invocar::<serde_json::Value>("plugin:barcode-scanner|cancel", json!({})).await;
        });
    };
    let sondar = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        erro.set(None);
        ocupado.set(true);
        leptos::task::spawn_local(async move {
            let args = json!({ "endereco": endereco.get_untracked().trim() });
            match invocar::<ImpressaoCurta>("convite_sondar", args).await {
                Ok(i) => {
                    impressao.set(i.impressao_curta);
                    passo.set(Passo::Conferir);
                }
                Err(e) => erro.set(Some(e)),
            }
            ocupado.set(false);
        });
    };
    let confirmar = move |_| {
        erro.set(None);
        ocupado.set(true);
        leptos::task::spawn_local(async move {
            let r = parear(Some(codigo.get_untracked().trim().to_string())).await;
            erro.try_set(r.err());
            ocupado.try_set(false);
        });
    };
    let voltar = move |_| {
        erro.set(None);
        passo.set(Passo::Inicio);
    };
    on_cleanup(|| pagina_transparente(false));

    let corpo = move || {
        match passo.get() {
        Passo::Camera => view! {
            <p>{crate::t!("Aponte para o QR na tela do PC.", "Point at the QR code on the PC screen.")}</p>
            <button class="btn" on:click=cancelar_camera>{crate::t!("Cancelar", "Cancel")}</button>
        }
        .into_any(),
        Passo::Inicio => view! {
            <p>{crate::t!(
                "No app do PC, abra Celular e toque em Parear. Depois leia o QR que aparece lá.",
                "In the PC app, open Phone and choose Pair. Then read the QR code shown there."
            )}</p>
            <label class="cel-campo">
                {crate::t!("Nome deste celular", "This phone's name")}
                <input autocomplete="off" maxlength="60" prop:value=nome
                    on:input=move |ev| nome.set(event_target_value(&ev)) />
            </label>
            <button class="btn btn-primary" on:click=pelo_qr disabled=ocupado>
                {crate::t!("Ler o QR do PC", "Read the PC QR code")}
            </button>
            <button class="btn" on:click=move |_| passo.set(Passo::Digitar) disabled=ocupado>
                {crate::t!("Digitar o código", "Enter the code")}
            </button>
        }
        .into_any(),
        Passo::Digitar => view! {
            <form class="cel-form" on:submit=sondar>
                <label class="cel-campo">
                    {crate::t!("Endereço do PC", "PC address")}
                    <input autocomplete="off" autocapitalize="none" required prop:value=endereco
                        on:input=move |ev| endereco.set(event_target_value(&ev)) />
                </label>
                <label class="cel-campo">
                    {crate::t!("Código", "Code")}
                    <input autocomplete="off" autocapitalize="characters" required prop:value=codigo
                        on:input=move |ev| codigo.set(event_target_value(&ev)) />
                </label>
                <button class="btn btn-primary" type="submit" disabled=ocupado>
                    {crate::t!("Continuar", "Continue")}
                </button>
                <button class="btn" type="button" on:click=voltar disabled=ocupado>
                    {crate::t!("Voltar", "Back")}
                </button>
            </form>
        }
        .into_any(),
        Passo::Conferir => view! {
            <p>{crate::t!(
                "Compare com a impressão mostrada na aba Celular do PC. O código só é enviado se for igual.",
                "Compare with the fingerprint in the PC's Phone tab. The code is only sent if it matches."
            )}</p>
            <p class="cel-codigo">{impressao}</p>
            <button class="btn btn-primary" on:click=confirmar disabled=ocupado>
                {crate::t!("É igual, parear", "It matches, pair")}
            </button>
            <button class="btn" on:click=voltar disabled=ocupado>
                {crate::t!("É diferente, cancelar", "It differs, cancel")}
            </button>
        }
        .into_any(),
    }
    };

    view! {
        <main class="cel-tela cel-parear">
            <h1>{crate::t!("Parear com o PC", "Pair with the PC")}</h1>
            {corpo}
            <Erro erro />
        </main>
    }
}

#[component]
fn EsperandoPc(
    estado: RwSignal<Option<EstadoVinculo>>,
    reler: Callback<()>,
    passo: RwSignal<Passo>,
) -> impl IntoView {
    let erro = RwSignal::new(None::<String>);
    let cancelar = move |_| {
        leptos::task::spawn_local(async move {
            match invocar::<serde_json::Value>("desparear", json!({})).await {
                Ok(_) => {
                    passo.set(Passo::Inicio);
                    reler.run(());
                }
                Err(e) => erro.set(Some(e)),
            }
        });
    };
    view! {
        <main class="cel-tela">
            <h1>{crate::t!("Confirme no PC", "Confirm on the PC")}</h1>
            <p>{crate::t!(
                "Se o PC mostrar este mesmo número, confirme lá.",
                "If the PC shows this same number, confirm there."
            )}</p>
            <p class="cel-codigo" role="status">
                {move || estado.get().and_then(|e| e.conferencia).unwrap_or_default()}
            </p>
            <button class="btn" on:click=cancelar>{crate::t!("Cancelar", "Cancel")}</button>
            <Erro erro />
        </main>
    }
}

#[component]
fn CriarPin(reler: Callback<()>) -> impl IntoView {
    let um = RwSignal::new(String::new());
    let outro = RwSignal::new(String::new());
    let erro = RwSignal::new(None::<String>);
    let ocupado = RwSignal::new(false);
    let pode = move || !ocupado.get() && pin_valido(&um.get()) && um.get() == outro.get();
    let criar = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        if !pode() {
            return;
        }
        ocupado.set(true);
        leptos::task::spawn_local(async move {
            let args = json!({ "pin": um.get_untracked() });
            match invocar::<serde_json::Value>("pin_criar", args).await {
                Ok(_) => reler.run(()),
                Err(e) => erro.set(Some(e)),
            }
            ocupado.try_set(false);
        });
    };
    view! {
        <main class="cel-tela">
            <h1>{crate::t!("Crie um PIN", "Create a PIN")}</h1>
            <p>{crate::t!(
                "São 6 números, sem sequência como 123456. Ele é pedido antes de aprovar uma ação pelo celular.",
                "It has 6 digits, not a sequence like 123456. You enter it before approving an action from the phone."
            )}</p>
            <form class="cel-form" on:submit=criar>
                <CampoPin rotulo=crate::t!("PIN", "PIN") valor=um />
                <CampoPin rotulo=crate::t!("Repita o PIN", "Repeat the PIN") valor=outro />
                <Show when=move || pins_diferentes(&um.get(), &outro.get())>
                    <p class="cel-erro" role="alert">
                        {crate::t!("Os dois PINs são diferentes.", "The two PINs are different.")}
                    </p>
                </Show>
                <button class="btn btn-primary" type="submit" disabled=move || !pode()>
                    {crate::t!("Criar PIN", "Create PIN")}
                </button>
            </form>
            <Erro erro />
        </main>
    }
}

#[component]
fn CampoPin(rotulo: &'static str, valor: RwSignal<String>) -> impl IntoView {
    view! {
        <label class="cel-campo">
            {rotulo}
            <input class="cel-pin" type="password" inputmode="numeric" autocomplete="off"
                maxlength="6" prop:value=valor
                on:input=move |ev| valor.set(event_target_value(&ev)) />
        </label>
    }
}

#[component]
fn Erro(erro: RwSignal<Option<String>>) -> impl IntoView {
    move || {
        erro.get()
            .map(|e| view! { <p class="cel-erro" role="alert">{e}</p> })
    }
}

/// Folha de PIN ou biometria pedida pelas aprovações (ver `nativo::pedir_confirmacao`).
#[component]
pub fn FolhaConfirmar() -> impl IntoView {
    let aberta = RwSignal::new(false);
    let resposta = StoredValue::new(None::<bool>);
    let pin = RwSignal::new(String::new());
    let aviso = RwSignal::new(None::<String>);
    let travou = RwSignal::new(false);
    let ocupado = RwSignal::new(false);
    let campo = NodeRef::<leptos::html::Div>::new();

    atender_confirmacoes(move || async move {
        // Uma folha por vez: o segundo pedido não pode pegar carona no PIN do primeiro.
        if aberta.try_get_untracked() != Some(false) {
            return false;
        }
        resposta.set_value(None);
        aviso.set(None);
        travou.set(false);
        aberta.set(true);
        loop {
            match resposta.try_get_value() {
                Some(Some(r)) => return r,
                Some(None) => {}
                // O cockpit saiu da tela (despareado) com a folha aberta.
                None => return false,
            }
            gloo_timers::future::sleep(Duration::from_millis(50)).await;
        }
    });

    let fechar = move |certo: bool| {
        pin.set(String::new());
        aberta.set(false);
        resposta.set_value(Some(certo));
    };
    // Resposta que chega com a folha já fechada não pode valer para o próximo pedido.
    let ainda_aberta = move || aberta.try_get_untracked() == Some(true);

    let conferir = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let digitado = pin.get_untracked();
        if ocupado.get_untracked() || !pin_valido(&digitado) {
            return;
        }
        ocupado.set(true);
        leptos::task::spawn_local(async move {
            let r: Result<PinConferido, _> =
                invocar("pin_conferir", json!({ "pin": digitado })).await;
            ocupado.try_set(false);
            if !ainda_aberta() {
                return;
            }
            pin.set(String::new());
            match r {
                Ok(p) if p.certo => fechar(true),
                Ok(p) if p.travado => {
                    travou.set(true);
                    aviso.set(None);
                    avisar_vinculo();
                }
                Ok(p) => aviso.set(Some(crate::tf!(
                    "PIN errado. Tentativas que restam: {}",
                    "Wrong PIN. Attempts left: {}",
                    p.restam
                ))),
                Err(e) => aviso.set(Some(e)),
            }
        });
    };
    let biometria = move |_| {
        ocupado.set(true);
        leptos::task::spawn_local(async move {
            let r: Result<Biometria, _> = invocar("biometria", json!({})).await;
            ocupado.try_set(false);
            if !ainda_aberta() {
                return;
            }
            match r {
                Ok(b) if b.certo => fechar(true),
                Ok(_) => aviso.set(Some(
                    crate::t!(
                        "Não reconhecido. Use o PIN.",
                        "Not recognized. Use the PIN."
                    )
                    .into(),
                )),
                Err(e) => aviso.set(Some(e)),
            }
        });
    };

    let esc = window_event_listener(leptos::ev::keydown, move |ev| {
        if ev.key() == "Escape" && aberta.get_untracked() {
            fechar(false);
        }
    });
    on_cleanup(move || esc.remove());
    Effect::new(move |_| {
        use wasm_bindgen::JsCast;
        if let Some(input) = campo
            .get()
            .and_then(|d| d.query_selector("input").ok().flatten())
            .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
        {
            let _ = input.focus();
        }
    });

    view! {
        <Show when=move || aberta.get()>
            <div class="cel-folha-fundo">
                <div class="cel-folha" role="dialog" aria-modal="true" node_ref=campo
                    aria-label=crate::t!("Confirmar que é você", "Confirm it's you")>
                    <h2>{crate::t!("Confirme que é você", "Confirm it's you")}</h2>
                    <Show when=move || !travou.get() fallback=|| view! {
                        <p class="cel-erro" role="alert">
                            {crate::t!(
                                "Aprovações travadas por PIN errado. Destrave este celular no app do PC.",
                                "Approvals locked by wrong PIN. Unlock this phone in the PC app."
                            )}
                        </p>
                    }>
                        <form class="cel-form" on:submit=conferir>
                            <CampoPin rotulo=crate::t!("PIN", "PIN") valor=pin />
                            <button class="btn btn-primary" type="submit"
                                disabled=move || ocupado.get() || !pin_valido(&pin.get())>
                                {crate::t!("Confirmar", "Confirm")}
                            </button>
                            <button class="btn" type="button" on:click=biometria disabled=ocupado>
                                {crate::t!("Usar biometria", "Use biometrics")}
                            </button>
                        </form>
                    </Show>
                    <Erro erro=aviso />
                    <button class="btn" on:click=move |_| fechar(false)>
                        {move || if travou.get() {
                            crate::t!("Fechar", "Close")
                        } else {
                            crate::t!("Cancelar", "Cancel")
                        }}
                    </button>
                </div>
            </div>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fase_decide_a_tela() {
        let tela = |fase| tela_atual(Some(fase), None);
        assert_eq!(tela("sem_par"), TelaCelular::Parear);
        assert_eq!(tela("esperando_pc"), TelaCelular::EsperandoPc);
        assert_eq!(tela("sem_pin"), TelaCelular::CriarPin);
        assert_eq!(tela("pronto"), TelaCelular::Pronto);
        assert_eq!(tela("outra"), TelaCelular::Carregando);
    }

    #[test]
    fn leitura_que_falha_nao_derruba_o_cockpit() {
        let com_falha = |fase| tela_atual(fase, Some("caiu"));
        assert_eq!(com_falha(Some("pronto")), TelaCelular::Pronto);
        assert_eq!(com_falha(None), TelaCelular::SemEstado("caiu".into()));
        assert_eq!(tela_atual(None, None), TelaCelular::Carregando);
    }

    #[test]
    fn pin_tem_seis_numeros() {
        assert!(pin_valido("012345"));
        for ruim in ["", "12345", "1234567", "12a456", "１２３"] {
            assert!(!pin_valido(ruim), "{ruim}");
        }
        assert!(pins_diferentes("123456", "123457"));
        assert!(!pins_diferentes("123456", "123456"));
        assert!(!pins_diferentes("123456", "1234"), "ainda digitando");
    }

    #[test]
    fn modelo_sai_do_user_agent() {
        let ua = "Mozilla/5.0 (Linux; Android 14; Pixel 8 Build/UD1A; wv) AppleWebKit/537.36";
        assert_eq!(modelo_do_aparelho(ua).as_deref(), Some("Pixel 8"));
        assert_eq!(
            modelo_do_aparelho("Mozilla/5.0 (Linux; Android 10; K)"),
            None
        );
        assert_eq!(modelo_do_aparelho("Mozilla/5.0 (X11; Linux x86_64)"), None);
        assert_eq!(modelo_do_aparelho(""), None);
    }
}
