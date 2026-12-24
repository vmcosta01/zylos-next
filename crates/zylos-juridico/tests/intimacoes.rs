//! Banco de intimações de exemplo (F82.1), inventadas e com o vencimento certo ao lado. Todas
//! disponibilizadas na sexta 06/03/2026: publicadas em 09/03, prazo a partir de 10/03.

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
