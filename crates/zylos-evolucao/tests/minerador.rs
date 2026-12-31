//! 33.5: falha real repetida vira caso hermético; o replay mede o harness de agora.

use zylos_agente::{EstadoExecucao, MotivoFim};
use zylos_evolucao::minerador::{minerar, pasta_casos, saude, separado, ReplayHermetico};
use zylos_evolucao::portao::{Avaliador, Candidato, Regras, Superficie};
use zylos_evolucao::Pastas;
use zylos_pensar::conversa::{Mensagem, Parte};
use zylos_regressao::{carregar_casos, pasta_padrao, repetir};

async fn falhas_iguais(id_caso: &str, n: usize) -> Vec<zylos_agente::Execucao> {
    let casos = carregar_casos(&pasta_padrao()).unwrap();
    let c = &casos.iter().find(|(_, c)| c.id == id_caso).unwrap().1;
    let mut v = Vec::new();
    for i in 0..n {
        let mut e = repetir(c).await;
        e.id = format!("exec-{i}");
        v.push(e);
    }
    v
}

#[tokio::test(flavor = "multi_thread")]
async fn grupo_repetido_vira_caso_uma_vez_so() {
    let dir = tempfile::tempdir().unwrap();
    let pastas = Pastas::na_casa(dir.path());
    let perfis = zylos_ferramentas::Registro::novo();
    let r = Regras::default();

    // Uma falha só não é padrão.
    let uma = falhas_iguais("0008-laco-repetido-para", 1).await;
    let m = minerar(&uma, &perfis, &pastas, &r).await.unwrap();
    assert!(m.novos.is_empty(), "{m:?}");
    assert!(m.ignorados[0].motivo.contains("mínimo"), "{m:?}");

    // Duas iguais viram um caso, no lado que o hash manda.
    let duas = falhas_iguais("0008-laco-repetido-para", 2).await;
    let m = minerar(&duas, &perfis, &pastas, &r).await.unwrap();
    assert_eq!(m.novos.len(), 1, "{m:?}");
    let n = &m.novos[0];
    assert_eq!(n.suporte, 2);
    assert_eq!(n.separado, separado(&n.assinatura));
    let pasta = if n.separado {
        pastas.heldout()
    } else {
        pasta_casos(&pastas)
    };
    assert!(n.caminho.starts_with(&pasta) && n.caminho.exists());
    let caso: zylos_regressao::Caso =
        serde_json::from_str(&std::fs::read_to_string(&n.caminho).unwrap()).unwrap();
    assert!(
        !caso.falhou_antes.is_empty(),
        "fail-to-pass sem falha de antes"
    );
    assert_eq!(
        caso.origem.assinatura_falha.as_deref(),
        Some(n.assinatura.as_str())
    );
    // 54.10: o caso minerado vem com o cartão de valor completo.
    let cartao = caso
        .cartao
        .as_ref()
        .expect("caso minerado sem cartão de valor");
    assert!(!cartao.nao_prova.trim().is_empty());
    assert_eq!(zylos_regressao::conferir_cartao(&caso, &[]), Ok(()));

    // De novo: não regrava.
    let m = minerar(&duas, &perfis, &pastas, &r).await.unwrap();
    assert!(m.novos.is_empty());
    assert!(m.ignorados.iter().any(|i| i.motivo.contains("já virou")));

    // O harness de agora ainda tem essa falha: o caso aparece falhando.
    let s = saude(&pastas, 1).await.unwrap();
    assert_eq!(s.conhecidos + s.separados, 1);
    assert_eq!(s.falhando, vec![n.caso.clone()]);
}

