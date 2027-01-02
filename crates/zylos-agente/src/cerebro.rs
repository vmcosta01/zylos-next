//! O "cérebro": quem responde a cada volta. Um trait para os testes poderem usar um roteiro.

use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use zylos_pensar::chaves::Segredo;
use zylos_pensar::conversa::{
    conversar, DefinicaoFerramenta, EscolhaFerramenta, Mensagem, MotivoParada, PedidoConversa,
    RespostaConversa,
};
use zylos_pensar::governo;
use zylos_pensar::linguas::ErroProvedor;
use zylos_pensar::provedores::{Provedor, SuporteFerramentas};
use zylos_pensar::raciocinio::NivelRaciocinio;
use zylos_pensar::rodizio;
use zylos_pensar::BotPronto;

use crate::ferramentas_texto;

/// Uma volta: o histórico entra, a resposta do modelo sai.
#[async_trait]
pub trait Cerebro: Send + Sync {
    /// Nome do provedor (para a tabela de preços).
    fn provedor(&self) -> &str;
    fn modelo(&self) -> &str;
    /// O modelo roda nesta máquina? Padrão `false` (o lado seguro): só quem sabe o
    /// endereço diz que é local. Usado para dado que não pode sair (63.10).
    fn local(&self) -> bool {
        false
    }
    async fn pensar(
        &self,
        sistema: &str,
        mensagens: &[Mensagem],
        ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor>;
    /// Sobe o teto de saída das próximas chamadas até o máximo da ficha. `false` = já está no
    /// máximo ou a ficha não diz.
    fn aumentar_saida(&self) -> bool {
        false
    }
    /// Passa ao próximo modelo da reserva. `false` = não há outro.
    fn trocar_modelo(&self) -> bool {
        false
    }
}

/// Recebe provedor, modelo e o limite de contexto que uma recusa revelou.
pub type AoAprenderJanela = Arc<dyn Fn(&str, &str, u32) + Send + Sync>;

/// Política de repetição para erros passageiros (429, 5xx, rede).
///
/// F34.10: quando o provedor diz até quando esperar (`retry-after` ou cabeçalho de reset da
/// cota), a espera é essa, e não o dobro da anterior. Se passar de `espera_maxima`, o erro sobe
/// na hora (e o [`CerebroComReserva`] tenta o modelo reserva) em vez de prender o turno. Cota
/// esgotada sem hora de volta não é repetida: repetir só gastaria pedidos recusados.
#[derive(Debug, Clone, Copy)]
pub struct Repeticao {
    pub tentativas: u32,
    pub espera_inicial: Duration,
    pub espera_maxima: Duration,
}

impl Default for Repeticao {
    fn default() -> Self {
        Repeticao {
            tentativas: 3,
            espera_inicial: Duration::from_millis(500),
            espera_maxima: Duration::from_secs(120),
        }
    }
}

tokio::task_local! {
    /// Para onde vão os avisos de espera do provedor durante um `pensar` (o laço do agente
    /// liga isto e transforma cada aviso em [`crate::tipos::EventoAgente::EsperandoProvedor`]).
    pub static AVISOS_ESPERA: tokio::sync::mpsc::UnboundedSender<AvisoEspera>;
    /// Quantas vezes o laço do agente já esperou por esta chamada (34.10); `None` quando ele não
    /// espera por provedor fora do ar.
    pub static ESPERAS_DO_LACO: Option<u32>;
    /// 104.10: última volta de quem chegou ao limite de passos; o modelo só escreve.
    pub static SO_RESPONDER: ();
    /// Ligado pelo [`CerebroComReserva`] enquanto ainda há outro modelo para tentar.
    static HA_RESERVA: ();
}

/// Quem tem reserva, ou um laço que avisa e espera (34.10), fica no máximo isto na fila de um
/// provedor que está recusando pedidos de todo mundo. É o recuo da primeira recusa: um tropeço
/// isolado não troca o modelo.
const FILA_CURTA: Duration = Duration::from_secs(1);

/// Um aviso de espera: quanto, até que horas e por quê.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvisoEspera {
    pub segundos: u64,
    pub ate: String,
    pub motivo: String,
    /// Só em `motivo = "sem_saldo"` (F43.13): "HH:MM" local de quando o saldo acabou.
    pub desde: Option<String>,
}

type ParModelo = (String, String);

/// O que este processo aprendeu sobre provedores e modelos (memória do processo, um dono só).
#[derive(Default)]
pub struct Capacidades {
    /// Provedores que disseram "cota esgotada" e até quando. O conselho (F34.11) consulta
    /// antes de sentar um bot: assento cujo provedor está sem cota fica de fora em vez de
    /// gastar um pedido recusado.
    sem_cota: std::sync::Mutex<std::collections::HashMap<String, std::time::SystemTime>>,
    /// (endereço, modelo) que recusaram o nível de raciocínio com 400: dali em diante o pedido
    /// sai sem ele.
    sem_raciocinio: std::sync::Mutex<std::collections::HashSet<ParModelo>>,
    /// (endereço, modelo) e se a devolução do raciocínio foi aceita: true = aceitou, false = recusou.
    devolucao: std::sync::Mutex<std::collections::HashMap<ParModelo, bool>>,
    /// (endereço, modelo) que recusaram o modo rápido: dali em diante sai sem ele.
    sem_rapido: std::sync::Mutex<std::collections::HashSet<ParModelo>>,
    /// (endereço, modelo) que recusaram imagem: dali em diante vai um aviso no lugar dela.
    sem_visao: std::sync::Mutex<std::collections::HashSet<ParModelo>>,
    /// Sondagens de `suporta_ferramentas = "auto"`: a sondagem custa uma chamada e o modelo
    /// não muda de capacidade.
    sondagens: std::sync::Mutex<std::collections::HashMap<ParModelo, Sondagem>>,
    /// Provedores que recusaram por falta de saldo e desde quando (F43.13). A próxima
    /// resposta boa do mesmo provedor limpa.
    sem_saldo: std::sync::Mutex<std::collections::HashMap<String, std::time::SystemTime>>,
}

