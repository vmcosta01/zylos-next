//! Aviso, em qualquer aba, das petições que ficaram "não confirmado" no PJe. Não tem botão de
//! fechar: some só quando a pessoa marca "está lá" ou "protocolar de novo".
//!
//! O módulo principal só pergunta se há alguma ([`HospedeDoAviso`]); o aviso em si vive no `extras`,
//! pelo limite de 1 MB na abertura. Os dois e a aba Protocolos conversam por evento da janela.

use chrono::NaiveDate;
use leptos::prelude::*;
use serde_json::Value;

use super::extra_host::ExtraPorChave;
use crate::tabs::Tab;

/// De quanto em quanto tempo relê a lista: com o zylos aberto de um dia para o outro, o texto
/// precisa passar a dizer que o prazo é hoje.
#[cfg(target_arch = "wasm32")]
const RELER_MS: u32 = 10 * 60 * 1000;

const EVENTO_MUDOU: &str = "zylos-peticoes-mudou";
const NAO_CONFIRMADO: &str = "nao_confirmado";

pub(crate) fn avisar_que_mudou() {
    crate::nativo::disparar(EVENTO_MUDOU, "");
}

#[derive(Debug, Clone, PartialEq)]
struct Pendente {
    numero: String,
    representado: String,
    prazo: Option<NaiveDate>,
}

/// Lê só o que o aviso mostra: petição com outro campo estragado ainda aparece. A de prazo mais
/// próximo vem primeiro, e as sem prazo no fim.
fn nao_confirmadas(resposta: &Value) -> Vec<Pendente> {
    let itens = resposta["protocolos"].as_array().into_iter().flatten();
    let mut lista: Vec<Pendente> = itens
        .filter(|p| p["situacao"] == NAO_CONFIRMADO)
        .map(|p| {
            let texto = |campo: &str| p["dados"][campo].as_str().unwrap_or_default();
            Pendente {
                numero: texto("numero").to_string(),
                representado: texto("representado").to_string(),
                prazo: texto("prazo").parse().ok(),
            }
        })
        .collect();
    lista.sort_by_key(|p| (p.prazo.is_none(), p.prazo));
    lista
}

/// As petições e o dia em que foram lidas, que decide o texto do prazo.
type Lidas = (Vec<Pendente>, NaiveDate);

fn hoje() -> NaiveDate {
    chrono::Local::now().date_naive()
}

/// Fica no app principal: monta o aviso só quando há petição sem confirmação.
#[component]
pub fn HospedeDoAviso(active_tab: ReadSignal<Tab>) -> impl IntoView {
    let tem = RwSignal::new(false);
    let sem_acesso = RwSignal::new(false);
    Effect::new(move |_| {
        active_tab.track();
        avisar_que_mudou();
    });
    #[cfg(target_arch = "wasm32")]
    gloo_timers::callback::Interval::new(RELER_MS, avisar_que_mudou).forget();
    let _ouvinte = window_event_listener_untyped(EVENTO_MUDOU, move |_| {
        if sem_acesso.get_untracked() {
            return;
        }
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::get_json_http::<Value>("/api/v1/peticoes").await {
                Ok(v) => tem.set(
                    v["protocolos"]
                        .as_array()
                        .is_some_and(|l| l.iter().any(|p| p["situacao"] == NAO_CONFIRMADO)),
                ),
                // Só o dono e o administrador cuidam dos protocolos: não pergunta de novo.
                Err(e) if e.status == Some(403) => sem_acesso.set(true),
                // Falha de rede deixa o aviso como estava: ele não pode sumir por engano.
                Err(_) => {}
            }
        });
    });
    let tem = Memo::new(move |_| tem.get());
    move || {
        tem.get().then(|| {
            view! {
                <div class="aviso-peticoes" class:na-aba=move || active_tab.get() == Tab::Peticoes>
                    <ExtraPorChave chave="aviso-peticoes" />
                </div>
            }
        })
    }
}

