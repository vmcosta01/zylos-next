//! Seção "Mods" das preferências do cockpit (F41): mods, recursos nativos, comandos e status.

use leptos::prelude::*;
use serde::Deserialize;
use serde_json::Value;

use crate::gateway_http::{get_json_detalhado_http, post_json_detalhado_http, ErroHttp};

/// Quantas respostas de comando a tela guarda.
const MAX_RESPOSTAS: usize = 20;

// ---------- Tipos das respostas do gateway ----------

#[derive(Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct InfoMod {
    pub nome: String,
    pub versao: u64,
    pub escopo: String,
    pub permissoes: Vec<String>,
    pub ganchos: usize,
}

#[derive(Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct Nativo {
    pub nome: String,
    pub descricao: String,
    pub ligado: bool,
}

#[derive(Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct RespostaMods {
    pub modo_seguro: bool,
    pub mods: Vec<InfoMod>,
    pub desligados: Vec<String>,
    pub nativos: Vec<Nativo>,
    pub avisos: Vec<String>,
}

#[derive(Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct ComandoMod {
    pub mod_nome: String,
    pub nome: String,
    pub descricao: String,
}

#[derive(Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct RespostaComandos {
    pub comandos: Vec<ComandoMod>,
}

#[derive(Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct RespostaRodar {
    pub texto: String,
}

#[derive(Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct StatusLinha {
    pub mod_nome: String,
    pub texto: String,
}

#[derive(Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct RespostaStatus {
    pub status: Vec<StatusLinha>,
}

// ---------- Blocos de tela dos mods ----------

#[derive(Deserialize, Clone, PartialEq, Debug)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Bloco {
    Texto {
        #[serde(default)]
        texto: String,
        #[serde(default)]
        destaque: bool,
    },
    Lista {
        #[serde(default)]
        itens: Vec<String>,
    },
    Tabela {
        #[serde(default)]
        colunas: Vec<String>,
        #[serde(default)]
        linhas: Vec<Vec<String>>,
    },
    Progresso {
        #[serde(default)]
        rotulo: String,
        #[serde(default)]
        valor: f64,
        #[serde(default)]
        maximo: f64,
    },
    Grafico {
        #[serde(default)]
        rotulo: String,
        #[serde(default)]
        pontos: Vec<f64>,
    },
    Botoes {
        #[serde(default)]
        botoes: Vec<BotaoAcao>,
    },
}

#[derive(Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct BotaoAcao {
    pub rotulo: String,
    pub acao: String,
}

pub fn bloco_de_valor(v: &Value) -> Option<Bloco> {
    serde_json::from_value::<Bloco>(v.clone()).ok()
}

#[derive(Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct TelaMod {
    pub titulo: String,
    pub blocos: Vec<Value>,
}

#[derive(Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct TelaDeMod {
    pub mod_nome: String,
    pub lugar: String,
    pub tela: TelaMod,
}

#[derive(Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct RespostaTelas {
    pub telas: Vec<TelaDeMod>,
}

#[derive(Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct RespostaAcao {
    pub tela: TelaMod,
}

// ---------- Corpo das requisicoes ----------

#[derive(serde::Serialize, Clone, Debug)]
pub struct CorpoNome {
    pub nome: String,
}

#[derive(serde::Serialize, Clone, Debug)]
pub struct CorpoModoSeguro {
    pub ligado: bool,
}

#[derive(serde::Serialize, Clone, Debug)]
pub struct CorpoRodar {
    pub comando: String,
    pub args: String,
}

#[derive(serde::Serialize, Clone, Debug)]
pub struct CorpoAcao {
    pub mod_: String,
    pub lugar: String,
    pub acao: String,
}

// ---------- Funcoes puras ----------

pub fn texto_escopo(escopo: &str) -> &'static str {
    match escopo {
        "usuario" => "do usuário",
        "projeto" => "do projeto",
        _ => "",
    }
}

pub fn so_mods(desligados: &[String]) -> Vec<String> {
    desligados
        .iter()
        .filter(|n| !n.starts_with("nativo:"))
        .cloned()
        .collect()
}

/// Texto para a tela: o 403 do gateway (decidido pelo código, não pelo texto) vira explicação.
fn mensagem_erro(erro: ErroHttp) -> String {
    if erro.status == Some(403) {
        crate::t!(
            "Só o dono ou um admin desta instalação vê os mods.",
            "Only the owner or an admin of this installation sees the mods."
        )
        .to_string()
    } else {
        erro.texto
    }
}

// ---------- Componente ----------

