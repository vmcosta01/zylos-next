use super::protocolos_arquivo::{copiar, ler_arquivo};
use super::protocolos_panel::{Estado, Metodo};
use crate::components::protocolos_dados::{
    ordem_apos_mover, quando_aqui, quem_fez, rotulo_situacao, tamanho_legivel, tem_impede,
    Gravidade, Papel, Situacao, Vista,
};
use leptos::prelude::*;
use serde_json::json;

#[component]
pub(crate) fn ProtocoloAberto(estado: Estado) -> impl IntoView {
    view! {
        {move || estado.vista.get().map(|vista| {
            let situacao = vista.protocolo.situacao;
            let conferencia_vale = vista.conferencia_vale;
            let preparando = situacao == Situacao::Preparando;
            let conferido = situacao == Situacao::Conferido;
            let nao_confirmado = situacao == Situacao::NaoConfirmado;
            let protocolado = situacao == Situacao::Protocolado;
            view! {
                <section class="protocolo-aberto">
                        <div class="runs-head">
                            <h2>{vista.protocolo.dados.numero.clone()}</h2>
                            <span>{vista.protocolo.dados.representado.clone()}</span>
                            <span>{rotulo_situacao(situacao)}</span>
                        </div>
                        {vista.falta.clone().map(|f| view! {
                            <p class="error-banner" role="status">{f}</p>
                        })}
                        {nao_confirmado.then(|| view! {
                            <NaoConfirmado estado=estado vista=vista.clone() />
                        })}
                        {(preparando || conferido).then(|| view! {
                            <Juntar estado=estado vista=vista.clone() />
                        })}
                        <Arquivos estado=estado vista=vista.clone() />
                        <Conferencia estado=estado vista=vista.clone() />
                        {(conferido && conferencia_vale).then(|| view! {
                            <Roteiro estado=estado vista=vista.clone() />
                        })}
                        {protocolado.then(|| view! {
                            <Protocolado estado=estado vista=vista.clone() />
                        })}
                        <Historico estado=estado vista=vista.clone() />
                </section>
            }
        })}
    }
}

#[component]
fn NaoConfirmado(estado: Estado, vista: Vista) -> impl IntoView {
    let observacao = RwSignal::new(String::new());
    let id = vista.protocolo.id.clone();
    let id2 = id.clone();
    let id3 = id.clone();
    let recibo_sem_leitura = vista
        .protocolo
        .recibo
        .as_ref()
        .is_some_and(|r| r.lido.is_none());
    let esta_la = move |_| {
        let texto = observacao.get_untracked();
        if texto.trim().is_empty() {
            return;
        }
        estado.agir(
            Metodo::Post,
            format!("/api/v1/peticoes/{}/esta-la", id2.clone()),
            json!({ "observacao": texto }),
        );
    };
    let de_novo = move |_| {
        estado.agir(
            Metodo::Post,
            format!("/api/v1/peticoes/{}/de-novo", id3.clone()),
            json!({}),
        );
    };
    view! {
        <div role="alert" class="error-banner">
            <p>{crate::t!("Ainda não confirmado: olhe o processo no PJe", "Not confirmed yet: check the process in PJe")}</p>
            {vista.falta.clone().map(|f| view! { <p>{f}</p> })}
            {recibo_sem_leitura.then(|| view! {
                <p>{crate::t!("O recibo entregue não pôde ser lido.", "The receipt delivered could not be read.")}</p>
            })}
            <div class="timeline-row">
                <label for="recibo-pdf">{crate::t!("Recibo em PDF", "Receipt PDF")}</label>
                <input id="recibo-pdf" class="input" type="file" accept="application/pdf"
                    prop:disabled=move || estado.ocupado.get()
                    on:change=move |ev| {
                        let caminho = format!("/api/v1/peticoes/{id}/recibo");
                        wasm_bindgen_futures::spawn_local(async move {
                            if let Some((_, bytes)) = ler_arquivo(&ev).await {
                                estado.enviar_recibo(caminho, bytes);
                            }
                        });
                    } />
            </div>
            <div class="timeline-row">
                <label for="observacao-esta-la">{crate::t!("O que você viu", "What you saw")}</label>
                <input id="observacao-esta-la" class="input" type="text"
                    prop:value=move || observacao.get()
                    on:input=move |ev| observacao.set(event_target_value(&ev)) />
                <button class="btn btn-sm" prop:disabled=move || estado.ocupado.get() || observacao.get().trim().is_empty()
                    on:click=esta_la>{crate::t!("Está lá", "It is there")}</button>
                <button class="btn btn-sm" prop:disabled=move || estado.ocupado.get()
                    on:click=de_novo>{crate::t!("Protocolar de novo", "File again")}</button>
            </div>
        </div>
    }
}

