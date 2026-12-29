//! A ficha do processo e do cliente no caderno (F89.10): partes, fase, prazos, peças, o que falta
//! e as conversas. Só para ler; prazo se confere no painel do dia.

use leptos::prelude::*;
use serde_json::{json, Value};
use wasm_bindgen_futures::spawn_local;

use super::autos_mapa::MapaDosAutos;
use super::caderno_panel::{data_hora, itens, txt, url, Editor, BASE};
use super::painel_dia::{linha, Bloco, Linha};
use crate::gateway_http as http;

fn dia(quando: &str) -> String {
    data_hora(quando.get(..10).unwrap_or(quando))
}

fn nome_da_fase(nome: &str) -> &'static str {
    match nome {
        "sentenciado" => crate::t!("Com sentença", "Decided in first instance"),
        "julgado_no_tribunal" => crate::t!("Julgado no tribunal", "Decided on appeal"),
        "transitado_em_julgado" => crate::t!("Transitado em julgado", "Final decision"),
        "cumprimento" => crate::t!("Em cumprimento de sentença", "In enforcement"),
        "baixado" => crate::t!("Baixado", "Closed"),
        _ => crate::t!("Em andamento", "In progress"),
    }
}

fn nome_do_polo(polo: &str) -> &'static str {
    match polo {
        "AT" => crate::t!("Autor", "Plaintiff"),
        "PA" => crate::t!("Réu", "Defendant"),
        _ => crate::t!("Parte", "Party"),
    }
}

fn o_que_falta(f: &Value) -> String {
    let n = f["n"].as_u64().unwrap_or(0);
    match (txt(&f["que"]).as_str(), txt(&f["situacao"]).as_str()) {
        ("ler_no_pje", _) => crate::t!(
            "Ler o processo no PJe: peça a um bot. Até lá, partes, fase e peças não aparecem.",
            "Read the case in PJe: ask a bot. Until then, parties, stage and filings are missing."
        )
        .into(),
        ("liberar_sigilo", _) => crate::t!(
            "Liberar a leitura na aba Tokens e cofre: o processo corre em segredo de justiça.",
            "Allow reading in the Tokens and vault tab: the case is sealed."
        )
        .into(),
        ("ler_de_novo", _) => crate::tf!(
            "Ler de novo no PJe: há movimentação de {}, e a última leitura foi em {}.",
            "Read again in PJe: there is an update from {}, and the last reading was on {}.",
            dia(&txt(&f["novidade"])),
            data_hora(&txt(&f["lido_em"]))
        ),
        ("conferir_prazos", _) => crate::tf!(
            "Prazos sugeridos para conferir no Painel do dia: {}",
            "Suggested deadlines to check in Today: {}",
            n
        ),
        ("ler_publicacoes", _) => crate::tf!(
            "Publicações novas para ler: {}",
            "New notices to read: {}",
            n
        ),
        (_, "so_no_pje") => crate::tf!(
            "Peças para abrir só no PJe, porque podem ser intimação e abrir faz o prazo correr: {}",
            "Filings to open only in PJe, since opening a possible summons starts the deadline: {}",
            n
        ),
        (_, "falta_baixar") => crate::tf!(
            "Peças que ainda não foram baixadas: {}",
            "Filings not downloaded yet: {}",
            n
        ),
        (_, "sem_texto") => crate::tf!(
            "Peças com página que o zylos não conseguiu ler: {}",
            "Filings with pages zylos could not read: {}",
            n
        ),
        ("contradicoes", _) => crate::tf!(
            "Contradições entre as peças: {}",
            "Contradictions between filings: {}",
            n
        ),
        ("refazer", _) => crate::tf!(
            "Conclusões do caso para analisar de novo: {}",
            "Case conclusions to review again: {}",
            n
        ),
        (outro, _) => outro.into(),
    }
}

fn situacao_da_peca(situacao: &str) -> Option<&'static str> {
    Some(match situacao {
        "sem_texto" => crate::t!("tem página sem leitura", "has unreadable pages"),
        "so_no_pje" => crate::t!("abra no PJe", "open in PJe"),
        "falta_baixar" => crate::t!("não baixada", "not downloaded"),
        _ => return None,
    })
}

