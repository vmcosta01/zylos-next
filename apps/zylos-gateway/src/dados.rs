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

/// Nomes antigos (em `data/`, relativo ao diretório de onde o gateway subia) e os novos, na
/// pasta de dados. Sentinela, takeover e livro ficavam em memória.
pub const LEGADO: &[(&str, &str)] = &[
    ("analytics.db", "analytics.db"),
    ("revoked.db", "revogados.db"),
    ("files", "arquivos"),
    ("approvals.db", "aprovacoes.db"),
    ("spaces.db", "spaces.db"),
    ("failures.db", "falhas.db"),
    ("channels.db", "canais.db"),
    ("crdt.db", "crdt.db"),
    ("memory.db", "memoria.db"),
    ("swarm.db", "enxame.db"),
    ("reactions.db", "reacoes.db"),
    ("relay.db", "relay.db"),
    ("skills", "contratos-skills"),
    ("threads.db", "threads.db"),
    ("goals.db", "metas.db"),
    ("personalities.db", "personalidades.db"),
];

fn mover(de: &std::path::Path, para: &std::path::Path) -> std::io::Result<()> {
    if let Some(mae) = para.parent() {
        std::fs::create_dir_all(mae)?;
    }
    std::fs::rename(de, para)
}

/// F18.1: traz os bancos de instalações antigas (`<antiga>/<nome antigo>`) para a pasta de
/// dados com o nome novo, uma vez. Nada é sobrescrito: se o novo já existe, o antigo fica onde
/// está. Os `-wal`/`-shm` do SQLite vão junto. Devolve os nomes novos que foram movidos.
pub fn migrar_legado(antiga: &std::path::Path, dados: &std::path::Path) -> Vec<String> {
    let mut movidos = Vec::new();
    for (velho, novo) in LEGADO {
        let de = antiga.join(velho);
        let para = dados.join(novo);
        if !de.exists() || para.exists() || de == para {
            continue;
        }
        match mover(&de, &para) {
            Ok(()) => {
                for sufixo in ["-wal", "-shm"] {
                    let de_x = antiga.join(format!("{velho}{sufixo}"));
                    if de_x.exists() {
                        let _ = mover(&de_x, &dados.join(format!("{novo}{sufixo}")));
                    }
                }
                movidos.push((*novo).to_string());
            }
            Err(e) => {
                tracing::warn!(de = %de.display(), erro = %e, "não deu para mover banco antigo")
            }
        }
    }
    movidos
}

/// [`migrar_legado`] a partir de `./data` (onde as versões antigas guardavam), para a pasta de
/// dados atual. O `main` chama antes de abrir qualquer banco.
pub fn migrar_legado_do_ambiente() {
    let dados = zylos_pensar::casa_zylos(&crate::bots_api::ambiente);
    let Ok(cwd) = std::env::current_dir() else {
        return;
    };
    let movidos = migrar_legado(&cwd.join("data"), &dados);
    if !movidos.is_empty() {
        tracing::info!(?movidos, pasta = %dados.display(), "bancos da versão antiga trazidos para a pasta de dados");
    }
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
    // F23.2: na primeira vez o registro recebe as personalidades padrão.
    match personalities_registry.seed_defaults().await {
        Ok(n) if n > 0 => tracing::info!(semeadas = n, "Personalidades padrão gravadas"),
        Ok(_) => {}
        Err(e) => tracing::warn!(erro = %e, "não deu para gravar as personalidades padrão"),
    }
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
    let livro = Arc::new(livro);
    // F54.3: os recibos de saída (JSONL gravado antes de cada envio) entram no livro na
    // partida e depois a cada minuto.
    {
        let livro = livro.clone();
        let caminho = caminho(crate::livro::RECIBOS_SAIDA);
        tokio::spawn(async move {
            let mut relogio = tokio::time::interval(std::time::Duration::from_secs(60));
            let mut cursor = crate::livro::CursorRecibos::default();
            loop {
                relogio.tick().await;
                match livro
                    .espelhar_recibos_saida_desde(&caminho, &mut cursor)
                    .await
                {
                    Ok(_) => crate::saude::anotar_verificacao(
                        crate::saude::RECIBOS_SAIDA,
                        zylos_sentinel::marcador::Estado::Verificou { ok: true },
                    ),
                    Err(e) => {
                        tracing::error!("recibos de saída não entraram no livro: {e}");
                        crate::saude::anotar_verificacao(
                            crate::saude::RECIBOS_SAIDA,
                            zylos_sentinel::marcador::Estado::NaoVerificou {
                                motivo: e.to_string(),
                            },
                        );
                    }
                }
            }
        });
    }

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
        evidence: livro.clone(),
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

    #[test]
    fn bancos_antigos_vem_para_a_pasta_de_dados_sem_sobrescrever() {
        let d = tempfile::tempdir().unwrap();
        let antiga = d.path().join("data");
        let dados = d.path().join("novos");
        std::fs::create_dir_all(antiga.join("skills")).unwrap();
        std::fs::write(antiga.join("memory.db"), "notas").unwrap();
        std::fs::write(antiga.join("memory.db-wal"), "wal").unwrap();
        std::fs::write(antiga.join("skills/a.json"), "{}").unwrap();
        std::fs::write(antiga.join("approvals.db"), "velho").unwrap();
        std::fs::create_dir_all(&dados).unwrap();
        std::fs::write(dados.join("aprovacoes.db"), "novo").unwrap();

        let mut movidos = migrar_legado(&antiga, &dados);
        movidos.sort();
        assert_eq!(movidos, ["contratos-skills", "memoria.db"]);
        assert_eq!(
            std::fs::read_to_string(dados.join("memoria.db")).unwrap(),
            "notas"
        );
        assert_eq!(
            std::fs::read_to_string(dados.join("memoria.db-wal")).unwrap(),
            "wal"
        );
        assert!(dados.join("contratos-skills/a.json").is_file());
        // O novo já existia: fica, e o antigo não some.
        assert_eq!(
            std::fs::read_to_string(dados.join("aprovacoes.db")).unwrap(),
            "novo"
        );
        assert!(antiga.join("approvals.db").exists());
        // Segunda vez não faz nada.
        assert!(migrar_legado(&antiga, &dados).is_empty());
    }

    #[test]
    fn legado_na_mesma_pasta_renomeia_no_lugar() {
        // Docker: ZYLOS_DADOS=/var/lib/zylos/data e o diretório é /var/lib/zylos.
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("swarm.db"), "x").unwrap();
        std::fs::write(d.path().join("crdt.db"), "y").unwrap();
        assert_eq!(migrar_legado(d.path(), d.path()), ["enxame.db"]);
        assert!(d.path().join("enxame.db").is_file());
        assert!(d.path().join("crdt.db").is_file());
    }
}
