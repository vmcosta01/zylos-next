//! F89.12: 20 recados vão para a página certa ou ficam na caixa com a dúvida, e nenhum se perde.

use std::collections::HashSet;
use std::path::Path;

use chrono::{DateTime, Local};
use zylos_cerebro::cabecalho::Tipo;
use zylos_cerebro::cofre::{Anotado, Autor, Cerebro, Duvida, Escolha, Nova, Recado};
use zylos_cerebro::esquecer::Nomes;

fn criar(c: &Cerebro, cliente: Option<&str>, tipo: Tipo, titulo: &str, corpo: &str) -> String {
    let nova = Nova {
        autor: Autor::Pessoa,
        tipo,
        cliente,
        caderno: "",
        titulo,
        corpo,
    };
    c.criar(&nova).unwrap().id
}

fn quando() -> DateTime<Local> {
    DateTime::parse_from_rfc3339("2026-12-26T14:03:00-03:00")
        .unwrap()
        .into()
}

fn recado(chave: &str, texto: &str) -> Recado {
    Recado {
        chave: chave.into(),
        texto: texto.into(),
        onde: None,
        quando: quando(),
        canal: "chat".into(),
    }
}

fn cena(pasta: &Path) -> Cerebro {
    let c = Cerebro::abrir(pasta).unwrap();
    criar(
        &c,
        Some("Alfa"),
        Tipo::Assunto,
        "Contrato de aluguel",
        "## Fatos\n\n- 2026-01-02 · vence em maio · [f](origem:nota/1)\n",
    );
    criar(
        &c,
        Some("Beta Comércio"),
        Tipo::Nota,
        "Contrato de aluguel",
        "oi",
    );
    criar(
        &c,
        Some("Beta Comércio"),
        Tipo::Nota,
        "Reforma da loja",
        "- pintar\n",
    );
    criar(&c, Some("Alfa Norte"), Tipo::Nota, "Prazo", "");
    criar(&c, None, Tipo::Nota, "Compras do mês", "- arroz");
    criar(&c, None, Tipo::Nota, "Semana", "");
    c
}

/// `cliente/título` para onde o recado foi, ou a dúvida.
fn destino(c: &Cerebro, chave: &str, texto: &str) -> Result<String, Duvida> {
    match c.anotar(&recado(chave, texto)).unwrap() {
        Anotado::Guardado { lugar } => {
            let pagina = c.ler(&lugar.pagina.unwrap()).unwrap();
            assert!(pagina.corpo.contains(texto), "{texto}: {}", pagina.corpo);
            Ok(format!(
                "{}/{}",
                pagina.cliente.unwrap_or_default(),
                pagina.titulo
            ))
        }
        Anotado::NaCaixa { duvida, .. } => Err(duvida),
        outro => panic!("{texto}: {outro:?}"),
    }
}

#[test]
fn vinte_recados_no_lugar_certo_ou_na_caixa() {
    let pasta = tempfile::tempdir().unwrap();
    let c = cena(pasta.path());
    let casos: [(&str, Result<&str, Duvida>); 20] = [
        ("A Alfa pediu mais prazo", Ok("Alfa/Recados")),
        ("Alfa: ligar na segunda", Ok("Alfa/Recados")),
        (
            "ligar para a Beta Comércio amanhã",
            Ok("Beta Comércio/Recados"),
        ),
        ("beta comercio pagou a parcela", Ok("Beta Comércio/Recados")),
        ("Alfa Norte quer reunião", Ok("Alfa Norte/Recados")),
        (
            "Contrato de aluguel da Alfa: falta assinar",
            Ok("Alfa/Contrato de aluguel"),
        ),
        (
            "no contrato de aluguel da Beta Comércio, trocar o fiador",
            Ok("Beta Comércio/Contrato de aluguel"),
        ),
        (
            "reforma da loja vai atrasar",
            Ok("Beta Comércio/Reforma da loja"),
        ),
        ("compras do mes: café e sabão", Ok("/Compras do mês")),
        ("Semana: pagar a luz", Ok("/Semana")),
        ("põe na página Semana que tem dentista", Ok("/Semana")),
        ("na nota prazo: entregar dia 10", Ok("Alfa Norte/Prazo")),
        // Dúvida: adivinhar poria na página errada.
        ("comprar pão", Err(Duvida::SemLugar)),
        ("o prazo acaba na outra semana", Err(Duvida::SemLugar)),
        ("a rota alfa do ônibus mudou", Err(Duvida::SemLugar)),
        ("Contrato de aluguel vence logo", Err(Duvida::Varios)),
        ("Alfa e Beta Comércio vão se reunir", Err(Duvida::Varios)),
        ("Alfa Sul ligou", Err(Duvida::NomeParecido)),
        ("compras do mês da Alfa", Err(Duvida::Varios)),
        ("reforma da loja da Alfa", Err(Duvida::Varios)),
    ];
    for (n, (texto, certo)) in casos.iter().enumerate() {
        let achado = destino(&c, &format!("r{n}"), texto);
        assert_eq!(achado.as_deref().map_err(|d| *d), *certo, "{texto}");
    }
    let caixa = c.caixa().unwrap();
    assert_eq!(caixa.len(), 8);
    // A dúvida vem com os lugares possíveis.
    assert_eq!(caixa[3].texto, "Contrato de aluguel vence logo");
    assert_eq!(caixa[3].opcoes.len(), 2);
    // O recado não vira fato, e o que já estava na página fica igual.
    let paginas = c.listar(Some("Alfa")).unwrap();
    let contrato = paginas
        .iter()
        .find(|p| p.titulo == "Contrato de aluguel")
        .unwrap();
    assert_eq!(
        contrato.corpo.split_once("\n\n## Anotações\n\n").unwrap().0,
        "## Fatos\n\n- 2026-01-02 · vence em maio · [f](origem:nota/1)"
    );
}

