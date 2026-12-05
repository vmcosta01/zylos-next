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

use crate::arquivos::{raiz, resolver};
use crate::{Cancelamento, Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};
use zylos_pensar::conversa::Parte;

pub mod gravar;
pub mod relatorio;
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
        };
        for a in atr.captures_iter(&c[1]) {
            let v = des_entidades(&a[2]);
            match &a[1] {
                "text" => e.texto = v.trim().to_string(),
                "resource-id" => e.id = v,
                "content-desc" => e.descricao = v.trim().to_string(),
                "class" => e.classe = v,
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
}

impl Default for Dispositivo {
    fn default() -> Self {
        Dispositivo {
            adb: PathBuf::from("adb"),
            serial: None,
            limite: Duration::from_secs(30),
            intervalo: Duration::from_millis(400),
            ocr: None,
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
        let mut d = Dispositivo::default();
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
        d
    }

    /// Lê o texto da tela pela imagem (OCR), para apps sem árvore de acessibilidade.
    pub async fn texto_da_imagem(&self, c: &Cancelamento) -> Result<String, ErroFerramenta> {
        let ocr = self.ocr.as_ref().ok_or_else(|| {
            falha("ver_na_imagem precisa do leitor de imagem: aponte ZYLOS_VLM_OCR_URL")
        })?;
        let png = self.captura(c).await?;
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
        let o = self.rodar(&v, c).await?;
        Ok(String::from_utf8_lossy(&o).into_owned())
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

    /// A tela atual.
    pub async fn tela(&self, c: &Cancelamento) -> Result<Vec<Elemento>, ErroFerramenta> {
        let o = self
            .rodar(&["exec-out", "uiautomator", "dump", "/dev/tty"], c)
            .await
            .unwrap_or_default();
        let mut xml = String::from_utf8_lossy(&o).into_owned();
        if !xml.contains("<hierarchy") {
            // Alguns aparelhos não escrevem no terminal: passa por um arquivo.
            self.shell(&["uiautomator", "dump", "/sdcard/zylos-tela.xml"], c)
                .await?;
            let o = self
                .rodar(&["exec-out", "cat", "/sdcard/zylos-tela.xml"], c)
                .await?;
            xml = String::from_utf8_lossy(&o).into_owned();
        }
        if !xml.contains("<hierarchy") {
            return Err(falha(
                "o uiautomator não devolveu a tela (o aparelho está destravado?)",
            ));
        }
        Ok(ler_tela(&xml))
    }

    pub async fn tocar_em(&self, x: i32, y: i32, c: &Cancelamento) -> Result<(), ErroFerramenta> {
        self.shell(&["input", "tap", &x.to_string(), &y.to_string()], c)
            .await
            .map(|_| ())
    }

    pub async fn digitar(&self, texto: &str, c: &Cancelamento) -> Result<(), ErroFerramenta> {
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

    pub async fn tecla(&self, codigo: &str, c: &Cancelamento) -> Result<(), ErroFerramenta> {
        self.shell(&["input", "keyevent", codigo], c)
            .await
            .map(|_| ())
    }

    pub async fn deslizar(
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
    pub async fn tamanho(&self, c: &Cancelamento) -> Result<(i32, i32), ErroFerramenta> {
        let o = self.shell(&["wm", "size"], c).await?;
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

    /// Desliza numa direção: `cima` leva o dedo para cima (a lista desce).
    pub async fn deslizar_para(
        &self,
        direcao: &str,
        c: &Cancelamento,
    ) -> Result<(), ErroFerramenta> {
        let (w, h) = self.tamanho(c).await?;
        let (cx, cy) = (w / 2, h / 2);
        let (de, para) = match normal(direcao).as_str() {
            "cima" | "up" => ((cx, h * 7 / 10), (cx, h * 3 / 10)),
            "baixo" | "down" => ((cx, h * 3 / 10), (cx, h * 7 / 10)),
            "esquerda" | "left" => ((w * 8 / 10, cy), (w * 2 / 10, cy)),
            "direita" | "right" => ((w * 2 / 10, cy), (w * 8 / 10, cy)),
            d => {
                return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                    "direção {d:?}: use cima, baixo, esquerda ou direita"
                )))
            }
        };
        self.deslizar(de, para, 300, c).await
    }

    pub async fn abrir_app(&self, pacote: &str, c: &Cancelamento) -> Result<(), ErroFerramenta> {
        if !pacote_valido(pacote) {
            return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                "{pacote:?} não é um nome de pacote"
            )));
        }
        self.shell(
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
        .map(|_| ())
    }

    pub async fn abrir_url(&self, url: &str, c: &Cancelamento) -> Result<(), ErroFerramenta> {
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

    pub async fn parar_app(&self, pacote: &str, c: &Cancelamento) -> Result<(), ErroFerramenta> {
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
    pub async fn limpar_app(&self, pacote: &str, c: &Cancelamento) -> Result<(), ErroFerramenta> {
        if !pacote_valido(pacote) {
            return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                "{pacote:?} não é um nome de pacote"
            )));
        }
        self.shell(&["pm", "clear", pacote], c).await.map(|_| ())
    }

    /// A tela em PNG.
    pub async fn captura(&self, c: &Cancelamento) -> Result<Vec<u8>, ErroFerramenta> {
        let png = self.rodar(&["exec-out", "screencap", "-p"], c).await?;
        if !png.starts_with(b"\x89PNG") {
            return Err(falha("o screencap não devolveu um PNG"));
        }
        Ok(png)
    }

    /// Resolve o alvo em coordenadas, esperando o elemento aparecer.
    pub async fn ponto_de(
        &self,
        alvo: &Alvo,
        espera: Duration,
        c: &Cancelamento,
    ) -> Result<(i32, i32), ErroFerramenta> {
        if let Alvo::Ponto(x, y) = alvo {
            return Ok((*x, *y));
        }
        let tela = self.esperar(alvo, espera, c).await?;
        let e = achar(&tela, alvo).expect("esperar só volta quando acha");
        Ok(e.centro())
    }

    /// Espera o alvo aparecer na tela e devolve a tela onde apareceu.
    pub async fn esperar(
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
                _ = tokio::time::sleep(self.intervalo) => {}
                _ = c.cancelled() => return Err(ErroFerramenta::Cancelada),
            }
        }
    }

    /// Espera o alvo sumir.
    pub async fn esperar_sumir(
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
                _ = tokio::time::sleep(self.intervalo) => {}
                _ = c.cancelled() => return Err(ErroFerramenta::Cancelada),
            }
        }
    }
}

