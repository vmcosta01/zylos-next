//! NFS-e nacional (F66.16), parte sem rede: monta a DPS e o cancelamento em XML
//! canônico e assina (XML-DSig RSA-SHA256). Enviar é com o CLI; cada emissão e
//! cancelamento pede aprovação do dono. Reescrito do zero a partir de um emissor MIT.
use serde::{Deserialize, Serialize};
/// Namespace oficial do leiautenacional.
pub const NS: &str = "http://www.sped.fazenda.gov.br/nfse";

/// Ambiente de emissão.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ambiente {
    Producao,
    ProducaoRestrita,
}

impl Ambiente {
    /// Host do serviço de emissão.
    pub fn host(&self) -> &'static str {
        match self {
            Ambiente::Producao => "sefin.nfse.gov.br",
            Ambiente::ProducaoRestrita => "sefin.producaorestrita.nfse.gov.br",
        }
    }
    /// Código tpAmb: "1" produção, "2" produção restrita.
    pub fn tp_amb(&self) -> &'static str {
        match self {
            Ambiente::Producao => "1",
            Ambiente::ProducaoRestrita => "2",
        }
    }
}

/// Prestador emissor.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Emitente {
    pub cnpj: String,
    pub municipio_ibge: String,
    pub op_simples: String,
    #[serde(default)]
    pub inscricao_municipal: Option<String>,
    #[serde(default)]
    pub p_tot_trib_sn: Option<String>,
}

/// Tomador do serviço.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tomador {
    pub documento: String,
    pub nome: String,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub fone: Option<String>,
}

/// Pedido de emissão de honorários.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pedido {
    pub serie: String,
    pub numero: u64,
    pub competencia: chrono::NaiveDate,
    pub codigo_servico: String,
    pub descricao: String,
    pub valor_centavos: u64,
    #[serde(default)]
    pub tomador: Option<Tomador>,
    #[serde(default)]
    pub nbs: Option<String>,
}

/// Falhas de montagem e assinatura.
#[derive(Debug, thiserror::Error)]
pub enum ErroNfse {
    #[error("{0}")]
    Dados(String),
    #[error("chave ou certificado: {0}")]
    Chave(String),
}
/// Escapa & < > para texto em XML.
fn esc(s: &str) -> String {
    // Caracteres de controle são ilegais em XML 1.0 (fora tab e quebras): saem do texto.
    let s: String = s
        .chars()
        .filter(|c| !c.is_control() || matches!(c, '\t' | '\n' | '\r'))
        .collect();
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
/// Mantém só os dígitos de um número.
fn digitos(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_digit()).collect()
}

