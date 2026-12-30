//! Cache de respostas em pedidos repetidos, dentro do zylos (não é o cache de prompt
//! do provedor). Pedidos determinísticos iguais (curadoria, agrupamento, classificação)
//! não pagam o modelo duas vezes.
//!
//! Ligado no laço de melhoria (`evolucao_api.rs`): só o cérebro do JUIZ da rubrica
//! (`juiz_rubrica`), que julga a mesma correção com o mesmo texto. O cérebro que
//! responde a prova e o proponente não passam por aqui — a variação entre rodadas é o
//! que se mede. `ZYLOS_CACHE_PEDIDOS=0` desliga.
//!
//! ATENÇÃO: só para quem embrulha o cérebro com [`CerebroComCache`].
//! NÃO usar para conversa com ferramentas nem pedido com tempo/aleatoriedade:
//! a chave é o hash exato da entrada, e a resposta guardada seria repetida igual.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, Weak};

use async_trait::async_trait;
use rusqlite::Connection;
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::cerebro::Cerebro;
use zylos_pensar::conversa::{DefinicaoFerramenta, Mensagem, MotivoParada, RespostaConversa};
use zylos_pensar::linguas::ErroProvedor;

/// Versão do formato da chave. Mudar invalida tudo de uma vez.
pub const VERSAO_CHAVE: u32 = 1;

/// Cache da resposta em SQLite. A chave é o sha256 do JSON canônico da entrada.
pub struct CachePedidos {
    con: Mutex<Connection>,
    /// Pedidos que estão agora no modelo: o igual que chega espera a resposta deles.
    em_andamento: Mutex<HashMap<String, Weak<tokio::sync::Mutex<()>>>>,
    acertos: AtomicU64,
    faltas: AtomicU64,
}

impl CachePedidos {
    /// Abre (ou cria) o cache num arquivo.
    pub fn abrir(caminho: &str) -> Result<Self, String> {
        if let Some(pai) = std::path::Path::new(caminho).parent() {
            if !pai.as_os_str().is_empty() {
                std::fs::create_dir_all(pai)
                    .map_err(|e| format!("cache: criar pasta falhou: {e}"))?;
            }
        }
        let con = Connection::open(caminho).map_err(|e| format!("cache: abrir falhou: {e}"))?;
        Self::do_con(con)
    }

    /// Cache só na memória (testes e uso descartável).
    pub fn em_memoria() -> Result<Self, String> {
        let con =
            Connection::open_in_memory().map_err(|e| format!("cache: memória falhou: {e}"))?;
        Self::do_con(con)
    }

