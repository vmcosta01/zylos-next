//! O "cérebro": quem responde a cada volta. Um trait para os testes poderem usar um roteiro.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use zylos_pensar::chaves::Segredo;
use zylos_pensar::conversa::{
    conversar, DefinicaoFerramenta, EscolhaFerramenta, Mensagem, PedidoConversa, RespostaConversa,
};
use zylos_pensar::linguas::ErroProvedor;
use zylos_pensar::provedores::{Provedor, SuporteFerramentas};
use zylos_pensar::raciocinio::NivelRaciocinio;
use zylos_pensar::BotPronto;

use crate::ferramentas_texto;

/// Uma volta: o histórico entra, a resposta do modelo sai.
#[async_trait]
pub trait Cerebro: Send + Sync {
    /// Nome do provedor (para a tabela de preços).
    fn provedor(&self) -> &str;
    fn modelo(&self) -> &str;
    async fn pensar(
        &self,
        sistema: &str,
        mensagens: &[Mensagem],
        ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor>;
}

/// Política de repetição para erros passageiros (429, 5xx, rede).
#[derive(Debug, Clone, Copy)]
pub struct Repeticao {
    pub tentativas: u32,
    pub espera_inicial: Duration,
}

impl Default for Repeticao {
    fn default() -> Self {
        Repeticao {
            tentativas: 3,
            espera_inicial: Duration::from_millis(500),
        }
    }
}

/// Erro que vale tentar de novo.
pub fn passageiro(e: &ErroProvedor) -> bool {
    match e {
        ErroProvedor::Recusou { status, .. } => *status == 429 || *status >= 500,
        ErroProvedor::Rede { .. } => true,
        ErroProvedor::TempoEsgotado { .. } | ErroProvedor::RespostaEstranha { .. } => false,
    }
}

/// Cérebro de verdade: fala com o provedor do bot.
pub struct CerebroProvedor {
    cliente: reqwest::Client,
    provedor: Provedor,
    modelo: String,
    chave: Segredo,
    tempo_limite: Duration,
    max_tokens: Option<u32>,
    temperatura: Option<f32>,
    repeticao: Repeticao,
    /// Do `bot.toml` (vence) ou da ficha do provedor.
    suporte: SuporteFerramentas,
    /// Nível de raciocínio (F37.24); `None` = padrão do provedor.
    raciocinio: Option<NivelRaciocinio>,
    /// Modo rápido/prioridade (F37.25).
    rapido: bool,
    /// Legendador automático de imagens para provedores sem visão (F39.91).
    legendas: Option<Arc<crate::legendas::Legendas>>,
}

/// Pares (endereço, modelo) que recusaram o nível de raciocínio com 400: dali em diante o
/// pedido sai sem ele.
fn sem_raciocinio() -> &'static std::sync::Mutex<std::collections::HashSet<(String, String)>> {
    static S: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<(String, String)>>> =
        std::sync::OnceLock::new();
    S.get_or_init(Default::default)
}

/// 400 que fala do campo de raciocínio (`reasoning_effort`, `thinking`, `output_config`…).
fn recusa_por_raciocinio(e: &ErroProvedor) -> bool {
    match e {
        ErroProvedor::Recusou { status, trecho } if *status == 400 || *status == 422 => {
            let t = trecho.to_lowercase();
            ["reasoning", "thinking", "effort", "output_config", "budget"]
                .iter()
                .any(|k| t.contains(k))
        }
        _ => false,
    }
}

/// Pares (endereço, modelo) que recusaram o modo rápido: dali em diante sai sem ele.
fn sem_rapido() -> &'static std::sync::Mutex<std::collections::HashSet<(String, String)>> {
    static S: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<(String, String)>>> =
        std::sync::OnceLock::new();
    S.get_or_init(Default::default)
}

