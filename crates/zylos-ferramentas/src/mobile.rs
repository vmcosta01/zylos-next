//! Testes de app móvel (F11): o agente usa um Android (emulador ou aparelho no USB) pelo
//! `adb`, e um fluxo em YAML roda os mesmos passos sem modelo nenhum.
//!
//! - `mobile.dispositivos`: aparelhos ligados.
//! - `mobile.tela`: a árvore de acessibilidade (`uiautomator dump`) em linhas curtas, com
//!   número, tipo, texto, id e centro de cada elemento.
//! - `mobile.tocar`, `mobile.digitar`, `mobile.deslizar`, `mobile.tecla`, `mobile.abrir`:
//!   agem no aparelho, achando o alvo pelo texto, pelo id, pelo número ou por coordenadas.
//! - `mobile.captura`: a tela em PNG, que o modelo vê.
//! - `mobile.fluxo`: roda um fluxo YAML (`tocar: Entrar`, `esperar: Bem-vindo`) e devolve o
//!   relatório. O mesmo fluxo roda na linha de comando (`zylos-cli mobile`), na CI.
//!
//! - Asserções visuais (F25.1g): `ver_na_imagem` lê a tela com o `zylos-vlm-ocr` (para apps
//!   que desenham sem acessibilidade, como jogos e Flutter) e `parecido_com` compara a tela com
//!   uma imagem de referência ([`visual`]).
//! - Gravação de fluxo a partir dos toques na tela ([`gravar`]) e execução em vários aparelhos ao
//!   mesmo tempo, com vídeo e relatório em HTML ([`relatorio`]).
//!
//! O binário vem de `ZYLOS_ADB` (padrão `adb`) e o aparelho de `ZYLOS_ADB_SERIAL`, quando há
//! mais de um.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use base64::Engine;
use regex::Regex;
use serde::Serialize;
use serde_json::{json, Value};
use tokio::process::Command;

pub mod explorar;
pub mod grade;
pub mod localizar;
#[cfg(feature = "ocr")]
pub mod ocr;

use crate::arquivos::{raiz, resolver};
use crate::{Cancelamento, Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};
use zylos_pensar::conversa::Parte;

pub mod gravar;
pub mod relatorio;
pub mod remoto;
pub mod retrato;
pub mod roteiro;
pub mod visual;

const ESPERA_PADRAO: Duration = Duration::from_secs(10);
const VER_PADRAO: Duration = Duration::from_secs(5);

/// Um elemento da tela, como o `uiautomator` descreve.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Elemento {
    /// Posição na árvore (estável enquanto a tela não muda).
    pub numero: usize,
    pub texto: String,
    pub id: String,
    pub descricao: String,
    pub classe: String,
    pub clicavel: bool,
    pub ativo: bool,
    pub marcado: bool,
    /// Campo de senha (o texto vem mascarado).
    pub senha: bool,
    pub focado: bool,
    /// x1, y1, x2, y2.
    pub limites: [i32; 4],
    /// App dono do elemento (`package` do `uiautomator`; vazio quando não vem).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub pacote: String,
}

impl Elemento {
    pub fn centro(&self) -> (i32, i32) {
        let [x1, y1, x2, y2] = self.limites;
        ((x1 + x2) / 2, (y1 + y2) / 2)
    }

    /// Campo de texto.
    pub fn editavel(&self) -> bool {
        self.classe.contains("EditText") || self.classe.ends_with("TextField")
    }

    pub fn visivel(&self) -> bool {
        let [x1, y1, x2, y2] = self.limites;
        x2 > x1 && y2 > y1
    }

    /// Vale mostrar ao modelo: tem texto, id, descrição ou dá para tocar.
    fn relevante(&self) -> bool {
        self.visivel()
            && (!self.texto.is_empty()
                || !self.descricao.is_empty()
                || !self.id.is_empty()
                || self.clicavel)
    }

    fn tipo_curto(&self) -> &str {
        self.classe.rsplit('.').next().unwrap_or(&self.classe)
    }

    fn id_curto(&self) -> &str {
        self.id.rsplit(":id/").next().unwrap_or(&self.id)
    }

    /// Uma linha para o modelo: `[3] Button "Entrar" id=entrar (540,1050) clicável`.
    pub fn linha(&self) -> String {
        let (x, y) = self.centro();
        let mut s = format!("[{}] {}", self.numero, self.tipo_curto());
        if !self.texto.is_empty() {
            s.push_str(&format!(" {:?}", self.texto));
        }
        if !self.descricao.is_empty() && self.descricao != self.texto {
            s.push_str(&format!(" desc={:?}", self.descricao));
        }
        if !self.id.is_empty() {
            s.push_str(&format!(" id={}", self.id_curto()));
        }
        s.push_str(&format!(" ({x},{y})"));
        if self.clicavel {
            s.push_str(" clicável");
        }
        if self.marcado {
            s.push_str(" marcado");
        }
        if !self.ativo {
            s.push_str(" desativado");
        }
        s
    }
}

fn des_entidades(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    static RE: OnceLock<Regex> = OnceLock::new();
    let re =
        RE.get_or_init(|| Regex::new(r"&(#x[0-9a-fA-F]+|#[0-9]+|amp|lt|gt|quot|apos);").unwrap());
    re.replace_all(s, |c: &regex::Captures| {
        let e = &c[1];
        match e {
            "amp" => "&".to_string(),
            "lt" => "<".to_string(),
            "gt" => ">".to_string(),
            "quot" => "\"".to_string(),
            "apos" => "'".to_string(),
            _ => {
                let n = if let Some(h) = e.strip_prefix("#x") {
                    u32::from_str_radix(h, 16).ok()
                } else {
                    e[1..].parse().ok()
                };
                n.and_then(char::from_u32)
                    .map(String::from)
                    .unwrap_or_default()
            }
        }
    })
    .into_owned()
}

const SEM_ARVORE: &str = "a árvore da tela não saiu";

/// A árvore da tela não saiu.
fn sem_arvore(motivo: &str) -> ErroFerramenta {
    falha(format!(
        "{SEM_ARVORE} (uiautomator: {motivo}); use mobile.captura e leia a imagem"
    ))
}

/// O erro é só "a árvore não saiu" (tela que não assenta): quem tem outro jeito de ver
/// (OCR, captura) segue sem a árvore em vez de falhar.
fn e_sem_arvore(e: &ErroFerramenta) -> bool {
    matches!(e, ErroFerramenta::Falhou { mensagem, .. } if mensagem.starts_with(SEM_ARVORE))
}

/// Leituras seguidas iguais para dar a tela por assentada (53.6).
const LEITURAS_IGUAIS: u32 = 3;
/// Tempo máximo esperando a tela assentar; depois disso vale a última leitura.
const ASSENTAR_ATE: Duration = Duration::from_secs(6);

/// Espera a tela parar de mudar: lê de novo até [`LEITURAS_IGUAIS`] leituras seguidas
/// darem a mesma lista, por até [`ASSENTAR_ATE`]. Devolve a última leitura. Se a árvore
/// deixar de sair no meio, fica com a última que saiu.
async fn assentar<A: Aparelho + ?Sized>(
    ap: &A,
    primeira: Vec<Elemento>,
    c: &Cancelamento,
) -> Result<Vec<Elemento>, ErroFerramenta> {
    let fim = Instant::now() + ASSENTAR_ATE;
    let mut tela = primeira;
    let mut iguais = 1;
    while iguais < LEITURAS_IGUAIS && Instant::now() < fim {
        tokio::select! {
            _ = tokio::time::sleep(ap.intervalo()) => {}
            _ = c.cancelled() => return Err(ErroFerramenta::Cancelada),
        }
        let nova = match ap.tela(c).await {
            Err(e) if e_sem_arvore(&e) => return Ok(tela),
            r => r?,
        };
        if assinatura(&nova) == assinatura(&tela) {
            iguais += 1;
        } else {
            iguais = 1;
        }
        tela = nova;
    }
    Ok(tela)
}

/// A árvore, ou vazia quando ela não sai (a comparação passa a ser pelas capturas).
async fn tela_ou_vazia<A: Aparelho + ?Sized>(
    ap: &A,
    c: &Cancelamento,
) -> Result<Vec<Elemento>, ErroFerramenta> {
    match ap.tela(c).await {
        Err(e) if e_sem_arvore(&e) => Ok(Vec::new()),
        r => r,
    }
}

/// Quantos caracteres `limpar` apaga no máximo.
const APAGAR_ATE: usize = 120;

/// Duração do toque longo. Deslizar sem sair do lugar é segurar, no `adb` e no app.
const SEGURAR_MS: u32 = 800;

/// Onde o `uiautomator dump` escreve quando o aparelho não escreve no terminal.
const ARQUIVO_TELA: &str = "/sdcard/zylos-tela.xml";

/// Lê o XML do `uiautomator dump`.
pub fn ler_tela(xml: &str) -> Vec<Elemento> {
    static NO: OnceLock<Regex> = OnceLock::new();
    static ATR: OnceLock<Regex> = OnceLock::new();
    static LIM: OnceLock<Regex> = OnceLock::new();
    let no = NO.get_or_init(|| Regex::new(r"<node\b([^>]*)>").unwrap());
    let atr = ATR.get_or_init(|| Regex::new(r#"([A-Za-z_:-]+)="([^"]*)""#).unwrap());
    let lim = LIM.get_or_init(|| Regex::new(r"\[(-?\d+),(-?\d+)\]\[(-?\d+),(-?\d+)\]").unwrap());
    let mut out = Vec::new();
    for (i, c) in no.captures_iter(xml).enumerate() {
        let mut e = Elemento {
            numero: i,
            texto: String::new(),
            id: String::new(),
            descricao: String::new(),
            classe: String::new(),
            clicavel: false,
            ativo: true,
            marcado: false,
            senha: false,
            focado: false,
            limites: [0; 4],
            pacote: String::new(),
        };
        for a in atr.captures_iter(&c[1]) {
            let v = des_entidades(&a[2]);
            match &a[1] {
                "text" => e.texto = v.trim().to_string(),
                "resource-id" => e.id = v,
                "content-desc" => e.descricao = v.trim().to_string(),
                "class" => e.classe = v,
                "package" => e.pacote = v,
                "clickable" => e.clicavel = v == "true",
                "enabled" => e.ativo = v != "false",
                "checked" => e.marcado = v == "true",
                "password" => e.senha = v == "true",
                "focused" => e.focado = v == "true",
                "bounds" => {
                    if let Some(b) = lim.captures(&v) {
                        for k in 0..4 {
                            e.limites[k] = b[k + 1].parse().unwrap_or(0);
                        }
                    }
                }
                _ => {}
            }
        }
        out.push(e);
    }
    out
}

/// Onde tocar ou o que procurar.
#[derive(Debug, Clone, PartialEq)]
pub enum Alvo {
    /// Texto visível ou descrição de acessibilidade (igual primeiro, depois contém).
    Texto(String),
    /// `resource-id`, completo ou só o fim (`entrar` acha `app:id/entrar`).
    Id(String),
    /// Número mostrado por `mobile.tela`.
    Numero(usize),
    Ponto(i32, i32),
}

impl Alvo {
    /// De `{texto}`, `{id}`, `{elemento}` ou `{x, y}`; uma string sozinha é texto.
    pub fn de_json(v: &Value) -> Option<Alvo> {
        if let Some(s) = v.as_str() {
            return Some(Alvo::Texto(s.to_string()));
        }
        if let Some(s) = v.get("texto").and_then(Value::as_str) {
            return Some(Alvo::Texto(s.to_string()));
        }
        if let Some(s) = v.get("id").and_then(Value::as_str) {
            return Some(Alvo::Id(s.to_string()));
        }
        if let Some(n) = v.get("elemento").and_then(Value::as_u64) {
            return Some(Alvo::Numero(n as usize));
        }
        match (
            v.get("x").and_then(Value::as_i64),
            v.get("y").and_then(Value::as_i64),
        ) {
            (Some(x), Some(y)) => Some(Alvo::Ponto(x as i32, y as i32)),
            _ => None,
        }
    }

    pub fn descrever(&self) -> String {
        match self {
            Alvo::Texto(t) => format!("{t:?}"),
            Alvo::Id(i) => format!("id={i}"),
            Alvo::Numero(n) => format!("elemento {n}"),
            Alvo::Ponto(x, y) => format!("({x},{y})"),
        }
    }
}

fn normal(s: &str) -> String {
    s.trim().to_lowercase()
}

/// Acha o alvo na tela. Texto igual ganha de texto que contém; entre iguais, o clicável.
pub fn achar<'a>(tela: &'a [Elemento], alvo: &Alvo) -> Option<&'a Elemento> {
    match alvo {
        Alvo::Numero(n) => tela.iter().find(|e| e.numero == *n),
        Alvo::Ponto(..) => None,
        Alvo::Id(id) => {
            let fim = format!(":id/{id}");
            tela.iter()
                .filter(|e| e.visivel())
                .find(|e| e.id == *id || e.id.ends_with(&fim))
        }
        Alvo::Texto(t) => {
            let q = normal(t);
            if q.is_empty() {
                return None;
            }
            let nota = |e: &Elemento| {
                let (a, b) = (normal(&e.texto), normal(&e.descricao));
                if a == q || b == q {
                    2
                } else if a.contains(&q) || b.contains(&q) {
                    1
                } else {
                    0
                }
            };
            tela.iter()
                .filter(|e| e.visivel())
                .map(|e| (nota(e), e))
                .filter(|(n, _)| *n > 0)
                .max_by(|(na, a), (nb, b)| {
                    na.cmp(nb)
                        .then(a.clicavel.cmp(&b.clicavel))
                        // em empate, o primeiro da árvore
                        .then(b.numero.cmp(&a.numero))
                })
                .map(|(_, e)| e)
        }
    }
}

/// Prepara o texto para `adb shell input text` (o shell do aparelho junta os argumentos).
pub fn escapar_texto(t: &str) -> String {
    let mut s = String::new();
    for c in t.chars() {
        match c {
            ' ' => s.push_str("%s"),
            '\\' | '\'' | '"' | '`' | '$' | '&' | '|' | ';' | '<' | '>' | '(' | ')' | '*' | '?'
            | '~' | '#' | '!' | '[' | ']' | '{' | '}' => {
                s.push('\\');
                s.push(c);
            }
            _ => s.push(c),
        }
    }
    s
}

/// Código da tecla: nome em português, `KEYCODE_*` ou número.
pub fn codigo_tecla(nome: &str) -> Option<String> {
    let n = normal(nome);
    let c = match n.as_str() {
        "voltar" | "back" => "4",
        "inicio" | "início" | "home" => "3",
        "enter" | "confirmar" => "66",
        "apagar" | "backspace" => "67",
        "tab" => "61",
        "menu" => "82",
        "recentes" => "187",
        "volume_mais" => "24",
        "volume_menos" => "25",
        "energia" | "power" => "26",
        "buscar" | "search" => "84",
        _ => {
            if n.chars().all(|c| c.is_ascii_digit()) && !n.is_empty() {
                return Some(n);
            }
            if n.starts_with("keycode_")
                && n[8..]
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_')
                && n.len() > 8
            {
                return Some(n.to_uppercase());
            }
            return None;
        }
    };
    Some(c.to_string())
}

/// Um Android ao alcance do `adb`.
#[derive(Debug, Clone)]
pub struct Dispositivo {
    pub adb: PathBuf,
    pub serial: Option<String>,
    pub limite: Duration,
    pub intervalo: Duration,
    /// Leitor de texto da imagem, para `ver_na_imagem` (`ZYLOS_VLM_OCR_URL`).
    pub ocr: Option<zylos_vlm_ocr::VlmOcrClient>,
    /// Quem lê o texto da captura quando o alvo não está na árvore (29.D2).
    pub leitor: Option<Leitor>,
    /// Celulares pelo app Zylos (`cel:<id>`), quando roda dentro do gateway (29.F1).
    pub celulares: Option<Ponte>,
    /// A última árvore boa, dividida entre os clones (53.3).
    pub ultimo: Arc<retrato::UltimoRetrato>,
}

/// Quem alcança os celulares ligados pelo app.
#[derive(Clone)]
pub struct Ponte(pub Arc<dyn remoto::Celulares>);

impl std::fmt::Debug for Ponte {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Ponte")
    }
}

/// Um leitor de texto (OCR) compartilhado pelo [`Dispositivo`].
#[derive(Clone)]
pub struct Leitor(pub Arc<dyn localizar::LeitorTexto>);

impl std::fmt::Debug for Leitor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Leitor({})", self.0.nome())
    }
}

/// O [`Aparelho`] pelo `adb` (emulador, USB ou Wi-Fi).
pub type AparelhoAdb = Dispositivo;

