//! Estado de uma execução, limites, passos, gasto e eventos.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::nao_duravel::NaoDuravel;
use zylos_pensar::bots::{ModoEspaco, SecaoAprovacao, SecaoLimites};
use zylos_pensar::conversa::{ChamadaFerramenta, Mensagem, UsoConversa};

/// Limites de uma execução.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Limites {
    /// Voltas do modelo.
    pub max_passos: u32,
    /// Tempo ativo (não conta a espera por aprovação).
    pub max_segundos: u64,
    /// Sem tabela de preços, só passos e tempo valem.
    pub max_custo_usd: Option<f64>,
    /// Ao chegar a 80% deste tamanho estimado, os resultados antigos são compactados.
    pub max_tokens_contexto: u32,
    /// Chamadas de leitura que podem rodar ao mesmo tempo.
    pub max_chamadas_paralelas: u8,
    /// Resultado de ferramenta maior que isto é cortado.
    pub max_caracteres_resultado: usize,
    /// Sem juiz de objetivo (F32.3): só quando quem chama pede (`LimitesPedidos`).
    pub sem_juiz_objetivo: bool,
    /// F71.44: tokens (entrada com cache, saída e os dos subagentes) que a execução pode gastar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u64>,
    /// Subagentes (`agente.delegar`) que a execução pode criar ao todo.
    pub max_subagentes: u32,
    /// F45.2: padrões absolutos (com `/`) que nenhuma ferramenta pode ler nesta execução.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub nao_carregar: Vec<String>,
}

/// Padrão de `max_subagentes`: folga para dividir uma tarefa grande sem deixar o modelo
/// abrir dezenas de filhas.
pub const MAX_SUBAGENTES_PADRAO: u32 = 10;

impl Default for Limites {
    fn default() -> Self {
        Limites {
            max_passos: 25,
            max_segundos: 600,
            max_custo_usd: None,
            max_tokens_contexto: 100_000,
            max_chamadas_paralelas: 4,
            max_caracteres_resultado: 20_000,
            sem_juiz_objetivo: false,
            max_tokens: None,
            max_subagentes: MAX_SUBAGENTES_PADRAO,
            nao_carregar: Vec::new(),
        }
    }
}

impl Limites {
    /// Aplica a seção `[limites]` do bot.
    pub fn com_bot(mut self, s: &SecaoLimites) -> Self {
        if let Some(n) = s.max_passos {
            self.max_passos = n;
        }
        if let Some(n) = s.max_segundos {
            self.max_segundos = n;
        }
        if s.max_custo_usd.is_some() {
            self.max_custo_usd = s.max_custo_usd;
        }
        if s.max_tokens.is_some() {
            self.max_tokens = s.max_tokens;
        }
        if let Some(n) = s.max_subagentes {
            self.max_subagentes = n;
        }
        self
    }

    /// Aplica limites pedidos na chamada, que só podem apertar os do bot.
    pub fn apertar(mut self, pedido: &LimitesPedidos) -> Self {
        if let Some(n) = pedido.max_passos {
            self.max_passos = self.max_passos.min(n);
        }
        if let Some(n) = pedido.max_segundos {
            self.max_segundos = self.max_segundos.min(n);
        }
        if let Some(c) = pedido.max_custo_usd {
            self.max_custo_usd = Some(self.max_custo_usd.map_or(c, |a| a.min(c)));
        }
        if let Some(t) = pedido.max_tokens {
            self.max_tokens = Some(self.max_tokens.map_or(t, |a| a.min(t)));
        }
        self.sem_juiz_objetivo |= pedido.sem_juiz_objetivo;
        self.nao_carregar
            .extend(pedido.nao_carregar.iter().cloned());
        self
    }
}

/// Limites opcionais que quem chama pode pedir.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LimitesPedidos {
    pub max_passos: Option<u32>,
    pub max_segundos: Option<u64>,
    pub max_custo_usd: Option<f64>,
    /// F71.44: teto de tokens da execução.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u64>,
    /// Pula o juiz de objetivo (F32.3) nesta execução. Para fluxos que já têm a própria
    /// conferência e cuja resposta é texto, não ação: o plano forte/barato (F34.22) manda o
    /// bot forte revisar contra o "pronto quando". Também pula a conferência da resposta
    /// (68.15), pelo mesmo motivo.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sem_juiz_objetivo: bool,
    /// F45.2: padrões absolutos que nenhuma ferramenta pode ler nesta execução (só somam).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub nao_carregar: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoExecucao {
    Pendente,
    Rodando,
    AguardandoAprovacao,
    /// O modelo chamou `humano.perguntar` e espera a resposta.
    AguardandoResposta,
    /// 72.2: parou porque o livro de efeitos não gravou; espera o sim de uma pessoa.
    Travada,
    Concluida,
    Falhou,
    Cancelada,
}

impl EstadoExecucao {
    /// Parada à espera de uma pessoa (aprovação ou resposta).
    pub fn aguardando(self) -> bool {
        matches!(
            self,
            EstadoExecucao::AguardandoAprovacao
                | EstadoExecucao::AguardandoResposta
                | EstadoExecucao::Travada
        )
    }

    pub fn terminou(self) -> bool {
        matches!(
            self,
            EstadoExecucao::Concluida | EstadoExecucao::Falhou | EstadoExecucao::Cancelada
        )
    }
}

/// 72.2: a execução parou porque o livro de efeitos não gravou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Trava {
    pub chave: String,
    pub chamada: ChamadaFerramenta,
    pub fase: FaseTrava,
    pub erro: String,
    /// O resultado que não foi gravado (`efeitos::resultado_para_json`), para gravar quando o
    /// livro voltar. Só na fase `Resultado`, e só quando dá certeza sobre o efeito.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resultado: Option<Value>,
}

/// `Reivindicacao`: a ferramenta não rodou. `Resultado`: rodou e o resultado não foi gravado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FaseTrava {
    Reivindicacao,
    Resultado,
}

