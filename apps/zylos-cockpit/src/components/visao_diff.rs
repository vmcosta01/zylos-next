//! Diff unificado colorido (F25.1l): o que uma edição de arquivo mudou, no passo da linha do
//! tempo e no cartão de aprovação (antes de gravar).

use leptos::prelude::*;

/// A classe CSS de cada linha do diff.
pub fn classe(linha: &str) -> &'static str {
    if linha.starts_with("+++") || linha.starts_with("---") {
        "diff-arquivo"
    } else if linha.starts_with("@@") {
        "diff-bloco"
    } else if linha.starts_with('+') {
        "diff-mais"
    } else if linha.starts_with('-') {
        "diff-menos"
    } else {
        "diff-igual"
    }
}

/// Linhas postas e tiradas.
pub fn contagem(diff: &str) -> (usize, usize) {
    diff.lines()
        .skip_while(|l| !l.starts_with("@@"))
        .fold((0, 0), |(p, t), l| match classe(l) {
            "diff-mais" => (p + 1, t),
            "diff-menos" => (p, t + 1),
            _ => (p, t),
        })
}

#[component]
pub fn VisaoDiff(diff: String) -> impl IntoView {
    let (mais, menos) = contagem(&diff);
    let linhas = diff
        .lines()
        .map(|l| {
            let c = classe(l);
            let t = format!("{l}\n");
            view! { <span class=c>{t}</span> }
        })
        .collect_view();
    view! {
        <div class="diff">
            <div class="diff-resumo">
                <span class="diff-mais">{format!("+{mais}")}</span>" "
                <span class="diff-menos">{format!("−{menos}")}</span>
            </div>
            <pre class="diff-corpo" aria-label={crate::t!("Diff da edição", "Edit diff")}>{linhas}</pre>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classes_e_contagem() {
        let d = "--- a/x\n+++ b/x\n@@ -1,2 +1,2 @@\n a\n-b\n+B\n+C\n";
        assert_eq!(classe("--- a/x"), "diff-arquivo");
        assert_eq!(classe("@@ -1 +1 @@"), "diff-bloco");
        assert_eq!(classe(" a"), "diff-igual");
        assert_eq!(contagem(d), (2, 1));
    }
}
