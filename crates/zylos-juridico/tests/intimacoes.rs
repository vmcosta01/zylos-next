//! Banco de intimações de exemplo (F82.1), inventadas e com o vencimento certo ao lado. As do
//! arquivo saem na sexta 06/03/2026: publicadas em 09/03, prazo a partir de 10/03.

use chrono::NaiveDate;
use serde::Deserialize;
use zylos_juridico::calendario::Calendario;
use zylos_juridico::djen::{datas, prazo_do_teor};
use zylos_juridico::prazo_teor::{calcular, Origem};

#[derive(Deserialize)]
struct Caso {
    caso: String,
    teor: String,
    #[serde(default)]
    classe: String,
    #[serde(default)]
    tribunal: String,
    #[serde(default)]
    orgao: String,
    /// `None`: o certo é dizer que não sabe.
    vence: Option<NaiveDate>,
}

#[test]
fn nenhum_vencimento_maior_que_o_certo() -> Result<(), Box<dyn std::error::Error>> {
    let cal = Calendario::default();
    let ds = datas("2026-03-06".parse()?, &cal);
    let mut erros = Vec::new();
    for linha in include_str!("dados/intimacoes.jsonl").lines() {
        let c: Caso = serde_json::from_str(linha)?;
        let p = calcular(
            &Origem {
                texto: &c.teor,
                tribunal: &c.tribunal,
                orgao: &c.orgao,
                classe: &c.classe,
            },
            &ds,
            &cal,
        );
        let contas: Vec<NaiveDate> = p.contas.iter().map(|x| x.vencimento).collect();
        let certo = match c.vence {
            // O primeiro mostrado nunca passa do certo, e o certo está entre os mostrados.
            Some(v) => contas.first().is_some_and(|p| *p <= v) && contas.contains(&v),
            None => contas.is_empty(),
        };
        if !certo {
            erros.push(format!("{}: certo {:?}, saiu {contas:?}", c.caso, c.vence));
        }
    }
    assert!(erros.is_empty(), "{}", erros.join("\n"));
    Ok(())
}

#[test]
fn prazo_de_outro_e_audiencia_aparecem_com_o_nome_certo() -> Result<(), Box<dyn std::error::Error>>
{
    let cal = Calendario::default();
    let ds = datas("2026-03-06".parse()?, &cal);
    let conta = |texto, orgao, classe| {
        let o = Origem {
            texto,
            tribunal: "TJES",
            orgao,
            classe,
        };
        calcular(&o, &ds, &cal)
    };
    let p = conta(
        "Intime-se o Município para comprovar em 48 horas. Após, intime-se a parte autora para se manifestar em 15 dias úteis.",
        "Juizado Especial Criminal e Fazenda Pública",
        "Cumprimento de Sentença",
    );
    let quem: Vec<_> = p.contas.iter().map(|c| c.terceiro.as_deref()).collect();
    assert_eq!(quem, [None, Some("municipio")]);

    let p = conta(
        "Manifeste-se a defesa. Designo audiência de custódia para o dia 12/03/2026, às 14h30.",
        "Plantão Judiciário",
        "Auto de Prisão em Flagrante",
    );
    assert!(p.contas.is_empty());
    assert!(p.avisos[0].starts_with("audiência marcada para 12/03/2026 às 14:30"));
    Ok(())
}