/// Por que a execução terminou (ou parou).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MotivoFim {
    /// O modelo respondeu sem pedir ferramenta.
    Resposta,
    LimitePassos,
    LimiteTempo,
    Orcamento,
    /// A mesma chamada repetida 5 vezes seguidas.
    Repeticao,
    Cancelada,
    ErroProvedor,
    /// O modelo recusou a tarefa.
    Recusa,
    /// O modelo terminou sem escrever resposta, mesmo depois de lembrado.
    RespostaVazia,
    /// O juiz de objetivo (F32.3) não achou evidência para a conclusão, depois de devolver a
    /// resposta ao modelo.
    SemEvidencia,
    /// A resposta final não saiu no formato pedido (F37.10), mesmo depois de devolvida.
    FormatoInvalido,
    /// O avaliador do `/objetivo` (F37.8) concluiu que a condição não pode ser cumprida.
    ObjetivoImpossivel,
    /// A condição do `/objetivo` (F37.8) não foi cumprida no número máximo de voltas.
    ObjetivoNaoCumprido,
    /// A resposta foi cortada no limite de tokens de saída, mesmo depois de o modelo ser
    /// avisado (F39.3).
    Truncada,
    /// F40.3: o modelo quis encerrar depois de mudar arquivos sem rodar `testes.rodar` verde
    /// (ou sem mudar nada, com `exigir_mudanca`), mesmo depois dos avisos.
    SemVerificacao,
    /// F38.9: o modelo quis encerrar sem a entrega declarada existir, mesmo depois dos avisos.
    SemEntrega,
    /// F56.16: chamadas demais com identificadores que não existem (o modelo estava chutando).
    IdsInventados,
    /// F56.16: voltas de leitura seguidas sem nenhum fato novo.
    SemProgresso,
    /// F56.16: a pessoa assumiu a tela (navegador/desktop) que o bot ia usar.
    HumanoAssumiu,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoPasso {
    Pensamento,
    Ferramenta,
    Aprovacao,
    Compactacao,
    /// Avisos de outros agentes da mesma pasta entregues ao modelo (F34.3).
    Coordenacao,
    /// O juiz de objetivo conferiu a resposta final contra as evidências (F32.3).
    Verificacao,
    /// Ganchos do dono rodaram fora de uma ferramenta (F37.3): fim de turno, compactação,
    /// início e fim, pedido de aprovação.
    Gancho,
    /// O modo de permissão mudou (37.4): `{de, para, quem}`.
    Modo,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Passo {
    pub numero: u32,
    pub tipo: TipoPasso,
    pub inicio: DateTime<Utc>,
    pub fim: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uso: Option<UsoConversa>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custo_usd: Option<f64>,
    pub detalhe: Value,
}

impl Passo {
    /// O detalhe tipado, se for passo de ferramenta (ver [`DetalheFerramenta`]).
    pub fn ferramenta(&self) -> Option<DetalheFerramenta> {
        (self.tipo == TipoPasso::Ferramenta)
            .then(|| DetalheFerramenta::de(&self.detalhe))
            .flatten()
    }

    /// O detalhe tipado, se for passo de verificação (ver [`DetalheVerificacao`]).
    pub fn verificacao(&self) -> Option<DetalheVerificacao> {
        (self.tipo == TipoPasso::Verificacao).then(|| DetalheVerificacao::de(&self.detalhe))
    }
}

/// O que outros módulos leem do detalhe de um passo de ferramenta, com tipo (desembaraço C2):
/// o laço escreve por aqui e quem lê (placares, rastro, skills, gateway) não fareja chaves.
/// O JSON guardado tem as mesmas chaves de antes; as que só a tela lê seguem soltas no
/// detalhe. Campo opcional com valor estranho (dado antigo) vira `None`, não erro.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DetalheFerramenta {
    #[serde(default)]
    pub id_chamada: String,
    pub nome: String,
    #[serde(default)]
    pub argumentos: Value,
    #[serde(default)]
    pub erro: bool,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "ou_nada"
    )]
    pub duracao_s: Option<f64>,
    /// Passo do programa (code mode) que fez esta chamada.
    #[serde(default, skip_serializing_if = "Value::is_null")]
    pub pai: Value,
    /// Qual versão de skill a chamada usou (F40.9).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "ou_nada"
    )]
    pub skill: Option<SkillUsada>,
    /// Veredito dos testes, quando a ferramenta roda testes.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "ou_nada"
    )]
    pub passou: Option<bool>,
    /// O endereço que a chamada leu ou criou (`Comuns::url`), ex.: o PR de
    /// `github.abrir_pr`.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "ou_nada"
    )]
    pub url: Option<String>,
    /// Execução filha que a chamada abriu (`agente.delegar`).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "ou_nada"
    )]
    pub execucao_filha: Option<String>,
    /// O que a governança decidiu, quando não foi só liberar.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "ou_nada"
    )]
    pub egress: Option<crate::governanca::Decisao>,
    /// Bytes que a ferramenta produziu e que foram ao modelo (44.7).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "ou_nada"
    )]
    pub bytes: Option<crate::economia_ferramentas::Bytes>,
}

/// Nome e versão de uma skill usada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillUsada {
    pub nome: String,
    pub versao: String,
}

impl DetalheFerramenta {
    /// Lê o detalhe guardado; `None` se nem o nome da ferramenta está lá.
    pub fn de(detalhe: &Value) -> Option<Self> {
        serde_json::from_value(detalhe.clone()).ok()
    }

    /// O JSON do detalhe (base para as chaves que só a tela lê).
    pub fn json(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }

    /// A governança barrou a chamada?
    pub fn barrada(&self) -> bool {
        self.egress
            .as_ref()
            .is_some_and(|d| matches!(d.veredito, crate::governanca::Veredito::Bloquear { .. }))
    }
}

