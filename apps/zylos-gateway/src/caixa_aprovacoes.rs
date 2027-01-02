//! Liga as pausas do agente à caixa de aprovações do cockpit (`/api/v1/approvals`).
//!
//! Quando uma execução para em `aguardando_aprovacao`, a [`Ponte`] cria um pedido no
//! `zylos-approval`, e ele aparece na Inbox e no painel HITL como qualquer outro. Quem
//! decide lá destrava a execução; quem decide pela execução (`/execucoes/:id/decidir`)
//! fecha o pedido na caixa. Regra "sempre permitir" do mesmo bot e ferramenta aprova sozinha.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use dashmap::DashMap;
use serde_json::json;
use tokio::sync::mpsc;
use zylos_agente::Execucao;
use zylos_approval::{ApprovalDecision, ApprovalStore, CreateApprovalRequest};
use zylos_contrato::aprovacoes::Risco;
use zylos_egress::tela;
use zylos_ferramentas::Efeito;
use zylos_live_comm::approval::{
    aprovacao_criada, aprovacao_decidida, AprovacaoDecidida, TOPICO_CRIADA, TOPICO_DECIDIDA,
};
use zylos_live_comm::{EventBus, ZylosEvent};
use zylos_pensar::conversa::ChamadaFerramenta;

/// Avisa as telas abertas (pelo `/events`) do que muda na caixa. Sem barramento, não faz nada.
///
/// Só quem administra a instalação, sempre do tenant local, assina o `/events`, que não separa
/// tenants. Por isso o pedido de outro tenant não vira aviso: quem o receberia não pode vê-lo.
#[derive(Clone, Default)]
pub struct Avisos(Option<EventBus>);

impl Avisos {
    pub fn novo(bus: EventBus) -> Self {
        Self(Some(bus))
    }

    /// Publica `evento` sobre um pedido de `tenant` (`None` é o local, como no banco).
    pub async fn publicar(&self, tenant: Option<&str>, topico: &str, evento: ZylosEvent) {
        if tenant.is_some_and(|t| t != zylos_agente::TENANT_LOCAL) {
            return;
        }
        if let Some(bus) = &self.0 {
            if let Err(e) = bus.publish(topico, evento, 1).await {
                tracing::warn!(erro = %e, topico, "o aviso da aprovação não saiu");
            }
        }
    }

    /// Um pedido novo espera uma pessoa.
    pub async fn criado(&self, store: &ApprovalStore, id: &str) {
        if self.0.is_none() {
            return;
        }
        match store.get(id).await {
            // Decidido enquanto era aberto: o aviso da decisão já saiu.
            Ok(p) if p.status != "pending" => {}
            Ok(p) => {
                self.publicar(p.tenant.as_deref(), TOPICO_CRIADA, aprovacao_criada(&p))
                    .await
            }
            Err(e) => tracing::warn!(erro = %e, pedido = id, "o aviso do pedido novo não saiu"),
        }
    }

    /// O pedido foi aprovado, negado ou venceu.
    pub async fn decidido(&self, tenant: Option<&str>, d: &AprovacaoDecidida) {
        self.publicar(tenant, TOPICO_DECIDIDA, aprovacao_decidida(d))
            .await;
    }
}

/// O nome da decisão no aviso.
pub fn status_da_decisao(d: ApprovalDecision) -> &'static str {
    match d {
        ApprovalDecision::Refuse => "refused",
        _ => "approved",
    }
}

/// Uma decisão tomada na caixa que precisa chegar à execução.
#[derive(Debug, Clone, PartialEq)]
pub struct DecisaoDaCaixa {
    pub execucao_id: String,
    pub aprovar: bool,
    pub motivo: Option<String>,
    /// O prazo venceu com `[aprovacao] ao_expirar = "parar"`: a execução é cancelada.
    pub parar: bool,
    /// O prazo decidiu, e não uma pessoa: não vira desfecho do decisor (77.3).
    pub automatica: bool,
}

/// Decisão (aprovar, motivo) que chegou enquanto o pedido era aberto.
type DecisaoCedo = (bool, Option<String>);

/// O que aconteceu ao abrir o pedido.
#[derive(Debug, Clone, PartialEq)]
pub enum Aberto {
    /// Ficou na caixa esperando alguém.
    Pendente(String),
    /// Uma regra "sempre permitir" já aprovou.
    AprovadoPorRegra(String),
}

pub struct Ponte {
    pub store: Arc<ApprovalStore>,
    pub avisos: Avisos,
    /// pedido na caixa → execução
    pedidos: DashMap<String, String>,
    /// execução → pedido na caixa
    por_execucao: DashMap<String, String>,
    tx: mpsc::UnboundedSender<DecisaoDaCaixa>,
    rx: Mutex<Option<mpsc::UnboundedReceiver<DecisaoDaCaixa>>>,
    /// pedido → o que fazer quando o prazo vencer (F15.6)
    ao_expirar: DashMap<String, zylos_pensar::bots::AoExpirar>,
    /// Pedidos avulsos (sem execução), como os do servidor MCP (F27.3): pedido → quem espera.
    avulsos: DashMap<String, tokio::sync::oneshot::Sender<DecisaoAvulsa>>,
    /// Execuções com o pedido sendo aberto agora → decisão que chegou nesse meio tempo.
    /// O pedido já aparece na caixa antes de ser ligado à execução; sem isto, decidir pela
    /// execução nessa janela deixava o pedido aberto para sempre.
    em_curso: Mutex<std::collections::HashMap<String, Option<DecisaoCedo>>>,
    /// pedido na caixa → chave de liberação de sessão que uma aprovação criaria.
    liberacoes_por_pedido: DashMap<String, ChaveSessao>,
    /// Liberações "aprovar nesta execução" (F34.15a): chave → quando vence. Só em memória:
    /// reiniciar apaga.
    liberacoes_sessao: Mutex<std::collections::HashMap<ChaveSessao, Instant>>,
    cartoes_tx: mpsc::UnboundedSender<CartaoDaCaixa>,
    cartoes_rx: Mutex<Option<mpsc::UnboundedReceiver<CartaoDaCaixa>>>,
}

/// Chave de uma liberação "aprovar nesta execução" (F34.15a). A sessão é a conversa
/// da execução, ou o id da execução quando não há conversa. Vale só para o mesmo
/// tenant, dono, bot, ferramenta e categoria.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct ChaveSessao {
    tenant: String,
    sessao: String,
    dono: String,
    bot: String,
    ferramenta: String,
    categoria: String,
}

/// Quanto dura uma liberação de sessão e quantas cabem na memória.
const VALIDADE_LIBERACAO: Duration = Duration::from_secs(8 * 60 * 60);
const MAX_LIBERACOES: usize = 1000;

/// O nome de ferramenta dos pedidos que são cartões de projeto (F31 31.5).
pub const FERRAMENTA_CARTAO: &str = "projeto.cartao";

/// Um cartão de projeto respondido na caixa, que precisa chegar ao projeto.
#[derive(Debug, Clone, PartialEq)]
pub struct CartaoDaCaixa {
    pub tenant: String,
    pub dono: String,
    pub projeto: String,
    pub cartao: u64,
    /// `Some(i)`: a opção escolhida; `None`: o cartão foi retirado (negado na caixa).
    pub opcao: Option<usize>,
    pub por: Option<String>,
}

