//! O que o caderno mostra além das notas (F89.8): a busca em tudo, o que o zylos escreveu e o
//! mapa das ligações.

use std::collections::HashMap;

use leptos::ev::{MouseEvent, SubmitEvent};
use leptos::prelude::*;
use serde_json::{json, Value};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

use super::caderno_donos::DeQuemE;
use super::caderno_mapa::{arranjar, LADO};
use super::caderno_panel::{data_hora, itens, txt, url, Editor, BASE};
use super::caderno_saude::{frase_do_conserto, RevisaoDeSaude};
use crate::gateway_http as http;

/// Com mais pontos que isto, só os mais ligados têm o nome escrito no mapa.
const NOMES_NO_MAPA: usize = 40;
const LISTA_DO_MAPA: usize = 50;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Vista {
    Notas,
    Processos,
    Busca,
    Mudancas,
    Mapa,
    Dados,
}

impl Vista {
    pub const TODAS: [Self; 6] = [
        Self::Notas,
        Self::Processos,
        Self::Busca,
        Self::Mudancas,
        Self::Mapa,
        Self::Dados,
    ];

    pub fn nome(self) -> &'static str {
        match self {
            Self::Notas => crate::t!("Notas", "Notes"),
            Self::Processos => crate::t!("Processos", "Cases"),
            Self::Busca => crate::t!("Buscar em tudo", "Search everything"),
            Self::Mudancas => crate::t!("O que o zylos escreveu", "What zylos wrote"),
            Self::Mapa => crate::t!("Mapa", "Map"),
            Self::Dados => crate::t!("Levar e esquecer", "Export and forget"),
        }
    }

    pub fn chave(self) -> &'static str {
        match self {
            Self::Notas => "notas",
            Self::Processos => "processos",
            Self::Busca => "busca",
            Self::Mudancas => "mudancas",
            Self::Mapa => "mapa",
            Self::Dados => "dados",
        }
    }
}

/// `0.5` → `0,5`, menos em inglês.
fn decimal(numero: String) -> String {
    if crate::i18n::ingles() {
        numero
    } else {
        numero.replace('.', ",")
    }
}

fn nome_do_lugar(lugar: &str) -> String {
    match lugar {
        "caderno" => crate::t!("caderno", "notebook").into(),
        "documentos" => crate::t!("documentos", "documents").into(),
        "lembranças" => crate::t!("lembranças", "memories").into(),
        "projetos" => crate::t!("projetos", "projects").into(),
        "conversas" => crate::t!("conversas", "conversations").into(),
        outro => outro.into(),
    }
}

/// `documento/leis/lei.pdf#2` → `documento lei.pdf`.
fn nome_da_fonte(fonte: &str) -> String {
    let (tipo, resto) = fonte.split_once('/').unwrap_or((fonte, ""));
    match tipo {
        "nota" => crate::t!("uma nota sua", "one of your notes").into(),
        "conversa" => crate::t!("uma conversa", "a conversation").into(),
        "documento" => {
            // `#2` no fim é a parte do documento.
            let nome = match resto.rsplit_once('#') {
                Some((nome, parte)) if parte.bytes().all(|b| b.is_ascii_digit()) => nome,
                _ => resto,
            };
            let nome = nome.split_once('/').map_or(nome, |(_, n)| n);
            crate::tf!("documento {}", "document {}", nome)
        }
        _ => fonte.into(),
    }
}

/// O botão que leva ao original, quando a origem é uma nota ou uma conversa.
fn abrir_origem(ed: Editor, origem: &str) -> Option<impl IntoView> {
    let (tipo, id) = origem.split_once('/')?;
    // `#2` no fim é a parte do texto.
    let id = id.split('#').next()?.to_string();
    let nota = match tipo {
        "nota" => true,
        "conversa" => false,
        _ => return None,
    };
    let abrir = move |_| {
        if nota {
            spawn_local(ed.abrir(id.clone()));
        } else {
            crate::nativo::pedir_abertura("sessao", &id);
        }
    };
    Some(view! {
        <button class="btn btn-sm" type="button" on:click=abrir>{crate::t!("Abrir o original", "Open the original")}</button>
    })
}

