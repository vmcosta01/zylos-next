//! Hibernação de sessões ociosas para controle de RAM.
//!
//! Libera apenas caches derivados (abas, índices, mensagens montadas),
//! preservando o histórico canônico. Sessões com turnos ativos,
//! ferramentas em andamento ou compactação em curso são protegidas.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use tokio::sync::watch;
use tracing::{debug, warn};

/// Guardas que impedem a hibernação de uma sessão.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
pub struct Guardas {
    /// Se há um turno de IA ativo na sessão.
    pub turno_ativo: bool,
    /// Quantidade de ferramentas executando concorrentemente.
    pub ferramentas_em_andamento: usize,
    /// Se a sessão está passando por compactação de histórico.
    pub compactando: bool,
}

impl Guardas {
    /// Retorna `true` se não há impedimentos para hibernar.
    pub fn livre(&self) -> bool {
        !self.turno_ativo && self.ferramentas_em_andamento == 0 && !self.compactando
    }
}

/// Informações públicas sobre o estado de uma sessão.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct InfoSessao {
    /// Identificador único da sessão.
    pub id: String,
    /// Timestamp Unix (segundos) desde quando a sessão está ociosa.
    pub ocioso_desde: i64,
    /// Estimativa de bytes ocupados por caches derivados.
    pub bytes_cache: u64,
    /// Se a sessão já teve seus caches liberados.
    pub hibernada: bool,
    /// Estado atual dos guardas de proteção.
    pub guardas: Guardas,
}

/// Trait para componentes que possuem sessões hibernáveis.
#[async_trait]
pub trait Hibernavel: Send + Sync {
    /// Nome do componente (ex: "navegador", "ferramentas").
    fn nome(&self) -> &str;

    /// Lista todas as sessões gerenciadas por este componente.
    async fn sessoes(&self) -> Vec<InfoSessao>;

    /// Libera caches derivados da sessão identificada por `id`.
    /// Só é chamado quando os guardas estão livres. Retorna a quantidade
    /// estimada de bytes liberados.
    async fn hibernar(&self, id: &str) -> u64;
}

/// Metas configuráveis para o monitor de hibernação.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Metas {
    /// Tempo máximo de ociosidade (segundos) antes de hibernar.
    pub ocioso_s: u64,
    /// Limite alvo de bytes por sessão não hibernada.
    pub sessao_bytes: u64,
    /// Meta de latência para primeira tecla (ms). Informativo.
    pub primeira_tecla_ms: u64,
}

impl Default for Metas {
    fn default() -> Self {
        Self {
            ocioso_s: 300,
            sessao_bytes: 15 * 1024 * 1024, // 15 MB
            primeira_tecla_ms: 100,
        }
    }
}

/// Resultado de uma varredura individual do monitor.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Varredura {
    /// Timestamp Unix da varredura.
    pub em: i64,
    /// Sessões hibernadas nesta varredura: (fonte, id, bytes liberados).
    pub hibernadas: Vec<(String, String, u64)>,
    /// Sessões elegíveis mas recusadas: (fonte, id, motivo).
    pub recusadas: Vec<(String, String, String)>,
    /// RSS do processo antes da varredura (Linux e Windows; `None` em outros sistemas).
    pub rss_antes: Option<u64>,
    /// RSS do processo depois da varredura (Linux e Windows; `None` em outros sistemas).
    pub rss_depois: Option<u64>,
}

/// Relatório consolidado do estado de memória e hibernação.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Relatorio {
    /// RSS atual do processo (Linux e Windows; `None` em outros sistemas).
    pub rss: Option<u64>,
    /// Total de sessões ativas (hibernadas ou não).
    pub sessoes: usize,
    /// Quantidade de sessões atualmente hibernadas.
    pub hibernadas: usize,
    /// Soma dos bytes de cache de todas as sessões não hibernadas.
    pub bytes_cache_total: u64,
    /// Média de bytes por sessão não hibernada.
    pub bytes_por_sessao: u64,
    /// Metas configuradas no momento.
    pub metas: Metas,
    /// Se a média atual está dentro da meta de bytes por sessão.
    pub dentro_da_meta: bool,
    /// Última varredura realizada, se houver.
    pub ultima: Option<Varredura>,
}

/// Monitor responsável por varrer e hibernar sessões ociosas periodicamente.
pub struct Monitor {
    fontes: Vec<Arc<dyn Hibernavel>>,
    metas: Mutex<Metas>,
    ultima: Mutex<Option<Varredura>>,
}

