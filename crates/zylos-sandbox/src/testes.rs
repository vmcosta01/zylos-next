//! Ajuda para testes que dependem do ambiente (Docker).
//!
//! Sem Docker, o teste imprime `pulando: ...` e retorna verde. Com
//! `ZYLOS_EXIGIR_DOCKER=1` (job `test-docker` do CI), a falta do Docker vira
//! falha, para que uma regressão no ambiente não fique escondida.

use crate::docker_sandbox::{DockerConfig, DockerSandbox};

/// `ZYLOS_EXIGIR_DOCKER=1` transforma o pulo em falha.
pub fn docker_obrigatorio() -> bool {
    std::env::var("ZYLOS_EXIGIR_DOCKER").as_deref() == Ok("1")
}

/// O daemon do Docker responde e roda contêineres Linux? (No Windows o Docker pode estar
/// em modo Windows: responde ao ping, mas não baixa as imagens Linux dos testes.)
pub async fn docker_responde() -> bool {
    match DockerSandbox::new(DockerConfig::default()) {
        Ok(s) => {
            s.ping().await.is_ok()
                && s.os_type()
                    .await
                    .ok()
                    .flatten()
                    .is_some_and(|so| so.eq_ignore_ascii_case("linux"))
        }
        Err(_) => false,
    }
}

/// Decide se um teste que precisa de Docker roda. Devolve `false` quando deve
/// pular; entra em pânico quando o Docker é obrigatório e não responde.
pub async fn pode_usar_docker(teste: &str) -> bool {
    if docker_responde().await {
        return true;
    }
    if docker_obrigatorio() {
        panic!("{teste}: ZYLOS_EXIGIR_DOCKER=1, mas o Docker não responde com contêineres Linux");
    }
    eprintln!("pulando {teste}: Docker indisponível ou sem contêineres Linux");
    false
}

/// Pula o teste (com mensagem) quando o Docker não está disponível.
///
/// ```ignore
/// #[tokio::test]
/// async fn usa_docker() {
///     zylos_sandbox::exige_docker!();
///     // ...
/// }
/// ```
#[macro_export]
macro_rules! exige_docker {
    () => {
        if !$crate::testes::pode_usar_docker(module_path!()).await {
            return;
        }
    };
}