    fn do_con(con: Connection) -> Result<Self, String> {
        con.execute_batch(
            "CREATE TABLE IF NOT EXISTS cache_pedidos (
                chave TEXT PRIMARY KEY,
                rotulo TEXT NOT NULL,
                resposta TEXT NOT NULL,
                criado_em INTEGER NOT NULL,
                usos INTEGER NOT NULL DEFAULT 0
            );",
        )
        .map_err(|e| format!("cache: criar tabela falhou: {e}"))?;
        Ok(CachePedidos {
            con: Mutex::new(con),
            em_andamento: Mutex::default(),
            acertos: AtomicU64::new(0),
            faltas: AtomicU64::new(0),
        })
    }

    /// Procura a resposta pela chave. Conta acerto/falta.
    pub fn buscar(&self, chave: &str) -> Option<RespostaConversa> {
        let achou: Option<String> = {
            let con = self.con.lock().unwrap_or_else(|p| p.into_inner());
            con.query_row(
                "SELECT resposta FROM cache_pedidos WHERE chave = ?1",
                [chave],
                |l| l.get(0),
            )
            .ok()
        };
        match achou {
            None => {
                self.faltas.fetch_add(1, Ordering::Relaxed);
                None
            }
            Some(texto) => match serde_json::from_str(&texto) {
                Ok(r) => {
                    self.acertos.fetch_add(1, Ordering::Relaxed);
                    let _ = self.soma_usos(chave);
                    Some(r)
                }
                Err(_) => {
                    self.faltas.fetch_add(1, Ordering::Relaxed);
                    None
                }
            },
        }
    }

    /// A trava dos pedidos com esta chave.
    fn trava_do_pedido(&self, chave: &str) -> Arc<tokio::sync::Mutex<()>> {
        let mut mapa = self.em_andamento.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(t) = mapa.get(chave).and_then(Weak::upgrade) {
            return t;
        }
        mapa.retain(|_, t| t.strong_count() > 0);
        let nova = Arc::default();
        mapa.insert(chave.to_string(), Arc::downgrade(&nova));
        nova
    }

    /// Guarda a resposta. Sobrescreve a mesma chave.
    pub fn guardar(&self, chave: &str, rotulo: &str, resposta: &RespostaConversa) {
        let texto = match serde_json::to_string(resposta) {
            Ok(t) => t,
            Err(_) => return,
        };
        let agora = chrono::Utc::now().timestamp();
        let con = self.con.lock().unwrap_or_else(|p| p.into_inner());
        // Cache que não grava só custa a próxima chamada, mas não some calado.
        if let Err(e) = con.execute(
            "INSERT INTO cache_pedidos (chave, rotulo, resposta, criado_em, usos)
             VALUES (?1, ?2, ?3, ?4, 0)
             ON CONFLICT(chave) DO UPDATE SET resposta = excluded.resposta,
                 rotulo = excluded.rotulo,
                 criado_em = excluded.criado_em",
            rusqlite::params![chave, rotulo, texto, agora],
        ) {
            tracing::warn!(erro = %e, "cache de pedidos: resposta não gravou");
        }
    }

    fn soma_usos(&self, chave: &str) -> Result<(), String> {
        let con = self.con.lock().unwrap_or_else(|p| p.into_inner());
        con.execute(
            "UPDATE cache_pedidos SET usos = usos + 1 WHERE chave = ?1",
            [chave],
        )
        .map(|_| ())
        .map_err(|e| format!("cache: somar usos falhou: {e}"))
    }

    /// Apaga tudo de um rótulo. Quantas linhas sumiram.
    pub fn invalidar_rotulo(&self, rotulo: &str) -> usize {
        let con = self.con.lock().unwrap_or_else(|p| p.into_inner());
        con.execute("DELETE FROM cache_pedidos WHERE rotulo = ?1", [rotulo])
            .unwrap_or(0)
    }

    /// Apaga entradas criadas antes do unix dado. Quantas linhas sumiram.
    pub fn limpar_antigos(&self, antes_de_unix: i64) -> usize {
        let con = self.con.lock().unwrap_or_else(|p| p.into_inner());
        con.execute(
            "DELETE FROM cache_pedidos WHERE criado_em < ?1",
            [antes_de_unix],
        )
        .unwrap_or(0)
    }

    /// Apaga o que tem mais de `dias` dias. Quantas linhas sumiram.
    pub fn podar(&self, dias: i64) -> usize {
        let limite = chrono::Utc::now().timestamp() - dias * 86_400;
        self.limpar_antigos(limite)
    }

    /// (acertos, faltas) desde que abriu.
    pub fn estatisticas(&self) -> (u64, u64) {
        (
            self.acertos.load(Ordering::Relaxed),
            self.faltas.load(Ordering::Relaxed),
        )
    }
}

/// Chave estável: sha256 hex do JSON com versão, provedor, modelo, sistema,
/// mensagens, ferramentas. Mudar um byte muda a chave.
pub fn chave_do_pedido(
    provedor: &str,
    modelo: &str,
    sistema: &str,
    mensagens: &[Mensagem],
    ferramentas: &[DefinicaoFerramenta],
) -> String {
    let corpo = json!({
        "versao": VERSAO_CHAVE,
        "provedor": provedor,
        "modelo": modelo,
        "sistema": sistema,
        "mensagens": mensagens,
        "ferramentas": ferramentas,
    });
    let texto = corpo.to_string();
    let mut h = Sha256::new();
    h.update(texto.as_bytes());
    format!("{:x}", h.finalize())
}

