//! Levar o caderno embora, trazer de volta e esquecer um nome de verdade (F89.11).

use leptos::ev::{Event, SubmitEvent};
use leptos::prelude::*;
use serde_json::{json, Value};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

use super::caderno_panel::{itens, txt, Editor, BASE};
use crate::gateway_http as http;

fn erro_ao_baixar(status: u16, _: &str) -> String {
    crate::tf!(
        "Não deu para montar o arquivo (erro {}).",
        "Could not build the file (error {}).",
        status
    )
}

/// `Alfa Ltda, João Alfa` → os dois nomes.
fn nomes_de(texto: &str) -> Vec<String> {
    let nomes = texto.split([',', ';', '\n']).map(str::trim);
    nomes
        .filter(|n| !n.is_empty())
        .map(str::to_string)
        .collect()
}

/// Onde está cada item da prévia, na ordem em que aparecem.
fn lugares() -> [(&'static str, &'static str); 7] {
    [
        ("pagina", crate::t!("Páginas", "Pages")),
        ("recado", crate::t!("Caixa de entrada", "Inbox")),
        (
            "documento",
            crate::t!(
                "Documentos (só a cópia usada na busca)",
                "Documents (only the copy used for search)"
            ),
        ),
        (
            "lembranca",
            crate::t!("Lembranças dos bots", "Bot memories"),
        ),
        (
            "projeto",
            crate::t!("Memória dos projetos", "Project memory"),
        ),
        ("conversa", crate::t!("Conversas", "Conversations")),
        (
            "aprendido",
            crate::t!("O que os bots aprenderam", "What the bots learned"),
        ),
    ]
}

/// O que sai além dos itens que a pessoa pode desmarcar.
fn tambem_sai(previa: &Value) -> Option<String> {
    let mut partes = Vec::new();
    let mut contar = |n: usize, um: &str, varios: &str| {
        if n > 0 {
            partes.push(format!("{n} {}", if n == 1 { um } else { varios }));
        }
    };
    contar(
        previa["antigos"].as_u64().unwrap_or(0) as usize,
        crate::t!(
            "texto antigo ou da lixeira",
            "old text or page in the trash"
        ),
        crate::t!(
            "textos antigos ou da lixeira",
            "old texts or pages in the trash"
        ),
    );
    contar(
        itens(&previa["anexos"]).len(),
        crate::t!("arquivo anexado", "attached file"),
        crate::t!("arquivos anexados", "attached files"),
    );
    contar(
        previa["execucoes"].as_u64().unwrap_or(0) as usize,
        crate::t!("trabalho no histórico dos bots", "job in the bots' history"),
        crate::t!(
            "trabalhos no histórico dos bots",
            "jobs in the bots' history"
        ),
    );
    (!partes.is_empty()).then(|| {
        crate::tf!(
            "Também sai o nome de: {}.",
            "The name also leaves: {}.",
            partes.join(", ")
        )
    })
}

/// O que ainda tem o nome depois de esquecer, em frases.
fn o_que_ficou(r: &Value) -> Vec<String> {
    let ficou = itens(&r["ficou"]);
    let do_tipo = |tipo: &str| -> Vec<String> {
        let deste = ficou.iter().filter(|f| f["tipo"] == tipo);
        deste.map(|f| txt(&f["arquivo"])).collect()
    };
    let nao_olhou = |pasta: &str| itens(&r["nao_olhadas"]).iter().any(|p| p == pasta);
    let mut frases = Vec::new();
    if !do_tipo("assinado").is_empty() {
        frases.push(
            crate::t!(
                "O livro de provas do que os bots fizeram ainda cita o nome. Ele é assinado, e mudar uma linha estragaria a prova das outras.",
                "The ledger that proves what the bots did still has the name. It is signed, and changing one line would break the proof of the others."
            )
            .into(),
        );
    }
    let outros: Vec<String> = ["caderno", "projeto", "outro"]
        .into_iter()
        .flat_map(do_tipo)
        .collect();
    if !outros.is_empty() {
        frases.push(crate::tf!(
            "O nome ainda aparece nestes arquivos do zylos: {}.",
            "The name is still in these zylos files: {}.",
            outros.join(", ")
        ));
    }
    if nao_olhou("backups") {
        frases.push(
            crate::t!(
                "As cópias de segurança feitas antes de hoje ainda têm o nome. Apague as antigas se quiser que ele suma também delas.",
                "Backups made before today still have the name. Delete the old ones if you want it gone from them too."
            )
            .into(),
        );
    }
    if nao_olhou("espacos") {
        frases.push(
            crate::t!(
                "As pastas de trabalho dos bots não foram olhadas.",
                "The bots' working folders were not checked."
            )
            .into(),
        );
    }
    frases
}

