//! Seletor do modo de permissão no chat (F37.4), ao lado do seletor de modelo.
//!
//! - O modo diz quanto o agente pode fazer sem parar para perguntar: manual, aceitar edições,
//!   só planejar, automático ou sem perguntar.
//! - Comandos no chat: `/modo` (lista), `/modo nome` (troca o modo do seletor), `/modo padrao`
//!   (volta ao padrão do bot). `/modo X faça tal coisa` e `/plano tal coisa` ficam com
//!   `anexos::separar_modo`: valem só para aquela mensagem e não mudam o seletor.
//! - A escolha vale por bot, fica guardada neste navegador e vai em cada mensagem como `modo`
//!   no corpo de `POST /api/v1/bots/:nome/executar`; um `modo` já posto pela própria mensagem
//!   (prefixo `/plano` ou `/modo x`) vale mais.
//!
//! Afrouxar o modo (no começo ou numa execução parada, `POST /api/v1/execucoes/:id/modo`) só o
//! dono ou um admin pode; o gateway responde 403 para os outros.
//!
//! Rascunho: GPTAstra (GhostCLI); ajustes na integração.

use leptos::prelude::*;
use serde_json::Value;

use crate::contrato::Modo;

fn sem_acento(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

/// O modo pelo nome digitado: a chave, o rótulo, com ou sem acento, `-` ou espaço por `_`, e
/// os nomes em inglês do Claude Code.
pub fn achar_modo(pedido: &str) -> Option<&'static str> {
    let p = sem_acento(&pedido.trim().to_lowercase()).replace([' ', '-'], "_");
    let chave = match p.as_str() {
        "manual" | "default" | "perguntar_antes_de_mudar" => "manual",
        "aceitar_edicoes" | "edicoes" | "acceptedits" | "accept_edits" => "aceitar_edicoes",
        "plano" | "plan" | "so_planejar" | "planejar" => "plano",
        "automatico" | "auto" => "automatico",
        "sem_perguntar" | "dontask" | "dont_ask" => "sem_perguntar",
        "sem_supervisao" | "sem_supervisao_humana" => "sem_supervisao",
        _ => return None,
    };
    Some(chave)
}

/// O rótulo de um modo, pela lista do gateway; desconhecido = "Padrão do bot".
pub fn rotulo_modo(modos: &[Modo], chave: &str) -> String {
    modos
        .iter()
        .find(|m| m.chave == chave)
        .map(|m| m.rotulo.clone())
        .unwrap_or_else(|| "Padrão do bot".into())
}

fn explicacao(modos: &[Modo], chave: &str) -> String {
    modos
        .iter()
        .find(|m| m.chave == chave)
        .map(|m| m.descricao.clone())
        .unwrap_or_default()
}

fn eh_padrao(t: &str) -> bool {
    matches!(
        sem_acento(&t.trim().to_lowercase()).as_str(),
        "padrao" | "do bot" | "do_bot"
    )
}

/// Um comando com barra que mexe no modo do seletor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComandoModo {
    /// `/modo` sozinho: mostra os modos e o atual.
    Listar,
    /// `/modo x`: troca o modo do seletor; `None` = volta ao padrão do bot.
    Modo(Option<&'static str>),
}

/// Lê `/modo` só quando ele muda o seletor: sozinho, com um modo e nada mais, ou `padrao`.
/// `/modo manual faça X` e `/plano faça X` dão `None` (valem só para aquela mensagem).
pub fn comando(texto: &str) -> Option<ComandoModo> {
    let t = texto.trim();
    let (cabeca, resto) = match t.split_once(char::is_whitespace) {
        Some((c, r)) => (c, r.trim()),
        None => (t, ""),
    };
    if !cabeca.eq_ignore_ascii_case("/modo") {
        return None;
    }
    if resto.is_empty() {
        return Some(ComandoModo::Listar);
    }
    if eh_padrao(resto) {
        return Some(ComandoModo::Modo(None));
    }
    // Um nome de modo inteiro (pode ter espaço, como "aceitar edições"); com tarefa depois,
    // é modo de uma mensagem só.
    achar_modo(resto).map(|m| ComandoModo::Modo(Some(m)))
}

