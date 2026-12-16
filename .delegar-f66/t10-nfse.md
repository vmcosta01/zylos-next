Você escreve Rust para o crate `zylos-juridico` do projeto zylos (item F66.16, nota fiscal de honorários pela NFS-e nacional, parte 1: montar e assinar, SEM rede). Nomes e comentários em português do Brasil. Dependências que você pode usar: `ring = "0.17"` (assinatura RSA), `base64 = "0.22"` (engine STANDARD), `flate2 = "1"` (gzip), `sha2 = "0.10"`, `chrono`, `serde`, `serde_json`, `thiserror`, `regex`. Nada mais (sem crate de XML: o XML é montado à mão já na forma canônica). Ideia reescrita do zero a partir de um emissor MIT em TypeScript.

## Regras do layout (NFS-e nacional, versão 1.01, namespace `http://www.sped.fazenda.gov.br/nfse`)
- XML canônico por construção: sem espaço entre tags, sem tag autofechada, texto escapado (& < >), namespace padrão só na raiz.
- Id da DPS = "DPS" + código IBGE do município (7) + "2" (CNPJ) + CNPJ (14 dígitos) + série (5, zeros à esquerda) + número (15, zeros à esquerda).
- Data e hora em Brasília, formato `AAAA-MM-DDTHH:MM:SS-03:00` (UTC-3 fixo).
- DPS: `<?xml version="1.0" encoding="UTF-8"?><DPS xmlns="NS" versao="1.01"><infDPS Id="ID">` + corpo + `</infDPS></DPS>`; corpo na ordem: tpAmb (1 produção, 2 produção restrita), dhEmi, verAplic ("zylos-nfse-1"), serie (5 dígitos), nDPS, dCompet (AAAA-MM-DD), tpEmit "1", [só em produção restrita: finNFSe "0"], cLocEmi, prest{CNPJ, [IM], regTrib{opSimpNac, [regApTribSN quando opSimpNac=="3", padrão "1"], regEspTrib "0"}}, [toma{CPF ou CNPJ (14 dígitos = CNPJ), xNome (até 300), [fone só dígitos], [email até 80]}], serv{locPrest{cLocPrestacao}, cServ{ em produção: cTribNac, xDescServ, [cNBS]; em produção restrita: cTribNac, [cNBS], xDescServ }}, valores{vServPrest{vServ (reais com 2 casas, ponto)}, trib{tribMun{tribISSQN "1", tpRetISSQN "1"}, totTrib{ opSimpNac=="3" ? pTotTribSN (percentual informado, padrão "0") : indTotTrib "0" }}}.
- Cancelamento (evento 101101): `<?xml version="1.0" encoding="UTF-8"?><pedRegEvento xmlns="NS" versao="1.01"><infPedReg Id="PRE<chave de acesso 50 dígitos>101101">` + tpAmb, verAplic, dhEvento, CNPJAutor, chNFSe, e101101{xDesc "Cancelamento de NFS-e", cMotivo ("1" erro na emissão, "2" serviço não prestado, "9" outros), xMotivo (15 a 255 caracteres; menor que 15 completa com pontos)} + `</infPedReg></pedRegEvento>`.
- Assinatura XML-DSig enveloped: pegue o elemento `<inf... Id="...">...</inf...>`; forma canônica = o elemento com `xmlns="NS"` inserido logo depois do nome (`<infDPS xmlns="NS" Id=`); DigestValue = base64(SHA-256(canônico)); SignedInfo = `<CanonicalizationMethod Algorithm="http://www.w3.org/TR/2001/REC-xml-c14n-20010315"></CanonicalizationMethod><SignatureMethod Algorithm="http://www.w3.org/2001/04/xmldsig-more#rsa-sha256"></SignatureMethod><Reference URI="#ID"><Transforms><Transform Algorithm="http://www.w3.org/2000/09/xmldsig#enveloped-signature"></Transform><Transform Algorithm="http://www.w3.org/TR/2001/REC-xml-c14n-20010315"></Transform></Transforms><DigestMethod Algorithm="http://www.w3.org/2001/04/xmlenc#sha256"></DigestMethod><DigestValue>D</DigestValue></Reference>`; SignatureValue = base64(RSA PKCS#1 v1.5 SHA-256 sobre `<SignedInfo xmlns="http://www.w3.org/2000/09/xmldsig#">` + SignedInfo + `</SignedInfo>`); a `<Signature xmlns="http://www.w3.org/2000/09/xmldsig#"><SignedInfo>…</SignedInfo><SignatureValue>…</SignatureValue><KeyInfo><X509Data><X509Certificate>CERT_B64</X509Certificate></X509Data></KeyInfo></Signature>` entra antes do fechamento da raiz.
- Envio: corpo JSON `{"dpsXmlGZipB64": base64(gzip(xml assinado))}` em `POST https://<sefin>/SefinNacional/nfse`; cancelamento `{"pedidoRegistroEventoXmlGZipB64": ...}` em `POST https://<sefin>/SefinNacional/nfse/<chave>/eventos`. Hosts: produção `sefin.nfse.gov.br`, produção restrita `sefin.producaorestrita.nfse.gov.br`.

## Arquivo NOVO `crates/zylos-juridico/src/nfse.rs` (inteiro)
```rust
pub const NS: &str = "http://www.sped.fazenda.gov.br/nfse";
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)] #[serde(rename_all = "snake_case")] pub enum Ambiente { Producao, ProducaoRestrita }
impl Ambiente { pub fn host(self) -> &'static str; pub fn tp_amb(self) -> &'static str; }
#[derive(Debug, Clone, Serialize, Deserialize)] pub struct Emitente { pub cnpj: String, pub municipio_ibge: String, #[serde(default)] pub inscricao_municipal: Option<String>, /* "1" não optante, "2" MEI, "3" ME/EPP */ pub op_simples: String, #[serde(default)] pub p_tot_trib_sn: Option<String> }
#[derive(Debug, Clone, Serialize, Deserialize)] pub struct Tomador { pub documento: String, pub nome: String, #[serde(default)] pub email: Option<String>, #[serde(default)] pub fone: Option<String> }
#[derive(Debug, Clone, Serialize, Deserialize)] pub struct Pedido { pub serie: String, pub numero: u64, pub competencia: chrono::NaiveDate, #[serde(default)] pub tomador: Option<Tomador>, /* 6 dígitos, ex. "170101" (advocacia) */ pub codigo_servico: String, #[serde(default)] pub nbs: Option<String>, pub descricao: String, pub valor_centavos: u64 }
#[derive(Debug, thiserror::Error)] pub enum ErroNfse { #[error("{0}")] Dados(String), #[error("chave ou certificado: {0}")] Chave(String) }
/// Confere o pedido antes de montar: CNPJ com 14 dígitos e dígitos verificadores válidos; CPF (11) ou CNPJ (14) válido do tomador; município com 7 dígitos; código de serviço com 6 dígitos; descrição 1..=2000 caracteres; valor > 0; competência não posterior a `hoje`; série 1..=5 dígitos.
pub fn validar(e: &Emitente, p: &Pedido, hoje: chrono::NaiveDate) -> Result<(), ErroNfse>;
pub fn id_dps(e: &Emitente, serie: &str, numero: u64) -> String;
pub fn data_hora_brasilia(t: chrono::DateTime<chrono::Utc>) -> String;
/// Devolve (id, xml).
pub fn montar_dps(amb: Ambiente, e: &Emitente, p: &Pedido, agora: chrono::DateTime<chrono::Utc>) -> Result<(String, String), ErroNfse>;
pub fn montar_cancelamento(amb: Ambiente, e: &Emitente, chave_acesso: &str, motivo_codigo: &str, motivo: &str, agora: chrono::DateTime<chrono::Utc>) -> Result<String, ErroNfse>; // chave: 50 dígitos; código só "1","2","9"
/// A chave privada (PEM "PRIVATE KEY", PKCS#8) e o certificado (PEM "CERTIFICATE") do A1.
pub struct Assinador { par: ring::signature::RsaKeyPair, cert_b64: String }
impl Assinador { pub fn de_pem(chave_pkcs8_pem: &str, cert_pem: &str) -> Result<Self, ErroNfse>; pub fn assinar(&self, xml: &str) -> Result<String, ErroNfse>; }
/// SHA-256 hex do XML (para o registro e para ligar a aprovação ao conteúdo exato).
pub fn impressao(xml: &str) -> String;
pub fn corpo_envio_dps(xml_assinado: &str) -> serde_json::Value;
pub fn corpo_envio_evento(xml_assinado: &str) -> serde_json::Value;
/// Resumo em linguagem simples para a aprovação: emitente, tomador, serviço, valor em reais ("R$ 1.234,56"), competência, ambiente.
pub fn resumo(amb: Ambiente, e: &Emitente, p: &Pedido) -> String;
```
Testes: Id com 45 caracteres no formato certo; data em Brasília; ordem do cNBS por ambiente; texto com & e < escapado; validar recusa CNPJ inválido, valor 0, competência futura; cancelamento completa motivo curto com pontos; assinatura: gere nos testes um par RSA? NÃO dá com ring (não gera RSA). Então inclua nos testes uma chave RSA 2048 PKCS#8 de TESTE em PEM gerada por você? Não invente bytes. Em vez disso: teste `assinar` só para erro com PEM inválido, e teste a parte determinística separando `fn canonico_e_digest(xml) -> (String /*id*/, String /*canônico*/, String /*digest b64*/)` (pública) e `fn signed_info(id, digest) -> String` (pública): confira que o canônico tem `xmlns` inserido e que o digest bate com SHA-256 calculado no teste.

PROTOCOLO DE RESPOSTA (obrigatório): só o arquivo, cada linha começando com "¦ " e cada espaço de indentação inicial escrito como "·". Nada além disso.