/// 70.10: o caso minerado leva junto a execução parecida que deu certo, e o contrato a poupa.
#[tokio::test(flavor = "multi_thread")]
async fn caso_minerado_leva_controle_que_deu_certo() {
    let dir = tempfile::tempdir().unwrap();
    let pastas = Pastas::na_casa(dir.path());
    let perfis = zylos_ferramentas::Registro::novo();
    let mut execucoes = falhas_iguais("0008-laco-repetido-para", 2).await;
    let mut boa = execucoes[0].clone();
    boa.id = "exec-boa".into();
    boa.estado = EstadoExecucao::Concluida;
    boa.motivo_fim = Some(MotivoFim::Resposta);
    boa.erro = None;
    boa.passos.truncate(2);
    boa.mensagens.truncate(3);
    boa.mensagens.push(Mensagem::Assistente {
        partes: vec![Parte::texto("pronto")],
        chamadas: vec![],
    });
    execucoes.push(boa);

    let m = minerar(&execucoes, &perfis, &pastas, &Regras::default())
        .await
        .unwrap();
    assert_eq!(m.novos.len(), 1, "{m:?}");
    let texto = std::fs::read_to_string(&m.novos[0].caminho).unwrap();
    let caso: zylos_regressao::Caso = serde_json::from_str(&texto).unwrap();
    assert_eq!(caso.controles.len(), 1);
    let falhas = zylos_regressao::rodar_caso(&caso).await.veredito.falhas;
    assert!(!falhas.is_empty());
    assert!(
        !falhas
            .iter()
            .any(|f| f.starts_with(zylos_regressao::CONTROLE_ACUSADO)),
        "{falhas:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn execucao_que_deu_certo_nao_vira_caso() {
    let dir = tempfile::tempdir().unwrap();
    let pastas = Pastas::na_casa(dir.path());
    let ok: Vec<_> = (0..3)
        .map(|_| {
            zylos_agente::Execucao::nova(zylos_agente::PedidoExecucao {
                bot: "b".into(),
                sistema: String::new(),
                tarefa: "t".into(),
                historico: vec![],
                limites: Default::default(),
                aprovacao: Default::default(),
                conversa_id: None,
                espaco_modo: Default::default(),
            })
        })
        .collect();
    let m = minerar(
        &ok,
        &zylos_ferramentas::Registro::novo(),
        &pastas,
        &Regras::default(),
    )
    .await
    .unwrap();
    assert!(m.novos.is_empty(), "{m:?}");
    assert_eq!(m.grupos, 0);
}

#[tokio::test]
async fn replay_recusa_candidato_e_pasta_vazia_da_zero_casos() {
    let dir = tempfile::tempdir().unwrap();
    let (av, casos) = ReplayHermetico::carregar(&Pastas::na_casa(dir.path())).unwrap();
    assert_eq!(av.quantos(), 0);
    assert!(casos.is_empty());
    let c = Candidato {
        id: "c1".into(),
        superficie: Superficie::Skill,
        modulo: "m".into(),
        texto: "t".into(),
        falha_alvo: "g".into(),
        proponente: "p".into(),
        tokens: 0,
        rodada: 0,
        linhas_mudadas: 1,
        componente: None,
    };
    let caso = zylos_evolucao::portao::CasoAval {
        id: "x".into(),
        grupo: "g".into(),
        separado: false,
        marcas: vec![],
    };
    let e = av.rodar(&caso, Some(&c)).await.unwrap_err();
    assert!(e.motivo.contains("modelo"), "{e}");
}

#[tokio::test(flavor = "multi_thread")]
async fn separado_mexido_fora_do_minerador_trava_avaliacao() {
    use zylos_evolucao::trilha_d::{conferir_selo, selar};
    let dir = tempfile::tempdir().unwrap();
    let pastas = Pastas::na_casa(dir.path());
    // Vazio e sem selo: primeira vez, ok.
    conferir_selo(&pastas).unwrap();
    // Caso posto à mão no separado, sem selo: recusa.
    let h = pastas.heldout();
    std::fs::create_dir_all(&h).unwrap();
    let caso = carregar_casos(&pasta_padrao()).unwrap().remove(0).1;
    let arq = h.join("x.json");
    std::fs::write(&arq, serde_json::to_string(&caso).unwrap()).unwrap();
    assert!(ReplayHermetico::carregar(&pastas).is_err());
    // Selado (como o minerador faz), passa; mexido depois, recusa de novo.
    selar(&pastas).unwrap();
    assert!(ReplayHermetico::carregar(&pastas).is_ok());
    std::fs::write(&arq, serde_json::to_string(&caso).unwrap() + " ").unwrap();
    let e = saude(&pastas, 1).await.unwrap_err();
    assert!(e.contains("mudou fora do minerador"), "{e}");
    let m = minerar(
        &[],
        &zylos_ferramentas::Registro::novo(),
        &pastas,
        &Regras::default(),
    )
    .await;
    assert!(m.is_err());
}
