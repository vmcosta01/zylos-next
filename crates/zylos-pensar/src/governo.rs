//! Governo por provedor: o que se aprende sozinho, por nome de provedor ou de fonte.
//!
//! O `ritmo` é o limite por minuto declarado na ficha e o `rodizio` é o castigo por
//! chave. Aqui ficam o teto adaptativo de pedidos simultâneos (AIMD), a espera com
//! variação aleatória depois de uma recusa e o castigo de fonte com falhas transitórias.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tokio::sync::Notify;

/// Teto inicial de pedidos simultâneos por provedor.
pub const TETO_INICIAL: usize = 8;
/// Teto máximo de pedidos simultâneos por provedor.
pub const TETO_MAXIMO: usize = 32;
/// Espera máxima por vaga antes de entrar mesmo assim (não travar para sempre).
const ESPERA_VAGA_MAXIMA: Duration = Duration::from_secs(600);
/// Intervalo mínimo entre encolhimentos do teto por recusa.
const INTERVALO_ENCOLHER: Duration = Duration::from_secs(5);
/// Tempo que uma fonte com falhas transitórias seguidas fica fora.
const FORA_POR_FALHAS: Duration = Duration::from_secs(90);
/// Falhas transitórias seguidas até a fonte sair.
const FALHAS_ATE_SAIR: u32 = 3;
/// Recuos depois de uma recusa: 1 s, 2 s, 4 s … até 30 s.
const RECUOS: [Duration; 6] = [
    Duration::from_secs(1),
    Duration::from_secs(2),
    Duration::from_secs(4),
    Duration::from_secs(8),
    Duration::from_secs(16),
    Duration::from_secs(30),
];

/// Desfecho de um pedido, para o governo aprender.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Desfecho {
    Certo,
    Cota,
    Transitoria,
    Outro,
}

/// O governo de todos os provedores e fontes. Um por processo.
pub struct Governo {
    estados: Mutex<HashMap<String, Estado>>,
    aviso: Notify,
}
struct Estado {
    teto: usize,
    em_voo: usize,
    sucessos_seguidos: usize,
    ultimo_encolhimento: Option<Instant>,
    recuo: usize,
    proxima_admissao: Option<Instant>,
    falhas_transitorias: u32,
    fora_ate: Option<Instant>,
    em_prova: bool,
    /// Respostas boas até agora: quem espera o provedor voltar olha a mudança.
    certos: u64,
}

impl Default for Estado {
    fn default() -> Self {
        Estado {
            teto: TETO_INICIAL,
            em_voo: 0,
            sucessos_seguidos: 0,
            ultimo_encolhimento: None,
            recuo: 0,
            proxima_admissao: None,
            falhas_transitorias: 0,
            fora_ate: None,
            em_prova: false,
            certos: 0,
        }
    }
}

impl Governo {
    fn novo() -> Self {
        Governo {
            estados: Mutex::new(HashMap::new()),
            aviso: Notify::new(),
        }
    }

