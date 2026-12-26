//! Remonta a página do PDF com as tabelas e as vagas das figuras no lugar certo (34.7). Página
//! sem tabela nem figura fica com o texto do `pdftotext`; só ganha os títulos.

use crate::marcar::{legenda, vaga};
use crate::pdf_tabela::{achar, TabelaPdf};
use crate::pdf_xml::{junto, titulos, Caixa, Imagem, Linha, Pagina, Titulo};

/// O texto novo, com as páginas separadas por `\x0c`, e os arquivos das figuras, na ordem das
/// vagas. Se as páginas não batem com as do texto, ele volta como veio.
pub fn compor(texto: &str, paginas: &[Pagina]) -> (String, Vec<String>) {
    // O `pdftotext` põe `\x0c` no fim de cada página, inclusive da última.
    let corridos = texto.strip_suffix('\x0c').unwrap_or(texto);
    let corridos: Vec<&str> = corridos.split('\x0c').collect();
    if corridos.len() != paginas.len() {
        return (texto.to_string(), Vec::new());
    }
    let titulos = titulos(paginas);
    let mut arquivos: Vec<String> = Vec::new();
    let mut out = Vec::with_capacity(paginas.len());
    for (i, (pagina, corrido)) in paginas.iter().zip(corridos).enumerate() {
        let daqui: Vec<&Titulo> = titulos.iter().filter(|t| t.pagina == i).collect();
        let tabelas = achar(&pagina.linhas, pagina.largura);
        let mut figuras = Vec::new();
        for f in pagina.imagens.iter().filter(|f| util(paginas, pagina, f)) {
            figuras.push((f.caixa, vaga(arquivos.len())));
            arquivos.push(f.arquivo.clone());
        }
        let novo = if tabelas.is_empty() && figuras.is_empty() {
            corrido.to_string()
        } else {
            remontar(pagina, &daqui, &tabelas, &figuras, corrido)
        };
        out.push(com_titulos(&novo, &daqui));
    }
    (out.join("\x0c"), arquivos)
}

/// Fora: enfeite pequeno, a folha escaneada atrás do texto e o logotipo de toda página.
fn util(paginas: &[Pagina], pagina: &Pagina, f: &Imagem) -> bool {
    let folha = pagina.largura * pagina.altura;
    let area = f.caixa.largura() * f.caixa.altura();
    let letras: usize = pagina.linhas.iter().map(|l| l.texto.len()).sum();
    let igual = |p: &&Pagina| p.imagens.iter().any(|o| o.caixa.quase(&f.caixa));
    f.caixa.largura().min(f.caixa.altura()) >= 30.0
        && area >= folha * 0.015
        && (area <= folha * 0.8 || letras < 200)
        && (area >= folha * 0.1 || paginas.iter().filter(igual).count() < 3)
}

/// Algo que ocupa um lugar na página. Texto guarda as linhas; o resto já vem escrito.
#[derive(Clone)]
struct Item {
    caixa: Caixa,
    texto: String,
    /// Tamanho da letra, quando é uma linha de texto que pode se juntar à de baixo.
    corrida: Option<f32>,
}

fn remontar(
    pagina: &Pagina,
    titulos: &[&Titulo],
    tabelas: &[TabelaPdf],
    figuras: &[(Caixa, String)],
    corrido: &str,
) -> String {
    let prontos = tabelas.iter().map(|t| (t.caixa, t.markdown.clone()));
    let prontos: Vec<Item> = prontos
        .chain(figuras.iter().cloned())
        .map(|(caixa, texto)| Item {
            caixa,
            texto,
            corrida: None,
        })
        .collect();
    let soltas: Vec<&Linha> = pagina
        .linhas
        .iter()
        .enumerate()
        .filter(|(i, _)| !tabelas.iter().any(|t| t.usadas.contains(i)))
        .map(|(_, l)| l)
        .collect();
    let mut itens = em_fileiras(soltas, titulos);
    itens.extend(prontos.iter().cloned());

    let mut ordem = Vec::with_capacity(itens.len());
    ordenar(itens, pagina.largura, 0, &mut ordem);
    let novo = paragrafos(ordem);
    // Se a remontagem perdeu texto, vale o do `pdftotext`, com o que foi achado no fim.
    let letras = |t: &str| t.chars().filter(|c| c.is_alphanumeric()).count();
    if letras(&novo) * 10 >= letras(corrido) * 9 {
        return novo;
    }
    let achados = prontos.iter().map(|p| p.texto.as_str());
    let tudo: Vec<&str> = std::iter::once(corrido.trim_end()).chain(achados).collect();
    tudo.join("\n\n")
}