/// De que cartão é este pedido (os argumentos que [`Ponte::abrir_cartao`] grava).
pub fn cartao_do_pedido(p: &zylos_approval::ApprovalRequest) -> Option<(String, String, u64)> {
    if p.tool_name != FERRAMENTA_CARTAO {
        return None;
    }
    let v: serde_json::Value = serde_json::from_str(&p.arguments_json).ok()?;
    Some((
        v["projeto"].as_str()?.to_string(),
        v["dono"].as_str().unwrap_or_default().to_string(),
        v["cartao"].as_u64()?,
    ))
}

/// A decisão de um pedido avulso.
#[derive(Debug, Clone, PartialEq)]
pub struct DecisaoAvulsa {
    pub aprovar: bool,
    pub motivo: Option<String>,
}

/// Categoria do `zylos-approval` para um efeito de ferramenta.
pub fn categoria(efeito: Efeito) -> &'static str {
    match efeito {
        Efeito::Leitura => "read_sensitive",
        Efeito::Rede | Efeito::EscritaLocal => "low_risk",
        Efeito::EscritaExterna => "send_message",
        Efeito::Irreversivel => "delete_resource",
    }
}

fn risco(c: &str) -> u8 {
    match c {
        "delete_resource" => 4,
        "send_message" => 3,
        "read_sensitive" => 2,
        _ => 1,
    }
}

/// Canal de origem a partir da conversa ("telegram:123" -> `Telegram`).
/// Sem prefixo conhecido, `None`: não chutar.
fn canal_da_conversa(conversa_id: Option<&str>) -> Option<zylos_approval::CanalAprovacao> {
    let id = conversa_id?;
    let (prefixo, _) = id.split_once(':')?;
    zylos_approval::CanalAprovacao::parse(prefixo)
}

fn resumo_args(c: &ChamadaFerramenta) -> String {
    let s = c.argumentos.to_string();
    let s = tela::escapar_json(&s);
    if s.chars().count() > 160 {
        format!("{}…", s.chars().take(160).collect::<String>())
    } else {
        s.into_owned()
    }
}

/// Resumo e argumentos de um pedido com os caracteres escondidos à vista (F58.5). Os argumentos
/// seguem o mesmo JSON: quem os lê de volta recebe os valores originais.
pub(crate) fn a_mostra(resumo: &str, argumentos: &str) -> (String, String) {
    (
        tela::marcar(resumo).into_owned(),
        tela::escapar_json(argumentos).into_owned(),
    )
}

/// Fecha o pedido se quem esperava a decisão for interrompido (o cancelamento larga a espera
/// no meio). [`EsperaDoPedido::terminou`] solta o pedido sem mexer nele.
pub(crate) struct EsperaDoPedido {
    aberto: Option<(Arc<Ponte>, ApprovalStore, String)>,
}

impl EsperaDoPedido {
    pub(crate) fn nova(ponte: &Arc<Ponte>, store: &ApprovalStore, id: &str) -> Self {
        Self {
            aberto: Some((ponte.clone(), store.clone(), id.to_string())),
        }
    }

    pub(crate) fn terminou(mut self) {
        self.aberto = None;
    }
}

impl Drop for EsperaDoPedido {
    fn drop(&mut self) {
        let Some((ponte, store, id)) = self.aberto.take() else {
            return;
        };
        // Sem runtime, o gateway está fechando.
        let Ok(rt) = tokio::runtime::Handle::try_current() else {
            return;
        };
        rt.spawn(async move {
            let motivo = "o fluxo parou antes da resposta".to_string();
            ponte
                .fechar(&store, &id, ApprovalDecision::Refuse, Some(motivo))
                .await;
        });
    }
}

impl Ponte {
    pub fn nova(store: Arc<ApprovalStore>) -> Arc<Ponte> {
        Self::com_avisos(store, Avisos::default())
    }

    /// Como [`Ponte::nova`], avisando as telas abertas do que ela abre e fecha.
    pub fn com_avisos(store: Arc<ApprovalStore>, avisos: Avisos) -> Arc<Ponte> {
        let (tx, rx) = mpsc::unbounded_channel();
        let (cartoes_tx, cartoes_rx) = mpsc::unbounded_channel();
        Arc::new(Ponte {
            store,
            avisos,
            pedidos: DashMap::new(),
            por_execucao: DashMap::new(),
            tx,
            rx: Mutex::new(Some(rx)),
            ao_expirar: DashMap::new(),
            avulsos: DashMap::new(),
            em_curso: Mutex::new(Default::default()),
            liberacoes_sessao: Mutex::new(Default::default()),
            liberacoes_por_pedido: DashMap::new(),
            cartoes_tx,
            cartoes_rx: Mutex::new(Some(cartoes_rx)),
        })
    }

    /// Entrega (uma vez) o canal dos cartões de projeto respondidos na caixa.
    pub fn receber_cartoes(&self) -> Option<mpsc::UnboundedReceiver<CartaoDaCaixa>> {
        self.cartoes_rx.lock().ok().and_then(|mut r| r.take())
    }

    /// Põe um cartão de projeto na caixa única (31.5): aprovar escolhe a opção (a
    /// recomendada, se não vier outra) e negar retira o cartão. Os dados do cartão ficam
    /// nos argumentos do pedido, então a ligação sobrevive a reiniciar o gateway.
    pub async fn abrir_cartao(
        &self,
        tenant: &str,
        dono: &str,
        projeto: &str,
        bot: &str,
        c: &zylos_empresa::projeto::Cartao,
    ) -> Result<String, String> {
        let opcoes: Vec<String> = c.opcoes.iter().map(|o| o.rotulo.clone()).collect();
        let recomendada = opcoes.get(c.recomendada).cloned().unwrap_or_default();
        let mut resumo = format!("Projeto {projeto}: {}", c.pergunta);
        if !opcoes.is_empty() {
            resumo.push_str(&format!(
                " (opções: {}; recomendada: {recomendada})",
                opcoes.join(", ")
            ));
        }
        let args = json!({
            "projeto": projeto,
            "dono": dono,
            "cartao": c.id,
            "tarefa": c.tarefa,
            "pergunta": c.pergunta,
            "opcoes": c.opcoes,
            "recomendada": c.recomendada,
            "motivo": c.motivo,
            "sem_volta": c.sem_volta,
        });
        let motivos = if c.motivo.trim().is_empty() {
            Vec::new()
        } else {
            vec![zylos_approval::MotivoAprovacao::Regra {
                regra: c.motivo.clone(),
            }]
        };
        let store = self.store.do_tenant(tenant);
        let (summary, arguments_json) = a_mostra(&resumo, &args.to_string());
        let id = store
            .create(CreateApprovalRequest {
                bot_id: bot.to_string(),
                tool_name: FERRAMENTA_CARTAO.into(),
                action_category: if c.sem_volta {
                    "delete_resource"
                } else {
                    "low_risk"
                }
                .into(),
                summary,
                arguments_json,
                tenant: Some(tenant.to_string()),
                dono: Some(dono.to_string()),
                motivos,
                nivel: Some(zylos_approval::politica::Nivel::Padrao.as_str().to_string()),
                ..Default::default()
            })
            .await
            .map_err(|e| e.to_string())?;
        self.avisos.criado(&store, &id).await;
        Ok(id)
    }

