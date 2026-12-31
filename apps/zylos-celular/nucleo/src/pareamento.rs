use std::net::{IpAddr, SocketAddr};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use futures_util::future::BoxFuture;
use futures_util::stream::{FuturesUnordered, StreamExt};
use serde::{Deserialize, Serialize};
use zylos_celular_tunel::{Chave, Destino, Saida};

use crate::tls;
use crate::ErroNucleo;

/// Prazo de cada pedido curto ao PC.
const PRAZO: Duration = Duration::from_secs(10);
/// Prazo para um endereço da rede de casa responder.
const PRAZO_CASA: Duration = Duration::from_secs(4);
/// Prazo do túnel, que ainda acha a ponte e o PC.
const PRAZO_TUNEL: Duration = Duration::from_secs(12);
/// Quanto a rede de casa sai na frente do túnel.
const VANTAGEM_DE_CASA: Duration = Duration::from_millis(1500);
/// O mesmo, quando a última resposta veio pelo túnel.
const VANTAGEM_NA_RUA: Duration = Duration::from_millis(300);
pub const PORTA_PADRAO: u16 = 3918;
pub const MAX_BYTES_CONVITE: usize = 2000;
pub const MAX_ENDERECOS: usize = 8;
pub const MAX_NOME_PC: usize = 80;
pub const MAX_NOME_APARELHO: usize = 100;

/// Convite lido do QR. `codigo` já normalizado (maiúsculas, `0`→`O`, `1`→`I`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Convite {
    pub codigo: String,
    pub enderecos: Vec<SocketAddr>,
    pub impressao: String,
    pub nome_pc: String,
}

/// Por onde o PC respondeu.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Caminho {
    Casa(SocketAddr),
    Tunel,
}

/// O acesso pela internet (32.12): a chave deste celular no túnel e onde achar o PC.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Fora {
    pub chave: String,
    pub destino: Destino,
}

impl std::fmt::Debug for Fora {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Fora")
            .field("chave", &"***")
            .field("destino", &self.destino)
            .finish()
    }
}

/// Vínculo guardado no cofre. O `Debug` esconde o token.
#[derive(Serialize, Deserialize)]
pub struct Vinculo {
    pub aparelho: String,
    pub token: String,
    pub impressao: String,
    pub enderecos: Vec<SocketAddr>,
    pub nome_pc: String,
    /// Vínculo gravado antes do 32.12 não tem o campo.
    #[serde(default)]
    fora: Mutex<Option<Fora>>,
    /// Último caminho que respondeu bem; só memória, não vai para o cofre.
    #[serde(skip)]
    ultimo_bom: Mutex<Option<Caminho>>,
    /// Túnel aberto; soltar fecha.
    #[serde(skip)]
    saida: tokio::sync::Mutex<Option<Saida>>,
}

impl std::fmt::Debug for Vinculo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Vinculo")
            .field("aparelho", &self.aparelho)
            .field("token", &"***")
            .field("impressao", &self.impressao)
            .field("enderecos", &self.enderecos)
            .field("nome_pc", &self.nome_pc)
            .field("fora", &self.fora().is_some())
            .finish()
    }
}

/// Estado do aparelho, como vem de `GET /api/v1/celular/eu`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Situacao {
    pub id: String,
    pub estado: EstadoSituacao,
    pub nome: String,
    pub papel: String,
    pub pode_aprovar: bool,
    pub pode_executar: bool,
    pub travado: bool,
    pub controle_permitido: bool,
    /// O PC aceita este celular pela internet; `None` com a chave desligada lá.
    pub fora: Option<ForaDoPc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ForaDoPc {
    #[serde(flatten)]
    pub destino: Destino,
    /// O PC já tem uma chave deste celular.
    pub registrada: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EstadoSituacao {
    Pendente { conferencia: String },
    Ativo,
}

/// Aqui dentro só há atribuições: um pânico com a trava na mão não deixa nada pela metade.
fn abrir_trava<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Normaliza o código igual ao `normalize_code` do gateway: só ASCII alfanumérico,
/// maiúsculas, `0`→`O`, `1`→`I`. O alfabeto do gateway não gera esses quatro, então
/// um código com eles é erro de digitação e não casa com nada.
pub fn normalizar_codigo(codigo: &str) -> String {
    codigo
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| match c.to_ascii_uppercase() {
            '0' => 'O',
            '1' => 'I',
            o => o,
        })
        .collect()
}

/// Impressão curta para conferência visual: 20 hex em grupos de 4 com hífen, maiúsculos.
pub fn impressao_curta(impressao: &str) -> String {
    let maiusculas = impressao.to_ascii_uppercase();
    let letras: Vec<char> = maiusculas.chars().take(20).collect();
    letras
        .chunks(4)
        .map(String::from_iter)
        .collect::<Vec<_>>()
        .join("-")
}

