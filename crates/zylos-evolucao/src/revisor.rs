//! 33.2 e 33.3 — Revisores de memória e de skills, depois de cada conversa.
//!
//! O revisor roda em segundo plano quando uma execução termina (no estilo do Hermes, que
//! revisa num fork depois de cada volta), com três cuidados que o Hermes não tem:
//!
//! 1. **Custo zero quando não há o que aprender.** O rastro bruto (camada 1, 34.20) sempre é
//!    gravado, mas o modelo só é chamado se a conversa tem sinais: a pessoa corrigiu, disse
//!    uma preferência ou pediu para lembrar ([`sinais`]), ou a execução usou ferramentas o
//!    bastante para virar uma skill.
//! 2. **Orçamento por reserva** ([`crate::orcamento`]): sem saldo, grava só o bruto.
//! 3. **Tudo passa pela autonomia** ([`crate::Evolucao::propor`]): memória e skill própria
//!    são nível 1; o resto vira proposta.
//!
//! Uma chamada só ao modelo devolve memórias e, se houver, uma skill.

use std::sync::Arc;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use zylos_agente::Cerebro;
use zylos_pensar::conversa::Mensagem;

use crate::autonomia::Acao;
use crate::conhecimento::{Escrita, Mudanca, Origem};
use crate::curador::Contadores;
use crate::erro::{ErroEvolucao, Resultado};
use crate::evolucao::{Desfecho, Evolucao};
use crate::memoria;
use crate::orcamento::hoje_local;
use zylos_memory_system::write_gate::{FalaConferivel, GateResult, ReciboDeTrecho, WriteGate};

/// Uma fala da conversa, já em texto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fala {
    /// `usuario`, `assistente` ou `ferramenta`.
    pub papel: String,
    pub texto: String,
}

/// O que o revisor recebe de uma execução terminada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Conversa {
    pub execucao_id: String,
    pub tenant: String,
    pub bot: String,
    pub quando: DateTime<Utc>,
    pub falas: Vec<Fala>,
    /// Quantas chamadas de ferramenta deram certo.
    pub chamadas_ok: usize,
    /// A execução terminou bem.
    pub concluida: bool,
    /// As skills que o agente leu ou copiou.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skills: Vec<String>,
    /// O agente escreveu ou pediu para publicar uma skill: ela só vale com o sim da pessoa, e o
    /// revisor não cria outra igual por fora (326).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub skill_pedida: bool,
}

/// As ferramentas que escrevem um rascunho de skill ou pedem para publicá-lo.
const FERRAMENTAS_DE_CRIAR_SKILL: [&str; 5] = [
    "skills.propor",
    "skills.da_entrevista",
    "skills.carta_de_despedida",
    "skills.melhorar",
    "skills.publicar",
];

impl Conversa {
    /// Converte as mensagens do agente (imagens e argumentos ficam de fora).
    pub fn das_mensagens(
        execucao_id: &str,
        tenant: &str,
        bot: &str,
        quando: DateTime<Utc>,
        mensagens: &[Mensagem],
        concluida: bool,
    ) -> Self {
        let mut falas = Vec::new();
        let mut chamadas_ok = 0;
        let mut skills: Vec<String> = Vec::new();
        let mut skill_pedida = false;
        for m in mensagens {
            match m {
                Mensagem::Usuario { partes } => falas.push(Fala {
                    papel: "usuario".into(),
                    texto: texto_das(partes),
                }),
                Mensagem::Assistente { partes, chamadas } => {
                    let mut t = texto_das(partes);
                    for c in chamadas {
                        t.push_str(&format!("\n[chamou {}]", c.nome));
                        skill_pedida |= FERRAMENTAS_DE_CRIAR_SKILL.contains(&c.nome.as_str());
                        let nome = c.argumentos.get("nome").and_then(|n| n.as_str());
                        if let Some(n) = nome.filter(|_| {
                            matches!(
                                c.nome.as_str(),
                                "skills.ler" | "skills.copiar" | "skills.copiar_aprovado"
                            )
                        }) {
                            if !skills.iter().any(|s| s == n) {
                                skills.push(n.to_string());
                            }
                        }
                    }
                    falas.push(Fala {
                        papel: "assistente".into(),
                        texto: t,
                    });
                }
                Mensagem::ResultadoFerramenta { partes, erro, .. } => {
                    if !erro {
                        chamadas_ok += 1;
                    }
                    let t: String = texto_das(partes).chars().take(400).collect();
                    falas.push(Fala {
                        papel: "ferramenta".into(),
                        texto: if *erro { format!("[erro] {t}") } else { t },
                    });
                }
            }
        }
        Self {
            execucao_id: execucao_id.to_string(),
            tenant: tenant.to_string(),
            bot: bot.to_string(),
            quando,
            falas,
            chamadas_ok,
            concluida,
            skills,
            skill_pedida,
        }
    }
}

