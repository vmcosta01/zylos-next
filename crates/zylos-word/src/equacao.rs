//! Equação do Word (OMML) em LaTeX (34.7).

use crate::xml::Elemento;

/// Converte uma equação OMML (`m:oMath` ou `m:oMathPara`) em LaTeX.
///
/// `m:oMathPara` com vários `m:oMath` é unido por ` \\ `. Profundidade
/// limitada a 64 para não estourar a pilha em arquivo hostil.
pub fn latex(el: &Elemento) -> String {
    if el.nome == "m:oMathPara" {
        let equacoes = el.elementos().filter(|f| f.nome == "m:oMath");
        let equacoes = equacoes.map(|e| render(e, 0)).filter(|s| !s.is_empty());
        return equacoes.collect::<Vec<_>>().join(" \\\\ ");
    }
    render(el, 0)
}

/// Renderiza um elemento OMML. Retorna vazio para propriedades e runs de
/// formatação, que não geram texto.
fn render(el: &Elemento, prof: usize) -> String {
    if prof > 64 {
        return String::new();
    }
    match el.nome.as_str() {
        "m:oMath" | "m:oMathPara" => filhos(el, prof),
        "m:r" => texto_run(el),
        "m:f" => fracao(el, prof),
        "m:sSup" => sup(el, prof),
        "m:sSub" => sub(el, prof),
        "m:sSubSup" => sub_sup(el, prof),
        "m:rad" => raiz(el, prof),
        "m:nary" => nario(el, prof),
        "m:d" => delimitado(el, prof),
        "m:func" => funcao(el, prof),
        "m:m" => matriz(el, prof),
        "m:eqArr" => eq_arr(el, prof),
        "m:bar" => barra(el, prof),
        "m:acc" => acento(el, prof),
        "m:limLow" => lim_baixo(el, prof),
        "m:limUpp" => lim_cima(el, prof),
        _ if el.nome.ends_with("Pr") => String::new(),
        "w:del" => String::new(),
        _ => filhos(el, prof),
    }
}

/// Junta os filhos renderizados, ignorando os vazios.
fn filhos(el: &Elemento, prof: usize) -> String {
    el.elementos().map(|f| render(f, prof + 1)).collect()
}

/// Um filho renderizado; vazio quando não há.
fn parte(el: &Elemento, nome: &str, prof: usize) -> String {
    el.filho(nome)
        .map(|e| render(e, prof + 1))
        .unwrap_or_default()
}

/// Os `m:e` de dentro, sem os vazios.
fn partes(el: &Elemento, prof: usize) -> Vec<String> {
    let es = el.elementos().filter(|e| e.nome == "m:e");
    es.map(|e| render(e, prof + 1))
        .filter(|s| !s.is_empty())
        .collect()
}

/// O `m:val` de `pr/nome`: `m:naryPr` e `m:chr`, por exemplo.
fn valor(el: &Elemento, pr: &str, nome: &str) -> Option<String> {
    el.filho(pr)?.filho(nome)?.attr("m:val")
}

/// Os limites, como `_{sub}^{sup}`; o que é vazio não aparece.
fn limites(sub: &str, sup: &str) -> String {
    let com = |sinal: char, t: &str| match t {
        "" => String::new(),
        t => format!("{sinal}{{{t}}}"),
    };
    com('_', sub) + &com('^', sup)
}

/// `m:r`: concatena os `m:t` e converte cada caractere.
fn texto_run(el: &Elemento) -> String {
    let textos = el.elementos().filter(|f| f.nome == "m:t");
    let textos: String = textos.map(Elemento::texto).collect();
    textos.chars().map(char_para_latex).collect()
}

/// Converte um caractere de texto OMML para LaTeX, escapando especiais.
fn char_para_latex(c: char) -> String {
    match c {
        'α' => "\\alpha ".to_string(),
        'β' => "\\beta ".to_string(),
        'γ' => "\\gamma ".to_string(),
        'δ' => "\\delta ".to_string(),
        'ε' => "\\epsilon ".to_string(),
        'ζ' => "\\zeta ".to_string(),
        'η' => "\\eta ".to_string(),
        'θ' => "\\theta ".to_string(),
        'ι' => "\\iota ".to_string(),
        'κ' => "\\kappa ".to_string(),
        'λ' => "\\lambda ".to_string(),
        'μ' => "\\mu ".to_string(),
        'ν' => "\\nu ".to_string(),
        'ξ' => "\\xi ".to_string(),
        'π' => "\\pi ".to_string(),
        'ρ' => "\\rho ".to_string(),
        'σ' => "\\sigma ".to_string(),
        'τ' => "\\tau ".to_string(),
        'φ' => "\\phi ".to_string(),
        'χ' => "\\chi ".to_string(),
        'ψ' => "\\psi ".to_string(),
        'ω' => "\\omega ".to_string(),
        'Γ' => "\\Gamma ".to_string(),
        'Δ' => "\\Delta ".to_string(),
        'Θ' => "\\Theta ".to_string(),
        'Λ' => "\\Lambda ".to_string(),
        'Ξ' => "\\Xi ".to_string(),
        'Π' => "\\Pi ".to_string(),
        'Σ' => "\\Sigma ".to_string(),
        'Φ' => "\\Phi ".to_string(),
        'Ψ' => "\\Psi ".to_string(),
        'Ω' => "\\Omega ".to_string(),
        '≤' => "\\le ".to_string(),
        '≥' => "\\ge ".to_string(),
        '≠' => "\\ne ".to_string(),
        '×' => "\\times ".to_string(),
        '·' => "\\cdot ".to_string(),
        '÷' => "\\div ".to_string(),
        '±' => "\\pm ".to_string(),
        '∞' => "\\infty ".to_string(),
        '≈' => "\\approx ".to_string(),
        '→' => "\\to ".to_string(),
        '∂' => "\\partial ".to_string(),
        '∈' => "\\in ".to_string(),
        '∑' => "\\sum ".to_string(),
        '∫' => "\\int ".to_string(),
        '∏' => "\\prod ".to_string(),
        '√' => "\\sqrt ".to_string(),
        '%' | '$' | '#' | '&' | '_' | '{' | '}' => format!("\\{}", c),
        _ => c.to_string(),
    }
}

