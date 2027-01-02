//! Ajustes automáticos (Preferências): cópia de segurança e resumo da manhã, gravados no
//! gateway. O que uma variável do sistema fixa aparece travado, com o nome dela.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use super::copia_trancada::{CopiaTrancada, Situacao};

const CAMINHO: &str = "/api/v1/ajustes";

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
struct Copia {
    ligada: bool,
    horas: u32,
    manter: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
struct ResumoManha {
    ligado: bool,
    hora: String,
}

/// Resumo antes de tarefa grande.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum ResumoAntes {
    #[default]
    QuemPrograma,
    Todos,
    Nunca,
}

/// O corpo do PUT, e o que o GET traz dentro de `ajustes`.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
struct Ajustes {
    copia: Copia,
    resumo_manha: ResumoManha,
    #[serde(default)]
    resumo_antes: ResumoAntes,
    #[serde(default)]
    resposta_direta: bool,
}

/// A variável do sistema que fixa cada ajuste, se houver.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
struct TravadoPor {
    copia: Option<String>,
    resumo_manha: Option<String>,
    #[serde(default)]
    resumo_antes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct Resposta {
    ajustes: Ajustes,
    #[serde(default)]
    travado_por: TravadoPor,
    /// RFC 3339; `None` = nenhuma cópia ainda.
    #[serde(default)]
    ultima_copia: Option<String>,
    #[serde(flatten)]
    situacao: Situacao,
}

/// Monta o corpo do PUT a partir dos campos da tela. Os limites, quem confere é o gateway.
fn montar_envio(
    ligada: bool,
    horas: &str,
    manter: &str,
    ligado: bool,
    hora: &str,
    resumo_antes: ResumoAntes,
    resposta_direta: bool,
) -> Result<Ajustes, String> {
    let numero = |t: &str| {
        t.trim().parse::<u32>().map_err(|_| {
            crate::t!(
                "Preencha as horas e a quantidade de cópias com números inteiros.",
                "Fill in the hours and the number of backups with whole numbers."
            )
            .to_string()
        })
    };
    Ok(Ajustes {
        copia: Copia {
            ligada,
            horas: numero(horas)?,
            manter: numero(manter)?,
        },
        resumo_manha: ResumoManha {
            ligado,
            hora: hora.trim().to_string(),
        },
        resumo_antes,
        resposta_direta,
    })
}

/// "2026-12-25T12:00:00Z" na hora do computador; texto que não é data volta como veio.
pub(super) fn data_local(rfc3339: &str) -> String {
    chrono::DateTime::parse_from_rfc3339(rfc3339).map_or_else(
        |_| rfc3339.to_string(),
        |d| {
            d.with_timezone(&chrono::Local)
                .format("%d/%m/%Y %H:%M")
                .to_string()
        },
    )
}

#[component]
pub fn AjustesAutomaticos() -> impl IntoView {
    let copia_ligada = RwSignal::new(false);
    let copia_horas = RwSignal::new(String::new());
    let copia_manter = RwSignal::new(String::new());
    let resumo_ligado = RwSignal::new(false);
    let resumo_hora = RwSignal::new(String::new());
    let resumo_antes = RwSignal::new(ResumoAntes::default());
    let resposta_direta = RwSignal::new(false);
    let travado = RwSignal::new(TravadoPor::default());
    let ultima = RwSignal::new(None::<String>);
    let situacao = RwSignal::new(Situacao::default());
    let erro = RwSignal::new(None::<String>);
    let salvo = RwSignal::new(false);
    let ocupado = RwSignal::new(false);
    let carregado = RwSignal::new(false);

    // Fechar a tela no meio do pedido derruba os sinais: daqui para baixo, só `try_`.
    let mostrar = move |r: Resposta| {
        copia_ligada.try_set(r.ajustes.copia.ligada);
        copia_horas.try_set(r.ajustes.copia.horas.to_string());
        copia_manter.try_set(r.ajustes.copia.manter.to_string());
        resumo_ligado.try_set(r.ajustes.resumo_manha.ligado);
        resumo_hora.try_set(r.ajustes.resumo_manha.hora);
        resumo_antes.try_set(r.ajustes.resumo_antes);
        resposta_direta.try_set(r.ajustes.resposta_direta);
        travado.try_set(r.travado_por);
        ultima.try_set(r.ultima_copia);
        situacao.try_set(r.situacao);
        erro.try_set(None);
        carregado.try_set(true);
    };

    leptos::task::spawn_local(async move {
        match crate::gateway_http::get_json_detalhado::<Resposta>(CAMINHO).await {
            Ok(r) => mostrar(r),
            Err(e) => {
                erro.try_set(Some(e));
            }
        }
    });

    let salvar = move |_| {
        salvo.set(false);
        let envio = match montar_envio(
            copia_ligada.get_untracked(),
            &copia_horas.get_untracked(),
            &copia_manter.get_untracked(),
            resumo_ligado.get_untracked(),
            &resumo_hora.get_untracked(),
            resumo_antes.get_untracked(),
            resposta_direta.get_untracked(),
        ) {
            Ok(e) => e,
            Err(e) => return erro.set(Some(e)),
        };
        ocupado.set(true);
        leptos::task::spawn_local(async move {
            match crate::gateway_http::put_json_detalhado::<_, Resposta>(CAMINHO, &envio).await {
                Ok(r) => {
                    mostrar(r);
                    salvo.try_set(true);
                }
                Err(e) => {
                    erro.try_set(Some(e));
                }
            }
            ocupado.try_set(false);
        });
    };

    view! {
        <div class="pref-corpo" data-teste="ajustes-automaticos">
            {move || erro.get().map(|e| view! {
                <p class="error-banner" role="alert">{e}</p>
            })}
            {move || carregado.get().then(|| view! {
                <div data-teste="ajustes-form" style="display:flex;flex-direction:column;gap:8px">
                    <h3>{crate::t!("Cópia de segurança automática", "Automatic backup")}</h3>
                    <p class="muted">{crate::t!(
                        "Guarda uma cópia dos seus dados de tempos em tempos, para você poder voltar a uma versão anterior se algo sair errado.",
                        "Keeps a copy of your data at regular intervals, so you can go back to an earlier version if something goes wrong."
                    )}</p>
                    <p class="muted" data-teste="ultima-copia">{move || match ultima.get() {
                        Some(d) => crate::tf!("Última cópia: {}", "Last backup: {}", data_local(&d)),
                        None => crate::t!("Nenhuma cópia feita ainda.", "No backup made yet.").to_string(),
                    }}</p>
                    <CopiaTrancada situacao />
                    {move || travado.get().copia.map(|nome| view! {
                        <p class="muted" data-teste="copia-travada">
                            {crate::t!("Definido por uma variável do sistema neste computador (", "Set by a system variable on this computer (")}
                            {nome}
                            {")"}
                        </p>
                    })}
                    <label>
                        <input type="checkbox" data-teste="copia-ligada"
                            prop:checked=move || copia_ligada.get()
                            disabled=move || travado.with(|t| t.copia.is_some())
                            on:change=move |ev| copia_ligada.set(event_target_checked(&ev)) />
                        {crate::t!("Ligar a cópia de segurança automática", "Turn on automatic backup")}
                    </label>
                    <label>
                        {crate::t!("Fazer uma cópia a cada (horas)", "Make a backup every (hours)")}
                        <input class="input" type="number" min="1" max="720" data-teste="copia-horas"
                            prop:value=move || copia_horas.get()
                            disabled=move || travado.with(|t| t.copia.is_some())
                            on:input=move |ev| copia_horas.set(event_target_value(&ev)) />
                    </label>
                    <label>
                        {crate::t!("Guardar quantas cópias", "How many backups to keep")}
                        <input class="input" type="number" min="1" max="100" data-teste="copia-manter"
                            prop:value=move || copia_manter.get()
                            disabled=move || travado.with(|t| t.copia.is_some())
                            on:input=move |ev| copia_manter.set(event_target_value(&ev)) />
                    </label>
                    <h3>{crate::t!("Resumo da manhã", "Morning summary")}</h3>
                    <p class="muted">{crate::t!(
                        "Todo dia, na hora marcada, o zylos junta o que aconteceu e o que espera você e manda como aviso.",
                        "Every day, at the chosen time, zylos gathers what happened and what is waiting for you and sends it as a notice."
                    )}</p>
                    {move || travado.get().resumo_manha.map(|nome| view! {
                        <p class="muted" data-teste="resumo-travado">
                            {crate::t!("Definido por uma variável do sistema neste computador (", "Set by a system variable on this computer (")}
                            {nome}
                            {")"}
                        </p>
                    })}
                    <label>
                        <input type="checkbox" data-teste="resumo-ligado"
                            prop:checked=move || resumo_ligado.get()
                            disabled=move || travado.with(|t| t.resumo_manha.is_some())
                            on:change=move |ev| resumo_ligado.set(event_target_checked(&ev)) />
                        {crate::t!("Ligar o resumo da manhã", "Turn on the morning summary")}
                    </label>
                    <label>
                        {crate::t!("Hora do resumo", "Summary time")}
                        <input class="input" type="time" data-teste="resumo-hora"
                            prop:value=move || resumo_hora.get()
                            disabled=move || travado.with(|t| t.resumo_manha.is_some())
                            on:input=move |ev| resumo_hora.set(event_target_value(&ev)) />
                    </label>
                    <h3>{crate::t!("Resumo antes de tarefa grande", "Summary before a big task")}</h3>
                    <p class="muted">{crate::t!(
                        "Antes de começar uma tarefa grande, o bot mostra um resumo simples do que vai mudar e só começa depois do seu sim.",
                        "Before starting a big task, the bot shows a simple summary of what will change and only starts after your yes."
                    )}</p>
                    {move || travado.get().resumo_antes.map(|nome| view! {
                        <p class="muted" data-teste="resumo-antes-travado">
                            {crate::t!("Definido por uma variável do sistema neste computador (", "Set by a system variable on this computer (")}
                            {nome}
                            {")"}
                        </p>
                    })}
                    <label>
                        {crate::t!("Resumo antes de tarefa grande", "Summary before a big task")}
                        <select class="input" data-teste="resumo-antes"
                            disabled=move || travado.with(|t| t.resumo_antes.is_some())
                            on:change=move |ev| resumo_antes.set(match event_target_value(&ev).as_str() {
                                "todos" => ResumoAntes::Todos,
                                "nunca" => ResumoAntes::Nunca,
                                _ => ResumoAntes::QuemPrograma,
                            })>
                            <option value="quem_programa" selected=move || resumo_antes.get() == ResumoAntes::QuemPrograma>{crate::t!("Só nos bots que programam (recomendado)", "Only on bots that program (recommended)")}</option>
                            <option value="todos" selected=move || resumo_antes.get() == ResumoAntes::Todos>{crate::t!("Em todos os bots", "On all bots")}</option>
                            <option value="nunca" selected=move || resumo_antes.get() == ResumoAntes::Nunca>{crate::t!("Nunca", "Never")}</option>
                        </select>
                    </label>
                    <h3>{crate::t!("Respostas diretas", "Direct replies")}</h3>
                    <p class="muted">{crate::t!(
                        "O zylos começa pela resposta, sem saudação nem despedida.",
                        "Zylos starts with the answer, with no greeting or farewell."
                    )}</p>
                    <label>
                        <input type="checkbox" data-teste="resposta-direta"
                            prop:checked=move || resposta_direta.get()
                            on:change=move |ev| resposta_direta.set(event_target_checked(&ev)) />
                        {crate::t!("Respostas diretas", "Direct replies")}
                    </label>
                    <button class="btn" data-teste="ajustes-salvar"
                        disabled=move || ocupado.get()
                        on:click=salvar>
                        {crate::t!("Salvar", "Save")}
                    </button>
                    {move || salvo.get().then(|| view! {
                        <p class="muted" data-teste="ajustes-salvo">{crate::t!("Salvo", "Saved")}</p>
                    })}
                </div>
            })}
        </div>
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn envio_tem_o_formato_do_gateway() {
        let e = montar_envio(true, " 12 ", "3", true, "07:30", ResumoAntes::Todos, true).unwrap();
        assert_eq!(
            serde_json::to_value(e).unwrap(),
            serde_json::json!({
                "copia": {"ligada": true, "horas": 12, "manter": 3},
                "resumo_manha": {"ligado": true, "hora": "07:30"},
                "resumo_antes": "todos",
                "resposta_direta": true,
            })
        );
    }

    #[test]
    fn numero_ruim_avisa_em_vez_de_virar_o_padrao() {
        assert!(
            montar_envio(true, "", "7", false, "08:00", ResumoAntes::default(), false).is_err()
        );
        assert!(montar_envio(
            true,
            "24",
            "abc",
            false,
            "08:00",
            ResumoAntes::default(),
            false
        )
        .is_err());
    }

    #[test]
    fn le_a_resposta_do_gateway() {
        let r: Resposta = serde_json::from_value(serde_json::json!({
            "ajustes": {
                "copia": {"ligada": true, "horas": 24, "manter": 7},
                "resumo_manha": {"ligado": false, "hora": "08:00"},
            },
            "travado_por": {"copia": "ZYLOS_BACKUP_A_CADA_HORAS", "resumo_manha": null},
            "ultima_copia": null,
        }))
        .unwrap();
        assert!(!r.ajustes.resposta_direta);
        assert_eq!(r.ajustes.resumo_antes, ResumoAntes::QuemPrograma);
        assert_eq!(r.ajustes.copia.manter, 7);
        assert!(r.travado_por.copia.is_some() && r.travado_por.resumo_manha.is_none());
        assert!(r.travado_por.resumo_antes.is_none());
    }

    #[test]
    fn le_resumo_antes_e_travado() {
        let r: Resposta = serde_json::from_value(serde_json::json!({
            "ajustes": {
                "copia": {"ligada": true, "horas": 24, "manter": 7},
                "resumo_manha": {"ligado": false, "hora": "08:00"},
                "resumo_antes": "nunca",
            },
            "travado_por": {"copia": null, "resumo_manha": null, "resumo_antes": "ZYLOS_RESUMO_ANTES"},
            "ultima_copia": null,
        }))
        .unwrap();
        assert_eq!(r.ajustes.resumo_antes, ResumoAntes::Nunca);
        assert_eq!(
            r.travado_por.resumo_antes.as_deref(),
            Some("ZYLOS_RESUMO_ANTES")
        );
    }
}