impl Default for Dispositivo {
    fn default() -> Self {
        Dispositivo {
            adb: PathBuf::from("adb"),
            serial: None,
            limite: Duration::from_secs(30),
            intervalo: Duration::from_millis(400),
            ocr: None,
            leitor: None,
            celulares: None,
            ultimo: Arc::default(),
        }
    }
}

fn falha(m: impl Into<String>) -> ErroFerramenta {
    ErroFerramenta::falhou(m)
}

fn pacote_valido(p: &str) -> bool {
    !p.is_empty()
        && p.len() <= 200
        && p.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_')
        && !p.starts_with('.')
}

impl Dispositivo {
    pub fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Self {
        let mut d = Dispositivo {
            celulares: remoto::instalados().map(Ponte),
            ..Default::default()
        };
        if let Some(a) = ambiente("ZYLOS_ADB").filter(|v| !v.trim().is_empty()) {
            d.adb = PathBuf::from(a.trim());
        }
        d.serial = ambiente("ZYLOS_ADB_SERIAL").filter(|v| !v.trim().is_empty());
        if let Some(u) = ambiente("ZYLOS_VLM_OCR_URL").filter(|v| !v.trim().is_empty()) {
            d.ocr = Some(zylos_vlm_ocr::VlmOcrClient::new(zylos_vlm_ocr::OcrConfig {
                endpoint: u.trim().to_string(),
                api_key: ambiente("ZYLOS_VLM_OCR_CHAVE").filter(|v| !v.is_empty()),
                timeout_secs: 30,
                max_retries: 1,
            }));
        }
        #[cfg(feature = "ocr")]
        match ocr::LeitorOcrs::do_ambiente() {
            Ok(Some(l)) => d.leitor = Some(Leitor(Arc::new(l))),
            Ok(None) => {}
            Err(m) => tracing::warn!("OCR desligado: {m}"),
        }
        d
    }

    /// Liga um leitor de texto (OCR) para achar alvos que só aparecem na imagem.
    pub fn com_leitor(mut self, l: Arc<dyn localizar::LeitorTexto>) -> Self {
        self.leitor = Some(Leitor(l));
        self
    }

    pub fn novo(adb: impl Into<PathBuf>) -> Self {
        Dispositivo {
            adb: adb.into(),
            ..Default::default()
        }
    }

    pub fn com_serial(mut self, s: Option<String>) -> Self {
        self.serial = s;
        self
    }

    /// Roda o `adb` e devolve a saída padrão em bytes. Falha se o código não for 0.
    pub async fn rodar(
        &self,
        args: &[&str],
        cancelar: &Cancelamento,
    ) -> Result<Vec<u8>, ErroFerramenta> {
        let mut c = Command::new(&self.adb);
        if let Some(s) = &self.serial {
            c.args(["-s", s]);
        }
        c.args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        let filho = c.spawn().map_err(|e| {
            falha(format!(
                "não deu para rodar {} ({e}). Instale o Android platform-tools ou aponte ZYLOS_ADB.",
                self.adb.display()
            ))
        })?;
        let o = tokio::select! {
            r = tokio::time::timeout(self.limite, filho.wait_with_output()) => match r {
                Ok(Ok(o)) => o,
                Ok(Err(e)) => return Err(falha(e.to_string())),
                Err(_) => return Err(falha(format!("o adb passou de {} s", self.limite.as_secs()))),
            },
            _ = cancelar.cancelled() => return Err(ErroFerramenta::Cancelada),
        };
        if !o.status.success() {
            let erro = String::from_utf8_lossy(&o.stderr);
            let saida = String::from_utf8_lossy(&o.stdout);
            let m = if erro.trim().is_empty() { saida } else { erro };
            return Err(falha(format!(
                "adb {} falhou: {}",
                args.first().copied().unwrap_or(""),
                m.trim()
            )));
        }
        Ok(o.stdout)
    }

    async fn shell(&self, args: &[&str], c: &Cancelamento) -> Result<String, ErroFerramenta> {
        let mut v = vec!["shell"];
        v.extend_from_slice(args);
        // Toque, tecla ou app aberto mudam a tela: o retrato guardado não serve mais.
        if matches!(args.first(), Some(&("input" | "am" | "monkey" | "cmd"))) {
            self.ultimo.esquecer();
        }
        let o = self.rodar(&v, c).await?;
        Ok(String::from_utf8_lossy(&o).into_owned())
    }

    /// A janela em foco; não saber não é erro.
    async fn foco(&self, c: &Cancelamento) -> Option<String> {
        self.shell(&["dumpsys window | grep mCurrentFocus"], c)
            .await
            .ok()
            .and_then(|s| retrato::foco_do_dumpsys(&s))
    }

    /// Aparelhos ligados: (serial, estado).
    pub async fn dispositivos(
        &self,
        c: &Cancelamento,
    ) -> Result<Vec<(String, String)>, ErroFerramenta> {
        let sem_serial = Dispositivo {
            serial: None,
            ..self.clone()
        };
        let o = sem_serial.rodar(&["devices"], c).await?;
        Ok(String::from_utf8_lossy(&o)
            .lines()
            .skip_while(|l| !l.starts_with("List of devices"))
            .skip(1)
            .filter_map(|l| {
                let mut p = l.split_whitespace();
                Some((p.next()?.to_string(), p.next()?.to_string()))
            })
            .collect())
    }

    /// `adb pair` (Android 11+, "Depuração por Wi-Fi" > "Parear com código") e depois
    /// `adb connect`. Devolve o serial que o adb passa a usar (`ip:porta`).
    pub async fn parear_wifi(
        &self,
        endereco: &str,
        endereco_pareamento: Option<&str>,
        codigo: Option<&str>,
        c: &Cancelamento,
    ) -> Result<String, ErroFerramenta> {
        let alvo = endereco_privado(endereco)?;
        let sem_serial = Dispositivo {
            serial: None,
            ..self.clone()
        };
        match (endereco_pareamento, codigo) {
            (Some(ep), Some(cod)) => {
                let ep = endereco_privado(ep)?;
                if cod.len() != 6 || !cod.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(ErroFerramenta::ArgumentosInvalidos(
                        "o código de pareamento tem 6 dígitos".into(),
                    ));
                }
                let o = sem_serial.rodar(&["pair", &ep, cod], c).await?;
                let t = String::from_utf8_lossy(&o);
                if !t.contains("Successfully paired") {
                    return Err(falha(format!("o adb não pareou: {}", t.trim())));
                }
            }
            (None, None) => {}
            _ => {
                return Err(ErroFerramenta::ArgumentosInvalidos(
                    "para parear, diga endereco_pareamento e codigo juntos".into(),
                ))
            }
        }
        let o = sem_serial.rodar(&["connect", &alvo], c).await?;
        let t = String::from_utf8_lossy(&o);
        // O `adb connect` sai com 0 mesmo quando não conecta: vale o texto.
        if !t.contains("connected to") || t.contains("failed") || t.contains("cannot") {
            return Err(falha(format!("o adb não conectou: {}", t.trim())));
        }
        Ok(alvo)
    }
}

/// `ip:porta` numa rede local (privada, link-local ou o próprio computador). Pareamento
/// por Wi-Fi com endereço público abriria o adb para a internet.
pub fn endereco_privado(s: &str) -> Result<String, ErroFerramenta> {
    let e: std::net::SocketAddr = s.trim().parse().map_err(|_| {
        ErroFerramenta::ArgumentosInvalidos(format!("{s:?}: use ip:porta, como 192.168.0.7:37425"))
    })?;
    let local = match e.ip() {
        std::net::IpAddr::V4(ip) => ip.is_private() || ip.is_loopback() || ip.is_link_local(),
        std::net::IpAddr::V6(ip) => {
            ip.is_loopback()
                || (ip.segments()[0] & 0xfe00) == 0xfc00
                || (ip.segments()[0] & 0xffc0) == 0xfe80
        }
    };
    if !local || e.port() == 0 {
        return Err(ErroFerramenta::ArgumentosInvalidos(format!(
            "{s}: só endereços da rede local (192.168.x, 10.x, 172.16-31.x, 169.254.x, IPv6 fc00::/7 ou fe80::/10)"
        )));
    }
    Ok(e.to_string())
}

/// Como o aparelho está ligado ao adb, pelo serial.
pub fn conexao_de(serial: &str) -> &'static str {
    if serial.starts_with("emulator-") {
        "emulador"
    } else if serial.contains(':') || serial.contains("._adb-tls-connect.") {
        "wifi"
    } else {
        "usb"
    }
}

/// Um celular de verdade (não emulador): toda ação nele pede aprovação (29.C3).
pub fn aparelho_real(serial: &str) -> bool {
    serial.starts_with("cel:") || conexao_de(serial) != "emulador"
}

/// Onde termina um deslize que começa no ponto `de`: 4/10 da tela na direção, sem passar de 5%
/// da borda (ali o Android lê gesto do sistema). Com menos de 1/10 de percurso, a lista não rola.
fn fim_do_deslize(
    (w, h): (i32, i32),
    (x, y): (i32, i32),
    direcao: &str,
) -> Result<(i32, i32), ErroFerramenta> {
    if !(0..w).contains(&x) || !(0..h).contains(&y) {
        return Err(ErroFerramenta::ArgumentosInvalidos(format!(
            "o ponto ({x}, {y}) está fora da tela, que tem {w} por {h}"
        )));
    }
    let (para, percurso, lado) = match direcao {
        "cima" | "up" => {
            let fim = (y - h * 4 / 10).max(h / 20);
            ((x, fim), y - fim, h)
        }
        "baixo" | "down" => {
            let fim = (y + h * 4 / 10).min(h - h / 20);
            ((x, fim), fim - y, h)
        }
        "esquerda" | "left" => {
            let fim = (x - w * 4 / 10).max(w / 20);
            ((fim, y), x - fim, w)
        }
        "direita" | "right" => {
            let fim = (x + w * 4 / 10).min(w - w / 20);
            ((fim, y), fim - x, w)
        }
        d => return Err(direcao_desconhecida(d)),
    };
    if percurso < lado / 10 {
        return Err(ErroFerramenta::ArgumentosInvalidos(format!(
            "o alvo está perto demais da borda para deslizar para {direcao}: comece num elemento \
             mais longe dela"
        )));
    }
    Ok(para)
}

fn direcao_desconhecida(d: &str) -> ErroFerramenta {
    ErroFerramenta::ArgumentosInvalidos(format!(
        "direção {d:?}: use cima, baixo, esquerda, direita ou painel_rapido"
    ))
}

/// Um Android que o agente controla. Hoje é o `adb` ([`Dispositivo`], emulador, USB ou
/// Wi-Fi); o app Zylos no celular (29.F, serviço de acessibilidade) entra pelo mesmo trait.
/// As primitivas são o que cada meio faz; esperar, achar e deslizar numa direção vêm prontos.
#[async_trait]
pub trait Aparelho: Send + Sync {
    /// Leitor de texto da captura (OCR), quando há.
    fn leitor(&self) -> Option<Arc<dyn localizar::LeitorTexto>> {
        None
    }
    /// Como aparece nos relatórios: o serial do adb ou `cel:<id>`.
    fn nome(&self) -> String;
    /// O texto da tela lido pela imagem (OCR), para `ver_na_imagem` em apps sem árvore de
    /// acessibilidade. Por padrão usa o [`leitor`](Aparelho::leitor) local.
    async fn texto_da_imagem(&self, c: &Cancelamento) -> Result<String, ErroFerramenta> {
        let png = self.captura(c).await?;
        texto_pelo_leitor(self.leitor(), png).await
    }
    /// Pausa entre leituras da tela enquanto espera.
    fn intervalo(&self) -> Duration;

    /// A tela atual.
    async fn tela(&self, c: &Cancelamento) -> Result<Vec<Elemento>, ErroFerramenta>;
    /// A tela para mostrar ao modelo: pode ser a de instantes atrás, e aí vem com o aviso.
    /// Quem vai agir usa [`tela`](Aparelho::tela).
    async fn retrato(
        &self,
        c: &Cancelamento,
    ) -> Result<(Vec<Elemento>, Option<String>), ErroFerramenta> {
        Ok((self.tela(c).await?, None))
    }
    async fn tocar_em(&self, x: i32, y: i32, c: &Cancelamento) -> Result<(), ErroFerramenta>;
    async fn digitar(&self, texto: &str, c: &Cancelamento) -> Result<(), ErroFerramenta>;
    /// `codigo` é o número do keyevent (veja [`codigo_tecla`]).
    async fn tecla(&self, codigo: &str, c: &Cancelamento) -> Result<(), ErroFerramenta>;
    /// Apaga o campo em foco: cursor no fim e `APAGAR_ATE` vezes "apagar" (o `adb` não
    /// seleciona tudo com CTRL+A em todos os campos).
    async fn limpar_campo(&self, c: &Cancelamento) -> Result<(), ErroFerramenta> {
        self.tecla("123", c).await?;
        for _ in 0..APAGAR_ATE {
            self.tecla("67", c).await?;
        }
        Ok(())
    }
    async fn deslizar(
        &self,
        de: (i32, i32),
        para: (i32, i32),
        ms: u32,
        c: &Cancelamento,
    ) -> Result<(), ErroFerramenta>;
    /// Largura e altura da tela.
    async fn tamanho(&self, c: &Cancelamento) -> Result<(i32, i32), ErroFerramenta>;
    async fn abrir_app(&self, pacote: &str, c: &Cancelamento) -> Result<(), ErroFerramenta>;
    async fn abrir_url(&self, url: &str, c: &Cancelamento) -> Result<(), ErroFerramenta>;
    async fn parar_app(&self, pacote: &str, c: &Cancelamento) -> Result<(), ErroFerramenta>;
    /// Apaga os dados do app (volta ao estado de instalado).
    async fn limpar_app(&self, pacote: &str, c: &Cancelamento) -> Result<(), ErroFerramenta>;
    /// A tela em PNG.
    async fn captura(&self, c: &Cancelamento) -> Result<Vec<u8>, ErroFerramenta>;

    /// Desliza numa direção: `cima` leva o dedo para cima (a lista desce).
    async fn deslizar_para(&self, direcao: &str, c: &Cancelamento) -> Result<(), ErroFerramenta> {
        self.deslizar_para_de(direcao, None, c).await
    }

    /// Como [`deslizar_para`](Aparelho::deslizar_para), com o dedo começando no `alvo`: rola a
    /// fileira ou a lista que está ali, e não a do meio da tela.
    async fn deslizar_para_de(
        &self,
        direcao: &str,
        alvo: Option<&Alvo>,
        c: &Cancelamento,
    ) -> Result<(), ErroFerramenta> {
        let (w, h) = self.tamanho(c).await?;
        let (cx, cy) = (w / 2, h / 2);
        let direcao = normal(direcao);
        // 53.10: o painel rápido (Wi-Fi, rotação, lanterna...) abre com dois puxões desde a
        // borda de cima: o primeiro mostra as notificações, o segundo expande o painel.
        if matches!(direcao.as_str(), "painel_rapido" | "painel") {
            if alvo.is_some() {
                return Err(ErroFerramenta::ArgumentosInvalidos(
                    "painel_rapido não aceita alvo: ele sempre parte da borda de cima.".into(),
                ));
            }
            for _ in 0..2 {
                self.deslizar((cx, 1), (cx, h * 6 / 10), 300, c).await?;
            }
            return Ok(());
        }
        if let Some(alvo) = alvo {
            let (loc, _) = self.localizar_alvo(alvo, Duration::from_secs(3), c).await?;
            let para = fim_do_deslize((w, h), loc.ponto, &direcao)?;
            return self.deslizar(loc.ponto, para, 300, c).await;
        }
        let (de, para) = match direcao.as_str() {
            "cima" | "up" => ((cx, h * 7 / 10), (cx, h * 3 / 10)),
            "baixo" | "down" => ((cx, h * 3 / 10), (cx, h * 7 / 10)),
            "esquerda" | "left" => ((w * 8 / 10, cy), (w * 2 / 10, cy)),
            "direita" | "right" => ((w * 2 / 10, cy), (w * 8 / 10, cy)),
            d => return Err(direcao_desconhecida(d)),
        };
        self.deslizar(de, para, 300, c).await
    }

    /// Resolve o alvo em coordenadas, esperando o elemento aparecer.
    async fn ponto_de(
        &self,
        alvo: &Alvo,
        espera: Duration,
        c: &Cancelamento,
    ) -> Result<(i32, i32), ErroFerramenta> {
        if let Alvo::Ponto(x, y) = alvo {
            return Ok((*x, *y));
        }
        let (loc, _) = self.localizar_alvo(alvo, espera, c).await?;
        Ok(loc.ponto)
    }