/// O que um passo de verificação registrou, com tipo (desembaraço C2).
#[derive(Debug, Clone, PartialEq)]
pub enum DetalheVerificacao {
    /// O juiz de objetivo ou o verificador deu o veredito.
    Juiz {
        juiz: String,
        veredito: Option<crate::objetivo::Veredito>,
    },
    /// A verificação antes de encerrar (F40.3) mandou continuar.
    AntesDeEncerrar,
    /// Outra conferência (formato, condição de parada...).
    Outra,
}

impl DetalheVerificacao {
    pub fn de(d: &Value) -> Self {
        if let Some(juiz) = d["juiz"].as_str() {
            return DetalheVerificacao::Juiz {
                juiz: juiz.to_string(),
                veredito: serde_json::from_value(d["resultado"].clone()).ok(),
            };
        }
        if !d["antes_de_encerrar"].is_null() {
            return DetalheVerificacao::AntesDeEncerrar;
        }
        DetalheVerificacao::Outra
    }

    /// Esta verificação pegou uma conclusão sem evidência?
    pub fn recusou(&self) -> bool {
        match self {
            DetalheVerificacao::Juiz { veredito, .. } => {
                veredito.as_ref().is_some_and(|v| !v.comprovado())
            }
            DetalheVerificacao::AntesDeEncerrar => true,
            DetalheVerificacao::Outra => false,
        }
    }
}

/// Campo opcional: valor que não casa com o tipo vira `None` (dado antigo não derruba a leitura).
fn ou_nada<'de, D, T>(d: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::de::DeserializeOwned,
{
    let v = Value::deserialize(d)?;
    Ok(serde_json::from_value(v).ok())
}

/// O que a execução já gastou.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Gasto {
    pub tokens_entrada: u64,
    pub tokens_saida: u64,
    pub tokens_cache_lido: u64,
    pub tokens_cache_escrito: u64,
    /// Toda a entrada lida pelo modelo, com o cache (base da taxa de acerto do cache).
    #[serde(default)]
    pub tokens_entrada_total: u64,
    /// `None` enquanto nenhum passo teve preço conhecido.
    pub custo_usd: Option<f64>,
    pub chamadas_modelo: u32,
    pub chamadas_ferramenta: u32,
    /// Tempo ativo acumulado (sem a espera por aprovação).
    pub segundos_ativos: f64,
    /// Parte do `custo_usd` que veio de ferramentas pagas (F35.2).
    #[serde(default)]
    pub custo_ferramentas_usd: f64,
    /// Tempo que esta execução passou esperando subagentes parados à espera de uma pessoa
    /// (aprovação ou resposta). Não conta no limite de tempo: a mãe não morre de prazo
    /// enquanto a filha espera alguém (B7).
    #[serde(default, skip_serializing_if = "e_zero")]
    pub segundos_esperando_subagentes: f64,
    /// Tempo parado esperando o provedor voltar (34.10). Também não conta no limite de tempo.
    #[serde(default, skip_serializing_if = "e_zero")]
    pub segundos_esperando_provedor: f64,
    /// Subagentes que esta execução já criou (conta para `max_subagentes`).
    #[serde(default, skip_serializing_if = "zero_u32")]
    pub subagentes: u32,
    /// Tokens que os subagentes gastaram (F71.44): contam no teto, não nas contas do pai.
    #[serde(default, skip_serializing_if = "zero_u64")]
    pub tokens_subagentes: u64,
    /// Chamadas ao modelo que saíram no modo rápido (F37.25), que custa mais.
    #[serde(default, skip_serializing_if = "e_zero_u32")]
    pub chamadas_rapidas: u32,
}

fn e_zero_u32(v: &u32) -> bool {
    *v == 0
}

fn e_zero(v: &f64) -> bool {
    *v == 0.0
}

fn zero_u32(v: &u32) -> bool {
    *v == 0
}

fn zero_u64(v: &u64) -> bool {
    *v == 0
}

impl Gasto {
    pub fn somar_uso(&mut self, u: &UsoConversa) {
        self.tokens_entrada += u.entrada;
        self.tokens_saida += u.saida;
        if u.rapido {
            self.chamadas_rapidas += 1;
        }
        self.tokens_cache_lido += u.cache_lido;
        self.tokens_cache_escrito += u.cache_escrito;
        self.tokens_entrada_total += u.entrada_total();
    }

    /// Todos os tokens que contam no teto (F71.44), com os dos subagentes.
    pub fn tokens(&self) -> u64 {
        self.tokens_entrada_total + self.tokens_saida + self.tokens_subagentes
    }

    /// Fração da entrada que veio do cache de prompt (F37.7); `None` sem entrada.
    pub fn taxa_cache(&self) -> Option<f64> {
        zylos_pensar::cache::taxa_acerto(
            self.tokens_entrada,
            self.tokens_cache_lido,
            self.tokens_cache_escrito,
        )
    }

    pub fn somar_custo(&mut self, c: f64) {
        self.custo_usd = Some(self.custo_usd.unwrap_or(0.0) + c);
    }

    /// O tempo parado que não conta no limite.
    fn segundos_esperando(&self) -> f64 {
        self.segundos_esperando_subagentes + self.segundos_esperando_provedor
    }

    /// Ponto de partida do relógio de uma volta do laço (ver [`Gasto::ativos_desde`]).
    pub fn base_relogio(&self) -> f64 {
        self.segundos_ativos + self.segundos_esperando()
    }

    /// Segundos ativos desde `base` (de [`Gasto::base_relogio`]) e `inicio`, sem o tempo que
    /// subagentes passaram esperando uma pessoa, nem o da espera pelo provedor, nesta volta.
    pub fn ativos_desde(&self, base: f64, inicio: std::time::Instant) -> f64 {
        (base + inicio.elapsed().as_secs_f64() - self.segundos_esperando()).max(0.0)
    }
}

