//! O mapa dos autos na ficha do processo (F92.6): peças, pessoas e fatos ligados. Cada ponto abre
//! a página de onde saiu. Quem confere a página é o gateway, e nenhum modelo participa.

use leptos::ev::MouseEvent;
use leptos::prelude::*;
use serde_json::Value;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

use super::caderno_mapa::{arranjar, rotular, LADO};
use super::caderno_panel::{data_hora, itens, txt, url, Editor, BASE};
use crate::gateway_http as http;

/// O tamanho do nome, nas medidas do quadro, com o mapa inteiro na tela. De perto ele não cresce,
/// e por isso cabem mais nomes.
const LETRA: f64 = 24.0;
const TIPOS: [&str; 3] = ["peca", "pessoa", "fato"];

fn cor(tipo: &str) -> &'static str {
    match tipo {
        "peca" => "var(--peer-7)",
        "pessoa" => "var(--peer-5)",
        // Não o vermelho, que é o das contradições.
        _ => "var(--ink-2)",
    }
}

fn plural(tipo: &str) -> &'static str {
    match tipo {
        "peca" => crate::t!("Peças", "Filings"),
        "pessoa" => crate::t!("Pessoas", "People"),
        _ => crate::t!("Fatos", "Facts"),
    }
}

/// A página que o ponto abriu.
#[derive(Clone)]
struct Pagina {
    ponto: usize,
    peca: Value,
}

#[component]
pub fn MapaDosAutos(ed: Editor, processo: String) -> impl IntoView {
    let mapa = RwSignal::new(None::<Value>);
    let buscando = RwSignal::new(false);
    let caminho = format!("{BASE}/ficha/mapa?processo={}", url(&processo));
    let ver = move |_| {
        if mapa.with_untracked(Option::is_some) {
            return mapa.set(None);
        }
        let caminho = caminho.clone();
        buscando.set(true);
        spawn_local(async move {
            let r = http::get_json_detalhado::<Value>(&caminho).await;
            // `Some`: a tela fechou enquanto a resposta vinha.
            if buscando.try_set(false).is_some() {
                return;
            }
            match r {
                Ok(v) => mapa.set(Some(v)),
                Err(e) => ed.aviso.set(Some(e)),
            }
        });
    };
    view! {
        <p>
            <button class="btn btn-sm" type="button" data-teste="autos-mapa-ver" disabled=move || buscando.get()
                aria-expanded=move || mapa.with(Option::is_some).to_string() on:click=ver>
                {crate::t!("Mapa dos autos", "Map of the case file")}
            </button>
        </p>
        {move || mapa.get().map(|m| aberto(ed, &processo, m))}
    }
}

