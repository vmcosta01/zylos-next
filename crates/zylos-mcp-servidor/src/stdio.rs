//! Transporte stdio (F27.2): uma mensagem JSON-RPC por linha na entrada e na saída.
//!
//! Cada pedido roda na própria tarefa (uma chamada esperando aprovação não segura `ping` nem
//! outras chamadas); uma tarefa só escreve na saída, então as linhas nunca se misturam. Na
//! saída vai só o protocolo: log é com `tracing`, que o chamador manda para o stderr.

use std::sync::Arc;

use serde_json::Value;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use crate::{codigo, erro, receber, tipo, tratar, Backend, ErroMcp, Sessao, Tipo};

/// Atende um cliente MCP até a entrada fechar. As chamadas em curso são canceladas no fim.
pub async fn servir<R, W>(b: Arc<dyn Backend>, entrada: R, saida: W) -> std::io::Result<()>
where
    R: AsyncRead + Unpin + Send + 'static,
    W: AsyncWrite + Unpin + Send + 'static,
{
    let sessao = Sessao::nova("stdio");
    let (tx, mut rx) = mpsc::unbounded_channel::<Value>();
    let escritor = tokio::spawn(async move {
        let mut saida = saida;
        while let Some(m) = rx.recv().await {
            let mut linha = m.to_string();
            linha.push('\n');
            if saida.write_all(linha.as_bytes()).await.is_err() || saida.flush().await.is_err() {
                break;
            }
        }
    });
    let fim = CancellationToken::new();
    let mut tarefas = tokio::task::JoinSet::new();
    let mut linhas = BufReader::new(entrada).lines();
    while let Some(linha) = linhas.next_line().await? {
        let linha = linha.trim();
        if linha.is_empty() {
            continue;
        }
        let msg: Value = match serde_json::from_str(linha) {
            Ok(v) => v,
            Err(e) => {
                let _ = tx.send(erro(
                    &Value::Null,
                    &ErroMcp::novo(codigo::PARSE, format!("JSON inválido: {e}")),
                ));
                continue;
            }
        };
        // Lote (2025-03-26): cada item como se viesse sozinho.
        let itens = match msg {
            Value::Array(v) => v,
            outro => vec![outro],
        };
        for m in itens {
            match tipo(&m) {
                Tipo::Pedido => {
                    let (b, s, tx) = (b.clone(), sessao.clone(), tx.clone());
                    let c = fim.child_token();
                    tarefas.spawn(async move {
                        let r = tratar(b.as_ref(), &s, m, tx.clone(), c).await;
                        let _ = tx.send(r);
                    });
                }
                Tipo::Notificacao | Tipo::Resposta => receber(&sessao, &m),
                Tipo::Invalida => {
                    let id = m.get("id").cloned().unwrap_or(Value::Null);
                    let _ = tx.send(erro(
                        &id,
                        &ErroMcp::novo(codigo::PEDIDO_INVALIDO, "mensagem JSON-RPC inválida"),
                    ));
                }
            }
        }
        // Limpa as tarefas que já acabaram.
        while tarefas.try_join_next().is_some() {}
    }
    // A entrada fechou: o cliente foi embora.
    fim.cancel();
    sessao.cancelar_tudo();
    while tarefas.join_next().await.is_some() {}
    drop(tx);
    let _ = escritor.await;
    Ok(())
}
