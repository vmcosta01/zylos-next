//! Devolve o contrato com as mudanças marcadas em nome do advogado (F83.2).
//!
//! Cada pedido acha o lugar pelo texto. Saem dois arquivos: o marcado, com inclusões, exclusões e
//! comentários do Word, e o limpo, com as nossas marcas aceitas. As marcas dos outros não mudam.

use crate::diferenca::{casar, trocas};
use crate::marcar::{cercar, formato_em, marcar, riscar_tudo, run, texto_atual, Tinta};
use crate::pacote::Pacote;
use crate::resolver::{resolver, tem_paragrafo_seguinte, tirar_comentarios, Filtro};
use crate::vista::{linhas, Linha, Versao};
use crate::xml::{escrever, Elemento, No, Xml};
use serde::{Deserialize, Serialize};

const DOCUMENTO: &str = "word/document.xml";
const COMENTARIOS: &str = "word/comments.xml";
const RELACOES: &str = "word/_rels/document.xml.rels";
const RELACOES_NS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const TIPOS: &str = "[Content_Types].xml";
const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const TIPO_COMENTARIOS: &str =
    "application/vnd.openxmlformats-officedocument.wordprocessingml.comments+xml";
const RELACAO_COMENTARIOS: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/comments";

/// O que fazer com o trecho achado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Acao {
    /// Troca o trecho por `texto`; só as palavras que mudam ficam marcadas.
    Trocar,
    /// Inclui `texto` como parágrafo novo depois do parágrafo do trecho.
    Incluir,
    /// Exclui o parágrafo inteiro do trecho.
    Excluir,
    /// Só comenta o trecho.
    Comentar,
}

/// Uma mudança pedida.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pedido {
    pub acao: Acao,
    /// Texto exato, como está no contrato, que aparece uma vez só.
    pub trecho: String,
    #[serde(default)]
    pub texto: String,
    /// Comentário do Word ao lado da mudança (o motivo).
    #[serde(default)]
    pub comentario: String,
    /// No `incluir`, o parágrafo novo entra na numeração automática.
    #[serde(default)]
    pub numerar: bool,
}

/// Em nome de quem e quando as marcas são feitas.
#[derive(Debug, Clone)]
pub struct Assinatura {
    pub autor: String,
    /// Data e hora ISO em UTC, ex.: 2026-12-23T14:00:00Z.
    pub data: String,
}

/// Uma cláusula que mudou de número.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Renumerada {
    pub antes: String,
    pub depois: String,
    pub texto: String,
}

/// Os dois arquivos e o que aconteceu com os números.
#[derive(Debug, Clone)]
pub struct Editado {
    pub marcado: Vec<u8>,
    pub limpo: Vec<u8>,
    pub renumeradas: Vec<Renumerada>,
    /// Frases que citam por escrito um número que mudou e precisam de conferência.
    pub citam_numero_antigo: Vec<String>,
}

