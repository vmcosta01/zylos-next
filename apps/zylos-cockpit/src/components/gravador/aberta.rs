//! Uma gravação aberta: montar o guia, conferir os prints, cortar e fazer o documento.

use std::future::Future;

use leptos::html;
use leptos::prelude::*;
use serde_json::json;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

use super::dados::{linhas, relogio, Aberta, Area, Conferencia, Estado, Montado};
use super::editor::EditorDoGuia;
use crate::nativo::invocar;

/// "1:05" → 65000.
fn ler_tempo(texto: &str) -> Option<u64> {
    let (minutos, segundos) = texto.trim().split_once(':')?;
    let numero = |t: &str| {
        t.bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| t.parse().ok())
    };
    let minutos: u64 = numero(minutos)??;
    let segundos: u64 = numero(segundos).filter(|_| segundos.len() == 2)??;
    (segundos < 60 && minutos < 1000).then_some((minutos * 60 + segundos) * 1000)
}

/// Dois cantos do arrasto, em frações da imagem, viram pontos dela. Vale em qualquer direção.
fn area_arrastada(a: (f64, f64), b: (f64, f64), largura: u32, altura: u32) -> Option<Area> {
    let faixa = |a: f64, b: f64, total: u32| {
        let ponto = |f: f64| (f.clamp(0.0, 1.0) * f64::from(total)).round() as u32;
        let inicio = ponto(a.min(b));
        (inicio, ponto(a.max(b)) - inicio)
    };
    let (x, largura) = faixa(a.0, b.0, largura);
    let (y, altura) = faixa(a.1, b.1, altura);
    // Um clique sem arrastar não cobre nada.
    (largura > 2 && altura > 2).then_some(Area {
        x,
        y,
        largura,
        altura,
    })
}

/// O que as partes da tela dividem: um pedido por vez, com o erro e o aviso num lugar só.
#[derive(Clone, Copy)]
struct Pedidos {
    nome: StoredValue<String>,
    ocupado: Signal<bool>,
    pedindo: RwSignal<bool>,
    erro: RwSignal<Option<String>>,
    aviso: RwSignal<Option<String>>,
}

impl Pedidos {
    /// Faz `pedido`, que devolve o aviso a mostrar.
    fn fazer(self, pedido: impl Future<Output = Result<Option<String>, String>> + 'static) {
        self.pedindo.set(true);
        self.erro.set(None);
        self.aviso.set(None);
        spawn_local(async move {
            match pedido.await {
                Ok(aviso) => {
                    let _ = self.aviso.try_set(aviso);
                }
                // A pessoa mesma cancelou.
                Err(e) if e == "cancelado" => {}
                Err(e) => {
                    let _ = self.erro.try_set(Some(e));
                }
            }
            // O pedido pode ter trocado a tela: deixa a antiga sair antes de religar os botões,
            // senão eles leriam sinais que já não existem.
            gloo_timers::future::TimeoutFuture::new(0).await;
            let _ = self.pedindo.try_set(false);
        });
    }
}