/// 400 que fala do campo do modo rápido (`speed`, `service_tier`).
fn recusa_por_rapido(e: &ErroProvedor) -> bool {
    match e {
        ErroProvedor::Recusou { status, trecho } if *status == 400 || *status == 422 => {
            let t = trecho.to_lowercase();
            ["speed", "service_tier", "fast mode", "priority"]
                .iter()
                .any(|k| t.contains(k))
        }
        _ => false,
    }
}

/// Resultado das sondagens de `suporta_ferramentas = "auto"`, por (endereço, modelo). Vive o
/// tempo do processo: a sondagem custa uma chamada e o modelo não muda de capacidade.
fn sondagens() -> &'static std::sync::Mutex<std::collections::HashMap<(String, String), bool>> {
    static S: std::sync::OnceLock<
        std::sync::Mutex<std::collections::HashMap<(String, String), bool>>,
    > = std::sync::OnceLock::new();
    S.get_or_init(Default::default)
}

/// O que já se sabe sobre (endereço, modelo): `Some(true)` = nativo, `Some(false)` = por texto.
pub fn sondagem_guardada(endereco: &str, modelo: &str) -> Option<bool> {
    sondagens()
        .lock()
        .ok()?
        .get(&(endereco.to_string(), modelo.to_string()))
        .copied()
}

/// Todas as sondagens feitas neste processo: (endereço, modelo, nativo?).
pub fn sondagens_feitas() -> Vec<(String, String, bool)> {
    sondagens()
        .lock()
        .map(|m| {
            let mut v: Vec<_> = m
                .iter()
                .map(|((e, mo), b)| (e.clone(), mo.clone(), *b))
                .collect();
            v.sort();
            v
        })
        .unwrap_or_default()
}

fn guardar_sondagem(endereco: &str, modelo: &str, nativo: bool) {
    if let Ok(mut m) = sondagens().lock() {
        m.insert((endereco.to_string(), modelo.to_string()), nativo);
    }
}

/// A recusa do provedor diz que o modelo não aceita ferramentas (Ollama: "does not support
/// tools"; vLLM sem `--enable-auto-tool-choice`; llama.cpp sem `--jinja`).
fn recusa_por_ferramentas(e: &ErroProvedor) -> bool {
    match e {
        ErroProvedor::Recusou { status, trecho }
            if matches!(*status, 400 | 404 | 422 | 500 | 501) =>
        {
            let t = trecho.to_ascii_lowercase();
            t.contains("tool") || t.contains("function")
        }
        _ => false,
    }
}

/// Imagens viram a palavra `[imagem]` (para modelo sem visão).
fn sem_imagens(mensagens: &[Mensagem]) -> Vec<Mensagem> {
    use zylos_pensar::conversa::Parte;
    let tirar = |ps: &[Parte]| -> Vec<Parte> {
        ps.iter()
            .map(|p| match p {
                Parte::Imagem { .. } => Parte::texto("[imagem]"),
                outra => outra.clone(),
            })
            .collect()
    };
    mensagens
        .iter()
        .map(|m| match m {
            Mensagem::Usuario { partes } => Mensagem::Usuario {
                partes: tirar(partes),
            },
            Mensagem::Assistente { partes, chamadas } => Mensagem::Assistente {
                partes: tirar(partes),
                chamadas: chamadas.clone(),
            },
            Mensagem::ResultadoFerramenta {
                id_chamada,
                partes,
                erro,
            } => Mensagem::ResultadoFerramenta {
                id_chamada: id_chamada.clone(),
                partes: tirar(partes),
                erro: *erro,
            },
        })
        .collect()
}

fn somar_uso(
    a: Option<zylos_pensar::conversa::UsoConversa>,
    b: Option<zylos_pensar::conversa::UsoConversa>,
) -> Option<zylos_pensar::conversa::UsoConversa> {
    match (a, b) {
        (None, x) | (x, None) => x,
        (Some(a), Some(b)) => Some(zylos_pensar::conversa::UsoConversa {
            entrada: a.entrada + b.entrada,
            saida: a.saida + b.saida,
            cache_lido: a.cache_lido + b.cache_lido,
            cache_escrito: a.cache_escrito + b.cache_escrito,
            rapido: a.rapido || b.rapido,
        }),
    }
}

