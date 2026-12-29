//! Roteador de modelos (F25.1k): escolhe, a cada volta, qual dos modelos do bot responde,
//! por ordem, custo, latência ou tamanho da tarefa, e pula quem acabou de cair.
//!
//! `[modelos] rotear` no `bot.toml` liga o roteador sobre o principal e as `reserva`:
//!
//! - `ordem` (padrão): o principal, depois as reservas, como o [`crate::CerebroComReserva`].
//! - `custo`: o mais barato primeiro (preço da tabela do operador; sem preço vai por último).
//! - `latencia`: o mais rápido primeiro (média móvel do tempo de resposta; quem ainda não foi
//!   medido entra primeiro uma vez, para ser medido).
//! - `tarefa`: volta leve (conversa curta, sem resultado de ferramenta para ler) vai ao mais
//!   barato; o resto segue a ordem.
//! - `recompensa`: olha as tarefas parecidas do passado (F32.16, [`crate::recompensa`]) e põe
//!   na frente o modelo mais barato que costuma acertar; sem histórico parecido (confiança
//!   abaixo de 0,6), segue a ordem ("exploração").
//!
//! A saúde dos modelos é da instalação inteira, não da execução: quando um modelo cai, ele
//! fica de lado por [`PAUSA_APOS_QUEDA`] e as próximas execuções nem tentam (não esperam o
//! tempo esgotar de novo). Se todos estiverem de lado, tenta assim mesmo.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

/// Numera os casos de sombra do roteador (F77).
static CONTADOR_SOMBRA: AtomicU64 = AtomicU64::new(0);

use async_trait::async_trait;
use zylos_pensar::conversa::{DefinicaoFerramenta, Mensagem, Parte, RespostaConversa};
use zylos_pensar::linguas::ErroProvedor;

use crate::cerebro::{vale_trocar, Cerebro};

/// Quanto tempo um modelo que caiu fica de lado.
pub const PAUSA_APOS_QUEDA: Duration = Duration::from_secs(30);

/// Como escolher o modelo de cada volta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Politica {
    #[default]
    Ordem,
    Custo,
    Latencia,
    Tarefa,
    Recompensa,
}

impl Politica {
    pub fn de_texto(s: &str) -> Option<Self> {
        Some(match s.trim().to_lowercase().as_str() {
            "ordem" | "" => Politica::Ordem,
            "custo" => Politica::Custo,
            "latencia" | "latência" => Politica::Latencia,
            "tarefa" => Politica::Tarefa,
            "recompensa" => Politica::Recompensa,
            _ => return None,
        })
    }

    /// Rótulo curto da política, para o estado do caso de sombra.
    fn rotulo(&self) -> &'static str {
        match self {
            Politica::Ordem => "ordem",
            Politica::Custo => "custo",
            Politica::Latencia => "latencia",
            Politica::Tarefa => "tarefa",
            Politica::Recompensa => "recompensa",
        }
    }
}

/// Um modelo que o roteador pode usar.
pub struct Opcao {
    pub cerebro: Arc<dyn Cerebro>,
    /// Custo em US$ de uma volta típica (1.000 tokens de entrada e 250 de saída), da tabela
    /// de preços. `None` sem preço conhecido.
    pub custo_volta: Option<f64>,
}

#[derive(Debug, Clone, Default)]
struct Saude {
    latencia_ms: Option<f64>,
    fora_ate: Option<Instant>,
    quedas: u32,
    respostas: u32,
}

static SAUDE: LazyLock<Mutex<HashMap<String, Saude>>> = LazyLock::new(Default::default);

fn chave(c: &dyn Cerebro) -> String {
    format!("{}/{}", c.provedor(), c.modelo())
}

fn saude(k: &str) -> Saude {
    SAUDE
        .lock()
        .map(|m| m.get(k).cloned().unwrap_or_default())
        .unwrap_or_default()
}

fn anotar(k: &str, f: impl FnOnce(&mut Saude)) {
    if let Ok(mut m) = SAUDE.lock() {
        f(m.entry(k.to_string()).or_default());
    }
}

