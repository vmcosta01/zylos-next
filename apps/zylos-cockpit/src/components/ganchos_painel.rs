//! Seção "Regras automáticas (ganchos)" das preferências (F37.3): lista cada arquivo
//! `ganchos.toml`, explica cada regra em português e deixa o dono aprovar a versão que
//! está vendo ou tirar a aprovação. O gateway recusa quem não é dono/admin (403).

use leptos::prelude::*;
use serde::Deserialize;

use crate::gateway_http::{get_json_detalhado_http, post_json_detalhado, ErroHttp};

/// Uma regra de gancho, explicada em português pelo gateway.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Regra {
    pub nome: String,
    pub explicacao: String,
}

/// Uma fonte (arquivo `ganchos.toml`) e sua situação.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Fonte {
    pub fonte: String,
    pub situacao: String,
    pub texto_situacao: String,
    #[serde(default)]
    pub erro: Option<String>,
    #[serde(default)]
    pub regras: Vec<Regra>,
    #[serde(default)]
    pub conteudo_atual: Option<String>,
    #[serde(default)]
    pub hash_atual: Option<String>,
    #[serde(default)]
    pub regras_do_arquivo: Option<Vec<Regra>>,
    #[serde(default)]
    pub erro_do_arquivo: Option<String>,
}

/// Resposta de `GET /api/v1/ganchos`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Resposta {
    #[serde(default)]
    pub aprovacoes_ilegiveis: Option<String>,
    #[serde(default)]
    pub fontes: Vec<Fonte>,
}

/// Corpo de `POST /api/v1/ganchos/aprovar`.
#[derive(Debug, Clone, serde::Serialize)]
struct PedirAprovacao {
    fonte: String,
    hash: String,
}

/// Corpo de `POST /api/v1/ganchos/remover`.
#[derive(Debug, Clone, serde::Serialize)]
struct PedirRemocao {
    fonte: String,
}

/// Resposta de aprovar.
#[derive(Debug, Deserialize)]
struct RespAprovacao {
    #[serde(default)]
    regras: u32,
}

/// Resposta de remover.
#[derive(Debug, Deserialize)]
struct RespRemocao {
    removido: bool,
}

/// Classe CSS do selo conforme a situação.
pub fn classe_situacao(situacao: &str) -> &'static str {
    match situacao {
        "aprovada" => "badge ok",
        "pendente" | "mudou" => "badge warn",
        _ => "badge",
    }
}

/// Pode aprovar? Situação pendente ou mudou, com hash e sem erro no arquivo.
pub fn pode_aprovar(f: &Fonte) -> bool {
    (f.situacao == "pendente" || f.situacao == "mudou")
        && f.hash_atual.is_some()
        && f.erro_do_arquivo.is_none()
}

/// Pode tirar a aprovação? Aprovada, mudou ou apagada.
pub fn pode_remover(f: &Fonte) -> bool {
    matches!(f.situacao.as_str(), "aprovada" | "mudou" | "apagada")
}

/// O 403 do gateway (decidido pelo código, não pelo texto) vira uma explicação amigável.
fn texto_do_erro(e: ErroHttp) -> String {
    if e.status == Some(403) {
        crate::t!(
            "Só o dono ou um admin desta instalação vê e aprova as regras.",
            "Only the owner or an admin of this installation can see and approve the rules."
        )
        .to_string()
    } else {
        e.texto
    }
}