    /// Fecha o pedido em `store` e avisa as telas.
    async fn fechar(
        &self,
        store: &ApprovalStore,
        id: &str,
        decisao: ApprovalDecision,
        motivo: Option<String>,
    ) {
        if let Err(err) = store.decide(id, decisao, motivo.clone()).await {
            tracing::debug!(erro = %err, pedido = id, "o pedido da caixa já estava fechado");
            return;
        }
        let Ok(p) = store.get(id).await else {
            return;
        };
        let d = AprovacaoDecidida {
            approval_id: p.id,
            status: status_da_decisao(decisao).into(),
            decidido_por: None,
            motivo,
        };
        self.avisos.decidido(p.tenant.as_deref(), &d).await;
    }

    /// A caixa decidiu `p`. Se ele é um cartão de projeto, avisa o projeto e devolve `true`.
    pub fn cartao_decidido_na_caixa(
        &self,
        p: &zylos_approval::ApprovalRequest,
        decisao: ApprovalDecision,
        opcao: Option<usize>,
        por: Option<&str>,
    ) -> bool {
        let Some((projeto, dono, cartao)) = cartao_do_pedido(p) else {
            return false;
        };
        let recomendada = serde_json::from_str::<serde_json::Value>(&p.arguments_json)
            .ok()
            .and_then(|v| v["recomendada"].as_u64())
            .unwrap_or(0) as usize;
        let _ = self.cartoes_tx.send(CartaoDaCaixa {
            tenant: p.tenant.clone().unwrap_or_default(),
            dono,
            projeto,
            cartao,
            opcao: (decisao != ApprovalDecision::Refuse).then(|| opcao.unwrap_or(recomendada)),
            por: por.map(str::to_string),
        });
        true
    }

    /// O cartão foi respondido no projeto (ou no Telegram): fecha o pedido dele na caixa.
    pub async fn cartao_respondido(
        &self,
        tenant: &str,
        projeto: &str,
        cartao: u64,
        escolhido: bool,
    ) {
        let store = self.store.do_tenant(tenant);
        let Ok(lista) = store.list_pending().await else {
            return;
        };
        for r in lista {
            if cartao_do_pedido(&r).is_some_and(|(p, _, c)| p == projeto && c == cartao) {
                let d = if escolhido {
                    ApprovalDecision::AllowOnce
                } else {
                    ApprovalDecision::Refuse
                };
                self.fechar(&store, &r.id, d, Some("respondido no projeto".into()))
                    .await;
            }
        }
    }

    /// Entrega (uma vez) o canal das decisões tomadas na caixa.
    pub fn receber(&self) -> Option<mpsc::UnboundedReceiver<DecisaoDaCaixa>> {
        self.rx.lock().ok().and_then(|mut r| r.take())
    }

    /// O pedido aberto na caixa para esta execução, se houver.
    pub fn pedido_de(&self, execucao_id: &str) -> Option<String> {
        self.por_execucao.get(execucao_id).map(|v| v.clone())
    }

    /// F39.48: o pedido aberto desta execução é de alta consequência (exige decisão
    /// assinada)? Devolve o id do pedido quando exige. Sem pedido na caixa, ou sem
    /// conseguir lê-lo, conta como exigindo: quem decide pela execução não sabe o que é.
    pub async fn exige_assinatura(&self, execucao_id: &str) -> Option<String> {
        let Some(pedido) = self.pedido_de(execucao_id) else {
            return Some(String::new());
        };
        match self.store.get(&pedido).await {
            Ok(p) if !zylos_approval::assinatura_local::exige_assinatura(&p.action_category) => {
                None
            }
            _ => Some(pedido),
        }
    }

    /// Cria o pedido na caixa para as chamadas pendentes da execução.
    /// `efeito` diz o efeito de cada ferramenta (as desconhecidas contam como irreversíveis).
    pub async fn abrir(
        &self,
        e: &Execucao,
        chamadas: &[ChamadaFerramenta],
        efeito: impl Fn(&str) -> Option<Efeito>,
    ) -> Result<Aberto, String> {
        if let Ok(mut g) = self.em_curso.lock() {
            g.insert(e.id.clone(), None);
        }
        let r = self.abrir_dentro(e, chamadas, efeito).await;
        if let Ok(mut g) = self.em_curso.lock() {
            g.remove(&e.id);
        }
        r
    }