#[component]
pub fn GravacaoAberta(nome: String, estado: RwSignal<Estado>) -> impl IntoView {
    let pedindo = RwSignal::new(false);
    let pedidos = Pedidos {
        nome: StoredValue::new(nome.clone()),
        ocupado: Signal::derive(move || pedindo.get() || estado.with(|e| e.fase != "parada")),
        pedindo,
        erro: RwSignal::new(None),
        aviso: RwSignal::new(None),
    };
    let ocupado = pedidos.ocupado;
    let aberta = RwSignal::new(None::<Aberta>);
    let nomes_texto = RwSignal::new(String::new());
    let nomes = Signal::derive(move || linhas(&nomes_texto.get()));

    let abrir = move || async move {
        let pedido = json!({ "nome": pedidos.nome.get_value() });
        let lida = invocar("gravacao_abrir", pedido).await?;
        let _ = aberta.try_set(Some(lida));
        Ok::<_, String>(())
    };
    pedidos.fazer(async move { abrir().await.map(|()| None) });

    let montar = move |_| {
        let nome = pedidos.nome.get_value();
        let pedido = json!({ "nome": nome, "titulo": nome, "nomes": nomes.get_untracked() });
        pedidos.fazer(async move {
            let feito: Montado = invocar("gravacao_montar", pedido).await?;
            abrir().await?;
            Ok(feito.aviso.map(|falta| {
                crate::tf!(
                    "O guia está pronto, mas ninguém procurou dados sigilosos nos prints: {}. Olhe cada um.",
                    "The guide is ready, but nobody looked for private data in the screenshots: {}. Look at each one.",
                    falta
                )
            }))
        });
    };

    view! {
        <div class="gravador">
            <h3>{nome}</h3>
            <label class="gravador-campo">
                {crate::t!(
                    "Nomes de pessoas e empresas a apagar dos prints e do texto (um por linha)",
                    "Names of people and companies to remove from the screenshots and the text (one per line)"
                )}
                <textarea class="input" rows="2" on:input=move |ev| nomes_texto.set(event_target_value(&ev))></textarea>
            </label>
            {move || pedidos.erro.get().map(|e| view! { <p class="error-banner" role="alert">{e}</p> })}
            {move || pedidos.aviso.get().map(|a| view! { <p role="status">{a}</p> })}
            {move || aberta.get().map(|lida| {
                let corte = view! { <Corte pedidos duracao_ms=lida.duracao_ms abrir /> };
                let Some(guia) = lida.guia else {
                    return view! {
                        <div class="gravador-linha">
                            <button type="button" class="btn btn-primary" disabled=ocupado on:click=montar>
                                {crate::t!("Montar o guia", "Build the guide")}
                            </button>
                        </div>
                        {corte}
                    }
                    .into_any();
                };
                let guia = RwSignal::new(guia);
                let fotos = RwSignal::new(lida.fotos);
                let faltam = RwSignal::new(lida.sem_conferir);
                let documento = move |pdf: bool| {
                    let nome = pedidos.nome.get_value();
                    let salvar = json!({ "nome": nome, "guia": guia.get_untracked() });
                    let fazer = json!({ "nome": nome, "nomes": nomes.get_untracked(), "pdf": pdf });
                    pedidos.fazer(async move {
                        invocar::<()>("gravacao_salvar_guia", salvar).await?;
                        let motivo: Option<String> = invocar("gravacao_documento", fazer).await?;
                        Ok(Some(match motivo {
                            None => crate::t!(
                                "Pronto: abri a pasta com o documento.",
                                "Done: the folder with the document is open."
                            )
                            .to_string(),
                            Some(m) => crate::tf!(
                                "O Word está pronto, mas o PDF não saiu: {}",
                                "The Word file is ready, but the PDF failed: {}",
                                m
                            ),
                        }))
                    });
                };
                let parado = move || ocupado.get() || faltam.with(|f| !f.is_empty());
                view! {
                    <Prints pedidos fotos faltam nomes />
                    <EditorDoGuia nome=pedidos.nome.get_value() guia fotos nomes />
                    <div class="gravador-linha">
                        <button type="button" class="btn btn-primary" disabled=parado on:click=move |_| documento(false)>
                            {crate::t!("Fazer o Word", "Make the Word file")}
                        </button>
                        <button type="button" class="btn" disabled=parado on:click=move |_| documento(true)>
                            {crate::t!("Fazer o Word e o PDF", "Make the Word file and the PDF")}
                        </button>
                        {move || faltam.with(|f| !f.is_empty()).then(|| view! {
                            <p>{crate::t!(
                                "Antes, olhe os prints marcados com \"falta conferir\".",
                                "First, look at the screenshots marked \"needs checking\"."
                            )}</p>
                        })}
                    </div>
                    {corte}
                }
                .into_any()
            })}
        </div>
    }
}