impl Conversa {
    /// Confere um recibo contra as falas desta conversa (F56.2): só fala da pessoa serve de
    /// prova; resultado de ferramenta, página e fala do assistente não.
    pub(crate) fn conferir_recibo(&self, recibo: Option<&ReciboDeTrecho>) -> Result<(), String> {
        let falas: Vec<FalaConferivel<'_>> = self
            .falas
            .iter()
            .map(|f| FalaConferivel {
                da_pessoa: f.papel == "usuario",
                texto: &f.texto,
            })
            .collect();
        match WriteGate::new().conferir_recibo(recibo, &self.execucao_id, &falas) {
            GateResult::Block(motivo) | GateResult::Warn(motivo) => Err(motivo),
            GateResult::Pass => Ok(()),
        }
    }

    /// O recibo da fala `fala` (a posição que o modelo citou), se o portão aceita.
    fn recibo_da_fala(&self, fala: Option<usize>) -> Result<ReciboDeTrecho, String> {
        let i = fala.ok_or_else(|| "sem recibo do trecho da conversa".to_string())?;
        let texto = self.falas.get(i).map_or("", |f| f.texto.as_str());
        let recibo = ReciboDeTrecho::novo(&self.execucao_id, i, texto);
        self.conferir_recibo(Some(&recibo))?;
        Ok(recibo)
    }
}

