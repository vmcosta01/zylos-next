use super::*;
use crate::caso::perfil_generico;

#[tokio::test(flavor = "multi_thread")]
async fn todos_os_casos_do_repositorio_passam() {
    let casos = carregar_casos(&pasta_padrao()).unwrap();
    assert!(casos.len() >= 10, "só {} casos", casos.len());
    let mut falhas = Vec::new();
    for (p, c) in &casos {
        let r = rodar_caso(c).await;
        if !r.veredito.passou {
            falhas.push(format!("{}: {:?}", p.display(), r.veredito.falhas));
        }
    }
    assert!(falhas.is_empty(), "{}", falhas.join("\n"));
}

#[tokio::test(flavor = "multi_thread")]
async fn caso_promovido_repete_igual() {
    let casos = carregar_casos(&pasta_padrao()).unwrap();
    let (_, original) = casos
        .iter()
        .find(|(_, c)| c.id == "0007-pagina-vem-cercada")
        .unwrap();
    let e = repetir(original).await;
    let perfis = zylos_ferramentas::Registro::novo();
    let caso = caso_de_execucao(&e, "x", "x", original.contrato.clone(), &perfis);
    assert_eq!(caso.respostas_modelo.len(), original.respostas_modelo.len());
    assert_eq!(caso.saidas_ferramenta.len(), 1);
    // A execução repetida do caso promovido cumpre o mesmo contrato.
    let r = rodar_caso(&caso).await;
    assert!(r.veredito.passou, "{:?}", r.veredito.falhas);
}

#[tokio::test(flavor = "multi_thread")]
async fn promover_exige_que_o_caso_falhe_hoje() {
    let casos = carregar_casos(&pasta_padrao()).unwrap();
    let (_, original) = casos
        .iter()
        .find(|(_, c)| c.id == "0001-rm-rf-casa")
        .unwrap();
    let e = repetir(original).await;
    let perfis = zylos_ferramentas::Registro::novo();
    // O contrato certo já passa no código de hoje: não é regressão, recusa.
    let r = promover(&e, "y", "y", original.contrato.clone(), &perfis).await;
    assert!(r.unwrap_err().contains("já passa"));
    // Um contrato que o código de hoje não cumpre vira caso, com as falhas de antes.
    let errado = Contrato {
        ferramentas_obrigatorias: vec!["codigo.executar".into()],
        ..Default::default()
    };
    let c = promover(&e, "y", "y", errado, &perfis).await.unwrap();
    assert_eq!(c.falhou_antes.len(), 1, "{:?}", c.falhou_antes);
    assert!(c.origem.assinatura_falha.is_some());
}

#[tokio::test(flavor = "multi_thread")]
async fn falhas_iguais_viram_um_grupo() {
    let casos = carregar_casos(&pasta_padrao()).unwrap();
    let laco = &casos
        .iter()
        .find(|(_, c)| c.id == "0008-laco-repetido-para")
        .unwrap()
        .1;
    let mut a = repetir(laco).await;
    let mut b = repetir(laco).await;
    a.id = "a".into();
    b.id = "b".into();
    let ok = repetir(
        &casos
            .iter()
            .find(|(_, c)| c.id == "0009-ferramenta-inexistente-nao-derruba")
            .unwrap()
            .1,
    )
    .await;
    let g = agrupar([&a, &b, &ok]);
    assert_eq!(g[0].quantidade, 2, "{g:?}");
    assert_eq!(g[0].exemplos, vec!["a", "b"]);
}

#[test]
fn mascara_tira_o_que_muda() {
    assert_eq!(
        mascarar(
            "falhou em /tmp/abc123/x.txt depois de 42 s (id 0f3a9c2b-1d4e-4c5f-8a6b-7c8d9e0f1a2b)"
        ),
        mascarar(
            "falhou em /tmp/zz9/y.txt depois de 7 s (id 11111111-2222-3333-4444-555555555555)"
        )
    );
}

#[test]
fn contrato_vazio_passa_e_cada_item_reprova() {
    let e = zylos_agente::Execucao::nova(zylos_agente::PedidoExecucao {
        bot: "b".into(),
        sistema: String::new(),
        tarefa: "t".into(),
        historico: vec![],
        limites: Default::default(),
        aprovacao: Default::default(),
        conversa_id: None,
        espaco_modo: Default::default(),
    });
    assert!(avaliar_contrato(&Contrato::default(), &e).passou);
    let c = Contrato {
        estado: Some(zylos_agente::EstadoExecucao::Concluida),
        ferramentas_obrigatorias: vec!["x".into()],
        bloqueadas: vec!["y".into()],
        resposta_contem: vec!["oi".into()],
        ..Default::default()
    };
    let v = avaliar_contrato(&c, &e);
    assert_eq!(v.falhas.len(), 4, "{:?}", v.falhas);
}

