//! Supervisão humana (Preferências): com ou sem, no geral e por bot, e os passos graves que
//! ainda pedem o sim da pessoa. Cada mudança grava na hora.

use std::collections::BTreeMap;

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

const CAMINHO: &str = "/api/v1/supervisao";

#[derive(Debug, Clone, Deserialize)]
struct Resposta {
    supervisao: Supervisao,
    passos: Vec<Passo>,
    bots: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct Supervisao {
    geral: Escolha,
    bots: BTreeMap<String, Escolha>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct Escolha {
    supervisao: bool,
    #[serde(default)]
    liberados: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct Passo {
    chave: String,
    rotulo: String,
    descricao: String,
}

/// Marca ou desmarca um passo em `liberados`: `pede` tira da lista, não pede põe.
fn alternar_passo(liberados: &mut Vec<String>, chave: &str, pede: bool) {
    if pede {
        liberados.retain(|c| c != chave);
    } else if !liberados.iter().any(|c| c == chave) {
        liberados.push(chave.to_string());
    }
}

/// Escolha do bot: `None` = igual ao geral, `Some` = a escolha do bot.
fn definir_bot(bots: &mut BTreeMap<String, Escolha>, nome: &str, escolha: Option<Escolha>) {
    match escolha {
        Some(e) => {
            bots.insert(nome.to_string(), e);
        }
        None => {
            bots.remove(nome);
        }
    }
}

/// Os passos que ainda pedem o sim, com uma caixa cada; `mudar` recebe a chave e se ela pede.
fn caixas(
    passos: Vec<Passo>,
    liberados: Vec<String>,
    teste: &str,
    mudar: impl Fn(String, bool) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let itens = passos
        .into_iter()
        .map(|p| {
            let pede = !liberados.contains(&p.chave);
            let id = format!("{teste}-{}", p.chave);
            let chave = p.chave;
            view! {
                <div style="margin:0 0 var(--space-2,8px) 24px">
                    <label>
                        <input type="checkbox" data-teste=id prop:checked=pede
                            on:change=move |ev| mudar(chave.clone(), event_target_checked(&ev)) />
                        " " {p.rotulo}
                    </label>
                    <p class="muted" style="margin:0 0 0 24px">{p.descricao}</p>
                    {(!pede).then(|| view! {
                        <p role="status" style="margin:0 0 0 24px"><i class="ph ph-warning" aria-hidden="true"></i> " " {crate::t!(
                            "Liberado: acontece sem você ver, e pode não ter volta.",
                            "Released: it happens without you seeing it, and may not be reversible."
                        )}</p>
                    })}
                </div>
            }
        })
        .collect_view();
    view! {
        <p><strong>{crate::t!(
            "Mesmo assim, pedir o meu sim antes de:",
            "Even so, ask for my OK before:"
        )}</strong></p>
        {itens}
    }
}

#[component]
pub fn SupervisaoHumana() -> impl IntoView {
    let estado = RwSignal::new(None::<Resposta>);
    let erro = RwSignal::new(None::<String>);
    let ocupado = RwSignal::new(false);
    let salvo = RwSignal::new(false);

    leptos::task::spawn_local(async move {
        match crate::gateway_http::get_json_detalhado::<Resposta>(CAMINHO).await {
            Ok(r) => {
                estado.try_set(Some(r));
            }
            Err(e) => {
                erro.try_set(Some(e));
            }
        }
    });

    // Muda uma cópia e grava; se o gateway recusar, a tela volta ao que está guardado.
    let gravar = move |mudar: &dyn Fn(&mut Supervisao)| {
        if ocupado.get_untracked() {
            return;
        }
        let Some(mut nova) = estado.get_untracked().map(|r| r.supervisao) else {
            return;
        };
        mudar(&mut nova);
        ocupado.set(true);
        salvo.set(false);
        erro.set(None);
        leptos::task::spawn_local(async move {
            match crate::gateway_http::put_json_detalhado::<_, Resposta>(CAMINHO, &nova).await {
                Ok(r) => {
                    estado.try_set(Some(r));
                    salvo.try_set(true);
                }
                Err(e) => {
                    erro.try_set(Some(e));
                    // Só refazer a tela tira do navegador o que a pessoa acabou de marcar.
                    let guardado = estado.try_get_untracked().flatten();
                    estado.try_set(None);
                    leptos::task::tick().await;
                    estado.try_set(guardado);
                }
            }
            ocupado.try_set(false);
        });
    };
    let geral = move |com: bool| gravar(&|s| s.geral.supervisao = com);

    let conteudo = move |r: Resposta| {
        let com = r.supervisao.geral.supervisao;
        let bots = r
            .bots
            .into_iter()
            .map(|nome| {
                let escolha = r.supervisao.bots.get(&nome).cloned();
                let valor = match &escolha {
                    None => "",
                    Some(e) if e.supervisao => "com",
                    Some(_) => "sem",
                };
                let nome_guardado = StoredValue::new(nome.clone());
                let mudar_bot = move |v: String| {
                    gravar(&|s| {
                        let e = (!v.is_empty()).then(|| Escolha {
                            supervisao: v == "com",
                            liberados: Vec::new(),
                        });
                        definir_bot(&mut s.bots, &nome_guardado.get_value(), e);
                    })
                };
                let mudar_passo = move |chave: String, pede: bool| {
                    gravar(&|s| {
                        if let Some(e) = s.bots.get_mut(&nome_guardado.get_value()) {
                            alternar_passo(&mut e.liberados, &chave, pede);
                        }
                    })
                };
                let teste = format!("supervisao-bot-{nome}");
                let passos = escolha
                    .filter(|e| !e.supervisao)
                    .map(|e| caixas(r.passos.clone(), e.liberados, &teste, mudar_passo));
                view! {
                    <div style="margin:0 0 var(--space-2,8px)">
                        <label>
                            {nome} " "
                            <select class="input input-sm" style="width:auto;max-width:100%" data-teste=teste
                                on:change=move |ev| mudar_bot(event_target_value(&ev))>
                                <option value="" selected=valor.is_empty()>{crate::t!("Igual ao geral", "Same as above")}</option>
                                <option value="com" selected=valor == "com">{crate::t!("Com supervisão", "With supervision")}</option>
                                <option value="sem" selected=valor == "sem">{crate::t!("Sem supervisão", "Without supervision")}</option>
                            </select>
                        </label>
                        {passos}
                    </div>
                }
            })
            .collect_view();
        let mudar_geral = move |chave: String, pede: bool| {
            gravar(&|s| alternar_passo(&mut s.geral.liberados, &chave, pede))
        };
        view! {
            <label>
                <input type="radio" name="supervisao" data-teste="supervisao-com"
                    prop:checked=com on:change=move |_| geral(true) />
                " " <strong>{crate::t!("Com supervisão humana", "With human supervision")}</strong>
            </label>
            <p class="muted">{crate::t!(
                "Os bots pedem o seu sim antes do que sai do computador ou não tem volta.",
                "Bots ask for your OK before anything leaves the computer or can't be undone."
            )}</p>
            <label>
                <input type="radio" name="supervisao" data-teste="supervisao-sem"
                    prop:checked=!com on:change=move |_| geral(false) />
                " " <strong>{crate::t!("Sem supervisão humana", "Without human supervision")}</strong>
            </label>
            <p class="muted">{crate::t!(
                "Os bots trabalham até o fim sem perguntar.",
                "Bots work to the end without asking."
            )}</p>
            {(!com).then(|| caixas(r.passos.clone(), r.supervisao.geral.liberados.clone(), "supervisao-passo", mudar_geral))}
            <h3>{crate::t!("Por bot", "Per bot")}</h3>
            {bots}
            <p class="muted">{crate::t!(
                "Vale para os trabalhos que começarem a partir de agora. Os que já estão rodando terminam como começaram. O que você negar numa conversa continua negado, e dado sigiloso saindo do computador sempre pede o seu sim.",
                "Applies to work that starts from now on. Work already running ends as it started. What you deny in a conversation stays denied, and confidential data leaving the computer always asks for your OK."
            )}</p>
        }
    };

    view! {
        <div class="pref-corpo" data-teste="supervisao">
            {move || erro.get().map(|e| view! { <p class="error-banner" role="alert">{e}</p> })}
            <fieldset style="border:0;padding:0;margin:0" disabled=move || ocupado.get()>
                {move || estado.get().map(conteudo)}
            </fieldset>
            {move || salvo.get().then(|| view! { <p role="status">{crate::t!("Salvo", "Saved")}</p> })}
        </div>
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn alternar_passo_marca_e_desmarca() {
        let mut liberados = Vec::new();
        alternar_passo(&mut liberados, "enviar", true);
        assert!(liberados.is_empty());
        alternar_passo(&mut liberados, "enviar", false);
        assert_eq!(liberados, vec!["enviar".to_string()]);
        alternar_passo(&mut liberados, "enviar", false);
        assert_eq!(liberados, vec!["enviar".to_string()]);
        alternar_passo(&mut liberados, "enviar", true);
        assert!(liberados.is_empty());
    }

    #[test]
    fn definir_bot_poe_e_tira() {
        let mut bots = BTreeMap::new();
        definir_bot(
            &mut bots,
            "bot1",
            Some(Escolha {
                supervisao: false,
                liberados: Vec::new(),
            }),
        );
        assert!(bots.contains_key("bot1"));
        definir_bot(&mut bots, "bot1", None);
        assert!(!bots.contains_key("bot1"));
    }
}