// DVs módulo 11
fn mod11(d: &[u8], pesos: &[u8]) -> u8 {
    let s: u32 = d
        .iter()
        .zip(pesos.iter())
        .map(|(x, &p)| (x - b'0') as u32 * p as u32)
        .sum();
    let r = s % 11;
    if r < 2 {
        0
    } else {
        (11 - r) as u8
    }
}
fn todos_iguais(d: &str) -> bool {
    let b = d.as_bytes();
    b.windows(2).all(|w| w[0] == w[1])
}
fn cnpj_valido(c: &str) -> bool {
    let d = digitos(c);
    if d.len() != 14 || todos_iguais(&d) {
        return false;
    }
    let b = d.as_bytes();
    let p1: [u8; 12] = [5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    let p2: [u8; 13] = [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    b[12] == b'0' + mod11(&b[..12], &p1) && b[13] == b'0' + mod11(&b[..13], &p2)
}
fn cpf_valido(c: &str) -> bool {
    let d = digitos(c);
    if d.len() != 11 || todos_iguais(&d) {
        return false;
    }
    let b = d.as_bytes();
    let p1: [u8; 9] = [10, 9, 8, 7, 6, 5, 4, 3, 2];
    let p2: [u8; 10] = [11, 10, 9, 8, 7, 6, 5, 4, 3, 2];
    b[9] == b'0' + mod11(&b[..9], &p1) && b[10] == b'0' + mod11(&b[..10], &p2)
}
/// Confere o pedido antes de montar.
pub fn validar(e: &Emitente, p: &Pedido, hoje: chrono::NaiveDate) -> Result<(), ErroNfse> {
    if !cnpj_valido(&e.cnpj) {
        return Err(ErroNfse::Dados("cnpj do emitente invalido".into()));
    }
    if digitos(&e.municipio_ibge).len() != 7 {
        return Err(ErroNfse::Dados("municipio ibge deve ter 7 digitos".into()));
    }
    if !matches!(e.op_simples.as_str(), "1" | "2" | "3") {
        return Err(ErroNfse::Dados("op_simples deve ser 1, 2 ou 3".into()));
    }
    if let Some(t) = &p.tomador {
        let doc = digitos(&t.documento);
        let ok = (doc.len() == 11 && cpf_valido(&doc)) || (doc.len() == 14 && cnpj_valido(&doc));
        if !ok {
            return Err(ErroNfse::Dados("documento do tomador invalido".into()));
        }
        if t.nome.trim().is_empty() || t.nome.chars().count() > 300 {
            return Err(ErroNfse::Dados("nome do tomador: 1 a 300 chars".into()));
        }
        if let Some(m) = &t.email {
            if m.chars().count() > 80 {
                return Err(ErroNfse::Dados("email do tomador excede 80 chars".into()));
            }
        }
    }
    if p.codigo_servico.len() != 6 || !p.codigo_servico.bytes().all(|c| c.is_ascii_digit()) {
        return Err(ErroNfse::Dados("codigo_servico deve ter 6 digitos".into()));
    }
    let desc = p.descricao.trim();
    if desc.is_empty() || desc.chars().count() > 2000 {
        return Err(ErroNfse::Dados("descricao: 1 a 2000 chars".into()));
    }
    if p.valor_centavos == 0 {
        return Err(ErroNfse::Dados("valor deve ser maior que zero".into()));
    }
    if p.competencia > hoje {
        return Err(ErroNfse::Dados("competencia nao pode ser futura".into()));
    }
    if p.numero == 0 || p.numero > 999_999_999_999_999 {
        return Err(ErroNfse::Dados("número da DPS: 1 a 15 dígitos".into()));
    }
    let serie = p.serie.trim();
    if serie.is_empty() || serie.len() > 5 || !serie.bytes().all(|c| c.is_ascii_digit()) {
        return Err(ErroNfse::Dados("serie: 1 a 5 digitos".into()));
    }
    Ok(())
}

/// "DPS" + IBGE (7) + "2" + CNPJ (14) + série (5, zeros à esquerda) + número (15, zeros à esquerda).
pub fn id_dps(e: &Emitente, serie: &str, numero: u64) -> String {
    let ibge = format!("{:0>7}", digitos(&e.municipio_ibge));
    let cnj = format!("{:0>14}", digitos(&e.cnpj));
    let sr = format!("{:0>5}", digitos(serie));
    format!("DPS{ibge}2{cnj}{sr}{numero:015}")
}
/// AAAA-MM-DDTHH:MM:SS-03:00 (Brasília, UTC-3 fixo).
pub fn data_hora_brasilia(t: chrono::DateTime<chrono::Utc>) -> String {
    // offset fixo; sem unwrap, o ramo None só perde a conversão de fuso
    let local = match chrono::FixedOffset::west_opt(3 * 3600) {
        Some(z) => t.with_timezone(&z).format("%Y-%m-%dT%H:%M:%S").to_string(),
        None => t.format("%Y-%m-%dT%H:%M:%S").to_string(),
    };
    format!("{local}-03:00")
}
fn reais(c: u64) -> String {
    format!("{}.{:02}", c / 100, c % 100)
}
fn t(nome: &str, valor: &str) -> String {
    format!("<{}>{}</{}>", nome, esc(valor), nome)
}

/// Devolve (id, xml).
pub fn montar_dps(
    amb: Ambiente,
    e: &Emitente,
    p: &Pedido,
    agora: chrono::DateTime<chrono::Utc>,
) -> Result<(String, String), ErroNfse> {
    let id = id_dps(e, &p.serie, p.numero);
    let dh = data_hora_brasilia(agora);
    // validações mínimas de formato
    let cnpj = digitos(&e.cnpj);
    if cnpj.len() != 14 {
        return Err(ErroNfse::Dados("CNPJ do emitente inválido".into()));
    }
    let ibge = digitos(&e.municipio_ibge);
    if ibge.len() != 7 {
        return Err(ErroNfse::Dados("IBGE do emitente inválido".into()));
    }
    let serv = digitos(&p.codigo_servico);
    if serv.len() != 6 {
        return Err(ErroNfse::Dados(
            "código de serviço deve ter 6 dígitos".into(),
        ));
    }
    let serie = digitos(&p.serie);
    if serie.is_empty() || serie.len() > 5 {
        return Err(ErroNfse::Dados("série inválida".into()));
    }
    let restr = amb == Ambiente::ProducaoRestrita;
    let mut s = String::with_capacity(1536);
    s.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?><DPS xmlns=\"");
    s.push_str(NS);
    s.push_str("\" versao=\"1.01\"><infDPS Id=\"");
    s.push_str(&id);
    s.push_str("\">");
    s.push_str(&t("tpAmb", amb.tp_amb()));
    s.push_str(&t("dhEmi", &dh));
    s.push_str(&t("verAplic", "zylos-nfse-1"));
    s.push_str(&t("serie", &format!("{serie:0>5}")));
    s.push_str(&t("nDPS", &p.numero.to_string()));
    s.push_str(&t("dCompet", &p.competencia.format("%Y-%m-%d").to_string()));
    s.push_str(&t("tpEmit", "1"));
    if restr {
        s.push_str(&t("finNFSe", "0"));
    }
    s.push_str(&t("cLocEmi", &ibge));
    s.push_str("<prest>");
    s.push_str(&t("CNPJ", &cnpj));
    if let Some(im) = &e.inscricao_municipal {
        let im = digitos(im);
        if !im.is_empty() {
            s.push_str(&t("IM", &im));
        }
    }
    s.push_str("<regTrib>");
    s.push_str(&t("opSimpNac", &e.op_simples));
    if e.op_simples == "3" {
        s.push_str(&t("regApTribSN", "1"));
    }
    s.push_str(&t("regEspTrib", "0"));
    s.push_str("</regTrib></prest>");
    if let Some(tm) = &p.tomador {
        let d = digitos(&tm.documento);
        let tag = match d.len() {
            11 => "CPF",
            14 => "CNPJ",
            _ => return Err(ErroNfse::Dados("documento do tomador inválido".into())),
        };
        s.push_str("<toma>");
        s.push_str(&t(tag, &d));
        s.push_str(&t("xNome", &tm.nome));
        if let Some(f) = &tm.fone {
            s.push_str(&t("fone", &digitos(f)));
        }
        if let Some(m) = &tm.email {
            s.push_str(&t("email", m));
        }
        s.push_str("</toma>");
    }
    s.push_str("<serv><locPrest>");
    s.push_str(&t("cLocPrestacao", &ibge));
    s.push_str("</locPrest><cServ>");
    s.push_str(&t("cTribNac", &serv));
    if restr {
        if let Some(nbs) = &p.nbs {
            s.push_str(&t("cNBS", nbs));
        }
        s.push_str(&t("xDescServ", &p.descricao));
    } else {
        s.push_str(&t("xDescServ", &p.descricao));
        if let Some(nbs) = &p.nbs {
            s.push_str(&t("cNBS", nbs));
        }
    }
    s.push_str("</cServ></serv><valores><vServPrest>");
    s.push_str(&t("vServ", &reais(p.valor_centavos)));
    s.push_str("</vServPrest><trib><tribMun>");
    s.push_str(&t("tribISSQN", "1"));
    s.push_str(&t("tpRetISSQN", "1"));
    s.push_str("</tribMun><totTrib>");
    if e.op_simples == "3" {
        let v = e.p_tot_trib_sn.as_deref().unwrap_or("0");
        s.push_str(&t("pTotTribSN", v));
    } else {
        s.push_str(&t("indTotTrib", "0"));
    }
    s.push_str("</totTrib></trib></valores></infDPS></DPS>");
    Ok((id, s))
}

/// Pedido de cancelamento (evento 101101). Motivo: "1" erro na emissão, "2" serviço não prestado, "9" outros.
pub fn montar_cancelamento(
    amb: Ambiente,
    e: &Emitente,
    chave_acesso: &str,
    motivo_codigo: &str,
    motivo: &str,
    agora: chrono::DateTime<chrono::Utc>,
) -> Result<String, ErroNfse> {
    // chave de acesso: 50 dígitos, sem máscara
    let chave = digitos(chave_acesso);
    if chave.len() != 50 {
        return Err(ErroNfse::Dados(format!(
            "chave com {} dígitos, esperados 50",
            chave.len()
        )));
    }
    if !matches!(motivo_codigo, "1" | "2" | "9") {
        return Err(ErroNfse::Dados(format!(
            "cMotivo inválido: {motivo_codigo}"
        )));
    }
    let m = motivo.trim();
    if m.is_empty() {
        return Err(ErroNfse::Dados("xMotivo vazio".to_string()));
    }
    // layout exige xMotivo com no mínimo 15 caracteres
    let m = if m.chars().count() < 15 {
        format!("{m}{}", ".".repeat(15 - m.chars().count()))
    } else {
        m.to_string()
    };
    if m.chars().count() > 255 {
        return Err(ErroNfse::Dados("xMotivo excede 255 caracteres".to_string()));
    }
    let cnpj_emitente = digitos(&e.cnpj);
    if cnpj_emitente.len() != 14 {
        return Err(ErroNfse::Dados(format!(
            "CNPJ do autor com {} dígitos",
            cnpj_emitente.len()
        )));
    }
    let dh = data_hora_brasilia(agora);
    let mut s = String::with_capacity(768);
    s.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?><pedRegEvento xmlns=\"");
    s.push_str(NS);
    s.push_str("\" versao=\"1.01\"><infPedReg Id=\"PRE");
    s.push_str(&chave);
    s.push_str("101101\">");
    s.push_str(&t("tpAmb", amb.tp_amb()));
    s.push_str(&t("verAplic", "zylos-nfse-1"));
    s.push_str(&t("dhEvento", &dh));
    s.push_str(&t("CNPJAutor", &cnpj_emitente));
    s.push_str(&t("chNFSe", &chave));
    s.push_str("<e101101>");
    s.push_str(&t("xDesc", "Cancelamento de NFS-e"));
    s.push_str(&t("cMotivo", motivo_codigo));
    s.push_str(&t("xMotivo", &m));
    s.push_str("</e101101></infPedReg></pedRegEvento>");
    Ok(s)
}

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use flate2::write::GzEncoder;
use flate2::Compression;
use ring::rand::SystemRandom;
use ring::signature::{RsaKeyPair, RSA_PKCS1_SHA256};
use sha2::{Digest, Sha256};
const DSIG: &str = "http://www.w3.org/2000/09/xmldsig#";
/// Acha o elemento <inf... Id="..."> e devolve (id, canônico, digest base64).
pub fn canonico_e_digest(xml: &str) -> Result<(String, String, String), ErroNfse> {
    let i = xml
        .find("<inf")
        .ok_or_else(|| ErroNfse::Dados("elemento <inf não achado".into()))?;
    let fim = xml[i..]
        .find('>')
        .ok_or_else(|| ErroNfse::Dados("abertura sem '>'".into()))?
        + i;
    let abert = &xml[i..=fim];
    let nome = abert[1..]
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_string();
    if nome.is_empty() {
        return Err(ErroNfse::Dados("elemento sem nome".into()));
    }
    let id = abert
        .split_once("Id=\"")
        .and_then(|(_, r)| r.split('"').next())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| ErroNfse::Dados("elemento sem Id".into()))?;
    let fecho = format!("</{nome}>");
    let f = xml[i..]
        .find(&fecho)
        .ok_or_else(|| ErroNfse::Dados(format!("{nome} sem fechamento")))?
        + i
        + fecho.len();
    // canônico = o elemento inteiro, com o xmlns explícito logo depois do nome
    let canonico = format!("<{nome} xmlns=\"{NS}\"{}", &xml[i + 1 + nome.len()..f]);
    let digest = B64.encode(Sha256::digest(canonico.as_bytes()));
    Ok((id.to_string(), canonico, digest))
}
pub fn signed_info(id: &str, digest: &str) -> String {
    format!("<CanonicalizationMethod Algorithm=\"http://www.w3.org/TR/2001/REC-xml-c14n-20010315\"></CanonicalizationMethod><SignatureMethod Algorithm=\"http://www.w3.org/2001/04/xmldsig-more#rsa-sha256\"></SignatureMethod><Reference URI=\"#{id}\"><Transforms><Transform Algorithm=\"http://www.w3.org/2000/09/xmldsig#enveloped-signature\"></Transform><Transform Algorithm=\"http://www.w3.org/TR/2001/REC-xml-c14n-20010315\"></Transform></Transforms><DigestMethod Algorithm=\"http://www.w3.org/2001/04/xmlenc#sha256\"></DigestMethod><DigestValue>{digest}</DigestValue></Reference>")
}
// DER puro entre os marcadores do rótulo pedido
fn pem_corpo(pem: &str, rotulo: &str) -> Result<Vec<u8>, ErroNfse> {
    let ini = format!("-----BEGIN {rotulo}-----");
    let fim = format!("-----END {rotulo}-----");
    let a = pem
        .find(&ini)
        .ok_or_else(|| ErroNfse::Chave(format!("{rotulo} ausente")))?
        + ini.len();
    let b = pem[a..]
        .find(&fim)
        .ok_or_else(|| ErroNfse::Chave(format!("{rotulo} sem fim")))?
        + a;
    let limpo: String = pem[a..b].chars().filter(|c| !c.is_whitespace()).collect();
    B64.decode(limpo)
        .map_err(|e| ErroNfse::Chave(format!("base64: {e}")))
}
/// Chave privada PKCS#8 (PEM "PRIVATE KEY") e certificado (PEM "CERTIFICATE") do A1.
pub struct Assinador {
    par: ring::signature::RsaKeyPair,
    cert_b64: String,
}
impl Assinador {
    pub fn de_pem(chave_pkcs8_pem: &str, cert_pem: &str) -> Result<Self, ErroNfse> {
        let par = RsaKeyPair::from_pkcs8(&pem_corpo(chave_pkcs8_pem, "PRIVATE KEY")?)
            .map_err(|e| ErroNfse::Chave(format!("chave privada: {e}")))?;
        let cert = pem_corpo(cert_pem, "CERTIFICATE")?;
        Ok(Self {
            par,
            cert_b64: B64.encode(cert),
        })
    }
    // RSA-PKCS#1-SHA256 sobre o <SignedInfo> canônico; insere antes do fechamento da raiz
    pub fn assinar(&self, xml: &str) -> Result<String, ErroNfse> {
        let (id, _, digest) = canonico_e_digest(xml)?;
        let info = signed_info(&id, &digest);
        let a_assinar = format!("<SignedInfo xmlns=\"{DSIG}\">{info}</SignedInfo>");
        let rnd = SystemRandom::new();
        let mut blob = vec![0u8; self.par.public().modulus_len()];
        self.par
            .sign(&RSA_PKCS1_SHA256, &rnd, a_assinar.as_bytes(), &mut blob)
            .map_err(|e| ErroNfse::Chave(format!("RSA: {e}")))?;
        let valor = B64.encode(&blob);
        let sig = format!("<Signature xmlns=\"{DSIG}\"><SignedInfo>{info}</SignedInfo><SignatureValue>{valor}</SignatureValue><KeyInfo><X509Data><X509Certificate>{}</X509Certificate></X509Data></KeyInfo></Signature>", self.cert_b64);
        let p = xml
            .rfind("</")
            .ok_or_else(|| ErroNfse::Dados("raiz sem fechamento".into()))?;
        Ok(format!("{}{sig}{}", &xml[..p], &xml[p..]))
    }
}
/// SHA-256 hex do XML: liga a aprovação ao conteúdo exato.
pub fn impressao(xml: &str) -> String {
    Sha256::digest(xml.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn gzip_b64(xml: &str) -> Result<String, ErroNfse> {
    use std::io::Write as _;
    let mut gz = GzEncoder::new(Vec::new(), Compression::default());
    gz.write_all(xml.as_bytes())
        .map_err(|e| ErroNfse::Dados(format!("gzip: {e}")))?;
    let z = gz
        .finish()
        .map_err(|e| ErroNfse::Dados(format!("gzip: {e}")))?;
    Ok(B64.encode(z))
}
pub fn corpo_envio_dps(xml_assinado: &str) -> Result<serde_json::Value, ErroNfse> {
    Ok(serde_json::json!({ "dpsXmlGZipB64": gzip_b64(xml_assinado)? }))
}
pub fn corpo_envio_evento(xml_assinado: &str) -> Result<serde_json::Value, ErroNfse> {
    Ok(serde_json::json!({ "pedidoRegistroEventoXmlGZipB64": gzip_b64(xml_assinado)? }))
}

/// Resumo em linguagem simples para a aprovação.
pub fn resumo(amb: Ambiente, e: &Emitente, p: &Pedido) -> String {
    // milhar com ponto, centavos com vírgula
    let (d, r) = (p.valor_centavos / 100, p.valor_centavos % 100);
    let m = format!("{}", d);
    let b = m.as_bytes();
    let mut v = String::new();
    for (i, ch) in b.iter().enumerate() {
        if i > 0 && (b.len() - i) % 3 == 0 {
            v.push('.');
        }
        v.push(*ch as char);
    }
    let a = match amb {
        Ambiente::Producao => "produção (vale de verdade)",
        Ambiente::ProducaoRestrita => "produção restrita (teste)",
    };
    let t = match &p.tomador {
        Some(t) => format!("Tomador: {} ({})", t.nome, t.documento),
        None => "Tomador: não informado".to_string(),
    };
    format!("Ambiente: {a}\nEmitente: CNPJ {}\n{t}\nServiço: {} — {}\nValor: R$ {v},{r:02}\nCompetência: {}", digitos(&e.cnpj), p.codigo_servico, p.descricao, p.competencia.format("%d/%m/%Y"))
}
#[cfg(test)]
mod testes {
    use super::*;
    use base64::engine::general_purpose::STANDARD;
    use chrono::{NaiveDate, TimeZone, Utc};
    use sha2::{Digest, Sha256};
    fn emitente() -> Emitente {
        Emitente {
            cnpj: "11222333000181".into(),
            municipio_ibge: "3550308".into(),
            inscricao_municipal: Some("115105457".into()),
            op_simples: "3".into(),
            p_tot_trib_sn: Some("2".into()),
        }
    }
    fn pedido(d: &str) -> Pedido {
        Pedido {
            serie: "1".into(),
            numero: 7,
            competencia: NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(),
            tomador: Some(Tomador {
                documento: "52998224725".into(),
                nome: "João da Silva".into(),
                email: None,
                fone: None,
            }),
            codigo_servico: "170101".into(),
            nbs: Some("123456789".into()),
            descricao: d.into(),
            valor_centavos: 123456,
        }
    }
    fn hoje() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 17).unwrap()
    }
    fn dt() -> chrono::DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 17, 15, 0, 0)
            .single()
            .unwrap()
    }
    #[test]
    fn id_tem_45_chars() {
        let id = id_dps(&emitente(), "1", 7);
        assert_eq!(id.chars().count(), 45);
        assert!(id.ends_with("00001000000000000007"));
    }
    #[test]
    fn hora_em_brasilia() {
        assert_eq!(data_hora_brasilia(dt()), "2026-12-17T12:00:00-03:00");
    }
    #[test]
    fn ordem_cnbs_por_ambiente() {
        let (_, x) = montar_dps(Ambiente::Producao, &emitente(), &pedido("H"), dt()).unwrap();
        let (_, y) =
            montar_dps(Ambiente::ProducaoRestrita, &emitente(), &pedido("H"), dt()).unwrap();
        // produção: xDescServ antes de cNBS; produção restrita: o contrário
        assert!(x.find("<xDescServ>").unwrap() < x.find("<cNBS>").unwrap());
        assert!(y.find("<cNBS>").unwrap() < y.find("<xDescServ>").unwrap());
    }
    #[test]
    fn descricao_escapada() {
        let (_, x) =
            montar_dps(Ambiente::Producao, &emitente(), &pedido("A & B <c>"), dt()).unwrap();
        assert!(x.contains("A &amp; B &lt;c&gt;"));
    }
    #[test]
    fn validar_recusa() {
        let mut ruim = emitente();
        ruim.cnpj = "11222333000182".into();
        assert!(validar(&ruim, &pedido("H"), hoje()).is_err());
        let mut zero = pedido("H");
        zero.valor_centavos = 0;
        assert!(validar(&emitente(), &zero, hoje()).is_err());
        let mut fut = pedido("H");
        fut.competencia = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
        assert!(validar(&emitente(), &fut, hoje()).is_err());
        assert!(validar(&emitente(), &pedido("H"), hoje()).is_ok());
    }
    #[test]
    fn cancelamento() {
        let e = emitente();
        let k = format!("{:050}", 123u64);
        let x = montar_cancelamento(Ambiente::Producao, &e, &k, "1", "erro", dt()).unwrap();
        assert!(x.contains("<xMotivo>erro...........</xMotivo>"));
        assert!(montar_cancelamento(Ambiente::Producao, &e, &k, "5", "erro", dt()).is_err());
    }
    #[test]
    fn canonico_e_digest_da_dps() {
        let (_, x) = montar_dps(Ambiente::Producao, &emitente(), &pedido("H"), dt()).unwrap();
        let (_, c, dg) = canonico_e_digest(&x).unwrap();
        assert!(c.starts_with("<infDPS xmlns=\"http://www.sped.fazenda.gov.br/nfse\" Id=\""));
        assert!(c.ends_with("</infDPS>") && c.contains("<vServ>"));
        assert_eq!(dg, STANDARD.encode(Sha256::digest(c.as_bytes())));
    }
    #[test]
    fn assinador_rejeita_lixo() {
        assert!(Assinador::de_pem("lixo", "lixo").is_err());
    }
    #[test]
    fn resumo_mostra_valor() {
        let s = resumo(Ambiente::ProducaoRestrita, &emitente(), &pedido("H"));
        assert!(s.contains("R$ 1.234,56"));
        assert!(s.contains("produção restrita (teste)"));
    }
}