#[component]
fn Arquivos(estado: Estado, vista: Vista) -> impl IntoView {
    let id = vista.protocolo.id.clone();
    let ids: Vec<u32> = vista.protocolo.arquivos.iter().map(|a| a.id).collect();
    let arquivos = vista.protocolo.arquivos.clone();
    let pode_mudar = matches!(
        vista.protocolo.situacao,
        Situacao::Preparando | Situacao::Conferido
    );
    view! {
        <div class="runs-timeline">
            <h3>{crate::t!("Arquivos", "Files")}</h3>
            {arquivos.into_iter().enumerate().map(|(indice, arquivo)| {
                let id_arquivo = arquivo.id;
                let nome = arquivo.nome_original.clone();
                let descricao = arquivo.descricao.clone();
                let tipo = arquivo.tipo_documento.clone();
                let papel = match arquivo.papel {
                    Papel::Peticao => crate::t!("Petição", "Petition"),
                    Papel::Anexo => crate::t!("Anexo", "Attachment"),
                };
                let ids2 = ids.clone();
                let ids3 = ids.clone();
                let id3 = id.clone();
                let id4 = id.clone();
                let id5 = id.clone();
                view! {
                    <div class="timeline-row">
                        <strong>{descricao}</strong>
                        <span class="muted">{papel}</span>
                        <span class="muted">{tipo}</span>
                        <span class="muted">{nome.clone()}</span>
                        <span class="muted">{tamanho_legivel(arquivo.bytes)}</span>
                        {arquivo.partes.iter().map(|parte| {
                            let paginas = parte.paginas.map(|(inicio, fim)| format!("{inicio}–{fim}"));
                            view! {
                                <span class="muted">
                                    {parte.nome.clone()} " " {tamanho_legivel(parte.bytes)}
                                    {paginas.map(|p| format!(" · {p}"))}
                                </span>
                            }
                        }).collect_view()}
                        {arquivo.avisos.iter().map(|aviso| view! {
                            <span class="muted">{aviso.clone()}</span>
                        }).collect_view()}
                        {pode_mudar.then(|| view! {
                            <button class="btn btn-sm" aria-label={format!("{}: {}", crate::t!("Subir", "Move up"), nome)}
                                prop:disabled=move || estado.ocupado.get()
                                on:click=move |_| {
                                    if let Some(ordem) = ordem_apos_mover(&ids2, indice, true) {
                                        estado.agir(Metodo::Put, format!("/api/v1/peticoes/{}/ordem", id3.clone()), json!({ "ordem": ordem }));
                                    }
                                }>{crate::t!("Subir", "Up")}</button>
                            <button class="btn btn-sm" aria-label={format!("{}: {}", crate::t!("Descer", "Move down"), nome)}
                                prop:disabled=move || estado.ocupado.get()
                                on:click=move |_| {
                                    if let Some(ordem) = ordem_apos_mover(&ids3, indice, false) {
                                        estado.agir(Metodo::Put, format!("/api/v1/peticoes/{}/ordem", id4.clone()), json!({ "ordem": ordem }));
                                    }
                                }>{crate::t!("Descer", "Down")}</button>
                            <button class="btn btn-sm" aria-label={format!("{}: {}", crate::t!("Retirar", "Remove"), nome)}
                                prop:disabled=move || estado.ocupado.get()
                                on:click=move |_| {
                                    estado.agir(Metodo::Delete, format!("/api/v1/peticoes/{}/arquivos/{}", id5.clone(), id_arquivo), json!({}));
                                }>{crate::t!("Retirar", "Remove")}</button>
                        })}
                    </div>
                }
            }).collect_view()}
        </div>
    }
}

