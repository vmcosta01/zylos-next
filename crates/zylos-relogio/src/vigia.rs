//! Vigia de travamento (F62.4).
//!
//! Uma tarefa acorda a cada `passo` e confere quanto tempo passou de fato. Se o laço estava
//! bloqueado (alguém segurou a thread do runtime), ela acorda atrasada; o atraso acima de
//! `limite` conta como travamento, e o pior fica guardado com o momento em que aconteceu.
//! O atraso é medido no relógio **acordado**: o tempo em que o PC dormiu não conta, e
//! fica somado à parte em [`Relatorio::dormido`]. Soma ao aviso de execução travada do
//! coordenador, que olha execuções paradas, não o laço.
//!
//! Quando o atraso também aparece na thread de controle, o computador inteiro estava sem
//! fôlego: o travamento conta em [`Relatorio::sem_folego`] e não nos contadores do programa.

use std::collections::VecDeque;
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
    /// Se o atraso também apareceu na thread de controle: o computador estava sem fôlego.
    pub maquina: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Relatorio {
    /// Quantas vezes o vigia acordou.
    pub voltas: u64,
    /// Quantos atrasos passaram do limite (só os do programa).
    pub travamentos: u64,
    /// Quantos atrasos passaram do limite e também apareceram no controle (máquina sem fôlego).
    pub sem_folego: u64,
    /// O pior atraso visto (só os do programa).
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
    pub fn registrar(&mut self, agora: Leitura, controle: Option<&Controle>) -> Option<Travamento> {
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
        let maquina = controle
            .is_some_and(|c| c.atraso_entre(anterior.acordado, agora.acordado) >= atraso / 2);
        let travamento = Travamento {
            atraso,
            em: agora.acordado,
            maquina,
        };
        if maquina {
            self.relatorio.sem_folego += 1;
        } else {
            self.relatorio.travamentos += 1;
            if self.relatorio.pior.is_none_or(|p| atraso > p.atraso) {
                self.relatorio.pior = Some(travamento);
            }
        }
        Some(travamento)
    }

    pub fn relatorio(&self) -> Relatorio {
        self.relatorio
    }
}

/// Quantos atrasos do controle ficam guardados (cada volta do vigia só olha os últimos).
const ATRASOS_GUARDADOS: usize = 64;

/// O controle do vigia: as batidas de uma thread comum do sistema, fora do tokio. Código que
/// segura o laço não a atrasa; computador sem CPU ou sem memória atrasa os dois.
#[derive(Clone, Debug)]
pub struct Controle {
    passo: Duration,
    ultima: Option<Duration>,
    /// Intervalos (início, fim) entre batidas que passaram do passo, no relógio acordado.
    atrasos: VecDeque<(Duration, Duration)>,
}

impl Controle {
    pub fn new(passo: Duration) -> Self {
        Self {
            passo,
            ultima: None,
            atrasos: VecDeque::new(),
        }
    }

    /// Registra uma batida.
    pub fn registrar(&mut self, agora: Leitura) {
        let Some(inicio) = self.ultima.replace(agora.acordado) else {
            return;
        };
        if agora.acordado.saturating_sub(inicio) <= self.passo {
            return;
        }
        if self.atrasos.len() == ATRASOS_GUARDADOS {
            self.atrasos.pop_front();
        }
        self.atrasos.push_back((inicio, agora.acordado));
    }

    /// O maior atraso dentro da janela, contando a batida que ainda não veio.
    pub fn atraso_entre(&self, de: Duration, ate: Duration) -> Duration {
        self.atrasos
            .iter()
            .copied()
            .chain(self.ultima.map(|u| (u, ate)))
            .map(|(inicio, fim)| {
                fim.min(ate)
                    .saturating_sub(inicio.max(de))
                    .saturating_sub(self.passo)
            })
            .max()
            .unwrap_or_default()
    }
}

#[cfg(feature = "tokio")]
mod laco {
    use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
    use std::time::Duration;

    use super::{Config, Controle, Relatorio, Vigia};
    use crate::Relogio;

    /// O vigia rodando numa tarefa do tokio. O relatório pode ser lido a qualquer hora.
    #[derive(Clone, Debug)]
    pub struct VigiaAtivo {
        vigia: Arc<Mutex<Vigia>>,
    }

    impl VigiaAtivo {
        pub fn relatorio(&self) -> Relatorio {
            trancar(&self.vigia).relatorio()
        }
    }

    /// Começa a vigiar o runtime atual. `nome` aparece no aviso ("gateway", "daemon").
    pub fn iniciar(nome: &'static str, relogio: Arc<dyn Relogio>, cfg: Config) -> VigiaAtivo {
        let vigia = Arc::new(Mutex::new(Vigia::new(cfg)));
        let ativo = VigiaAtivo {
            vigia: Arc::clone(&vigia),
        };
        let controle = iniciar_controle(nome, Arc::clone(&relogio), cfg.passo);
        tokio::spawn(async move {
            loop {
                let travamento = {
                    let controle = controle.as_ref().map(|c| trancar(c));
                    trancar(&vigia).registrar(relogio.ler(), controle.as_deref())
                };
                if let Some(t) = travamento {
                    let atraso_ms = t.atraso.as_millis() as u64;
                    if t.maquina {
                        tracing::warn!(
                            processo = nome,
                            atraso_ms,
                            "computador sem fôlego: o programa todo parou (vigia F62.4)"
                        );
                    } else {
                        tracing::warn!(
                            processo = nome,
                            atraso_ms,
                            "laço principal ficou travado (vigia F62.4)"
                        );
                    }
                }
                tokio::time::sleep(cfg.passo).await;
            }
        });
        ativo
    }

