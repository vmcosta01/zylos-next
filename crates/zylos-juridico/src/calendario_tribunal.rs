//! Os dias sem prazo de cada tribunal, com o ato que justifica cada um (F82.1).

use chrono::{Datelike, NaiveDate};
use std::collections::BTreeSet;

/// O que acontece no dia. `Prorrogacao`: o dia conta, mas o prazo que vence nele passa para o
/// próximo dia útil.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tipo {
    Feriado,
    Facultativo,
    Suspensao,
    Prorrogacao,
}

/// Um dia sem prazo e o ato que o justifica.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Dia {
    pub data: NaiveDate,
    pub tipo: Tipo,
    pub alcance: String,
    pub motivo: String,
    pub fonte: String,
}

const TJES: &str = include_str!("calendarios/tjes.txt");

fn tipo_de(s: &str) -> Option<Tipo> {
    match s {
        "feriado" => Some(Tipo::Feriado),
        "facultativo" => Some(Tipo::Facultativo),
        "suspensao" => Some(Tipo::Suspensao),
        "prorrogacao" => Some(Tipo::Prorrogacao),
        _ => None,
    }
}

fn tipo_para(t: Tipo) -> &'static str {
    match t {
        Tipo::Feriado => "feriado",
        Tipo::Facultativo => "facultativo",
        Tipo::Suspensao => "suspensao",
        Tipo::Prorrogacao => "prorrogacao",
    }
}

fn linha_para_dias(linha: &str, n: usize) -> Result<Vec<Dia>, String> {
    let partes: Vec<&str> = linha.split('|').map(str::trim).collect();
    let [data, tipo_s, alcance, motivo, fonte] = partes[..] else {
        return Err(format!("linha {n}: esperados 5 campos separados por |"));
    };
    if partes.iter().any(|c| c.is_empty()) {
        return Err(format!("linha {n}: campo vazio"));
    }
    let Some(tipo) = tipo_de(&crate::normas::sem_acento(tipo_s)) else {
        return Err(format!("linha {n}: tipo desconhecido: {tipo_s}"));
    };
    let ler = |s: &str| {
        NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d")
            .map_err(|_| format!("linha {n}: data inválida: {s}"))
    };
    let (a, b) = data.split_once("..").unwrap_or((data, data));
    let (ini, fim) = (ler(a)?, ler(b)?);
    if fim < ini {
        return Err(format!("linha {n}: fim antes do começo"));
    }
    if (fim - ini).num_days() > 365 {
        return Err(format!("linha {n}: período maior que 366 dias"));
    }
    let alcance = crate::normas::sem_acento(alcance);
    Ok(ini
        .iter_days()
        .take_while(|d| *d <= fim)
        .map(|d| Dia {
            data: d,
            tipo,
            alcance: alcance.clone(),
            motivo: motivo.to_string(),
            fonte: fonte.to_string(),
        })
        .collect())
}

/// Lê o arquivo: `data ou AAAA-MM-DD..AAAA-MM-DD | tipo | alcance | motivo | fonte`, `#` comenta.
pub fn ler(texto: &str) -> Result<Vec<Dia>, String> {
    let mut dias = Vec::new();
    for (i, linha) in texto.lines().enumerate() {
        let linha = linha.trim();
        if linha.is_empty() || linha.starts_with('#') {
            continue;
        }
        dias.extend(linha_para_dias(linha, i + 1)?);
    }
    Ok(dias)
}

/// O arquivo com um dia por linha, em ordem; [`ler`] devolve os mesmos dias.
pub fn escrever(dias: &[Dia]) -> String {
    let mut ordenados: Vec<&Dia> = dias.iter().collect();
    ordenados.sort();
    let mut saida = String::new();
    for d in ordenados {
        saida.push_str(&format!(
            "{} | {} | {} | {} | {}\n",
            d.data.format("%Y-%m-%d"),
            tipo_para(d.tipo),
            d.alcance,
            d.motivo,
            d.fonte
        ));
    }
    saida
}