/// Rede privada, loopback, link-local, ULA ou 100.64/10. IPv4 mapeado conta como o IPv4.
pub fn endereco_privado(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(v4) => {
            let o = v4.octets();
            v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || (o[0] == 100 && (o[1] & 0b1100_0000) == 64)
        }
        IpAddr::V6(v6) => {
            let s = v6.segments();
            v6.is_loopback() || (s[0] & 0xfe00) == 0xfc00 || (s[0] & 0xffc0) == 0xfe80
        }
    }
}

fn erro_convite(msg: &str) -> ErroNucleo {
    ErroNucleo::Convite(msg.to_string())
}

/// Lê um `ip:porta` (IPv6 entre colchetes) e exige rede privada e porta ≠ 0.
fn ler_endereco(texto: &str) -> Result<SocketAddr, ErroNucleo> {
    let addr: SocketAddr = texto
        .parse()
        .map_err(|_| erro_convite("endereço inválido"))?;
    if addr.port() == 0 {
        return Err(erro_convite("porta zero"));
    }
    if !endereco_privado(addr.ip()) {
        return Err(erro_convite("endereço fora da rede privada"));
    }
    Ok(addr)
}

/// Lê o QR `zylos://parear?c=..&e=..&f=..&n=..`. Texto que não é do zylos vira
/// `Convite("Esse QR não é de um PC com zylos")`.
pub fn ler_convite(texto: &str) -> Result<Convite, ErroNucleo> {
    if texto.len() > MAX_BYTES_CONVITE {
        return Err(erro_convite("convite grande demais"));
    }
    let Some(restante) = texto.strip_prefix("zylos://parear") else {
        return Err(ErroNucleo::Convite(
            "Esse QR não é de um PC com zylos".to_string(),
        ));
    };
    let Some(query) = restante.strip_prefix('?') else {
        return Err(erro_convite("convite sem parâmetros"));
    };
    let mut codigo = None;
    let mut enderecos: Option<Vec<SocketAddr>> = None;
    let mut impressao = None;
    let mut nome_pc = None;
    for par in query.split('&') {
        let Some((chave, valor)) = par.split_once('=') else {
            return Err(erro_convite("parâmetro sem valor"));
        };
        let valor = percent_decode(valor)?;
        match chave {
            "c" => codigo = Some(valor),
            "e" => {
                let lista: Vec<&str> = valor.split(',').collect();
                if lista.is_empty() || lista.len() > MAX_ENDERECOS {
                    return Err(erro_convite("quantidade de endereços inválida"));
                }
                let mut v = Vec::with_capacity(lista.len());
                for item in lista {
                    v.push(ler_endereco(item.trim())?);
                }
                enderecos = Some(v);
            }
            "f" => impressao = Some(valor),
            "n" => nome_pc = Some(valor),
            _ => {}
        }
    }
    let Some(codigo) = codigo else {
        return Err(erro_convite("sem código"));
    };
    let codigo = normalizar_codigo(&codigo);
    if codigo.len() != 8 {
        return Err(erro_convite("código precisa ter 8 caracteres"));
    }
    let Some(enderecos) = enderecos else {
        return Err(erro_convite("sem endereços"));
    };
    let Some(impressao) = impressao else {
        return Err(erro_convite("sem impressão"));
    };
    if impressao.len() != 64 || !impressao.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(erro_convite("impressão precisa ter 64 hex"));
    }
    let nome_pc = nome_pc.unwrap_or_default();
    if nome_pc.chars().count() > MAX_NOME_PC || nome_pc.chars().any(char::is_control) {
        return Err(erro_convite("nome do PC inválido"));
    }
    Ok(Convite {
        codigo,
        enderecos,
        impressao: impressao.to_ascii_lowercase(),
        nome_pc,
    })
}

/// Decodifica `%XX` e `+` (espaço). Erro em `%` solto ou byte inválido.
fn percent_decode(texto: &str) -> Result<String, ErroNucleo> {
    let bytes = texto.as_bytes();
    let mut saida = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' => {
                if i + 2 >= bytes.len() {
                    return Err(erro_convite("percentual incompleto"));
                }
                let hi = hex_valor(bytes[i + 1]).ok_or_else(|| erro_convite("hex inválido"))?;
                let lo = hex_valor(bytes[i + 2]).ok_or_else(|| erro_convite("hex inválido"))?;
                saida.push(hi << 4 | lo);
                i += 3;
            }
            b'+' => {
                saida.push(b' ');
                i += 1;
            }
            b => {
                saida.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8(saida).map_err(|_| erro_convite("utf-8 inválido"))
}