/// Decisão humana sobre as chamadas pendentes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Decisao {
    pub aprovar: bool,
    #[serde(default)]
    pub motivo: Option<String>,
    #[serde(default)]
    pub quem: Option<String>,
    /// Resposta a `humano.perguntar` (com `aprovar: true`).
    #[serde(default)]
    pub resposta: Option<String>,
    /// Pedido de gasto (F35.2): quanto a pessoa aprovou, em dólares. Sem valor, vale a
    /// estimativa do pedido.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valor_usd: Option<f64>,
    /// Id do `PedidoHumano` que a pessoa viu. Sem ele, vale como antes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pedido: Option<String>,
    /// Veio de uma regra ou do prazo, não de uma pessoa: não vira desfecho do decisor (77.3).
    #[serde(skip)]
    pub automatica: bool,
}

/// Ver [`Execucao::declaracao`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeclaracaoPendente {
    pub id_chamada: String,
    /// Todas as chamadas da volta.
    pub chamadas: Vec<ChamadaFerramenta>,
}

/// O que pedir ao agente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PedidoExecucao {
    pub bot: String,
    /// Mensagem de sistema (a ALMA do bot).
    pub sistema: String,
    pub tarefa: String,
    /// Mensagens anteriores da conversa, se houver.
    #[serde(default)]
    pub historico: Vec<Mensagem>,
    #[serde(default)]
    pub limites: Limites,
    #[serde(default)]
    pub aprovacao: SecaoAprovacao,
    #[serde(default)]
    pub conversa_id: Option<String>,
    /// Modo do espaço de trabalho (`[espaco] modo`). Propagado do bot.toml para que o
    /// agente monte o armazém virtual correto sem precisar da definição completa do bot.
    #[serde(default)]
    pub espaco_modo: ModoEspaco,
}

/// De onde veio uma execução bifurcada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Origem {
    pub execucao_id: String,
    /// Quantos passos da original foram copiados.
    pub passo: u32,
}

/// Tenant do modo local, sem login.
pub const TENANT_LOCAL: &str = "local";
/// Dono do modo local, sem login.
pub const DONO_LOCAL: &str = "local:dono";

fn tenant_local() -> String {
    TENANT_LOCAL.into()
}

fn dono_local() -> String {
    DONO_LOCAL.into()
}

impl Serialize for Execucao {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        Execucao::serialize(&self.escondida(), s)
    }
}

impl<'de> Deserialize<'de> for Execucao {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Execucao::deserialize(d)
    }
}

