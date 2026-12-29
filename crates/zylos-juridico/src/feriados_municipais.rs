//! Os feriados municipais do TJES: aviso, nunca entra na conta. Sem rede: recebe o HTML.

use crate::calendario::Calendario;
use crate::calendario_tribunal::cita_lugar;
use crate::normas::sem_acento;
use chrono::NaiveDate;
use regex::Regex;
use serde::{Deserialize, Serialize};

/// Um feriado municipal como a página do TJES o traz.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Municipal {
    pub comarca: String,
    pub inicio: NaiveDate,
    pub fim: NaiveDate,
    pub motivo: String,
}

fn re(padrao: &str) -> Result<Regex, String> {
    Regex::new(padrao).map_err(|e| e.to_string())
}

fn data(texto: &str) -> Result<NaiveDate, String> {
    let texto = texto.trim();
    NaiveDate::parse_from_str(texto, "%d/%m/%Y")
        .ok()
        .filter(|_| texto.len() == 10)
        .ok_or_else(|| format!("data ilegível nos feriados municipais: {texto}"))
}

/// Os itens de uma célula, que vêm separados por `<br>`.
fn itens(celula: &str, br: &Regex) -> Vec<String> {
    br.split(celula)
        .map(crate::feriados_tjes::limpa)
        .filter(|t| !t.is_empty())
        .collect()
}

/// Lê a página de feriados municipais do TJES.
pub fn ler_pagina(html: &str) -> Result<Vec<Municipal>, String> {
    let linhas = re(r"(?is)<tr[^>]*>(.*?)</tr>")?;
    let celulas = re(r"(?is)<td[^>]*>(.*?)</td>")?;
    let br = re(r"(?i)<br\s*/?>")?;
    let mut lista = Vec::new();
    let mut comarcas = 0;
    for linha in linhas.captures_iter(html) {
        // A quarta célula, a legislação, tem itens a menos e não casa com as datas.
        let celulas: Vec<Vec<String>> = celulas
            .captures_iter(&linha[1])
            .map(|c| itens(&c[1], &br))
            .collect();
        let [comarca, datas, motivos, _] = &celulas[..] else {
            continue;
        };
        comarcas += 1;
        let comarca = comarca.join(" ");
        let casam = datas.len() == motivos.len();
        for (i, d) in datas.iter().enumerate() {
            let motivo = motivos.get(i).filter(|_| casam);
            let (inicio, fim) = d.split_once(" - ").unwrap_or((d, d));
            lista.push(Municipal {
                comarca: comarca.clone(),
                inicio: data(inicio)?,
                fim: data(fim)?,
                motivo: motivo.map_or("ver a página", String::as_str).to_string(),
            });
        }
    }
    if comarcas < 5 {
        return Err("a página dos feriados municipais mudou".to_string());
    }
    Ok(lista)
}

