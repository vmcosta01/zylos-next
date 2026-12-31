//! Marca trocas de texto dentro de um parágrafo, como o controle de alterações do Word, sem mexer
//! nas marcas dos outros (F83.2).
//!
//! As posições contam chars do texto atual do parágrafo: como ele fica com tudo aceito.

use crate::diferenca::Troca;
use crate::xml::{escapar, Elemento, No};

const CAMPO: &str =
    "o trecho passa por uma referência automática ou nota do Word; mude só o texto em volta";

/// Quem assina as marcas novas.
pub struct Tinta {
    pub autor: String,
    /// Data e hora ISO, como o Word grava.
    pub data: String,
    pub proximo_id: u64,
}

impl Tinta {
    /// Gasta um id de marca.
    pub fn id(&mut self) -> String {
        let id = self.proximo_id.to_string();
        self.proximo_id += 1;
        id
    }

    /// Um elemento vazio com id, autor e data.
    pub fn marca(&mut self, nome: &str) -> Elemento {
        let id = self.id();
        Elemento::novo(nome)
            .com("w:id", &id)
            .com("w:author", &self.autor)
            .com("w:date", &self.data)
    }

    fn minha(&self, e: &Elemento) -> bool {
        e.attr("w:author").as_ref() == Some(&self.autor)
            && e.attr("w:date").as_ref() == Some(&self.data)
    }
}

/// Elementos que guardam runs que fazem parte do texto atual.
fn recipiente(nome: &str) -> bool {
    matches!(
        nome,
        "w:ins"
            | "w:moveTo"
            | "w:hyperlink"
            | "w:smartTag"
            | "w:sdt"
            | "w:sdtContent"
            | "w:fldSimple"
    )
}

/// O texto do parágrafo com tudo aceito.
pub fn texto_atual(e: &Elemento) -> String {
    let mut saida = String::new();
    for filho in e.elementos() {
        if filho.nome == "w:r" {
            saida.extend(filho.elementos().filter_map(texto_da_parte));
        } else if recipiente(&filho.nome) {
            saida.push_str(&texto_atual(filho));
        }
    }
    saida
}

/// O texto de uma parte de run; None para o que não é texto.
fn texto_da_parte(parte: &Elemento) -> Option<String> {
    match parte.nome.as_str() {
        "w:t" => Some(parte.texto()),
        "w:tab" => Some("\t".to_string()),
        "w:br" | "w:cr" => Some("\n".to_string()),
        "w:noBreakHyphen" => Some("\u{2011}".to_string()),
        _ => None,
    }
}

fn tamanho(no: &No) -> usize {
    match no {
        No::Elemento(e) if e.nome == "w:r" => e
            .elementos()
            .filter_map(texto_da_parte)
            .map(|t| t.chars().count())
            .sum(),
        No::Elemento(e) if recipiente(&e.nome) => e.filhos.iter().map(tamanho).sum(),
        _ => 0,
    }
}

fn no_texto(nome: &str, texto: &str) -> No {
    let mut t = Elemento::novo(nome).com("xml:space", "preserve");
    t.filhos.push(No::Texto(escapar(texto)));
    No::Elemento(t)
}

/// Garante que a posição cai entre dois runs, partindo o run que a contém.
fn partir(filhos: &mut Vec<No>, pos: usize) {
    let mut lidos = 0;
    let mut novos = Vec::with_capacity(filhos.len() + 1);
    for no in std::mem::take(filhos) {
        let peso = tamanho(&no);
        let dentro = lidos < pos && pos < lidos + peso;
        match no {
            No::Elemento(run) if dentro && run.nome == "w:r" => {
                let (a, b) = partir_run(run, pos - lidos);
                novos.extend([No::Elemento(a), No::Elemento(b)]);
            }
            No::Elemento(mut e) if dentro => {
                partir(&mut e.filhos, pos - lidos);
                novos.push(No::Elemento(e));
            }
            outro => novos.push(outro),
        }
        lidos += peso;
    }
    *filhos = novos;
}

