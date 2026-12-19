//! 33.8 — Orçamento diário da evolução (teto aprovado: US$ 0,30 por dia).
//!
//! Funciona por reserva: antes de chamar um modelo, o componente reserva o custo máximo
//! possível (tokens máximos × preço); depois confirma o custo real, que devolve a sobra.
//! Assim o gasto do dia não passa do teto mesmo com várias chamadas ao mesmo tempo.
//! Quando uma reserva não cabe, a evolução para até o dia virar (nenhuma outra reserva
//! passa, nem menor) e avisa uma vez ([`Situacao::esgotou_agora`]).
//!
//! O estado mora num JSON (`~/.zylos/evolucao/orcamento.json`) e vira a cada dia local.

use std::path::PathBuf;
use std::sync::Mutex;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::arquivo::{gravar_json, ler_json};
use crate::erro::{ErroEvolucao, Resultado};

/// Teto aprovado pelo Victor em 02/12/2026.
pub const TETO_PADRAO_USD: f64 = 0.30;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct EstadoDia {
    dia: NaiveDate,
    /// Custo confirmado.
    gasto_usd: f64,
    /// Reservado e ainda não confirmado.
    reservado_usd: f64,
    /// Já avisou que esgotou hoje.
    avisado: bool,
    /// Uma reserva não coube: a evolução parou até o dia virar.
    #[serde(default)]
    parado: bool,
}

impl EstadoDia {
    fn novo(dia: NaiveDate) -> Self {
        Self {
            dia,
            gasto_usd: 0.0,
            reservado_usd: 0.0,
            avisado: false,
            parado: false,
        }
    }
}

/// Como está o dia.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Situacao {
    pub dia: NaiveDate,
    pub teto_usd: f64,
    pub gasto_usd: f64,
    pub reservado_usd: f64,
    pub restante_usd: f64,
    pub esgotado: bool,
    /// `true` só na primeira vez que o dia esgota: é a hora de avisar a pessoa.
    pub esgotou_agora: bool,
}

/// Um valor reservado que precisa ser confirmado ou cancelado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[must_use = "confirme ou cancele a reserva"]
pub struct Reserva {
    pub dia: NaiveDate,
    pub valor_usd: f64,
}

/// O orçamento diário.
#[derive(Debug)]
pub struct OrcamentoDiario {
    arquivo: PathBuf,
    teto_usd: f64,
    estado: Mutex<Option<EstadoDia>>,
}

/// Abaixo disto conta como zero (erro de arredondamento).
const EPS: f64 = 1e-9;

impl OrcamentoDiario {
    /// Abre (ou cria) o orçamento. Teto negativo ou não finito vira zero (nada passa).
    pub fn abrir(arquivo: impl Into<PathBuf>, teto_usd: f64) -> Resultado<Self> {
        let arquivo = arquivo.into();
        let estado: Option<EstadoDia> = ler_json(&arquivo)?;
        let teto_usd = if teto_usd.is_finite() && teto_usd > 0.0 {
            teto_usd
        } else {
            0.0
        };
        Ok(Self {
            arquivo,
            teto_usd,
            estado: Mutex::new(estado),
        })
    }

    /// O teto em dólares.
    pub fn teto_usd(&self) -> f64 {
        self.teto_usd
    }

    /// Reserva `estimativa_usd` para uma chamada. Recusa se não cabe no que falta do dia;
    /// a recusa já marca o dia como esgotado.
    pub fn reservar(&self, estimativa_usd: f64, hoje: NaiveDate) -> Resultado<Reserva> {
        let valor = if estimativa_usd.is_finite() {
            estimativa_usd.max(0.0)
        } else {
            f64::INFINITY
        };
        let mut g = self.estado.lock().unwrap_or_else(|e| e.into_inner());
        let e = do_dia(&mut g, hoje);
        if e.parado || e.gasto_usd + e.reservado_usd + valor > self.teto_usd + EPS {
            // Não coube: a evolução para até amanhã (não fica tentando chamadas menores).
            e.parado = true;
            let gasto = e.gasto_usd + e.reservado_usd;
            self.salvar(&g)?;
            return Err(ErroEvolucao::OrcamentoEsgotado {
                gasto,
                teto: self.teto_usd,
            });
        }
        e.reservado_usd += valor;
        self.salvar(&g)?;
        Ok(Reserva {
            dia: hoje,
            valor_usd: valor,
        })
    }

