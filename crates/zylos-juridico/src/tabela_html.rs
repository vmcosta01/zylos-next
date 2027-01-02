//! A página da tabela dos autos (85.3): um arquivo só, sem JavaScript e sem nada de fora. Clicar
//! numa resposta leva à página do documento, com o trecho marcado.

use std::collections::BTreeMap;
use std::ops::Range;

use crate::cobertura::lida_da_imagem;
use crate::tabela_autos::{posicao, texto_da_pagina, Celula, Documento, Tabela};

const ESTILO: &str = "\
:root{color-scheme:light dark;--fundo:#fff;--texto:#1c1c1c;--fraco:#5c5c5c;--linha:#c8c8c8;\
--marca:#ffe58a;--alvo:#ffb84d}
@media (prefers-color-scheme:dark){:root{--fundo:#161616;--texto:#ececec;--fraco:#b4b4b4;\
--linha:#4a4a4a;--marca:#5c4d00;--alvo:#8f5a00}}
body{font-family:system-ui,sans-serif;margin:1rem;line-height:1.45;background:var(--fundo);\
color:var(--texto)}
.rolagem{overflow:auto;max-height:80vh;border:1px solid var(--linha)}
table{border-collapse:separate;border-spacing:0;width:100%}
th,td{border-right:1px solid var(--linha);border-bottom:1px solid var(--linha);padding:.5rem;\
text-align:left;vertical-align:top;min-width:9rem}
thead th{position:sticky;top:0;background:var(--fundo)}
a{color:inherit}
small,.nao-consta,.pendente{color:var(--fraco)}
.pendente{font-style:italic}
pre{white-space:pre-wrap;overflow-wrap:anywhere;border:1px solid var(--linha);padding:.75rem}
mark{background:var(--marca);color:inherit}
.alvo{scroll-margin-top:4rem}
mark:has(.alvo:target){background:var(--alvo)}
";

/// O texto da célula para quem lê.
pub fn texto_da_celula(d: &Documento, c: &Celula) -> String {
    match c {
        Celula::Pendente => "a conferir".into(),
        Celula::Preenchida { resposta, .. } => resposta.clone(),
        Celula::NaoConsta if d.sem_texto.is_empty() => "não consta".into(),
        Celula::NaoConsta => {
            let paginas: Vec<String> = d.sem_texto.iter().map(usize::to_string).collect();
            format!(
                "não consta (págs. {} sem texto, não lidas)",
                paginas.join(", ")
            )
        }
    }
}

/// `paginas`: o texto de cada página, por arquivo.
pub fn html(t: &Tabela, paginas: &BTreeMap<String, Vec<String>>) -> String {
    let nome = escapar(&t.nome);
    let mut s = format!(
        "<!doctype html>\n<html lang=\"pt-BR\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>{nome}</title>\n<style>\n{ESTILO}</style>\n</head>\n<body id=\"topo\">\n\
         <h1>{nome}</h1>\n<p>{} documento(s), {} pergunta(s)</p>\n",
        t.documentos.len(),
        t.perguntas.len()
    );
    let pendentes = t.pendentes();
    if pendentes > 0 {
        s.push_str(&format!("<p>{pendentes} resposta(s) a conferir</p>\n"));
    }
    s.push_str(&tabela(t, paginas));
    s.push_str(&paginas_citadas(t, paginas));
    s.push_str("</body>\n</html>\n");
    s
}

fn escapar(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// O alvo do link de uma resposta: documento e pergunta, que conta de 1.
fn id_da_resposta(d: &Documento, coluna: usize) -> String {
    format!("r-{}-{}", d.id, coluna + 1)
}

fn tabela(t: &Tabela, paginas: &BTreeMap<String, Vec<String>>) -> String {
    let mut s = String::from("<div class=\"rolagem\">\n<table>\n<thead><tr><th>Documento</th>");
    for p in &t.perguntas {
        s.push_str(&format!("<th>{}</th>", escapar(p)));
    }
    s.push_str("</tr></thead>\n<tbody>\n");
    for (d, linha) in t.documentos.iter().zip(&t.celulas) {
        let paginas = paginas.get(&d.arquivo).map_or(&[][..], Vec::as_slice);
        s.push_str(&format!(
            "<tr><th>{}<br><small>págs. {} a {}</small></th>",
            escapar(&d.titulo),
            d.pagina_inicio,
            d.pagina_fim
        ));
        for (coluna, c) in linha.iter().enumerate() {
            s.push_str(&celula(d, coluna, c, paginas));
        }
        s.push_str("</tr>\n");
    }
    s.push_str("</tbody>\n</table>\n</div>\n");
    s
}

fn celula(d: &Documento, coluna: usize, c: &Celula, paginas: &[String]) -> String {
    let texto = escapar(&texto_da_celula(d, c));
    match c {
        Celula::Preenchida { pagina, .. } => {
            let da_imagem = if lida_da_imagem(texto_da_pagina(paginas, *pagina)) {
                ", lida da imagem: confira"
            } else {
                ""
            };
            format!(
                "<td><a href=\"#{}\">{texto}</a><br><small>pág. {pagina}{da_imagem}</small></td>",
                id_da_resposta(d, coluna)
            )
        }
        Celula::NaoConsta => format!("<td class=\"nao-consta\">{texto}</td>"),
        Celula::Pendente => format!("<td class=\"pendente\">{texto}</td>"),
    }
}

/// Cada página citada uma vez, na ordem de arquivo e página.
fn paginas_citadas(t: &Tabela, paginas: &BTreeMap<String, Vec<String>>) -> String {
    let mut citadas: BTreeMap<(&str, usize), Vec<(String, &str)>> = BTreeMap::new();
    for (d, linha) in t.documentos.iter().zip(&t.celulas) {
        for (coluna, c) in linha.iter().enumerate() {
            if let Celula::Preenchida { pagina, trecho, .. } = c {
                citadas
                    .entry((&d.arquivo, *pagina))
                    .or_default()
                    .push((id_da_resposta(d, coluna), trecho));
            }
        }
    }
    if citadas.is_empty() {
        return String::new();
    }
    let mut s = String::from("<h2>Páginas citadas</h2>\n");
    for ((arquivo, pagina), citacoes) in citadas {
        let texto = paginas
            .get(arquivo)
            .map_or("", |p| texto_da_pagina(p, pagina));
        s.push_str(&format!(
            "<section>\n<h3>{}, página {pagina}</h3>\n<p><a href=\"#topo\">voltar à tabela</a></p>\n\
             <pre>{}</pre>\n</section>\n",
            escapar(arquivo),
            pagina_marcada(texto, &citacoes)
        ));
    }
    s
}

/// O texto da página com os trechos em `<mark>` e, no começo de cada um, o alvo do link. Trechos
/// que se cruzam ficam num `<mark>` só.
fn pagina_marcada(texto: &str, citacoes: &[(String, &str)]) -> String {
    let alvo = |id: &str| format!("<span id=\"{id}\" class=\"alvo\"></span>");
    let mut s = String::new();
    let mut achadas: Vec<(Range<usize>, &str)> = Vec::new();
    for (id, trecho) in citacoes {
        match posicao(texto, trecho) {
            Some(onde) => achadas.push((onde, id)),
            // Não marca como se estivesse na página.
            None => s.push_str(&alvo(id)),
        }
    }
    achadas.sort_by_key(|(onde, _)| onde.start);
    let mut feito = 0;
    let mut fim_da_marca = None;
    for (onde, id) in achadas {
        if let Some(fim) = fim_da_marca.filter(|fim| *fim <= onde.start) {
            s.push_str(&escapar(&texto[feito..fim]));
            s.push_str("</mark>");
            feito = fim;
            fim_da_marca = None;
        }
        s.push_str(&escapar(&texto[feito..onde.start]));
        feito = onde.start;
        if fim_da_marca.is_none() {
            s.push_str("<mark>");
        }
        s.push_str(&alvo(id));
        fim_da_marca = fim_da_marca.max(Some(onde.end));
    }
    if let Some(fim) = fim_da_marca {
        s.push_str(&escapar(&texto[feito..fim]));
        s.push_str("</mark>");
        feito = fim;
    }
    s.push_str(&escapar(&texto[feito..]));
    s
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::tabela_autos::documentos;

    fn preenchida(resposta: &str, trecho: &str) -> Celula {
        Celula::Preenchida {
            resposta: resposta.into(),
            pagina: 1,
            trecho: trecho.into(),
        }
    }

    /// A página de uma tabela de um documento de uma página só.
    fn pagina(texto: &str, celulas: Vec<Celula>) -> String {
        let paginas = vec![texto.to_string()];
        let perguntas = (1..=celulas.len()).map(|n| format!("P{n}")).collect();
        let docs = documentos("a.pdf", &paginas);
        let mut t = Tabela::nova("Tabela", perguntas, docs, BTreeMap::new()).unwrap();
        t.celulas = vec![celulas];
        html(&t, &BTreeMap::from([("a.pdf".to_string(), paginas)]))
    }

    #[test]
    fn o_link_da_resposta_leva_ao_trecho_marcado() {
        let s = pagina(
            "antes o trecho depois",
            vec![Celula::Pendente, preenchida("sim", "o trecho")],
        );
        assert!(s.contains("<a href=\"#r-d1-2\">sim</a>"), "{s}");
        let marcado = "<pre>antes <mark><span id=\"r-d1-2\" class=\"alvo\"></span>o trecho</mark> \
                       depois</pre>";
        assert!(s.contains(marcado), "{s}");
        assert!(s.contains("1 resposta(s) a conferir"), "{s}");
    }

    #[test]
    fn trechos_que_se_cruzam_ficam_numa_marca_e_os_separados_em_duas() {
        let s = pagina(
            "alfa beta gama e delta",
            vec![
                preenchida("1", "beta gama"),
                preenchida("2", "alfa beta"),
                preenchida("3", "delta"),
            ],
        );
        let alvo = |n: u8| format!("<span id=\"r-d1-{n}\" class=\"alvo\"></span>");
        let marcado = format!(
            "<pre><mark>{}alfa {}beta gama</mark> e <mark>{}delta</mark></pre>",
            alvo(2),
            alvo(1),
            alvo(3)
        );
        assert!(s.contains(&marcado), "{s}");
        assert_eq!(s.matches("<section>").count(), 1);
    }

    #[test]
    fn o_que_vem_de_fora_sai_escapado() {
        let s = pagina(
            "a <script>x</script> b",
            vec![preenchida("<script>", "<script>x")],
        );
        assert!(!s.contains("<script"), "{s}");
        assert!(s.contains("&lt;script&gt;x</mark>&lt;/script&gt; b"), "{s}");
    }

    #[test]
    fn texto_da_celula_diz_o_que_ninguem_leu() {
        let texto = |paginas: &[&str], c| {
            let paginas: Vec<String> = paginas.iter().map(|p| p.to_string()).collect();
            texto_da_celula(&documentos("a.pdf", &paginas)[0], &c)
        };
        assert_eq!(texto(&["x"], Celula::Pendente), "a conferir");
        assert_eq!(texto(&["x"], Celula::NaoConsta), "não consta");
        assert_eq!(
            texto(&["x", "", " "], Celula::NaoConsta),
            "não consta (págs. 2, 3 sem texto, não lidas)"
        );
    }
}
