//! F95 95.4: os arquivos da pasta que o dono escolheu no PC. Só leitura: confere o caminho,
//! lista e monta o download. As rotas ficam em [`super::pasta`].

use std::io::SeekFrom;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use axum::body::Body;
use axum::http::{header, response::Builder, HeaderMap, StatusCode};
use axum::response::Response;
use serde::Serialize;
use tokio::io::{AsyncReadExt, AsyncSeekExt};
use tokio_util::io::ReaderStream;

const MAX_ITENS: usize = 500;

/// Junta `pedido` (nomes separados por `/`) à raiz e confere que o resultado está dentro dela.
pub fn resolver(raiz: &Path, pedido: &str) -> Option<PathBuf> {
    let raiz = raiz.canonicalize().ok()?;
    if pedido.is_empty() {
        return Some(raiz);
    }
    let mut caminho = raiz.clone();
    for parte in pedido.split('/') {
        if !nome_valido(parte) {
            return None;
        }
        caminho.push(parte);
    }
    // Um atalho no meio do caminho pode levar para fora.
    let caminho = caminho.canonicalize().ok()?;
    caminho.starts_with(&raiz).then_some(caminho)
}

/// Um nome comum nos dois sistemas. O que começa com ponto fica de fora: é onde programas
/// guardam configuração e chaves.
fn nome_valido(nome: &str) -> bool {
    let base = nome.split('.').next().unwrap_or(nome).trim_end();
    let base = base.to_ascii_uppercase();
    let porta = base
        .strip_prefix("COM")
        .or_else(|| base.strip_prefix("LPT"));
    let reservado = matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || porta.is_some_and(|n| matches!(n, "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9"));
    !nome.is_empty()
        && !nome.starts_with('.')
        && !nome.ends_with(['.', ' '])
        && !nome.contains(|c: char| matches!(c, '/' | '\\' | ':') || c.is_control())
        && !reservado
}

#[derive(Serialize)]
pub struct Item {
    pub nome: String,
    pub pasta: bool,
    pub tamanho: u64,
    /// Segundos desde 1970.
    pub mudou_em: u64,
}

#[derive(Serialize)]
pub struct Lista {
    pub itens: Vec<Item>,
    pub cortada: bool,
}

/// Pastas primeiro, depois por nome. Atalhos não aparecem.
pub fn listar(raiz: &Path, pasta: &str) -> Option<Lista> {
    let mut itens: Vec<Item> = std::fs::read_dir(resolver(raiz, pasta)?)
        .ok()?
        .flatten()
        .filter_map(|entrada| {
            let nome = entrada.file_name().into_string().ok()?;
            // Do próprio item, sem seguir atalho.
            let meta = entrada.metadata().ok()?;
            if !nome_valido(&nome) || !(meta.is_dir() || meta.is_file()) {
                return None;
            }
            Some(Item {
                nome,
                pasta: meta.is_dir(),
                tamanho: if meta.is_file() { meta.len() } else { 0 },
                mudou_em: mudou(&meta).as_secs(),
            })
        })
        .collect();
    itens.sort_by_cached_key(|i| (!i.pasta, i.nome.to_lowercase()));
    let cortada = itens.len() > MAX_ITENS;
    itens.truncate(MAX_ITENS);
    Some(Lista { itens, cortada })
}

fn mudou(meta: &std::fs::Metadata) -> Duration {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .unwrap_or_default()
}