fn hex_valor(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Aceita `ip` (porta 3918) ou `ip:porta`, com as mesmas regras de rede privada.
pub fn endereco_digitado(endereco: &str) -> Result<SocketAddr, ErroNucleo> {
    let texto = endereco.trim();
    if texto.is_empty() {
        return Err(erro_convite("endereço vazio"));
    }
    let addr: SocketAddr = match texto.parse() {
        Ok(a) => a,
        Err(_) => {
            // Sem porta: tenta só o IP e usa a porta padrão.
            let ip: IpAddr = texto
                .parse()
                .map_err(|_| erro_convite("endereço inválido"))?;
            SocketAddr::new(ip, PORTA_PADRAO)
        }
    };
    if addr.port() == 0 {
        return Err(erro_convite("porta zero"));
    }
    if !endereco_privado(addr.ip()) {
        return Err(erro_convite("endereço fora da rede privada"));
    }
    Ok(addr)
}

/// [`endereco_digitado`] mais o código de 8 caracteres mostrado no PC.
pub fn convite_digitado(endereco: &str, codigo: &str) -> Result<(SocketAddr, String), ErroNucleo> {
    let addr = endereco_digitado(endereco)?;
    let codigo = normalizar_codigo(codigo);
    if codigo.len() != 8 {
        return Err(erro_convite("código precisa ter 8 caracteres"));
    }
    Ok((addr, codigo))
}

#[derive(Serialize)]
struct CorpoParear<'a> {
    code: &'a str,
    device_name: &'a str,
    platform: &'a str,
}

#[derive(Deserialize)]
struct RespostaParear {
    device: RespostaAparelho,
    token: String,
    conferencia: String,
}

#[derive(Deserialize)]
struct RespostaAparelho {
    id: String,
}

/// Tenta os endereços em ordem, 5 s cada. `OutraIdentidade` não encerra a busca;
/// se nenhum servir e algum deu isso, é esse o erro.
pub async fn parear(c: &Convite, nome: &str) -> Result<(Vinculo, String), ErroNucleo> {
    if nome.trim().is_empty()
        || nome.chars().count() > MAX_NOME_APARELHO
        || nome.chars().any(char::is_control)
    {
        return Err(ErroNucleo::Convite("nome do aparelho inválido".to_string()));
    }
    let plataforma = if cfg!(target_os = "android") {
        "android"
    } else if cfg!(target_os = "ios") {
        "ios"
    } else {
        "other"
    };
    let mut outra_identidade = false;
    let mut ultimo: Option<ErroNucleo> = None;
    for addr in &c.enderecos {
        match tentar_parear(c, addr, nome, plataforma).await {
            Ok((vinculo, conferencia)) => {
                let mut v = vinculo;
                // O endereço que respondeu vai para a frente.
                v.enderecos.retain(|a| a != addr);
                v.enderecos.insert(0, *addr);
                return Ok((v, conferencia));
            }
            Err(ErroNucleo::OutraIdentidade) => {
                outra_identidade = true;
                ultimo = Some(ErroNucleo::OutraIdentidade);
            }
            Err(e) => ultimo = Some(e),
        }
    }
    if outra_identidade {
        return Err(ErroNucleo::OutraIdentidade);
    }
    Err(ultimo.unwrap_or(ErroNucleo::ForaDoAlcance(
        "nenhum endereço respondeu".to_string(),
    )))
}

async fn tentar_parear(
    c: &Convite,
    addr: &SocketAddr,
    nome: &str,
    plataforma: &str,
) -> Result<(Vinculo, String), ErroNucleo> {
    let cliente = tls::cliente(&c.impressao, PRAZO_CASA)?;
    let url = format!("https://{addr}/api/v1/celular/parear");
    let corpo = CorpoParear {
        code: &c.codigo,
        device_name: nome,
        platform: plataforma,
    };
    let resp = tokio::time::timeout(
        Duration::from_secs(5),
        cliente.post(&url).json(&corpo).send(),
    )
    .await
    .map_err(|_| ErroNucleo::ForaDoAlcance("tempo esgotado".to_string()))?
    .map_err(tls::traduzir)?;
    let status = resp.status();
    if status.is_success() {
        let r: RespostaParear = resp.json().await.map_err(tls::traduzir)?;
        let vinculo = Vinculo {
            aparelho: r.device.id,
            token: r.token,
            impressao: c.impressao.clone(),
            enderecos: c.enderecos.clone(),
            nome_pc: c.nome_pc.clone(),
            fora: Mutex::default(),
            ultimo_bom: Mutex::default(),
            saida: Default::default(),
        };
        return Ok((vinculo, r.conferencia));
    }
    if status.as_u16() == 400 {
        return Err(ErroNucleo::Codigo);
    }
    if status.as_u16() == 429 {
        let espera = resp
            .headers()
            .get("retry-after")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(300);
        return Err(ErroNucleo::Espere(espera));
    }
    if status.as_u16() == 403 || status.as_u16() == 409 {
        let texto = resp.text().await.unwrap_or_default();
        let mensagem = serde_json::from_str::<serde_json::Value>(&texto)
            .ok()
            .and_then(|v| v.get("error").and_then(|e| e.as_str()).map(str::to_string))
            .unwrap_or_else(|| format!("recusado ({})", status.as_u16()));
        return Err(ErroNucleo::Recusado(mensagem));
    }
    Err(ErroNucleo::ForaDoAlcance(format!(
        "status {}",
        status.as_u16()
    )))
}