    async fn abrir_dentro(
        &self,
        e: &Execucao,
        chamadas: &[ChamadaFerramenta],
        efeito: impl Fn(&str) -> Option<Efeito>,
    ) -> Result<Aberto, String> {
        if chamadas.is_empty() {
            return Err("nenhuma chamada pendente".into());
        }
        // F35.2: pedido de gasto é pagamento: nunca sai por regra "sempre permitir".
        let gasto = e
            .pedido
            .as_ref()
            .is_some_and(|p| p.tipo == zylos_agente::pedidos::TipoPedido::Gasto);
        let cat = if gasto {
            "payment"
        } else {
            chamadas
                .iter()
                .map(|c| categoria(efeito(&c.nome).unwrap_or(Efeito::Irreversivel)))
                .max_by_key(|c| risco(c))
                .unwrap_or("low_risk")
        };
        let nomes: Vec<&str> = chamadas.iter().map(|c| c.nome.as_str()).collect();
        let ferramenta = if nomes.len() == 1 {
            nomes[0].to_string()
        } else {
            nomes.join(", ")
        };
        let escondido = chamadas.iter().any(|c| {
            c.argumentos
                .to_string()
                .contains(zylos_ferramentas::VALOR_ESCONDIDO)
        });
        let mut resumo = format!("O bot {} quer usar ", e.bot);
        let partes: Vec<String> = chamadas
            .iter()
            .map(|c| format!("{} {}", c.nome, resumo_args(c)))
            .collect();
        resumo.push_str(&partes.join("; "));
        // F35.3: com pedido tipado, o cartão mostra o título e o porquê em linguagem simples.
        if let Some(p) = &e.pedido {
            resumo = format!("{}. {}", p.titulo, p.detalhe);
        }
        let mut motivos = vec![zylos_approval::MotivoAprovacao::Risco { nivel: risco(cat) }];
        let mut regras_vistas: Vec<&str> = Vec::new();
        for c in chamadas {
            for texto in e.motivos_aprovacao.get(&c.id).into_iter().flatten() {
                if !regras_vistas.contains(&texto.as_str()) {
                    regras_vistas.push(texto.as_str());
                    motivos.push(zylos_approval::MotivoAprovacao::Regra {
                        regra: texto.clone(),
                    });
                }
            }
        }
        if let Some(p) = &e.pedido {
            if p.tipo == zylos_agente::pedidos::TipoPedido::Gasto {
                if let Some(usd) = p.dados.get("falta_usd").and_then(serde_json::Value::as_f64) {
                    motivos.push(zylos_approval::MotivoAprovacao::Custo { usd });
                }
            }
        }
        let args = json!({
            "execucao_id": e.id,
            "tarefa": e.tarefa,
            "chamadas": chamadas,
            "pedido": e.pedido,
        });
        // F16: o pedido e a regra que o cobre são do tenant da execução.
        let store = self.store.do_tenant(&e.tenant);
        let (summary, arguments_json) = a_mostra(&resumo, &args.to_string());
        let id = store
            .create(CreateApprovalRequest {
                bot_id: e.bot.clone(),
                tool_name: ferramenta.clone(),
                action_category: cat.to_string(),
                summary,
                arguments_json,
                expires_in_seconds: e.aprovacao.prazo_minutos.map(|m| m.saturating_mul(60)),
                execucao_id: Some(e.id.clone()),
                tenant: Some(e.tenant.clone()),
                dono: Some(e.dono.clone()),
                // Iguais = mesmo bot, mesmas ferramentas com os mesmos argumentos, em
                // qualquer execução (F15.7). A execução e a tarefa ficam de fora do hash, menos
                // com valor escondido: duas senhas diferentes não podem parecer o mesmo pedido.
                hash_equivalencia: Some(zylos_approval::politica::hash_do_pedido(
                    &e.bot,
                    &ferramenta,
                    cat,
                    &json!(chamadas
                        .iter()
                        .map(|c| if escondido {
                            json!({"nome": c.nome, "argumentos": c.argumentos, "execucao": e.id})
                        } else {
                            json!({"nome": c.nome, "argumentos": c.argumentos})
                        })
                        .collect::<Vec<_>>())
                    .to_string(),
                )),
                motivos,
                nivel: Some(zylos_approval::politica::Nivel::Padrao.as_str().to_string()),
                canal_origem: canal_da_conversa(e.conversa_id.as_deref()),
                ..Default::default()
            })
            .await
            .map_err(|err| err.to_string())?;
        // F72.2: destravar é decisão da pessoa (o livro não gravou), nunca de uma regra.
        if nomes.len() == 1 && !gasto && !escondido && e.trava.is_none() {
            if let Ok(Some(regra)) = store
                .regra_que_cobre(
                    &e.bot,
                    &ferramenta,
                    cat,
                    &chamadas[0].argumentos.to_string(),
                )
                .await
            {
                if store.auto_resolve(&id, &regra.id).await.is_ok() {
                    return Ok(Aberto::AprovadoPorRegra(id));
                }
            }
        }
        // F34.15a: "aprovar nesta execução" vale para a mesma ferramenta na mesma conversa.
        let chave = Self::chave_sessao(e, chamadas, cat).filter(|_| !escondido);
        if let Some(chave) = &chave {
            // Falhou ao gravar: segue pendente, como se não houvesse liberação.
            if self.liberacao_valida(chave, Instant::now())
                && store
                    .decide(
                        &id,
                        ApprovalDecision::AllowOnce,
                        Some("aprovado antes para esta sessão".into()),
                    )
                    .await
                    .is_ok()
            {
                return Ok(Aberto::AprovadoPorRegra(id));
            }
        }
        // Liga o pedido à execução sob a mesma trava de `decidido_na_execucao`: ou a
        // decisão acha o pedido ligado, ou deixa o recado em `em_curso` e fechamos aqui.
        let cedo = {
            let mut g = self
                .em_curso
                .lock()
                .map_err(|_| "trava envenenada".to_string())?;
            match g.remove(&e.id).flatten() {
                Some(d) => Some(d),
                None => {
                    // Um pedido antigo da mesma execução (não deveria haver) sai da frente.
                    if let Some((_, velho)) = self.por_execucao.remove(&e.id) {
                        self.pedidos.remove(&velho);
                        self.liberacoes_por_pedido.remove(&velho);
                    }
                    self.ao_expirar.insert(id.clone(), e.aprovacao.ao_expirar);
                    self.pedidos.insert(id.clone(), e.id.clone());
                    self.por_execucao.insert(e.id.clone(), id.clone());
                    if let Some(chave) = chave {
                        self.liberacoes_por_pedido.insert(id.clone(), chave);
                    }
                    None
                }
            }
        };
        self.avisos.criado(&store, &id).await;
        if let Some((aprovar, motivo)) = cedo {
            let d = if aprovar {
                ApprovalDecision::AllowOnce
            } else {
                ApprovalDecision::Refuse
            };
            self.fechar(&store, &id, d, motivo).await;
        }
        Ok(Aberto::Pendente(id))
    }

    /// Depois de reiniciar: acha na caixa o pedido ainda aberto desta execução e liga de
    /// novo. Devolve `false` se não havia nenhum.
    pub async fn religar(&self, execucao_id: &str) -> bool {
        let Ok(lista) = self.store.list_pending().await else {
            return false;
        };
        for r in lista {
            let dono = serde_json::from_str::<serde_json::Value>(&r.arguments_json)
                .ok()
                .and_then(|v| v["execucao_id"].as_str().map(str::to_string));
            if dono.as_deref() == Some(execucao_id) {
                self.pedidos.insert(r.id.clone(), execucao_id.to_string());
                self.por_execucao.insert(execucao_id.to_string(), r.id);
                return true;
            }
        }
        false
    }

    /// Abre um pedido que não é de execução (o `bot_id` diz de onde vem) e devolve por onde a
    /// decisão chega. Uma regra "sempre permitir" que o cobre aprova na hora.
    pub async fn abrir_avulso(
        &self,
        pedido: CreateApprovalRequest,
    ) -> Result<(String, tokio::sync::oneshot::Receiver<DecisaoAvulsa>), String> {
        let tenant = pedido
            .tenant
            .clone()
            .unwrap_or_else(|| zylos_agente::TENANT_LOCAL.to_string());
        let store = self.store.do_tenant(&tenant);
        let (bot, ferramenta, cat) = (
            pedido.bot_id.clone(),
            pedido.tool_name.clone(),
            pedido.action_category.clone(),
        );
        let args = pedido.arguments_json.clone();
        let id = store.create(pedido).await.map_err(|e| e.to_string())?;
        let (tx, rx) = tokio::sync::oneshot::channel();
        if let Ok(Some(regra)) = store.regra_que_cobre(&bot, &ferramenta, &cat, &args).await {
            if store.auto_resolve(&id, &regra.id).await.is_ok() {
                let _ = tx.send(DecisaoAvulsa {
                    aprovar: true,
                    motivo: Some("regra \"sempre permitir\" da caixa".into()),
                });
                return Ok((id, rx));
            }
        }
        self.avulsos.insert(id.clone(), tx);
        self.avisos.criado(&store, &id).await;
        // Uma decisão que chegou entre o `create` e o `insert` não achou quem avisar: confere
        // o estado de novo e avisa daqui.
        if let Ok(p) = store.get(&id).await {
            if p.status != "pending" {
                if let Some((_, tx)) = self.avulsos.remove(&id) {
                    let _ = tx.send(DecisaoAvulsa {
                        aprovar: p.status == "approved",
                        motivo: p.refuse_reason.clone(),
                    });
                }
            }
        }
        Ok((id, rx))
    }

    /// Quem esperava o pedido avulso desistiu (cancelou ou o prazo venceu): fecha o pedido
    /// como recusado, com `motivo`, se ainda estiver aberto.
    pub async fn desistir_avulso(&self, pedido: &str, tenant: &str, motivo: &str) {
        if self.avulsos.remove(pedido).is_none() {
            return;
        }
        let store = self.store.do_tenant(tenant);
        self.fechar(
            &store,
            pedido,
            ApprovalDecision::Refuse,
            Some(motivo.to_string()),
        )
        .await;
    }

