//! Formulário de projeto novo (31.13): nome, objetivo e quem trabalha nele. O gateway
//! (`POST /api/v1/projetos`) monta a empresa e instala os bots que faltam.
//!
//! Vive no módulo `extras`, montado pela aba Projetos com a chave `projeto-novo`.

use std::collections::BTreeSet;

use leptos::prelude::*;
use serde_json::{json, Value};

use crate::gateway_http::{get_json, post_json_detalhado};
use crate::ui_error::user_message;

/// Quem já vem marcado, quando existe.
const EQUIPE_PADRAO: &str = "pesquisador";

fn txt(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

/// Alguém que pode trabalhar no projeto: um bot instalado ou uma persona pronta para instalar.
#[derive(Clone, Debug, PartialEq)]
pub struct Integrante {
    pub id: String,
    pub titulo: String,
    pub resumo: String,
    pub instalado: bool,
}

/// Os bots instalados que funcionam e as personas ainda não instaladas, pelo título. O bot de uma
/// persona leva o resumo dela.
pub fn integrantes(personas: &[Value], bots: &[Value]) -> Vec<Integrante> {
    let resumo_de = |id: &str| {
        personas
            .iter()
            .find(|p| p["id"] == id)
            .map(|p| txt(&p["resumo"]))
            .unwrap_or_default()
    };
    let instalados = bots.iter().filter(|b| b["problema"].is_null()).map(|b| {
        let id = txt(&b["nome"]);
        Integrante {
            titulo: b["nome_exibicao"].as_str().unwrap_or(&id).to_string(),
            resumo: resumo_de(&id),
            instalado: true,
            id,
        }
    });
    let faltam = personas
        .iter()
        .filter(|p| !bots.iter().any(|b| b["nome"] == p["id"]))
        .map(|p| Integrante {
            id: txt(&p["id"]),
            titulo: txt(&p["titulo"]),
            resumo: txt(&p["resumo"]),
            instalado: false,
        });
    let mut v: Vec<Integrante> = instalados.chain(faltam).collect();
    v.sort_by_cached_key(|i| i.titulo.to_lowercase());
    v
}

/// O que a pessoa escreveu no formulário.
#[derive(Clone, Default)]
pub struct Campos {
    pub titulo: String,
    pub objetivo: String,
    pub equipe: BTreeSet<String>,
    pub coordenador: String,
    pub orcamento: String,
    pub instrucoes: String,
    pub pastas: String,
    pub fuso: String,
}

/// O limite de gasto, com vírgula ou ponto; vazio é sem limite. Ponto antes de três dígitos, ou
/// junto de uma vírgula, separa milhar: "1.000" é mil.
fn ler_valor(texto: &str) -> Result<Option<f64>, String> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Ok(None);
    }
    let milhar = texto.contains(',') || texto.split('.').skip(1).all(|p| p.len() == 3);
    let texto = if milhar {
        texto.replace('.', "")
    } else {
        texto.to_string()
    };
    match texto.replace(',', ".").parse::<f64>() {
        Ok(v) if v.is_finite() && v >= 0.0 => Ok(Some(v)),
        _ => Err(crate::t!(
            "O limite de gasto precisa ser um número, como 20 ou 12,50.",
            "The spending limit must be a number, such as 20 or 12.50."
        )
        .to_string()),
    }
}

/// O corpo do pedido; o que ficou vazio não vai.
pub fn corpo_do_pedido(c: &Campos) -> Result<Value, String> {
    let mut corpo = json!({
        "titulo": c.titulo.trim(),
        "objetivo": c.objetivo.trim(),
        "equipe": c.equipe,
    });
    if let Some(v) = ler_valor(&c.orcamento)? {
        corpo["orcamento_mensal_usd"] = json!(v);
    }
    for (campo, texto) in [
        ("coordenador", &c.coordenador),
        ("instrucoes", &c.instrucoes),
        ("fuso", &c.fuso),
    ] {
        if !texto.trim().is_empty() {
            corpo[campo] = json!(texto.trim());
        }
    }
    let pastas: Vec<&str> = c
        .pastas
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    if !pastas.is_empty() {
        corpo["pastas"] = json!(pastas);
    }
    Ok(corpo)
}

/// O fuso do computador de quem está na tela, como `America/Sao_Paulo`.
fn fuso_do_navegador() -> String {
    let formato = js_sys::Intl::DateTimeFormat::new(&js_sys::Array::new(), &js_sys::Object::new());
    js_sys::Reflect::get(&formato.resolved_options(), &"timeZone".into())
        .ok()
        .and_then(|v| v.as_string())
        .unwrap_or_default()
}

fn campos_iniciais() -> Campos {
    Campos {
        fuso: fuso_do_navegador(),
        ..Default::default()
    }
}

