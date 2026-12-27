//! A revisão de saúde das páginas (F89.9): o que ela não resolveu sozinha espera a pessoa aqui.

use leptos::prelude::*;
use serde_json::{json, Value};
use wasm_bindgen_futures::spawn_local;

use super::caderno_panel::{data_hora, itens, txt, Editor, BASE};
use crate::gateway_http as http;

/// O que uma mudança feita pela revisão consertou, em uma frase.
pub fn frase_do_conserto(mudanca: &Value) -> String {
    if mudanca["apagou"] == true {
        return crate::t!(
            "Página vazia: foi para a lixeira",
            "Empty page: moved to the trash"
        )
        .into();
    }
    let mut partes: Vec<&str> = Vec::new();
    for c in itens(&mudanca["consertos"]) {
        let parte = match c["conserto"]["faz"].as_str().unwrap_or_default() {
            "trocar_ligacao" => crate::t!("ligação que não abria", "link that did not open"),
            "tirar_copias" => crate::t!("fato repetido", "repeated fact"),
            "veja_tambem" => crate::t!("ligação nova", "new link"),
            _ => crate::t!("fato retirado", "fact removed"),
        };
        if !partes.contains(&parte) {
            partes.push(parte);
        }
    }
    crate::tf!(
        "Conserto da revisão: {}",
        "Fixed by the review: {}",
        partes.join(", ")
    )
}

/// O defeito em palavras, e o nome do botão que o conserta.
fn explicar(a: &Value) -> (String, Option<String>) {
    let detalhe = txt(&a["detalhe"]);
    let outra = txt(&a["outra"][1]);
    let faz = a["conserto"]["faz"].as_str().unwrap_or_default();
    let tirar = || (!faz.is_empty()).then(|| crate::t!("Tirar o fato", "Remove the fact").into());
    match a["especie"].as_str().unwrap_or_default() {
        "ligacao_quebrada" => (
            crate::tf!(
                "A ligação “{}” não leva a página nenhuma.",
                "The link “{}” leads to no page.",
                detalhe
            ),
            (!faz.is_empty()).then(|| crate::tf!("Ligar com {}", "Link to {}", outra)),
        ),
        "pagina_solta" if faz == "para_lixeira" => (
            crate::t!("Esta página está vazia.", "This page is empty.").into(),
            Some(crate::t!("Mandar para a lixeira", "Move to the trash").into()),
        ),
        "pagina_solta" if !faz.is_empty() => (
            crate::tf!(
                "Nenhuma página liga com esta, mas {} fala dela.",
                "No page links to this one, but {} mentions it.",
                outra
            ),
            Some(crate::tf!("Ligar com {}", "Link to {}", outra)),
        ),
        "pagina_solta" => (
            crate::t!(
                "Nenhuma página liga com esta.",
                "No page links to this one."
            )
            .into(),
            None,
        ),
        "repetida" => (
            crate::tf!(
                "Parece a mesma que {}. Se for, abra e use “Juntar com outra página”.",
                "Looks the same as {}. If so, open it and use “Merge with another page”.",
                outra
            ),
            None,
        ),
        "origem_sumiu" => (
            crate::tf!(
                "O original deste fato foi apagado: “{}”",
                "The source of this fact was deleted: “{}”",
                detalhe
            ),
            tirar(),
        ),
        "origem_mudou" => (
            crate::tf!(
                "O original mudou e não diz mais isto com estas palavras: “{}”",
                "The source changed and no longer says this in these words: “{}”",
                detalhe
            ),
            tirar(),
        ),
        "contradicao" => (
            crate::tf!(
                "Dois fatos que não combinam. Um diz: “{}” O outro diz: “{}”",
                "Two facts that do not match. One says: “{}” The other says: “{}”",
                detalhe,
                txt(&a["agora"]["texto"])
            ),
            (!faz.is_empty())
                .then(|| crate::t!("Ficar com o mais novo", "Keep the newer one").into()),
        ),
        _ => (
            crate::tf!(
                "O prazo deste fato já passou: “{}”",
                "The deadline in this fact has passed: “{}”",
                detalhe
            ),
            tirar(),
        ),
    }
}

