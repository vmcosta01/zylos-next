//! Calendário forense (F66.1): dias úteis para contar prazo (CPC, arts. 219, 220 e 224).
//!
//! - **dias sem expediente**: sábados, domingos, feriados nacionais fixos, os móveis que o
//!   foro costuma guardar (carnaval, Sexta-feira Santa e Corpus Christi, a partir da Páscoa
//!   calculada) e o recesso de 20 de dezembro a 6 de janeiro;
//! - **suspensão dos prazos** até 20 de janeiro (art. 220): de 7 a 20 há expediente e a
//!   publicação vale, mas o prazo só começa ou volta a correr depois. O STJ tem isso por pacífico
//!   (AgInt no AREsp 1.955.924/AL, 2ª Turma, DJe 29/02/2024);
//! - feriados locais, da UF ou do município, e suspensões do tribunal entram por configuração
//!   ([`Calendario::com_datas`]): o calendário não conhece o que não lhe disseram;
//! - o calendário próprio do tribunal, com o ato de cada dia, entra por
//!   [`Calendario::do_tribunal`];
//! - contagem: exclui o dia do começo e inclui o do vencimento, só em dias úteis, e o vencimento
//!   que cai em dia sem expediente passa para o próximo dia útil (art. 224).
//!
//! O resultado é sempre **estimativa**: o tribunal pode ter suspensão que não foi informada, e
//! há prazos em dobro (Fazenda, MP, Defensoria) e regras próprias (juizados) que este módulo
//! não decide. Ele nunca devolve um prazo fatal confirmado.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{Datelike, Duration, NaiveDate, Weekday};

use crate::calendario_tribunal::{embutido, vale_para, Dia, Tipo};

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
/// 08/12 é feriado forense em todo o país (Decreto-Lei 8.292/1945, art. 1º).
const FIXOS: &[(u32, u32)] = &[
    (1, 1),
    (21, 4),
    (1, 5),
    (7, 9),
    (12, 10),
    (2, 11),
    (15, 11),
    (20, 11),
    (8, 12),
    (25, 12),
];

/// O calendário: o que é nacional já vem; o resto se acrescenta.
#[derive(Debug, Clone, Default)]
pub struct Calendario {
    extras: BTreeSet<NaiveDate>,
    /// Os dias do TJES lidos da página dele, no lugar dos que vêm no programa.
    tjes: Vec<Dia>,
    /// Os dias do tribunal escolhido em [`Calendario::do_tribunal`].
    dias: BTreeMap<NaiveDate, Dia>,
    /// Se o tribunal escolhido tem calendário próprio; `None`: nenhum escolhido.
    proprio: Option<bool>,
    /// O processo em que o prazo corre mesmo de 7 a 20 de janeiro.
    sem_suspensao: bool,
    /// Se o ponto facultativo conta como dia útil.
    facultativo_util: bool,
}

/// Por que um dia não conta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SemExpediente {
    FimDeSemana,
    Feriado,
    Recesso,
    Informado,
    /// Está no calendário próprio do tribunal.
    Tribunal,
}

impl Calendario {
    /// Acrescenta feriados locais e suspensões (ex.: lidos de um arquivo, uma data por linha).
    pub fn com_datas(mut self, datas: impl IntoIterator<Item = NaiveDate>) -> Self {
        self.extras.extend(datas);
        self
    }

    /// Usa estes dias do TJES no lugar dos que vêm no programa.
    pub fn com_tjes(mut self, dias: Vec<Dia>) -> Self {
        self.tjes = dias;
        self
    }

    /// O calendário com os dias próprios do tribunal que valem para o órgão.
    pub fn do_tribunal(&self, tribunal: &str, orgao: &str) -> Self {
        let mut cal = self.clone();
        cal.dias.clear();
        let mut dias = embutido(tribunal);
        cal.proprio = (!tribunal.trim().is_empty()).then_some(!dias.is_empty());
        if !dias.is_empty() && !self.tjes.is_empty() {
            dias.clone_from(&self.tjes);
        }
        // Na mesma data, quem ganha é o último inserido no mapa: prorrogação primeiro,
        // facultativo depois, feriado e suspensão por último.
        dias.sort_by_key(|d| match d.tipo {
            Tipo::Prorrogacao => 0,
            Tipo::Facultativo => 1,
            Tipo::Feriado | Tipo::Suspensao => 2,
        });
        let valem = dias.into_iter().filter(|d| vale_para(d, orgao));
        cal.dias.extend(valem.map(|d| (d.data, d)));
        cal
    }

    /// O calendário do processo que não para até 20 de janeiro (CPP, art. 798-A, I a III).
    pub fn sem_suspensao(&self) -> Self {
        Self {
            sem_suspensao: true,
            ..self.clone()
        }
    }

