//! Consulta ao OSV (banco público de vulnerabilidades e pacotes maliciosos), 32.9.
//!
//! Um aviso `MAL-*` é pacote malicioso e bloqueia; os outros (`GHSA-*`, `PYSEC-*`) só avisam.
//! Sem versão, a consulta usa a versão que o registro entrega hoje: o OSV sem versão devolve
//! também avisos de versões antigas já retiradas, e barraria para sempre pacotes honestos que
//! um dia foram invadidos. Se o OSV não responde, a dependência fica em `nao_conferidas`; ela só
//! bloqueia com `ZYLOS_OSV_EXIGIR=1`.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use futures::stream::{self, StreamExt};
use reqwest::Client;
use serde_json::Value;
use zylos_assimilator::entrada::{Decisao, Dependencia};

pub const PYPI: &str = "PyPI";
pub const NPM: &str = "npm";
pub const CRATES: &str = "crates.io";

const LIMITE_CORPO: usize = 8 * 1024 * 1024;
const LIMITE_PAGINAS: usize = 10;
const LIMITE_CACHE: usize = 2_000;
const DURACAO_CACHE: Duration = Duration::from_secs(6 * 60 * 60);
const LIMITE_CONFERIR: usize = 500;
const CONCORRENCIA: usize = 8;
const NAO_EXISTE: &str = "o registro não tem";

struct EntradaCache {
    quando: Instant,
    ids: Vec<String>,
}

type Cache = HashMap<(String, String, String, Option<String>), EntradaCache>;

fn cache() -> &'static Mutex<Cache> {
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

#[derive(Clone)]
pub struct Osv {
    cliente: Client,
    base_osv: String,
    base_npm: String,
    base_pypi: String,
    base_crates: String,
    exigir: bool,
}

impl Osv {
    pub fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Result<Self, String> {
        let base_osv =
            ambiente("ZYLOS_OSV_URL").unwrap_or_else(|| "https://api.osv.dev".to_string());
        let base_npm = ambiente("ZYLOS_OSV_NPM_URL")
            .unwrap_or_else(|| "https://registry.npmjs.org".to_string());
        let base_pypi =
            ambiente("ZYLOS_OSV_PYPI_URL").unwrap_or_else(|| "https://pypi.org".to_string());
        let exigir = ambiente("ZYLOS_OSV_EXIGIR")
            .map(|v| matches!(v.to_ascii_lowercase().as_str(), "1" | "sim" | "true"))
            .unwrap_or(false);
        let osv = Self::com_bases(&base_osv, &base_npm, &base_pypi, exigir)?;
        Ok(match ambiente("ZYLOS_OSV_CRATES_URL") {
            Some(base) => osv.com_crates(&base),
            None => osv,
        })
    }