    /// A caixa decidiu `pedido`. Se ele é de uma execução, avisa a execução; se é avulso,
    /// avisa quem espera.
    pub fn decidido_na_caixa(
        &self,
        pedido: &str,
        decisao: ApprovalDecision,
        motivo: Option<String>,
    ) {
        if let Some((_, tx)) = self.avulsos.remove(pedido) {
            let _ = tx.send(DecisaoAvulsa {
                aprovar: decisao != ApprovalDecision::Refuse,
                motivo,
            });
            return;
        }
        let Some((_, execucao_id)) = self.pedidos.remove(pedido) else {
            return;
        };
        self.por_execucao.remove(&execucao_id);
        self.ao_expirar.remove(pedido);
        // F34.15a: AllowSession cria a liberação; recusar apaga a da mesma chave.
        if let Some((_, chave)) = self.liberacoes_por_pedido.remove(pedido) {
            match decisao {
                ApprovalDecision::AllowSession => self.criar_liberacao(chave, Instant::now()),
                ApprovalDecision::Refuse => {
                    if let Ok(mut g) = self.liberacoes_sessao.lock() {
                        g.remove(&chave);
                    }
                }
                _ => {}
            }
        }
        let _ = self.tx.send(DecisaoDaCaixa {
            execucao_id,
            aprovar: decisao != ApprovalDecision::Refuse,
            motivo,
            parar: false,
            automatica: false,
        });
    }

    /// O prazo de `pedido` venceu (F15.6). A execução recebe "negado por tempo" ou,
    /// com `ao_expirar = "parar"`, é cancelada. Devolve a execução avisada.
    pub fn expirou(&self, pedido: &str) -> Option<String> {
        if let Some((_, tx)) = self.avulsos.remove(pedido) {
            let _ = tx.send(DecisaoAvulsa {
                aprovar: false,
                motivo: Some("negado por tempo".into()),
            });
            return None;
        }
        let (_, execucao_id) = self.pedidos.remove(pedido)?;
        self.por_execucao.remove(&execucao_id);
        self.liberacoes_por_pedido.remove(pedido);
        let politica = self
            .ao_expirar
            .remove(pedido)
            .map(|(_, p)| p)
            .unwrap_or_default();
        let _ = self.tx.send(DecisaoDaCaixa {
            execucao_id: execucao_id.clone(),
            aprovar: false,
            motivo: Some("negado por tempo".into()),
            parar: politica == zylos_pensar::bots::AoExpirar::Parar,
            automatica: true,
        });
        Some(execucao_id)
    }

    /// A execução foi decidida por outro caminho: fecha o pedido na caixa.
    pub async fn decidido_na_execucao(
        &self,
        execucao_id: &str,
        aprovar: bool,
        motivo: Option<String>,
    ) {
        let pedido = {
            let Ok(mut g) = self.em_curso.lock() else {
                return;
            };
            match self.por_execucao.remove(execucao_id) {
                Some((_, p)) => p,
                None => {
                    // O pedido ainda está sendo aberto: quem abre fecha com esta decisão.
                    if let Some(slot) = g.get_mut(execucao_id) {
                        *slot = Some((aprovar, motivo));
                    }
                    return;
                }
            }
        };
        self.pedidos.remove(&pedido);
        self.liberacoes_por_pedido.remove(&pedido);
        let d = if aprovar {
            ApprovalDecision::AllowOnce
        } else {
            ApprovalDecision::Refuse
        };
        self.fechar(&self.store, &pedido, d, motivo).await;
    }

