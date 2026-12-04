//! Revisão das mudanças com comentário por linha (F37.22): mostra o que a última execução
//! mudou nos arquivos (`GET /api/v1/execucoes/:id/diff`), a pessoa clica numa linha e
//! escreve um comentário, e os comentários vão para a caixa de mensagem como um pedido ao
//! bot. Nada é enviado sozinho.

use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct LinhaDiff {
    pub tipo: char,
    #[serde(default)]
    pub antes: Option<usize>,
    #[serde(default)]
    pub depois: Option<usize>,
    pub texto: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ArquivoDiff {
    pub caminho: String,
    #[serde(default)]
    pub criado: bool,
    #[serde(default)]
    pub apagado: bool,
    #[serde(default)]
    pub linhas: Option<Vec<LinhaDiff>>,
    #[serde(default)]
    pub binario: bool,
    #[serde(default)]
    pub grande: bool,
    #[serde(default)]
    pub sem_copia: bool,
    #[serde(default)]
    pub fora: bool,
    #[serde(default)]
    pub erro_leitura: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
struct RespostaDiff {
    #[serde(default)]
    ligado: bool,
    #[serde(default)]
    arquivos: Vec<ArquivoDiff>,
    #[serde(default)]
    total: usize,
}

/// Um comentário numa linha.
#[derive(Debug, Clone, PartialEq)]
pub struct Comentario {
    pub caminho: String,
    pub linha: LinhaDiff,
    pub texto: String,
}

/// Onde a linha está, como o bot entende: `arquivo:N` no arquivo de agora (ou de antes, para
/// linha que saiu).
pub fn local(c: &Comentario) -> String {
    match (c.linha.depois, c.linha.antes) {
        (Some(n), _) => format!("{}:{n}", c.caminho),
        (None, Some(n)) => format!("{}:{n} (linha removida)", c.caminho),
        _ => c.caminho.clone(),
    }
}

/// A mensagem ao bot com os comentários.
pub fn texto_dos_comentarios(cs: &[Comentario]) -> String {
    let mut t = String::from(
        "Comentários na revisão das suas mudanças (ajuste o código conforme cada um):\n",
    );
    for c in cs {
        let linha: String = c.linha.texto.trim().chars().take(120).collect();
        t.push_str(&format!(
            "- {} `{}{}`: {}\n",
            local(c),
            c.linha.tipo,
            linha,
            c.texto.trim()
        ));
    }
    t
}

/// O que dizer quando não há linhas para mostrar.
fn aviso(a: &ArquivoDiff) -> Option<&'static str> {
    if a.binario {
        Some(crate::t!("arquivo binário", "binary file"))
    } else if a.grande {
        Some(crate::t!("grande demais para o diff", "too large to diff"))
    } else if a.sem_copia {
        Some(crate::t!(
            "a cópia de antes não foi guardada",
            "the previous copy was not kept"
        ))
    } else if a.fora {
        Some(crate::t!(
            "fora da pasta de trabalho",
            "outside the working folder"
        ))
    } else {
        None
    }
}

#[component]
pub fn RevisaoDiff(
    #[prop(into)] execucao: Signal<Option<String>>,
    texto: RwSignal<String>,
) -> impl IntoView {
    let aberto = RwSignal::new(false);
    let arquivos = RwSignal::new(None::<Result<Vec<ArquivoDiff>, String>>);
    // Arquivos que o gateway não mandou (passou do limite).
    let faltam = RwSignal::new(0usize);
    let comentarios = RwSignal::new(Vec::<Comentario>::new());
    let comentando = RwSignal::new(None::<(String, LinhaDiff)>);
    let rascunho = RwSignal::new(String::new());
    // Execução nova = revisão nova (só quando o id muda de fato).
    Effect::new(move |antes: Option<Option<String>>| {
        let agora = execucao.get();
        if antes.as_ref() != Some(&agora) {
            aberto.set(false);
            arquivos.set(None);
            comentarios.set(Vec::new());
            comentando.set(None);
        }
        agora
    });
    let abrir = move |_| {
        if aberto.get_untracked() {
            aberto.set(false);
            return;
        }
        let Some(id) = execucao.get_untracked() else {
            return;
        };
        aberto.set(true);
        arquivos.set(None);
        spawn_local(async move {
            let caminho = format!("/api/v1/execucoes/{}/diff", crate::auth::url_encode(&id));
            let r = crate::gateway_http::get_json::<RespostaDiff>(&caminho)
                .await
                .and_then(|r| {
                    if r.ligado {
                        faltam.set(r.total.saturating_sub(r.arquivos.len()));
                        Ok(r.arquivos)
                    } else {
                        Err(crate::t!(
                            "os checkpoints de arquivo estão desligados neste gateway",
                            "file checkpoints are off on this gateway"
                        )
                        .to_string())
                    }
                });
            if execucao.get_untracked().as_deref() == Some(id.as_str()) {
                arquivos.set(Some(r.map_err(|e| crate::ui_error::user_message(&e))));
            }
        });
    };
    let adicionar = move |_| {
        let t = rascunho.get_untracked();
        if t.trim().is_empty() {
            return;
        }
        if let Some((caminho, linha)) = comentando.get_untracked() {
            comentarios.update(|cs| {
                cs.push(Comentario {
                    caminho,
                    linha,
                    texto: t,
                })
            });
        }
        rascunho.set(String::new());
        comentando.set(None);
    };
    let levar = move |_| {
        let cs = comentarios.get_untracked();
        if cs.is_empty() {
            return;
        }
        // Junta ao que já estava na caixa, sem apagar.
        texto.update(|t| {
            if !t.trim().is_empty() {
                t.push_str("\n\n");
            }
            t.push_str(&texto_dos_comentarios(&cs));
        });
        comentarios.set(Vec::new());
        aberto.set(false);
    };
    view! {
        {move || execucao.get().map(|_| view! {
            <button class="btn-link chat-diff-abrir" on:click=abrir aria-expanded=move || aberto.get().to_string()>
                {move || if aberto.get() {
                    crate::t!("fechar mudanças", "close changes")
                } else {
                    crate::t!("ver mudanças", "view changes")
                }}
            </button>
        })}
        {move || aberto.get().then(|| view! {
            <section class="chat-diff" aria-label={crate::t!("Mudanças da última execução", "Changes from the last run")}>
                {move || match arquivos.get() {
                    None => view! { <p>{crate::t!("carregando…", "loading…")}</p> }.into_any(),
                    Some(Err(e)) => view! { <p class="erro">{e}</p> }.into_any(),
                    Some(Ok(lista)) if lista.is_empty() => view! {
                        <p>{crate::t!("Esta execução não mudou arquivos.", "This run changed no files.")}</p>
                    }.into_any(),
                    Some(Ok(lista)) => lista.into_iter().map(|a| {
                        let caminho = a.caminho.clone();
                        let marca = if a.criado {
                            crate::t!(" (novo)", " (new)")
                        } else if a.apagado {
                            crate::t!(" (apagado)", " (deleted)")
                        } else {
                            ""
                        };
                        let corpo = match (aviso(&a), a.linhas.clone()) {
                            (m, None) | (m @ Some(_), _) => view! { <p class="chat-diff-aviso">{m_ou(m)}</p> }.into_any(),
                            (None, Some(linhas)) => view! {
                                <table class="chat-diff-linhas">
                                    {linhas.into_iter().map(|l| {
                                        let (c2, l2) = (caminho.clone(), l.clone());
                                        let num = l.depois.or(l.antes).map(|n| n.to_string()).unwrap_or_default();
                                        let classe = match l.tipo { '+' => "mais", '-' => "menos", '~' => "pulo", _ => "igual" };
                                        let texto_linha = if l.tipo == '~' {
                                            crate::tf!("… {} linha(s) iguais", "… {} unchanged line(s)", l.texto)
                                        } else {
                                            format!("{}{}", l.tipo, l.texto)
                                        };
                                        let comentavel = l.tipo != '~';
                                        view! {
                                            <tr class=classe>
                                                <td class="num">{num}</td>
                                                <td class="texto"><code>{texto_linha}</code></td>
                                                <td>
                                                    {comentavel.then(|| view! {
                                                        <button class="btn-link"
                                                            aria-label={crate::t!("Comentar esta linha", "Comment on this line")}
                                                            on:click=move |_| comentando.set(Some((c2.clone(), l2.clone())))
                                                        >"+"</button>
                                                    })}
                                                </td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </table>
                            }.into_any(),
                        };
                        view! {
                            <details open>
                                <summary>{format!("{}{marca}", a.caminho)}</summary>
                                {corpo}
                            </details>
                        }
                    }).collect_view().into_any(),
                }}
                {move || {
                    let n = faltam.get();
                    (n > 0).then(|| view! {
                        <p class="chat-diff-aviso">{crate::tf!("… e mais {n} arquivo(s) que não cabem aqui", "… and {n} more file(s) not shown")}</p>
                    })
                }}
                {move || comentando.get().map(|(caminho, linha)| {
                    let onde = local(&Comentario { caminho, linha, texto: String::new() });
                    view! {
                        <div class="chat-diff-comentar">
                            <label>{crate::tf!("Comentário em {onde}", "Comment on {onde}")}
                                <textarea rows="2"
                                    prop:value=move || rascunho.get()
                                    on:input=move |ev| rascunho.set(event_target_value(&ev))
                                />
                            </label>
                            <button class="btn-link" on:click=adicionar>{crate::t!("adicionar", "add")}</button>
                            <button class="btn-link" on:click=move |_| comentando.set(None)>{crate::t!("cancelar", "cancel")}</button>
                        </div>
                    }
                })}
                {move || {
                    let n = comentarios.with(Vec::len);
                    (n > 0).then(|| view! {
                        <div class="chat-diff-rodape">
                            <span>{crate::tf!("{n} comentário(s)", "{n} comment(s)")}</span>
                            <button class="btn-link" on:click=levar>
                                {crate::t!("levar para a mensagem", "move to the message")}
                            </button>
                        </div>
                    })
                }}
            </section>
        })}
    }
}

fn m_ou(m: Option<&'static str>) -> &'static str {
    m.unwrap_or(crate::t!("sem diff", "no diff"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn linha(tipo: char, antes: Option<usize>, depois: Option<usize>, t: &str) -> LinhaDiff {
        LinhaDiff {
            tipo,
            antes,
            depois,
            texto: t.into(),
        }
    }

    #[test]
    fn comentarios_viram_pedido_com_arquivo_e_linha() {
        let cs = vec![
            Comentario {
                caminho: "src/a.rs".into(),
                linha: linha('+', None, Some(12), "    let x = 1;"),
                texto: " use um nome melhor ".into(),
            },
            Comentario {
                caminho: "src/b.rs".into(),
                linha: linha('-', Some(3), None, "fn velha()"),
                texto: "por que saiu?".into(),
            },
        ];
        let t = texto_dos_comentarios(&cs);
        assert!(
            t.contains("- src/a.rs:12 `+let x = 1;`: use um nome melhor"),
            "{t}"
        );
        assert!(
            t.contains("src/b.rs:3 (linha removida) `-fn velha()`: por que saiu?"),
            "{t}"
        );
    }

    #[test]
    fn le_a_resposta_do_gateway() {
        let r: RespostaDiff = serde_json::from_value(serde_json::json!({
            "ligado": true,
            "arquivos": [
                {"caminho": "a.txt", "criado": false, "linhas": [{"tipo": "-", "antes": 2, "texto": "dois"}]},
                {"caminho": "b.bin", "criado": true, "binario": true}
            ]
        }))
        .unwrap();
        assert_eq!(r.arquivos[0].linhas.as_ref().unwrap()[0].tipo, '-');
        assert!(aviso(&r.arquivos[1]).is_some());
    }
}