/// Uma execução do agente, do pedido ao fim.
///
/// Escrita em JSON, sai sempre sem o que foi digitado em campo de senha (F78.7): `remote`
/// deixa o serde gerar só as funções, e o `Serialize` de verdade, abaixo, esconde antes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct Execucao {
    pub id: String,
    pub bot: String,
    /// Organização dona da execução (fase F16). No modo local é `local`.
    #[serde(default = "tenant_local")]
    pub tenant: String,
    /// Usuário dono da execução (`sub` do token). No modo local sem login é `local:dono`.
    #[serde(default = "dono_local")]
    pub dono: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversa_id: Option<String>,
    pub tarefa: String,
    pub estado: EstadoExecucao,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motivo_fim: Option<MotivoFim>,
    /// Texto final do modelo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resposta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub erro: Option<String>,
    /// A API pública tira o sistema da execução; sem padrão, o JSON dela não volta a ser lido.
    #[serde(default)]
    pub sistema: String,
    pub mensagens: Vec<Mensagem>,
    pub passos: Vec<Passo>,
    /// Chamadas à espera de aprovação.
    #[serde(default)]
    pub pendentes: Vec<ChamadaFerramenta>,
    pub limites: Limites,
    pub aprovacao: SecaoAprovacao,
    /// Modo do espaço de trabalho (`[espaco] modo`). Propagado do pedido para que o
    /// agente monte o armazém virtual correto sem precisar da definição completa do bot.
    #[serde(default)]
    pub espaco_modo: ModoEspaco,
    pub gasto: Gasto,
    pub criada_em: DateTime<Utc>,
    pub atualizada_em: DateTime<Utc>,
    /// Parada até no máximo esta hora, esperando o provedor voltar (34.10). Continua
    /// `Rodando`: se o zylos cair, ela volta com as outras.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub esperando_provedor_ate: Option<DateTime<Utc>>,
    /// Detecção de repetição: assinatura da última chamada e quantas vezes seguidas.
    #[serde(default)]
    pub ultima_assinatura: Option<String>,
    #[serde(default)]
    pub repeticoes: u32,
    /// 63.22: impressões das últimas voltas, para pegar o agente andando em círculo.
    #[serde(default)]
    pub circulo: crate::circulo::Circulo,
    /// Aviso de círculo esperando para ir ao modelo na próxima volta.
    #[serde(default)]
    pub aviso_circulo: Option<String>,
    /// Quantas vezes o juiz de objetivo recusou a conclusão (F32.3).
    #[serde(default)]
    pub rejeicoes_objetivo: u32,
    /// F40.3: o que mudou e o que foi testado (verificação antes de encerrar).
    #[serde(default, skip_serializing_if = "crate::pre_parada::Estado::vazio")]
    pub pre_parada: crate::pre_parada::Estado,
    /// F40.5: quantas vezes o verificador separado reprovou a conclusão (não zera).
    #[serde(default, skip_serializing_if = "contador_zero")]
    pub reprovacoes_verificador: u32,
    /// F40.1: chamadas de ferramenta seguidas que deram erro (zera no primeiro acerto).
    #[serde(default, skip_serializing_if = "contador_zero")]
    pub erros_seguidos: u32,
    /// F56.16: chamadas que deram erro de "id que não existe" nesta execução.
    #[serde(default, skip_serializing_if = "contador_zero")]
    pub ids_inventados: u32,
    /// Ids de chamada que o modelo já usou nesta execução (ver `crate::ids_chamada`). Vão para
    /// o checkpoint porque a compactação pode tirar as mensagens antigas da conversa.
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub ids_chamadas: std::collections::BTreeSet<String>,
    /// F61.2: respostas que prometiam agir sem agir (detector "promete e não faz").
    #[serde(default, skip_serializing_if = "crate::reforcos::Promessas::vazio")]
    pub promessas: crate::reforcos::Promessas,
    /// F56.16: resultados de leitura já vistos, para parar a busca sem fato novo.
    #[serde(skip)]
    pub progresso: crate::reforcos::Progresso,
    /// F40.10: quantas notas o catálogo da memória mostrou no início (0 = sem catálogo).
    #[serde(default, skip_serializing_if = "contador_zero")]
    pub catalogo_memoria: u32,
    /// F71.1: o que foi recuperado do trabalho anterior no arranque (o mesmo texto que o
    /// modelo recebeu) ou por que não deu. `None` = recuperação desligada.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recuperacao: Option<crate::recuperacao::Envelope>,
    /// F30: o code mode sob demanda já ligou nesta execução. Fica ligado mesmo depois de a
    /// compactação apagar o resultado grande ou o aviso que o ligaram.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub programa_ligado: bool,
    /// F37.2: arquivos de instrução do projeto (`ZYLOS.md`, `AGENTS.md`, `CLAUDE.md`, regras)
    /// que já entraram no contexto desta execução, pelo caminho canônico. Não repetem.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub instrucoes_carregadas: Vec<String>,
    /// F37.2: as instruções do começo (usuário e raiz) já foram para a mensagem de sistema.
    /// Uma bifurcação herda isto e não as põe de novo.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub instrucoes_iniciais: bool,
    /// Veio de um subagente (marca `ZYLOS_NINHADA`): só atribuição no rastro e no custo,
    /// não dá nem tira permissão.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub aninhada: bool,
    /// F37.2: as que entraram junto de um resultado de ferramenta (subpasta, regra por
    /// caminho). Somem daqui quando a compactação apaga esses resultados, e voltam no próximo
    /// toque.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub instrucoes_tocadas: Vec<String>,
    /// Assinaturas de chamadas já aprovadas nesta execução (ver `Perfil::assinatura`).
    #[serde(default)]
    pub aprovadas: Vec<String>,
    /// Chamadas desta volta liberadas pelo revisor automático (F32.2), por id, com o número
    /// do passo da decisão. Vale só para a chamada exata e só nesta volta: nunca entra em
    /// `aprovadas`, não vai para o checkpoint e some quando a pessoa decide.
    #[serde(skip)]
    pub liberadas_revisor: std::collections::HashMap<String, u32>,
    /// Chamadas já aprovadas que esperam a pessoa declarar algo. `pendentes` traz só a pergunta,
    /// no formato de `humano.perguntar`, que toda tela já sabe mostrar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declaracao: Option<DeclaracaoPendente>,
    /// O que a pessoa declarou nesta volta, por id da chamada (vazio = não declarou). Some
    /// quando as chamadas rodam: o modelo pode repetir um id na volta seguinte.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub declaracoes: std::collections::BTreeMap<String, String>,
    /// O que foi digitado em campo de senha, cartão ou código (F78.7). Só na memória: serve
    /// para esconder o valor em tudo o que se grava (ver `crate::valores_secretos`).
    #[serde(skip)]
    pub valores_secretos: Vec<String>,
    /// Orientações que já entraram na conversa (34.10): quem grava a execução apaga a linha
    /// delas na mesma transação.
    #[serde(skip)]
    pub orientacoes_recebidas: Vec<String>,
    /// Preenchido quando a execução foi bifurcada de outra.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origem: Option<Origem>,
    /// Execução que delegou esta (subagente).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pai_id: Option<String>,
    /// Worktree própria do subagente (F37.15, `isolar`): a pasta onde ele trabalha.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worktree: Option<crate::worktree::Worktree>,
    /// F58.2: afrouxamentos que estiveram ligados nesta execução (só cresce). Vazio = selo verde.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub contaminacoes: Vec<crate::contaminacoes::Contaminacao>,
    /// F70.7: os testes e os arquivos de resposta que já estavam na pasta antes do primeiro
    /// passo. Sem isto não dá para saber se o bot mexeu num teste alheio ou num que ele criou.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foto_espaco: Option<crate::julgamento::trapaca::Foto>,
    /// O plano que o agente escreveu com `plano.escrever`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plano: Vec<ItemPlano>,
    /// Por que cada chamada pendente pede aprovação, além da regra do bot (ex.: o egress
    /// achou um CPF). Chave: `id` da chamada. O cartão de aprovação mostra isto.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub motivos_aprovacao: std::collections::BTreeMap<String, Vec<String>>,
    /// Categorias de ferramentas que o modelo abriu com `ferramentas.abrir` (F25.2).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub categorias_abertas: Vec<String>,
    /// F52.3 ligada: ferramentas que não vão ao modelo nesta execução (sem uso no bot). Fica
    /// vazia se o modelo chamar uma delas.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ferramentas_podadas: Vec<String>,
    /// Estado compartilhado com o cliente AG-UI (CopilotKit `useCoAgent`, F25.1j): vem no
    /// `state` do pedido, o modelo lê e muda com `estado.atualizar`, e cada mudança sai num
    /// `STATE_DELTA`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estado_cliente: Option<Value>,
    /// Ferramentas que o cliente executa (as `tools` do pedido AG-UI). Quando o modelo chama
    /// uma, a execução termina com a chamada; o resultado volta no próximo pedido.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ferramentas_cliente: Vec<zylos_pensar::conversa::DefinicaoFerramenta>,
    /// `[programador]` do bot (F25.1l): o laço de testes e a revisão das edições.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programador: Option<zylos_pensar::bots::SecaoProgramador>,
    /// Onde o laço de testes está.
    #[serde(default, skip_serializing_if = "LacoTestes::vazio")]
    pub laco_testes: LacoTestes,
    /// O diff que cada edição pendente faria (chave: `id` da chamada). O cartão de
    /// aprovação mostra isto antes de qualquer arquivo mudar. Só vive na memória:
    /// o gateway refaz ao religar uma execução que espera aprovação.
    #[serde(skip)]
    pub previas: NaoDuravel<std::collections::BTreeMap<String, String>>,
    /// Impressão do conteúdo dos alvos de cada chamada pendente de aprovação (CÓRTEX C2),
    /// por id da chamada.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub alvos_aprovacao: std::collections::BTreeMap<String, String>,
    /// Provedor, modelo e poder das ferramentas na primeira volta (76.1). Depois de uma
    /// queda, a retomada só continua se a configuração atual for a mesma.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config_fixada: Option<crate::retomada_fixa::ConfigFixada>,
    /// Selo (sha256) dos argumentos de cada chamada pendente de aprovação (72.4),
    /// por id da chamada: recalculado antes de executar; diferente, nega.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub selos_aprovacao: std::collections::BTreeMap<String, String>,
    /// `[pesquisa]` do bot (F25.1d): a conferência das citações do relatório final.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pesquisa: Option<zylos_pensar::bots::SecaoPesquisa>,
    /// URLs lidas com `web.ler` nesta execução e nos subagentes (normalizadas).
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub fontes_lidas: std::collections::BTreeSet<String>,
    /// Leituras de arquivo desta execução (CÓRTEX C4): reler sem mudança devolve "já lido".
    #[serde(default, skip_serializing_if = "crate::leituras::Leituras::vazio")]
    pub leituras: crate::leituras::Leituras,
    /// A última conferência das citações e quantas vezes o relatório voltou ao modelo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub citacoes: Option<crate::pesquisa::Conferencia>,
    /// Os trechos que a busca única trouxe e a resposta pode citar (F89.5).
    #[serde(default, skip_serializing_if = "crate::origens::Origens::vazio")]
    pub origens: crate::origens::Origens,
    /// 68.15: quais conferências de conteúdo já devolveram a resposta ao modelo.
    #[serde(default, skip_serializing_if = "crate::conferencia::Estado::vazio")]
    pub conferencia: crate::conferencia::Estado,
    /// `[[ganchos]]` do bot (F25.1h): ações antes/depois de ferramenta e ao concluir.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ganchos: Vec<zylos_pensar::bots::Gancho>,
    /// Quantas vezes um gancho `ao_concluir` devolveu a resposta ao modelo.
    #[serde(default, skip_serializing_if = "contador_zero")]
    pub rodadas_ganchos: u32,
    /// Arquivos de regras do repositório já lidos nesta execução (F25.1i), relativos ao espaço.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub regras_lidas: Vec<String>,
    /// 72.5: a ficha de quem é dono da execução no banco; a coluna manda, não o JSON.
    #[serde(skip)]
    pub ficha: i64,
    /// 72.2: a trava do livro de efeitos, quando a execução parou esperando uma pessoa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trava: Option<Trava>,
    /// O que a execução espera de uma pessoa agora (F35.3). Só existe em `aguardando_*`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pedido: Option<crate::pedidos::PedidoHumano>,
    /// Gasto com ferramentas pagas: quanto foi aprovado e quanto já foi usado (F35.2).
    #[serde(default)]
    pub gasto_aprovado: crate::gasto_aprovado::GastoAprovado,
    /// Recibo HMAC de cada resultado de ferramenta, por `id` da chamada (F35.1).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub recibos: std::collections::BTreeMap<String, crate::recibos::Recibo>,
    /// Conferência dos recibos feita ao terminar (F35.1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verificacao_recibos: Option<crate::recibos::Relatorio>,
    /// 63.6: tempo e falhas de cada gancho no motor de ganchos desta execução (o gateway
    /// monta um motor por execução), para o cockpit mostrar qual gancho pesa.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub medidas_ganchos: Vec<(String, zylos_ganchos::saude::Medida)>,
    /// Quantas vezes seguidas um gancho de `fim_turno` mandou continuar (F37.3).
    #[serde(default)]
    pub continuacoes_gancho: u32,
    /// Chamadas que um gancho de `pedido_aprovacao` negou sem perguntar (id → motivo). Não
    /// rodam nem com aprovação; ficam no checkpoint.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub negadas_gancho: std::collections::BTreeMap<String, String>,
    /// Chamadas cujos argumentos um gancho trocou; o modelo é avisado junto do resultado.
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub trocadas_gancho: std::collections::BTreeSet<String>,
    /// F40.7: chamadas sensíveis negadas pela declaração de risco (faltou ou veio inválida) ou
    /// pelo juiz limpo (id → texto para o modelo). Não rodam nem com aprovação.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub negadas_risco: std::collections::BTreeMap<String, String>,
    /// Modelo e raciocínio escolhidos no chat para esta execução (F37.23 e F37.24), em vez dos
    /// do bot. Fica guardado para a execução voltar igual depois de reiniciar o gateway.
    #[serde(default, skip_serializing_if = "EscolhaModelo::vazia")]
    pub escolha: EscolhaModelo,
    /// Esquema JSON pedido para a resposta final (F37.10).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub formato: Option<serde_json::Value>,
    /// A resposta final já conferida contra o `formato` (F37.10).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resposta_estruturada: Option<serde_json::Value>,
    /// Quantas vezes a resposta voltou por estar fora do formato.
    #[serde(default)]
    pub tentativas_formato: u32,
    /// Condição de término do `/objetivo` (F37.8).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condicao_termino: Option<String>,
    /// Quantas vezes o avaliador mandou continuar.
    #[serde(default)]
    pub voltas_condicao: u32,
    /// F38.9: a entrega declarada no início; a execução só conclui quando ela existe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entrega: Option<crate::entrega::Entrega>,
    /// Quantas vezes o laço avisou que a entrega ainda falta.
    #[serde(default)]
    pub avisos_entrega: u32,
    /// F38.10: o tamanho da tarefa já foi conferido nesta execução.
    #[serde(default)]
    pub porte_conferido: bool,
    /// Regras da tarefa (plano conferido por outro modelo): estado do plano aprovado.
    #[serde(default, skip_serializing_if = "crate::plano_tarefa::Estado::vazio")]
    pub plano_tarefa: crate::plano_tarefa::Estado,
    /// Quando o modelo respondeu pela última vez (F37.6: compactação ociosa).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ultima_chamada_modelo: Option<DateTime<Utc>>,
    /// F39.18: conteúdo arquivado pela compactação, recuperável por ferramenta.
    #[serde(
        default,
        skip_serializing_if = "crate::arquivo_contexto::ArquivoContexto::vazio"
    )]
    pub arquivo_contexto: crate::arquivo_contexto::ArquivoContexto,
    /// F56.4: turnos que o modelo dobrou, com as partes exatas para desdobrar.
    #[serde(default, skip_serializing_if = "crate::dobras::Dobras::vazio")]
    pub dobras: crate::dobras::Dobras,
    /// F56.4: objetivo, achados, hipóteses e pendências anotados pelo modelo.
    #[serde(default, skip_serializing_if = "crate::dobras::GrafoTrabalho::vazio")]
    pub grafo_trabalho: crate::dobras::GrafoTrabalho,
    /// 104.6 e 104.12: o que já foi buscado na web e mostrado ao modelo.
    #[serde(default, skip_serializing_if = "crate::buscas::Buscas::vazia")]
    pub buscas: crate::buscas::Buscas,
    /// 104.8: as tentativas que o modelo desfez com `tarefa.voltar`.
    #[serde(
        default,
        skip_serializing_if = "crate::voltar_atras::Tentativas::vazia"
    )]
    pub tentativas: crate::voltar_atras::Tentativas,
    /// 104.2: onde a pesquisa longa recomeçou com contexto limpo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recomeco: Option<crate::recomeco::Recomeco>,
    /// 44.8 (aposta perdida): chaves de depósito CCR que o modelo paginou com
    /// `contexto.recuperar`. A mesma saída de novo nesta execução vem inteira.
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub apostas_perdidas: std::collections::BTreeSet<String>,
    /// F61.6: perto do teto de gasto o agente passou para o modelo econômico.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub modelo_economico: bool,
    /// F39.19: prefixo do cache de prompt da última chamada e taxa de acerto.
    #[serde(
        default,
        skip_serializing_if = "crate::cache_prefixo::EstadoCache::vazio"
    )]
    pub cache_prompt: crate::cache_prefixo::EstadoCache,
}