/// Junta os trechos da mesma altura que quase se tocam (negrito no meio da frase, por exemplo).
fn em_fileiras(mut linhas: Vec<&Linha>, titulos: &[&Titulo]) -> Vec<Item> {
    linhas.sort_by(|a, b| {
        let (a, b) = (&a.caixa, &b.caixa);
        a.centro_y()
            .total_cmp(&b.centro_y())
            .then(a.x0.total_cmp(&b.x0))
    });
    let mut out: Vec<Item> = Vec::new();
    let vizinhas = |a: &Linha, b: &Linha| {
        b.caixa.centro_y() - a.caixa.centro_y() < a.caixa.altura().min(b.caixa.altura()) / 2.0
    };
    for fileira in linhas.chunk_by_mut(|a, b| vizinhas(a, b)) {
        fileira.sort_by(|a, b| a.caixa.x0.total_cmp(&b.caixa.x0));
        let mut fim = None;
        for l in fileira.iter() {
            let titulo = titulos.iter().any(|t| t.texto.contains(&l.texto));
            let perto = fim.is_some_and(|x: f32| l.caixa.x0 - x < l.caixa.altura() * 1.5);
            fim = Some(l.caixa.x1);
            if let Some(u) = out.last_mut().filter(|_| perto) {
                u.caixa = u.caixa.unir(&l.caixa);
                u.texto = format!("{} {}", u.texto, l.texto);
                continue;
            }
            out.push(Item {
                caixa: l.caixa,
                texto: l.texto.clone(),
                corrida: (!titulo).then_some(l.tamanho),
            });
        }
    }
    out
}

/// Ordem de leitura por cortes: primeiro entre colunas, depois na maior faixa vazia.
fn ordenar(mut itens: Vec<Item>, largura: f32, fundo: usize, out: &mut Vec<Item>) {
    let corte = if itens.len() < 3 || fundo > 64 {
        None
    } else {
        entre_colunas(&itens, largura)
            .map(|x| (true, x))
            .or_else(|| {
                let faixas = vazios(&itens, |c| (c.y0, c.y1)).into_iter();
                let maior = faixas.max_by(|a, b| a.1.total_cmp(&b.1));
                maior.map(|(y, _)| (false, y))
            })
    };
    let Some((vertical, onde)) = corte else {
        itens.sort_by(|a, b| {
            let (a, b) = (&a.caixa, &b.caixa);
            a.y0.total_cmp(&b.y0).then(a.x0.total_cmp(&b.x0))
        });
        out.extend(itens);
        return;
    };
    let (antes, depois): (Vec<Item>, Vec<Item>) = itens.into_iter().partition(|i| {
        let c = &i.caixa;
        (if vertical { c.x1 } else { c.y1 }) <= onde
    });
    ordenar(antes, largura, fundo + 1, out);
    ordenar(depois, largura, fundo + 1, out);
}

/// Onde começa a faixa vazia entre duas colunas de verdade: largas e lado a lado.
fn entre_colunas(itens: &[Item], largura: f32) -> Option<f32> {
    let coluna = |da_esquerda: bool, x: f32| {
        let caixas = itens.iter().map(|i| i.caixa);
        let deste = caixas.filter(|c| (c.x1 <= x) == da_esquerda);
        let n = deste.clone().count();
        let c = deste.reduce(|a, b| a.unir(&b))?;
        (n >= 2 && c.largura() >= largura * 0.2).then_some(c)
    };
    let mut faixas = vazios(itens, |c| (c.x0, c.x1));
    faixas.retain(|(x, tamanho)| {
        *tamanho >= largura * 0.02
            && coluna(true, *x)
                .zip(coluna(false, *x))
                .is_some_and(|(e, d)| e.y0 < d.y1 && d.y0 < e.y1)
    });
    faixas.sort_by(|a, b| b.1.total_cmp(&a.1));
    faixas.first().map(|f| f.0)
}

