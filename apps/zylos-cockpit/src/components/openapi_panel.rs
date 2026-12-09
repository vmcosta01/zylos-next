//! ApisOpenApiPanel — importar uma API pela especificação OpenAPI (F28.8)
//!
//! Consome o gateway:
//! - `GET    /api/v1/ferramentas/openapi` — APIs importadas
//! - `POST   /api/v1/ferramentas/openapi/previa` — o que a especificação oferece
//! - `POST   /api/v1/ferramentas/openapi` — importar (operações escolhidas, autenticação)
//! - `DELETE /api/v1/ferramentas/openapi/{nome}` — apagar
//! - `POST   /api/v1/ferramentas/openapi/{nome}/testar` — uma leitura de teste
//!
//! A chave nunca passa por aqui: a pessoa só escreve o **nome** do segredo do cofre.
//!
//! ## CSS Classes
//! - `openapi-panel` — container raiz
//! - `openapi-form` — formulário de importação
//! - `openapi-previa` — prévia com as operações
//! - `openapi-api` — card de uma API importada

use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::Deserialize;
use serde_json::{json, Value};

const BASE: &str = "/api/v1/ferramentas/openapi";

/// Uma operação da prévia.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct OperacaoPrevia {
    pub id: String,
    pub metodo: String,
    pub caminho: String,
    #[serde(default)]
    pub resumo: String,
    pub efeito: String,
}

/// O que a especificação oferece.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Previa {
    #[serde(default)]
    pub titulo: String,
    #[serde(default)]
    pub versao: String,
    #[serde(default)]
    pub base_url: Option<String>,
    pub operacoes: Vec<OperacaoPrevia>,
    #[serde(default)]
    pub autenticacao_sugerida: Option<Value>,
    #[serde(default)]
    pub avisos: Vec<String>,
    #[serde(default)]
    pub total: usize,
    #[serde(default)]
    pub max_sem_escolha: usize,
    #[serde(default)]
    pub ja_importadas: Vec<String>,
}

/// Uma operação de uma API já importada.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct OperacaoImportada {
    pub ferramenta: String,
    pub metodo: String,
    pub caminho: String,
    pub efeito: String,
}

/// Uma API importada.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ApiImportada {
    pub nome: String,
    #[serde(default)]
    pub titulo: String,
    pub base_url: String,
    #[serde(default)]
    pub origem: Option<String>,
    #[serde(default)]
    pub autenticacao: Option<Value>,
    pub operacoes: Vec<OperacaoImportada>,
}

#[derive(Debug, Clone, Deserialize)]
struct Lista {
    apis: Vec<ApiImportada>,
}

/// Resultado do teste (`{ok, status, latencia_ms, detalhe}`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ResultadoTeste {
    pub ok: bool,
    #[serde(default)]
    pub status: Option<u16>,
    pub latencia_ms: u64,
    #[serde(default)]
    pub detalhe: String,
    #[serde(default)]
    pub operacao: Option<String>,
}

/// Tipo de autenticação escolhido no formulário.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoAuth {
    Nenhuma,
    Bearer,
    Cabecalho,
    Consulta,
}

impl TipoAuth {
    pub fn de(s: &str) -> Self {
        match s {
            "bearer" => Self::Bearer,
            "cabecalho" => Self::Cabecalho,
            "consulta" => Self::Consulta,
            _ => Self::Nenhuma,
        }
    }
    pub fn chave(self) -> &'static str {
        match self {
            Self::Nenhuma => "nenhuma",
            Self::Bearer => "bearer",
            Self::Cabecalho => "cabecalho",
            Self::Consulta => "consulta",
        }
    }
}

/// O que vem da autenticação sugerida pela prévia: (tipo, nome do campo, nome do segredo).
pub fn auth_sugerida(v: Option<&Value>) -> (TipoAuth, String, String) {
    let Some(v) = v else {
        return (TipoAuth::Nenhuma, String::new(), String::new());
    };
    let s = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    (TipoAuth::de(&s("tipo")), s("nome"), s("segredo"))
}

/// O objeto `autenticacao` do pedido, ou `None` (sem autenticação ou sem segredo).
pub fn auth_do_formulario(tipo: TipoAuth, campo: &str, segredo: &str) -> Option<Value> {
    let segredo = segredo.trim();
    if segredo.is_empty() {
        return None;
    }
    match tipo {
        TipoAuth::Nenhuma => None,
        TipoAuth::Bearer => Some(json!({"tipo": "bearer", "segredo": segredo})),
        TipoAuth::Cabecalho | TipoAuth::Consulta => Some(json!({
            "tipo": tipo.chave(),
            "nome": campo.trim(),
            "segredo": segredo,
        })),
    }
}

