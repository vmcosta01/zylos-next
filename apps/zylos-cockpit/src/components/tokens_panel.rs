//! Tokens pessoais e cofre do tenant (fase F16, tarefas 16.5 e 16.6).
//!
//! - Tokens: cria (o valor aparece uma vez), lista e revoga `/api/v1/tokens`.
//! - Cofre: guarda e apaga chaves em `/api/v1/cofre` (a lista só traz os nomes).
//!
//! [`validade`] e [`escopos_do_formulario`] são puras e testadas fora do navegador.

use leptos::prelude::*;
use serde_json::{json, Value};

fn txt(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

/// "vence em 12 dias", "venceu" ou "vence hoje", a partir de `expira_em` (segundos Unix).
pub fn validade(expira_em: i64, agora: i64) -> String {
    let dias = (expira_em - agora).div_euclid(86_400);
    match expira_em - agora {
        s if s <= 0 => "venceu".into(),
        _ if dias == 0 => crate::t!("vence hoje", "due today").into(),
        _ if dias == 1 => crate::t!("vence amanhã", "due tomorrow").into(),
        _ => crate::tf!("vence em {dias} dias", "due in {dias} days"),
    }
}

/// Os escopos do pedido: só leitura ou leitura e escrita.
pub fn escopos_do_formulario(so_le: bool) -> Vec<&'static str> {
    if so_le {
        vec!["ler"]
    } else {
        vec!["ler", "escrever"]
    }
}

fn agora() -> i64 {
    (js_sys::Date::now() / 1000.0) as i64
}