    /// Acha o alvo pela árvore e, se não der e houver leitor, pelo texto lido na captura,
    /// esperando-o aparecer. Devolve também a tela lida (para comparar depois da ação).
    async fn localizar_alvo(
        &self,
        alvo: &Alvo,
        espera: Duration,
        c: &Cancelamento,
    ) -> Result<(localizar::Localizacao, Vec<Elemento>), ErroFerramenta> {
        if let Alvo::Ponto(..) = alvo {
            let loc =
                localizar::localizar(&[], alvo, None).ok_or_else(|| falha("ponto inválido"))?;
            return Ok((loc, tela_ou_vazia(self, c).await?));
        }
        // Sem árvore, um texto ainda pode ser achado pelo OCR da captura.
        let pelo_ocr = matches!(alvo, Alvo::Texto(_)) && self.leitor().is_some();
        let fim = Instant::now() + espera;
        loop {
            let mut tela = match self.tela(c).await {
                Err(e) if pelo_ocr && e_sem_arvore(&e) => Vec::new(),
                r => r?,
            };
            if localizar::localizar(&tela, alvo, None).is_some() {
                // Achou na árvore: antes de tocar, espera a tela parar de mudar e acha de
                // novo nela (numa transição o ponto da primeira leitura já pode ser outro).
                tela = assentar(self, tela, c).await?;
                if let Some(loc) = localizar::localizar(&tela, alvo, None) {
                    return Ok((loc, tela));
                }
            }
            if let Alvo::Texto(_) = alvo {
                if let Some(linhas) = ler_captura(self, c).await? {
                    if let Some(loc) = localizar::localizar(&tela, alvo, Some(&linhas)) {
                        return Ok((loc, tela));
                    }
                }
            }
            if Instant::now() >= fim {
                return Err(falha(format!(
                    "{} não apareceu em {:.0} s. Na tela: {}",
                    alvo.descrever(),
                    espera.as_secs_f64(),
                    resumo_tela(&tela)
                )));
            }
            tokio::select! {
                _ = tokio::time::sleep(self.intervalo()) => {}
                _ = c.cancelled() => return Err(ErroFerramenta::Cancelada),
            }
        }
    }

    /// Espera o alvo aparecer na tela e devolve a tela onde apareceu.
    async fn esperar(
        &self,
        alvo: &Alvo,
        espera: Duration,
        c: &Cancelamento,
    ) -> Result<Vec<Elemento>, ErroFerramenta> {
        let fim = Instant::now() + espera;
        loop {
            let tela = self.tela(c).await?;
            if achar(&tela, alvo).is_some() {
                return Ok(tela);
            }
            if Instant::now() >= fim {
                return Err(falha(format!(
                    "{} não apareceu em {:.0} s. Na tela: {}",
                    alvo.descrever(),
                    espera.as_secs_f64(),
                    resumo_tela(&tela)
                )));
            }
            tokio::select! {
                _ = tokio::time::sleep(self.intervalo()) => {}
                _ = c.cancelled() => return Err(ErroFerramenta::Cancelada),
            }
        }
    }

    /// Espera o alvo sumir.
    async fn esperar_sumir(
        &self,
        alvo: &Alvo,
        espera: Duration,
        c: &Cancelamento,
    ) -> Result<(), ErroFerramenta> {
        let fim = Instant::now() + espera;
        loop {
            let tela = self.tela(c).await?;
            if achar(&tela, alvo).is_none() {
                return Ok(());
            }
            if Instant::now() >= fim {
                return Err(falha(format!(
                    "{} ainda está na tela depois de {:.0} s",
                    alvo.descrever(),
                    espera.as_secs_f64()
                )));
            }
            tokio::select! {
                _ = tokio::time::sleep(self.intervalo()) => {}
                _ = c.cancelled() => return Err(ErroFerramenta::Cancelada),
            }
        }
    }
}

/// O texto inteiro de uma captura pelo leitor local, uma linha por linha lida.
async fn texto_pelo_leitor(
    l: Option<Arc<dyn localizar::LeitorTexto>>,
    png: Vec<u8>,
) -> Result<String, ErroFerramenta> {
    let l = l.ok_or_else(|| {
        falha("ver_na_imagem precisa de um leitor de imagem: aponte ZYLOS_VLM_OCR_URL ou ZYLOS_OCR_MODELOS")
    })?;
    let linhas = tokio::task::spawn_blocking(move || l.ler(&png))
        .await
        .map_err(|e| falha(e.to_string()))?
        .map_err(|m| falha(format!("OCR falhou: {m}")))?;
    Ok(linhas
        .into_iter()
        .map(|l| l.texto)
        .collect::<Vec<_>>()
        .join("\n"))
}

/// Lê o texto da captura com o leitor do aparelho (fora do executor, o OCR usa a CPU).
/// Sem leitor: `None`. Falha do OCR ou da captura vira aviso e `None` (segue só com a árvore).
async fn ler_captura<A: Aparelho + ?Sized>(
    ap: &A,
    c: &Cancelamento,
) -> Result<Option<Vec<localizar::LinhaLida>>, ErroFerramenta> {
    Ok(ler_captura_ou_motivo(ap, c).await?.ok())
}

/// Como [`ler_captura`], mas diz por que não leu (para o erro que o modelo vê).
async fn ler_captura_ou_motivo<A: Aparelho + ?Sized>(
    ap: &A,
    c: &Cancelamento,
) -> Result<Result<Vec<localizar::LinhaLida>, String>, ErroFerramenta> {
    let Some(l) = ap.leitor() else {
        return Ok(Err("OCR desligado neste zylos".into()));
    };
    let png = match ap.captura(c).await {
        Ok(p) => p,
        Err(ErroFerramenta::Cancelada) => return Err(ErroFerramenta::Cancelada),
        Err(e) => {
            tracing::warn!("captura para o OCR falhou: {e}");
            return Ok(Err(format!("captura para o OCR falhou: {e}")));
        }
    };
    Ok(ler_png_ou_motivo(l, png).await)
}

/// Passa uma captura já tirada pelo OCR (erro do leitor = `None`, com aviso).
async fn ler_png(
    l: Arc<dyn localizar::LeitorTexto>,
    png: Vec<u8>,
) -> Option<Vec<localizar::LinhaLida>> {
    ler_png_ou_motivo(l, png).await.ok()
}

async fn ler_png_ou_motivo(
    l: Arc<dyn localizar::LeitorTexto>,
    png: Vec<u8>,
) -> Result<Vec<localizar::LinhaLida>, String> {
    let r = match tokio::task::spawn_blocking(move || l.ler(&png)).await {
        Ok(r) => r,
        Err(e) => Err(e.to_string()),
    };
    r.map_err(|m| {
        tracing::warn!("OCR falhou: {m}");
        format!("OCR falhou: {m}")
    })
}

/// Resumo da tela para saber se ela mudou: texto, descrição, id, limites e marcado, em ordem.
fn assinatura(tela: &[Elemento]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::hash::DefaultHasher::new();
    for e in tela {
        (&e.texto, &e.descricao, &e.id, e.limites, e.marcado).hash(&mut h);
    }
    h.finish()
}

/// O que se conferiu depois de uma ação (29.D3).
#[derive(Debug, Clone, Serialize)]
pub struct Verificacao {
    pub tela_mudou: bool,
    /// `None` quando não se pediu `esperar_ver`.
    pub alvo_esperado_visto: Option<bool>,
}

/// Compara a tela antes e depois da ação e confere se `esperar_ver` apareceu. Quando o alvo
/// foi achado pelo OCR (`png_antes`), a árvore pode não mudar: compara também as capturas.
async fn verificar_depois(
    ap: &dyn Aparelho,
    antes: &[Elemento],
    png_antes: Option<&[u8]>,
    esperar_ver: Option<&Alvo>,
    c: &Cancelamento,
) -> Result<Verificacao, ErroFerramenta> {
    tokio::select! {
        _ = tokio::time::sleep(ap.intervalo()) => {}
        _ = c.cancelled() => return Err(ErroFerramenta::Cancelada),
    }
    let depois = tela_ou_vazia(ap, c).await?;
    // Uma captura só depois da ação: serve para comparar com a de antes e para o OCR.
    let mut png_depois: Option<Vec<u8>> = None;
    let mut tela_mudou = assinatura(antes) != assinatura(&depois);
    if !tela_mudou {
        if let Some(p) = png_antes {
            let agora = ap.captura(c).await?;
            tela_mudou = agora != p;
            png_depois = Some(agora);
        }
    }
    let alvo_esperado_visto = match esperar_ver {
        None => None,
        Some(alvo) => {
            let mut visto = localizar::localizar(&depois, alvo, None).is_some();
            if !visto && matches!(alvo, Alvo::Texto(_)) {
                let linhas = match (ap.leitor(), png_depois) {
                    (Some(l), Some(png)) => ler_png(l, png).await,
                    _ => ler_captura(ap, c).await?,
                };
                if let Some(linhas) = linhas {
                    visto = localizar::localizar(&depois, alvo, Some(&linhas)).is_some();
                }
            }
            Some(visto)
        }
    };
    Ok(Verificacao {
        tela_mudou,
        alvo_esperado_visto,
    })
}

/// A ação já aconteceu: se a conferência falhar, diz isso sem virar erro da ferramenta
/// (senão o modelo acha que não agiu e repete o toque).
fn com_verificacao(
    feito: String,
    mut dados: Value,
    v: Result<Verificacao, ErroFerramenta>,
    esperar_ver: Option<&Alvo>,
) -> Result<Saida, ErroFerramenta> {
    let texto = match v {
        Err(ErroFerramenta::Cancelada) => return Err(ErroFerramenta::Cancelada),
        Err(e) => format!(
            "{feito} Não deu para conferir depois ({e}); veja com mobile.captura antes de repetir."
        ),
        Ok(v) => {
            let t = format!("{feito} {}", texto_verificacao(&v, esperar_ver));
            dados["verificacao"] = json!(v);
            t
        }
    };
    Ok(Saida::texto(texto).com_dados(dados))
}

/// Texto curto da verificação para o modelo.
fn texto_verificacao(v: &Verificacao, esperar_ver: Option<&Alvo>) -> String {
    let mut t = format!(
        "Depois: tela {}",
        if v.tela_mudou { "mudou" } else { "não mudou" }
    );
    if let (Some(visto), Some(a)) = (v.alvo_esperado_visto, esperar_ver) {
        let r = if visto { "apareceu" } else { "não apareceu" };
        t.push_str(&format!("; {} {r}", a.descrever()));
    }
    t.push('.');
    if !v.tela_mudou {
        t.push_str(" Confira com mobile.tela antes de repetir.");
    }
    t
}

fn nome_fonte(f: localizar::Fonte) -> &'static str {
    match f {
        localizar::Fonte::Arvore => "árvore",
        localizar::Fonte::Ocr => "leitura da tela (OCR)",
        localizar::Fonte::Coordenada => "coordenada",
    }
}

#[async_trait]
impl Aparelho for Dispositivo {
    /// Com `ZYLOS_VLM_OCR_URL`, o serviço de OCR lê a imagem; sem ele, o leitor local.
    async fn texto_da_imagem(&self, c: &Cancelamento) -> Result<String, ErroFerramenta> {
        let png = self.captura(c).await?;
        let Some(ocr) = self.ocr.as_ref() else {
            return texto_pelo_leitor(self.leitor(), png).await;
        };
        let pedido = zylos_vlm_ocr::OcrRequest {
            image_base64: base64::engine::general_purpose::STANDARD.encode(png),
            mime_type: Some("image/png".into()),
            target_types: Vec::new(),
            language: None,
        };
        tokio::select! {
            r = ocr.ocr(pedido) => r.map(|o| o.full_text).map_err(|e| falha(format!("OCR falhou: {e}"))),
            _ = c.cancelled() => Err(ErroFerramenta::Cancelada),
        }
    }

    fn leitor(&self) -> Option<Arc<dyn localizar::LeitorTexto>> {
        self.leitor.as_ref().map(|l| l.0.clone())
    }

    fn nome(&self) -> String {
        self.serial.clone().unwrap_or_else(|| "adb".into())
    }

    fn intervalo(&self) -> Duration {
        self.intervalo
    }

    /// A tela atual.
    async fn tela(&self, c: &Cancelamento) -> Result<Vec<Elemento>, ErroFerramenta> {
        let o = self
            .rodar(&["exec-out", "uiautomator", "dump", "/dev/tty"], c)
            .await
            .unwrap_or_default();
        let mut xml = String::from_utf8_lossy(&o).into_owned();
        let mut motivo = String::new();
        // "could not get idle state": a tela não para de animar e cada dump leva ~11 s para
        // desistir. Tentar de novo só gasta o tempo da ferramenta: desiste já.
        if xml.contains("idle state") {
            return Err(sem_arvore(xml.trim()));
        }
        // Alguns aparelhos não escrevem no terminal: passa por um arquivo. O `uiautomator`
        // pode falhar ("could not get idle state" numa tela que não para de animar) e ainda
        // sair com 0 sem reescrever o arquivo: apaga antes, senão lê a tela de outra hora.
        // Inteira: um dump cortado no meio da escrita não conta.
        let inteira = |x: &str| x.contains("<hierarchy") && x.contains("</hierarchy>");
        for tentativa in 0..3 {
            if inteira(&xml) {
                break;
            }
            if tentativa > 0 {
                tokio::time::sleep(Duration::from_millis(700)).await;
            }
            self.shell(&["rm", "-f", ARQUIVO_TELA], c).await?;
            let saida = self
                .shell(&["uiautomator", "dump", ARQUIVO_TELA], c)
                .await?;
            if saida.contains("ERROR") {
                motivo = saida.trim().to_string();
                if saida.contains("idle state") {
                    break;
                }
                continue;
            }
            let o = self
                .rodar(&["exec-out", "cat", ARQUIVO_TELA], c)
                .await
                .unwrap_or_default();
            xml = String::from_utf8_lossy(&o).into_owned();
        }
        if !inteira(&xml) {
            return Err(sem_arvore(if motivo.is_empty() {
                "o aparelho está destravado?"
            } else {
                &motivo
            }));
        }
        Ok(ler_tela(&xml))
    }

    async fn retrato(
        &self,
        c: &Cancelamento,
    ) -> Result<(Vec<Elemento>, Option<String>), ErroFerramenta> {
        let serial = Aparelho::nome(self);
        let anterior = self.ultimo.valido(&serial);
        let lida = match &anterior {
            // Largar a leitura derruba o `adb` dela (`kill_on_drop` em `rodar`).
            Some(r) => tokio::time::timeout(r.resta(), self.tela(c)).await.ok(),
            None => Some(self.tela(c).await),
        };
        match lida {
            Some(Err(e)) if !e_sem_arvore(&e) => return Err(e),
            Some(Err(e)) if anterior.is_none() => return Err(e),
            Some(Ok(t)) => {
                let lido = Instant::now();
                let foco = self.foco(c).await;
                self.ultimo.guardar(&serial, foco.as_deref(), &t, lido);
                return Ok((t, None));
            }
            _ => {}
        }
        if let Some(r) = anterior {
            if r.mesma_tela(self.foco(c).await.as_deref()) {
                let aviso = format!(
                    "árvore de {} ms atrás (o Android não entregou a de agora)",
                    r.idade().as_millis()
                );
                return Ok((r.elementos, Some(aviso)));
            }
        }
        // A tela já é outra: sem substituto, vale esperar a leitura inteira.
        match lida {
            Some(r) => r.map(|t| (t, None)),
            None => self.tela(c).await.map(|t| (t, None)),
        }
    }

    async fn tocar_em(&self, x: i32, y: i32, c: &Cancelamento) -> Result<(), ErroFerramenta> {
        self.shell(&["input", "tap", &x.to_string(), &y.to_string()], c)
            .await
            .map(|_| ())
    }

    async fn digitar(&self, texto: &str, c: &Cancelamento) -> Result<(), ErroFerramenta> {
        if !texto.is_ascii() {
            return Err(ErroFerramenta::ArgumentosInvalidos(
                "o `input text` do Android só digita ASCII; tire os acentos".into(),
            ));
        }
        if texto.is_empty() {
            return Ok(());
        }
        self.shell(&["input", "text", &escapar_texto(texto)], c)
            .await
            .map(|_| ())
    }

    async fn tecla(&self, codigo: &str, c: &Cancelamento) -> Result<(), ErroFerramenta> {
        self.shell(&["input", "keyevent", codigo], c)
            .await
            .map(|_| ())
    }

    async fn limpar_campo(&self, c: &Cancelamento) -> Result<(), ErroFerramenta> {
        // Um `input keyevent` só com todas as teclas: MOVE_END e depois DEL repetido.
        let mut args = vec!["input", "keyevent", "123"];
        args.extend(std::iter::repeat_n("67", APAGAR_ATE));
        self.shell(&args, c).await.map(|_| ())
    }