    pub fn com_bases(osv: &str, npm: &str, pypi: &str, exigir: bool) -> Result<Self, String> {
        let cliente = Client::builder()
            .connect_timeout(Duration::from_secs(3))
            .timeout(Duration::from_secs(5))
            .user_agent("zylos")
            // Registro e OSV respondem direto; um desvio levaria a consulta para outro lugar.
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|e| format!("cliente http: {e}"))?;
        Ok(Self {
            cliente,
            base_osv: sem_barra_final(osv),
            base_npm: sem_barra_final(npm),
            base_pypi: sem_barra_final(pypi),
            base_crates: "https://index.crates.io".to_string(),
            exigir,
        })
    }

    /// Troca o endereço do índice do crates.io.
    pub fn com_crates(mut self, base: &str) -> Self {
        self.base_crates = sem_barra_final(base);
        self
    }

    pub fn exigir(&self) -> bool {
        self.exigir
    }

    pub async fn avisos(
        &self,
        ecossistema: &str,
        nome: &str,
        versao: Option<&str>,
    ) -> Result<Vec<String>, String> {
        validar_nome(ecossistema, nome)?;
        if let Some(v) = versao {
            validar_versao(v)?;
        }
        let chave = (
            self.base_osv.clone(),
            ecossistema.to_string(),
            nome.to_string(),
            versao.map(str::to_string),
        );
        if let Some(ids) = ler_cache(&chave) {
            return Ok(ids);
        }
        let ids = self.avisos_rede(ecossistema, nome, versao).await?;
        guardar_cache(chave, ids.clone());
        Ok(ids)
    }

    async fn avisos_rede(
        &self,
        ecossistema: &str,
        nome: &str,
        versao: Option<&str>,
    ) -> Result<Vec<String>, String> {
        let mut ids: Vec<String> = Vec::new();
        let mut pagina: Option<String> = None;
        for _ in 0..LIMITE_PAGINAS {
            let mut corpo = serde_json::json!({
                "package": { "name": nome, "ecosystem": ecossistema }
            });
            if let Some(v) = versao {
                corpo["version"] = Value::String(v.to_string());
            }
            if let Some(p) = &pagina {
                corpo["page_token"] = Value::String(p.clone());
            }
            let url = format!("{}/v1/query", self.base_osv);
            registrar_saida(&url, corpo.to_string().as_bytes())?;
            let resposta = self
                .cliente
                .post(&url)
                .json(&corpo)
                .send()
                .await
                .map_err(|e| format!("osv {ecossistema} {nome}: {e}"))?;
            let status = resposta.status();
            if !status.is_success() {
                return Err(format!("osv {ecossistema} {nome}: status {status}"));
            }
            let texto = ler_corpo(resposta).await?;
            let valor: Value = serde_json::from_str(&texto)
                .map_err(|e| format!("osv {ecossistema} {nome}: json inválido: {e}"))?;
            if let Some(vulns) = valor.get("vulns").and_then(Value::as_array) {
                for vuln in vulns {
                    if vuln.get("withdrawn").is_some_and(|w| !w.is_null()) {
                        continue;
                    }
                    if let Some(id) = vuln.get("id").and_then(Value::as_str) {
                        if !ids.iter().any(|atual| atual == id) {
                            ids.push(id.to_string());
                        }
                    }
                }
            }
            match valor.get("next_page_token").and_then(Value::as_str) {
                Some(proxima) if !proxima.is_empty() => pagina = Some(proxima.to_string()),
                _ => return Ok(ids),
            }
        }
        Err(format!(
            "osv {ecossistema} {nome}: mais de {LIMITE_PAGINAS} páginas"
        ))
    }

    pub async fn versao_atual(
        &self,
        ecossistema: &str,
        nome: &str,
        etiqueta: Option<&str>,
    ) -> Result<String, String> {
        validar_nome(ecossistema, nome)?;
        if let Some(e) = etiqueta {
            validar_etiqueta(e)?;
        }
        let url = match ecossistema {
            NPM => format!(
                "{}/{}/{}",
                self.base_npm,
                nome.replace('/', "%2F"),
                etiqueta.unwrap_or("latest")
            ),
            PYPI => format!("{}/pypi/{nome}/json", self.base_pypi),
            CRATES => format!("{}/{}", self.base_crates, caminho_no_indice(nome)),
            outro => return Err(format!("ecossistema desconhecido: {outro}")),
        };
        registrar_saida(&url, b"")?;
        let resposta = self
            .cliente
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("registro {ecossistema} {nome}: {e}"))?;
        let status = resposta.status();
        if status == reqwest::StatusCode::NOT_FOUND {
            return Err(format!("{NAO_EXISTE} {ecossistema} {nome}"));
        }
        if !status.is_success() {
            return Err(format!("registro {ecossistema} {nome}: status {status}"));
        }
        let texto = ler_corpo(resposta).await?;
        // O índice do crates.io tem uma linha por versão, a mais nova no fim.
        let texto = match ecossistema {
            CRATES => texto.trim_end().lines().last().unwrap_or_default(),
            _ => &texto,
        };
        let valor: Value = serde_json::from_str(texto)
            .map_err(|e| format!("registro {ecossistema} {nome}: json inválido: {e}"))?;
        let versao = match ecossistema {
            NPM => valor.get("version").and_then(Value::as_str),
            CRATES => valor.get("vers").and_then(Value::as_str),
            _ => valor
                .get("info")
                .and_then(Value::as_object)
                .and_then(|info| info.get("version"))
                .and_then(Value::as_str),
        };
        versao
            .map(str::to_string)
            .ok_or_else(|| format!("registro {ecossistema} {nome}: sem versão"))
    }

    pub async fn conferir(&self, deps: &[Dependencia]) -> Decisao {
        let (primeiros, resto) = deps.split_at(deps.len().min(LIMITE_CONFERIR));
        let resultados: Vec<(String, Result<Vec<String>, String>)> =
            stream::iter(primeiros.iter().map(|dep| async move {
                let rotulo = rotulo_dep(dep);
                let ids = self.avisos_dep(dep).await;
                (rotulo, ids)
            }))
            .buffered(CONCORRENCIA)
            .collect()
            .await;
        let mut decisao = Decisao::default();
        for (rotulo, ids) in resultados {
            match ids {
                Ok(ids) => {
                    for id in ids {
                        if id.starts_with("MAL-") {
                            decisao.maliciosos.push(format!("{rotulo}: {id}"));
                            decisao.bloqueada = true;
                        } else {
                            decisao.avisos.push(format!("{rotulo}: {id}"));
                        }
                    }
                }
                Err(motivo) => decisao.nao_conferidas.push(format!("{rotulo}: {motivo}")),
            }
        }
        for dep in resto {
            decisao.nao_conferidas.push(format!(
                "{}: limite de {LIMITE_CONFERIR} dependências",
                rotulo_dep(dep)
            ));
        }
        if self.exigir && !decisao.nao_conferidas.is_empty() {
            decisao.bloqueada = true;
        }
        decisao
    }

    /// Cada pacote existe no registro e não está marcado como malicioso?
    pub async fn instalaveis(&self, deps: &[Dependencia]) -> Instalaveis {
        let conferidos: Vec<Result<Option<String>, String>> = stream::iter(
            deps.iter()
                .cloned()
                .map(|dep| async move { self.recusa(&dep).await }),
        )
        .buffered(CONCORRENCIA)
        .collect()
        .await;
        let mut r = Instalaveis::default();
        for c in conferidos {
            match c {
                Ok(recusa) => r.recusados.extend(recusa),
                Err(motivo) => r.nao_conferidos.push(motivo),
            }
        }
        r
    }

    async fn recusa(&self, dep: &Dependencia) -> Result<Option<String>, String> {
        let atual = match self.versao_atual(&dep.ecossistema, &dep.nome, None).await {
            Err(e) if e.starts_with(NAO_EXISTE) => return Ok(Some(e)),
            r => r?,
        };
        let versao = dep.versao.as_ref().unwrap_or(&atual);
        let ids = self
            .avisos(&dep.ecossistema, &dep.nome, Some(versao))
            .await?;
        let maus = maliciosos(&ids);
        Ok((!maus.is_empty()).then(|| {
            let (nome, onde) = (&dep.nome, &dep.ecossistema);
            format!(
                "{nome} {versao} ({onde}) é pacote malicioso: {}",
                maus.join(", ")
            )
        }))
    }

    async fn avisos_dep(&self, dep: &Dependencia) -> Result<Vec<String>, String> {
        if let Some(versao) = &dep.versao {
            return self.avisos(&dep.ecossistema, &dep.nome, Some(versao)).await;
        }
        match self.versao_atual(&dep.ecossistema, &dep.nome, None).await {
            Ok(v) => self.avisos(&dep.ecossistema, &dep.nome, Some(&v)).await,
            // Pacote malicioso costuma ser apagado do registro: aí vale qualquer versão.
            Err(e) if e.starts_with(NAO_EXISTE) => {
                let ids = self.avisos(&dep.ecossistema, &dep.nome, None).await?;
                if maliciosos(&ids).is_empty() {
                    return Err(e);
                }
                Ok(ids)
            }
            Err(e) => Err(e),
        }
    }
}