/// As capacidades aprendidas neste processo.
pub fn capacidades() -> &'static Capacidades {
    static S: std::sync::OnceLock<Capacidades> = std::sync::OnceLock::new();
    S.get_or_init(Default::default)
}

fn trava<T>(m: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn par(endereco: &str, modelo: &str) -> ParModelo {
    (endereco.to_string(), modelo.to_string())
}

impl Capacidades {
    /// Anota que `provedor` está sem cota até `ate`.
    pub fn marcar_sem_cota(&self, provedor: &str, ate: std::time::SystemTime) {
        trava(&self.sem_cota).insert(provedor.to_string(), ate);
    }

    /// Até quando `provedor` está sem cota, se ainda estiver.
    pub fn sem_cota_ate(&self, provedor: &str) -> Option<std::time::SystemTime> {
        let mut m = trava(&self.sem_cota);
        match m.get(provedor).copied() {
            Some(t) if t > std::time::SystemTime::now() => Some(t),
            Some(_) => {
                m.remove(provedor);
                None
            }
            None => None,
        }
    }

    /// Anota que `provedor` está sem saldo; devolve desde quando (o primeiro aviso vale).
    pub fn marcar_sem_saldo(
        &self,
        provedor: &str,
        agora: std::time::SystemTime,
    ) -> std::time::SystemTime {
        *trava(&self.sem_saldo)
            .entry(provedor.to_string())
            .or_insert(agora)
    }

    pub fn limpar_sem_saldo(&self, provedor: &str) {
        trava(&self.sem_saldo).remove(provedor);
    }

    pub fn sem_saldo_desde(&self, provedor: &str) -> Option<std::time::SystemTime> {
        trava(&self.sem_saldo).get(provedor).copied()
    }

    fn aceita_raciocinio(&self, endereco: &str, modelo: &str) -> bool {
        !trava(&self.sem_raciocinio).contains(&par(endereco, modelo))
    }

    fn recusou_raciocinio(&self, endereco: &str, modelo: &str) {
        trava(&self.sem_raciocinio).insert(par(endereco, modelo));
    }

    fn devolucao(&self, endereco: &str, modelo: &str) -> Option<bool> {
        trava(&self.devolucao).get(&par(endereco, modelo)).copied()
    }

    fn guardar_devolucao(&self, endereco: &str, modelo: &str, aceitou: bool) {
        trava(&self.devolucao).insert(par(endereco, modelo), aceitou);
    }

    fn aceita_imagem(&self, endereco: &str, modelo: &str) -> bool {
        !trava(&self.sem_visao).contains(&par(endereco, modelo))
    }

    fn recusou_imagem(&self, endereco: &str, modelo: &str) {
        trava(&self.sem_visao).insert(par(endereco, modelo));
    }

    fn aceita_rapido(&self, endereco: &str, modelo: &str) -> bool {
        !trava(&self.sem_rapido).contains(&par(endereco, modelo))
    }

    fn recusou_rapido(&self, endereco: &str, modelo: &str) {
        trava(&self.sem_rapido).insert(par(endereco, modelo));
    }

    /// O que já se sabe sobre (endereço, modelo): `Some(true)` = nativo, `Some(false)` = por
    /// texto.
    pub fn sondagem(&self, endereco: &str, modelo: &str) -> Option<bool> {
        trava(&self.sondagens)
            .get(&par(endereco, modelo))
            .filter(|s| s.vale(Instant::now()))
            .map(|s| s.nativo)
    }

    /// As sondagens deste processo que ainda valem: (endereço, modelo, nativo?).
    pub fn sondagens_feitas(&self) -> Vec<(String, String, bool)> {
        let agora = Instant::now();
        let mut v: Vec<_> = trava(&self.sondagens)
            .iter()
            .filter(|(_, s)| s.vale(agora))
            .map(|((e, mo), s)| (e.clone(), mo.clone(), s.nativo))
            .collect();
        v.sort();
        v
    }

    fn guardar_sondagem(&self, endereco: &str, modelo: &str, nativo: bool) {
        let s = Sondagem {
            nativo,
            vence: None,
        };
        trava(&self.sondagens).insert(par(endereco, modelo), s);
    }

    /// O modelo respondeu em texto nas tentativas da sondagem: vale por texto só por um tempo.
    fn guardar_por_texto_provisorio(&self, endereco: &str, modelo: &str, agora: Instant) {
        let s = Sondagem {
            nativo: false,
            vence: agora.checked_add(VALIDADE_POR_TEXTO),
        };
        trava(&self.sondagens).insert(par(endereco, modelo), s);
    }
}

/// O resultado guardado de uma sondagem de ferramentas.
#[derive(Debug, Clone, Copy)]
struct Sondagem {
    nativo: bool,
    /// `None` = vale até o processo acabar (chamou uma ferramenta, ou o provedor recusou).
    vence: Option<Instant>,
}

impl Sondagem {
    fn vale(&self, agora: Instant) -> bool {
        self.vence.is_none_or(|v| agora < v)
    }
}

/// O que uma tentativa de sondagem mostrou.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Achado {
    /// Chamou uma ferramenta.
    Chamou,
    /// Cortada no limite de tokens, sem chamada.
    Cortada,
    /// O provedor recusou o pedido por causa das ferramentas.
    Recusou,
    /// Respondeu sem chamar.
    EmTexto,
}

/// Responder em texto não prova que o provedor não aceita ferramentas: o modelo pode só não ter
/// chamado. Depois deste tempo a sondagem é refeita.
const VALIDADE_POR_TEXTO: Duration = Duration::from_secs(10 * 60);

/// Quantas vezes a sondagem insiste quando o modelo responde em texto.
const TENTATIVAS_SONDAGEM: u32 = 3;