    /// 63.2 — Como [`Self::reservar`], mas antes consulta o freio das janelas de cota.
    /// Cota no limite ou não medida recusa sem marcar o dia como esgotado: a cota pode
    /// voltar antes do dia virar, e "não medi" não é "gastei demais".
    pub fn reservar_com_freio(
        &self,
        estimativa_usd: f64,
        hoje: NaiveDate,
        freio: &crate::cota::Freio,
    ) -> Resultado<Reserva> {
        use crate::cota::Freio;
        match freio {
            Freio::Livre => self.reservar(estimativa_usd, hoje),
            Freio::PorJanela { nome, .. } => Err(ErroEvolucao::CotaBloqueada {
                janela: nome.clone(),
            }),
            Freio::NaoMedido { motivo } => Err(ErroEvolucao::CotaNaoMedida {
                motivo: motivo.clone(),
            }),
        }
    }

    /// Confirma o custo real de uma reserva. Se a reserva era de outro dia, o custo conta
    /// no dia da reserva só se ainda é o mesmo dia; senão entra no dia de hoje.
    pub fn confirmar(
        &self,
        r: Reserva,
        custo_real_usd: f64,
        hoje: NaiveDate,
    ) -> Resultado<Situacao> {
        let custo = if custo_real_usd.is_finite() {
            custo_real_usd.max(0.0)
        } else {
            r.valor_usd
        };
        let mut g = self.estado.lock().unwrap_or_else(|e| e.into_inner());
        let e = do_dia(&mut g, hoje);
        if r.dia == e.dia {
            e.reservado_usd = (e.reservado_usd - r.valor_usd).max(0.0);
        }
        e.gasto_usd += custo;
        let s = self.situacao_de(e);
        self.salvar(&g)?;
        Ok(s)
    }

    /// Devolve uma reserva que não foi usada.
    pub fn cancelar(&self, r: Reserva, hoje: NaiveDate) -> Resultado<()> {
        let mut g = self.estado.lock().unwrap_or_else(|e| e.into_inner());
        let e = do_dia(&mut g, hoje);
        if r.dia == e.dia {
            e.reservado_usd = (e.reservado_usd - r.valor_usd).max(0.0);
        }
        self.salvar(&g)
    }

    /// Como está o dia. Marca o aviso como dado se esgotou.
    pub fn situacao(&self, hoje: NaiveDate) -> Resultado<Situacao> {
        let mut g = self.estado.lock().unwrap_or_else(|e| e.into_inner());
        let e = do_dia(&mut g, hoje);
        let s = self.situacao_de(e);
        self.salvar(&g)?;
        Ok(s)
    }

    fn situacao_de(&self, e: &mut EstadoDia) -> Situacao {
        let usado = e.gasto_usd + e.reservado_usd;
        // Esgotado = não cabe nem um centésimo de centavo.
        let esgotado = e.parado || usado + 1e-4 > self.teto_usd;
        let esgotou_agora = esgotado && !e.avisado;
        if esgotado {
            e.avisado = true;
        }
        Situacao {
            dia: e.dia,
            teto_usd: self.teto_usd,
            gasto_usd: e.gasto_usd,
            reservado_usd: e.reservado_usd,
            restante_usd: (self.teto_usd - usado).max(0.0),
            esgotado,
            esgotou_agora,
        }
    }

    fn salvar(&self, e: &Option<EstadoDia>) -> Resultado<()> {
        match e {
            Some(e) => gravar_json(&self.arquivo, e),
            None => Ok(()),
        }
    }
}

fn do_dia(g: &mut Option<EstadoDia>, hoje: NaiveDate) -> &mut EstadoDia {
    if g.as_ref().map(|e| e.dia) != Some(hoje) {
        *g = Some(EstadoDia::novo(hoje));
    }
    g.get_or_insert_with(|| EstadoDia::novo(hoje))
}

/// O dia local de agora (o teto vira à meia-noite da máquina).
pub fn hoje_local() -> NaiveDate {
    chrono::Local::now().date_naive()
}

#[cfg(test)]
mod testes {
    use super::*;
    use proptest::prelude::*;