fn partir_run(run: Elemento, pos: usize) -> (Elemento, Elemento) {
    let vazio = |e: &Elemento| Elemento {
        nome: e.nome.clone(),
        atributos: e.atributos.clone(),
        filhos: e
            .filho("w:rPr")
            .cloned()
            .map(No::Elemento)
            .into_iter()
            .collect(),
    };
    let (mut a, mut b) = (vazio(&run), vazio(&run));
    let mut lidos = 0;
    for no in run.filhos {
        let No::Elemento(parte) = no else { continue };
        if parte.nome == "w:rPr" {
            continue;
        }
        let texto = texto_da_parte(&parte).unwrap_or_default();
        let peso = texto.chars().count();
        if lidos < pos && pos < lidos + peso {
            let antes: String = texto.chars().take(pos - lidos).collect();
            let depois: String = texto.chars().skip(pos - lidos).collect();
            a.filhos.push(no_texto("w:t", &antes));
            b.filhos.push(no_texto("w:t", &depois));
        } else if lidos + peso <= pos {
            a.filhos.push(No::Elemento(parte));
        } else {
            b.filhos.push(No::Elemento(parte));
        }
        lidos += peso;
    }
    (a, b)
}

/// Divide um recipiente em dois numa fronteira entre runs. A segunda metade ganha id novo.
fn dividir(e: Elemento, pos: usize, t: &mut Tinta) -> (Elemento, Elemento) {
    let mut a = Elemento {
        nome: e.nome,
        atributos: e.atributos,
        filhos: Vec::new(),
    };
    let mut b = a.clone();
    if let Some(id) = b.atributos.iter_mut().find(|(nome, _)| nome == "w:id") {
        id.1 = t.id();
    }
    let mut lidos = 0;
    for no in e.filhos {
        let peso = tamanho(&no);
        if lidos + peso <= pos {
            a.filhos.push(no);
        } else if lidos >= pos {
            b.filhos.push(no);
        } else if let No::Elemento(dentro) = no {
            let (x, y) = dividir(dentro, pos - lidos, t);
            a.filhos.push(No::Elemento(x));
            b.filhos.push(No::Elemento(y));
        }
        lidos += peso;
    }
    (a, b)
}

/// Marca as trocas no parágrafo. Se alguma não couber, devolve o motivo e não muda nada.
pub fn marcar(p: &mut Elemento, trocas: &[Troca], t: &mut Tinta) -> Result<(), String> {
    let mut novo = p.clone();
    let total = texto_atual(p).chars().count();
    for troca in trocas.iter().rev() {
        if troca.inicio > troca.fim || troca.fim > total {
            return Err("a troca passa do fim do parágrafo".to_string());
        }
        let formato = formato_em(&novo, troca.inicio, troca.fim > troca.inicio);
        partir(&mut novo.filhos, troca.inicio);
        partir(&mut novo.filhos, troca.fim);
        excluir_faixa(&mut novo, troca.inicio, troca.fim, t)?;
        if !troca.novo.is_empty() {
            let mut ins = t.marca("w:ins");
            ins.filhos.push(run(&troca.novo, formato));
            // Com o texto velho já fora da conta, o novo entra onde ele começava.
            por(
                &mut novo.filhos,
                troca.inicio,
                No::Elemento(ins),
                Lugar::Marca,
                t,
            )?;
        }
    }
    *p = novo;
    Ok(())
}

/// Um run com o texto e a formatação dados.
pub fn run(texto: &str, formato: Option<Elemento>) -> No {
    let mut r = Elemento::novo("w:r");
    r.filhos.extend(formato.map(No::Elemento));
    let mut corrido = String::new();
    for c in texto.chars() {
        let nome = match c {
            '\t' => "w:tab",
            '\n' => "w:br",
            _ => {
                corrido.push(c);
                continue;
            }
        };
        if !corrido.is_empty() {
            r.filhos
                .push(no_texto("w:t", &std::mem::take(&mut corrido)));
        }
        r.filhos.push(No::Elemento(Elemento::novo(nome)));
    }
    if !corrido.is_empty() {
        r.filhos.push(no_texto("w:t", &corrido));
    }
    No::Elemento(r)
}

