//! Cartão "Processos do PJe" (F85.1), na aba Tokens e cofre: guarda o acesso ao tribunal no cofre,
//! libera processo sigiloso e manda tentar de novo depois de senha recusada.

use leptos::prelude::*;
use serde_json::{json, Value};

use crate::auth::url_encode;
use crate::gateway_http::{delete_json, get_json, post_json_detalhado, put_json_detalhado};

#[derive(Clone, Debug, PartialEq)]
struct Liberacao {
    numero: String,
    quem: String,
    quando: String,
    motivo: String,
}

#[component]
pub fn CartaoPje() -> impl IntoView {
    let cpf = RwSignal::new(String::new());
    let senha = RwSignal::new(String::new());
    let url_1g = RwSignal::new(String::new());
    let url_2g = RwSignal::new(String::new());
    let numero = RwSignal::new(String::new());
    let motivo = RwSignal::new(String::new());
    let falha = RwSignal::new(Option::<String>::None);
    let trava = RwSignal::new(false);
    let guardado = RwSignal::new(false);
    let liberacoes = RwSignal::new(Vec::<Liberacao>::new());

    let carregar = move || {
        wasm_bindgen_futures::spawn_local(async move {
            match get_json::<Value>("/api/v1/pje").await {
                Ok(v) => {
                    trava.set(!v["trava"].is_null());
                    let lista = v["liberacoes"].as_array().cloned().unwrap_or_default();
                    let campo = |l: &Value, c: &str| l[c].as_str().unwrap_or_default().to_string();
                    liberacoes.set(
                        lista
                            .iter()
                            .map(|l| Liberacao {
                                numero: campo(l, "numero"),
                                quem: campo(l, "quem"),
                                quando: campo(l, "quando"),
                                motivo: campo(l, "motivo"),
                            })
                            .collect(),
                    );
                }
                Err(e) => falha.set(Some(mensagem(&e))),
            }
        });
    };

    let guardar = move |_| {
        let campos = [
            ("PJE_CPF", cpf),
            ("PJE_SENHA", senha),
            ("PJE_URL_1G", url_1g),
            ("PJE_URL_2G", url_2g),
        ];
        falha.set(None);
        guardado.set(false);
        wasm_bindgen_futures::spawn_local(async move {
            let mut algum = false;
            for (nome, campo) in campos {
                let valor = valor_do_campo(nome, &campo.get_untracked());
                if valor.is_empty() {
                    continue;
                }
                let caminho = format!("/api/v1/cofre/{nome}?testar=nao");
                match put_json_detalhado::<Value, Value>(&caminho, &json!({"valor": valor})).await {
                    Ok(_) => campo.set(String::new()),
                    Err(e) => return falha.set(Some(mensagem(&e))),
                }
                algum = true;
            }
            guardado.set(algum);
        });
    };

    let tentar_de_novo = move |_| {
        wasm_bindgen_futures::spawn_local(async move {
            match post_json_detalhado::<Value, Value>("/api/v1/pje/tentar-de-novo", &json!({}))
                .await
            {
                Ok(_) => {
                    falha.set(None);
                    carregar();
                }
                Err(e) => falha.set(Some(mensagem(&e))),
            }
        });
    };

    let liberar = move |_| {
        let numero_v = numero.get_untracked();
        let motivo_v = motivo.get_untracked();
        if numero_v.trim().is_empty() || motivo_v.trim().is_empty() {
            return;
        }
        wasm_bindgen_futures::spawn_local(async move {
            let caminho = format!("/api/v1/pje/liberacoes/{}", url_encode(&numero_v));
            match put_json_detalhado::<Value, Value>(&caminho, &json!({"motivo": motivo_v})).await {
                Ok(_) => {
                    falha.set(None);
                    numero.set(String::new());
                    motivo.set(String::new());
                    carregar();
                }
                Err(e) => falha.set(Some(mensagem(&e))),
            }
        });
    };

    let revogar = move |numero_item: String| {
        wasm_bindgen_futures::spawn_local(async move {
            let caminho = format!("/api/v1/pje/liberacoes/{}", url_encode(&numero_item));
            match delete_json::<Value, Value>(&caminho, &json!({})).await {
                Ok(_) => {
                    falha.set(None);
                    carregar();
                }
                Err(e) => falha.set(Some(mensagem(&e))),
            }
        });
    };

    carregar();

    view! {
      <>
        <div class="runs-head">
          <h2>{crate::t!("Processos do PJe", "PJe cases")}</h2>
        </div>
        <p class="muted">
          {crate::t!("O zylos lê os processos pelo serviço oficial do tribunal, só leitura; não abre intimação e não protocola.", "Zylos reads processes through the court's official service, read-only; it does not open notices and does not file documents.")}
        </p>
        {move || falha.get().map(|f| view! { <p class="erro" role="alert">{f}</p> })}
        {move || trava.get().then(|| view! {
          <div class="aviso" role="alert">
            <p>{crate::t!("O tribunal recusou a senha. O zylos parou para não bloquear seu acesso. Confira o CPF e a senha antes.", "The court rejected the password. Zylos stopped so it does not lock your access. Check the CPF and password first.")}</p>
            <button class="btn btn-sm btn-primary" type="button" on:click=tentar_de_novo>
              {crate::t!("Tentar de novo", "Try again")}
            </button>
          </div>
        })}
        <label class="muted">{crate::t!("CPF", "CPF")}</label>
        <input class="input" type="text" inputmode="numeric" aria-label={crate::t!("CPF", "CPF")} prop:value=move || cpf.get() on:input=move |ev| cpf.set(event_target_value(&ev)) />
        <label class="muted">{crate::t!("Senha do PJe", "PJe password")}</label>
        <input class="input" type="password" autocomplete="off" aria-label={crate::t!("Senha do PJe", "PJe password")} prop:value=move || senha.get() on:input=move |ev| senha.set(event_target_value(&ev)) />
        <label class="muted">{crate::t!("Endereço do 1º grau", "First-instance address")}</label>
        <input class="input" type="text" aria-label={crate::t!("Endereço do 1º grau", "First-instance address")} prop:value=move || url_1g.get() on:input=move |ev| url_1g.set(event_target_value(&ev)) />
        <label class="muted">{crate::t!("Endereço do 2º grau", "Second-instance address")}</label>
        <input class="input" type="text" aria-label={crate::t!("Endereço do 2º grau", "Second-instance address")} prop:value=move || url_2g.get() on:input=move |ev| url_2g.set(event_target_value(&ev)) />
        <p class="muted">{crate::t!("O endereço do serviço MNI informado pelo tribunal, terminado em .jus.br. Campo vazio não muda o que já está guardado.", "The MNI service address given by the court, ending in .jus.br. An empty field keeps what is already stored.")}</p>
        <button class="btn btn-sm btn-primary" type="button" on:click=guardar>
          {crate::t!("Guardar", "Save")}
        </button>
        {move || guardado.get().then(|| view! { <p class="muted" role="status">{crate::t!("Guardado no cofre.", "Saved to the vault.")}</p> })}
        <h3>{crate::t!("Processos em segredo de justiça", "Processes under seal")}</h3>
        <p class="muted">{crate::t!("O texto liberado passa pela máscara antes de ir ao modelo.", "Released text passes through the mask before going to the model.")}</p>
        <label class="muted">{crate::t!("Número do processo", "Process number")}</label>
        <input class="input" type="text" aria-label={crate::t!("Número do processo", "Process number")} prop:value=move || numero.get() on:input=move |ev| numero.set(event_target_value(&ev)) />
        <label class="muted">{crate::t!("Motivo", "Reason")}</label>
        <input class="input" type="text" aria-label={crate::t!("Motivo", "Reason")} prop:value=move || motivo.get() on:input=move |ev| motivo.set(event_target_value(&ev)) />
        <button class="btn btn-sm btn-primary" type="button" on:click=liberar>
          {crate::t!("Liberar", "Release")}
        </button>
        {move || liberacoes.get().into_iter().map(|item| {
          let numero_item = item.numero.clone();
          view! {
            <div class="run-item">
              <strong>{item.numero}</strong>
              <span class="muted">{item.quem}</span>
              <span class="muted">{item.quando}</span>
              <span class="muted">{item.motivo}</span>
              <button class="btn btn-sm btn-danger" type="button" on:click=move |_| revogar(numero_item.clone())>
                {crate::t!("Revogar", "Revoke")}
              </button>
            </div>
          }
        }).collect::<Vec<_>>()}
      </>
    }
}