impl CerebroProvedor {
    pub fn novo(cliente: reqwest::Client, bot: &BotPronto) -> Self {
        CerebroProvedor {
            cliente,
            provedor: bot.provedor.clone(),
            modelo: bot.modelo.clone(),
            chave: bot.chave.clone(),
            tempo_limite: bot.tempo_limite,
            max_tokens: None,
            temperatura: None,
            repeticao: Repeticao::default(),
            suporte: bot
                .bot
                .agente
                .suporta_ferramentas
                .unwrap_or(bot.provedor.suporta_ferramentas),
            raciocinio: None,
            rapido: false,
            legendas: None,
        }
    }

    /// Pede o modo rápido/prioridade (F37.25), onde o provedor oferece.
    pub fn com_rapido(mut self, r: bool) -> Self {
        self.rapido = r;
        self
    }

    /// Configura legendas automáticas para imagens quando o provedor não tem visão (F39.91).
    pub fn com_legendas(mut self, l: Option<Arc<crate::legendas::Legendas>>) -> Self {
        self.legendas = l;
        self
    }

    /// Pede ao modelo este nível de raciocínio (F37.24).
    pub fn com_raciocinio(mut self, n: Option<NivelRaciocinio>) -> Self {
        self.raciocinio = n;
        self
    }

    /// Força o modo de ferramentas (vence o do bot e o da ficha).
    pub fn com_suporte_ferramentas(mut self, s: SuporteFerramentas) -> Self {
        self.suporte = s;
        self
    }