#[component]
pub fn ConfigGanchos() -> impl IntoView {
    let estado = RwSignal::new(None::<Result<Resposta, String>>);
    let mensagem = RwSignal::new(None::<String>);

    // Carrega (ou recarrega) a lista de fontes.
    let carregar = move || {
        mensagem.set(None);
        leptos::task::spawn_local(async move {
            estado.set(Some(
                get_json_detalhado_http::<Resposta>("/api/v1/ganchos")
                    .await
                    .map_err(texto_do_erro),
            ));
        });
    };
    carregar();

    view! {
        <div data-teste="config-ganchos" style="display:flex;flex-direction:column;gap:10px">
            <div style="display:flex;align-items:center;gap:10px">
                <h3 style="margin:0">{crate::t!("Regras automáticas (ganchos)", "Automatic rules (hooks)")}</h3>
                <button class="secondary" on:click=move |_| carregar()>
                    {crate::t!("Recarregar", "Reload")}
                </button>
            </div>
            {move || match estado.get() {
                None => view! { <p>{crate::t!("Carregando…", "Loading…")}</p> }.into_any(),
                Some(Err(e)) => view! { <p class="error-banner">{e}</p> }.into_any(),
                Some(Ok(r)) if r.aprovacoes_ilegiveis.is_some() => view! {
                    <p class="error-banner" data-teste="ganchos-ilegiveis">
                        {crate::t!("O arquivo de aprovações dos ganchos está ilegível: nenhuma regra está valendo e as execuções não começam. Confira com `zylos-cli ganchos` e aprove de novo. Detalhe: ",
                                   "The hooks approvals file is unreadable: no rule is in effect and runs will not start. Check with `zylos-cli ganchos` and approve again. Detail: ")}
                        {r.aprovacoes_ilegiveis.clone().unwrap_or_default()}
                    </p>
                }.into_any(),
                Some(Ok(r)) => {
                    if r.fontes.is_empty() {
                        view! {
                            <p>
                                {crate::t!("Nenhum arquivo de regras ainda. Veja como escrever em docs/ganchos.md.",
                                            "No rules file yet. See how to write one in docs/ganchos.md.")}
                            </p>
                        }.into_any()
                    } else {
                        view! {
                            {r.fontes.into_iter().map(|f| carta_fonte(f, mensagem, estado)).collect_view()}
                        }.into_any()
                    }
                }
            }}
            {move || mensagem.get().map(|m| view! { <p class="success-banner" data-teste="gancho-mensagem">{m}</p> })}
        </div>
    }
}

