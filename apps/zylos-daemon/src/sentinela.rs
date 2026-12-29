//! C17: sentinela do gateway.
//!
//! O supervisor marca um batimento a cada health que responde. Dois ciclos sem batimento novo
//! mandam um aviso de prioridade alta para a tela, um só por episódio: o episódio fica em
//! `<dados>/sentinela-gateway.json`, então nem o daemon reiniciado repete o aviso. Ele fecha
//! depois de 5 minutos com o gateway respondendo. Conta ciclos, não horas: o PC que dormiu
//! não vira alarme falso.

use std::path::{Path, PathBuf};
use std::time::Duration;

use chrono::{DateTime, Utc};
use tokio::sync::watch;
use tracing::{error, info, warn};

use crate::supervisor::{EstadoCompartilhado, EstadoSupervisor, Situacao};

/// Ciclos sem batimento novo até avisar (2 ciclos de 10 s = 20 s).
pub const CICLOS_SEM_SINAL: u32 = 2;
/// Batimentos seguidos para fechar o episódio (30 × 10 s = 5 min).
const REARME: u32 = 30;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Evento {
    SemSinal { motivo: String },
    Voltou,
}

pub struct Sentinela {
    arquivo: PathBuf,
    ultimo_batimento: Option<DateTime<Utc>>,
    sem_sinal: u32,
    seguidos: u32,
    avisado: bool,
}

impl Sentinela {
    pub fn nova(dados: &Path) -> Self {
        let arquivo = dados.join("sentinela-gateway.json");
        Self {
            avisado: arquivo.exists(),
            arquivo,
            ultimo_batimento: None,
            sem_sinal: 0,
            seguidos: 0,
        }
    }

    /// Uma chamada por ciclo.
    pub fn observar(&mut self, e: &EstadoSupervisor) -> Option<Evento> {
        match e.situacao {
            Situacao::Parado | Situacao::Parando | Situacao::Atualizando | Situacao::Iniciando => {
                self.sem_sinal = 0;
                self.seguidos = 0;
                self.ultimo_batimento = e.ultima_saude_ok;
                None
            }
            Situacao::Rodando => {
                if e.ultima_saude_ok != self.ultimo_batimento {
                    self.ultimo_batimento = e.ultima_saude_ok;
                    self.sem_sinal = 0;
                    self.seguidos = self.seguidos.saturating_add(1);
                    if self.avisado && self.seguidos >= REARME {
                        self.avisado = false;
                        self.seguidos = 0;
                        let _ = std::fs::remove_file(&self.arquivo);
                        return Some(Evento::Voltou);
                    }
                    None
                } else {
                    self.sem_batimento(e)
                }
            }
            Situacao::Reiniciando => {
                self.seguidos = 0;
                self.sem_batimento(e)
            }
            Situacao::Falhou => self.abrir(e),
        }
    }

    /// Uma falta só não zera `seguidos`: os dois relógios têm o mesmo passo e, com o health
    /// demorando um pouco, um ciclo cai às vezes entre dois batimentos.
    fn sem_batimento(&mut self, e: &EstadoSupervisor) -> Option<Evento> {
        self.sem_sinal = self.sem_sinal.saturating_add(1);
        if self.sem_sinal < CICLOS_SEM_SINAL {
            return None;
        }
        self.seguidos = 0;
        self.abrir(e)
    }

    /// Abre o episódio; `None` se ele já estava aberto (a pessoa já foi avisada).
    fn abrir(&mut self, e: &EstadoSupervisor) -> Option<Evento> {
        if self.avisado {
            return None;
        }
        self.avisado = true;
        let motivo = motivo(e);
        let registro =
            serde_json::json!({ "avisado_em": Utc::now().to_rfc3339(), "motivo": motivo });
        if let Err(erro) = std::fs::write(&self.arquivo, registro.to_string()) {
            warn!("sentinela: não gravei o episódio: {erro}");
        }
        Some(Evento::SemSinal {
            motivo: motivo.to_string(),
        })
    }
}

