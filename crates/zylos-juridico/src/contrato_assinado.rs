//! Contrato depois de assinado (F99.6): vigência, renovação automática, aviso prévio e obrigações
//! que se repetem, cada um com o trecho do contrato de onde saiu, e os avisos de cada dia.

use std::collections::BTreeSet;

use chrono::{Datelike, Days, Months, NaiveDate, Weekday};
use serde::{Deserialize, Serialize};

use crate::painel_dia::Urgencia;

/// Com quantos dias de antecedência o painel avisa do fim, da renovação e do aviso prévio.
const DIAS_ANTES: i64 = 30;
/// Antecedência das obrigações.
const DIAS_ANTES_OBRIGACAO: i64 = 7;
/// Por quantos dias o que já passou continua no painel.
const DIAS_DEPOIS: i64 = 30;
const TRECHO_MIN: usize = 10;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Obrigacao {
    pub descricao: String,
    pub primeira: NaiveDate,
    /// De quantos em quantos meses se repete; `None` é uma vez só.
    #[serde(default)]
    pub cada_meses: Option<u32>,
    pub trecho: String,
}

/// O que o contrato diz. Toda regra traz o trecho de onde saiu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dados {
    pub titulo: String,
    pub outra_parte: String,
    /// O último dia da vigência.
    #[serde(default)]
    pub fim: Option<NaiveDate>,
    #[serde(default)]
    pub fim_trecho: Option<String>,
    /// Por quantos meses renova sozinho.
    #[serde(default)]
    pub renova_meses: Option<u32>,
    #[serde(default)]
    pub renova_trecho: Option<String>,
    /// Dias corridos antes do fim para avisar que não quer renovar.
    #[serde(default)]
    pub aviso_dias: Option<u32>,
    #[serde(default)]
    pub aviso_trecho: Option<String>,
    #[serde(default)]
    pub obrigacoes: Vec<Obrigacao>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contrato {
    pub id: u64,
    #[serde(flatten)]
    pub dados: Dados,
    pub arquivo: String,
    pub guardado_em: NaiveDate,
    pub por: String,
    #[serde(default)]
    pub encerrado_em: Option<NaiveDate>,
    /// As chaves dos avisos que a pessoa já resolveu.
    #[serde(default)]
    pub resolvidos: BTreeSet<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Aviso {
    pub contrato: u64,
    /// Diz qual aviso é este, para a pessoa marcar como resolvido.
    pub chave: String,
    pub titulo: String,
    pub urgencia: Urgencia,
    pub motivo: String,
    pub data: NaiveDate,
    pub trecho: String,
}

impl Dados {
    /// Cada regra com o nome dela e o trecho, para conferir no arquivo.
    pub fn trechos(&self) -> Vec<(String, &str)> {
        let mut v = Vec::new();
        for (nome, existe, trecho) in [
            ("fim", self.fim.is_some(), &self.fim_trecho),
            (
                "renova_meses",
                self.renova_meses.is_some(),
                &self.renova_trecho,
            ),
            ("aviso_dias", self.aviso_dias.is_some(), &self.aviso_trecho),
        ] {
            if existe {
                v.push((nome.to_string(), trecho.as_deref().unwrap_or_default()));
            }
        }
        for o in &self.obrigacoes {
            v.push((format!("obrigação \"{}\"", o.descricao), o.trecho.as_str()));
        }
        v
    }

    /// O que impede de acompanhar este contrato.
    pub fn problema(&self) -> Option<String> {
        if self.titulo.trim().is_empty() || self.outra_parte.trim().is_empty() {
            return Some("faltam o título e a outra parte".into());
        }
        if self.fim.is_none() && self.obrigacoes.is_empty() {
            return Some("sem data de fim e sem obrigação, não há o que avisar".into());
        }
        if self.fim.is_none() && (self.renova_meses.is_some() || self.aviso_dias.is_some()) {
            return Some("renovação e aviso prévio precisam da data de fim".into());
        }
        let meses = self
            .renova_meses
            .iter()
            .chain(self.obrigacoes.iter().filter_map(|o| o.cada_meses.as_ref()));
        if meses.into_iter().any(|m| !(1..=120).contains(m)) {
            return Some("os meses vão de 1 a 120".into());
        }
        if self.aviso_dias.is_some_and(|d| !(1..=365).contains(&d)) {
            return Some("o aviso prévio vai de 1 a 365 dias".into());
        }
        self.trechos()
            .iter()
            .find(|(_, t)| t.trim().chars().count() < TRECHO_MIN)
            .map(|(nome, _)| format!("falta o trecho do contrato que diz: {nome}"))
    }
}

/// `inicio` mais `n` vezes `meses`, sempre a partir do dia original: 31/01 não vira dia 28 para
/// sempre.
fn repetida(inicio: NaiveDate, meses: u32, n: u32) -> Option<NaiveDate> {
    inicio.checked_add_months(Months::new(meses.checked_mul(n)?))
}

fn br(d: NaiveDate) -> String {
    d.format("%d/%m/%Y").to_string()
}

fn urgencia(data: NaiveDate, hoje: NaiveDate) -> Urgencia {
    match (data - hoje).num_days() {
        ..=3 => Urgencia::Critica,
        4..=7 => Urgencia::Alta,
        _ => Urgencia::Media,
    }
}

/// O último dia de semana até `data`.
fn dia_de_semana(data: NaiveDate) -> NaiveDate {
    let volta = match data.weekday() {
        Weekday::Sat => 1,
        Weekday::Sun => 2,
        _ => 0,
    };
    data.checked_sub_days(Days::new(volta)).unwrap_or(data)
}

impl Contrato {
    /// O que o painel mostra hoje, sem o que a pessoa já resolveu.
    pub fn avisos(&self, hoje: NaiveDate) -> Vec<Aviso> {
        if self.encerrado_em.is_some() {
            return Vec::new();
        }
        let mut v = Vec::new();
        match (self.dados.fim, self.dados.renova_meses) {
            (Some(fim), Some(meses)) => self.da_renovacao(fim, meses, hoje, &mut v),
            (Some(fim), None) => self.do_fim(fim, hoje, &mut v),
            (None, _) => {}
        }
        for o in &self.dados.obrigacoes {
            self.da_obrigacao(o, hoje, &mut v);
        }
        v.sort_by_key(|a| a.data);
        v
    }

    fn por_aviso(
        &self,
        v: &mut Vec<Aviso>,
        chave: String,
        data: NaiveDate,
        urgencia: Urgencia,
        motivo: String,
        trecho: Option<&str>,
    ) {
        if !self.resolvidos.contains(&chave) {
            v.push(Aviso {
                contrato: self.id,
                chave,
                titulo: format!("{}, com {}", self.dados.titulo, self.dados.outra_parte),
                urgencia,
                motivo,
                data,
                trecho: trecho.unwrap_or_default().into(),
            });
        }
    }

    fn do_fim(&self, fim: NaiveDate, hoje: NaiveDate, v: &mut Vec<Aviso>) {
        let faltam = (fim - hoje).num_days();
        if !(-DIAS_DEPOIS..=DIAS_ANTES).contains(&faltam) {
            return;
        }
        let motivo = if faltam < 0 {
            format!("terminou em {} e não renova sozinho", br(fim))
        } else {
            format!("termina em {} e não renova sozinho", br(fim))
        };
        let trecho = self.dados.fim_trecho.as_deref();
        let u = if faltam < 0 {
            Urgencia::Media
        } else {
            urgencia(fim, hoje)
        };
        self.por_aviso(v, format!("fim:{fim}"), fim, u, motivo, trecho);
    }

    fn da_renovacao(&self, fim: NaiveDate, meses: u32, hoje: NaiveDate, v: &mut Vec<Aviso>) {
        // Com aviso maior que o ciclo, o dia de avisar de um ciclo cai antes do fim do anterior.
        let adiante = DIAS_ANTES + i64::from(self.dados.aviso_dias.unwrap_or(0));
        let ciclos = (0u32..)
            .map_while(|n| repetida(fim, meses, n))
            .skip_while(|f| *f < hoje)
            .take_while(|f| (*f - hoje).num_days() <= adiante);
        for (i, f) in ciclos.enumerate() {
            let Some(dias) = self.dados.aviso_dias else {
                let motivo = format!("renova sozinho depois de {}, por {meses} meses", br(f));
                let trecho = self.dados.renova_trecho.as_deref();
                let u = urgencia(f, hoje);
                self.por_aviso(v, format!("renova:{f}"), f, u, motivo, trecho);
                continue;
            };
            let Some(limite) = f.checked_sub_days(Days::new(dias.into())) else {
                continue;
            };
            let trecho = self.dados.aviso_trecho.as_deref();
            let chave = format!("aviso:{limite}");
            if limite < hoje {
                // Quem já resolveu o aviso não precisa saber que o prazo dele passou.
                if i == 0 {
                    let motivo = format!(
                        "o prazo para avisar que não quer renovar passou em {}; renova sozinho \
                         depois de {}, por {meses} meses",
                        br(limite),
                        br(f)
                    );
                    self.por_aviso(v, chave, limite, Urgencia::Media, motivo, trecho);
                }
            } else {
                let util = dia_de_semana(limite);
                let mut motivo = format!(
                    "para não renovar, avise a outra parte até {}; sem aviso, renova sozinho \
                     depois de {}, por {meses} meses",
                    br(limite),
                    br(f)
                );
                if util != limite {
                    motivo.push_str(&format!(
                        ". O último dia cai no fim de semana: avise até {}",
                        br(util)
                    ));
                }
                self.por_aviso(v, chave, limite, urgencia(util, hoje), motivo, trecho);
            }
        }
    }

    fn da_obrigacao(&self, o: &Obrigacao, hoje: NaiveDate, v: &mut Vec<Aviso>) {
        let datas = (0u32..).map_while(|n| match o.cada_meses {
            Some(m) => repetida(o.primeira, m, n),
            None => (n == 0).then_some(o.primeira),
        });
        for d in datas.take_while(|d| (*d - hoje).num_days() <= DIAS_ANTES_OBRIGACAO) {
            let acabou = self.dados.renova_meses.is_none() && self.dados.fim.is_some_and(|f| d > f);
            // O que venceu antes de o contrato entrar aqui não é novidade.
            if acabou || d < self.guardado_em || (hoje - d).num_days() > DIAS_DEPOIS {
                continue;
            }
            let quando = if d < hoje { "venceu em" } else { "vence em" };
            let motivo = format!("{}: {quando} {}", o.descricao, br(d));
            let chave = format!("obrigacao:{}:{d}", o.descricao);
            self.por_aviso(v, chave, d, urgencia(d, hoje), motivo, Some(&o.trecho));
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn d(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    fn contrato(dados: Dados) -> Contrato {
        Contrato {
            id: 1,
            dados,
            arquivo: "contrato.docx".into(),
            guardado_em: d("2026-01-10"),
            por: "teste".into(),
            encerrado_em: None,
            resolvidos: BTreeSet::new(),
        }
    }

    fn aluguel() -> Dados {
        Dados {
            titulo: "Aluguel da sala".into(),
            outra_parte: "Imobiliária Fictícia".into(),
            fim: Some(d("2026-12-31")),
            fim_trecho: Some("vigência até 31/12/2026".into()),
            renova_meses: Some(12),
            renova_trecho: Some("renova-se por doze meses".into()),
            aviso_dias: Some(60),
            aviso_trecho: Some("aviso com 60 dias de antecedência".into()),
            obrigacoes: vec![],
        }
    }

    #[test]
    fn avisa_na_data_certa_do_aviso_previo() {
        let c = contrato(aluguel());
        assert_eq!(c.dados.problema(), None);
        // 60 dias antes de 31/12/2026 é 01/11/2026, um domingo.
        assert!(c.avisos(d("2026-10-01")).is_empty());
        let a = c.avisos(d("2026-10-02"));
        assert_eq!((a.len(), a[0].data), (1, d("2026-11-01")));
        assert_eq!(a[0].urgencia, Urgencia::Media);
        assert!(a[0].motivo.contains("avise até 30/10/2026"), "{a:?}");
        assert_eq!(c.avisos(d("2026-10-28"))[0].urgencia, Urgencia::Critica);
        assert_eq!(c.avisos(d("2026-11-01")).len(), 1);
        assert!(c.avisos(d("2026-11-02"))[0].motivo.contains("passou"));
        // Renovou: o próximo ciclo avisa de novo.
        assert!(c.avisos(d("2027-02-01")).is_empty());
        assert_eq!(c.avisos(d("2027-10-20"))[0].data, d("2027-11-01"));
    }

    #[test]
    fn resolvido_some_ate_o_proximo_ciclo() {
        let mut c = contrato(aluguel());
        let chave = c.avisos(d("2026-10-20"))[0].chave.clone();
        c.resolvidos.insert(chave);
        assert!(c.avisos(d("2026-10-20")).is_empty());
        assert!(c.avisos(d("2026-11-20")).is_empty());
        assert_eq!(c.avisos(d("2027-10-20")).len(), 1);
        c.encerrado_em = Some(d("2027-01-01"));
        assert!(c.avisos(d("2027-10-20")).is_empty());
    }

    #[test]
    fn aviso_maior_que_o_ciclo_olha_o_ciclo_seguinte() {
        let c = contrato(Dados {
            fim: Some(d("2026-03-31")),
            renova_meses: Some(1),
            aviso_dias: Some(30),
            ..aluguel()
        });
        let datas: Vec<NaiveDate> = c.avisos(d("2026-03-20")).iter().map(|a| a.data).collect();
        assert_eq!(datas, [d("2026-03-01"), d("2026-03-31")]);

        // Aviso de dois ciclos: o dia de avisar que vem é do terceiro.
        let c = contrato(Dados {
            fim: Some(d("2026-03-31")),
            renova_meses: Some(1),
            aviso_dias: Some(60),
            ..aluguel()
        });
        let datas: Vec<NaiveDate> = c.avisos(d("2026-03-20")).iter().map(|a| a.data).collect();
        assert_eq!(datas, [d("2026-01-30"), d("2026-04-01")]);
    }

    #[test]
    fn sem_renovacao_avisa_o_fim() {
        let c = contrato(Dados {
            renova_meses: None,
            aviso_dias: None,
            ..aluguel()
        });
        assert!(c.avisos(d("2026-12-15"))[0].motivo.contains("termina em"));
        assert!(c.avisos(d("2027-01-05"))[0].motivo.contains("terminou"));
        assert!(c.avisos(d("2027-03-01")).is_empty());
    }

    #[test]
    fn obrigacao_repete_no_dia_original() {
        let mut c = contrato(Dados {
            obrigacoes: vec![Obrigacao {
                descricao: "Mandar o relatório".into(),
                primeira: d("2025-12-31"),
                cada_meses: Some(1),
                trecho: "relatório no último dia do mês".into(),
            }],
            fim: None,
            renova_meses: None,
            aviso_dias: None,
            ..aluguel()
        });
        let datas =
            |c: &Contrato, h| -> Vec<NaiveDate> { c.avisos(d(h)).iter().map(|a| a.data).collect() };
        // A de 31/12/2025 venceu antes de o contrato ser guardado.
        assert!(datas(&c, "2026-01-15").is_empty());
        assert_eq!(datas(&c, "2026-02-25"), [d("2026-01-31"), d("2026-02-28")]);
        assert_eq!(datas(&c, "2026-03-28"), [d("2026-02-28"), d("2026-03-31")]);
        c.dados.fim = Some(d("2026-03-01"));
        assert!(!datas(&c, "2026-03-28").contains(&d("2026-03-31")));
    }

    #[test]
    fn regra_sem_trecho_ou_sem_fim_e_recusada() {
        let sem = |f: fn(&mut Dados)| {
            let mut x = aluguel();
            f(&mut x);
            x.problema().unwrap_or_default()
        };
        assert!(sem(|x| x.aviso_trecho = None).contains("aviso_dias"));
        assert!(sem(|x| x.fim = None).contains("data de fim"));
        assert!(sem(|x| x.renova_meses = Some(0)).contains("meses"));
        assert!(sem(|x| x.titulo.clear()).contains("título"));
    }
}