impl Vinculo {
    /// Só para teste: um vínculo com esse endereço e essa impressão.
    #[cfg(test)]
    pub fn de_teste(endereco: SocketAddr, impressao: String) -> Self {
        Vinculo {
            aparelho: "dev-1".into(),
            token: "tok-do-aparelho".into(),
            impressao,
            enderecos: vec![endereco],
            nome_pc: "PC".into(),
            fora: Mutex::default(),
            ultimo_bom: Mutex::default(),
            saida: Default::default(),
        }
    }

    pub fn fora(&self) -> Option<Fora> {
        abrir_trava(&self.fora).clone()
    }

    /// Troca o acesso pela internet e fecha o túnel que estiver aberto.
    pub async fn definir_fora(&self, fora: Option<Fora>) {
        *abrir_trava(&self.fora) = fora;
        *self.saida.lock().await = None;
        abrir_trava(&self.ultimo_bom).take_if(|c| *c == Caminho::Tunel);
    }

    /// O PC respondeu pela internet na última vez.
    pub fn pelo_tunel(&self) -> bool {
        *abrir_trava(&self.ultimo_bom) == Some(Caminho::Tunel)
    }

    /// Primeiro caminho que responde `GET /celular/eu` com o token (a rota que atende também
    /// o aparelho ainda pendente): os endereços de casa todos juntos e, pouco depois, o túnel.
    pub async fn alcancar(&self) -> Result<(reqwest::Client, String), ErroNucleo> {
        let mut tentativas: FuturesUnordered<BoxFuture<'_, Result<_, ErroNucleo>>> =
            FuturesUnordered::new();
        let em_casa = tls::cliente(&self.impressao, PRAZO_CASA)?;
        for &addr in &self.enderecos {
            let cliente = em_casa.clone();
            tentativas.push(Box::pin(async move {
                let base = self.tentar(&cliente, addr, PRAZO_CASA).await?;
                Ok((Caminho::Casa(addr), cliente, base))
            }));
        }
        if let Some(fora) = self.fora() {
            let espera = if self.pelo_tunel() {
                VANTAGEM_NA_RUA
            } else {
                VANTAGEM_DE_CASA
            };
            let cliente = tls::cliente(&self.impressao, PRAZO_TUNEL)?;
            tentativas.push(Box::pin(async move {
                tokio::time::sleep(espera).await;
                let addr = self.abrir_saida(fora).await?;
                let base = self.tentar(&cliente, addr, PRAZO_TUNEL).await?;
                Ok((Caminho::Tunel, cliente, base))
            }));
        }
        let mut erro = ErroNucleo::ForaDoAlcance("nenhum endereço respondeu".to_string());
        let achado = loop {
            match tentativas.next().await {
                Some(Ok(achado)) => break Some(achado),
                Some(Err(ErroNucleo::Desconectado)) => return Err(ErroNucleo::Desconectado),
                Some(Err(e)) => erro = e,
                None => break None,
            }
        };
        drop(tentativas);
        *abrir_trava(&self.ultimo_bom) = achado.as_ref().map(|(caminho, ..)| *caminho);
        let (caminho, cliente, base) = achado.ok_or(erro)?;
        if caminho != Caminho::Tunel {
            // De volta em casa: o túnel aberto só gastaria bateria.
            if let Ok(mut saida) = self.saida.try_lock() {
                *saida = None;
            }
        }
        Ok((cliente, base))
    }

    async fn abrir_saida(&self, fora: Fora) -> Result<SocketAddr, ErroNucleo> {
        let mut saida = self.saida.lock().await;
        if let Some(aberta) = &*saida {
            return Ok(aberta.endereco());
        }
        let sem_tunel = |e| ErroNucleo::ForaDoAlcance(format!("túnel: {e}"));
        let chave = Chave::de_hex(&fora.chave).map_err(sem_tunel)?;
        let nova = Saida::abrir(chave, fora.destino).await.map_err(sem_tunel)?;
        let endereco = nova.endereco();
        *saida = Some(nova);
        Ok(endereco)
    }

    /// `GET /celular/eu` em `addr`; devolve a base que respondeu.
    async fn tentar(
        &self,
        cliente: &reqwest::Client,
        addr: SocketAddr,
        prazo: Duration,
    ) -> Result<String, ErroNucleo> {
        let base = format!("https://{addr}");
        let resp = cliente
            .get(format!("{base}/api/v1/celular/eu"))
            .bearer_auth(&self.token)
            .timeout(prazo)
            .send()
            .await
            .map_err(tls::traduzir)?;
        match resp.status().as_u16() {
            200..=299 => Ok(base),
            401 => Err(ErroNucleo::Desconectado),
            s => Err(ErroNucleo::ForaDoAlcance(format!("status {s}"))),
        }
    }
}

