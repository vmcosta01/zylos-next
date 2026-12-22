//! Confere um SVG antes de a pessoa ver (F78.14): letra cortada ou pequena demais, caixas e
//! textos um em cima do outro, seta que não chega a lugar nenhum.
//!
//! Roda sozinho quando o bot grava um `.svg`: a lista volta no resultado, e o bot corrige.
//! A largura das letras é estimada (não há fonte aqui), então as folgas são generosas.
//!
//! As conferências vêm do `svg-lint` da Bybit (MIT, github.com/bybit-exchange/svg-diagram),
//! reescritas em Rust.

mod leitura;

use leitura::{Ancora, Caixa, Desenho, Texto};

use zylos_pensar::conversa::Parte;

use crate::Saida;

/// Menor letra que se lê sem esforço, em pixels na tela.
const LETRA_MINIMA: f64 = 10.0;
/// Espaço entre o texto e cada lado da caixa.
const MARGEM: f64 = 4.0;
/// Quanto a ponta de uma seta pode ficar longe do que ela aponta.
const ALCANCE_DA_SETA: f64 = 14.0;
/// Cruzamento menor que isto é encosto, não sobreposição.
const ENCOSTO: f64 = 2.0;
const MAXIMO_NA_NOTA: usize = 15;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Defeito {
    SemArea,
    ForaDaArea,
    TextoCortado,
    LetraPequena,
    CaixasSobrepostas,
    TextosSobrepostos,
    SetaSolta,
    PontaInexistente,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Achado {
    pub defeito: Defeito,
    pub mensagem: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Relatorio {
    pub achados: Vec<Achado>,
    /// Partes do desenho que não deu para ler.
    pub nao_conferido: Vec<String>,
}

pub fn conferir(fonte: &str) -> Result<Relatorio, String> {
    let d = leitura::ler(fonte)?;
    let achados = [
        fora_da_area(&d),
        textos_cortados(&d),
        letras_pequenas(&d),
        caixas_sobrepostas(&d),
        textos_sobrepostos(&d),
        setas_soltas(&d),
        pontas_inexistentes(&d),
    ]
    .concat();
    Ok(Relatorio {
        achados,
        nao_conferido: d.nao_conferido,
    })
}

/// Junta à saída de quem gravou um `.svg` os defeitos do desenho.
pub(crate) fn anexar_nota(mut saida: Saida, caminho: &str, conteudo: &str) -> Saida {
    if !caminho.to_lowercase().ends_with(".svg") {
        return saida;
    }
    if let Some(n) = nota(conteudo) {
        saida.partes.push(Parte::texto(n));
    }
    saida
}

fn nota(conteudo: &str) -> Option<String> {
    let r = match conferir(conteudo) {
        Ok(r) => r,
        Err(e) => return Some(format!("O desenho não abre: {e}.")),
    };
    if r.achados.is_empty() {
        return None;
    }
    let mut n = "Conferi o desenho. Corrija antes de mostrar:".to_string();
    for a in r.achados.iter().take(MAXIMO_NA_NOTA) {
        n.push_str(&format!("\n- {}", a.mensagem));
    }
    if r.achados.len() > MAXIMO_NA_NOTA {
        n.push_str(&format!("\n- e mais {}", r.achados.len() - MAXIMO_NA_NOTA));
    }
    if !r.nao_conferido.is_empty() {
        n.push_str(&format!("\nNão conferi: {}", r.nao_conferido.join("; ")));
    }
    Some(n)
}

fn achado(defeito: Defeito, mensagem: String) -> Achado {
    Achado { defeito, mensagem }
}

/// Largura estimada de um texto numa letra sem serifa.
fn largura_do_texto(texto: &str, tamanho: f64) -> f64 {
    let letra = |c: char| match c {
        'i' | 'l' | 'j' | 'í' | '.' | ',' | ':' | ';' | '\'' | '|' | '!' | ' ' => 0.28,
        'm' | 'w' | 'M' | 'W' => 0.85,
        c if c.is_uppercase() || c.is_ascii_digit() => 0.62,
        // Ideogramas e emoji ocupam o quadrado inteiro.
        c if u32::from(c) >= 0x2E80 => 1.0,
        _ => 0.52,
    };
    texto.chars().map(letra).sum::<f64>() * tamanho
}

fn caixa_do_texto(t: &Texto) -> Caixa {
    let largura = largura_do_texto(&t.conteudo, t.tamanho);
    let x0 = match t.ancora {
        Ancora::Inicio => t.x,
        Ancora::Meio => t.x - largura / 2.0,
        Ancora::Fim => t.x - largura,
    };
    Caixa {
        x0,
        y0: t.y - 0.75 * t.tamanho,
        x1: x0 + largura,
        y1: t.y + 0.2 * t.tamanho,
    }
}

fn fora_da_area(d: &Desenho) -> Vec<Achado> {
    let Some(area) = d.area else {
        let m = "falta o viewBox no <svg>: sem ele o desenho sai cortado ou do tamanho errado";
        return vec![achado(Defeito::SemArea, m.into())];
    };
    let formas = d.formas.iter().map(|f| {
        (
            f.caixa,
            format!("a caixa em ({:.0}, {:.0})", f.caixa.x0, f.caixa.y0),
        )
    });
    let textos = d
        .textos
        .iter()
        .map(|t| (caixa_do_texto(t), format!("o texto \"{}\"", t.conteudo)));
    formas
        .chain(textos)
        .filter(|(c, _)| area.sobra(c) > 1.0)
        .map(|(c, nome)| {
            let sobra = area.sobra(&c);
            let m =
                format!("{nome} passa {sobra:.0} da borda do desenho: aumente o viewBox ou mova");
            achado(Defeito::ForaDaArea, m)
        })
        .collect()
}

/// Compara cada texto com a menor caixa em volta do meio dele.
fn textos_cortados(d: &Desenho) -> Vec<Achado> {
    let cortado = |t: &Texto| {
        let texto = caixa_do_texto(t);
        let caixa = d
            .formas
            .iter()
            .filter(|f| !f.grupo && f.caixa.tem(texto.meio()))
            .map(|f| f.caixa)
            .min_by(|a, b| {
                let area = |c: &Caixa| c.largura() * c.altura();
                area(a).total_cmp(&area(b))
            })?;
        let precisa = texto.largura() + 2.0 * MARGEM;
        if precisa > caixa.largura() {
            return Some(format!(
                "o texto \"{}\" não cabe na caixa: ela tem {:.0} de largura e precisa de {precisa:.0}; alargue ou quebre em duas linhas",
                t.conteudo,
                caixa.largura(),
            ));
        }
        (caixa.sobra(&texto) > 1.0).then(|| {
            format!(
                "o texto \"{}\" passa da borda da caixa: centralize",
                t.conteudo
            )
        })
    };
    d.textos
        .iter()
        .filter_map(cortado)
        .map(|m| achado(Defeito::TextoCortado, m))
        .collect()
}

fn letras_pequenas(d: &Desenho) -> Vec<Achado> {
    let escala = match (d.largura_mostrada, d.area) {
        (Some(mostrada), Some(area)) if area.largura() > 0.0 => mostrada / area.largura(),
        _ => 1.0,
    };
    d.textos
        .iter()
        .filter(|t| t.tamanho * escala < LETRA_MINIMA)
        .map(|t| {
            let m = format!(
                "o texto \"{}\" aparece com letra {:.1}: use font-size de pelo menos {:.0}",
                t.conteudo,
                t.tamanho * escala,
                (LETRA_MINIMA / escala).ceil(),
            );
            achado(Defeito::LetraPequena, m)
        })
        .collect()
}

/// Todos os pares, sem repetir.
fn pares<T>(itens: &[T]) -> impl Iterator<Item = (&T, &T)> {
    itens
        .iter()
        .enumerate()
        .flat_map(|(i, a)| itens.iter().skip(i + 1).map(move |b| (a, b)))
}

fn caixas_sobrepostas(d: &Desenho) -> Vec<Achado> {
    let caixas: Vec<Caixa> = d
        .formas
        .iter()
        .filter(|f| !f.grupo)
        .map(|f| f.caixa)
        .collect();
    pares(&caixas)
        .filter(|(a, b)| {
            let (x, y) = a.cruzamento(b);
            x > ENCOSTO && y > ENCOSTO && !a.contem(b) && !b.contem(a)
        })
        .map(|(a, b)| {
            let m = format!(
                "as caixas em ({:.0}, {:.0}) e ({:.0}, {:.0}) estão uma sobre a outra: afaste",
                a.x0, a.y0, b.x0, b.y0
            );
            achado(Defeito::CaixasSobrepostas, m)
        })
        .collect()
}

fn textos_sobrepostos(d: &Desenho) -> Vec<Achado> {
    pares(&d.textos)
        .filter(|(a, b)| {
            let (a, b) = (caixa_do_texto(a), caixa_do_texto(b));
            let (x, y) = a.cruzamento(&b);
            x > ENCOSTO && y > 0.3 * a.altura().min(b.altura())
        })
        .map(|(a, b)| {
            let m = format!(
                "os textos \"{}\" e \"{}\" estão um sobre o outro: afaste",
                a.conteudo, b.conteudo
            );
            achado(Defeito::TextosSobrepostos, m)
        })
        .collect()
}

fn setas_soltas(d: &Desenho) -> Vec<Achado> {
    if d.formas.is_empty() {
        return Vec::new();
    }
    let alvos: Vec<Caixa> = d
        .formas
        .iter()
        .map(|f| f.caixa)
        .chain(d.textos.iter().map(caixa_do_texto))
        .collect();
    d.setas
        .iter()
        .flat_map(|s| [(&s.marca_inicio, s.inicio), (&s.marca_fim, s.fim)])
        .filter(|(marca, _)| marca.is_some())
        .filter(|(_, ponta)| alvos.iter().all(|c| c.distancia(*ponta) > ALCANCE_DA_SETA))
        .map(|(_, (x, y))| {
            let m = format!("a seta que acaba em ({x:.0}, {y:.0}) não chega a nenhuma caixa");
            achado(Defeito::SetaSolta, m)
        })
        .collect()
}

fn pontas_inexistentes(d: &Desenho) -> Vec<Achado> {
    let usadas: std::collections::BTreeSet<&String> = d
        .setas
        .iter()
        .flat_map(|s| [&s.marca_inicio, &s.marca_fim])
        .flatten()
        .collect();
    usadas
        .into_iter()
        .filter(|id| !d.marcadores.contains(*id))
        .map(|id| {
            let m = format!("a ponta de seta \"#{id}\" não existe: falta o <marker id=\"{id}\">");
            achado(Defeito::PontaInexistente, m)
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Duas caixas ligadas por uma seta, com o que o teste quiser estragar.
    fn desenho(extra: &str) -> String {
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 400 200" width="400">
<defs><marker id="ponta"><path d="M0 0 L6 3 L0 6 z"/></marker></defs>
<rect width="400" height="200" fill="white"/>
<rect x="10" y="10" width="380" height="180" fill="none" stroke-dasharray="4"/>
<rect x="20" y="60" width="120" height="50"/><text x="80" y="90" text-anchor="middle">Pedido</text>
<rect x="240" y="60" width="120" height="50"/><text x="300" y="90" text-anchor="middle">Resposta</text>
<line x1="140" y1="85" x2="238" y2="85" marker-end="url(#ponta)"/>
{extra}</svg>"##
        )
    }

    fn defeitos(fonte: &str) -> Vec<Defeito> {
        let r = conferir(fonte).unwrap();
        r.achados.iter().map(|a| a.defeito).collect()
    }

    #[test]
    fn desenho_bom_passa_calado() {
        assert_eq!(conferir(&desenho("")).unwrap().achados, []);
        assert_eq!(nota(&desenho("")), None);
    }

    #[test]
    fn acha_cada_defeito_plantado() {
        let casos = [
            (
                r#"<text x="390" y="30">fora do desenho</text>"#,
                Defeito::ForaDaArea,
            ),
            (
                r#"<rect x="90" y="130" width="60" height="30"/><text x="120" y="150" text-anchor="middle">Servidor de busca</text>"#,
                Defeito::TextoCortado,
            ),
            (
                r#"<text x="30" y="140" font-size="7">miúdo</text>"#,
                Defeito::LetraPequena,
            ),
            (
                r#"<rect x="120" y="90" width="60" height="50"/>"#,
                Defeito::CaixasSobrepostas,
            ),
            (
                r#"<text x="30" y="150">uma nota</text><text x="50" y="153">outra nota</text>"#,
                Defeito::TextosSobrepostos,
            ),
            (
                r#"<path d="M80 110 V170 H200" marker-end="url(#ponta)"/>"#,
                Defeito::SetaSolta,
            ),
            (
                r#"<line x1="80" y1="60" x2="300" y2="60" marker-end="url(#sumiu)"/>"#,
                Defeito::PontaInexistente,
            ),
        ];
        for (extra, defeito) in casos {
            assert_eq!(defeitos(&desenho(extra)), [defeito], "{extra}");
        }
        assert_eq!(defeitos("<svg><g/></svg>"), [Defeito::SemArea]);
    }

    #[test]
    fn letra_conta_o_tamanho_na_tela() {
        // 12 no desenho, mas ele aparece pela metade.
        let fonte = r#"<svg viewBox="0 0 400 200" width="200"><text x="9" y="50" font-size="12">oi</text></svg>"#;
        assert_eq!(defeitos(fonte), [Defeito::LetraPequena]);
    }

    #[test]
    fn nota_so_para_svg() {
        let ruim = desenho(r#"<text x="30" y="140" font-size="7">miúdo</text>"#);
        let texto = |caminho: &str, svg: &str| {
            let saida = anexar_nota(Saida::texto("Criei"), caminho, svg);
            format!("{:?}", saida.partes)
        };
        assert!(texto("d/a.SVG", &ruim).contains("miúdo"));
        assert!(!texto("d/a.txt", &ruim).contains("Confer"));
        assert!(texto("a.svg", "<svg>").contains("não abre"));
    }
}