fn erro_ao_baixar(_: u16, _: &str) -> String {
    crate::t!(
        "Não deu para baixar a peça.",
        "Could not download the filing."
    )
    .into()
}

/// A peça aberta na ficha: de qual endereço ela veio e o texto dela.
type Aberta = RwSignal<Option<(String, Value)>>;

/// O botão que abre e fecha o texto de uma peça.
fn ler_peca(ed: Editor, aberta: Aberta, caminho: String, rotulo: &'static str) -> impl IntoView {
    let c = caminho.clone();
    let mostrando = move || aberta.with(|a| a.as_ref().is_some_and(|(de, _)| *de == c));
    let abrir = move |_| {
        if aberta.with_untracked(|a| a.as_ref().is_some_and(|(de, _)| *de == caminho)) {
            return aberta.set(None);
        }
        let caminho = caminho.clone();
        spawn_local(async move {
            match http::get_json_detalhado::<Value>(&caminho).await {
                Ok(v) => {
                    let _ = aberta.try_set(Some((caminho, v)));
                }
                Err(e) => ed.aviso.set(Some(e)),
            }
        });
    };
    view! {
        <button class="btn btn-sm" type="button" data-teste="ficha-ler" aria-expanded=move || mostrando().to_string()
            on:click=abrir>{rotulo}</button>
    }
}

/// O texto da peça, no lugar da linha dela.
fn texto_da_peca(aberta: Aberta, caminho: String) -> impl IntoView {
    move || {
        let v = aberta.with(|a| {
            a.as_ref()
                .filter(|(de, _)| *de == caminho)
                .map(|a| a.1.clone())
        })?;
        let paginas = itens(&v["paginas"]);
        let numerar = v["paginado"] == true;
        let vazia = paginas.iter().all(|p| txt(p).trim().is_empty());
        Some(view! {
            <div class="caderno-peca" data-teste="ficha-peca">
                {vazia.then(|| view! {
                    <p>{crate::t!("O zylos não conseguiu ler o texto desta peça. Baixe o original.", "zylos could not read this filing. Download the original.")}</p>
                })}
                {paginas.iter().enumerate().filter(|(_, p)| !txt(p).trim().is_empty()).map(|(i, p)| view! {
                    {numerar.then(|| view! { <p class="muted">{crate::tf!("Página {}", "Page {}", i + 1)}</p> })}
                    <p class="painel-dia__teor">{txt(p)}</p>
                }).collect_view()}
            </div>
        })
    }
}

fn peca(ed: Editor, aberta: Aberta, base: &str, p: &Value) -> impl IntoView {
    let id = txt(&p["id"]);
    let situacao = txt(&p["situacao"]);
    let descricao = match txt(&p["descricao"]) {
        d if d.is_empty() => crate::t!("Peça sem descrição", "Filing without description").into(),
        d => d,
    };
    let caminho = format!("{base}&id={}", url(&id));
    let guardada = matches!(situacao.as_str(), "guardada" | "sem_texto").then(|| {
        let original = format!("{caminho}&original=true");
        let nome = format!("{descricao} {id}").replace(['/', '\\', ':'], "-");
        let baixar = move |_| {
            let (original, nome) = (original.clone(), nome.clone());
            spawn_local(async move {
                let r = match http::api_url(&original) {
                    Ok(u) => http::baixar(&u, &nome, "", erro_ao_baixar).await,
                    Err(e) => Err(e),
                };
                if let Err(e) = r {
                    ed.aviso.set(Some(e));
                }
            });
        };
        view! {
            {ler_peca(ed, aberta, caminho.clone(), crate::t!("Ler", "Read"))}
            " "
            <button class="btn btn-sm" type="button" on:click=baixar>{crate::t!("Baixar", "Download")}</button>
        }
    });
    view! {
        <li>
            {dia(&txt(&p["data"]))} " · " {descricao} " "
            {situacao_da_peca(&situacao).map(|s| view! { <span class="muted">{s}</span> " " })}
            {guardada}
            {texto_da_peca(aberta, caminho)}
        </li>
    }
}