/// A formatação do texto novo: a do texto trocado ou, na inserção, a do texto logo antes.
pub fn formato_em(p: &Elemento, pos: usize, troca: bool) -> Option<Elemento> {
    let alvo = if troca { pos } else { pos.saturating_sub(1) };
    let mut lidos = 0;
    let mut rpr = run_em(p, alvo, &mut lidos)?.filho("w:rPr")?.clone();
    rpr.filhos.retain(|n| {
        !matches!(n, No::Elemento(e) if matches!(e.nome.as_str(), "w:rPrChange" | "w:ins" | "w:del"))
    });
    Some(rpr)
}

fn run_em<'a>(e: &'a Elemento, alvo: usize, lidos: &mut usize) -> Option<&'a Elemento> {
    for no in &e.filhos {
        let No::Elemento(filho) = no else { continue };
        let peso = tamanho(no);
        if alvo < *lidos + peso {
            if filho.nome == "w:r" {
                return Some(filho);
            }
            return run_em(filho, alvo, lidos);
        }
        *lidos += peso;
    }
    None
}

/// O que a exclusão carrega enquanto desce pelos recipientes.
struct Faixa {
    inicio: usize,
    fim: usize,
    lidos: usize,
    /// Campos do Word abertos neste ponto.
    campos: usize,
}

fn excluir_faixa(p: &mut Elemento, inicio: usize, fim: usize, t: &mut Tinta) -> Result<(), String> {
    let mut faixa = Faixa {
        inicio,
        fim,
        lidos: 0,
        campos: 0,
    };
    excluir(&mut p.filhos, &mut faixa, false, t)
}

fn excluir(filhos: &mut Vec<No>, f: &mut Faixa, meu: bool, t: &mut Tinta) -> Result<(), String> {
    let mut novos = Vec::with_capacity(filhos.len());
    for no in std::mem::take(filhos) {
        let peso = tamanho(&no);
        let No::Elemento(mut e) = no else {
            novos.push(no);
            continue;
        };
        if recipiente(&e.nome) {
            let campo = usize::from(e.nome == "w:fldSimple");
            f.campos += campo;
            let meu = meu || (e.nome == "w:ins" && t.minha(&e));
            excluir(&mut e.filhos, f, meu, t)?;
            f.campos -= campo;
            let esvaziou = peso > 0 && !e.filhos.iter().any(|n| matches!(n, No::Elemento(_)));
            if !esvaziou {
                novos.push(No::Elemento(e));
            }
            continue;
        }
        if e.nome == "w:r" {
            for campo in e.elementos().filter(|x| x.nome == "w:fldChar") {
                match campo.attr("w:fldCharType").as_deref() {
                    Some("begin") => f.campos += 1,
                    Some("end") => f.campos = f.campos.saturating_sub(1),
                    _ => {}
                }
            }
        }
        let fora = peso == 0 || f.lidos < f.inicio || f.lidos + peso > f.fim;
        f.lidos += peso;
        if fora {
            novos.push(No::Elemento(e));
            continue;
        }
        let nota = |x: &Elemento| {
            matches!(
                x.nome.as_str(),
                "w:footnoteReference" | "w:endnoteReference" | "w:fldChar" | "w:instrText"
            )
        };
        if f.campos > 0 || e.elementos().any(nota) {
            return Err(CAMPO.to_string());
        }
        if !meu {
            novos.push(riscar(e, t));
        }
    }
    *filhos = novos;
    Ok(())
}

/// Embrulha o run num w:del.
fn riscar(mut run: Elemento, t: &mut Tinta) -> No {
    for no in &mut run.filhos {
        if let No::Elemento(parte) = no {
            match parte.nome.as_str() {
                "w:t" => parte.nome = "w:delText".to_string(),
                "w:instrText" => parte.nome = "w:delInstrText".to_string(),
                _ => {}
            }
        }
    }
    let mut del = t.marca("w:del");
    del.filhos.push(No::Elemento(run));
    No::Elemento(del)
}