    /// O governo global, criado uma vez.
    pub fn global() -> &'static Governo {
        static GOVERNO: OnceLock<Governo> = OnceLock::new();
        GOVERNO.get_or_init(Governo::novo)
    }

    fn estados(&self) -> MutexGuard<'_, HashMap<String, Estado>> {
        self.estados.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Espera vaga e a hora sorteada; a vaga volta ao soltar a [`Vaga`]. Cancelar a espera
    /// não prende vaga: conferir e reservar acontecem com a mesma trava, sem `.await` no meio.
    ///
    /// `ja_esperou`: quem repete o próprio pedido já cumpriu a espera dele e só disputa a vaga;
    /// a hora sorteada vale para os outros.
    pub async fn entrar(&self, nome: &str, ja_esperou: bool) -> Vaga<'_> {
        loop {
            if let Ok(vaga) = self.entrar_ou_desistir(nome, ja_esperou, None).await {
                return vaga;
            }
        }
    }

    /// Igual a [`Governo::entrar`], mas quem tem outro provedor à mão não fica na fila de um
    /// que está recusando: se a hora sorteada passar de `limite`, contado da chegada, devolve
    /// quanto faltava. A espera só por vaga (provedor cheio, respondendo bem) não conta.
    pub async fn entrar_ou_desistir(
        &self,
        nome: &str,
        ja_esperou: bool,
        limite: Option<Duration>,
    ) -> Result<Vaga<'_>, Duration> {
        let inicio = Instant::now();
        loop {
            // O aviso é registrado antes de conferir: vaga solta no meio não se perde.
            let aviso = self.aviso.notified();
            tokio::pin!(aviso);
            aviso.as_mut().enable();
            let dormir = {
                let mut estados = self.estados();
                let estado = estados.entry(nome.to_string()).or_default();
                let agora = Instant::now();
                let falta = estado
                    .proxima_admissao
                    .filter(|_| !ja_esperou)
                    .map_or(Duration::ZERO, |p| p.saturating_duration_since(agora));
                let pode = estado.em_voo < estado.teto && falta.is_zero();
                if pode || inicio.elapsed() >= ESPERA_VAGA_MAXIMA {
                    estado.em_voo += 1;
                    return Ok(Vaga {
                        governo: self,
                        nome: nome.to_string(),
                    });
                }
                if !falta.is_zero() && limite.is_some_and(|l| inicio.elapsed() + falta > l) {
                    return Err(falta);
                }
                if falta.is_zero() {
                    ESPERA_VAGA_MAXIMA.saturating_sub(inicio.elapsed())
                } else {
                    falta
                }
            };
            let _ = tokio::time::timeout(dormir, aviso).await;
        }
    }

    /// Anota o desfecho de um pedido. `sorteio` em `[0, 1)`.
    pub fn anotar(&self, nome: &str, d: Desfecho, agora: Instant, sorteio: f64) {
        let mut estados = self.estados();
        let estado = estados.entry(nome.to_string()).or_default();
        match d {
            Desfecho::Certo => {
                estado.certos = estado.certos.wrapping_add(1);
                estado.falhas_transitorias = 0;
                estado.em_prova = false;
                estado.fora_ate = None;
                estado.recuo = 0;
                estado.proxima_admissao = None;
                estado.sucessos_seguidos += 1;
                if estado.sucessos_seguidos >= estado.teto {
                    estado.sucessos_seguidos = 0;
                    estado.teto = (estado.teto + 1).min(TETO_MAXIMO);
                }
            }
            Desfecho::Cota => {
                estado.sucessos_seguidos = 0;
                let encolher = estado
                    .ultimo_encolhimento
                    .is_none_or(|u| agora.saturating_duration_since(u) >= INTERVALO_ENCOLHER);
                if encolher {
                    estado.ultimo_encolhimento = Some(agora);
                    estado.teto = (estado.teto / 2).max(1);
                }
                let recuo = RECUOS[estado.recuo];
                estado.recuo = (estado.recuo + 1).min(RECUOS.len() - 1);
                estado.proxima_admissao = Some(agora + recuo.mul_f64(sorteio.clamp(0.0, 1.0)));
            }
            Desfecho::Transitoria => {
                estado.sucessos_seguidos = 0;
                estado.falhas_transitorias += 1;
                if estado.em_prova || estado.falhas_transitorias >= FALHAS_ATE_SAIR {
                    estado.falhas_transitorias = 0;
                    estado.fora_ate = Some(agora + FORA_POR_FALHAS);
                    estado.em_prova = true;
                }
            }
            Desfecho::Outro => return,
        }
        drop(estados);
        self.aviso.notify_waiters();
    }

    /// Até quando o nome está fora, se estiver.
    pub fn fora_ate(&self, nome: &str, agora: Instant) -> Option<Instant> {
        self.estados()
            .get(nome)?
            .fora_ate
            .filter(|ate| agora < *ate)
    }

    /// Peso do nome: `0.0` fora, `0.5` em prova, `1.0` no normal.
    pub fn peso(&self, nome: &str, agora: Instant) -> f64 {
        if self.fora_ate(nome, agora).is_some() {
            return 0.0;
        }
        let em_prova = self.estados().get(nome).is_some_and(|e| e.em_prova);
        if em_prova {
            0.5
        } else {
            1.0
        }
    }

    /// Quantas respostas boas o nome já deu.
    pub fn certos(&self, nome: &str) -> u64 {
        self.estados().get(nome).map_or(0, |e| e.certos)
    }

    /// Volta quando o nome der uma resposta boa depois de `desde` (de [`Governo::certos`]):
    /// quem parou pelo mesmo provedor retoma junto (34.10).
    pub async fn esperar_certo(&self, nome: &str, desde: u64) {
        loop {
            let aviso = self.aviso.notified();
            tokio::pin!(aviso);
            aviso.as_mut().enable();
            if self.certos(nome) != desde {
                return;
            }
            aviso.await;
        }
    }

    /// Teto atual de pedidos simultâneos do nome.
    pub fn teto(&self, nome: &str) -> usize {
        self.estados().get(nome).map_or(TETO_INICIAL, |e| e.teto)
    }
}

/// Guarda de uma vaga: soltar devolve a vaga e acorda quem espera.
pub struct Vaga<'a> {
    governo: &'a Governo,
    nome: String,
}

impl Drop for Vaga<'_> {
    fn drop(&mut self) {
        if let Some(estado) = self.governo.estados().get_mut(&self.nome) {
            estado.em_voo = estado.em_voo.saturating_sub(1);
        }
        self.governo.aviso.notify_waiters();
    }
}

