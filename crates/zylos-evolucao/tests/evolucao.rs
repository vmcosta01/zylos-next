//! Testes de ponta a ponta do crate, com git de verdade numa pasta temporária.

use std::sync::Arc;

use chrono::{Duration, Utc};
use zylos_evolucao::curador::{self, Contadores, Dono, Regras};
use zylos_evolucao::{
    Acao, Desfecho, ErroEvolucao, Escrita, EstadoProposta, Evolucao, LivroEmMemoria, Mudanca,
    Nivel, Origem, Pastas, Politica, ResumoDiario,
};

fn abrir(nivel: Nivel) -> (tempfile::TempDir, Evolucao, Arc<LivroEmMemoria>) {
    let t = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let livro = Arc::new(LivroEmMemoria::default());
    let ev = Evolucao::abrir(Pastas::na_casa(t.path()), Politica { nivel }, livro.clone())
        .unwrap_or_else(|e| panic!("{e}"));
    (t, ev, livro)
}

fn mudanca(componente: &str, caminho: &str, texto: &str) -> Mudanca {
    Mudanca {
        origem: Origem::automatica(componente),
        motivo: format!("{componente} grava {caminho}"),
        acao: None,
        escritas: vec![Escrita::texto(caminho, texto)],
    }
}

fn ok<T>(r: Result<T, ErroEvolucao>) -> T {
    r.unwrap_or_else(|e| panic!("{e}"))
}

#[tokio::test]
async fn memoria_vira_commit_e_entrada_no_livro() {
    let (_t, ev, livro) = abrir(Nivel::Sozinho);
    let d = ok(ev
        .propor(
            Acao::MemoriaPropria,
            mudanca(
                "revisor-memoria",
                "memoria/correcoes.md",
                "- usar vírgula decimal\n",
            ),
        )
        .await);
    let Desfecho::Aplicada { commit, evidencia } = d else {
        panic!("devia aplicar: {d:?}");
    };
    assert_eq!(commit.arquivos, vec!["memoria/correcoes.md".to_string()]);
    assert_eq!(
        commit.meta.as_ref().and_then(|m| m.acao.as_deref()),
        Some("memoria_propria")
    );
    assert!(evidencia.starts_with("mem-"));
    {
        let entradas = livro.entradas.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(entradas.len(), 1);
        assert_eq!(entradas[0].commit, commit.id);
    }
    assert_eq!(
        ok(ev.conhecimento().ler("memoria/correcoes.md")).as_deref(),
        Some("- usar vírgula decimal\n")
    );
    // Mesmo conteúdo de novo: nada muda, nenhum commit.
    let d = ok(ev
        .propor(
            Acao::MemoriaPropria,
            mudanca(
                "revisor-memoria",
                "memoria/correcoes.md",
                "- usar vírgula decimal\n",
            ),
        )
        .await);
    assert_eq!(d, Desfecho::SemMudanca);
}

#[tokio::test]
async fn tudo_que_mudou_sozinho_volta_com_um_comando() {
    let (_t, ev, livro) = abrir(Nivel::Sozinho);
    let inicio = Utc::now() - Duration::seconds(5);
    ok(ev
        .propor(
            Acao::MemoriaPropria,
            mudanca("revisor-memoria", "memoria/a.md", "a\n"),
        )
        .await);
    ok(ev
        .propor(
            Acao::SkillPropria,
            mudanca("revisor-skills", "skills/somar/SKILL.md", "# somar\n"),
        )
        .await);
    // Uma mudança da própria pessoa não é desfeita.
    let pessoa = Mudanca {
        origem: Origem::Pessoa,
        motivo: "Pessoa anota".into(),
        acao: None,
        escritas: vec![Escrita::texto("wiki/pessoal.md", "minha nota\n")],
    };
    ok(ev.conhecimento().gravar(&pessoa));
    let desfeitos = ok(ev.desfazer_automaticas(inicio).await);
    assert_eq!(desfeitos.len(), 2);
    assert_eq!(ok(ev.conhecimento().ler("memoria/a.md")), None);
    assert_eq!(ok(ev.conhecimento().ler("skills/somar/SKILL.md")), None);
    assert_eq!(
        ok(ev.conhecimento().ler("wiki/pessoal.md")).as_deref(),
        Some("minha nota\n")
    );
    // Rodar de novo não desfaz o desfazer.
    assert!(ok(ev.desfazer_automaticas(inicio).await).is_empty());
    // 2 aplicadas + 2 desfeitas no livro.
    assert_eq!(livro.entradas.lock().map(|g| g.len()).unwrap_or(0), 4);
}

