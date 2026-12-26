use leptos::prelude::*;
use serde_json::Value;

use super::protocolos_aberto::ProtocoloAberto;
use crate::components::protocolos_dados::{
    quando_aqui, quem_fez, rotulo_situacao, Dados, Limite, Limites, LimitesEmUso, Protocolo, Vista,
};

#[derive(Clone, Copy)]
pub(crate) struct Estado {
    pub lista: RwSignal<Vec<Protocolo>>,
    pub vista: RwSignal<Option<Vista>>,
    pub limites: RwSignal<Option<LimitesEmUso>>,
    pub erro: RwSignal<Option<String>>,
    pub ocupado: RwSignal<bool>,
}

#[derive(Clone, Copy)]
pub(crate) enum Metodo {
    Post,
    Put,
    Delete,
}

impl Estado {
    pub(crate) fn novo() -> Self {
        Self {
            lista: RwSignal::new(Vec::new()),
            vista: RwSignal::new(None),
            limites: RwSignal::new(None),
            erro: RwSignal::new(None),
            ocupado: RwSignal::new(false),
        }
    }

    pub(crate) fn carregar(self) {
        if self.ocupado.get_untracked() {
            return;
        }
        self.ocupado.set(true);
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::get_json_detalhado::<Value>("/api/v1/peticoes").await {
                Ok(v) => {
                    let lista = v["protocolos"].as_array().cloned().unwrap_or_default();
                    let ok: Vec<Protocolo> = lista
                        .into_iter()
                        .filter_map(|item| serde_json::from_value(item).ok())
                        .collect();
                    self.lista.set(ok);
                    super::protocolos_aviso::avisar_que_mudou();
                }
                Err(e) => self.erro.set(Some(e)),
            }
            match crate::gateway_http::get_json_detalhado::<LimitesEmUso>(
                "/api/v1/peticoes-limites",
            )
            .await
            {
                Ok(l) => self.limites.set(Some(l)),
                Err(e) => self.erro.set(Some(e)),
            }
            self.ocupado.set(false);
        });
    }

    pub(crate) fn abrir(self, id: String) {
        if self.ocupado.get_untracked() {
            return;
        }
        self.ocupado.set(true);
        wasm_bindgen_futures::spawn_local(async move {
            let caminho = format!("/api/v1/peticoes/{}", crate::auth::url_encode(&id));
            match crate::gateway_http::get_json_detalhado::<Vista>(&caminho).await {
                Ok(v) => {
                    self.vista.set(Some(v));
                    self.erro.set(None);
                }
                Err(e) => self.erro.set(Some(e)),
            }
            self.ocupado.set(false);
        });
    }

    pub(crate) fn agir(self, metodo: Metodo, caminho: String, corpo: serde_json::Value) {
        if self.ocupado.get_untracked() {
            return;
        }
        self.ocupado.set(true);
        wasm_bindgen_futures::spawn_local(async move {
            let resultado = match metodo {
                Metodo::Post => {
                    crate::gateway_http::post_json_detalhado::<serde_json::Value, Vista>(
                        &caminho, &corpo,
                    )
                    .await
                }
                Metodo::Put => {
                    crate::gateway_http::put_json_detalhado::<serde_json::Value, Vista>(
                        &caminho, &corpo,
                    )
                    .await
                }
                Metodo::Delete => {
                    crate::gateway_http::delete_json::<serde_json::Value, Vista>(&caminho, &corpo)
                        .await
                }
            };
            match resultado {
                Ok(v) => {
                    self.vista.set(Some(v));
                    self.erro.set(None);
                }
                Err(e) => self.erro.set(Some(e)),
            }
            self.ocupado.set(false);
            self.carregar();
        });
    }

    pub(crate) fn enviar_arquivo(self, caminho: String, bytes: js_sys::Uint8Array) {
        if self.ocupado.get_untracked() {
            return;
        }
        self.ocupado.set(true);
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::enviar_bytes::<Vista>(&caminho, bytes).await {
                Ok(v) => {
                    self.vista.set(Some(v));
                    self.erro.set(None);
                }
                Err(e) => self.erro.set(Some(e)),
            }
            self.ocupado.set(false);
            self.carregar();
        });
    }

    pub(crate) fn enviar_recibo(self, caminho: String, bytes: js_sys::Uint8Array) {
        if self.ocupado.get_untracked() {
            return;
        }
        self.ocupado.set(true);
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::enviar_bytes::<
                crate::components::protocolos_dados::RespostaRecibo,
            >(&caminho, bytes)
            .await
            {
                Ok(r) => {
                    self.vista.set(Some(r.vista));
                    self.erro.set(r.problema);
                }
                Err(e) => self.erro.set(Some(e)),
            }
            self.ocupado.set(false);
            self.carregar();
        });
    }
}

