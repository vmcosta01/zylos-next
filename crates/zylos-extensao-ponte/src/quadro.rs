//! Quadros do native messaging: tamanho `u32` na ordem da máquina e JSON em UTF-8.

use std::io;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

/// Erros ao ler ou escrever um quadro.
#[derive(Debug, thiserror::Error)]
pub enum ErroQuadro {
    /// O tamanho do quadro não cabe no limite permitido.
    #[error("tamanho do quadro fora do limite: {0} bytes")]
    Tamanho(usize),
    /// Erro de leitura ou escrita no canal (inclui quadro cortado no meio).
    #[error("canal com o navegador: {0}")]
    Io(#[from] io::Error),
}

/// Tamanho máximo de um quadro vindo do navegador.
pub const MAX_DO_NAVEGADOR: usize = 8 * 1024 * 1024;

/// Tamanho máximo de um quadro para o navegador (limite do próprio Chrome).
pub const MAX_PARA_NAVEGADOR: usize = 1024 * 1024;

/// Lê um quadro. Fim limpo antes do tamanho devolve `None`; fim no meio é erro.
pub async fn ler<R: AsyncRead + Unpin>(r: &mut R) -> Result<Option<Vec<u8>>, ErroQuadro> {
    let mut tamanho = [0_u8; 4];
    let lidos = r.read(&mut tamanho).await?;
    if lidos == 0 {
        return Ok(None);
    }
    r.read_exact(&mut tamanho[lidos..]).await?;
    let tamanho = u32::from_ne_bytes(tamanho) as usize;
    if tamanho == 0 || tamanho > MAX_DO_NAVEGADOR {
        return Err(ErroQuadro::Tamanho(tamanho));
    }
    let mut conteudo = vec![0; tamanho];
    r.read_exact(&mut conteudo).await?;
    Ok(Some(conteudo))
}

/// Escreve um quadro. Recusa conteúdo acima de [`MAX_PARA_NAVEGADOR`].
pub async fn escrever<W: AsyncWrite + Unpin>(w: &mut W, json: &[u8]) -> Result<(), ErroQuadro> {
    if json.len() > MAX_PARA_NAVEGADOR {
        return Err(ErroQuadro::Tamanho(json.len()));
    }
    let tamanho = (json.len() as u32).to_ne_bytes();
    w.write_all(&tamanho).await?;
    w.write_all(json).await?;
    w.flush().await?;
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use tokio::io::duplex;

    #[tokio::test]
    async fn ler_e_escrever_fazem_ida_e_volta() {
        let (mut a, mut b) = duplex(1024);
        escrever(&mut a, b"{\"tipo\":\"ola\"}").await.unwrap();
        let lido = ler(&mut b).await.unwrap();
        assert_eq!(lido, Some(b"{\"tipo\":\"ola\"}".to_vec()));
    }

    #[tokio::test]
    async fn ler_fim_limpo_devolve_none() {
        let (a, mut b) = duplex(1024);
        drop(a);
        assert_eq!(ler(&mut b).await.unwrap(), None);
    }

    #[tokio::test]
    async fn ler_fim_no_meio_do_tamanho_e_erro() {
        let (mut a, mut b) = duplex(1024);
        a.write_all(&[1, 2]).await.unwrap();
        drop(a);
        assert!(ler(&mut b).await.is_err());
    }

    #[tokio::test]
    async fn ler_fim_no_meio_do_conteudo_e_erro() {
        let (mut a, mut b) = duplex(1024);
        a.write_all(&10_u32.to_ne_bytes()).await.unwrap();
        a.write_all(b"curto").await.unwrap();
        drop(a);
        assert!(ler(&mut b).await.is_err());
    }

    #[tokio::test]
    async fn ler_tamanho_zero_e_erro() {
        let (mut a, mut b) = duplex(1024);
        a.write_all(&0_u32.to_ne_bytes()).await.unwrap();
        drop(a);
        assert!(ler(&mut b).await.is_err());
    }

    #[tokio::test]
    async fn ler_tamanho_acima_do_maximo_e_erro() {
        let (mut a, mut b) = duplex(1024);
        a.write_all(&((MAX_DO_NAVEGADOR as u32) + 1).to_ne_bytes())
            .await
            .unwrap();
        drop(a);
        assert!(ler(&mut b).await.is_err());
    }

    #[tokio::test]
    async fn escrever_acima_do_maximo_e_recusado() {
        let (mut a, _b) = duplex(1024);
        let json = vec![b'x'; MAX_PARA_NAVEGADOR + 1];
        assert!(escrever(&mut a, &json).await.is_err());
    }

    #[tokio::test]
    async fn escrever_no_limite_e_aceito() {
        let (mut a, mut b) = duplex(MAX_PARA_NAVEGADOR + 4);
        let json = vec![b'x'; MAX_PARA_NAVEGADOR];
        escrever(&mut a, &json).await.unwrap();
        let lido = ler(&mut b).await.unwrap();
        assert_eq!(lido, Some(json));
    }
}