#[tokio::test]
async fn nivel_dois_vira_proposta_e_piso_e_recusado() {
    let (_t, ev, _livro) = abrir(Nivel::Sozinho);
    let d = ok(ev
        .propor(
            Acao::SkillExterna,
            mudanca("assimilador", "skills/fora/SKILL.md", "x\n"),
        )
        .await);
    let Desfecho::Pendente { proposta } = d else {
        panic!("devia pedir: {d:?}");
    };
    assert_eq!(ok(ev.conhecimento().ler("skills/fora/SKILL.md")), None);
    let d = ok(ev.aprovar(&proposta, "victor").await);
    let Desfecho::Aplicada { commit, .. } = d else {
        panic!("devia aplicar: {d:?}");
    };
    assert!(matches!(
        commit.meta.map(|m| m.origem),
        Some(Origem::Aprovada { aprovado_por, .. }) if aprovado_por == "victor"
    ));
    // Aprovar de novo não vale.
    assert!(matches!(
        ev.aprovar(&proposta, "victor").await,
        Err(ErroEvolucao::PropostaDesconhecida(_))
    ));
    let d = ok(ev
        .propor(Acao::Apagar, mudanca("curador", "skills/fora/SKILL.md", ""))
        .await);
    assert!(matches!(d, Desfecho::Recusada { .. }));
    // Rejeitar fica guardado.
    let Desfecho::Pendente { proposta } = ok(ev
        .propor(
            Acao::Alma,
            mudanca("revisor-memoria", "wiki/alma.md", "y\n"),
        )
        .await)
    else {
        panic!("devia pedir");
    };
    let p = ok(ev.rejeitar(&proposta, "victor"));
    assert_eq!(p.estado, EstadoProposta::Rejeitada);
    let todas = ok(ev.propostas());
    assert_eq!(todas.len(), 2);
}

#[tokio::test]
async fn observar_so_propoe() {
    let (_t, ev, livro) = abrir(Nivel::Observar);
    let d = ok(ev
        .propor(
            Acao::MemoriaPropria,
            mudanca("revisor-memoria", "memoria/a.md", "a\n"),
        )
        .await);
    assert!(matches!(d, Desfecho::Pendente { .. }));
    assert!(livro.entradas.lock().map(|g| g.is_empty()).unwrap_or(false));
}

#[tokio::test]
async fn caminho_fora_das_camadas_e_recusado_sem_escrever() {
    let (t, ev, _livro) = abrir(Nivel::Sozinho);
    let r = ev
        .propor(
            Acao::MemoriaPropria,
            Mudanca {
                origem: Origem::automatica("revisor-memoria"),
                motivo: "fuga".into(),
                acao: None,
                escritas: vec![
                    Escrita::texto("memoria/ok.md", "ok\n"),
                    Escrita::texto("../evolucao/heldout/casos.json", "[]"),
                ],
            },
        )
        .await;
    assert!(matches!(r, Err(ErroEvolucao::CaminhoProibido(_))));
    // Nada foi escrito, nem o caminho válido.
    assert_eq!(ok(ev.conhecimento().ler("memoria/ok.md")), None);
    assert!(!t.path().join("evolucao/heldout/casos.json").exists());
}

#[tokio::test]
async fn curador_arquiva_sem_apagar_e_poupa_skill_lida() {
    let (_t, ev, _livro) = abrir(Nivel::Sozinho);
    ok(ev
        .propor(
            Acao::SkillPropria,
            mudanca("revisor-skills", "skills/velha/SKILL.md", "# velha\n"),
        )
        .await);
    ok(ev
        .propor(
            Acao::SkillPropria,
            mudanca("revisor-skills", "skills/lida/SKILL.md", "# lida\n"),
        )
        .await);
    let mut cont = ok(Contadores::abrir(ev.pastas().contadores()));
    let criada = Utc::now() - Duration::days(40);
    cont.criada("velha", Dono::Agente, criada);
    cont.criada("lida", Dono::Agente, criada);
    cont.vista("lida", Utc::now() - Duration::days(1));
    let (rel, m) = curador::planejar(&cont, ev.conhecimento(), Utc::now(), &Regras::default());
    assert_eq!(rel.arquivadas, vec!["velha".to_string()]);
    assert_eq!(rel.paradas, vec!["lida".to_string()]);
    let m = m.unwrap_or_else(|| panic!("devia ter mudança"));
    let d = ok(ev.propor(Acao::Arquivar, m).await);
    assert!(matches!(d, Desfecho::Aplicada { .. }));
    curador::marcar_arquivadas(&mut cont, &rel);
    ok(cont.salvar());
    assert_eq!(ok(ev.conhecimento().ler("skills/velha/SKILL.md")), None);
    let arquivados = ok(ev.conhecimento().listar("arquivo/skills"));
    assert_eq!(arquivados.len(), 1);
    assert!(arquivados[0].ends_with("/SKILL.md"));
    assert!(ok(ev.conhecimento().ler("skills/lida/SKILL.md")).is_some());
    let reaberto = ok(Contadores::abrir(ev.pastas().contadores()));
    assert!(reaberto.ficha("velha").is_some_and(|f| f.arquivada));
}

#[tokio::test]
async fn resumo_do_dia_mostra_o_que_mudou_sozinho() {
    let (_t, ev, _livro) = abrir(Nivel::Sozinho);
    ok(ev
        .propor(
            Acao::MemoriaPropria,
            mudanca("revisor-memoria", "memoria/a.md", "a\n"),
        )
        .await);
    let _ = ok(ev
        .propor(
            Acao::Plugin,
            mudanca("assimilador", "skills/p/SKILL.md", "p\n"),
        )
        .await);
    let hoje = Utc::now().date_naive();
    let r = ok(ResumoDiario::montar(&ev, hoje, &Utc));
    assert_eq!(r.sozinhas.len(), 1);
    assert_eq!(r.pendentes, 1);
    let md = r.para_markdown();
    assert!(md.contains("Fiz sozinho"));
    assert!(md.contains("1 proposta(s)"));
    assert!(md.contains("US$ 0.0000 de US$ 0.30"));
}