/// Procura no caderno, nos documentos, nas lembranças, nos projetos e nas conversas.
#[component]
pub fn BuscaEmTudo(ed: Editor, cliente: RwSignal<String>) -> impl IntoView {
    let pergunta = RwSignal::new(String::new());
    let achados = RwSignal::new(None::<Value>);
    let procurando = RwSignal::new(false);
    let pedido = StoredValue::new(0);
    let procurar = move |ev: SubmitEvent| {
        ev.prevent_default();
        let q = pergunta.get_untracked();
        if q.trim().is_empty() {
            return;
        }
        pedido.update_value(|p| *p += 1);
        let meu = pedido.get_value();
        procurando.set(true);
        let caminho = format!(
            "{BASE}/buscar?q={}&cliente={}&limite=20",
            url(q.trim()),
            url(&cliente.get_untracked())
        );
        spawn_local(async move {
            let r = http::get_json_detalhado::<Value>(&caminho).await;
            if pedido.try_get_value() != Some(meu) {
                return;
            }
            procurando.set(false);
            match r {
                Ok(v) => achados.set(Some(v)),
                Err(e) => ed.aviso.set(Some(e)),
            }
        });
    };

    view! {
        <form class="caderno-busca" on:submit=procurar>
            <label class="muted">{crate::t!("O que você quer achar?", "What are you looking for?")}
                <input class="input" type="search" data-teste="cerebro-pergunta"
                    placeholder={crate::t!("Notas, documentos, lembranças e conversas", "Notes, documents, memories and conversations")}
                    prop:value=move || pergunta.get() on:input=move |ev| pergunta.set(event_target_value(&ev)) />
            </label>
            <button class="btn btn-sm btn-primary" type="submit" disabled=move || procurando.get()>
                {move || if procurando.get() { crate::t!("Procurando…", "Searching…") } else { crate::t!("Procurar", "Search") }}
            </button>
        </form>
        <div data-teste="cerebro-achados">
            {move || achados.get().map(|v| {
                let lista = itens(&v["achados"]);
                let mudos: Vec<String> = itens(&v["sem_resposta"]).iter().map(|l| nome_do_lugar(&txt(l))).collect();
                let faltam: Vec<String> = itens(&v["partes"])
                    .iter()
                    .filter(|p| p["achada"] == false)
                    .map(|p| format!("“{}”", txt(&p["texto"])))
                    .collect();
                view! {
                    <p class="muted" role="status">{match lista.len() {
                        0 => crate::t!("Nada encontrado.", "Nothing found.").to_string(),
                        1 => crate::t!("1 trecho encontrado.", "1 excerpt found.").to_string(),
                        n => crate::tf!("{} trechos encontrados.", "{} excerpts found.", n),
                    }}</p>
                    {(!mudos.is_empty()).then(|| view! {
                        <p class="alert">{crate::tf!("Não deu para procurar em: {}.", "Could not search: {}.", mudos.join(", "))}</p>
                    })}
                    {(!faltam.is_empty() && !lista.is_empty()).then(|| view! {
                        <p class="muted">{crate::tf!("Nenhum trecho tem as palavras de {}.", "No excerpt has the words of {}.", faltam.join(", "))}</p>
                    })}
                    {lista.into_iter().map(|a| achado(ed, &a)).collect_view()}
                }
            })}
        </div>
    }
}

fn achado(ed: Editor, a: &Value) -> impl IntoView {
    let lugar = txt(&a["lugar"]);
    let quando = a["data"].as_str().map(data_hora);
    let onde: Vec<String> = [Some(nome_do_lugar(&lugar)), quando]
        .into_iter()
        .flatten()
        .collect();
    // Numa conversa, o que foi dito em volta do trecho.
    let fala = |qual: &str, rotulo: &'static str| {
        let texto = a["troca"][qual]["texto"].as_str()?.to_string();
        Some(view! {
            <p class="muted">{rotulo}</p>
            <blockquote class="source-excerpt" data-teste=format!("troca-{qual}")>{texto}</blockquote>
        })
    };
    let nota = (lugar == "caderno").then(|| txt(&a["id"]));
    let conversa = (lugar == "conversas").then(|| txt(&a["id"]));
    view! {
        <details class="source-item">
            <summary>{txt(&a["titulo"])} " " <span class="muted">{onde.join(" · ")}</span></summary>
            {fala("pergunta", crate::t!("A pergunta", "The question"))}
            {a["troca"].is_object().then(|| view! { <p class="muted">{crate::t!("O trecho achado", "The excerpt found")}</p> })}
            <blockquote class="source-excerpt">{txt(&a["trecho"])}</blockquote>
            {fala("resposta", crate::t!("A resposta", "The answer"))}
            {fala("seguinte", crate::t!("O que você disse depois", "What you said next"))}
            {conversa.map(|endereco| view! { <AcoesDaConversa endereco /> })}
            {nota.map(|id| view! {
                <button class="btn btn-sm" on:click=move |_| spawn_local(ed.abrir(id.clone()))>{crate::t!("Abrir a nota", "Open the note")}</button>
            })}
        </details>
    }
}