    /// Como as ferramentas vão para o modelo agora: `"nativo"`, `"texto"` ou `"auto"` (ainda
    /// não sondado).
    pub fn modo_ferramentas(&self) -> &'static str {
        match self.suporte {
            SuporteFerramentas::Sim => "nativo",
            SuporteFerramentas::Nao => "texto",
            SuporteFerramentas::Auto => {
                match sondagem_guardada(&self.provedor.endereco, &self.modelo) {
                    Some(true) => "nativo",
                    Some(false) => "texto",
                    None => "auto",
                }
            }
        }
    }

    /// Uma chamada, com as repetições para erro passageiro.
    async fn chamar(
        &self,
        sistema: &str,
        mensagens: &[Mensagem],
        ferramentas: &[DefinicaoFerramenta],
        escolha: EscolhaFerramenta,
        max_tokens: Option<u32>,
    ) -> Result<RespostaConversa, ErroProvedor> {
        let mut espera = self.repeticao.espera_inicial;
        let mut tentativa = 0;
        let chave_sem = (self.provedor.endereco.clone(), self.modelo.clone());
        let mut raciocinio = self
            .raciocinio
            .filter(|_| !sem_raciocinio().lock().unwrap().contains(&chave_sem));
        let mut rapido = self.rapido && !sem_rapido().lock().unwrap().contains(&chave_sem);
        loop {
            let pedido = PedidoConversa {
                provedor: &self.provedor,
                modelo: &self.modelo,
                chave: &self.chave,
                sistema,
                mensagens,
                ferramentas,
                escolha: escolha.clone(),
                max_tokens,
                temperatura: self.temperatura,
                tempo_limite: self.tempo_limite,
                raciocinio,
                rapido,
            };
            match conversar(&self.cliente, pedido).await {
                Ok(r) => return Ok(r),
                // Modelo ou conta sem modo rápido: lembra e segue no normal.
                Err(e) if rapido && recusa_por_rapido(&e) => {
                    tracing::warn!(modelo = %self.modelo, "o provedor recusou o modo rápido; seguindo sem ele");
                    sem_rapido().lock().unwrap().insert(chave_sem.clone());
                    rapido = false;
                }
                // Modelo que não aceita nível de raciocínio: lembra e tenta de novo sem ele.
                Err(e) if raciocinio.is_some() && recusa_por_raciocinio(&e) => {
                    tracing::warn!(
                        modelo = %self.modelo,
                        "o modelo recusou o nível de raciocínio; seguindo sem ele"
                    );
                    sem_raciocinio().lock().unwrap().insert(chave_sem.clone());
                    raciocinio = None;
                }
                Err(e) if passageiro(&e) && tentativa < self.repeticao.tentativas => {
                    tentativa += 1;
                    tracing::warn!(
                        tentativa,
                        "provedor falhou de forma passageira; tentando de novo"
                    );
                    tokio::time::sleep(espera).await;
                    espera = espera.saturating_mul(2);
                }
                Err(e) => return Err(e),
            }
        }
    }

    /// Sondagem barata de `"auto"`: uma ferramenta de eco e um pedido para chamá-la. Chamou =
    /// nativo; respondeu em texto ou recusou por causa das ferramentas = por texto. Outros erros
    /// (rede, chave) sobem e nada fica guardado.
    async fn sondar(&self) -> Result<bool, ErroProvedor> {
        if let Some(b) = sondagem_guardada(&self.provedor.endereco, &self.modelo) {
            return Ok(b);
        }
        let eco = [DefinicaoFerramenta {
            nome: "eco".into(),
            descricao: "Devolve o texto recebido.".into(),
            esquema: serde_json::json!({
                "type": "object",
                "properties": {"texto": {"type": "string"}},
                "required": ["texto"]
            }),
        }];
        let msgs = [Mensagem::usuario(
            "Chame a ferramenta eco com texto \"ok\". Não escreva mais nada.",
        )];
        let nativo = match self
            .chamar("", &msgs, &eco, EscolhaFerramenta::Auto, Some(64))
            .await
        {
            // Qualquer chamada nativa prova o suporte, mesmo que o modelo escolha outra
            // ferramenta: só a ausência de chamada (ou a recusa) manda para o modo texto.
            Ok(r) => !r.chamadas.is_empty(),
            Err(e) if recusa_por_ferramentas(&e) => false,
            Err(e) => return Err(e),
        };
        tracing::info!(
            provedor = %self.provedor.nome,
            modelo = %self.modelo,
            nativo,
            "sondagem de chamada de ferramentas"
        );
        guardar_sondagem(&self.provedor.endereco, &self.modelo, nativo);
        Ok(nativo)
    }

    /// Uma volta no modo por texto, com UMA nova tentativa explicando o erro quando o bloco de
    /// ferramenta vem quebrado.
    async fn pensar_por_texto(
        &self,
        sistema: &str,
        mensagens: &[Mensagem],
        ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        let sis = ferramentas_texto::sistema(sistema, ferramentas);
        let mut msgs = ferramentas_texto::mensagens(mensagens);
        ferramentas_texto::lembrar_formato(mensagens, &mut msgs, ferramentas);
        let ja = ferramentas_texto::chamadas_no_historico(mensagens);
        let primeira = self
            .chamar(&sis, &msgs, &[], EscolhaFerramenta::Auto, self.max_tokens)
            .await?;
        let uso1 = primeira.uso;
        let bruto = primeira.texto();
        match ferramentas_texto::extrair(primeira, ferramentas, ja) {
            Ok(r) => Ok(r),
            Err(erro) => {
                tracing::warn!(%erro, "bloco de ferramenta quebrado; pedindo conserto ao modelo");
                msgs.push(Mensagem::Assistente {
                    partes: vec![zylos_pensar::conversa::Parte::texto(bruto)],
                    chamadas: vec![],
                });
                msgs.push(Mensagem::usuario(ferramentas_texto::pedido_de_conserto(
                    &erro,
                )));
                let segunda = self
                    .chamar(&sis, &msgs, &[], EscolhaFerramenta::Auto, self.max_tokens)
                    .await?;
                let uso2 = segunda.uso;
                let mut r = ferramentas_texto::extrair(segunda, ferramentas, ja).map_err(|e| {
                    ErroProvedor::RespostaEstranha {
                        motivo: format!(
                            "o modelo não montou um bloco de ferramenta válido nem na segunda tentativa: {e}"
                        ),
                    }
                })?;
                r.uso = somar_uso(uso1, uso2);
                Ok(r)
            }
        }
    }

    pub fn com_repeticao(mut self, r: Repeticao) -> Self {
        self.repeticao = r;
        self
    }

    pub fn com_max_tokens(mut self, n: u32) -> Self {
        self.max_tokens = Some(n);
        self
    }

    pub fn em_arc(self) -> Arc<dyn Cerebro> {
        Arc::new(self)
    }
}