fn grau(ed: Editor, aberta: Aberta, processo: &str, g: &Value) -> impl IntoView {
    let base = format!(
        "{BASE}/ficha/peca?processo={}&grau={}",
        url(processo),
        g["grau"]
    );
    let partes = itens(&g["partes"]);
    let pecas = itens(&g["pecas"]);
    let fase = (!g["fase"].is_null()).then(|| {
        let f = &g["fase"];
        let da_peca = f["peca"]
            .as_str()
            .map(|id| format!("{base}&id={}", url(id)));
        view! {
            <p data-teste="ficha-fase">
                <strong>{crate::t!("Fase: ", "Stage: ")}{nome_da_fase(&txt(&f["nome"]))}</strong>
                " · " {txt(&f["movimento"])} " · " {dia(&txt(&f["data"]))} " "
                {da_peca.clone().map(|c| ler_peca(ed, aberta, c, crate::t!("Abrir a decisão", "Open the decision")))}
            </p>
            {da_peca.map(|c| texto_da_peca(aberta, c))}
        }
    });
    let onde = [
        crate::tf!("{}º grau", "Level {}", g["grau"]),
        txt(&g["orgao"]),
    ];
    view! {
        <h4>{onde.into_iter().filter(|o| !o.is_empty()).collect::<Vec<_>>().join(" · ")}</h4>
        <p class="muted">{crate::tf!("Lido no PJe em {}", "Read from PJe on {}", data_hora(&txt(&g["lido_em"])))}</p>
        {fase}
        <ul class="caderno-sai" data-teste="ficha-partes">
            {partes.iter().map(|p| {
                let advogados: Vec<String> = itens(&p["advogados"]).iter().map(|a| txt(&a["nome"])).collect();
                view! {
                    <li>
                        <strong>{nome_do_polo(&txt(&p["polo"]))}": "</strong>{txt(&p["nome"])}
                        {(!advogados.is_empty()).then(|| view! {
                            <span class="muted">" · "{crate::t!("advogado: ", "counsel: ")}{advogados.join(", ")}</span>
                        })}
                    </li>
                }
            }).collect_view()}
        </ul>
        {(!pecas.is_empty()).then(|| view! {
            <details>
                <summary>{crate::tf!("Peças ({})", "Filings ({})", pecas.len())}</summary>
                <ul class="caderno-sai">{pecas.iter().map(|p| peca(ed, aberta, &base, p)).collect_view()}</ul>
            </details>
        })}
    }
}

fn prazos(f: &Value, campo: &str, bloco: Bloco) -> Vec<AnyView> {
    itens(&f[campo])
        .into_iter()
        .map(|v| match serde_json::from_value::<Linha>(v) {
            Ok(l) => linha(l, bloco, None).into_any(),
            // Um prazo nunca some calado.
            Err(_) => view! {
                <li>{crate::t!("Há um item que esta tela não entende: veja no Painel do dia.", "There is an item this screen cannot show: see Today.")}</li>
            }
            .into_any(),
        })
        .collect()
}

fn dito(d: &Value) -> impl IntoView {
    let pagina = d["pagina"]
        .as_u64()
        .map(|p| crate::tf!(", página {}", ", page {}", p));
    view! {
        <li>
            <strong>{txt(&d["pessoa"])}": "{txt(&d["valor"])}</strong>
            " «" {txt(&d["trecho"])} "» "
            <span class="muted">{txt(&d["fonte"])}{pagina}</span>
        </li>
    }
}

