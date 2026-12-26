//! 34.17: envio de arquivo que continua de onde parou (TUS 1.0.0, com `creation` e
//! `termination`).
//!
//! `POST /files/tus` abre o envio, cada `PATCH` acrescenta um pedaço a partir do
//! `Upload-Offset`, e `HEAD` diz onde continuar depois que a rede cai. O que chegou fica em
//! `.tus/<id>.parte` na pasta do tenant; completo, vira o arquivo final sem sobrescrever nada.
//! Envio parado há 24 h é apagado.

use std::collections::HashMap;
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, OriginalUri, Path as Caminho, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{options, patch};
use axum::Router;
use base64::Engine;
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use crate::files_api::{self, problema, FilesState, ROOT};
use crate::identidade::Identidade;

const VERSAO: &str = "1.0.0";
const TIPO_DO_PEDACO: &str = "application/offset+octet-stream";
const PASTA: &str = ".tus";
const VALIDADE_S: i64 = 24 * 60 * 60;
/// Envios sem terminar por tenant: a cota conta bytes, e envios de 1 byte passariam por ela.
const MAX_ABERTOS: usize = 100;
/// Maior corpo de um `PATCH`; o cliente manda o arquivo em pedaços.
const MAX_PEDACO: usize = 64 * 1024 * 1024;

#[derive(Clone)]
struct TusState {
    arquivos: FilesState,
    /// Uma trava por tenant: a conta da cota, a criação e a escrita dos pedaços não se cruzam.
    travas: Arc<dashmap::DashMap<String, Arc<Mutex<()>>>>,
}

pub fn create_tus_router(arquivos: FilesState) -> Router {
    Router::new()
        .route("/files/tus", options(opcoes).post(criar))
        .route(
            "/files/tus/:id",
            patch(acrescentar).head(consultar).delete(desistir),
        )
        .layer(DefaultBodyLimit::max(MAX_PEDACO))
        .with_state(TusState {
            arquivos,
            travas: Arc::default(),
        })
}

/// Um envio aberto, guardado em `<id>.json`.
#[derive(Debug, Serialize, Deserialize)]
struct Envio {
    tamanho: u64,
    pasta: String,
    nome: String,
    /// Segundos unix do último pedaço (ou da criação).
    mexido_em: i64,
    /// O arquivo final já está no lugar. Fica até vencer: quem perdeu a última resposta
    /// pergunta e descobre que terminou.
    #[serde(default)]
    pronto: bool,
}

impl Envio {
    fn venceu(&self) -> bool {
        chrono::Utc::now().timestamp() - self.mexido_em > VALIDADE_S
    }
}

#[derive(Debug)]
enum Falha {
    NaoAchado,
    JaExiste,
    ForaDoLugar,
    PassaDoTamanho,
    SemCota,
    MuitosAbertos,
    Disco(std::io::Error),
}

impl From<std::io::Error> for Falha {
    fn from(e: std::io::Error) -> Self {
        Falha::Disco(e)
    }
}

impl IntoResponse for Falha {
    fn into_response(self) -> Response {
        let (status, texto) = match self {
            Falha::NaoAchado => (StatusCode::NOT_FOUND, "envio não encontrado"),
            Falha::JaExiste => (StatusCode::CONFLICT, "já existe um arquivo com esse nome"),
            Falha::ForaDoLugar => (
                StatusCode::CONFLICT,
                "Upload-Offset diferente do que já chegou; pergunte com HEAD",
            ),
            Falha::PassaDoTamanho => (
                StatusCode::PAYLOAD_TOO_LARGE,
                "o pedaço passa do Upload-Length",
            ),
            Falha::MuitosAbertos => (
                StatusCode::TOO_MANY_REQUESTS,
                "há envios demais sem terminar; termine ou desista de algum",
            ),
            Falha::SemCota => (
                StatusCode::PAYLOAD_TOO_LARGE,
                "o tenant chegou à cota de espaço dos arquivos (ZYLOS_ARQUIVOS_MAX_MB_POR_TENANT)",
            ),
            Falha::Disco(e) => {
                tracing::warn!(erro = %e, "envio retomável: falha no disco");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "falha ao guardar o arquivo",
                )
            }
        };
        problema(status, texto)
    }
}