#[derive(Deserialize)]
struct RespostaEu {
    id: String,
    #[serde(default)]
    estado: Option<String>,
    #[serde(default)]
    conferencia: Option<String>,
    #[serde(default)]
    nome: Option<String>,
    #[serde(default)]
    papel: Option<String>,
    #[serde(default)]
    pode: Option<Pode>,
    #[serde(default)]
    travado: Option<bool>,
    #[serde(default)]
    controle_permitido: Option<bool>,
    #[serde(default)]
    fora: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct Pode {
    #[serde(default)]
    aprovar: bool,
    #[serde(default)]
    executar: bool,
}

/// `GET /api/v1/celular/eu`. 401 com `erro: "aparelho"` = `Desconectado`.
pub async fn situacao(v: &Vinculo) -> Result<Situacao, ErroNucleo> {
    let (cliente, base) = v.alcancar().await?;
    let resp = cliente
        .get(format!("{base}/api/v1/celular/eu"))
        .bearer_auth(&v.token)
        .timeout(PRAZO)
        .send()
        .await
        .map_err(tls::traduzir)?;
    if resp.status().as_u16() == 401 {
        let texto = resp.text().await.unwrap_or_default();
        if serde_json::from_str::<serde_json::Value>(&texto)
            .ok()
            .and_then(|j| j.get("erro").and_then(|e| e.as_str()).map(str::to_string))
            .as_deref()
            == Some("aparelho")
        {
            return Err(ErroNucleo::Desconectado);
        }
        return Err(ErroNucleo::ForaDoAlcance("não autorizado".to_string()));
    }
    if !resp.status().is_success() {
        return Err(ErroNucleo::ForaDoAlcance(format!(
            "status {}",
            resp.status().as_u16()
        )));
    }
    let r: RespostaEu = resp.json().await.map_err(tls::traduzir)?;
    let estado = match r.estado.as_deref() {
        Some("pendente") => EstadoSituacao::Pendente {
            conferencia: r.conferencia.unwrap_or_default(),
        },
        _ => EstadoSituacao::Ativo,
    };
    Ok(Situacao {
        id: r.id,
        estado,
        nome: r.nome.unwrap_or_default(),
        papel: r.papel.unwrap_or_default(),
        pode_aprovar: r.pode.as_ref().map(|p| p.aprovar).unwrap_or(false),
        pode_executar: r.pode.as_ref().map(|p| p.executar).unwrap_or(false),
        travado: r.travado.unwrap_or(false),
        controle_permitido: r.controle_permitido.unwrap_or(false),
        fora: r.fora.and_then(ler_fora),
    })
}

/// O que o PC oferece para fora de casa. Oferta estragada não derruba o resto da resposta.
fn ler_fora(valor: serde_json::Value) -> Option<ForaDoPc> {
    let lido = serde_json::from_value::<ForaDoPc>(valor)
        .map_err(|e| e.to_string())
        .and_then(|f| f.destino.validar().map(|()| f).map_err(|e| e.to_string()));
    lido.inspect_err(|erro| tracing::warn!(%erro, "acesso fora de casa inválido na resposta do PC"))
        .ok()
}

/// `POST /api/v1/celular/eu/fora`: o PC passa a aceitar esta chave do túnel. Só vale em casa.
pub async fn registrar_fora(v: &Vinculo, chave_publica: &str) -> Result<Destino, ErroNucleo> {
    let (cliente, base) = v.alcancar().await?;
    let resp = cliente
        .post(format!("{base}/api/v1/celular/eu/fora"))
        .bearer_auth(&v.token)
        .json(&serde_json::json!({ "chave": chave_publica }))
        .timeout(PRAZO)
        .send()
        .await
        .map_err(tls::traduzir)?;
    if !resp.status().is_success() {
        return Err(ErroNucleo::Recusado(format!(
            "status {}",
            resp.status().as_u16()
        )));
    }
    let destino: Destino = resp.json().await.map_err(tls::traduzir)?;
    destino
        .validar()
        .map_err(|e| ErroNucleo::Recusado(e.to_string()))?;
    Ok(destino)
}

/// `DELETE /api/v1/celular/eu`; `Desconectado` conta como feito.
pub async fn desparear(v: &Vinculo) -> Result<(), ErroNucleo> {
    let (cliente, base) = match v.alcancar().await {
        Err(ErroNucleo::Desconectado) => return Ok(()),
        r => r?,
    };
    let resp = cliente
        .delete(format!("{base}/api/v1/celular/eu"))
        .bearer_auth(&v.token)
        .timeout(PRAZO)
        .send()
        .await
        .map_err(tls::traduzir)?;
    if resp.status().as_u16() == 401 {
        return Ok(());
    }
    if resp.status().is_success() {
        return Ok(());
    }
    Err(ErroNucleo::ForaDoAlcance(format!(
        "status {}",
        resp.status().as_u16()
    )))
}

/// Sessão da tela do PC (95.1): `modo` é `ver` ou `mexer`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TelaAberta {
    pub sessao: String,
    pub modo: String,
    pub segundos: u64,
}

