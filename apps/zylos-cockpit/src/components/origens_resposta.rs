//! F89.5: "De onde veio" embaixo da resposta. O agente entrega o texto com `[1]`, `[2]` e a lista
//! das origens no fim (`zylos_agente::origens`); aqui a lista vira itens que abrem o trecho, e o
//! número no texto leva ao item.

use leptos::prelude::*;
use wasm_bindgen::JsCast;

/// O mesmo título que `zylos_agente::origens::TITULO`.
const TITULO: &str = "\n\nDe onde veio:\n";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Origem {
    pub n: usize,
    /// Título, lugar e data.
    pub onde: String,
    pub trecho: String,
}

fn item(linha: &str) -> Option<Origem> {
    let (n, resto) = linha.strip_prefix("- [")?.split_once("] ")?;
    let (onde, trecho) = resto.split_once(": “")?;
    Some(Origem {
        n: n.parse().ok()?,
        onde: onde.to_string(),
        trecho: trecho.strip_suffix('”')?.to_string(),
    })
}

/// Separa a lista das origens do texto. Lista que não está no formato fica no texto, como veio.
pub fn separar(conteudo: &str) -> (String, Vec<Origem>) {
    let inteiro = || (conteudo.to_string(), Vec::new());
    let Some((texto, lista)) = conteudo.rsplit_once(TITULO) else {
        return inteiro();
    };
    let lista = lista.trim_start_matches('\n');
    // O que vem depois da lista (selo, fontes de documentos) volta para o texto.
    let (lista, depois) = lista.split_once("\n\n").unwrap_or((lista, ""));
    let Some(itens) = lista.lines().map(item).collect::<Option<Vec<_>>>() else {
        return inteiro();
    };
    if itens.is_empty() {
        return inteiro();
    }
    let texto = if depois.is_empty() {
        texto.to_string()
    } else {
        format!("{texto}\n\n{depois}")
    };
    (texto, itens)
}

fn ancora(resposta: usize, n: usize) -> String {
    format!("origem-{resposta}-{n}")
}

/// Os `[n]` das origens viram ligações para os itens; o resto do Markdown não muda.
pub fn ligar(texto: &str, origens: &[Origem], resposta: usize) -> String {
    let mut codigo = false;
    let mut s = String::with_capacity(texto.len());
    for linha in texto.split_inclusive('\n') {
        if linha.trim_start().starts_with("```") {
            codigo = !codigo;
        }
        let mut linha = linha.to_string();
        if !codigo {
            for o in origens {
                let destino = format!("[\\[{}\\]](#{})", o.n, ancora(resposta, o.n));
                linha = linha.replace(&format!("[{}]", o.n), &destino);
            }
        }
        s.push_str(&linha);
    }
    s
}

/// O texto que ainda está chegando, sem as marcas que o modelo escreve (`[c-1a2b3c]`).
pub fn sem_marcas(texto: &str) -> String {
    let mut s = String::with_capacity(texto.len());
    let mut resto = texto;
    while let Some(i) = resto.find("[c-") {
        s.push_str(resto[..i].trim_end_matches(' '));
        let depois = &resto[i..];
        match depois.find(']') {
            Some(f) if f <= 80 => resto = &depois[f + 1..],
            // A marca ainda não chegou inteira.
            None if depois.len() <= 80 => return s,
            _ => {
                s.push_str(&resto[resto[..i].trim_end_matches(' ').len()..i + 3]);
                resto = &depois[3..];
            }
        }
    }
    s.push_str(resto);
    s
}

/// Clique num `[n]` do texto: abre o item, em vez de trocar o endereço da tela.
pub fn ao_clicar(ev: &web_sys::MouseEvent) {
    let destino = ev
        .target()
        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        .and_then(|e| e.closest("a[href^='#origem-']").ok().flatten())
        .and_then(|a| a.get_attribute("href"));
    let Some(id) = destino else { return };
    ev.prevent_default();
    let item = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id(id.trim_start_matches('#')));
    if let Some(item) = item {
        let _ = item.set_attribute("open", "");
        if let Ok(Some(resumo)) = item.query_selector("summary") {
            if let Ok(resumo) = resumo.dyn_into::<web_sys::HtmlElement>() {
                let _ = resumo.focus();
            }
        }
    }
}

#[component]
pub fn OrigensDaResposta(origens: Vec<Origem>, resposta: usize) -> impl IntoView {
    (!origens.is_empty()).then(|| {
        let itens = origens
            .into_iter()
            .map(|o| {
                view! {
                    <li>
                        <details class="source-item" id=ancora(resposta, o.n)>
                            <summary>{format!("[{}] {}", o.n, o.onde)}</summary>
                            <blockquote class="source-excerpt">{o.trecho}</blockquote>
                        </details>
                    </li>
                }
            })
            .collect_view();
        view! {
            <div class="agent-sources" data-teste="origens" role="group" aria-label={crate::t!("De onde veio a resposta", "Where the answer came from")}>
                <p><strong>{crate::t!("De onde veio", "Where it came from")}</strong></p>
                <ul class="origens-lista">{itens}</ul>
            </div>
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const RESPOSTA: &str = "Ficou em 5% [1], e antes era 7% [2].\n\n⚠️ Aviso: confira 9: não aparece no trecho citado.\n\nDe onde veio:\n\n- [1] Aluguel · caderno · 10/03/2026: “O reajuste: “5%””\n- [2] contrato.pdf · documentos: “Reajuste de 7%.”";

    #[test]
    fn separa_a_lista_do_texto() {
        let (texto, o) = separar(RESPOSTA);
        assert!(texto.ends_with("no trecho citado."), "{texto}");
        assert_eq!(o.len(), 2);
        assert_eq!(o[0].onde, "Aluguel · caderno · 10/03/2026");
        assert_eq!(o[0].trecho, "O reajuste: “5%”");
        assert_eq!((o[1].n, o[1].trecho.as_str()), (2, "Reajuste de 7%."));
        let (texto, o) = separar(&format!("{RESPOSTA}\n\n⚠ Selo: amarelo"));
        assert!(
            texto.ends_with("⚠ Selo: amarelo") && o.len() == 2,
            "{texto}"
        );
    }

    #[test]
    fn texto_sem_lista_ou_com_lista_estranha_fica_igual() {
        for t in [
            "oi",
            "a\n\nDe onde veio:\ndo escritório",
            "a\n\nDe onde veio:\n",
        ] {
            assert_eq!(separar(t), (t.to_string(), vec![]));
        }
    }

    #[test]
    fn numero_vira_ligacao_fora_de_codigo() {
        let (_, o) = separar(RESPOSTA);
        let t = ligar("a [1] b [3]\n```\nx[1]\n```\n", &o, 4);
        assert_eq!(t, "a [\\[1\\]](#origem-4-1) b [3]\n```\nx[1]\n```\n");
        let h = crate::components::chat_panel::markdown_seguro(&t);
        assert!(h.contains("<a href=\"#origem-4-1\">[1]</a>"), "{h}");
    }

    #[test]
    fn marcas_somem_enquanto_o_texto_chega() {
        assert_eq!(sem_marcas("é 5% [c-aaaaaa]. E"), "é 5%. E");
        assert_eq!(sem_marcas("é 5% [c-aa"), "é 5%");
        assert_eq!(sem_marcas("é [1] ok"), "é [1] ok");
        let longo = format!("x [c-{}", "a".repeat(100));
        assert_eq!(sem_marcas(&longo), longo);
    }
}