pub(crate) fn bytes_de_mb(texto: &str) -> Option<u64> {
    let texto = texto.trim();
    if texto.is_empty() {
        return None;
    }
    let texto = texto.replace(',', ".");
    let valor: f64 = texto.parse().ok()?;
    if !valor.is_finite() || valor <= 0.0 || valor > 100.0 {
        return None;
    }
    let bytes = (valor * 1_000_000.0).round() as u64;
    if bytes == 0 {
        return None;
    }
    Some(bytes)
}

pub(crate) fn mb_de_bytes(bytes: u64) -> String {
    let valor = bytes as f64 / 1_000_000.0;
    let texto = format!("{valor:.1}").replace('.', ",");
    texto
        .strip_suffix(",0")
        .map(str::to_string)
        .unwrap_or(texto)
}

fn hoje() -> String {
    let data = js_sys::Date::new_0();
    let ano = data.get_full_year();
    let mes = data.get_month() + 1;
    let dia = data.get_date();
    format!("{ano:04}-{mes:02}-{dia:02}")
}

#[component]
fn LimitesSecao(estado: Estado) -> impl IntoView {
    let peticao = RwSignal::new(String::new());
    let anexo = RwSignal::new(String::new());
    let audio = RwSignal::new(String::new());
    let video = RwSignal::new(String::new());
    let erro_local = RwSignal::new(Option::<String>::None);

    // Os limites chegam depois da tela: os campos acompanham o que o gateway mandou.
    Effect::new(move |_| {
        if let Some(l) = estado.limites.get() {
            peticao.set(mb_de_bytes(l.limites.peticao_pdf.bytes));
            anexo.set(mb_de_bytes(l.limites.anexo_pdf.bytes));
            audio.set(mb_de_bytes(l.limites.audio.bytes));
            video.set(mb_de_bytes(l.limites.video.bytes));
        }
    });

    let confirmar = move |_| {
        if estado.ocupado.get_untracked() {
            return;
        }
        let atual = match estado.limites.get_untracked() {
            Some(l) => l,
            None => return,
        };
        let peticao_bytes = match bytes_de_mb(&peticao.get_untracked()) {
            Some(b) => b,
            None => {
                erro_local.set(Some(
                    crate::t!(
                        "Petição: informe um tamanho em MB entre 0 e 100.",
                        "Petition: enter a size in MB between 0 and 100."
                    )
                    .to_string(),
                ));
                return;
            }
        };
        let anexo_bytes = match bytes_de_mb(&anexo.get_untracked()) {
            Some(b) => b,
            None => {
                erro_local.set(Some(
                    crate::t!(
                        "Anexo: informe um tamanho em MB entre 0 e 100.",
                        "Attachment: enter a size in MB between 0 and 100."
                    )
                    .to_string(),
                ));
                return;
            }
        };
        let audio_bytes = match bytes_de_mb(&audio.get_untracked()) {
            Some(b) => b,
            None => {
                erro_local.set(Some(
                    crate::t!(
                        "Áudio: informe um tamanho em MB entre 0 e 100.",
                        "Audio: enter a size in MB between 0 and 100."
                    )
                    .to_string(),
                ));
                return;
            }
        };
        let video_bytes = match bytes_de_mb(&video.get_untracked()) {
            Some(b) => b,
            None => {
                erro_local.set(Some(
                    crate::t!(
                        "Vídeo: informe um tamanho em MB entre 0 e 100.",
                        "Video: enter a size in MB between 0 and 100."
                    )
                    .to_string(),
                ));
                return;
            }
        };
        let hoje = hoje();
        let fonte = crate::t!("conferido na tela do PJe", "checked on the PJe screen");
        let mudar = |limite: &Limite, bytes: u64| -> Limite {
            if limite.bytes != bytes {
                Limite {
                    bytes,
                    fonte: fonte.to_string(),
                    data: hoje.clone(),
                }
            } else {
                limite.clone()
            }
        };
        let limites = Limites {
            peticao_pdf: mudar(&atual.limites.peticao_pdf, peticao_bytes),
            anexo_pdf: mudar(&atual.limites.anexo_pdf, anexo_bytes),
            audio: mudar(&atual.limites.audio, audio_bytes),
            video: mudar(&atual.limites.video, video_bytes),
        };
        erro_local.set(None);
        estado.ocupado.set(true);
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::put_json_detalhado::<Limites, LimitesEmUso>(
                "/api/v1/peticoes-limites",
                &limites,
            )
            .await
            {
                Ok(l) => estado.limites.set(Some(l)),
                Err(e) => estado.erro.set(Some(e)),
            }
            estado.ocupado.set(false);
        });
    };

    view! {
        <section>
            <h3>{crate::t!("Limites do tribunal", "Court limits")}</h3>
            {move || match estado.limites.get() {
                None => view! { <p class="muted">{crate::t!("Carregando limites…", "Loading limits…")}</p> }.into_any(),
                Some(l) if l.conferido_por.is_none() => view! {
                    <p>{crate::t!("Antes do primeiro uso, olhe na tela do PJe o tamanho máximo de cada tipo de arquivo e confirme aqui.", "Before first use, check the maximum size of each file type on the PJe screen and confirm here.")}</p>
                    <div class="timeline-row">
                        <label for="limite-peticao">{crate::t!("Petição (MB)", "Petition (MB)")}</label>
                        <input id="limite-peticao" class="input input-sm" prop:value=move || peticao.get() on:input=move |ev| peticao.set(event_target_value(&ev)) prop:disabled=move || estado.ocupado.get() />
                        <span class="muted">{format!("{} · {}", l.limites.peticao_pdf.fonte, l.limites.peticao_pdf.data)}</span>
                    </div>
                    <div class="timeline-row">
                        <label for="limite-anexo">{crate::t!("Anexo (MB)", "Attachment (MB)")}</label>
                        <input id="limite-anexo" class="input input-sm" prop:value=move || anexo.get() on:input=move |ev| anexo.set(event_target_value(&ev)) prop:disabled=move || estado.ocupado.get() />
                        <span class="muted">{format!("{} · {}", l.limites.anexo_pdf.fonte, l.limites.anexo_pdf.data)}</span>
                    </div>
                    <div class="timeline-row">
                        <label for="limite-audio">{crate::t!("Áudio (MB)", "Audio (MB)")}</label>
                        <input id="limite-audio" class="input input-sm" prop:value=move || audio.get() on:input=move |ev| audio.set(event_target_value(&ev)) prop:disabled=move || estado.ocupado.get() />
                        <span class="muted">{format!("{} · {}", l.limites.audio.fonte, l.limites.audio.data)}</span>
                    </div>
                    <div class="timeline-row">
                        <label for="limite-video">{crate::t!("Vídeo (MB)", "Video (MB)")}</label>
                        <input id="limite-video" class="input input-sm" prop:value=move || video.get() on:input=move |ev| video.set(event_target_value(&ev)) prop:disabled=move || estado.ocupado.get() />
                        <span class="muted">{format!("{} · {}", l.limites.video.fonte, l.limites.video.data)}</span>
                    </div>
                    {move || erro_local.get().map(|e| view! { <p class="error-banner" role="alert">{e}</p> })}
                    <button class="btn btn-primary" prop:disabled=move || estado.ocupado.get() on:click=confirmar>{crate::t!("Confirmar limites", "Confirm limits")}</button>
                }.into_any(),
                Some(l) => view! {
                    <details>
                        <summary>{crate::tf!("Conferidos por {} em {}", "Checked by {} on {}", quem_fez(l.conferido_por.as_deref().unwrap_or_default()), quando_aqui(l.quando.as_deref().unwrap_or_default()))}</summary>
                        <div class="timeline-row">
                            <label for="limite-peticao">{crate::t!("Petição (MB)", "Petition (MB)")}</label>
                            <input id="limite-peticao" class="input input-sm" prop:value=move || peticao.get() on:input=move |ev| peticao.set(event_target_value(&ev)) prop:disabled=move || estado.ocupado.get() />
                            <span class="muted">{format!("{} · {}", l.limites.peticao_pdf.fonte, l.limites.peticao_pdf.data)}</span>
                        </div>
                        <div class="timeline-row">
                            <label for="limite-anexo">{crate::t!("Anexo (MB)", "Attachment (MB)")}</label>
                            <input id="limite-anexo" class="input input-sm" prop:value=move || anexo.get() on:input=move |ev| anexo.set(event_target_value(&ev)) prop:disabled=move || estado.ocupado.get() />
                            <span class="muted">{format!("{} · {}", l.limites.anexo_pdf.fonte, l.limites.anexo_pdf.data)}</span>
                        </div>
                        <div class="timeline-row">
                            <label for="limite-audio">{crate::t!("Áudio (MB)", "Audio (MB)")}</label>
                            <input id="limite-audio" class="input input-sm" prop:value=move || audio.get() on:input=move |ev| audio.set(event_target_value(&ev)) prop:disabled=move || estado.ocupado.get() />
                            <span class="muted">{format!("{} · {}", l.limites.audio.fonte, l.limites.audio.data)}</span>
                        </div>
                        <div class="timeline-row">
                            <label for="limite-video">{crate::t!("Vídeo (MB)", "Video (MB)")}</label>
                            <input id="limite-video" class="input input-sm" prop:value=move || video.get() on:input=move |ev| video.set(event_target_value(&ev)) prop:disabled=move || estado.ocupado.get() />
                            <span class="muted">{format!("{} · {}", l.limites.video.fonte, l.limites.video.data)}</span>
                        </div>
                        {move || erro_local.get().map(|e| view! { <p class="error-banner" role="alert">{e}</p> })}
                        <button class="btn btn-primary" prop:disabled=move || estado.ocupado.get() on:click=confirmar>{crate::t!("Confirmar limites", "Confirm limits")}</button>
                    </details>
                }.into_any(),
            }}
        </section>
    }
}