// ---------------------------------------------------------------------------
// Disco
// ---------------------------------------------------------------------------

/// Os arquivos de um envio na pasta do tenant.
struct Lugar {
    raiz: PathBuf,
    id: String,
}

impl Lugar {
    /// `id` da URL: só 32 hexadecimais, para nunca virar caminho.
    fn novo(raiz: &Path, id: &str) -> Result<Self, Falha> {
        if id.len() != 32 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(Falha::NaoAchado);
        }
        Ok(Lugar {
            raiz: raiz.to_path_buf(),
            id: id.to_string(),
        })
    }

    fn parte(&self) -> PathBuf {
        self.raiz.join(PASTA).join(format!("{}.parte", self.id))
    }

    fn ficha(&self) -> PathBuf {
        self.raiz.join(PASTA).join(format!("{}.json", self.id))
    }

    fn ler(&self) -> Result<Envio, Falha> {
        let texto = std::fs::read(self.ficha()).map_err(|e| match e.kind() {
            ErrorKind::NotFound => Falha::NaoAchado,
            _ => Falha::Disco(e),
        })?;
        serde_json::from_slice(&texto).map_err(|e| Falha::Disco(e.into()))
    }

    fn gravar(&self, envio: &Envio) -> Result<(), Falha> {
        let tmp = self.ficha().with_extension("tmp");
        let texto = serde_json::to_vec(envio).map_err(std::io::Error::from)?;
        let mut arquivo = std::fs::File::create(&tmp)?;
        arquivo.write_all(&texto)?;
        arquivo.sync_all()?;
        Ok(std::fs::rename(&tmp, self.ficha())?)
    }

    fn chegou(&self, envio: &Envio) -> Result<u64, Falha> {
        if envio.pronto {
            return Ok(envio.tamanho);
        }
        match std::fs::metadata(self.parte()) {
            Ok(m) => Ok(m.len()),
            // A parte já virou o arquivo final e a queda veio antes de anotar na ficha.
            Err(e) if e.kind() == ErrorKind::NotFound && self.ja_publicado(envio)? => {
                Ok(envio.tamanho)
            }
            Err(e) => Err(e.into()),
        }
    }

    fn destino(&self, envio: &Envio) -> Result<PathBuf, Falha> {
        files_api::caminho(&self.raiz, &envio.pasta, &envio.nome)
            .ok_or_else(|| std::io::Error::other("nome inválido na ficha do envio").into())
    }

    /// O arquivo no destino é este envio, publicado antes de uma queda?
    fn ja_publicado(&self, envio: &Envio) -> Result<bool, Falha> {
        let destino = self.destino(envio)?;
        match std::fs::symlink_metadata(&destino) {
            Ok(m) if m.is_file() && m.len() == envio.tamanho => {}
            _ => return Ok(false),
        }
        match std::fs::File::open(self.parte()) {
            Ok(parte) => Ok(mesmo_conteudo(parte, std::fs::File::open(destino)?)?),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(true),
            Err(e) => Err(e.into()),
        }
    }

    fn apagar(&self) {
        let _ = std::fs::remove_file(self.parte());
        let _ = std::fs::remove_file(self.ficha());
    }

    /// Completo, vira o arquivo final, sem nunca sobrescrever.
    fn publicar(&self, envio: &mut Envio) -> Result<(), Falha> {
        let destino = self.destino(envio)?;
        if let Some(pai) = destino.parent() {
            std::fs::create_dir_all(pai)?;
        }
        match por_sem_sobrescrever(&self.parte(), &destino) {
            Err(Falha::JaExiste) if self.ja_publicado(envio)? => {}
            r => r?,
        }
        envio.pronto = true;
        self.gravar(envio)?;
        let _ = std::fs::remove_file(self.parte());
        Ok(())
    }
}