/// Sem resposta, deixa o aviso como estava.
fn reler(lidas: RwSignal<Lidas>) {
    wasm_bindgen_futures::spawn_local(async move {
        if let Ok(v) = crate::gateway_http::get_json_http::<Value>("/api/v1/peticoes").await {
            let novo = (nao_confirmadas(&v), hoje());
            // Sem mudança, não redesenha: o leitor de tela leria tudo de novo a cada aba.
            if lidas.try_with_untracked(|atual| *atual != novo) == Some(true) {
                lidas.set(novo);
            }
        }
    });
}

/// O que dizer do prazo. O `bool` pede destaque: véspera, dia do prazo ou prazo vencido.
fn sobre_o_prazo(prazo: Option<NaiveDate>, hoje: NaiveDate) -> (String, bool) {
    let Some(prazo) = prazo else {
        return (String::new(), false);
    };
    let dia = prazo.format("%d/%m/%Y");
    match prazo.signed_duration_since(hoje).num_days() {
        ..0 => (
            crate::tf!("O prazo venceu em {dia}.", "The deadline passed on {dia}."),
            true,
        ),
        0 => (
            crate::t!("O prazo é HOJE.", "The deadline is TODAY.").to_string(),
            true,
        ),
        1 => (
            crate::t!("O prazo é AMANHÃ.", "The deadline is TOMORROW.").to_string(),
            true,
        ),
        _ => (crate::tf!("Prazo: {dia}.", "Deadline: {dia}."), false),
    }
}

#[component]
pub fn AvisoNaoConfirmado() -> impl IntoView {
    let lidas = RwSignal::new((Vec::new(), hoje()));
    reler(lidas);
    let ouvinte = window_event_listener_untyped(EVENTO_MUDOU, move |_| reler(lidas));
    on_cleanup(move || ouvinte.remove());

    move || {
        let (lista, hoje) = lidas.get();
        (!lista.is_empty()).then(|| {
            let linhas = lista
                .into_iter()
                .map(|p| {
                    let (prazo, destaque) = sobre_o_prazo(p.prazo, hoje);
                    view! {
                        <li>
                            {format!("{} ({}) ", p.numero, p.representado)}
                            {if destaque {
                                view! { <strong>{prazo}</strong> }.into_any()
                            } else {
                                prazo.into_any()
                            }}
                        </li>
                    }
                })
                .collect_view();
            view! {
                <div class="error-banner" role="alert" data-testid="aviso-nao-confirmado">
                    <strong>{crate::t!(
                        "Envio não confirmado no PJe. Confira no processo se a petição está lá.",
                        "Filing not confirmed in PJe. Check in the case whether the petition is there."
                    )}</strong>
                    <ul>{linhas}</ul>
                    <button class="cta-retry" on:click=|_| crate::nativo::pedir_abertura("tela", "tab.peticoes")>
                        {crate::t!("Abrir Protocolos", "Open Filings")}
                    </button>
                </div>
            }
        })
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn destaca_vespera_dia_e_vencido() {
        let hoje = NaiveDate::from_ymd_opt(2026, 7, 14).expect("data");
        for (prazo, trecho, destaque) in [
            ("2026-07-16", "16/07/2026", false),
            ("2026-07-15", "AMANHÃ", true),
            ("2026-07-14", "HOJE", true),
            ("2026-07-13", "venceu em 13/07/2026", true),
            ("", "", false),
        ] {
            let (texto, forte) = sobre_o_prazo(prazo.parse().ok(), hoje);
            assert!(texto.contains(trecho), "{prazo:?}: {texto}");
            assert_eq!(forte, destaque, "{prazo:?}");
        }
    }

    #[test]
    fn so_as_nao_confirmadas_mesmo_com_item_estragado() {
        let dados =
            json!({"numero": "n", "representado": "Fulana de Teste", "prazo": "2026-07-15"});
        let lista = nao_confirmadas(&json!({"protocolos": [
            {"id": 1},
            {"situacao": "protocolado", "dados": dados},
            {"situacao": "nao_confirmado"},
            {"situacao": "nao_confirmado", "dados": dados},
        ]}));
        assert_eq!(lista.len(), 2);
        assert_eq!(lista[0].numero, "n");
        assert_eq!(lista[0].prazo, NaiveDate::from_ymd_opt(2026, 7, 15));
        assert_eq!(lista[1].prazo, None);
        assert!(nao_confirmadas(&json!({})).is_empty());
    }
}