#[component]
pub fn GuardarEEsquecer(ed: Editor, ao_mudar: Callback<()>) -> impl IntoView {
    let ocupado = RwSignal::new(false);
    let escolher = NodeRef::<leptos::html::Input>::new();
    let exportar = move |_| {
        ocupado.set(true);
        spawn_local(async move {
            let r = match http::api_url(&format!("{BASE}/exportar")) {
                Ok(u) => http::baixar(&u, "caderno.zip", "", erro_ao_baixar).await,
                Err(e) => Err(e),
            };
            let _ = ocupado.try_set(false);
            if let Err(e) = r {
                ed.aviso.set(Some(e));
            }
        });
    };
    let importar = move |ev: Event| {
        let Some(campo) = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
        else {
            return;
        };
        let Some(arquivo) = campo.files().and_then(|f| f.get(0)) else {
            return;
        };
        campo.set_value("");
        ocupado.set(true);
        spawn_local(async move {
            let r = http::post_arquivo::<Value>(&format!("{BASE}/importar"), &arquivo).await;
            let _ = ocupado.try_set(false);
            ed.aviso.set(Some(match r {
                Ok(v) => crate::tf!(
                    "Arquivos novos: {}. Já estavam aqui iguais: {}. Entraram ao lado dos seus, com “(importada)” no nome: {}.",
                    "New files: {}. Already here, unchanged: {}. Came in next to yours, with “(importada)” in the name: {}.",
                    v["novos"],
                    v["iguais"],
                    itens(&v["ao_lado"]).len()
                ),
                Err(e) => e,
            }));
            ao_mudar.run(());
        });
    };

    view! {
        <h3>{crate::t!("Levar embora", "Take it with you")}</h3>
        <p class="muted">{crate::t!(
            "Baixa todas as páginas e os arquivos anexados numa pasta comum, que abre em qualquer computador. Os textos anteriores e a lixeira não vão.",
            "Downloads every page and attached file as a plain folder that opens on any computer. Earlier texts and the trash are not included."
        )}</p>
        <div class="caderno-botoes">
            <button class="btn btn-sm" data-teste="cerebro-exportar" disabled=move || ocupado.get() on:click=exportar>
                {crate::t!("Baixar tudo", "Download everything")}
            </button>
            <button class="btn btn-sm" disabled=move || ocupado.get()
                on:click=move |_| if let Some(e) = escolher.get_untracked() { e.click() }>
                {crate::t!("Trazer de volta", "Bring it back")}
            </button>
            <input type="file" accept=".zip" hidden node_ref=escolher data-teste="cerebro-importar"
                aria-label={crate::t!("Arquivo baixado do caderno", "File downloaded from the notebook")} on:change=importar />
        </div>
        <Esquecer ed ao_mudar />
    }
}