fn casos(f: &Value) -> impl IntoView {
    let casos = itens(&f["casos"]);
    let contradicoes: Vec<Value> = casos
        .iter()
        .flat_map(|c| itens(&c["contradicoes"]))
        .collect();
    let refazer: Vec<Value> = casos.iter().flat_map(|c| itens(&c["a_refazer"])).collect();
    let com_erro = f["casos_com_erro"].as_u64().unwrap_or(0);
    view! {
        {(!contradicoes.is_empty()).then(|| view! {
            <h4>{crate::t!("Contradições entre as peças", "Contradictions between filings")}</h4>
            {contradicoes.iter().map(|c| view! {
                <p>{txt(&c["sobre"])}</p>
                <ul class="caderno-sai">{dito(&c["um"])}{dito(&c["outro"])}</ul>
            }).collect_view()}
        })}
        {(!refazer.is_empty()).then(|| view! {
            <h4>{crate::t!("Conclusões para analisar de novo", "Conclusions to review again")}</h4>
            <ul class="caderno-sai">{refazer.iter().map(|r| view! { <li>{txt(r)}</li> }).collect_view()}</ul>
        })}
        {(com_erro > 0).then(|| view! {
            <p class="muted">{crate::tf!("{} arquivos de caso não abriram; pode faltar contradição aqui.", "{} case files did not open; contradictions may be missing.", com_erro)}</p>
        })}
    }
}

fn ficha(ed: Editor, f: Value, sozinha: bool) -> impl IntoView {
    let aberta: Aberta = RwSignal::new(None);
    let processo = txt(&f["processo"]);
    let pagina = f["pagina"].clone();
    let outra_pagina = (!pagina.is_null() && txt(&pagina["id"]) != ed.id()).then(|| {
        let id = txt(&pagina["id"]);
        view! {
            <button class="btn btn-sm" type="button" on:click=move |_| spawn_local(ed.abrir(id.clone()))>
                {crate::t!("Abrir a página", "Open the page")}
            </button>
        }
    });
    let criar = pagina.is_null().then(|| {
        let titulo = processo.clone();
        let criar = move |_| {
            let corpo = json!({"titulo": titulo, "cliente": untrack(|| ed.campo("cliente"))});
            spawn_local(async move {
                let caminho = format!("{BASE}/paginas");
                match http::post_json_detalhado::<_, Value>(&caminho, &corpo).await {
                    Ok(v) => ed.abrir(txt(&v["id"])).await,
                    Err(e) => ed.aviso.set(Some(e)),
                }
            });
        };
        view! {
            <button class="btn btn-sm" type="button" data-teste="ficha-criar-pagina" on:click=criar>
                {crate::t!("Criar página deste processo", "Create a page for this case")}
            </button>
        }
    });
    let conferidos = prazos(&f, "conferidos", Bloco::Conferido);
    let sugeridos = prazos(&f, "sugeridos", Bloco::Sugerido);
    let chegou = prazos(&f, "chegou", Bloco::Chegou);
    let sem_prazo = conferidos.is_empty() && sugeridos.is_empty();
    let falta = itens(&f["falta"]);
    let fases: Vec<&str> = itens(&f["graus"])
        .iter()
        .filter(|g| !g["fase"].is_null())
        .map(|g| nome_da_fase(&txt(&g["fase"]["nome"])))
        .collect();
    let mut resumo = vec![processo.clone(), txt(&f["tribunal"])];
    resumo.extend(fases.first().map(|n| n.to_string()));
    resumo.retain(|r| !r.is_empty());
    let quantos_prazos = conferidos.len() + sugeridos.len();
    if quantos_prazos > 0 {
        resumo.push(crate::tf!("prazos: {}", "deadlines: {}", quantos_prazos));
    }
    view! {
        <details class="caderno-ficha" data-teste="ficha" open=sozinha>
            <summary>{resumo.join(" · ")}</summary>
            {(f["pelo_nome"] == true).then(|| view! {
                <p class="painel-dia__selo">{crate::t!("Achado pelo nome da parte. Confira se é a mesma pessoa.", "Found by the party's name. Check that it is the same person.")}</p>
            })}
            {(f["ignorado"] == true).then(|| view! {
                <p class="muted">{crate::t!("Você pediu para o Painel do dia não avisar quando este processo ficar parado.", "You asked Today not to warn when this case stalls.")}</p>
            })}
            {outra_pagina} {criar}
            {(!falta.is_empty()).then(|| view! {
                <h4>{crate::t!("O que falta", "What is missing")}</h4>
                <ul data-teste="ficha-falta">{falta.iter().map(|x| view! { <li>{o_que_falta(x)}</li> }).collect_view()}</ul>
            })}
            <h4>{crate::t!("Próximos prazos", "Next deadlines")}</h4>
            {sem_prazo.then(|| view! {
                <p class="muted">{crate::t!("O zylos não conhece prazo aberto neste processo. Confira no tribunal.", "zylos knows of no open deadline in this case. Check with the court.")}</p>
            })}
            <ul class="painel-dia__lista" data-teste="ficha-prazos">{conferidos}{sugeridos}</ul>
            {(!chegou.is_empty()).then(|| view! {
                <h4>{crate::t!("Publicações novas", "New notices")}</h4>
                <ul class="painel-dia__lista">{chegou}</ul>
            })}
            {f["parado"].as_str().map(|p| view! { <p>{crate::t!("Parado: ", "Stalled: ")}{p.to_string()}</p> })}
            {itens(&f["graus"]).iter().map(|g| grau(ed, aberta, &processo, g)).collect_view()}
            {casos(&f)}
            {(f["leitura"] == "lido").then(|| view! { <MapaDosAutos ed processo /> })}
        </details>
    }
}