/// Os textos visíveis, curtos, para a mensagem de erro.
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
            Passo::Digitar { texto, em } => match em {
                Some(a) => format!("digitar {texto:?} em {}", a.descrever()),
                None => format!("digitar {texto:?}"),
            },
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
            },
            Value::Object(m) => {
                let texto = m
                    .get("texto")
                    .and_then(Value::as_str)
                    .ok_or_else(|| format!("passo {n} (digitar): falta `texto`"))?
                    .to_string();
                let em = m.get("em").map(|e| alvo_de(e, n, chave)).transpose()?;
                Passo::Digitar { texto, em }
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
        let v = yaml_para_json(v);
        let (nome, app, passos) = match &v {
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
    d: &Dispositivo,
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
    d: &Dispositivo,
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
            _ = tokio::time::sleep(d.intervalo) => {}
            _ = c.cancelled() => return Err(ErroFerramenta::Cancelada),
        }
    }
}

async fn parecido_com(
    d: &Dispositivo,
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
    d: &Dispositivo,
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
        Passo::Digitar { texto, em } => {
            if let Some(alvo) = em {
                let (x, y) = d.ponto_de(alvo, ESPERA_PADRAO, c).await?;
                d.tocar_em(x, y, c).await?;
            }
            d.digitar(texto, c).await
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
                tokio::time::sleep(d.intervalo).await;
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
    d: &Dispositivo,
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
            Err(e) => (None, Some(e.to_string())),
        };
        let passou = erro.is_none();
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
ferramenta!(Tocar);
ferramenta!(Digitar);
ferramenta!(Deslizar);
ferramenta!(Tecla);
ferramenta!(Abrir);
ferramenta!(Captura);
ferramenta!(RodarFluxo);

#[async_trait]
impl Ferramenta for Dispositivos {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, _a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let v = self.d.dispositivos(&ctx.cancelar).await?;
        if v.is_empty() {
            return Ok(Saida::texto(
                "Nenhum aparelho ligado. Abra um emulador ou ligue o celular com depuração USB.",
            ));
        }
        let t = v
            .iter()
            .map(|(s, e)| format!("{s} ({e})"))
            .collect::<Vec<_>>()
            .join("\n");
        Ok(Saida::texto(t).com_dados(json!(v
            .iter()
            .map(|(s, e)| json!({"serial": s, "estado": e}))
            .collect::<Vec<_>>())))
    }
}

