use leptos::prelude::*;
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;

use crate::components::chat_panel::{fetch_bots, BotEntry};
use crate::gateway_http::get_json;
use crate::ui_error::report;

/// Representa um fato guardado por um bot.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct MemoriaBot {
    pub id: String,
    pub texto: String,
    #[serde(default)]
    pub criada_em: String,
    #[serde(default)]
    pub origem: Option<String>,
    #[serde(default)]
    pub origem_rotulo: String,
    #[serde(default)]
    pub valida_ate: Option<String>,
    #[serde(default)]
    pub vencida: bool,
}

/// Resposta da API de memorias.
#[derive(Debug, Clone, Deserialize)]
struct MemoriasResp {
    memorias: Vec<MemoriaBot>,
}

/// Retorna a classe CSS baseada na origem da memoria.
pub fn classe_origem(origem: Option<&str>) -> &'static str {
    match origem {
        Some("pessoa") => "origem-pessoa",
        Some("fonte") => "origem-fonte",
        Some("deduzido") => "origem-deduzido",
        Some("resumo") => "origem-resumo",
        _ => "origem-desconhecida",
    }
}

/// Retorna o selo textual traduzido para a origem.
pub fn selo_origem(origem: Option<&str>) -> &'static str {
    match origem {
        Some("pessoa") => crate::t!("A pessoa disse", "The person said"),
        Some("fonte") => crate::t!("Fonte", "Source"),
        Some("deduzido") => crate::t!("Deduzido", "Inferred"),
        Some("resumo") => crate::t!("Resumo", "Summary"),
        _ => crate::t!("Origem desconhecida", "Unknown source"),
    }
}

/// Ordena as memorias: vencidas por ultimo, e dentro dos grupos por data decrescente.
pub fn ordenar(lista: &mut [MemoriaBot]) {
    lista.sort_by(|a, b| {
        if a.vencida != b.vencida {
            // false (nao vencida) vem antes de true (vencida)
            a.vencida.cmp(&b.vencida)
        } else {
            // Mesma situacao de validade: mais nova primeiro (ordem reversa)
            b.criada_em.cmp(&a.criada_em)
        }
    });
}

