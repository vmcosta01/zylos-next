// lsp/quadro.rs — leitura e escrita de quadros JSON-RPC no protocolo LSP (cabeçalhos tipo HTTP).

use serde_json::Value;
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt, AsyncWrite, AsyncWriteExt};

/// Teto de uma linha de cabeçalho e do corpo: um servidor com defeito não derruba o processo.
const LINHA_MAXIMA: usize = 8 * 1024;
const CORPO_MAXIMO: usize = 64 * 1024 * 1024;

/// Lê um quadro LSP: cabeçalhos até linha vazia, depois o corpo JSON.
/// Retorna `Ok(None)` em EOF limpo (antes de qualquer cabeçalho).
pub async fn ler_quadro<R: AsyncBufRead + Unpin>(r: &mut R) -> std::io::Result<Option<Value>> {
    let mut comprimento: Option<usize> = None;
    loop {
        let mut linha = String::new();
        let n = (&mut *r)
            .take(LINHA_MAXIMA as u64)
            .read_line(&mut linha)
            .await?;
        if n >= LINHA_MAXIMA && !linha.ends_with('\n') {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "cabeçalho LSP longo demais",
            ));
        }
        if n == 0 {
            // EOF: limpo só se nada foi lido; se veio cabeçalho sem corpo, é erro.
            if comprimento.is_none() {
                return Ok(None);
            }
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "fim de entrada no meio de um quadro",
            ));
        }
        let linha = linha.trim_end_matches(['\r', '\n']);
        if linha.is_empty() {
            break; // fim dos cabeçalhos
        }
        if let Some((nome, valor)) = linha.split_once(':') {
            if nome.trim().eq_ignore_ascii_case("content-length") {
                comprimento = Some(valor.trim().parse::<usize>().map_err(|_| {
                    std::io::Error::new(std::io::ErrorKind::InvalidData, "Content-Length inválido")
                })?);
            }
            // outros cabeçalhos (Content-Type etc.) são ignorados
        }
    }
    let Some(n) = comprimento else {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "quadro sem Content-Length",
        ));
    };
    if n > CORPO_MAXIMO {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("quadro LSP grande demais ({n} bytes)"),
        ));
    }
    let mut corpo = vec![0u8; n];
    r.read_exact(&mut corpo).await?;
    serde_json::from_slice(&corpo).map(Some).map_err(|e| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("JSON inválido: {e}"),
        )
    })
}

/// Escreve um quadro LSP com `Content-Length` e JSON, e faz flush.
pub async fn escrever_quadro<W: AsyncWrite + Unpin>(w: &mut W, v: &Value) -> std::io::Result<()> {
    let corpo = serde_json::to_vec(v).map_err(|e| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("serialização falhou: {e}"),
        )
    })?;
    w.write_all(format!("Content-Length: {}\r\n\r\n", corpo.len()).as_bytes())
        .await?;
    w.write_all(&corpo).await?;
    w.flush().await
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{duplex, AsyncWriteExt, BufReader};

    #[tokio::test]
    async fn quadro_em_pecas_de_3_bytes() {
        let (mut tx, rx) = duplex(64);
        let tarefa = tokio::spawn(async move {
            let quadro = b"Content-Length: 17\r\n\r\n{\"metodo\":\"ping\"}";
            for pedaco in quadro.chunks(3) {
                tx.write_all(pedaco).await.unwrap();
                tx.flush().await.unwrap();
            }
            tx.shutdown().await.unwrap();
        });
        let mut r = BufReader::new(rx);
        let v = ler_quadro(&mut r).await.unwrap().unwrap();
        assert_eq!(v["metodo"], "ping");
        tarefa.await.unwrap();
    }

    #[tokio::test]
    async fn dois_quadros_seguidos() {
        let (mut tx, rx) = duplex(256);
        tokio::spawn(async move {
            escrever_quadro(&mut tx, &serde_json::json!({"a": 1}))
                .await
                .unwrap();
            escrever_quadro(&mut tx, &serde_json::json!({"b": 2}))
                .await
                .unwrap();
            tx.shutdown().await.unwrap();
        });
        let mut r = BufReader::new(rx);
        let v1 = ler_quadro(&mut r).await.unwrap().unwrap();
        let v2 = ler_quadro(&mut r).await.unwrap().unwrap();
        assert_eq!(v1["a"], 1);
        assert_eq!(v2["b"], 2);
        assert!(ler_quadro(&mut r).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn cabecalho_minusculo_e_extra() {
        let bruto =
            b"content-length: 11\r\ncontent-type: application/vscode-jsonrpc\r\n\r\n{\"valor\":7}";
        let mut r = BufReader::new(&bruto[..]);
        let v = ler_quadro(&mut r).await.unwrap().unwrap();
        assert_eq!(v["valor"], 7);
    }

    #[tokio::test]
    async fn eof_limpo_dara_none() {
        let mut r = BufReader::new(&b""[..]);
        assert!(ler_quadro(&mut r).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn recusa_quadro_gigante() {
        let entrada = b"Content-Length: 999999999999\r\n\r\n{}".to_vec();
        let mut r = tokio::io::BufReader::new(&entrada[..]);
        assert!(ler_quadro(&mut r).await.is_err());
    }

    #[tokio::test]
    async fn recusa_cabecalho_sem_fim() {
        let entrada = vec![b'a'; 20 * 1024];
        let mut r = tokio::io::BufReader::new(&entrada[..]);
        assert!(ler_quadro(&mut r).await.is_err());
    }
}