#[async_trait]
impl Cerebro for CerebroProvedor {
    fn provedor(&self) -> &str {
        &self.provedor.nome
    }

    fn modelo(&self) -> &str {
        &self.modelo
    }

    async fn pensar(
        &self,
        sistema: &str,
        mensagens: &[Mensagem],
        ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        let limpas;
        let mensagens = if self.provedor.suporta_visao == Some(false) {
            if let Some(ref l) = self.legendas {
                limpas = l.aplicar(mensagens).await;
                &limpas[..]
            } else {
                limpas = sem_imagens(mensagens);
                &limpas[..]
            }
        } else {
            mensagens
        };
        if ferramentas.is_empty() {
            return self
                .chamar(
                    sistema,
                    mensagens,
                    &[],
                    EscolhaFerramenta::Auto,
                    self.max_tokens,
                )
                .await;
        }
        let nativo = match self.suporte {
            SuporteFerramentas::Sim => true,
            SuporteFerramentas::Nao => false,
            SuporteFerramentas::Auto => self.sondar().await?,
        };
        if !nativo {
            return self.pensar_por_texto(sistema, mensagens, ferramentas).await;
        }
        match self
            .chamar(
                sistema,
                mensagens,
                ferramentas,
                EscolhaFerramenta::Auto,
                self.max_tokens,
            )
            .await
        {
            // Sondou "nativo", mas o provedor recusou por causa das ferramentas: corrige o que
            // ficou guardado e segue por texto.
            Err(e) if self.suporte == SuporteFerramentas::Auto && recusa_por_ferramentas(&e) => {
                guardar_sondagem(&self.provedor.endereco, &self.modelo, false);
                self.pensar_por_texto(sistema, mensagens, ferramentas).await
            }
            r => r,
        }
    }
}

/// Vale trocar de modelo? Só não troca quando o pedido em si está errado (400, 413, 422):
/// outro provedor recusaria igual. Fora do ar, sem cota, chave recusada, modelo inexistente,
/// tempo esgotado e resposta estranha trocam.
pub fn vale_trocar(e: &ErroProvedor) -> bool {
    !matches!(e, ErroProvedor::Recusou { status, .. } if matches!(*status, 400 | 413 | 422))
}

/// O principal e as reservas de `[modelos] reserva`, em ordem. Quando um cai, o próximo
/// responde a mesma volta e continua respondendo as seguintes (não volta ao que caiu na
/// mesma execução). `provedor()` e `modelo()` dizem quem respondeu por último, para o
/// preço e o rastro saírem certos.
pub struct CerebroComReserva {
    cerebros: Vec<Arc<dyn Cerebro>>,
    atual: std::sync::atomic::AtomicUsize,
    trocas: std::sync::atomic::AtomicU32,
}