/// Um print, lido de novo cada vez que `vez` muda.
#[component]
fn Foto(
    nome: StoredValue<String>,
    arquivo: String,
    vez: RwSignal<u32>,
    #[prop(into)] alt: String,
    #[prop(optional)] imagem: NodeRef<html::Img>,
) -> impl IntoView {
    let endereco = RwSignal::new(String::new());
    Effect::new(move |_| {
        vez.track();
        let pedido = json!({ "nome": nome.get_value(), "arquivo": arquivo });
        spawn_local(async move {
            if let Ok(e) = invocar::<String>("gravacao_foto", pedido).await {
                let _ = endereco.try_set(e);
            }
        });
    });
    view! { <img node_ref=imagem src=move || endereco.get() alt=alt /> }
}

/// Os prints, com o que falta conferir, e o maior deles, onde a pessoa cobre o que quiser.
#[component]
fn Prints(
    pedidos: Pedidos,
    fotos: RwSignal<Vec<String>>,
    faltam: RwSignal<Vec<String>>,
    nomes: Signal<Vec<String>>,
) -> impl IntoView {
    let nome = pedidos.nome;
    let ocupado = pedidos.ocupado;
    let escolhida = RwSignal::new(None::<String>);
    let vez = RwSignal::new(0_u32);
    // O arrasto, em frações da imagem, e se o botão do mouse ainda está apertado.
    let arrasto = RwSignal::new(None::<((f64, f64), (f64, f64))>);
    let apertado = RwSignal::new(false);
    let imagem = NodeRef::<html::Img>::new();

    // Só os prints mudaram: o texto que a pessoa está editando fica como está.
    let reler = move || async move {
        let pedido = json!({ "nome": nome.get_value() });
        let lida: Aberta = invocar("gravacao_abrir", pedido).await?;
        let _ = faltam.try_set(lida.sem_conferir);
        let _ = arrasto.try_set(None);
        let _ = vez.try_update(|v| *v += 1);
        Ok::<_, String>(())
    };
    let conferir = move |_| {
        let pedido = json!({ "nome": nome.get_value(), "nomes": nomes.get_untracked() });
        pedidos.fazer(async move {
            let feito: Conferencia = invocar("gravacao_conferir", pedido).await?;
            reler().await?;
            Ok(Some(crate::tf!(
                "Cobri partes de {} dos {} prints. Olhe mesmo assim: a leitura automática pode deixar passar.",
                "Covered parts of {} of {} screenshots. Look anyway: the automatic reading can miss things.",
                feito.tarjadas,
                feito.fotos
            )))
        });
    };
    let aceitar = move |_| {
        let pedido = json!({ "nome": nome.get_value() });
        pedidos.fazer(async move {
            invocar::<()>("gravacao_aceitar_fotos", pedido).await?;
            reler().await.map(|()| None)
        });
    };
    let area = move || {
        let (a, b) = arrasto.get()?;
        let img = imagem.get()?;
        area_arrastada(a, b, img.natural_width(), img.natural_height())
    };
    let cobrir = move |_| {
        let (Some(arquivo), Some(area)) = (escolhida.get_untracked(), untrack(area)) else {
            return;
        };
        let pedido = json!({ "nome": nome.get_value(), "arquivo": arquivo, "areas": [area] });
        pedidos.fazer(async move {
            invocar::<()>("gravacao_cobrir", pedido).await?;
            reler().await.map(|()| None)
        });
    };
    let ponto = |ev: &web_sys::PointerEvent| {
        let camada: web_sys::Element = ev.current_target()?.dyn_into().ok()?;
        let r = camada.get_bounding_client_rect();
        Some((
            (f64::from(ev.client_x()) - r.left()) / r.width(),
            (f64::from(ev.client_y()) - r.top()) / r.height(),
        ))
    };
    let desce = move |ev: web_sys::PointerEvent| {
        if let Some(camada) = ev
            .current_target()
            .and_then(|c| c.dyn_into::<web_sys::Element>().ok())
        {
            // O arrasto continua valendo se o mouse sair do print.
            let _ = camada.set_pointer_capture(ev.pointer_id());
        }
        apertado.set(true);
        arrasto.set(ponto(&ev).map(|p| (p, p)));
    };
    let mexe = move |ev: web_sys::PointerEvent| {
        if apertado.get_untracked() {
            if let (Some((inicio, _)), Some(fim)) = (arrasto.get_untracked(), ponto(&ev)) {
                arrasto.set(Some((inicio, fim)));
            }
        }
    };
    let estilo = move || {
        arrasto.get().map(|(a, b)| {
            let f = |v: f64| v.clamp(0.0, 1.0) * 100.0;
            let (x, y) = (f(a.0.min(b.0)), f(a.1.min(b.1)));
            let (l, h) = (f(a.0.max(b.0)) - x, f(a.1.max(b.1)) - y);
            format!("left:{x}%;top:{y}%;width:{l}%;height:{h}%")
        })
    };

    view! {
        <div class="gravador-editor">
            <h3>{crate::t!("Prints", "Screenshots")}</h3>
            <p class="muted">
                {crate::t!(
                    "O zylos cobre de preto senhas, documentos, contatos e os nomes que achar. Clique num print para ver grande e arraste o mouse para cobrir mais alguma coisa.",
                    "zylos blacks out the passwords, documents, contacts and names it finds. Click a screenshot to enlarge it and drag the mouse to cover anything else."
                )}
            </p>
            <div class="gravador-fotos">
                {move || fotos.get().into_iter().map(|arquivo| {
                    let arquivo = StoredValue::new(arquivo);
                    let curto = arquivo.get_value().trim_start_matches("fotos/").to_string();
                    let falta = Memo::new(move |_| faltam.with(|f| f.contains(&arquivo.get_value())));
                    view! {
                        <button type="button" class="gravador-foto" class:falta=falta
                            aria-pressed=move || (escolhida.get() == Some(arquivo.get_value())).to_string()
                            on:click=move |_| {
                                arrasto.set(None);
                                escolhida.set(Some(arquivo.get_value()));
                            }>
                            <Foto nome arquivo=arquivo.get_value() vez alt="" />
                            {curto}
                            {move || falta.get().then(|| view! { <strong>{crate::t!(" falta conferir", " needs checking")}</strong> })}
                        </button>
                    }
                }).collect_view()}
            </div>
            {move || escolhida.get().map(|arquivo| view! {
                <div class="gravador-grande">
                    <Foto nome vez imagem alt=crate::tf!("Print {} em tamanho grande", "Screenshot {} enlarged", arquivo) arquivo />
                    <div class="gravador-camada" on:pointerdown=desce on:pointermove=mexe
                        on:pointerup=move |_| apertado.set(false) on:pointercancel=move |_| apertado.set(false)>
                        {move || estilo().map(|estilo| view! { <div class="gravador-tarja" style=estilo></div> })}
                    </div>
                </div>
                <div class="gravador-linha">
                    <button type="button" class="btn btn-sm" disabled=move || ocupado.get() || area().is_none() on:click=cobrir>
                        {crate::t!("Cobrir de vez", "Cover for good")}
                    </button>
                </div>
            })}
            <div class="gravador-linha">
                <button type="button" class="btn btn-sm" disabled=ocupado on:click=conferir>
                    {crate::t!("Procurar dados sigilosos de novo", "Look for private data again")}
                </button>
                {move || faltam.with(|f| !f.is_empty()).then(|| view! {
                    <button type="button" class="btn btn-sm" disabled=ocupado on:click=aceitar>
                        {crate::t!("Já olhei todos: podem sair assim", "I looked at them all: they can go out like this")}
                    </button>
                })}
            </div>
        </div>
    }
}

