//! Cron de 5 campos: `minuto hora dia-do-mês mês dia-da-semana`.
//!
//! Cada campo aceita `*`, número, faixa (`1-5`), lista (`1,15`) e passo (`*/10`, `0-30/5`).
//! Dia da semana: 0 ou 7 = domingo. Como no cron clássico, se dia-do-mês e dia-da-semana
//! estão os dois restritos, basta casar um deles.

use chrono::{Datelike, Timelike};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cron {
    minutos: Vec<bool>,
    horas: Vec<bool>,
    dias: Vec<bool>,
    meses: Vec<bool>,
    semana: Vec<bool>,
    dia_livre: bool,
    semana_livre: bool,
}

fn campo(t: &str, min: u32, max: u32, nome: &str) -> Result<Vec<bool>, String> {
    let mut v = vec![false; (max + 1) as usize];
    for parte in t.split(',') {
        let (faixa, passo) = match parte.split_once('/') {
            Some((f, p)) => (
                f,
                p.parse::<u32>()
                    .ok()
                    .filter(|p| *p > 0)
                    .ok_or_else(|| format!("passo inválido em {nome}: {parte}"))?,
            ),
            None => (parte, 1),
        };
        let (a, b) = if faixa == "*" {
            (min, max)
        } else if let Some((a, b)) = faixa.split_once('-') {
            let a: u32 = a.parse().map_err(|_| format!("{nome}: {parte}"))?;
            let b: u32 = b.parse().map_err(|_| format!("{nome}: {parte}"))?;
            (a, b)
        } else {
            let a: u32 = faixa.parse().map_err(|_| format!("{nome}: {parte}"))?;
            (a, if parte.contains('/') { max } else { a })
        };
        if a < min || b > max || a > b {
            return Err(format!("{nome} fora de {min}-{max}: {parte}"));
        }
        let mut i = a;
        while i <= b {
            v[i as usize] = true;
            i += passo;
        }
    }
    Ok(v)
}

impl Cron {
    pub fn ler(expr: &str) -> Result<Cron, String> {
        let p: Vec<&str> = expr.split_whitespace().collect();
        if p.len() != 5 {
            return Err(format!(
                "use 5 campos (minuto hora dia mês dia-da-semana), não {}",
                p.len()
            ));
        }
        let mut semana = campo(p[4], 0, 7, "dia-da-semana")?;
        if semana[7] {
            semana[0] = true;
        }
        Ok(Cron {
            minutos: campo(p[0], 0, 59, "minuto")?,
            horas: campo(p[1], 0, 23, "hora")?,
            dias: campo(p[2], 1, 31, "dia")?,
            meses: campo(p[3], 1, 12, "mês")?,
            semana,
            dia_livre: p[2] == "*",
            semana_livre: p[4] == "*",
        })
    }

    /// O minuto de `t` casa com a expressão?
    pub fn casa<T: Datelike + Timelike>(&self, t: &T) -> bool {
        let dia = self.dias[t.day() as usize];
        let sem = self.semana[t.weekday().num_days_from_sunday() as usize];
        let dia_ok = match (self.dia_livre, self.semana_livre) {
            (true, true) => true,
            (true, false) => sem,
            (false, true) => dia,
            (false, false) => dia || sem,
        };
        self.minutos[t.minute() as usize]
            && self.horas[t.hour() as usize]
            && self.meses[t.month() as usize]
            && dia_ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn t(d: u32, h: u32, m: u32) -> chrono::NaiveDateTime {
        // Dezembro de 2026: dia 1 é terça-feira.
        NaiveDate::from_ymd_opt(2026, 12, d)
            .unwrap()
            .and_hms_opt(h, m, 0)
            .unwrap()
    }

    #[test]
    fn casa_dias_uteis_de_manha() {
        let c = Cron::ler("0 8 * * 1-5").unwrap();
        assert!(c.casa(&t(1, 8, 0)));
        assert!(!c.casa(&t(1, 8, 1)));
        assert!(!c.casa(&t(6, 8, 0)), "domingo");
        let c = Cron::ler("*/15 9-10 1,15 * *").unwrap();
        assert!(c.casa(&t(15, 10, 45)));
        assert!(!c.casa(&t(2, 10, 45)));
        let c = Cron::ler("30 6 * * 7").unwrap();
        assert!(c.casa(&t(6, 6, 30)), "7 também é domingo");
        assert!(Cron::ler("60 * * * *").is_err());
        assert!(Cron::ler("* * *").is_err());
        assert!(Cron::ler("*/0 * * * *").is_err());
    }
}