/// Cartão de uma fonte: situação, regras que valem e ações de aprovar/remover.
fn carta_fonte(
    f: Fonte,
    mensagem: RwSignal<Option<String>>,
    estado: RwSignal<Option<Result<Resposta, String>>>,
) -> impl IntoView {
    // Confirmação em dois passos: o primeiro clique só arma o botão por 8 segundos.
    let armado_aprovar = RwSignal::new(false);
    let armado_remover = RwSignal::new(false);
    let f_aprovar = f.clone();
    let f_remover = f.clone();

    let pode_rem = pode_remover(&f);

    view! {
        <div class="card" data-teste="gancho-fonte" style="display:flex;flex-direction:column;gap:6px">
            <div style="display:flex;align-items:center;gap:10px;flex-wrap:wrap">
                <code>{f.fonte.clone()}</code>
                <span class={classe_situacao(&f.situacao)} data-teste="gancho-situacao">
                    {f.texto_situacao.clone()}
                </span>
            </div>
            {f.erro.clone().map(|e| view! { <p class="error-banner" style="margin:0">{e}</p> })}

            // Regras que VALEM hoje.
            {(!f.regras.is_empty()).then(|| view! {
                <div>
                    <strong>{crate::t!("Regras que valem:", "Rules in effect:")}</strong>
                    <ul style="margin:4px 0;padding-left:18px">
                        {f.regras.iter().map(|r| view! {
                            <li><strong>{r.nome.clone()}</strong>" — "{r.explicacao.clone()}</li>
                        }).collect_view()}
                    </ul>
                </div>
            })}

            // O que vai valer se aprovar (só quando pendente/mudou com conteúdo).
            {((f.situacao == "pendente" || f.situacao == "mudou") && f.conteudo_atual.is_some()).then(move || {
                let f = f_aprovar.clone();
                view! {
                    <div data-teste="gancho-pendente">
                        <strong>{crate::t!("O que vai valer se você aprovar:", "What will take effect if you approve:")}</strong>
                        {match (&f.regras_do_arquivo, &f.erro_do_arquivo) {
                            (Some(regras), _) => view! {
                                <ul style="margin:4px 0;padding-left:18px">
                                    {regras.iter().map(|r| view! {
                                        <li><strong>{r.nome.clone()}</strong>" — "{r.explicacao.clone()}</li>
                                    }).collect_view()}
                                </ul>
                            }.into_any(),
                            (None, Some(e)) => view! { <p class="error-banner" style="margin:0">{e.clone()}</p> }.into_any(),
                            _ => view! { <p style="margin:4px 0">{crate::t!("Nenhuma regra neste arquivo.", "No rules in this file.")}</p> }.into_any(),
                        }}
                        <details>
                            <summary>{crate::t!("Ver o arquivo", "See the file")}</summary>
                            <pre style="max-height:300px;overflow:auto;font-size:12px">{f.conteudo_atual.clone().unwrap_or_default()}</pre>
                        </details>
                        <p class="warn-banner" style="margin:4px 0">
                            {crate::t!("Regras do tipo comando rodam programas neste computador. Só aprove regras que você escreveu ou leu.",
                                        "Command rules run programs on this computer. Only approve rules you wrote or read.")}
                        </p>
                        {if pode_aprovar(&f) {
                            let f2 = f.clone();
                            view! {
                                <button
                                    class={move || if armado_aprovar.get() { "danger" } else { "" }}
                                    data-teste="gancho-aprovar"
                                    on:click=move |_| {
                                        if !armado_aprovar.get() {
                                            // Primeiro clique: arma por 8 segundos.
                                            armado_aprovar.set(true);
                                            gloo_timers::callback::Timeout::new(8_000, move || armado_aprovar.set(false)).forget();
                                        } else {
                                            // Segundo clique: aprova a versão que a pessoa está vendo.
                                            armado_aprovar.set(false);
                                            let f = f2.clone();
                                            leptos::task::spawn_local(async move {
                                                match post_json_detalhado::<PedirAprovacao, RespAprovacao>(
                                                    "/api/v1/ganchos/aprovar",
                                                    &PedirAprovacao {
                                                        fonte: f.fonte.clone(),
                                                        hash: f.hash_atual.clone().unwrap_or_default(),
                                                    },
                                                ).await {
                                                    Ok(r) => {
                                                        mensagem.set(Some(crate::tf!(
                                                            "Aprovado: {n} regra(s) de {fonte}.",
                                                            "Approved: {n} rule(s) from {fonte}.",
                                                            n = r.regras, fonte = f.fonte.clone()
                                                        )));
                                                        recarregar(estado);
                                                    }
                                                    Err(e) => mensagem.set(Some(e)),
                                                }
                                            });
                                        }
                                    }
                                >
                                    {move || if armado_aprovar.get() {
                                        crate::t!("Confirmar: aprovar", "Confirm: approve")
                                    } else {
                                        crate::t!("Aprovar esta versão", "Approve this version")
                                    }}
                                </button>
                            }.into_any()
                        } else {
                            view! {
                                <button disabled data-teste="gancho-aprovar">
                                    {crate::t!("Aprovar esta versão", "Approve this version")}
                                </button>
                            }.into_any()
                        }}
                    </div>
                }.into_any()
            })}

            // Tirar a aprovação (aprovada, mudou ou apagada).
            {pode_rem.then(move || {
                let f = f_remover.clone();
                view! {
                    <button
                        class={move || if armado_remover.get() { "danger" } else { "secondary" }}
                        data-teste="gancho-remover"
                        on:click=move |_| {
                            if !armado_remover.get() {
                                armado_remover.set(true);
                                gloo_timers::callback::Timeout::new(8_000, move || armado_remover.set(false)).forget();
                            } else {
                                armado_remover.set(false);
                                let fonte = f.fonte.clone();
                                leptos::task::spawn_local(async move {
                                    match post_json_detalhado::<PedirRemocao, RespRemocao>(
                                        "/api/v1/ganchos/remover",
                                        &PedirRemocao { fonte: fonte.clone() },
                                    ).await {
                                        Ok(r) => {
                                            if r.removido {
                                                mensagem.set(Some(crate::tf!(
                                                    "Aprovação de {fonte} removida.",
                                                    "Approval of {fonte} removed.",
                                                    fonte = fonte.clone()
                                                )));
                                            } else {
                                                mensagem.set(Some(crate::t!(
                                                    "Não havia aprovação para remover.",
                                                    "There was no approval to remove."
                                                ).to_string()));
                                            }
                                            recarregar(estado);
                                        }
                                        Err(e) => mensagem.set(Some(e)),
                                    }
                                });
                            }
                        }
                    >
                        {move || if armado_remover.get() {
                            crate::t!("Confirmar: tirar a aprovação", "Confirm: remove approval")
                        } else {
                            crate::t!("Tirar a aprovação", "Remove approval")
                        }}
                    </button>
                }
            })}
        </div>
    }
}