/// Aplica os pedidos em ordem. Um pedido que não cabe interrompe tudo e diz por quê. Mudança de
/// número de cláusula só passa com `pode_renumerar`.
pub fn editar(
    bytes: &[u8],
    pedidos: &[Pedido],
    assinatura: &Assinatura,
    pode_renumerar: bool,
) -> Result<Editado, String> {
    if pedidos.is_empty() {
        return Err("nenhuma mudança pedida".to_string());
    }
    let mut pacote = Pacote::abrir(bytes)?;
    let antes = linhas(&crate::leitura::ler(&pacote)?, Versao::Aceita);
    let mut documento = pacote.xml(DOCUMENTO)?.ok_or("falta word/document.xml")?;
    let comentarios = pacote.xml(COMENTARIOS)?;
    let maior = comentarios.iter().map(|x| maior_id(&x.raiz)).max();
    let mut editor = Editor {
        tinta: Tinta {
            autor: assinatura.autor.clone(),
            data: assinatura.data.clone(),
            proximo_id: maior_id(&documento.raiz).max(maior.unwrap_or(0)) + 1,
        },
        comentarios: Vec::new(),
    };
    for (i, pedido) in pedidos.iter().enumerate() {
        editor
            .aplicar(&mut documento.raiz, pedido)
            .map_err(|e| format!("mudança {} (\"{}\"): {e}", i + 1, comeco(&pedido.trecho)))?;
    }
    let ids: Vec<String> = editor
        .comentarios
        .iter()
        .filter_map(|c| c.attr("w:id"))
        .collect();

    let mut limpo = documento.clone();
    let nossas = Filtro {
        autor: Some(&assinatura.autor),
        data: Some(&assinatura.data),
    };
    resolver(&mut limpo.raiz, &nossas, true);
    tirar_comentarios(&mut limpo.raiz, &ids);
    let mut pacote_limpo = pacote.clone();
    pacote_limpo.por(DOCUMENTO, escrever(&limpo));

    pacote.por(DOCUMENTO, escrever(&documento));
    guardar_comentarios(&mut pacote, comentarios, editor.comentarios)?;

    let depois = linhas(&crate::leitura::ler(&pacote)?, Versao::Aceita);
    let renumeradas = renumeradas(&antes, &depois);
    if !renumeradas.is_empty() && !pode_renumerar {
        let lista: Vec<String> = renumeradas
            .iter()
            .take(10)
            .map(|r| format!("{} → {}", r.antes, r.depois))
            .collect();
        return Err(format!(
            "as mudanças trocam o número de {} cláusula(s) ({}); inclua sem numerar ou autorize \
             a renumeração",
            renumeradas.len(),
            lista.join(", ")
        ));
    }
    Ok(Editado {
        marcado: pacote.salvar()?,
        limpo: pacote_limpo.salvar()?,
        citam_numero_antigo: citam_numero(&depois, &renumeradas),
        renumeradas,
    })
}

struct Editor {
    tinta: Tinta,
    comentarios: Vec<Elemento>,
}

impl Editor {
    fn aplicar(&mut self, raiz: &mut Elemento, pedido: &Pedido) -> Result<(), String> {
        let corpo = raiz.filho_mut("w:body").ok_or("documento sem corpo")?;
        let precisa_de_texto = matches!(pedido.acao, Acao::Incluir);
        if precisa_de_texto && pedido.texto.trim().is_empty() {
            return Err("falta o texto a incluir".to_string());
        }
        let achado = achar(corpo, &pedido.trecho)?;
        let mut resta = achado.paragrafo;
        com_irmaos(corpo, &mut resta, &mut |irmaos, i| {
            self.no_paragrafo(irmaos, i, &achado, pedido)
        })
        .unwrap_or_else(|| Err("parágrafo não encontrado".to_string()))
    }

    fn no_paragrafo(
        &mut self,
        irmaos: &mut Vec<No>,
        i: usize,
        achado: &Achado,
        pedido: &Pedido,
    ) -> Result<(), String> {
        let seguido = tem_paragrafo_seguinte(irmaos).get(i) == Some(&true);
        let Some(No::Elemento(p)) = irmaos.get_mut(i) else {
            return Err("parágrafo não encontrado".to_string());
        };
        let (inicio, fim) = (achado.inicio, achado.fim);
        match pedido.acao {
            Acao::Comentar
                if pedido.comentario.trim().is_empty() && pedido.texto.trim().is_empty() =>
            {
                Err("falta o comentário".to_string())
            }
            Acao::Comentar if pedido.comentario.trim().is_empty() => {
                self.comentar(p, inicio, fim, &pedido.texto, false)
            }
            Acao::Comentar => self.comentar(p, inicio, fim, &pedido.comentario, false),
            Acao::Trocar => {
                let mut lista = trocas(&achado.trecho, &pedido.texto);
                if lista.is_empty() {
                    return Err("o texto novo é igual ao que já está lá".to_string());
                }
                for t in &mut lista {
                    t.inicio += inicio;
                    t.fim += inicio;
                }
                marcar(p, &lista, &mut self.tinta)?;
                let fim = inicio + pedido.texto.chars().count();
                self.comentar(p, inicio, fim, &pedido.comentario, false)
            }
            Acao::Excluir => {
                riscar_tudo(p, &mut self.tinta);
                if seguido && !tem_secao(p) {
                    let marca = self.tinta.marca("w:del");
                    marcar_fim(p, marca);
                }
                self.comentar(p, 0, 0, &pedido.comentario, true)
            }
            Acao::Incluir => {
                let novos = self.paragrafos_novos(p, pedido, seguido)?;
                irmaos.splice(i + 1..i + 1, novos.into_iter().map(No::Elemento));
                Ok(())
            }
        }
    }