#[component]
pub fn PainelProtocolos() -> impl IntoView {
    let estado = Estado::novo();
    let mostrar_novo = RwSignal::new(false);
    let numero = RwSignal::new(String::new());
    let grau = RwSignal::new(1u8);
    let representado = RwSignal::new(String::new());
    let partes = RwSignal::new(String::new());
    let prazo = RwSignal::new(String::new());
    let sem_prazo = RwSignal::new(false);
    let procuracao = RwSignal::new(false);
    let gratuidade = RwSignal::new(false);

    estado.carregar();

    let criar = move |_| {
        if estado.ocupado.get_untracked() {
            return;
        }
        let numero_v = numero.get_untracked();
        if numero_v.trim().is_empty() {
            estado.erro.set(Some(
                crate::t!("Informe o número do processo.", "Enter the case number.").to_string(),
            ));
            return;
        }
        let representado_v = representado.get_untracked();
        if representado_v.trim().is_empty() {
            estado.erro.set(Some(
                crate::t!("Informe quem é representado.", "Enter who is represented.").to_string(),
            ));
            return;
        }
        let partes_v: Vec<String> = partes
            .get_untracked()
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();
        let dados = Dados {
            numero: numero_v,
            grau: grau.get_untracked(),
            representado: representado_v,
            partes: partes_v,
            prazo: Some(prazo.get_untracked())
                .filter(|p| !p.is_empty() && !sem_prazo.get_untracked()),
            sem_prazo: sem_prazo.get_untracked(),
            procuracao_nos_autos: procuracao.get_untracked(),
            gratuidade: gratuidade.get_untracked(),
        };
        estado.ocupado.set(true);
        wasm_bindgen_futures::spawn_local(async move {
            match crate::gateway_http::post_json_detalhado::<Dados, Vista>(
                "/api/v1/peticoes",
                &dados,
            )
            .await
            {
                Ok(v) => {
                    estado.vista.set(Some(v));
                    estado.erro.set(None);
                    mostrar_novo.set(false);
                }
                Err(e) => estado.erro.set(Some(e)),
            }
            estado.ocupado.set(false);
            estado.carregar();
        });
    };

    view! {
        <div class="runs-panel">
            <div class="runs-list">
                <div class="runs-head">
                    <h2>{crate::t!("Protocolos", "Filings")}</h2>
                    <button class="btn btn-sm" prop:disabled=move || estado.ocupado.get() on:click=move |_| estado.carregar()>{crate::t!("Atualizar", "Refresh")}</button>
                    <button class="btn btn-sm" prop:disabled=move || estado.ocupado.get() on:click=move |_| mostrar_novo.set(true)>{crate::t!("Novo protocolo", "New filing")}</button>
                </div>
                {move || estado.lista.get().into_iter().map(|p| {
                    let id = p.id.clone();
                    let prazo_txt = if p.dados.sem_prazo {
                        crate::t!("sem prazo", "no deadline").to_string()
                    } else if let Some(prazo) = &p.dados.prazo {
                        prazo.clone()
                    } else {
                        crate::t!("prazo não informado", "deadline not given").to_string()
                    };
                    view! {
                        <button class="run-item" prop:disabled=move || estado.ocupado.get() on:click=move |_| estado.abrir(id.clone())>
                            <strong>{p.dados.numero.clone()}</strong>
                            " " <span>{p.dados.representado.clone()}</span>
                            " " <span class="muted">{rotulo_situacao(p.situacao)}</span>
                            " " <span class="muted">{prazo_txt}</span>
                        </button>
                    }
                }).collect_view()}
            </div>
            <div class="runs-timeline">
                {move || estado.erro.get().map(|e| view! { <p class="error-banner" role="alert">{e}</p> })}
                <LimitesSecao estado=estado />
                {move || if mostrar_novo.get() {
                    view! {
                        <form on:submit=move |ev| { ev.prevent_default(); criar(()); }>
                            <div class="timeline-row">
                                <label for="novo-numero">{crate::t!("Número do processo", "Case number")}</label>
                                <input id="novo-numero" class="input" prop:value=move || numero.get() on:input=move |ev| numero.set(event_target_value(&ev)) prop:disabled=move || estado.ocupado.get() />
                            </div>
                            <div class="timeline-row">
                                <label for="novo-grau">{crate::t!("Grau", "Level")}</label>
                                <select id="novo-grau" class="input input-sm" prop:value=move || grau.get().to_string() on:change=move |ev| {
                                    if let Ok(v) = event_target_value(&ev).parse::<u8>() {
                                        if v == 1 || v == 2 {
                                            grau.set(v);
                                        }
                                    }
                                } prop:disabled=move || estado.ocupado.get()>
                                    <option value="1">1</option>
                                    <option value="2">2</option>
                                </select>
                            </div>
                            <div class="timeline-row">
                                <label for="novo-representado">{crate::t!("Quem representa", "Who is represented")}</label>
                                <input id="novo-representado" class="input" prop:value=move || representado.get() on:input=move |ev| representado.set(event_target_value(&ev)) prop:disabled=move || estado.ocupado.get() />
                            </div>
                            <div class="timeline-row">
                                <label for="novo-partes">{crate::t!("Outras partes (uma por linha)", "Other parties (one per line)")}</label>
                                <textarea id="novo-partes" class="input" prop:value=move || partes.get() on:input=move |ev| partes.set(event_target_value(&ev)) prop:disabled=move || estado.ocupado.get() />
                            </div>
                            <div class="timeline-row">
                                <label for="novo-prazo">{crate::t!("Prazo", "Deadline")}</label>
                                <input id="novo-prazo" type="date" class="input input-sm" prop:value=move || prazo.get() on:input=move |ev| prazo.set(event_target_value(&ev)) prop:disabled=move || estado.ocupado.get() />
                                <label for="novo-sem-prazo">{crate::t!("Não há prazo", "No deadline")}</label>
                                <input id="novo-sem-prazo" type="checkbox" prop:checked=move || sem_prazo.get() on:change=move |ev| sem_prazo.set(event_target_checked(&ev)) prop:disabled=move || estado.ocupado.get() />
                            </div>
                            <div class="timeline-row">
                                <label for="novo-procuracao">{crate::t!("Procuração já está nos autos", "Power of attorney already on file")}</label>
                                <input id="novo-procuracao" type="checkbox" prop:checked=move || procuracao.get() on:change=move |ev| procuracao.set(event_target_checked(&ev)) prop:disabled=move || estado.ocupado.get() />
                            </div>
                            <div class="timeline-row">
                                <label for="novo-gratuidade">{crate::t!("Tem gratuidade da justiça", "Has legal aid")}</label>
                                <input id="novo-gratuidade" type="checkbox" prop:checked=move || gratuidade.get() on:change=move |ev| gratuidade.set(event_target_checked(&ev)) prop:disabled=move || estado.ocupado.get() />
                            </div>
                            <button type="submit" class="btn btn-primary" prop:disabled=move || estado.ocupado.get()>{crate::t!("Criar protocolo", "Create filing")}</button>
                            <button type="button" class="btn" prop:disabled=move || estado.ocupado.get() on:click=move |_| mostrar_novo.set(false)>{crate::t!("Cancelar", "Cancel")}</button>
                        </form>
                    }.into_any()
                } else {
                    view! { <span></span> }.into_any()
                }}
                {move || estado.vista.get().map(|_| view! { <ProtocoloAberto estado=estado /> })}
            </div>
        </div>
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn bytes_de_mb_aceita_virgula_e_ponto() {
        assert_eq!(bytes_de_mb("1,5"), Some(1_500_000));
        assert_eq!(bytes_de_mb("1.5"), Some(1_500_000));
        assert_eq!(bytes_de_mb(" 2 "), Some(2_000_000));
        assert_eq!(bytes_de_mb("100"), Some(100_000_000));
    }

    #[test]
    fn bytes_de_mb_recusa() {
        assert_eq!(bytes_de_mb(""), None);
        assert_eq!(bytes_de_mb("   "), None);
        assert_eq!(bytes_de_mb("-1"), None);
        assert_eq!(bytes_de_mb("0"), None);
        assert_eq!(bytes_de_mb("0,0"), None);
        assert_eq!(bytes_de_mb("100,1"), None);
        assert_eq!(bytes_de_mb("abc"), None);
    }

    #[test]
    fn mb_de_bytes_formata_com_virgula() {
        assert_eq!(mb_de_bytes(1_500_000), "1,5");
        assert_eq!(mb_de_bytes(2_000_000), "2");
        assert_eq!(mb_de_bytes(500_000), "0,5");
    }
}