#[component]
fn Esquecer(ed: Editor, ao_mudar: Callback<()>) -> impl IntoView {
    let nome = RwSignal::new(String::new());
    let ocupado = RwSignal::new(false);
    // Os nomes vão junto: o botão vale para o que a prévia mostrou, não para o campo.
    let previa = RwSignal::new(None::<(Vec<String>, Value)>);
    let manter = RwSignal::new(std::collections::BTreeSet::<String>::new());
    let confirmado = RwSignal::new(false);
    let resultado = RwSignal::new(None::<Vec<String>>);

    let ver = move |ev: SubmitEvent| {
        ev.prevent_default();
        let nomes = nomes_de(&nome.get_untracked());
        if nomes.is_empty() {
            return;
        }
        ocupado.set(true);
        previa.set(None);
        resultado.set(None);
        spawn_local(async move {
            let caminho = format!("{BASE}/esquecer/previa");
            let r =
                http::post_json_detalhado::<_, Value>(&caminho, &json!({ "nomes": nomes })).await;
            if ocupado.try_set(false).is_some() {
                return;
            }
            manter.update(|m| m.clear());
            confirmado.set(false);
            match r {
                Ok(v) => previa.set(Some((nomes, v))),
                Err(e) => ed.aviso.set(Some(e)),
            }
        });
    };
    let esquecer = move |_| {
        let Some((nomes, _)) = previa.get_untracked() else {
            return;
        };
        let pedido = json!({
            "nomes": nomes, "manter": manter.get_untracked(), "confirmo": confirmado.get_untracked(),
        });
        ocupado.set(true);
        spawn_local(async move {
            // A nota aberta grava antes; depois, o texto dela na tela seria o antigo.
            ed.fechar().await;
            let caminho = format!("{BASE}/esquecer");
            let r = http::post_json_detalhado::<_, Value>(&caminho, &pedido).await;
            if ocupado.try_set(false).is_some() {
                return;
            }
            match r {
                Ok(v) => {
                    previa.set(None);
                    nome.set(String::new());
                    resultado.set(Some(o_que_ficou(&v)));
                }
                Err(e) => ed.aviso.set(Some(e)),
            }
            ao_mudar.run(());
        });
    };

    let item = move |i: Value| {
        let chave = txt(&i["chave"]);
        let (marcada, muda) = (chave.clone(), chave);
        let inteiro = i["inteiro"] == true;
        view! {
            <li>
                <label>
                    <input type="checkbox" prop:checked=move || !manter.with(|m| m.contains(&marcada))
                        on:change=move |ev| manter.update(|m| {
                            if event_target_checked(&ev) { m.remove(&muda); } else { m.insert(muda.clone()); }
                        }) />
                    " " {txt(&i["titulo"])}
                    {(!inteiro).then(|| crate::t!(" (só estas frases)", " (only these sentences)"))}
                </label>
                {itens(&i["frases"]).iter().map(|f| view! { <p class="muted">"“" {txt(f)} "”"</p> }).collect_view()}
            </li>
        }
    };

    view! {
        <h3>{crate::t!("Esquecer um cliente ou uma pessoa", "Forget a client or a person")}</h3>
        <p class="muted">{crate::t!(
            "O zylos mostra primeiro tudo o que vai sair. Apagar por aqui não tem “Desfazer”. O arquivo original que você guarda no computador não é tocado.",
            "zylos first shows everything that will go. There is no “Undo” for this. The original file you keep on your computer is not touched."
        )}</p>
        <form class="caderno-busca" on:submit=ver>
            <label class="muted">{crate::t!("Nome (se houver mais de um, separe com vírgula)", "Name (separate with commas if there is more than one)")}
                <input class="input" data-teste="cerebro-esquecer-nome" autocomplete="off" prop:value=move || nome.get()
                    on:input=move |ev| nome.set(event_target_value(&ev)) />
            </label>
            <button class="btn btn-sm" type="submit" data-teste="cerebro-esquecer-ver" disabled=move || ocupado.get()>
                {crate::t!("Ver o que sai", "See what goes")}
            </button>
        </form>
        <div role="status" data-teste="cerebro-esquecido">
            {move || ocupado.get().then(|| view! { <p class="muted">{crate::t!("Procurando em tudo…", "Looking everywhere…")}</p> })}
            {move || resultado.get().map(|frases| view! {
                <p>{crate::t!("Pronto, esquecido.", "Done, forgotten.")}</p>
                {frases.into_iter().map(|f| view! { <p class="caderno-ficou">{f}</p> }).collect_view()}
            })}
        </div>
        {move || previa.get().map(|(nomes, v)| {
            let todos = itens(&v["itens"]);
            let tambem = tambem_sai(&v);
            if todos.is_empty() && tambem.is_none() {
                return view! {
                    <p>{crate::tf!("Não achei “{}” em lugar nenhum.", "“{}” was not found anywhere.", nomes.join(", "))}</p>
                }.into_any();
            }
            view! {
                <div data-teste="cerebro-esquecer-previa">
                    {lugares().map(|(tipo, rotulo)| {
                        let deste: Vec<Value> = todos.iter()
                            .filter(|i| i["chave"].as_str().and_then(|c| c.split_once('/')).is_some_and(|(t, _)| t == tipo))
                            .cloned().collect();
                        (!deste.is_empty()).then(|| view! {
                            <h4>{rotulo}</h4>
                            <ul class="caderno-sai">{deste.into_iter().map(item).collect_view()}</ul>
                        })
                    }).into_iter().collect_view()}
                    {tambem.map(|t| view! { <p>{t}</p> })}
                    <label>
                        <input type="checkbox" data-teste="cerebro-esquecer-confirmo" prop:checked=move || confirmado.get()
                            on:change=move |ev| confirmado.set(event_target_checked(&ev)) />
                        " " {crate::t!("Entendi que isto não tem volta.", "I understand this cannot be undone.")}
                    </label>
                    <div class="caderno-botoes">
                        <button class="btn btn-sm btn-danger" data-teste="cerebro-esquecer" on:click=esquecer
                            disabled=move || ocupado.get() || !confirmado.get()>
                            {crate::tf!("Esquecer {}", "Forget {}", nomes.join(", "))}
                        </button>
                        <button class="btn btn-sm" on:click=move |_| previa.set(None)>{crate::t!("Cancelar", "Cancel")}</button>
                    </div>
                </div>
            }.into_any()
        })}
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn separa_os_nomes() {
        assert_eq!(nomes_de(" Alfa Ltda, João ;\n,"), ["Alfa Ltda", "João"]);
        assert!(nomes_de(" , ").is_empty());
    }

    #[test]
    fn diz_o_que_mais_sai() {
        let v = json!({"antigos": 1, "anexos": ["a", "b"], "execucoes": 0});
        assert_eq!(
            tambem_sai(&v).unwrap(),
            "Também sai o nome de: 1 texto antigo ou da lixeira, 2 arquivos anexados."
        );
        assert_eq!(
            tambem_sai(&json!({"antigos": 0, "anexos": [], "execucoes": 0})),
            None
        );
    }

    #[test]
    fn diz_o_que_ficou() {
        assert!(o_que_ficou(&json!({"ficou": [], "nao_olhadas": []})).is_empty());
        let r = json!({
            "ficou": [
                {"arquivo": "evidencias.db", "tipo": "assinado"},
                {"arquivo": "metas.db", "tipo": "outro"},
                {"arquivo": "empresas/a/chat.jsonl", "tipo": "projeto"},
            ],
            "nao_olhadas": ["backups"],
        });
        let frases = o_que_ficou(&r);
        assert_eq!(frases.len(), 3);
        assert!(frases[1].contains("empresas/a/chat.jsonl, metas.db"));
        assert!(!frases[1].contains("evidencias"));
        assert!(frases[2].contains("cópias de segurança"));
    }
}