    fn dia(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, d).unwrap_or_default()
    }

    fn orcamento() -> (tempfile::TempDir, OrcamentoDiario) {
        let t = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let o = OrcamentoDiario::abrir(t.path().join("orcamento.json"), TETO_PADRAO_USD)
            .unwrap_or_else(|e| panic!("{e}"));
        (t, o)
    }

    #[test]
    fn recusa_quando_nao_cabe_para_o_dia_e_avisa_uma_vez() {
        let (_t, o) = orcamento();
        let r = o.reservar(0.20, dia(2)).unwrap_or_else(|e| panic!("{e}"));
        let s = o
            .confirmar(r, 0.18, dia(2))
            .unwrap_or_else(|e| panic!("{e}"));
        assert!(!s.esgotado);
        assert!((s.restante_usd - 0.12).abs() < 1e-9);
        assert!(matches!(
            o.reservar(0.13, dia(2)),
            Err(ErroEvolucao::OrcamentoEsgotado { .. })
        ));
        // Parou: nem uma reserva menor passa até o dia virar.
        assert!(o.reservar(0.01, dia(2)).is_err());
        let s = o.situacao(dia(2)).unwrap_or_else(|e| panic!("{e}"));
        assert!(s.esgotado && s.esgotou_agora);
        let s = o.situacao(dia(2)).unwrap_or_else(|e| panic!("{e}"));
        assert!(s.esgotado && !s.esgotou_agora);
        assert!(o.reservar(0.01, dia(3)).is_ok());
    }

    #[test]
    fn vira_o_dia_e_sobrevive_a_reabrir() {
        let t = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let arq = t.path().join("o.json");
        {
            let o = OrcamentoDiario::abrir(&arq, 0.30).unwrap_or_else(|e| panic!("{e}"));
            let r = o.reservar(0.10, dia(2)).unwrap_or_else(|e| panic!("{e}"));
            let _ = o.confirmar(r, 0.10, dia(2));
        }
        let o = OrcamentoDiario::abrir(&arq, 0.30).unwrap_or_else(|e| panic!("{e}"));
        let s = o.situacao(dia(2)).unwrap_or_else(|e| panic!("{e}"));
        assert!((s.gasto_usd - 0.10).abs() < 1e-9);
        let s = o.situacao(dia(3)).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(s.gasto_usd, 0.0);
    }

    #[test]
    fn freio_de_cota_recusa_sem_parar_o_dia() {
        use crate::cota::Freio;
        let (_t, o) = orcamento();
        let cheio = Freio::PorJanela {
            nome: "semana".into(),
            fracao: Some(0.97),
        };
        assert!(matches!(
            o.reservar_com_freio(0.01, dia(2), &cheio),
            Err(ErroEvolucao::CotaBloqueada { ref janela }) if janela == "semana"
        ));
        let sem_medida = Freio::NaoMedido {
            motivo: "timeout".into(),
        };
        assert!(matches!(
            o.reservar_com_freio(0.01, dia(2), &sem_medida),
            Err(ErroEvolucao::CotaNaoMedida { .. })
        ));
        // Nenhuma das duas recusas marcou o dia como esgotado.
        let s = o.situacao(dia(2)).unwrap_or_else(|e| panic!("{e}"));
        assert!(!s.esgotado);
        assert!(o.reservar_com_freio(0.01, dia(2), &Freio::Livre).is_ok());
    }

    #[test]
    fn cancelar_devolve() {
        let (_t, o) = orcamento();
        let r = o.reservar(0.20, dia(2)).unwrap_or_else(|e| panic!("{e}"));
        o.cancelar(r, dia(2)).unwrap_or_else(|e| panic!("{e}"));
        assert!(o.reservar(0.30, dia(2)).is_ok());
    }

    #[test]
    fn estimativa_estranha_nao_passa() {
        let (_t, o) = orcamento();
        assert!(o.reservar(f64::NAN, dia(2)).is_err());
        assert!(o.reservar(f64::INFINITY, dia(2)).is_err());
    }

    proptest! {
        /// Aceite F33: o gasto do dia nunca passa do teto, desde que o custo real não
        /// passe da reserva (a reserva é o máximo possível da chamada).
        #[test]
        fn gasto_nunca_passa_do_teto(pedidos in proptest::collection::vec((0.0f64..0.2, 0.0f64..1.0), 1..60)) {
            let (_t, o) = orcamento();
            for (estimativa, fracao) in pedidos {
                if let Ok(r) = o.reservar(estimativa, dia(2)) {
                    let real = r.valor_usd * fracao;
                    let _ = o.confirmar(r, real, dia(2));
                }
                let s = o.situacao(dia(2)).unwrap_or_else(|e| panic!("{e}"));
                prop_assert!(s.gasto_usd + s.reservado_usd <= TETO_PADRAO_USD + 1e-9);
            }
        }
    }
}