/// A fonte da especificação: o texto colado vale mais que a URL.
pub fn fonte(url: &str, texto: &str) -> Result<Value, String> {
    if !texto.trim().is_empty() {
        Ok(json!({"especificacao": texto}))
    } else if !url.trim().is_empty() {
        Ok(json!({"url": url.trim()}))
    } else {
        Err(crate::t!(
            "Informe a URL da especificação ou cole o texto dela.",
            "Give the spec URL or paste its text."
        )
        .to_string())
    }
}

/// O corpo de `POST /ferramentas/openapi`.
pub fn pedido_importar(
    nome: &str,
    fonte: Value,
    escolhidas: &[String],
    total: usize,
    max_sem_escolha: usize,
    autenticacao: Option<Value>,
) -> Value {
    let mut v = fonte;
    v["nome"] = json!(nome.trim());
    // Todas escolhidas e dentro do limite = deixa o gateway importar tudo. Acima do limite o
    // gateway recusa pedido sem escolha, então a lista vai mesmo com todas marcadas.
    if escolhidas.len() != total || total > max_sem_escolha {
        v["operacoes"] = json!(escolhidas);
    }
    if let Some(a) = autenticacao {
        v["autenticacao"] = a;
    }
    v
}

/// Nome que o gateway aceita (o mesmo teste de `openapi::nome_valido`): até 24 letras
/// minúsculas, números, `_` ou `-`, sem começar nem terminar por `_`/`-` e sem `__`.
pub fn nome_ok(nome: &str) -> bool {
    let n = nome.trim();
    !n.is_empty()
        && n.len() <= 24
        && n.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
        && !n.starts_with(['_', '-'])
        && !n.ends_with(['_', '-'])
        && !n.contains("__")
}

/// Efeito em palavras para quem não programa.
pub fn efeito_legivel(e: &str) -> &'static str {
    match e {
        "leitura" | "rede" => crate::t!("só lê", "read only"),
        "escrita_local" => crate::t!("escreve local", "writes locally"),
        "escrita_externa" => crate::t!(
            "muda dados (pede aprovação)",
            "changes data (asks approval)"
        ),
        "irreversivel" => crate::t!(
            "não dá para desfazer (pede aprovação)",
            "irreversible (asks approval)"
        ),
        _ => "?",
    }
}

/// Resumo da autenticação de uma API importada, sem valor de segredo (só o nome).
pub fn auth_legivel(a: Option<&Value>) -> String {
    match auth_sugerida(a) {
        (TipoAuth::Nenhuma, _, _) => crate::t!("sem autenticação", "no auth").to_string(),
        (TipoAuth::Bearer, _, s) => format!("Bearer {{{{cofre:{s}}}}}"),
        (TipoAuth::Cabecalho, n, s) => format!("{n}: {{{{cofre:{s}}}}}"),
        (TipoAuth::Consulta, n, s) => format!("?{n}={{{{cofre:{s}}}}}"),
    }
}

pub fn formatar_teste(r: &ResultadoTeste) -> String {
    let st = r.status.map(|s| format!("HTTP {s}, ")).unwrap_or_default();
    if r.ok {
        format!("\u{2705} {st}{} ms", r.latencia_ms)
    } else {
        format!("\u{274c} {st}{}", r.detalhe)
    }
}

