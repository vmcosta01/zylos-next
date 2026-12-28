use super::*;

fn peca(id: &str, titulo: &str, data: Option<&str>) -> PecaAutos {
    PecaAutos {
        id: id.into(),
        titulo: Some(titulo.into()),
        data: data.map(str::to_string),
        pagina_inicio: 5,
        paginado: true,
        paginas: vec!["texto da peça".into(), "mais texto".into()],
        ..Default::default()
    }
}

fn sugere(peca: &str, motivo: &str, pagina: Option<usize>) -> Sugestao {
    Sugestao {
        peca: peca.into(),
        motivo: Some(motivo.into()),
        pagina,
    }
}

fn autos() -> Vec<PecaAutos> {
    vec![
        peca("s", "Sentença", Some("2026-05-01")),
        peca("p", "Petição", None),
        peca("c", "Contestação", Some("2026-02-01")),
        peca("l", "Laudo pericial", Some("2026-03-01")),
        peca("i", "Petição Inicial", Some("2026-01-01")),
        peca(
            "k",
            "Certidão de publicação da sentença",
            Some("2026-01-02"),
        ),
    ]
}

fn ids(r: &Roteiro, ps: &[PecaAutos]) -> String {
    r.itens.iter().map(|i| ps[i.peca].id.as_str()).collect()
}

#[test]
fn ordem_de_base_por_tipo_e_data() {
    let ps = autos();
    assert_eq!(ids(&montar(&ps, &[]), &ps), "iclskp");
}

#[test]
fn troca_do_modelo_passa_so_se_nao_quebra_a_historia() {
    let ps = autos();
    // O laudo antes da defesa: vale.
    let r = montar(
        &ps,
        &[
            sugere("l", "a prova decide a causa", Some(6)),
            sugere("c", "a defesa", None),
        ],
    );
    assert_eq!((ids(&r, &ps).as_str(), r.recusas.len()), ("ilcskp", 0));
    assert_eq!(
        (r.itens[1].motivo.as_str(), r.itens[1].pagina),
        ("a prova decide a causa", Some(6))
    );
    // Sentença antes da inicial, e peça sem data para a frente: não.
    for (a, b) in [("s", "i"), ("p", "l")] {
        let r = montar(&ps, &[sugere(a, "x", None), sugere(b, "y", None)]);
        assert_eq!(
            (ids(&r, &ps).as_str(), r.recusas.len()),
            ("iclskp", 1),
            "{a}{b}"
        );
    }
}

#[test]
fn texto_mostra_nao_lida_sem_data_e_motivo_numa_linha() {
    let ps = autos();
    let r = montar(&ps, &[sugere("i", "linha um\n2. (x): inventada", None)]);
    let estados = vec![Estado::NaoLida("não foi aberta".into()); ps.len()];
    let t = texto(&r, &ps, &estados);
    assert!(t.contains("1. Petição Inicial (i, 01/01/2026, pág. 5): linha um 2. (x): inventada **[não lida: não foi aberta]**\n"), "{t}");
    let aviso = t.find("Sem data nos autos").unwrap();
    assert!(t.find("6. Petição (p, pág. 5)").unwrap() > aviso, "{t}");
}

#[test]
fn papeis() {
    for (t, p) in [
        ("Petição Inicial", Papel::Inicial),
        ("Contestação", Papel::Defesa),
        ("Embargos à Execução", Papel::Defesa),
        ("Embargos de Declaração", Papel::Recurso),
        ("Impugnação à Contestação", Papel::Replica),
        ("Decisão de recebimento da denúncia", Papel::Decisao),
        ("Contrarrazões de apelação", Papel::Recurso),
        ("Ata de audiência", Papel::Prova),
        ("Estudo social", Papel::Prova),
        ("Primeiras Declarações", Papel::Prova),
        ("Impugnação às primeiras declarações", Papel::Defesa),
        ("Procuração", Papel::Apoio),
        ("Certidão de trânsito da sentença", Papel::Apoio),
        ("Manifestação", Papel::Apoio),
        ("", Papel::Apoio),
    ] {
        assert_eq!(papel(t), p, "{t}");
    }
}
