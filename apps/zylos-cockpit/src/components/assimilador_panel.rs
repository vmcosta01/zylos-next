//! Assimilador no cockpit (F33 trilha B).
//!
//! - [`ImportarCli`]: assistente "Importar CLI" (item 34.8). Lê o `--help` de uma CLI instalada,
//!   mostra a skill gerada e a verificação, e grava na pasta das skills.
//! - [`GravarEPortar`]: "Gravar e portar" uma skill instalada (34.4, 33.9, 33.10). Inspeciona
//!   o conteúdo e pede consentimento para o SHA-256, grava o comportamento do original, mostra o
//!   self-test, e roda o portão contra um plugin `.wasm` enviado. Se o portão aprova, abre um
//!   pedido na caixa única de aprovações; depois de aprovado lá, "Instalar" copia o plugin (33.12).
//!
//! As funções puras ([`pedido_gravacao`], [`resumo_portao`]) são testadas fora do navegador.

use leptos::prelude::*;
use serde_json::{json, Value};

fn txt(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        outro => outro.to_string(),
    }
}

/// Corpo de `POST /skills/:nome/assimilate`. `entradas` e `regras` são JSON (listas); `args` e
/// `arquivos` são separados por espaço.
#[allow(
    clippy::too_many_arguments,
    reason = "o formulário espelha campo a campo o POST; uma struct só esconderia o mapeamento"
)]
pub fn pedido_gravacao(
    programa: &str,
    args: &str,
    arquivos: &str,
    entradas: &str,
    regras: &str,
    fuzz: &str,
    consentir: bool,
    so_inspecionar: bool,
) -> Result<Value, String> {
    let lista = |t: &str, nome: &str| -> Result<Value, String> {
        let t = t.trim();
        if t.is_empty() {
            return Ok(json!([]));
        }
        match serde_json::from_str::<Value>(t) {
            Ok(v @ Value::Array(_)) => Ok(v),
            Ok(_) => Err(crate::tf!(
                "{nome} precisa ser uma lista JSON ([...])",
                "{nome} must be a JSON list ([...])"
            )),
            Err(e) => Err(crate::tf!(
                "{nome}: JSON inválido ({e})",
                "{nome}: invalid JSON ({e})"
            )),
        }
    };
    let entradas = lista(entradas, "entradas")?;
    if !so_inspecionar && entradas.as_array().is_some_and(|a| a.is_empty()) {
        return Err(crate::t!(
            "Dê ao menos uma entrada de exemplo.",
            "Give at least one sample input."
        )
        .to_string());
    }
    let fuzz: u64 = fuzz.trim().parse().unwrap_or(32);
    let palavras = |t: &str| t.split_whitespace().map(String::from).collect::<Vec<_>>();
    Ok(json!({
        "programa": programa.trim(),
        "args": palavras(args),
        "arquivos": palavras(arquivos),
        "entradas": entradas,
        "regras_http": lista(regras, "regras_http")?,
        "fuzz": fuzz,
        "consentir": consentir,
        "so_inspecionar": so_inspecionar,
    }))
}