    async fn deslizar(
        &self,
        de: (i32, i32),
        para: (i32, i32),
        ms: u32,
        c: &Cancelamento,
    ) -> Result<(), ErroFerramenta> {
        let v: Vec<String> = [de.0, de.1, para.0, para.1, ms as i32]
            .iter()
            .map(|n| n.to_string())
            .collect();
        let mut args = vec!["input", "swipe"];
        args.extend(v.iter().map(String::as_str));
        self.shell(&args, c).await.map(|_| ())
    }

    /// Largura e altura da tela.
    async fn tamanho(&self, c: &Cancelamento) -> Result<(i32, i32), ErroFerramenta> {
        // `wm size` dá sempre o tamanho em pé; o `cur=` da primeira tela acompanha a rotação.
        let o = self
            .shell(&["dumpsys window displays | grep cur=; wm size"], c)
            .await?;
        static ATUAL: OnceLock<Regex> = OnceLock::new();
        let atual = ATUAL.get_or_init(|| Regex::new(r"\bcur=(\d+)x(\d+)").unwrap());
        if let Some(v) = atual
            .captures(&o)
            .and_then(|m| Some((m[1].parse().ok()?, m[2].parse().ok()?)))
        {
            return Ok(v);
        }
        static RE: OnceLock<Regex> = OnceLock::new();
        let re = RE.get_or_init(|| Regex::new(r"(Physical|Override) size:\s*(\d+)x(\d+)").unwrap());
        let mut tam = None;
        for c in re.captures_iter(&o) {
            let v = (c[2].parse().unwrap_or(0), c[3].parse().unwrap_or(0));
            if &c[1] == "Override" || tam.is_none() {
                tam = Some(v);
            }
        }
        tam.ok_or_else(|| falha(format!("não entendi o tamanho da tela: {}", o.trim())))
    }

    async fn abrir_app(&self, pacote: &str, c: &Cancelamento) -> Result<(), ErroFerramenta> {
        if !pacote_valido(pacote) {
            return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                "{pacote:?} não é um nome de pacote"
            )));
        }
        let r = self
            .shell(
                &[
                    "monkey",
                    "-p",
                    pacote,
                    "-c",
                    "android.intent.category.LAUNCHER",
                    "1",
                ],
                c,
            )
            .await
            .map(|_| ());
        let Err(e) = r else { return Ok(()) };
        if matches!(e, ErroFerramenta::Cancelada) {
            return Err(e);
        }
        // O monkey só diz "No activities found": aponta os pacotes de nome parecido.
        let parte = pacote.rsplit('.').next().unwrap_or(pacote).to_lowercase();
        // Sem a lista, não dá para afirmar que o pacote não existe: devolve o erro do monkey.
        let Ok(lista) = self.shell(&["pm", "list", "packages"], c).await else {
            return Err(e);
        };
        let parecidos: Vec<&str> = lista
            .lines()
            .filter_map(|l| l.trim().strip_prefix("package:"))
            .filter(|p| *p != pacote && p.to_lowercase().contains(&parte))
            .take(8)
            .collect();
        let dica = if parecidos.is_empty() {
            String::new()
        } else {
            format!(". Parecidos: {}", parecidos.join(", "))
        };
        Err(falha(format!(
            "não abriu {pacote}: o pacote não existe ou não tem tela inicial{dica}"
        )))
    }

    async fn abrir_url(&self, url: &str, c: &Cancelamento) -> Result<(), ErroFerramenta> {
        let u = url::Url::parse(url)
            .map_err(|e| ErroFerramenta::ArgumentosInvalidos(format!("{url:?}: {e}")))?;
        // O shell do aparelho lê a linha: aspas simples, sem aspas simples dentro.
        let s = u.as_str();
        if s.contains('\'') {
            return Err(ErroFerramenta::ArgumentosInvalidos(
                "a URL não pode ter aspas simples".into(),
            ));
        }
        let aspas = format!("'{s}'");
        self.shell(
            &[
                "am",
                "start",
                "-a",
                "android.intent.action.VIEW",
                "-d",
                &aspas,
            ],
            c,
        )
        .await
        .map(|_| ())
    }

    async fn parar_app(&self, pacote: &str, c: &Cancelamento) -> Result<(), ErroFerramenta> {
        if !pacote_valido(pacote) {
            return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                "{pacote:?} não é um nome de pacote"
            )));
        }
        self.shell(&["am", "force-stop", pacote], c)
            .await
            .map(|_| ())
    }

    /// Apaga os dados do app (volta ao estado de instalado).
    async fn limpar_app(&self, pacote: &str, c: &Cancelamento) -> Result<(), ErroFerramenta> {
        if !pacote_valido(pacote) {
            return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                "{pacote:?} não é um nome de pacote"
            )));
        }
        self.shell(&["pm", "clear", pacote], c).await.map(|_| ())
    }

    /// A tela em PNG.
    async fn captura(&self, c: &Cancelamento) -> Result<Vec<u8>, ErroFerramenta> {
        let png = self.rodar(&["exec-out", "screencap", "-p"], c).await?;
        if !png.starts_with(b"\x89PNG") {
            return Err(falha("o screencap não devolveu um PNG"));
        }
        Ok(png)
    }
}

/// Os textos visíveis, curtos, para a mensagem de erro.
/// Palavras de botão que confirmam (OK, Salvar...), comparadas sem acento.
const CONFIRMAR: &[&str] = &[
    "ok",
    "salvar",
    "confirmar",
    "aplicar",
    "concluir",
    "concluido",
    "pronto",
    "aceitar",
    "save",
    "confirm",
    "apply",
    "done",
    "accept",
    "rename",
];

fn e_confirmacao(alvo: &Alvo) -> bool {
    match alvo {
        Alvo::Texto(t) => CONFIRMAR.contains(&localizar::sem_acento(t).as_str()),
        _ => false,
    }
}

/// O que a tela mostra depois de um OK, com aviso se ainda há botão de confirmar.
fn depois_da_confirmacao(tela: &[Elemento]) -> String {
    if tela.is_empty() {
        return "Releia a tela (mobile.tela ou mobile.captura) antes de dar por concluído: \
                pode ter vindo outro diálogo."
            .into();
    }
    let aberto = tela.iter().filter(|e| e.visivel()).any(|e| {
        let t = localizar::sem_acento(&e.texto);
        e.clicavel && CONFIRMAR.contains(&t.as_str())
    });
    let mut t = format!("Agora na tela: {}.", resumo_tela(tela));
    if aberto {
        t.push_str(
            " Ainda há um botão de confirmar: feche esse diálogo antes de dar por concluído.",
        );
    }
    t
}

fn resumo_tela(tela: &[Elemento]) -> String {
    let v: Vec<String> = tela
        .iter()
        .filter(|e| e.visivel())
        .filter_map(|e| {
            let t = if e.texto.is_empty() {
                &e.descricao
            } else {
                &e.texto
            };
            (!t.is_empty()).then(|| format!("{t:?}"))
        })
        .take(25)
        .collect();
    if v.is_empty() {
        "nenhum texto".into()
    } else {
        v.join(", ")
    }
}

// ---------------------------------------------------------------------------------------
// Fluxos YAML
// ---------------------------------------------------------------------------------------

/// Um passo do fluxo.
#[derive(Debug, Clone, PartialEq)]
pub enum Passo {
    /// Abre o app (pacote) ou uma URL. Sem valor, abre o `app` do fluxo.
    Abrir(Option<String>),
    Parar(Option<String>),
    Limpar(Option<String>),
    Tocar(Alvo),
    Digitar {
        texto: String,
        em: Option<Alvo>,
        limpar: bool,
        enter: bool,
    },
    Tecla(String),
    Esperar {
        alvo: Alvo,
        segundos: Option<f64>,
    },
    Ver {
        alvo: Alvo,
        segundos: Option<f64>,
    },
    NaoVer {
        alvo: Alvo,
        segundos: Option<f64>,
    },
    Deslizar(String),
    /// Desliza até o alvo aparecer, no máximo `vezes`.
    DeslizarAte {
        alvo: Alvo,
        direcao: String,
        vezes: u32,
    },
    Pausa(u64),
    Captura(String),
    /// O texto aparece na imagem da tela (OCR), dentro do prazo.
    VerNaImagem {
        texto: String,
        segundos: Option<f64>,
    },
    /// A tela bate com a imagem de referência (relativa à pasta do fluxo). Sem referência, a
    /// primeira execução grava a tela como referência.
    ParecidoCom {
        imagem: String,
        /// Fração dos pixels que pode mudar (padrão 0,02).
        tolerancia: f64,
        /// x, y, largura, altura: compara só esse pedaço.
        regiao: Option<[u32; 4]>,
    },
}

impl Passo {
    pub fn descrever(&self) -> String {
        match self {
            Passo::Abrir(a) => format!("abrir {}", a.as_deref().unwrap_or("o app")),
            Passo::Parar(a) => format!("parar {}", a.as_deref().unwrap_or("o app")),
            Passo::Limpar(a) => format!("limpar {}", a.as_deref().unwrap_or("o app")),
            Passo::Tocar(a) => format!("tocar {}", a.descrever()),
            Passo::Digitar {
                texto,
                em,
                limpar,
                enter,
            } => {
                let mut s = match em {
                    Some(a) => format!("digitar {texto:?} em {}", a.descrever()),
                    None => format!("digitar {texto:?}"),
                };
                if *limpar {
                    s.push_str(" (limpando antes)");
                }
                if *enter {
                    s.push_str(" (enter)");
                }
                s
            }
            Passo::Tecla(t) => format!("tecla {t}"),
            Passo::Esperar { alvo, .. } => format!("esperar {}", alvo.descrever()),
            Passo::Ver { alvo, .. } => format!("ver {}", alvo.descrever()),
            Passo::NaoVer { alvo, .. } => format!("não ver {}", alvo.descrever()),
            Passo::Deslizar(d) => format!("deslizar para {d}"),
            Passo::DeslizarAte { alvo, direcao, .. } => {
                format!("deslizar para {direcao} até {}", alvo.descrever())
            }
            Passo::Pausa(ms) => format!("pausa de {ms} ms"),
            Passo::Captura(n) => format!("captura {n}"),
            Passo::VerNaImagem { texto, .. } => format!("ver na imagem {texto:?}"),
            Passo::ParecidoCom {
                imagem, tolerancia, ..
            } => format!(
                "parecido com {imagem} (até {:.1}% diferente)",
                tolerancia * 100.0
            ),
        }
    }
}

/// Um fluxo de teste.
#[derive(Debug, Clone, PartialEq)]
pub struct Fluxo {
    pub nome: Option<String>,
    pub app: Option<String>,
    pub passos: Vec<Passo>,
    /// Pasta do arquivo do fluxo: onde ficam as imagens de referência de `parecido_com`.
    pub pasta: Option<PathBuf>,
    /// Regrava as imagens de referência com a tela atual em vez de comparar.
    pub atualizar_referencias: bool,
}

fn yaml_para_json(v: serde_yaml::Value) -> Value {
    serde_json::to_value(v).unwrap_or(Value::Null)
}

fn alvo_de(v: &Value, n: usize, chave: &str) -> Result<Alvo, String> {
    Alvo::de_json(v).ok_or_else(|| {
        format!("passo {n} ({chave}): diga o texto, ou {{id}}, {{elemento}} ou {{x, y}}")
    })
}

fn segundos(v: &Value) -> Option<f64> {
    v.get("segundos").and_then(Value::as_f64)
}

fn passo_de(v: &Value, n: usize) -> Result<Passo, String> {
    let (chave, val) = match v {
        Value::String(s) => (s.as_str(), Value::Null),
        Value::Object(m) if m.len() == 1 => {
            let (k, v) = m.iter().next().expect("tem um");
            (k.as_str(), v.clone())
        }
        _ => {
            return Err(format!(
                "passo {n}: cada passo é uma linha `ação: valor` (ex.: `tocar: Entrar`)"
            ))
        }
    };
    let texto_opcional = |v: &Value| -> Result<Option<String>, String> {
        match v {
            Value::Null => Ok(None),
            Value::String(s) => Ok(Some(s.clone())),
            _ => Err(format!("passo {n} ({chave}): espera um texto")),
        }
    };
    let p = match chave {
        "abrir" => Passo::Abrir(texto_opcional(&val)?),
        "parar" => Passo::Parar(texto_opcional(&val)?),
        "limpar" => Passo::Limpar(texto_opcional(&val)?),
        "tocar" => Passo::Tocar(alvo_de(&val, n, chave)?),
 "digitar" => match &val {
 Value::String(s) => Passo::Digitar {
 texto: s.clone(),
  em: None,
 limpar: false,
 enter: false,
 },
 Value::Object(m) => {
 let texto = m
 .get("texto")
.and_then(Value::as_str)
.ok_or_else(|| format!("passo {n} (digitar): falta `texto`"))?
.to_string();
 let em = m.get("em").map(|e| alvo_de(e, n, chave)).transpose()?;
  let limpar = m.get("limpar").and_then(Value::as_bool).unwrap_or(false);
 let enter = m.get("enter").and_then(Value::as_bool).unwrap_or(false);
 Passo::Digitar {
 texto,
  em,
  limpar,
 enter,
 }
  }
 _ => return Err(format!("passo {n} (digitar): espera um texto")),
 },
        "tecla" => match &val {
            Value::String(s) if codigo_tecla(s).is_some() => Passo::Tecla(s.clone()),
            _ => {
                return Err(format!(
                    "passo {n} (tecla): use voltar, inicio, enter, apagar, tab, menu ou KEYCODE_*"
                ))
            }
        },
        "esperar" | "ver" | "nao_ver" | "não_ver" => {
            let alvo = alvo_de(&val, n, chave)?;
            let s = segundos(&val);
            match chave {
                "esperar" => Passo::Esperar { alvo, segundos: s },
                "ver" => Passo::Ver { alvo, segundos: s },
                _ => Passo::NaoVer { alvo, segundos: s },
            }
        }
        "deslizar" => match &val {
            Value::String(s) => Passo::Deslizar(s.clone()),
            Value::Null => Passo::Deslizar("cima".into()),
            _ => return Err(format!("passo {n} (deslizar): use cima, baixo, esquerda ou direita")),
        },
        "deslizar_ate" | "deslizar_até" => {
            let alvo = alvo_de(&val, n, chave)?;
            let direcao = val
                .get("direcao")
                .and_then(Value::as_str)
                .unwrap_or("cima")
                .to_string();
            let vezes = val.get("vezes").and_then(Value::as_u64).unwrap_or(8) as u32;
            Passo::DeslizarAte {
                alvo,
                direcao,
                vezes: vezes.clamp(1, 50),
            }
        }
        "pausa" => match val.as_u64() {
            Some(ms) => Passo::Pausa(ms.min(60_000)),
            None => return Err(format!("passo {n} (pausa): espera milissegundos")),
        },
        "captura" => match &val {
            Value::Null => Passo::Captura(format!("passo-{n}")),
            Value::String(s) => Passo::Captura(s.clone()),
            _ => return Err(format!("passo {n} (captura): espera um nome")),
        },
        "ver_na_imagem" => {
            let texto = match &val {
                Value::String(s) => s.clone(),
                Value::Object(m) => m
                    .get("texto")
                    .and_then(Value::as_str)
                    .ok_or_else(|| format!("passo {n} (ver_na_imagem): falta `texto`"))?
                    .to_string(),
                _ => return Err(format!("passo {n} (ver_na_imagem): espera um texto")),
            };
            if texto.trim().is_empty() {
                return Err(format!("passo {n} (ver_na_imagem): texto vazio"));
            }
            Passo::VerNaImagem {
                texto,
                segundos: segundos(&val),
            }
        }
        "parecido_com" => {
            let imagem = match &val {
                Value::String(s) => s.clone(),
                Value::Object(m) => m
                    .get("imagem")
                    .and_then(Value::as_str)
                    .ok_or_else(|| format!("passo {n} (parecido_com): falta `imagem`"))?
                    .to_string(),
                _ => return Err(format!("passo {n} (parecido_com): diga a imagem de referência")),
            };
            if !visual::caminho_seguro(&imagem) {
                return Err(format!(
                    "passo {n} (parecido_com): a imagem fica na pasta do fluxo (sem `..` nem caminho absoluto)"
                ));
            }
            let tolerancia = val
                .get("tolerancia")
                .and_then(Value::as_f64)
                .unwrap_or(visual::TOLERANCIA_PADRAO);
            if !(0.0..=1.0).contains(&tolerancia) {
                return Err(format!("passo {n} (parecido_com): tolerância vai de 0 a 1"));
            }
            let regiao = match val.get("regiao") {
                None | Some(Value::Null) => None,
                Some(r) => {
                    let pega = |k: &str| r.get(k).and_then(Value::as_u64).map(|v| v as u32);
                    match (pega("x"), pega("y"), pega("largura"), pega("altura")) {
                        (Some(x), Some(y), Some(w), Some(h)) if w > 0 && h > 0 => Some([x, y, w, h]),
                        _ => {
                            return Err(format!(
                                "passo {n} (parecido_com): regiao é {{x, y, largura, altura}}"
                            ))
                        }
                    }
                }
            };
            Passo::ParecidoCom {
                imagem,
                tolerancia,
                regiao,
            }
        }
        outro => {
            return Err(format!(
                "passo {n}: ação desconhecida {outro:?}. Use abrir, parar, limpar, tocar, digitar, tecla, esperar, ver, nao_ver, deslizar, deslizar_ate, pausa, captura, ver_na_imagem ou parecido_com."
            ))
        }
    };
    Ok(p)
}

