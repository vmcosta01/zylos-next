//! Vigia de travamento (F62.4).
//!
//! Uma tarefa acorda a cada `passo` e confere quanto tempo passou de fato. Se o laço estava
//! bloqueado (alguém segurou a thread do runtime), ela acorda atrasada; o atraso acima de
//! `limite` conta como travamento, e o pior fica guardado com o momento em que aconteceu.
//! O atraso é medido no relógio **acordado**: o tempo em que o PC dormiu não conta, e
//! fica somado à parte em [`Relatorio::dormido`]. Soma ao aviso de execução travada do
//! coordenador, que olha execuções paradas, não o laço.

use std::time::Duration;

use crate::Leitura;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    /// De quanto em quanto tempo o vigia acorda.
    pub passo: Duration,
    /// Atraso a partir do qual conta como travamento.
    pub limite: Duration,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            passo: Duration::from_millis(250),
            limite: Duration::from_secs(1),
        }
    }
}

/// Um trecho em que o laço ficou bloqueado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Travamento {
    /// Quanto o vigia acordou atrasado (além do passo).
    pub atraso: Duration,
    /// Quando o vigia percebeu, no relógio acordado.
    pub em: Duration,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Relatorio {
    /// Quantas vezes o vigia acordou.
    pub voltas: u64,
    /// Quantos atrasos passaram do limite.
    pub travamentos: u64,
    /// O pior atraso visto.
    pub pior: Option<Travamento>,
    /// Tempo total em que o PC dormiu enquanto o vigia rodava (não conta como travamento).
    pub dormido: Duration,
}

/// A conta do vigia, sem tempo real: recebe leituras e devolve o travamento, se houve.
#[derive(Clone, Debug)]
pub struct Vigia {
    cfg: Config,
    anterior: Option<Leitura>,
    relatorio: Relatorio,
}

impl Vigia {
    pub fn new(cfg: Config) -> Self {
        Self {
            cfg,
            anterior: None,
            relatorio: Relatorio::default(),
        }
    }

    /// Registra uma volta. A primeira leitura só marca o começo.
    pub fn registrar(&mut self, agora: Leitura) -> Option<Travamento> {
        let anterior = self.anterior.replace(agora)?;
        self.relatorio.voltas += 1;
        self.relatorio.dormido += agora.dormido_desde(anterior);
        let atraso = agora
            .acordado
            .saturating_sub(anterior.acordado)
            .saturating_sub(self.cfg.passo);
        if atraso < self.cfg.limite {
            return None;
        }
        let travamento = Travamento {
            atraso,
            em: agora.acordado,
        };
        self.relatorio.travamentos += 1;
        if self.relatorio.pior.is_none_or(|p| atraso > p.atraso) {
            self.relatorio.pior = Some(travamento);
        }
        Some(travamento)
    }

    pub fn relatorio(&self) -> Relatorio {
        self.relatorio
    }
}

#[cfg(feature = "tokio")]
mod laco {
    use std::sync::{Arc, Mutex, PoisonError};

    use super::{Config, Relatorio, Vigia};
    use crate::Relogio;

    /// O vigia rodando numa tarefa do tokio. O relatório pode ser lido a qualquer hora.
    #[derive(Clone, Debug)]
    pub struct VigiaAtivo {
        vigia: Arc<Mutex<Vigia>>,
    }

    impl VigiaAtivo {
        pub fn relatorio(&self) -> Relatorio {
            self.vigia
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .relatorio()
        }
    }

    /// Começa a vigiar o runtime atual. `nome` aparece no aviso ("gateway", "daemon").
    pub fn iniciar(nome: &'static str, relogio: Arc<dyn Relogio>, cfg: Config) -> VigiaAtivo {
        let vigia = Arc::new(Mutex::new(Vigia::new(cfg)));
        let ativo = VigiaAtivo {
            vigia: Arc::clone(&vigia),
        };
        tokio::spawn(async move {
            loop {
                let travamento = vigia
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .registrar(relogio.ler());
                if let Some(t) = travamento {
                    tracing::warn!(
                        processo = nome,
                        atraso_ms = t.atraso.as_millis() as u64,
                        "laço principal ficou travado (vigia F62.4)"
                    );
                }
                tokio::time::sleep(cfg.passo).await;
            }
        });
        ativo
    }
}

