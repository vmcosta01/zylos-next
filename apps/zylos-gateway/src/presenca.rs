//! Presença (F56.10, ideia do AgentVerse-OS): enquanto a pessoa usa o cockpit (ou o app
//! desktop), os avisos do Telegram ficam guardados; quando ela sai, vão todos de uma vez.
//!
//! O cockpit manda `POST /api/v1/presenca` com `{"presente": true}` a cada 30 s enquanto a aba
//! está visível e com foco, e `false` assim que deixa de estar. Sem sinal há mais de
//! [`AUSENTE_APOS`] (aba fechada, PC dormiu) conta como ausente. O liberador olha a cada
//! [`INTERVALO_LIBERAR`]. Desligar com `ZYLOS_AVISOS_PRESENCA=desligado`: tudo vai direto.

use std::collections::VecDeque;
use std::future::Future;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use axum::{routing::post, Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::execucoes_api::ExecucoesState;
use crate::identidade::Identidade;

/// Sem sinal do cockpit há mais que isto: ausente.
pub const AUSENTE_APOS: Duration = Duration::from_secs(90);
/// De quanto em quanto tempo os guardados são conferidos.
pub const INTERVALO_LIBERAR: Duration = Duration::from_secs(5);
/// Passou disto, o aviso mais antigo é descartado.
const MAX_GUARDADOS: usize = 200;

/// Um aviso a mandar no Telegram.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Aviso {
    Texto(String),
    Pr {
        texto: String,
        numero: u64,
        sha: String,
    },
}

/// O estado da presença e os avisos guardados (puro: o relógio vem de fora).
#[derive(Debug, Default)]
pub struct Presenca {
    ultimo: Option<Instant>,
    presente: bool,
    guardados: VecDeque<Aviso>,
}

impl Presenca {
    pub fn sinal(&mut self, presente: bool, agora: Instant) {
        self.ultimo = Some(agora);
        self.presente = presente;
    }

    pub fn presente(&self, agora: Instant) -> bool {
        self.presente
            && self
                .ultimo
                .is_some_and(|u| agora.saturating_duration_since(u) <= AUSENTE_APOS)
    }

    /// Guarda se a pessoa está aqui (devolve `None`); senão devolve o aviso para mandar já.
    pub fn guardar(&mut self, aviso: Aviso, agora: Instant) -> Option<Aviso> {
        if !self.presente(agora) {
            return Some(aviso);
        }
        if self.guardados.len() >= MAX_GUARDADOS {
            self.guardados.pop_front();
            tracing::warn!("{MAX_GUARDADOS} avisos guardados: o mais antigo foi descartado");
        }
        self.guardados.push_back(aviso);
        None
    }

    pub fn liberar(&mut self, agora: Instant) -> Vec<Aviso> {
        if self.presente(agora) {
            Vec::new()
        } else {
            self.guardados.drain(..).collect()
        }
    }
}

fn global() -> &'static Mutex<Presenca> {
    static GLOBAL: OnceLock<Mutex<Presenca>> = OnceLock::new();
    GLOBAL.get_or_init(|| Mutex::new(Presenca::default()))
}

/// Falso com `ZYLOS_AVISOS_PRESENCA=desligado`.
pub fn ligado() -> bool {
    std::env::var("ZYLOS_AVISOS_PRESENCA").map_or(true, |v| !v.eq_ignore_ascii_case("desligado"))
}

/// Guarda o aviso se a pessoa está no cockpit; senão devolve para mandar já.
pub fn guardar_se_presente(aviso: Aviso) -> Option<Aviso> {
    if !ligado() {
        return Some(aviso);
    }
    let mut p = global().lock().unwrap_or_else(|e| e.into_inner());
    p.guardar(aviso, Instant::now())
}

#[derive(Deserialize)]
struct CorpoPresenca {
    presente: bool,
}

pub fn rotas() -> Router<ExecucoesState> {
    Router::new().route("/presenca", post(post_presenca))
}

/// Só a presença de quem cuida da instalação conta: os avisos do Telegram são dela, e outro
/// tenant não pode calar os avisos de ninguém.
async fn post_presenca(quem: Identidade, Json(c): Json<CorpoPresenca>) -> Json<Value> {
    let conta = quem.administra_a_instalacao();
    let mut p = global().lock().unwrap_or_else(|e| e.into_inner());
    if conta {
        p.sinal(c.presente, Instant::now());
    }
    Json(json!({
        "presente": conta && c.presente,
        "guardados": p.guardados.len(),
    }))
}