/// O aviso embaixo do seletor. `None` = nada a dizer.
pub fn aviso(chave: &str) -> Option<&'static str> {
    match chave {
        "automatico" => Some(
            "Neste modo o revisor automático aprova sozinho o que for de risco baixo; confira as \
             mudanças depois. Só o dono ou um admin pode escolher este modo.",
        ),
        "sem_perguntar" => Some(
            "Neste modo o zylos não para para te perguntar: o que pediria aprovação é negado. \
             Só o dono ou um admin pode escolher este modo.",
        ),
        "sem_supervisao" => Some(
            "Neste modo os bots trabalham sem te perguntar. Os passos graves que você não \
             liberou em Preferências ainda pedem o seu sim. Só o dono ou um admin pode \
             escolher este modo.",
        ),
        _ => None,
    }
}

const CHAVE_LOCAL: &str = "zylos.modo.";

fn ler_local(bot: &str) -> Option<String> {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())?
        .get_item(&format!("{CHAVE_LOCAL}{bot}"))
        .ok()
        .flatten()
        .filter(|v| achar_modo(v).is_some())
}

fn gravar_local(bot: &str, modo: Option<&str>) {
    if let Some(st) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let k = format!("{CHAVE_LOCAL}{bot}");
        let _ = match modo {
            Some(m) => st.set_item(&k, m),
            None => st.remove_item(&k),
        };
    }
}

/// O modo escolhido no seletor, por bot.
#[derive(Clone, Copy)]
pub struct EscolhaModo {
    pub bot: RwSignal<Option<String>>,
    pub modo: RwSignal<Option<String>>,
}

impl EscolhaModo {
    pub fn nova() -> Self {
        EscolhaModo {
            bot: RwSignal::new(None),
            modo: RwSignal::new(None),
        }
    }

    /// Troca de bot: lê a escolha guardada dele.
    pub fn trocar_bot(self, bot: Option<String>) {
        if self.bot.get_untracked() == bot {
            return;
        }
        self.modo.set(bot.as_deref().and_then(ler_local));
        self.bot.set(bot);
    }

    /// O modo deste momento, para a mensagem que está saindo.
    pub fn agora(self) -> Option<String> {
        self.modo.get_untracked()
    }

    pub fn definir(self, modo: Option<String>) {
        let modo = modo.and_then(|m| achar_modo(&m)).map(str::to_string);
        self.modo.set(modo.clone());
        if let Some(b) = self.bot.get_untracked() {
            gravar_local(&b, modo.as_deref());
        }
    }

    /// Executa um comando com barra; devolve o texto que aparece no chat.
    pub fn executar(self, c: ComandoModo) -> String {
        match c {
            ComandoModo::Listar => texto_da_lista(
                &crate::contrato::agora().modos,
                self.modo.get_untracked().as_deref(),
            ),
            ComandoModo::Modo(None) => {
                self.definir(None);
                "Pronto: o modo volta ao padrão do bot.".into()
            }
            ComandoModo::Modo(Some(m)) => {
                self.definir(Some(m.to_string()));
                let modos = &crate::contrato::agora().modos;
                let mut s = format!(
                    "Pronto: modo \"{}\". {}",
                    rotulo_modo(modos, m),
                    explicacao(modos, m)
                );
                if let Some(a) = aviso(m) {
                    s.push(' ');
                    s.push_str(a);
                }
                s
            }
        }
    }
}

/// Põe o modo escolhido no corpo do `executar`, sem passar por cima do da própria mensagem.
pub fn aplicar(modo: Option<&str>, corpo: &mut Value) {
    if let (Some(m), Some(obj)) = (modo, corpo.as_object_mut()) {
        obj.entry("modo")
            .or_insert_with(|| Value::String(m.to_string()));
    }
}

/// A lista dos modos em texto, com o atual marcado.
pub fn texto_da_lista(modos: &[Modo], atual: Option<&str>) -> String {
    let mut s = format!(
        "Modo atual: {}.\nModos:",
        atual
            .map(|a| rotulo_modo(modos, a))
            .unwrap_or_else(|| "Padrão do bot".into())
    );
    for m in modos {
        let marca = if atual == Some(m.chave.as_str()) {
            " (atual)"
        } else {
            ""
        };
        s.push_str(&format!("\n• {}{marca}: {}", m.rotulo, m.descricao));
    }
    s.push_str(
        "\nPara trocar: /modo plano. Para voltar ao do bot: /modo padrao. Só para uma \
         mensagem: /plano faça X ou /modo manual faça X.",
    );
    s
}

