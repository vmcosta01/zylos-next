//! F89.5: a página da internet e o documento lido direto também se citam.
//!
//! O texto de `web.buscar`, `web.ler` e `documentos.ler` ganha as mesmas marcas curtas
//! (`[c-1a2b3c]`) das buscas nos registros, e [`crate::origens`] confere a resposta com elas. As
//! marcas entram aqui, e não na ferramenta, para o programa, o fluxo e o servidor MCP que usam as
//! mesmas ferramentas receberem o texto limpo.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::origens::{marca, sem_marcas, Trecho};

/// O que o modelo lê depois do texto marcado, fora da cerca de conteúdo externo.
pub const COMO_CITAR: &str = "Ao responder à pessoa, ponha no fim de cada frase tirada do texto acima a marca do trecho (`[c-…]`). Nunca invente marca nem a escreva em arquivo.";
/// Letras de cada trecho.
const TRECHO: usize = 1200;
/// Com isto o trecho já fecha na linha em branco ou no título.
const BOM: usize = 600;
/// Menos que isto não sustenta frase nenhuma.
const MINIMO: usize = 40;
/// Mais que isto (código, tabela numa linha só) não se confere.
const MAXIMO: usize = 4000;

/// De onde veio o texto de uma ferramenta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fonte {
    /// Um texto corrido: a página ou o documento.
    Texto { titulo: String, lugar: String },
    /// Os resultados de uma busca na web: título, endereço e resumo.
    Lista(Vec<[String; 3]>),
}

/// Ferramentas cujo texto ganha marcas, ou que só dizem o que há para ler.
pub fn so_le(nome: &str) -> bool {
    matches!(
        nome,
        "web.buscar" | "web.ler" | "documentos.ler" | "documentos.abrir"
    )
}

/// A fonte do resultado de uma ferramenta; `None` nas que não ganham marcas.
pub fn fonte(nome: &str, argumentos: &Value, dados: Option<&Value>) -> Option<Fonte> {
    let s = |v: &Value| v.as_str().unwrap_or_default().trim().to_string();
    let dado = |k: &str| dados.map(|d| s(&d[k])).unwrap_or_default();
    let ou = |a: String, b: &str| if a.is_empty() { b.to_string() } else { a };
    match nome {
        "web.ler" => {
            let lugar = ou(dado("url"), &s(&argumentos["url"]));
            let titulo = ou(dado("titulo"), &lugar);
            (!lugar.is_empty()).then_some(Fonte::Texto { titulo, lugar })
        }
        "web.buscar" => {
            let itens: Vec<_> = dados?["resultados"]
                .as_array()?
                .iter()
                .map(|r| [s(&r["title"]), s(&r["url"]), s(&r["snippet"])])
                .filter(|[_, url, resumo]| !url.is_empty() && !resumo.is_empty())
                .collect();
            (!itens.is_empty()).then_some(Fonte::Lista(itens))
        }
        "documentos.ler" => {
            let titulo = s(&argumentos["caminho"]);
            let lugar = "documentos".to_string();
            (!titulo.is_empty()).then_some(Fonte::Texto { titulo, lugar })
        }
        _ => None,
    }
}

/// Põe as marcas em `texto` e devolve os trechos marcados, na ordem.
pub fn marcar(fonte: &Fonte, texto: &mut String) -> Vec<Trecho> {
    // A página pode trazer uma marca falsa.
    if texto.contains("c-") {
        *texto = sem_marcas(texto);
    }
    match fonte {
        Fonte::Texto { titulo, lugar } => marcar_texto(titulo, lugar, texto),
        Fonte::Lista(itens) => marcar_lista(itens, texto),
    }
}

fn trecho(titulo: &str, lugar: &str, texto: &str) -> Trecho {
    Trecho {
        marca: marca(lugar, texto),
        lugar: lugar.into(),
        titulo: titulo.into(),
        data: String::new(),
        trecho: texto.into(),
        direto: true,
    }
}

fn marcar_texto(titulo: &str, lugar: &str, texto: &mut String) -> Vec<Trecho> {
    // A lista de endereços que `web.ler` põe no fim não diz nada.
    let fim = texto.rfind("\nLinks:\n[1] http").unwrap_or(texto.len());
    let mut vistas = BTreeSet::new();
    let mut trechos = Vec::new();
    let mut novo = String::with_capacity(texto.len() + texto.len() / 50);
    for p in pedacos(&texto[..fim]) {
        let t = trecho(titulo, lugar, p.trim());
        let letras = t.trecho.chars().count();
        if (MINIMO..=MAXIMO).contains(&letras) && vistas.insert(t.marca.clone()) {
            if !novo.is_empty() && !novo.ends_with('\n') {
                novo.push('\n');
            }
            novo.push_str(&format!("[{}]\n", t.marca));
            trechos.push(t);
        }
        novo.push_str(p);
    }
    novo.push_str(&texto[fim..]);
    *texto = novo;
    trechos
}

/// O texto inteiro em pedaços de até [`TRECHO`] letras, cortados entre linhas ou, na linha longa
/// demais, entre frases. Bloco de código não se corta.
fn pedacos(texto: &str) -> Vec<&str> {
    let mut cortes = vec![0];
    let (mut inicio, mut aqui, mut letras) = (0, 0, 0);
    let (mut codigo, mut depois_de_vazia) = (false, false);
    for linha in texto.split_inclusive('\n') {
        // "```x```" abre e fecha na mesma linha.
        let cerca = linha.trim_start().starts_with("```") && linha.matches("```").count() == 1;
        let partes: Vec<&str> = if codigo || cerca || linha.chars().count() <= TRECHO {
            vec![linha]
        } else {
            linha.split_inclusive(". ").collect()
        };
        for parte in partes {
            let n = parte.chars().count();
            let vazia = parte.trim().is_empty();
            let respiro = !vazia && (depois_de_vazia || parte.starts_with('#'));
            depois_de_vazia = vazia;
            if !codigo && aqui > inicio && (letras + n > TRECHO || (respiro && letras >= BOM)) {
                cortes.push(aqui);
                (inicio, letras) = (aqui, 0);
            }
            aqui += parte.len();
            letras += n;
        }
        codigo ^= cerca;
    }
    cortes.push(texto.len());
    cortes.windows(2).map(|c| &texto[c[0]..c[1]]).collect()
}