/// O resultado de [`Osv::instalaveis`]: um motivo por pacote.
#[derive(Debug, Default)]
pub struct Instalaveis {
    pub recusados: Vec<String>,
    pub nao_conferidos: Vec<String>,
}

/// A pasta de um crate no índice: `a` → `1/a`, `log` → `3/l/log`, `serde` → `se/rd/serde`.
fn caminho_no_indice(nome: &str) -> String {
    let nome = nome.to_ascii_lowercase();
    let parte = |de: usize, ate: usize| nome.get(de..ate).unwrap_or_default();
    match nome.len() {
        n @ (1 | 2) => format!("{n}/{nome}"),
        3 => format!("3/{}/{nome}", parte(0, 1)),
        _ => format!("{}/{}/{nome}", parte(0, 2), parte(2, 4)),
    }
}

/// O pacote consultado sai do computador: fica no recibo de saída (54.3), que também pode barrar
/// o envio.
fn registrar_saida(url: &str, corpo: &[u8]) -> Result<(), String> {
    use zylos_egress::recibo::{self, Consentimento, Destino, TipoDestino};
    recibo::registrar(
        &Destino::de_url(TipoDestino::Web, url),
        corpo,
        Consentimento::Configuracao {
            chave: "ZYLOS_OSV_URL".into(),
        },
    )
    .map(|_| ())
    .map_err(|b| format!("consulta barrada na saída: {b:?}"))
}

