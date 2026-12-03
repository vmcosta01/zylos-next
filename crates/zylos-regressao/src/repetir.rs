//! Repetir um caso: o laço de verdade contra o modelo e as ferramentas gravados.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use serde_json::Value;
use tokio_util::sync::CancellationToken;
use zylos_agente::governanca::hash_canonico;
use zylos_agente::{Agente, Cerebro, Decisao, Execucao, PedidoExecucao};
use zylos_ferramentas::{Contexto, ErroFerramenta, Ferramenta, Perfil, Registro, Saida};
use zylos_pensar::conversa::{
    DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa,
};
use zylos_pensar::linguas::ErroProvedor;

use crate::caso::{Caso, SaidaGravada};
use crate::contrato::{avaliar_contrato, Veredito};

/// O modelo gravado: devolve as respostas na ordem. Se o agente pedir mais do que foi gravado,
/// é porque o código mudou o caminho; vira erro de provedor (e o contrato diz se isso importa).
struct CerebroGravado {
    fila: Mutex<VecDeque<RespostaConversa>>,
}

#[async_trait]
impl Cerebro for CerebroGravado {
    fn provedor(&self) -> &str {
        "gravado"
    }
    fn modelo(&self) -> &str {
        "gravado"
    }
    async fn pensar(
        &self,
        _sistema: &str,
        _mensagens: &[Mensagem],
        _ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        self.fila
            .lock()
            .unwrap()
            .pop_front()
            .ok_or_else(|| ErroProvedor::RespostaEstranha {
                motivo: "acabaram as respostas gravadas do modelo (o agente seguiu um caminho \
                         que a gravação não tem)"
                    .into(),
            })
    }
}

type Filas = Arc<Mutex<HashMap<String, VecDeque<SaidaGravada>>>>;

fn chave(nome: &str, argumentos: &Value) -> String {
    format!("{nome}|{}", hash_canonico(argumentos))
}

/// Ferramenta gravada: o perfil é o de verdade; a saída vem da gravação.
struct FerramentaGravada {
    perfil: Perfil,
    filas: Filas,
}

#[async_trait]
impl Ferramenta for FerramentaGravada {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, argumentos: Value, _ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let s = self
            .filas
            .lock()
            .unwrap()
            .get_mut(&chave(&self.perfil.nome, &argumentos))
            .and_then(VecDeque::pop_front);
        match s {
            Some(s) if s.erro => Err(ErroFerramenta::falhou(s.texto)),
            Some(s) => Ok(Saida::texto(s.texto)),
            None => Err(ErroFerramenta::falhou(format!(
                "[replay] sem saída gravada para {} com estes argumentos",
                self.perfil.nome
            ))),
        }
    }
}

/// O resultado de rodar um caso.
#[derive(Debug, Clone)]
pub struct Resultado {
    pub execucao: Execucao,
    pub veredito: Veredito,
    pub duracao: Duration,
}

/// Perfis atuais das ferramentas deste processo, sem ler ambiente nem rede.
fn perfis_atuais() -> &'static Registro {
    static R: std::sync::OnceLock<Registro> = std::sync::OnceLock::new();
    R.get_or_init(|| Registro::padrao_do_ambiente(&|_| None))
}

/// Repete o caso e devolve a execução (sem conferir o contrato).
pub async fn repetir(caso: &Caso) -> Execucao {
    let respostas = caso
        .respostas_modelo
        .iter()
        .map(|r| RespostaConversa {
            partes: if r.texto.is_empty() {
                Vec::new()
            } else {
                vec![Parte::texto(r.texto.clone())]
            },
            chamadas: r.chamadas.clone(),
            motivo_parada: if r.recusa {
                MotivoParada::Recusa
            } else if r.chamadas.is_empty() {
                MotivoParada::Fim
            } else {
                MotivoParada::Ferramenta
            },
            uso: None,
        })
        .collect();
    let cerebro = Arc::new(CerebroGravado {
        fila: Mutex::new(respostas),
    });
    let filas: Filas = Default::default();
    for s in &caso.saidas_ferramenta {
        filas
            .lock()
            .unwrap()
            .entry(chave(&s.nome, &s.argumentos))
            .or_default()
            .push_back(s.clone());
    }
    // O perfil de agora (o que está sendo testado) vence o gravado; o gravado cobre MCP e
    // integrações que não existem neste processo. Ferramenta que o modelo chamou e que não
    // existe em nenhum dos dois continua desconhecida, como na execução real.
    let mut nomes: std::collections::BTreeMap<String, Perfil> = caso
        .ferramentas
        .iter()
        .map(|f| (f.perfil.nome.clone(), f.perfil.clone()))
        .collect();
    for r in &caso.respostas_modelo {
        for c in &r.chamadas {
            if let Some(p) = perfis_atuais().perfil(&c.nome) {
                nomes.entry(c.nome.clone()).or_insert_with(|| p.clone());
            }
        }
    }
    let mut registro = Registro::novo();
    for (nome, gravado) in nomes {
        let perfil = perfis_atuais().perfil(&nome).cloned().unwrap_or(gravado);
        let _ = registro.registrar(FerramentaGravada {
            perfil,
            filas: filas.clone(),
        });
    }
    let agente = Agente::novo(cerebro, registro);
    let pedido = PedidoExecucao {
        bot: if caso.pedido.bot.is_empty() {
            "regressao".into()
        } else {
            caso.pedido.bot.clone()
        },
        sistema: caso.pedido.sistema.clone(),
        tarefa: caso.pedido.tarefa.clone(),
        historico: caso.pedido.historico.clone(),
        limites: caso.pedido.limites.clone().unwrap_or_default(),
        aprovacao: caso.pedido.aprovacao.clone(),
        conversa_id: None,
    };
    let cancelar = CancellationToken::new();
    let mut e = agente.executar(pedido, cancelar.clone()).await;
    let mut decisoes: VecDeque<_> = caso.decisoes.iter().cloned().collect();
    while e.estado.aguardando() {
        let Some(d) = decisoes.pop_front() else {
            break;
        };
        let d = Decisao {
            aprovar: d.aprovar,
            motivo: d.motivo,
            quem: d.quem,
            resposta: d.resposta,
        };
        if agente.retomar(&mut e, d, cancelar.clone()).await.is_err() {
            break;
        }
    }
    e
}

/// Repete e confere o contrato.
pub async fn rodar_caso(caso: &Caso) -> Resultado {
    let t = Instant::now();
    let execucao = repetir(caso).await;
    let veredito = avaliar_contrato(&caso.contrato, &execucao);
    Resultado {
        execucao,
        veredito,
        duracao: t.elapsed(),
    }
}