/// O motivo que o gateway deu vai como veio; código HTTP solto e falha de rede viram frase.
fn mensagem(erro: &str) -> String {
    let rede = ["Failed to fetch", "NetworkError", "fetch error"];
    if erro.starts_with("HTTP ") || rede.iter().any(|r| erro.contains(r)) {
        return crate::ui_error::user_message(erro);
    }
    erro.to_string()
}

/// A senha vai como foi digitada; o CPF, só com os dígitos; o resto, sem espaços nas pontas.
fn valor_do_campo(nome: &str, digitado: &str) -> String {
    match nome {
        "PJE_CPF" => digitado.chars().filter(char::is_ascii_digit).collect(),
        "PJE_SENHA" => digitado.to_string(),
        _ => digitado.trim().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::{mensagem, valor_do_campo};

    #[test]
    fn erro_do_navegador_vira_frase_e_motivo_do_gateway_fica() {
        let cru = r#"JsError(JsError { name: "TypeError", message: "Failed to fetch" })"#;
        assert_eq!(mensagem(cru), "Gateway indisponível. Verifique a conexão.");
        assert!(!mensagem("HTTP 503").starts_with("HTTP"));
        let motivo = "o endereço do PJe precisa terminar em .jus.br";
        assert_eq!(mensagem(motivo), motivo);
    }

    #[test]
    fn valor_de_cada_campo() {
        assert_eq!(valor_do_campo("PJE_CPF", "529.982.247-25"), "52998224725");
        assert_eq!(valor_do_campo("PJE_SENHA", " a b "), " a b ");
        assert_eq!(
            valor_do_campo("PJE_URL_1G", " https://x.jus.br "),
            "https://x.jus.br"
        );
    }
}