/// As faixas em que nada toca, no eixo que `lados` escolhe: onde começam e o tamanho.
fn vazios(itens: &[Item], lados: impl Fn(&Caixa) -> (f32, f32)) -> Vec<(f32, f32)> {
    let mut ls: Vec<(f32, f32)> = itens.iter().map(|i| lados(&i.caixa)).collect();
    ls.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = Vec::new();
    let mut fim = f32::INFINITY;
    for (de, ate) in ls {
        if de > fim {
            out.push((fim, de - fim));
        }
        fim = if fim.is_finite() { fim.max(ate) } else { ate };
    }
    out
}

/// Linhas seguidas da mesma letra e quase coladas formam um parágrafo.
fn paragrafos(ordem: Vec<Item>) -> String {
    let mut out: Vec<Item> = Vec::new();
    for i in ordem {
        let segue = out.last().is_some_and(|a: &Item| {
            let vao = i.caixa.y0 - a.caixa.y1;
            let altura = i.caixa.altura();
            let mesma = matches!((a.corrida, i.corrida), (Some(x), Some(y)) if (x - y).abs() < 1.0);
            mesma
                && (-altura * 0.5..altura * 0.6).contains(&vao)
                && i.caixa.y0 > a.caixa.y0
                && i.caixa.x0 < a.caixa.x1
                && a.caixa.x0 < i.caixa.x1
                && legenda(&i.texto).is_none()
                && !i.texto.starts_with(['•', '–', '—', '▪', '●'])
        });
        match out.last_mut().filter(|_| segue) {
            Some(a) => {
                a.caixa = a.caixa.unir(&i.caixa);
                a.texto = format!("{} {}", a.texto, i.texto);
            }
            None => out.push(i),
        }
    }
    let textos: Vec<String> = out.into_iter().map(|i| i.texto).collect();
    textos.join("\n\n")
}

/// Põe `#` nos títulos da página. O título pode ocupar mais de uma linha do texto.
fn com_titulos(texto: &str, titulos: &[&Titulo]) -> String {
    let mut linhas: Vec<String> = texto.lines().map(str::to_string).collect();
    let mut de = 0;
    for t in titulos {
        let alvo = junto(&t.texto);
        let achado = (de..linhas.len()).find_map(|i| Some((i, casa(&linhas[i..], &alvo)?)));
        let Some((i, n)) = achado else { continue };
        let novo = format!("\n{} {alvo}\n", "#".repeat(t.nivel));
        linhas.splice(i..i + n, [novo]);
        de = i + 1;
    }
    if de == 0 {
        return texto.to_string();
    }
    linhas.join("\n").trim_start_matches('\n').to_string()
}