/// `rename` sobrescreve no Linux; o hard link recusa se o destino existe. Disco sem hard link
/// (FAT, algumas redes): reserva o nome com um arquivo vazio e põe a parte por cima dele.
fn por_sem_sobrescrever(parte: &Path, destino: &Path) -> Result<(), Falha> {
    match std::fs::hard_link(parte, destino) {
        Ok(()) => return Ok(()),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => return Err(Falha::JaExiste),
        Err(_) => {}
    }
    std::fs::File::create_new(destino).map_err(|e| match e.kind() {
        ErrorKind::AlreadyExists => Falha::JaExiste,
        _ => Falha::Disco(e),
    })?;
    std::fs::rename(parte, destino).map_err(|e| {
        let _ = std::fs::remove_file(destino);
        Falha::Disco(e)
    })
}

fn mesmo_conteudo(a: std::fs::File, b: std::fs::File) -> std::io::Result<bool> {
    const BLOCO: u64 = 1024 * 1024;
    let (mut do_a, mut do_b) = (Vec::new(), Vec::new());
    loop {
        do_a.clear();
        do_b.clear();
        (&a).take(BLOCO).read_to_end(&mut do_a)?;
        (&b).take(BLOCO).read_to_end(&mut do_b)?;
        if do_a != do_b {
            return Ok(false);
        }
        if do_a.is_empty() {
            return Ok(true);
        }
    }
}

/// Os envios da pasta do tenant.
fn envios(raiz: &Path) -> Vec<(Lugar, Envio)> {
    std::fs::read_dir(raiz.join(PASTA))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let nome = e.file_name();
            let lugar = Lugar::novo(raiz, nome.to_str()?.strip_suffix(".json")?).ok()?;
            let envio = lugar.ler().ok()?;
            Some((lugar, envio))
        })
        .collect()
}

/// Bytes do tenant para a cota: o que está guardado mais o que os envios abertos ainda vão
/// ocupar.
pub(crate) fn ocupado(raiz: &Path) -> u64 {
    let falta: u64 = envios(raiz)
        .iter()
        .filter(|(_, envio)| !envio.venceu())
        .map(|(lugar, envio)| {
            let chegou = lugar.chegou(envio).unwrap_or(0);
            envio.tamanho.saturating_sub(chegou)
        })
        .sum();
    files_api::bytes_na_pasta(raiz) + falta
}

fn abrir(raiz: &Path, tamanho: u64, pasta: &str, nome: &str) -> Result<String, Falha> {
    let mut abertos = 0;
    for (lugar, envio) in envios(raiz) {
        if envio.venceu() {
            lugar.apagar();
        } else if !envio.pronto {
            abertos += 1;
        }
    }
    if abertos >= MAX_ABERTOS {
        return Err(Falha::MuitosAbertos);
    }
    let destino = files_api::caminho(raiz, pasta, nome);
    if destino.is_some_and(|d| std::fs::symlink_metadata(d).is_ok()) {
        return Err(Falha::JaExiste);
    }
    if ocupado(raiz).saturating_add(tamanho) > files_api::teto_do_tenant() {
        return Err(Falha::SemCota);
    }
    let lugar = Lugar::novo(raiz, &uuid::Uuid::new_v4().simple().to_string())?;
    std::fs::create_dir_all(raiz.join(PASTA))?;
    let mut envio = Envio {
        tamanho,
        pasta: pasta.to_string(),
        nome: nome.to_string(),
        mexido_em: chrono::Utc::now().timestamp(),
        pronto: false,
    };
    // A ficha vem antes: uma queda aqui deixa um envio que vence, nunca uma parte sem dono.
    lugar.gravar(&envio)?;
    std::fs::File::create_new(lugar.parte()).inspect_err(|_| lugar.apagar())?;
    if tamanho == 0 {
        lugar.publicar(&mut envio)?;
    }
    Ok(lugar.id)
}

/// Quanto chegou e o total. Uma queda entre o último pedaço e a publicação termina aqui.
fn situacao(lugar: &Lugar) -> Result<(u64, u64), Falha> {
    let mut envio = lugar.ler()?;
    let chegou = lugar.chegou(&envio)?;
    if chegou == envio.tamanho && !envio.pronto {
        lugar.publicar(&mut envio)?;
    }
    Ok((chegou, envio.tamanho))
}

