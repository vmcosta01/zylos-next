//! Instala, atualiza e tira a extensão deste computador.

use std::io;

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use zylos_extensao_ponte::instalar::{self, DoSistema, Pacote};
use zylos_extensao_ponte::repasse::Pastas;

use super::acesso::recusar;
use super::com_estado;
use super::estado::ExtensaoState;

/// Copia a extensão para a pasta de dados e devolve a pasta que a pessoa abre no navegador.
pub(super) async fn post_instalar(State(st): State<ExtensaoState>) -> Response {
    let pastas = pastas(&st);
    let pasta = pastas.arquivos.clone();
    let feito = fora_do_tokio(move || {
        let pacote = pacote()?;
        if !pacote.existe() {
            return Ok(false);
        }
        instalar::instalar(&pacote, &pastas, &DoSistema).map(|()| true)
    });
    match feito.await {
        Ok(true) => Json(serde_json::json!({ "pasta": pasta })).into_response(),
        Ok(false) => {
            let frase = "esta instalação do zylos não traz a extensão do navegador";
            recusar(StatusCode::NOT_FOUND, "sem_pacote", frase)
        }
        Err(e) => {
            let frase = format!("não consegui instalar: {e}");
            recusar(StatusCode::INTERNAL_SERVER_ERROR, "instalar", &frase)
        }
    }
}

/// Desliga a extensão e apaga os arquivos dela.
pub(super) async fn post_desinstalar(State(st): State<ExtensaoState>) -> Response {
    let desligada = st.desligar();
    let pastas = pastas(&st);
    let removida = fora_do_tokio(move || instalar::remover(&pastas, &DoSistema)).await;
    let feito = desligada.and(removida.map_err(|e| format!("não consegui tirar tudo: {e}")));
    com_estado(&st, feito, StatusCode::INTERNAL_SERVER_ERROR)
}

/// Na partida: se o zylos veio com outra versão da extensão instalada, troca os arquivos.
pub async fn atualizar(st: ExtensaoState) -> io::Result<()> {
    let pastas = pastas(&st);
    fora_do_tokio(move || {
        let pacote = pacote()?;
        if pacote.existe() && pacote.e_outra_versao(&pastas)? {
            instalar::instalar(&pacote, &pastas, &DoSistema)?;
        }
        Ok(())
    })
    .await
}

fn pastas(st: &ExtensaoState) -> Pastas {
    Pastas::na(st.pasta().to_path_buf())
}

/// O que veio junto deste programa.
fn pacote() -> io::Result<Pacote> {
    let programa = std::env::current_exe()?;
    let pasta = programa.parent().unwrap_or(&programa);
    Ok(Pacote::ao_lado_de(pasta))
}

async fn fora_do_tokio<T: Send + 'static>(
    tarefa: impl FnOnce() -> io::Result<T> + Send + 'static,
) -> io::Result<T> {
    tokio::task::spawn_blocking(tarefa)
        .await
        .unwrap_or_else(|e| Err(io::Error::other(e)))
}