fn aberto(ed: Editor, processo: &str, m: Value) -> impl IntoView {
    let pontos = itens(&m["pontos"]);
    let zoom = RwSignal::new(1.0_f64);
    let moldura = NodeRef::<leptos::html::Div>::new();
    // O que está no meio da moldura continua no meio.
    let mudar_zoom = move |vezes: f64| {
        let antes = zoom.get_untracked();
        let depois = (antes * vezes).clamp(1.0, 8.0);
        let centro = moldura.get_untracked().map(|m| {
            let meio = |rolado: i32, visto: i32| f64::from(rolado) + f64::from(visto) / 2.0;
            let x = meio(m.scroll_left(), m.client_width());
            (x, meio(m.scroll_top(), m.client_height()))
        });
        zoom.set(depois);
        request_animation_frame(move || {
            if let (Some(m), Some((x, y))) = (moldura.try_get_untracked().flatten(), centro) {
                let v = depois / antes;
                m.set_scroll_left((x * v) as i32 - m.client_width() / 2);
                m.set_scroll_top((y * v) as i32 - m.client_height() / 2);
            }
        });
    };
    let pagina = RwSignal::new(None::<Pagina>);
    let pedido = StoredValue::new(0);
    let base = format!("{BASE}/ficha/peca?processo={}", url(processo));
    let alvos: Vec<String> = pontos.iter().map(|p| endereco(&base, p)).collect();
    let abrir = Callback::new(move |i: usize| {
        let Some(caminho) = alvos.get(i).cloned() else {
            return;
        };
        pedido.update_value(|p| *p += 1);
        let meu = pedido.get_value();
        spawn_local(async move {
            let r = http::get_json_detalhado::<Value>(&caminho).await;
            // Outro ponto foi aberto enquanto a resposta vinha, ou a tela fechou.
            if pedido.try_get_value() != Some(meu) {
                return;
            }
            match r {
                Ok(peca) => pagina.set(Some(Pagina { ponto: i, peca })),
                Err(e) => ed.aviso.set(Some(e)),
            }
        });
    });
    // Um ouvinte para o desenho todo, e não um por ponto.
    let clicou = move |ev: MouseEvent| {
        let ponto = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .and_then(|e| e.get_attribute("data-ponto"))
            .and_then(|i| i.parse().ok());
        if let Some(i) = ponto {
            abrir.run(i);
        }
    };
    let ligacoes: Vec<(usize, usize, bool)> = itens(&m["ligacoes"])
        .iter()
        .filter_map(|l| {
            let de = l["de"].as_u64()? as usize;
            let para = l["para"].as_u64()? as usize;
            (de.max(para) < pontos.len()).then_some((de, para, l["laco"] == "contradiz"))
        })
        .collect();
    let resumo = crate::tf!(
        "Mapa com {} pontos e {} ligações. As listas embaixo têm os mesmos pontos.",
        "Map with {} points and {} links. The lists below have the same points.",
        pontos.len(),
        ligacoes.len()
    );
    let quadro = (!pontos.is_empty()).then(|| {
        view! {
            <div class="timeline-row">
                <button class="btn btn-sm" type="button" on:click=move |_| mudar_zoom(1.5)>{crate::t!("Aumentar", "Zoom in")}</button>
                <button class="btn btn-sm" type="button" on:click=move |_| mudar_zoom(1.0 / 1.5)>{crate::t!("Diminuir", "Zoom out")}</button>
                {TIPOS.map(|t| view! {
                    <span><span class="caderno-mapa-cor" style:background=cor(t)></span>{plural(t)}</span>
                })}
                <span class="muted">{crate::t!("Linha vermelha: os dois fatos se contradizem.", "Red line: the two facts contradict each other.")}</span>
            </div>
            <div class="caderno-mapa-quadro" node_ref=moldura tabindex="0" role="group" aria-label={crate::t!("Mapa dos autos", "Map of the case file")}>
                <svg viewBox=format!("0 0 {LADO} {LADO}") role="img" aria-label=resumo
                    style:width=move || format!("calc(min(100%, 70vh) * {})", zoom.get()) on:click=clicou>
                    {desenho(&pontos, &ligacoes, zoom, pagina)}
                </svg>
            </div>
        }
    });
    let sem_fato = !pontos.iter().any(|p| p["tipo"] == "fato");
    let da_pagina = pontos.clone();
    view! {
        <div class="caderno-mapa" data-teste="autos-mapa">
            {sem_fato.then(|| view! {
                <p class="muted">{crate::t!("Ainda não há fatos: peça a um bot para montar o caso deste processo. Até lá, o mapa só tem as peças.", "No facts yet: ask a bot to build this case. Until then, the map only has the filings.")}</p>
            })}
            {avisos(&m)}
            {quadro}
            {move || pagina.get().map(|p| da_pagina.get(p.ponto).map(|ponto| folha(ponto, &p.peca)))}
            {TIPOS.map(|t| lista(&pontos, t, abrir))}
            {sem_origem(&m)}
        </div>
    }
}

/// `1g-123` é o documento 123 do 1º grau.
fn endereco(base: &str, ponto: &Value) -> String {
    let peca = txt(&ponto["peca"]);
    let (grau, id) = peca.split_once("g-").unwrap_or(("1", &peca));
    format!("{base}&grau={grau}&id={}", url(id))
}