/// O que a pessoa escolheu no chat: outro modelo (`"provedor/modelo"`) e o nível de
/// raciocínio. Vazio = o do bot.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EscolhaModelo {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modelo: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raciocinio: Option<zylos_pensar::raciocinio::NivelRaciocinio>,
    /// Modo rápido/prioridade (F37.25): `Some(true)` liga, `Some(false)` desliga o do bot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rapido: Option<bool>,
    /// Conversa temporária (F37.26): sem a memória do tenant e sem `memoria.*`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub temporaria: bool,
    /// O pedido leva texto de fora (página da extensão, F87): a evolução não aprende com ele,
    /// porque esse texto passaria por palavra da pessoa.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub texto_de_fora: bool,
    /// A tarefa traz trecho de fora, já cercado (bloco de um fluxo que leu a internet ou chegou
    /// por webhook). A evolução não aprende com ela; juiz e ferramentas seguem valendo.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tarefa_de_fora: bool,
    /// O que foi pedido de verdade, quando a tarefa é um texto montado pelo zylos (regras, conversas
    /// e o fim do chat em volta): só ele conta na conferência da resposta (68.15). Vazio = nada a
    /// conferir; `None` = a tarefa inteira é o pedido.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub so_o_pedido: Option<String>,
    /// Conselheiro só desta execução (`/conselheiro <modelo>`, F47.10); vazio = o do bot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conselheiro: Option<String>,
    /// A conversa vem de um editor de código que empresta os arquivos e o terminal (27.23).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub editor: Option<PonteEditor>,
}

