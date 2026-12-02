//! Nós prontos para conversar com um modelo e usar ferramentas, e o ReAct montado com eles.
//!
//! O estado guarda a conversa em `mensagens` (redutor [`Redutor::Acrescentar`], no formato de
//! [`zylos_pensar::conversa::Mensagem`]) e os tokens em `tokens_entrada`/`tokens_saida`
//! ([`Redutor::Somar`]).

use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_agente::{economia, Cerebro};
use zylos_ferramentas::{ErroFerramenta, Registro};
use zylos_pensar::conversa::{DefinicaoFerramenta, Mensagem, Parte};

use crate::{Contexto, ErroNo, Grafo, Guardiao, No, Passo, Redutor, FIM};

/// A conversa do estado.
pub fn mensagens(estado: &Value) -> Vec<Mensagem> {
    estado
        .get("mensagens")
        .and_then(|m| serde_json::from_value(m.clone()).ok())
        .unwrap_or_default()
}

/// O texto da última resposta do modelo.
pub fn ultima_resposta(estado: &Value) -> String {
    mensagens(estado)
        .iter()
        .rev()
        .find_map(|m| match m {
            Mensagem::Assistente { partes, .. } => Some(texto(partes)),
            _ => None,
        })
        .unwrap_or_default()
}

fn texto(partes: &[Parte]) -> String {
    partes
        .iter()
        .filter_map(|p| match p {
            Parte::Texto { texto } => Some(texto.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("")
}

/// Liga os campos da conversa (acrescentar e somar) num grafo.
pub fn com_campos_de_conversa(g: Grafo) -> Grafo {
    g.campo("mensagens", Redutor::Acrescentar)
        .campo("tokens_entrada", Redutor::Somar)
        .campo("tokens_saida", Redutor::Somar)
}

/// Uma volta do modelo sobre `mensagens`. `sistema` pode citar campos do estado com
/// `{campo}` (texto do campo no momento).
pub struct NoModelo {
    pub cerebro: Arc<dyn Cerebro>,
    pub sistema: String,
    pub ferramentas: Vec<DefinicaoFerramenta>,
    /// Só as últimas N mensagens vão ao modelo (0 = todas).
    pub janela: usize,
}

impl NoModelo {
    pub fn novo(cerebro: Arc<dyn Cerebro>, sistema: impl Into<String>) -> Self {
        NoModelo {
            cerebro,
            sistema: sistema.into(),
            ferramentas: Vec::new(),
            janela: 0,
        }
    }

    pub fn com_ferramentas(mut self, f: Vec<DefinicaoFerramenta>) -> Self {
        self.ferramentas = f;
        self
    }
}

/// Troca `{campo}` pelo valor do campo no estado (texto direto; o resto em JSON).
pub fn preencher(modelo: &str, estado: &Value) -> String {
    let mut s = modelo.to_string();
    if let Value::Object(m) = estado {
        for (k, v) in m {
            let chave = format!("{{{k}}}");
            if s.contains(&chave) {
                let t = match v {
                    Value::String(t) => t.clone(),
                    outro => outro.to_string(),
                };
                s = s.replace(&chave, &t);
            }
        }
    }
    s
}

#[async_trait]
impl No for NoModelo {
    async fn rodar(&self, estado: &Value, ctx: &Contexto) -> Result<Passo, ErroNo> {
        let mut msgs = mensagens(estado);
        if self.janela > 0 && msgs.len() > self.janela {
            msgs.drain(..msgs.len() - self.janela);
            // Não começa com um resultado de ferramenta solto.
            while matches!(msgs.first(), Some(Mensagem::ResultadoFerramenta { .. })) {
                msgs.remove(0);
            }
        }
        // F25.2 também aqui: resultados velhos menores, esquema e descrição enxutos, nomes curtos.
        economia::encurtar_resultados_antigos(&mut msgs);
        let mut defs: Vec<DefinicaoFerramenta> = if economia::ligada() {
            self.ferramentas.iter().map(economia::compactar).collect()
        } else {
            self.ferramentas.clone()
        };
        let nomes = economia::NomesCurtos::aplicar(&mut defs);
        let historico = nomes.no_historico(&msgs);
        let mut r = self
            .cerebro
            .pensar(&preencher(&self.sistema, estado), &historico, &defs)
            .await
            .map_err(|e| ErroNo::Falhou(zylos_pensar::erro_do_provedor(e).to_string()))?;
        nomes.devolver(&mut r.chamadas);
        let uso = r.uso.unwrap_or_default();
        ctx.avisar(json!({"texto": r.texto()}));
        let m = Mensagem::Assistente {
            partes: r.partes,
            chamadas: r.chamadas,
        };
        Ok(json!({
            "mensagens": [m],
            "tokens_entrada": uso.entrada,
            "tokens_saida": uso.saida,
        })
        .into())
    }
}

/// Roda as ferramentas que a última resposta pediu e devolve os resultados.
pub struct NoFerramentas {
    pub registro: Arc<Registro>,
}

#[async_trait]
impl No for NoFerramentas {
    async fn rodar(&self, estado: &Value, ctx: &Contexto) -> Result<Passo, ErroNo> {
        let chamadas = match mensagens(estado).pop() {
            Some(Mensagem::Assistente { chamadas, .. }) => chamadas,
            _ => Vec::new(),
        };
        let fctx = zylos_ferramentas::Contexto {
            id_execucao: ctx.thread.clone(),
            cancelar: ctx.cancelar.clone(),
            ..Default::default()
        };
        let mut saida = Vec::new();
        for c in chamadas {
            let (partes, erro) = match self.registro.chamar(&c.nome, c.argumentos, &fctx).await {
                Ok(s) => (s.partes, false),
                Err(e @ ErroFerramenta::ArgumentosInvalidos(_)) => {
                    // A descrição curta não bastou: o erro leva a ajuda completa.
                    let mut t = e.to_string();
                    if let Some(p) = self.registro.perfil(&c.nome) {
                        t.push_str(&economia::ajuda_completa(&p.definicao()));
                    }
                    (vec![Parte::texto(t)], true)
                }
                Err(e) => (vec![Parte::texto(e.to_string())], true),
            };
            saida.push(Mensagem::ResultadoFerramenta {
                id_chamada: c.id,
                partes,
                erro,
            });
        }
        Ok(json!({"mensagens": saida}).into())
    }
}

/// Depois do modelo: ferramentas, se ele pediu alguma; senão o fim.
pub fn rota_ferramentas(estado: &Value) -> Vec<String> {
    match mensagens(estado).last() {
        Some(Mensagem::Assistente { chamadas, .. }) if !chamadas.is_empty() => {
            vec!["ferramentas".into()]
        }
        _ => vec![FIM.into()],
    }
}

/// O agente ReAct: `modelo` ⇄ `ferramentas` até o modelo responder sem pedir ferramenta.
pub fn react(
    cerebro: Arc<dyn Cerebro>,
    registro: Arc<Registro>,
    sistema: &str,
    guardiao: Arc<dyn Guardiao>,
) -> Result<crate::Compilado, String> {
    let defs = registro.definicoes();
    com_campos_de_conversa(Grafo::novo())
        .no(
            "modelo",
            Arc::new(NoModelo::novo(cerebro, sistema).com_ferramentas(defs)),
        )
        .no("ferramentas", Arc::new(NoFerramentas { registro }))
        .entrada("modelo")
        .aresta_condicional("modelo", rota_ferramentas)
        .aresta("ferramentas", "modelo")
        .compilar(guardiao)
}

/// Mensagem do usuário no formato do estado (para `invocar`).
pub fn do_usuario(t: &str) -> Value {
    json!({"mensagens": [Mensagem::usuario(t)]})
}