    /// Os parágrafos novos, um por linha do texto, com o formato do parágrafo `p`.
    fn paragrafos_novos(
        &mut self,
        p: &mut Elemento,
        pedido: &Pedido,
        seguido: bool,
    ) -> Result<Vec<Elemento>, String> {
        let tamanho = texto_atual(p).chars().count();
        let formato = formato_em(p, tamanho, false);
        let mut ppr = p
            .filho("w:pPr")
            .cloned()
            .unwrap_or_else(|| Elemento::novo("w:pPr"));
        ppr.filhos.retain(|n| {
            !matches!(n, No::Elemento(e) if matches!(e.nome.as_str(), "w:sectPr" | "w:pPrChange"))
        });
        if let Some(rpr) = ppr.filho_mut("w:rPr") {
            rpr.filhos
                .retain(|n| !matches!(n, No::Elemento(e) if marca_de_fim(&e.nome)));
        }
        let mut novos = Vec::new();
        for linha in pedido
            .texto
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
        {
            let mut novo = Elemento::novo("w:p");
            let mut props = ppr.clone();
            // Sem parágrafo seguinte, recusar devolve ao parágrafo `p` as propriedades do último
            // novo: elas têm de ser as mesmas, com número e tudo.
            if !pedido.numerar && seguido {
                sem_numero(&mut props);
            }
            novo.filhos.push(No::Elemento(props));
            let mut ins = self.tinta.marca("w:ins");
            ins.filhos.push(run(linha, formato.clone()));
            novo.filhos.push(No::Elemento(ins));
            novos.push(novo);
        }
        // Recusar a inclusão junta o parágrafo novo, já vazio, com o seguinte. Sem seguinte, quem
        // ganha a marca é o fim do parágrafo de antes, e o último novo fica com o fim dele.
        let marcados = novos.len() - usize::from(!seguido);
        for novo in novos.iter_mut().take(marcados) {
            let marca = self.tinta.marca("w:ins");
            marcar_fim(novo, marca);
        }
        if !seguido {
            if tem_secao(p) {
                return Err("o parágrafo termina uma seção; escolha outro lugar".to_string());
            }
            let marca = self.tinta.marca("w:ins");
            marcar_fim(p, marca);
        }
        if let Some(primeiro) = novos.first_mut() {
            let fim = texto_atual(primeiro).chars().count();
            self.comentar(primeiro, 0, fim, &pedido.comentario, false)?;
        }
        Ok(novos)
    }

