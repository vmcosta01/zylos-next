//! F16 (auditoria): teto de documentos CRDT por tenant. Arquivo próprio porque o teto vem do
//! ambiente (`ZYLOS_CRDT_DOCS_POR_TENANT`), que é do processo inteiro.

mod crdt_common;

use crdt_common::TestServer;

async fn abre(server: &TestServer, doc: &str) -> Result<(), u16> {
    match tokio_tungstenite::connect_async(server.url(doc)).await {
        Ok((ws, _)) => {
            // Mantém a sala viva enquanto o teste roda.
            std::mem::forget(ws);
            Ok(())
        }
        Err(tokio_tungstenite::tungstenite::Error::Http(r)) => Err(r.status().as_u16()),
        Err(e) => panic!("{e}"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cada_tenant_tem_teto_de_documentos() {
    std::env::set_var("ZYLOS_CRDT_DOCS_POR_TENANT", "2");
    let server = TestServer::start(None).await;
    assert_eq!(abre(&server, "a").await, Ok(()));
    assert_eq!(abre(&server, "b").await, Ok(()));
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    // Um terceiro documento novo passa do teto.
    assert_eq!(abre(&server, "c").await, Err(429));
    // Reabrir um que já existe continua valendo.
    assert_eq!(abre(&server, "a").await, Ok(()));
    server.stop();
}