/// Painel de APIs importadas por OpenAPI.
#[component]
pub fn ApisOpenApiPanel() -> impl IntoView {
    let apis = RwSignal::new(Vec::<ApiImportada>::new());
    let erro_lista = RwSignal::new(None::<String>);
    let nome = RwSignal::new(String::new());
    let url = RwSignal::new(String::new());
    let texto = RwSignal::new(String::new());
    let previa = RwSignal::new(None::<Previa>);
    let escolhidas = RwSignal::new(Vec::<String>::new());
    let tipo = RwSignal::new(TipoAuth::Nenhuma);
    let campo = RwSignal::new(String::new());
    let segredo = RwSignal::new(String::new());
    let msg = RwSignal::new(None::<(String, bool)>);
    let ocupado = RwSignal::new(false);
    let testes = RwSignal::new(Vec::<(String, String, bool)>::new());

    let recarregar = move || {
        spawn_local(async move {
            match crate::gateway_http::get_json_detalhado::<Lista>(BASE).await {
                Ok(l) => {
                    apis.set(l.apis);
                    erro_lista.set(None);
                }
                Err(e) => erro_lista.set(Some(e)),
            }
        });
    };
    Effect::new(move |_| recarregar());

    let ver_previa = move |_| {
        let f = match fonte(&url.get_untracked(), &texto.get_untracked()) {
            Ok(f) => f,
            Err(e) => return msg.set(Some((e, false))),
        };
        ocupado.set(true);
        msg.set(None);
        spawn_local(async move {
            let r: Result<Previa, String> =
                crate::gateway_http::post_json_detalhado(&format!("{BASE}/previa"), &f).await;
            match r {
                Ok(p) => {
                    let (t, c, s) = auth_sugerida(p.autenticacao_sugerida.as_ref());
                    tipo.set(t);
                    campo.set(c);
                    segredo.set(s);
                    // Até o limite, tudo vem marcado; acima dele a pessoa escolhe.
                    let marcadas = if p.operacoes.len() <= p.max_sem_escolha {
                        p.operacoes.iter().map(|o| o.id.clone()).collect()
                    } else {
                        Vec::new()
                    };
                    escolhidas.set(marcadas);
                    if nome.get_untracked().trim().is_empty() {
                        let sugestao: String = p
                            .titulo
                            .to_ascii_lowercase()
                            .chars()
                            .filter(|c| c.is_ascii_alphanumeric())
                            .take(20)
                            .collect();
                        if nome_ok(&sugestao) {
                            nome.set(sugestao);
                        }
                    }
                    previa.set(Some(p));
                }
                Err(e) => msg.set(Some((e, false))),
            }
            ocupado.set(false);
        });
    };

    let importar = move |_| {
        let Some(p) = previa.get_untracked() else {
            return;
        };
        let n = nome.get_untracked();
        if !nome_ok(&n) {
            return msg.set(Some((
                crate::t!(
                    "Nome inválido: use até 24 letras minúsculas, números, _ ou - (ex.: loja).",
                    "Invalid name: up to 24 lowercase letters, digits, _ or - (e.g. shop)."
                )
                .to_string(),
                false,
            )));
        }
        let esc = escolhidas.get_untracked();
        if esc.is_empty() {
            return msg.set(Some((
                crate::t!(
                    "Escolha ao menos uma operação.",
                    "Pick at least one operation."
                )
                .to_string(),
                false,
            )));
        }
        let f = match fonte(&url.get_untracked(), &texto.get_untracked()) {
            Ok(f) => f,
            Err(e) => return msg.set(Some((e, false))),
        };
        let a = auth_do_formulario(
            tipo.get_untracked(),
            &campo.get_untracked(),
            &segredo.get_untracked(),
        );
        let total = p.total.max(p.operacoes.len());
        let corpo = pedido_importar(&n, f, &esc, total, p.max_sem_escolha, a);
        ocupado.set(true);
        spawn_local(async move {
            let r: Result<Value, String> =
                crate::gateway_http::post_json_detalhado(BASE, &corpo).await;
            match r {
                Ok(v) => {
                    let qtd = v["ferramentas"].as_array().map(|a| a.len()).unwrap_or(0);
                    msg.set(Some((
                        crate::tf!(
                            "API importada: {qtd} ferramentas prontas para os bots.",
                            "API imported: {qtd} tools ready for bots."
                        ),
                        true,
                    )));
                    previa.set(None);
                    url.set(String::new());
                    texto.set(String::new());
                    nome.set(String::new());
                    recarregar();
                }
                Err(e) => msg.set(Some((e, false))),
            }
            ocupado.set(false);
        });
    };

    let testar = move |n: String| {
        spawn_local(async move {
            let r: Result<ResultadoTeste, String> =
                crate::gateway_http::post_json_detalhado(&format!("{BASE}/{n}/testar"), &json!({}))
                    .await;
            let (t, ok) = match r {
                Ok(r) => (formatar_teste(&r), r.ok),
                Err(e) => (format!("\u{274c} {e}"), false),
            };
            testes.update(|v| {
                v.retain(|(x, _, _)| x != &n);
                v.push((n.clone(), t, ok));
            });
        });
    };

    let apagar = move |n: String| {
        spawn_local(async move {
            let r: Result<Value, String> =
                crate::gateway_http::delete_json(&format!("{BASE}/{n}"), &json!({})).await;
            match r {
                Ok(_) => {
                    testes.update(|v| v.retain(|(x, _, _)| x != &n));
                    recarregar();
                }
                Err(e) => msg.set(Some((e, false))),
            }
        });
    };

    view! {
        <section class="openapi-panel">
            <h2>{"\u{1f9e9} "}{crate::t!("APIs por OpenAPI", "APIs via OpenAPI")}</h2>
            <p class="panel-subtitle">
                {crate::t!(
                    "Cole o endereço da especificação OpenAPI de um serviço e cada operação vira uma ferramenta dos bots. A chave fica no cofre: aqui você só escreve o nome dela.",
                    "Paste a service's OpenAPI spec URL and each operation becomes a bot tool. The key stays in the vault: here you only type its name."
                )}
            </p>

            <div class="openapi-form">
                <label>
                    {crate::t!("URL da especificação", "Spec URL")}
                    <input
                        type="url"
                        placeholder="https://exemplo.com/openapi.json"
                        prop:value=move || url.get()
                        on:input=move |ev| url.set(event_target_value(&ev))
                    />
                </label>
                <label>
                    {crate::t!("ou cole o texto (JSON ou YAML)", "or paste the text (JSON or YAML)")}
                    <textarea
                        rows="4"
                        prop:value=move || texto.get()
                        on:input=move |ev| texto.set(event_target_value(&ev))
                    ></textarea>
                </label>
                <button
                    class="integration-test-btn"
                    disabled=move || ocupado.get()
                    on:click=ver_previa
                >
                    {crate::t!("Ver operações", "Preview operations")}
                </button>
            </div>

            {move || {
                msg.get()
                    .map(|(t, ok)| {
                        let cls = if ok {
                            "integration-test-result test-ok"
                        } else {
                            "integration-test-result test-fail"
                        };
                        view! { <p class=cls>{t}</p> }
                    })
            }}

            {move || {
                previa
                    .get()
                    .map(|p| {
                        let total = p.total.max(p.operacoes.len());
                        let limite = p.max_sem_escolha;
                        let ops = p.operacoes.clone();
                        view! {
                            <div class="openapi-previa">
                                <h3>{p.titulo.clone()} " " <small>{p.versao.clone()}</small></h3>
                                <p>
                                    {p.base_url.clone().unwrap_or_default()} " · "
                                    {crate::tf!("{total} operações", "{total} operations")}
                                    {(total > limite)
                                        .then(|| {
                                            crate::tf!(
                                                " (mais de {limite}: escolha as que quer)",
                                                " (over {limite}: pick the ones you want)"
                                            )
                                        })}
                                </p>
                                <ul class="openapi-avisos">
                                    {p.avisos.iter().map(|a| view! { <li>{a.clone()}</li> }).collect_view()}
                                </ul>
                                <label>
                                    {crate::t!("Nome curto da API", "Short API name")}
                                    <input
                                        type="text"
                                        placeholder=crate::t!("loja", "store")
                                        prop:value=move || nome.get()
                                        on:input=move |ev| nome.set(event_target_value(&ev))
                                    />
                                </label>
                                <fieldset class="openapi-auth">
                                    <legend>{crate::t!("Autenticação", "Authentication")}</legend>
                                    <select
                                        prop:value=move || tipo.get().chave()
                                        on:change=move |ev| tipo.set(TipoAuth::de(&event_target_value(&ev)))
                                    >
                                        {[TipoAuth::Nenhuma, TipoAuth::Bearer, TipoAuth::Cabecalho, TipoAuth::Consulta]
                                            .into_iter()
                                            .map(|t| {
                                                let rotulo = match t {
                                                    TipoAuth::Nenhuma => crate::t!("nenhuma", "none"),
                                                    TipoAuth::Bearer => "Bearer",
                                                    TipoAuth::Cabecalho => crate::t!("cabeçalho", "header"),
                                                    TipoAuth::Consulta => crate::t!("parâmetro na URL", "query parameter"),
                                                };
                                                view! {
                                                    <option value=t.chave()>
                                                        {rotulo}
                                                    </option>
                                                }
                                            })
                                            .collect_view()}
                                    </select>
                                    <Show when=move || matches!(tipo.get(), TipoAuth::Cabecalho | TipoAuth::Consulta)>
                                        <input
                                            type="text"
                                            placeholder="X-API-Key"
                                            prop:value=move || campo.get()
                                            on:input=move |ev| campo.set(event_target_value(&ev))
                                        />
                                    </Show>
                                    <Show when=move || tipo.get() != TipoAuth::Nenhuma>
                                        <input
                                            type="text"
                                            placeholder="LOJA_KEY"
                                            title=crate::t!("Nome do segredo no cofre (não a chave)", "Vault secret name (not the key)")
                                            prop:value=move || segredo.get()
                                            on:input=move |ev| segredo.set(event_target_value(&ev))
                                        />
                                    </Show>
                                </fieldset>
                                <ul class="openapi-operacoes">
                                    {ops
                                        .into_iter()
                                        .map(|o| {
                                            let id = o.id.clone();
                                            let id2 = o.id.clone();
                                            view! {
                                                <li>
                                                    <label>
                                                        <input
                                                            type="checkbox"
                                                            prop:checked=move || escolhidas.get().contains(&id)
                                                            on:change=move |ev| {
                                                                let marcado = event_target_checked(&ev);
                                                                let id = id2.clone();
                                                                escolhidas.update(|v| {
                                                                    v.retain(|x| x != &id);
                                                                    if marcado {
                                                                        v.push(id);
                                                                    }
                                                                });
                                                            }
                                                        />
                                                        <code>{o.metodo.to_ascii_uppercase()} " " {o.caminho.clone()}</code>
                                                        " " {o.resumo.clone()} " · " <em>{efeito_legivel(&o.efeito)}</em>
                                                    </label>
                                                </li>
                                            }
                                        })
                                        .collect_view()}
                                </ul>
                                <button
                                    class="integration-test-btn"
                                    disabled=move || ocupado.get()
                                    on:click=importar
                                >
                                    {move || crate::tf!("Importar {} operações", "Import {} operations", escolhidas.get().len())}
                                </button>
                            </div>
                        }
                    })
            }}

            <h3>{crate::t!("APIs importadas", "Imported APIs")}</h3>
            {move || erro_lista.get().map(|e| view! { <p class="integrations-gateway-error">{e}</p> })}
            {move || {
                apis.get()
                    .is_empty()
                    .then(|| view! { <p class="integration-hint">{crate::t!("Nenhuma ainda.", "None yet.")}</p> })
            }}
            <div class="integration-list">
                <For
                    each=move || apis.get()
                    key=|a| (a.nome.clone(), a.operacoes.len())
                    children=move |a: ApiImportada| {
                        let n1 = a.nome.clone();
                        let n2 = a.nome.clone();
                        let n3 = a.nome.clone();
                        view! {
                            <div class="integration-card integration-configured openapi-api" data-api=a.nome.clone()>
                                <h3>{a.nome.clone()} " " <small>{a.titulo.clone()}</small></h3>
                                <p class="integration-status">{a.base_url.clone()}</p>
                                <p class="integration-hint">{auth_legivel(a.autenticacao.as_ref())}</p>
                                <details>
                                    <summary>{crate::tf!("{} ferramentas", "{} tools", a.operacoes.len())}</summary>
                                    <ul>
                                        {a.operacoes
                                            .iter()
                                            .map(|o| view! {
                                                <li>
                                                    <code>{o.ferramenta.clone()}</code> " " {o.metodo.clone()} " "
                                                    {o.caminho.clone()} " · " <em>{efeito_legivel(&o.efeito)}</em>
                                                </li>
                                            })
                                            .collect_view()}
                                    </ul>
                                </details>
                                <button class="integration-test-btn" on:click=move |_| testar(n1.clone())>
                                    {crate::t!("Testar", "Test")}
                                </button>
                                " "
                                <button class="integration-test-btn" on:click=move |_| apagar(n2.clone())>
                                    {crate::t!("Apagar", "Delete")}
                                </button>
                                {move || {
                                    testes
                                        .get()
                                        .into_iter()
                                        .find(|(x, _, _)| x == &n3)
                                        .map(|(_, t, ok)| {
                                            let cls = if ok {
                                                "integration-test-result test-ok"
                                            } else {
                                                "integration-test-result test-fail"
                                            };
                                            view! { <p class=cls>{t}</p> }
                                        })
                                }}
                            </div>
                        }
                    }
                />
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn previa_do_gateway_desserializa() {
        let j = r#"{"titulo":"Loja","versao":"1.0","base_url":"https://api.loja.dev",
            "operacoes":[{"id":"listPets","metodo":"get","caminho":"/pets","resumo":"Lista","efeito":"rede"}],
            "autenticacao_sugerida":{"tipo":"cabecalho","nome":"X-API-Key","segredo":"LOJA_KEY"},
            "avisos":[],"total":1,"max_sem_escolha":40,"ja_importadas":[]}"#;
        let p: Previa = serde_json::from_str(j).unwrap();
        assert_eq!(p.operacoes[0].id, "listPets");
        let (t, c, s) = auth_sugerida(p.autenticacao_sugerida.as_ref());
        assert_eq!(
            (t, c.as_str(), s.as_str()),
            (TipoAuth::Cabecalho, "X-API-Key", "LOJA_KEY")
        );
    }

    #[test]
    fn lista_do_gateway_desserializa() {
        let j = r#"{"apis":[{"nome":"loja","titulo":"Loja","base_url":"https://api.loja.dev","origem":null,
            "autenticacao":{"tipo":"bearer","segredo":"LOJA_KEY"},
            "operacoes":[{"ferramenta":"api.loja.list_pets","metodo":"GET","caminho":"/pets","efeito":"rede"}]}]}"#;
        let l: Lista = serde_json::from_str(j).unwrap();
        assert_eq!(l.apis[0].operacoes[0].ferramenta, "api.loja.list_pets");
        assert_eq!(
            auth_legivel(l.apis[0].autenticacao.as_ref()),
            "Bearer {{cofre:LOJA_KEY}}"
        );
    }

    #[test]
    fn autenticacao_do_formulario() {
        assert_eq!(auth_do_formulario(TipoAuth::Bearer, "", "  "), None);
        assert_eq!(auth_do_formulario(TipoAuth::Nenhuma, "", "X"), None);
        assert_eq!(
            auth_do_formulario(TipoAuth::Bearer, "ignorado", "K"),
            Some(json!({"tipo":"bearer","segredo":"K"}))
        );
        assert_eq!(
            auth_do_formulario(TipoAuth::Consulta, " api_key ", "K"),
            Some(json!({"tipo":"consulta","nome":"api_key","segredo":"K"}))
        );
    }

    #[test]
    fn pedido_so_lista_operacoes_quando_nao_sao_todas() {
        let f = fonte("https://x/openapi.json", "").unwrap();
        let todas = pedido_importar("loja", f.clone(), &["a".into(), "b".into()], 2, 40, None);
        assert_eq!(todas, json!({"url":"https://x/openapi.json","nome":"loja"}));
        let algumas = pedido_importar(
            "loja",
            f,
            &["a".into()],
            2,
            40,
            Some(json!({"tipo":"bearer","segredo":"K"})),
        );
        assert_eq!(algumas["operacoes"], json!(["a"]));
        assert_eq!(algumas["autenticacao"]["segredo"], "K");
        // Acima do limite, todas marcadas ainda vão na lista (o gateway recusa sem escolha).
        let muitas: Vec<String> = (0..41).map(|i| format!("op{i}")).collect();
        let f = fonte("https://x/openapi.json", "").unwrap();
        let acima = pedido_importar("loja", f, &muitas, 41, 40, None);
        assert_eq!(acima["operacoes"].as_array().map(|a| a.len()), Some(41));
    }

    #[test]
    fn texto_colado_vence_url_e_vazio_falha() {
        assert_eq!(
            fonte("https://x", "openapi: 3.0.0").unwrap(),
            json!({"especificacao":"openapi: 3.0.0"})
        );
        assert!(fonte(" ", "").is_err());
    }

    #[test]
    fn nomes() {
        assert!(nome_ok("loja"));
        assert!(nome_ok("loja_2"));
        assert!(!nome_ok("Loja"));
        assert!(nome_ok("minha-loja"));
        assert!(!nome_ok("_loja"));
        assert!(!nome_ok("lo__ja"));
        assert!(!nome_ok("lo ja"));
        assert!(!nome_ok(""));
    }

    #[test]
    fn teste_formatado() {
        let mut r = ResultadoTeste {
            ok: true,
            status: Some(200),
            latencia_ms: 12,
            detalhe: String::new(),
            operacao: None,
        };
        assert_eq!(formatar_teste(&r), "\u{2705} HTTP 200, 12 ms");
        r.ok = false;
        r.status = None;
        r.detalhe = "sem rede".into();
        assert_eq!(formatar_teste(&r), "\u{274c} sem rede");
    }
}
