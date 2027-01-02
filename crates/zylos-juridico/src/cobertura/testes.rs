use super::*;

fn peca(id: &str, paginas: &[&str]) -> PecaAutos {
    PecaAutos {
        id: id.into(),
        pagina_inicio: 1,
        paginado: true,
        paginas: paginas.iter().map(|p| p.to_string()).collect(),
        ..Default::default()
    }
}

fn leu(id: &str, parte: usize, de: usize) -> Entrega {
    Entrega {
        peca: id.into(),
        parte,
        de,
    }
}

#[test]
fn trecho_transcrito_so_conta_para_a_peca_apontada() {
    let frase = "o preço nunca foi pago pela ré";
    let ps = [
        peca("id-11111111", &[&format!("Alega que {frase}.")]),
        peca(
            "id-22222222",
            &[&format!("A autora diz que {frase}, sem prova.")],
        ),
    ];
    let usou = |r: String| -> Vec<bool> {
        conferir(&ps, &[], &r)
            .iter()
            .map(|e| *e == Estado::Usada)
            .collect()
    };
    assert_eq!(usou(format!("\"{frase}\" (id 11111111)")), [true, false]);
    assert_eq!(usou(format!("Na id-22222222, “{frase}”.")), [false, true]);
    // A indicação logo depois vale mais que a menção antes.
    assert_eq!(
        usou(format!("Contra a id-22222222: \"{frase}\" (Id. 11111111).")),
        [true, false]
    );
    assert_eq!(usou(format!("\"{frase}\"")), [false, false]);
    assert_eq!(usou(format!("> {frase}\n> (id-11111111)")), [true, false]);
    // A peça dita no parágrafo de cima do bloco.
    assert_eq!(
        usou(format!("Na contestação (id-22222222):\n\n> {frase}")),
        [false, true]
    );
}

#[test]
fn citacao_atravessa_linha_pagina_e_corte() {
    let ps = [peca(
        "id-11111111",
        &[
            "A obrigação contra-\ntual venceu\nNum. 11111111 - Pág. 1",
            "em março do ano passado, e nada foi pago.\nNum. 11111111 - Pág. 2",
        ],
    )];
    let e = |r: &str| conferir(&ps, &[], r)[0].clone();
    assert_eq!(e("\"obrigação contratual venceu em março\""), Estado::Usada);
    assert_eq!(e("\"A obrigação … nada foi pago\""), Estado::Usada);
    assert!(matches!(
        e("\"nada foi pago ... A obrigação\""),
        Estado::NaoLida(_)
    ));
    assert!(matches!(
        e("\"a obrigação venceu em abril\""),
        Estado::NaoLida(_)
    ));
}

/// 297: o Qwen4 citou a sentença como "decret[ou] o despejo".
#[test]
fn citacao_ajustada_entre_colchetes() {
    let ps = [peca(
        "id-11111111",
        &["Julgo procedente o pedido para decretar o despejo da ré. Ela deve pagar as custas."],
    )];
    let usou = |r: &str| conferir(&ps, &[], r)[0] == Estado::Usada;
    for certa in [
        "\"decret[ou] o despejo\"",
        "\"[D]ecretar o despejo da ré\"",
        "\"[a ré] deve pagar as custas\"",
        "\"decret[ou] o despejo [...] pagar as custas\"",
        "\"**decret[ou]** o despejo\"",
    ] {
        assert!(usou(certa), "{certa}");
    }
    for errada in [
        "\"neg[ou] o despejo\"",
        "\"decret[ou] a prisão\"",
        "\"pagar as custas [...] decret[ou] o despejo\"",
        // Fora dos colchetes não sobra citação.
        "\"[o juiz mandou] o despejo\"",
    ] {
        assert!(!usou(errada), "{errada}");
    }
}

#[test]
fn nome_da_peca_entre_aspas_nao_e_uso() {
    let mut p = peca(
        "id-11111111",
        &["Contestação da empresa\nNega os fatos narrados."],
    );
    p.titulo = Some("Contestação da empresa".into());
    let e = conferir(
        &[p],
        &[],
        "Não li a \"Contestação da empresa\" (id-11111111).",
    );
    assert_eq!(e, [Estado::NaoLida("não foi aberta".into())]);
}

#[test]
fn leitura_pela_metade_nao_e_leitura() {
    let longa = "palavra comum do texto ".repeat(1_000);
    let ps = [peca("id-11111111", &[&longa])];
    let n = partes(&ps[0]).len();
    assert_eq!(n, 3);
    assert!(partes(&ps[0])
        .iter()
        .all(|p| p.chars().count() <= TETO_PARTE));
    let duas = [leu("id-11111111", 1, n), leu("id-11111111", 2, n)];
    assert_eq!(
        conferir(&ps, &duas, "")[0],
        Estado::NaoLida("lida só em parte (2 de 3)".into())
    );
    let todas = [duas.to_vec(), vec![leu("id-11111111", 3, n)]].concat();
    assert_eq!(conferir(&ps, &todas, "")[0], Estado::LidaSemAproveitar);
    // Divisão antiga, de antes de a peça mudar, não serve.
    assert!(matches!(
        conferir(&ps, &[leu("id-11111111", 1, 1)], "")[0],
        Estado::NaoLida(_)
    ));
}

#[test]
fn partes_nao_perdem_texto() {
    let longa: String = (0..4_000).map(|i| format!("texto p{i} ")).collect();
    let p = peca("1g-1", &[&longa, "fim da peça"]);
    let junto = partes(&p).join(" ");
    let lidas = palavras(&junto);
    assert!((0..4_000).all(|i| lidas.contains(&format!("p{i}"))));
    assert!(junto.contains("=== página 2 ==="));
}

