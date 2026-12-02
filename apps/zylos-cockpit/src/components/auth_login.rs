//! Login/Register UI component for the cockpit.

use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AuthResponse {
    access_token: String,
    token_type: String,
    expires_in: i64,
}

/// Login form component with tenant-aware authentication.
#[component]
pub fn LoginForm() -> impl IntoView {
    let user_id = RwSignal::new(String::new());
    let tenant_id = RwSignal::new(String::from("tenant-default"));
    let name = RwSignal::new(String::new());
    // F11.11.8: emissão de token exige a credencial de bootstrap do gateway.
    let credential = RwSignal::new(String::new());
    let error_msg = RwSignal::new(None::<String>);
    let is_loading = RwSignal::new(false);
    let token = RwSignal::new(None::<String>);

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        error_msg.set(None);
        is_loading.set(true);

        let uid = user_id.get();
        let tid = tenant_id.get();
        let n = name.get();
        let cred = credential.get();

        spawn_local(async move {
            let body = serde_json::json!({
                "user_id": uid,
                "tenant_id": tid,
                "roles": ["editor"],
                "name": if n.is_empty() { None } else { Some(n) },
            });

            let url = match crate::gateway_config::gateway_base() {
                Some(base) => crate::gateway_config::join_url(&base, "/api/v1/auth/login"),
                None => "/api/v1/auth/login".to_string(),
            };
            let req = gloo_net::http::Request::post(&url)
                .header("Content-Type", "application/json")
                .header("Authorization", &format!("Bearer {}", cred))
                .body(body.to_string());

            let resp = match req {
                Ok(r) => r.send().await,
                Err(e) => {
                    error_msg.set(Some(format!("Failed to build request: {}", e)));
                    is_loading.set(false);
                    return;
                }
            };

            match resp {
                Ok(r) if r.ok() => {
                    if let Ok(auth) = r.json::<AuthResponse>().await {
                        token.set(Some(auth.access_token.clone()));
                        // Persiste o token (localStorage['zylos_token']) para as chamadas seguintes
                        crate::auth::set_token(&auth.access_token);
                        if let Some(storage) =
                            web_sys::window().and_then(|w| w.local_storage().ok().flatten())
                        {
                            let _ = storage.set_item("tenant_id", &tid);
                        }
                        if let Some(set_logged) = use_context::<RwSignal<bool>>() {
                            set_logged.set(true);
                        }
                        is_loading.set(false);
                    } else {
                        error_msg.set(Some("Failed to parse auth response".into()));
                        is_loading.set(false);
                    }
                }
                Ok(r) => {
                    error_msg.set(Some(format!("Login failed: HTTP {}", r.status())));
                    is_loading.set(false);
                }
                Err(e) => {
                    error_msg.set(Some(format!("Network error: {}", e)));
                    is_loading.set(false);
                }
            }
        });
    };

    view! {
        <div class="auth-container">
            <h2>{crate::t!("Entrar no Zylos", "Zylos Login")}</h2>
            {move || {
                if let Some(t) = token.get() {
                    view! {
                        <div class="auth-success">
                            <p>{crate::t!("Autenticado", "Authenticated successfully")}</p>
                            <p class="token-preview">{crate::tf!("Token: {}...", "Token: {}...", &t[..20.min(t.len())])}</p>
                        </div>
                    }.into_any()
                } else {
                    view! {
                        <form on:submit=on_submit>
                            <label for="auth-user-id">{crate::t!("ID do usuário", "User ID")}</label>
                            <input
                                id="auth-user-id"
                                type="text"
                                prop:value=move || user_id.get()
                                on:input=move |ev| user_id.set(event_target_value(&ev))
                                placeholder="user-001"
                                required=true
                            />

                            <label for="auth-tenant">{crate::t!("Tenant", "Tenant")}</label>
                            <input
                                id="auth-tenant"
                                type="text"
                                prop:value=move || tenant_id.get()
                                on:input=move |ev| tenant_id.set(event_target_value(&ev))
                                placeholder="tenant-default"
                                required=true
                            />

                            <label for="auth-credential">{crate::t!("Credencial de acesso", "Access credential")}</label>
                            <input
                                id="auth-credential"
                                type="password"
                                autocomplete="off"
                                prop:value=move || credential.get()
                                on:input=move |ev| credential.set(event_target_value(&ev))
                                required=true
                            />

                            <label for="auth-name">{crate::t!("Nome de exibição (opcional)", "Display Name (optional)")}</label>
                            <input
                                id="auth-name"
                                type="text"
                                prop:value=move || name.get()
                                on:input=move |ev| name.set(event_target_value(&ev))
                                placeholder="Alice"
                            />

                            <button type="submit" disabled=move || is_loading.get()>
                                {move || if is_loading.get() { {crate::t!("Entrando...", "Signing in...")} } else { {crate::t!("Entrar", "Sign In")} }}
                            </button>

                            {move || {
                                if let Some(err) = error_msg.get() {
                                    view! { <p class="auth-error">{err}</p> }.into_any()
                                } else {
                                    ().into_any()
                                }
                            }}
                        </form>
                    }.into_any()
                }
            }}
        </div>
    }
}

/// Botão Login/Sair no header; abre o [`LoginForm`] num modal.
#[component]
pub fn AuthHeaderButton() -> impl IntoView {
    let logged_in = RwSignal::new(crate::auth::token().is_some());
    provide_context(logged_in);
    let open = RwSignal::new(false);

    view! {
        <button
            class="auth-header-btn"
            on:click=move |_| {
                if logged_in.get_untracked() {
                    crate::auth::clear_token();
                    logged_in.set(false);
                } else {
                    open.set(true);
                }
            }
        >
            {move || if logged_in.get() { {crate::t!("Sair", "Sign out")} } else { {crate::t!("Login", "Login")} }}
        </button>
        {move || {
            (open.get() && !logged_in.get()).then(|| view! {
                <div class="auth-modal" role="dialog" aria-modal="true" aria-label={crate::t!("Login", "Login")}>
                    <div class="auth-modal-content">
                        <button class="auth-modal-close" aria-label={crate::t!("Fechar", "Close")} on:click=move |_| open.set(false)>"×"</button>
                        <LoginForm />
                    </div>
                </div>
            })
        }}
    }
}