    fn trancar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
        m.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A thread do controle. Só guarda uma referência fraca: acaba quando o laço do vigia
    /// acaba. Se não nascer, `None`: todo atraso conta como do programa.
    fn iniciar_controle(
        nome: &'static str,
        relogio: Arc<dyn Relogio>,
        passo: Duration,
    ) -> Option<Arc<Mutex<Controle>>> {
        let controle = Arc::new(Mutex::new(Controle::new(passo)));
        let fraca = Arc::downgrade(&controle);
        let nasceu = std::thread::Builder::new()
            .name("vigia-controle".into())
            .spawn(move || {
                while let Some(c) = fraca.upgrade() {
                    trancar(&c).registrar(relogio.ler());
                    drop(c);
                    std::thread::sleep(passo);
                }
            });
        match nasceu {
            Ok(_) => Some(controle),
            Err(e) => {
                tracing::warn!(processo = nome, erro = %e, "vigia sem a thread de controle (F62.4)");
                None
            }
        }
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
        assert_eq!(v.registrar(r.ler(), None), None);
        r.avancar(PASSO + Duration::from_millis(999));
        assert_eq!(v.registrar(r.ler(), None), None);
        assert_eq!(v.relatorio().voltas, 1);
    }

    #[test]
    fn atraso_grande_e_travamento_e_fica_o_pior() {
        let (r, mut v) = (RelogioFalso::new(), vigia());
        v.registrar(r.ler(), None);
        r.avancar(PASSO + Duration::from_secs(3));
        assert_eq!(
            v.registrar(r.ler(), None).map(|t| t.atraso),
            Some(Duration::from_secs(3))
        );
        r.avancar(PASSO + Duration::from_secs(2));
        assert!(v.registrar(r.ler(), None).is_some());
        let rel = v.relatorio();
        assert_eq!(rel.travamentos, 2);
        assert_eq!(rel.pior.map(|t| t.atraso), Some(Duration::from_secs(3)));
    }

    #[test]
    fn pc_dormindo_nao_e_travamento() {
        let (r, mut v) = (RelogioFalso::new(), vigia());
        v.registrar(r.ler(), None);
        r.dormir(Duration::from_secs(3600));
        r.avancar(PASSO);
        assert_eq!(v.registrar(r.ler(), None), None);
        assert_eq!(v.relatorio().dormido, Duration::from_secs(3600));
    }

    /// O controle bate no horário enquanto o relógio anda `voltas` passos.
    fn bater(r: &RelogioFalso, c: &mut Controle, voltas: u32) {
        for _ in 0..voltas {
            r.avancar(PASSO);
            c.registrar(r.ler());
        }
    }

    /// Vigia e controle já com a primeira leitura.
    fn com_controle() -> (RelogioFalso, Vigia, Controle) {
        let (r, mut v, mut c) = (RelogioFalso::new(), vigia(), Controle::new(PASSO));
        c.registrar(r.ler());
        v.registrar(r.ler(), Some(&c));
        (r, v, c)
    }

    #[test]
    fn atraso_so_do_laco_conta_como_travamento() {
        let (r, mut v, mut c) = com_controle();
        bater(&r, &mut c, 13);
        let t = v.registrar(r.ler(), Some(&c)).unwrap();
        assert_eq!((t.atraso, t.maquina), (Duration::from_secs(3), false));
        let rel = v.relatorio();
        assert_eq!((rel.travamentos, rel.sem_folego), (1, 0));
        assert_eq!(rel.pior, Some(t));
    }

    /// Com a batida já registrada ou ainda por vir (o laço pode acordar primeiro).
    #[test]
    fn atraso_igual_no_controle_e_falta_de_folego() {
        for ja_bateu in [true, false] {
            let (r, mut v, mut c) = com_controle();
            r.avancar(PASSO + Duration::from_secs(3));
            if ja_bateu {
                c.registrar(r.ler());
            }
            let t = v.registrar(r.ler(), Some(&c)).unwrap();
            assert_eq!((t.atraso, t.maquina), (Duration::from_secs(3), true));
            let rel = v.relatorio();
            assert_eq!((rel.travamentos, rel.sem_folego), (0, 1), "{ja_bateu}");
            assert_eq!(rel.pior, None);
        }
    }

    #[test]
    fn atraso_antigo_do_controle_nao_perdoa_o_laco() {
        let (r, mut v, mut c) = com_controle();
        r.avancar(PASSO + Duration::from_secs(3));
        c.registrar(r.ler());
        v.registrar(r.ler(), Some(&c));
        bater(&r, &mut c, 13);
        assert!(!v.registrar(r.ler(), Some(&c)).unwrap().maquina);
        let rel = v.relatorio();
        assert_eq!((rel.travamentos, rel.sem_folego), (1, 1));
    }

    #[test]
    fn sono_do_pc_nao_e_falta_de_folego() {
        let (r, mut v, c) = com_controle();
        r.dormir(Duration::from_secs(3600));
        r.avancar(PASSO);
        assert_eq!(v.registrar(r.ler(), Some(&c)), None);
        assert_eq!(v.relatorio().sem_folego, 0);
    }

    /// Sequências aleatórias de voltas normais, travamentos e sono: o vigia conta
    /// exatamente os travamentos e nunca confunde sono com travamento.
    #[test]
    fn contagem_bate_com_sementes() {
        para_cada(50, |_, g| {
            let (r, mut v) = (RelogioFalso::new(), vigia());
            v.registrar(r.ler(), None);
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
                v.registrar(r.ler(), None);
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