/// O que o roteador sabe de cada modelo: `(provedor/modelo, latência média em ms, quedas,
/// respostas, fora do ar agora)`. Para a telemetria.
pub fn saude_dos_modelos() -> Vec<(String, Option<f64>, u32, u32, bool)> {
    let agora = Instant::now();
    let mut v: Vec<_> = SAUDE
        .lock()
        .map(|m| {
            m.iter()
                .map(|(k, s)| {
                    (
                        k.clone(),
                        s.latencia_ms,
                        s.quedas,
                        s.respostas,
                        s.fora_ate.is_some_and(|t| t > agora),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v
}

/// Esquece a saúde guardada (testes).
pub fn esquecer_saude() {
    if let Ok(mut m) = SAUDE.lock() {
        m.clear();
    }
}

/// A volta é leve? Conversa curta e nenhum resultado de ferramenta para ler.
pub fn volta_leve(mensagens: &[Mensagem]) -> bool {
    let tamanho: usize = mensagens
        .iter()
        .map(|m| match m {
            Mensagem::Usuario { partes } | Mensagem::Assistente { partes, .. } => partes
                .iter()
                .map(|p| match p {
                    Parte::Texto { texto } => texto.len(),
                    Parte::Imagem { .. } => 1_000,
                    Parte::Raciocinio { texto, .. } => texto.len(),
                    Parte::Bloco { bruto } => bruto.to_string().len(),
                })
                .sum(),
            Mensagem::ResultadoFerramenta { .. } => usize::MAX / 4,
        })
        .fold(0usize, usize::saturating_add);
    tamanho < 1_200
}

#[derive(Default)]
struct EstadoRota {
    vetor: Option<Vec<f32>>,
    escolha: Option<crate::recompensa::Escolha>,
    usado: Option<(String, Option<f64>)>,
    anotada: bool,
}

/// A memória de recompensa e a escolha de uma execução (F32.16).
pub struct Rota {
    memoria: Arc<Mutex<crate::recompensa::Memoria>>,
    arquivo: Option<std::path::PathBuf>,
    estado: Mutex<EstadoRota>,
}

impl Rota {
    /// `arquivo` é onde gravar a memória ao anotar o fim, se houver.
    pub fn nova(
        memoria: Arc<Mutex<crate::recompensa::Memoria>>,
        arquivo: Option<std::path::PathBuf>,
    ) -> Self {
        Rota {
            memoria,
            arquivo,
            estado: Mutex::new(EstadoRota::default()),
        }
    }

    /// A escolha que a memória fez nesta execução, se já houve.
    pub fn escolha(&self) -> Option<crate::recompensa::Escolha> {
        self.estado.lock().ok().and_then(|e| e.escolha.clone())
    }

    /// Anota o fim da execução. Só vale a primeira vez; `None` (sem sinal) não registra.
    pub fn anotar_fim(&self, nota: Option<f32>) {
        let Ok(mut estado) = self.estado.lock() else {
            return;
        };
        if std::mem::replace(&mut estado.anotada, true) {
            return;
        }
        let (Some(nota), Some(vetor), Some((modelo, custo))) =
            (nota, estado.vetor.take(), estado.usado.take())
        else {
            return;
        };
        drop(estado);
        if let Ok(mut mem) = self.memoria.lock() {
            mem.registrar(vetor, &modelo, nota, custo);
            if let Some(arquivo) = &self.arquivo {
                if let Err(e) = mem.gravar(arquivo) {
                    tracing::warn!(erro = %e, "não deu para gravar a memória de recompensa");
                }
            }
        }
    }
}

/// O roteador: um [`Cerebro`] sobre vários.
pub struct CerebroRoteado {
    opcoes: Vec<Opcao>,
    politica: Politica,
    ultimo: AtomicUsize,
    rota: Option<Arc<Rota>>,
    /// Os que o laço deixou para trás por resposta vazia ou cortada (79.3): vão para o fim.
    preteridos: Mutex<std::collections::HashSet<usize>>,
}

/// O estado do caso de sombra do roteador.
pub fn estado_de_sombra(politica: Politica, leve: bool) -> String {
    format!("política: {}; volta leve: {leve}", politica.rotulo())
}

/// Uma opção (modelo) do caso de sombra do roteador.
pub fn opcao_de_sombra(
    id: String,
    custo_volta: Option<f64>,
    latencia_ms: Option<f64>,
) -> zylos_decisor::Opcao {
    let custo = custo_volta
        .map(|c| format!("custo de volta: US$ {c:.4}"))
        .unwrap_or_else(|| "custo desconhecido".to_string());
    let latencia = latencia_ms
        .map(|ms| format!("latência média: {ms:.0} ms"))
        .unwrap_or_else(|| "latência desconhecida".to_string());
    zylos_decisor::Opcao {
        id,
        descricao: format!("{custo}; {latencia}"),
    }
}

impl CerebroRoteado {
    /// `opcoes[0]` é o principal. Precisa de pelo menos uma.
    pub fn novo(opcoes: Vec<Opcao>, politica: Politica) -> Self {
        assert!(!opcoes.is_empty(), "CerebroRoteado sem opção");
        CerebroRoteado {
            opcoes,
            politica,
            ultimo: AtomicUsize::new(0),
            rota: None,
            preteridos: Mutex::default(),
        }
    }

    /// Liga a memória de recompensa desta execução (F32.16).
    pub fn com_rota(mut self, rota: Arc<Rota>) -> Self {
        self.rota = Some(rota);
        self
    }

    /// A ordem em que tentar os modelos nesta volta.
    pub fn ordem(&self, mensagens: &[Mensagem]) -> Vec<usize> {
        let mut idx: Vec<usize> = (0..self.opcoes.len()).collect();
        let custo = |i: &usize| self.opcoes[*i].custo_volta.unwrap_or(f64::INFINITY);
        let por_custo = |v: &mut Vec<usize>| {
            v.sort_by(|a, b| {
                custo(a)
                    .partial_cmp(&custo(b))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
        };
        match self.politica {
            Politica::Ordem => {}
            Politica::Recompensa => {
                if let Some(frente) = self.escolha_da_rota(mensagens) {
                    idx.retain(|i| *i != frente);
                    idx.insert(0, frente);
                }
            }
            Politica::Custo => por_custo(&mut idx),
            Politica::Tarefa if volta_leve(mensagens) => por_custo(&mut idx),
            Politica::Tarefa => {}
            Politica::Latencia => {
                let lat = |i: &usize| {
                    saude(&chave(&*self.opcoes[*i].cerebro))
                        .latencia_ms
                        .unwrap_or(-1.0)
                };
                idx.sort_by(|a, b| {
                    lat(a)
                        .partial_cmp(&lat(b))
                        .unwrap_or(std::cmp::Ordering::Equal)
                });
            }
        }
        // Quem caiu há pouco vai para o fim (estável: mantém a ordem entre os de lado), e
        // depois dele quem respondeu mal nesta execução.
        let agora = Instant::now();
        let preteridos = self.preteridos.lock().unwrap_or_else(|e| e.into_inner());
        idx.sort_by_key(|i| {
            let fora = saude(&chave(&*self.opcoes[*i].cerebro))
                .fora_ate
                .is_some_and(|t| t > agora);
            (preteridos.contains(i), fora)
        });
        drop(preteridos);
        if zylos_decisor::sombra::ativa() && idx.len() >= 2 {
            let (caso, escolha) = self.caso_para_sombra(&idx, mensagens);
            zylos_decisor::sombra::observar(caso, &escolha);
        }
        idx
    }

    /// Monta o caso de sombra do roteador: as opções são os modelos
    /// configurados (id = nome curto do provedor/modelo, com sufixo de
    /// índice quando dois forem iguais) e a escolha da regra é o
    /// primeiro da ordem devolvida (devolvida junto com o caso).
    fn caso_para_sombra(
        &self,
        ordem: &[usize],
        mensagens: &[Mensagem],
    ) -> (zylos_decisor::Caso, String) {
        let mut vistos: Vec<String> = Vec::with_capacity(ordem.len());
        let mut opcoes: Vec<zylos_decisor::Opcao> = Vec::with_capacity(ordem.len());
        for (pos, &i) in ordem.iter().enumerate() {
            let base = chave(&*self.opcoes[i].cerebro);
            let id = if vistos.contains(&base) {
                format!("{base}#{pos}")
            } else {
                base.clone()
            };
            vistos.push(id.clone());
            opcoes.push(opcao_de_sombra(
                id,
                self.opcoes[i].custo_volta,
                saude(&base).latencia_ms,
            ));
        }
        let escolha = opcoes.first().map(|o| o.id.clone()).unwrap_or_default();
        let caso = zylos_decisor::Caso {
            id: format!(
                "roteador-{}",
                CONTADOR_SOMBRA.fetch_add(1, Ordering::Relaxed)
            ),
            ponto: zylos_decisor::Ponto::Roteador,
            estado: estado_de_sombra(self.politica, volta_leve(mensagens)),
            opcoes,
        };
        (caso, escolha)
    }

    /// O índice que a memória de recompensa manda para a frente. Vetor e escolha são
    /// calculados uma vez por execução, na primeira volta (a tarefa), e reusados depois.
    fn escolha_da_rota(&self, mensagens: &[Mensagem]) -> Option<usize> {
        let rota = self.rota.as_ref()?;
        let indice_de = |modelo: &Option<String>| {
            let m = modelo.as_ref()?;
            (0..self.opcoes.len()).find(|i| chave(&*self.opcoes[*i].cerebro) == *m)
        };
        if let Some(e) = rota.estado.lock().ok()?.escolha.as_ref() {
            return indice_de(&e.modelo);
        }
        let texto = mensagens
            .iter()
            .find_map(|m| match m {
                Mensagem::Usuario { partes } => Some(
                    partes
                        .iter()
                        .filter_map(|p| match p {
                            Parte::Texto { texto } => Some(texto.as_str()),
                            _ => None,
                        })
                        .collect::<Vec<_>>()
                        .join(" "),
                ),
                _ => None,
            })
            .unwrap_or_default();
        let vetor = crate::recompensa::assinatura(&texto);
        let candidatos: Vec<(String, Option<f64>)> = self
            .opcoes
            .iter()
            .map(|o| (chave(&*o.cerebro), o.custo_volta))
            .collect();
        let escolha = rota.memoria.lock().ok()?.escolher(&vetor, &candidatos);
        tracing::debug!(
            modelo = ?escolha.modelo,
            fonte = ?escolha.fonte,
            confianca = escolha.confianca,
            "recompensa: quem responde primeiro"
        );
        let frente = indice_de(&escolha.modelo);
        let mut est = rota.estado.lock().ok()?;
        est.vetor = Some(vetor);
        est.escolha = Some(escolha);
        frente
    }

    fn atual(&self) -> &Arc<dyn Cerebro> {
        &self.opcoes[self
            .ultimo
            .load(Ordering::Relaxed)
            .min(self.opcoes.len() - 1)]
        .cerebro
    }
}

#[async_trait]
impl Cerebro for CerebroRoteado {
    fn provedor(&self) -> &str {
        self.atual().provedor()
    }

    fn modelo(&self) -> &str {
        self.atual().modelo()
    }

    /// Local só se todos forem: quem responde muda de uma volta para a outra.
    fn local(&self) -> bool {
        self.opcoes.iter().all(|o| o.cerebro.local())
    }

    fn aumentar_saida(&self) -> bool {
        self.atual().aumentar_saida()
    }

    fn trocar_modelo(&self) -> bool {
        let mut p = self.preteridos.lock().unwrap_or_else(|e| e.into_inner());
        p.insert(self.ultimo.load(Ordering::Relaxed));
        p.len() < self.opcoes.len()
    }

    async fn pensar(
        &self,
        sistema: &str,
        mensagens: &[Mensagem],
        ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        let ordem = self.ordem(mensagens);
        let mut ultimo_erro = None;
        for (n, i) in ordem.iter().copied().enumerate() {
            let c = &self.opcoes[i].cerebro;
            let k = chave(&**c);
            let ini = Instant::now();
            match c.pensar(sistema, mensagens, ferramentas).await {
                Ok(r) => {
                    let ms = ini.elapsed().as_secs_f64() * 1000.0;
                    anotar(&k, |s| {
                        s.latencia_ms = Some(s.latencia_ms.map_or(ms, |m| m * 0.7 + ms * 0.3));
                        s.fora_ate = None;
                        s.respostas += 1;
                    });
                    self.ultimo.store(i, Ordering::Relaxed);
                    if let Some(rota) = &self.rota {
                        if let Ok(mut est) = rota.estado.lock() {
                            est.usado = Some((k.clone(), self.opcoes[i].custo_volta));
                        }
                    }
                    return Ok(r);
                }
                Err(e) if vale_trocar(&e) => {
                    anotar(&k, |s| {
                        s.fora_ate = Some(Instant::now() + PAUSA_APOS_QUEDA);
                        s.quedas += 1;
                    });
                    if let Some(prox) = ordem.get(n + 1) {
                        tracing::warn!(
                            de = %k,
                            para = %chave(&*self.opcoes[*prox].cerebro),
                            erro = ?e,
                            "modelo caiu; o roteador tenta o próximo"
                        );
                    }
                    ultimo_erro = Some(e);
                }
                Err(e) => return Err(e),
            }
        }
        Err(ultimo_erro.expect("ao menos uma opção"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicU32;
    use zylos_pensar::conversa::MotivoParada;

    struct Falso {
        nome: &'static str,
        cai: bool,
        chamadas: AtomicU32,
    }

    impl Falso {
        fn novo(nome: &'static str, cai: bool) -> Arc<Self> {
            Arc::new(Falso {
                nome,
                cai,
                chamadas: AtomicU32::new(0),
            })
        }
    }

    #[async_trait]
    impl Cerebro for Falso {
        fn provedor(&self) -> &str {
            self.nome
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
            self.chamadas.fetch_add(1, Ordering::SeqCst);
            if self.cai {
                return Err(ErroProvedor::Recusou {
                    status: 503,
                    trecho: "fora".into(),
                    espera_s: None,
                    repetir: None,
                });
            }
            Ok(RespostaConversa {
                partes: vec![Parte::texto(self.nome)],
                chamadas: vec![],
                motivo_parada: MotivoParada::Fim,
                uso: None,
            })
        }
    }

    fn opcao(c: Arc<Falso>, custo: Option<f64>) -> Opcao {
        Opcao {
            cerebro: c,
            custo_volta: custo,
        }
    }

    fn oi() -> Vec<Mensagem> {
        vec![Mensagem::usuario("oi")]
    }

    #[tokio::test]
    async fn queda_vai_para_o_proximo_e_fica_de_lado() {
        let (a, b) = (
            Falso::novo("rot-caido", true),
            Falso::novo("rot-vivo", false),
        );
        let r = CerebroRoteado::novo(
            vec![opcao(a.clone(), None), opcao(b.clone(), None)],
            Politica::Ordem,
        );
        let t = r.pensar("", &oi(), &[]).await.unwrap();
        assert_eq!(t.texto(), "rot-vivo");
        assert_eq!(r.provedor(), "rot-vivo");
        // Outra execução (outro roteador) nem tenta o que caiu.
        let r2 = CerebroRoteado::novo(
            vec![opcao(a.clone(), None), opcao(b.clone(), None)],
            Politica::Ordem,
        );
        r2.pensar("", &oi(), &[]).await.unwrap();
        assert_eq!(a.chamadas.load(Ordering::SeqCst), 1);
        assert_eq!(b.chamadas.load(Ordering::SeqCst), 2);
        assert!(saude_dos_modelos()
            .iter()
            .any(|(k, _, quedas, _, fora)| k == "rot-caido/m" && *quedas == 1 && *fora));
    }

    #[tokio::test]
    async fn custo_e_tarefa_escolhem_o_barato_quando_cabe() {
        let (caro, barato) = (
            Falso::novo("rot-caro", false),
            Falso::novo("rot-barato", false),
        );
        let op = || {
            vec![
                opcao(caro.clone(), Some(0.01)),
                opcao(barato.clone(), Some(0.001)),
            ]
        };
        let r = CerebroRoteado::novo(op(), Politica::Custo);
        assert_eq!(
            r.pensar("", &oi(), &[]).await.unwrap().texto(),
            "rot-barato"
        );
        let r = CerebroRoteado::novo(op(), Politica::Tarefa);
        assert_eq!(
            r.pensar("", &oi(), &[]).await.unwrap().texto(),
            "rot-barato"
        );
        // Volta pesada (resultado de ferramenta para ler): segue a ordem.
        let pesada = vec![
            Mensagem::usuario("leia"),
            Mensagem::ResultadoFerramenta {
                id_chamada: "1".into(),
                partes: vec![Parte::texto("x".repeat(10))],
                erro: false,
            },
        ];
        assert_eq!(
            r.pensar("", &pesada, &[]).await.unwrap().texto(),
            "rot-caro"
        );
    }

    #[test]
    fn politica_de_texto() {
        assert_eq!(Politica::de_texto("latência"), Some(Politica::Latencia));
        assert_eq!(Politica::de_texto(""), Some(Politica::Ordem));
        assert_eq!(Politica::de_texto("sorte"), None);
    }

    #[test]
    fn recompensa_poe_o_barato_na_frente() {
        use crate::recompensa::{assinatura, Fonte, Memoria};
        let (caro, barato) = (
            Falso::novo("rec-caro", false),
            Falso::novo("rec-barato", false),
        );
        let sig = assinatura("oi");
        let mut mem = Memoria::default();
        for _ in 0..10 {
            mem.registrar(sig.clone(), &chave(&*caro), 1.0, Some(0.01));
            mem.registrar(sig.clone(), &chave(&*barato), 1.0, Some(0.001));
        }
        let rota = Arc::new(Rota::nova(Arc::new(Mutex::new(mem)), None));
        let r = CerebroRoteado::novo(
            vec![opcao(caro, Some(0.01)), opcao(barato, Some(0.001))],
            Politica::Recompensa,
        )
        .com_rota(rota.clone());
        assert_eq!(r.ordem(&oi()), vec![1, 0]);
        assert_eq!(rota.escolha().unwrap().fonte, Fonte::Historico);
    }

    #[test]
    fn sombra_roteador_caso_valido() {
        let (a, b) = (
            Falso::novo("sombra-a", false),
            Falso::novo("sombra-b", false),
        );
        let r = CerebroRoteado::novo(vec![opcao(a, None), opcao(b, None)], Politica::Ordem);
        let ordem = r.ordem(&oi());
        assert_eq!(ordem.len(), 2);
        let (caso, escolha) = r.caso_para_sombra(&ordem, &oi());
        assert!(caso.validar().is_ok());
        assert_eq!(caso.ponto, zylos_decisor::Ponto::Roteador);
        assert_eq!(caso.opcoes.len(), 2);
        assert!(caso
            .opcoes
            .iter()
            .any(|o| o.id == "sombra-a/m" && o.descricao.contains("custo desconhecido")));
        assert!(caso
            .opcoes
            .iter()
            .any(|o| o.id == "sombra-b/m" && o.descricao.contains("latência desconhecida")));
        assert_eq!(escolha, "sombra-a/m");
    }

    #[test]
    fn recompensa_sem_historico_segue_a_ordem() {
        use crate::recompensa::{Fonte, Memoria};
        let rota = Arc::new(Rota::nova(Arc::new(Mutex::new(Memoria::default())), None));
        let r = CerebroRoteado::novo(
            vec![
                opcao(Falso::novo("rec-caro2", false), Some(0.01)),
                opcao(Falso::novo("rec-barato2", false), Some(0.001)),
            ],
            Politica::Recompensa,
        )
        .com_rota(rota.clone());
        assert_eq!(r.ordem(&oi()), vec![0, 1]);
        assert_eq!(rota.escolha().unwrap().fonte, Fonte::Exploracao);
    }

    #[tokio::test]
    async fn anotar_fim_registra_uma_vez() {
        use crate::recompensa::Memoria;
        let mem = Arc::new(Mutex::new(Memoria::default()));
        let rota = Arc::new(Rota::nova(mem.clone(), None));
        let r = CerebroRoteado::novo(
            vec![opcao(Falso::novo("rec-uma", false), None)],
            Politica::Recompensa,
        )
        .com_rota(rota.clone());
        r.pensar("", &oi(), &[]).await.unwrap();
        rota.anotar_fim(Some(1.0));
        rota.anotar_fim(Some(1.0));
        assert_eq!(mem.lock().unwrap().len(), 1);

        let mem2 = Arc::new(Mutex::new(Memoria::default()));
        let rota2 = Arc::new(Rota::nova(mem2.clone(), None));
        let r2 = CerebroRoteado::novo(
            vec![opcao(Falso::novo("rec-duas", false), None)],
            Politica::Recompensa,
        )
        .com_rota(rota2.clone());
        r2.pensar("", &oi(), &[]).await.unwrap();
        rota2.anotar_fim(None);
        assert_eq!(mem2.lock().unwrap().len(), 0);
    }
}
