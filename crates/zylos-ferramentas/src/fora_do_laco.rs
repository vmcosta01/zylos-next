//! Trabalho bloqueante das ferramentas (andar por pastas, ler e converter arquivos) fora das
//! threads do tokio. Direto no `async`, uma pasta grande segurava o laço por segundos: outras
//! execuções paravam, e o prazo e o cancelamento da ferramenta não valiam.

use tokio_util::sync::CancellationToken;

use crate::ErroFerramenta;

/// Roda `f` numa thread de bloqueio. O token que `f` recebe é cancelado junto com `cancelar` e
/// também quando este future é largado (prazo estourado): `f` deve conferi-lo a cada volta.
pub(crate) async fn fora_do_laco<T, F>(
    cancelar: &CancellationToken,
    f: F,
) -> Result<T, ErroFerramenta>
where
    F: FnOnce(&CancellationToken) -> Result<T, ErroFerramenta> + Send + 'static,
    T: Send + 'static,
{
    let filho = cancelar.child_token();
    let _largou = filho.clone().drop_guard();
    tokio::task::spawn_blocking(move || f(&filho))
        .await
        .map_err(|e| ErroFerramenta::falhou(format!("o trabalho parou no meio: {e}")))?
}

/// `Err(Cancelada)` quando o token já foi cancelado.
pub(crate) fn conferir(cancelar: &CancellationToken) -> Result<(), ErroFerramenta> {
    if cancelar.is_cancelled() {
        return Err(ErroFerramenta::Cancelada);
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use std::sync::mpsc;
    use std::time::Duration;

    use super::*;

    const ESPERA: Duration = Duration::from_secs(20);

    /// Com uma thread só no runtime, o trabalho bloqueante espera um sinal que só outra tarefa
    /// do mesmo runtime manda: se ele segurasse o laço, o sinal nunca chegaria.
    #[tokio::test(flavor = "current_thread")]
    async fn o_laco_anda_durante_o_trabalho() {
        let (manda, recebe) = mpsc::channel();
        let (comecou, espera) = tokio::sync::oneshot::channel();
        tokio::spawn(async move {
            espera.await.unwrap();
            manda.send(42).unwrap();
        });
        let r = fora_do_laco(&CancellationToken::new(), move |_| {
            comecou.send(()).unwrap();
            recebe
                .recv_timeout(ESPERA)
                .map_err(|e| ErroFerramenta::falhou(e.to_string()))
        })
        .await;
        assert_eq!(r.unwrap(), 42);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn largar_o_future_cancela_o_trabalho() {
        let (comecou, espera) = tokio::sync::oneshot::channel();
        let (manda, recebe) = tokio::sync::oneshot::channel();
        let fora = CancellationToken::new();
        let f = fora_do_laco(&fora, move |t| {
            comecou.send(()).unwrap();
            let limite = std::time::Instant::now() + ESPERA;
            while !t.is_cancelled() && std::time::Instant::now() < limite {
                std::thread::sleep(Duration::from_millis(2));
            }
            manda.send(t.is_cancelled()).unwrap();
            Ok(())
        });
        tokio::select! {
            _ = f => panic!("o trabalho só termina cancelado"),
            r = espera => r.unwrap(),
        }
        assert!(recebe.await.unwrap());
        assert!(!fora.is_cancelled(), "o token de quem chamou não muda");
    }
}