/// O editor de código ligado à conversa. Fica na execução para as ferramentas continuarem a agir
/// nele, e não na pasta do gateway, depois de um reinício.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PonteEditor {
    /// Id da ponte que o `zylos-cli acp` anunciou.
    pub ponte: String,
    pub arquivos: bool,
    pub terminal: bool,
    /// Sistema da máquina do editor (`std::env::consts::OS`).
    pub sistema: String,
    /// Pasta aberta no editor.
    pub pasta: String,
    /// O editor roda na máquina do gateway: `pasta` é uma pasta que o gateway também vê.
    pub mesma_maquina: bool,
}

impl EscolhaModelo {
    pub fn vazia(&self) -> bool {
        self.modelo.is_none()
            && self.raciocinio.is_none()
            && self.rapido.is_none()
            && !self.temporaria
            && !self.texto_de_fora
            && !self.tarefa_de_fora
            && self.so_o_pedido.is_none()
            && self.conselheiro.is_none()
            && self.editor.is_none()
    }
}

/// Estado do laço "testa, corrige, testa" (F25.1l).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LacoTestes {
    /// Houve edição de arquivo desde o último teste que passou.
    #[serde(default)]
    pub pendente: bool,
    /// Quantas vezes o laço devolveu o trabalho ao modelo (rodando os testes ou lembrando
    /// da falha).
    #[serde(default)]
    pub rodadas: u32,
    /// Houve edição desde a última vez que os testes rodaram.
    #[serde(default)]
    pub editou: bool,
    /// O último teste que rodou (qualquer ferramenta que diz se passou) falhou (F51.1): mudar
    /// arquivo de teste pede aprovação até um teste passar.
    #[serde(default)]
    pub teste_falhou: bool,
}