impl Fluxo {
    /// Lê o YAML: uma lista de passos, ou `{nome, app, passos}`.
    pub fn de_yaml(texto: &str) -> Result<Fluxo, String> {
        let v: serde_yaml::Value =
            serde_yaml::from_str(texto).map_err(|e| format!("YAML inválido: {e}"))?;
        Fluxo::de_valor(&yaml_para_json(v))
    }

    /// O mesmo que [`Fluxo::de_yaml`], já em JSON.
    fn de_valor(v: &Value) -> Result<Fluxo, String> {
        let (nome, app, passos) = match v {
            Value::Array(_) => (None, None, v.clone()),
            Value::Object(m) => (
                m.get("nome").and_then(Value::as_str).map(String::from),
                m.get("app").and_then(Value::as_str).map(String::from),
                m.get("passos").cloned().unwrap_or(Value::Null),
            ),
            _ => return Err("o fluxo é uma lista de passos ou {nome, app, passos}".into()),
        };
        let lista = passos.as_array().ok_or("falta a lista `passos`")?;
        if lista.is_empty() {
            return Err("o fluxo não tem passos".into());
        }
        if lista.len() > 500 {
            return Err("fluxo longo demais (mais de 500 passos)".into());
        }
        let passos = lista
            .iter()
            .enumerate()
            .map(|(i, p)| passo_de(p, i + 1))
            .collect::<Result<Vec<_>, _>>()?;
        if let Some(a) = &app {
            if !pacote_valido(a) {
                return Err(format!("app {a:?} não é um nome de pacote"));
            }
        }
        Ok(Fluxo {
            nome,
            app,
            passos,
            pasta: None,
            atualizar_referencias: false,
        })
    }

    /// Lê o fluxo de um arquivo, guardando a pasta dele (para as referências visuais).
    pub fn de_arquivo(caminho: &Path) -> Result<Fluxo, String> {
        let texto = std::fs::read_to_string(caminho)
            .map_err(|e| format!("não li {}: {e}", caminho.display()))?;
        let mut f = Fluxo::de_yaml(&texto)?;
        f.pasta = caminho.parent().map(Path::to_path_buf);
        Ok(f)
    }
}

/// Resultado de um passo.
#[derive(Debug, Clone, Serialize)]
pub struct ResultadoPasso {
    pub numero: usize,
    pub passo: String,
    pub ok: bool,
    pub ms: u64,
    /// Quando o passo começou, desde o início do fluxo (casa com o vídeo).
    #[serde(default)]
    pub inicio_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub erro: Option<String>,
    /// Observação de um passo que passou (ex.: referência visual gravada agora).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nota: Option<String>,
}

/// O relatório do fluxo.
#[derive(Debug, Clone, Serialize)]
pub struct Relatorio {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nome: Option<String>,
    pub ok: bool,
    pub ms: u64,
    pub passos: Vec<ResultadoPasso>,
    /// Capturas gravadas, relativas à pasta de saída.
    pub capturas: Vec<String>,
}

impl Relatorio {
    pub fn texto(&self) -> String {
        let mut s = format!(
            "{} {} em {:.1} s\n",
            if self.ok { "PASSOU" } else { "FALHOU" },
            self.nome.as_deref().unwrap_or("o fluxo"),
            self.ms as f64 / 1000.0
        );
        for p in &self.passos {
            s.push_str(&format!(
                "{} {}. {}{}{}\n",
                if p.ok { "✓" } else { "✗" },
                p.numero,
                p.passo,
                p.erro
                    .as_ref()
                    .map(|e| format!(": {e}"))
                    .unwrap_or_default(),
                p.nota
                    .as_ref()
                    .map(|e| format!(" ({e})"))
                    .unwrap_or_default()
            ));
        }
        if !self.capturas.is_empty() {
            s.push_str(&format!("Capturas: {}\n", self.capturas.join(", ")));
        }
        s
    }
}

fn nome_arquivo(n: &str) -> String {
    let s: String = n
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .take(80)
        .collect();
    let s = s.trim_matches('-').to_string();
    if s.is_empty() {
        "captura".into()
    } else {
        s
    }
}

fn duracao(s: Option<f64>, padrao: Duration) -> Duration {
    s.filter(|v| v.is_finite() && *v >= 0.0)
        .map(|v| Duration::from_secs_f64(v.min(300.0)))
        .unwrap_or(padrao)
}

async fn rodar_passo(
    d: &dyn Aparelho,
    fluxo: &Fluxo,
    (numero, passo): (usize, &Passo),
    saida: Option<&Path>,
    capturas: &mut Vec<String>,
    c: &Cancelamento,
) -> Result<Option<String>, ErroFerramenta> {
    if let Passo::VerNaImagem { texto, segundos } = passo {
        return ver_na_imagem(d, texto, duracao(*segundos, VER_PADRAO), c)
            .await
            .map(|_| None);
    }
    if let Passo::ParecidoCom {
        imagem,
        tolerancia,
        regiao,
    } = passo
    {
        return parecido_com(
            d,
            fluxo,
            numero,
            (imagem, *tolerancia, *regiao),
            saida,
            capturas,
            c,
        )
        .await;
    }
    rodar_passo_simples(d, fluxo, passo, saida, capturas, c)
        .await
        .map(|_| None)
}

async fn ver_na_imagem(
    d: &dyn Aparelho,
    texto: &str,
    espera: Duration,
    c: &Cancelamento,
) -> Result<(), ErroFerramenta> {
    let fim = Instant::now() + espera;
    loop {
        let lido = d.texto_da_imagem(c).await?;
        if visual::texto_contem(&lido, texto) {
            return Ok(());
        }
        if Instant::now() >= fim {
            let curto: String = lido.split_whitespace().collect::<Vec<_>>().join(" ");
            let curto: String = curto.chars().take(300).collect();
            return Err(falha(format!(
                "{texto:?} não apareceu na imagem em {:.0} s. Lido: {curto:?}",
                espera.as_secs_f64()
            )));
        }
        tokio::select! {
            _ = tokio::time::sleep(d.intervalo()) => {}
            _ = c.cancelled() => return Err(ErroFerramenta::Cancelada),
        }
    }
}

async fn parecido_com(
    d: &dyn Aparelho,
    fluxo: &Fluxo,
    numero: usize,
    (imagem, tolerancia, regiao): (&str, f64, Option<[u32; 4]>),
    saida: Option<&Path>,
    capturas: &mut Vec<String>,
    c: &Cancelamento,
) -> Result<Option<String>, ErroFerramenta> {
    let base = fluxo
        .pasta
        .as_deref()
        .or(saida)
        .ok_or_else(|| falha("parecido_com precisa da pasta do fluxo"))?;
    let referencia = base.join(imagem);
    let png = d.captura(c).await?;
    if fluxo.atualizar_referencias || !referencia.exists() {
        if let Some(p) = referencia.parent() {
            std::fs::create_dir_all(p).map_err(|e| falha(e.to_string()))?;
        }
        std::fs::write(&referencia, &png).map_err(|e| falha(e.to_string()))?;
        return Ok(Some(format!("referência gravada em {imagem}")));
    }
    let antes = std::fs::read(&referencia)
        .map_err(|e| falha(format!("não li a referência {imagem}: {e}")))?;
    let r = visual::comparar(&png, &antes, regiao).map_err(falha)?;
    if r.diferenca <= tolerancia {
        return Ok(None);
    }
    let mut onde = String::new();
    if let Some(p) = saida {
        let arq = format!("diferenca-{numero}.png");
        if std::fs::create_dir_all(p).is_ok() && std::fs::write(p.join(&arq), &r.png).is_ok() {
            onde = format!("; os pixels diferentes estão em vermelho em {arq}");
            capturas.push(arq);
        }
    }
    Err(falha(format!(
        "a tela está {:.1}% diferente de {imagem} (tolerância {:.1}%){onde}",
        r.diferenca * 100.0,
        tolerancia * 100.0
    )))
}

async fn rodar_passo_simples(
    d: &dyn Aparelho,
    fluxo: &Fluxo,
    passo: &Passo,
    saida: Option<&Path>,
    capturas: &mut Vec<String>,
    c: &Cancelamento,
) -> Result<(), ErroFerramenta> {
    let app = |a: &Option<String>| -> Result<String, ErroFerramenta> {
        a.clone().or_else(|| fluxo.app.clone()).ok_or_else(|| {
            ErroFerramenta::ArgumentosInvalidos("diga o app (ou `app:` no fluxo)".into())
        })
    };
    match passo {
        Passo::Abrir(a) => {
            let alvo = app(a)?;
            if alvo.contains("://") {
                d.abrir_url(&alvo, c).await
            } else {
                d.abrir_app(&alvo, c).await
            }
        }
        Passo::Parar(a) => d.parar_app(&app(a)?, c).await,
        Passo::Limpar(a) => d.limpar_app(&app(a)?, c).await,
        Passo::Tocar(alvo) => {
            let (x, y) = d.ponto_de(alvo, ESPERA_PADRAO, c).await?;
            d.tocar_em(x, y, c).await
        }
        Passo::Digitar {
            texto,
            em,
            limpar,
            enter,
        } => {
            if let Some(alvo) = em {
                let (x, y) = d.ponto_de(alvo, ESPERA_PADRAO, c).await?;
                d.tocar_em(x, y, c).await?;
            }
            if *limpar {
                d.limpar_campo(c).await?;
            }
            d.digitar(texto, c).await?;
            if *enter {
                d.tecla(TECLA_ENTER, c).await
            } else {
                Ok(())
            }
        }
        Passo::Tecla(t) => {
            let cod = codigo_tecla(t)
                .ok_or_else(|| ErroFerramenta::ArgumentosInvalidos(format!("tecla {t:?}")))?;
            d.tecla(&cod, c).await
        }
        Passo::Esperar { alvo, segundos } => d
            .esperar(alvo, duracao(*segundos, ESPERA_PADRAO), c)
            .await
            .map(|_| ()),
        Passo::Ver { alvo, segundos } => d
            .esperar(alvo, duracao(*segundos, VER_PADRAO), c)
            .await
            .map(|_| ()),
        Passo::NaoVer { alvo, segundos } => {
            d.esperar_sumir(alvo, duracao(*segundos, VER_PADRAO), c)
                .await
        }
        Passo::Deslizar(dir) => d.deslizar_para(dir, c).await,
        Passo::DeslizarAte {
            alvo,
            direcao,
            vezes,
        } => {
            for _ in 0..*vezes {
                if achar(&d.tela(c).await?, alvo).is_some() {
                    return Ok(());
                }
                d.deslizar_para(direcao, c).await?;
                tokio::time::sleep(d.intervalo()).await;
            }
            if achar(&d.tela(c).await?, alvo).is_some() {
                Ok(())
            } else {
                Err(falha(format!(
                    "{} não apareceu depois de deslizar {vezes} vezes",
                    alvo.descrever()
                )))
            }
        }
        Passo::Pausa(ms) => {
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_millis(*ms)) => Ok(()),
                _ = c.cancelled() => Err(ErroFerramenta::Cancelada),
            }
        }
        Passo::Captura(nome) => {
            let png = d.captura(c).await?;
            if let Some(p) = saida {
                let arq = format!("{}.png", nome_arquivo(nome));
                std::fs::create_dir_all(p).map_err(|e| falha(e.to_string()))?;
                std::fs::write(p.join(&arq), png).map_err(|e| falha(e.to_string()))?;
                capturas.push(arq);
            }
            Ok(())
        }
        Passo::VerNaImagem { .. } | Passo::ParecidoCom { .. } => {
            unreachable!("tratados em rodar_passo")
        }
    }
}

/// Roda o fluxo até o fim ou até o primeiro passo que falhar. Na falha, grava a tela
/// (`falha-N.png`) na pasta de saída, quando houver.
pub async fn rodar_fluxo(
    d: &dyn Aparelho,
    fluxo: &Fluxo,
    saida: Option<&Path>,
    c: &Cancelamento,
) -> Relatorio {
    let inicio = Instant::now();
    let mut passos = Vec::new();
    let mut capturas = Vec::new();
    let mut ok = true;
    for (i, p) in fluxo.passos.iter().enumerate() {
        let t = Instant::now();
        let inicio_ms = inicio.elapsed().as_millis() as u64;
        let r = rodar_passo(d, fluxo, (i + 1, p), saida, &mut capturas, c).await;
        let (nota, erro) = match r {
            Ok(n) => (n, None),
            // F61.9: o relatório diz o passo e o motivo, sem copiar o que está na tela.
            Err(e) => (None, Some(roteiro::sem_conteudo_da_tela(&e.to_string()))),
        };
        let passou = erro.is_none();
        // Passo que age: espera a tela assentar antes do próximo, para o próximo
        // passo não ler a tela do meio da transição. Sem árvore, segue sem erro.
        if passou && i + 1 < fluxo.passos.len() && age(p) && !espera_propria(&fluxo.passos[i + 1]) {
            if let Ok(primeira) = d.tela(c).await {
                let _ = assentar(d, primeira, c).await;
            }
        }
        passos.push(ResultadoPasso {
            numero: i + 1,
            passo: p.descrever(),
            ok: passou,
            ms: t.elapsed().as_millis() as u64,
            inicio_ms,
            erro,
            nota,
        });
        if !passou {
            ok = false;
            if let Some(pasta) = saida {
                if let Ok(png) = d.captura(c).await {
                    let arq = format!("falha-{}.png", i + 1);
                    if std::fs::create_dir_all(pasta).is_ok()
                        && std::fs::write(pasta.join(&arq), png).is_ok()
                    {
                        capturas.push(arq);
                    }
                }
            }
            break;
        }
    }
    Relatorio {
        nome: fluxo.nome.clone(),
        ok,
        ms: inicio.elapsed().as_millis() as u64,
        passos,
        capturas,
    }
}

/// `KEYCODE_ENTER`.
const TECLA_ENTER: &str = "66";

/// Passo que muda a tela: depois dele, o próximo pode ler uma tela em transição.
fn age(p: &Passo) -> bool {
    matches!(
        p,
        Passo::Abrir(_)
            | Passo::Tocar(_)
            | Passo::Digitar { .. }
            | Passo::Tecla(_)
            | Passo::Deslizar(_)
    )
}

/// Passo que já espera por conta própria: não adianta assentar antes dele.
fn espera_propria(p: &Passo) -> bool {
    matches!(
        p,
        Passo::Pausa(_) | Passo::Esperar { .. } | Passo::Ver { .. } | Passo::NaoVer { .. }
    )
}

/// As linhas da tela, uma por elemento relevante, até `limite`. Com `filtro` (já normalizado),
/// só os elementos que casam, cada um com o valor ao lado.
fn linhas_da_tela(tela: &[Elemento], filtro: Option<&str>, limite: usize) -> Vec<String> {
    let casa = |e: &Elemento, f: &str| {
        normal(&e.texto).contains(f)
            || normal(&e.descricao).contains(f)
            || normal(&e.id).contains(f)
    };
    // 53.7: com filtro, o valor junto do rótulo ("Versão do Android" → "14"), para
    // responder pela árvore em vez de ler a imagem. Candidatos: o que não casa o filtro.
    let candidatos: Vec<([i32; 4], &str)> = filtro
        .map(|f| {
            tela.iter()
                .filter(|o| o.visivel() && !o.texto.is_empty() && !casa(o, f))
                .map(|o| (o.limites, o.texto.as_str()))
                .collect()
        })
        .unwrap_or_default();
    tela.iter()
        .filter(|e| e.relevante())
        .filter(|e| filtro.is_none_or(|f| casa(e, f)))
        .take(limite)
        .map(
            |e| match valor_junto(e.limites, candidatos.iter().copied()) {
                Some(v) => format!("{} → valor: {v:?}", e.linha()),
                None => e.linha(),
            },
        )
        .collect()
}