/// Um [`Cerebro`] que consulta o cache antes de pagar o modelo de verdade.
/// Só guarda resposta completa (sem chamada de ferramenta, parada em `Fim`).
pub struct CerebroComCache {
    interno: Arc<dyn Cerebro>,
    cache: Arc<CachePedidos>,
    rotulo: String,
}

impl CerebroComCache {
    /// `rotulo` identifica a fonte do pedido; `invalidar` apaga só o dele.
    pub fn novo(interno: Arc<dyn Cerebro>, cache: Arc<CachePedidos>, rotulo: &str) -> Self {
        CerebroComCache {
            interno,
            cache,
            rotulo: rotulo.to_string(),
        }
    }

    /// Apaga tudo do rótulo dele. Chame quando a fonte do pedido mudar.
    pub fn invalidar(&self) -> usize {
        self.cache.invalidar_rotulo(&self.rotulo)
    }

    fn vale_guardar(r: &RespostaConversa) -> bool {
        r.chamadas.is_empty() && r.motivo_parada == MotivoParada::Fim
    }
}

#[async_trait]
impl Cerebro for CerebroComCache {
    fn provedor(&self) -> &str {
        self.interno.provedor()
    }

    fn local(&self) -> bool {
        self.interno.local()
    }

    fn modelo(&self) -> &str {
        self.interno.modelo()
    }

    fn aumentar_saida(&self) -> bool {
        self.interno.aumentar_saida()
    }

    fn trocar_modelo(&self) -> bool {
        self.interno.trocar_modelo()
    }

