//! F18.1: pasta de dados única do gateway.
//!
//! Todos os bancos e pastas que o gateway guarda ficam em [`zylos_pensar::casa_zylos`]
//! (`ZYLOS_DADOS`, senão `~/.zylos`). Antes, metade ia para `data/` relativo ao diretório
//! atual (e mudava de lugar conforme de onde o gateway subia) e metade ficava em memória.
//! Cada banco ainda aceita a própria variável (`ZYLOS_APPROVALS_DB` etc.) para quem já usa.

use std::path::PathBuf;

type Ambiente<'a> = &'a dyn Fn(&str) -> Option<String>;

fn caminho_em(amb: Ambiente, nome: &str) -> PathBuf {
    let p = zylos_pensar::casa_zylos(amb).join(nome);
    if let Some(mae) = p.parent() {
        let _ = std::fs::create_dir_all(mae);
    }
    p
}

fn definida(amb: Ambiente, var: &str) -> Option<String> {
    amb(var).filter(|v| !v.trim().is_empty())
}

fn caminho_ou_em(amb: Ambiente, var: &str, nome: &str) -> String {
    definida(amb, var).unwrap_or_else(|| caminho_em(amb, nome).to_string_lossy().into_owned())
}

fn sqlite_ou_em(amb: Ambiente, var: &str, nome: &str) -> String {
    definida(amb, var).unwrap_or_else(|| format!("sqlite:{}", caminho_em(amb, nome).display()))
}

/// `<pasta de dados>/<nome>`, com a pasta-mãe criada.
pub fn caminho(nome: &str) -> PathBuf {
    caminho_em(&crate::bots_api::ambiente, nome)
}

/// A variável `var` quando definida; senão `<pasta de dados>/<nome>`.
pub fn caminho_ou(var: &str, nome: &str) -> String {
    caminho_ou_em(&crate::bots_api::ambiente, var, nome)
}

/// Igual a [`caminho_ou`], na forma `sqlite:<arquivo>` que os bancos em sqlx pedem.
pub fn sqlite_ou(var: &str, nome: &str) -> String {
    sqlite_ou_em(&crate::bots_api::ambiente, var, nome)
}

/// Abre os bancos do gateway na pasta de dados (F18.2: nenhum em memória). O `main` usa isto, e
/// o teste de reinício abre duas vezes para conferir que nada some.
pub async fn abrir_bancos() -> anyhow::Result<(
    zylos_swarm_orchestrator::SwarmOrchestrator,
    crate::ApiHandles,
)> {
    use std::sync::Arc;
    use zylos_agent_shield::{AgentShield, ShieldConfig};
    use zylos_browser_takeover::TakeoverStore;
    use zylos_goals::GoalStore;
    use zylos_memory_sync::MemoryStore;
    use zylos_personalities::PersonalityRegistry;
    use zylos_swarm_orchestrator::SwarmOrchestrator;
    // F18.1/18.2: tudo na pasta de dados (`ZYLOS_DADOS`, senão ~/.zylos); nada some ao reiniciar.
    tracing::info!(pasta = %caminho("").display(), "pasta de dados");

    // Swarm Orchestrator — task/crew scheduling
    let swarm_path = sqlite_ou("ZYLOS_SWARM_DB", "enxame.db");
    let swarm = SwarmOrchestrator::open(&swarm_path)
        .await
        .map_err(|e| anyhow::anyhow!("swarm init: {}", e))?;
    tracing::info!("Swarm orchestrator initialized ({})", swarm_path);

    // --- Initialize dedicated API stores (async, Send+Sync wrappers) ---
    let goals_path = caminho_ou("ZYLOS_GOALS_DB", "metas.db");
    let goals_store = GoalStore::open(std::path::Path::new(&goals_path))
        .map_err(|e| anyhow::anyhow!("goals init: {}", e))?;
    tracing::info!("Goals store initialized ({})", goals_path);

    // Notas por Space (`ZYLOS_MEMORY_DB`).
    let memory_path = sqlite_ou("ZYLOS_MEMORY_DB", "memoria.db");
    let memory_store = MemoryStore::open(&memory_path)
        .await
        .map_err(|e| anyhow::anyhow!("memory init: {}", e))?;
    tracing::info!("Memory store initialized ({})", memory_path);

    let personalities_path = sqlite_ou("ZYLOS_PERSONALITIES_DB", "personalidades.db");
    let personalities_registry = PersonalityRegistry::open(&personalities_path)
        .await
        .map_err(|e| anyhow::anyhow!("personalities init: {}", e))?;
    tracing::info!(
        "Personalities registry initialized ({})",
        personalities_path
    );

    let shield_path = sqlite_ou("ZYLOS_SHIELD_DB", "sentinela.db");
    let shield = AgentShield::new(ShieldConfig::default(), Some(&shield_path))
        .await
        .map_err(|e| anyhow::anyhow!("shield init: {}", e))?;
    let takeover_path = caminho_ou("ZYLOS_TAKEOVER_DB", "takeover.db");
    let takeover_store = TakeoverStore::open(std::path::Path::new(&takeover_path))
        .map_err(|e| anyhow::anyhow!("takeover store init: {}", e))?;
    tracing::info!("Sentinel subsystems initialized ({shield_path}, {takeover_path})");

    // F14.4: livro de evidências persistente, com a chave de assinatura no cofre.
    let livro = crate::livro::LivroGateway::do_ambiente(&crate::bots_api::ambiente)
        .await
        .map_err(|e| anyhow::anyhow!("livro de evidências: {}", e))?;
    tracing::info!(chave = %livro.chave_publica(), "livro de evidências aberto");

    let handles = crate::ApiHandles {
        goals: Arc::new(crate::goals_api::GoalsHandleInner { store: goals_store }),
        memory: Arc::new(crate::memory_api::MemoryHandleInner {
            store: memory_store,
        }),
        personalities: Arc::new(crate::personalities_api::PersonalitiesHandleInner {
            registry: personalities_registry,
        }),
        sentinel: Arc::new(crate::sentinel_api::SentinelHandleInner {
            shield,
            takeover: takeover_store,
        }),
        evidence: Arc::new(livro),
    };
    Ok((swarm, handles))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn tudo_vai_para_a_pasta_de_dados() {
        let d = tempfile::tempdir().unwrap();
        let raiz = d.path().to_string_lossy().into_owned();
        let sem_var = |k: &str| (k == "ZYLOS_DADOS").then(|| raiz.clone());
        let p = caminho_em(&sem_var, "sub/x.db");
        assert_eq!(p, d.path().join("sub/x.db"));
        assert!(d.path().join("sub").is_dir(), "cria a pasta-mãe");
        assert_eq!(
            sqlite_ou_em(&sem_var, "ZYLOS_X_DB", "y.db"),
            format!("sqlite:{}", d.path().join("y.db").display())
        );
        assert_eq!(
            caminho_ou_em(&sem_var, "ZYLOS_X_DB", "pasta"),
            d.path().join("pasta").to_string_lossy()
        );
        let com_var = |k: &str| match k {
            "ZYLOS_DADOS" => Some(raiz.clone()),
            "ZYLOS_X_DB" => Some("sqlite:outro.db".into()),
            _ => None,
        };
        assert_eq!(
            sqlite_ou_em(&com_var, "ZYLOS_X_DB", "y.db"),
            "sqlite:outro.db"
        );
        // Sem ZYLOS_DADOS, a casa de sempre.
        let so_home = |k: &str| (k == "HOME").then(|| raiz.clone());
        assert_eq!(caminho_em(&so_home, "a"), d.path().join(".zylos/a"));
    }
}