#[component]
fn Juntar(estado: Estado, vista: Vista) -> impl IntoView {
    let papel = RwSignal::new("peticao".to_string());
    let tipo = RwSignal::new(String::new());
    let descricao = RwSignal::new(String::new());
    let id = vista.protocolo.id.clone();
    let juntar = move |ev: web_sys::Event| {
        let caminho = format!(
            "/api/v1/peticoes/{id}/arquivos?papel={}&tipo={}&descricao={}",
            papel.get_untracked(),
            crate::auth::url_encode(&tipo.get_untracked()),
            crate::auth::url_encode(&descricao.get_untracked()),
        );
        wasm_bindgen_futures::spawn_local(async move {
            if let Some((nome, bytes)) = ler_arquivo(&ev).await {
                let nome = crate::auth::url_encode(&nome);
                estado.enviar_arquivo(format!("{caminho}&nome={nome}"), bytes);
            }
        });
    };
    view! {
        <div class="runs-timeline">
            <h3>{crate::t!("Juntar arquivo", "Add file")}</h3>
            <div class="timeline-row">
                <label for="juntar-papel">{crate::t!("Papel", "Role")}</label>
                <select id="juntar-papel" class="input input-sm"
                    prop:value=move || papel.get()
                    on:change=move |ev| papel.set(event_target_value(&ev))>
                    <option value="peticao">{crate::t!("Petição", "Petition")}</option>
                    <option value="anexo">{crate::t!("Anexo", "Attachment")}</option>
                </select>
                <label for="juntar-tipo">{crate::t!("Tipo de documento", "Document type")}</label>
                <input id="juntar-tipo" class="input" type="text"
                    prop:value=move || tipo.get()
                    on:input=move |ev| tipo.set(event_target_value(&ev)) />
                <label for="juntar-descricao">{crate::t!("Descrição", "Description")}</label>
                <input id="juntar-descricao" class="input" type="text"
                    prop:value=move || descricao.get()
                    on:input=move |ev| descricao.set(event_target_value(&ev)) />
                <input class="input" type="file" aria-label={crate::t!("Arquivo", "File")}
                    prop:disabled=move || estado.ocupado.get()
                    on:change=juntar />
            </div>
        </div>
    }
}

#[component]
fn Conferencia(estado: Estado, vista: Vista) -> impl IntoView {
    let motivo = RwSignal::new(String::new());
    let id = vista.protocolo.id.clone();
    let preparando = vista.protocolo.situacao == Situacao::Preparando;
    let conferido_sem_valor =
        vista.protocolo.situacao == Situacao::Conferido && !vista.conferencia_vale;
    let impede = tem_impede(&vista.achados);
    let mut ordenados = vista.achados.clone();
    ordenados.sort_by_key(|a| match a.gravidade {
        Gravidade::Impede => 0,
        Gravidade::Atencao => 1,
    });
    let conferir = move |_| {
        let texto = motivo.get_untracked();
        if impede && texto.trim().is_empty() {
            return;
        }
        let corpo = if impede {
            json!({ "motivo": texto })
        } else {
            json!({ "motivo": serde_json::Value::Null })
        };
        estado.agir(
            Metodo::Post,
            format!("/api/v1/peticoes/{}/conferido", id.clone()),
            corpo,
        );
    };
    view! {
        <div class="runs-timeline">
            <h3>{crate::t!("Conferência", "Check")}</h3>
            {conferido_sem_valor.then(|| view! {
                <p class="error-banner" role="status">{crate::t!("Um arquivo mudou depois da conferência. Confira de novo.", "A file changed after the check. Check again.")}</p>
            })}
            {ordenados.into_iter().map(|achado| {
                let rotulo = match achado.gravidade {
                    Gravidade::Impede => crate::t!("Impede", "Blocks"),
                    Gravidade::Atencao => crate::t!("Atenção", "Attention"),
                };
                view! {
                    <div class="timeline-row">
                        <span>{rotulo}</span>
                        <span>{achado.texto}</span>
                    </div>
                }
            }).collect_view()}
            {(preparando || conferido_sem_valor).then(|| view! {
                {impede.then(|| view! {
                    <div class="timeline-row">
                        <label for="motivo-conferencia">{crate::t!("Motivo", "Reason")}</label>
                        <input id="motivo-conferencia" class="input" type="text" maxlength="300"
                            prop:value=move || motivo.get()
                            on:input=move |ev| motivo.set(event_target_value(&ev)) />
                    </div>
                })}
                <button class="btn btn-primary" prop:disabled=move || estado.ocupado.get() || (impede && motivo.get().trim().is_empty())
                    on:click=conferir>{crate::t!("Conferi", "Checked")}</button>
            })}
        </div>
    }
}

