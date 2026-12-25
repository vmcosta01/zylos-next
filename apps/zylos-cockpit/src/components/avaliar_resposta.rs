//! 84.8: 👍, 👎 e "Corrigir" embaixo das respostas do chat, e o "Não usar para ensinar" da
//! conversa. Só guarda no gateway; quem usa a lista é `zylos-bancada correcoes`.

use leptos::prelude::*;
use serde::Deserialize;
use serde_json::{json, Value};
use wasm_bindgen_futures::spawn_local;

use crate::auth::url_encode;
use crate::gateway_http::{get_json, put_json, put_json_detalhado};
use crate::ui_error;

/// O que a pessoa disse de uma resposta, como o gateway devolve.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Avaliacao {
    pub id: String,
    pub conversa: String,
    /// Lugar da resposta na conversa, sem contar as mensagens de sistema.
    pub posicao: usize,
    pub pergunta: String,
    pub resposta: String,
    pub gostou: Option<bool>,
    pub corrigida: Option<String>,
    pub nao_aprender: bool,
    pub criada_em: String,
}

#[derive(Deserialize)]
struct DaConversa {
    nao_aprender: bool,
    avaliacoes: Vec<Avaliacao>,
}

/// As avaliações da conversa aberta no chat.
#[derive(Clone, Copy)]
pub struct Avaliacoes {
    conversa: RwSignal<Option<String>>,
    lista: RwSignal<Vec<Avaliacao>>,
    nao_aprender: RwSignal<bool>,
    /// Posição da resposta com o campo de correção aberto.
    aberta: RwSignal<Option<usize>>,
    /// Fica fora de `aberta` para a digitação não refazer o campo.
    rascunho: RwSignal<String>,
    erro: RwSignal<Option<(usize, String)>>,
}

impl Avaliacoes {
    pub fn nova() -> Self {
        Self {
            conversa: RwSignal::new(None),
            lista: RwSignal::new(Vec::new()),
            nao_aprender: RwSignal::new(false),
            aberta: RwSignal::new(None),
            rascunho: RwSignal::new(String::new()),
            erro: RwSignal::new(None),
        }
    }

    /// Passa para outra conversa; a mesma de novo não muda nada.
    pub fn carregar(self, conversa: Option<String>) {
        if self.conversa.get_untracked() == conversa {
            return;
        }
        self.conversa.set(conversa.clone());
        self.lista.set(Vec::new());
        self.nao_aprender.set(false);
        self.aberta.set(None);
        self.erro.set(None);
        let Some(id) = conversa else { return };
        spawn_local(async move {
            let caminho = format!("/api/v1/threads/{}/avaliacoes", url_encode(&id));
            let r = get_json::<DaConversa>(&caminho).await;
            if !self.ainda_em(&id) {
                return;
            }
            match r {
                Ok(d) => {
                    self.lista.set(d.avaliacoes);
                    self.nao_aprender.set(d.nao_aprender);
                }
                Err(e) => {
                    let _ = ui_error::report("avaliacoes", &e);
                }
            }
        });
    }

    fn ainda_em(self, id: &str) -> bool {
        self.conversa.with_untracked(|c| c.as_deref() == Some(id))
    }

    fn da(self, posicao: usize, texto: &str) -> Option<Avaliacao> {
        self.lista.with(|l| {
            l.iter()
                .find(|a| a.posicao == posicao && a.resposta == texto)
                .cloned()
        })
    }

    fn enviar(
        self,
        posicao: usize,
        texto: String,
        gostou: Option<bool>,
        corrigida: Option<String>,
    ) {
        let Some(id) = self.conversa.get_untracked() else {
            return;
        };
        spawn_local(async move {
            let caminho = format!("/api/v1/threads/{}/avaliacoes", url_encode(&id));
            let corpo = json!({
                "posicao": posicao, "resposta": texto, "gostou": gostou, "corrigida": corrigida,
            });
            let r = put_json_detalhado::<Value, Value>(&caminho, &corpo).await;
            if !self.ainda_em(&id) {
                return;
            }
            match r {
                Ok(v) => {
                    // O gateway devolve o texto limpo; aqui vale o que está na tela.
                    let nova = serde_json::from_value::<Avaliacao>(v["avaliacao"].clone()).ok();
                    self.lista.update(|l| {
                        l.retain(|a| a.posicao != posicao || a.resposta != texto);
                        l.extend(nova.map(|a| Avaliacao {
                            resposta: texto,
                            ..a
                        }));
                    });
                    self.erro.set(None);
                    if self.aberta.get_untracked() == Some(posicao) {
                        self.aberta.set(None);
                    }
                }
                Err(e) => self
                    .erro
                    .set(Some((posicao, ui_error::report("avaliacao", &e)))),
            }
        });
    }

    fn trocar_nao_aprender(self) {
        let Some(id) = self.conversa.get_untracked() else {
            return;
        };
        let valor = !self.nao_aprender.get_untracked();
        spawn_local(async move {
            let caminho = format!("/api/v1/threads/{}/nao-aprender", url_encode(&id));
            let r = put_json::<Value, Value>(&caminho, &json!({ "valor": valor })).await;
            match r {
                Ok(_) if self.ainda_em(&id) => self.nao_aprender.set(valor),
                Ok(_) => {}
                Err(e) => {
                    let _ = ui_error::report("nao-aprender", &e);
                }
            }
        });
    }
}