/// Os da comarca do órgão que têm pelo menos um dia útil no período.
pub fn no_periodo<'a>(
    lista: &'a [Municipal],
    orgao: &str,
    inicio: NaiveDate,
    fim: NaiveDate,
    cal: &Calendario,
) -> Vec<&'a Municipal> {
    lista
        .iter()
        .filter(|m| {
            // "ARACRUZ E IBIRAÇU" vale para as duas.
            m.comarca
                .split(" E ")
                .any(|c| cita_lugar(orgao, &sem_acento(c.trim())))
        })
        .filter(|m| {
            let inicio = inicio.max(m.inicio);
            let fim = fim.min(m.fim);
            inicio
                .iter_days()
                .take_while(|d| *d <= fim)
                .any(|d| cal.util(d))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendario::Calendario;

    const PAGINA: &str = r#"<table>
<tr><th>Comarca</th><th>Data</th><th>Feriado</th><th>Legislação</th></tr>
<tr><td>Vila Velha</td><td>24/06/2026</td><td>Aniversário de Vila Velha</td><td>Lei 1</td></tr>
<tr><td>Vitória</td><td>20/12/2026 - 06/01/2027</td><td>Recesso</td><td>Lei 2</td></tr>
<tr><td>ARACRUZ E IBIRAÇU</td><td>14/08/2026</td><td>Festa</td><td>Lei 3</td></tr>
<tr><td>Serra</td><td>10/09/2026</td><td>Feriado</td><td>Lei 4</td></tr>
<tr><td>Cachoeiro de Itapemirim</td><td>11/09/2026</td><td>Feriado</td><td>Lei 5</td></tr>
</table>"#;

    fn data(texto: &str) -> NaiveDate {
        NaiveDate::parse_from_str(texto, "%d/%m/%Y").unwrap()
    }

    #[test]
    fn item_simples_e_periodo() {
        let itens = ler_pagina(PAGINA).unwrap();
        assert_eq!(itens.len(), 5);
        assert_eq!(itens[0].comarca, "Vila Velha");
        assert_eq!(itens[0].inicio, data("24/06/2026"));
        assert_eq!(itens[0].fim, data("24/06/2026"));
        assert_eq!(itens[0].motivo, "Aniversário de Vila Velha");
        assert_eq!(itens[1].inicio, data("20/12/2026"));
        assert_eq!(itens[1].fim, data("06/01/2027"));
    }

    #[test]
    fn linha_de_duas_comarcas() {
        let itens = ler_pagina(PAGINA).unwrap();
        let cal = Calendario::default();
        let orgao = "1ª Vara Cível de Aracruz";
        let achados = no_periodo(&itens, orgao, data("01/08/2026"), data("31/08/2026"), &cal);
        assert_eq!(achados.len(), 1);
        assert_eq!(achados[0].comarca, "ARACRUZ E IBIRAÇU");
    }

    #[test]
    fn motivo_a_menos_manda_ver_a_pagina() {
        let html = PAGINA.replace(
            "<td>10/09/2026</td><td>Feriado</td><td>Lei 4</td>",
            "<td>10/09/2026<br>11/09/2026</td><td>Feriado</td><td>Lei 4</td>",
        );
        let itens = ler_pagina(&html).unwrap();
        assert_eq!(itens.len(), 6);
        assert_eq!(itens[3].motivo, "ver a página");
        assert_eq!(itens[4].motivo, "ver a página");
    }

    #[test]
    fn varios_itens_casam_pela_posicao_e_a_lei_fica_de_fora() {
        let html = PAGINA.replace(
            "<td>10/09/2026</td><td>Feriado</td><td>Lei 4</td>",
            "<td>\n10/09/2026<br>12/09/2026 - 14/09/2026<br>  </td><td>Um<br>Dois </td><td>Lei 4</td>",
        );
        let itens = ler_pagina(&html).unwrap();
        assert_eq!(
            (itens[3].motivo.as_str(), itens[4].motivo.as_str()),
            ("Um", "Dois")
        );
        assert_eq!(itens[4].inicio, data("12/09/2026"));
        assert_eq!(itens[4].fim, data("14/09/2026"));
    }

    #[test]
    fn data_ilegivel_e_erro() {
        assert!(ler_pagina(&PAGINA.replace("10/09/2026", "10/09")).is_err());
        assert!(ler_pagina(&PAGINA.replace("10/09/2026", "10/09/26")).is_err());
    }

    #[test]
    fn pagina_estranha_e_erro() {
        assert_eq!(
            ler_pagina("<p>nada</p>").unwrap_err(),
            "a página dos feriados municipais mudou"
        );
    }

    #[test]
    fn orgao_de_outra_comarca_nao_casa() {
        let itens = ler_pagina(PAGINA).unwrap();
        let cal = Calendario::default();
        let achados = no_periodo(
            &itens,
            "1ª Vara Cível de Vitória",
            data("01/06/2026"),
            data("30/06/2026"),
            &cal,
        );
        assert!(achados.is_empty());
    }

    #[test]
    fn dia_que_a_conta_ja_pula_nao_avisa() {
        let itens = ler_pagina(PAGINA).unwrap();
        let dia = data("24/06/2026");
        let achados =
            |cal: &Calendario| no_periodo(&itens, "1ª Vara de Vila Velha", dia, dia, cal).len();
        assert_eq!(achados(&Calendario::default()), 1);
        assert_eq!(achados(&Calendario::default().com_datas([dia])), 0);
    }
}