/// Monta a resposta do download; `None` é 404.
pub async fn baixar(raiz: &Path, arquivo: &str, pedido: &HeaderMap) -> Option<Response> {
    let (raiz, arquivo) = (raiz.to_path_buf(), arquivo.to_string());
    let caminho = tokio::task::spawn_blocking(move || resolver(&raiz, &arquivo))
        .await
        .ok()??;
    // Abrir um cano nomeado esperaria para sempre: só arquivo comum chega ao `open`.
    if !tokio::fs::metadata(&caminho).await.ok()?.is_file() {
        return None;
    }
    let mut aberto = tokio::fs::File::open(&caminho).await.ok()?;
    let meta = aberto.metadata().await.ok()?;
    let (tamanho, mudou) = (meta.len(), mudou(&meta));
    let etag = format!(
        "\"{tamanho:x}-{:x}-{:x}\"",
        mudou.as_secs(),
        mudou.subsec_nanos()
    );
    let resposta = |status: StatusCode| -> Builder {
        Response::builder()
            .status(status)
            .header(header::ETAG, &etag)
            .header(header::ACCEPT_RANGES, "bytes")
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .header(header::CACHE_CONTROL, "no-store")
            .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
    };
    let texto = |nome| pedido.get(nome).and_then(|v| v.to_str().ok());
    // `If-Range` de outra versão do arquivo: manda tudo de novo.
    let mesma_versao = texto(header::IF_RANGE).is_none_or(|v| v == etag);
    let parte = texto(header::RANGE)
        .filter(|_| mesma_versao)
        .and_then(ler_range);
    let Some((inicio, fim)) = parte else {
        return resposta(StatusCode::OK)
            .header(header::CONTENT_LENGTH, tamanho)
            .body(Body::from_stream(ReaderStream::new(aberto.take(tamanho))))
            .ok();
    };
    if inicio >= tamanho {
        return resposta(StatusCode::RANGE_NOT_SATISFIABLE)
            .header(header::CONTENT_RANGE, format!("bytes */{tamanho}"))
            .body(Body::empty())
            .ok();
    }
    let fim = fim.map_or(tamanho - 1, |f| f.min(tamanho - 1));
    let quantos = fim - inicio + 1;
    aberto.seek(SeekFrom::Start(inicio)).await.ok()?;
    resposta(StatusCode::PARTIAL_CONTENT)
        .header(header::CONTENT_LENGTH, quantos)
        .header(
            header::CONTENT_RANGE,
            format!("bytes {inicio}-{fim}/{tamanho}"),
        )
        .body(Body::from_stream(ReaderStream::new(aberto.take(quantos))))
        .ok()
}

/// `bytes=N-` ou `bytes=N-M`; qualquer outra forma é ignorada.
fn ler_range(valor: &str) -> Option<(u64, Option<u64>)> {
    let (inicio, fim) = valor.strip_prefix("bytes=")?.split_once('-')?;
    let inicio = inicio.parse().ok()?;
    if fim.is_empty() {
        return Some((inicio, None));
    }
    let fim = fim.parse().ok()?;
    (fim >= inicio).then_some((inicio, Some(fim)))
}

#[cfg(test)]
mod testes {
    use super::*;
    use tempfile::tempdir;

    fn raiz_com_arquivo(nome: &str, conteudo: &[u8]) -> (tempfile::TempDir, PathBuf) {
        let dir = tempdir().unwrap();
        let caminho = dir.path().join(nome);
        std::fs::write(&caminho, conteudo).unwrap();
        (dir, caminho)
    }

    #[test]
    fn resolver_vazio_e_raiz() {
        let dir = tempdir().unwrap();
        assert_eq!(resolver(dir.path(), ""), dir.path().canonicalize().ok());
    }

    #[test]
    fn resolver_nomes_ruins() {
        let dir = tempdir().unwrap();
        let ruins = [
            ".", "..", "a//b", "/a", "a/", "a\\b", "a:b", "a\0b", "a\tb", "a.", "a ", "CON",
            "con.txt", "PrN", "aux", "NUL", "COM1", "com9.txt", "LPT1", "lpt9", ".ssh",
        ];
        for nome in ruins {
            assert_eq!(resolver(dir.path(), nome), None, "deveria recusar {nome:?}");
        }
    }

    #[test]
    fn resolver_aceita_nome_comum() {
        let (dir, _) = raiz_com_arquivo("foto 1.jpg", b"oi");
        assert!(resolver(dir.path(), "foto 1.jpg").is_some());
    }

    #[test]
    fn resolver_fora_da_raiz() {
        let dir = tempdir().unwrap();
        assert_eq!(resolver(dir.path(), "../fora"), None);
    }

    #[test]
    fn listar_ordem_e_corte() {
        let dir = tempdir().unwrap();
        std::fs::create_dir(dir.path().join("pasta")).unwrap();
        std::fs::write(dir.path().join("b.txt"), b"b").unwrap();
        std::fs::write(dir.path().join("A.txt"), b"a").unwrap();
        let lista = listar(dir.path(), "").unwrap();
        assert!(!lista.cortada);
        let nomes: Vec<&str> = lista.itens.iter().map(|i| i.nome.as_str()).collect();
        assert_eq!(nomes, vec!["pasta", "A.txt", "b.txt"]);
        assert!(lista.itens[0].pasta);
        assert_eq!(lista.itens[1].tamanho, 1);
    }