fn conversa(c: &Value) -> impl IntoView {
    let (destino, id) = match c["projeto"].as_str() {
        Some(p) => {
            let n = c["conversa"].as_u64().map(|n| n.to_string());
            let n = n.unwrap_or_default();
            ("projeto", format!("{p}/{n}/{}", txt(&c["mensagem"])))
        }
        None => ("sessao", txt(&c["thread"])),
    };
    view! {
        <li>
            {data_hora(&txt(&c["em"]))} " · " <strong>{txt(&c["titulo"])}</strong> " "
            <button class="btn btn-sm" type="button" on:click=move |_| crate::nativo::pedir_abertura(destino, &id)>
                {crate::t!("Abrir a conversa", "Open the conversation")}
            </button>
        </li>
    }
}

/// `pedido`: o que vem depois do `?` em `/cerebro/ficha`; `muda_com`: refaz a ficha quando muda.
/// Sem processo nem cliente, não mostra nada.
#[component]
pub fn Ficha(
    ed: Editor,
    #[prop(into)] pedido: Signal<String>,
    #[prop(into, default = Signal::stored(String::new()))] muda_com: Signal<String>,
) -> impl IntoView {
    let dados = RwSignal::new(None::<Value>);
    let falha = RwSignal::new(None::<String>);
    Effect::new(move |_| {
        let p = pedido.get();
        // `with`, e não `track`: um Memo que ninguém leu avisa na primeira gravação à toa.
        muda_com.with(|_| ());
        dados.set(None);
        falha.set(None);
        spawn_local(async move {
            let r = http::get_json_detalhado::<Value>(&format!("{BASE}/ficha?{p}")).await;
            // Outra nota foi aberta enquanto a resposta vinha, ou a tela fechou.
            if pedido.try_get_untracked() != Some(p) {
                return;
            }
            match r {
                Ok(v) => dados.set(Some(v)),
                Err(e) => falha.set(Some(e)),
            }
        });
    });
    move || {
        if let Some(e) = falha.get() {
            return view! { <p class="muted" data-teste="ficha-falha">{e}</p> }.into_any();
        }
        let Some(v) = dados.get() else {
            return ().into_any();
        };
        let (fichas, outros) = (itens(&v["fichas"]), itens(&v["outros"]));
        let conversas = itens(&v["conversas"]);
        if fichas.is_empty() && conversas.is_empty() && v["cliente"].is_null() {
            return ().into_any();
        }
        let sozinha = fichas.len() == 1;
        let titulo = match v["cliente"].as_str() {
            Some(c) => crate::tf!("Processos de {}", "Cases of {}", c),
            None => crate::t!("Ficha do processo", "Case file").into(),
        };
        let nenhum = fichas.is_empty();
        view! {
            <section class="caderno-fichas" data-teste="fichas">
                <h3>{titulo}</h3>
                {nenhum.then(|| view! {
                    <p class="muted">{crate::t!("Nenhum processo ainda. Crie uma nota deste cliente com o número do processo no título.", "No cases yet. Create a note for this client with the case number in the title.")}</p>
                })}
                {fichas.into_iter().map(|f| ficha(ed, f, sozinha)).collect_view()}
                {(!outros.is_empty()).then(|| view! {
                    <p class="muted">{crate::t!("Há mais processos: ", "More cases: ")}{outros.iter().map(txt).collect::<Vec<_>>().join(", ")}</p>
                })}
                {(!conversas.is_empty()).then(|| view! {
                    <details>
                        <summary>{crate::tf!("Conversas em que aparece ({})", "Conversations that mention it ({})", conversas.len())}</summary>
                        <ul class="caderno-sai" data-teste="ficha-conversas">{conversas.iter().map(conversa).collect_view()}</ul>
                    </details>
                })}
            </section>
        }
        .into_any()
    }
}