    fn comentar(
        &mut self,
        p: &mut Elemento,
        inicio: usize,
        fim: usize,
        texto: &str,
        riscado: bool,
    ) -> Result<(), String> {
        if texto.trim().is_empty() {
            return Ok(());
        }
        let mut comentario = self
            .tinta
            .marca("w:comment")
            .com("w:initials", &iniciais(&self.tinta.autor));
        let id = comentario.attr("w:id").unwrap_or_default();
        for linha in texto.lines() {
            let mut paragrafo = Elemento::novo("w:p");
            paragrafo.filhos.push(run(linha.trim(), None));
            comentario.filhos.push(No::Elemento(paragrafo));
        }
        self.comentarios.push(comentario);
        let ancora = |nome: &str| Elemento::novo(nome).com("w:id", &id);
        let mut referencia = Elemento::novo("w:r");
        referencia
            .filhos
            .push(No::Elemento(ancora("w:commentReference")));
        let abre = No::Elemento(ancora("w:commentRangeStart"));
        let fecha = No::Elemento(ancora("w:commentRangeEnd"));
        // Num parágrafo todo riscado a âncora também é riscada, e some junto ao aceitar.
        if riscado {
            let mut del = self.tinta.marca("w:del");
            del.filhos.push(No::Elemento(referencia));
            p.filhos.push(No::Elemento(del));
            return Ok(());
        }
        cercar(p, inicio, fim, [abre, fecha], &mut self.tinta)?;
        por_depois_do_fim(p, &id, No::Elemento(referencia));
        Ok(())
    }
}

/// Põe a referência logo depois do w:commentRangeEnd com este id.
fn por_depois_do_fim(e: &mut Elemento, id: &str, referencia: No) -> Option<No> {
    let fim = |n: &No| {
        matches!(n, No::Elemento(x)
            if x.nome == "w:commentRangeEnd" && x.attr("w:id").as_deref() == Some(id))
    };
    if let Some(i) = e.filhos.iter().position(fim) {
        e.filhos.insert(i + 1, referencia);
        return None;
    }
    let mut resta = Some(referencia);
    for no in &mut e.filhos {
        if let (No::Elemento(filho), Some(r)) = (no, resta.take()) {
            resta = por_depois_do_fim(filho, id, r);
        }
        resta.as_ref()?;
    }
    resta
}

fn marca_de_fim(nome: &str) -> bool {
    matches!(nome, "w:ins" | "w:del" | "w:moveFrom" | "w:moveTo")
}

fn tem_secao(p: &Elemento) -> bool {
    p.filho("w:pPr")
        .is_some_and(|x| x.filho("w:sectPr").is_some())
}

/// Marca o fim do parágrafo como incluído ou excluído, na ordem que o esquema pede.
fn marcar_fim(p: &mut Elemento, marca: Elemento) {
    if p.filho("w:pPr").is_none() {
        p.filhos.insert(0, No::Elemento(Elemento::novo("w:pPr")));
    }
    let Some(ppr) = p.filho_mut("w:pPr") else {
        return;
    };
    if ppr.filho("w:rPr").is_none() {
        let depois = |n: &No| matches!(n, No::Elemento(e) if matches!(e.nome.as_str(), "w:sectPr" | "w:pPrChange"));
        let lugar = ppr
            .filhos
            .iter()
            .position(depois)
            .unwrap_or(ppr.filhos.len());
        ppr.filhos
            .insert(lugar, No::Elemento(Elemento::novo("w:rPr")));
    }
    let Some(rpr) = ppr.filho_mut("w:rPr") else {
        return;
    };
    // w:ins vem antes de w:del no esquema.
    let lugar = rpr
        .filhos
        .iter()
        .position(|n| !matches!(n, No::Elemento(e) if e.nome == "w:ins"))
        .unwrap_or(rpr.filhos.len());
    rpr.filhos.insert(lugar, No::Elemento(marca));
}

/// Tira o parágrafo da numeração automática, mesmo a que vem do estilo.
fn sem_numero(ppr: &mut Elemento) {
    ppr.filhos
        .retain(|n| !matches!(n, No::Elemento(e) if e.nome == "w:numPr"));
    let mut zero = Elemento::novo("w:numPr");
    for nome in ["w:ilvl", "w:numId"] {
        zero.filhos
            .push(No::Elemento(Elemento::novo(nome).com("w:val", "0")));
    }
    let antes = |n: &No| {
        matches!(n, No::Elemento(e) if matches!(e.nome.as_str(),
            "w:pStyle" | "w:keepNext" | "w:keepLines" | "w:pageBreakBefore" | "w:framePr" | "w:widowControl"))
    };
    let lugar = ppr.filhos.iter().take_while(|n| antes(n)).count();
    ppr.filhos.insert(lugar, No::Elemento(zero));
}