impl LacoTestes {
    pub fn vazio(&self) -> bool {
        !self.pendente && self.rodadas == 0 && !self.editou && !self.teste_falhou
    }
}

/// Um passo do plano da execução.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemPlano {
    pub id: String,
    pub descricao: String,
    /// `pendente`, `fazendo`, `feito` ou `cancelado`.
    pub estado: String,
}

/// Eventos para quem observa (cockpit, rastro, logs).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum EventoAgente {
    Iniciou,
    PassoIniciado {
        numero: u32,
    },
    Texto {
        texto: String,
    },
    /// O raciocínio que o modelo mostrou antes da resposta (F37.24).
    Raciocinio {
        texto: String,
    },
    /// A última resposta mostrada foi recusada e devolvida ao modelo (F39.6): a tela apaga os
    /// `caracteres` finais do texto (contados em `char`) e espera a próxima tentativa.
    /// `motivo`: gancho, juiz, objetivo ou formato.
    TextoDescartado {
        caracteres: usize,
        motivo: String,
    },

    ChamadaFerramenta {
        chamada: ChamadaFerramenta,
    },
    ResultadoFerramenta {
        id_chamada: String,
        nome: String,
        erro: bool,
        /// Começo do resultado (até 500 caracteres).
        resumo: String,
    },
    AguardandoAprovacao {
        chamadas: Vec<ChamadaFerramenta>,
    },
    AguardandoResposta {
        pergunta: String,
        opcoes: Vec<String>,
        /// Campos de formulário (`humano.perguntar` com `campos`); vazio = resposta livre.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        campos: Vec<serde_json::Value>,
    },
    /// `humano.perguntar` com recomendação (F31 31.5): a pergunta virou cartão e o agente
    /// segue na recomendada sem esperar. A escolha da pessoa chega depois como orientação.
    Cartao {
        id_chamada: String,
        pergunta: String,
        /// `{rotulo, consequencia}`.
        opcoes: Vec<serde_json::Value>,
        recomendada: usize,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        motivo: String,
    },
    /// Uma ferramenta devolveu um componente para a tela desenhar (tabela, gráfico).
    Interface {
        id_chamada: String,
        componente: serde_json::Value,
    },
    /// Trechos de documento que uma ferramenta achou (`documentos.buscar`), para o chat
    /// mostrar as fontes da resposta (F22.7): documento, seção, página e trecho.
    Fontes {
        id_chamada: String,
        fontes: Vec<serde_json::Value>,
    },
    Decidido {
        aprovado: bool,
    },
    Compactou {
        removidos: usize,
    },
    /// O provedor recusou por limite ou cota e o zylos está esperando a hora de voltar
    /// (F34.10). `ate` é a hora local ("HH:MM" ou "DD/MM HH:MM"); o cockpit mostra um cartão
    /// só, trocado a cada aviso, e some quando o modelo volta a responder.
    EsperandoProvedor {
        segundos: u64,
        ate: String,
        /// `sobrecarga`, `limite_de_taxa`, `cota_esgotada`, `rede` ou `sem_saldo`.
        motivo: String,
        /// Só em `sem_saldo` (F43.13): "HH:MM" de quando o saldo acabou.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        desde: Option<String>,
    },
    /// O plano mudou.
    Plano {
        itens: Vec<ItemPlano>,
    },
    /// O modelo mudou estas chaves do estado compartilhado com o cliente.
    EstadoCliente {
        mudancas: serde_json::Map<String, Value>,
    },
    /// Aviso de progresso de uma ferramenta que ainda roda (ex.: passo de um agente A2A).
    Progresso {
        id_chamada: String,
        texto: String,
    },
    /// Um subagente começou (`execucao_id` é a filha).
    Delegou {
        id_chamada: String,
        execucao_id: String,
        perfil: String,
    },
    Gasto {
        gasto: Gasto,
    },
    Terminou {
        estado: EstadoExecucao,
        motivo: Option<MotivoFim>,
    },
}

/// Para `skip_serializing_if` de contadores.
fn contador_zero(n: &u32) -> bool {
    *n == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn detalhe_de_ferramenta_tipado_e_tolerante() {
        let d = DetalheFerramenta {
            id_chamada: "c1".into(),
            nome: "skills.ler".into(),
            skill: Some(SkillUsada {
                nome: "s".into(),
                versao: "2".into(),
            }),
            ..Default::default()
        };
        let mut v = d.json();
        assert_eq!(v["skill"]["versao"], "2");
        assert!(v.get("egress").is_none() && v.get("passou").is_none());
        v["diff"] = json!("só a tela lê");
        assert_eq!(DetalheFerramenta::de(&v), Some(d));
        // Dado antigo com campo estranho: o resto continua legível.
        let antigo = json!({"nome": "x", "erro": true, "skill": "velho",
                            "egress": {"veredito": "bloquear"}});
        let a = DetalheFerramenta::de(&antigo).unwrap();
        assert!(a.erro && a.skill.is_none() && a.barrada());
        assert!(DetalheFerramenta::de(&json!({"erro": true})).is_none());
    }

    #[test]
    fn verificacao_so_conta_recusa_do_juiz_e_aviso_de_encerrar() {
        let de = |v: Value| DetalheVerificacao::de(&v).recusou();
        assert!(de(
            json!({"juiz": "h", "resultado": {"veredito": "sem_evidencia"}})
        ));
        assert!(!de(
            json!({"juiz": "h", "resultado": {"veredito": "comprovado"}})
        ));
        assert!(de(json!({"antes_de_encerrar": {"avisos": 1}})));
        // A condição de parada também tem `resultado`, mas não é veredito de juiz.
        assert!(!de(
            json!({"condicao": "c", "resultado": {"veredito": "sem_evidencia"}})
        ));
    }
}