/// Painel que exibe as memorias salvas pelos agentes do cockpit.
#[component]
pub fn MemoriaBots() -> impl IntoView {
    let bots = RwSignal::new(Vec::<BotEntry>::new());
    let bot_selecionado = RwSignal::new(String::new());
    let memorias = RwSignal::new(None::<Result<Vec<MemoriaBot>, String>>);
    let carregando_bots = RwSignal::new(true);

    // Carrega a lista de bots ao montar o componente
    spawn_local(async move {
        match fetch_bots().await {
            Ok(lista) => {
                bots.set(lista.clone());
                if let Some(primeiro) = lista.first() {
                    bot_selecionado.set(primeiro.name.clone());
                }
            }
            Err(e) => {
                report("memória", &e);
            }
        }
        carregando_bots.set(false);
    });

    // Reage a mudancas no bot selecionado para buscar memorias
    Effect::new(move |_| {
        let nome = bot_selecionado.get();
        if nome.is_empty() {
            memorias.set(Some(Ok(vec![])));
            return;
        }

        memorias.set(None); // estado de carregamento
        spawn_local(async move {
            let codificado = js_sys::encode_uri_component(&nome)
                .as_string()
                .unwrap_or_default();
            let caminho = format!("/api/v1/bots/{}/memorias", codificado);
            let resultado = get_json::<MemoriasResp>(&caminho)
                .await
                .map(|r| {
                    let mut lista = r.memorias;
                    ordenar(&mut lista);
                    lista
                })
                .map_err(|e| report("memória", &e));
            memorias.set(Some(resultado));
        });
    });

    view! {
        <section class="painel-memoria-bots">
            <h3 class="memory-heading">{crate::t!("O que os agentes lembram", "What agents remember")}</h3>

            {move || {
                if carregando_bots.get() {
                    return view! { <div class="skeleton-grid" role="status"></div> }.into_any();
                }

                let lista_bots = bots.get();
                if lista_bots.is_empty() {
                    return view! {
                        <div class="empty-state">
                            <p>{crate::t!("Nenhum agente configurado.", "No agents configured.")}</p>
                        </div>
                    }.into_any();
                }

                let opcoes = lista_bots.iter().map(|b| {
                    let nome = b.name.clone();
                    let display = b.display_name.clone();
                    view! {
                        <option value={nome}>{display}</option>
                    }
                }).collect_view();

                let aria_label = crate::t!("Selecionar agente para ver memórias", "Select agent to view memories");

                view! {
                    <select
                        class="memoria-bots-select"
                        aria-label=aria_label
                        prop:value=bot_selecionado
                        on:change=move |ev| {
                            bot_selecionado.set(event_target_value(&ev));
                        }
                    >
                        {opcoes}
                    </select>
                }.into_any()
            }}

            {move || {
                match memorias.get() {
                    None => view! { <div class="skeleton-grid" role="status"></div> }.into_any(),
                    Some(Err(e)) => {
                        let msg = e.clone();
                        view! {
                            <div class="error-banner" role="alert">
                                <p>{msg}</p>
                                <button
                                    class="cta-retry"
                                    on:click=move |_| {
                                        // Forca re-execucao do efeito ao tocar o sinal
                                        bot_selecionado.update(|_| {});
                                    }
                                >
                                    {crate::t!("Tentar novamente", "Retry")}
                                </button>
                            </div>
                        }.into_any()
                    }
                    Some(Ok(lista)) if lista.is_empty() => {
                        view! {
                            <div class="empty-state">
                                <p>{crate::t!("Este agente ainda não guardou nada.", "This agent hasn't saved anything yet.")}</p>
                            </div>
                        }.into_any()
                    }
                    Some(Ok(lista)) => {
                        let itens = lista.into_iter().map(|m| {
                            let classe = format!("selo-origem {}", classe_origem(m.origem.as_deref()));
                            let selo = selo_origem(m.origem.as_deref());
                            let data_curta = if m.criada_em.len() >= 10 {
                                &m.criada_em[..10]
                            } else {
                                &m.criada_em
                            };
                            let rotulo = m.origem_rotulo.clone();
                            let vencida = m.vencida;

                            view! {
                                <li class="memoria-bot" class:vencida=vencida>
                                    <span class={classe}>{selo}</span>
                                    <p class="memoria-texto">{m.texto}</p>
                                    <span class="muted">{format!("{} · {}", data_curta, rotulo)}</span>
                                    {if vencida {
                                        view! { <p class="aviso-vencida" role="note">{crate::t!("Vencida: confira antes de usar.", "Expired: verify before using.")}</p> }.into_any()
                                    } else {
                                        ().into_any()
                                    }}
                                </li>
                            }
                        }).collect_view();

                        view! { <ul class="memoria-bots">{itens}</ul> }.into_any()
                    }
                }
            }}
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn teste_classe_origem_valores_conhecidos() {
        assert_eq!(classe_origem(Some("pessoa")), "origem-pessoa");
        assert_eq!(classe_origem(Some("fonte")), "origem-fonte");
        assert_eq!(classe_origem(Some("deduzido")), "origem-deduzido");
        assert_eq!(classe_origem(Some("resumo")), "origem-resumo");
    }

    #[test]
    fn teste_classe_origem_none_e_desconhecido() {
        assert_eq!(classe_origem(None), "origem-desconhecida");
        assert_eq!(classe_origem(Some("outro")), "origem-desconhecida");
    }

    #[test]
    fn teste_selo_origem_traducoes() {
        // Em ambiente de teste sem i18n real, t! retorna o primeiro argumento
        assert_eq!(selo_origem(Some("pessoa")), "A pessoa disse");
        assert_eq!(selo_origem(Some("fonte")), "Fonte");
        assert_eq!(selo_origem(Some("deduzido")), "Deduzido");
        assert_eq!(selo_origem(Some("resumo")), "Resumo");
        assert_eq!(selo_origem(None), "Origem desconhecida");
        assert_eq!(selo_origem(Some("xpto")), "Origem desconhecida");
    }

    #[test]
    fn teste_ordenar_vencidas_por_ultimo_e_mais_nova_primeiro() {
        let mut lista = vec![
            MemoriaBot {
                id: "1".into(),
                texto: "antiga valida".into(),
                criada_em: "2026-12-01T10:00:00+00:00".into(),
                origem: None,
                origem_rotulo: String::new(),
                valida_ate: None,
                vencida: false,
            },
            MemoriaBot {
                id: "2".into(),
                texto: "nova vencida".into(),
                criada_em: "2026-12-10T10:00:00+00:00".into(),
                origem: None,
                origem_rotulo: String::new(),
                valida_ate: None,
                vencida: true,
            },
            MemoriaBot {
                id: "3".into(),
                texto: "nova valida".into(),
                criada_em: "2026-12-10T10:00:00+00:00".into(),
                origem: None,
                origem_rotulo: String::new(),
                valida_ate: None,
                vencida: false,
            },
            MemoriaBot {
                id: "4".into(),
                texto: "antiga vencida".into(),
                criada_em: "2026-12-01T10:00:00+00:00".into(),
                origem: None,
                origem_rotulo: String::new(),
                valida_ate: None,
                vencida: true,
            },
        ];

        ordenar(&mut lista);

        // Validas primeiro, ordenadas por data decrescente
        assert_eq!(lista[0].id, "3");
        assert_eq!(lista[1].id, "1");
        // Vencidas depois, tambem por data decrescente
        assert_eq!(lista[2].id, "2");
        assert_eq!(lista[3].id, "4");
    }

    #[test]
    fn teste_desserializar_json_com_origem_null() {
        let json = r#"{
            "memorias": [{
                "id": "abc-123",
                "texto": "Usuario prefere modo escuro",
                "criada_em": "2026-12-10T10:00:00+00:00",
                "origem": null,
                "origem_rotulo": "",
                "valida_ate": null,
                "vencida": false
            }]
        }"#;

        let resp: MemoriasResp = serde_json::from_str(json).expect("JSON valido");
        assert_eq!(resp.memorias.len(), 1);
        assert_eq!(resp.memorias[0].id, "abc-123");
        assert_eq!(resp.memorias[0].origem, None);
        assert_eq!(resp.memorias[0].texto, "Usuario prefere modo escuro");
        assert!(!resp.memorias[0].vencida);
    }
}