fn abrir_conversa(endereco: &str) {
    if let Some((destino, id)) = endereco.split_once(':') {
        crate::nativo::pedir_abertura(destino, id);
    }
}

/// Abrir a conversa na mensagem achada, e o mapa dela: poucos trechos, cada um abre no seu ponto.
#[component]
fn AcoesDaConversa(endereco: String) -> impl IntoView {
    let pontos = RwSignal::new(None::<Result<Vec<Value>, String>>);
    let caminho = format!("/api/v1/conversas/mapa?de={}", url(&endereco));
    let ver_mapa = move |_| {
        let caminho = caminho.clone();
        spawn_local(async move {
            let r = http::get_json_detalhado::<Value>(&caminho).await;
            let _ = pontos.try_set(Some(r.map(|v| itens(&v["pontos"]))));
        });
    };
    view! {
        <div class="caderno-botoes">
            <button class="btn btn-sm" on:click=move |_| abrir_conversa(&endereco)>{crate::t!("Abrir na conversa", "Open in the conversation")}</button>
            <button class="btn btn-sm" data-teste="mapa-da-conversa" on:click=ver_mapa>{crate::t!("Mapa da conversa", "Conversation map")}</button>
        </div>
        {move || pontos.get().map(|r| match r {
            Err(e) => view! { <p class="alert" role="status">{e}</p> }.into_any(),
            Ok(lista) => view! {
                <ol class="caderno-sai" data-teste="pontos-da-conversa">
                    {lista.into_iter().map(|p| {
                        let quem = if p["papel"] == "pessoa" {
                            crate::t!("Você", "You")
                        } else {
                            crate::t!("Bot", "Bot")
                        };
                        let rotulo = format!("{quem} · {}", data_hora(&txt(&p["em"])));
                        let abrir = txt(&p["abrir"]);
                        view! {
                            <li>
                                <button class="btn btn-sm" on:click=move |_| abrir_conversa(&abrir)>{rotulo}</button>
                                <blockquote class="source-excerpt">{txt(&p["trecho"])}</blockquote>
                            </li>
                        }
                    }).collect_view()}
                </ol>
            }.into_any(),
        })}
    }
}

/// As páginas que o zylos escreveu nos últimos 7 dias, e a chave que liga essa escrita.
#[component]
pub fn Mudancas(ed: Editor) -> impl IntoView {
    let mudancas = RwSignal::new(None::<Vec<Value>>);
    let carregar = move || {
        spawn_local(async move {
            let caminho = format!("{BASE}/mudancas?dias=7");
            match http::get_json_detalhado::<Value>(&caminho).await {
                Ok(v) => {
                    let _ = mudancas.try_set(Some(itens(&v["mudancas"])));
                }
                Err(e) => ed.aviso.set(Some(e)),
            }
        });
    };
    carregar();
    let desfazer = move |n: Value, pagina: String| {
        spawn_local(async move {
            let caminho = format!("{BASE}/mudancas/{n}/desfazer");
            if let Err(e) = http::post_json_detalhado::<_, Value>(&caminho, &json!({})).await {
                ed.aviso.set(Some(e));
            } else if ed.id() == pagina {
                ed.reler(pagina).await;
            }
            carregar();
        });
    };

    view! {
        <h3>{crate::t!("O que mudou nesta semana", "What changed this week")}</h3>
        <div data-teste="cerebro-mudancas">
            {move || mudancas.get().map(|lista| if lista.is_empty() {
                view! { <p class="muted">{crate::t!("O zylos não mudou nenhuma página nos últimos 7 dias.", "zylos changed no pages in the last 7 days.")}</p> }.into_any()
            } else {
                lista.into_iter().map(|m| {
                    let (pagina, pagina2) = (txt(&m["pagina"]), txt(&m["pagina"]));
                    let titulo = txt(&m["titulo"]);
                    let n = m["n"].clone();
                    let fonte = nome_da_fonte(&txt(&m["fonte"]));
                    let frase = if m["fonte"] == "saude" {
                        frase_do_conserto(&m)
                    } else if m["criou"] == true {
                        crate::tf!("Página nova, a partir de {}", "New page, from {}", fonte)
                    } else {
                        crate::tf!("Fatos novos, a partir de {}", "New facts, from {}", fonte)
                    };
                    let rotulo = crate::tf!("Desfazer a mudança em {}", "Undo the change to {}", titulo);
                    view! {
                        <div class="caderno-mudanca">
                            <button class="btn btn-sm" on:click=move |_| spawn_local(ed.abrir(pagina.clone()))>{titulo}</button>
                            <span class="muted">{frase} " · " {data_hora(&txt(&m["quando"]))}</span>
                            {if m["desfeita"] == true {
                                view! { <span class="muted">{crate::t!("Desfeita", "Undone")}</span> }.into_any()
                            } else {
                                view! {
                                    <button class="btn btn-sm" aria-label=rotulo on:click=move |_| desfazer(n.clone(), pagina2.clone())>
                                        {crate::t!("Desfazer", "Undo")}
                                    </button>
                                }.into_any()
                            }}
                        </div>
                    }
                }).collect_view().into_any()
            })}
        </div>
        <DeQuemE ed />
        <RevisaoDeSaude ed ao_mudar=Callback::new(move |()| carregar()) />
        <PaginasAutomaticas ed ao_escrever=Callback::new(move |()| carregar()) />
    }
}