#[test]
fn carimbo_do_tribunal_nao_e_texto_da_peca() {
    let carimbos = [
        "Assinado eletronicamente por: FULANA DE EXEMPLO - 01/02/2026 10:00:00\nhttps://pje.exemplo.jus.br/consulta\nNúmero do documento: 123\nNum. 12345678 - Pág. 1",
        "Assinado eletronicamente por: FULANA DE EXEMPLO COMPRIDO\nDE SOUZA - 01/02/2026\nNum. 12345678 - Pág. 1",
        "PÁGINA DE SEPARAÇÃO\nEvento 5\nSequência Evento:\nSENTENÇA",
        "",
        "\u{e001}\u{e002}\u{e003}\u{e004}\u{e005}\u{e006} casa",
    ];
    for c in carimbos {
        assert!(!legivel(c), "{c}");
    }
    assert!(legivel("Cite-se. Num. 12345678 - Pág. 1"));
}

#[test]
fn peca_repetida_conta_uma_vez() {
    let v = juntar_iguais(vec![
        peca("1g-1", &["o mesmo texto\nNum. 11111111 - Pág. 1"]),
        peca("2g-9", &["o mesmo  texto\nNum. 99999999 - Pág. 1"]),
        peca("1g-1", &["outro"]),
        peca("1g-3", &[""]),
        peca("1g-4", &[""]),
    ]);
    let ids: Vec<&str> = v.iter().map(|p| p.id.as_str()).collect();
    // Duas digitalizações não são a mesma peça só porque nenhuma tem texto.
    assert_eq!(ids, ["1g-1", "1g-3", "1g-4"]);
    assert_eq!(v[0].iguais, ["2g-9"]);
    assert_eq!(
        conferir(&v, &[leu("2g-9", 1, 1)], "")[0],
        Estado::LidaSemAproveitar
    );
}

#[test]
fn indice_sem_pagina_e_pagina_sem_peca_aparecem() {
    let paginas: Vec<String> = [
        "Índice\n12345\n678\n01/02/2026 10:00 Petição Inicial\nPetição\n22222\n222\n02/02/2026 11:00 Laudo\nLaudo",
        "Petição do autor. Num. 12345678 - Pág. 1",
        "Folha solta com algum conteúdo",
        "Despacho: cite-se. Num. 87654321 - Pág. 1",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let (s, p) = crate::autos::pecas(&paginas);
    let v = pecas_do_pdf(s, &p, &paginas);
    let ids: Vec<&str> = v.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(
        ids,
        ["id-12345678", "id-87654321", "id-22222222", "pag-3-3"]
    );
    assert_eq!(v[0].data.as_deref(), Some("2026-02-01T10:00:00"));
    assert_eq!(v[1].data, None);
    assert!(v[2].impedimento().unwrap().contains("consta do índice"));
    let q = quadro(&v, &conferir(&v, &[], ""));
    assert!(q.contains("4 ao todo, 0 citada(s)"), "{q}");
    assert!(q.contains("- id-22222222 (Laudo): consta do índice"), "{q}");
}

#[test]
fn eproc_tira_a_data_da_folha_de_separacao() {
    let paginas = vec![
        "PÁGINA DE SEPARAÇÃO\nEvento 1\nSequência Evento:\nPETIÇÃO INICIAL\nData:\n05/03/2026 14:10:22".to_string(),
        "O autor pede a rescisão.".to_string(),
    ];
    let (s, p) = crate::autos::pecas(&paginas);
    let v = pecas_do_pdf(s, &p, &paginas);
    assert_eq!(v[0].data.as_deref(), Some("2026-03-05T14:10:00"));
    assert_eq!(v[0].paginas_sem_texto(), 0);
}

#[test]
fn datas() {
    assert_eq!(
        data_ordenavel("2026-03-05T10:30:00").unwrap(),
        "2026-03-05T10:30:00"
    );
    assert_eq!(data_ordenavel("2026-03-05").unwrap(), "2026-03-05T00:00:00");
    assert_eq!(data_ordenavel("31/02/2026"), None);
    assert_eq!(data_ordenavel("sem data"), None);
    assert_eq!(data_ordenavel("não há às"), None);
}

#[test]
fn pagina_lida_da_imagem_vale_e_vai_avisada() {
    let carimbo = "Num. 12345678 - Pág. 1";
    let lida = format!("{carimbo}\n{LIDA_DA_IMAGEM}\nRecebi R$ 18.746,90 em dinheiro.");
    assert!(legivel(&lida) && lida_da_imagem(&lida) && !sem_leitura(&lida));
    assert!(!sem_carimbo(&lida).contains("confira"));
    let com = |pagina: String| PecaAutos {
        id: "id-12345678".into(),
        pagina_inicio: 4,
        paginado: true,
        paginas: vec![pagina],
        ..Default::default()
    };
    let pecas = [com(lida)];
    assert!(partes(&pecas[0])[0].contains(LIDA_DA_IMAGEM));
    let resposta = quadro(&pecas, &[Estado::Usada]);
    assert!(resposta.contains("lidas da imagem") && resposta.contains("pág. 4"));
    let motivo = Estado::NaoLida("faltou".into());
    assert!(!quadro(&pecas, &[motivo]).contains("lidas da imagem"));

    for (aviso, motivo) in [
        (IMAGEM_POR_LER, POR_LER),
        (IMAGEM_SEM_LEITURA, SEM_TEXTO),
        (IMAGEM_SEM_OCR, SEM_TEXTO),
    ] {
        let p = com(format!("{carimbo}\n{aviso}"));
        assert!(sem_leitura(&p.paginas[0]) && !legivel(&p.paginas[0]));
        assert_eq!(p.impedimento(), Some(motivo));
    }
}
