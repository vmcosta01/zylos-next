//! F95 95.4: baixa um arquivo do PC para a pasta privada do app, continuando de onde parou
//! quando a rede cai no meio.

use std::path::Path;
use std::time::Duration;

use futures_util::StreamExt;
use reqwest::header::{CONTENT_RANGE, ETAG, IF_RANGE, RANGE};
use reqwest::StatusCode;
use tokio::fs::{File, OpenOptions};
use tokio::io::AsyncWriteExt;

use crate::pareamento::{recusa, Vinculo};
use crate::{tls, ErroNucleo};

/// Quedas seguidas sem receber nada antes de desistir.
const QUEDAS: u32 = 4;
/// Sem um byte por este tempo, a ligação conta como caída.
const PARADA: Duration = Duration::from_secs(30);

fn do_disco(e: std::io::Error) -> ErroNucleo {
    if e.kind() == std::io::ErrorKind::StorageFull {
        return ErroNucleo::Recusado("o celular está sem espaço".into());
    }
    ErroNucleo::Interno(format!("gravar o arquivo: {e}"))
}

/// O arquivo pela metade: o que já chegou e a versão a que pertence.
struct Parcial {
    arquivo: File,
    tem: u64,
    total: u64,
    versao: Option<String>,
}

/// Grava `arquivo` (caminho dentro da pasta escolhida no PC) em `destino`. `andou` recebe os
/// bytes que já chegaram e o total.
pub async fn baixar(
    v: &Vinculo,
    arquivo: &str,
    destino: &Path,
    andou: impl Fn(u64, u64),
) -> Result<(), ErroNucleo> {
    let mut p = Parcial {
        arquivo: OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(destino)
            .await
            .map_err(do_disco)?,
        tem: 0,
        total: 0,
        versao: None,
    };
    let mut quedas = 0;
    loop {
        let antes = p.tem;
        match continuar(v, arquivo, &mut p, &andou).await {
            Ok(()) => return p.arquivo.sync_all().await.map_err(do_disco),
            Err(e @ ErroNucleo::ForaDoAlcance(_)) => {
                quedas = if p.tem > antes { 1 } else { quedas + 1 };
                if quedas >= QUEDAS {
                    return Err(e);
                }
                tokio::time::sleep(Duration::from_millis(500 << quedas)).await;
            }
            Err(e) => return Err(e),
        }
    }
}

async fn continuar(
    v: &Vinculo,
    arquivo: &str,
    p: &mut Parcial,
    andou: &impl Fn(u64, u64),
) -> Result<(), ErroNucleo> {
    let (cliente, base) = v.alcancar().await?;
    let mut pedido = cliente
        .get(format!("{base}/api/v1/celular/arquivos/baixar"))
        .query(&[("arquivo", arquivo)])
        .bearer_auth(&v.token);
    if let Some(versao) = p.versao.as_ref().filter(|_| p.tem > 0) {
        pedido = pedido
            .header(RANGE, format!("bytes={}-", p.tem))
            .header(IF_RANGE, versao);
    }
    let caiu = || ErroNucleo::ForaDoAlcance("a ligação caiu no meio do arquivo".into());
    let resp = tokio::time::timeout(PARADA, pedido.send())
        .await
        .map_err(|_| caiu())?
        .map_err(|e| match tls::traduzir(e) {
            // Cair antes da resposta também é queda.
            ErroNucleo::Interno(_) => caiu(),
            outro => outro,
        })?;
    match resp.status() {
        StatusCode::PARTIAL_CONTENT if comeco_da_parte(&resp) == Some(p.tem) => {}
        // Primeira vez, ou o arquivo mudou no PC: vem inteiro de novo.
        StatusCode::OK => {
            p.arquivo.set_len(0).await.map_err(do_disco)?;
            tokio::io::AsyncSeekExt::rewind(&mut p.arquivo)
                .await
                .map_err(do_disco)?;
            p.tem = 0;
            p.total = resp.content_length().unwrap_or(0);
            p.versao = resp
                .headers()
                .get(ETAG)
                .and_then(|e| e.to_str().ok())
                .map(Into::into);
        }
        _ => return Err(recusa(resp).await),
    }
    let mut corpo = resp.bytes_stream();
    loop {
        let parte = tokio::time::timeout(PARADA, corpo.next())
            .await
            .map_err(|_| caiu())?;
        let Some(parte) = parte else { break };
        let parte = parte.map_err(|_| caiu())?;
        p.arquivo.write_all(&parte).await.map_err(do_disco)?;
        p.tem += parte.len() as u64;
        andou(p.tem, p.total);
    }
    p.arquivo.flush().await.map_err(do_disco)?;
    if p.tem < p.total {
        return Err(caiu());
    }
    Ok(())
}

/// `N` de `Content-Range: bytes N-M/T`.
fn comeco_da_parte(resp: &reqwest::Response) -> Option<u64> {
    let v = resp.headers().get(CONTENT_RANGE)?.to_str().ok()?;
    v.strip_prefix("bytes ")?.split_once('-')?.0.parse().ok()
}
