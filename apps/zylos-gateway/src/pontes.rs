//! F73: as pontes para programas sem API, ligadas ao cofre e ao livro deste gateway. A lógica
//! está em `zylos_ponte`; aqui fica só o que ela pede ao zylos.

use std::path::Path;
use std::sync::Arc;

use serde_json::{json, Value};
use tokio::runtime::Handle;
use zylos_evidence_ledger::AppendRequest;
use zylos_ferramentas::Ferramenta;
use zylos_ponte::ferramentas::Pontes;
use zylos_ponte::oficina::Apoio;

use crate::cofre_tenant::Cofres;
use crate::livro::LivroGateway;

/// Cofre separado do dos bots: `{{cofre:NOME}}` nunca alcança o mapa de pessoas de uma ponte.
const COFRES: &str = "cofres-ponte";

struct ApoioDoGateway {
    cofres: Cofres,
    livro: Arc<LivroGateway>,
    /// A oficina roda em `spawn_blocking`, onde esperar o livro não trava ninguém.
    runtime: Handle,
}

impl Apoio for ApoioDoGateway {
    fn ler_segredo(&self, tenant: &str, nome: &str) -> Result<Option<String>, String> {
        Ok(self.cofres.valores(tenant)?.get(nome).cloned())
    }

    fn guardar_segredo(&self, tenant: &str, nome: &str, valor: &str) -> Result<(), String> {
        self.cofres.guardar(tenant, nome, valor, "ponte")
    }

    fn registrar(&self, tenant: &str, tipo: &str, conteudo: Value) -> Result<(), String> {
        let pedido = AppendRequest {
            evidence_type: tipo.to_string(),
            actor: format!("tenant:{tenant}"),
            description: format!("Ponte: {tipo}"),
            payload: json!({"tenant": tenant, "ponte": conteudo}),
            tags: vec!["ponte".into()],
        };
        self.runtime.block_on(self.livro.anexar(pedido))?;
        Ok(())
    }
}

/// As ferramentas `ponte.*`, com os dados em `<casa>/pontes`. Chame de dentro do runtime.
pub fn ferramentas(
    casa: &Path,
    senha: Option<String>,
    livro: Arc<LivroGateway>,
) -> Vec<Arc<dyn Ferramenta>> {
    let apoio = ApoioDoGateway {
        cofres: Cofres::novo(casa.join(COFRES), senha, casa.join("cofre.senha")),
        livro,
        runtime: Handle::current(),
    };
    zylos_ponte::ferramentas::todas(&Pontes::novas(casa.join("pontes"), Arc::new(apoio)))
}
