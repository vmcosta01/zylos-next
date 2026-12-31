//! Aceita ou recusa, no próprio XML, as marcas de alteração de um autor, como os botões do Word
//! (F83.2). As marcas dos outros ficam como estão.

use crate::xml::{Elemento, No};

/// De quem são as marcas a resolver; None vale para qualquer um.
#[derive(Debug, Clone, Copy, Default)]
pub struct Filtro<'a> {
    pub autor: Option<&'a str>,
    pub data: Option<&'a str>,
}

impl Filtro<'_> {
    fn casa(&self, marca: &Elemento) -> bool {
        let Some(autor) = marca.attr("w:author") else {
            return false;
        };
        self.autor.is_none_or(|a| a == autor)
            && self
                .data
                .is_none_or(|d| marca.attr("w:date").as_deref() == Some(d))
    }
}

/// Resolve as marcas que casam com o filtro em toda a árvore.
pub fn resolver(raiz: &mut Elemento, f: &Filtro, aceitar: bool) {
    marcas(raiz, f, aceitar);
    fins(raiz, f, aceitar);
    let mut ids = Vec::new();
    colher_movimentos(raiz, f, &mut ids);
    tirar(raiz, &|e| {
        let marcador = e.nome.starts_with("w:moveFromRange") || e.nome.starts_with("w:moveToRange");
        marcador && e.attr("w:id").is_some_and(|id| ids.contains(&id))
    });
}

/// Se o conteúdo da marca fica (Some(true)), some (Some(false)) ou não é marca de conteúdo.
fn fica(nome: &str, aceitar: bool) -> Option<bool> {
    match nome {
        "w:ins" | "w:moveTo" => Some(aceitar),
        "w:del" | "w:moveFrom" => Some(!aceitar),
        _ => None,
    }
}

fn mudanca_de_formato(nome: &str) -> bool {
    matches!(
        nome,
        "w:rPrChange"
            | "w:pPrChange"
            | "w:sectPrChange"
            | "w:tblPrChange"
            | "w:trPrChange"
            | "w:tcPrChange"
            | "w:tblPrExChange"
            | "w:tblGridChange"
    )
}

fn marcas(e: &mut Elemento, f: &Filtro, aceitar: bool) {
    // Aqui w:ins e w:del são vazios e falam do parágrafo ou da linha: são de `fins`.
    let de_fim = matches!(e.nome.as_str(), "w:rPr" | "w:trPr");
    let mut antigo = None;
    for no in std::mem::take(&mut e.filhos) {
        let No::Elemento(mut filho) = no else {
            e.filhos.push(no);
            continue;
        };
        marcas(&mut filho, f, aceitar);
        if !f.casa(&filho) {
            e.filhos.push(No::Elemento(filho));
        } else if mudanca_de_formato(&filho.nome) {
            if !aceitar {
                let velho = filho.elementos().next();
                antigo = Some(velho.map(|v| v.filhos.clone()).unwrap_or_default());
            }
        } else {
            match fica(&filho.nome, aceitar) {
                Some(true) if !de_fim => {
                    if filho.nome == "w:del" {
                        desriscar(&mut filho);
                    }
                    e.filhos.append(&mut filho.filhos);
                }
                Some(false) if !de_fim => {}
                _ => e.filhos.push(No::Elemento(filho)),
            }
        }
    }
    if let Some(antigo) = antigo {
        voltar_formato(e, antigo);
    }
}

/// O texto riscado volta a ser texto.
fn desriscar(e: &mut Elemento) {
    for no in &mut e.filhos {
        let No::Elemento(filho) = no else { continue };
        match filho.nome.as_str() {
            "w:del" => {}
            "w:delText" => filho.nome = "w:t".to_string(),
            "w:delInstrText" => filho.nome = "w:instrText".to_string(),
            _ => desriscar(filho),
        }
    }
}

/// Troca as propriedades pelas antigas. O que o estado antigo não traz fica: as marcas de fim, a
/// formatação do fim do parágrafo, a seção e os cabeçalhos dela.
fn voltar_formato(e: &mut Elemento, antigo: Vec<No>) {
    let guardar: &[&str] = match e.nome.as_str() {
        "w:pPr" => &["w:rPr", "w:sectPr"],
        "w:sectPr" => &["w:headerReference", "w:footerReference"],
        _ => &["w:ins", "w:del", "w:moveFrom", "w:moveTo"],
    };
    let mut guardados = std::mem::take(&mut e.filhos);
    guardados.retain(|n| matches!(n, No::Elemento(x) if guardar.contains(&x.nome.as_str())));
    // Na ordem do esquema, só em w:pPr e w:trPr o que se guarda vem depois.
    let no_fim = matches!(e.nome.as_str(), "w:pPr" | "w:trPr");
    let (primeiro, segundo) = if no_fim {
        (antigo, guardados)
    } else {
        (guardados, antigo)
    };
    e.filhos = primeiro;
    e.filhos.extend(segundo);
}