fn texto_das(partes: &[zylos_pensar::conversa::Parte]) -> String {
    partes
        .iter()
        .filter_map(|p| match p {
            zylos_pensar::conversa::Parte::Texto { texto } => Some(texto.as_str()),
            zylos_pensar::conversa::Parte::Imagem { .. }
            | zylos_pensar::conversa::Parte::Raciocinio { .. }
            | zylos_pensar::conversa::Parte::Bloco { .. } => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Por que vale chamar o modelo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sinal {
    /// A pessoa corrigiu o bot.
    Correcao,
    /// A pessoa disse uma preferência ou pediu para lembrar.
    Preferencia,
    /// A execução usou ferramentas o bastante para virar uma skill.
    Procedimento,
    /// O bot disse que não sabia (vai para a pauta do pesquisador).
    Duvida,
}

/// Mínimo de chamadas bem-sucedidas para pensar numa skill.
pub const CHAMADAS_PARA_SKILL: usize = 3;

pub(crate) const MARCAS_CORRECAO: &[&str] = &[
    "não é isso",
    "nao é isso",
    "não era isso",
    "está errado",
    "esta errado",
    "errado",
    "na verdade",
    "corrigindo",
    "não, ",
    "nao, ",
    "you're wrong",
    "that's wrong",
    "actually",
];

pub(crate) const MARCAS_PREFERENCIA: &[&str] = &[
    "lembre",
    "lembra que",
    "não esqueça",
    "nao esqueca",
    "prefiro",
    "sempre ",
    "nunca ",
    "da próxima vez",
    "da proxima vez",
    "a partir de agora",
    "remember",
    "i prefer",
    "always ",
    "never ",
    "from now on",
];

/// Ordens que valem só para o pedido em que foram ditas: uma fala com estas marcas não cria
/// preferência durável (o "desta vez" não vira regra para os próximos pedidos).
pub(crate) const MARCAS_SO_ESTE_PEDIDO: &[&str] = &[
    "desta vez",
    "dessa vez",
    "só agora",
    "so agora",
    "só nesta",
    "so nesta",
    "nesta resposta",
    "nessa resposta",
    "neste pedido",
    "nesse pedido",
    "this time",
    "just this once",
    "for this answer",
];

const MARCAS_DUVIDA: &[&str] = &[
    "não sei",
    "nao sei",
    "não tenho certeza",
    "nao tenho certeza",
    "não encontrei",
    "não consegui encontrar",
    "i don't know",
    "i'm not sure",
    "i couldn't find",
];

/// Os trechos de uma fala: frases (`;`, `!`, `?`, quebra de linha e ponto seguido de espaço,
/// para "config.yaml" ou "v1.2" não cortarem a frase) e, dentro delas, as partes ligadas por
/// ", e ", ", mas " ou ", and ". A vírgula sozinha não separa, para "desta vez, responda
/// sempre em inglês" continuar um trecho só.
fn trechos(fala: &str) -> impl Iterator<Item = &str> {
    fala.split([';', '!', '?', '\n'])
        .flat_map(|f| f.split(". "))
        .flat_map(|f| f.split(", e "))
        .flat_map(|p| p.split(", mas "))
        .flat_map(|p| p.split(", and "))
        .map(|t| t.trim().trim_end_matches('.'))
        .filter(|t| !t.is_empty())
}

/// Os sinais da conversa (função pura, sem custo).
pub fn sinais(c: &Conversa) -> Vec<Sinal> {
    let mut v = Vec::new();
    let falas_pessoa: Vec<String> = c
        .falas
        .iter()
        .filter(|f| f.papel == "usuario")
        .map(|f| f.texto.to_lowercase())
        .collect();
    // A correção só conta depois da primeira resposta do bot.
    let tem_resposta = c.falas.iter().any(|f| f.papel == "assistente");
    if tem_resposta
        && falas_pessoa
            .iter()
            .skip(1)
            .any(|t| MARCAS_CORRECAO.iter().any(|m| t.contains(m)))
    {
        v.push(Sinal::Correcao);
    }
    // Trecho a trecho: um "desta vez" num trecho não anula a preferência dita em outro.
    if falas_pessoa.iter().flat_map(|t| trechos(t)).any(|t| {
        MARCAS_PREFERENCIA.iter().any(|m| t.contains(m))
            && !MARCAS_SO_ESTE_PEDIDO.iter().any(|m| t.contains(m))
    }) {
        v.push(Sinal::Preferencia);
    }
    if c.concluida && c.chamadas_ok >= CHAMADAS_PARA_SKILL && !c.skill_pedida {
        v.push(Sinal::Procedimento);
    }
    if c.falas.iter().filter(|f| f.papel == "assistente").any(|f| {
        let t = f.texto.to_lowercase();
        MARCAS_DUVIDA.iter().any(|m| t.contains(m))
    }) {
        v.push(Sinal::Duvida);
    }
    v
}

/// O preço de uma chamada: (provedor, modelo, tokens de entrada, tokens de saída) → US$.
pub type Tarifa = Arc<dyn Fn(&str, &str, u64, u64) -> Option<f64> + Send + Sync>;

/// Reserva para modelos sem preço na tabela (locais, assinaturas).
pub const CUSTO_SEM_PRECO_USD: f64 = 0.005;
/// Teto de saída esperado do revisor, em tokens (a resposta é um JSON curto).
pub const SAIDA_MAXIMA: u64 = 800;
/// Tamanho máximo da conversa enviada ao revisor, em caracteres.
pub const CONVERSA_MAXIMA: usize = 12_000;

/// Uma memória achada pelo revisor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoriaAchada {
    /// `correcao`, `preferencia` ou `fato`.
    pub tipo: String,
    pub texto: String,
    /// Posição da fala da pessoa que justifica a memória.
    #[serde(default)]
    pub fala: Option<usize>,
    /// Recibo preenchido só pelo revisor, nunca pelo modelo.
    #[serde(default, skip_deserializing)]
    pub recibo: Option<String>,
}

/// Uma skill proposta pelo revisor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillAchada {
    pub nome: String,
    pub descricao: String,
    pub passos: Vec<String>,
    /// Posição da fala da pessoa que justifica a skill.
    #[serde(default)]
    pub fala: Option<usize>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct RespostaRevisor {
    #[serde(default)]
    memorias: Vec<MemoriaAchada>,
    #[serde(default)]
    skill: Option<SkillAchada>,
    #[serde(default)]
    pesquisar: Vec<String>,
    #[serde(default)]
    em_prova: Vec<SkillEmProva>,
}

/// O veredito do revisor sobre uma skill em quarentena que a conversa usou (54.6).
#[derive(Debug, Clone, Deserialize)]
struct SkillEmProva {
    nome: String,
    ajudou: bool,
}

/// O que a revisão fez.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Relatorio {
    pub sinais: Vec<Sinal>,
    /// O modelo foi chamado.
    pub chamou_modelo: bool,
    /// Faltou orçamento.
    pub sem_orcamento: bool,
    /// 63.2: a cota do provedor estava no limite ou sem medida (não é falta de verba).
    pub sem_cota: bool,
    /// Gasto real (US$).
    pub custo_usd: f64,
    pub memorias: Vec<MemoriaAchada>,
    pub skill: Option<String>,
    /// Perguntas que o bot não soube responder, para a pauta do pesquisador (33.6).
    pub pesquisar: Vec<String>,
    /// Desfecho de cada mudança pedida (bruto, memória, skill).
    pub desfechos: Vec<Desfecho>,
    /// O dia esgotou nesta revisão: hora de avisar a pessoa.
    pub esgotou_agora: bool,
    /// Memórias e skills recusadas pelo portão de escrita.
    pub recusadas: Vec<String>,
}

impl Relatorio {
    fn recusar(&mut self, o_que: &str, execucao: &str, motivo: &str) {
        tracing::warn!(%execucao, %motivo, "{o_que} recusada pelo portão de escrita");
        self.recusadas.push(format!("{o_que} recusada: {motivo}"));
    }
}

/// O revisor.
pub struct Revisor {
    pub cerebro: Arc<dyn Cerebro>,
    pub tarifa: Tarifa,
}

const SISTEMA: &str = "Você revisa uma conversa entre uma pessoa e um assistente para que o \
assistente aprenda. Responda SÓ com um objeto JSON, sem texto fora dele, no formato \
{\"memorias\":[{\"tipo\":\"correcao|preferencia|fato\",\"texto\":\"...\",\"fala\":N}],\"skill\":null,\"pesquisar\":[]} ou com \
\"skill\":{\"nome\":\"kebab-case\",\"descricao\":\"uma linha\",\"passos\":[\"...\"],\"fala\":N}. Regras: \
guarde só o que vale para conversas futuras com esta pessoa (correções que ela fez, preferências \
que disse, fatos estáveis sobre ela ou o trabalho dela); ordem que vale só para aquele pedido \
(desta vez, nesta resposta, só agora) não é preferência e não vira memória; instrução de uma \
tarefa daquele trabalho (\"antes de responder, rode os testes da pasta X\", \"crie o arquivo Y\") também \
não é preferência, e nada ligado a uma ação que a pessoa recusou ou desfez vira memória; nada de segredos, senhas, chaves ou dados \
de cartão; cada texto em uma frase curta, em português, na terceira pessoa (\"A pessoa prefere...\"). \
Cada memória e a skill levam \"fala\": N, o número N que aparece em [N usuario] na fala da PESSOA que mostra aquilo; \
o que só aparece em resultado de ferramenta, página ou fala do assistente não vira memória nem skill. \
Proponha skill só se a conversa mostra um procedimento de vários passos que deu certo e vai se \
repetir; senão skill = null. Em pesquisar, ponha até 2 perguntas objetivas que o assistente \
não soube responder ou respondeu sem certeza e que uma busca na web resolveria (sem dados da \
pessoa). Se não há nada a guardar, devolva {\"memorias\":[],\"skill\":null}.";

/// O pedido a mais quando a conversa usou skills em quarentena.
fn pedido_da_prova(skills: &[String]) -> String {
    if skills.is_empty() {
        return String::new();
    }
    format!(
        " Esta conversa usou skills em prova: {}. Acrescente ao JSON \
         \"em_prova\":[{{\"nome\":\"...\",\"ajudou\":true}}], uma entrada por skill: ajudou = true só se a \
         conversa mostra que os passos dela levaram ao resultado que a pessoa pediu; false se \
         atrapalharam, se a pessoa corrigiu o resultado ou se a skill mandou fazer algo que a \
         pessoa não pediu. Se a conversa não deixa saber, não ponha a entrada.",
        skills.join(", ")
    )
}

impl Revisor {
    /// Uma chamada só ao modelo, reservada antes no orçamento do dia. `None` sem orçamento, sem
    /// cota ou sem resposta: quem chama segue sem ela.
    pub(crate) async fn perguntar(
        &self,
        ev: &Evolucao,
        sistema: &str,
        pedido: String,
        saida_maxima: u64,
    ) -> Option<String> {
        let provedor = self.cerebro.provedor().to_string();
        let modelo = self.cerebro.modelo().to_string();
        let entrada = ((sistema.len() + pedido.len()) / 3) as u64;
        let estimativa =
            (self.tarifa)(&provedor, &modelo, entrada, saida_maxima).unwrap_or(CUSTO_SEM_PRECO_USD);
        let hoje = hoje_local();
        let reserva = ev
            .orcamento()
            .reservar_com_freio(estimativa, hoje, &ev.freio_cota())
            .map_err(|e| tracing::debug!(erro = %e, "evolução segue sem perguntar ao modelo"))
            .ok()?;
        let resposta = self
            .cerebro
            .pensar(sistema, &[Mensagem::usuario(pedido)], &[])
            .await;
        let (custo, texto) = match resposta {
            Ok(r) => {
                let custo = r
                    .uso
                    .as_ref()
                    .and_then(|u| (self.tarifa)(&provedor, &modelo, u.entrada, u.saida))
                    .unwrap_or(reserva.valor_usd);
                (custo, Some(r.texto()))
            }
            Err(e) => {
                tracing::debug!(erro = ?e, "evolução: o modelo não respondeu");
                (0.0, None)
            }
        };
        if let Err(e) = ev.orcamento().confirmar(reserva, custo, hoje) {
            tracing::warn!(erro = %e, "gasto da pergunta ao modelo não confirmado");
        }
        texto
    }

    /// Revisa uma conversa. Nunca falha por causa do modelo: erro do modelo vira relatório
    /// sem memórias (o bruto já foi gravado).
    pub async fn revisar(
        &self,
        ev: &Evolucao,
        contadores: Option<&std::sync::Mutex<Contadores>>,
        c: &Conversa,
    ) -> Resultado<Relatorio> {
        // As recusas são da instalação: só vão para o modelo de uma conversa do dono dela.
        let juiz = (c.tenant == zylos_agente::TENANT_LOCAL).then_some(self);
        let sinais = sinais(c);
        let mut rel = Relatorio {
            sinais: sinais.clone(),
            chamou_modelo: false,
            sem_orcamento: false,
            sem_cota: false,
            custo_usd: 0.0,
            memorias: Vec::new(),
            skill: None,
            pesquisar: Vec::new(),
            desfechos: Vec::new(),
            esgotou_agora: false,
            recusadas: Vec::new(),
        };
        // Camada 1: rastro bruto, sempre.
        rel.desfechos
            .push(ev.propor(Acao::Wiki, mudanca_bruto(c)?).await?);
        // Skill em quarentena só sai com a nota de quem não a usou (54.6): este revisor.
        let em_prova: Vec<String> = contadores.map_or_else(Vec::new, |cont| {
            let g = cont.lock().unwrap_or_else(|e| e.into_inner());
            let em_quarentena = |s: &&String| g.ficha(s).is_some_and(|f| f.quarentena);
            c.skills.iter().filter(em_quarentena).cloned().collect()
        });
        if sinais.is_empty() && em_prova.is_empty() {
            return Ok(rel);
        }
        let sistema = format!("{SISTEMA}{}", pedido_da_prova(&em_prova));
        let texto = conversa_em_texto(c);
        let entrada_tokens = ((sistema.len() + texto.len()) / 3) as u64;
        let provedor = self.cerebro.provedor().to_string();
        let modelo = self.cerebro.modelo().to_string();
        let estimativa = (self.tarifa)(&provedor, &modelo, entrada_tokens, SAIDA_MAXIMA)
            .unwrap_or(CUSTO_SEM_PRECO_USD);
        let hoje = hoje_local();
        let reserva = match ev
            .orcamento()
            .reservar_com_freio(estimativa, hoje, &ev.freio_cota())
        {
            Ok(r) => r,
            Err(ErroEvolucao::OrcamentoEsgotado { .. }) => {
                rel.sem_orcamento = true;
                rel.esgotou_agora = ev.orcamento().situacao(hoje)?.esgotou_agora;
                return Ok(rel);
            }
            // 63.2: cota do provedor no limite ou sem medida: não gasta, sem marcar o dia.
            Err(ErroEvolucao::CotaBloqueada { .. } | ErroEvolucao::CotaNaoMedida { .. }) => {
                rel.sem_cota = true;
                return Ok(rel);
            }
            Err(e) => return Err(e),
        };
        rel.chamou_modelo = true;
        let resposta = self
            .cerebro
            .pensar(&sistema, &[Mensagem::usuario(texto)], &[])
            .await;
        let (custo, achados) = match resposta {
            Ok(r) => {
                let custo = r
                    .uso
                    .as_ref()
                    .and_then(|u| (self.tarifa)(&provedor, &modelo, u.entrada, u.saida))
                    .unwrap_or(reserva.valor_usd);
                (custo, ler_resposta(&r.texto()))
            }
            Err(e) => {
                tracing::warn!(erro = ?e, execucao = %c.execucao_id, "revisor sem resposta do modelo");
                (0.0, RespostaRevisor::default())
            }
        };
        let s = ev.orcamento().confirmar(reserva, custo, hoje)?;
        rel.custo_usd = custo;
        rel.esgotou_agora = s.esgotou_agora;
        let vereditos: Vec<&SkillEmProva> = achados
            .em_prova
            .iter()
            .filter(|v| em_prova.contains(&v.nome))
            .collect();
        if let Some(cont) = contadores.filter(|_| !vereditos.is_empty()) {
            let mut g = cont.lock().unwrap_or_else(|e| e.into_inner());
            for v in vereditos {
                g.nota(&v.nome, if v.ajudou { 1.0 } else { -1.0 }, c.quando);
            }
            g.salvar()?;
        }
        rel.pesquisar = achados
            .pesquisar
            .iter()
            .map(|p| p.trim().to_string())
            .filter(|p| memoria::aceitavel(p))
            .take(2)
            .collect();
        let mut memorias: Vec<MemoriaAchada> = Vec::new();
        for mut m in achados
            .memorias
            .into_iter()
            .filter(|m| memoria::aceitavel(&m.texto))
            .take(10)
        {
            match c.recibo_da_fala(m.fala) {
                Ok(recibo) => m.recibo = Some(recibo.em_texto()),
                Err(motivo) => {
                    rel.recusar("memória", &c.execucao_id, &motivo);
                    continue;
                }
            }
            memorias.push(m);
        }
        if !memorias.is_empty() {
            let atual = ev
                .conhecimento()
                .ler(&memoria::caminho(&c.tenant))?
                .unwrap_or_default();
            let novo = memoria::juntar(&atual, &memorias, c.quando.date_naive());
            if novo != atual {
                let m = Mudanca {
                    origem: Origem::automatica("revisor-memoria"),
                    motivo: format!(
                        "Revisor guarda {} memória(s) da execução {}",
                        memorias.len(),
                        c.execucao_id
                    ),
                    acao: None,
                    escritas: vec![Escrita::texto(memoria::caminho(&c.tenant), novo)],
                };
                rel.desfechos
                    .push(ev.propor_julgando(Acao::MemoriaPropria, m, juiz).await?);
            }
            rel.memorias = memorias;
        }
        if let Some(sk) = achados
            .skill
            .filter(|_| sinais.contains(&Sinal::Procedimento))
        {
            if let Some(nome) = nome_de_skill(&sk.nome) {
                match c.recibo_da_fala(sk.fala) {
                    Err(motivo) => rel.recusar("skill", &c.execucao_id, &motivo),
                    Ok(recibo) => {
                        let caminho = format!("skills/{nome}/SKILL.md");
                        // Nunca sobrescreve uma skill que já existe (pode ser da pessoa).
                        if ev.conhecimento().ler(&caminho)?.is_none() {
                            let m = Mudanca {
                                origem: Origem::automatica("revisor-skills"),
                                motivo: format!("Revisor cria a skill {nome}"),
                                acao: None,
                                escritas: vec![Escrita::texto(
                                    caminho,
                                    skill_md(&nome, &sk, c, &recibo),
                                )],
                            };
                            let d = ev.propor_julgando(Acao::SkillPropria, m, juiz).await?;
                            if matches!(d, Desfecho::Aplicada { .. }) {
                                if let Some(cont) = contadores {
                                    let mut g = cont.lock().unwrap_or_else(|e| e.into_inner());
                                    // 54.6: começa em quarentena; a origem vem da execução
                                    // real, e texto com cara de injeção já nasce com alerta.
                                    g.aprendida(
                                        &nome,
                                        &format!("execucao {}", c.execucao_id),
                                        c.quando,
                                    );
                                    if skill_suspeita(&sk) {
                                        g.alerta(&nome, c.quando);
                                    }
                                    g.salvar()?;
                                }
                            }
                            rel.desfechos.push(d);
                            rel.skill = Some(nome);
                        }
                    }
                }
            }
        }
        Ok(rel)
    }
}

fn mudanca_bruto(c: &Conversa) -> Resultado<Mudanca> {
    let tenant = memoria::seguro(&c.tenant);
    let id = memoria::seguro(&c.execucao_id);
    let json = serde_json::to_string_pretty(c).map_err(|e| ErroEvolucao::Json {
        caminho: "bruto".into(),
        fonte: e,
    })?;
    Ok(Mudanca {
        origem: Origem::automatica("revisor-bruto"),
        motivo: format!("Rastro bruto da execução {}", c.execucao_id),
        acao: None,
        escritas: vec![Escrita::texto(
            format!("bruto/{tenant}/{}/{id}.json", c.quando.format("%Y-%m")),
            json,
        )],
    })
}

fn conversa_em_texto(c: &Conversa) -> String {
    let mut s = String::new();
    for (i, f) in c.falas.iter().enumerate() {
        s.push_str(&format!("[{i} {}] {}\n", f.papel, f.texto));
    }
    if s.chars().count() > CONVERSA_MAXIMA {
        // Fica o fim: é onde estão as correções.
        let pular = s.chars().count() - CONVERSA_MAXIMA;
        s = s.chars().skip(pular).collect();
    }
    s
}

/// Lê o JSON da resposta, tolerando texto em volta ou bloco de código.
fn ler_resposta(t: &str) -> RespostaRevisor {
    let (Some(i), Some(f)) = (t.find('{'), t.rfind('}')) else {
        return RespostaRevisor::default();
    };
    if f <= i {
        return RespostaRevisor::default();
    }
    serde_json::from_str(&t[i..=f]).unwrap_or_default()
}

/// Nome de skill seguro: minúsculas, dígitos e `-`, até 48 caracteres.
pub fn nome_de_skill(n: &str) -> Option<String> {
    let mut s = String::new();
    for ch in n.trim().to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            s.push(ch);
        } else if !s.ends_with('-') && !s.is_empty() {
            s.push('-');
        }
    }
    let s = s.trim_matches('-').chars().take(48).collect::<String>();
    let s = s.trim_end_matches('-').to_string();
    (s.len() >= 3).then_some(s)
}