fn avisos(m: &Value) -> impl IntoView {
    let conta = |campo: &str| m[campo].as_u64().filter(|n| *n > 0);
    let tem_fato = itens(&m["pontos"]).iter().any(|p| p["tipo"] == "fato")
        || !itens(&m["sem_origem"]).is_empty();
    [
        (!tem_fato).then(|| {
            crate::t!(
                "Nenhum fato: ainda não achei um caso montado por bot que cite o número deste processo.",
                "No facts: I have not found a case built by a bot that mentions this case number."
            )
            .to_string()
        }),
        conta("sem_texto").map(|n| {
            crate::tf!(
                "Peças fora do mapa, porque não foram baixadas ou são só imagem: {}",
                "Filings not on the map, not downloaded or image only: {}",
                n
            )
        }),
        conta("fora").map(|n| {
            crate::tf!(
                "Pontos que não couberam no mapa: {}",
                "Points that did not fit on the map: {}",
                n
            )
        }),
        conta("casos_com_erro").map(|n| {
            crate::tf!(
                "{} arquivos de caso não abriram; podem faltar fatos aqui.",
                "{} case files did not open; facts may be missing.",
                n
            )
        }),
    ]
    .map(|a| a.map(|a| view! { <p class="muted">{a}</p> }))
}

/// A página de onde o ponto saiu.
fn folha(ponto: &Value, peca: &Value) -> impl IntoView {
    let numero = ponto["pagina"].as_u64().unwrap_or(1).max(1) as usize;
    let texto = itens(&peca["paginas"]).get(numero - 1).map(txt);
    let descricao = match txt(&peca["descricao"]) {
        d if d.is_empty() => txt(&ponto["peca"]),
        d => d,
    };
    let onde = if peca["paginado"] == true {
        crate::tf!("{}, página {}", "{}, page {}", descricao, numero)
    } else {
        descricao
    };
    let trecho = (ponto["tipo"] == "fato").then(|| txt(&ponto["detalhe"]));
    view! {
        <section class="caderno-peca" data-teste="autos-mapa-pagina" aria-live="polite">
            <h4>{txt(&ponto["nome"])}</h4>
            {trecho.map(|t| view! { <blockquote class="source-excerpt">{t}</blockquote> })}
            <p class="muted">{onde}</p>
            <p class="painel-dia__teor">{texto.unwrap_or_else(|| crate::t!("Esta página não está mais guardada: abra o mapa de novo.", "This page is no longer stored: open the map again.").into())}</p>
        </section>
    }
}

fn lista(pontos: &[Value], tipo: &str, abrir: Callback<usize>) -> impl IntoView {
    let deles: Vec<(usize, Value)> = pontos
        .iter()
        .enumerate()
        .filter(|(_, p)| p["tipo"] == tipo)
        .map(|(i, p)| (i, p.clone()))
        .collect();
    let e_peca = tipo == "peca";
    (!deles.is_empty()).then(|| {
        view! {
            <details>
                <summary>{plural(tipo)}" ("{deles.len()}")"</summary>
                <ul class="origens-lista">
                    {deles.into_iter().map(|(i, p)| {
                        let detalhe = txt(&p["detalhe"]);
                        let detalhe = if e_peca { data_hora(&detalhe) } else { detalhe };
                        view! {
                            <li>
                                <button class="btn btn-sm" type="button" on:click=move |_| abrir.run(i)>{txt(&p["nome"])}</button>
                                " " <span class="muted">{detalhe}</span>
                            </li>
                        }
                    }).collect_view()}
                </ul>
            </details>
        }
    })
}