/// `m:f`: fração, ou `num/den` quando `m:fPr/m:type` é `lin`.
fn fracao(el: &Elemento, prof: usize) -> String {
    let (num, den) = (parte(el, "m:num", prof), parte(el, "m:den", prof));
    if valor(el, "m:fPr", "m:type").as_deref() == Some("lin") {
        format!("{num}/{den}")
    } else {
        format!("\\frac{{{num}}}{{{den}}}")
    }
}

/// O `m:e` de um índice ou expoente, entre chaves quando tem mais de uma parte.
fn base(el: &Elemento, prof: usize) -> String {
    let Some(e) = el.filho("m:e") else {
        return String::new();
    };
    let t = render(e, prof + 1);
    let so_uma = t.chars().count() <= 1 || e.elementos().all(|f| f.nome == "m:d");
    if so_uma {
        t
    } else {
        format!("{{{}}}", t.trim_end())
    }
}

/// `m:sSup`: `{e}^{sup}`.
fn sup(el: &Elemento, prof: usize) -> String {
    base(el, prof) + &limites("", &parte(el, "m:sup", prof))
}

/// `m:sSub`: `{e}_{sub}`.
fn sub(el: &Elemento, prof: usize) -> String {
    base(el, prof) + &limites(&parte(el, "m:sub", prof), "")
}

/// `m:sSubSup`: `{e}_{sub}^{sup}`.
fn sub_sup(el: &Elemento, prof: usize) -> String {
    let (sub, sup) = (parte(el, "m:sub", prof), parte(el, "m:sup", prof));
    base(el, prof) + &limites(&sub, &sup)
}

/// `m:rad`: `\sqrt{e}` ou `\sqrt[deg]{e}` quando `m:deg` não é vazio.
fn raiz(el: &Elemento, prof: usize) -> String {
    let e = parte(el, "m:e", prof);
    let deg = parte(el, "m:deg", prof);
    if deg.is_empty() {
        format!("\\sqrt{{{}}}", e)
    } else {
        format!("\\sqrt[{}]{{{}}}", deg, e)
    }
}

/// `m:nary`: operador, limites e corpo.
fn nario(el: &Elemento, prof: usize) -> String {
    let op = match valor(el, "m:naryPr", "m:chr").as_deref() {
        Some("∑") => "\\sum",
        Some("∏") => "\\prod",
        Some("∬") => "\\iint",
        Some("∮") => "\\oint",
        Some("⋃") => "\\bigcup",
        Some("⋂") => "\\bigcap",
        // O Word não escreve o sinal quando ele é o de integral.
        _ => "\\int",
    };
    let (sub, sup) = (parte(el, "m:sub", prof), parte(el, "m:sup", prof));
    let corpo = parte(el, "m:e", prof);
    format!("{op}{} {corpo}", limites(&sub, &sup))
        .trim_end()
        .to_string()
}

/// `m:d`: delimitadores e vários `m:e` separados por `m:sepChr`.
fn delimitado(el: &Elemento, prof: usize) -> String {
    let partes = partes(el, prof);
    if partes.is_empty() {
        return String::new();
    }
    let sinal = |nome: &str, padrao: &str| {
        let v = valor(el, "m:dPr", nome).unwrap_or_else(|| padrao.to_string());
        v.chars().map(char_para_latex).collect::<String>()
    };
    let (ini, fim) = (sinal("m:begChr", "("), sinal("m:endChr", ")"));
    format!("{ini}{}{fim}", partes.join(&sinal("m:sepChr", "|")))
}

/// `m:func`: nome da função + ` ` + corpo.
fn funcao(el: &Elemento, prof: usize) -> String {
    let (nome, corpo) = (parte(el, "m:fName", prof), parte(el, "m:e", prof));
    format!("{nome} {corpo}").trim().to_string()
}

