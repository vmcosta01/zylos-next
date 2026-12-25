//! Agendadas do projeto (31.11): numa lista só, o que vai rodar sozinho, do que acontece primeiro
//! ao último, com o botão de cancelar os retornos marcados pelo coordenador.
//!
//! Vive no módulo `extras`, montada pela aba Projetos com a chave `agendadas:<projeto>`.

use leptos::prelude::*;
use serde_json::{json, Value};

use super::projetos_panel::data_no_fuso;
use crate::auth::url_encode;
use crate::gateway_http::{delete_json, get_json};
use crate::ui_error::user_message;

/// De quanto em quanto tempo a lista se atualiza.
const PERIODO_SEGUNDOS: u64 = 30;

fn txt(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

/// O que é cada linha, em palavras.
pub fn nome_do_tipo(tipo: &str) -> String {
    match tipo {
        "despertar" => crate::t!("Retorno do coordenador", "Coordinator check-in"),
        "lembrete" => crate::t!("Lembrete de conversa", "Conversation reminder"),
        "pulso" => crate::t!("Rotina do cargo", "Role routine"),
        "fluxo" => crate::t!("Fluxo", "Flow"),
        "gatilho" => crate::t!("Gatilho", "Trigger"),
        _ => crate::t!("Agendado", "Scheduled"),
    }
    .to_string()
}

/// Um cron comum em palavras; o que não é comum fica como está.
pub fn repete_em_palavras(cron: &str) -> String {
    let partes: Vec<&str> = cron.split_whitespace().collect();
    let [minuto, hora, "*", "*", dia] = partes[..] else {
        return cron.to_string();
    };
    if let (Some(n), "*", "*") = (minuto.strip_prefix("*/"), hora, dia) {
        return crate::tf!("a cada {} min", "every {} min", n);
    }
    let (Ok(m), Ok(h)) = (minuto.parse::<u32>(), hora.parse::<u32>()) else {
        return cron.to_string();
    };
    let dias = match dia {
        "*" => crate::t!("todo dia", "every day"),
        "1-5" => crate::t!("dias úteis", "weekdays"),
        "0" | "7" => crate::t!("todo domingo", "every Sunday"),
        "1" => crate::t!("toda segunda", "every Monday"),
        "2" => crate::t!("toda terça", "every Tuesday"),
        "3" => crate::t!("toda quarta", "every Wednesday"),
        "4" => crate::t!("toda quinta", "every Thursday"),
        "5" => crate::t!("toda sexta", "every Friday"),
        "6" => crate::t!("todo sábado", "every Saturday"),
        _ => return cron.to_string(),
    };
    crate::tf!("{} às {:02}:{:02}", "{} at {:02}:{:02}", dias, h, m)
}

/// Quanto falta para `quando`: "em 5 min", "em 2 h", "em 3 dias". Texto que não é data dá vazio.
pub fn falta(quando: &str, agora: chrono::DateTime<chrono::Utc>) -> String {
    let Ok(quando) = chrono::DateTime::parse_from_rfc3339(quando) else {
        return String::new();
    };
    let falta = quando.with_timezone(&chrono::Utc) - agora;
    match falta.num_minutes() {
        _ if falta <= chrono::Duration::zero() => crate::t!("atrasado", "overdue").to_string(),
        0 => crate::t!("em menos de 1 min", "in less than 1 min").to_string(),
        m @ 1..=59 => crate::tf!("em {} min", "in {} min", m),
        m @ 60..=1439 => crate::tf!("em {} h", "in {} h", m / 60),
        1440..=2879 => crate::t!("em 1 dia", "in 1 day").to_string(),
        m => crate::tf!("em {} dias", "in {} days", m / 1440),
    }
}

/// O erro da última tentativa, com quantas já falharam.
fn aviso_de_erro(item: &Value) -> Option<String> {
    let erro = item["erro"].as_str().filter(|e| !e.is_empty())?;
    Some(match item["tentativas"].as_u64().unwrap_or(0) {
        0 => erro.to_string(),
        n => crate::tf!("Falhou {} vez(es): {}", "Failed {} time(s): {}", n, erro),
    })
}

#[component]
pub fn AgendadasDoProjeto(projeto: String) -> impl IntoView {
    let projeto = StoredValue::new(projeto);
    let rota = move || {
        format!(
            "/api/v1/projetos/{}/agenda",
            url_encode(&projeto.get_value())
        )
    };
    let itens = RwSignal::new(None::<Vec<Value>>);
    let deslocamento = RwSignal::new(0_i64);
    let falha = RwSignal::new(None::<String>);
    // O item que a pessoa pediu para cancelar e ainda não confirmou.
    let confirmando = RwSignal::new(None::<u64>);

    let carregar = move || {
        // Lido já: se a pessoa trocar de aba no meio do pedido, `projeto` não existe mais.
        let rota = rota();
        async move {
            match get_json::<Value>(&rota).await {
                Ok(v) => {
                    deslocamento.set(v["deslocamento_min"].as_i64().unwrap_or(0));
                    itens.set(Some(v["itens"].as_array().cloned().unwrap_or_default()));
                    falha.set(None);
                }
                Err(e) => falha.set(Some(user_message(&e))),
            }
        }
    };
    wasm_bindgen_futures::spawn_local(carregar());
    super::vivo::repetir(std::time::Duration::from_secs(PERIODO_SEGUNDOS), carregar);

    let cancelar = move |id: u64| {
        if confirmando.get_untracked() != Some(id) {
            confirmando.set(Some(id));
            return;
        }
        confirmando.set(None);
        let (item, recarregar) = (format!("{}/{id}", rota()), carregar());
        wasm_bindgen_futures::spawn_local(async move {
            let r = delete_json::<Value, Value>(&item, &json!({})).await;
            recarregar.await;
            if let Err(e) = r {
                falha.set(Some(user_message(&e)));
            }
        });
    };

    let linha = move |item: Value| {
        let quando = item["quando"].as_str().map(|q| {
            view! {
                <div>{data_no_fuso(q, deslocamento.get())}</div>
                <div class="muted">{falta(q, chrono::Utc::now())}</div>
            }
        });
        let repete = match item["repete"].as_str() {
            Some(c) => repete_em_palavras(c),
            None => crate::t!("uma vez", "once").to_string(),
        };
        let abrir = item["conversa"].as_u64().map(|c| {
            let destino = format!("{}/{c}", projeto.get_value());
            view! {
                <button class="btn btn-sm" on:click=move |_| crate::nativo::pedir_abertura("projeto", &destino)>
                    {crate::t!("Abrir conversa", "Open conversation")}
                </button>
            }
        });
        let id = item["id"]
            .as_u64()
            .filter(|_| item["pode_cancelar"] == true);
        view! {
            <tr>
                <td>{quando}</td>
                <td>
                    <strong>{txt(&item["titulo"])}</strong>
                    <div class="muted">{nome_do_tipo(&txt(&item["tipo"]))}" "{txt(&item["detalhe"])}</div>
                    {aviso_de_erro(&item).map(|e| view! { <p class="error-text">{e}</p> })}
                </td>
                <td>{repete}</td>
                <td>
                    {abrir}
                    {id.map(|id| view! {
                        <button class="btn btn-sm" on:click=move |_| cancelar(id)>
                            {move || if confirmando.get() == Some(id) {
                                crate::t!("Cancelar mesmo?", "Really cancel?")
                            } else {
                                crate::t!("Cancelar", "Cancel")
                            }}
                        </button>
                    })}
                </td>
            </tr>
        }
    };

    let tabela = move || {
        let Some(v) = itens.get() else {
            return falha.get().is_none().then(|| {
                view! { <p class="muted">{crate::t!("Carregando…", "Loading…")}</p> }.into_any()
            });
        };
        if v.is_empty() {
            return Some(view! {
                <p class="muted">{crate::t!(
                    "Nada agendado. Peça ao coordenador para voltar a olhar algo numa hora marcada.",
                    "Nothing scheduled. Ask the coordinator to look at something again at a set time."
                )}</p>
            }.into_any());
        }
        Some(
            view! {
                <table class="projeto-tabela">
                    <thead><tr>
                        <th>{crate::t!("Quando", "When")}</th>
                        <th>{crate::t!("O quê", "What")}</th>
                        <th>{crate::t!("Repete", "Repeats")}</th>
                        <th></th>
                    </tr></thead>
                    <tbody>{v.into_iter().map(linha).collect_view()}</tbody>
                </table>
            }
            .into_any(),
        )
    };

    view! {
        <section aria-label={crate::t!("Agendadas", "Scheduled")}>
            <p class="muted">{crate::t!("O que vai rodar sozinho neste projeto.", "What will run on its own in this project.")}</p>
            {move || falha.get().map(|f| view! { <p class="error-banner" role="status">{f}</p> })}
            {tabela}
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cron_em_palavras() {
        for (cron, palavras) in [
            ("0 8 * * *", "todo dia às 08:00"),
            ("30 9 * * 1-5", "dias úteis às 09:30"),
            ("0 8 * * 1", "toda segunda às 08:00"),
            ("0 8 * * 7", "todo domingo às 08:00"),
            ("*/30 * * * *", "a cada 30 min"),
            ("0 8 1 * *", "0 8 1 * *"),
            ("0 8 * * 1,3", "0 8 * * 1,3"),
            ("a cada 90 min", "a cada 90 min"),
        ] {
            assert_eq!(repete_em_palavras(cron), palavras);
        }
    }

    #[test]
    fn quanto_falta() {
        let agora = "2026-12-26T11:00:00Z".parse().unwrap();
        for (quando, texto) in [
            ("2026-12-26T10:00:00Z", "atrasado"),
            ("2026-12-26T11:00:30Z", "em menos de 1 min"),
            ("2026-12-26T08:05:00-03:00", "em 5 min"),
            ("2026-12-26T13:00:00Z", "em 2 h"),
            ("2026-12-27T12:00:00Z", "em 1 dia"),
            ("2026-12-29T11:00:00Z", "em 3 dias"),
            ("x", ""),
        ] {
            assert_eq!(falta(quando, agora), texto);
        }
    }

    #[test]
    fn erro_com_tentativas() {
        assert_eq!(aviso_de_erro(&json!({"erro": "", "tentativas": 0})), None);
        assert_eq!(
            aviso_de_erro(&json!({"erro": "horário inválido", "tentativas": 0})).as_deref(),
            Some("horário inválido")
        );
        assert_eq!(
            aviso_de_erro(&json!({"erro": "sem rede", "tentativas": 2})).as_deref(),
            Some("Falhou 2 vez(es): sem rede")
        );
    }
}