fn baixar_parte(estado: Estado, id: &str, nome: String) {
    let caminho = format!(
        "/api/v1/peticoes/{id}/prontos/{}",
        crate::auth::url_encode(&nome)
    );
    wasm_bindgen_futures::spawn_local(async move {
        let erro = |codigo, _: &str| {
            crate::tf!(
                "Não foi possível baixar o arquivo (HTTP {codigo}).",
                "Could not download the file (HTTP {codigo})."
            )
        };
        let resultado = match crate::gateway_http::api_url(&caminho) {
            Ok(url) => crate::gateway_http::baixar(&url, &nome, "", erro).await,
            Err(e) => Err(e),
        };
        if let Err(e) = resultado {
            estado.erro.set(Some(e));
        }
    });
}

#[component]
fn Roteiro(estado: Estado, vista: Vista) -> impl IntoView {
    let id = vista.protocolo.id.clone();
    let pasta = vista.pasta.clone();
    let id_enviar = id.clone();
    let enviar = move |_| {
        estado.agir(
            Metodo::Post,
            format!("/api/v1/peticoes/{id_enviar}/enviei"),
            json!({}),
        );
    };
    view! {
            <div class="runs-timeline">
                <h3>{crate::t!("Roteiro", "Steps")}</h3>
                <div class="timeline-row">
                    <span>{pasta.clone()}</span>
                    <button class="btn btn-sm" prop:disabled=move || estado.ocupado.get()
                        on:click=move |_| copiar(&pasta)>
                        {crate::t!("Copiar caminho", "Copy path")}</button>
                </div>
                {vista.roteiro.iter().map(|passo| {
                    let campo = passo.campo.clone();
                    let valor = passo.valor.clone();
                    let arquivo = passo.arquivo.clone();
                    let id2 = id.clone();
                    view! {
                        <div class="timeline-row">
                            <span>{format!("#{}", passo.ordem)}</span>
                            <strong>{campo}</strong>
                            <span>{valor.clone()}</span>
                            {passo.copiar.then(|| view! {
                                <button class="btn btn-sm" prop:disabled=move || estado.ocupado.get()
                                    on:click=move |_| copiar(&valor)>
                                    {crate::t!("Copiar", "Copy")}</button>
                            })}
                            {arquivo.clone().map(|nome| view! {
                                <button class="btn btn-sm" prop:disabled=move || estado.ocupado.get()
                                    on:click=move |_| {
    baixar_parte(estado, &id2, nome.clone());
                                    }>{crate::t!("Baixar", "Download")}</button>
                            })}
                            {passo.nota.clone().map(|nota| view! { <span class="muted">{nota}</span> })}
                        </div>
                    }
                }).collect_view()}
                <button class="btn btn-primary" prop:disabled=move || estado.ocupado.get()
                    on:click=enviar>{crate::t!("Já assinei e enviei no PJe", "I signed and sent it in PJe")}</button>
            </div>
        }
}

#[component]
fn Protocolado(estado: Estado, vista: Vista) -> impl IntoView {
    let _ = estado;
    let recibo = vista.protocolo.recibo.clone();
    view! {
        <div class="runs-timeline">
            <h3>{crate::t!("Protocolado", "Filed")}</h3>
            {recibo.map(|r| {
                if let Some(lido) = r.lido {
                    let identificador = lido.identificador.clone().unwrap_or_default();
                    view! {
                        <div class="timeline-row">
                            <span>{lido.numero}</span>
                            <span>{quando_aqui(&lido.quando)}</span>
                            {(!identificador.is_empty()).then(|| view! { <span>{identificador}</span> })}
                        </div>
                    }.into_any()
                } else {
                    view! {
                        <div class="timeline-row">
                            <span>{crate::tf!("confirmado por {} em {}", "confirmed by {} on {}", quem_fez(&r.confirmado_por), quando_aqui(&r.quando))}</span>
                            <span>{crate::t!("sem recibo legível", "no readable receipt")}</span>
                        </div>
                    }.into_any()
                }
            })}
        </div>
    }
}

#[component]
fn Historico(estado: Estado, vista: Vista) -> impl IntoView {
    let _ = estado;
    view! {
        <details>
            <summary>{crate::t!("Histórico", "History")}</summary>
            <div class="runs-timeline">
                {vista.protocolo.historico.iter().map(|evento| view! {
                    <div class="timeline-row">
                        <span class="muted">{quando_aqui(&evento.quando)}</span>
                        <span>{quem_fez(&evento.quem)}</span>
                        <span>{evento.o_que.clone()}</span>
                    </div>
                }).collect_view()}
            </div>
        </details>
    }
}