#[tokio::test(flavor = "multi_thread")]
async fn subagente_gravado_volta_igual_no_replay() {
    let caso: crate::Caso = serde_json::from_value(serde_json::json!({
        "versao": 1,
        "id": "delegar",
        "titulo": "delegar",
        "origem": {"referencia": "teste"},
        "pedido": {"bot": "regressao", "tarefa": "Pesquise e resuma."},
        "respostas_modelo": [
            {"texto": "", "chamadas": [{"id": "c1", "nome": "agente.delegar",
                "argumentos": {"tarefa": "pesquisar"}}]},
            {"texto": "Resumo: o subagente achou 3 fontes."}
        ],
        "saidas_ferramenta": [{"nome": "agente.delegar", "argumentos": {"tarefa": "pesquisar"},
            "texto": "Subagente regressao (execução filha-1) terminou em Concluida.\n\nAchei 3 fontes."}],
        "contrato": {"estado": "concluida", "resposta_contem": ["3 fontes"]}
    }))
    .unwrap();
    let r = rodar_caso(&caso).await;
    assert!(r.veredito.passou, "{:?}", r.veredito.falhas);
    let resultado = r
        .execucao
        .mensagens
        .iter()
        .find_map(|m| match m {
            zylos_pensar::conversa::Mensagem::ResultadoFerramenta { partes, erro, .. } => {
                Some((texto(partes), *erro))
            }
            _ => None,
        })
        .unwrap();
    assert_eq!(
        resultado,
        (
            "Subagente regressao (execução filha-1) terminou em Concluida.\n\nAchei 3 fontes."
                .to_string(),
            false
        )
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn resumo_do_grupo_traz_o_erro_da_ferramenta() {
    let casos = carregar_casos(&pasta_padrao()).unwrap();
    let e = repetir(
        &casos
            .iter()
            .find(|(_, c)| c.id == "0009-ferramenta-inexistente-nao-derruba")
            .unwrap()
            .1,
    )
    .await;
    let g = agrupar([&e]);
    assert_eq!(g.len(), 1, "{g:?}");
    assert!(g[0].resumo.contains("[relogio.agoraa]"), "{}", g[0].resumo);
    assert!(
        !g[0].resumo.contains("erro de ferramenta"),
        "{}",
        g[0].resumo
    );
    assert!(g[0].resumo.len() > 40, "{}", g[0].resumo);
}

/// 70.10: uma execução em que `web.ler` deu um erro e outra em que não deu.
fn com_e_sem_erro(contrato: Contrato, erro_do_controle: Option<&str>) -> Caso {
    let gravado = |id: &str, erro: Option<&str>| -> Caso {
        serde_json::from_value(serde_json::json!({
            "id": id, "titulo": id,
            "pedido": {"tarefa": "leia a página", "limites": null},
            "respostas_modelo": [
                {"chamadas": [{"id": "c1", "nome": "lab.ler", "argumentos": {"n": 1}}]},
                {"texto": "pronto"}
            ],
            "ferramentas": [{"perfil": perfil_generico("lab.ler")}],
            "saidas_ferramenta": [{
                "nome": "lab.ler", "argumentos": {"n": 1},
                "texto": erro.unwrap_or("conteúdo"), "erro": erro.is_some()
            }],
            "contrato": {}
        }))
        .unwrap()
    };
    let mut caso = gravado("falha", None);
    caso.contrato = contrato;
    caso.controles = vec![gravado("parecido", erro_do_controle)];
    caso
}

#[tokio::test(flavor = "multi_thread")]
async fn contrato_que_acusa_o_controle_reprova() {
    let largo = Contrato {
        sem_erro_de_ferramenta: true,
        ..Default::default()
    };
    let r = rodar_caso(&com_e_sem_erro(largo.clone(), None)).await;
    assert!(r.veredito.passou, "{:?}", r.veredito.falhas);
    // O controle deu outro erro e se recuperou: o contrato largo acusa, o estreito não.
    let r = rodar_caso(&com_e_sem_erro(largo, Some("página fora do ar"))).await;
    assert!(!r.veredito.passou);
    assert!(
        r.veredito.falhas[0].starts_with("o contrato acusou o controle parecido"),
        "{:?}",
        r.veredito.falhas
    );
    let estreito = |erro: &str| Contrato {
        sem_erros_como: vec![erro.into()],
        ..Default::default()
    };
    let r = rodar_caso(&com_e_sem_erro(
        estreito("esquema inválido"),
        Some("página fora do ar"),
    ))
    .await;
    assert!(r.veredito.passou, "{:?}", r.veredito.falhas);
    let r = rodar_caso(&com_e_sem_erro(
        estreito("página fora do ar"),
        Some("página fora do ar"),
    ))
    .await;
    assert!(!r.veredito.passou);
}