/// 36.5 — Teto de custo por laço, separado do teto diário. Reserva o sub-teto inteiro do
/// diário ao abrir e confirma só o gasto real ao fechar (a sobra volta ao dia).
///
/// Feche sempre ([`crate::laco::rodar_laco`] fecha em todos os caminhos). Se o processo cair
/// com o laço aberto, a reserva fica presa só até o dia virar (o estado do diário é por dia).
#[derive(Debug)]
#[must_use = "feche o orçamento do laço"]
pub struct OrcamentoLaco {
    reserva: Option<Reserva>,
    sub_teto_usd: f64,
    gasto_usd: f64,
}

impl OrcamentoLaco {
    /// Abre o laço reservando o sub-teto inteiro do diário de uma vez.
    pub fn abrir(diario: &OrcamentoDiario, sub_teto_usd: f64, hoje: NaiveDate) -> Resultado<Self> {
        let sub_teto_usd = if sub_teto_usd.is_finite() {
            sub_teto_usd.max(0.0)
        } else {
            0.0
        };
        let reserva = diario.reservar(sub_teto_usd, hoje)?;
        Ok(Self {
            reserva: Some(reserva),
            sub_teto_usd,
            gasto_usd: 0.0,
        })
    }

    /// Gasta parte do sub-teto; recusa se estourar, sem somar.
    pub fn gastar(&mut self, usd: f64) -> Resultado<()> {
        let usd = if usd.is_finite() {
            usd.max(0.0)
        } else {
            f64::INFINITY
        };
        if self.gasto_usd + usd > self.sub_teto_usd + EPS {
            return Err(ErroEvolucao::OrcamentoLacoEsgotado {
                gasto: self.gasto_usd + usd,
                sub_teto: self.sub_teto_usd,
            });
        }
        self.gasto_usd += usd;
        Ok(())
    }

    /// Sobra ainda disponível dentro do sub-teto.
    pub fn restante_usd(&self) -> f64 {
        (self.sub_teto_usd - self.gasto_usd).max(0.0)
    }

    /// Quanto o laço já gastou de fato.
    pub fn gasto_usd(&self) -> f64 {
        self.gasto_usd
    }

    /// Fecha o laço confirmando no diário só o gasto real; a sobra volta ao dia.
    pub fn fechar(mut self, diario: &OrcamentoDiario, hoje: NaiveDate) -> Resultado<Situacao> {
        match self.reserva.take() {
            Some(r) => diario.confirmar(r, self.gasto_usd, hoje),
            None => diario.situacao(hoje),
        }
    }
}

/// Converte tokens em custo em dólar dado o preço por milhão de tokens.
pub fn custo_usd(tokens: u64, usd_por_milhao: f64) -> f64 {
    tokens as f64 / 1_000_000.0 * usd_por_milhao
}

#[cfg(test)]
mod testes_laco {
    use super::*;

    #[tokio::test]
    async fn teto_por_laco_reserva_e_confirma_somente_o_gasto() {
        let dir = tempfile::tempdir().unwrap();
        let caminho = dir.path().join("orcamento.json");
        let hoje = NaiveDate::from_ymd_opt(2026, 2, 1).unwrap();
        let diario = OrcamentoDiario::abrir(&caminho, 0.30).unwrap();

        let mut laco = OrcamentoLaco::abrir(&diario, 0.05, hoje).unwrap();
        // Durante o laço, o dia só tem 0,25 livre (0,05 reservado).
        let sit = diario.situacao(hoje).unwrap();
        assert!(
            (sit.restante_usd - 0.25).abs() < 1e-9,
            "restante durante o laço: {}",
            sit.restante_usd
        );

        laco.gastar(0.02).unwrap();
        laco.gastar(0.02).unwrap();
        let err = laco.gastar(0.02).unwrap_err();
        assert!(matches!(err, ErroEvolucao::OrcamentoLacoEsgotado { .. }));
        // O terceiro candidato não soma.
        assert!((laco.gasto_usd() - 0.04).abs() < 1e-9);
        assert!((laco.restante_usd() - 0.01).abs() < 1e-9);

        let sit = laco.fechar(&diario, hoje).unwrap();
        assert!(
            (sit.restante_usd - 0.26).abs() < 1e-9,
            "restante após fechar: {}",
            sit.restante_usd
        );
    }

    #[test]
    fn custo_por_milhao() {
        assert!((custo_usd(1_000_000, 3.0) - 3.0).abs() < 1e-9);
        assert!((custo_usd(500_000, 2.0) - 1.0).abs() < 1e-9);
    }
}