#[test]
fn recesso_e_suspensao_de_fim_de_ano() -> Result<(), Box<dyn std::error::Error>> {
    let cal = Calendario::default();
    let vence = |dia: &str, texto, classe| -> Result<Vec<String>, chrono::ParseError> {
        let o = Origem {
            texto,
            tribunal: "TJES",
            orgao: "",
            classe,
        };
        let p = calcular(&o, &datas(dia.parse()?, &cal), &cal);
        Ok(p.contas.iter().map(|c| c.vencimento.to_string()).collect())
    };
    let quinze = "Manifeste-se a parte no prazo de 15 (quinze) dias.";
    let civel = "Procedimento Comum Cível";
    // Publicada de 07 a 20/01, o prazo começa em 21/01, seja qual for o dia.
    for dia in ["2026-12-18", "2027-01-07", "2027-01-11", "2027-01-19"] {
        assert_eq!(vence(dia, quinze, civel)?, ["2027-02-12"], "{dia}");
    }
    assert_eq!(vence("2027-01-20", quinze, civel)?, ["2027-02-15"]);
    let horas = "Comprove a parte autora o depósito em 48 horas.";
    assert_eq!(vence("2027-01-11", horas, civel)?, ["2027-01-22"]);

    // No criminal, a primeira conta é a do réu preso (CPP, art. 798-A, I): o prazo corre, e o
    // que venceria no recesso vai para o primeiro dia útil depois de 06/01.
    let penal = "Ação Penal - Procedimento Ordinário";
    assert_eq!(
        vence("2026-12-10", quinze, penal)?,
        ["2027-01-07", "2027-01-21"]
    );
    let cinco = "Manifeste-se a defesa no prazo de 5 (cinco) dias.";
    assert_eq!(
        vence("2027-01-11", cinco, penal)?,
        ["2027-01-18", "2027-01-25"]
    );
    // STJ, AREsp 3.291.669/SP (réu preso): começa em 22/12/2025, dentro do recesso, e os 15 dias
    // acabam em 05/01, com vencimento em 07/01/2026.
    assert_eq!(
        vence("2025-12-18", quinze, penal)?
            .first()
            .map(String::as_str),
        Some("2026-01-07")
    );
    // Disponibilizado em 18/12, a publicação pode ser em 21/12 ou só em 07/01: saem as duas.
    let dez = "Manifeste-se a defesa no prazo de 10 (dez) dias.";
    assert_eq!(
        vence("2026-12-18", dez, penal)?,
        ["2027-01-07", "2027-01-18", "2027-02-01"]
    );
    // Longe do recesso, nada muda.
    assert_eq!(vence("2026-03-06", cinco, penal)?.len(), 1);
    Ok(())
}

/// Defeito 329: o prazo do réu preso parecia vencer antes de começar.
#[test]
fn conta_do_reu_preso_mostra_o_proprio_comeco() -> Result<(), Box<dyn std::error::Error>> {
    let texto = "Intime-se a defesa do réu preso para resposta à acusação no prazo de 10 dias.";
    let ler = |dia: &str, classe| -> Result<String, chrono::ParseError> {
        let o = Origem {
            texto,
            tribunal: "TJES",
            orgao: "Vara Única",
            classe,
        };
        Ok(prazo_do_teor(&o, dia.parse()?, &Calendario::default()).0)
    };
    let md = ler("2026-12-17", "OUTROS")?;
    let linhas: Vec<&str> = md.lines().collect();
    let i = linhas
        .iter()
        .position(|l| l.starts_with("- **Vencimento estimado:** 07/01/2027"))
        .ok_or("sem a conta do réu preso")?;
    assert_eq!(
        linhas.get(i + 1),
        Some(&"  - **Começo desta conta:** 21/12/2026, com a publicação em 18/12/2026"),
        "{md}"
    );
    assert!(md.contains("- **Início do prazo (estimado):** 21/01/2027 (a conta"));
    // Só a conta que começa em outro dia diz o dela.
    assert_eq!(md.matches("Começo desta conta").count(), 1, "{md}");
    // Longe do recesso, ou no cível, não há outro começo.
    for (dia, classe) in [
        ("2026-03-06", "OUTROS"),
        ("2026-12-17", "Execução de Alimentos"),
    ] {
        assert!(!ler(dia, classe)?.contains("outro dia"), "{dia}");
        assert!(!ler(dia, classe)?.contains("Começo desta conta"), "{dia}");
    }
    Ok(())
}

