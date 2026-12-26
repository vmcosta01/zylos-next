//! Ver os pedaços de um documento numa página (F74.11): cor por pedaço, tokens e o trecho que
//! se repete do anterior.

use crate::Pedaco;

pub struct Vista<'a> {
    pub nome: &'a str,
    /// A receita ([`crate::corte::Corte::versao`]).
    pub corte: &'a str,
    pub pedacos: &'a [Pedaco],
    /// Tokens de cada pedaço.
    pub tokens: &'a [usize],
    pub contador: &'a str,
}

/// Menos que isto é coincidência ("a", ". O"), não sobreposição.
const MIN_REPETIDO: usize = 8;

/// Quantos bytes do começo de `atual` repetem o fim de `anterior` (função de prefixo do KMP).
pub fn sobreposicao(anterior: &str, atual: &str) -> usize {
    let a: Vec<char> = atual.chars().collect();
    let mut volta = vec![0usize; a.len()];
    let mut k = 0;
    for i in 1..a.len() {
        while k > 0 && a[i] != a[k] {
            k = volta[k - 1];
        }
        k += usize::from(a[i] == a[k]);
        volta[i] = k;
    }
    let mut k = 0;
    for c in anterior.chars() {
        while k > 0 && a.get(k) != Some(&c) {
            k = volta[k - 1];
        }
        k += usize::from(a.get(k) == Some(&c));
    }
    if k < MIN_REPETIDO {
        return 0;
    }
    a[..k].iter().map(|c| c.len_utf8()).sum()
}

fn escapar(t: &str) -> String {
    t.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

const ESTILO: &str = "
:root{color-scheme:light dark;font:16px/1.5 system-ui,sans-serif}
body{max-width:52rem;margin:2rem auto;padding:0 1rem}
article{--c:hsl(var(--h) 60% 50%);border-left:.35rem solid var(--c);background:hsl(var(--h) 60% 50%/.1);
margin:.75rem 0;padding:.6rem .9rem;border-radius:.3rem}
.c0{--h:210}.c1{--h:30}.c2{--h:140}.c3{--h:280}.c4{--h:350}.c5{--h:180}
h1{font-size:1.4rem}h2{font-size:.85rem;margin:0 0 .3rem}
.barra{height:.25rem;background:var(--c);border-radius:.2rem}
p{white-space:pre-wrap;overflow-wrap:anywhere;margin:.5rem 0 0}
mark{background:hsl(var(--h) 80% 50%/.35);color:inherit}
aside{white-space:pre-wrap;font-size:.8rem;opacity:.75;border-top:1px dashed;margin-top:.5rem;padding-top:.3rem}
";

/// A página, sem script e sem nada de fora.
pub fn html(v: &Vista) -> String {
    let total: usize = v.tokens.iter().sum();
    let maior = v.tokens.iter().copied().max().unwrap_or(0);
    let menor = v.tokens.iter().copied().min().unwrap_or(0);
    let media = total.checked_div(v.tokens.len()).unwrap_or(0);
    let nome = escapar(v.nome);
    let mut s = format!(
        "<!DOCTYPE html>\n<html lang=\"pt-BR\"><head><meta charset=\"utf-8\">\
         <meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'\">\
         <meta name=\"viewport\" content=\"width=device-width\"><title>Pedaços de {nome}</title>\
         <style>{ESTILO}</style></head><body>\n<h1>{nome}</h1>\n\
         <div>Corte <code>{}</code> · {} pedaços · tokens: {total} no total, de {menor} a {maior}, média {media} \
         (contados por {})</div>\n",
        escapar(v.corte),
        v.pedacos.len(),
        escapar(v.contador),
    );
    let mut anterior = "";
    for (i, p) in v.pedacos.iter().enumerate() {
        let tokens = v.tokens.get(i).copied().unwrap_or(0);
        let mut titulo = format!("#{}", p.posicao + 1);
        if !p.secao.is_empty() {
            titulo.push_str(&format!(" · {}", escapar(&p.secao)));
        }
        if let Some(pg) = p.pagina {
            titulo.push_str(&format!(" · página {pg}"));
        }
        let (repete, novo) = p.texto.split_at(sobreposicao(anterior, &p.texto));
        let repete = match repete {
            "" => String::new(),
            r => format!("<mark>{}</mark>", escapar(r)),
        };
        let contexto = match p.contexto.as_str() {
            "" => String::new(),
            c => format!("<aside>Contexto dos vizinhos: {}</aside>", escapar(c)),
        };
        s.push_str(&format!(
            "<article class=\"c{}\"><h2>{titulo} · {tokens} tokens</h2>\
             <div class=\"barra\" style=\"width:{}%\"></div><p>{repete}{}</p>{contexto}</article>\n",
            i % 6,
            (tokens * 100).checked_div(maior).unwrap_or(0),
            escapar(novo),
        ));
        anterior = &p.texto;
    }
    s.push_str("</body></html>\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acha_o_que_se_repete() {
        assert_eq!(
            sobreposicao("um dois três ação", "três ação e mais"),
            "três ação".len()
        );
        assert_eq!(sobreposicao("aaaaaaaaab", "aaaaaaaaac"), 0);
        assert_eq!(sobreposicao("fim. O", "O resto"), 0);
        assert_eq!(sobreposicao("", ""), 0);
    }

    #[test]
    fn pagina_escapa_e_marca() {
        let p = |posicao, texto: &str, contexto: &str| Pedaco {
            posicao,
            secao: "A <b>".into(),
            texto: texto.into(),
            pagina: Some(2),
            contexto: contexto.into(),
            ..Default::default()
        };
        let ps = [
            p(0, "início & fim da frase", ""),
            p(1, "fim da frase <script>", "antes"),
        ];
        let h = html(&Vista {
            nome: "x\"y",
            corte: "tokens:200/30",
            pedacos: &ps,
            tokens: &[4, 8],
            contador: "e5",
        });
        assert!(h.contains("<mark>fim da frase</mark> &lt;script&gt;"));
        assert!(h.contains("x&quot;y") && h.contains("A &lt;b&gt; · página 2 · 8 tokens"));
        assert!(h.contains("vizinhos: antes") && !h.contains("<script"));
        let vazio = html(&Vista {
            nome: "v",
            corte: "",
            pedacos: &[],
            tokens: &[],
            contador: "",
        });
        assert!(vazio.contains("0 pedaços"));
    }
}