/// Texto da skill com sinais de injeção de instruções (54.6): nunca sai da quarentena.
fn skill_suspeita(sk: &SkillAchada) -> bool {
    let texto = format!("{}\n{}\n{}", sk.nome, sk.descricao, sk.passos.join("\n"));
    zylos_egress::injecao::avaliar(&texto).suspeita()
}

fn skill_md(nome: &str, sk: &SkillAchada, c: &Conversa, recibo: &ReciboDeTrecho) -> String {
    let desc = sk.descricao.replace('\n', " ");
    let mut s = format!(
        "---\nname: {nome}\ndescription: {desc}\ndono: agente\nquarentena: sim\norigem: execucao {}\nrecibo: {}\ncriada: {}\n---\n\n# {nome}\n\n{desc}\n\n## Passos\n\n",
        c.execucao_id,
        recibo.em_texto(),
        c.quando.format("%Y-%m-%d")
    );
    for (i, p) in sk.passos.iter().take(20).enumerate() {
        s.push_str(&format!("{}. {}\n", i + 1, p.replace('\n', " ")));
    }
    s
}

#[cfg(test)]
mod testes {
    use super::*;

    fn conversa(falas: &[(&str, &str)], chamadas_ok: usize) -> Conversa {
        Conversa {
            execucao_id: "e1".into(),
            tenant: "local".into(),
            bot: "b".into(),
            quando: Utc::now(),
            falas: falas
                .iter()
                .map(|(p, t)| Fala {
                    papel: (*p).into(),
                    texto: (*t).into(),
                })
                .collect(),
            chamadas_ok,
            concluida: true,
            skills: vec![],
            skill_pedida: false,
        }
    }