#[async_trait]
impl Ferramenta for Tela {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let tela = self.d.tela(&ctx.cancelar).await?;
        let filtro = a
            .get("contendo")
            .and_then(Value::as_str)
            .map(normal)
            .filter(|s| !s.is_empty());
        let linhas: Vec<String> = tela
            .iter()
            .filter(|e| e.relevante())
            .filter(|e| match &filtro {
                Some(f) => {
                    normal(&e.texto).contains(f.as_str())
                        || normal(&e.descricao).contains(f.as_str())
                        || normal(&e.id).contains(f.as_str())
                }
                None => true,
            })
            .take(300)
            .map(Elemento::linha)
            .collect();
        let t = if linhas.is_empty() {
            "A tela não tem elementos com texto (talvez esteja carregando).".to_string()
        } else {
            linhas.join("\n")
        };
        Ok(Saida::texto(t))
    }
}

fn alvo_obrigatorio(a: &Value) -> Result<Alvo, ErroFerramenta> {
    Alvo::de_json(a).ok_or_else(|| {
        ErroFerramenta::ArgumentosInvalidos("diga texto, id, elemento ou x e y".into())
    })
}

#[async_trait]
impl Ferramenta for Tocar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let alvo = alvo_obrigatorio(&a)?;
        let espera = duracao(
            a.get("esperar").and_then(Value::as_f64),
            Duration::from_secs(3),
        );
        let (x, y) = self.d.ponto_de(&alvo, espera, &ctx.cancelar).await?;
        self.d.tocar_em(x, y, &ctx.cancelar).await?;
        Ok(Saida::texto(format!(
            "Toquei em {} ({x},{y}).",
            alvo.descrever()
        )))
    }
}

#[async_trait]
impl Ferramenta for Digitar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let texto = a["valor"].as_str().unwrap_or_default();
        if let Some(alvo) = Alvo::de_json(&a) {
            let (x, y) = self
                .d
                .ponto_de(&alvo, Duration::from_secs(3), &ctx.cancelar)
                .await?;
            self.d.tocar_em(x, y, &ctx.cancelar).await?;
        }
        self.d.digitar(texto, &ctx.cancelar).await?;
        if a.get("enter").and_then(Value::as_bool).unwrap_or(false) {
            self.d.tecla("66", &ctx.cancelar).await?;
        }
        Ok(Saida::texto(format!(
            "Digitei {} caracteres.",
            texto.chars().count()
        )))
    }
}

#[async_trait]
impl Ferramenta for Deslizar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let d = a["direcao"].as_str().unwrap_or("cima");
        self.d.deslizar_para(d, &ctx.cancelar).await?;
        Ok(Saida::texto(format!("Deslizei para {d}.")))
    }
}

#[async_trait]
impl Ferramenta for Tecla {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let t = a["tecla"].as_str().unwrap_or_default();
        let cod = codigo_tecla(t).ok_or_else(|| {
            ErroFerramenta::ArgumentosInvalidos(format!(
                "tecla {t:?}: use voltar, inicio, enter, apagar, tab, menu, recentes ou KEYCODE_*"
            ))
        })?;
        self.d.tecla(&cod, &ctx.cancelar).await?;
        Ok(Saida::texto(format!("Apertei {t}.")))
    }
}

#[async_trait]
impl Ferramenta for Abrir {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let c = &ctx.cancelar;
        if let Some(u) = a.get("url").and_then(Value::as_str) {
            self.d.abrir_url(u, c).await?;
            return Ok(Saida::texto(format!("Abri {u}.")));
        }
        let app = a.get("app").and_then(Value::as_str).ok_or_else(|| {
            ErroFerramenta::ArgumentosInvalidos("diga app (pacote) ou url".into())
        })?;
        if a.get("limpar").and_then(Value::as_bool).unwrap_or(false) {
            self.d.limpar_app(app, c).await?;
        } else if a.get("reiniciar").and_then(Value::as_bool).unwrap_or(false) {
            self.d.parar_app(app, c).await?;
        }
        self.d.abrir_app(app, c).await?;
        Ok(Saida::texto(format!("Abri {app}.")))
    }
}