// ---------------------------------------------------------------------------------------
// Ferramentas
// ---------------------------------------------------------------------------------------

fn alvo_props() -> Value {
    json!({
        "texto": {"type": "string", "maxLength": 300, "description": "texto visível ou descrição de acessibilidade"},
        "id": {"type": "string", "maxLength": 300, "description": "resource-id (pode ser só o fim, como `entrar`)"},
        "elemento": {"type": "integer", "minimum": 0, "description": "número mostrado por mobile.tela"},
        "x": {"type": "integer"},
        "y": {"type": "integer"}
    })
}

fn esquema(extra: Value, obrigatorios: &[&str]) -> Value {
    let mut props = alvo_props();
    if let (Some(p), Some(e)) = (props.as_object_mut(), extra.as_object()) {
        for (k, v) in e {
            p.insert(k.clone(), v.clone());
        }
    }
    json!({"type": "object", "properties": props, "required": obrigatorios, "additionalProperties": false})
}

macro_rules! ferramenta {
    ($tipo:ident) => {
        struct $tipo {
            perfil: Perfil,
            d: Arc<Dispositivo>,
        }
    };
}

ferramenta!(Dispositivos);
ferramenta!(Tela);
/// `mobile.tocar` lembra os últimos toques para recusar o terceiro toque inútil (53.13).
struct Tocar {
    perfil: Perfil,
    d: Arc<Dispositivo>,
    toques: std::sync::Mutex<std::collections::VecDeque<(String, bool)>>,
}

/// Quantos toques recentes contam para a repetição.
const TOQUES_LEMBRADOS: usize = 6;

impl Tocar {
    /// Os 2 últimos toques foram neste mesmo alvo (e aparelho), e nenhum mudou a tela.
    fn repetido_inutil(&self, chave: &str) -> bool {
        let toques = self.toques.lock().unwrap_or_else(|e| e.into_inner());
        toques
            .iter()
            .rev()
            .take_while(|(k, mudou)| k == chave && !mudou)
            .count()
            >= 2
    }

    fn lembrar(&self, chave: String, mudou: bool) {
        let mut toques = self.toques.lock().unwrap_or_else(|e| e.into_inner());
        if toques.len() == TOQUES_LEMBRADOS {
            toques.pop_front();
        }
        toques.push_back((chave, mudou));
    }
}
ferramenta!(Digitar);
ferramenta!(Deslizar);
ferramenta!(Tecla);
ferramenta!(Abrir);
ferramenta!(Captura);
ferramenta!(RodarFluxo);
ferramenta!(ParearWifi);
ferramenta!(Explorar);

#[async_trait]
impl Ferramenta for Dispositivos {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, _a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let apps = match &self.d.celulares {
            Some(Ponte(c)) => c.ligados(ctx.tenant.as_deref()),
            None => Vec::new(),
        };
        let (v, aviso) = match self.d.dispositivos(&ctx.cancelar).await {
            Ok(v) => (v, None),
            Err(ErroFerramenta::Cancelada) => return Err(ErroFerramenta::Cancelada),
            // Sem adb ainda dá para usar o celular pelo app.
            Err(e) if !apps.is_empty() => (Vec::new(), Some(e.to_string())),
            Err(e) => return Err(e),
        };
        if v.is_empty() && apps.is_empty() {
            return Ok(Saida::texto(
                "Nenhum aparelho ligado. Abra um emulador ou ligue o celular com depuração USB.",
            ));
        }
        let mut linhas: Vec<String> = v
            .iter()
            .map(|(s, e)| format!("{s} ({e}, {})", conexao_de(s)))
            .collect();
        linhas.extend(apps.iter().map(|l| {
            let falta = match (l.permitido, l.controle) {
                (false, _) => ", os bots não foram liberados no PC",
                (true, false) => ", controle desligado no celular",
                (true, true) => "",
            };
            format!("cel:{} (app, {}{falta})", l.id, l.nome)
        }));
        if !apps.is_empty() || v.iter().any(|(s, _)| conexao_de(s) == "wifi") {
            linhas.push("Atenção: aparelho por Wi-Fi ou pelo app é um celular de verdade; cada ação nele pede aprovação.".into());
        }
        if let Some(a) = aviso {
            linhas.push(format!("Pelo adb não deu para listar: {a}"));
        }
        let mut dados: Vec<Value> = v
            .iter()
            .map(|(s, e)| {
                json!({
                    "serial": s,
                    "estado": e,
                    "conexao": conexao_de(s),
                    "real": aparelho_real(s),
                })
            })
            .collect();
        dados.extend(apps.iter().map(|l| {
            json!({
                "serial": format!("cel:{}", l.id),
                "estado": "device",
                "conexao": "app",
                "real": true,
                "controle": l.controle,
                "permitido": l.permitido,
            })
        }));
        Ok(Saida::texto(linhas.join("\n")).com_dados(json!(dados)))
    }
}

#[async_trait]
impl Ferramenta for Tela {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let ap = escolher(&self.d, &a, false, ctx).await?;
        let filtro = a
            .get("contendo")
            .and_then(Value::as_str)
            .map(normal)
            .filter(|s| !s.is_empty());
        let c = &ctx.cancelar;
        let (tela, aviso) = match ap.retrato(c).await {
            Ok(t) => t,
            Err(ErroFerramenta::Cancelada) => return Err(ErroFerramenta::Cancelada),
            // Sem árvore (tela que não para de animar): com leitor, o texto vem da captura.
            // Sem leitor, ou sem texto nenhum, vai a imagem com a grade.
            Err(e) => match ler_captura_ou_motivo(ap.as_ref(), c).await? {
                Ok(linhas) => {
                    let t = tela_por_ocr(&e, &linhas, filtro.as_deref());
                    let imagem = if linhas.is_empty() {
                        imagem_com_grade(ap.as_ref(), &t, c).await?.ok()
                    } else {
                        None
                    };
                    return Ok(imagem.unwrap_or_else(|| Saida::texto(t)));
                }
                // Diz por que o OCR não ajudou: sem isso, leitor desligado parece tela ruim.
                Err(motivo) => {
                    let m = format!("{e} ({motivo})");
                    return imagem_com_grade(ap.as_ref(), &m, c)
                        .await?
                        .map_err(|_| ErroFerramenta::falhou(m));
                }
            },
        };
        let aviso = aviso
            .map(|a| format!("Atenção: {a}.\n"))
            .unwrap_or_default();
        let linhas = linhas_da_tela(&tela, filtro.as_deref(), 300);
        let t = if linhas.is_empty() {
            "A tela não tem elementos com texto (talvez esteja carregando).".to_string()
        } else {
            linhas.join("\n")
        };
        let t = format!("{aviso}{t}");
        if filtro.is_none() && grade::cega(&tela) {
            let m = format!("{t}\nA árvore não mostra o conteúdo desta tela.");
            if let Ok(s) = imagem_com_grade(ap.as_ref(), &m, c).await? {
                return Ok(s);
            }
        }
        Ok(Saida::texto(t))
    }
}

/// O texto e a captura com a grade numerada. `Ok(Err)` = não deu para ter a imagem.
async fn imagem_com_grade(
    ap: &dyn Aparelho,
    texto: &str,
    c: &Cancelamento,
) -> Result<Result<Saida, String>, ErroFerramenta> {
    let png = match ap.captura(c).await {
        Ok(p) => p,
        Err(ErroFerramenta::Cancelada) => return Err(ErroFerramenta::Cancelada),
        Err(e) => return Ok(Err(e.to_string())),
    };
    let desenho = tokio::task::spawn_blocking(move || grade::desenhar(&png)).await;
    Ok(desenho
        .map_err(|e| e.to_string())
        .and_then(|r| r)
        .map(|(png, g)| {
            let mut s = Saida::texto(
                format!(
                    "{texto}\nGrade de {}×{}: toque com mobile.tocar {{\"celula\": N}}.",
                    g.colunas, g.linhas
                )
                .trim_start(),
            );
            s.partes.push(parte_png(&png));
            s
        }))
}

fn parte_png(png: &[u8]) -> Parte {
    Parte::Imagem {
        mime: "image/png".into(),
        base64: base64::engine::general_purpose::STANDARD.encode(png),
    }
}

/// A tela lida pela captura quando a árvore não sai: uma linha por texto, com o centro para
/// tocar por coordenada.
/// O valor de um rótulo (53.7): o texto logo abaixo e alinhado à esquerda (o resumo de uma
/// linha das Configurações) ou na mesma altura à direita. O mais perto ganha.
fn valor_junto<'a>(
    rotulo: [i32; 4],
    candidatos: impl Iterator<Item = ([i32; 4], &'a str)>,
) -> Option<&'a str> {
    let [x1, y1, x2, y2] = rotulo;
    let altura = (y2 - y1).max(1);
    let meio = (y1 + y2) / 2;
    candidatos
        .filter_map(|([cx1, cy1, _, cy2], t)| {
            let abaixo = (cx1 - x1).abs() <= 40 && cy1 >= y2 - 5 && cy1 - y2 <= altura * 2;
            // Na mesma linha, mas não em outra coluna longe.
            let ao_lado = cx1 >= x2 && cx1 - x2 <= altura * 8 && cy1 <= meio && meio <= cy2;
            if abaixo {
                Some((cy1 - y2, t))
            } else if ao_lado {
                Some((cx1 - x2, t))
            } else {
                None
            }
        })
        .min_by_key(|(d, _)| *d)
        .map(|(_, t)| t)
}

fn tela_por_ocr(
    erro: &ErroFerramenta,
    linhas: &[localizar::LinhaLida],
    filtro: Option<&str>,
) -> String {
    let lidas: Vec<String> = linhas
        .iter()
        .filter(|l| filtro.is_none_or(|f| normal(&l.texto).contains(f)))
        .take(300)
        .map(|l| {
            let [x1, y1, x2, y2] = l.caixa;
            let mut t = format!("\"{}\" em ({}, {})", l.texto, (x1 + x2) / 2, (y1 + y2) / 2);
            if let Some(f) = filtro {
                let outras = linhas
                    .iter()
                    .filter(|o| !normal(&o.texto).contains(f))
                    .map(|o| (o.caixa, o.texto.as_str()));
                if let Some(v) = valor_junto(l.caixa, outras) {
                    t.push_str(&format!(" → valor: {v:?}"));
                }
            }
            t
        })
        .collect();
    let corpo = if lidas.is_empty() && linhas.is_empty() {
        "(nenhum texto lido)".to_string()
    } else if lidas.is_empty() {
        format!(
            "(nenhum texto lido casa com o filtro; {} textos lidos)",
            linhas.len()
        )
    } else {
        lidas.join("\n")
    };
    format!(
        "A árvore da tela não saiu ({erro}). Texto lido pela captura (OCR); toque por \
         coordenada com mobile.tocar {{x, y}} e role com mobile.deslizar se faltar algo:\n{corpo}"
    )
}

/// O aparelho do pedido: o argumento `aparelho` (serial do adb) ou o padrão do ambiente.
/// `cel:<id>` é o app Zylos no celular (29.F).
///
/// Sem serial no pedido nem no ambiente, o aparelho fica fixo no único ligado (o `adb` não
/// troca de alvo no meio de um fluxo). Para uma ação (`acao`), esse único só vale se for
/// emulador: um celular de verdade precisa vir no argumento `aparelho`, que é o que a
/// aprovação mostrou. Assim o alvo aprovado e o executado são o mesmo (sem corrida entre
/// conferir e agir).
async fn escolher(
    d: &Arc<Dispositivo>,
    a: &Value,
    acao: bool,
    ctx: &Contexto,
) -> Result<Arc<dyn Aparelho>, ErroFerramenta> {
    match a.get("aparelho").and_then(Value::as_str).map(str::trim) {
        None | Some("") if d.serial.is_some() => Ok(d.clone()),
        None | Some("") => {
            let ligados: Vec<String> = d
                .dispositivos(&ctx.cancelar)
                .await?
                .into_iter()
                .filter(|(_, e)| e == "device")
                .map(|(s, _)| s)
                .collect();
            match ligados.as_slice() {
                [s] if acao && aparelho_real(s) => Err(ErroFerramenta::ArgumentosInvalidos(format!(
                    "o aparelho ligado ({s}) é um celular de verdade: diga aparelho: \"{s}\" para a ação passar pela aprovação"
                ))),
                [s] => Ok(Arc::new(Dispositivo {
                    serial: Some(s.clone()),
                    ..(**d).clone()
                })),
                [] => Err(ErroFerramenta::falhou(
                    "nenhum aparelho ligado. Abra um emulador ou ligue o celular (USB ou mobile.parear_wifi).",
                )),
                v => Err(ErroFerramenta::ArgumentosInvalidos(format!(
                    "há {} aparelhos ligados ({}): diga qual em aparelho",
                    v.len(),
                    v.join(", ")
                ))),
            }
        }
        Some(s) if s.starts_with("cel:") => Ok(Arc::new(pelo_app(d, &s[4..], ctx)?)),
        Some(s) if serial_valido(s) => Ok(Arc::new(Dispositivo {
            serial: Some(s.to_string()),
            ..(**d).clone()
        })),
        Some(s) => Err(ErroFerramenta::ArgumentosInvalidos(format!(
            "{s:?} não é um serial do adb (veja mobile.dispositivos)"
        ))),
    }
}

/// O celular ligado pelo app, se for do tenant e a pessoa deixou os bots usarem (29.F1).
fn pelo_app(
    d: &Dispositivo,
    id: &str,
    ctx: &Contexto,
) -> Result<remoto::AparelhoRemoto, ErroFerramenta> {
    let id_valido =
        (1..=64).contains(&id.len()) && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    if !id_valido {
        return Err(ErroFerramenta::ArgumentosInvalidos(format!(
            "cel:{id:?} não é um celular (veja mobile.dispositivos)"
        )));
    }
    let Some(Ponte(celulares)) = &d.celulares else {
        return Err(falha("o app Zylos no celular só funciona pelo gateway"));
    };
    let ligados = celulares.ligados(ctx.tenant.as_deref());
    let Some(cel) = ligados.iter().find(|l| l.id == id) else {
        let nomes: Vec<String> = ligados
            .iter()
            .map(|l| format!("cel:{} ({})", l.id, l.nome))
            .collect();
        return Err(falha(if nomes.is_empty() {
            format!(
                "cel:{id} não está ligado, nem outro celular pelo app. Abra o app Zylos no celular"
            )
        } else {
            format!("cel:{id} não está ligado. Ligados: {}", nomes.join(", "))
        }));
    };
    if !cel.permitido {
        return Err(falha(format!(
            "cel:{id} ({}) não liberou os bots: no PC, em Celular, ligue \"Bots podem usar este celular\"",
            cel.nome
        )));
    }
    Ok(remoto::AparelhoRemoto::novo(
        celulares.clone(),
        ctx.tenant.clone(),
        id.to_string(),
        d.leitor.as_ref().map(|l| l.0.clone()),
    ))
}

/// Serial do adb: `emulator-5554`, `R58M123ABC`, `192.168.0.7:5555`, `adb-XYZ._adb-tls-connect._tcp`.
pub fn serial_valido(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 120
        && !s.starts_with('-')
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_.:".contains(c))
}

/// Ação num celular de verdade pede aprovação; no emulador, vale a regra do bot (29.C3).
/// Sem serial no pedido nem no ambiente, olha o `adb devices`: um só emulador ligado é
/// emulador; qualquer outra coisa (nenhum, vários, erro) conta como celular de verdade.
async fn exigencia_do_alvo(d: &Arc<Dispositivo>, a: &Value, c: &Cancelamento) -> Option<String> {
    let pedido = a
        .get("aparelho")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let serial = match pedido.or_else(|| d.serial.clone()) {
        Some(s) => s,
        None => match d.dispositivos(c).await {
            Ok(v) => {
                let ligados: Vec<_> = v.into_iter().filter(|(_, e)| e == "device").collect();
                match ligados.as_slice() {
                    [(s, _)] => s.clone(),
                    _ => return Some("ação num aparelho que não deu para identificar (pode ser um celular de verdade)".into()),
                }
            }
            Err(_) => return Some(
                "ação num aparelho que não deu para identificar (pode ser um celular de verdade)"
                    .into(),
            ),
        },
    };
    aparelho_real(&serial).then(|| {
        format!(
            "ação num celular de verdade ({serial}, {})",
            if serial.starts_with("cel:") {
                "app"
            } else {
                conexao_de(&serial)
            }
        )
    })
}