/// Troca o modo de uma execução parada esperando você: `POST /api/v1/execucoes/:id/modo`.
/// Devolve a descrição do modo que ficou.
pub async fn trocar_modo_da_execucao(id: &str, modo: &str) -> Result<String, String> {
    let url = crate::gateway_http::api_url(&format!(
        "/api/v1/execucoes/{}/modo",
        crate::auth::url_encode(id)
    ))?;
    let corpo = serde_json::json!({ "modo": modo });
    let resp = crate::auth::authed(gloo_net::http::Request::post(&url))
        .header("Content-Type", "application/json")
        .body(serde_json::to_string(&corpo).map_err(|e| e.to_string())?)
        .map_err(|e| format!("request error: {e}"))?
        .send()
        .await
        .map_err(|e| format!("fetch error: {e}"))?;
    match resp.status() {
        409 => {
            return Err(
                "Só dá para trocar o modo quando a execução está parada esperando você.".into(),
            )
        }
        403 => return Err("Só o dono ou um admin pode afrouxar o modo.".into()),
        s if !(200..300).contains(&s) => {
            let t = resp.text().await.unwrap_or_default();
            return Err(format!("HTTP {s}: {t}"));
        }
        _ => {}
    }
    let json: Value = resp.json().await.map_err(|e| format!("json parse: {e}"))?;
    Ok(json["descricao"]
        .as_str()
        .unwrap_or("modo trocado")
        .to_string())
}

/// O seletor compacto no chat: "Padrão do bot" e os modos, com o aviso embaixo.
#[component]
pub fn SeletorModo(escolha: EscolhaModo) -> impl IntoView {
    let opcoes = move || {
        let atual = escolha.modo.get();
        let itens = crate::contrato::atual()
            .modos
            .iter()
            .map(|m| {
                let sel = atual.as_deref() == Some(m.chave.as_str());
                view! { <option value=m.chave.clone() title=m.descricao.clone() selected=sel>{m.rotulo.clone()}</option> }
            })
            .collect_view();
        view! {
            <option value="" selected=atual.is_none()>{crate::t!("Padrão do bot", "Bot default")}</option>
            {itens}
        }
    };
    let titulo = move || {
        escolha
            .modo
            .get()
            .map(|m| explicacao(&crate::contrato::atual().modos, &m))
            .unwrap_or_else(|| "Quanto o agente pode fazer sem parar para perguntar".into())
    };
    let aviso_atual = move || escolha.modo.get().and_then(|m| aviso(&m));
    view! {
        <div class="model-picker seletor-modo" role="group" aria-label={crate::t!("Modo de permissão", "Permission mode")}>
            <label class="model-picker-item" title=titulo>
                <i class="ph ph-shield-check" aria-hidden="true"></i>
                <select
                    class="input input-sm"
                    aria-label={crate::t!("Modo de permissão", "Permission mode")}
                    on:change=move |ev| {
                        let v = event_target_value(&ev);
                        escolha.definir((!v.is_empty()).then_some(v));
                    }
                >{opcoes}</select>
            </label>
            {move || aviso_atual().map(|a| view! { <p class="model-picker-warning" role="status"><i class="ph ph-warning" aria-hidden="true"></i> " " {a}</p> })}
        </div>
    }
}

