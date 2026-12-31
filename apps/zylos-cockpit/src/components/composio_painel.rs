//! Composio (aba Integrações): chave, contas conectadas e as ações que os bots podem usar.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::gateway_http::{delete_http, get_json_detalhado, post_json_detalhado};

const ESTADO: &str = "/api/v1/integracoes/composio";
const CONTAS: &str = "/api/v1/integracoes/composio/contas";
const FERRAMENTAS: &str = "/api/v1/integracoes/composio/ferramentas";
const ACOES: &str = "/api/v1/integracoes/composio/acoes";
const TESTAR: &str = "/api/v1/integracoes/composio/testar";

#[derive(Debug, Clone, Default, Deserialize)]
struct EstadoComposio {
    #[serde(default)]
    configurado: bool,
    #[serde(default)]
    acoes: Vec<AcaoEscolhida>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct AcaoEscolhida {
    #[serde(default)]
    slug: String,
    #[serde(default)]
    nome: String,
    #[serde(default)]
    toolkit: String,
    #[serde(default)]
    efeito: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct ContasResp {
    #[serde(default)]
    contas: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct FerramentasResp {
    #[serde(default)]
    ferramentas: Vec<Ferramenta>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct Ferramenta {
    #[serde(default)]
    slug: String,
    #[serde(default)]
    nome: String,
    #[serde(default)]
    descricao: String,
    #[serde(default)]
    efeito_sugerido: String,
}

/// Sem efeito escolhido, o gateway usa o que ele mesmo sugeriu na busca.
#[derive(Debug, Clone, Serialize)]
struct PedidoAcoes {
    slugs: Vec<String>,
}

/// O que a ação faz, em linguagem simples: só lê ou muda algo.
fn rotulo_efeito(efeito: &str) -> &'static str {
    match efeito {
        "leitura" | "rede" => crate::t!("só lê", "read only"),
        _ => crate::t!("muda algo", "changes something"),
    }
}

/// Carrega o estado e, se houver chave, as contas conectadas.
async fn carregar_estado() -> Result<(EstadoComposio, Vec<serde_json::Value>), String> {
    let estado = get_json_detalhado::<EstadoComposio>(ESTADO).await?;
    if !estado.configurado {
        return Ok((estado, Vec::new()));
    }
    let contas = get_json_detalhado::<ContasResp>(CONTAS).await?;
    Ok((estado, contas.contas))
}

/// Nome legível de uma conta: `nome`, `email` ou `name` do JSON, senão o próprio valor.
fn nome_da_conta(conta: &serde_json::Value) -> String {
    for campo in ["nome", "email", "name"] {
        if let Some(valor) = conta.get(campo).and_then(serde_json::Value::as_str) {
            if !valor.trim().is_empty() {
                return valor.to_string();
            }
        }
    }
    conta.to_string()
}

/// Texto da conta para a lista: nome, com o app ao lado quando houver.
fn texto_da_conta(conta: &serde_json::Value) -> String {
    let nome = nome_da_conta(conta);
    match conta.get("toolkit").and_then(serde_json::Value::as_str) {
        Some(t) if !t.trim().is_empty() => format!("{nome} ({t})"),
        _ => nome,
    }
}

/// Busca as ações de um app e devolve só as que têm slug.
async fn buscar_acoes(app: &str) -> Result<Vec<Ferramenta>, String> {
    let url = format!("{FERRAMENTAS}?toolkit={}", crate::auth::url_encode(app));
    let resp = get_json_detalhado::<FerramentasResp>(&url).await?;
    Ok(resp
        .ferramentas
        .into_iter()
        .filter(|ferramenta| !ferramenta.slug.trim().is_empty())
        .collect())
}

#[component]
pub fn PainelComposio() -> impl IntoView {
    let estado = RwSignal::new(None::<EstadoComposio>);
    let contas = RwSignal::new(Vec::<serde_json::Value>::new());
    let erro = RwSignal::new(None::<String>);
    let ocupado = RwSignal::new(false);
    let chave = RwSignal::new(String::new());
    let app = RwSignal::new(String::new());
    let acoes_app = RwSignal::new(Vec::<Ferramenta>::new());
    let marcadas = RwSignal::new(Vec::<String>::new());
    let testado = RwSignal::new(false);

    // Fechar a tela no meio do pedido derruba os sinais: depois do `await`, só `try_`.
    let carregar = move || async move {
        match carregar_estado().await {
            Ok((e, c)) => {
                estado.try_set(Some(e));
                contas.try_set(c);
                erro.try_set(None);
            }
            Err(e) => {
                erro.try_set(Some(e));
            }
        }
    };
    leptos::task::spawn_local(carregar());

    let guardar = move |_| {
        let valor = chave.get_untracked().trim().to_string();
        if valor.is_empty() {
            return;
        }
        ocupado.set(true);
        leptos::task::spawn_local(async move {
            match super::configuracao::guardar_chave("COMPOSIO_API_KEY", &valor).await {
                Ok(()) => {
                    chave.try_set(String::new());
                    carregar().await;
                }
                Err(e) => {
                    erro.try_set(Some(e));
                }
            }
            ocupado.try_set(false);
        });
    };

    let testar = move |_| {
        ocupado.set(true);
        testado.set(false);
        leptos::task::spawn_local(async move {
            let corpo = serde_json::json!({});
            match post_json_detalhado::<_, serde_json::Value>(TESTAR, &corpo).await {
                Ok(_) => {
                    erro.try_set(None);
                    testado.try_set(true);
                }
                Err(e) => {
                    erro.try_set(Some(e));
                }
            }
            ocupado.try_set(false);
        });
    };

    let buscar = move |_| {
        let nome = app.get_untracked().trim().to_string();
        if nome.is_empty() {
            return;
        }
        ocupado.set(true);
        leptos::task::spawn_local(async move {
            match buscar_acoes(&nome).await {
                Ok(lista) => {
                    acoes_app.try_set(lista);
                    marcadas.try_set(Vec::new());
                    erro.try_set(None);
                }
                Err(e) => {
                    erro.try_set(Some(e));
                }
            }
            ocupado.try_set(false);
        });
    };

    let adicionar = move |_| {
        let slugs = marcadas.get_untracked();
        if slugs.is_empty() {
            return;
        }
        ocupado.set(true);
        leptos::task::spawn_local(async move {
            let pedido = PedidoAcoes { slugs };
            match post_json_detalhado::<_, serde_json::Value>(ACOES, &pedido).await {
                Ok(_) => {
                    marcadas.try_set(Vec::new());
                    carregar().await;
                }
                Err(e) => {
                    erro.try_set(Some(e));
                }
            }
            ocupado.try_set(false);
        });
    };

    let tirar = move |slug: String| {
        ocupado.set(true);
        leptos::task::spawn_local(async move {
            let caminho = format!("{ACOES}/{}", crate::auth::url_encode(&slug));
            match delete_http::<serde_json::Value>(&caminho).await {
                Ok(_) => carregar().await,
                Err(e) => {
                    erro.try_set(Some(e.texto));
                }
            }
            ocupado.try_set(false);
        });
    };

    view! {
        <section class="pref-secao pref-corpo" data-teste="painel-composio">
            <h3>{crate::t!("Composio", "Composio")}</h3>
            <p class="muted">{crate::t!(
                "Liga os bots a apps de fora, como GitHub e Notion. Você escolhe as ações que eles podem usar; as que mudam algo pedem sua aprovação.",
                "Connect bots to outside apps, like GitHub and Notion. You pick the actions they can use; the ones that change something ask for your approval."
            )}</p>
            {move || erro.get().map(|e| view! { <p class="error-banner" role="alert">{e}</p> })}
            {move || match estado.get() {
                Some(e) if !e.configurado => view! {
                    <p>{crate::t!(
                        "Ainda não há chave do Composio. Sem ela, os bots não veem os apps de fora.",
                        "There is no Composio key yet. Without it, bots cannot see outside apps."
                    )}</p>
                    <label style="display:flex;gap:6px;align-items:center;flex-wrap:wrap">
                        {crate::t!("Chave do Composio", "Composio key")}
                        <input class="input" type="password" autocomplete="off" placeholder="COMPOSIO_API_KEY"
                            prop:value=move || chave.get()
                            on:input=move |ev| chave.set(event_target_value(&ev)) style="min-width:220px;flex:1" />
                        <button class="btn btn-sm" data-teste="guardar-chave" on:click=guardar disabled=move || ocupado.get()>{crate::t!("Guardar no cofre", "Save in the vault")}</button>
                    </label>
                }.into_any(),
                Some(_) => view! {
                    <div style="display:flex;gap:8px;align-items:center;flex-wrap:wrap">
                        <button class="btn btn-sm" data-teste="testar" on:click=testar disabled=move || ocupado.get()>{crate::t!("Testar", "Test")}</button>
                        {move || testado.get().then(|| view! { <span role="status">{crate::t!("O Composio respondeu.", "Composio answered.")}</span> })}
                    </div>
                    <h4>{crate::t!("Contas conectadas", "Connected accounts")}</h4>
                    {move || {
                        let lista = contas.get();
                        if lista.is_empty() {
                            return view! { <p class="muted">{crate::t!("Nenhuma conta conectada ainda.", "No accounts connected yet.")}</p> }.into_any();
                        }
                        view! {
                            <ul data-teste="contas">
                                {lista.iter().map(|c| view! { <li>{texto_da_conta(c)}</li> }).collect::<Vec<_>>()}
                            </ul>
                        }.into_any()
                    }}
                    <h4>{crate::t!("Escolher ações", "Pick actions")}</h4>
                    <p class="muted">{crate::t!(
                        "Escreva o nome do app e veja as ações dele. Marque as que os bots podem usar.",
                        "Type the app name and see its actions. Mark the ones bots can use."
                    )}</p>
                    <label style="display:flex;gap:6px;align-items:center;flex-wrap:wrap">
                        {crate::t!("App", "App")}
                        <input class="input" data-teste="app" placeholder="github"
                            prop:value=move || app.get()
                            on:input=move |ev| app.set(event_target_value(&ev)) style="min-width:160px;flex:1" />
                        <button class="btn btn-sm" data-teste="buscar-acoes" on:click=buscar disabled=move || ocupado.get()>{crate::t!("Buscar", "Search")}</button>
                    </label>
                    {move || {
                        let lista = acoes_app.get();
                        if lista.is_empty() {
                            return ().into_any();
                        }
                        let marcadas_atual = marcadas.get();
                        view! {
                            <ul data-teste="acoes-app">
                                {lista.iter().map(|f| {
                                    let slug = f.slug.clone();
                                    let marcado = marcadas_atual.contains(&slug);
                                    let rotulo = rotulo_efeito(&f.efeito_sugerido);
                                    view! {
                                        <li>
                                            <label>
                                                <input type="checkbox" data-teste="marcar-acao" prop:checked=marcado
                                                    on:change=move |ev| {
                                                        let marcado = event_target_checked(&ev);
                                                        marcadas.update(|m| {
                                                            if marcado && !m.contains(&slug) { m.push(slug.clone()); }
                                                            if !marcado { m.retain(|s| s != &slug); }
                                                        });
                                                    } />
                                            </label>
                                            <strong>{f.nome.clone()}</strong>
                                            <span class="muted">": "{f.descricao.clone()}</span>
                                            <span class="muted">" ("{rotulo}")"</span>
                                        </li>
                                    }
                                }).collect::<Vec<_>>()}
                            </ul>
                            <button class="btn btn-sm" data-teste="adicionar-acoes" on:click=adicionar disabled=move || ocupado.get()>{crate::t!("Adicionar", "Add")}</button>
                        }.into_any()
                    }}
                    <h4>{crate::t!("Ações escolhidas", "Chosen actions")}</h4>
                    {move || match estado.get() {
                        Some(e) if e.acoes.is_empty() => view! { <p class="muted">{crate::t!("Nenhuma ação escolhida ainda.", "No actions chosen yet.")}</p> }.into_any(),
                        Some(e) => view! {
                            <ul data-teste="acoes-escolhidas">
                                {e.acoes.iter().map(|a| {
                                    let slug = a.slug.clone();
                                    let rotulo = rotulo_efeito(&a.efeito);
                                    view! {
                                        <li>
                                            <strong>{a.nome.clone()}</strong>
                                            <span class="muted">" "{a.toolkit.clone()}" ("{rotulo}")"</span>
                                            <button class="btn btn-sm" data-teste="tirar-acao" on:click=move |_| tirar(slug.clone()) disabled=move || ocupado.get()>{crate::t!("Tirar", "Remove")}</button>
                                        </li>
                                    }
                                }).collect::<Vec<_>>()}
                            </ul>
                        }.into_any(),
                        None => ().into_any(),
                    }}
                }.into_any(),
                None => ().into_any(),
            }}
        </section>
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn efeito_leitura_e_rede_so_leem() {
        assert_eq!(rotulo_efeito("leitura"), "só lê");
        assert_eq!(rotulo_efeito("rede"), "só lê");
    }

    #[test]
    fn efeito_escrita_muda_algo() {
        assert_eq!(rotulo_efeito("escrita_local"), "muda algo");
        assert_eq!(rotulo_efeito("escrita_externa"), "muda algo");
        assert_eq!(rotulo_efeito("irreversivel"), "muda algo");
    }

    #[test]
    fn nome_da_conta_prefere_nome() {
        let conta = serde_json::json!({"nome": "Ana", "email": "ana@exemplo.com"});
        assert_eq!(nome_da_conta(&conta), "Ana");
    }

    #[test]
    fn nome_da_conta_cai_para_email() {
        let conta = serde_json::json!({"email": "ana@exemplo.com"});
        assert_eq!(nome_da_conta(&conta), "ana@exemplo.com");
    }

    #[test]
    fn texto_da_conta_inclui_app() {
        let conta = serde_json::json!({"nome": "Ana", "toolkit": "github"});
        assert_eq!(texto_da_conta(&conta), "Ana (github)");
    }
}