/// Teto de saída da sondagem de ferramentas. Modelos que raciocinam gastam os primeiros tokens
/// pensando; com 64 a resposta era cortada antes da chamada e o modelo caía no modo por texto.
const MAX_TOKENS_SONDAGEM: u32 = 1024;

fn avisar_espera(espera: Duration, motivo: &str) {
    let a = AvisoEspera {
        segundos: espera.as_secs().max(1),
        ate: zylos_pensar::espera::quando_volta(espera, chrono::Local::now()),
        motivo: motivo.to_string(),
        desde: None,
    };
    enviar_aviso(a);
}

fn enviar_aviso(a: AvisoEspera) {
    // Sem ninguém ouvindo (fora de uma execução) o aviso não tem para onde ir: ignorar é certo.
    let _ = AVISOS_ESPERA.try_with(|tx| tx.send(a));
}

/// Cartão "esperando saldo desde HH:MM" (F43.13).
fn avisar_sem_saldo(desde: std::time::SystemTime) {
    enviar_aviso(AvisoEspera {
        segundos: 0,
        ate: String::new(),
        motivo: "sem_saldo".into(),
        desde: Some(
            chrono::DateTime::<chrono::Local>::from(desde)
                .format("%H:%M")
                .to_string(),
        ),
    });
}

/// O que fazer com um erro na tentativa `tentativa` (já feitas), com a espera do backoff.
/// `None` = desistir e devolver o erro.
pub fn proxima_espera(
    r: &Repeticao,
    e: &ErroProvedor,
    tentativa: u32,
    backoff: Duration,
) -> Option<(Duration, &'static str)> {
    use zylos_pensar::espera::{classificar, TipoRecusa};
    if tentativa >= r.tentativas {
        return None;
    }
    // x-should-retry: o provedor pode dizer na sua cara se vale repetir.
    let repetir = match e {
        ErroProvedor::Recusou { repetir, .. } => *repetir,
        _ => None,
    };
    if repetir == Some(false) {
        return None;
    }
    let (dita, tipo) = match e {
        ErroProvedor::Recusou {
            status,
            trecho,
            espera_s,
            ..
        } => (
            espera_s.map(Duration::from_secs),
            classificar(*status, trecho),
        ),
        ErroProvedor::Rede { .. } => (None, TipoRecusa::Outra),
        _ => return None,
    };
    let motivo = match (e, tipo) {
        (ErroProvedor::Rede { .. }, _) => "rede",
        (_, TipoRecusa::Sobrecarga) => "sobrecarga",
        (_, TipoRecusa::CotaEsgotada) => "cota_esgotada",
        (_, TipoRecusa::LimiteDeTaxa) => "limite_de_taxa",
        (_, TipoRecusa::Outra) if passageiro(e) => "sobrecarga",
        // A classificação não achava passageiro, mas o cabeçalho pediu de novo.
        (_, TipoRecusa::Outra) if repetir == Some(true) => "provedor_pediu",
        _ => return None,
    };
    if tipo == TipoRecusa::CotaEsgotada && dita.is_none() {
        return None;
    }
    let espera = dita.map_or(backoff, |d| d.max(backoff.min(Duration::from_secs(1))));
    (espera <= r.espera_maxima).then_some((espera, motivo))
}

/// Recusa por limite de taxa ou cota (F56.9): `Some(espera pedida pelo provedor)`.
fn limite_da_chave(e: &ErroProvedor) -> Option<Option<Duration>> {
    use zylos_pensar::espera::{classificar, TipoRecusa};
    let ErroProvedor::Recusou {
        status,
        trecho,
        espera_s,
        ..
    } = e
    else {
        return None;
    };
    matches!(
        classificar(*status, trecho),
        TipoRecusa::LimiteDeTaxa | TipoRecusa::CotaEsgotada
    )
    .then(|| espera_s.map(Duration::from_secs))
}