/// O centro da célula `n` da grade, com a captura de agora (`tamanho` não gira com a tela).
async fn alvo_da_celula(
    ap: &dyn Aparelho,
    n: &Value,
    a: &Value,
    c: &Cancelamento,
) -> Result<(Alvo, Vec<u8>), ErroFerramenta> {
    if ["texto", "id", "elemento", "x", "y"]
        .iter()
        .any(|k| a.get(k).is_some())
    {
        return Err(ErroFerramenta::ArgumentosInvalidos(
            "diga só a celula, sem outro alvo".into(),
        ));
    }
    let png = ap.captura(c).await?;
    let g = grade::Grade::do_png(&png).map_err(falha)?;
    let ponto = n
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .and_then(|n| g.centro(n))
        .ok_or_else(|| {
            ErroFerramenta::ArgumentosInvalidos(format!("celula vai de 1 a {}", g.total()))
        })?;
    Ok((Alvo::Ponto(ponto.0, ponto.1), png))
}

fn alvo_obrigatorio(a: &Value) -> Result<Alvo, ErroFerramenta> {
    Alvo::de_json(a).ok_or_else(|| {
        ErroFerramenta::ArgumentosInvalidos("diga texto, id, elemento ou x e y".into())
    })
}

/// F61.10: `mobile.explorar`, o robô explorador sem modelo. Onde trava, devolve a tela para
/// o agente decidir o próximo toque.
#[async_trait]
impl Ferramenta for Explorar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn aprovacao_pelo_alvo(&self, a: &Value, c: &Cancelamento) -> Option<String> {
        exigencia_do_alvo(&self.d, a, c).await
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let ap = escolher(&self.d, &a, true, ctx).await?;
        let c = &ctx.cancelar;
        if let Some(p) = a
            .get("pacote")
            .and_then(Value::as_str)
            .filter(|p| !p.is_empty())
        {
            ap.abrir_app(p, c).await?;
            tokio::time::sleep(Duration::from_secs(2)).await;
        }
        let num = |k: &str, padrao: usize, max: u64| {
            a.get(k)
                .and_then(Value::as_u64)
                .map(|n| n.clamp(1, max) as usize)
                .unwrap_or(padrao)
        };
        let op = explorar::Opcoes {
            max_acoes: num("max_acoes", 40, 200),
            max_telas: num("max_telas", 30, 100),
            evitar: a
                .get("evitar")
                .and_then(Value::as_array)
                .map(|v| {
                    v.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default(),
        };
        let m = explorar::explorar(ap.as_ref(), &op, None, c).await?;
        let evitados: Vec<&str> = m
            .telas
            .iter()
            .flat_map(|t| t.evitados.iter().map(String::as_str))
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        let mut t = format!(
            "Explorei {} tela(s) com {} ação(ões) e {} passagem(ns) entre telas.",
            m.telas.len(),
            m.acoes,
            m.passagens.len()
        );
        if !evitados.is_empty() {
            t.push_str(&format!(" Não toquei (perigoso): {}.", evitados.join(", ")));
        }
        t.push(' ');
        t.push_str(match m.fim {
            explorar::Fim::Completo => "Tudo o que era seguro foi tocado.",
            explorar::Fim::LimiteDeAcoes => "Parei no limite de ações.",
            explorar::Fim::LimiteDeTelas => "Parei no limite de telas.",
            explorar::Fim::SaiuDoApp => "Parei porque um toque saiu do app e voltar não trouxe de volta.",
            explorar::Fim::Travou => "Travei nesta tela; escolha o próximo toque com mobile.tocar e rode mobile.explorar de novo:",
        });
        if m.fim == explorar::Fim::Travou {
            t.push('\n');
            t.push_str(&m.tela_travada.join("\n"));
        }
        Ok(Saida::texto(t).com_dados(serde_json::to_value(&m).unwrap_or(Value::Null)))
    }
}

#[async_trait]
impl Ferramenta for Tocar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn aprovacao_pelo_alvo(&self, a: &Value, c: &Cancelamento) -> Option<String> {
        exigencia_do_alvo(&self.d, a, c).await
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let ap = escolher(&self.d, &a, true, ctx).await?;
        let espera = duracao(
            a.get("esperar").and_then(Value::as_f64),
            Duration::from_secs(3),
        );
        let c = &ctx.cancelar;
        let celula = match a.get("celula") {
            Some(n) => Some(alvo_da_celula(ap.as_ref(), n, &a, c).await?),
            None => None,
        };
        let (alvo, png_da_grade) = match celula {
            Some((alvo, png)) => (alvo, Some(png)),
            None => (alvo_obrigatorio(&a)?, None),
        };
        let pela_grade = png_da_grade.is_some();
        let segurar = a.get("segurar").and_then(Value::as_bool).unwrap_or(false);
        let (gesto, outro) = if segurar {
            ("segurar", "tocar")
        } else {
            ("tocar", "segurar")
        };
        let chave = format!("{} {gesto} {}", ap.nome(), alvo.descrever());
        if self.repetido_inutil(&chave) {
            return Err(falha(format!(
                "já tentei {gesto} em {} duas vezes sem a tela mudar; repetir não vai adiantar. \
                 Veja a tela (mobile.tela ou mobile.captura) e tente outro caminho: outro \
                 elemento, {outro}, deslizar, voltar ou o painel rápido.",
                alvo.descrever()
            )));
        }
        let (loc, antes) = ap.localizar_alvo(&alvo, espera, c).await?;
        // Sem árvore que sirva (ou alvo achado pelo OCR), a conferência compara as capturas.
        let png_antes = if pela_grade {
            png_da_grade
        } else if loc.fonte == localizar::Fonte::Ocr || grade::cega(&antes) {
            Some(ap.captura(c).await?)
        } else {
            None
        };
        let (x, y) = loc.ponto;
        if segurar {
            ap.deslizar((x, y), (x, y), SEGURAR_MS, c).await?;
        } else {
            ap.tocar_em(x, y, c).await?;
        }
        let esperar_ver = a.get("esperar_ver").and_then(Alvo::de_json);
        let feito = format!(
            "{} em {} ({x},{y}) pela {}.",
            if segurar { "Segurei" } else { "Toquei" },
            alvo.descrever(),
            if pela_grade {
                "grade"
            } else {
                nome_fonte(loc.fonte)
            }
        );
        let mut dados = json!({"ponto": [x, y], "fonte": loc.fonte, "achado": loc.achado});
        if pela_grade {
            dados["fonte"] = json!("grade");
        }
        let v = verificar_depois(
            ap.as_ref(),
            &antes,
            png_antes.as_deref(),
            esperar_ver.as_ref(),
            c,
        )
        .await;
        // Conferência que falhou não prova toque inútil: conta como se a tela mudasse.
        let mudou = v.as_ref().map_or(true, |v| v.tela_mudou);
        self.lembrar(chave, mudou);
        let mut saida = com_verificacao(feito, dados, v, esperar_ver.as_ref())?;
        if e_confirmacao(&alvo) {
            // 53.12: depois de OK/Salvar costuma vir outro diálogo; mostra a tela de agora
            // para o modelo não dar a tarefa por feita com um diálogo ainda aberto.
            let depois = tela_ou_vazia(ap.as_ref(), c).await?;
            if let Some(Parte::Texto { texto }) = saida.partes.first_mut() {
                texto.push(' ');
                texto.push_str(&depois_da_confirmacao(&depois));
            }
        }
        Ok(saida)
    }
}

#[async_trait]
impl Ferramenta for Digitar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn aprovacao_pelo_alvo(&self, a: &Value, c: &Cancelamento) -> Option<String> {
        exigencia_do_alvo(&self.d, a, c).await
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let ap = escolher(&self.d, &a, true, ctx).await?;
        let texto = a["valor"].as_str().unwrap_or_default();
        let c = &ctx.cancelar;
        let mut dados = json!({});
        let mut png_antes = None;
        let antes = match Alvo::de_json(&a) {
            Some(alvo) => {
                let (loc, tela) = ap.localizar_alvo(&alvo, Duration::from_secs(3), c).await?;
                if loc.fonte == localizar::Fonte::Ocr || tela.is_empty() {
                    png_antes = Some(ap.captura(c).await?);
                }
                dados["fonte"] = json!(loc.fonte);
                ap.tocar_em(loc.ponto.0, loc.ponto.1, c).await?;
                tela
            }
            None => {
                let tela = tela_ou_vazia(ap.as_ref(), c).await?;
                if tela.is_empty() {
                    png_antes = Some(ap.captura(c).await?);
                }
                tela
            }
        };
        if a.get("limpar").and_then(Value::as_bool).unwrap_or(false) {
            ap.limpar_campo(c).await?;
        }
        ap.digitar(texto, c).await?;
        if a.get("enter").and_then(Value::as_bool).unwrap_or(false) {
            ap.tecla("66", c).await?;
        }
        let esperar_ver = a.get("esperar_ver").and_then(Alvo::de_json);
        let v = verificar_depois(
            ap.as_ref(),
            &antes,
            png_antes.as_deref(),
            esperar_ver.as_ref(),
            c,
        )
        .await;
        let feito = format!("Digitei {} caracteres.", texto.chars().count());
        com_verificacao(feito, dados, v, esperar_ver.as_ref())
    }
}

#[async_trait]
impl Ferramenta for Deslizar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn aprovacao_pelo_alvo(&self, a: &Value, c: &Cancelamento) -> Option<String> {
        exigencia_do_alvo(&self.d, a, c).await
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let ap = escolher(&self.d, &a, true, ctx).await?;
        let d = a["direcao"].as_str().unwrap_or("cima");
        let alvo = Alvo::de_json(&a);
        if alvo.is_none() && (a.get("x").is_some() || a.get("y").is_some()) {
            return Err(ErroFerramenta::ArgumentosInvalidos(
                "para começar num ponto, passe x e y juntos".into(),
            ));
        }
        ap.deslizar_para_de(d, alvo.as_ref(), &ctx.cancelar).await?;
        Ok(Saida::texto(match alvo {
            Some(alvo) => format!("Deslizei para {d} a partir de {}.", alvo.descrever()),
            None => format!("Deslizei para {d}."),
        }))
    }
}

#[async_trait]
impl Ferramenta for Tecla {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn aprovacao_pelo_alvo(&self, a: &Value, c: &Cancelamento) -> Option<String> {
        exigencia_do_alvo(&self.d, a, c).await
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let ap = escolher(&self.d, &a, true, ctx).await?;
        let t = a["tecla"].as_str().unwrap_or_default();
        let cod = codigo_tecla(t).ok_or_else(|| {
            ErroFerramenta::ArgumentosInvalidos(format!(
                "tecla {t:?}: use voltar, inicio, enter, apagar, tab, menu, recentes ou KEYCODE_*"
            ))
        })?;
        ap.tecla(&cod, &ctx.cancelar).await?;
        Ok(Saida::texto(format!("Apertei {t}.")))
    }
}

#[async_trait]
impl Ferramenta for Abrir {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn aprovacao_pelo_alvo(&self, a: &Value, c: &Cancelamento) -> Option<String> {
        exigencia_do_alvo(&self.d, a, c).await
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let ap = escolher(&self.d, &a, true, ctx).await?;
        let c = &ctx.cancelar;
        if let Some(u) = a.get("url").and_then(Value::as_str) {
            ap.abrir_url(u, c).await?;
            return Ok(Saida::texto(format!("Abri {u}.")));
        }
        let app = a.get("app").and_then(Value::as_str).ok_or_else(|| {
            ErroFerramenta::ArgumentosInvalidos("diga app (pacote) ou url".into())
        })?;
        if a.get("limpar").and_then(Value::as_bool).unwrap_or(false) {
            ap.limpar_app(app, c).await?;
        } else if a.get("reiniciar").and_then(Value::as_bool).unwrap_or(false) {
            ap.parar_app(app, c).await?;
        }
        ap.abrir_app(app, c).await?;
        Ok(Saida::texto(format!("Abri {app}.")))
    }
}

#[async_trait]
impl Ferramenta for Captura {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let ap = escolher(&self.d, &a, false, ctx).await?;
        if a.get("grade").and_then(Value::as_bool) == Some(true) {
            return imagem_com_grade(ap.as_ref(), "", &ctx.cancelar)
                .await?
                .map_err(falha);
        }
        let png = ap.captura(&ctx.cancelar).await?;
        Ok(Saida {
            partes: vec![parte_png(&png)],
            dados: None,
            completa: None,
        })
    }
}

#[async_trait]
impl Ferramenta for RodarFluxo {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn aprovacao_pelo_alvo(&self, a: &Value, c: &Cancelamento) -> Option<String> {
        exigencia_do_alvo(&self.d, a, c).await
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let ap = escolher(&self.d, &a, true, ctx).await?;
        let texto_de = |k: &str| a.get(k).and_then(Value::as_str);
        let (fluxo, base) = match (texto_de("fluxo"), texto_de("caminho"), a.get("passos")) {
            (Some(t), None, None) => (Fluxo::de_yaml(t), None),
            (None, Some(c), None) => {
                let p = resolver(&raiz(ctx)?, c)?;
                let t = std::fs::read_to_string(&p)
                    .map_err(|e| ErroFerramenta::falhou(format!("não li {c}: {e}")))?;
                (Fluxo::de_yaml(&t), p.parent().map(Path::to_path_buf))
            }
            (None, None, Some(passos)) => (Fluxo::de_valor(passos), None),
            _ => (
                Err("diga um só de: fluxo (YAML), caminho do arquivo ou passos".into()),
                None,
            ),
        };
        let mut fluxo = fluxo.map_err(ErroFerramenta::ArgumentosInvalidos)?;
        fluxo.pasta = base.clone();
        let saida = match base {
            Some(b) => Some(b.join("capturas")),
            None => raiz(ctx).ok().map(|r| r.join("capturas")),
        };
        let rel = saida.as_deref().map(|s| {
            raiz(ctx)
                .ok()
                .and_then(|r| {
                    s.strip_prefix(r)
                        .ok()
                        .map(|p| p.to_string_lossy().replace('\\', "/"))
                })
                .unwrap_or_else(|| "capturas".into())
        });
        let mut r = rodar_fluxo(ap.as_ref(), &fluxo, saida.as_deref(), &ctx.cancelar).await;
        if let Some(rel) = rel {
            r.capturas = r.capturas.iter().map(|c| format!("{rel}/{c}")).collect();
        }
        // A tela em que parou, no fim do texto: o modelo não gasta outra chamada
        // olhando. Sem árvore, segue sem a tela (o relatório já diz o motivo).
        let mut texto = r.texto();
        if let Ok((tela, _)) = ap.retrato(&ctx.cancelar).await {
            let linhas = linhas_da_tela(&tela, None, 60);
            if !linhas.is_empty() {
                texto.push_str("\n\nTela onde parou:\n");
                texto.push_str(&linhas.join("\n"));
            }
        }
        Ok(Saida::texto(texto).com_dados(json!(r)))
    }
}

#[async_trait]
impl Ferramenta for ParearWifi {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let endereco = a["endereco"].as_str().unwrap_or_default();
        let serial = self
            .d
            .parear_wifi(
                endereco,
                a.get("endereco_pareamento").and_then(Value::as_str),
                a.get("codigo").and_then(Value::as_str),
                &ctx.cancelar,
            )
            .await?;
        Ok(Saida::texto(format!(
            "Conectado a {serial} por Wi-Fi. Use aparelho: \"{serial}\" nas ferramentas mobile.*; cada ação pede aprovação."
        ))
        .com_dados(json!({"serial": serial, "conexao": "wifi", "real": true})))
    }
}