/// O que a rodada real de 25/12/2026 achou, em textos inventados.
#[test]
fn achados_da_rodada_real() -> Result<(), Box<dyn std::error::Error>> {
    type Lido = (Vec<(String, Option<String>)>, Option<&'static str>, String);
    let cal = Calendario::default();
    let ler = |dia: &str, texto, classe| -> Result<Lido, chrono::ParseError> {
        let o = Origem {
            texto,
            tribunal: "TJES",
            orgao: "Vara Única",
            classe,
        };
        let p = calcular(&o, &datas(dia.parse()?, &cal), &cal);
        let contas = p
            .contas
            .iter()
            .map(|c| (c.vencimento.to_string(), c.terceiro.clone()))
            .collect();
        Ok((contas, p.peca, p.avisos.join("\n")))
    };
    let seu = |v: &str| (v.to_string(), None);
    let de = |v: &str, quem: &str| (v.to_string(), Some(quem.to_string()));

    // Réu preso no texto, com a classe que não diz nada: a conta que não para vem primeiro.
    let preso =
        "Intime-se a defesa do réu preso para resposta à acusação no prazo de 10 (dez) dias.";
    let (contas, _, avisos) = ler("2026-12-17", preso, "OUTROS")?;
    assert_eq!(contas.first(), Some(&seu("2027-01-07")), "{contas:?}");
    assert!(contas.contains(&seu("2027-02-03")), "{contas:?}");
    assert!(avisos.contains("o teor fala em processo criminal"));
    // Classe civil continua só com a conta civil.
    let (contas, ..) = ler("2026-12-17", preso, "Execução de Alimentos")?;
    assert_eq!(contas, [seu("2027-02-03")]);

    let civel = "Procedimento Comum Cível";
    let (contas, ..) = ler("2026-03-06", "Intime-se o Departamento Estadual de Obras para que, no prazo de 48 horas, cumpra a ordem. Intime-se a parte autora para réplica no prazo de 15 dias.", civel)?;
    assert_eq!(
        contas,
        [seu("2026-03-30"), de("2026-03-11", "departamento")]
    );
    for (texto, vence, quem) in [
        (
            "Intime-se o Município para que cumpra a ordem no prazo de 48 horas.",
            "2026-03-11",
            "municipio",
        ),
        (
            "Oficie-se. Determino que o Estado libere o alvará no prazo de 5 dias.",
            "2026-03-16",
            "estado",
        ),
    ] {
        let (contas, ..) = ler("2026-03-06", texto, civel)?;
        assert_eq!(contas, [de(vence, quem)], "{texto}");
    }
    // A ordem é do Município; a decisão ainda abre recurso para a parte.
    let (contas, ..) = ler(
        "2026-03-06",
        "Defiro a tutela para determinar ao Município que, no prazo de 5 dias, libere o alvará.",
        civel,
    )?;
    assert_eq!(
        contas,
        [
            seu("2026-03-16"),
            seu("2026-03-30"),
            de("2026-03-16", "municipio")
        ]
    );
    // "Cumpra" que abre ordem nova para a parte continua sendo dela.
    let (contas, ..) = ler(
        "2026-03-06",
        "Intime-se o Município. Cumpra a parte autora a decisão no prazo de 5 dias.",
        civel,
    )?;
    assert_eq!(contas, [seu("2026-03-16")]);

    let (contas, _, avisos) = ler(
        "2026-03-06",
        "Cite-se o requerido para contestar no prazo de 30 dias.",
        civel,
    )?;
    assert!(contas.contains(&seu("2026-04-22")), "{contas:?}");
    assert!(avisos.contains("é de quem vai ser citado"));
    let (.., avisos) = ler(
        "2026-03-06",
        "Solicite-se resposta no prazo de 10 dias.",
        civel,
    )?;
    assert!(!avisos.contains("citado"), "{avisos}");

    let (contas, peca, avisos) = ler("2026-03-06", "Designo audiência para 23/04/2026, às 14h30. Documentos associados ao processo: Manifestação MP, Documento de comprovação.", civel)?;
    assert_eq!((contas.len(), peca), (0, None));
    assert!(avisos.contains("audiência marcada para 23/04/2026 às 14:30"));

    for texto in [
        "Intime-se o devedor (por edital, com prazo de 20 dias) para pagar no prazo de 15 dias úteis.",
        "Intime-se o devedor por edital a ser publicado no Diário de Justiça Eletrônico, com prazo de 20 dias, para pagar no prazo de 15 dias úteis.",
        "Intime-se o devedor por edital para, no prazo de 15 dias úteis, pagar o débito.",
        "Intime-se o devedor por edital, com o prazo de dilação de 20 (vinte) dias, para pagar no prazo de 15 dias úteis.",
    ] {
        let (contas, ..) = ler("2026-03-06", texto, "Cumprimento de Sentença")?;
        assert_eq!(contas, [seu("2026-03-30")], "{texto}");
    }
    Ok(())
}

#[test]
fn prazo_so_de_outro_nao_sai_como_seu() -> Result<(), Box<dyn std::error::Error>> {
    let o = Origem {
        texto: "Intime-se o Município para que, no prazo de 48 horas, cumpra a ordem.",
        tribunal: "TJES",
        orgao: "Vara Única",
        classe: "Procedimento Comum Cível",
    };
    let (md, _) = prazo_do_teor(&o, "2026-03-06".parse()?, &Calendario::default());
    assert!(md.contains("**Prazo dado a outro:** 11/03/2026"), "{md}");
    assert!(!md.contains("Vencimento estimado"), "{md}");
    Ok(())
}

/// Prazo que a leitura mais seletiva não pode esconder: texto e vencimentos que têm de aparecer.
#[test]
fn relato_na_mesma_frase_nao_esconde_a_ordem() -> Result<(), Box<dyn std::error::Error>> {
    let cal = Calendario::default();
    let ds = datas("2026-03-06".parse()?, &cal);
    for (texto, vence) in [
        ("Tendo em vista a apelação interposta contra a sentença que julgou procedente o pedido, intime-se o apelado para apresentar contrarrazões no prazo de 15 dias.", "2026-03-30"),
        ("Interposta apelação da sentença que julgou procedente o pedido, intime-se a parte autora para contrarrazões.", "2026-03-30"),
        ("A sentença julgou procedente o pedido. Opostos embargos de declaração, intime-se o embargado para se manifestar em 5 dias.", "2026-03-16"),
        ("A parte autora deixou de recolher as custas, devendo fazê-lo no prazo de 5 dias.", "2026-03-16"),
        ("Deverá o autor, que requereu a perícia, depositar os honorários no prazo de 10 dias.", "2026-03-23"),
        ("Defiro o prazo de 5 dias que o autor requereu.", "2026-03-16"),
        ("O executado deixou de pagar o débito, devendo depositar o valor em 3 dias, sob pena de prisão.", "2026-03-12"),
        ("Art. 523 do CPC: deverá o devedor pagar o débito em 15 dias.", "2026-03-30"),
        ("Sob pena de prisão civil, o executado deve quitar o débito em 3 dias.", "2026-03-12"),
        ("Decreto a prisão do executado, que poderá ser revogada se quitar o débito em 3 dias.", "2026-03-12"),
        ("Tendo em vista que o réu deixou de contestar, especifique o autor as provas em 5 dias.", "2026-03-16"),
        ("O juízo concede ao autor, que requereu dilação, o prazo de 10 dias.", "2026-03-23"),
        ("O autor sustenta que pagou. Prazo de 5 dias para comprovação.", "2026-03-16"),
        ("Foi proferida decisão sobre a perícia. Prazo de 5 dias para manifestação.", "2026-03-16"),
        ("O autor alega que não foi ouvido, com vista por 10 dias.", "2026-03-23"),
        ("Julgo procedente o pedido. Interposta apelação, intime-se o apelado para contrarrazões em 15 dias.", "2026-03-30"),
    ] {
        let o = Origem {
            texto,
            tribunal: "TJES",
            orgao: "Vara Cível",
            classe: "Procedimento Comum Cível",
        };
        let p = calcular(&o, &ds, &cal);
        let tem = p.contas.iter().any(|c| c.vencimento.to_string() == vence);
        assert!(tem, "{texto}: {:?}", p.contas);
    }
    // O que fica fora sempre avisa, com ou sem prazo escrito.
    for texto in [
        "O autor requereu que o réu se manifestasse sobre o laudo.",
        "Decreto a prisão civil do executado pelo prazo de 30 (trinta) dias, em regime fechado.",
        "Foi proferido despacho determinando a juntada em 7 dias.",
    ] {
        let o = Origem {
            texto,
            tribunal: "TJES",
            orgao: "Vara Cível",
            classe: "Procedimento Comum Cível",
        };
        let p = calcular(&o, &ds, &cal);
        assert!(p.contas.is_empty(), "{texto}: {:?}", p.contas);
        let avisa = p.avisos.iter().any(|a| a.starts_with("não contei"));
        assert!(avisa, "{texto}: {:?}", p.avisos);
    }
    Ok(())
}