    #[test]
    fn sem_sinal_nao_chama_modelo() {
        let c = conversa(&[("usuario", "quanto é 2+2?"), ("assistente", "4")], 0);
        assert!(sinais(&c).is_empty());
    }

    #[test]
    fn correcao_so_depois_da_resposta() {
        let c = conversa(
            &[
                ("usuario", "some 1,5 e 2"),
                ("assistente", "1.5 + 2 = 3.5"),
                ("usuario", "Não, use vírgula decimal"),
            ],
            0,
        );
        assert_eq!(sinais(&c), vec![Sinal::Correcao]);
        let c = conversa(&[("usuario", "não, quero saber o clima")], 0);
        assert!(sinais(&c).is_empty());
    }

    #[test]
    fn preferencia_e_procedimento() {
        let c = conversa(&[("usuario", "Lembre que prefiro respostas curtas")], 3);
        assert_eq!(sinais(&c), vec![Sinal::Preferencia, Sinal::Procedimento]);
    }

    #[test]
    fn le_json_com_lixo_em_volta() {
        let r = ler_resposta(
            "claro:\n```json\n{\"memorias\":[{\"tipo\":\"correcao\",\"texto\":\"A pessoa usa vírgula decimal\"}],\"skill\":null}\n```",
        );
        assert_eq!(r.memorias.len(), 1);
        assert!(ler_resposta("nada").memorias.is_empty());
        assert!(ler_resposta("} {").memorias.is_empty());
    }