/// `m:m`: matriz `\begin{matrix} ... \end{matrix}`.
fn matriz(el: &Elemento, prof: usize) -> String {
    let linhas = el.elementos().filter(|l| l.nome == "m:mr").map(|l| {
        let celulas = l.elementos().filter(|c| c.nome == "m:e");
        let celulas: Vec<String> = celulas.map(|c| render(c, prof + 1)).collect();
        celulas.join(" & ")
    });
    let linhas: Vec<String> = linhas.collect();
    if linhas.is_empty() {
        return String::new();
    }
    let linhas = linhas.join(" \\\\ ");
    format!("\\begin{{matrix}} {linhas} \\end{{matrix}}")
}

/// `m:eqArr`: linhas `m:e` unidas por ` \\ `.
fn eq_arr(el: &Elemento, prof: usize) -> String {
    partes(el, prof).join(" \\\\ ")
}

/// `m:bar`: `\overline{e}`.
fn barra(el: &Elemento, prof: usize) -> String {
    let e = parte(el, "m:e", prof);
    if e.is_empty() {
        return String::new();
    }
    format!("\\overline{{{}}}", e)
}

/// `m:acc`: acento conforme `m:accPr/m:chr`.
fn acento(el: &Elemento, prof: usize) -> String {
    let e = parte(el, "m:e", prof);
    if e.is_empty() {
        return e;
    }
    let cmd = match valor(el, "m:accPr", "m:chr").as_deref() {
        Some("¯" | "\u{304}" | "\u{305}") => "bar",
        Some("→" | "\u{20d7}") => "vec",
        Some("~" | "˜" | "\u{303}") => "tilde",
        Some("˙" | "\u{307}") => "dot",
        _ => "hat",
    };
    format!("\\{cmd}{{{e}}}")
}

/// `m:limLow`: `e_{lim}`.
fn lim_baixo(el: &Elemento, prof: usize) -> String {
    parte(el, "m:e", prof) + &limites(&parte(el, "m:lim", prof), "")
}

/// `m:limUpp`: `e^{lim}`.
fn lim_cima(el: &Elemento, prof: usize) -> String {
    parte(el, "m:e", prof) + &limites("", &parte(el, "m:lim", prof))
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Converte XML pequeno via `crate::xml::ler` e devolve o LaTeX.
    fn latex_de(xml: &str) -> String {
        let doc = crate::xml::ler(xml.as_bytes()).unwrap_or_else(|e| panic!("xml: {}", e));
        latex(&doc.raiz)
    }

    #[test]
    fn fracao_dentro_de_fracao() {
        let xml = r#"<m:oMath xmlns:m="x"><m:f><m:num><m:f><m:num><m:r><m:t>1</m:t></m:r></m:num><m:den><m:r><m:t>2</m:t></m:r></m:den></m:f></m:num><m:den><m:r><m:t>3</m:t></m:r></m:den></m:f></m:oMath>"#;
        assert_eq!(latex_de(xml), r"\frac{\frac{1}{2}}{3}");
    }

    #[test]
    fn soma_com_limites() {
        let xml = r#"<m:oMath xmlns:m="x"><m:nary><m:naryPr><m:chr m:val="∑"/></m:naryPr><m:sub><m:r><m:t>i</m:t></m:r></m:sub><m:sup><m:r><m:t>n</m:t></m:r></m:sup><m:e><m:r><m:t>x</m:t></m:r></m:e></m:nary></m:oMath>"#;
        assert_eq!(latex_de(xml), r"\sum_{i}^{n} x");
    }

    #[test]
    fn raiz_com_grau() {
        let xml = r#"<m:oMath xmlns:m="x"><m:rad><m:deg><m:r><m:t>3</m:t></m:r></m:deg><m:e><m:r><m:t>x</m:t></m:r></m:e></m:rad></m:oMath>"#;
        assert_eq!(latex_de(xml), r"\sqrt[3]{x}");
    }

    #[test]
    fn delimitadores_colchetes() {
        let xml = r#"<m:oMath xmlns:m="x"><m:d><m:dPr><m:begChr m:val="["/><m:endChr m:val="]"/></m:dPr><m:e><m:r><m:t>a</m:t></m:r></m:e><m:e><m:r><m:t>b</m:t></m:r></m:e></m:d></m:oMath>"#;
        assert_eq!(latex_de(xml), "[a|b]");
    }

    #[test]
    fn texto_com_porcentagem_e_grego() {
        let xml = r#"<m:oMath xmlns:m="x"><m:r><m:t>10% α≤1</m:t></m:r></m:oMath>"#;
        assert_eq!(latex_de(xml), r"10\% \alpha \le 1");
    }

    #[test]
    fn acento_e_limite_por_baixo() {
        let xml = r#"<m:oMath xmlns:m="x"><m:acc><m:accPr><m:chr m:val="⃗"/></m:accPr><m:e><m:r><m:t>v</m:t></m:r></m:e></m:acc><m:limLow><m:e><m:r><m:t>max</m:t></m:r></m:e><m:lim><m:r><m:t>x</m:t></m:r></m:lim></m:limLow></m:oMath>"#;
        assert_eq!(latex_de(xml), r"\vec{v}max_{x}");
    }
}