/// Desfecho do pedido para o governo por provedor: `Ok` = certo; recusa de
/// taxa/cota/sobrecarga = cota; rede, tempo esgotado ou 5xx = transitória; o resto, outro.
fn desfecho_governo(resposta: &Result<RespostaConversa, ErroProvedor>) -> governo::Desfecho {
    use zylos_pensar::espera::{classificar, TipoRecusa};
    match resposta {
        Ok(_) => governo::Desfecho::Certo,
        Err(ErroProvedor::Recusou { status, trecho, .. }) => match classificar(*status, trecho) {
            TipoRecusa::LimiteDeTaxa | TipoRecusa::Sobrecarga | TipoRecusa::CotaEsgotada => {
                governo::Desfecho::Cota
            }
            TipoRecusa::Outra if *status >= 500 => governo::Desfecho::Transitoria,
            TipoRecusa::Outra => governo::Desfecho::Outro,
        },
        Err(ErroProvedor::Rede { .. } | ErroProvedor::TempoEsgotado { .. }) => {
            governo::Desfecho::Transitoria
        }
        Err(_) => governo::Desfecho::Outro,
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
    /// A principal primeiro, depois as reservas (F56.9).
    chaves: Vec<Segredo>,
    /// [`rodizio::impressao`] de cada chave, na mesma ordem.
    impressoes: Vec<u64>,
    tempo_limite: Duration,
    max_tokens: Option<u32>,
    teto_maior: std::sync::atomic::AtomicBool,
    ao_aprender_janela: Option<AoAprenderJanela>,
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

/// 400 que fala do campo de raciocínio (`reasoning_effort`, `thinking`, `output_config`…).
fn recusa_por_raciocinio(e: &ErroProvedor) -> bool {
    match e {
        ErroProvedor::Recusou { status, trecho, .. } if *status == 400 || *status == 422 => {
            let t = trecho.to_lowercase();
            ["reasoning", "thinking", "effort", "output_config", "budget"]
                .iter()
                .any(|k| t.contains(k))
        }
        _ => false,
    }
}

fn tem_imagem(mensagens: &[Mensagem]) -> bool {
    use zylos_pensar::conversa::Parte;
    mensagens.iter().any(|m| {
        let (Mensagem::Usuario { partes }
        | Mensagem::Assistente { partes, .. }
        | Mensagem::ResultadoFerramenta { partes, .. }) = m;
        partes.iter().any(|p| matches!(p, Parte::Imagem { .. }))
    })
}

/// 400 que fala do campo do modo rápido (`speed`, `service_tier`).
fn recusa_por_rapido(e: &ErroProvedor) -> bool {
    match e {
        ErroProvedor::Recusou { status, trecho, .. } if *status == 400 || *status == 422 => {
            let t = trecho.to_lowercase();
            ["speed", "service_tier", "fast mode", "priority"]
                .iter()
                .any(|k| t.contains(k))
        }
        _ => false,
    }
}

/// A recusa do provedor diz que o modelo não aceita ferramentas (Ollama: "does not support
/// tools"; vLLM sem `--enable-auto-tool-choice`; llama.cpp sem `--jinja`).
fn recusa_por_ferramentas(e: &ErroProvedor) -> bool {
    match e {
        ErroProvedor::Recusou { status, trecho, .. }
            if matches!(*status, 400 | 404 | 422 | 500 | 501) =>
        {
            let t = trecho.to_ascii_lowercase();
            t.contains("tool") || t.contains("function")
        }
        _ => false,
    }
}

/// O modelo sem visão que recebia só `[imagem]` inventava o que havia nela.
const IMAGEM_NAO_VISTA: &str = "[imagem que você não consegue ver. Diga isso à pessoa e não \
descreva o que não viu]";

/// O provedor recusou o pedido por causa de uma imagem.
fn recusa_por_imagem(e: &ErroProvedor) -> bool {
    match e {
        ErroProvedor::Recusou { status, trecho, .. }
            if matches!(*status, 400 | 404 | 415 | 422) =>
        {
            let t = trecho.to_ascii_lowercase();
            ["image", "vision", "multimodal"]
                .iter()
                .any(|k| t.contains(k))
        }
        _ => false,
    }
}

/// Imagens viram [`IMAGEM_NAO_VISTA`] (para modelo sem visão).
fn sem_imagens(mensagens: &[Mensagem]) -> Vec<Mensagem> {
    use zylos_pensar::conversa::Parte;
    let tirar = |ps: &[Parte]| -> Vec<Parte> {
        ps.iter()
            .map(|p| match p {
                Parte::Imagem { .. } => Parte::texto(IMAGEM_NAO_VISTA),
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
        let chaves: Vec<Segredo> = std::iter::once(bot.chave.clone())
            .chain(bot.chaves_extra.iter().cloned())
            .collect();
        CerebroProvedor {
            cliente,
            provedor: bot.provedor.clone(),
            modelo: bot.modelo.clone(),
            chaves: chaves.clone(),
            impressoes: chaves.iter().map(rodizio::impressao).collect(),
            tempo_limite: bot.tempo_limite,
            max_tokens: None,
            teto_maior: Default::default(),
            ao_aprender_janela: None,
            temperatura: bot.provedor.temperatura,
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
                match capacidades().sondagem(&self.provedor.endereco, &self.modelo) {
                    Some(true) => "nativo",
                    Some(false) => "texto",
                    None => "auto",
                }
            }
        }
    }

    /// A chave da vez (F56.9). Com uma chave só, sempre ela. Com reservas, a primeira que não
    /// está em espera; todas em espera = nenhum pedido sai: a pessoa vê o cartão de espera e o
    /// provedor fica marcado sem cota até a primeira voltar (sem cascata de pedidos recusados).
    fn escolher_chave(&self) -> Result<usize, ErroProvedor> {
        if self.chaves.len() == 1 {
            return Ok(0);
        }
        let agora = std::time::SystemTime::now();
        let volta = match rodizio::global().escolher(&self.impressoes, agora) {
            Ok(i) => return Ok(i),
            Err(volta) => volta,
        };
        let espera = volta.duration_since(agora).unwrap_or_default();
        avisar_espera(espera, "chaves_esgotadas");
        capacidades().marcar_sem_cota(&self.provedor.nome, volta);
        Err(ErroProvedor::Recusou {
            status: 429,
            trecho: format!(
                "todas as {} chaves de {} estão em espera",
                self.chaves.len(),
                self.provedor.nome
            ),
            espera_s: Some(espera.as_secs().max(1)),
            repetir: None,
        })
    }

    /// F61.7: com limite por minuto na ficha, espera a vez do provedor antes de mandar
    /// (aviso "ritmo" no cartão de espera). Tokens estimados: ~4 caracteres por token da
    /// entrada, mais a saída pedida.
    async fn esperar_o_ritmo(
        &self,
        sistema: &str,
        mensagens: &[Mensagem],
        max_tokens: Option<u32>,
    ) {
        let limites = self.provedor.limites();
        if limites.vazio() {
            return;
        }
        let caracteres = sistema.len()
            + mensagens
                .iter()
                .map(|m| serde_json::to_string(m).map_or(0, |t| t.len()))
                .sum::<usize>();
        let tokens = u32::try_from(caracteres / 4)
            .unwrap_or(u32::MAX)
            .saturating_add(max_tokens.or(self.max_tokens).unwrap_or(0));
        let espera = zylos_pensar::ritmo::global().reservar(
            &self.provedor.nome,
            limites,
            tokens,
            std::time::Instant::now(),
        );
        if !espera.is_zero() {
            avisar_espera(espera, "ritmo");
            tracing::info!(provedor = %self.provedor.nome, espera_s = espera.as_secs(), "esperando o ritmo do provedor");
            tokio::time::sleep(espera).await;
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
        let cap = capacidades();
        let (endereco, modelo) = (self.provedor.endereco.as_str(), self.modelo.as_str());
        let mut raciocinio = self
            .raciocinio
            .filter(|_| cap.aceita_raciocinio(endereco, modelo));
        let mut rapido = self.rapido && cap.aceita_rapido(endereco, modelo);
        let mut devolver = self.provedor.devolve_raciocinio == Some(true)
            && cap.devolucao(endereco, modelo) != Some(false)
            && zylos_pensar::conversa::tem_raciocinio_a_devolver(
                mensagens,
                &self.provedor.nome,
                modelo,
            );
        let mut devolucao_recusada = false;
        let mut mensagens = std::borrow::Cow::Borrowed(mensagens);
        let mut chaves_no_limite = 0;
        loop {
            let indice = self.escolher_chave()?;
            self.esperar_o_ritmo(sistema, &mensagens, max_tokens).await;
            let pedido = PedidoConversa {
                provedor: &self.provedor,
                modelo: &self.modelo,
                chave: &self.chaves[indice],
                sistema,
                mensagens: &mensagens,
                ferramentas,
                escolha: escolha.clone(),
                max_tokens,
                temperatura: self.temperatura,
                tempo_limite: self.tempo_limite,
                raciocinio,
                rapido,
                devolver_raciocinio: devolver,
            };
            let ha_reserva = HA_RESERVA.try_with(|()| ()).is_ok();
            let esperas = ESPERAS_DO_LACO.try_with(|n| *n).ok().flatten();
            let limite = (ha_reserva || esperas.is_some()).then_some(FILA_CURTA);
            // Quem já esperou, aqui ou no laço, só disputa a vaga.
            let ja_esperou = tentativa > 0 || esperas.is_some_and(|n| n > 0);
            let vaga = governo::Governo::global()
                .entrar_ou_desistir(&self.provedor.nome, ja_esperou, limite)
                .await
                .map_err(|falta| ErroProvedor::Recusou {
                    status: 503,
                    trecho: format!(
                        "{} está recusando pedidos; não esperei a vez na fila",
                        self.provedor.nome
                    ),
                    espera_s: ha_reserva.then(|| falta.as_secs().max(1)),
                    // Sem reserva, quem espera é o laço.
                    repetir: ha_reserva.then_some(false),
                })?;
            let resposta = conversar(&self.cliente, pedido).await;
            drop(vaga);
            // Com chaves reservas, o limite é da chave (rodízio) e não do provedor.
            let so_da_chave = self.chaves.len() > 1
                && resposta.as_ref().err().and_then(limite_da_chave).is_some();
            if !so_da_chave {
                governo::Governo::global().anotar(
                    &self.provedor.nome,
                    desfecho_governo(&resposta),
                    std::time::Instant::now(),
                    governo::sorteio(),
                );
            }
            // Com reservas, a chave que bateu no limite espera e a próxima entra na hora. Uma
            // volta só: com espera pedida curta, a primeira já está livre quando a última recusa,
            // e as voltas não teriam fim (273). Daí em diante quem espera é o laço.
            if let Err(e) = &resposta {
                if let Some(pedida) = limite_da_chave(e).filter(|_| self.chaves.len() > 1) {
                    let agora = std::time::SystemTime::now();
                    rodizio::global().marcar_limite(self.impressoes[indice], pedida, agora);
                    chaves_no_limite += 1;
                    if chaves_no_limite > self.chaves.len() {
                        return resposta;
                    }
                    tracing::info!(
                        provedor = %self.provedor.nome,
                        chave = indice + 1,
                        "a chave bateu no limite; passando à próxima"
                    );
                    continue;
                }
            }
            match resposta {
                Ok(r) => {
                    cap.limpar_sem_saldo(&self.provedor.nome);
                    if devolver {
                        cap.guardar_devolucao(endereco, modelo, true);
                    }
                    if devolucao_recusada {
                        cap.guardar_devolucao(endereco, modelo, false);
                    }
                    if self.chaves.len() > 1 {
                        rodizio::global().marcar_ok(self.impressoes[indice]);
                    }
                    return Ok(r);
                }
                // Modelo sem visão: lembra e refaz com um aviso no lugar da imagem.
                Err(e)
                    if self.provedor.suporta_visao != Some(true)
                        && recusa_por_imagem(&e)
                        && tem_imagem(&mensagens) =>
                {
                    tracing::warn!(modelo = %self.modelo, "o modelo recusou a imagem; seguindo sem ela");
                    cap.recusou_imagem(endereco, modelo);
                    mensagens = std::borrow::Cow::Owned(sem_imagens(&mensagens));
                }
                // Devolução do raciocínio recusada: refaz o mesmo pedido sem ela, sem contar tentativa.
                Err(e)
                    if devolver
                        && (recusa_por_raciocinio(&e)
                            || (cap.devolucao(endereco, modelo).is_none()
                                && matches!(&e, ErroProvedor::Recusou { status,.. } if *status == 400 || *status == 422))) =>
                {
                    tracing::warn!(modelo = %self.modelo, "o provedor recusou a devolução do raciocínio; seguindo sem ela");
                    devolver = false;
                    devolucao_recusada = true;
                }
                // Modelo ou conta sem modo rápido: lembra e segue no normal.
                Err(e) if rapido && recusa_por_rapido(&e) => {
                    tracing::warn!(modelo = %self.modelo, "o provedor recusou o modo rápido; seguindo sem ele");
                    cap.recusou_rapido(endereco, modelo);
                    rapido = false;
                }
                // Modelo que não aceita nível de raciocínio: lembra e tenta de novo sem ele.
                Err(e) if raciocinio.is_some() && recusa_por_raciocinio(&e) => {
                    tracing::warn!(
                        modelo = %self.modelo,
                        "o modelo recusou o nível de raciocínio; seguindo sem ele"
                    );
                    cap.recusou_raciocinio(endereco, modelo);
                    raciocinio = None;
                }
                Err(e) => {
                    if let ErroProvedor::Recusou {
                        status,
                        trecho,
                        espera_s,
                        ..
                    } = &e
                    {
                        if zylos_pensar::espera::classificar(*status, trecho)
                            == zylos_pensar::espera::TipoRecusa::CotaEsgotada
                        {
                            // Sem hora de volta, uma hora de castigo: melhor que martelar.
                            let s = espera_s.unwrap_or(3600);
                            cap.marcar_sem_cota(
                                &self.provedor.nome,
                                std::time::SystemTime::now() + Duration::from_secs(s),
                            );
                        }
                        if zylos_pensar::espera::sem_saldo(*status, trecho) {
                            let agora = std::time::SystemTime::now();
                            avisar_sem_saldo(cap.marcar_sem_saldo(&self.provedor.nome, agora));
                        }
                    }
                    // O laço que já esperou por este excesso de pedidos espera de novo, cada vez
                    // mais: repetir aqui multiplicaria os pedidos recusados (253).
                    let repetir_aqui =
                        esperas.is_none_or(|n| n == 0) || limite_da_chave(&e).is_none();
                    let Some((agora, motivo)) = repetir_aqui
                        .then(|| proxima_espera(&self.repeticao, &e, tentativa, espera))
                        .flatten()
                    else {
                        use zylos_pensar::falhas::{classificar, ClasseFalha};
                        return Err(match classificar(&e) {
                            ClasseFalha::ModeloDesconhecido => self.com_sugestao(e).await,
                            ClasseFalha::ContextoCheio => {
                                self.aprender_janela(&e);
                                e
                            }
                            _ => e,
                        });
                    };
                    tentativa += 1;
                    tracing::warn!(
                        tentativa,
                        motivo,
                        segundos = agora.as_secs_f64(),
                        "provedor recusou; esperando para tentar de novo"
                    );
                    // Espera curta não vira cartão: só a que a pessoa notaria.
                    if agora >= Duration::from_secs(5) {
                        avisar_espera(agora, motivo);
                    }
                    tokio::time::sleep(agora).await;
                    espera = espera.saturating_mul(2);
                }
            }
        }
    }

    /// Sondagem barata de `"auto"`: uma ferramenta de eco e um pedido para chamá-la. Chamou =
    /// nativo; recusou por causa das ferramentas = por texto; respondeu em texto em todas as
    /// tentativas = por texto, por um tempo. Outros erros (rede, chave) sobem e nada fica
    /// guardado.
    async fn sondar(&self) -> Result<bool, ErroProvedor> {
        if let Some(b) = capacidades().sondagem(&self.provedor.endereco, &self.modelo) {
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
        let (endereco, modelo) = (&self.provedor.endereco, &self.modelo);
        let mut achado = Achado::EmTexto;
        for _ in 0..TENTATIVAS_SONDAGEM {
            achado = match self
                .chamar(
                    "",
                    &msgs,
                    &eco,
                    EscolhaFerramenta::Auto,
                    Some(MAX_TOKENS_SONDAGEM),
                )
                .await
            {
                // Qualquer chamada nativa prova o suporte, mesmo que o modelo escolha outra
                // ferramenta.
                Ok(r) if !r.chamadas.is_empty() => Achado::Chamou,
                Ok(r) if r.motivo_parada == zylos_pensar::conversa::MotivoParada::LimiteTokens => {
                    Achado::Cortada
                }
                Ok(_) => Achado::EmTexto,
                Err(e) if recusa_por_ferramentas(&e) => Achado::Recusou,
                Err(e) => return Err(e),
            };
            if achado != Achado::EmTexto {
                break;
            }
        }
        tracing::info!(
            provedor = %self.provedor.nome,
            modelo = %self.modelo,
            ?achado,
            "sondagem de chamada de ferramentas"
        );
        match achado {
            Achado::Chamou => capacidades().guardar_sondagem(endereco, modelo, true),
            Achado::Recusou => capacidades().guardar_sondagem(endereco, modelo, false),
            Achado::EmTexto => {
                capacidades().guardar_por_texto_provisorio(endereco, modelo, Instant::now());
            }
            // Não prova nada (o modelo pode ter gastado tudo raciocinando): usa o nativo nesta
            // execução e sonda de novo na próxima.
            Achado::Cortada => {}
        }
        Ok(matches!(achado, Achado::Chamou | Achado::Cortada))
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
            .chamar(&sis, &msgs, &[], EscolhaFerramenta::Auto, self.teto_saida())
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
                    .chamar(&sis, &msgs, &[], EscolhaFerramenta::Auto, self.teto_saida())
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

    pub fn com_ao_aprender_janela(mut self, f: AoAprenderJanela) -> Self {
        self.ao_aprender_janela = Some(f);
        self
    }

    /// O teto de saída das próximas chamadas: o máximo da ficha quando já subiu, senão o
    /// valor inicial.
    fn teto_saida(&self) -> Option<u32> {
        if self.teto_maior.load(std::sync::atomic::Ordering::Relaxed) {
            return self.provedor.max_saida;
        }
        self.max_tokens
    }

    /// Avisa o limite de contexto que a recusa disse, para ele ir para a ficha.
    fn aprender_janela(&self, e: &ErroProvedor) {
        let (Some(avisar), ErroProvedor::Recusou { trecho, .. }) = (&self.ao_aprender_janela, e)
        else {
            return;
        };
        if let Some(limite) = zylos_pensar::falhas::limite_de_contexto(trecho) {
            avisar(&self.provedor.nome, &self.modelo, limite);
        }
    }

    /// Junta à recusa os nomes parecidos da lista do provedor, se ele a der em 10 s.
    async fn com_sugestao(&self, mut e: ErroProvedor) -> ErroProvedor {
        let lista = zylos_pensar::linguas::listar_modelos(
            &self.cliente,
            &self.provedor,
            &self.chaves[0],
            Duration::from_secs(10),
        )
        .await
        .unwrap_or_default();
        let parecidos = zylos_pensar::falhas::nomes_parecidos(&self.modelo, &lista);
        if let ErroProvedor::Recusou { trecho, .. } = &mut e {
            if !parecidos.is_empty() {
                trecho.push_str(&format!(
                    " Nomes parecidos neste provedor: {}.",
                    parecidos.join(", ")
                ));
            }
        }
        e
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

    fn local(&self) -> bool {
        zylos_egress::processo::endereco_local(&self.provedor.endereco)
    }

    fn modelo(&self) -> &str {
        &self.modelo
    }

    fn aumentar_saida(&self) -> bool {
        let Some(maximo) = self.provedor.max_saida else {
            return false;
        };
        // Sem teto pedido, só a Anthropic tem um padrão nosso; nos outros, dizer o máximo ajuda.
        let padrao = match self.provedor.lingua {
            zylos_pensar::provedores::Lingua::AnthropicMessages => {
                zylos_pensar::linguas::MAX_TOKENS_ANTHROPIC
            }
            _ => 0,
        };
        if maximo <= self.teto_saida().unwrap_or(padrao) {
            return false;
        }
        self.teto_maior
            .store(true, std::sync::atomic::Ordering::Relaxed);
        true
    }

    async fn pensar(
        &self,
        sistema: &str,
        mensagens: &[Mensagem],
        ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        // F39.95: conteúdo que este provedor e modelo já recusaram não vai de novo à rede.
        let diario = crate::diario_recusas::global();
        if let Some(r) = diario.and_then(|d| {
            d.ja_recusado(
                mensagens,
                &self.provedor.endereco,
                &self.modelo,
                chrono::Utc::now().timestamp(),
            )
        }) {
            tracing::info!(registro = %r.id, "conteúdo já recusado pelo provedor; não reenviado");
            return Ok(crate::diario_recusas::resposta_bloqueada(&r));
        }
        let resposta = self.pensar_na_rede(sistema, mensagens, ferramentas).await;
        if let (Some(d), Ok(r)) = (diario, &resposta) {
            if r.motivo_parada == MotivoParada::Recusa {
                d.registrar(mensagens, &self.provedor.endereco, &self.modelo);
            }
        }
        resposta
    }
}

impl CerebroProvedor {
    async fn pensar_na_rede(
        &self,
        sistema: &str,
        mensagens: &[Mensagem],
        ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        let enxerga = self
            .provedor
            .suporta_visao
            .unwrap_or_else(|| capacidades().aceita_imagem(&self.provedor.endereco, &self.modelo));
        if !enxerga {
            let limpas = self.descrever_imagens(mensagens).await;
            return self.pensar_com(sistema, &limpas, ferramentas).await;
        }
        let resposta = self.pensar_com(sistema, mensagens, ferramentas).await;
        // Sem `suporta_visao` no cadastro, só a recusa conta que o modelo não lê imagens.
        match &resposta {
            Err(e)
                if recusa_por_imagem(e) && crate::imagens_pedido::contar_imagens(mensagens) > 0 =>
            {
                tracing::warn!(modelo = %self.modelo, erro = ?e, "o provedor recusou a imagem; seguindo sem ela");
                let limpas = self.descrever_imagens(mensagens).await;
                self.pensar_com(sistema, &limpas, ferramentas).await
            }
            _ => resposta,
        }
    }

    /// As mensagens para um modelo sem visão: com legenda, se houver quem legende.
    async fn descrever_imagens(&self, mensagens: &[Mensagem]) -> Vec<Mensagem> {
        match &self.legendas {
            Some(l) => l.aplicar(mensagens).await,
            None => sem_imagens(mensagens),
        }
    }

    async fn pensar_com(
        &self,
        sistema: &str,
        mensagens: &[Mensagem],
        ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        if ferramentas.is_empty() {
            return self
                .chamar(
                    sistema,
                    mensagens,
                    &[],
                    EscolhaFerramenta::Auto,
                    self.teto_saida(),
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
        // As ferramentas vão junto mesmo assim: há provedor que recusa um histórico com
        // chamadas sem a lista delas.
        if SO_RESPONDER.try_with(|()| ()).is_ok() {
            return self
                .chamar(
                    sistema,
                    mensagens,
                    ferramentas,
                    EscolhaFerramenta::Nenhuma,
                    self.teto_saida(),
                )
                .await;
        }
        match self
            .chamar(
                sistema,
                mensagens,
                ferramentas,
                EscolhaFerramenta::Auto,
                self.teto_saida(),
            )
            .await
        {
            // Sondou "nativo", mas o provedor recusou por causa das ferramentas: corrige o que
            // ficou guardado e segue por texto.
            Err(e) if self.suporte == SuporteFerramentas::Auto && recusa_por_ferramentas(&e) => {
                capacidades().guardar_sondagem(&self.provedor.endereco, &self.modelo, false);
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

    /// Local só se todos forem: a troca para a reserva acontece depois da checagem.
    fn local(&self) -> bool {
        self.cerebros.iter().all(|c| c.local())
    }

    fn modelo(&self) -> &str {
        self.agora().modelo()
    }

    fn aumentar_saida(&self) -> bool {
        self.agora().aumentar_saida()
    }

    fn trocar_modelo(&self) -> bool {
        use std::sync::atomic::Ordering;
        let i = self.atual.load(Ordering::Relaxed);
        if i + 1 >= self.cerebros.len() {
            return false;
        }
        self.atual.store(i + 1, Ordering::Relaxed);
        self.trocas.fetch_add(1, Ordering::Relaxed);
        true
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
            let pensar = c.pensar(sistema, mensagens, ferramentas);
            let resposta = if i + 1 < self.cerebros.len() {
                HA_RESERVA.scope((), pensar).await
            } else {
                pensar.await
            };
            match resposta {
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

    #[test]
    fn por_texto_por_acaso_vence_e_a_recusa_nao() {
        let c = capacidades();
        let end = "http://vence.teste/v1";
        let antes = Instant::now()
            .checked_sub(VALIDADE_POR_TEXTO)
            .expect("relógio com mais de 10 minutos");
        c.guardar_por_texto_provisorio(end, "novo", Instant::now());
        assert_eq!(c.sondagem(end, "novo"), Some(false));
        c.guardar_por_texto_provisorio(end, "velho", antes);
        assert_eq!(c.sondagem(end, "velho"), None, "sonda de novo");
        assert!(!c.sondagens_feitas().iter().any(|(_, m, _)| m == "velho"));
        c.guardar_sondagem(end, "velho", false);
        assert_eq!(c.sondagem(end, "velho"), Some(false));
    }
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
                    espera_s: None,
                    repetir: None,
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

    fn recusa(status: u16, trecho: &str, espera_s: Option<u64>) -> ErroProvedor {
        recusa_com(status, trecho, espera_s, None)
    }

    /// Igual a [`recusa`], com o `x-should-retry` do provedor.
    fn recusa_com(
        status: u16,
        trecho: &str,
        espera_s: Option<u64>,
        repetir: Option<bool>,
    ) -> ErroProvedor {
        ErroProvedor::Recusou {
            status,
            trecho: trecho.into(),
            espera_s,
            repetir,
        }
    }

    /// 529 com `x-should-retry: false` manda parar, mesmo com cara de sobrecarga.
    #[test]
    fn provedor_diz_para_parar() {
        let r = Repeticao::default();
        let b = Duration::from_millis(500);
        assert_eq!(
            proxima_espera(&r, &recusa_com(529, "overloaded", None, Some(false)), 0, b),
            None
        );
    }

    /// 400 que não parecia passageiro, mas o cabeçalho pediu de novo.
    #[test]
    fn provedor_pede_para_repetir() {
        let r = Repeticao::default();
        let b = Duration::from_millis(500);
        assert_eq!(
            proxima_espera(&r, &recusa_com(400, "x", None, Some(true)), 0, b),
            Some((b, "provedor_pediu"))
        );
    }

    #[test]
    fn proxima_espera_segue_o_provedor() {
        let r = Repeticao::default();
        let b = Duration::from_millis(500);
        // 529 sem cabeçalho: backoff normal.
        assert_eq!(
            proxima_espera(&r, &recusa(529, "overloaded", None), 0, b),
            Some((b, "sobrecarga"))
        );
        // O provedor disse 30 s: espera 30 s.
        assert_eq!(
            proxima_espera(&r, &recusa(429, "x", Some(30)), 0, b),
            Some((Duration::from_secs(30), "limite_de_taxa"))
        );
        // Cota esgotada sem hora: não repete. Com hora curta: espera até ela.
        assert_eq!(
            proxima_espera(&r, &recusa(429, "insufficient_quota", None), 0, b),
            None
        );
        assert_eq!(
            proxima_espera(&r, &recusa(402, "", Some(60)), 0, b),
            Some((Duration::from_secs(60), "cota_esgotada"))
        );
        // Longe demais ou tentativas esgotadas: sobe o erro.
        assert_eq!(
            proxima_espera(&r, &recusa(429, "x", Some(3600)), 0, b),
            None
        );
        assert_eq!(proxima_espera(&r, &recusa(429, "x", None), 3, b), None);
        // Pedido ruim nunca repete.
        assert_eq!(proxima_espera(&r, &recusa(400, "x", None), 0, b), None);
    }

    #[tokio::test]
    async fn aviso_de_espera_chega_pelo_canal() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        AVISOS_ESPERA
            .scope(tx, async {
                avisar_espera(Duration::from_secs(90), "cota_esgotada")
            })
            .await;
        let a = rx.recv().await.unwrap();
        assert_eq!(a.segundos, 90);
        assert_eq!(a.motivo, "cota_esgotada");
        assert!(a.ate.contains(':'));
        // Fora de um pensar, o aviso não tem para onde ir e não quebra nada.
        avisar_espera(Duration::from_secs(1), "rede");
    }

    #[test]
    fn sem_saldo_guarda_o_primeiro_desde_e_limpa() {
        let cap = Capacidades::default();
        let antes = std::time::SystemTime::now() - Duration::from_secs(60);
        assert_eq!(cap.marcar_sem_saldo("p", antes), antes);
        assert_eq!(
            cap.marcar_sem_saldo("p", std::time::SystemTime::now()),
            antes
        );
        assert_eq!(cap.sem_saldo_desde("p"), Some(antes));
        cap.limpar_sem_saldo("p");
        assert_eq!(cap.sem_saldo_desde("p"), None);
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

    /// 252: um envelope que não repassa a troca deixa o bot sem reserva numa resposta vazia.
    #[tokio::test]
    async fn todo_envelope_repassa_a_troca_de_modelo() {
        use crate::cache_pedidos::{CachePedidos, CerebroComCache};
        use crate::roteador::{CerebroRoteado, Opcao, Politica};
        let par = || -> Arc<dyn Cerebro> {
            Arc::new(CerebroComReserva::novo(vec![f("a", None), f("b", None)]))
        };
        let pasta = tempfile::tempdir().unwrap();
        let cache = Arc::new(CachePedidos::em_memoria().unwrap());
        let opcao = |nome| Opcao {
            cerebro: f(nome, None),
            custo_volta: None,
        };
        let envelopes: Vec<Arc<dyn Cerebro>> = vec![
            Arc::new(crate::comando_rapido::CerebroRapido::novo(par())),
            Arc::new(CerebroComCache::novo(par(), cache, "t")),
            Arc::new(crate::rastro_pedidos::CerebroGravado::novo(
                par(),
                pasta.path().join("r.jsonl"),
                "t",
            )),
            Arc::new(CerebroRoteado::novo(
                vec![opcao("a"), opcao("b")],
                Politica::Ordem,
            )),
        ];
        for c in envelopes {
            assert_eq!(c.pensar("", &[], &[]).await.unwrap().texto(), "a");
            assert!(c.trocar_modelo());
            assert_eq!(c.pensar("", &[], &[]).await.unwrap().texto(), "b");
            assert!(!c.trocar_modelo(), "acabaram os modelos");
        }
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