fn por_pedaco(lugar: &Lugar, inicio: u64, pedaco: &[u8]) -> Result<u64, Falha> {
    let mut envio = lugar.ler()?;
    let chegou = lugar.chegou(&envio)?;
    if inicio != chegou {
        return Err(Falha::ForaDoLugar);
    }
    let novo = chegou + pedaco.len() as u64;
    if novo > envio.tamanho {
        return Err(Falha::PassaDoTamanho);
    }
    if envio.pronto {
        return Ok(chegou);
    }
    let mut parte = std::fs::OpenOptions::new()
        .append(true)
        .open(lugar.parte())?;
    if let Err(e) = parte.write_all(pedaco).and_then(|()| parte.sync_data()) {
        // Pedaço pela metade: volta ao que o cliente sabe que chegou.
        parte.set_len(chegou)?;
        return Err(Falha::Disco(e));
    }
    envio.mexido_em = chrono::Utc::now().timestamp();
    if novo == envio.tamanho {
        lugar.publicar(&mut envio)?;
    } else {
        lugar.gravar(&envio)?;
    }
    Ok(novo)
}

// ---------------------------------------------------------------------------
// Rotas
// ---------------------------------------------------------------------------

impl TusState {
    /// Roda `f` na pasta do tenant, com a trava dele, fora do laço do servidor.
    async fn no_disco<T: Send + 'static>(
        &self,
        quem: &Identidade,
        f: impl FnOnce(&Path) -> Result<T, Falha> + Send + 'static,
    ) -> Result<T, Falha> {
        let trava = self.travas.entry(quem.tenant.clone()).or_default().clone();
        let vez = trava.lock_owned().await;
        let arquivos = self.arquivos.do_tenant(&quem.tenant);
        tokio::task::spawn_blocking(move || {
            // A trava vai junto: o pedido cancelado no meio não a solta antes do disco acabar.
            let _vez = vez;
            f(arquivos.raiz())
        })
        .await
        .unwrap_or_else(|e| Err(Falha::Disco(std::io::Error::other(e))))
    }
}

/// `ZYLOS_TUS_MAX_MB` (padrão 4096): maior arquivo aceito.
fn teto_do_envio() -> u64 {
    std::env::var("ZYLOS_TUS_MAX_MB")
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .filter(|n| *n > 0)
        .unwrap_or(4096)
        .saturating_mul(1024 * 1024)
}

fn responder(status: StatusCode, cabecalhos: &[(&'static str, String)]) -> Response {
    let mut r = status.into_response();
    r.headers_mut()
        .insert("tus-resumable", HeaderValue::from_static(VERSAO));
    for (nome, valor) in cabecalhos {
        if let Ok(v) = HeaderValue::from_str(valor) {
            r.headers_mut().insert(HeaderName::from_static(nome), v);
        }
    }
    r
}

fn texto<'a>(cabecalhos: &'a HeaderMap, nome: &str) -> Option<&'a str> {
    cabecalhos.get(nome)?.to_str().ok().map(str::trim)
}

/// Pode mexer em arquivos e fala a versão certa do protocolo?
fn recusa(quem: &Identidade, cabecalhos: &HeaderMap) -> Option<Response> {
    if !quem.pode_executar() {
        return Some(problema(
            StatusCode::FORBIDDEN,
            "seu papel não pode enviar arquivos",
        ));
    }
    (texto(cabecalhos, "tus-resumable") != Some(VERSAO)).then(|| {
        responder(
            StatusCode::PRECONDITION_FAILED,
            &[("tus-version", VERSAO.into())],
        )
    })
}

async fn opcoes() -> Response {
    responder(
        StatusCode::NO_CONTENT,
        &[
            ("tus-version", VERSAO.into()),
            ("tus-extension", "creation,termination".into()),
            ("tus-max-size", teto_do_envio().to_string()),
        ],
    )
}

/// `Upload-Metadata`: pares `chave base64` separados por vírgula.
fn metadados(bruto: &str) -> HashMap<String, String> {
    bruto
        .split(',')
        .filter_map(|par| {
            let (chave, valor) = par.trim().split_once(' ')?;
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(valor.trim())
                .ok()?;
            Some((chave.to_string(), String::from_utf8(bytes).ok()?))
        })
        .collect()
}