#[cfg(feature = "tokio")]
pub use laco::{iniciar, VigiaAtivo};

#[cfg(test)]
mod testes {
    use super::*;
    use crate::semente::para_cada;
    use crate::{Relogio, RelogioFalso};

    const PASSO: Duration = Duration::from_millis(250);

    fn vigia() -> Vigia {
        Vigia::new(Config {
            passo: PASSO,
            limite: Duration::from_secs(1),
        })
    }

    #[test]
    fn volta_no_horario_nao_e_travamento() {
        let (r, mut v) = (RelogioFalso::new(), vigia());
        assert_eq!(v.registrar(r.ler()), None);
        r.avancar(PASSO + Duration::from_millis(999));
        assert_eq!(v.registrar(r.ler()), None);
        assert_eq!(v.relatorio().voltas, 1);
    }

    #[test]
    fn atraso_grande_e_travamento_e_fica_o_pior() {
        let (r, mut v) = (RelogioFalso::new(), vigia());
        v.registrar(r.ler());
        r.avancar(PASSO + Duration::from_secs(3));
        assert_eq!(
            v.registrar(r.ler()).map(|t| t.atraso),
            Some(Duration::from_secs(3))
        );
        r.avancar(PASSO + Duration::from_secs(2));
        assert!(v.registrar(r.ler()).is_some());
        let rel = v.relatorio();
        assert_eq!(rel.travamentos, 2);
        assert_eq!(rel.pior.map(|t| t.atraso), Some(Duration::from_secs(3)));
    }

    #[test]
    fn pc_dormindo_nao_e_travamento() {
        let (r, mut v) = (RelogioFalso::new(), vigia());
        v.registrar(r.ler());
        r.dormir(Duration::from_secs(3600));
        r.avancar(PASSO);
        assert_eq!(v.registrar(r.ler()), None);
        assert_eq!(v.relatorio().dormido, Duration::from_secs(3600));
    }

    /// Sequências aleatórias de voltas normais, travamentos e sono: o vigia conta
    /// exatamente os travamentos e nunca confunde sono com travamento.
    #[test]
    fn contagem_bate_com_sementes() {
        para_cada(50, |_, g| {
            let (r, mut v) = (RelogioFalso::new(), vigia());
            v.registrar(r.ler());
            let (mut esperado, mut pior, mut sono) = (0u64, Duration::ZERO, Duration::ZERO);
            for _ in 0..200 {
                if g.chance(0.1) {
                    let d = Duration::from_secs(1 + g.ate(7200));
                    r.dormir(d);
                    sono += d;
                }
                let atraso = if g.chance(0.05) {
                    Duration::from_millis(1000 + g.ate(9000))
                } else {
                    Duration::from_millis(g.ate(1000))
                };
                if atraso >= Duration::from_secs(1) {
                    esperado += 1;
                    pior = pior.max(atraso);
                }
                r.avancar(PASSO + atraso);
                v.registrar(r.ler());
            }
            let rel = v.relatorio();
            assert_eq!(rel.travamentos, esperado);
            assert_eq!(rel.pior.map_or(Duration::ZERO, |t| t.atraso), pior);
            assert_eq!(rel.dormido, sono);
        });
    }

    #[cfg(feature = "tokio")]
    #[tokio::test(flavor = "current_thread")]
    async fn laco_percebe_o_runtime_bloqueado() {
        use std::sync::Arc;
        let cfg = Config {
            passo: Duration::from_millis(20),
            limite: Duration::from_millis(200),
        };
        let ativo = iniciar("teste", Arc::new(crate::RelogioSistema), cfg);
        tokio::time::sleep(Duration::from_millis(60)).await;
        // Segura a única thread do runtime, como um código síncrono pesado faria.
        std::thread::sleep(Duration::from_millis(500));
        tokio::time::sleep(Duration::from_millis(200)).await;
        let rel = ativo.relatorio();
        assert!(rel.travamentos >= 1, "{rel:?}");
        assert!(
            rel.pior
                .is_some_and(|t| t.atraso >= Duration::from_millis(300)),
            "{rel:?}"
        );
    }
}