/// `POST /api/v1/celular/tela/abrir`. A recusa traz a frase do PC.
pub async fn abrir_tela(v: &Vinculo, modo: &str) -> Result<TelaAberta, ErroNucleo> {
    let (cliente, base) = v.alcancar().await?;
    let resp = cliente
        .post(format!("{base}/api/v1/celular/tela/abrir"))
        .bearer_auth(&v.token)
        .json(&serde_json::json!({ "modo": modo }))
        .timeout(PRAZO)
        .send()
        .await
        .map_err(tls::traduzir)?;
    if resp.status().is_success() {
        return resp.json().await.map_err(tls::traduzir);
    }
    Err(recusa(resp).await)
}

/// O erro de uma resposta recusada, com a frase do PC quando ele mandou uma.
pub(crate) async fn recusa(resp: reqwest::Response) -> ErroNucleo {
    let status = resp.status().as_u16();
    if status == 401 {
        return ErroNucleo::Desconectado;
    }
    let corpo: serde_json::Value = resp.json().await.unwrap_or_default();
    ErroNucleo::Recusado(match corpo["error"].as_str() {
        Some(frase) => frase.into(),
        None => format!("o PC recusou (status {status})"),
    })
}

/// `POST /api/v1/celular/eu/travar`.
pub async fn travar_aprovacoes(v: &Vinculo) -> Result<(), ErroNucleo> {
    let (cliente, base) = v.alcancar().await?;
    let resp = cliente
        .post(format!("{base}/api/v1/celular/eu/travar"))
        .bearer_auth(&v.token)
        .timeout(PRAZO)
        .send()
        .await
        .map_err(tls::traduzir)?;
    if resp.status().is_success() {
        Ok(())
    } else {
        Err(ErroNucleo::ForaDoAlcance(format!(
            "status {}",
            resp.status().as_u16()
        )))
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use axum::{
        http::StatusCode,
        routing::{get, post},
        Json, Router,
    };
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    fn convite_valido() -> Convite {
        Convite {
            codigo: "ABCDEFGH".to_string(),
            enderecos: vec![SocketAddr::from(([192, 168, 0, 10], 3918))],
            impressao: "a".repeat(64),
            nome_pc: "PC da sala".to_string(),
        }
    }

    #[test]
    fn convite_sem_esquema() {
        let e = ler_convite("https://parear?c=ABCDEFGH&e=192.168.0.10:3918&f=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa&n=PC").unwrap_err();
        assert!(matches!(e, ErroNucleo::Convite(_)));
    }

    #[test]
    fn convite_codigo_curto() {
        let e = ler_convite("zylos://parear?c=ABC&e=192.168.0.10:3918&f=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa&n=PC").unwrap_err();
        assert!(matches!(e, ErroNucleo::Convite(_)));
    }

    #[test]
    fn convite_endereco_publico() {
        let e = ler_convite("zylos://parear?c=ABCDEFGH&e=8.8.8.8:3918&f=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa&n=PC").unwrap_err();
        assert!(matches!(e, ErroNucleo::Convite(_)));
    }

    #[test]
    fn convite_impressao_curta() {
        let e =
            ler_convite("zylos://parear?c=ABCDEFGH&e=192.168.0.10:3918&f=abc&n=PC").unwrap_err();
        assert!(matches!(e, ErroNucleo::Convite(_)));
    }

    #[test]
    fn convite_muitos_enderecos() {
        let e = ler_convite("zylos://parear?c=ABCDEFGH&e=192.168.0.10:3918,192.168.0.11:3918,192.168.0.12:3918,192.168.0.13:3918,192.168.0.14:3918,192.168.0.15:3918,192.168.0.16:3918,192.168.0.17:3918,192.168.0.18:3918&f=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa&n=PC").unwrap_err();
        assert!(matches!(e, ErroNucleo::Convite(_)));
    }

    #[test]
    fn convite_grande_demais() {
        let texto = format!(
            "zylos://parear?c=ABCDEFGH&e=192.168.0.10:3918&f={}&n={}",
            "a".repeat(64),
            "x".repeat(2000)
        );
        assert!(matches!(ler_convite(&texto), Err(ErroNucleo::Convite(_))));
    }

    #[test]
    fn convite_valido_normaliza_codigo() {
        let c = ler_convite("zylos://parear?c=abcd-efgh&e=192.168.0.10:3918&f=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA&n=PC%20da%20sala").unwrap();
        assert_eq!(c.codigo, "ABCDEFGH");
        assert_eq!(c.impressao, "a".repeat(64));
        assert_eq!(c.nome_pc, "PC da sala");
    }

    #[test]
    fn convite_digitado_sem_porta() {
        let (addr, codigo) = convite_digitado("192.168.0.10", "abcd-efgh").unwrap();
        assert_eq!(addr, SocketAddr::from(([192, 168, 0, 10], 3918)));
        assert_eq!(codigo, "ABCDEFGH");
    }

    #[test]
    fn convite_digitado_publico() {
        assert!(convite_digitado("8.8.8.8", "ABCDEFGH").is_err());
    }

    #[test]
    fn impressao_curta_formato() {
        assert_eq!(
            impressao_curta("abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789"),
            "ABCD-EF01-2345-6789-ABCD"
        );
    }

    #[test]
    fn debug_sem_token() {
        let v = Vinculo {
            aparelho: "dev-1".to_string(),
            token: "segredo-super-secreto".to_string(),
            impressao: "a".repeat(64),
            enderecos: vec![SocketAddr::from(([192, 168, 0, 10], 3918))],
            nome_pc: "PC".to_string(),
            fora: Mutex::default(),
            ultimo_bom: Mutex::default(),
            saida: Default::default(),
        };
        assert!(!format!("{v:?}").contains("segredo-super-secreto"));
    }

    #[tokio::test]
    async fn parear_caminho_feliz() {
        let app = Router::new().route(
            "/api/v1/celular/parear",
            post(|Json(req): Json<serde_json::Value>| async move {
                assert_eq!(req["code"], "ABCDEFGH");
                assert_eq!(req["device_name"], "Meu celular");
                (
                    StatusCode::CREATED,
                    Json(serde_json::json!({
                     "device": { "id": "dev-1" },
                    "token": "tok-1",
                     "conferencia": "CONF-1",
                     "pendente_ate": 999,
                     })),
                )
            }),
        );
        let (addr, impressao) = crate::teste::pc_tls(app).await;
        let mut c = convite_valido();
        c.enderecos = vec![addr];
        c.impressao = impressao;
        let (v, conferencia) = parear(&c, "Meu celular").await.unwrap();
        assert_eq!(v.aparelho, "dev-1");
        assert_eq!(v.token, "tok-1");
        assert_eq!(conferencia, "CONF-1");
        assert_eq!(v.enderecos[0], addr);
    }

    #[tokio::test]
    async fn parear_codigo_errado() {
        let app = Router::new().route(
            "/api/v1/celular/parear",
            post(|| async {
                (
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({ "error": "invalid_or_expired_code" })),
                )
            }),
        );
        let (addr, impressao) = crate::teste::pc_tls(app).await;
        let mut c = convite_valido();
        c.enderecos = vec![addr];
        c.impressao = impressao;
        assert!(matches!(
            parear(&c, "Meu celular").await.unwrap_err(),
            ErroNucleo::Codigo
        ));
    }

    #[tokio::test]
    async fn parear_429_com_retry_after() {
        let app = Router::new().route(
            "/api/v1/celular/parear",
            post(|| async {
                (
                    StatusCode::TOO_MANY_REQUESTS,
                    [(axum::http::header::RETRY_AFTER, "42")],
                    Json(serde_json::json!({ "error": "pedidos_demais" })),
                )
            }),
        );
        let (addr, impressao) = crate::teste::pc_tls(app).await;
        let mut c = convite_valido();
        c.enderecos = vec![addr];
        c.impressao = impressao;
        assert!(matches!(
            parear(&c, "Meu celular").await.unwrap_err(),
            ErroNucleo::Espere(42)
        ));
    }

    #[tokio::test]
    async fn parear_segundo_endereco_responde() {
        let chamadas = Arc::new(AtomicUsize::new(0));
        let chamadas2 = chamadas.clone();
        let app = Router::new().route(
            "/api/v1/celular/parear",
            post(move || {
                let chamadas = chamadas2.clone();
                async move {
                    if chamadas.fetch_add(1, Ordering::SeqCst) > 0 {
                        (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            Json(serde_json::json!({ "error": "x" })),
                        )
                    } else {
                        (
                            StatusCode::CREATED,
                            Json(serde_json::json!({
                             "device": { "id": "dev-2" },
                            "token": "tok-2",
                            "conferencia": "CONF-2",
                             "pendente_ate": 999,
                             })),
                        )
                    }
                }
            }),
        );
        let (addr, impressao) = crate::teste::pc_tls(app).await;
        let mut c = convite_valido();
        c.enderecos = vec![SocketAddr::from(([127, 0, 0, 1], 9)), addr];
        c.impressao = impressao;
        let (v, _) = parear(&c, "Meu celular").await.unwrap();
        assert_eq!(v.enderecos[0], addr);
    }

    #[tokio::test]
    async fn situacao_pendente_e_desconectado() {
        let app = Router::new().route(
            "/api/v1/celular/eu",
            get(|| async {
                (
                    StatusCode::OK,
                    Json(serde_json::json!({
                     "id": "dev-1", "estado": "pendente", "conferencia": "CONF-1",
                    })),
                )
            }),
        );
        let (addr, impressao) = crate::teste::pc_tls(app).await;
        let v = Vinculo {
            aparelho: "dev-1".to_string(),
            token: "tok".to_string(),
            impressao,
            enderecos: vec![addr],
            nome_pc: "PC".to_string(),
            fora: Mutex::default(),
            ultimo_bom: Mutex::default(),
            saida: Default::default(),
        };
        let s = situacao(&v).await.unwrap();
        assert_eq!(
            s.estado,
            EstadoSituacao::Pendente {
                conferencia: "CONF-1".to_string()
            }
        );
    }

    #[tokio::test]
    async fn desparear_401_conta_como_feito() {
        let app = Router::new().route(
            "/api/v1/celular/eu",
            get(|| async { "ok" }).delete(|| async {
                (
                    StatusCode::UNAUTHORIZED,
                    Json(serde_json::json!({ "erro": "aparelho" })),
                )
            }),
        );
        let (addr, impressao) = crate::teste::pc_tls(app).await;
        let v = Vinculo {
            aparelho: "dev-1".to_string(),
            token: "tok".to_string(),
            impressao,
            enderecos: vec![addr],
            nome_pc: "PC".to_string(),
            fora: Mutex::default(),
            ultimo_bom: Mutex::default(),
            saida: Default::default(),
        };
        desparear(&v).await.unwrap();
    }

    #[tokio::test]
    async fn identidade_trocada_e_desconectado() {
        let app = Router::new().route(
            "/api/v1/celular/eu",
            get(|| async {
                (
                    StatusCode::UNAUTHORIZED,
                    Json(serde_json::json!({"erro": "aparelho"})),
                )
            }),
        );
        let (addr, impressao) = crate::teste::pc_tls(app).await;
        let mut c = convite_valido();
        c.enderecos = vec![addr];
        assert!(matches!(
            parear(&c, "Meu celular").await,
            Err(ErroNucleo::OutraIdentidade)
        ));
        let v = Vinculo {
            aparelho: "dev-1".into(),
            token: "tok".into(),
            impressao,
            enderecos: vec![addr],
            nome_pc: "PC".into(),
            fora: Mutex::default(),
            ultimo_bom: Mutex::default(),
            saida: Default::default(),
        };
        assert!(matches!(situacao(&v).await, Err(ErroNucleo::Desconectado)));
        desparear(&v).await.unwrap();
    }

    fn destino() -> Destino {
        Destino {
            id: Chave::nova().id(),
            pontes: vec!["https://ponte.exemplo".into()],
        }
    }

    #[test]
    fn vinculo_antigo_le_e_com_fora_vai_e_volta() {
        let addr = SocketAddr::from(([192, 168, 0, 10], 3918));
        let v = Vinculo::de_teste(addr, "a".repeat(64));
        let mut antigo = serde_json::to_value(&v).unwrap();
        antigo.as_object_mut().unwrap().remove("fora");
        assert_eq!(
            serde_json::from_value::<Vinculo>(antigo).unwrap().fora(),
            None
        );

        let fora = Fora {
            chave: Chave::nova().para_hex(),
            destino: destino(),
        };
        *abrir_trava(&v.fora) = Some(fora.clone());
        let volta: Vinculo = serde_json::from_str(&serde_json::to_string(&v).unwrap()).unwrap();
        assert_eq!(volta.fora(), Some(fora.clone()));
        assert!(!format!("{v:?} {fora:?}").contains(&fora.chave));
    }

    #[tokio::test]
    async fn endereco_morto_nao_segura_o_vivo() {
        let app = Router::new().route("/api/v1/celular/eu", get(|| async { "ok" }));
        let (addr, impressao) = crate::teste::pc_tls(app).await;
        let mut v = Vinculo::de_teste(addr, impressao);
        v.enderecos.insert(0, SocketAddr::from(([192, 0, 2, 1], 9)));
        let achado = tokio::time::timeout(Duration::from_secs(3), v.alcancar()).await;
        assert_eq!(achado.unwrap().unwrap().1, format!("https://{addr}"));
        assert!(!v.pelo_tunel());
    }

    #[test]
    fn oferta_do_pc_valida_e_estragada() {
        let d = destino();
        let boa = serde_json::json!({ "id": d.id, "pontes": d.pontes, "registrada": true });
        let lida = ler_fora(boa).unwrap();
        assert_eq!((lida.destino, lida.registrada), (d, true));
        for ruim in [
            serde_json::json!({ "id": "curto", "pontes": ["https://p.exemplo"], "registrada": true }),
            serde_json::json!({ "registrada": true }),
            serde_json::json!("x"),
        ] {
            assert_eq!(ler_fora(ruim), None);
        }
    }
}