async fn criar(
    State(st): State<TusState>,
    quem: Identidade,
    OriginalUri(uri): OriginalUri,
    cabecalhos: HeaderMap,
) -> Response {
    if let Some(r) = recusa(&quem, &cabecalhos) {
        return r;
    }
    let Some(tamanho) = texto(&cabecalhos, "upload-length").and_then(|v| v.parse::<u64>().ok())
    else {
        return problema(
            StatusCode::BAD_REQUEST,
            "Upload-Length é obrigatório e deve ser um número inteiro",
        );
    };
    if tamanho > teto_do_envio() {
        return problema(
            StatusCode::PAYLOAD_TOO_LARGE,
            "arquivo maior que o teto dos envios (ZYLOS_TUS_MAX_MB)",
        );
    }
    let mut meta = metadados(texto(&cabecalhos, "upload-metadata").unwrap_or_default());
    let nome = meta.remove("filename").unwrap_or_default();
    let pasta = meta.remove("folder").unwrap_or_else(|| ROOT.to_string());
    if files_api::caminho(Path::new(""), &pasta, &nome).is_none() {
        return problema(
            StatusCode::UNPROCESSABLE_ENTITY,
            "nome de pasta ou arquivo inválido",
        );
    }
    let r = st
        .no_disco(&quem, move |raiz| abrir(raiz, tamanho, &pasta, &nome))
        .await;
    match r {
        Ok(id) => responder(
            StatusCode::CREATED,
            &[
                (
                    "location",
                    format!("{}/{id}", uri.path().trim_end_matches('/')),
                ),
                ("upload-offset", "0".into()),
            ],
        ),
        Err(e) => e.into_response(),
    }
}

async fn consultar(
    State(st): State<TusState>,
    quem: Identidade,
    Caminho(id): Caminho<String>,
) -> Response {
    let r = st
        .no_disco(&quem, move |raiz| situacao(&Lugar::novo(raiz, &id)?))
        .await;
    match r {
        Ok((chegou, tamanho)) => responder(
            StatusCode::OK,
            &[
                ("upload-offset", chegou.to_string()),
                ("upload-length", tamanho.to_string()),
                ("cache-control", "no-store".into()),
            ],
        ),
        Err(e) => e.into_response(),
    }
}

async fn acrescentar(
    State(st): State<TusState>,
    quem: Identidade,
    Caminho(id): Caminho<String>,
    cabecalhos: HeaderMap,
    pedaco: Bytes,
) -> Response {
    if let Some(r) = recusa(&quem, &cabecalhos) {
        return r;
    }
    if texto(&cabecalhos, "content-type") != Some(TIPO_DO_PEDACO) {
        return problema(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "Content-Type deve ser application/offset+octet-stream",
        );
    }
    let Some(inicio) = texto(&cabecalhos, "upload-offset").and_then(|v| v.parse::<u64>().ok())
    else {
        return problema(
            StatusCode::BAD_REQUEST,
            "Upload-Offset é obrigatório e deve ser um número inteiro",
        );
    };
    let r = st
        .no_disco(&quem, move |raiz| {
            por_pedaco(&Lugar::novo(raiz, &id)?, inicio, &pedaco)
        })
        .await;
    match r {
        Ok(chegou) => responder(
            StatusCode::NO_CONTENT,
            &[("upload-offset", chegou.to_string())],
        ),
        Err(e) => e.into_response(),
    }
}

async fn desistir(
    State(st): State<TusState>,
    quem: Identidade,
    Caminho(id): Caminho<String>,
    cabecalhos: HeaderMap,
) -> Response {
    if let Some(r) = recusa(&quem, &cabecalhos) {
        return r;
    }
    let r = st
        .no_disco(&quem, move |raiz| {
            let lugar = Lugar::novo(raiz, &id)?;
            lugar.ler()?;
            lugar.apagar();
            Ok(())
        })
        .await;
    match r {
        Ok(()) => responder(StatusCode::NO_CONTENT, &[]),
        Err(e) => e.into_response(),
    }
}
