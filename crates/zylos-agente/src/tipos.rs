//! Estado de uma execução, limites, passos, gasto e eventos.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use zylos_pensar::bots::{SecaoAprovacao, SecaoLimites};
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
}

impl Default for Limites {
    fn default() -> Self {
        Limites {
            max_passos: 25,
            max_segundos: 600,
            max_custo_usd: None,
            max_tokens_contexto: 100_000,
            max_chamadas_paralelas: 4,
            max_caracteres_resultado: 20_000,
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoExecucao {
    Pendente,
    Rodando,
    AguardandoAprovacao,
    /// O modelo chamou `humano.perguntar` e espera a resposta.
    AguardandoResposta,
    Concluida,
    Falhou,
    Cancelada,
}

impl EstadoExecucao {
    /// Parada à espera de uma pessoa (aprovação ou resposta).
    pub fn aguardando(self) -> bool {
        matches!(
            self,
            EstadoExecucao::AguardandoAprovacao | EstadoExecucao::AguardandoResposta
        )
    }

    pub fn terminou(self) -> bool {
        matches!(
            self,
            EstadoExecucao::Concluida | EstadoExecucao::Falhou | EstadoExecucao::Cancelada
        )
    }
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoPasso {
    Pensamento,
    Ferramenta,
    Aprovacao,
    Compactacao,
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
}

impl Gasto {
    pub fn somar_uso(&mut self, u: &UsoConversa) {
        self.tokens_entrada += u.entrada;
        self.tokens_saida += u.saida;
        self.tokens_cache_lido += u.cache_lido;
        self.tokens_cache_escrito += u.cache_escrito;
        self.tokens_entrada_total += u.entrada_total();
    }

    pub fn somar_custo(&mut self, c: f64) {
        self.custo_usd = Some(self.custo_usd.unwrap_or(0.0) + c);
    }
}

/// Decisão humana sobre as chamadas pendentes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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

/// Uma execução do agente, do pedido ao fim.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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
    pub sistema: String,
    pub mensagens: Vec<Mensagem>,
    pub passos: Vec<Passo>,
    /// Chamadas à espera de aprovação.
    #[serde(default)]
    pub pendentes: Vec<ChamadaFerramenta>,
    pub limites: Limites,
    pub aprovacao: SecaoAprovacao,
    pub gasto: Gasto,
    pub criada_em: DateTime<Utc>,
    pub atualizada_em: DateTime<Utc>,
    /// Detecção de repetição: assinatura da última chamada e quantas vezes seguidas.
    #[serde(default)]
    pub ultima_assinatura: Option<String>,
    #[serde(default)]
    pub repeticoes: u32,
    /// Assinaturas de chamadas já aprovadas nesta execução (ver `Perfil::assinatura`).
    #[serde(default)]
    pub aprovadas: Vec<String>,
    /// Preenchido quando a execução foi bifurcada de outra.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origem: Option<Origem>,
    /// Execução que delegou esta (subagente).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pai_id: Option<String>,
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
    /// aprovação mostra isto antes de qualquer arquivo mudar.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub previas: std::collections::BTreeMap<String, String>,
    /// `[pesquisa]` do bot (F25.1d): a conferência das citações do relatório final.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pesquisa: Option<zylos_pensar::bots::SecaoPesquisa>,
    /// URLs lidas com `web.ler` nesta execução e nos subagentes (normalizadas).
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub fontes_lidas: std::collections::BTreeSet<String>,
    /// A última conferência das citações e quantas vezes o relatório voltou ao modelo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub citacoes: Option<crate::pesquisa::Conferencia>,
    /// `[[ganchos]]` do bot (F25.1h): ações antes/depois de ferramenta e ao concluir.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ganchos: Vec<zylos_pensar::bots::Gancho>,
    /// Quantas vezes um gancho `ao_concluir` devolveu a resposta ao modelo.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rodadas_ganchos: u32,
    /// Arquivos de regras do repositório já lidos nesta execução (F25.1i), relativos ao espaço.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub regras_lidas: Vec<String>,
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
}

impl LacoTestes {
    pub fn vazio(&self) -> bool {
        !self.pendente && self.rodadas == 0 && !self.editou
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
    /// O plano mudou.
    Plano {
        itens: Vec<ItemPlano>,
    },
    /// O modelo mudou estas chaves do estado compartilhado com o cliente.
    EstadoCliente {
        mudancas: serde_json::Map<String, Value>,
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

fn is_zero(n: &u32) -> bool {
    *n == 0
}