fn sem_origem(m: &Value) -> impl IntoView {
    let fatos = itens(&m["sem_origem"]);
    (!fatos.is_empty()).then(|| view! {
        <details data-teste="autos-mapa-sem-origem">
            <summary>{crate::tf!("Fora do mapa: fatos cujo trecho não achei nos autos ({})", "Not on the map: facts whose quote I could not find in the file ({})", fatos.len())}</summary>
            <ul class="origens-lista">
                {fatos.iter().map(|f| view! {
                    <li>
                        {txt(&f["pessoa"])}" · "{txt(&f["sobre"])}": "{txt(&f["valor"])}
                        " " <span class="muted">{txt(&f["fonte"])}</span>
                    </li>
                }).collect_view()}
            </ul>
        </details>
    })
}

fn desenho(
    pontos: &[Value],
    ligacoes: &[(usize, usize, bool)],
    zoom: RwSignal<f64>,
    pagina: RwSignal<Option<Pagina>>,
) -> impl IntoView {
    let pares: Vec<(usize, usize)> = ligacoes.iter().map(|&(a, b, _)| (a, b)).collect();
    let onde = arranjar(pontos.len(), &pares);
    let linhas = |vermelhas: bool| -> String {
        ligacoes
            .iter()
            .filter(|l| l.2 == vermelhas)
            .map(|&(i, j, _)| {
                let ((x, y), (u, v)) = (onde[i], onde[j]);
                format!("M{x:.1} {y:.1}L{u:.1} {v:.1}")
            })
            .collect()
    };
    let mut graus = vec![0_usize; pontos.len()];
    for &(a, b) in &pares {
        graus[a] += 1;
        graus[b] += 1;
    }
    let tamanho = (120.0 / (pontos.len() as f64).sqrt()).clamp(4.0, 14.0);
    let raios: Vec<f64> = graus
        .iter()
        .map(|&n| tamanho * (1.0 + (n as f64).sqrt() * 0.25).min(2.0))
        .collect();
    let mut ordem: Vec<usize> = (0..pontos.len()).collect();
    ordem.sort_by_key(|&i| std::cmp::Reverse(graus[i]));
    let nomes: Vec<String> = pontos.iter().map(|p| curto(&txt(&p["nome"]))).collect();
    let circulos = pontos
        .iter()
        .zip(&onde)
        .zip(&raios)
        .enumerate()
        .map(|(i, ((p, (x, y)), &raio))| {
            view! {
                <circle data-ponto=i.to_string() cx=format!("{x:.1}") cy=format!("{y:.1}") r=move || format!("{:.1}", raio / zoom.get().sqrt()) fill=cor(&txt(&p["tipo"]))
                    class:aberto=move || pagina.with(|a| a.as_ref().is_some_and(|a| a.ponto == i))>
                    <title>{txt(&p["nome"])}</title>
                </circle>
            }
        })
        .collect_view();
    let (cinza, vermelha) = (linhas(false), linhas(true));
    // Os nomes por último, para nenhum ponto ficar por cima deles.
    view! {
        <path class="autos-mapa-linhas caderno-mapa-ligacoes" d=cinza />
        <path class="autos-mapa-linhas autos-mapa-contradiz" d=vermelha />
        {circulos}
        {move || {
            let letra = LETRA / zoom.get();
            let raios: Vec<f64> = raios.iter().map(|r| r / zoom.get().sqrt()).collect();
            rotular(&onde, &raios, &nomes, letra, &ordem)
                .into_iter()
                .zip(&nomes)
                .filter_map(|(lugar, nome)| Some((lugar?, nome.clone())))
                .map(|((x, y), nome)| view! {
                    <text x=format!("{x:.1}") y=format!("{y:.1}") text-anchor="middle"
                        style=format!("font-size:{letra:.1}px;stroke-width:{:.1}", letra / 6.0)>{nome}</text>
                })
                .collect_view()
        }}
    }
}

fn curto(nome: &str) -> String {
    match nome.char_indices().nth(28) {
        Some((fim, _)) => format!("{}…", nome[..fim].trim_end()),
        None => nome.to_string(),
    }
}
