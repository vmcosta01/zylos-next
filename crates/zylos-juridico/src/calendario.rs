//! Calendário forense (F66.1): dias úteis para contar prazo (CPC, arts. 219, 220 e 224).
//!
//! - **dias sem expediente**: sábados, domingos, feriados nacionais fixos, os móveis que o
//!   foro costuma guardar (carnaval, Sexta-feira Santa e Corpus Christi, a partir da Páscoa
//!   calculada) e o recesso de 20 de dezembro a 20 de janeiro (art. 220), em que os prazos
//!   ficam suspensos;
//! - feriados locais, da UF ou do município, e suspensões do tribunal entram por configuração
//!   ([`Calendario::com_datas`]): o calendário não conhece o que não lhe disseram;
//! - contagem: exclui o dia do começo e inclui o do vencimento, só em dias úteis, e o vencimento
//!   que cai em dia sem expediente passa para o próximo dia útil (art. 224).
//!
//! O resultado é sempre **estimativa**: o tribunal pode ter suspensão que não foi informada, e
//! há prazos em dobro (Fazenda, MP, Defensoria) e regras próprias (juizados) que este módulo
//! não decide. Ele nunca devolve um prazo fatal confirmado.

use std::collections::BTreeSet;

use chrono::{Datelike, Duration, NaiveDate, Weekday};

/// O domingo de Páscoa do ano (algoritmo de Meeus/Jones/Butcher, calendário gregoriano).
pub fn pascoa(ano: i32) -> Option<NaiveDate> {
    let a = ano % 19;
    let b = ano / 100;
    let c = ano % 100;
    let d = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let mes = (h + l - 7 * m + 114) / 31;
    let dia = (h + l - 7 * m + 114) % 31 + 1;
    NaiveDate::from_ymd_opt(ano, u32::try_from(mes).ok()?, u32::try_from(dia).ok()?)
}

/// Feriados nacionais fixos (dia, mês). 20/11 é nacional desde a Lei 14.759/2023.
const FIXOS: &[(u32, u32)] = &[
    (1, 1),
    (21, 4),
    (1, 5),
    (7, 9),
    (12, 10),
    (2, 11),
    (15, 11),
    (20, 11),
    (25, 12),
];

/// O calendário: o que é nacional já vem; o resto se acrescenta.
#[derive(Debug, Clone, Default)]
pub struct Calendario {
    extras: BTreeSet<NaiveDate>,
}

/// Por que um dia não conta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SemExpediente {
    FimDeSemana,
    Feriado,
    Recesso,
    Informado,
}

impl Calendario {
    /// Acrescenta feriados locais e suspensões (ex.: lidos de um arquivo, uma data por linha).
    pub fn com_datas(mut self, datas: impl IntoIterator<Item = NaiveDate>) -> Self {
        self.extras.extend(datas);
        self
    }

    /// Lê datas `AAAA-MM-DD`, uma por linha; `#` comenta. Linha inválida é erro.
    pub fn ler_datas(texto: &str) -> Result<Vec<NaiveDate>, String> {
        texto
            .lines()
            .map(|l| l.split('#').next().unwrap_or_default().trim())
            .filter(|l| !l.is_empty())
            .map(|l| {
                NaiveDate::parse_from_str(l, "%Y-%m-%d")
                    .map_err(|_| format!("data inválida no calendário: {l}"))
            })
            .collect()
    }

    /// Se o dia não tem expediente forense, por quê.
    pub fn sem_expediente(&self, d: NaiveDate) -> Option<SemExpediente> {
        if matches!(d.weekday(), Weekday::Sat | Weekday::Sun) {
            return Some(SemExpediente::FimDeSemana);
        }
        let (dia, mes) = (d.day(), d.month());
        if (mes == 12 && dia >= 20) || (mes == 1 && dia <= 20) {
            return Some(SemExpediente::Recesso);
        }
        if FIXOS.contains(&(dia, mes)) {
            return Some(SemExpediente::Feriado);
        }
        if let Some(p) = pascoa(d.year()) {
            // Carnaval (segunda e terça), Sexta-feira Santa e Corpus Christi.
            let moveis = [-48i64, -47, -2, 60];
            if moveis.iter().any(|&k| p + Duration::days(k) == d) {
                return Some(SemExpediente::Feriado);
            }
        }
        self.extras.contains(&d).then_some(SemExpediente::Informado)
    }

    pub fn util(&self, d: NaiveDate) -> bool {
        self.sem_expediente(d).is_none()
    }