/// Os avisos de pacote malicioso (`MAL-*`).
pub fn maliciosos(ids: &[String]) -> Vec<&str> {
    ids.iter()
        .filter(|id| id.starts_with("MAL-"))
        .map(String::as_str)
        .collect()
}

fn rotulo_dep(dep: &Dependencia) -> String {
    match &dep.versao {
        Some(v) => format!("{} {}", dep.nome, v),
        None => dep.nome.clone(),
    }
}

fn sem_barra_final(s: &str) -> String {
    s.trim_end_matches('/').to_string()
}

pub(crate) fn validar_nome(ecossistema: &str, nome: &str) -> Result<(), String> {
    if nome.is_empty() || nome == "." || nome == ".." {
        return Err(format!("nome inválido: {nome}"));
    }
    let ok = match ecossistema {
        NPM => {
            let (corpo, tem_barra) = if let Some(resto) = nome.strip_prefix('@') {
                (resto, true)
            } else {
                (nome, false)
            };
            let partes: Vec<&str> = corpo.split('/').collect();
            let partes_ok = if tem_barra {
                partes.len() == 2 && partes.iter().all(|p| !p.is_empty())
            } else {
                partes.len() == 1
            };
            partes_ok
                && partes.iter().all(|p| {
                    p.bytes().all(|b| {
                        b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~')
                    })
                })
        }
        PYPI => nome
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.')),
        CRATES => nome
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')),
        outro => return Err(format!("ecossistema desconhecido: {outro}")),
    };
    if ok {
        Ok(())
    } else {
        Err(format!("nome inválido para {ecossistema}: {nome}"))
    }
}

fn validar_etiqueta(etiqueta: &str) -> Result<(), String> {
    if etiqueta.is_empty()
        || !etiqueta
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
    {
        Err(format!("etiqueta inválida: {etiqueta}"))
    } else {
        Ok(())
    }
}

fn validar_versao(versao: &str) -> Result<(), String> {
    if versao.is_empty()
        || !versao
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'+'))
    {
        Err(format!("versão inválida: {versao}"))
    } else {
        Ok(())
    }
}

async fn ler_corpo(mut resposta: reqwest::Response) -> Result<String, String> {
    let mut bytes: Vec<u8> = Vec::new();
    while let Some(pedaco) = resposta
        .chunk()
        .await
        .map_err(|e| format!("corpo da resposta: {e}"))?
    {
        if bytes.len() + pedaco.len() > LIMITE_CORPO {
            return Err("corpo da resposta maior que 8 MB".to_string());
        }
        bytes.extend_from_slice(&pedaco);
    }
    String::from_utf8(bytes).map_err(|e| format!("corpo da resposta: {e}"))
}

fn ler_cache(chave: &(String, String, String, Option<String>)) -> Option<Vec<String>> {
    let guarda = cache().lock().ok()?;
    let entrada = guarda.get(chave)?;
    if entrada.quando.elapsed() > DURACAO_CACHE {
        return None;
    }
    Some(entrada.ids.clone())
}