impl Monitor {
    /// As metas em vigor.
    pub fn metas(&self) -> Metas {
        *self.metas.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Substitui as metas em vigor.
    pub fn mudar_metas(&self, m: Metas) {
        *self.metas.lock().unwrap_or_else(|e| e.into_inner()) = m;
    }

    /// Cria um novo monitor com as metas especificadas.
    pub fn novo(metas: Metas) -> Self {
        Self {
            fontes: Vec::new(),
            metas: Mutex::new(metas),
            ultima: Mutex::new(None),
        }
    }

    /// Adiciona uma fonte de sessões hibernáveis ao monitor.
    pub fn com_fonte(mut self, f: Arc<dyn Hibernavel>) -> Self {
        self.fontes.push(f);
        self
    }

    /// Executa uma varredura única: identifica sessões ociosas elegíveis,
    /// aplica guardas, hiberna as permitidas e mede RSS antes/depois.
    pub async fn varrer(&self, agora: i64) -> Varredura {
        let rss_antes = rss_do_processo();
        let metas = self.metas();
        let mut hibernadas: Vec<(String, String, u64)> = Vec::new();
        let mut recusadas: Vec<(String, String, String)> = Vec::new();

        for fonte in &self.fontes {
            let nome_fonte = fonte.nome().to_string();
            let sessoes = fonte.sessoes().await;

            for sessao in sessoes {
                if sessao.hibernada {
                    continue;
                }

                let tempo_ocioso = agora.saturating_sub(sessao.ocioso_desde);
                if tempo_ocioso < metas.ocioso_s as i64 {
                    continue;
                }

                if !sessao.guardas.livre() {
                    let motivo = if sessao.guardas.turno_ativo {
                        "turno ativo".to_string()
                    } else if sessao.guardas.ferramentas_em_andamento > 0 {
                        format!(
                            "{} ferramentas em andamento",
                            sessao.guardas.ferramentas_em_andamento
                        )
                    } else if sessao.guardas.compactando {
                        "compactando".to_string()
                    } else {
                        "guarda desconhecido".to_string()
                    };
                    recusadas.push((nome_fonte.clone(), sessao.id, motivo));
                    continue;
                }

                let bytes = fonte.hibernar(&sessao.id).await;
                debug!(
                    fonte = %nome_fonte,
                    sessao = %sessao.id,
                    bytes,
                    "sessão hibernada"
                );
                hibernadas.push((nome_fonte.clone(), sessao.id, bytes));
            }
        }

        let rss_depois = rss_do_processo();

        let varredura = Varredura {
            em: agora,
            hibernadas,
            recusadas,
            rss_antes,
            rss_depois,
        };

        if let Ok(mut slot) = self.ultima.lock() {
            *slot = Some(varredura.clone());
        } else {
            warn!("falha ao armazenar resultado da varredura");
        }

        varredura
    }

    /// Gera um relatório consolidado baseado nas fontes atuais e na última varredura.
    pub async fn relatorio(&self) -> Relatorio {
        let rss = rss_do_processo();
        let mut total_sessoes: usize = 0;
        let mut total_hibernadas: usize = 0;
        let mut bytes_cache_total: u64 = 0;

        for fonte in &self.fontes {
            let sessoes = fonte.sessoes().await;
            for sessao in &sessoes {
                total_sessoes += 1;
                if sessao.hibernada {
                    total_hibernadas += 1;
                } else {
                    bytes_cache_total += sessao.bytes_cache;
                }
            }
        }

        let metas = self.metas();
        let nao_hibernadas = total_sessoes.saturating_sub(total_hibernadas);
        let divisor = std::cmp::max(nao_hibernadas, 1) as u64;
        let bytes_por_sessao = bytes_cache_total / divisor;
        let dentro_da_meta = bytes_por_sessao <= metas.sessao_bytes;

        let ultima = self.ultima.lock().ok().and_then(|slot| slot.clone());

        Relatorio {
            rss,
            sessoes: total_sessoes,
            hibernadas: total_hibernadas,
            bytes_cache_total,
            bytes_por_sessao,
            metas,
            dentro_da_meta,
            ultima,
        }
    }

    /// Laço principal: executa varreduras periódicas até receber sinal de parada.
    pub async fn rodar(self: Arc<Self>, intervalo: Duration, mut parar: watch::Receiver<bool>) {
        loop {
            tokio::select! {
                _ = tokio::time::sleep(intervalo) => {
                    let agora = Utc::now().timestamp();
                    self.varrer(agora).await;
                }
                resultado = parar.changed() => {
                    match resultado {
                        Ok(()) => {
                            if *parar.borrow() {
                                debug!("monitor de hibernação parado por solicitação");
                                break;
                            }
                        }
                        Err(_) => {
                            debug!("canal de parada fechado, encerrando monitor");
                            break;
                        }
                    }
                }
            }
        }
    }
}

/// Obtém o RSS do processo atual em bytes.
///
/// No Linux, lê `/proc/self/statm` e multiplica o segundo campo pelo tamanho da página (4096).
/// No Windows, consulta o próprio processo com `sysinfo`. Em outros sistemas, retorna `None`.
pub fn rss_do_processo() -> Option<u64> {
    #[cfg(target_os = "linux")]
    {
        let conteudo = std::fs::read_to_string("/proc/self/statm").ok()?;
        let campos: Vec<&str> = conteudo.split_whitespace().collect();
        if campos.len() < 2 {
            return None;
        }
        let paginas: u64 = campos[1].parse().ok()?;
        Some(paginas * 4096)
    }

    #[cfg(target_os = "windows")]
    {
        use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};
        let mut sistema = System::new();
        let pid = sysinfo::get_current_pid().ok()?;
        sistema.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[pid]),
            true,
            ProcessRefreshKind::nothing().with_memory(),
        );
        sistema.process(pid).map(|p| p.memory())
    }

    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        None
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use tokio::sync::watch;

    /// Fonte falsa para testes com sessões configuráveis.
    struct FonteFalsa {
        nome: String,
        sessoes: Mutex<Vec<InfoSessao>>,
        chamadas_hibernar: Mutex<Vec<String>>,
        bytes_retorno: AtomicU64,
    }

    impl FonteFalsa {
        fn novo(nome: &str, bytes_retorno: u64) -> Self {
            Self {
                nome: nome.to_string(),
                sessoes: Mutex::new(Vec::new()),
                chamadas_hibernar: Mutex::new(Vec::new()),
                bytes_retorno: AtomicU64::new(bytes_retorno),
            }
        }

        fn adicionar_sessao(&self, sessao: InfoSessao) {
            self.sessoes.lock().expect("lock").push(sessao);
        }

        fn marcar_hibernada(&self, id: &str) {
            let mut sessoes = self.sessoes.lock().expect("lock");
            if let Some(s) = sessoes.iter_mut().find(|s| s.id == id) {
                s.hibernada = true;
            }
        }

        fn chamadas(&self) -> Vec<String> {
            self.chamadas_hibernar.lock().expect("lock").clone()
        }
    }

    #[tokio::test]
    async fn mudar_metas_muda_o_que_varrer_hiberna() {
        let fonte = Arc::new(FonteFalsa::novo("falsa", 1024));
        fonte.adicionar_sessao(InfoSessao {
            id: "s1".to_string(),
            ocioso_desde: 900, // 100 s parada: menos que os 300 s de fábrica, mais que os 60 s novos
            bytes_cache: 1024,
            hibernada: false,
            guardas: Guardas::default(),
        });
        let mon = Arc::new(Monitor::novo(Metas::default()).com_fonte(fonte.clone()));

        let varredura = mon.varrer(1000).await;
        assert!(varredura.hibernadas.is_empty());

        mon.mudar_metas(Metas {
            ocioso_s: 60,
            sessao_bytes: 15 * 1024 * 1024,
            primeira_tecla_ms: 100,
        });
        let varredura = mon.varrer(1000).await;
        assert_eq!(
            varredura.hibernadas,
            vec![("falsa".to_string(), "s1".to_string(), 1024)]
        );
        assert_eq!(fonte.chamadas(), vec!["s1".to_string()]);
    }

    #[async_trait]
    impl Hibernavel for FonteFalsa {
        fn nome(&self) -> &str {
            &self.nome
        }

        async fn sessoes(&self) -> Vec<InfoSessao> {
            self.sessoes.lock().expect("lock").clone()
        }

        async fn hibernar(&self, id: &str) -> u64 {
            self.chamadas_hibernar
                .lock()
                .expect("lock")
                .push(id.to_string());
            self.marcar_hibernada(id);
            self.bytes_retorno.load(Ordering::SeqCst)
        }
    }

    fn sessao(id: &str, ocioso_desde: i64, bytes: u64, guardas: Guardas) -> InfoSessao {
        InfoSessao {
            id: id.to_string(),
            ocioso_desde,
            bytes_cache: bytes,
            hibernada: false,
            guardas,
        }
    }

    #[tokio::test]
    async fn cache_released_under_threshold() {
        let fonte = Arc::new(FonteFalsa::novo("teste", 1024));
        // Sessão ociosa há 400s (acima do padrão de 300s)
        fonte.adicionar_sessao(sessao("s1", 1000, 2048, Guardas::default()));
        // Sessão ociosa há 100s (abaixo do limite)
        fonte.adicionar_sessao(sessao("s2", 1300, 4096, Guardas::default()));

        let monitor = Monitor::novo(Metas::default()).com_fonte(fonte.clone());
        let varredura = monitor.varrer(1400).await;

        assert_eq!(varredura.hibernadas.len(), 1);
        assert_eq!(varredura.hibernadas[0].1, "s1");
        assert_eq!(varredura.hibernadas[0].2, 1024);
        assert_eq!(fonte.chamadas(), vec!["s1"]);

        // s2 não deve ter sido hibernada
        let sessoes = fonte.sessoes().await;
        let s2 = sessoes.iter().find(|s| s.id == "s2").expect("s2 existe");
        assert!(!s2.hibernada);
    }

    #[tokio::test]
    async fn guardas_impedem_hibernacao() {
        let fonte = Arc::new(FonteFalsa::novo("guardas", 512));
        let agora = 2000i64;
        let ocioso = agora - 400; // bem acima do limite

        fonte.adicionar_sessao(sessao(
            "ativo",
            ocioso,
            1000,
            Guardas {
                turno_ativo: true,
                ..Default::default()
            },
        ));
        fonte.adicionar_sessao(sessao(
            "ferramenta",
            ocioso,
            1000,
            Guardas {
                ferramentas_em_andamento: 2,
                ..Default::default()
            },
        ));
        fonte.adicionar_sessao(sessao(
            "compacto",
            ocioso,
            1000,
            Guardas {
                compactando: true,
                ..Default::default()
            },
        ));

        let monitor = Monitor::novo(Metas::default()).com_fonte(fonte.clone());
        let varredura = monitor.varrer(agora).await;

        assert!(varredura.hibernadas.is_empty());
        assert_eq!(varredura.recusadas.len(), 3);
        assert!(fonte.chamadas().is_empty());

        let motivos: Vec<&str> = varredura.recusadas.iter().map(|r| r.2.as_str()).collect();
        assert!(motivos.contains(&"turno ativo"));
        assert!(motivos.contains(&"2 ferramentas em andamento"));
        assert!(motivos.contains(&"compactando"));
    }

    #[tokio::test]
    async fn ja_hibernada_nao_repete() {
        let fonte = Arc::new(FonteFalsa::novo("repete", 256));
        let mut s = sessao("x", 100, 500, Guardas::default());
        s.hibernada = true;
        fonte.adicionar_sessao(s);

        let monitor = Monitor::novo(Metas::default()).com_fonte(fonte.clone());
        let varredura = monitor.varrer(1000).await;

        assert!(varredura.hibernadas.is_empty());
        assert!(fonte.chamadas().is_empty());
    }

    #[tokio::test]
    async fn relatorio_bytes_por_sessao_e_meta() {
        let fonte = Arc::new(FonteFalsa::novo("rel", 0));
        fonte.adicionar_sessao(sessao("a", 100, 10_000_000, Guardas::default()));
        fonte.adicionar_sessao(sessao("b", 100, 20_000_000, Guardas::default()));

        let mut s_hib = sessao("c", 100, 99_000_000, Guardas::default());
        s_hib.hibernada = true;
        fonte.adicionar_sessao(s_hib);

        let monitor = Monitor::novo(Metas::default()).com_fonte(fonte);
        let rel = monitor.relatorio().await;

        assert_eq!(rel.sessoes, 3);
        assert_eq!(rel.hibernadas, 1);
        assert_eq!(rel.bytes_cache_total, 30_000_000);
        // 30MB / 2 sessões não hibernadas = 15MB
        assert_eq!(rel.bytes_por_sessao, 15_000_000);
        assert!(rel.dentro_da_meta);
    }

    #[tokio::test]
    async fn rodar_para_quando_pedido() {
        let fonte = Arc::new(FonteFalsa::novo("loop", 0));
        let monitor = Arc::new(Monitor::novo(Metas::default()).com_fonte(fonte));

        let (tx, rx) = watch::channel(false);
        let handle = tokio::spawn({
            let m = monitor.clone();
            async move {
                m.rodar(Duration::from_millis(10), rx).await;
            }
        });

        // Deixa rodar algumas iterações
        tokio::time::sleep(Duration::from_millis(50)).await;
        tx.send(true).expect("enviar sinal de parada");

        let resultado = tokio::time::timeout(Duration::from_secs(1), handle).await;
        assert!(resultado.is_ok(), "rodar não parou dentro de 1 segundo");
        resultado.expect("timeout").expect("join");
    }

    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn rss_no_linux() {
        let rss = rss_do_processo();
        assert!(rss.is_some());
        assert!(rss.expect("rss") > 0);
    }
}