#[test]
fn nenhum_se_perde_nem_entra_duas_vezes_com_queda_no_meio() {
    let pasta = tempfile::tempdir().unwrap();
    let texto = "A Alfa pediu\nmais prazo";
    let vezes = |c: &Cerebro| {
        let paginas = c.listar(Some("Alfa")).unwrap();
        let textos: String = paginas.iter().map(|p| p.corpo.as_str()).collect();
        textos.matches("A Alfa pediu\n  mais prazo").count()
    };
    let c = cena(pasta.path());
    c.anotar(&recado("a", texto)).unwrap();
    let mandou_de_novo = c.anotar(&recado("a", texto)).unwrap();
    assert!(matches!(
        mandou_de_novo,
        Anotado::Repetido { pagina: Some(_) }
    ));
    assert_eq!(vezes(&c), 1);
    drop(c);

    // Caiu depois de escrever na página e antes de confirmar; e outro, antes de procurar o lugar.
    let banco = rusqlite::Connection::open(pasta.path().join(".zylos/cerebro.db")).unwrap();
    banco
        .execute(
            "UPDATE caixa SET estado = 'novo', texto = ?1 WHERE chave = 'a'",
            [texto],
        )
        .unwrap();
    banco
        .execute(
            "INSERT INTO caixa (chave, quando, canal, texto) VALUES ('b', ?1, 'chat', 'Alfa ligou')",
            [quando().to_rfc3339()],
        )
        .unwrap();
    drop(banco);
    let c = Cerebro::abrir(pasta.path()).unwrap();
    assert_eq!(vezes(&c), 1);
    let recados = c.listar(Some("Alfa")).unwrap();
    assert!(recados.iter().any(|p| p.corpo.contains("Alfa ligou")));
    assert!(c.caixa().unwrap().is_empty());
}

#[test]
fn a_pessoa_decide_o_que_ficou_na_caixa() {
    let pasta = tempfile::tempdir().unwrap();
    let c = cena(pasta.path());
    for (chave, texto) in [
        ("1", "comprar pão"),
        ("2", "pão"),
        ("3", "café"),
        ("4", "chá"),
    ] {
        c.anotar(&recado(chave, texto)).unwrap();
    }
    let semana = c.resolver("Semana", None).unwrap().remove(0).id;
    let foi = c
        .decidir_recado("1", &Escolha::Pagina(semana.clone()))
        .unwrap()
        .unwrap();
    assert_eq!(foi.id, semana);
    let foi = c
        .decidir_recado("2", &Escolha::Cliente("alfa".into()))
        .unwrap()
        .unwrap();
    assert_eq!(
        (foi.cliente.as_deref(), foi.titulo.as_str()),
        (Some("Alfa"), "Recados")
    );
    let nova = c.decidir_recado("3", &Escolha::Nova).unwrap().unwrap();
    assert_eq!(
        (nova.titulo.as_str(), nova.corpo.as_str()),
        ("café", "café")
    );
    assert_eq!(c.decidir_recado("4", &Escolha::Descartar).unwrap(), None);
    assert!(c.caixa().unwrap().is_empty());
    assert!(c.decidir_recado("4", &Escolha::Nova).is_err());
}

#[test]
fn esquecer_tira_o_recado_da_caixa() {
    let pasta = tempfile::tempdir().unwrap();
    let c = cena(pasta.path());
    c.anotar(&recado("1", "falar com o Zebulon")).unwrap();
    c.anotar(&recado("2", "zebulon e pão")).unwrap();
    let nomes = Nomes::novo(&["Zebulon".into()]).unwrap();
    assert_eq!(c.previa_de_esquecer(&nomes).unwrap().recados.len(), 2);
    c.esquecer(&nomes, &HashSet::from(["2".to_string()]))
        .unwrap();
    let ficou: Vec<String> = c.caixa().unwrap().into_iter().map(|r| r.chave).collect();
    assert_eq!(ficou, ["2"]);
}