/// Laço que manda os guardados assim que a pessoa sai.
pub fn ligar_liberador<F, Fut>(enviar: F)
where
    F: Fn(Aviso) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = ()> + Send,
{
    tokio::spawn(async move {
        let mut intervalo = tokio::time::interval(INTERVALO_LIBERAR);
        loop {
            intervalo.tick().await;
            let avisos = {
                let mut p = global().lock().unwrap_or_else(|e| e.into_inner());
                p.liberar(Instant::now())
            };
            for aviso in avisos {
                enviar(aviso).await;
            }
        }
    });
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn sem_sinal_nunca_presente_e_guardar_devolve_aviso() {
        let mut p = Presenca::default();
        let agora = Instant::now();
        assert!(!p.presente(agora));
        let aviso = Aviso::Texto("oi".into());
        assert_eq!(p.guardar(aviso.clone(), agora), Some(aviso));
    }

    #[test]
    fn presente_guarda_e_liberar_nao_solta_nada() {
        let mut p = Presenca::default();
        let agora = Instant::now();
        p.sinal(true, agora);
        assert!(p.presente(agora));
        assert_eq!(p.guardar(Aviso::Texto("a".into()), agora), None);
        assert!(p.liberar(agora).is_empty());
    }

    #[test]
    fn noventa_um_segundos_sem_sinal_libera_tudo_na_ordem() {
        let mut p = Presenca::default();
        let inicio = Instant::now();
        p.sinal(true, inicio);
        assert_eq!(p.guardar(Aviso::Texto("a".into()), inicio), None);
        assert_eq!(p.guardar(Aviso::Texto("b".into()), inicio), None);
        let depois = inicio + Duration::from_secs(91);
        let liberados = p.liberar(depois);
        assert_eq!(
            liberados,
            vec![Aviso::Texto("a".into()), Aviso::Texto("b".into())]
        );
    }

    #[test]
    fn sinal_false_libera_na_hora() {
        let mut p = Presenca::default();
        let agora = Instant::now();
        p.sinal(true, agora);
        assert_eq!(p.guardar(Aviso::Texto("x".into()), agora), None);
        p.sinal(false, agora);
        let liberados = p.liberar(agora);
        assert_eq!(liberados, vec![Aviso::Texto("x".into())]);
    }

    #[test]
    fn aceite_cinco_minutos_no_cockpit_sem_aviso_e_ao_sair_vai_tudo() {
        let mut p = Presenca::default();
        let inicio = Instant::now();
        // Cockpit em uso: sinal a cada 30 s por 5 min, um aviso por intervalo, nada sai.
        for i in 0..10 {
            let t = inicio + Duration::from_secs(i * 30);
            p.sinal(true, t);
            let aviso = Aviso::Texto(i.to_string());
            assert_eq!(p.guardar(aviso, t + Duration::from_secs(5)), None);
            assert!(p.liberar(t + Duration::from_secs(29)).is_empty());
        }
        // Saiu (aba escondida): o próximo ciclo do liberador solta os 10, na ordem.
        let saiu = inicio + Duration::from_secs(300);
        p.sinal(false, saiu);
        let liberados = p.liberar(saiu + INTERVALO_LIBERAR);
        let esperado: Vec<Aviso> = (0..10).map(|i| Aviso::Texto(i.to_string())).collect();
        assert_eq!(liberados, esperado);
        assert!(INTERVALO_LIBERAR <= Duration::from_secs(10));
    }

    #[test]
    fn limite_max_guardados_descarta_o_mais_antigo() {
        let mut p = Presenca::default();
        let agora = Instant::now();
        p.sinal(true, agora);
        for i in 0..MAX_GUARDADOS + 1 {
            p.guardar(Aviso::Texto(format!("{}", i)), agora);
        }
        assert_eq!(p.guardados.len(), MAX_GUARDADOS);
        // o primeiro (0) foi descartado, o mais antigo agora é 1
        assert_eq!(p.guardados.front().unwrap(), &Aviso::Texto("1".into()));
        assert_eq!(
            p.guardados.back().unwrap(),
            &Aviso::Texto(format!("{}", MAX_GUARDADOS))
        );
    }
}
