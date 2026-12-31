//! F89.8: juntar, separar, desfazer e o mapa.

use zylos_cerebro::cabecalho::Tipo;
use zylos_cerebro::cofre::{Autor, Cerebro, Nova, Pagina};
use zylos_cerebro::corpo::{Corpo, Fato};
use zylos_cerebro::Erro;

fn criar(c: &Cerebro, cliente: Option<&str>, tipo: Tipo, titulo: &str, corpo: &str) -> Pagina {
    c.criar(&Nova {
        autor: Autor::Pessoa,
        tipo,
        cliente,
        caderno: "",
        titulo,
        corpo,
    })
    .unwrap()
}

fn com_fatos(fatos: &[(&str, &str)], anotacoes: &str) -> String {
    let fatos = fatos
        .iter()
        .map(|(data, texto)| Fato {
            data: (*data).into(),
            texto: (*texto).into(),
            origem: "doc-1".into(),
        })
        .collect();
    Corpo {
        resumo: String::new(),
        fatos,
        anotacoes: anotacoes.into(),
    }
    .escrever()
}

fn titulos(paginas: &[Pagina]) -> Vec<&str> {
    paginas.iter().map(|p| p.titulo.as_str()).collect()
}

#[test]
fn juntar_soma_os_textos_e_as_ligacoes_continuam_valendo() {
    let d = tempfile::tempdir().unwrap();
    let c = Cerebro::abrir(d.path()).unwrap();
    let alfa = Some("Alfa");
    let igual = ("2026-02-01", "paga dia 5");
    let corpo = com_fatos(&[("2026-01-01", "mudou de casa"), igual], "Texto  meu.");
    let ana = criar(&c, alfa, Tipo::Pessoa, "Ana Souza", &corpo);
    let corpo = com_fatos(&[igual, ("2026-01-15", "tem 2 filhos")], "Prefere e-mail.");
    let outra = criar(&c, alfa, Tipo::Pessoa, "Dona Ana", &corpo);
    let nota = criar(
        &c,
        alfa,
        Tipo::Nota,
        "Recado",
        "Ligar para [[Dona Ana]] e [[Alfa/Dona Ana|ela]].",
    );

    let junta = c.juntar((&ana.id, 1), (&outra.id, 1)).unwrap();
    let lido = Corpo::ler(&junta.corpo);
    let fatos: Vec<&str> = lido.fatos.iter().map(|f| f.texto.as_str()).collect();
    assert_eq!(fatos, ["mudou de casa", "tem 2 filhos", "paga dia 5"]);
    assert_eq!(lido.anotacoes, "Texto  meu.\n\nPrefere e-mail.");
    assert!(matches!(c.ler(&outra.id), Err(Erro::NaoExiste(_))));
    assert_eq!(titulos(&c.citadas_por(&nota.id).unwrap()), ["Ana Souza"]);
    for nome in ["Dona Ana", "Alfa/Dona Ana"] {
        assert_eq!(titulos(&c.resolver(nome, alfa).unwrap()), ["Ana Souza"]);
    }
    assert_eq!(c.ler(&nota.id).unwrap().versao, 1);

    // Desfeita, cada página volta a ser o que era, e o nome volta a levar à certa.
    let volta = c.desjuntar((&ana.id, junta.versao), 1, &outra.id).unwrap();
    assert_eq!((&volta.corpo, &volta.apelidos), (&ana.corpo, &ana.apelidos));
    assert_eq!(c.ler(&outra.id).unwrap().corpo, outra.corpo);
    assert_eq!(titulos(&c.citadas_por(&nota.id).unwrap()), ["Dona Ana"]);
    let de_novo = c.desjuntar((&ana.id, volta.versao), 1, &outra.id);
    assert!(matches!(de_novo, Err(Erro::NaoExiste(_))));
    assert_eq!(c.ler(&ana.id).unwrap().versao, volta.versao);
}

#[test]
fn nota_junta_inteira() {
    let d = tempfile::tempdir().unwrap();
    let c = Cerebro::abrir(d.path()).unwrap();
    let (solto, linhas) = ("a\n\n\n\nb   c", "## Fatos\n\n\n1");
    let a = criar(&c, None, Tipo::Nota, "A", solto);
    let b = criar(&c, None, Tipo::Nota, "B", linhas);
    let assunto = criar(
        &c,
        None,
        Tipo::Assunto,
        "C",
        &com_fatos(&[("2026-01-01", "x")], ""),
    );
    let junta = c.juntar((&a.id, 1), (&b.id, 1)).unwrap();
    assert_eq!(junta.corpo, format!("{solto}\n\n## B\n\n{linhas}\n"));
    // Dentro de uma página de fatos, o texto da nota vai inteiro para as anotações.
    let junta = c.juntar((&assunto.id, 1), (&a.id, junta.versao)).unwrap();
    assert!(junta.corpo.contains(solto) && junta.corpo.contains(linhas));
    assert_eq!(Corpo::ler(&junta.corpo).fatos.len(), 1);
}