    #[test]
    fn listar_cortada() {
        let dir = tempdir().unwrap();
        for i in 0..501 {
            std::fs::write(dir.path().join(format!("f{i:04}.txt")), b"x").unwrap();
        }
        let lista = listar(dir.path(), "").unwrap();
        assert!(lista.cortada);
        assert_eq!(lista.itens.len(), 500);
    }

    #[cfg(unix)]
    #[test]
    fn listar_atalho_para_fora() {
        let dir = tempdir().unwrap();
        let fora = tempdir().unwrap();
        std::fs::write(fora.path().join("segredo.txt"), b"s").unwrap();
        std::os::unix::fs::symlink(fora.path(), dir.path().join("atalho")).unwrap();
        let lista = listar(dir.path(), "").unwrap();
        assert!(lista.itens.iter().all(|i| i.nome != "atalho"));
    }

    #[tokio::test]
    async fn baixar_inteiro() {
        let (dir, _) = raiz_com_arquivo("a.txt", b"conteudo");
        let resp = baixar(dir.path(), "a.txt", &HeaderMap::new())
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        assert_eq!(resp.headers()["content-length"], "8");
        assert_eq!(resp.headers()["accept-ranges"], "bytes");
        assert_eq!(resp.headers()["cache-control"], "no-store");
        assert_eq!(resp.headers()["x-content-type-options"], "nosniff");
        assert_eq!(resp.headers()["content-type"], "application/octet-stream");
        let corpo = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap();
        assert_eq!(&corpo[..], b"conteudo");
    }

    #[tokio::test]
    async fn baixar_range_e_juntar() {
        let (dir, _) = raiz_com_arquivo("a.txt", b"0123456789");
        let mut cab = HeaderMap::new();
        cab.insert(header::RANGE, "bytes=3-".parse().unwrap());
        let resp = baixar(dir.path(), "a.txt", &cab).await.unwrap();
        assert_eq!(resp.status(), StatusCode::PARTIAL_CONTENT);
        assert_eq!(resp.headers()["content-range"], "bytes 3-9/10");
        let corpo = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap();
        assert_eq!(&corpo[..], b"3456789");
        let mut cab2 = HeaderMap::new();
        cab2.insert(header::RANGE, "bytes=0-2".parse().unwrap());
        let resp2 = baixar(dir.path(), "a.txt", &cab2).await.unwrap();
        let corpo2 = axum::body::to_bytes(resp2.into_body(), usize::MAX)
            .await
            .unwrap();
        let mut junto = corpo2.to_vec();
        junto.extend_from_slice(&corpo);
        assert_eq!(junto, b"0123456789");
    }

    #[tokio::test]
    async fn baixar_if_range_antigo_manda_tudo() {
        let (dir, _) = raiz_com_arquivo("a.txt", b"0123456789");
        let mut cab = HeaderMap::new();
        cab.insert(header::RANGE, "bytes=3-".parse().unwrap());
        cab.insert(header::IF_RANGE, "\"antigo\"".parse().unwrap());
        let resp = baixar(dir.path(), "a.txt", &cab).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let corpo = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap();
        assert_eq!(&corpo[..], b"0123456789");
    }

    #[tokio::test]
    async fn baixar_416() {
        let (dir, _) = raiz_com_arquivo("a.txt", b"0123456789");
        let mut cab = HeaderMap::new();
        cab.insert(header::RANGE, "bytes=10-".parse().unwrap());
        let resp = baixar(dir.path(), "a.txt", &cab).await.unwrap();
        assert_eq!(resp.status(), StatusCode::RANGE_NOT_SATISFIABLE);
        assert_eq!(resp.headers()["content-range"], "bytes */10");
    }

    #[tokio::test]
    async fn baixar_inexistente_e_404() {
        let dir = tempdir().unwrap();
        assert!(baixar(dir.path(), "nada.txt", &HeaderMap::new())
            .await
            .is_none());
    }
}