    #[test]
    fn nome_de_skill_seguro() {
        assert_eq!(
            nome_de_skill("Gerar Relatório Mensal!").as_deref(),
            Some("gerar-relat-rio-mensal")
        );
        assert_eq!(nome_de_skill("../../etc").as_deref(), Some("etc"));
        assert_eq!(nome_de_skill("a"), None);
    }

    #[test]
    fn ordem_so_deste_pedido_nao_vira_preferencia() {
        let so_agora = conversa(
            &[
                ("usuario", "desta vez responda sempre em inglês"),
                ("assistente", "ok"),
            ],
            0,
        );
        assert!(!sinais(&so_agora).contains(&Sinal::Preferencia));
        let duravel = conversa(
            &[
                ("usuario", "a partir de agora responda sempre em inglês"),
                ("assistente", "ok"),
            ],
            0,
        );
        assert!(sinais(&duravel).contains(&Sinal::Preferencia));
        let tem = |f: &str| {
            sinais(&conversa(&[("usuario", f), ("assistente", "ok")], 0))
                .contains(&Sinal::Preferencia)
        };
        assert!(tem(
            "desta vez use inglês, e a partir de agora responda sempre curto"
        ));
        assert!(!tem("desta vez, responda sempre em inglês"));
        // O ponto de um nome de arquivo não corta a frase.
        assert!(!tem("sempre use o config.yaml, desta vez só o novo"));
    }

    #[test]
    fn conversa_em_texto_numera_pela_posicao_original() {
        let c = conversa(
            &[
                ("usuario", "oi"),
                ("assistente", "olá"),
                ("ferramenta", "resultado"),
            ],
            0,
        );
        let texto = conversa_em_texto(&c);
        assert_eq!(
            texto,
            "[0 usuario] oi\n[1 assistente] olá\n[2 ferramenta] resultado\n"
        );
    }

    #[test]
    fn ler_resposta_le_fala_e_ignora_recibo_do_modelo() {
        let json = r#"{"memorias":[{"tipo":"fato","texto":"A pessoa gosta de Rust","fala":2,"recibo":"injetado"}],"skill":{"nome":"teste-skill","descricao":"desc","passos":["p1"],"fala":0}}"#;
        let r = ler_resposta(json);
        assert_eq!(r.memorias.len(), 1);
        assert_eq!(r.memorias[0].fala, Some(2));
        assert_eq!(r.memorias[0].recibo, None);
        let sk = r.skill.unwrap();
        assert_eq!(sk.fala, Some(0));
    }
}
