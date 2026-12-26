//! Porta da extensão: só em 127.0.0.1, sorteada a cada partida e anotada em `ponte.json`,
//! de onde o programa da ponte lê o endereço e o token.

use std::io;
use std::net::SocketAddr;
use std::path::Path;

use axum::Router;
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;

use super::estado::ExtensaoState;

/// Abre a porta, grava `ponte.json` e atende até `parar`; na saída apaga o arquivo, se ele
/// ainda for desta partida.
pub async fn abrir(app: Router, st: ExtensaoState, parar: CancellationToken) -> io::Result<()> {
    let escuta = TcpListener::bind("127.0.0.1:0").await?;
    let porta = escuta.local_addr()?.port();
    let ligacao = serde_json::json!({ "porta": porta, "token": st.token() }).to_string();
    let arquivo = st.pasta().join("ponte.json");
    std::fs::create_dir_all(st.pasta())?;
    gravar_so_do_dono(&arquivo, &ligacao)?;

    let servico = app.into_make_service_with_connect_info::<SocketAddr>();
    let resultado = axum::serve(escuta, servico)
        .with_graceful_shutdown(parar.cancelled_owned())
        .await;
    if std::fs::read_to_string(&arquivo).is_ok_and(|atual| atual == ligacao) {
        std::fs::remove_file(&arquivo)?;
    }
    resultado
}

/// Grava por troca de arquivo, já com a permissão certa: o token nunca fica legível a outros
/// usuários no Unix. No Windows vale a permissão da pasta de dados do usuário.
fn gravar_so_do_dono(arquivo: &Path, conteudo: &str) -> io::Result<()> {
    let temporario = arquivo.with_extension("tmp");
    let _ = std::fs::remove_file(&temporario);
    let mut opcoes = std::fs::OpenOptions::new();
    opcoes.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut opcoes, 0o600);
    io::Write::write_all(&mut opcoes.open(&temporario)?, conteudo.as_bytes())?;
    std::fs::rename(&temporario, arquivo)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[tokio::test]
    async fn anota_a_porta_que_atende_e_limpa_na_saida() {
        let pasta = tempfile::tempdir().unwrap();
        let st = ExtensaoState::carregar(pasta.path().to_path_buf());
        let arquivo = pasta.path().join("ponte.json");
        let parar = CancellationToken::new();
        let app = Router::new().route("/oi", axum::routing::get(|| async { "oi" }));
        let servidor = tokio::spawn(abrir(app, st.clone(), parar.clone()));

        let texto = loop {
            if let Ok(t) = std::fs::read_to_string(&arquivo) {
                break t;
            }
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        };
        let ligacao: serde_json::Value = serde_json::from_str(&texto).unwrap();
        assert_eq!(ligacao["token"], st.token());
        let url = format!("http://127.0.0.1:{}/oi", ligacao["porta"]);
        let cliente = reqwest::Client::builder().no_proxy().build().unwrap();
        let resposta = cliente.get(url).send().await.unwrap();
        assert_eq!(resposta.text().await.unwrap(), "oi");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let modo = std::fs::metadata(&arquivo).unwrap().permissions().mode();
            assert_eq!(modo & 0o777, 0o600);
        }

        drop(cliente);
        parar.cancel();
        servidor.await.unwrap().unwrap();
        assert!(!arquivo.exists());
    }
}