/// Quantas linhas, a partir da primeira, formam exatamente o `alvo`.
fn casa(linhas: &[String], alvo: &str) -> Option<usize> {
    if linhas.first()?.trim().is_empty() {
        return None;
    }
    let mut lido = String::new();
    for (n, l) in linhas.iter().enumerate() {
        lido = junto(&format!("{lido} {l}"));
        if lido == alvo {
            return Some(n + 1);
        }
        if !alvo.starts_with(&lido) {
            return None;
        }
    }
    None
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::pdf_xml::testes::linha;

    fn pagina(linhas: Vec<Linha>, imagens: Vec<Imagem>) -> Pagina {
        Pagina {
            largura: 600.0,
            altura: 800.0,
            linhas,
            imagens,
        }
    }

    fn imagem(x0: f32, y0: f32, x1: f32, y1: f32) -> Imagem {
        Imagem {
            caixa: Caixa { x0, y0, x1, y1 },
            arquivo: "fig.png".into(),
        }
    }

    #[test]
    fn pagina_sem_nada_sai_identica() {
        let p = pagina(vec![linha("Um só parágrafo.", 10.0, 200.0, 10.0)], vec![]);
        let (t, a) = compor("Um  só\nparágrafo.\n\n\x0c", &[p]);
        assert_eq!(t, "Um  só\nparágrafo.\n\n");
        assert!(a.is_empty());
    }

    #[test]
    fn duas_colunas_saem_uma_depois_da_outra_com_a_figura_no_lugar() {
        let linhas = vec![
            linha("Esquerda um", 10.0, 280.0, 10.0),
            linha("Direita um", 320.0, 590.0, 10.0),
            linha("segue um", 10.0, 280.0, 22.0),
            linha("segue outro", 320.0, 590.0, 22.0),
            linha("Fim da esquerda", 10.0, 280.0, 60.0),
        ];
        let p = pagina(linhas, vec![imagem(320.0, 60.0, 500.0, 200.0)]);
        let (t, a) = compor(
            "Esquerda um segue um Direita um segue outro Fim da esquerda",
            &[p],
        );
        let esperado = format!(
            "Esquerda um segue um\n\nFim da esquerda\n\nDireita um segue outro\n\n{}",
            vaga(0)
        );
        assert_eq!(t, esperado);
        assert_eq!(a, ["fig.png"]);
    }

    #[test]
    fn tabela_entra_no_meio_do_texto() {
        let mut linhas = vec![linha("Antes da tabela.", 10.0, 200.0, 10.0)];
        for (i, (a, b)) in [("Item", "Valor"), ("Aluguel", "100"), ("Luz", "20")]
            .into_iter()
            .enumerate()
        {
            let y = 50.0 + 15.0 * i as f32;
            linhas.push(linha(a, 10.0, 60.0, y));
            linhas.push(linha(b, 200.0, 240.0, y));
        }
        linhas.push(linha("Depois da tabela.", 10.0, 200.0, 140.0));
        let (t, _) = compor(
            "Antes da tabela. Depois da tabela.",
            &[pagina(linhas, vec![])],
        );
        assert!(t.starts_with("Antes da tabela.\n\n|"), "{t}");
        assert!(t.contains("| Aluguel | 100 |"), "{t}");
        assert!(t.ends_with("|\n\nDepois da tabela."), "{t}");
    }

    #[test]
    fn todos_os_titulos_da_pagina_ganham_marca() {
        let mut linhas = vec![
            linha("Introdução geral", 10.0, 200.0, 10.0),
            linha("Prazos e multas do contrato", 10.0, 200.0, 100.0),
        ];
        linhas.iter_mut().for_each(|l| l.tamanho = 20.0);
        linhas.push(linha(&"corpo do texto ".repeat(9), 10.0, 500.0, 40.0));
        let texto = "Introdução geral\ncorpo\n\nPrazos e multas\ndo contrato\nmais";
        let (t, _) = compor(texto, &[pagina(linhas, vec![])]);
        assert!(t.starts_with("# Introdução geral\n\ncorpo"), "{t}");
        assert!(
            t.contains("\n\n# Prazos e multas do contrato\n\nmais"),
            "{t}"
        );
    }

    #[test]
    fn logotipo_repetido_nao_vira_figura() {
        let p = pagina(vec![], vec![imagem(10.0, 10.0, 130.0, 100.0)]);
        let (t, a) = compor("Um\x0cDois\x0cTrês", &[p.clone(), p.clone(), p]);
        assert!(a.is_empty());
        assert_eq!(t, "Um\x0cDois\x0cTrês");
    }

    #[test]
    fn numero_de_paginas_diferente_nao_mexe() {
        let (t, a) = compor("Um\x0cDois", &[pagina(vec![], vec![])]);
        assert_eq!(t, "Um\x0cDois");
        assert!(a.is_empty());
    }

    #[test]
    fn remontagem_que_perde_texto_nao_vale() {
        let p = pagina(vec![], vec![imagem(10.0, 10.0, 200.0, 200.0)]);
        let (t, _) = compor("Texto que o outro programa não viu.", &[p]);
        assert_eq!(
            t,
            format!("Texto que o outro programa não viu.\n\n{}", vaga(0))
        );
    }
}