/// O novo 👍 ou 👎 depois de um clique: clicar no que já estava marcado desmarca.
fn proximo(atual: Option<bool>, clicou: bool) -> Option<bool> {
    (atual != Some(clicou)).then_some(clicou)
}

#[component]
pub fn BotoesDaResposta(avaliacoes: Avaliacoes, posicao: usize, texto: String) -> impl IntoView {
    let texto = StoredValue::new(texto);
    let atual = Memo::new(move |_| texto.with_value(|t| avaliacoes.da(posicao, t)));
    let gostou = move || atual.with(|a| a.as_ref().and_then(|a| a.gostou));
    let corrigida = move || atual.with(|a| a.as_ref().and_then(|a| a.corrigida.clone()));
    let aberta = Memo::new(move |_| avaliacoes.aberta.get() == Some(posicao));
    let enviar = move |g, c| avaliacoes.enviar(posicao, texto.get_value(), g, c);
    let votar = move |clicou| {
        enviar(
            proximo(
                atual.with_untracked(|a| a.as_ref().and_then(|a| a.gostou)),
                clicou,
            ),
            atual.with_untracked(|a| a.as_ref().and_then(|a| a.corrigida.clone())),
        )
    };
    let abrir = move |_| {
        avaliacoes
            .rascunho
            .set(corrigida().unwrap_or_else(|| texto.get_value()));
        avaliacoes.erro.set(None);
        avaliacoes.aberta.set(Some(posicao));
    };
    let pronto = move || {
        avaliacoes.rascunho.with(|r| {
            let r = r.trim();
            !r.is_empty() && texto.with_value(|t| r != t.trim())
        })
    };

    view! {
        <div class="message-actions" class:avaliada=move || atual.with(Option::is_some)>
            <button
                class="btn btn-ghost btn-xs"
                aria-pressed=move || (gostou() == Some(true)).to_string()
                aria-label=crate::t!("Gostei", "I like it")
                title=crate::t!("Gostei", "I like it")
                on:click=move |_| votar(true)
            >"👍"</button>
            <button
                class="btn btn-ghost btn-xs"
                aria-pressed=move || (gostou() == Some(false)).to_string()
                aria-label=crate::t!("Não gostei", "I don't like it")
                title=crate::t!("Não gostei", "I don't like it")
                on:click=move |_| votar(false)
            >"👎"</button>
            <button class="btn btn-ghost btn-xs" on:click=abrir>
                {move || if corrigida().is_some() {
                    crate::t!("Ver correção", "See correction")
                } else {
                    crate::t!("Corrigir", "Correct")
                }}
            </button>
        </div>
        {move || aberta.get().then(|| view! {
            <div class="chat2-correcao">
                <label for="chat2-correcao-texto">{crate::t!(
                    "Como a resposta deveria ser? Fica guardado só neste computador.",
                    "What should the answer be? It is kept only on this computer."
                )}</label>
                <textarea
                    id="chat2-correcao-texto"
                    class="chat2-edicao-texto"
                    rows="6"
                    prop:value=avaliacoes.rascunho.get_untracked()
                    on:input=move |ev| avaliacoes.rascunho.set(event_target_value(&ev))
                ></textarea>
                <div class="message-actions">
                    {corrigida().is_some().then(|| view! {
                        <button class="btn btn-ghost btn-xs" on:click=move |_| enviar(gostou(), None)>
                            {crate::t!("Apagar correção", "Delete correction")}
                        </button>
                    })}
                    <button class="btn btn-ghost btn-xs" on:click=move |_| avaliacoes.aberta.set(None)>
                        {crate::t!("Cancelar", "Cancel")}
                    </button>
                    <button
                        class="btn btn-primary btn-xs"
                        disabled=move || !pronto()
                        on:click=move |_| enviar(gostou(), Some(avaliacoes.rascunho.get_untracked()))
                    >{crate::t!("Guardar correção", "Save correction")}</button>
                </div>
            </div>
        })}
        {move || avaliacoes.erro.get().filter(|(p, _)| *p == posicao).map(|(_, e)| view! {
            <p class="muted" role="alert">{e}</p>
        })}
    }
}

/// Tira a conversa inteira do que ensina o modelo. Só aparece em conversa guardada.
#[component]
pub fn NaoUsarParaEnsinar(avaliacoes: Avaliacoes) -> impl IntoView {
    move || {
        avaliacoes.conversa.get().map(|_| {
            view! {
                <button
                    class="chat2-temporaria"
                    aria-pressed=move || avaliacoes.nao_aprender.get().to_string()
                    title=crate::t!(
                        "As correções desta conversa ficam fora do que ensina o modelo",
                        "Corrections from this conversation stay out of what teaches the model"
                    )
                    on:click=move |_| avaliacoes.trocar_nao_aprender()
                >{crate::t!("Não usar para ensinar", "Don't use for teaching")}</button>
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::proximo;

    #[test]
    fn clicar_de_novo_desmarca_e_no_outro_troca() {
        assert_eq!(proximo(None, true), Some(true));
        assert_eq!(proximo(Some(true), true), None);
        assert_eq!(proximo(Some(true), false), Some(false));
    }
}
