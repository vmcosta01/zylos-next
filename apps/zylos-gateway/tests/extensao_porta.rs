//! Porta da extensão (F87.1): anota em `ponte.json` a porta que atende em 127.0.0.1 e apaga o
//! arquivo na saída. Fica fora de `src/` porque chama a própria porta pela rede, e o teste de
//! fiação do recibo (zylos-egress) não deve ver essa chamada local como saída de dados.

use axum::Router;
use tokio_util::sync::CancellationToken;
use zylos_gateway::extensao::estado::ExtensaoState;
use zylos_gateway::extensao::porta::abrir;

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
