//! Leitura do MNI 2.2.2 (CNJ), só consulta de processo.
//!
//! Portado do leitor do matheusmongarde/rito (MIT, @4606019, api/src/mni.js).
//! Só a consulta de processo existe de propósito: o MNI 2.2.2 não tem
//! avisos, teor de comunicação, ciência ou protocolo.

use base64::Engine;
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use serde::{Deserialize, Serialize};

use crate::normas::sem_acento;

pub const SOAP_ACTION: &str =
    "http://www.cnj.jus.br/servico-intercomunicacao-2.2.2/consultarProcesso";
pub const LIMITE_CONSULTA: usize = 15 * 1024 * 1024;
pub const LIMITE_DOCUMENTO: usize = 40 * 1024 * 1024;

const PROFUNDIDADE_MAXIMA: usize = 64;
const ELEMENTOS_MAXIMOS: usize = 500_000;
const ATRIBUTOS_MAXIMOS: usize = 64;
const PARTES_MAXIMAS: usize = 64;
const TAMANHO_MENSAGEM: usize = 300;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErroMni {
    #[error("a resposta do tribunal veio fora do formato esperado: {0}")]
    Formato(&'static str),
    #[error("a resposta do tribunal passou do limite de {0}")]
    Limite(&'static str),
    #[error("o tribunal recusou o CPF ou a senha")]
    SenhaRecusada,
    #[error("o tribunal recusou a consulta: {0}")]
    Recusado(String),
}

pub struct Consulta<'a> {
    pub cpf: &'a str,
    pub senha: &'a str,
    pub numero: &'a str,
    pub documento: Option<&'a str>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Advogado {
    pub nome: String,
    pub oab: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Parte {
    pub polo: String,
    pub nome: String,
    pub advogados: Vec<Advogado>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Movimento {
    pub data: String,
    pub codigo: Option<u32>,
    pub descricao: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Documento {
    pub id: String,
    pub descricao: Option<String>,
    pub data: Option<String>,
    pub mimetype: Option<String>,
    pub nivel_sigilo: Option<u8>,
    #[serde(skip)]
    pub conteudo: Option<Vec<u8>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Processo {
    pub numero: String,
    pub classe: Option<u32>,
    pub orgao: Option<String>,
    pub ajuizamento: Option<String>,
    pub nivel_sigilo: Option<u8>,
    pub partes: Vec<Parte>,
    pub movimentos: Vec<Movimento>,
    pub documentos: Vec<Documento>,
}

impl Processo {
    pub fn sigiloso(&self) -> bool {
        self.nivel_sigilo.unwrap_or(1) > 0
    }
}

impl Documento {
    pub fn sigiloso(&self) -> bool {
        self.nivel_sigilo.is_some_and(|nivel| nivel > 0)
    }
}

fn escapar(valor: &str) -> String {
    let mut saida = String::with_capacity(valor.len());
    for caractere in valor.chars() {
        match caractere {
            '&' => saida.push_str("&amp;"),
            '<' => saida.push_str("&lt;"),
            '>' => saida.push_str("&gt;"),
            '"' => saida.push_str("&quot;"),
            '\'' => saida.push_str("&apos;"),
            outro => saida.push(outro),
        }
    }
    saida
}

pub fn envelope(c: &Consulta) -> String {
    let (movimentos, incluir_documentos) = match c.documento {
        Some(_) => ("false", "true"),
        None => ("true", "false"),
    };
    let mut texto = String::from(concat!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>",
        "<soapenv:Envelope xmlns:soapenv=\"http://schemas.xmlsoap.org/soap/envelope/\" ",
        "xmlns:ser=\"http://www.cnj.jus.br/servico-intercomunicacao-2.2.2/\" ",
        "xmlns:tip=\"http://www.cnj.jus.br/tipos-servico-intercomunicacao-2.2.2\">",
        "<soapenv:Header/><soapenv:Body><ser:consultarProcesso>",
        "<tip:idConsultante>",
    ));
    texto.push_str(&escapar(c.cpf));
    texto.push_str("</tip:idConsultante><tip:senhaConsultante>");
    texto.push_str(&escapar(c.senha));
    texto.push_str("</tip:senhaConsultante><tip:numeroProcesso>");
    texto.push_str(&escapar(c.numero));
    texto.push_str("</tip:numeroProcesso><tip:movimentos>");
    texto.push_str(movimentos);
    texto.push_str("</tip:movimentos><tip:incluirCabecalho>true</tip:incluirCabecalho>");
    texto.push_str("<tip:incluirDocumentos>");
    texto.push_str(incluir_documentos);
    texto.push_str("</tip:incluirDocumentos>");
    if let Some(id) = c.documento {
        texto.push_str("<tip:documento>");
        texto.push_str(&escapar(id));
        texto.push_str("</tip:documento>");
    }
    texto.push_str("</ser:consultarProcesso></soapenv:Body></soapenv:Envelope>");
    texto
}

pub fn fala_de_senha(mensagem: &str) -> bool {
    let texto = sem_acento(mensagem);
    let palavras: Vec<&str> = texto
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|palavra| !palavra.is_empty())
        .collect();
    for palavra in &palavras {
        if matches!(*palavra, "senha" | "usuario" | "login" | "consultante")
            || palavra.starts_with("credencia")
            || palavra.starts_with("autentica")
        {
            return true;
        }
    }
    palavras
        .windows(2)
        .any(|par| par == ["acesso", "negado"] || par == ["nao", "autorizado"])
}

/// Documento que pode ser uma intimação: não se baixa, porque abrir poderia dar ciência.
/// Sem descrição não há como saber, então conta como possível.
pub fn pode_ser_intimacao(d: &Documento) -> bool {
    let texto = sem_acento(d.descricao.as_deref().unwrap_or(""));
    if texto.trim().is_empty() {
        return true;
    }
    texto.split(|c: char| !c.is_alphanumeric()).any(|p| {
        ["intima", "citac", "notifica", "expediente", "comunicac"]
            .iter()
            .any(|radical| p.starts_with(radical))
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct No {
    nome: String,
    atributos: Vec<(String, String)>,
    filhos: Vec<usize>,
    texto: String,
}

/// Content-ID e bytes de um anexo.
type Anexo = (String, Vec<u8>);

fn nome_local(nome: &[u8]) -> String {
    let texto = String::from_utf8_lossy(nome).into_owned();
    match texto.rfind(':') {
        Some(pos) => texto[pos + 1..].to_owned(),
        None => texto,
    }
}

fn decodificar_entidade(nome: &str) -> Option<char> {
    match nome {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        _ if nome.starts_with("#x") || nome.starts_with("#X") => {
            u32::from_str_radix(&nome[2..], 16)
                .ok()
                .and_then(char::from_u32)
        }
        _ if nome.starts_with('#') => nome[1..].parse::<u32>().ok().and_then(char::from_u32),
        _ => None,
    }
}

/// Põe o elemento na árvore, ligado ao pai; os limites valem antes de guardar.
fn abrir(nos: &mut Vec<No>, pilha: &[usize], e: &BytesStart) -> Result<usize, ErroMni> {
    if nos.len() >= ELEMENTOS_MAXIMOS {
        return Err(ErroMni::Limite("elementos"));
    }
    if pilha.len() >= PROFUNDIDADE_MAXIMA {
        return Err(ErroMni::Limite("profundidade"));
    }
    let mut atributos = Vec::new();
    for atributo in e.attributes() {
        let atributo = atributo.map_err(|_| ErroMni::Formato("atributo inválido"))?;
        if atributos.len() >= ATRIBUTOS_MAXIMOS {
            return Err(ErroMni::Limite("atributos"));
        }
        let bruto = String::from_utf8_lossy(&atributo.value);
        let valor = quick_xml::escape::unescape(&bruto)
            .map_err(|_| ErroMni::Formato("entidade desconhecida"))?;
        atributos.push((nome_local(atributo.key.as_ref()), valor.into_owned()));
    }
    let indice = nos.len();
    match pilha.last() {
        Some(&pai) => nos[pai].filhos.push(indice),
        None if indice > 0 => return Err(ErroMni::Formato("mais de uma raiz")),
        None => {}
    }
    nos.push(No {
        nome: nome_local(e.name().as_ref()),
        atributos,
        filhos: Vec::new(),
        texto: String::new(),
    });
    Ok(indice)
}

fn ler_arvore(corpo: &[u8]) -> Result<Vec<No>, ErroMni> {
    let mut leitor = Reader::from_reader(corpo);
    leitor.config_mut().check_end_names = true;
    let mut nos: Vec<No> = Vec::new();
    let mut pilha: Vec<usize> = Vec::new();
    loop {
        let evento = leitor
            .read_event()
            .map_err(|_| ErroMni::Formato("XML inválido"))?;
        let texto = match evento {
            Event::Start(e) => {
                let indice = abrir(&mut nos, &pilha, &e)?;
                pilha.push(indice);
                continue;
            }
            Event::Empty(e) => {
                abrir(&mut nos, &pilha, &e)?;
                continue;
            }
            Event::End(_) => {
                pilha.pop();
                continue;
            }
            Event::DocType(_) => return Err(ErroMni::Formato("DOCTYPE não é aceito")),
            Event::Eof => break,
            Event::Text(e) => String::from_utf8_lossy(&e).into_owned(),
            Event::CData(e) => String::from_utf8_lossy(&e).into_owned(),
            Event::GeneralRef(e) => decodificar_entidade(&String::from_utf8_lossy(&e))
                .ok_or(ErroMni::Formato("entidade desconhecida"))?
                .to_string(),
            _ => continue,
        };
        if let Some(&indice) = pilha.last() {
            nos[indice].texto.push_str(&texto);
        }
    }
    if !pilha.is_empty() {
        return Err(ErroMni::Formato("elemento sem fechamento"));
    }
    if nos.is_empty() {
        return Err(ErroMni::Formato("documento vazio"));
    }
    Ok(nos)
}

fn atributo<'a>(no: &'a No, nome: &str) -> Option<&'a str> {
    no.atributos
        .iter()
        .find(|(chave, _)| chave == nome)
        .map(|(_, valor)| valor.as_str())
}

fn filhos(nos: &[No], indice: usize, nome: &str) -> Vec<usize> {
    nos[indice]
        .filhos
        .iter()
        .copied()
        .filter(|&filho| nos[filho].nome == nome)
        .collect()
}

fn primeiro(nos: &[No], indice: usize, nome: &str) -> Option<usize> {
    nos[indice]
        .filhos
        .iter()
        .copied()
        .find(|&filho| nos[filho].nome == nome)
}

fn texto_de(nos: &[No], indice: usize) -> String {
    nos[indice].texto.trim().to_owned()
}

fn texto_filho(nos: &[No], indice: usize, nome: &str) -> Option<String> {
    primeiro(nos, indice, nome).map(|filho| texto_de(nos, filho))
}

fn numero_u32(valor: Option<&str>) -> Option<u32> {
    valor.and_then(|texto| texto.trim().parse::<u32>().ok())
}

fn numero_u8(valor: Option<&str>) -> Option<u8> {
    valor.and_then(|texto| texto.trim().parse::<u8>().ok())
}

/// `AAAAMMDD[HHMMSS]` do MNI para `AAAA-MM-DD[THH:MM:SS]`; data impossível vira `None`.
fn data_iso(valor: &str) -> Option<String> {
    let d: String = valor.chars().filter(char::is_ascii_digit).collect();
    match d.len() {
        8 => chrono::NaiveDate::parse_from_str(&d, "%Y%m%d")
            .ok()
            .map(|t| t.format("%Y-%m-%d").to_string()),
        14 => chrono::NaiveDateTime::parse_from_str(&d, "%Y%m%d%H%M%S")
            .ok()
            .map(|t| t.format("%Y-%m-%dT%H:%M:%S").to_string()),
        _ => None,
    }
}

fn limpar_mensagem(texto: &str, segredos: &[&str]) -> String {
    let mut limpo = texto.to_owned();
    for segredo in segredos {
        if !segredo.is_empty() {
            limpo = limpo.replace(segredo, "***");
        }
    }
    let mut saida = String::with_capacity(limpo.len());
    for caractere in limpo.chars() {
        if caractere.is_control() && caractere != '\n' && caractere != '\t' {
            saida.push(' ');
        } else {
            saida.push(caractere);
        }
    }
    let mut truncada: String = saida.chars().take(TAMANHO_MENSAGEM).collect();
    if saida.chars().count() > TAMANHO_MENSAGEM {
        truncada.push_str("...");
    }
    truncada
}

fn erro_de_mensagem(mensagem: &str, segredos: &[&str]) -> ErroMni {
    if fala_de_senha(mensagem) {
        ErroMni::SenhaRecusada
    } else {
        ErroMni::Recusado(limpar_mensagem(mensagem, segredos))
    }
}

/// Onde a fronteira aparece no começo de uma linha, a partir de `de`.
fn proxima_fronteira(corpo: &[u8], marcador: &[u8], de: usize) -> Option<usize> {
    let mut i = de;
    while let Some(p) = corpo.get(i..)?.iter().position(|b| *b == b'-') {
        let aqui = i + p;
        if corpo[aqui..].starts_with(marcador) && (aqui == 0 || corpo[aqui - 1] == b'\n') {
            // "--abcd" não é a fronteira "--abc".
            let resto = &corpo[aqui + marcador.len()..];
            if resto.is_empty()
                || matches!(resto[0], b'\r' | b'\n' | b' ' | b'\t')
                || resto.starts_with(b"--")
            {
                return Some(aqui);
            }
        }
        i = aqui + 1;
    }
    None
}

fn cabecalho_da_parte<'a>(cabecalho: &'a str, nome: &str) -> Option<&'a str> {
    cabecalho.lines().find_map(|linha| {
        let (n, valor) = linha.split_once(':')?;
        n.trim().eq_ignore_ascii_case(nome).then(|| valor.trim())
    })
}

/// O XML e os anexos (Content-ID, bytes) de um corpo MTOM (`multipart/related`).
fn separar_mtom(corpo: &[u8], tipo: &str) -> Result<(Vec<u8>, Vec<Anexo>), ErroMni> {
    let fronteira = tipo
        .split(';')
        .find_map(|t| {
            let (n, v) = t.trim().split_once('=')?;
            n.trim()
                .eq_ignore_ascii_case("boundary")
                .then(|| v.trim().trim_matches('"'))
        })
        .filter(|f| !f.is_empty())
        .ok_or(ErroMni::Formato("multipart sem fronteira"))?;
    let marcador = format!("--{fronteira}").into_bytes();
    let mut xml = None;
    let mut anexos = Vec::new();
    let mut partes = 0usize;
    let mut aqui =
        proxima_fronteira(corpo, &marcador, 0).ok_or(ErroMni::Formato("multipart sem partes"))?;
    loop {
        let inicio = aqui + marcador.len();
        if corpo[inicio..].starts_with(b"--") {
            break;
        }
        partes += 1;
        if partes > PARTES_MAXIMAS {
            return Err(ErroMni::Limite("partes"));
        }
        let fim = proxima_fronteira(corpo, &marcador, inicio)
            .ok_or(ErroMni::Formato("parte sem fechamento"))?;
        let parte = &corpo[inicio..fim];
        let (corte, pulo) = parte
            .windows(4)
            .position(|j| j == b"\r\n\r\n")
            .map(|p| (p, 4))
            .or_else(|| parte.windows(2).position(|j| j == b"\n\n").map(|p| (p, 2)))
            .ok_or(ErroMni::Formato("parte sem cabeçalho"))?;
        let cabecalho = String::from_utf8_lossy(&parte[..corte]).into_owned();
        let conteudo = &parte[corte + pulo..];
        // A quebra de linha antes da fronteira é da fronteira, não do arquivo.
        let conteudo = conteudo
            .strip_suffix(b"\r\n")
            .or_else(|| conteudo.strip_suffix(b"\n"))
            .unwrap_or(conteudo);
        let base64 = cabecalho_da_parte(&cabecalho, "content-transfer-encoding")
            .is_some_and(|v| v.eq_ignore_ascii_case("base64"));
        let bytes = if base64 {
            de_base64(conteudo).ok_or(ErroMni::Formato("base64 inválido"))?
        } else {
            conteudo.to_vec()
        };
        // A primeira parte é o envelope.
        if xml.is_none() {
            xml = Some(bytes);
        } else if let Some(id) = cabecalho_da_parte(&cabecalho, "content-id") {
            anexos.push((id.trim_matches(['<', '>']).to_owned(), bytes));
        }
        aqui = fim;
    }
    Ok((xml.ok_or(ErroMni::Formato("multipart vazio"))?, anexos))
}

/// Base64 com ou sem quebras de linha no meio.
fn de_base64(texto: &[u8]) -> Option<Vec<u8>> {
    let limpo: Vec<u8> = texto
        .iter()
        .copied()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    base64::engine::general_purpose::STANDARD.decode(limpo).ok()
}

fn decodificar_cid(cid: &str) -> String {
    let mut bytes = Vec::with_capacity(cid.len());
    let mut resto = cid.as_bytes();
    while let Some((&b, cauda)) = resto.split_first() {
        let hex = (b == b'%')
            .then(|| cauda.get(..2))
            .flatten()
            .and_then(|h| std::str::from_utf8(h).ok())
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        match hex {
            Some(valor) => {
                bytes.push(valor);
                resto = &cauda[2..];
            }
            None => {
                bytes.push(b);
                resto = cauda;
            }
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

fn ler_documento(nos: &[No], indice: usize, anexos: &[Anexo]) -> Option<Documento> {
    let id = atributo(&nos[indice], "idDocumento")?.to_owned();
    let data = atributo(&nos[indice], "dataHora").and_then(data_iso);
    let mut documento = Documento {
        id,
        descricao: atributo(&nos[indice], "descricao").map(str::to_owned),
        data,
        mimetype: atributo(&nos[indice], "mimetype").map(str::to_owned),
        nivel_sigilo: numero_u8(atributo(&nos[indice], "nivelSigilo")),
        conteudo: None,
    };
    if let Some(conteudo_no) = primeiro(nos, indice, "conteudo") {
        let conteudo = if let Some(include) = primeiro(nos, conteudo_no, "Include") {
            atributo(&nos[include], "href")
                .and_then(|href| href.strip_prefix("cid:"))
                .map(decodificar_cid)
                .and_then(|cid| anexos.iter().find(|(id, _)| *id == cid))
                .map(|(_, bytes)| bytes.clone())
        } else {
            de_base64(nos[conteudo_no].texto.as_bytes())
        };
        documento.conteudo = conteudo.filter(|c| !c.is_empty());
    }
    Some(documento)
}

fn ler_partes(nos: &[No], indice: usize) -> Vec<Parte> {
    let mut partes = Vec::new();
    for polo in filhos(nos, indice, "polo") {
        let polo_nome = atributo(&nos[polo], "polo").unwrap_or("").to_owned();
        for parte in filhos(nos, polo, "parte") {
            let nome = primeiro(nos, parte, "pessoa")
                .and_then(|pessoa| atributo(&nos[pessoa], "nome"))
                .unwrap_or("")
                .to_owned();
            let advogados = filhos(nos, parte, "advogado")
                .into_iter()
                .map(|advogado| Advogado {
                    nome: atributo(&nos[advogado], "nome").unwrap_or("").to_owned(),
                    oab: atributo(&nos[advogado], "inscricao").map(str::to_owned),
                })
                .collect();
            partes.push(Parte {
                polo: polo_nome.clone(),
                nome,
                advogados,
            });
        }
    }
    partes
}

fn ler_movimentos(nos: &[No], indice: usize) -> Vec<Movimento> {
    filhos(nos, indice, "movimento")
        .into_iter()
        .map(|m| {
            let nacional = primeiro(nos, m, "movimentoNacional");
            let local = primeiro(nos, m, "movimentoLocal");
            let mut trechos: Vec<String> = Vec::new();
            if let Some(d) = local.and_then(|l| atributo(&nos[l], "descricao")) {
                trechos.push(d.trim().to_owned());
            }
            // O complemento vem no movimento ou dentro do movimento local ou nacional.
            for pai in [Some(m), local, nacional].into_iter().flatten() {
                trechos.extend(
                    filhos(nos, pai, "complemento")
                        .into_iter()
                        .map(|c| texto_de(nos, c)),
                );
            }
            trechos.retain(|t| !t.is_empty());
            Movimento {
                data: atributo(&nos[m], "dataHora")
                    .and_then(data_iso)
                    .unwrap_or_default(),
                codigo: nacional.and_then(|n| numero_u32(atributo(&nos[n], "codigoNacional"))),
                descricao: trechos.join(" | "),
            }
        })
        .collect()
}

fn ler_documentos(nos: &[No], indice: usize, anexos: &[Anexo]) -> Vec<Documento> {
    let mut documentos: Vec<Documento> = Vec::new();
    for documento in filhos(nos, indice, "documento") {
        let vinculados = filhos(nos, documento, "documentoVinculado");
        for no in std::iter::once(documento).chain(vinculados) {
            let Some(lido) = ler_documento(nos, no, anexos) else {
                continue;
            };
            // O mesmo id pode vir duas vezes, e só uma delas com o conteúdo.
            match documentos.iter_mut().find(|d| d.id == lido.id) {
                Some(d) if d.conteudo.is_none() => d.conteudo = lido.conteudo,
                Some(_) => {}
                None => documentos.push(lido),
            }
        }
    }
    documentos
}

pub fn ler_resposta(corpo: &[u8], tipo: &str, segredos: &[&str]) -> Result<Processo, ErroMni> {
    if corpo.len() > LIMITE_DOCUMENTO {
        return Err(ErroMni::Limite("tamanho"));
    }
    let (xml, anexos) = if tipo.to_ascii_lowercase().contains("multipart/related") {
        separar_mtom(corpo, tipo)?
    } else {
        (corpo.to_vec(), Vec::new())
    };
    let nos = ler_arvore(&xml)?;
    let raiz = 0usize;
    let Some(body) = primeiro(&nos, raiz, "Body") else {
        return Err(ErroMni::Formato("Body ausente"));
    };
    if let Some(fault) = primeiro(&nos, body, "Fault") {
        let mensagem = texto_filho(&nos, fault, "faultstring")
            .unwrap_or_else(|| "falha do tribunal".to_owned());
        return Err(erro_de_mensagem(&mensagem, segredos));
    }
    let Some(resposta) = primeiro(&nos, body, "consultarProcessoResposta") else {
        return Err(ErroMni::Formato("consultarProcessoResposta ausente"));
    };
    let sucesso = texto_filho(&nos, resposta, "sucesso").unwrap_or_default();
    if sucesso != "true" {
        let mensagem = texto_filho(&nos, resposta, "mensagem")
            .unwrap_or_else(|| "consulta recusada".to_owned());
        return Err(erro_de_mensagem(&mensagem, segredos));
    }
    let Some(processo) = primeiro(&nos, resposta, "processo") else {
        return Err(ErroMni::Formato("processo ausente"));
    };
    let Some(dados) = primeiro(&nos, processo, "dadosBasicos") else {
        return Err(ErroMni::Formato("dadosBasicos ausente"));
    };
    let numero = atributo(&nos[dados], "numero")
        .unwrap_or("")
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect();
    let orgao = primeiro(&nos, dados, "orgaoJulgador")
        .and_then(|orgao| atributo(&nos[orgao], "nomeOrgao"))
        .map(str::to_owned);
    let ajuizamento = atributo(&nos[dados], "dataAjuizamento").and_then(data_iso);
    let partes = ler_partes(&nos, dados);
    let movimentos = ler_movimentos(&nos, processo);
    let documentos = ler_documentos(&nos, processo, &anexos);
    Ok(Processo {
        numero,
        classe: numero_u32(atributo(&nos[dados], "classeProcessual")),
        orgao,
        ajuizamento,
        nivel_sigilo: numero_u8(atributo(&nos[dados], "nivelSigilo")),
        partes,
        movimentos,
        documentos,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    const AMOSTRA: &str = r#"<soap:Envelope xmlns:soap="http://schemas.xmlsoap.org/soap/envelope/"><soap:Body><ns4:consultarProcessoResposta xmlns:ns2="http://www.cnj.jus.br/intercomunicacao-2.2.2" xmlns:ns4="http://www.cnj.jus.br/servico-intercomunicacao-2.2.2/"><sucesso>true</sucesso><mensagem>Processo consultado com sucesso</mensagem><processo><ns2:dadosBasicos numero="00000010220268080001" classeProcessual="7" nivelSigilo="0" dataAjuizamento="20260305103000"><ns2:polo polo="AT"><ns2:parte><ns2:pessoa nome="FULANA EXEMPLO"/><ns2:advogado nome="ADVOGADA EXEMPLO" inscricao="ES0000"/></ns2:parte></ns2:polo><ns2:polo polo="PA"><ns2:parte><ns2:pessoa nome="EMPRESA EXEMPLO &amp; CIA LTDA"/></ns2:parte></ns2:polo><ns2:orgaoJulgador nomeOrgao="1ª Vara Cível de Exemplo"/></ns2:dadosBasicos><ns2:movimento dataHora="20261010143000"><ns2:movimentoNacional codigoNacional="51"/><ns2:complemento>Conclusos</ns2:complemento></ns2:movimento><ns2:documento idDocumento="1001" descricao="Petição inicial" dataHora="20260305103000" mimetype="application/pdf" nivelSigilo="0"><ns2:documentoVinculado idDocumento="1002" descricao="Procuração" dataHora="20260305103100" mimetype="application/pdf"/></ns2:documento></processo></ns4:consultarProcessoResposta></soap:Body></soap:Envelope>"#;

    fn ler_amostra() -> Processo {
        ler_resposta(AMOSTRA.as_bytes(), "text/xml", &[]).unwrap()
    }

    #[test]
    fn amostra_campo_a_campo() {
        let processo = ler_amostra();
        assert_eq!(processo.numero, "00000010220268080001");
        assert_eq!(processo.classe, Some(7));
        assert_eq!(processo.orgao.as_deref(), Some("1ª Vara Cível de Exemplo"));
        assert_eq!(processo.ajuizamento.as_deref(), Some("2026-03-05T10:30:00"));
        assert_eq!(processo.nivel_sigilo, Some(0));
        assert!(!processo.sigiloso());
        assert_eq!(processo.partes.len(), 2);
        assert_eq!(processo.partes[0].polo, "AT");
        assert_eq!(processo.partes[0].nome, "FULANA EXEMPLO");
        assert_eq!(processo.partes[0].advogados.len(), 1);
        assert_eq!(processo.partes[0].advogados[0].nome, "ADVOGADA EXEMPLO");
        assert_eq!(
            processo.partes[0].advogados[0].oab.as_deref(),
            Some("ES0000")
        );
        assert_eq!(processo.partes[1].polo, "PA");
        assert_eq!(processo.partes[1].nome, "EMPRESA EXEMPLO & CIA LTDA");
        assert!(processo.partes[1].advogados.is_empty());
        assert_eq!(processo.movimentos.len(), 1);
        assert_eq!(processo.movimentos[0].data, "2026-10-10T14:30:00");
        assert_eq!(processo.movimentos[0].codigo, Some(51));
        assert_eq!(processo.movimentos[0].descricao, "Conclusos");
        assert_eq!(processo.documentos.len(), 2);
        assert_eq!(processo.documentos[0].id, "1001");
        assert_eq!(
            processo.documentos[0].descricao.as_deref(),
            Some("Petição inicial")
        );
        assert_eq!(
            processo.documentos[0].data.as_deref(),
            Some("2026-03-05T10:30:00")
        );
        assert_eq!(
            processo.documentos[0].mimetype.as_deref(),
            Some("application/pdf")
        );
        assert_eq!(processo.documentos[0].nivel_sigilo, Some(0));
        assert!(!processo.documentos[0].sigiloso());
        assert_eq!(processo.documentos[1].id, "1002");
        assert_eq!(
            processo.documentos[1].descricao.as_deref(),
            Some("Procuração")
        );
        assert_eq!(
            processo.documentos[1].data.as_deref(),
            Some("2026-03-05T10:31:00")
        );
    }

    #[test]
    fn fault_de_senha() {
        let xml = r#"<soap:Envelope xmlns:soap="http://schemas.xmlsoap.org/soap/envelope/"><soap:Body><soap:Fault><faultcode>soap:Client</faultcode><faultstring>Senha inválida para o consultante</faultstring></soap:Fault></soap:Body></soap:Envelope>"#;
        let erro = ler_resposta(xml.as_bytes(), "text/xml", &[]).unwrap_err();
        assert_eq!(erro, ErroMni::SenhaRecusada);
    }

    #[test]
    fn mensagem_ecoando_senha_sai_com_mascarara() {
        let xml = r#"<soap:Envelope xmlns:soap="http://schemas.xmlsoap.org/soap/envelope/"><soap:Body><ns4:consultarProcessoResposta xmlns:ns4="http://www.cnj.jus.br/servico-intercomunicacao-2.2.2/"><sucesso>false</sucesso><mensagem>Senha secreta123 recusada</mensagem></ns4:consultarProcessoResposta></soap:Body></soap:Envelope>"#;
        let erro = ler_resposta(xml.as_bytes(), "text/xml", &["secreta123"]).unwrap_err();
        assert_eq!(erro, ErroMni::SenhaRecusada);
        let xml = r#"<soap:Envelope xmlns:soap="http://schemas.xmlsoap.org/soap/envelope/"><soap:Body><ns4:consultarProcessoResposta xmlns:ns4="http://www.cnj.jus.br/servico-intercomunicacao-2.2.2/"><sucesso>false</sucesso><mensagem>Erro interno: secreta123</mensagem></ns4:consultarProcessoResposta></soap:Body></soap:Envelope>"#;
        let erro = ler_resposta(xml.as_bytes(), "text/xml", &["secreta123"]).unwrap_err();
        assert_eq!(erro, ErroMni::Recusado("Erro interno: ***".to_owned()));
    }

    #[test]
    fn processo_nao_encontrado_e_recusado() {
        let xml = r#"<soap:Envelope xmlns:soap="http://schemas.xmlsoap.org/soap/envelope/"><soap:Body><ns4:consultarProcessoResposta xmlns:ns4="http://www.cnj.jus.br/servico-intercomunicacao-2.2.2/"><sucesso>false</sucesso><mensagem>Processo não encontrado</mensagem></ns4:consultarProcessoResposta></soap:Body></soap:Envelope>"#;
        let erro = ler_resposta(xml.as_bytes(), "text/xml", &[]).unwrap_err();
        assert_eq!(
            erro,
            ErroMni::Recusado("Processo não encontrado".to_owned())
        );
    }

    #[test]
    fn profundidade_65_recusada() {
        let mut xml = String::from("<a>");
        for _ in 0..64 {
            xml.push_str("<b>");
        }
        xml.push_str("</b>");
        let erro = ler_resposta(xml.as_bytes(), "text/xml", &[]).unwrap_err();
        assert!(matches!(erro, ErroMni::Limite(_)));
    }

    #[test]
    fn doctype_recusado() {
        let xml = r#"<?xml version="1.0"?><!DOCTYPE envelope [<!ENTITY xxe SYSTEM "file:///etc/passwd">]><envelope/>"#;
        let erro = ler_resposta(xml.as_bytes(), "text/xml", &[]).unwrap_err();
        assert!(matches!(erro, ErroMni::Formato(_)));
    }

    #[test]
    fn mtom_devolve_o_pdf_byte_a_byte() {
        // O texto da fronteira no meio de uma linha é do arquivo; o binário e o base64 dão o mesmo.
        let pdf: Vec<u8> = b"%PDF-1.4\nx --fronteira aqui\n\xff\x00conteudo\r\n".to_vec();
        let b64 = base64::engine::general_purpose::STANDARD.encode(&pdf);
        let (b1, b2) = b64.split_at(20);
        let xml = r#"<soap:Envelope xmlns:soap="http://schemas.xmlsoap.org/soap/envelope/"><soap:Body><consultarProcessoResposta><sucesso>true</sucesso><processo><dadosBasicos numero="00000010220268080001"/><documento idDocumento="1001" descricao="Petição" mimetype="application/pdf"><conteudo><xop:Include xmlns:xop="http://www.w3.org/2004/08/xop" href="cid:doc%2D1001"/></conteudo></documento></processo></consultarProcessoResposta></soap:Body></soap:Envelope>"#;
        for (modo, dados) in [
            ("binary", pdf.clone()),
            ("base64", format!("{b1}\r\n{b2}").into_bytes()),
        ] {
            let mut corpo = format!("--fronteira\r\nContent-Type: application/xop+xml\r\n\r\n{xml}\r\n--fronteira\r\nContent-Type: application/pdf\r\nContent-ID: <outro>\r\n\r\nnada\r\n--fronteira\r\nContent-Type: application/pdf\r\nContent-ID: <doc-1001>\r\nContent-Transfer-Encoding: {modo}\r\n\r\n").into_bytes();
            corpo.extend(dados);
            corpo.extend(b"\r\n--fronteira--\r\n");
            let processo = ler_resposta(
                &corpo,
                "Multipart/Related; type=\"application/xop+xml\"; boundary=\"fronteira\"",
                &[],
            )
            .unwrap();
            assert_eq!(processo.documentos.len(), 1);
            assert_eq!(
                processo.documentos[0].conteudo.as_deref(),
                Some(pdf.as_slice()),
                "{modo}"
            );
        }
    }

    #[test]
    fn id_repetido_vira_um_documento_e_anexo_vazio_nao_e_conteudo() {
        let xml = r#"<e:Envelope xmlns:e="x"><e:Body><consultarProcessoResposta><sucesso>true</sucesso><processo><dadosBasicos numero="1"/><documento idDocumento="1"/><documento idDocumento="1"><conteudo>YWJj</conteudo></documento><documento idDocumento="2"><conteudo><Include href="cid:v"/></conteudo></documento></processo></consultarProcessoResposta></e:Body></e:Envelope>"#;
        let corpo = format!("--f\r\n\r\n{xml}\r\n--f\r\nContent-ID: <v>\r\n\r\n\r\n--f--\r\n");
        let p = ler_resposta(corpo.as_bytes(), "multipart/related; boundary=f", &[]).unwrap();
        let lidos: Vec<_> = p
            .documentos
            .iter()
            .map(|d| (d.id.as_str(), d.conteudo.as_deref()))
            .collect();
        assert_eq!(lidos, [("1", Some(b"abc".as_slice())), ("2", None)]);
    }

    #[test]
    fn envelope_escapa_e_so_tem_consulta() {
        let consulta = Consulta {
            cpf: "12345678901",
            senha: "a<b&\"c",
            numero: "00000010220268080001",
            documento: None,
        };
        let texto = envelope(&consulta);
        assert!(texto.contains("<tip:senhaConsultante>a&lt;b&amp;&quot;c</tip:senhaConsultante>"));
        assert!(texto.contains("<tip:movimentos>true</tip:movimentos>"));
        assert!(texto.contains("<tip:incluirDocumentos>false</tip:incluirDocumentos>"));
        assert!(!texto.contains("consultarAvisos"));
        assert!(!texto.contains("consultarTeor"));
        assert!(!texto.contains("ciencia"));
        assert!(!texto.contains("protocolo"));
        let consulta = Consulta {
            cpf: "12345678901",
            senha: "x",
            numero: "00000010220268080001",
            documento: Some("1001"),
        };
        let texto = envelope(&consulta);
        assert!(texto.contains("<tip:movimentos>false</tip:movimentos>"));
        assert!(texto.contains("<tip:incluirDocumentos>true</tip:incluirDocumentos>"));
        assert!(texto.contains("<tip:documento>1001</tip:documento>"));
    }

    #[test]
    fn sigilo_ausente_conta_como_sigiloso() {
        let mut processo = ler_amostra();
        processo.nivel_sigilo = None;
        assert!(processo.sigiloso());
        processo.nivel_sigilo = Some(0);
        assert!(!processo.sigiloso());
        processo.nivel_sigilo = Some(1);
        assert!(processo.sigiloso());
        let mut documento = Documento {
            id: "1".to_owned(),
            descricao: None,
            data: None,
            mimetype: None,
            nivel_sigilo: None,
            conteudo: None,
        };
        assert!(!documento.sigiloso());
        documento.nivel_sigilo = Some(2);
        assert!(documento.sigiloso());
    }

    #[test]
    fn pode_ser_intimacao_por_descricao() {
        let mut documento = Documento {
            id: "1".to_owned(),
            descricao: Some("Intimação de sentença".to_owned()),
            data: None,
            mimetype: None,
            nivel_sigilo: None,
            conteudo: None,
        };
        assert!(pode_ser_intimacao(&documento));
        documento.descricao = Some("Petição inicial".to_owned());
        assert!(!pode_ser_intimacao(&documento));
        documento.descricao = Some("Citação do réu".to_owned());
        assert!(pode_ser_intimacao(&documento));
        documento.descricao = Some("Certidão (intimações)".to_owned());
        assert!(pode_ser_intimacao(&documento));
        documento.descricao = Some("Pedido de licitação".to_owned());
        assert!(!pode_ser_intimacao(&documento));
        documento.descricao = None;
        assert!(pode_ser_intimacao(&documento));
    }

    #[test]
    fn fala_de_senha_por_radical() {
        assert!(fala_de_senha("Senha inválida"));
        assert!(fala_de_senha("Usuário bloqueado"));
        assert!(fala_de_senha("Credencial expirada"));
        assert!(fala_de_senha("Falha de autenticação"));
        assert!(fala_de_senha("Acesso negado"));
        assert!(fala_de_senha("Não autorizado"));
        assert!(fala_de_senha("Consultante não encontrado"));
        assert!(!fala_de_senha("Processo não encontrado"));
    }
}