/// O calendário que vem no programa; vazio quando não há um do tribunal.
pub fn embutido(tribunal: &str) -> Vec<Dia> {
    let t = crate::normas::sem_acento(tribunal);
    let t = t.trim();
    if t == "tjes" || t == "tribunal de justica do estado do espirito santo" {
        ler(TJES).unwrap_or_default()
    } else {
        Vec::new()
    }
}

/// Se o dia vale para o órgão: "todos" ou um lugar que aparece no nome dele.
pub fn vale_para(d: &Dia, orgao: &str) -> bool {
    if d.alcance == "todos" {
        return true;
    }
    cita_lugar(orgao, &d.alcance)
}

/// Se `lugar_sem_acento` aparece como palavras inteiras no nome do órgão.
pub(crate) fn cita_lugar(orgao: &str, lugar_sem_acento: &str) -> bool {
    let orgao = crate::normas::sem_acento(orgao);
    let orgao: String = orgao
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    let orgao = format!(" {orgao} ");
    let lugar: String = lugar_sem_acento
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    let lugar = format!(
        " {} ",
        lugar.split_whitespace().collect::<Vec<_>>().join(" ")
    );
    orgao.contains(&lugar)
}

/// Junta a lista nova: os feriados dela substituem os do mesmo ano; as suspensões ficam.
pub fn atualizar(antigos: &[Dia], novos: &[Dia]) -> Vec<Dia> {
    let anos: BTreeSet<i32> = novos
        .iter()
        .filter(|d| matches!(d.tipo, Tipo::Feriado | Tipo::Facultativo))
        .map(|d| d.data.year())
        .collect();
    let mut resultado: Vec<Dia> = antigos
        .iter()
        .filter(|d| {
            !(matches!(d.tipo, Tipo::Feriado | Tipo::Facultativo) && anos.contains(&d.data.year()))
        })
        .cloned()
        .collect();
    for n in novos {
        if !resultado
            .iter()
            .any(|d| d.data == n.data && d.tipo == n.tipo && d.alcance == n.alcance)
        {
            resultado.push(n.clone());
        }
    }
    resultado
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dia(s: &str) -> Dia {
        ler(s).unwrap().into_iter().next().unwrap()
    }

    #[test]
    fn ida_e_volta() {
        let texto = "2026-04-13 | feriado | todos | Nossa Senhora da Penha | Ato Normativo TJES 176/2026\n2026-11-12..2026-11-13 | suspensao | todos | Instabilidade nacional | Ato Normativo TJES 210/2026\n";
        let dias = ler(texto).unwrap();
        assert_eq!(dias.len(), 3);
        assert_eq!(ler(&escrever(&dias)).unwrap(), dias);
    }

    #[test]
    fn linha_invalida_com_numero() {
        let texto = "# comentário\n2026-04-13 | feriado | todos | X | Y\nlinha ruim\n";
        assert!(ler(texto).unwrap_err().contains("linha 3"));
    }

    #[test]
    fn alcance_palavra_inteira() {
        let d = dia("2026-09-08 | feriado | vitoria | Nossa Senhora da Vitória | Ato 1");
        assert!(vale_para(&d, "1ª Vara Cível de Vitória"));
        assert!(!vale_para(&d, "Vara Única de Vitorino"));
    }

    #[test]
    fn atualizar_troca_e_guarda_suspensao() {
        let antigos = ler("2026-10-28 | feriado | todos | Dia do Servidor | Ato 1\n2026-11-12 | suspensao | todos | Instabilidade | Ato 2\n").unwrap();
        let novos = ler("2026-10-30 | feriado | todos | Dia do Servidor | Ato 3\n").unwrap();
        let resultado = atualizar(&antigos, &novos);
        assert_eq!(resultado.len(), 2);
        assert!(resultado.iter().any(|d| d.data.to_string() == "2026-10-30"));
        assert!(resultado.iter().any(|d| d.tipo == Tipo::Suspensao));
    }

    #[test]
    fn tribunal_desconhecido_vazio() {
        assert!(embutido("TRT17").is_empty());
        assert!(embutido("TJES").len() > 40, "{:?}", ler(TJES));
    }
}