/// O campo de escolher um bot; `nenhum` é o texto da opção vazia.
fn escolher_bot(
    rotulo: &'static str,
    nenhum: &'static str,
    bots: RwSignal<Vec<(String, String)>>,
    escolhido: RwSignal<String>,
) -> impl IntoView {
    view! {
        <label class="muted">{rotulo}
            <select class="input" prop:value=move || { bots.track(); escolhido.get() }
                on:change=move |ev| escolhido.set(event_target_value(&ev))>
                <option value="">{nenhum}</option>
                {move || bots.get().into_iter().map(|(nome, exibido)| {
                    let este = nome.clone();
                    view! { <option value=nome selected=move || escolhido.get() == este>{exibido}</option> }
                }).collect_view()}
            </select>
        </label>
    }
}

#[component]
fn PaginasAutomaticas(ed: Editor, ao_escrever: Callback<()>) -> impl IntoView {
    let estado = RwSignal::new(None::<Value>);
    let bots = RwSignal::new(Vec::<(String, String)>::new());
    let ligada = RwSignal::new(false);
    let bot = RwSignal::new(String::new());
    let conferente = RwSignal::new(String::new());
    let teto = RwSignal::new(String::new());
    let ocupado = RwSignal::new(false);
    let mostrar = move |v: Value| {
        let ajuste = &v["ajuste"];
        let _ = ligada.try_set(ajuste["ligada"] == true);
        let _ = bot.try_set(txt(&ajuste["bot"]));
        let _ = conferente.try_set(txt(&ajuste["conferente"]));
        let _ = teto.try_set(decimal(ajuste["teto_usd"].to_string()));
        let _ = estado.try_set(Some(v));
    };
    spawn_local(async move {
        // Os bots primeiro: sem a opção na tela, o campo não mostraria o escolhido.
        if let Ok(v) = http::get_json_detalhado::<Value>("/api/v1/bots").await {
            let prontos = itens(&v["bots"])
                .into_iter()
                .filter(|b| b["problema"].is_null())
                .map(|b| {
                    let nome = txt(&b["nome"]);
                    let exibido = b["nome_exibicao"].as_str().unwrap_or(&nome).to_string();
                    (nome, exibido)
                });
            let _ = bots.try_set(prontos.collect());
        }
        match http::get_json_detalhado::<Value>(&format!("{BASE}/escrita")).await {
            Ok(v) => mostrar(v),
            Err(e) => ed.aviso.set(Some(e)),
        }
    });
    let salvar = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Ok(teto_usd) = teto.get_untracked().replace(',', ".").parse::<f64>() else {
            return ed.aviso.set(Some(
                crate::t!(
                    "Escreva o limite por dia em dólares, como 0,50.",
                    "Write the daily limit in dollars, like 0.50."
                )
                .into(),
            ));
        };
        let ajuste = json!({
            "ligada": ligada.get_untracked(), "bot": bot.get_untracked(),
            "conferente": conferente.get_untracked(), "teto_usd": teto_usd,
        });
        spawn_local(async move {
            match http::put_json_detalhado::<_, Value>(&format!("{BASE}/escrita"), &ajuste).await {
                Ok(v) => {
                    mostrar(v);
                    ed.aviso
                        .set(Some(crate::t!("Escolha guardada.", "Choice saved.").into()));
                }
                Err(e) => ed.aviso.set(Some(e)),
            }
        });
    };
    let escrever_agora = move |_| {
        ocupado.set(true);
        spawn_local(async move {
            let caminho = format!("{BASE}/escrita/rodar");
            let r = http::post_json_detalhado::<_, Value>(&caminho, &json!({})).await;
            let _ = ocupado.try_set(false);
            ed.aviso.set(Some(match r {
                Ok(r) if r["no_teto"] == true => crate::tf!(
                    "{} fatos novos. O limite de hoje acabou; o resto fica para amanhã.",
                    "{} new facts. Today's limit is used up; the rest waits for tomorrow.",
                    r["fatos"]
                ),
                Ok(r) => crate::tf!("{} fatos novos.", "{} new facts.", r["fatos"]),
                Err(e) => e,
            }));
            if ocupado.try_get_untracked().is_none() {
                return;
            }
            ao_escrever.run(());
            if let Ok(v) = http::get_json_detalhado::<Value>(&format!("{BASE}/escrita")).await {
                mostrar(v);
            }
        });
    };
    let guardada_ligada =
        move || estado.with(|e| e.as_ref().is_some_and(|e| e["ajuste"]["ligada"] == true));

    view! {
        <h3>{crate::t!("Páginas que se escrevem", "Pages that write themselves")}</h3>
        <p class="muted">{crate::t!(
            "Ligado, um bot seu lê as notas, os documentos e as conversas novas e guarda os fatos em páginas por assunto. Outro bot pode conferir se cada fato diz o mesmo que o texto. O texto vai para os modelos desses bots. Suas notas nunca mudam.",
            "When on, one of your bots reads new notes, documents and conversations and keeps the facts in pages by subject. Another bot can check that each fact says what the text says. The text goes to those bots' models. Your notes never change."
        )}</p>
        <form class="caderno-escrita-automatica" data-teste="cerebro-escrita" on:submit=salvar>
            <label><input type="checkbox" prop:checked=move || ligada.get()
                on:change=move |ev| ligada.set(event_target_checked(&ev)) />
                " " {crate::t!("Escrever páginas sozinho", "Write pages by itself")}</label>
            {escolher_bot(crate::t!("Bot que escreve", "Bot that writes"), crate::t!("Escolha um bot", "Pick a bot"), bots, bot)}
            {escolher_bot(crate::t!("Bot que confere", "Bot that checks"), crate::t!("O mesmo que escreve", "The one that writes"), bots, conferente)}
            <label class="muted">{crate::t!("Limite por dia, em dólares", "Daily limit, in dollars")}
                <input class="input" inputmode="decimal" prop:value=move || teto.get()
                    on:input=move |ev| teto.set(event_target_value(&ev)) />
            </label>
            <button class="btn btn-sm btn-primary" type="submit">{crate::t!("Guardar", "Save")}</button>
        </form>
        {move || estado.get().map(|e| {
            let s = &e["situacao"];
            let gasto = decimal(format!("{:.2}", s["gasto_hoje_usd"].as_f64().unwrap_or(0.0)));
            let desistidas = s["desistidas"].as_u64().unwrap_or(0);
            view! {
                <p class="muted">
                    {crate::tf!("Hoje: US$ {} gastos, {} textos na fila.", "Today: US$ {} spent, {} texts waiting.", gasto, s["na_fila"])}
                    {(desistidas > 0).then(|| crate::tf!(" {} não puderam ser lidos.", " {} could not be read.", desistidas))}
                </p>
            }
        })}
        {move || guardada_ligada().then(|| view! {
            <button class="btn btn-sm" disabled=move || ocupado.get() on:click=escrever_agora>
                {move || if ocupado.get() { crate::t!("Escrevendo…", "Writing…") } else { crate::t!("Escrever agora", "Write now") }}
            </button>
        })}
    }
}