/// Onde está o trecho pedido.
struct Achado {
    /// A ordem do parágrafo no corpo.
    paragrafo: usize,
    inicio: usize,
    fim: usize,
    /// O trecho como está no documento.
    trecho: String,
}

/// Iguala aspas, espaços e hífens que o modelo costuma trocar, char por char.
fn igualar(c: char) -> char {
    match c {
        '\u{2018}' | '\u{2019}' => '\'',
        '\u{201C}' | '\u{201D}' => '"',
        '\u{2011}' | '\u{2010}' => '-',
        c if c.is_whitespace() => ' ',
        c => c,
    }
}

fn achar(corpo: &Elemento, trecho: &str) -> Result<Achado, String> {
    let procurado: Vec<char> = trecho.trim().chars().map(igualar).collect();
    if procurado.is_empty() {
        return Err("falta o trecho".to_string());
    }
    let mut textos = Vec::new();
    colher_paragrafos(corpo, &mut textos);
    let mut achados = Vec::new();
    for (paragrafo, texto) in textos.iter().enumerate() {
        let igualado: Vec<char> = texto.chars().map(igualar).collect();
        for (inicio, janela) in igualado.windows(procurado.len()).enumerate() {
            if janela == procurado {
                achados.push((paragrafo, inicio));
            }
        }
    }
    match achados.as_slice() {
        [(paragrafo, inicio)] => Ok(Achado {
            paragrafo: *paragrafo,
            inicio: *inicio,
            fim: inicio + procurado.len(),
            trecho: textos
                .get(*paragrafo)
                .map(|t| t.chars().skip(*inicio).take(procurado.len()).collect())
                .unwrap_or_default(),
        }),
        [] => Err(
            "o trecho não está no contrato como foi escrito, ou passa de um parágrafo".to_string(),
        ),
        varios => Err(format!(
            "o trecho aparece {} vezes; mande mais texto em volta",
            varios.len()
        )),
    }
}

/// O texto de cada parágrafo do corpo, com os das tabelas, na ordem de `com_irmaos`.
fn colher_paragrafos(e: &Elemento, saida: &mut Vec<String>) {
    for filho in e.elementos() {
        if filho.nome == "w:p" {
            saida.push(texto_atual(filho));
        } else {
            colher_paragrafos(filho, saida);
        }
    }
}

type NoLugar<'a> = &'a mut dyn FnMut(&mut Vec<No>, usize) -> Result<(), String>;

/// Chama `f` com os irmãos e a posição do parágrafo número `resta`.
fn com_irmaos(e: &mut Elemento, resta: &mut usize, f: NoLugar) -> Option<Result<(), String>> {
    let mut alvo = None;
    for (i, no) in e.filhos.iter_mut().enumerate() {
        let No::Elemento(filho) = no else { continue };
        if filho.nome != "w:p" {
            if let Some(r) = com_irmaos(filho, resta, f) {
                return Some(r);
            }
        } else if *resta == 0 {
            alvo = Some(i);
            break;
        } else {
            *resta -= 1;
        }
    }
    alvo.map(|i| f(&mut e.filhos, i))
}

/// O maior w:id usado: marcas, marcadores e comentários.
fn maior_id(e: &Elemento) -> u64 {
    let meu = e.attr("w:id").and_then(|v| v.parse().ok()).unwrap_or(0);
    e.elementos().map(maior_id).fold(meu, u64::max)
}

fn iniciais(nome: &str) -> String {
    nome.split_whitespace()
        .filter_map(|p| p.chars().next())
        .collect()
}

fn comeco(texto: &str) -> String {
    let curto: String = texto.chars().take(60).collect();
    if curto.len() < texto.len() {
        format!("{curto}…")
    } else {
        curto
    }
}