fn motivo(e: &EstadoSupervisor) -> &'static str {
    match e.situacao {
        Situacao::Falhou => "o serviço do zylos caiu várias vezes e parou de ser reiniciado",
        Situacao::Reiniciando => "o serviço do zylos caiu e ainda não voltou",
        _ if e.ocupado_desde.is_some() => {
            "o serviço do zylos está aberto, mas não responde (pode estar ocupado)"
        }
        _ => "o serviço do zylos parou de responder",
    }
}

fn texto(motivo: &str) -> String {
    let mut chars = motivo.chars();
    let mut texto = match chars.next() {
        Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    };
    texto.push_str(". Abra o aplicativo do zylos ou veja os logs do serviço.");
    texto
}

/// O supervisor desistiu e o daemon vai sair: avisa agora, porque o laço não roda mais.
pub fn ao_desistir(dados: &Path, e: &EstadoSupervisor, avisar: impl Fn(&str)) {
    let mut s = Sentinela::nova(dados);
    if let Some(Evento::SemSinal { motivo }) = s.abrir(e) {
        avisar(&texto(&motivo));
    }
}

/// Um `observar` por `intervalo` (o mesmo do health), até `parar`.
pub async fn rodar(
    mut s: Sentinela,
    estado: EstadoCompartilhado,
    intervalo: Duration,
    mut parar: watch::Receiver<bool>,
    avisar: impl Fn(&str),
) {
    let mut ticks = tokio::time::interval(intervalo);
    ticks.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    ticks.tick().await;
    loop {
        tokio::select! {
            _ = ticks.tick() => {
                let evento = {
                    let e = estado.read().await;
                    s.observar(&e)
                };
                match evento {
                    Some(Evento::SemSinal { motivo }) => {
                        error!("sentinela: {motivo}; {CICLOS_SEM_SINAL} ciclos sem batimento");
                        avisar(&texto(&motivo));
                    }
                    Some(Evento::Voltou) => info!("sentinela: o gateway voltou a responder"),
                    None => {}
                }
            }
            resultado = parar.changed() => {
                if resultado.is_err() || *parar.borrow() {
                    return;
                }
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::Arc;

    use chrono::TimeZone;
    use tempfile::tempdir;
    use tokio::sync::RwLock;

    fn estado(situacao: Situacao, batimento: Option<DateTime<Utc>>) -> EstadoSupervisor {
        EstadoSupervisor {
            situacao,
            pid: None,
            porta: None,
            versao: None,
            iniciado_em: None,
            ultima_saude_ok: batimento,
            reinicios_na_janela: 0,
            reinicios_total: 0,
            ultimo_erro: None,
            ultima_atualizacao: None,
            ocupado_desde: None,
        }
    }

    fn batimento(segundos: i64) -> DateTime<Utc> {
        Utc.timestamp_opt(1_700_000_000 + segundos, 0)
            .single()
            .unwrap()
    }

    #[test]
    fn um_ciclo_sem_batimento_nao_avisa_e_dois_avisa_uma_vez() {
        let dir = tempdir().unwrap();
        let mut s = Sentinela::nova(dir.path());
        let e = estado(Situacao::Rodando, Some(batimento(0)));
        assert_eq!(s.observar(&e), None);
        assert_eq!(s.observar(&e), None);
        assert!(matches!(s.observar(&e), Some(Evento::SemSinal { .. })));
        assert_eq!(s.observar(&e), None);
    }

    #[test]
    fn um_ciclo_entre_dois_batimentos_nao_atrasa_o_fim_do_episodio() {
        let dir = tempdir().unwrap();
        let mut s = Sentinela::nova(dir.path());
        s.observar(&estado(Situacao::Falhou, None));
        for i in 1..=i64::from(REARME) {
            let e = estado(Situacao::Rodando, Some(batimento(i)));
            let fechou = s.observar(&e) == Some(Evento::Voltou);
            assert_eq!(fechou, i == i64::from(REARME), "batimento {i}");
            if i % 10 == 9 {
                assert_eq!(s.observar(&e), None);
            }
        }
    }

    #[test]
    fn batimento_novo_a_cada_ciclo_nunca_avisa() {
        let dir = tempdir().unwrap();
        let mut s = Sentinela::nova(dir.path());
        for i in 0..10 {
            let e = estado(Situacao::Rodando, Some(batimento(i)));
            assert_eq!(s.observar(&e), None);
        }
    }

    #[test]
    fn parada_pedida_atualizacao_e_primeira_subida_nao_avisa() {
        let dir = tempdir().unwrap();
        let mut s = Sentinela::nova(dir.path());
        for situacao in [
            Situacao::Parado,
            Situacao::Parando,
            Situacao::Atualizando,
            Situacao::Iniciando,
        ] {
            let e = estado(situacao, None);
            assert_eq!(s.observar(&e), None);
        }
    }

    #[test]
    fn falhou_avisa_na_hora() {
        let dir = tempdir().unwrap();
        let mut s = Sentinela::nova(dir.path());
        let e = estado(Situacao::Falhou, None);
        assert!(matches!(s.observar(&e), Some(Evento::SemSinal { .. })));
    }

    #[test]
    fn reiniciar_daemon_na_mesma_pasta_nao_repete_aviso() {
        let dir = tempdir().unwrap();
        let mut s = Sentinela::nova(dir.path());
        let e = estado(Situacao::Falhou, None);
        assert!(matches!(s.observar(&e), Some(Evento::SemSinal { .. })));
        let mut outra = Sentinela::nova(dir.path());
        assert_eq!(outra.observar(&e), None);
    }

    #[test]
    fn depois_de_rearme_batimentos_sai_voltou_e_queda_avisa_de_novo() {
        let dir = tempdir().unwrap();
        let mut s = Sentinela::nova(dir.path());
        let e = estado(Situacao::Falhou, None);
        assert!(matches!(s.observar(&e), Some(Evento::SemSinal { .. })));
        for i in 0..i64::from(REARME) {
            let e = estado(Situacao::Rodando, Some(batimento(i)));
            let resultado = s.observar(&e);
            if i + 1 == i64::from(REARME) {
                assert_eq!(resultado, Some(Evento::Voltou));
            } else {
                assert_eq!(resultado, None);
            }
        }
        let e = estado(Situacao::Falhou, None);
        assert!(matches!(s.observar(&e), Some(Evento::SemSinal { .. })));
    }

    #[tokio::test]
    async fn rodar_avisa_com_estado_parado() {
        let dir = tempdir().unwrap();
        let s = Sentinela::nova(dir.path());
        let estado: EstadoCompartilhado =
            Arc::new(RwLock::new(estado(Situacao::Rodando, Some(batimento(0)))));
        let (parar_tx, parar_rx) = watch::channel(false);
        let avisos = Arc::new(AtomicU32::new(0));
        let avisos_clone = Arc::clone(&avisos);
        let tarefa = tokio::spawn(rodar(
            s,
            estado,
            Duration::from_millis(10),
            parar_rx,
            move |_| {
                avisos_clone.fetch_add(1, Ordering::SeqCst);
            },
        ));
        // Espera o aviso sem prazo curto fixo: no Windows do CI, com os testes em paralelo,
        // 100 ms às vezes não davam os três ciclos. Depois do aviso, mais ciclos não repetem.
        let limite = tokio::time::Instant::now() + Duration::from_secs(10);
        while avisos.load(Ordering::SeqCst) == 0 && tokio::time::Instant::now() < limite {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
        let _ = parar_tx.send(true);
        tarefa.await.unwrap();
        assert_eq!(avisos.load(Ordering::SeqCst), 1);
    }
}
