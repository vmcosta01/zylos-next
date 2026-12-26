//! Sobe o servidor do PJe simulado em 127.0.0.1 e guarda o endereço.
//! O Drop aborta a tarefa do servidor quando o simulado sai de uso.

use crate::cenario::Cenario;
use crate::estado::{Estado, Relatorio};
use crate::rotas;
use std::sync::{Arc, Mutex};
use tokio::task::JoinHandle;

pub struct PjeSimulado {
    endereco: String,
    estado: Arc<Mutex<Estado>>,
    tarefa: JoinHandle<()>,
}

impl PjeSimulado {
    pub async fn subir(cenario: Cenario, porta: u16) -> std::io::Result<PjeSimulado> {
        let estado = Arc::new(Mutex::new(Estado::novo(cenario)));
        let app = rotas::rotas(estado.clone());
        let listener = tokio::net::TcpListener::bind(("127.0.0.1", porta)).await?;
        let endereco = format!("http://127.0.0.1:{}", listener.local_addr()?.port());
        let tarefa = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Ok(PjeSimulado {
            endereco,
            estado,
            tarefa,
        })
    }

    pub fn endereco(&self) -> &str {
        &self.endereco
    }

    pub fn digitar_senha_do_token(&self, certa: bool) {
        let mut e = self.estado.lock().unwrap_or_else(|err| err.into_inner());
        let quando = chrono::Utc::now().naive_utc() - chrono::Duration::hours(3);
        e.digitar_senha(certa, quando);
    }

    pub fn relatorio(&self) -> Relatorio {
        let e = self.estado.lock().unwrap_or_else(|err| err.into_inner());
        e.relatorio()
    }
}

impl Drop for PjeSimulado {
    fn drop(&mut self) {
        self.tarefa.abort();
    }
}