/// A última revisão e as dúvidas dela. `ao_mudar`: um conserto entrou na lista de mudanças.
#[component]
pub fn RevisaoDeSaude(ed: Editor, ao_mudar: Callback<()>) -> impl IntoView {
    let laudo = RwSignal::new(None::<Value>);
    let ocupado = RwSignal::new(false);
    let carregar = move || async move {
        match http::get_json_detalhado::<Value>(&format!("{BASE}/saude")).await {
            Ok(v) => drop(laudo.try_set(Some(v))),
            Err(e) => ed.aviso.set(Some(e)),
        }
    };
    spawn_local(carregar());
    let mandar = move |caminho: String, pagina: String| {
        ocupado.set(true);
        spawn_local(async move {
            let caminho = format!("{BASE}/saude/{caminho}");
            let r = http::post_json_detalhado::<_, Value>(&caminho, &json!({})).await;
            if ocupado.try_set(false).is_some() {
                return;
            }
            if let Err(e) = r {
                ed.aviso.set(Some(e));
            } else if !pagina.is_empty() && ed.id() == pagina {
                ed.reler(pagina).await;
            }
            carregar().await;
            ao_mudar.run(());
        });
    };

    let duvida = move |a: Value| {
        let (frase, conserto) = explicar(&a);
        let (chave, pagina, titulo) = (txt(&a["chave"]), txt(&a["pagina"]), txt(&a["titulo"]));
        let (abrir, certo) = (pagina.clone(), format!("{chave}/certo"));
        let rotulo = crate::tf!("{}: está certo assim", "{}: it is fine as it is", titulo);
        view! {
            <div class="caderno-duvida" data-teste="cerebro-duvida">
                <button class="btn btn-sm" on:click=move |_| spawn_local(ed.abrir(abrir.clone()))>{titulo.clone()}</button>
                <p>{frase}</p>
                <div class="caderno-botoes">
                    {conserto.map(|nome| {
                        let rotulo = format!("{titulo}: {nome}");
                        let resolver = format!("{chave}/resolver");
                        view! {
                            <button class="btn btn-sm btn-primary" aria-label=rotulo disabled=move || ocupado.get()
                                on:click=move |_| mandar(resolver.clone(), pagina.clone())>{nome}</button>
                        }
                    })}
                    <button class="btn btn-sm" aria-label=rotulo disabled=move || ocupado.get()
                        on:click=move |_| mandar(certo.clone(), String::new())>
                        {crate::t!("Está certo assim", "It is fine as it is")}
                    </button>
                </div>
            </div>
        }
    };

    view! {
        <h3>{crate::t!("Revisão da semana", "Weekly review")}</h3>
        <p class="muted">{crate::t!(
            "Uma vez por semana o zylos procura ligações que não abrem, páginas repetidas, originais apagados e prazos que passaram. O que é certo ele conserta, e aparece em cima com “Desfazer”. Suas notas ele nunca muda sozinho.",
            "Once a week zylos looks for links that do not open, repeated pages, deleted sources and passed deadlines. It fixes what is certain, listed above with “Undo”. It never changes your notes by itself."
        )}</p>
        <div data-teste="cerebro-saude">
            {move || laudo.get().map(|l| {
                let duvidas = itens(&l["duvidas"]);
                let mais = l["mais"].as_u64().unwrap_or(0);
                let quando = l["quando"].as_str().map(data_hora);
                view! {
                    <p class="muted">{match quando {
                        None => crate::t!("Ainda não houve nenhuma revisão.", "No review yet.").to_string(),
                        Some(q) if duvidas.is_empty() => crate::tf!("Última revisão: {}. Nada espera você.", "Last review: {}. Nothing is waiting for you.", q),
                        Some(q) => crate::tf!("Última revisão: {}. Falta você dizer:", "Last review: {}. Your call on these:", q),
                    }}</p>
                    {duvidas.into_iter().map(duvida).collect_view()}
                    {(mais > 0).then(|| view! {
                        <p class="muted">{crate::tf!("E mais {}, que aparecem quando estas saírem.", "And {} more, shown as these are cleared.", mais)}</p>
                    })}
                }
            })}
            <button class="btn btn-sm" disabled=move || ocupado.get() on:click=move |_| mandar("revisar".into(), String::new())>
                {crate::t!("Revisar agora", "Review now")}
            </button>
        </div>
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cada_defeito_tem_frase_e_so_tem_botao_se_houver_conserto() {
        for (especie, faz, pedaco, botao) in [
            ("ligacao_quebrada", None, "“X”", false),
            ("ligacao_quebrada", Some("trocar_ligacao"), "“X”", true),
            ("pagina_solta", None, "Nenhuma", false),
            ("pagina_solta", Some("veja_tambem"), "Outra fala", true),
            ("pagina_solta", Some("para_lixeira"), "vazia", true),
            ("repetida", None, "Outra", false),
            ("origem_sumiu", Some("tirar_fato"), "apagado", true),
            ("origem_mudou", Some("tirar_fato"), "mudou", true),
            ("fato_vencido", Some("tirar_fato"), "prazo", true),
            ("contradicao", None, "Novo", false),
        ] {
            let a = json!({
                "especie": especie, "detalhe": "X", "outra": ["id", "Outra"],
                "agora": {"texto": "Novo"}, "conserto": faz.map(|f| json!({"faz": f})),
            });
            let (frase, nome) = explicar(&a);
            assert!(frase.contains(pedaco), "{especie}: {frase}");
            assert_eq!(nome.is_some(), botao, "{especie}");
        }
    }

    #[test]
    fn a_mudanca_diz_o_que_foi_consertado() {
        let c = |faz: &str| json!({"conserto": {"faz": faz}});
        let m = json!({"consertos": [c("trocar_ligacao"), c("trocar_ligacao"), c("tirar_fato")]});
        assert_eq!(
            frase_do_conserto(&m),
            "Conserto da revisão: ligação que não abria, fato retirado"
        );
        assert!(frase_do_conserto(&json!({"apagou": true})).contains("lixeira"));
    }
}