    /// Onde vale a liberação que este pedido pendente criaria: `"conversa"` quando há
    /// conversa, `"tarefa"` quando a liberação vale só na execução ligada ao pedido.
    /// `None` quando o pedido não aceita liberação de sessão.
    pub fn nesta_execucao(&self, pedido: &str) -> Option<&'static str> {
        let chave = self.liberacoes_por_pedido.get(pedido)?;
        let execucao = self.pedidos.get(pedido)?;
        Some(if *execucao == chave.sessao {
            "tarefa"
        } else {
            "conversa"
        })
    }

    /// A liberação que "aprovar nesta execução" criaria para este pedido. `None` quando ela
    /// não pode existir: várias chamadas juntas, pedido que não é a aprovação comum (gasto,
    /// mexer no computador), trava do livro de efeitos, chamada com aviso próprio (dado pessoal
    /// achado, juiz de risco, gancho), categoria que não aceita regra ou ação sem volta, como
    /// apagar, que pergunta toda vez.
    fn chave_sessao(
        e: &Execucao,
        chamadas: &[ChamadaFerramenta],
        categoria: &str,
    ) -> Option<ChaveSessao> {
        let [chamada] = chamadas else {
            return None;
        };
        let sempre_pergunta = !Risco::da_categoria(categoria).permite_regra()
            || categoria == self::categoria(Efeito::Irreversivel);
        let comum = e
            .pedido
            .as_ref()
            .is_none_or(|p| p.tipo == zylos_agente::pedidos::TipoPedido::Aprovar);
        let com_aviso = e.motivos_aprovacao.contains_key(&chamada.id);
        if !comum || com_aviso || e.trava.is_some() || sempre_pergunta {
            return None;
        }
        Some(ChaveSessao {
            tenant: e.tenant.clone(),
            // Conversa vazia não pode juntar execuções diferentes.
            sessao: e
                .conversa_id
                .clone()
                .filter(|c| !c.is_empty())
                .unwrap_or_else(|| e.id.clone()),
            dono: e.dono.clone(),
            bot: e.bot.clone(),
            ferramenta: chamada.nome.clone(),
            categoria: categoria.to_string(),
        })
    }

    /// Se a liberação vale agora, devolve `true` e a mantém; senão, apaga e
    /// devolve `false`.
    fn liberacao_valida(&self, chave: &ChaveSessao, agora: Instant) -> bool {
        let Ok(mut g) = self.liberacoes_sessao.lock() else {
            return false;
        };
        if g.get(chave).is_some_and(|&expira| expira > agora) {
            return true;
        }
        g.remove(chave);
        false
    }

    /// Guarda a liberação. Ao encher, tira as vencidas e depois a mais antiga.
    fn criar_liberacao(&self, chave: ChaveSessao, agora: Instant) {
        let Ok(mut g) = self.liberacoes_sessao.lock() else {
            return;
        };
        g.insert(chave, agora + VALIDADE_LIBERACAO);
        if g.len() <= MAX_LIBERACOES {
            return;
        }
        g.retain(|_, expira| *expira > agora);
        while g.len() > MAX_LIBERACOES {
            let mais_antiga = g
                .iter()
                .min_by_key(|(_, expira)| **expira)
                .map(|(k, _)| k.clone());
            let Some(mais_antiga) = mais_antiga else {
                break;
            };
            g.remove(&mais_antiga);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn store() -> Arc<ApprovalStore> {
        let s = ApprovalStore::connect("sqlite::memory:").await.unwrap();
        s.run_migrations().await.unwrap();
        Arc::new(s)
    }

    fn execucao() -> Execucao {
        let mut e = Execucao::nova(zylos_agente::PedidoExecucao {
            bot: "calc".into(),
            sistema: "s".into(),
            tarefa: "manda o e-mail".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        });
        e.id = "ex-1".into();
        e
    }

    fn chamada(nome: &str) -> ChamadaFerramenta {
        ChamadaFerramenta {
            id: "c1".into(),
            nome: nome.into(),
            argumentos: json!({"para": "a@b.c"}),
        }
    }

    #[test]
    fn categorias() {
        assert_eq!(categoria(Efeito::Irreversivel), "delete_resource");
        assert_eq!(categoria(Efeito::EscritaExterna), "send_message");
        assert_eq!(categoria(Efeito::Leitura), "read_sensitive");
    }

    #[test]
    fn canal_da_conversa_pelo_prefixo() {
        assert_eq!(
            canal_da_conversa(Some("telegram:123")),
            Some(zylos_approval::CanalAprovacao::Telegram)
        );
        assert_eq!(canal_da_conversa(Some("123")), None);
        assert_eq!(canal_da_conversa(Some("desconhecido:1")), None);
        assert_eq!(canal_da_conversa(None), None);
    }

    /// 305: resumo e argumentos mostram o caractere escondido, e o JSON lido de volta é o original.
    #[tokio::test]
    async fn caixa_mostra_o_caractere_escondido() {
        let p = Ponte::nova(store().await);
        let mut c = chamada("arquivos.escrever");
        c.argumentos = json!({"caminho": "rela\u{202E}txt.exe"});
        p.abrir(&execucao(), &[c.clone()], |_| Some(Efeito::EscritaExterna))
            .await
            .unwrap();
        let pedido = p.store.list_pending().await.unwrap().remove(0);
        assert!(
            pedido.summary.contains(r"rela\u202etxt.exe"),
            "{}",
            pedido.summary
        );
        assert!(!pedido.arguments_json.contains('\u{202E}'));
        let v: serde_json::Value = serde_json::from_str(&pedido.arguments_json).unwrap();
        assert_eq!(v["chamadas"][0]["argumentos"], c.argumentos);
    }

    #[tokio::test]
    async fn pedido_de_bot_guarda_risco_regra_e_canal() {
        let p = Ponte::nova(store().await);
        let mut e = execucao();
        e.conversa_id = Some("telegram:123".into());
        let c = chamada("email.enviar");
        e.motivos_aprovacao.insert(
            c.id.clone(),
            vec!["só para o dono".into(), "só para o dono".into()],
        );
        p.abrir(&e, &[c], |_| Some(Efeito::EscritaExterna))
            .await
            .unwrap();
        let lista = p.store.list_pending().await.unwrap();
        assert_eq!(lista.len(), 1);
        assert_eq!(
            lista[0].motivos(),
            vec![
                zylos_approval::MotivoAprovacao::Risco { nivel: 3 },
                zylos_approval::MotivoAprovacao::Regra {
                    regra: "só para o dono".into()
                },
            ]
        );
        assert_eq!(lista[0].nivel.as_deref(), Some("padrao"));
        assert_eq!(
            lista[0].canal_origem_enum(),
            Some(zylos_approval::CanalAprovacao::Telegram)
        );
    }

    #[tokio::test]
    async fn conversa_sem_canal_guarda_sem_canal() {
        let p = Ponte::nova(store().await);
        let e = execucao();
        p.abrir(&e, &[chamada("email.enviar")], |_| {
            Some(Efeito::EscritaExterna)
        })
        .await
        .unwrap();
        let lista = p.store.list_pending().await.unwrap();
        assert_eq!(lista[0].canal_origem, None);
    }

    #[tokio::test]
    async fn gasto_guarda_custo_do_pedido() {
        let p = Ponte::nova(store().await);
        let mut e = execucao();
        let mut pedido = zylos_agente::pedidos::PedidoHumano::novo(
            zylos_agente::pedidos::TipoPedido::Gasto,
            "O bot quer gastar até US$ 0,40",
            "compra de créditos",
        );
        pedido.dados = serde_json::json!({"falta_usd": 0.4});
        e.pedido = Some(pedido);
        p.abrir(&e, &[chamada("pagamento")], |_| None)
            .await
            .unwrap();
        let lista = p.store.list_pending().await.unwrap();
        assert_eq!(
            lista[0].motivos(),
            vec![
                zylos_approval::MotivoAprovacao::Risco { nivel: 1 },
                zylos_approval::MotivoAprovacao::Custo { usd: 0.4 },
            ]
        );
    }

    #[tokio::test]
    async fn pedido_vai_e_volta() {
        let p = Ponte::nova(store().await);
        let mut rx = p.receber().unwrap();
        assert!(p.receber().is_none());
        let e = execucao();
        let id = match p
            .abrir(&e, &[chamada("email.enviar")], |_| {
                Some(Efeito::EscritaExterna)
            })
            .await
            .unwrap()
        {
            Aberto::Pendente(id) => id,
            outro => panic!("{outro:?}"),
        };
        let lista = p.store.list_pending().await.unwrap();
        assert_eq!(lista.len(), 1);
        assert_eq!(lista[0].action_category, "send_message");
        assert!(lista[0].summary.contains("email.enviar"));

        p.store
            .decide(&id, ApprovalDecision::Refuse, Some("não".into()))
            .await
            .unwrap();
        p.decidido_na_caixa(&id, ApprovalDecision::Refuse, Some("não".into()));
        let d = rx.recv().await.unwrap();
        assert_eq!(d.execucao_id, "ex-1");
        assert!(!d.aprovar);
        assert!(p.pedido_de("ex-1").is_none());
    }

    /// O que saiu no barramento desde a última leitura: (tópico, id do pedido, estado).
    fn avisados(
        rx: &mut tokio::sync::broadcast::Receiver<zylos_live_comm::event_types::EventEnvelope>,
    ) -> Vec<(String, String, String)> {
        std::iter::from_fn(|| rx.try_recv().ok())
            .map(|env| match env.payload {
                ZylosEvent::ApprovalRequested(p) => (env.topic, p.approval_id, String::new()),
                ZylosEvent::Custom(c) => (
                    env.topic,
                    c.payload["approval_id"].as_str().unwrap().into(),
                    c.payload["status"].as_str().unwrap().into(),
                ),
                outro => panic!("{outro:?}"),
            })
            .collect()
    }

    /// 226: o pedido de um bot só aparecia na tela aberta depois de recarregar a página.
    #[tokio::test]
    async fn pedido_do_bot_avisa_as_telas_ao_abrir_e_ao_fechar() {
        let bus = EventBus::new(32, None);
        let mut rx = bus.subscribe("teste", "approvals.*", None).await.unwrap();
        let p = Ponte::com_avisos(store().await, Avisos::novo(bus));
        let aberto = |id: &str| (TOPICO_CRIADA.to_string(), id.to_string(), String::new());
        let fechado = |id: &str, s: &str| (TOPICO_DECIDIDA.to_string(), id.to_string(), s.into());

        let e = execucao();
        let Aberto::Pendente(id) = p
            .abrir(&e, &[chamada("email.enviar")], |_| None)
            .await
            .unwrap()
        else {
            panic!("devia esperar alguém");
        };
        assert_eq!(avisados(&mut rx), [aberto(&id)]);
        p.decidido_na_execucao("ex-1", true, None).await;
        assert_eq!(avisados(&mut rx), [fechado(&id, "approved")]);

        let avulso = |tenant: &str| CreateApprovalRequest {
            bot_id: "mcp".into(),
            tool_name: "x".into(),
            action_category: "low_risk".into(),
            summary: "s".into(),
            arguments_json: "{}".into(),
            tenant: Some(tenant.into()),
            ..Default::default()
        };
        let (id, _espera) = p.abrir_avulso(avulso("local")).await.unwrap();
        p.desistir_avulso(&id, "local", "cancelado").await;
        assert_eq!(avisados(&mut rx), [aberto(&id), fechado(&id, "refused")]);

        // O pedido de outro tenant não chega a quem administra a instalação.
        let (id, _espera) = p.abrir_avulso(avulso("acme")).await.unwrap();
        p.desistir_avulso(&id, "acme", "cancelado").await;
        let mut de_outro = execucao();
        de_outro.tenant = "acme".into();
        p.abrir(&de_outro, &[chamada("email.enviar")], |_| None)
            .await
            .unwrap();
        p.decidido_na_execucao("ex-1", false, None).await;
        assert_eq!(p.store.list_pending().await.unwrap().len(), 0);
        assert_eq!(avisados(&mut rx), []);
    }

    #[tokio::test]
    async fn decidir_pela_execucao_fecha_a_caixa() {
        let p = Ponte::nova(store().await);
        let e = execucao();
        p.abrir(&e, &[chamada("email.enviar")], |_| None)
            .await
            .unwrap();
        assert_eq!(
            p.store.list_pending().await.unwrap()[0].action_category,
            "delete_resource"
        );
        p.decidido_na_execucao("ex-1", true, None).await;
        assert!(p.store.list_pending().await.unwrap().is_empty());
        // Um pedido que não é de execução nenhuma é ignorado.
        p.decidido_na_caixa("outro", ApprovalDecision::AllowOnce, None);
    }

    /// F39.48: quem decide pela execução precisa saber se o pedido exige assinatura.
    #[tokio::test]
    async fn exige_assinatura_pelo_pedido_da_execucao() {
        let p = Ponte::nova(store().await);
        // Sem pedido na caixa: na dúvida, exige.
        assert_eq!(p.exige_assinatura("ex-1").await, Some(String::new()));
        let e = execucao();
        let id = match p
            .abrir(&e, &[chamada("email.enviar")], |_| {
                Some(Efeito::EscritaExterna)
            })
            .await
            .unwrap()
        {
            Aberto::Pendente(id) => id,
            outro => panic!("{outro:?}"),
        };
        assert_eq!(p.exige_assinatura("ex-1").await, Some(id));

        let p = Ponte::nova(store().await);
        p.abrir(&e, &[chamada("notas.ler")], |_| Some(Efeito::Leitura))
            .await
            .unwrap();
        assert_eq!(p.exige_assinatura("ex-1").await, None);
    }

    #[tokio::test]
    async fn religa_depois_de_reiniciar() {
        let st = store().await;
        let p = Ponte::nova(st.clone());
        let e = execucao();
        p.abrir(&e, &[chamada("email.enviar")], |_| None)
            .await
            .unwrap();
        let p2 = Ponte::nova(st);
        assert!(p2.religar("ex-1").await);
        assert!(p2.pedido_de("ex-1").is_some());
        assert!(!p2.religar("ex-2").await);
    }

    #[tokio::test]
    async fn prazo_do_bot_vira_expiracao_e_parar_cancela() {
        let p = Ponte::nova(store().await);
        let mut rx = p.receber().unwrap();
        let mut e = execucao();
        e.aprovacao.prazo_minutos = Some(30);
        e.aprovacao.ao_expirar = zylos_pensar::bots::AoExpirar::Parar;
        let Aberto::Pendente(id) = p
            .abrir(&e, &[chamada("email.enviar")], |_| None)
            .await
            .unwrap()
        else {
            panic!()
        };
        let pedido = p.store.get(&id).await.unwrap();
        let criado = chrono::DateTime::parse_from_rfc3339(&pedido.created_at).unwrap();
        let vence =
            chrono::DateTime::parse_from_rfc3339(pedido.expires_at.as_deref().unwrap()).unwrap();
        assert_eq!((vence - criado).num_minutes(), 30);

        assert_eq!(p.expirou(&id).as_deref(), Some("ex-1"));
        let d = rx.recv().await.unwrap();
        assert!(!d.aprovar && d.parar);
        assert_eq!(d.motivo.as_deref(), Some("negado por tempo"));
        assert!(p.pedido_de("ex-1").is_none());
        // Uma segunda expiração do mesmo pedido não avisa de novo.
        assert!(p.expirou(&id).is_none());
    }

    #[tokio::test]
    async fn mesma_chamada_em_execucoes_diferentes_e_equivalente() {
        let p = Ponte::nova(store().await);
        let mut ids = Vec::new();
        for (ex, para) in [("ex-1", "a@b.c"), ("ex-2", "a@b.c"), ("ex-3", "x@y.z")] {
            let mut e = execucao();
            e.id = ex.into();
            let mut c = chamada("email.enviar");
            c.id = format!("call-{ex}");
            c.argumentos = json!({ "para": para });
            let Aberto::Pendente(id) = p.abrir(&e, &[c], |_| None).await.unwrap() else {
                panic!()
            };
            ids.push(id);
        }
        let h = |i: usize| {
            let st = p.store.clone();
            let id = ids[i].clone();
            async move { st.get(&id).await.unwrap().hash_equivalencia.unwrap() }
        };
        assert_eq!(h(0).await, h(1).await);
        assert_ne!(h(0).await, h(2).await);
    }

    #[tokio::test]
    async fn sem_politica_expirar_so_nega() {
        let p = Ponte::nova(store().await);
        let mut rx = p.receber().unwrap();
        let e = execucao();
        let Aberto::Pendente(id) = p
            .abrir(&e, &[chamada("email.enviar")], |_| None)
            .await
            .unwrap()
        else {
            panic!()
        };
        assert!(p.store.get(&id).await.unwrap().expires_at.is_none());
        p.expirou(&id);
        let d = rx.recv().await.unwrap();
        assert!(!d.aprovar && !d.parar);
    }

    /// Abre um pedido na conversa `conv-1`, com os ajustes de `mudar`.
    async fn abrir_na_conversa(
        p: &Ponte,
        mudar: impl FnOnce(&mut Execucao),
        nomes: &[&str],
    ) -> Aberto {
        let mut e = execucao();
        e.conversa_id = Some("conv-1".into());
        let chamadas: Vec<_> = nomes.iter().map(|n| chamada(n)).collect();
        // Como no uso real: toda aprovação comum chega com o pedido preenchido (defeito 225).
        e.pedido = Some(zylos_agente::pedidos::de_aprovacao(
            &e.bot,
            &chamadas.iter().collect::<Vec<_>>(),
            &Default::default(),
        ));
        mudar(&mut e);
        p.abrir(&e, &chamadas, |n| {
            Some(if n == "recurso.apagar" {
                Efeito::Irreversivel
            } else {
                Efeito::EscritaExterna
            })
        })
        .await
        .unwrap()
    }

    fn pendente(a: Aberto) -> String {
        match a {
            Aberto::Pendente(id) => id,
            outro => panic!("devia ficar pendente: {outro:?}"),
        }
    }

    /// Uma caixa em que `email.enviar` já foi aprovado para a conversa `conv-1`.
    async fn com_liberacao() -> Arc<Ponte> {
        let p = Ponte::nova(store().await);
        let id = pendente(abrir_na_conversa(&p, |_| {}, &["email.enviar"]).await);
        p.decidido_na_caixa(&id, ApprovalDecision::AllowSession, None);
        p
    }

    #[tokio::test]
    async fn aprovar_na_sessao_vale_so_para_a_mesma_chave() {
        let p = com_liberacao().await;
        let r = abrir_na_conversa(&p, |e| e.id = "ex-2".into(), &["email.enviar"]).await;
        assert!(matches!(r, Aberto::AprovadoPorRegra(_)), "{r:?}");

        type Muda = fn(&mut Execucao);
        let outros: [Muda; 4] = [
            |e| e.conversa_id = Some("conv-2".into()),
            |e| e.bot = "outro".into(),
            |e| e.dono = "outra-pessoa".into(),
            |e| e.tenant = "outro-tenant".into(),
        ];
        for muda in outros {
            pendente(abrir_na_conversa(&p, muda, &["email.enviar"]).await);
        }
        pendente(abrir_na_conversa(&p, |_| {}, &["email.apagar"]).await);
        pendente(abrir_na_conversa(&p, |_| {}, &["email.enviar", "email.enviar"]).await);
    }

    #[tokio::test]
    async fn o_que_nao_cria_liberacao() {
        let p = Ponte::nova(store().await);
        let gasto: fn(&mut Execucao) = |e| {
            e.pedido = Some(zylos_agente::pedidos::PedidoHumano::novo(
                zylos_agente::pedidos::TipoPedido::Gasto,
                "gasto",
                "d",
            ))
        };
        let nada: fn(&mut Execucao) = |_| {};
        for (muda, nomes, decisao) in [
            (gasto, vec!["email.enviar"], ApprovalDecision::AllowSession),
            (
                nada,
                vec!["email.enviar"; 2],
                ApprovalDecision::AllowSession,
            ),
            (nada, vec!["recurso.apagar"], ApprovalDecision::AllowSession),
            (nada, vec!["email.enviar"], ApprovalDecision::AllowOnce),
        ] {
            let id = pendente(abrir_na_conversa(&p, muda, &nomes).await);
            // A tela só oferece o botão onde a liberação pode existir.
            if decisao == ApprovalDecision::AllowSession {
                assert_eq!(p.nesta_execucao(&id), None, "{nomes:?}");
            }
            p.decidido_na_caixa(&id, decisao, None);
            let id = pendente(abrir_na_conversa(&p, |_| {}, &nomes[..1]).await);
            p.decidido_na_caixa(&id, ApprovalDecision::AllowOnce, None);
        }
    }

    #[tokio::test]
    async fn nesta_execucao_diz_onde_vale() {
        let p = Ponte::nova(store().await);
        let id = pendente(abrir_na_conversa(&p, |_| {}, &["email.enviar"]).await);
        assert_eq!(p.nesta_execucao(&id), Some("conversa"));
        p.decidido_na_caixa(&id, ApprovalDecision::AllowOnce, None);
        assert_eq!(p.nesta_execucao(&id), None);

        let mut e = execucao();
        e.conversa_id = None;
        let id = pendente(
            p.abrir(&e, &[chamada("email.enviar")], |_| {
                Some(Efeito::EscritaExterna)
            })
            .await
            .unwrap(),
        );
        assert_eq!(p.nesta_execucao(&id), Some("tarefa"));
        p.decidido_na_caixa(&id, ApprovalDecision::AllowOnce, None);
        assert_eq!(p.nesta_execucao(&id), None);
    }

    #[tokio::test]
    async fn liberacao_nao_passa_por_cima_de_aviso_trava_ou_valor_escondido() {
        type Muda = fn(&mut Execucao);
        let especiais: [Muda; 3] = [
            |e| {
                e.motivos_aprovacao
                    .insert("c1".into(), vec!["achei um CPF".into()]);
            },
            |e| {
                e.pedido = Some(zylos_agente::pedidos::PedidoHumano::novo(
                    zylos_agente::pedidos::TipoPedido::AcessoComputador,
                    "t",
                    "d",
                ))
            },
            |e| {
                e.trava = Some(zylos_agente::Trava {
                    chave: "k".into(),
                    chamada: chamada("email.enviar"),
                    fase: zylos_agente::FaseTrava::Reivindicacao,
                    erro: "disco cheio".into(),
                    resultado: None,
                })
            },
        ];
        let p = com_liberacao().await;
        for muda in especiais {
            let id = pendente(abrir_na_conversa(&p, muda, &["email.enviar"]).await);
            assert!(!p.liberacoes_por_pedido.contains_key(&id));
        }
        let mut e = execucao();
        e.conversa_id = Some("conv-1".into());
        let mut c = chamada("email.enviar");
        c.argumentos = json!({"senha": zylos_ferramentas::VALOR_ESCONDIDO});
        let r = p.abrir(&e, &[c], |_| Some(Efeito::EscritaExterna)).await;
        assert!(!p.liberacoes_por_pedido.contains_key(&pendente(r.unwrap())));
        // A liberação da chamada comum continua valendo, e a de outra ferramenta pode nascer.
        let r = abrir_na_conversa(&p, |_| {}, &["email.enviar"]).await;
        assert!(matches!(r, Aberto::AprovadoPorRegra(_)), "{r:?}");
        let id = pendente(abrir_na_conversa(&p, |_| {}, &["email.responder"]).await);
        assert!(p.liberacoes_por_pedido.contains_key(&id));
    }

    #[tokio::test]
    async fn recusar_apaga_a_liberacao() {
        let p = Ponte::nova(store().await);
        let um = pendente(abrir_na_conversa(&p, |_| {}, &["email.enviar"]).await);
        let dois =
            pendente(abrir_na_conversa(&p, |e| e.id = "ex-2".into(), &["email.enviar"]).await);
        p.decidido_na_caixa(&um, ApprovalDecision::AllowSession, None);
        p.decidido_na_caixa(&dois, ApprovalDecision::Refuse, None);
        pendente(abrir_na_conversa(&p, |_| {}, &["email.enviar"]).await);
    }

    #[tokio::test]
    async fn liberacao_vence_e_a_lista_tem_limite() {
        let p = Ponte::nova(store().await);
        let chave = |n: usize| ChaveSessao {
            tenant: "t".into(),
            sessao: format!("conv-{n}"),
            dono: "d".into(),
            bot: "calc".into(),
            ferramenta: "email.enviar".into(),
            categoria: "send_message".into(),
        };
        let agora = Instant::now();
        p.criar_liberacao(chave(0), agora);
        assert!(p.liberacao_valida(&chave(0), agora));
        assert!(!p.liberacao_valida(&chave(0), agora + VALIDADE_LIBERACAO));

        for n in 0..=MAX_LIBERACOES {
            p.criar_liberacao(chave(n), agora + Duration::from_millis(n as u64));
        }
        assert!(!p.liberacao_valida(&chave(0), agora), "a mais antiga saiu");
        assert!(p.liberacao_valida(&chave(MAX_LIBERACOES), agora));
    }

    #[tokio::test]
    async fn regra_sempre_permitir_aprova_sozinha() {
        let p = Ponte::nova(store().await);
        let e = execucao();
        let Aberto::Pendente(id) = p
            .abrir(&e, &[chamada("email.enviar")], |_| {
                Some(Efeito::EscritaExterna)
            })
            .await
            .unwrap()
        else {
            panic!()
        };
        p.store
            .decide(&id, ApprovalDecision::AllowAlways, None)
            .await
            .unwrap();
        p.decidido_na_caixa(&id, ApprovalDecision::AllowAlways, None);
        let r = p
            .abrir(&e, &[chamada("email.enviar")], |_| {
                Some(Efeito::EscritaExterna)
            })
            .await
            .unwrap();
        assert!(matches!(r, Aberto::AprovadoPorRegra(_)), "{r:?}");
    }
}