    /// O calendário em que o ponto facultativo conta como dia útil.
    pub fn com_facultativo_util(&self) -> Self {
        Self {
            facultativo_util: true,
            ..self.clone()
        }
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

    /// Se o dia não conta prazo, por quê: sem expediente ou na suspensão até 20 de janeiro.
    pub fn sem_expediente(&self, d: NaiveDate) -> Option<SemExpediente> {
        let suspenso = d.month() == 1 && (7..=20).contains(&d.day()) && !self.sem_suspensao;
        match self.fechado(d) {
            Some(SemExpediente::FimDeSemana) => Some(SemExpediente::FimDeSemana),
            _ if suspenso => Some(SemExpediente::Recesso),
            outro => outro,
        }
    }

    /// Se o fórum não abre no dia, por quê.
    fn fechado(&self, d: NaiveDate) -> Option<SemExpediente> {
        if matches!(d.weekday(), Weekday::Sat | Weekday::Sun) {
            return Some(SemExpediente::FimDeSemana);
        }
        let (dia, mes) = (d.day(), d.month());
        if (mes == 12 && dia >= 20) || (mes == 1 && dia <= 6) {
            return Some(SemExpediente::Recesso);
        }
        self.feriado(d)
    }

    /// Se o dia é feriado, do tribunal, nacional ou informado.
    fn feriado(&self, d: NaiveDate) -> Option<SemExpediente> {
        let (dia, mes) = (d.day(), d.month());
        // Antes do feriado nacional: aqui vem o ato que o justifica.
        if let Some(x) = self.dias.get(&d) {
            if x.tipo == Tipo::Facultativo && self.facultativo_util {
                // Só feriado fixo ou informado vale; os móveis não valem nesse dia.
                if FIXOS.contains(&(dia, mes)) || self.extras.contains(&d) {
                    return Some(SemExpediente::Tribunal);
                }
                return None;
            }
            if x.tipo != Tipo::Prorrogacao {
                return Some(SemExpediente::Tribunal);
            }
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

    /// Os pontos facultativos entre as datas que hoje não contam e contariam com
    /// `facultativo_util`, no formato "20/04 Ponto facultativo (Ato ...)".
    pub fn facultativos(&self, inicio: NaiveDate, fim: NaiveDate) -> Vec<String> {
        let util = self.com_facultativo_util();
        let mut saida = Vec::new();
        for d in inicio.iter_days().take_while(|d| *d <= fim) {
            let Some(x) = self.dias.get(&d) else {
                continue;
            };
            if x.tipo == Tipo::Facultativo && !self.util(d) && util.util(d) {
                saida.push(format!("{} {} ({})", d.format("%d/%m"), x.motivo, x.fonte));
            }
        }
        saida
    }

    pub fn util(&self, d: NaiveDate) -> bool {
        self.sem_expediente(d).is_none()
    }

    /// O primeiro dia em que corre prazo depois de `d`.
    pub fn proximo_util(&self, d: NaiveDate) -> NaiveDate {
        Self::proximo(d, |p| self.util(p))
    }

    /// O primeiro dia com expediente depois de `d`, quando a publicação já vale.
    pub fn proximo_expediente(&self, d: NaiveDate) -> NaiveDate {
        Self::proximo(d, |p| self.fechado(p).is_none())
    }

    /// O primeiro dia de semana depois de `d` que não é feriado, mesmo dentro do recesso: com réu
    /// preso o prazo começa nele (STJ, AREsp 3.291.669/SP: início em 22/12, vencimento em 07/01).
    pub fn proximo_mesmo_no_recesso(&self, d: NaiveDate) -> NaiveDate {
        Self::proximo(d, |p| {
            !matches!(p.weekday(), Weekday::Sat | Weekday::Sun) && self.feriado(p).is_none()
        })
    }

    fn proximo(d: NaiveDate, serve: impl Fn(NaiveDate) -> bool) -> NaiveDate {
        let mut p = d;
        // Um ano inteiro sem dia útil não existe; o teto só impede laço infinito.
        for _ in 0..400 {
            match p.succ_opt() {
                Some(s) => p = s,
                None => return p,
            }
            if serve(p) {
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
        self.vence_em(d)
    }

    /// O dia em que vence um prazo que terminaria em `d` (art. 224, § 1º, do CPC).
    pub fn vence_em(&self, d: NaiveDate) -> NaiveDate {
        let mut d = d;
        // O teto só impede laço infinito, como em `proximo_util`.
        for _ in 0..400 {
            let prorroga = self
                .dias
                .get(&d)
                .is_some_and(|x| x.tipo == Tipo::Prorrogacao);
            if self.util(d) && !prorroga {
                break;
            }
            d = self.proximo_util(d);
        }
        d
    }

    /// Por que o dia não conta e de onde isso saiu; o fim de semana e o recesso ficam de fora.
    fn motivo(&self, d: NaiveDate) -> Option<String> {
        let ato = |x: &Dia| format!("{} ({})", x.motivo, x.fonte);
        match self.sem_expediente(d) {
            Some(SemExpediente::FimDeSemana | SemExpediente::Recesso) => None,
            Some(SemExpediente::Tribunal) => self.dias.get(&d).map(ato),
            Some(SemExpediente::Feriado) => Some("feriado forense nacional".into()),
            Some(SemExpediente::Informado) => Some("informado por você".into()),
            None => self
                .dias
                .get(&d)
                .map(|x| format!("só adia o prazo que vence no dia: {}", ato(x))),
        }
    }

    /// Os dias de semana sem prazo entre as datas, com o motivo e a fonte de cada um.
    pub fn sem_prazo(&self, inicio: NaiveDate, fim: NaiveDate) -> Vec<String> {
        let mut grupos: Vec<(NaiveDate, NaiveDate, String)> = Vec::new();
        for d in inicio.iter_days().take_while(|d| *d <= fim) {
            let Some(motivo) = self.motivo(d) else {
                continue;
            };
            match grupos.last_mut() {
                Some((_, ate, m)) if ate.succ_opt() == Some(d) && *m == motivo => *ate = d,
                _ => grupos.push((d, d, motivo)),
            }
        }
        grupos
            .into_iter()
            .map(|(de, ate, motivo)| {
                let de_txt = de.format("%d/%m");
                if de == ate {
                    format!("{de_txt} {motivo}")
                } else {
                    format!("{de_txt} a {} {motivo}", ate.format("%d/%m"))
                }
            })
            .collect()
    }

    /// O que falta no calendário para o período, quando falta.
    pub fn aviso(&self, inicio: NaiveDate, fim: NaiveDate) -> Option<String> {
        if !self.proprio? {
            return Some("não tenho o calendário próprio deste tribunal: só pulei os feriados nacionais, o recesso e o que você informou".into());
        }
        let tem = |ano: i32| {
            self.dias
                .values()
                .any(|d| d.tipo == Tipo::Feriado && d.data.year() == ano)
        };
        (inicio.year()..=fim.year())
            .find(|ano| !tem(*ano))
            .map(|ano| format!("não tenho os feriados de {ano} deste tribunal"))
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
        // Atravessando o Dia da Justiça (terça, 08/12/2026).
        assert_eq!(c.vencimento(dia(2026, 12, 7), 2), dia(2026, 12, 9));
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
    }

    #[test]
    fn calendario_do_tribunal() {
        let base = Calendario::default();
        let tjes = base.do_tribunal("TJES", "Vara Cível de Linhares");
        let trt = base.do_tribunal("TRT17", "");
        assert_eq!(
            tjes.sem_expediente(dia(2026, 4, 13)),
            Some(SemExpediente::Tribunal)
        );
        assert!(trt.util(dia(2026, 4, 13)));
        assert!(tjes.util(dia(2026, 9, 8)));
        assert!(!base
            .do_tribunal("TJES", "1ª Vara Cível de Vitória")
            .util(dia(2026, 9, 8)));
        // O Dia do Servidor foi transferido de 28 para 30/10.
        assert!(tjes.util(dia(2026, 10, 28)) && !tjes.util(dia(2026, 10, 30)));
        assert_eq!(
            tjes.sem_prazo(dia(2026, 11, 9), dia(2026, 11, 20)),
            [
                "12/11 a 13/11 Instabilidade nacional (Portaria CNJ 551/2026) (Ato Normativo TJES 210/2026)",
                "20/11 Dia da Consciência Negra (Ato Normativo TJES 176/2026)"
            ]
        );
        assert!(tjes.aviso(dia(2026, 11, 9), dia(2026, 11, 20)).is_none());
        assert!(tjes.aviso(dia(2027, 12, 9), dia(2028, 2, 1)).is_some());
        assert!(trt.aviso(dia(2026, 11, 9), dia(2026, 11, 20)).is_some());
        assert!(base.aviso(dia(2026, 11, 9), dia(2026, 11, 20)).is_none());
    }

    #[test]
    fn prorrogacao_so_adia_o_que_vence_no_dia() {
        let c = Calendario::default().do_tribunal("TJES", "");
        assert_eq!(c.vencimento(dia(2026, 7, 6), 3), dia(2026, 7, 9));
        assert_eq!(c.vencimento(dia(2026, 7, 6), 4), dia(2026, 7, 9));
        assert_eq!(c.vencimento(dia(2026, 7, 6), 5), dia(2026, 7, 10));
    }
}