/// Uma linha por verificação do portão: `✓ casos_gravados: 5/5 batem`.
pub fn resumo_portao(v: &Value) -> Vec<String> {
    v["checks"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|c| {
                    let ok = c["passou"].as_bool().unwrap_or(false);
                    format!(
                        "{} {}: {}",
                        if ok { "✓" } else { "✗" },
                        txt(&c["nome"]),
                        txt(&c["detalhe"])
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

/// POST que devolve o corpo mesmo quando o status não é 2xx (o gateway explica no corpo).
/// Os avisos do OSV (32.9) sobre os pacotes que a skill declara.
fn avisos_osv(osv: &Value) -> Vec<String> {
    let lista = |campo: &str| -> Vec<String> {
        osv[campo]
            .as_array()
            .map(|a| a.iter().map(txt).collect())
            .unwrap_or_default()
    };
    let mut v: Vec<String> = lista("maliciosos")
        .iter()
        .map(|a| crate::tf!("Pacote malicioso: {}", "Malicious package: {}", a))
        .collect();
    v.extend(lista("avisos").iter().map(|a| {
        crate::tf!(
            "Vulnerabilidade conhecida: {}",
            "Known vulnerability: {}",
            a
        )
    }));
    v.extend(
        lista("nao_conferidas")
            .iter()
            .map(|a| crate::tf!("Não consegui conferir: {}", "Could not check: {}", a)),
    );
    v
}

async fn post_corpo(caminho: &str, corpo: &Value) -> Result<(u16, Value), String> {
    let url = crate::gateway_http::api_url(caminho)?;
    let resp = crate::auth::authed(gloo_net::http::Request::post(&url))
        .header("Content-Type", "application/json")
        .body(corpo.to_string())
        .map_err(|e| format!("{e:?}"))?
        .send()
        .await
        .map_err(|e| format!("{e:?}"))?;
    let status = resp.status();
    let texto = resp.text().await.unwrap_or_default();
    Ok((
        status,
        serde_json::from_str(&texto).unwrap_or(json!({"error": texto})),
    ))
}

#[cfg(target_arch = "wasm32")]
async fn ler_base64(f: web_sys::File) -> Result<String, String> {
    use base64::Engine;
    let buf = wasm_bindgen_futures::JsFuture::from(f.array_buffer())
        .await
        .map_err(|e| format!("{e:?}"))?;
    Ok(base64::engine::general_purpose::STANDARD.encode(js_sys::Uint8Array::new(&buf).to_vec()))
}

#[cfg(not(target_arch = "wasm32"))]
async fn ler_base64(_f: web_sys::File) -> Result<String, String> {
    Err("só no navegador".into())
}

/// O caminho dentro da pasta do porte (sem a pasta escolhida na frente), se o arquivo é do
/// código-fonte que a promoção leva.
fn fonte_do_porte(caminho: &str) -> Option<&str> {
    let (_, rel) = caminho.split_once('/')?;
    let codigo = (rel.starts_with("src/") || rel.starts_with("tests/")) && rel.ends_with(".rs");
    (codigo || matches!(rel, "Cargo.toml" | "Cargo.lock" | "PORTE.toml")).then_some(rel)
}

/// Lê os arquivos de código-fonte da pasta escolhida.
async fn ler_fontes(arquivos: web_sys::FileList) -> Result<Vec<Value>, String> {
    let mut fontes = Vec::new();
    for arquivo in (0..arquivos.length()).filter_map(|i| arquivos.get(i)) {
        let caminho = js_sys::Reflect::get(&arquivo, &"webkitRelativePath".into())
            .ok()
            .and_then(|c| c.as_string())
            .unwrap_or_default();
        let Some(rel) = fonte_do_porte(&caminho) else {
            continue;
        };
        let texto = wasm_bindgen_futures::JsFuture::from(arquivo.text())
            .await
            .map_err(|e| format!("{e:?}"))?
            .as_string()
            .ok_or_else(|| format!("não consegui ler {rel}"))?;
        fontes.push(json!({"caminho": rel, "conteudo": texto}));
    }
    Ok(fontes)
}

#[component]
pub fn ImportarCli(#[prop(into)] ao_importar: Callback<()>) -> impl IntoView {
    let binario = RwSignal::new(String::new());
    let ocupado = RwSignal::new(false);
    let resultado = RwSignal::new(None::<(u16, Value)>);
    let erro = RwSignal::new(None::<String>);

    let enviar = move |previa: bool| {
        let bin = binario.get_untracked().trim().to_string();
        if bin.is_empty() {
            return;
        }
        ocupado.set(true);
        erro.set(None);
        leptos::task::spawn_local(async move {
            match post_corpo(
                "/api/v1/skills/from-cli",
                &json!({"binary": bin, "previa": previa}),
            )
            .await
            {
                Ok((s, v)) => {
                    if s == 201 {
                        ao_importar.run(());
                    }
                    resultado.set(Some((s, v)));
                }
                Err(e) => erro.set(Some(e)),
            }
            ocupado.set(false);
        });
    };

    view! {
        <div class="run-item">
            <strong>{crate::t!("Importar CLI como skill", "Import CLI as skill")}</strong>
            <span class="muted">{crate::t!(
                "Lê o --help de um programa instalado (git, ffmpeg, gh...), gera a skill e confere rodando só pedidos de ajuda.",
                "Reads the --help of an installed program (git, ffmpeg, gh...), generates the skill and checks it by running only help requests."
            )}</span>
            <div class="timeline-row">
                <input class="input" placeholder="ffmpeg" prop:value=move || binario.get()
                    on:input=move |ev| binario.set(event_target_value(&ev)) />
                <button class="btn btn-sm" disabled=move || ocupado.get() on:click=move |_| enviar(true)>
                    {crate::t!("Prévia", "Preview")}
                </button>
                <button class="btn btn-sm btn-primary" disabled=move || ocupado.get() on:click=move |_| enviar(false)>
                    {crate::t!("Importar", "Import")}
                </button>
            </div>
            {move || erro.get().map(|e| view! { <p class="erro" role="alert">{e}</p> })}
            {move || resultado.get().map(|(s, v)| {
                let passou = v["verificacao"].as_array().map(|a| a.iter().filter(|r| r["passou"] == true).count()).unwrap_or(0);
                let total = v["verificacao"].as_array().map(|a| a.len()).unwrap_or(0);
                let cabeca = if s == 201 {
                    crate::tf!("Gravada em {}", "Saved to {}", txt(&v["pasta"]))
                } else if s == 200 {
                    crate::t!("Prévia (não gravada)", "Preview (not saved)").to_string()
                } else {
                    txt(&v["error"])
                };
                view! {
                    <p class=if s < 300 { "muted" } else { "erro" }>{cabeca}</p>
                    <p class="muted">{format!(
                        "{}: {} · {} subcomandos · {} opções · verificação {passou}/{total}{}",
                        txt(&v["nome"]), txt(&v["descricao"]), txt(&v["subcomandos"]), txt(&v["opcoes"]),
                        if v["json_output"].is_null() { String::new() } else { format!(" · JSON: {}", txt(&v["json_output"])) }
                    )}</p>
                    <details><summary>"SKILL.md"</summary><pre class="tool-result">{txt(&v["skill_md"])}</pre></details>
                }
            })}
        </div>
    }
}

#[component]
pub fn GravarEPortar(nome: String) -> impl IntoView {
    let nome = StoredValue::new(nome);
    let programa = RwSignal::new("python3".to_string());
    let args = RwSignal::new(String::new());
    let arquivos = RwSignal::new(String::new());
    let entradas = RwSignal::new("[\n  {}\n]".to_string());
    let regras = RwSignal::new("[]".to_string());
    let fuzz = RwSignal::new("32".to_string());
    let consentir = RwSignal::new(false);
    let inspecao = RwSignal::new(None::<Value>);
    let gravacao = RwSignal::new(None::<(u16, Value)>);
    let portao = RwSignal::new(None::<(u16, Value)>);
    let erro = RwSignal::new(None::<String>);
    let ocupado = RwSignal::new(false);

    let chamar = move |so_inspecionar: bool| {
        let corpo = match pedido_gravacao(
            &programa.get_untracked(),
            &args.get_untracked(),
            &arquivos.get_untracked(),
            &entradas.get_untracked(),
            &regras.get_untracked(),
            &fuzz.get_untracked(),
            consentir.get_untracked(),
            so_inspecionar,
        ) {
            Ok(c) => c,
            Err(e) => {
                erro.set(Some(e));
                return;
            }
        };
        erro.set(None);
        ocupado.set(true);
        let caminho = format!(
            "/api/v1/skills/{}/assimilate",
            crate::auth::url_encode(&nome.get_value())
        );
        leptos::task::spawn_local(async move {
            match post_corpo(&caminho, &corpo).await {
                Ok((s, v)) if so_inspecionar && s == 200 => {
                    inspecao.set(Some(v["entrada"].clone()))
                }
                Ok((409, v)) => {
                    inspecao.set(Some(v["entrada"].clone()));
                    erro.set(Some(txt(&v["error"])));
                }
                Ok((s, v)) => gravacao.set(Some((s, v))),
                Err(e) => erro.set(Some(e)),
            }
            ocupado.set(false);
        });
    };

    let instalado = RwSignal::new(None::<(u16, Value)>);
    let instalar = move |id: String| {
        ocupado.set(true);
        let caminho = format!(
            "/api/v1/skills/{}/assimilate/instalar",
            crate::auth::url_encode(&nome.get_value())
        );
        leptos::task::spawn_local(async move {
            match post_corpo(&caminho, &json!({ "aprovacao_id": id })).await {
                Ok(r) => instalado.set(Some(r)),
                Err(e) => erro.set(Some(e)),
            }
            ocupado.set(false);
        });
    };

    // Passos 5 e 6: pedir a promoção com o código-fonte e, com o sim na caixa, abrir o PR.
    let promocao = RwSignal::new(None::<(u16, Value)>);
    let pr = RwSignal::new(None::<(u16, Value)>);
    let promover = move |ev: leptos::ev::Event| {
        use wasm_bindgen::JsCast;
        let Some(arquivos) = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
            .and_then(|i| i.files())
        else {
            return;
        };
        ocupado.set(true);
        let caminho = format!(
            "/api/v1/skills/{}/assimilate/promover",
            crate::auth::url_encode(&nome.get_value())
        );
        leptos::task::spawn_local(async move {
            match ler_fontes(arquivos).await {
                Ok(f) => match post_corpo(&caminho, &json!({ "fontes": f })).await {
                    Ok(r) => promocao.set(Some(r)),
                    Err(e) => erro.set(Some(e)),
                },
                Err(e) => erro.set(Some(e)),
            }
            ocupado.set(false);
        });
    };
    let abrir_pr = move |id: String| {
        ocupado.set(true);
        let caminho = format!(
            "/api/v1/skills/{}/assimilate/promover/abrir",
            crate::auth::url_encode(&nome.get_value())
        );
        leptos::task::spawn_local(async move {
            match post_corpo(&caminho, &json!({ "aprovacao_id": id })).await {
                Ok(r) => pr.set(Some(r)),
                Err(e) => erro.set(Some(e)),
            }
            ocupado.set(false);
        });
    };

    let julgar = move |ev: leptos::ev::Event| {
        use wasm_bindgen::JsCast;
        let Some(arquivo) = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
            .and_then(|i| i.files())
            .and_then(|f| f.get(0))
        else {
            return;
        };
        ocupado.set(true);
        let caminho = format!(
            "/api/v1/skills/{}/assimilate/porte",
            crate::auth::url_encode(&nome.get_value())
        );
        leptos::task::spawn_local(async move {
            match ler_base64(arquivo).await {
                Ok(b64) => match post_corpo(&caminho, &json!({ "wasm_base64": b64 })).await {
                    Ok(r) => portao.set(Some(r)),
                    Err(e) => erro.set(Some(e)),
                },
                Err(e) => erro.set(Some(e)),
            }
            ocupado.set(false);
        });
    };

    view! {
        <h3>{move || crate::tf!("Gravar e portar: {}", "Record and port: {}", nome.get_value())}</h3>
        <p class="muted">{crate::t!(
            "Grava o que a skill faz (resposta, erro, HTTP e e-mail) e só aprova um porte em Rust/WASM que repete tudo, inclusive casos novos que quem porta não vê. Entrar no núcleo é só por PR aprovado.",
            "Records what the skill does (result, error, HTTP and e-mail) and only approves a Rust/WASM port that repeats everything, including new cases the porter never sees. Entering the core is only by approved PR."
        )}</p>
        <label>{crate::t!("Programa", "Program")}
            <input class="input" prop:value=move || programa.get() on:input=move |ev| programa.set(event_target_value(&ev)) /></label>
        <label>{crate::t!("Argumentos", "Arguments")}
            <input class="input" placeholder="skill.py" prop:value=move || args.get() on:input=move |ev| args.set(event_target_value(&ev)) /></label>
        <label>{crate::t!("Arquivos da skill a copiar", "Skill files to copy")}
            <input class="input" placeholder="skill.py util.py" prop:value=move || arquivos.get() on:input=move |ev| arquivos.set(event_target_value(&ev)) /></label>
        <label>{crate::t!("Entradas de exemplo (lista JSON)", "Sample inputs (JSON list)")}
            <textarea class="input" rows="6" prop:value=move || entradas.get() on:input=move |ev| entradas.set(event_target_value(&ev))></textarea></label>
        <label>{crate::t!("Respostas HTTP dos dublês (lista JSON)", "HTTP double responses (JSON list)")}
            <textarea class="input" rows="3" placeholder=r#"[{"metodo":"POST","url":"/hooks/*","status":200,"corpo":"{}"}]"#
                prop:value=move || regras.get() on:input=move |ev| regras.set(event_target_value(&ev))></textarea></label>
        <label>{crate::t!("Casos de fuzz", "Fuzz cases")}
            <input class="input" type="number" min="0" max="200" prop:value=move || fuzz.get() on:input=move |ev| fuzz.set(event_target_value(&ev)) /></label>
        <div class="timeline-row">
            <button class="btn btn-sm" disabled=move || ocupado.get() on:click=move |_| chamar(true)>{crate::t!("1. Inspecionar", "1. Inspect")}</button>
        </div>
        {move || inspecao.get().map(|e| {
            let sinais: Vec<String> = e["sinais"].as_array().map(|a| a.iter().map(|s| format!("{}:{} {} ({})", txt(&s["arquivo"]), txt(&s["linha"]), txt(&s["tipo"]), txt(&s["trecho"]))).collect()).unwrap_or_default();
            let avisos = avisos_osv(&e["osv"]);
            let deps: Vec<String> = e["dependencias"].as_array().map(|a| a.iter().map(|d| format!("{} {}", txt(&d["nome"]), txt(&d["versao"]))).collect()).unwrap_or_default();
            view! {
                <div class="run-item">
                    <span>{format!("SHA-256: {}", txt(&e["sha256"]))}</span>
                    <span class="muted">{format!("{} · {} arquivos", txt(&e["linguagem"]), txt(&e["arquivos"]))}</span>
                    <span class="muted">{crate::tf!("Dependências: {}", "Dependencies: {}", if deps.is_empty() { "-".to_string() } else { deps.join(", ") })}</span>
                    <ul>{avisos.into_iter().map(|a| view! { <li class="erro">{a}</li> }).collect_view()}</ul>
                    <ul>{sinais.into_iter().map(|s| view! { <li>{s}</li> }).collect_view()}</ul>
                    <label><input type="checkbox" prop:checked=move || consentir.get() on:change=move |ev| consentir.set(event_target_checked(&ev)) />
                        {crate::t!(" Vi o conteúdo e aceito rodar este SHA para gravar", " I reviewed the content and accept running this SHA to record it")}</label>
                    <button class="btn btn-sm btn-primary" disabled=move || ocupado.get() || !consentir.get() on:click=move |_| chamar(false)>
                        {crate::t!("2. Gravar", "2. Record")}</button>
                </div>
            }
        })}
        {move || gravacao.get().map(|(s, v)| if s == 201 {
            let fracas = v["selftest"]["plantas_aprovadas"].as_array().map(|a| a.iter().map(txt).collect::<Vec<_>>().join(", ")).unwrap_or_default();
            view! {
                <div class="run-item">
                    <span>{crate::tf!("Gravados {} casos e {} de fuzz ({} instáveis).", "Recorded {} cases and {} fuzz ({} unstable).", txt(&v["casos"]), txt(&v["fuzz"]), txt(&v["instaveis"]))}</span>
                    {if v["selftest"]["confiavel"] == true {
                        view! { <span>{crate::t!("✓ Self-test: o portão recusa os 5 portes errados.", "✓ Self-test: the gate rejects all 5 wrong ports.")}</span> }.into_any()
                    } else {
                        view! { <span class="erro">{crate::tf!("✗ Gravação fraca: o portão aprovaria {}. Dê mais entradas (inclua casos de erro).", "✗ Weak recording: the gate would approve {}. Add more inputs (include error cases).", fracas)}</span> }.into_any()
                    }}
                    <label>{crate::t!("3. Plugin portado (.wasm)", "3. Ported plugin (.wasm)")}
                        <input type="file" accept=".wasm" on:change=julgar /></label>
                </div>
            }.into_any()
        } else {
            view! { <p class="erro" role="alert">{txt(&v["error"])}</p> }.into_any()
        })}
        {move || portao.get().map(|(s, v)| if s == 200 {
            let aprovado = v["aprovado"] == true;
            view! {
                <div class="run-item">
                    <strong class=if aprovado { "" } else { "erro" }>{txt(&v["resumo"])}</strong>
                    <ul>{resumo_portao(&v).into_iter().map(|l| view! { <li>{l}</li> }).collect_view()}</ul>
                    <span class="muted">{format!("plugin {}", txt(&v["plugin_sha256"]))}</span>
                    {(!v["aprovacao_id"].is_null()).then(|| {
                        let id = txt(&v["aprovacao_id"]);
                        let id2 = id.clone();
                        view! {
                            <span>{crate::t!(
                                "Pedido aberto na caixa de aprovações. Depois de aprovar lá, instale aqui. Entrar no núcleo continua sendo só por PR.",
                                "Request opened in the approvals inbox. After approving it there, install here. Entering the core is still only by PR."
                            )}</span>
                            <button class="btn btn-sm btn-primary" disabled=move || ocupado.get() on:click=move |_| instalar(id2.clone())>
                                {crate::t!("4. Instalar plugin aprovado", "4. Install approved plugin")}</button>
                            <span class="muted">{id}</span>
                        }
                    })}
                    {move || instalado.get().map(|(s, r)| view! {
                        <span class=if s == 201 { "" } else { "erro" }>{if s == 201 {
                            crate::tf!("Instalado em {} (rascunho do PR em PROMOCAO.md).", "Installed at {} (PR draft in PROMOCAO.md).", txt(&r["pasta"]))
                        } else { txt(&r["error"]) }}</span>
                        {(s == 201).then(|| view! {
                            <p>{crate::t!(
                                "Para o plugin vir dentro do zylos, escolha a pasta com o código-fonte do porte. O pedido vai para a caixa de aprovações e, com o seu sim, abre um PR rascunho. O código e as gravações ficam visíveis para quem vê o repositório.",
                                "To ship the plugin inside zylos, choose the folder with the port source code. The request goes to the approvals inbox and, with your yes, opens a draft PR. The code and the recordings are visible to anyone who can see the repository."
                            )}</p>
                            <label>{crate::t!("5. Pasta do código-fonte do porte", "5. Port source folder")}
                                <input type="file" prop:multiple=true prop:webkitdirectory=true disabled=move || ocupado.get() on:change=promover /></label>
                        })}
                    })}
                    {move || promocao.get().map(|(s, r)| if s == 201 {
                        let id = txt(&r["aprovacao_id"]);
                        view! {
                            <span>{crate::tf!(
                                "Pedido aberto na caixa de aprovações com {} arquivos. Depois de aprovar lá, abra o PR aqui.",
                                "Request opened in the approvals inbox with {} files. After approving it there, open the PR here.",
                                r["arquivos"].as_array().map_or(0, Vec::len)
                            )}</span>
                            <button class="btn btn-sm btn-primary" disabled=move || ocupado.get() on:click=move |_| abrir_pr(id.clone())>
                                {crate::t!("6. Abrir o PR aprovado", "6. Open the approved PR")}</button>
                        }.into_any()
                    } else {
                        view! { <p class="erro" role="alert">{txt(&r["error"])}</p> }.into_any()
                    })}
                    {move || pr.get().map(|(s, r)| if s == 201 || s == 200 {
                        view! { <span>{crate::tf!("PR rascunho #{} aberto.", "Draft PR #{} opened.", txt(&r["pr"]))}</span> }.into_any()
                    } else {
                        view! { <p class="erro" role="alert">{txt(&r["error"])}</p> }.into_any()
                    })}
                </div>
            }.into_any()
        } else {
            view! { <p class="erro" role="alert">{txt(&v["error"])}</p> }.into_any()
        })}
        {move || erro.get().map(|e| view! { <p class="erro" role="alert">{e}</p> })}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_promocao_leva_so_o_codigo_fonte() {
        for (caminho, esperado) in [
            ("porte/Cargo.toml", Some("Cargo.toml")),
            ("porte/src/a/b.rs", Some("src/a/b.rs")),
            ("porte/target/x.rs", None),
            ("porte/build.rs", None),
            ("Cargo.toml", None),
        ] {
            assert_eq!(fonte_do_porte(caminho), esperado, "{caminho}");
        }
    }

    #[test]
    fn pedido_de_gravacao_le_listas_e_palavras() {
        let p = pedido_gravacao(
            "python3 ",
            "skill.py --x",
            "skill.py",
            r#"[{"a":1}]"#,
            "",
            "10",
            true,
            false,
        )
        .unwrap();
        assert_eq!(p["args"], json!(["skill.py", "--x"]));
        assert_eq!(p["entradas"], json!([{"a": 1}]));
        assert_eq!(p["regras_http"], json!([]));
        assert_eq!(p["fuzz"], 10);
        assert!(pedido_gravacao("p", "", "", r#"{"a":1}"#, "", "", false, false).is_err());
        assert!(pedido_gravacao("p", "", "", "[]", "", "", false, false).is_err());
        assert!(
            pedido_gravacao("p", "", "", "[]", "", "", false, true).is_ok(),
            "inspecionar não exige entradas"
        );
    }

    #[test]
    fn resumo_do_portao() {
        let v = json!({"checks": [
            {"nome": "casos_gravados", "passou": true, "detalhe": "5/5 batem"},
            {"nome": "sem_processo", "passou": false, "detalhe": "1 pedidos de processo"}
        ]});
        assert_eq!(
            resumo_portao(&v),
            [
                "✓ casos_gravados: 5/5 batem",
                "✗ sem_processo: 1 pedidos de processo"
            ]
        );
    }
}