fn cor(tipo: &str) -> &'static str {
    match tipo {
        "nota" => "var(--ink-2)",
        "pessoa" => "var(--peer-5)",
        "cliente" => "var(--peer-6)",
        "processo" => "var(--peer-7)",
        "empresa" => "var(--peer-8)",
        _ => "var(--signal)",
    }
}

fn nome_do_tipo(tipo: &str) -> String {
    match tipo {
        "nota" => crate::t!("nota", "note").into(),
        "pessoa" => crate::t!("pessoa", "person").into(),
        "cliente" => crate::t!("cliente", "client").into(),
        "processo" => crate::t!("processo", "case").into(),
        "empresa" => crate::t!("empresa", "company").into(),
        "assunto" => crate::t!("assunto", "subject").into(),
        outro => outro.into(),
    }
}

/// As páginas e as ligações entre elas. Com uma nota aberta, dá para ver só o que está perto.
#[component]
pub fn MapaDasNotas(
    ed: Editor,
    cliente: RwSignal<String>,
    /// Só o que está a duas ligações desta página: `{id, titulo}`.
    centro: RwSignal<Option<Value>>,
    ao_abrir: Callback<String>,
) -> impl IntoView {
    let mapa = RwSignal::new(None::<Value>);
    let zoom = RwSignal::new(1.0_f64);
    let na_lista = RwSignal::new(LISTA_DO_MAPA);
    let pedido = StoredValue::new(0);
    Effect::new(move |_| {
        let id = centro.with(|c| c.as_ref().map(|c| txt(&c["id"])).unwrap_or_default());
        let caminho = format!(
            "{BASE}/mapa?cliente={}&centro={}",
            url(&cliente.get()),
            url(&id)
        );
        pedido.update_value(|p| *p += 1);
        let meu = pedido.get_value();
        spawn_local(async move {
            let r = http::get_json_detalhado::<Value>(&caminho).await;
            if pedido.try_get_value() != Some(meu) {
                return;
            }
            match r {
                Ok(v) => {
                    na_lista.set(LISTA_DO_MAPA);
                    mapa.set(Some(v));
                }
                Err(e) => ed.aviso.set(Some(e)),
            }
        });
    });
    // Um ouvinte para o desenho todo, e não um por ponto.
    let clicou = move |ev: MouseEvent| {
        let ponto = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .and_then(|e| e.closest("[data-pagina]").ok().flatten())
            .and_then(|e| e.get_attribute("data-pagina"));
        if let Some(id) = ponto {
            ao_abrir.run(id);
        }
    };
    let mais_ligadas = Memo::new(move |_| {
        let mut pontos = mapa.with(|m| m.as_ref().map(|m| itens(&m["pontos"])).unwrap_or_default());
        pontos.sort_by_key(|p| std::cmp::Reverse(p["vizinhas"].as_u64()));
        pontos
    });

    view! {
        <div class="caderno-mapa" data-teste="cerebro-mapa">
            <div class="timeline-row">
                {move || centro.get().map(|c| view! {
                    <button class="btn btn-sm" on:click=move |_| centro.set(None)>{crate::t!("Ver todas as páginas", "See every page")}</button>
                    <span class="muted">{crate::tf!("Perto de «{}»", "Near “{}”", txt(&c["titulo"]))}</span>
                })}
                <button class="btn btn-sm" on:click=move |_| zoom.update(|z| *z = (*z * 1.5).min(6.0))>{crate::t!("Aumentar", "Zoom in")}</button>
                <button class="btn btn-sm" on:click=move |_| zoom.update(|z| *z = (*z / 1.5).max(1.0))>{crate::t!("Diminuir", "Zoom out")}</button>
            </div>
            {move || mapa.get().map(|m| {
                let pontos = itens(&m["pontos"]);
                if pontos.is_empty() {
                    return view! { <p class="muted">{crate::t!("Nenhuma página ainda.", "No pages yet.")}</p> }.into_any();
                }
                let ligacoes: Vec<(usize, usize)> = serde_json::from_value(m["ligacoes"].clone()).unwrap_or_default();
                let fora = m["fora"].as_u64().unwrap_or(0);
                let resumo = crate::tf!(
                    "Mapa com {} páginas e {} ligações. A lista embaixo tem as mesmas páginas.",
                    "Map with {} pages and {} links. The list below has the same pages.",
                    pontos.len(), ligacoes.len()
                );
                view! {
                    {(fora > 0).then(|| view! {
                        <p class="muted">{crate::tf!("{} páginas não couberam no mapa. Escolha um cliente para ver menos de uma vez.", "{} pages did not fit. Pick a client to see fewer at once.", fora)}</p>
                    })}
                    <div class="caderno-mapa-quadro" tabindex="0" role="group" aria-label={crate::t!("Mapa das ligações", "Map of links")}>
                        <svg viewBox=format!("0 0 {LADO} {LADO}") role="img" aria-label=resumo
                            style:width=move || format!("calc(min(100%, 70vh) * {})", zoom.get()) on:click=clicou>
                            {desenho(&pontos, &ligacoes)}
                        </svg>
                    </div>
                }.into_any()
            })}
            <ul class="origens-lista" data-teste="cerebro-mapa-lista">
                {move || mais_ligadas.get().into_iter().take(na_lista.get()).map(|p| {
                    let id = txt(&p["id"]);
                    let vizinhas = match p["vizinhas"].as_u64() {
                        Some(1) => crate::t!("1 ligação", "1 link").to_string(),
                        n => crate::tf!("{} ligações", "{} links", n.unwrap_or(0)),
                    };
                    view! {
                        <li>
                            <span class="caderno-mapa-cor" style:background=cor(&txt(&p["tipo"]))></span>
                            <button class="btn btn-sm" on:click=move |_| ao_abrir.run(id.clone())>{txt(&p["titulo"])}</button>
                            " " <span class="muted">{nome_do_tipo(&txt(&p["tipo"]))} " · " {vizinhas}</span>
                        </li>
                    }
                }).collect_view()}
            </ul>
            {move || (mais_ligadas.with(Vec::len) > na_lista.get()).then(|| view! {
                <button class="btn btn-sm" on:click=move |_| na_lista.update(|n| *n += LISTA_DO_MAPA)>{crate::t!("Mostrar mais", "Show more")}</button>
            })}
        </div>
    }
}