    async fn pensar(
        &self,
        sistema: &str,
        mensagens: &[Mensagem],
        ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        let chave = chave_do_pedido(
            self.interno.provedor(),
            self.interno.modelo(),
            sistema,
            mensagens,
            ferramentas,
        );
        // O primeiro segura a trava até guardar a resposta. Os iguais esperam por ela e a leem do
        // cache; se ela não foi guardada (erro, ferramenta), seguem juntos, sem formar fila.
        let trava = self.cache.trava_do_pedido(&chave);
        let _primeiro = match trava.try_lock() {
            Ok(g) => Some(g),
            Err(_) => {
                drop(trava.lock().await);
                None
            }
        };
        if let Some(r) = self.cache.buscar(&chave) {
            tracing::info!(rotulo = %self.rotulo, "cache de pedidos: acertou");
            // Uso zerado: a conta de custo não cobra de novo.
            let mut r = r;
            r.uso = None;
            return Ok(r);
        }
        let r = self.interno.pensar(sistema, mensagens, ferramentas).await?;
        if Self::vale_guardar(&r) {
            self.cache.guardar(&chave, &self.rotulo, &r);
        }
        Ok(r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicU32;
    use zylos_pensar::conversa::{ChamadaFerramenta, Parte};

    #[test]
    fn podar_apaga_so_o_velho() {
        let cache = CachePedidos::em_memoria().unwrap();
        let agora = chrono::Utc::now().timestamp();
        let velho = agora - 31 * 86_400;
        let recente = agora - 86_400;
        let con = cache.con.lock().unwrap();
        for (chave, criado_em) in [("velho", velho), ("recente", recente)] {
            con.execute(
                "INSERT INTO cache_pedidos (chave, rotulo, resposta, criado_em, usos)
                 VALUES (?1, 'teste', '\"ok\"', ?2, 0)",
                rusqlite::params![chave, criado_em],
            )
            .unwrap();
        }
        drop(con);
        assert_eq!(cache.podar(30), 1);
        let con = cache.con.lock().unwrap();
        let restantes: Vec<String> = con
            .prepare("SELECT chave FROM cache_pedidos ORDER BY chave")
            .unwrap()
            .query_map([], |l| l.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(restantes, vec!["recente".to_string()]);
    }

    /// Cérebro falso que conta chamadas e devolve sempre o mesmo texto.
    struct Falso {
        chamadas: AtomicU32,
        com_ferramenta: bool,
    }

    impl Falso {
        fn novo(com_ferramenta: bool) -> Self {
            Falso {
                chamadas: AtomicU32::new(0),
                com_ferramenta,
            }
        }
        fn quantas(&self) -> u32 {
            self.chamadas.load(Ordering::Relaxed)
        }
    }

    #[async_trait]
    impl Cerebro for Falso {
        fn provedor(&self) -> &str {
            "falso"
        }
        fn modelo(&self) -> &str {
            "m"
        }
        async fn pensar(
            &self,
            _: &str,
            _: &[Mensagem],
            _: &[DefinicaoFerramenta],
        ) -> Result<RespostaConversa, ErroProvedor> {
            self.chamadas.fetch_add(1, Ordering::Relaxed);
            // Dá a vez, como um modelo de verdade: outro pedido chega antes da resposta.
            tokio::task::yield_now().await;
            let r = if self.com_ferramenta {
                RespostaConversa {
                    partes: vec![],
                    chamadas: vec![ChamadaFerramenta {
                        id: "id1".into(),
                        nome: "web.ler".into(),
                        argumentos: json!({}),
                    }],
                    motivo_parada: MotivoParada::Ferramenta,
                    uso: None,
                }
            } else {
                RespostaConversa {
                    partes: vec![Parte::texto("resposta")],
                    chamadas: vec![],
                    motivo_parada: MotivoParada::Fim,
                    uso: None,
                }
            };
            Ok(r)
        }
    }

    fn msg(t: &str) -> Mensagem {
        Mensagem::usuario(t.to_string())
    }

    async fn pedir(c: &dyn Cerebro, texto: &str) {
        c.pensar("sistema", &[msg(texto)], &[]).await.unwrap();
    }

    #[tokio::test]
    async fn repeticao_nao_chama_o_modelo() {
        let falso = Arc::new(Falso::novo(false));
        let cache = Arc::new(CachePedidos::em_memoria().unwrap());
        let c = CerebroComCache::novo(falso.clone(), cache.clone(), "curadoria");

        // 10 distintos, cada um repetido 3 vezes = 30 pedidos.
        for i in 0..10 {
            for _ in 0..3 {
                pedir(&c, &format!("pedido {i}")).await;
            }
        }
        assert_eq!(falso.quantas(), 10, "só os distintos pagam o modelo");
        let (acertos, faltas) = cache.estatisticas();
        assert_eq!(acertos, 20);
        assert_eq!(faltas, 10);
    }

    /// Defeito 266: iguais ao mesmo tempo chamavam o modelo cada um, porque a resposta do
    /// primeiro ainda não estava guardada.
    #[tokio::test]
    async fn iguais_ao_mesmo_tempo_chamam_o_modelo_uma_vez() {
        // (resposta com ferramenta?, chamadas esperadas): a que não se guarda, cada um paga a sua.
        for (com_ferramenta, esperadas) in [(false, 1), (true, 3)] {
            let falso = Arc::new(Falso::novo(com_ferramenta));
            let cache = Arc::new(CachePedidos::em_memoria().unwrap());
            let c = CerebroComCache::novo(falso.clone(), cache.clone(), "juiz");
            tokio::join!(pedir(&c, "igual"), pedir(&c, "igual"), pedir(&c, "igual"));
            assert_eq!(falso.quantas(), esperadas);
            pedir(&c, "outro").await;
            assert_eq!(cache.em_andamento.lock().unwrap().len(), 1, "sem sobras");
        }
    }

    /// Aceite do 38.8: 50 pedidos com 30% de repetição exata; os repetidos não chamam o modelo.
    #[tokio::test]
    async fn cinquenta_pedidos_com_trinta_por_cento_repetidos() {
        let falso = Arc::new(Falso::novo(false));
        let cache = Arc::new(CachePedidos::em_memoria().unwrap());
        let c = CerebroComCache::novo(falso.clone(), cache.clone(), "agrupamento");
        let distintos: Vec<String> = (0..35).map(|i| format!("agrupe o item {i}")).collect();
        let mut pedidos = distintos.clone();
        pedidos.extend((0..15).map(|i| distintos[i * 2].clone()));
        assert_eq!(pedidos.len(), 50);
        for p in &pedidos {
            pedir(&c, p).await;
        }
        assert_eq!(falso.quantas(), 35);
        assert_eq!(cache.estatisticas(), (15, 35));
    }

    #[tokio::test]
    async fn mudar_um_byte_chama_de_novo() {
        let falso = Arc::new(Falso::novo(false));
        let cache = Arc::new(CachePedidos::em_memoria().unwrap());
        let c = CerebroComCache::novo(falso.clone(), cache.clone(), "curadoria");

        pedir(&c, "pedido a").await;
        pedir(&c, "pedido b").await;
        assert_eq!(falso.quantas(), 2, "uma letra a mais muda a chave");
    }

    #[tokio::test]
    async fn resposta_com_ferramenta_nao_vira_cache() {
        let falso = Arc::new(Falso::novo(true));
        let cache = Arc::new(CachePedidos::em_memoria().unwrap());
        let c = CerebroComCache::novo(falso.clone(), cache.clone(), "ferramentas");

        pedir(&c, "pedido").await;
        pedir(&c, "pedido").await;
        assert_eq!(falso.quantas(), 2, "chamada de ferramenta não é guardada");
    }

    #[tokio::test]
    async fn invalidar_faz_chamar_de_novo() {
        let falso = Arc::new(Falso::novo(false));
        let cache = Arc::new(CachePedidos::em_memoria().unwrap());
        let c = CerebroComCache::novo(falso.clone(), cache.clone(), "curadoria");

        pedir(&c, "pedido").await;
        pedir(&c, "pedido").await;
        assert_eq!(falso.quantas(), 1);

        let apagadas = c.invalidar();
        assert_eq!(apagadas, 1);

        pedir(&c, "pedido").await;
        assert_eq!(falso.quantas(), 2, "depois de invalidar paga de novo");
    }

    #[tokio::test]
    async fn persiste_no_arquivo() {
        let dir = tempfile::tempdir().unwrap();
        let caminho = dir.path().join("cache.sqlite");
        let caminho = caminho.to_str().unwrap();

        let falso = Arc::new(Falso::novo(false));
        let cache = Arc::new(CachePedidos::abrir(caminho).unwrap());
        let c = CerebroComCache::novo(falso.clone(), cache.clone(), "curadoria");
        pedir(&c, "pedido").await;
        assert_eq!(falso.quantas(), 1);
        drop(c);
        drop(falso);

        // Reabre o mesmo arquivo: ainda acerta sem chamar modelo.
        let falso2 = Arc::new(Falso::novo(false));
        let cache2 = Arc::new(CachePedidos::abrir(caminho).unwrap());
        let c2 = CerebroComCache::novo(falso2.clone(), cache2, "curadoria");
        pedir(&c2, "pedido").await;
        assert_eq!(falso2.quantas(), 0, "resposta veio do arquivo");
    }

    #[tokio::test]
    async fn limpar_antigos_apaga_so_o_velho() {
        let cache = CachePedidos::em_memoria().unwrap();
        cache.guardar(
            "chave1",
            "curadoria",
            &RespostaConversa {
                partes: vec![Parte::texto("a")],
                chamadas: vec![],
                motivo_parada: MotivoParada::Fim,
                uso: None,
            },
        );
        assert_eq!(cache.limpar_antigos(0), 0, "nada é mais velho que 1970");
        assert_eq!(
            cache.limpar_antigos(9_999_999_999),
            1,
            "tudo é mais velho que o futuro"
        );
    }

    #[test]
    fn chave_muda_com_a_entrada() {
        let m1 = [msg("a")];
        let m2 = [msg("b")];
        let k1 = chave_do_pedido("p", "m", "s", &m1, &[]);
        let k2 = chave_do_pedido("p", "m", "s", &m2, &[]);
        let k3 = chave_do_pedido("p", "m", "s", &m1, &[]);
        assert_ne!(k1, k2);
        assert_eq!(k1, k3);
        assert_eq!(k1.len(), 64, "sha256 hex");
    }
}