#[async_trait]
impl Ferramenta for Captura {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, _a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let png = self.d.captura(&ctx.cancelar).await?;
        Ok(Saida {
            partes: vec![Parte::Imagem {
                mime: "image/png".into(),
                base64: base64::engine::general_purpose::STANDARD.encode(png),
            }],
            dados: None,
        })
    }
}

#[async_trait]
impl Ferramenta for RodarFluxo {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let (texto, base) = match (
            a.get("fluxo").and_then(Value::as_str),
            a.get("caminho").and_then(Value::as_str),
        ) {
            (Some(t), _) => (t.to_string(), None),
            (None, Some(c)) => {
                let r = raiz(ctx)?;
                let p = resolver(&r, c)?;
                let t = std::fs::read_to_string(&p)
                    .map_err(|e| ErroFerramenta::falhou(format!("não li {c}: {e}")))?;
                (t, p.parent().map(Path::to_path_buf))
            }
            _ => {
                return Err(ErroFerramenta::ArgumentosInvalidos(
                    "diga o fluxo (YAML) ou o caminho do arquivo".into(),
                ))
            }
        };
        let mut fluxo = Fluxo::de_yaml(&texto).map_err(ErroFerramenta::ArgumentosInvalidos)?;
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
        let mut r = rodar_fluxo(&self.d, &fluxo, saida.as_deref(), &ctx.cancelar).await;
        if let Some(rel) = rel {
            r.capturas = r.capturas.iter().map(|c| format!("{rel}/{c}")).collect();
        }
        Ok(Saida::texto(r.texto()).com_dados(json!(r)))
    }
}

/// As ferramentas `mobile.*`, todas sobre o mesmo aparelho.
pub fn ferramentas(d: Dispositivo) -> Vec<Arc<dyn Ferramenta>> {
    let d = Arc::new(d);
    let p = |nome: &str, desc: &str, esq: Value, ef: Efeito| {
        Perfil::novo(nome, desc, esq, ef).com_tempo_limite(Duration::from_secs(60))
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
                "Toca num elemento pelo texto, id, número (de mobile.tela) ou em x e y.",
                esquema(json!({"esperar": {"type": "number", "minimum": 0, "maximum": 60, "description": "segundos esperando o elemento aparecer (padrão 3)"}}), &[]),
                Efeito::EscritaLocal,
            ),
            d: d.clone(),
        }),
        Arc::new(Digitar {
            perfil: p(
                "mobile.digitar",
                "Digita no campo em foco, ou toca antes no campo indicado (texto, id, elemento). Só ASCII.",
                esquema(json!({
                    "valor": {"type": "string", "maxLength": 2000, "description": "o que digitar"},
                    "enter": {"type": "boolean", "description": "aperta enter no fim"}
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
                "Desliza o dedo: cima (a lista desce), baixo, esquerda ou direita.",
                json!({"type": "object", "properties": {"direcao": {"type": "string", "enum": ["cima", "baixo", "esquerda", "direita"]}}, "required": ["direcao"], "additionalProperties": false}),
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
            perfil: p("mobile.captura", "Tira uma foto da tela do celular.", vazio, Efeito::Leitura),
            d: d.clone(),
        }),
        Arc::new(RodarFluxo {
            perfil: p(
                "mobile.fluxo",
                "Roda um fluxo de teste em YAML (tocar, digitar, esperar, ver...) sem pensar entre os passos e devolve o relatório.",
                json!({"type": "object", "properties": {
                    "fluxo": {"type": "string", "maxLength": 50000, "description": "o YAML do fluxo"},
                    "caminho": {"type": "string", "maxLength": 500, "description": "ou o arquivo do fluxo no espaço de trabalho"}
                }, "additionalProperties": false}),
                Efeito::EscritaLocal,
            )
            .com_envio_para_fora(true)
            .com_tempo_limite(Duration::from_secs(600)),
            d,
        }),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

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
                em: Some(Alvo::Texto("E-mail".into()))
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