fn desenho(pontos: &[Value], ligacoes: &[(usize, usize)]) -> impl IntoView {
    let onde = arranjar(pontos.len(), ligacoes);
    let linhas = ligacoes
        .iter()
        .map(|&(i, j)| {
            format!(
                "M{:.1} {:.1}L{:.1} {:.1}",
                onde[i].0, onde[i].1, onde[j].0, onde[j].1
            )
        })
        .collect::<String>();
    let vizinhas = |p: &Value| p["vizinhas"].as_u64().unwrap_or(0);
    let mut graus: Vec<u64> = pontos.iter().map(vizinhas).collect();
    graus.sort_unstable_by(|a, b| b.cmp(a));
    let corte = graus.get(NOMES_NO_MAPA).copied();
    let tamanho = (180.0 / (pontos.len() as f64).sqrt()).clamp(4.0, 16.0);
    let mut nomes = Vec::new();
    let circulos = pontos
        .iter()
        .zip(&onde)
        .map(|(p, (x, y))| {
            let n = vizinhas(p);
            let raio = tamanho * (1.0 + (n as f64).sqrt() * 0.25).min(2.5);
            let titulo = txt(&p["titulo"]);
            if corte.is_none_or(|c| n > c) {
                let curto: String = titulo.chars().take(28).collect();
                let abaixo = format!("{:.1}", y + raio + 16.0);
                nomes.push(view! { <text x=format!("{x:.1}") y=abaixo text-anchor="middle">{curto}</text> });
            }
            view! {
                <circle data-pagina=txt(&p["id"]) cx=format!("{x:.1}") cy=format!("{y:.1}") r=format!("{raio:.1}") fill=cor(&txt(&p["tipo"]))>
                    <title>{titulo}</title>
                </circle>
            }
        })
        .collect_view();
    // Os nomes por último, para nenhum ponto ficar por cima deles.
    view! {
        <path class="caderno-mapa-ligacoes" d=linhas />
        {circulos}
        {nomes}
    }
}