fn marcar_lista(itens: &[[String; 3]], texto: &mut String) -> Vec<Trecho> {
    let mut trechos = Vec::new();
    let mut de = 0;
    for [titulo, url, resumo] in itens {
        // O corte da saída pode ter levado o resumo.
        let Some(i) = texto[de..].find(&format!("\n   {url}\n")) else {
            continue;
        };
        if !texto[de + i..].contains(resumo.as_str()) {
            continue;
        }
        let t = trecho(titulo, url, resumo);
        let marca = format!(" [{}]", t.marca);
        texto.insert_str(de + i, &marca);
        de += i + marca.len() + 1;
        trechos.push(t);
    }
    trechos
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    fn pagina() -> Fonte {
        Fonte::Texto {
            titulo: "Tarifa".into(),
            lugar: "https://a.test/t".into(),
        }
    }

    fn palavras(t: &str) -> Vec<String> {
        sem_marcas(t).split_whitespace().map(String::from).collect()
    }

    #[test]
    fn pagina_longa_vira_trechos_e_nao_perde_palavra() {
        let paragrafo = "A tarifa não mudou em março, diz a prefeitura. ".repeat(15);
        let original: String = (0..5)
            .map(|i| format!("# Parte {i}\n{paragrafo}\n\n"))
            .collect();
        let mut t = original.clone();
        let trechos = marcar(&pagina(), &mut t);
        assert!(trechos.len() >= 4, "{}", trechos.len());
        for x in &trechos {
            assert!(t.contains(&format!("[{}]\n{}", x.marca, x.trecho)), "{t}");
            assert!(x.trecho.chars().count() <= TRECHO);
        }
        assert_eq!(palavras(&t), palavras(&original));
    }

    #[test]
    fn linha_gigante_divide_entre_frases() {
        let mut t = "É uma frase com acentuação e número 10. ".repeat(100);
        let trechos = marcar(&pagina(), &mut t);
        assert!(trechos.len() > 1);
        assert!(trechos.iter().all(|x| x.trecho.ends_with("10.")));
    }

    #[test]
    fn bloco_de_codigo_fica_inteiro() {
        let codigo = format!("```rust\n{}```\n", "let x = 1;\n\n".repeat(200));
        let mut t =
            format!("Veja o exemplo.\n{codigo}Depois dele vem esta explicação, que é comprida.\n");
        marcar(&pagina(), &mut t);
        assert!(t.contains(&codigo), "{t}");
        let linha = "Uma linha de explicação comum, sem código.\n".repeat(60);
        let mut t = format!("```x```\n{linha}");
        assert!(marcar(&pagina(), &mut t).len() > 1);
    }

    #[test]
    fn lista_de_enderecos_e_marca_falsa_nao_valem() {
        let corpo = "A tarifa custa R$ 5,20 desde janeiro, segundo o decreto";
        let mut t = format!(
            "{corpo} [c-abcdef].\n\nLinks:\n[1] https://a.test/um-endereco-bem-comprido-mesmo\n"
        );
        let trechos = marcar(&pagina(), &mut t);
        assert_eq!(trechos.len(), 1);
        assert_eq!(trechos[0].trecho, format!("{corpo}."));
        assert!(!t.contains("c-abcdef"));
        let mut curto = "vazio".to_string();
        assert!(marcar(&pagina(), &mut curto).is_empty());
        assert_eq!(curto, "vazio");
    }

    #[test]
    fn resultado_da_busca_so_ganha_marca_com_o_resumo_a_vista() {
        let dados = json!({"resultados": [
            {"title": "Título é um", "url": "https://um.test", "snippet": "Custa 5,20."},
            {"title": "Dois", "url": "https://dois.test", "snippet": "Resumo que o corte levou."},
        ]});
        let f = fonte("web.buscar", &json!({}), Some(&dados)).unwrap();
        let mut t = "1. Título é um\n   https://um.test\n   Custa 5,20.\n2. Dois\n   https://dois.test\n   Resumo".to_string();
        let trechos = marcar(&f, &mut t);
        assert_eq!(trechos.len(), 1);
        let m = &trechos[0].marca;
        assert!(
            t.starts_with(&format!("1. Título é um [{m}]\n   https://um.test\n")),
            "{t}"
        );
    }

    #[test]
    fn so_as_que_leem_texto_tem_fonte() {
        let url = json!({"url": "https://a.test"});
        let f = fonte("web.ler", &url, Some(&json!({"titulo": ""}))).unwrap();
        let lugar = "https://a.test".to_string();
        assert_eq!(
            f,
            Fonte::Texto {
                titulo: lugar.clone(),
                lugar
            }
        );
        assert!(fonte("documentos.ler", &json!({"caminho": "a.pdf"}), None).is_some());
        assert!(fonte("arquivos.ler", &json!({"caminho": "a.rs"}), None).is_none());
        assert!(fonte("web.buscar", &json!({}), Some(&json!({"resultados": []}))).is_none());
    }
}