fn guardar_cache(chave: (String, String, String, Option<String>), ids: Vec<String>) {
    if let Ok(mut guarda) = cache().lock() {
        if guarda.len() >= LIMITE_CACHE {
            guarda.clear();
        }
        guarda.insert(
            chave,
            EntradaCache {
                quando: Instant::now(),
                ids,
            },
        );
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use axum::{routing::get, Json, Router};
    use serde_json::json;
    use std::net::SocketAddr;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use tokio::net::TcpListener;

    fn dep(ecossistema: &str, nome: &str, versao: Option<&str>) -> Dependencia {
        Dependencia {
            ecossistema: ecossistema.to_string(),
            nome: nome.to_string(),
            versao: versao.map(str::to_string),
        }
    }

    async fn subir(app: Router) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endereco: SocketAddr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });
        format!("http://{endereco}")
    }

    fn cliente(base: &str) -> Osv {
        Osv::com_bases(base, base, base, false).unwrap()
    }

    #[tokio::test]
    async fn mal_na_versao_bloqueia_e_outra_nao() {
        let app = Router::new().route(
            "/v1/query",
            axum::routing::post(|Json(corpo): Json<Value>| async move {
                let versao = corpo.get("version").and_then(Value::as_str).unwrap_or("");
                if versao == "5.6.1" {
                    Json(json!({"vulns": [{"id": "MAL-2024-1"}]}))
                } else {
                    Json(json!({}))
                }
            }),
        );
        let base = subir(app).await;
        let osv = cliente(&base);
        let decisao = osv.conferir(&[dep(NPM, "chalk", Some("5.6.1"))]).await;
        assert!(decisao.bloqueada);
        assert_eq!(decisao.maliciosos, vec!["chalk 5.6.1: MAL-2024-1"]);
        let decisao = osv.conferir(&[dep(NPM, "chalk", Some("5.6.2"))]).await;
        assert!(!decisao.bloqueada);
        assert!(decisao.maliciosos.is_empty());
    }

    #[tokio::test]
    async fn sem_versao_usa_a_atual_do_registro() {
        let app = Router::new()
            .route(
                "/v1/query",
                axum::routing::post(|Json(corpo): Json<Value>| async move {
                    let versao = corpo.get("version").and_then(Value::as_str).unwrap_or("");
                    if versao == "1.2.3" {
                        Json(json!({"vulns": [{"id": "GHSA-1"}]}))
                    } else {
                        Json(json!({}))
                    }
                }),
            )
            .route(
                "/:nome/:etiqueta",
                get(|| async move { Json(json!({"version": "1.2.3"})) }),
            );
        let base = subir(app).await;
        let osv = cliente(&base);
        let decisao = osv.conferir(&[dep(NPM, "pacote-sem-versao", None)]).await;
        assert_eq!(decisao.avisos, vec!["pacote-sem-versao: GHSA-1"]);
        assert!(!decisao.bloqueada);
    }

    #[tokio::test]
    async fn sem_versao_e_apagado_do_registro_vale_qualquer_versao() {
        let app = Router::new().route(
            "/v1/query",
            axum::routing::post(|Json(corpo): Json<Value>| async move {
                assert!(corpo.get("version").is_none());
                match corpo["package"]["name"].as_str() {
                    Some("apagado-ruim") => Json(json!({"vulns": [{"id": "MAL-1"}]})),
                    _ => Json(json!({})),
                }
            }),
        );
        let osv = cliente(&subir(app).await);
        assert!(
            osv.conferir(&[dep(NPM, "apagado-ruim", None)])
                .await
                .bloqueada
        );
        let d = osv.conferir(&[dep(NPM, "nunca-existiu", None)]).await;
        assert!(!d.bloqueada);
        assert_eq!(d.nao_conferidas.len(), 1);
    }

    #[tokio::test]
    async fn aviso_retirado_nao_conta() {
        let app = Router::new().route(
            "/v1/query",
            axum::routing::post(|| async move {
                Json(json!({"vulns": [
                    {"id": "MAL-2024-9", "withdrawn": "2024-01-01T00:00:00Z"},
                    {"id": "GHSA-2"}
                ]}))
            }),
        );
        let base = subir(app).await;
        let osv = cliente(&base);
        let ids = osv.avisos(NPM, "retirado", Some("1.0.0")).await.unwrap();
        assert_eq!(ids, vec!["GHSA-2"]);
    }

    #[tokio::test]
    async fn segue_duas_paginas() {
        let app = Router::new().route(
            "/v1/query",
            axum::routing::post(|Json(corpo): Json<Value>| async move {
                if corpo.get("page_token").is_some() {
                    Json(json!({"vulns": [{"id": "GHSA-3"}]}))
                } else {
                    Json(json!({
                        "vulns": [{"id": "GHSA-1"}],
                        "next_page_token": "pagina-2"
                    }))
                }
            }),
        );
        let base = subir(app).await;
        let osv = cliente(&base);
        let ids = osv.avisos(NPM, "paginado", Some("1.0.0")).await.unwrap();
        assert_eq!(ids, vec!["GHSA-1", "GHSA-3"]);
    }

    #[tokio::test]
    async fn nome_invalido_nao_sai_para_a_rede() {
        let pedidos = Arc::new(AtomicUsize::new(0));
        let pedidos2 = pedidos.clone();
        let app = Router::new().route(
            "/v1/query",
            axum::routing::post(move || {
                let pedidos = pedidos2.clone();
                async move {
                    pedidos.fetch_add(1, Ordering::SeqCst);
                    Json(json!({}))
                }
            }),
        );
        let base = subir(app).await;
        let osv = cliente(&base);
        assert!(osv.avisos(NPM, "nome ruim", Some("1.0.0")).await.is_err());
        assert!(osv.avisos(NPM, "../fora", Some("1.0.0")).await.is_err());
        assert!(osv
            .avisos(PYPI, "pacote ruim", Some("1.0.0"))
            .await
            .is_err());
        assert_eq!(pedidos.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn servidor_fora_do_ar_vira_nao_conferidas() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endereco = listener.local_addr().unwrap();
        drop(listener);
        let base = format!("http://{endereco}");
        let osv = cliente(&base);
        let decisao = osv.conferir(&[dep(NPM, "fora-do-ar", Some("1.0.0"))]).await;
        assert!(!decisao.bloqueada);
        assert_eq!(decisao.nao_conferidas.len(), 1);
        assert!(decisao.nao_conferidas[0].starts_with("fora-do-ar 1.0.0: "));

        let osv_exigir = Osv::com_bases(&base, &base, &base, true).unwrap();
        let decisao = osv_exigir
            .conferir(&[dep(NPM, "fora-do-ar", Some("1.0.0"))])
            .await;
        assert!(decisao.bloqueada);
        assert_eq!(decisao.nao_conferidas.len(), 1);
    }

    #[tokio::test]
    async fn versao_atual_npm_com_escopo() {
        let app = Router::new().route(
            "/:pacote/:etiqueta",
            get(|| async move { Json(json!({"version": "2.0.0"})) }),
        );
        let base = subir(app).await;
        let osv = cliente(&base);
        let versao = osv.versao_atual(NPM, "@a/b", Some("latest")).await.unwrap();
        assert_eq!(versao, "2.0.0");
    }

    #[tokio::test]
    async fn versao_atual_pypi() {
        let app = Router::new().route(
            "/pypi/:nome/json",
            get(|| async move { Json(json!({"info": {"version": "3.1.0"}})) }),
        );
        let base = subir(app).await;
        let osv = cliente(&base);
        let versao = osv.versao_atual(PYPI, "requests", None).await.unwrap();
        assert_eq!(versao, "3.1.0");
    }

    #[tokio::test]
    async fn maliciosos_filtra_so_mal() {
        let ids = vec![
            "GHSA-1".to_string(),
            "MAL-1".to_string(),
            "PYSEC-1".to_string(),
        ];
        assert_eq!(maliciosos(&ids), vec!["MAL-1"]);
    }
}