/// Os fatos da página, cada um com o trecho que o prova. Os marcados viram uma página nova.
#[component]
pub fn Fatos(ed: Editor) -> impl IntoView {
    // `versao` é a da leitura: se a página mudou depois, o servidor recusa separar.
    let provas = RwSignal::new(Value::Null);
    let marcados = RwSignal::new(HashMap::<usize, ()>::new());
    let titulo = RwSignal::new(String::new());
    let pagina = Memo::new(move |_| (txt(&ed.campo("id")), ed.campo("versao")));
    Effect::new(move |_| {
        let (id, _) = pagina.get();
        spawn_local(async move {
            let caminho = format!("{BASE}/paginas/{id}/provas");
            let r = http::get_json_detalhado::<Value>(&caminho).await;
            if pagina
                .try_get_untracked()
                .is_some_and(|(agora, _)| agora == id)
            {
                marcados.set(HashMap::new());
                provas.set(r.unwrap_or_default());
            }
        });
    });
    let separar = move |ev: SubmitEvent| {
        ev.prevent_default();
        let mut fatos: Vec<usize> = marcados.with_untracked(|m| m.keys().copied().collect());
        fatos.sort_unstable();
        let corpo = json!({
            "versao": provas.with_untracked(|p| p["versao"].clone()),
            "fatos": fatos,
            "titulo": titulo.get_untracked(),
        });
        spawn_local(async move {
            if ed.separar(corpo).await {
                let _ = titulo.try_set(String::new());
            }
        });
    };

    view! {
        {move || {
            let lista = provas.with(|p| itens(&p["provas"]));
            (!lista.is_empty()).then(|| view! {
                <details data-teste="cerebro-fatos">
                    <summary>{crate::tf!("Fatos e de onde vieram ({})", "Facts and where they came from ({})", lista.len())}</summary>
                    <form on:submit=separar>
                        <ul class="origens-lista">
                            {lista.into_iter().enumerate().map(|(i, f)| view! {
                                <li>
                                    <label>
                                        <input type="checkbox" prop:checked=move || marcados.with(|m| m.contains_key(&i))
                                            on:change=move |ev| marcados.update(|m| if event_target_checked(&ev) { m.insert(i, ()); } else { m.remove(&i); }) />
                                        " " {txt(&f["fato"])} " " <span class="muted">{data_hora(&txt(&f["data"]))}</span>
                                        {f["terminou"].as_str().map(|d| view! {
                                            " " <span class="muted">{crate::tf!("Já não vale: terminou em {}", "No longer valid: ended on {}", data_hora(d))}</span>
                                        })}
                                    </label>
                                    {match f["trecho"].as_str() {
                                        Some(t) => view! {
                                            <details class="source-item">
                                                <summary>{crate::tf!("Prova: {}", "Proof: {}", nome_da_fonte(&txt(&f["origem"])))}</summary>
                                                <blockquote class="source-excerpt">{t.to_string()}</blockquote>
                                                {abrir_origem(ed, &txt(&f["origem"]))}
                                            </details>
                                        }.into_any(),
                                        None => view! { <p class="muted">{crate::t!("Escrito ou mudado por você.", "Written or changed by you.")}</p> }.into_any(),
                                    }}
                                </li>
                            }).collect_view()}
                        </ul>
                        {move || (!marcados.with(HashMap::is_empty)).then(|| view! {
                            <div class="caderno-campos">
                                <label class="muted">{crate::t!("Título da página nova", "Title of the new page")}
                                    <input class="input" required data-teste="cerebro-separar-titulo" prop:value=move || titulo.get()
                                        on:input=move |ev| titulo.set(event_target_value(&ev)) />
                                </label>
                                <button class="btn btn-sm" type="submit">{crate::t!("Separar os marcados", "Split off the checked ones")}</button>
                            </div>
                        })}
                    </form>
                </details>
            })
        }}
    }
}

