//! F18.2: meta, personalidade, tarefa do enxame e livro de evidências sobrevivem a um reinício.
//! Abre os bancos do gateway na mesma pasta de dados duas vezes, como dois `main` seguidos.

use zylos_gateway::dados::abrir_bancos;
use zylos_goals::{Goal, GoalStatus, Priority};
use zylos_personalities::{Division, PersonalityProfile};
use zylos_swarm_orchestrator::Task;

#[tokio::test(flavor = "multi_thread")]
async fn bancos_sobrevivem_ao_reinicio() {
    let d = tempfile::tempdir().unwrap();
    // Este binário de teste só tem este teste: mexer no ambiente aqui não afeta outros.
    std::env::set_var("ZYLOS_DADOS", d.path());
    std::env::set_var("ZYLOS_COFRE_SENHA", "senha-do-teste-de-reinicio");
    for v in [
        "ZYLOS_SWARM_DB",
        "ZYLOS_GOALS_DB",
        "ZYLOS_MEMORY_DB",
        "ZYLOS_PERSONALITIES_DB",
        "ZYLOS_SHIELD_DB",
        "ZYLOS_TAKEOVER_DB",
        "ZYLOS_EVIDENCIAS_DB",
        "ZYLOS_COFRE_DB",
    ] {
        std::env::remove_var(v);
    }

    let agora = chrono::Utc::now();
    let meta = Goal {
        id: "meta-1".into(),
        title: "Lançar a 2.0".into(),
        description: None,
        owner: Some("victor".into()),
        status: GoalStatus::Active,
        priority: Priority::High,
        created_at: agora,
        updated_at: agora,
        due_date: None,
        parent_goal_id: None,
        tags: vec![],
    };
    let perfil = PersonalityProfile::new("revisora", "Revisora", Division::Engineering);
    let tarefa = Task::new("revisar", "revisar o PR");
    let chave = {
        let (enxame, h) = abrir_bancos().await.unwrap();
        h.goals.store.create_goal(&meta).await.unwrap();
        h.personalities.registry.create(&perfil).await.unwrap();
        enxame.add_task(&tarefa).await.unwrap();
        h.evidence.chave_publica()
    };

    let (enxame, h) = abrir_bancos().await.unwrap();
    assert_eq!(
        h.goals.store.get_goal("meta-1").await.unwrap().title,
        "Lançar a 2.0"
    );
    assert!(h
        .personalities
        .registry
        .get_by_slug("revisora")
        .await
        .unwrap()
        .is_some());
    assert!(enxame.get_task(&tarefa.id).await.unwrap().is_some());
    assert_eq!(
        h.evidence.chave_publica(),
        chave,
        "a chave do livro vem do cofre"
    );
    for banco in [
        "enxame.db",
        "metas.db",
        "personalidades.db",
        "sentinela.db",
        "takeover.db",
    ] {
        assert!(d.path().join(banco).is_file(), "{banco} na pasta de dados");
    }
}
