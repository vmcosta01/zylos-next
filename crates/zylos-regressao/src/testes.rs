use super::*;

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