impl CerebroComReserva {
    /// `cerebros[0]` é o principal. Precisa de pelo menos um.
    pub fn novo(cerebros: Vec<Arc<dyn Cerebro>>) -> Self {
        assert!(!cerebros.is_empty(), "CerebroComReserva sem cérebro");
        CerebroComReserva {
            cerebros,
            atual: Default::default(),
            trocas: Default::default(),
        }
    }

    /// Um só cérebro dispensa o envelope.
    pub fn ou_unico(mut cerebros: Vec<Arc<dyn Cerebro>>) -> Arc<dyn Cerebro> {
        if cerebros.len() == 1 {
            cerebros.remove(0)
        } else {
            Arc::new(Self::novo(cerebros))
        }
    }

    /// Quantas vezes trocou de modelo.
    pub fn trocas(&self) -> u32 {
        self.trocas.load(std::sync::atomic::Ordering::Relaxed)
    }

    fn agora(&self) -> &Arc<dyn Cerebro> {
        let i = self.atual.load(std::sync::atomic::Ordering::Relaxed);
        &self.cerebros[i.min(self.cerebros.len() - 1)]
    }
}

#[async_trait]
impl Cerebro for CerebroComReserva {
    fn provedor(&self) -> &str {
        self.agora().provedor()
    }

    fn modelo(&self) -> &str {
        self.agora().modelo()
    }

    async fn pensar(
        &self,
        sistema: &str,
        mensagens: &[Mensagem],
        ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        use std::sync::atomic::Ordering;
        let mut i = self.atual.load(Ordering::Relaxed);
        loop {
            let c = &self.cerebros[i];
            match c.pensar(sistema, mensagens, ferramentas).await {
                Ok(r) => return Ok(r),
                Err(e) if vale_trocar(&e) && i + 1 < self.cerebros.len() => {
                    tracing::warn!(
                        de = %format!("{}/{}", c.provedor(), c.modelo()),
                        para = %format!("{}/{}", self.cerebros[i + 1].provedor(), self.cerebros[i + 1].modelo()),
                        erro = ?e,
                        "modelo caiu; usando a reserva"
                    );
                    i += 1;
                    self.atual.store(i, Ordering::Relaxed);
                    self.trocas.fetch_add(1, Ordering::Relaxed);
                }
                Err(e) => return Err(e),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zylos_pensar::conversa::{MotivoParada, Parte};

    struct Falso {
        nome: &'static str,
        erro: Option<u16>,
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
            match self.erro {
                Some(status) => Err(ErroProvedor::Recusou {
                    status,
                    trecho: "x".into(),
                }),
                None => Ok(RespostaConversa {
                    partes: vec![Parte::texto(self.nome)],
                    chamadas: vec![],
                    motivo_parada: MotivoParada::Fim,
                    uso: None,
                }),
            }
        }
    }

    fn f(nome: &'static str, erro: Option<u16>) -> Arc<dyn Cerebro> {
        Arc::new(Falso { nome, erro })
    }

    #[tokio::test]
    async fn cai_para_a_reserva_e_fica_nela() {
        let c = CerebroComReserva::novo(vec![f("a", Some(503)), f("b", Some(401)), f("c", None)]);
        let r = c.pensar("", &[], &[]).await.unwrap();
        assert_eq!(r.texto(), "c");
        assert_eq!(c.provedor(), "c");
        assert_eq!(c.trocas(), 2);
        c.pensar("", &[], &[]).await.unwrap();
        assert_eq!(c.trocas(), 2, "não volta ao que caiu");
    }

    #[tokio::test]
    async fn pedido_ruim_nao_troca() {
        let c = CerebroComReserva::novo(vec![f("a", Some(400)), f("b", None)]);
        assert!(c.pensar("", &[], &[]).await.is_err());
        assert_eq!(c.provedor(), "a");
        let c = CerebroComReserva::novo(vec![f("a", Some(503)), f("b", Some(503))]);
        assert!(
            c.pensar("", &[], &[]).await.is_err(),
            "acabaram as reservas"
        );
    }
}
