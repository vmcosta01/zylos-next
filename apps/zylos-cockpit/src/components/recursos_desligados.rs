//! O que vem desligado no zylos (90.5, Preferências): o que é, por que, o que falta, e o botão.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

const CAMINHO: &str = "/api/v1/recursos";

#[derive(Debug, Clone, Deserialize)]
struct Recurso {
    id: String,
    variavel: String,
    nome_pt: String,
    nome_en: String,
    faz_pt: String,
    faz_en: String,
    porque_pt: String,
    porque_en: String,
    falta_pt: String,
    falta_en: String,
    botao: bool,
    outra_tela: bool,
    ligado_agora: bool,
    ligado_depois: bool,
    travado_por: Option<String>,
    falta_variavel: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct Lista {
    #[serde(default)]
    recursos: Vec<Recurso>,
}

#[derive(Debug, Clone, Serialize)]
struct Corpo {
    ligado: bool,
}

/// Nesta ordem na tela: dá para ligar aqui, precisa de alguma coisa antes, já ligado.
fn separar(recursos: Vec<Recurso>) -> [Vec<Recurso>; 3] {
    let mut grupos = [Vec::new(), Vec::new(), Vec::new()];
    for r in recursos {
        let grupo = if r.ligado_agora {
            2
        } else if pode_ligar_aqui(&r) {
            0
        } else {
            1
        };
        grupos[grupo].push(r);
    }
    grupos
}

/// Dá para ligar aqui: tem botão, não está travado por variável e não falta variável.
fn pode_ligar_aqui(r: &Recurso) -> bool {
    r.botao && r.travado_por.is_none() && r.falta_variavel.is_empty()
}

#[component]
pub fn RecursosDesligados() -> impl IntoView {
    let recursos = RwSignal::new(Vec::<Recurso>::new());
    let erro = RwSignal::new(None::<String>);
    let carregado = RwSignal::new(false);
    let ocupado = RwSignal::new(false);

    let mostrar = move |r: Lista| {
        recursos.try_set(r.recursos);
        erro.try_set(None);
        carregado.try_set(true);
    };

    leptos::task::spawn_local(async move {
        match crate::gateway_http::get_json_detalhado::<Lista>(CAMINHO).await {
            Ok(r) => mostrar(r),
            Err(e) => {
                erro.try_set(Some(e));
            }
        }
    });

    let alternar = move |id: String, ligado: bool| {
        ocupado.set(true);
        let corpo = Corpo { ligado };
        leptos::task::spawn_local(async move {
            match crate::gateway_http::put_json_detalhado::<_, Lista>(
                &format!("{CAMINHO}/{id}"),
                &corpo,
            )
            .await
            {
                Ok(lista) => mostrar(lista),
                Err(e) => {
                    erro.try_set(Some(e));
                }
            }
            ocupado.try_set(false);
        });
    };

    view! {
        <div class="pref-corpo" data-teste="recursos-desligados">
            {move || erro.get().map(|e| view! {
                <p class="error-banner" role="alert">{e}</p>
            })}
            {move || carregado.get().then(|| {
                let [pode, precisa, ja] = separar(recursos.get());
                [
                    (crate::tf!("Você pode ligar aqui ({})", "You can turn on here ({})", pode.len()), pode),
                    (crate::tf!("Precisa de alguma coisa antes ({})", "Needs something first ({})", precisa.len()), precisa),
                    (crate::tf!("Já ligados ({})", "Already on ({})", ja.len()), ja),
                ]
                .into_iter()
                .filter(|(_, itens)| !itens.is_empty())
                .map(|(titulo, itens)| view! {
                    <h3>{titulo}</h3>
                    {itens.into_iter().map(|r| item(r, ocupado, alternar)).collect_view()}
                })
                .collect_view()
            })}
        </div>
    }
}

fn item(
    r: Recurso,
    ocupado: RwSignal<bool>,
    alternar: impl Fn(String, bool) + Copy + Send + 'static,
) -> impl IntoView {
    let (nome, faz, porque, falta) = if crate::i18n::ingles() {
        (r.nome_en, r.faz_en, r.porque_en, r.falta_en)
    } else {
        (r.nome_pt, r.faz_pt, r.porque_pt, r.falta_pt)
    };
    let id = r.id;
    let teste = format!("recurso-{id}");
    let teste_botao = format!("{teste}-botao");
    let teste_reabrir = format!("{teste}-reabrir");
    // Desligar continua possível quando sumiu o que o recurso precisava.
    let botao =
        r.botao && r.travado_por.is_none() && (r.ligado_depois || r.falta_variavel.is_empty());
    let falta = (!r.ligado_agora && !falta.is_empty()).then(|| {
        let da_variavel = (!r.botao && !r.outra_tela).then_some(r.variavel);
        let variaveis: Vec<String> = da_variavel.into_iter().chain(r.falta_variavel).collect();
        let variaveis = variaveis.join(", ").replace('|', " / ");
        view! {
            <p class="muted">
                {crate::t!("Falta: ", "Missing: ")}{falta}
                {(!variaveis.is_empty() && r.travado_por.is_none()).then(|| crate::tf!(" Variável do sistema: {}", " System variable: {}", variaveis))}
            </p>
        }
    });
    view! {
        <div data-teste=teste>
            <strong>{nome}</strong>
            <p>{faz}</p>
            <p class="muted">{crate::t!("Por que vem desligado: ", "Why it is off: ")}{porque}</p>
            {falta}
            {r.travado_por.map(|v| view! {
                <p class="muted">{crate::tf!(
                    "Definido por uma variável do sistema neste computador ({})",
                    "Set by a system variable on this computer ({})",
                    v
                )}</p>
            })}
            {(r.ligado_depois != r.ligado_agora).then(|| view! {
                <p class="muted" data-teste=teste_reabrir>{if r.ligado_depois {
                    crate::t!("Vai ligar quando o zylos reabrir.", "Turns on when zylos reopens.")
                } else {
                    crate::t!("Vai desligar quando o zylos reabrir.", "Turns off when zylos reopens.")
                }}</p>
            })}
            {botao.then(|| view! {
                <button class="btn btn-sm" data-teste=teste_botao
                    disabled=move || ocupado.get()
                    on:click=move |_| alternar(id.clone(), !r.ligado_depois)>
                    {if r.ligado_depois { crate::t!("Desligar", "Turn off") } else { crate::t!("Ligar", "Turn on") }}
                </button>
            })}
        </div>
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn separa_nos_tres_grupos() {
        let um = |id: &str, agora: bool, botao: bool, falta: &[&str], travado: Option<&str>| {
            serde_json::from_value::<Recurso>(serde_json::json!({
                "id": id, "variavel": "ZYLOS_X", "nome_pt": "", "nome_en": "", "faz_pt": "",
                "faz_en": "", "porque_pt": "", "porque_en": "", "falta_pt": "", "falta_en": "",
                "botao": botao, "outra_tela": false, "ligado_agora": agora, "ligado_depois": agora,
                "travado_por": travado, "falta_variavel": falta,
            }))
            .unwrap()
        };
        let grupos = separar(vec![
            um("pode", false, true, &[], None),
            um("falta", false, true, &["ZYLOS_Y"], None),
            um("sem-botao", false, false, &[], None),
            um("travado", false, true, &[], Some("ZYLOS_X")),
            um("ligado", true, true, &[], None),
        ]);
        let ids = grupos.map(|g| g.into_iter().map(|r| r.id).collect::<Vec<_>>());
        assert_eq!(ids[0], ["pode"]);
        assert_eq!(ids[1], ["falta", "sem-botao", "travado"]);
        assert_eq!(ids[2], ["ligado"]);
    }
}