#[component]
pub fn PainelTokens() -> impl IntoView {
    let tokens = RwSignal::new(Vec::<Value>::new());
    let chaves = RwSignal::new(Vec::<Value>::new());
    let nome = RwSignal::new(String::new());
    let dias = RwSignal::new("90".to_string());
    let so_le = RwSignal::new(false);
    let novo = RwSignal::new(None::<String>);
    let chave_nome = RwSignal::new(String::new());
    let chave_valor = RwSignal::new(String::new());
    let falha = RwSignal::new(None::<String>);
    let aviso = RwSignal::new(None::<String>);
    let msg = |e: String| crate::ui_error::user_message(&e);

    let carregar = move || {
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::get_json::<Value>("/api/v1/tokens").await {
                Ok(v) => tokens.set(v["tokens"].as_array().cloned().unwrap_or_default()),
                Err(e) => falha.set(Some(msg(e))),
            }
            match crate::gateway_http::get_json::<Value>("/api/v1/cofre").await {
                Ok(v) => chaves.set(v["chaves"].as_array().cloned().unwrap_or_default()),
                Err(e) => falha.set(Some(msg(e))),
            }
        });
    };
    carregar();

    let criar = move |_| {
        let n = nome.get_untracked();
        if n.trim().is_empty() {
            falha.set(Some(
                crate::t!(
                    "Dê um nome ao token (por exemplo, cli do notebook).",
                    "Give the token a name (for example, laptop cli)."
                )
                .into(),
            ));
            return;
        }
        let d: i64 = dias.get_untracked().trim().parse().unwrap_or(90);
        let corpo = json!({
            "nome": n.trim(),
            "escopos": escopos_do_formulario(so_le.get_untracked()),
            "expira_em_dias": d,
        });
        falha.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::post_json_detalhado::<Value, Value>("/api/v1/tokens", &corpo)
                .await
            {
                Ok(v) => {
                    novo.set(Some(txt(&v["token"])));
                    nome.set(String::new());
                }
                Err(e) => falha.set(Some(e)),
            }
            carregar();
        });
    };

    let revogar = move |id: String| {
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::delete_json::<Value, Value>(
                &format!("/api/v1/tokens/{}", crate::auth::url_encode(&id)),
                &json!({}),
            )
            .await
            {
                Ok(_) => aviso.set(Some(crate::t!("Token revogado.", "Token revoked.").into())),
                Err(e) => falha.set(Some(msg(e))),
            }
            carregar();
        });
    };

    let guardar = move |_| {
        let (n, v) = (chave_nome.get_untracked(), chave_valor.get_untracked());
        if n.trim().is_empty() || v.trim().is_empty() {
            falha.set(Some(
                crate::t!(
                    "Nome (como OPENAI_API_KEY) e valor.",
                    "Name (like OPENAI_API_KEY) and value."
                )
                .into(),
            ));
            return;
        }
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::put_json_detalhado::<Value, Value>(
                &format!("/api/v1/cofre/{}", crate::auth::url_encode(n.trim())),
                &json!({"valor": v}),
            )
            .await
            {
                Ok(_) => {
                    aviso.set(Some(
                        crate::t!("Guardado no cofre.", "Saved in the vault.").into(),
                    ));
                    chave_valor.set(String::new());
                }
                Err(e) => falha.set(Some(e)),
            }
            carregar();
        });
    };

    let apagar_chave = move |n: String| {
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::delete_json::<Value, Value>(
                &format!("/api/v1/cofre/{}", crate::auth::url_encode(&n)),
                &json!({}),
            )
            .await
            {
                Ok(_) => aviso.set(Some(
                    crate::t!("Apagado do cofre.", "Deleted from the vault.").into(),
                )),
                Err(e) => falha.set(Some(msg(e))),
            }
            carregar();
        });
    };

    view! {
        <div class="runs-panel">
            <div class="runs-list">
                <div class="runs-head">
                    <h2>{crate::t!("Tokens pessoais", "Personal tokens")}</h2>
                    <button class="btn btn-sm" on:click=move |_| carregar()>{crate::t!("Atualizar", "Refresh")}</button>
                </div>
                <p class="muted">{crate::t!("Para a CLI (zylos-cli login), scripts e clientes MCP. O valor aparece uma vez só.", "For the CLI (zylos-cli login), scripts and MCP clients. The value shows only once.")}</p>
                <input class="input" placeholder={crate::t!("nome (cli do notebook)", "name (laptop cli)")} aria-label={crate::t!("Nome do token", "Token name")}
                    prop:value=move || nome.get() on:input=move |ev| nome.set(event_target_value(&ev)) />
                <label class="muted">{crate::t!("Validade (dias)", "Validity (days)")}
                    <input class="input" type="number" min="1" max="365" aria-label={crate::t!("Validade em dias", "Validity in days")}
                        prop:value=move || dias.get() on:input=move |ev| dias.set(event_target_value(&ev)) />
                </label>
                <label class="muted">
                    <input type="checkbox" prop:checked=move || so_le.get()
                        on:change=move |ev| so_le.set(event_target_checked(&ev)) />
                    {crate::t!(" Só leitura", " Read-only")}
                </label>
                <button class="btn btn-sm btn-primary" on:click=criar>{crate::t!("Criar token", "Create token")}</button>
                {move || novo.get().map(|t| view! {
                    <div class="aviso" role="status">
                        <strong>{crate::t!("Copie agora; ele não aparece de novo:", "Copy it now; it will not show again:")}</strong>
                        <code class="token-novo">{t}</code>
                        <button class="btn btn-sm" on:click=move |_| novo.set(None)>{crate::t!("Já copiei", "I copied it")}</button>
                    </div>
                })}
                {move || tokens.get().into_iter().map(|t| {
                    let id = txt(&t["id"]);
                    let escopos = t["escopos"].as_array().map(|a| a.iter().map(txt).collect::<Vec<_>>().join(", ")).unwrap_or_default();
                    view! {
                        <div class="run-item">
                            <strong>{txt(&t["nome"])}</strong>
                            <span class="muted">{format!("{} · {} · {}", txt(&t["dono"]), escopos, validade(t["expira_em"].as_i64().unwrap_or(0), agora()))}</span>
                            <button class="btn btn-sm btn-danger" on:click=move |_| revogar(id.clone())>{crate::t!("Revogar", "Revoke")}</button>
                        </div>
                    }
                }).collect_view()}

                <div class="runs-head">
                    <h2>{crate::t!("Cofre do tenant", "Tenant vault")}</h2>
                </div>
                <p class="muted">{crate::t!("Chaves de provedor e tokens de integração só deste tenant. A lista mostra só os nomes.", "Provider keys and integration tokens for this tenant only. The list shows only the names.")}</p>
                <input class="input" placeholder="OPENAI_API_KEY" aria-label={crate::t!("Nome da chave", "Key name")}
                    prop:value=move || chave_nome.get() on:input=move |ev| chave_nome.set(event_target_value(&ev)) />
                <input class="input" type="password" autocomplete="off" aria-label={crate::t!("Valor da chave", "Key value")}
                    prop:value=move || chave_valor.get() on:input=move |ev| chave_valor.set(event_target_value(&ev)) />
                <button class="btn btn-sm btn-primary" on:click=guardar>{crate::t!("Guardar", "Save")}</button>
                {move || chaves.get().into_iter().map(|c| {
                    let n = txt(&c["nome"]);
                    view! {
                        <div class="run-item">
                            <strong>{n.clone()}</strong>
                            <button class="btn btn-sm btn-danger" on:click=move |_| apagar_chave(n.clone())>{crate::t!("Apagar", "Delete")}</button>
                        </div>
                    }
                }).collect_view()}
                {move || falha.get().map(|f| view! { <p class="erro" role="alert">{f}</p> })}
                {move || aviso.get().map(|a| view! { <p class="muted" role="status">{a}</p> })}
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validade_em_palavras() {
        let agora = 1_000_000;
        assert_eq!(validade(agora - 1, agora), "venceu");
        assert_eq!(validade(agora + 3600, agora), "vence hoje");
        assert_eq!(validade(agora + 86_400 + 10, agora), "vence amanhã");
        assert_eq!(
            validade(agora + 12 * 86_400 + 10, agora),
            "vence em 12 dias"
        );
    }

    #[test]
    fn escopos() {
        assert_eq!(escopos_do_formulario(true), vec!["ler"]);
        assert_eq!(escopos_do_formulario(false), vec!["ler", "escrever"]);
    }
}