/// Resolve as marcas de fim de parágrafo e de linha de tabela.
fn fins(e: &mut Elemento, f: &Filtro, aceitar: bool) {
    let mut filhos = std::mem::take(&mut e.filhos);
    for no in &mut filhos {
        if let No::Elemento(filho) = no {
            fins(filho, f, aceitar);
        }
    }
    let seguidos = tem_paragrafo_seguinte(&filhos);
    let mut havia_linha = false;
    // Conteúdo dos parágrafos cujo fim sumiu: continua no parágrafo seguinte.
    let mut pendente: Option<Vec<No>> = None;
    for (no, seguido) in filhos.into_iter().zip(seguidos) {
        match no {
            No::Elemento(mut p) if p.nome == "w:p" => {
                let some = fim_some(&mut p, "w:pPr", f, aceitar);
                if some && seguido && !tem_secao(&p) {
                    p.filhos.retain(|n| !e_propriedade(n));
                    pendente.get_or_insert_default().append(&mut p.filhos);
                    continue;
                }
                let vazio = p.filhos.iter().all(e_propriedade);
                if some && vazio && pendente.is_none() && e.nome == "w:body" && !tem_secao(&p) {
                    continue;
                }
                if let Some(antes) = pendente.take() {
                    let depois_do_ppr = usize::from(p.filhos.first().is_some_and(e_propriedade));
                    p.filhos.splice(depois_do_ppr..depois_do_ppr, antes);
                }
                e.filhos.push(No::Elemento(p));
            }
            No::Elemento(mut tr) if tr.nome == "w:tr" => {
                havia_linha = true;
                if !fim_some(&mut tr, "w:trPr", f, aceitar) {
                    e.filhos.push(No::Elemento(tr));
                }
            }
            No::Elemento(tbl) if tbl.nome == "w:tbl" && tbl.filhos.is_empty() => {}
            outro => match &mut pendente {
                Some(p) if !p.is_empty() => p.push(outro),
                _ => e.filhos.push(outro),
            },
        }
    }
    let sem_linha = |n: &No| !matches!(n, No::Elemento(x) if x.nome == "w:tr" || x.nome == "w:sdt");
    if havia_linha && e.nome == "w:tbl" && e.filhos.iter().all(sem_linha) {
        e.filhos.clear();
    }
}

fn e_propriedade(no: &No) -> bool {
    matches!(no, No::Elemento(e) if e.nome == "w:pPr")
}

fn tem_secao(p: &Elemento) -> bool {
    p.filho("w:pPr")
        .is_some_and(|ppr| ppr.filho("w:sectPr").is_some())
}

/// Para cada nó, se há um parágrafo adiante separado só por marcadores.
pub(crate) fn tem_paragrafo_seguinte(filhos: &[No]) -> Vec<bool> {
    let mut seguinte = false;
    let mut saida: Vec<bool> = filhos
        .iter()
        .rev()
        .map(|no| {
            let agora = seguinte;
            if let No::Elemento(e) = no {
                let marcador = matches!(
                    e.nome.as_str(),
                    "w:bookmarkStart"
                        | "w:bookmarkEnd"
                        | "w:commentRangeStart"
                        | "w:commentRangeEnd"
                        | "w:moveFromRangeStart"
                        | "w:moveFromRangeEnd"
                        | "w:moveToRangeStart"
                        | "w:moveToRangeEnd"
                );
                seguinte = e.nome == "w:p" || (marcador && seguinte);
            }
            agora
        })
        .collect();
    saida.reverse();
    saida
}

/// Tira as marcas de fim que casam e diz se o fim (ou a linha) some.
fn fim_some(e: &mut Elemento, propriedades: &str, f: &Filtro, aceitar: bool) -> bool {
    let Some(props) = e.filho_mut(propriedades) else {
        return false;
    };
    let mut some = false;
    let mut limpar = |marcas: &mut Elemento| {
        marcas.filhos.retain(|n| match n {
            No::Elemento(m) if f.casa(m) => match fica(&m.nome, aceitar) {
                Some(fica) => {
                    some |= !fica;
                    false
                }
                None => true,
            },
            _ => true,
        });
        marcas.filhos.is_empty()
    };
    if propriedades == "w:trPr" {
        limpar(props);
        return some;
    }
    let ficou_vazio = props.filho_mut("w:rPr").is_some_and(limpar);
    if ficou_vazio {
        props
            .filhos
            .retain(|n| !matches!(n, No::Elemento(x) if x.nome == "w:rPr"));
    }
    some
}

fn colher_movimentos(e: &Elemento, f: &Filtro, ids: &mut Vec<String>) {
    for filho in e.elementos() {
        let comeco = matches!(
            filho.nome.as_str(),
            "w:moveFromRangeStart" | "w:moveToRangeStart"
        );
        if comeco && f.casa(filho) {
            ids.extend(filho.attr("w:id"));
        }
        colher_movimentos(filho, f, ids);
    }
}

/// Tira da árvore os elementos que casam.
fn tirar(e: &mut Elemento, casa: &dyn Fn(&Elemento) -> bool) {
    e.filhos
        .retain(|n| !matches!(n, No::Elemento(x) if casa(x)));
    for no in &mut e.filhos {
        if let No::Elemento(filho) = no {
            tirar(filho, casa);
        }
    }
}

/// Tira do texto as âncoras dos comentários com estes ids.
pub fn tirar_comentarios(raiz: &mut Elemento, ids: &[String]) {
    let meu = |e: &Elemento| e.attr("w:id").is_some_and(|id| ids.contains(&id));
    tirar(raiz, &|e| match e.nome.as_str() {
        "w:commentRangeStart" | "w:commentRangeEnd" => meu(e),
        "w:r" => e
            .elementos()
            .any(|x| x.nome == "w:commentReference" && meu(x)),
        _ => false,
    });
}