/// A lista dos processos que o zylos conhece. `escolher` recebe o número do que não tem página.
#[component]
pub fn Processos(ed: Editor, escolher: Callback<String>) -> impl IntoView {
    let lista = RwSignal::new(None::<Vec<Value>>);
    let busca = RwSignal::new(String::new());
    spawn_local(async move {
        match http::get_json_detalhado::<Value>(&format!("{BASE}/processos")).await {
            Ok(v) => {
                let _ = lista.try_set(Some(itens(&v["processos"])));
            }
            Err(e) => ed.aviso.set(Some(e)),
        }
    });
    let achados = move || {
        let busca = busca.get().to_lowercase();
        let digitos: String = busca.chars().filter(char::is_ascii_digit).collect();
        let casa = |p: &Value| {
            let numero = txt(&p["processo"]);
            let nomes: Vec<String> = itens(&p["partes"]).iter().map(txt).collect();
            let so_digitos: String = numero.chars().filter(char::is_ascii_digit).collect();
            let texto = format!(
                "{numero} {} {}",
                nomes.join(" "),
                txt(&p["pagina"]["titulo"])
            );
            texto.to_lowercase().contains(busca.trim())
                || (digitos.len() > 3 && so_digitos.contains(&digitos))
        };
        let todos = lista.get().unwrap_or_default();
        todos.into_iter().filter(casa).collect::<Vec<_>>()
    };
    view! {
        <input class="input" type="search" data-teste="processos-busca"
            placeholder={crate::t!("Número ou nome da parte", "Case number or party")}
            aria-label={crate::t!("Procurar processo", "Search cases")}
            prop:value=move || busca.get() on:input=move |ev| busca.set(event_target_value(&ev)) />
        {move || (lista.with(|l| l.as_ref().is_some_and(Vec::is_empty))).then(|| view! {
            <p class="muted">{crate::t!("O zylos ainda não conhece nenhum processo. Eles aparecem aqui depois que um bot lê o PJe ou que o Painel do dia consulta o Diário.", "zylos knows no cases yet. They show up here after a bot reads PJe or Today checks the gazette.")}</p>
        })}
        {move || achados().into_iter().map(|p| {
            let numero = txt(&p["processo"]);
            let pagina = p["pagina"]["id"].as_str().map(str::to_string);
            let partes: Vec<String> = itens(&p["partes"]).iter().map(txt).collect();
            let rotulo = numero.clone();
            let abrir = move |_| match &pagina {
                Some(id) => spawn_local(ed.abrir(id.clone())),
                None => escolher.run(numero.clone()),
            };
            view! {
                <button class="run-item" data-teste="processo-item" on:click=abrir>
                    <strong>{rotulo}</strong>
                    <span class="muted">
                        {txt(&p["tribunal"])}{(p["baixado"] == true).then(|| crate::t!(" · baixado", " · closed"))}
                    </span>
                    <span class="run-task">{partes.join(" × ")}</span>
                </button>
            }
        }).collect_view()}
    }
}