    /// O primeiro dia útil depois de `d`.
    pub fn proximo_util(&self, d: NaiveDate) -> NaiveDate {
        let mut p = d;
        // Um ano inteiro sem dia útil não existe; o teto só impede laço infinito.
        for _ in 0..400 {
            match p.succ_opt() {
                Some(s) => p = s,
                None => return p,
            }
            if self.util(p) {
                return p;
            }
        }
        p
    }

    /// O vencimento de um prazo de `dias` úteis que começa a correr em `inicio` (o primeiro dia
    /// da contagem, já útil): conta `inicio` como o dia 1.
    pub fn vencimento(&self, inicio: NaiveDate, dias: u32) -> NaiveDate {
        let mut d = if self.util(inicio) {
            inicio
        } else {
            self.proximo_util(inicio)
        };
        for _ in 1..dias {
            d = self.proximo_util(d);
        }
        d
    }
}

/// O prazo típico, em dias úteis, para a peça que o teor pede (CPC; regra geral de 5 dias do
/// art. 218, § 3º, quando a lei não fixa outro). Juizados, prazos em dobro e prazos fixados pelo
/// juiz mudam isso: é só o ponto de partida.
pub fn prazo_tipico(peca: &str) -> Option<u32> {
    match peca {
        "contestação" | "réplica" | "contrarrazões" => Some(15),
        "embargos de declaração" => Some(5),
        "manifestação" | "especificação de provas" => Some(5),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dia(a: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(a, m, d).unwrap_or_default()
    }

    #[test]
    fn pascoa_conhecida() {
        assert_eq!(pascoa(2024), Some(dia(2024, 3, 31)));
        assert_eq!(pascoa(2025), Some(dia(2025, 4, 20)));
        assert_eq!(pascoa(2026), Some(dia(2026, 4, 5)));
    }

    #[test]
    fn dias_sem_expediente() {
        let c = Calendario::default();
        assert_eq!(
            c.sem_expediente(dia(2026, 4, 3)),
            Some(SemExpediente::Feriado)
        ); // Sexta Santa
        assert_eq!(
            c.sem_expediente(dia(2026, 2, 16)),
            Some(SemExpediente::Feriado)
        ); // carnaval
        assert_eq!(
            c.sem_expediente(dia(2026, 6, 4)),
            Some(SemExpediente::Feriado)
        ); // Corpus Christi
        assert_eq!(
            c.sem_expediente(dia(2026, 11, 20)),
            Some(SemExpediente::Feriado)
        );
        assert_eq!(
            c.sem_expediente(dia(2026, 12, 22)),
            Some(SemExpediente::Recesso)
        );
        assert_eq!(
            c.sem_expediente(dia(2027, 1, 20)),
            Some(SemExpediente::Recesso)
        );
        assert!(c.util(dia(2027, 1, 21)));
        assert!(c.util(dia(2026, 3, 10)));
        let c = c.com_datas([dia(2026, 3, 10)]);
        assert_eq!(
            c.sem_expediente(dia(2026, 3, 10)),
            Some(SemExpediente::Informado)
        );
    }

    #[test]
    fn contagem_em_dias_uteis() {
        let c = Calendario::default();
        // 15 dias úteis a partir de 2026-03-02 (segunda), sem feriado no caminho: 20/03.
        assert_eq!(c.vencimento(dia(2026, 3, 2), 15), dia(2026, 3, 20));
        // Atravessando a Sexta-feira Santa (03/04/2026): um dia a mais.
        assert_eq!(c.vencimento(dia(2026, 3, 30), 5), dia(2026, 4, 6));
        // Começo em dia sem expediente vai para o próximo útil.
        assert_eq!(c.vencimento(dia(2026, 3, 7), 1), dia(2026, 3, 9));
        // Prazo que entra no recesso fica parado até 21/01.
        assert_eq!(c.vencimento(dia(2026, 12, 18), 2), dia(2027, 1, 21));
    }

    #[test]
    fn datas_do_arquivo() {
        let d = Calendario::ler_datas("# feriados locais\n2026-03-19\n\n2026-06-24 # São João\n");
        assert_eq!(d, Ok(vec![dia(2026, 3, 19), dia(2026, 6, 24)]));
        assert!(Calendario::ler_datas("19/03/2026").is_err());
        assert_eq!(prazo_tipico("contestação"), Some(15));
        assert_eq!(prazo_tipico("outra"), None);
    }
}