/// Recarrega a lista depois de aprovar ou remover (a mensagem do resultado fica).
fn recarregar(estado: RwSignal<Option<Result<Resposta, String>>>) {
    leptos::task::spawn_local(async move {
        estado.set(Some(
            get_json_detalhado_http::<Resposta>("/api/v1/ganchos")
                .await
                .map_err(texto_do_erro),
        ));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exemplo() -> &'static str {
        r#"{
          "aprovacoes_ilegiveis": null,
          "fontes": [
            {
              "fonte": "/casa/joao/ganchos.toml",
              "situacao": "mudou",
              "texto_situacao": "O arquivo mudou depois da aprovação.",
              "erro": null,
              "regras": [{"nome": "velha", "explicacao": "Regra antiga."}],
              "conteudo_atual": "[[regra]]\nnome = \"nova\"\n",
              "hash_atual": "abc123",
              "regras_do_arquivo": [{"nome": "nova", "explicacao": "Regra nova."}],
              "erro_do_arquivo": null
            },
            {
              "fonte": "/etc/zylos/ganchos.toml",
              "situacao": "aprovada",
              "texto_situacao": "Aprovada.",
              "regras": [{"nome": "saudacao", "explicacao": "Diz bom-dia."}]
            }
          ]
        }"#
    }

    #[test]
    fn parseia_json_de_exemplo() {
        let r: Resposta = serde_json::from_str(exemplo()).expect("deve parsear");
        assert_eq!(r.fontes.len(), 2);
        let f = &r.fontes[0];
        assert_eq!(f.situacao, "mudou");
        assert_eq!(f.hash_atual.as_deref(), Some("abc123"));
        assert_eq!(f.regras.len(), 1);
        assert_eq!(f.regras_do_arquivo.as_ref().unwrap().len(), 1);
        // Campos ausentes viram padrão.
        assert_eq!(r.fontes[1].conteudo_atual, None);
        assert_eq!(r.fontes[1].erro, None);
    }

    #[test]
    fn classes_de_situacao() {
        assert_eq!(classe_situacao("aprovada"), "badge ok");
        assert_eq!(classe_situacao("pendente"), "badge warn");
        assert_eq!(classe_situacao("mudou"), "badge warn");
        assert_eq!(classe_situacao("apagada"), "badge");
        assert_eq!(classe_situacao("qualquer"), "badge");
    }

    #[test]
    fn pode_aprovar_e_remover() {
        let r: Resposta = serde_json::from_str(exemplo()).expect("deve parsear");
        let mudou = &r.fontes[0];
        let aprovada = &r.fontes[1];

        assert!(pode_aprovar(mudou));
        assert!(!pode_aprovar(aprovada));

        // Sem hash ou com erro no arquivo, não pode aprovar.
        let mut sem_hash = mudou.clone();
        sem_hash.hash_atual = None;
        assert!(!pode_aprovar(&sem_hash));
        let mut com_erro = mudou.clone();
        com_erro.erro_do_arquivo = Some("arquivo inválido".into());
        assert!(!pode_aprovar(&com_erro));

        assert!(pode_remover(aprovada));
        assert!(pode_remover(mudou));
        let mut apagada = aprovada.clone();
        apagada.situacao = "apagada".into();
        assert!(pode_remover(&apagada));
        let mut pendente = aprovada.clone();
        pendente.situacao = "pendente".into();
        assert!(!pode_remover(&pendente));
    }
}