#[test]
fn clientes_diferentes_e_versao_velha_nao_juntam() {
    let d = tempfile::tempdir().unwrap();
    let c = Cerebro::abrir(d.path()).unwrap();
    let a = criar(&c, Some("Alfa"), Tipo::Nota, "A", "a");
    let b = criar(&c, Some("Beta"), Tipo::Nota, "B", "b");
    let geral = criar(&c, None, Tipo::Nota, "G", "g");
    for (x, y) in [(&a, &b), (&a, &geral), (&geral, &a), (&a, &a)] {
        let r = c.juntar((&x.id, 1), (&y.id, 1));
        assert!(matches!(r, Err(Erro::Invalido(_))), "{r:?}");
    }
    let a2 = criar(&c, Some("Alfa"), Tipo::Nota, "A2", "a");
    let r = c.juntar((&a.id, 1), (&a2.id, 9));
    assert!(matches!(r, Err(Erro::Mudou { .. })), "{r:?}");
    assert_eq!(c.listar(Some("Alfa")).unwrap().len(), 3);
}

#[test]
fn separar_leva_so_os_fatos_escolhidos() {
    let d = tempfile::tempdir().unwrap();
    let c = Cerebro::abrir(d.path()).unwrap();
    let fatos = [
        ("2026-01-01", "a"),
        ("2026-01-02", "b"),
        ("2026-01-03", "c"),
    ];
    let corpo = com_fatos(&fatos, "- 2026-01-04 · d · [fonte](origem:x)");
    let de = criar(&c, Some("Alfa"), Tipo::Assunto, "Obra", &corpo);
    assert!(c.separar(&de.id, 1, &[], "Novo").is_err());
    assert!(c.separar(&de.id, 1, &[3], "Novo").is_err());
    let (ficou, nova) = c.separar(&de.id, 1, &[0, 2], "Prazo").unwrap();
    let textos = |p: &Pagina| -> Vec<String> {
        let lido = Corpo::ler(&p.corpo);
        lido.fatos.into_iter().map(|f| f.texto).collect()
    };
    assert_eq!(textos(&ficou), ["b"]);
    assert!(ficou
        .corpo
        .ends_with("- 2026-01-04 · d · [fonte](origem:x)\n"));
    assert_eq!(textos(&nova), ["a", "c"]);
    assert_eq!(nova.cliente.as_deref(), Some("Alfa"));
    assert_eq!(titulos(&c.citadas_por(&nova.id).unwrap()), ["Obra"]);

    assert_eq!(c.voltar(&de.id, 1, ficou.versao).unwrap().corpo, corpo);
    c.apagar(&nova.id, nova.versao).unwrap();
}

#[test]
fn mapa_mostra_vizinhos_e_nao_mistura_clientes() {
    let d = tempfile::tempdir().unwrap();
    let c = Cerebro::abrir(d.path()).unwrap();
    let alfa = Some("Alfa");
    let a = criar(&c, alfa, Tipo::Nota, "A", "[[B]] [[B]] [[A]] [[Nada]]");
    criar(&c, alfa, Tipo::Nota, "B", "[[A]] [[C]]");
    criar(&c, alfa, Tipo::Nota, "C", "[[D]]");
    criar(&c, alfa, Tipo::Nota, "D", "");
    criar(&c, Some("Beta"), Tipo::Nota, "Segredo", "");
    criar(&c, None, Tipo::Nota, "Solta", "");
    let nomes = |m: &zylos_cerebro::cofre::Mapa| -> Vec<String> {
        m.pontos.iter().map(|p| p.titulo.clone()).collect()
    };
    let perto = c.mapa(alfa, Some((&a.id, 2)), 100).unwrap();
    assert_eq!(nomes(&perto), ["A", "B", "C"]);
    assert_eq!(perto.ligacoes, [(0, 1), (1, 0), (1, 2)]);
    assert_eq!(perto.pontos[1].vizinhas, 2);

    let tudo = c.mapa(alfa, None, 100).unwrap();
    assert_eq!((tudo.pontos.len(), tudo.fora), (5, 0));
    assert!(!nomes(&tudo).contains(&"Segredo".to_string()));
    let pouco = c.mapa(alfa, None, 1).unwrap();
    // B e C têm duas ligações cada; as outras, menos.
    assert!(["B", "C"].contains(&nomes(&pouco)[0].as_str()));
    assert_eq!(pouco.fora, 4);
    assert!(pouco.ligacoes.is_empty());
    assert!(c.mapa(Some("Beta"), Some((&a.id, 2)), 10).is_err());
}