/// Risca o parágrafo inteiro, com campos e notas.
pub fn riscar_tudo(e: &mut Elemento, t: &mut Tinta) {
    for no in std::mem::take(&mut e.filhos) {
        match no {
            No::Elemento(run) if run.nome == "w:r" => e.filhos.push(riscar(run, t)),
            No::Elemento(dentro) if dentro.nome == "w:ins" && t.minha(&dentro) => {}
            No::Elemento(mut dentro) if recipiente(&dentro.nome) => {
                riscar_tudo(&mut dentro, t);
                e.filhos.push(No::Elemento(dentro));
            }
            outro => e.filhos.push(outro),
        }
    }
}

/// Como um nó entra numa posição.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Lugar {
    /// Uma marca de texto novo: depois do que riscamos ali e nunca dentro da marca de outro.
    Marca,
    /// O começo de um comentário: antes do que riscamos ali.
    Comeco,
    /// O fim de um comentário: depois de tudo o que marcamos ali.
    Fim,
}

/// Põe o nó na posição, fora de campos do Word.
fn por(
    filhos: &mut Vec<No>,
    pos: usize,
    novo: No,
    lugar: Lugar,
    t: &mut Tinta,
) -> Result<(), String> {
    let mut lidos = 0;
    let mut campos = 0usize;
    let mut vaga = None;
    for (i, no) in filhos.iter().enumerate() {
        let peso = tamanho(no);
        let texto_nosso =
            |e: &Elemento| e.nome == "w:del" || e.elementos().any(|x| x.nome == "w:del");
        let depois_deste = match no {
            No::Elemento(e) if e.nome == "w:pPr" => true,
            No::Elemento(e) if peso == 0 && lidos == pos && texto_nosso(e) => {
                lugar != Lugar::Comeco
            }
            _ => false,
        };
        if lidos == pos && campos == 0 && vaga.is_none() && !depois_deste {
            vaga = Some(i);
        }
        if depois_deste {
            vaga = None;
        }
        if lidos < pos && pos < lidos + peso {
            return por_dentro(filhos, i, pos - lidos, novo, lugar, t);
        }
        if let No::Elemento(e) = no {
            for campo in e.elementos().filter(|x| x.nome == "w:fldChar") {
                match campo.attr("w:fldCharType").as_deref() {
                    Some("begin") => campos += 1,
                    Some("end") => campos = campos.saturating_sub(1),
                    _ => {}
                }
            }
        }
        lidos += peso;
    }
    if vaga.is_none() && campos == 0 && lidos == pos {
        vaga = Some(filhos.len());
    }
    let vaga = vaga.ok_or(CAMPO)?;
    filhos.insert(vaga, novo);
    Ok(())
}

/// A posição cai no meio do filho `i`, que é um recipiente.
fn por_dentro(
    filhos: &mut Vec<No>,
    i: usize,
    pos: usize,
    novo: No,
    lugar: Lugar,
    t: &mut Tinta,
) -> Result<(), String> {
    let Some(No::Elemento(e)) = filhos.get_mut(i) else {
        return Err(CAMPO.to_string());
    };
    if e.nome == "w:fldSimple" {
        return Err(CAMPO.to_string());
    }
    let revisao = matches!(e.nome.as_str(), "w:ins" | "w:moveTo");
    if lugar != Lugar::Marca || !revisao {
        return por(&mut e.filhos, pos, novo, lugar, t);
    }
    // Uma inclusão não pode ficar dentro de outra: a do outro autor vira duas.
    let inteira = std::mem::replace(e, Elemento::novo("w:ins"));
    let (a, b) = dividir(inteira, pos, t);
    filhos.splice(i..=i, [No::Elemento(a), novo, No::Elemento(b)]);
    Ok(())
}

/// Garante fronteira de run nas pontas do trecho e põe um nó em cada uma (o comentário).
pub fn cercar(
    p: &mut Elemento,
    inicio: usize,
    fim: usize,
    nos: [No; 2],
    t: &mut Tinta,
) -> Result<(), String> {
    let [abre, fecha] = nos;
    partir(&mut p.filhos, inicio);
    partir(&mut p.filhos, fim);
    por(&mut p.filhos, fim, fecha, Lugar::Fim, t)?;
    por(&mut p.filhos, inicio, abre, Lugar::Comeco, t)
}