/// Traz outra página para dentro da aberta.
#[component]
pub fn Juntar(ed: Editor) -> impl IntoView {
    let busca = RwSignal::new(String::new());
    let achadas = RwSignal::new(Vec::<Value>::new());
    let procurar = move |q: String| {
        busca.set(q.clone());
        if q.trim().is_empty() {
            return achadas.set(Vec::new());
        }
        let dono = untrack(|| txt(&ed.campo("cliente")));
        let caminho = format!(
            "{BASE}/sugestoes?q={}&cliente={}",
            url(q.trim()),
            url(&dono)
        );
        spawn_local(async move {
            let r = http::get_json_detalhado::<Value>(&caminho).await;
            if busca.try_get_untracked().as_ref() != Some(&q) {
                return;
            }
            let mut lista = r.map(|v| itens(&v["sugestoes"])).unwrap_or_default();
            lista.retain(|s| s["id"] != ed.id().as_str());
            achadas.set(lista);
        });
    };
    view! {
        <details data-teste="cerebro-juntar">
            <summary>{crate::t!("Juntar com outra página", "Merge with another page")}</summary>
            <label class="muted">{crate::t!("Página que vem para dentro desta", "Page to bring into this one")}
                <input class="input" type="search" prop:value=move || busca.get()
                    on:input=move |ev| procurar(event_target_value(&ev)) />
            </label>
            <div class="timeline-row">
                {move || achadas.get().into_iter().map(|s| {
                    let (id, titulo) = (txt(&s["id"]), txt(&s["titulo"]));
                    let rotulo = crate::tf!("Juntar «{}»", "Merge “{}”", titulo);
                    view! {
                        <button class="btn btn-sm" on:click=move |_| {
                            procurar(String::new());
                            spawn_local(ed.juntar(id.clone(), titulo.clone()));
                        }>{rotulo}</button>
                    }
                }).collect_view()}
            </div>
        </details>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fonte_vira_nome_que_a_pessoa_conhece() {
        assert_eq!(nome_da_fonte("nota/abc#2"), "uma nota sua");
        assert_eq!(
            nome_da_fonte("documento/leis/lei.pdf#2"),
            "documento lei.pdf"
        );
        assert_eq!(
            nome_da_fonte("documento/leis/anexo #a.pdf"),
            "documento anexo #a.pdf"
        );
        assert_eq!(nome_da_fonte("outra"), "outra");
    }
}