#[component]
pub fn NovoProjeto() -> impl IntoView {
    let campos = RwSignal::new(campos_iniciais());
    let opcoes = RwSignal::new(Vec::<Integrante>::new());
    let filtro = RwSignal::new(String::new());
    let falha = RwSignal::new(None::<String>);
    let enviando = RwSignal::new(false);
    let sem_modelo = RwSignal::new(false);
    wasm_bindgen_futures::spawn_local(async move {
        if let Ok(m) = super::configuracao::ler_modelo_padrao().await {
            sem_modelo.set(m.padrao.is_none_or(|p| p.trim().is_empty()));
        }
    });

    // `try_`: roda depois de um pedido, quando a pessoa já pode ter saído da tela.
    let marcar_padrao = move || {
        let existe = opcoes.try_with_untracked(|v| v.iter().any(|i| i.id == EQUIPE_PADRAO));
        if existe == Some(true) {
            campos.update(|c| {
                c.equipe.insert(EQUIPE_PADRAO.to_string());
            });
        }
    };
    wasm_bindgen_futures::spawn_local(async move {
        let personas = get_json::<Value>("/api/v1/personas").await;
        let bots = get_json::<Value>("/api/v1/bots").await;
        match (personas, bots) {
            (Ok(p), Ok(b)) => {
                let lista = |v: &Value| v.as_array().cloned().unwrap_or_default();
                opcoes.set(integrantes(&lista(&p["personas"]), &lista(&b["bots"])));
                marcar_padrao();
            }
            (Err(e), _) | (_, Err(e)) => falha.set(Some(user_message(&e))),
        }
    });

    let enviar = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        if enviando.get_untracked() {
            return;
        }
        let corpo = match campos.with_untracked(corpo_do_pedido) {
            Ok(c) => c,
            Err(e) => return falha.set(Some(e)),
        };
        enviando.set(true);
        falha.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            match post_json_detalhado::<_, Value>("/api/v1/projetos", &corpo).await {
                Ok(v) => {
                    campos.set(campos_iniciais());
                    marcar_padrao();
                    // A aba Projetos fecha o formulário e mostra o projeto criado.
                    crate::nativo::pedir_abertura("projeto", &txt(&v["nome"]));
                }
                Err(e) => falha.set(Some(user_message(&e))),
            }
            enviando.set(false);
        });
    };

    let nome_final = move || {
        let nome = zylos_contrato::projetos::nome_de_projeto(&campos.with(|c| c.titulo.clone()));
        (!nome.is_empty()).then(|| {
            view! { <span class="muted">{crate::tf!("Vai se chamar: {}", "It will be called: {}", nome)}</span> }
        })
    };

    let equipe = move || {
        let f = filtro.get().trim().to_lowercase();
        opcoes
            .get()
            .into_iter()
            .filter(|i| {
                [&i.id, &i.titulo, &i.resumo]
                    .iter()
                    .any(|t| t.to_lowercase().contains(&f))
            })
            .map(|i| {
                let (id, id2) = (i.id.clone(), i.id);
                view! {
                    <label title=i.resumo>
                        <input type="checkbox" prop:checked=move || campos.with(|c| c.equipe.contains(&id))
                            on:change=move |ev| campos.update(|c| {
                                if event_target_checked(&ev) {
                                    c.equipe.insert(id2.clone());
                                } else {
                                    c.equipe.remove(&id2);
                                }
                            }) />
                        {i.titulo}
                        {i.instalado.then(|| view! { <span class="muted">{crate::t!(" (instalado)", " (installed)")}</span> })}
                    </label>
                }
            })
            .collect_view()
    };

    let coordenadores = move || {
        opcoes
            .get()
            .into_iter()
            .map(|i| view! { <option value=i.id>{i.titulo}</option> })
            .collect_view()
    };

    view! {
        <form on:submit=enviar>
            {move || sem_modelo.get().then(|| view! {
                <p class="error-banner" role="status">
                    {crate::t!(
                        "Falta escolher o modelo de IA que os bots usam. Sem ele, o projeto é criado, mas ninguém trabalha nele.",
                        "The AI model the bots use has not been chosen yet. Without it, the project is created, but nobody works on it."
                    )}
                    <button type="button" class="btn btn-link"
                        on:click=move |_| crate::nativo::pedir_abertura("preferencias", "")>
                        {crate::t!("Escolher o modelo", "Choose the model")}
                    </button>
                </p>
            })}
            <label>
                {crate::t!("Nome do projeto", "Project name")}
                <input class="input" name="titulo" required maxlength="80"
                    prop:value=move || campos.with(|c| c.titulo.clone())
                    on:input=move |ev| campos.update(|c| c.titulo = event_target_value(&ev)) />
                {nome_final}
            </label>
            <label>
                {crate::t!("O que este projeto deve alcançar?", "What should this project achieve?")}
                <textarea class="input" name="objetivo" rows="3" required
                    prop:value=move || campos.with(|c| c.objetivo.clone())
                    on:input=move |ev| campos.update(|c| c.objetivo = event_target_value(&ev)) />
            </label>
            <fieldset>
                <legend>{crate::t!("Quem trabalha nele", "Who works on it")}</legend>
                <p class="muted">{crate::t!(
                    "O coordenador entra sozinho; marque quem vai fazer o trabalho.",
                    "The coordinator joins on its own; check who will do the work."
                )}</p>
                <input class="input" type="search" aria-label={crate::t!("Filtrar quem trabalha nele", "Filter who works on it")}
                    placeholder={crate::t!("Filtrar", "Filter")}
                    prop:value=move || filtro.get()
                    on:input=move |ev| filtro.set(event_target_value(&ev)) />
                <div class="projeto-novo-equipe">{equipe}</div>
            </fieldset>
            <details>
                <summary>{crate::t!("Mais opções", "More options")}</summary>
                <label>
                    {crate::t!("Quem coordena", "Who coordinates")}
                    <select class="input" name="coordenador" prop:value=move || campos.with(|c| c.coordenador.clone())
                        on:change=move |ev| campos.update(|c| c.coordenador = event_target_value(&ev))>
                        <option value="">{crate::t!("Gerente de projetos (recomendado)", "Project manager (recommended)")}</option>
                        {coordenadores}
                    </select>
                </label>
                <label>
                    {crate::t!("Limite de gasto por mês (US$)", "Monthly spending limit (US$)")}
                    <input class="input" name="orcamento" inputmode="decimal"
                        prop:value=move || campos.with(|c| c.orcamento.clone())
                        on:input=move |ev| campos.update(|c| c.orcamento = event_target_value(&ev)) />
                </label>
                <label>
                    {crate::t!("Instruções permanentes", "Standing instructions")}
                    <textarea class="input" name="instrucoes" rows="3"
                        prop:value=move || campos.with(|c| c.instrucoes.clone())
                        on:input=move |ev| campos.update(|c| c.instrucoes = event_target_value(&ev)) />
                </label>
                <label>
                    {crate::t!("Pastas no computador (uma por linha)", "Folders on the computer (one per line)")}
                    <textarea class="input" name="pastas" rows="2"
                        prop:value=move || campos.with(|c| c.pastas.clone())
                        on:input=move |ev| campos.update(|c| c.pastas = event_target_value(&ev)) />
                </label>
                <label>
                    {crate::t!("Fuso horário", "Time zone")}
                    <input class="input" name="fuso" prop:value=move || campos.with(|c| c.fuso.clone())
                        on:input=move |ev| campos.update(|c| c.fuso = event_target_value(&ev)) />
                </label>
            </details>
            {move || falha.get().map(|f| view! { <p class="error-banner" role="alert">{f}</p> })}
            <button type="submit" class="btn btn-primary" prop:disabled=move || enviando.get()>
                {crate::t!("Criar projeto", "Create project")}
            </button>
        </form>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integrantes_sem_repetir_e_sem_bot_quebrado() {
        let personas = [
            json!({"id": "pesquisador", "titulo": "Pesquisador", "resumo": "Busca fontes"}),
            json!({"id": "designer", "titulo": "Designer", "resumo": "Faz telas"}),
        ];
        let bots = [
            json!({"nome": "pesquisador", "nome_exibicao": "Pesquisador da casa", "problema": null}),
            json!({"nome": "dev", "nome_exibicao": null, "problema": null}),
            json!({"nome": "quebrado", "problema": "sem chave"}),
        ];
        let v: Vec<_> = integrantes(&personas, &bots)
            .into_iter()
            .map(|i| (i.titulo, i.resumo, i.instalado))
            .collect();
        let linha = |t: &str, r: &str, i| (t.to_string(), r.to_string(), i);
        assert_eq!(
            v,
            [
                linha("Designer", "Faz telas", false),
                linha("dev", "", true),
                linha("Pesquisador da casa", "Busca fontes", true),
            ]
        );
    }

    #[test]
    fn valor_com_virgula_ou_ponto() {
        assert_eq!(ler_valor(" "), Ok(None));
        assert_eq!(ler_valor("12,50"), Ok(Some(12.5)));
        assert_eq!(ler_valor("20.5"), Ok(Some(20.5)));
        assert_eq!(ler_valor("1.000"), Ok(Some(1000.0)));
        assert_eq!(ler_valor("1.234,50"), Ok(Some(1234.5)));
        for ruim in ["-1", "abc", "inf", "NaN"] {
            assert!(ler_valor(ruim).is_err(), "{ruim}");
        }
    }

    #[test]
    fn corpo_sem_o_que_ficou_vazio() {
        let mut c = Campos {
            titulo: " Meu projeto ".into(),
            objetivo: "Entregar o relatório".into(),
            equipe: ["pesquisador".to_string()].into(),
            ..Default::default()
        };
        assert_eq!(
            corpo_do_pedido(&c).unwrap(),
            json!({"titulo": "Meu projeto", "objetivo": "Entregar o relatório", "equipe": ["pesquisador"]})
        );
        c.orcamento = "12,50".into();
        c.pastas = "/a\n\n /b \n".into();
        c.fuso = "America/Sao_Paulo".into();
        let corpo = corpo_do_pedido(&c).unwrap();
        assert_eq!(corpo["orcamento_mensal_usd"], 12.5);
        assert_eq!(corpo["pastas"], json!(["/a", "/b"]));
        assert_eq!(corpo["fuso"], "America/Sao_Paulo");
        c.orcamento = "muito".into();
        assert!(corpo_do_pedido(&c).is_err());
    }
}