/// Uma parte que o pacote ainda não tem, só com a raiz.
fn parte_nova(raiz: Elemento) -> Xml {
    let declaracao = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#;
    Xml {
        antes: vec![No::Cru(declaracao.to_string())],
        raiz,
    }
}

/// Junta os comentários novos aos que já havia e, se faltar, cria a parte e a registra.
fn guardar_comentarios(
    pacote: &mut Pacote,
    atuais: Option<Xml>,
    novos: Vec<Elemento>,
) -> Result<(), String> {
    if novos.is_empty() {
        return Ok(());
    }
    let ja_havia = atuais.is_some();
    let mut parte =
        atuais.unwrap_or_else(|| parte_nova(Elemento::novo("w:comments").com("xmlns:w", W)));
    parte
        .raiz
        .filhos
        .extend(novos.into_iter().map(No::Elemento));
    pacote.por(COMENTARIOS, escrever(&parte));
    if ja_havia {
        return Ok(());
    }
    let mut tipos = pacote.xml(TIPOS)?.ok_or("falta [Content_Types].xml")?;
    let tipo = Elemento::novo("Override")
        .com("PartName", "/word/comments.xml")
        .com("ContentType", TIPO_COMENTARIOS);
    tipos.raiz.filhos.push(No::Elemento(tipo));
    pacote.por(TIPOS, escrever(&tipos));
    // A parte de relações é opcional: sem ela, começa uma vazia.
    let mut relacoes = pacote
        .xml(RELACOES)?
        .unwrap_or_else(|| parte_nova(Elemento::novo("Relationships").com("xmlns", RELACOES_NS)));
    let relacao = Elemento::novo("Relationship")
        .com("Id", "rIdZylosComentarios")
        .com("Type", RELACAO_COMENTARIOS)
        .com("Target", "comments.xml");
    relacoes.raiz.filhos.push(No::Elemento(relacao));
    pacote.por(RELACOES, escrever(&relacoes));
    Ok(())
}

/// As cláusulas cujo texto não mudou, mas o número sim.
fn renumeradas(antes: &[Linha], depois: &[Linha]) -> Vec<Renumerada> {
    let textos = |l: &[Linha]| -> Vec<String> { l.iter().map(|l| l.texto.clone()).collect() };
    let Some(pares) = casar(&textos(antes), &textos(depois)) else {
        return Vec::new();
    };
    let casadas = antes
        .iter()
        .zip(pares)
        .filter_map(|(a, j)| Some((a, depois.get(j?)?)));
    casadas
        .filter(|(a, d)| a.numero != d.numero)
        .map(|(a, d)| Renumerada {
            antes: a.numero.clone().unwrap_or_default(),
            depois: d.numero.clone().unwrap_or_default(),
            texto: comeco(&a.texto),
        })
        .collect()
}

/// Linhas que citam por escrito ("cláusula 5.3") um número que mudou.
fn citam_numero(depois: &[Linha], renumeradas: &[Renumerada]) -> Vec<String> {
    let limpo = |n: &str| n.trim_matches(|c: char| !c.is_alphanumeric()).to_string();
    let numeros: Vec<String> = renumeradas
        .iter()
        .map(|r| limpo(&r.antes))
        .filter(|n| !n.is_empty())
        .collect();
    let cita = |l: &&Linha| {
        let palavras: Vec<&str> = l.texto.split_whitespace().collect();
        palavras.windows(2).any(|par| match par {
            [antes, numero] => {
                let antes = limpo(&antes.to_lowercase());
                let fala_de_clausula = ["cláusula", "cláusulas", "subcláusula", "item", "itens"]
                    .contains(&antes.as_str());
                fala_de_clausula && numeros.contains(&limpo(numero))
            }
            _ => false,
        })
    };
    depois
        .iter()
        .filter(cita)
        .map(|l| comeco(&l.texto))
        .collect()
}
