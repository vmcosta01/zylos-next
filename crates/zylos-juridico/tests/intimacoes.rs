//! Banco de intimações de exemplo (F82.1), inventadas e com o vencimento certo ao lado. As do
//! arquivo saem na sexta 06/03/2026: publicadas em 09/03, prazo a partir de 10/03.

use chrono::NaiveDate;
use serde::Deserialize;
use zylos_juridico::calendario::Calendario;
use zylos_juridico::djen::datas;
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
    // Longe do recesso, nada muda.
    assert_eq!(vence("2026-03-06", cinco, penal)?.len(), 1);
    Ok(())
}
