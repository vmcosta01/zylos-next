//! F37.1: PRs da fila esperando o sim do Victor, lidos de `GET /api/v1/prs/estado`.
//!
//! - "Pedir no Telegram" manda de novo o pedido com os botões (não aprova nada).
//! - "Aprovar aqui" só aparece no app de desktop: abre a janela de confirmação do Windows
//!   (comando `aprovar_pr`), e só o app tem o segredo que a rota de sim exige.
//! - Fila desligada, sem permissão ou sem pedidos: a seção não aparece.

use leptos::prelude::*;
use serde::Deserialize;
use std::collections::BTreeMap;
use wasm_bindgen_futures::spawn_local;

/// Espelha `zylos_prs::estado::Pedido` (o cockpit roda em WASM e não depende do crate).
#[derive(Debug, Clone, Deserialize, PartialEq)]
struct PedidoSim {
    numero: u64,
    sha: String,
    titulo: String,
    #[serde(default)]
    motivos: Vec<String>,
    #[serde(default)]
    quando: String,
}

/// A parte de `/prs/estado` que o cockpit usa. A chave do mapa chega como texto no JSON.
#[derive(Debug, Clone, Default, Deserialize)]
struct EstadoFila {
    #[serde(default)]
    pedidos: BTreeMap<String, PedidoSim>,
}

/// Lista de PRs esperando o sim, com os botões de pedir e (no desktop) aprovar.
#[component]
pub fn PrsEsperandoSim() -> impl IntoView {
    let pedidos = RwSignal::new(Vec::<PedidoSim>::new());
    let recarregar = Callback::new(move |()| {
        spawn_local(async move {
            let estado = crate::gateway_http::get_json::<EstadoFila>("/api/v1/prs/estado")
                .await
                .unwrap_or_default();
            pedidos.set(estado.pedidos.into_values().collect());
        });
    });
    recarregar.run(());
    let no_desktop = crate::nativo::no_desktop();

    move || {
        let lista = pedidos.get();
        if lista.is_empty() {
            return ().into_any();
        }
        let explicacao = if no_desktop {
            crate::t!(
                "Aprovar aqui abre uma janela de confirmação do Windows.",
                "Approve here opens a Windows confirmation dialog."
            )
        } else {
            crate::t!(
                "O sim vem pelo botão do Telegram.",
                "Approval comes from the Telegram button."
            )
        };
        view! {
            <section class="prs-esperando-sim">
                <h3>{crate::t!("PRs esperando o seu sim", "PRs waiting for your approval")}</h3>
                <p class="muted">{explicacao}</p>
                {lista
                    .into_iter()
                    .map(|p| view! { <CartaoPr pedido=p recarregar=recarregar no_desktop=no_desktop /> })
                    .collect::<Vec<_>>()}
            </section>
        }
        .into_any()
    }
}

/// Um PR esperando o sim: título, commit, motivos, botões e a linha de status.
#[component]
fn CartaoPr(pedido: PedidoSim, recarregar: Callback<()>, no_desktop: bool) -> impl IntoView {
    let status = RwSignal::new(String::new());
    let ocupado = RwSignal::new(false);
    let PedidoSim {
        numero,
        sha,
        titulo,
        motivos,
        quando,
    } = pedido;
    let cabecalho = format!("#{numero} {titulo}");
    let mut commit = format!("commit {}", sha.chars().take(12).collect::<String>());
    // `quando` é ISO 8601; os 16 primeiros caracteres bastam (AAAA-MM-DDTHH:MM).
    if !quando.is_empty() {
        commit.push_str(" · ");
        commit.push_str(
            &quando
                .chars()
                .take(16)
                .collect::<String>()
                .replace('T', " "),
        );
    }
    let itens = motivos
        .into_iter()
        .map(|m| view! { <li>{m}</li> })
        .collect::<Vec<_>>();

    let pedir = move |_| {
        if ocupado.get_untracked() {
            return;
        }
        ocupado.set(true);
        spawn_local(async move {
            let r = crate::gateway_http::post_json::<serde_json::Value, serde_json::Value>(
                &format!("/api/v1/prs/{numero}/pedir"),
                &serde_json::json!({}),
            )
            .await;
            status.set(match r {
                Ok(v) => v["texto"]
                    .as_str()
                    .unwrap_or(crate::t!("Pedido mandado.", "Request sent."))
                    .to_string(),
                Err(e) => e,
            });
            ocupado.set(false);
        });
    };

    let aprovar = move |_| {
        if ocupado.get_untracked() {
            return;
        }
        ocupado.set(true);
        // O app lê título e commit do gateway; o sha daqui só confere se a lista está em dia.
        let args = serde_json::json!({"numero": numero, "sha": sha.clone()});
        spawn_local(async move {
            match crate::nativo::invocar::<String>("aprovar_pr", args).await {
                Ok(s) => {
                    let entrou = s.starts_with("Sim registrado");
                    status.set(s);
                    if entrou {
                        recarregar.run(());
                    }
                }
                Err(e) => status.set(e),
            }
            ocupado.set(false);
        });
    };

    view! {
        <div class="inline-approval-card pending">
            <div class="approval-header">
                <div class="approval-title">
                    <strong>{cabecalho}</strong>
                    <span class="approval-meta">{commit}</span>
                </div>
            </div>
            <ul class="prs-motivos">{itens}</ul>
            <div class="approval-actions">
                <button class="cta-secondary" prop:disabled=move || ocupado.get() on:click=pedir>
                    {crate::t!("Pedir no Telegram", "Ask on Telegram")}
                </button>
                {no_desktop.then(|| view! {
                    <button class="cta-primary" prop:disabled=move || ocupado.get() on:click=aprovar>
                        {crate::t!("Aprovar aqui", "Approve here")}
                    </button>
                })}
            </div>
            {move || {
                let s = status.get();
                (!s.is_empty()).then(|| view! { <p class="approval-hint" role="status">{s}</p> })
            }}
        </div>
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn pedidos_com_chave_de_texto() {
        let j = format!(
            r#"{{"sims":{{}},"pedidos":{{"10":{{"numero":10,"sha":"{}","titulo":"t","motivos":["m"],"quando":"q"}}}}}}"#,
            "a".repeat(40)
        );
        let e: EstadoFila = serde_json::from_str(&j).unwrap();
        assert_eq!(e.pedidos["10"].numero, 10);
        assert_eq!(e.pedidos["10"].motivos, vec!["m".to_string()]);
    }

    #[test]
    fn sem_pedidos_fica_vazio() {
        let e: EstadoFila = serde_json::from_str(r#"{"sims":{}}"#).unwrap();
        assert!(e.pedidos.is_empty());
    }

    #[test]
    fn pedido_sem_motivos_usa_padrao() {
        let p: PedidoSim =
            serde_json::from_str(r#"{"numero":7,"sha":"abc","titulo":"x"}"#).unwrap();
        assert!(p.motivos.is_empty() && p.quando.is_empty());
    }
}