#[component]
pub fn ConfigMods() -> impl IntoView {
    let estado = RwSignal::new(None::<Result<RespostaMods, String>>);
    let mensagem = RwSignal::new(None::<String>);
    let comandos = RwSignal::new(None::<Result<RespostaComandos, String>>);
    let status = RwSignal::new(None::<Result<RespostaStatus, String>>);
    let respostas_comando = RwSignal::new(Vec::<String>::new());
    let modo_seguro_armado = RwSignal::new(false);

    let carregar = move || {
        mensagem.set(None);
        modo_seguro_armado.set(false);
        leptos::task::spawn_local(async move {
            estado.set(Some(
                get_json_detalhado_http::<RespostaMods>("/api/v1/mods")
                    .await
                    .map_err(mensagem_erro),
            ));
        });
        leptos::task::spawn_local(async move {
            comandos.set(Some(
                get_json_detalhado_http::<RespostaComandos>("/api/v1/mods/comandos")
                    .await
                    .map_err(mensagem_erro),
            ));
        });
        leptos::task::spawn_local(async move {
            status.set(Some(
                get_json_detalhado_http::<RespostaStatus>("/api/v1/mods/status")
                    .await
                    .map_err(mensagem_erro),
            ));
        });
    };

    carregar();

    let alternar_mod = move |nome: String, ligar: bool| {
        mensagem.set(None);
        let caminho = if ligar {
            "/api/v1/mods/ligar"
        } else {
            "/api/v1/mods/desligar"
        };
        let corpo = CorpoNome { nome: nome.clone() };
        leptos::task::spawn_local(async move {
            let r = post_json_detalhado_http::<CorpoNome, Value>(caminho, &corpo).await;
            match r {
                Ok(_) => {
                    mensagem.set(Some(crate::t!("Feito.", "Done.").to_string()));
                    let r2 = get_json_detalhado_http::<RespostaMods>("/api/v1/mods")
                        .await
                        .map_err(mensagem_erro);
                    estado.set(Some(r2));
                }
                Err(e) => mensagem.set(Some(mensagem_erro(e))),
            }
        });
    };

    let alternar_nativo = move |nome: String, ligar: bool| {
        let nome_completo = format!("nativo:{nome}");
        alternar_mod(nome_completo, ligar);
    };

    let alternar_modo_seguro = move |ligado: bool| {
        mensagem.set(None);
        modo_seguro_armado.set(false);
        let corpo = CorpoModoSeguro { ligado };
        leptos::task::spawn_local(async move {
            match post_json_detalhado_http::<CorpoModoSeguro, RespostaMods>(
                "/api/v1/mods/modo-seguro",
                &corpo,
            )
            .await
            {
                // A resposta só traz `modo_seguro`: recarrega a lista inteira.
                Ok(_) => carregar(),
                Err(e) => mensagem.set(Some(mensagem_erro(e))),
            }
        });
    };

    let rodar_comando = move |comando: String, args: String| {
        mensagem.set(None);
        let corpo = CorpoRodar {
            comando: comando.clone(),
            args,
        };
        leptos::task::spawn_local(async move {
            match post_json_detalhado_http::<CorpoRodar, RespostaRodar>(
                "/api/v1/mods/comandos/rodar",
                &corpo,
            )
            .await
            {
                Ok(r) => {
                    let mut lista = respostas_comando.get_untracked();
                    lista.push(format!("{comando}\n{}", r.texto));
                    // Guarda só as últimas respostas.
                    if lista.len() > MAX_RESPOSTAS {
                        let sobra = lista.len() - MAX_RESPOSTAS;
                        lista.drain(..sobra);
                    }
                    respostas_comando.set(lista);
                }
                Err(e) => mensagem.set(Some(mensagem_erro(e))),
            }
        });
    };

    view! {
        <div data-teste="config-mods" style="display:flex;flex-direction:column;gap:10px">
            <div style="display:flex;align-items:center;gap:10px">
                <h3 style="margin:0">{crate::t!("Mods", "Mods")}</h3>
                <button class="secondary" data-teste="mods-recarregar" on:click=move |_| carregar()>
                    {crate::t!("Recarregar", "Reload")}
                </button>
            </div>

            {move || mensagem.get().map(|m| view! { <p class="error-banner">{m}</p> }.into_any())}

            {move || match estado.get() {
                None => view! { <p>{crate::t!("Carregando…", "Loading…")}</p> }.into_any(),
                Some(Err(e)) => view! { <p class="error-banner">{e}</p> }.into_any(),
                Some(Ok(r)) => {
                    let r_armado = r.clone();
                    let r_mods = r.clone();
                    let r_desligados = r.clone();
                    let r_nativos = r.clone();
                    let r_modo_seguro = r.clone();
                    let r_avisos = r.clone();
                    view! {
                        // --- Modo seguro ---
                        <div class="card" data-teste="mods-modo-seguro" style="display:flex;align-items:center;gap:10px;flex-wrap:wrap">
                            <span>{crate::t!("Modo seguro", "Safe mode")}</span>
                            {move || if r_modo_seguro.modo_seguro {
                                view! { <span class="badge ok">{crate::t!("ligado", "on")}</span> }.into_any()
                            } else {
                                view! { <span class="badge warn">{crate::t!("desligado", "off")}</span> }.into_any()
                            }}
                            {move || if r_armado.modo_seguro {
                                view! {
                                    <button class="secondary" on:click=move |_| alternar_modo_seguro(false)>
                                        {crate::t!("Desligar modo seguro", "Turn off safe mode")}
                                    </button>
                                }.into_any()
                            } else if modo_seguro_armado.get() {
                                view! {
                                    <button data-teste="mods-modo-seguro-confirmar" on:click=move |_| alternar_modo_seguro(true)>
                                        {crate::t!("Clique de novo para confirmar", "Click again to confirm")}
                                    </button>
                                }.into_any()
                            } else {
                                view! {
                                    <button data-teste="mods-modo-seguro-armar" on:click=move |_| modo_seguro_armado.set(true)>
                                        {crate::t!("Ligar modo seguro", "Turn on safe mode")}
                                    </button>
                                }.into_any()
                            }}
                        </div>

                        // --- Avisos ---
                        {move || if r_avisos.avisos.is_empty() {
                            view! { <span></span> }.into_any()
                        } else {
                            view! {
                                <div class="card" style="display:flex;flex-direction:column;gap:4px">
                                    {r_avisos.avisos.iter().map(|a| view! { <p style="margin:0">{a.clone()}</p> }).collect_view()}
                                </div>
                            }.into_any()
                        }}

                        // --- Lista de mods ---
                        {move || if r_mods.mods.is_empty() {
                            view! {
                                <p data-teste="mods-vazio">
                                    {crate::t!(
                                        "Nenhum mod instalado. Mods ficam em ~/.zylos/mods/<nome>/ e se instalam com `zylos-cli mods aprovar`.",
                                        "No mods installed. Mods live in ~/.zylos/mods/<name>/ and are installed with `zylos-cli mods approve`."
                                    )}
                                </p>
                            }.into_any()
                        } else {
                            let mods = r_mods.mods.clone();
                            view! {
                                <div style="display:flex;flex-direction:column;gap:8px" data-teste="mods-lista">
                                    {mods.into_iter().map(|m| {
                                        let m_desligar = m.clone();
                                        view! {
                                            <div class="card" data-teste="mod-cartao" style="display:flex;flex-direction:column;gap:6px">
                                                <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap">
                                                    <strong>{m.nome.clone()}</strong>
                                                    <span class="badge ok">{format!("v{}", m.versao)}</span>
                                                    <span class="badge warn">{texto_escopo(&m.escopo)}</span>
                                                    <button class="secondary" on:click=move |_| alternar_mod(m_desligar.nome.clone(), false)>
                                                        {crate::t!("Desligar", "Turn off")}
                                                    </button>
                                                </div>
                                                {(!m.permissoes.is_empty()).then(|| view! {
                                                    <ul style="margin:0;padding-left:18px">
                                                        {m.permissoes.iter().map(|p| view! { <li>{p.clone()}</li> }).collect_view()}
                                                    </ul>
                                                })}
                                                <span style="font-size:0.85em;opacity:0.8">
                                                    {format!("{}: {}", crate::t!("ganchos", "hooks"), m.ganchos)}
                                                </span>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            }.into_any()
                        }}

                        // --- Desligados ---
                        {move || {
                            let desligados = so_mods(&r_desligados.desligados);
                            if desligados.is_empty() {
                                view! { <span></span> }.into_any()
                            } else {
                                view! {
                                    <div style="display:flex;flex-direction:column;gap:8px" data-teste="mods-desligados">
                                        {desligados.into_iter().map(|nome| {
                                            let nome_ligar = nome.clone();
                                            view! {
                                                <div class="card" style="display:flex;align-items:center;gap:8px">
                                                    <span>{nome.clone()}</span>
                                                    <button class="secondary" on:click=move |_| alternar_mod(nome_ligar.clone(), true)>
                                                        {crate::t!("Ligar", "Turn on")}
                                                    </button>
                                                </div>
                                            }
                                        }).collect_view()}
                                    </div>
                                }.into_any()
                            }
                        }}

                        // --- Recursos nativos ---
                        {move || if r_nativos.nativos.is_empty() {
                            view! { <span></span> }.into_any()
                        } else {
                            let nativos = r_nativos.nativos.clone();
                            view! {
                                <div style="display:flex;flex-direction:column;gap:8px" data-teste="mods-nativos">
                                    {nativos.into_iter().map(|n| {
                                        let n_botao = n.clone();
                                        let ligado = n.ligado;
                                        view! {
                                            <div class="card" style="display:flex;align-items:center;gap:8px;flex-wrap:wrap">
                                                <strong>{n.nome.clone()}</strong>
                                                <span style="flex:1">{n.descricao.clone()}</span>
                                                {if ligado {
                                                    view! {
                                                        <button class="secondary" on:click=move |_| alternar_nativo(n_botao.nome.clone(), false)>
                                                            {crate::t!("Desligar", "Turn off")}
                                                        </button>
                                                    }.into_any()
                                                } else {
                                                    view! {
                                                        <button class="secondary" on:click=move |_| alternar_nativo(n_botao.nome.clone(), true)>
                                                            {crate::t!("Ligar", "Turn on")}
                                                        </button>
                                                    }.into_any()
                                                }}
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            }.into_any()
                        }}
                    }.into_any()
                }
            }}

            // --- Comandos ---
            {move || match comandos.get() {
                None => view! { <span></span> }.into_any(),
                Some(Err(e)) => view! { <p class="error-banner">{e}</p> }.into_any(),
                Some(Ok(r)) => {
                    let lista = r.comandos.clone();
                    view! {
                        <div class="card" data-teste="mods-comandos" style="display:flex;flex-direction:column;gap:8px">
                            <strong>{crate::t!("Comandos", "Commands")}</strong>
                            <p style="margin:0;font-size:0.85em;opacity:0.8">
                                {crate::t!("Roda na hora, sem gastar o modelo.", "Runs instantly, without spending the model.")}
                            </p>
                            {lista.into_iter().map(|c| {
                                let c_args = RwSignal::new(String::new());
                                let c_rodar = c.clone();
                                view! {
                                    <div data-teste="mod-comando" style="display:flex;flex-direction:column;gap:4px">
                                        <span>{format!("/{} — {} ({})", c.nome, c.descricao, c.mod_nome)}</span>
                                        <div style="display:flex;gap:8px;align-items:center">
                                            <input
                                                type="text"
                                                maxlength="2000"
                                                placeholder=crate::t!("argumentos", "arguments")
                                                prop:value=move || c_args.get()
                                                on:input=move |ev| c_args.set(event_target_value(&ev))
                                                data-teste="mod-comando-args"
                                            />
                                            <button class="secondary" on:click=move |_| {
                                                rodar_comando(format!("/{}", c_rodar.nome.clone()), c_args.get_untracked());
                                            }>
                                                {crate::t!("Rodar", "Run")}
                                            </button>
                                        </div>
                                    </div>
                                }
                            }).collect_view()}
                            {move || {
                                let respostas = respostas_comando.get();
                                if respostas.is_empty() {
                                    view! { <span></span> }.into_any()
                                } else {
                                    view! {
                                        <div data-teste="mods-comando-respostas" style="display:flex;flex-direction:column;gap:4px">
                                            {respostas.into_iter().map(|t| view! { <pre style="margin:0;white-space:pre-wrap">{t}</pre> }).collect_view()}
                                        </div>
                                    }.into_any()
                                }
                            }}
                        </div>
                    }.into_any()
                }
            }}

            // --- Status ---
            {move || match status.get() {
                None => view! { <span></span> }.into_any(),
                Some(Err(e)) => view! { <p class="error-banner">{e}</p> }.into_any(),
                Some(Ok(r)) => {
                    let linhas = r.status.clone();
                    view! {
                        <div class="card" data-teste="mods-status" style="display:flex;flex-direction:column;gap:4px">
                            <strong>{crate::t!("Status", "Status")}</strong>
                            {linhas.into_iter().map(|s| view! {
                                <span data-teste="mods-status-linha">{format!("{}: {}", s.mod_nome, s.texto)}</span>
                            }).collect_view()}
                        </div>
                    }.into_any()
                }
            }}

            <super::mods_telas::TelasMods/>
            <super::mods_telas::TemasMods/>
            <super::mods_telas::EstilosMods/>
        </div>
    }
}

#[cfg(test)]
mod testes {
    use super::{so_mods, texto_escopo};

    #[test]
    fn texto_escopo_conhecido() {
        assert_eq!(texto_escopo("usuario"), "do usuário");
        assert_eq!(texto_escopo("projeto"), "do projeto");
    }

    #[test]
    fn texto_escopo_desconhecido() {
        assert_eq!(texto_escopo(""), "");
        assert_eq!(texto_escopo("global"), "");
    }

    #[test]
    fn so_mods_remove_nativos() {
        let entrada = vec![
            "contador".to_string(),
            "nativo:editores".to_string(),
            "temas".to_string(),
        ];
        assert_eq!(
            so_mods(&entrada),
            vec!["contador".to_string(), "temas".to_string()]
        );
    }

    #[test]
    fn so_mods_vazia_e_somente_nativos() {
        assert!(so_mods(&[]).is_empty());
        let entrada = vec!["nativo:a".to_string()];
        assert!(so_mods(&entrada).is_empty());
    }
}