/// Sorteio em `[0, 1)` a partir do relógio do sistema.
pub fn sorteio() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| f64::from(d.subsec_nanos()) / 1e9)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn governo() -> Governo {
        Governo::novo()
    }
    #[test]
    fn teto_encolhe_no_maximo_uma_vez_a_cada_5s() {
        let g = governo();
        let t0 = Instant::now();
        g.anotar("p", Desfecho::Cota, t0, 0.5);
        assert_eq!(g.teto("p"), 4);
        g.anotar("p", Desfecho::Cota, t0 + Duration::from_secs(2), 0.5);
        assert_eq!(g.teto("p"), 4);
        g.anotar("p", Desfecho::Cota, t0 + Duration::from_secs(5), 0.5);
        assert_eq!(g.teto("p"), 2);
    }
    #[test]
    fn teto_sobe_um_depois_de_teto_sucessos() {
        let g = governo();
        let t0 = Instant::now();
        for _ in 0..8 {
            g.anotar("p", Desfecho::Certo, t0, 0.5);
        }
        assert_eq!(g.teto("p"), 9);
        g.anotar("p", Desfecho::Certo, t0, 0.5);
        assert_eq!(g.teto("p"), 9);
    }
    #[test]
    fn tres_falhas_tiram_por_90s_e_volta_em_prova() {
        let g = governo();
        let t0 = Instant::now();
        g.anotar("f", Desfecho::Transitoria, t0, 0.5);
        g.anotar("f", Desfecho::Transitoria, t0, 0.5);
        assert_eq!(g.peso("f", t0), 1.0);
        g.anotar("f", Desfecho::Transitoria, t0, 0.5);
        assert_eq!(g.peso("f", t0), 0.0);
        assert_eq!(g.fora_ate("f", t0), Some(t0 + Duration::from_secs(90)));
        let depois = t0 + Duration::from_secs(90);
        assert_eq!(g.peso("f", depois), 0.5);
        g.anotar("f", Desfecho::Certo, depois, 0.5);
        assert_eq!(g.peso("f", depois), 1.0);
    }
    #[test]
    fn falha_em_prova_tira_de_novo() {
        let g = governo();
        let t0 = Instant::now();
        for _ in 0..3 {
            g.anotar("f", Desfecho::Transitoria, t0, 0.5);
        }
        let prova = t0 + Duration::from_secs(90);
        g.anotar("f", Desfecho::Transitoria, prova, 0.5);
        assert_eq!(g.peso("f", prova), 0.0);
        assert_eq!(
            g.fora_ate("f", prova),
            Some(prova + Duration::from_secs(90))
        );
    }
    #[test]
    fn outro_nao_muda_nada() {
        let g = governo();
        let t0 = Instant::now();
        g.anotar("p", Desfecho::Outro, t0, 0.5);
        assert_eq!(g.teto("p"), TETO_INICIAL);
        assert_eq!(g.peso("p", t0), 1.0);
    }

    /// Uma recusa isolada, mesmo no pior sorteio, cabe em 1 s: não faz ninguém trocar de modelo.
    #[tokio::test]
    async fn uma_recusa_so_nao_manda_para_a_reserva() {
        let g = governo();
        g.anotar("p", Desfecho::Cota, Instant::now(), 1.0);
        let limite = Some(Duration::from_secs(1));
        assert!(g.entrar_ou_desistir("p", false, limite).await.is_ok());
    }

    #[tokio::test]
    async fn quem_tem_reserva_nao_espera_o_provedor_que_recusa() {
        let g = governo();
        g.anotar("p", Desfecho::Cota, Instant::now(), 1.0);
        g.anotar("p", Desfecho::Cota, Instant::now(), 1.0);
        let limite = Some(Duration::from_millis(200));
        let falta = g.entrar_ou_desistir("p", false, limite).await.err();
        assert!(falta.is_some_and(|f| f > Duration::from_secs(1)));
        // Quem repete o próprio pedido já esperou, e o provedor que responde não faz esperar.
        assert!(g.entrar_ou_desistir("p", true, limite).await.is_ok());
        assert!(g.entrar_ou_desistir("outro", false, limite).await.is_ok());
    }
    #[tokio::test]
    async fn quem_espera_acorda_na_primeira_resposta_boa() {
        let g = governo();
        let desde = g.certos("p");
        let espera = g.esperar_certo("p", desde);
        tokio::pin!(espera);
        g.anotar("p", Desfecho::Cota, Instant::now(), 0.0);
        g.anotar("outro", Desfecho::Certo, Instant::now(), 0.0);
        let curto = Duration::from_millis(50);
        assert!(tokio::time::timeout(curto, espera.as_mut()).await.is_err());
        g.anotar("p", Desfecho::Certo, Instant::now(), 0.0);
        assert!(tokio::time::timeout(curto, espera).await.is_ok());
    }

    #[tokio::test]
    async fn teto_um_segundo_so_entra_quando_a_primeira_vaga_e_solta() {
        let g = Governo::novo();
        let t0 = Instant::now();
        for i in 0..3 {
            g.anotar("p", Desfecho::Cota, t0 + Duration::from_secs(5 * i), 0.0);
        }
        g.estados().entry("p".into()).or_default().proxima_admissao = None;
        assert_eq!(g.teto("p"), 1);
        let primeira = g.entrar("p", false).await;
        let segunda = g.entrar("p", false);
        tokio::pin!(segunda);
        let cedo = tokio::time::timeout(Duration::from_millis(50), segunda.as_mut()).await;
        assert!(cedo.is_err());
        drop(primeira);
        // Sem hora marcada, só a vaga segurava.
        assert!(tokio::time::timeout(Duration::from_secs(2), segunda)
            .await
            .is_ok());
    }
}