/// Na execução ao vivo parada esperando alguém: escolher outro modo e trocar.
#[component]
pub fn TrocarModoExecucao(id: String, modo_atual: Option<String>) -> impl IntoView {
    let escolhido = RwSignal::new(
        modo_atual
            .as_deref()
            .and_then(achar_modo)
            .unwrap_or("aceitar_edicoes")
            .to_string(),
    );
    let mensagem = RwSignal::new(None::<String>);
    let ocupado = RwSignal::new(false);
    let trocar = move |_| {
        if ocupado.get_untracked() {
            return;
        }
        ocupado.set(true);
        mensagem.set(None);
        let id = id.clone();
        let modo = escolhido.get_untracked();
        wasm_bindgen_futures::spawn_local(async move {
            let r = trocar_modo_da_execucao(&id, &modo).await;
            mensagem.set(Some(match r {
                Ok(d) => format!("Modo trocado: {d}"),
                Err(e) => e,
            }));
            ocupado.set(false);
        });
    };
    view! {
        <div class="model-picker seletor-modo" role="group" aria-label={crate::t!("Trocar o modo de permissão", "Change the permission mode")}>
            <label class="model-picker-item">
                <i class="ph ph-shield-check" aria-hidden="true"></i>
                <select
                    class="input input-sm"
                    aria-label={crate::t!("Novo modo", "New mode")}
                    on:change=move |ev| escolhido.set(event_target_value(&ev))
                >
                    {move || {
                        let atual = escolhido.get();
                        crate::contrato::atual()
                            .modos
                            .iter()
                            .map(|m| view! { <option value=m.chave.clone() title=m.descricao.clone() selected=atual == m.chave>{m.rotulo.clone()}</option> })
                            .collect_view()
                    }}
                </select>
            </label>
            <button class="btn btn-sm" on:click=trocar disabled=move || ocupado.get()>
                {crate::t!("Trocar modo", "Change mode")}
            </button>
            {move || mensagem.get().map(|m| view! { <p class="model-picker-warning" role="status">{m}</p> })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acha_o_modo_pelo_nome() {
        assert_eq!(achar_modo("manual"), Some("manual"));
        assert_eq!(achar_modo("  Plan "), Some("plano"));
        assert_eq!(achar_modo("aceitar-edições"), Some("aceitar_edicoes"));
        assert_eq!(achar_modo("Aceitar edições"), Some("aceitar_edicoes"));
        assert_eq!(achar_modo("edições"), Some("aceitar_edicoes"));
        assert_eq!(achar_modo("Automático"), Some("automatico"));
        assert_eq!(achar_modo("dontAsk"), Some("sem_perguntar"));
        assert_eq!(achar_modo("default"), Some("manual"));
        assert_eq!(achar_modo("acceptEdits"), Some("aceitar_edicoes"));
        assert_eq!(achar_modo("Só planejar"), Some("plano"));
        assert_eq!(achar_modo("enorme"), None);
        let modos = crate::contrato::exemplo().modos;
        assert_eq!(rotulo_modo(&modos, "sem_perguntar"), "Sem perguntar");
        assert_eq!(rotulo_modo(&modos, "inventado"), "Padrão do bot");
    }

    #[test]
    fn le_os_comandos() {
        assert_eq!(comando("/modo"), Some(ComandoModo::Listar));
        assert_eq!(comando("  /MODO "), Some(ComandoModo::Listar));
        assert_eq!(comando("/modo padrão"), Some(ComandoModo::Modo(None)));
        assert_eq!(
            comando("/modo plano"),
            Some(ComandoModo::Modo(Some("plano")))
        );
        assert_eq!(
            comando("/modo aceitar edições"),
            Some(ComandoModo::Modo(Some("aceitar_edicoes")))
        );
        // Modo de uma mensagem só: fica com `anexos::separar_modo`.
        assert_eq!(comando("/modo manual faça X"), None);
        assert_eq!(comando("/plano arrume o README"), None);
        assert_eq!(comando("/modelo"), None);
        assert_eq!(comando("qual /modo usar?"), None);
        assert_eq!(comando("/modos"), None);
        assert_eq!(comando("/modo enorme"), None);
    }

    #[test]
    fn aplicar_nao_passa_por_cima_do_modo_da_mensagem() {
        let mut corpo = serde_json::json!({"tarefa": "faça"});
        aplicar(Some("automatico"), &mut corpo);
        assert_eq!(corpo["modo"], "automatico");
        let mut corpo = serde_json::json!({"tarefa": "faça", "modo": "plano"});
        aplicar(Some("automatico"), &mut corpo);
        assert_eq!(corpo["modo"], "plano");
        let mut corpo = serde_json::json!({"tarefa": "faça"});
        aplicar(None, &mut corpo);
        assert!(corpo.get("modo").is_none());
    }

    #[test]
    fn avisos_e_lista() {
        assert!(aviso("automatico").is_some());
        assert!(aviso("sem_perguntar").unwrap().contains("não para"));
        assert!(aviso("manual").is_none());
        let l = texto_da_lista(&crate::contrato::exemplo().modos, Some("plano"));
        assert!(l.contains("Só planejar (atual)"));
        assert!(l.starts_with("Modo atual: Só planejar."));
    }
}