/// Tirar um trecho do vídeo, vendo o quadro de cada ponta.
#[component]
fn Corte<A, F>(pedidos: Pedidos, duracao_ms: u64, abrir: A) -> impl IntoView
where
    A: Fn() -> F + Copy + 'static,
    F: Future<Output = Result<(), String>> + 'static,
{
    let nome = pedidos.nome;
    let ocupado = pedidos.ocupado;
    let ponta = |rotulo: &'static str| {
        let texto = RwSignal::new(String::new());
        let quadro = RwSignal::new(None::<String>);
        let ver = move |_| {
            let em_ms = texto.with_untracked(|t| ler_tempo(t));
            let pedido = json!({ "nome": nome.get_value(), "emMs": em_ms });
            pedidos.fazer(async move {
                let _ = quadro.try_set(Some(invocar("gravacao_quadro", pedido).await?));
                Ok(None)
            });
        };
        let tela = view! {
            <div class="gravador-campo">
                <label class="gravador-campo">
                    {rotulo}
                    <input class="input" type="text" placeholder="1:05"
                        on:input=move |ev| texto.set(event_target_value(&ev)) />
                </label>
                <button type="button" class="btn btn-sm" on:click=ver
                    disabled=move || ocupado.get() || texto.with(|t| ler_tempo(t).is_none())>
                    {crate::t!("Ver esse momento", "See that moment")}
                </button>
                {move || quadro.get().map(|q| view! {
                    <img class="gravador-quadro" src=q alt=crate::t!("A tela nesse momento do vídeo", "The screen at that moment of the video") />
                })}
            </div>
        };
        (texto, tela)
    };
    let (de, tela_de) = ponta(crate::t!("De", "From"));
    let (ate, tela_ate) = ponta(crate::t!("Até", "To"));
    let trecho = move || {
        let (de, ate) = (ler_tempo(&de.get())?, ler_tempo(&ate.get())?);
        (de < ate).then_some((de, ate))
    };
    let cortar = move |_| {
        let Some((de, ate)) = untrack(trecho) else {
            return;
        };
        let pedido = json!({ "nome": nome.get_value(), "deMs": de, "ateMs": ate });
        pedidos.fazer(async move {
            if invocar::<Option<u64>>("gravacao_cortar", pedido)
                .await?
                .is_some()
            {
                abrir().await?;
            }
            Ok(None)
        });
    };
    view! {
        <details>
            <summary>{crate::t!("Cortar um trecho do vídeo", "Cut a piece of the video")}</summary>
            <div class="gravador-editor">
                <p class="muted">
                    {crate::tf!(
                        "O vídeo tem {}. O trecho some de vez, e o texto e os prints precisam ser montados de novo.",
                        "The video is {} long. The piece is gone for good, and the text and screenshots must be built again.",
                        relogio(duracao_ms)
                    )}
                </p>
                <div class="gravador-linha">{tela_de}{tela_ate}</div>
                <div class="gravador-linha">
                    <button type="button" class="btn" disabled=move || ocupado.get() || trecho().is_none() on:click=cortar>
                        {crate::t!("Cortar", "Cut")}
                    </button>
                </div>
            </div>
        </details>
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn tempo_so_em_minutos_e_segundos() {
        assert_eq!(ler_tempo(" 1:05 "), Some(65_000));
        assert_eq!(ler_tempo("12:00"), Some(720_000));
        for ruim in [
            "",
            ":",
            "1:5",
            ":05",
            "1:60",
            "90",
            "+1:05",
            "1:0a",
            "a:05",
            "99999999999999999999:00",
        ] {
            assert_eq!(ler_tempo(ruim), None, "{ruim}");
        }
    }

    #[test]
    fn arrasto_em_qualquer_direcao_vira_pontos_da_imagem() {
        let esperada = Some(Area {
            x: 200,
            y: 100,
            largura: 600,
            altura: 400,
        });
        assert_eq!(area_arrastada((0.1, 0.1), (0.4, 0.5), 2000, 1000), esperada);
        assert_eq!(area_arrastada((0.4, 0.5), (0.1, 0.1), 2000, 1000), esperada);
        // Fora do print para na borda, e um clique não cobre nada.
        let borda = area_arrastada((0.5, 0.5), (1.7, 2.0), 100, 100).unwrap();
        assert_eq!(
            (borda.x + borda.largura, borda.y + borda.altura),
            (100, 100)
        );
        assert_eq!(area_arrastada((0.5, 0.5), (0.5, 0.5), 100, 100), None);
    }
}