/// As ferramentas `mobile.*`, todas sobre o mesmo aparelho.
pub fn ferramentas(d: Dispositivo) -> Vec<Arc<dyn Ferramenta>> {
    let d = Arc::new(d);
    let p = |nome: &str, desc: &str, mut esq: Value, ef: Efeito| {
        if nome != "mobile.dispositivos" && nome != "mobile.parear_wifi" {
            if let Some(props) = esq.get_mut("properties").and_then(Value::as_object_mut) {
                props.insert(
                    "aparelho".into(),
                    json!({"type": "string", "maxLength": 120, "description": "serial do adb ou cel:<id>, de mobile.dispositivos; sem ele, o aparelho padrão"}),
                );
            }
        }
        // SEGURANCA S6: o que a tela mostra foi escrito por outros (mensagens, páginas).
        Perfil::novo(nome, desc, esq, ef)
            .com_conteudo_externo()
            .com_tempo_limite(Duration::from_secs(60))
    };
    let vazio = json!({"type": "object", "properties": {}, "additionalProperties": false});
    vec![
        Arc::new(Dispositivos {
            perfil: p("mobile.dispositivos", "Lista os Android ligados (emulador ou USB).", vazio.clone(), Efeito::Leitura),
            d: d.clone(),
        }),
        Arc::new(Tela {
            perfil: p(
                "mobile.tela",
                "Mostra a tela do celular: cada elemento com número, tipo, texto, id e centro. Use antes de tocar.",
                json!({"type": "object", "properties": {"contendo": {"type": "string", "maxLength": 200, "description": "só os elementos com este texto"}}, "additionalProperties": false}),
                Efeito::Leitura,
            ),
            d: d.clone(),
        }),
        Arc::new(Tocar {
            perfil: p(
                "mobile.tocar",
                "Toca num elemento pelo texto, id, número (de mobile.tela), em x e y ou numa célula da grade. Com segurar: true é o toque longo, que seleciona itens de uma lista ou abre o menu deles.",
                esquema(json!({
                    "celula": {"type": "integer", "minimum": 1, "description": "número da célula na imagem com grade (sozinho, sem outro alvo)"},
                    "esperar": {"type": "number", "minimum": 0, "maximum": 60, "description": "segundos esperando o elemento aparecer (padrão 3)"},
                    "esperar_ver": {"description": "o que deve aparecer depois da ação; a verificação diz se apareceu (texto, ou {texto|id|elemento})", "type": ["string", "object"]},
                    "segurar": {"type": "boolean", "description": "segura o dedo parado no alvo (toque longo) em vez de tocar"}
                }), &[]),
                Efeito::EscritaLocal,
            ),
            d: d.clone(),
            toques: Default::default(),
        }),
        Arc::new(Digitar {
            perfil: p(
                "mobile.digitar",
                "Digita no campo em foco, ou toca antes no campo indicado (texto, id, elemento). Só ASCII. Para trocar o que já está escrito, use limpar: true.",
                esquema(json!({
                    "valor": {"type": "string", "maxLength": 2000, "description": "o que digitar"},
                    "enter": {"type": "boolean", "description": "aperta enter no fim"},
                    "limpar": {"type": "boolean", "description": "apaga o que já está no campo antes de digitar"},
                    "esperar_ver": {"description": "o que deve aparecer depois da ação; a verificação diz se apareceu (texto, ou {texto|id|elemento})", "type": ["string", "object"]}
                }), &["valor"]),
                Efeito::EscritaLocal,
            )
            // O texto vai para um app do aparelho, que pode mandá-lo adiante.
            .com_envio_para_fora(true),
            d: d.clone(),
        }),
        Arc::new(Deslizar {
            perfil: p(
                "mobile.deslizar",
                "Desliza o dedo: cima (a lista desce), baixo, esquerda ou direita. Com texto, id, elemento ou x e y, começa ali: use para rolar uma fileira ou lista que não está no meio da tela. painel_rapido abre o painel de cima (Wi-Fi, rotação, lanterna, Não perturbe).",
                esquema(json!({
                    "direcao": {"type": "string", "enum": ["cima", "baixo", "esquerda", "direita", "painel_rapido"]}
                }), &["direcao"]),
                Efeito::EscritaLocal,
            ),
            d: d.clone(),
        }),
        Arc::new(Tecla {
            perfil: p(
                "mobile.tecla",
                "Aperta uma tecla do sistema: voltar, inicio, enter, apagar, tab, menu, recentes ou KEYCODE_*.",
                json!({"type": "object", "properties": {"tecla": {"type": "string", "maxLength": 40}}, "required": ["tecla"], "additionalProperties": false}),
                Efeito::EscritaLocal,
            ),
            d: d.clone(),
        }),
        Arc::new(Abrir {
            perfil: p(
                "mobile.abrir",
                "Abre um app pelo pacote (com.exemplo.app) ou uma URL / deep link.",
                json!({"type": "object", "properties": {
                    "app": {"type": "string", "maxLength": 200},
                    "url": {"type": "string", "maxLength": 2000},
                    "reiniciar": {"type": "boolean", "description": "fecha o app antes"},
                    "limpar": {"type": "boolean", "description": "apaga os dados do app antes"}
                }, "additionalProperties": false}),
                Efeito::EscritaLocal,
            ),
            d: d.clone(),
        }),
        Arc::new(Captura {
            perfil: p(
                "mobile.captura",
                "Tira uma foto da tela do celular. Com grade: true, ela vem dividida em células numeradas para tocar com mobile.tocar {celula}.",
                json!({"type": "object", "properties": {"grade": {"type": "boolean", "description": "desenha as células numeradas"}}, "additionalProperties": false}),
                Efeito::Leitura,
            ),
            d: d.clone(),
        }),
        Arc::new(RodarFluxo {
            perfil: p(
  "mobile.fluxo",
   "Junta passos previsíveis (abrir, tocar, digitar, voltar) numa chamada só, sem o modelo no meio: roda sem pensar entre os passos, para no primeiro erro e mostra a tela onde parou. Use para o que já sabe o caminho; para o que depende do que aparece, use mobile.tela e mobile.tocar.",
 json!({"type": "object", "properties": {
 "fluxo": {"type": "string", "maxLength": 50000, "description": "o YAML do fluxo"},
 "caminho": {"type": "string", "maxLength": 500, "description": "ou o arquivo do fluxo no espaço de trabalho"},
  "passos": {"type": "array", "minItems": 1, "maxItems": 30, "items": {"type": "object"}, "description": "ou a lista de passos, um objeto por passo, com as mesmas chaves do YAML (ex.: {\"tocar\": \"Entrar\"})"}
 }, "additionalProperties": false}),
                Efeito::EscritaLocal,
            )
            .com_envio_para_fora(true)
            .com_tempo_limite(Duration::from_secs(600)),
            d: d.clone(),
        }),
        Arc::new(Explorar {
            perfil: p(
                "mobile.explorar",
                "Robô explorador sem modelo: percorre o app tocando em cada botão ainda não tocado e voltando, sem tocar no que parece perigoso (apagar, pagar, comprar, sair, enviar, ligar) nem em campos de texto. Devolve o mapa das telas; onde travar, mostra a tela para você decidir.",
                json!({"type": "object", "properties": {
                    "pacote": {"type": "string", "maxLength": 200, "description": "abre este app antes (ex.: com.exemplo.app)"},
                    "max_acoes": {"type": "integer", "minimum": 1, "maximum": 200, "description": "toques e voltas no total (padrão 40)"},
                    "max_telas": {"type": "integer", "minimum": 1, "maximum": 100, "description": "telas diferentes (padrão 30)"},
                    "evitar": {"type": "array", "maxItems": 50, "items": {"type": "string", "maxLength": 60}, "description": "palavras a não tocar, além das perigosas de sempre"}
                }, "additionalProperties": false}),
                Efeito::EscritaLocal,
            )
            .com_tempo_limite(Duration::from_secs(600)),
            d: d.clone(),
        }),
        Arc::new(ParearWifi {
            perfil: p(
                "mobile.parear_wifi",
                "Liga um celular de verdade por Wi-Fi (depuração por Wi-Fi do Android 11+): pareia com o código de 6 dígitos e conecta. Só rede local.",
                json!({"type": "object", "properties": {
                    "endereco": {"type": "string", "maxLength": 60, "description": "ip:porta da tela Depuração por Wi-Fi"},
                    "endereco_pareamento": {"type": "string", "maxLength": 60, "description": "ip:porta de Parear com código (só na primeira vez)"},
                    "codigo": {"type": "string", "pattern": "^[0-9]{6}$", "description": "o código de 6 dígitos"}
                }, "required": ["endereco"], "additionalProperties": false}),
                Efeito::EscritaExterna,
            )
            .com_campos_sensiveis(&["codigo"]),
            d,
        }),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tela_vai_como_conteudo_externo() {
        for f in ferramentas(Dispositivo::novo("adb")) {
            let p = f.perfil();
            assert!(p.capacidades.conteudo_externo, "{}", p.nome);
        }
    }

    /// Aparelho falso que devolve uma tela por leitura e repete a última.
    struct Sequencia(std::sync::Mutex<Vec<Vec<Elemento>>>);

    #[async_trait]
    impl Aparelho for Sequencia {
        fn nome(&self) -> String {
            "falso".into()
        }
        fn intervalo(&self) -> Duration {
            Duration::from_millis(1)
        }
        async fn tela(&self, _: &Cancelamento) -> Result<Vec<Elemento>, ErroFerramenta> {
            let mut t = self.0.lock().unwrap();
            Ok(if t.len() > 1 {
                t.remove(0)
            } else {
                t[0].clone()
            })
        }
        async fn tocar_em(&self, _: i32, _: i32, _: &Cancelamento) -> Result<(), ErroFerramenta> {
            Ok(())
        }
        async fn digitar(&self, _: &str, _: &Cancelamento) -> Result<(), ErroFerramenta> {
            Ok(())
        }
        async fn tecla(&self, _: &str, _: &Cancelamento) -> Result<(), ErroFerramenta> {
            Ok(())
        }
        async fn deslizar(
            &self,
            _: (i32, i32),
            _: (i32, i32),
            _: u32,
            _: &Cancelamento,
        ) -> Result<(), ErroFerramenta> {
            Ok(())
        }
        async fn tamanho(&self, _: &Cancelamento) -> Result<(i32, i32), ErroFerramenta> {
            Ok((1080, 1920))
        }
        async fn abrir_app(&self, _: &str, _: &Cancelamento) -> Result<(), ErroFerramenta> {
            Ok(())
        }
        async fn abrir_url(&self, _: &str, _: &Cancelamento) -> Result<(), ErroFerramenta> {
            Ok(())
        }
        async fn parar_app(&self, _: &str, _: &Cancelamento) -> Result<(), ErroFerramenta> {
            Ok(())
        }
        async fn limpar_app(&self, _: &str, _: &Cancelamento) -> Result<(), ErroFerramenta> {
            Ok(())
        }
        async fn captura(&self, _: &Cancelamento) -> Result<Vec<u8>, ErroFerramenta> {
            Ok(Vec::new())
        }
    }

    fn botao_ok_em(y: i32) -> Vec<Elemento> {
        ler_tela(&format!(
            r#"<hierarchy><node text="OK" class="android.widget.Button" clickable="true" bounds="[400,{y}][680,{}]" /></hierarchy>"#,
            y + 100
        ))
    }

    #[test]
    fn valor_vem_abaixo_ou_ao_lado_do_rotulo() {
        let rotulo = [48, 600, 500, 650];
        let outros = [
            ([48, 655, 200, 700], "14"),
            ([48, 760, 400, 810], "Build number"),
            ([600, 1200, 700, 1250], "longe"),
        ];
        assert_eq!(
            valor_junto(rotulo, outros.iter().map(|(c, t)| (*c, *t))),
            Some("14")
        );
        let ao_lado = [([800, 610, 1000, 640], "Ligado")];
        assert_eq!(
            valor_junto(rotulo, ao_lado.iter().map(|(c, t)| (*c, *t))),
            Some("Ligado")
        );
        let nada = [([600, 1200, 700, 1250], "longe")];
        assert_eq!(
            valor_junto(rotulo, nada.iter().map(|(c, t)| (*c, *t))),
            None
        );
        // Pela captura: a versão sai junto do rótulo, sem o modelo ler a imagem.
        let linha = |t: &str, c: [i32; 4]| localizar::LinhaLida {
            texto: t.into(),
            caixa: c,
            palavras: vec![],
        };
        let lidas = [
            linha("Android version", rotulo),
            linha("14", [48, 655, 200, 700]),
        ];
        let t = tela_por_ocr(&falha("x"), &lidas, Some("android version"));
        assert!(
            t.contains("\"Android version\" em (274, 625) → valor: \"14\""),
            "{t}"
        );
    }

    #[tokio::test]
    async fn toque_espera_a_tela_assentar_e_usa_o_ponto_final() {
        // O diálogo sobe na tela: o OK passa por 1500 e 1200 e para em 900.
        let ap = Sequencia(std::sync::Mutex::new(vec![
            botao_ok_em(1500),
            botao_ok_em(1200),
            botao_ok_em(900),
        ]));
        let c = Cancelamento::new();
        let (loc, _) = ap
            .localizar_alvo(&Alvo::Texto("OK".into()), Duration::from_secs(1), &c)
            .await
            .unwrap();
        assert_eq!(
            loc.ponto,
            (540, 950),
            "ponto da tela parada, não da primeira leitura"
        );
    }

    const XML: &str = r#"<?xml version='1.0' encoding='UTF-8' standalone='yes' ?><hierarchy rotation="0"><node index="0" text="" resource-id="" class="android.widget.FrameLayout" package="app" content-desc="" clickable="false" enabled="true" bounds="[0,0][1080,1920]"><node index="0" text="E-mail" resource-id="app:id/email" class="android.widget.EditText" clickable="true" enabled="true" bounds="[100,400][980,500]" /><node index="1" text="Entrar" resource-id="app:id/entrar" class="android.widget.Button" clickable="true" enabled="true" bounds="[400,1000][680,1100]" /><node index="2" text="Entrar com Google" resource-id="" class="android.widget.TextView" clickable="false" bounds="[300,1200][780,1260]" /><node index="3" text="" content-desc="Menu &amp; opções" class="android.widget.ImageButton" clickable="true" bounds="[0,0][100,100]" /><node index="4" text="oculto" class="android.widget.TextView" bounds="[0,0][0,0]" /></node></hierarchy>"#;

    #[test]
    fn le_a_arvore_e_acha_pelo_texto_id_e_descricao() {
        let t = ler_tela(XML);
        assert_eq!(t.len(), 6);
        let e = achar(&t, &Alvo::Texto("entrar".into())).unwrap();
        assert_eq!(e.id, "app:id/entrar", "igual ganha de contém");
        assert_eq!(e.centro(), (540, 1050));
        assert_eq!(
            achar(&t, &Alvo::Texto("google".into())).unwrap().texto,
            "Entrar com Google"
        );
        assert_eq!(
            achar(&t, &Alvo::Texto("Menu & opções".into()))
                .unwrap()
                .numero,
            4
        );
        assert_eq!(achar(&t, &Alvo::Id("email".into())).unwrap().numero, 1);
        assert!(
            achar(&t, &Alvo::Texto("oculto".into())).is_none(),
            "sem tamanho não conta"
        );
        assert!(achar(&t, &Alvo::Texto("sair".into())).is_none());
        let l = t[2].linha();
        assert_eq!(l, "[2] Button \"Entrar\" id=entrar (540,1050) clicável");
        assert!(!t[0].relevante());
    }

    #[test]
    fn escapa_o_texto_para_o_shell_do_aparelho() {
        assert_eq!(escapar_texto("ana silva"), "ana%ssilva");
        assert_eq!(escapar_texto("a&b;c$(x)'"), "a\\&b\\;c\\$\\(x\\)\\'");
        assert_eq!(codigo_tecla("Voltar").as_deref(), Some("4"));
        assert_eq!(
            codigo_tecla("keycode_dpad_up").as_deref(),
            Some("KEYCODE_DPAD_UP")
        );
        assert_eq!(codigo_tecla("66").as_deref(), Some("66"));
        assert!(codigo_tecla("rm -rf").is_none());
        assert!(pacote_valido("com.exemplo.app"));
        assert!(!pacote_valido("com.x; reboot"));
    }

    #[test]
    fn le_o_fluxo_e_aponta_o_passo_errado() {
        let f = Fluxo::de_yaml(
            "nome: login\napp: com.exemplo.app\npassos:\n  - limpar\n  - abrir\n  - digitar: {em: E-mail, texto: ana@exemplo.com}\n  - tocar: Entrar\n  - esperar: {texto: Bem-vindo, segundos: 3}\n  - nao_ver: Erro\n  - tecla: voltar\n  - deslizar_ate: {texto: Sair, vezes: 3}\n  - captura: final\n",
        )
        .unwrap();
        assert_eq!(f.app.as_deref(), Some("com.exemplo.app"));
        assert_eq!(f.passos.len(), 9);
        assert_eq!(f.passos[0], Passo::Limpar(None));
        assert_eq!(
            f.passos[2],
            Passo::Digitar {
                texto: "ana@exemplo.com".into(),
                em: Some(Alvo::Texto("E-mail".into())),
                limpar: false,
                enter: false,
            }
        );
        assert_eq!(
            f.passos[4],
            Passo::Esperar {
                alvo: Alvo::Texto("Bem-vindo".into()),
                segundos: Some(3.0)
            }
        );
        let lista = Fluxo::de_yaml("- tocar: {x: 10, y: 20}\n").unwrap();
        assert_eq!(lista.passos[0], Passo::Tocar(Alvo::Ponto(10, 20)));
        let e = Fluxo::de_yaml("passos:\n  - tocar: OK\n  - voar: alto\n").unwrap_err();
        assert!(e.contains("passo 2") && e.contains("voar"), "{e}");
        assert!(Fluxo::de_yaml("passos:\n  - tecla: rm\n")
            .unwrap_err()
            .contains("passo 1"));
        assert!(Fluxo::de_yaml("app: 'x; y'\npassos: [abrir]\n").is_err());
    }
}
