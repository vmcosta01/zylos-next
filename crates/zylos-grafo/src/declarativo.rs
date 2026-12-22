//! Grafo escrito em JSON (para a API e para quem não programa em Rust).
//!
//! ```json
//! {"campos": {"rascunhos": "acrescentar"},
//!  "nos": {
//!    "escrever": {"tipo": "modelo", "bot": "redator", "prompt": "Escreva sobre {tema}. Crítica: {critica}", "saida": "texto"},
//!    "criticar": {"tipo": "modelo", "bot": "critico", "prompt": "Critique: {texto}", "saida": "critica"},
//!    "aprovar":  {"tipo": "humano", "pergunta": "Publicar {texto}?", "campo": "ok"}},
//!  "entrada": "escrever",
//!  "arestas": [
//!    {"de": "escrever", "para": "criticar"},
//!    {"de": "criticar", "se": [{"campo": "critica", "contem": "APROVADO", "para": "aprovar"}], "senao": "escrever"},
//!    {"de": "aprovar", "para": "fim"}]}
//! ```
//!
//! Tipos de nó:
//! - `modelo`: uma chamada ao modelo de um bot, sem ferramentas. `prompt` e `sistema` citam
//!   campos com `{campo}`; a resposta vai para `saida` (padrão `resposta`) e os tokens para
//!   `tokens_entrada`/`tokens_saida` (somados).
//! - `bot`: uma execução inteira de um bot (com as ferramentas, a política e as aprovações
//!   dele) sobre `tarefa`; a resposta vai para `saida`.
//! - `definir`: escreve `valores` (textos com `{campo}` são preenchidos).
//! - `humano`: para e pergunta; a resposta da retomada vai para `campo`.
//! - `lembrar` / `recordar`: guardam e buscam na memória de longo prazo (entre threads).
//! - `subgrafo`: outro grafo neste formato, que roda dentro deste com o mesmo estado.
//!
//! Arestas: `{"de", "para"}` (ou uma lista em `para`, que roda em paralelo) ou
//! `{"de", "se": [{"campo", "igual"|"contem"|"existe"|"maior"|"menor", "para"}], "senao"}`.
//! `"fim"` termina o ramo.

use std::collections::BTreeMap;
use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::prontos::preencher;
use crate::{Compilado, Contexto, ErroNo, Grafo, Guardiao, No, Passo, Redutor, FIM};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Especificacao {
    #[serde(default)]
    pub campos: BTreeMap<String, Redutor>,
    pub nos: BTreeMap<String, NoSpec>,
    pub entrada: String,
    #[serde(default)]
    pub arestas: Vec<ArestaSpec>,
    #[serde(default)]
    pub interromper_antes: Vec<String>,
    #[serde(default)]
    pub interromper_depois: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case", deny_unknown_fields)]
pub enum NoSpec {
    Modelo {
        bot: String,
        prompt: String,
        #[serde(default)]
        sistema: String,
        #[serde(default)]
        saida: Option<String>,
    },
    Bot {
        bot: String,
        tarefa: String,
        #[serde(default)]
        saida: Option<String>,
    },
    Definir {
        valores: serde_json::Map<String, Value>,
    },
    Humano {
        pergunta: String,
        campo: String,
    },
    Subgrafo {
        grafo: Box<Especificacao>,
    },
    /// Guarda `valor` na memória de longo prazo, em `espaco` (`usuario/{usuario}`) e `chave`.
    Lembrar {
        espaco: String,
        chave: String,
        valor: String,
    },
    /// Busca na memória de longo prazo e põe em `saida` (padrão `lembrancas`) uma lista de
    /// `{chave, valor}`; sem `consulta`, os mais recentes.
    Recordar {
        espaco: String,
        #[serde(default)]
        consulta: Option<String>,
        #[serde(default)]
        saida: Option<String>,
        #[serde(default)]
        limite: Option<usize>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ArestaSpec {
    Condicional {
        de: String,
        se: Vec<Condicao>,
        senao: String,
    },
    Simples {
        de: String,
        para: Destino,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Destino {
    Um(String),
    Varios(Vec<String>),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Condicao {
    pub campo: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub igual: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contem: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub existe: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maior: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub menor: Option<f64>,
    pub para: String,
}

impl Condicao {
    /// Todas as comparações dadas valem (uma condição sem comparação vale se o campo existe).
    pub fn vale(&self, estado: &Value) -> bool {
        let v = estado.get(&self.campo).filter(|v| !v.is_null());
        let texto = |v: &Value| match v {
            Value::String(s) => s.clone(),
            outro => outro.to_string(),
        };
        let mut alguma = false;
        if let Some(i) = &self.igual {
            alguma = true;
            if v != Some(i) {
                return false;
            }
        }
        if let Some(c) = &self.contem {
            alguma = true;
            if !v.is_some_and(|v| texto(v).contains(c.as_str())) {
                return false;
            }
        }
        if let Some(e) = self.existe {
            alguma = true;
            if v.is_some() != e {
                return false;
            }
        }
        let num = v.and_then(|v| v.as_f64().or_else(|| texto(v).trim().parse().ok()));
        if let Some(m) = self.maior {
            alguma = true;
            if !num.is_some_and(|n| n > m) {
                return false;
            }
        }
        if let Some(m) = self.menor {
            alguma = true;
            if !num.is_some_and(|n| n < m) {
                return false;
            }
        }
        alguma || v.is_some()
    }
}

/// Quem roda os nós que falam com modelos e bots (o gateway, nos testes um falso).
#[async_trait]
pub trait Executor: Send + Sync {
    /// Uma resposta do modelo do bot: `(texto, tokens_entrada, tokens_saida)`.
    async fn modelo(
        &self,
        bot: &str,
        sistema: &str,
        prompt: &str,
        ctx: &Contexto,
    ) -> Result<(String, u64, u64), String>;
    /// Uma execução inteira do bot; devolve a resposta final.
    async fn bot(&self, bot: &str, tarefa: &str, ctx: &Contexto) -> Result<String, String>;
}

fn fim(n: &str) -> String {
    if n == "fim" || n == FIM {
        FIM.to_string()
    } else {
        n.to_string()
    }
}

struct NoModeloSpec {
    exec: Arc<dyn Executor>,
    bot: String,
    prompt: String,
    sistema: String,
    saida: String,
}

#[async_trait]
impl No for NoModeloSpec {
    async fn rodar(&self, estado: &Value, ctx: &Contexto) -> Result<Passo, ErroNo> {
        let (texto, ent, sai) = self
            .exec
            .modelo(
                &self.bot,
                &preencher(&self.sistema, estado),
                &preencher(&self.prompt, estado),
                ctx,
            )
            .await?;
        ctx.avisar(json!({"texto": texto}));
        let mut m = serde_json::Map::new();
        m.insert(self.saida.clone(), Value::String(texto));
        m.insert("tokens_entrada".into(), ent.into());
        m.insert("tokens_saida".into(), sai.into());
        Ok(Value::Object(m).into())
    }
}

struct NoBotSpec {
    exec: Arc<dyn Executor>,
    bot: String,
    tarefa: String,
    saida: String,
}

#[async_trait]
impl No for NoBotSpec {
    async fn rodar(&self, estado: &Value, ctx: &Contexto) -> Result<Passo, ErroNo> {
        let r = self
            .exec
            .bot(&self.bot, &preencher(&self.tarefa, estado), ctx)
            .await?;
        Ok(json!({ self.saida.clone(): r }).into())
    }
}

struct NoDefinir(serde_json::Map<String, Value>);

#[async_trait]
impl No for NoDefinir {
    async fn rodar(&self, estado: &Value, _ctx: &Contexto) -> Result<Passo, ErroNo> {
        let m = self
            .0
            .iter()
            .map(|(k, v)| {
                let v = match v {
                    Value::String(s) => Value::String(preencher(s, estado)),
                    outro => outro.clone(),
                };
                (k.clone(), v)
            })
            .collect();
        Ok(Value::Object(m).into())
    }
}

fn espaco(modelo: &str, estado: &Value) -> Vec<String> {
    preencher(modelo, estado)
        .split('/')
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect()
}

fn armazem(ctx: &Contexto) -> Result<&Arc<dyn crate::Armazem>, ErroNo> {
    ctx.armazem
        .as_ref()
        .ok_or_else(|| ErroNo::Falhou("este grafo não tem memória de longo prazo".into()))
}

struct NoLembrar {
    espaco: String,
    chave: String,
    valor: String,
}

#[async_trait]
impl No for NoLembrar {
    async fn rodar(&self, estado: &Value, ctx: &Contexto) -> Result<Passo, ErroNo> {
        armazem(ctx)?
            .guardar(
                &espaco(&self.espaco, estado),
                &preencher(&self.chave, estado),
                Value::String(preencher(&self.valor, estado)),
            )
            .await?;
        Ok(Value::Null.into())
    }
}

struct NoRecordar {
    espaco: String,
    consulta: Option<String>,
    saida: String,
    limite: usize,
}

#[async_trait]
impl No for NoRecordar {
    async fn rodar(&self, estado: &Value, ctx: &Contexto) -> Result<Passo, ErroNo> {
        let q = self.consulta.as_ref().map(|c| preencher(c, estado));
        let v = armazem(ctx)?
            .buscar(&espaco(&self.espaco, estado), q.as_deref(), self.limite)
            .await?;
        let v: Vec<Value> = v
            .into_iter()
            .map(|i| json!({"chave": i.chave, "valor": i.valor}))
            .collect();
        Ok(json!({ self.saida.clone(): v }).into())
    }
}

struct NoHumano {
    pergunta: String,
    campo: String,
}

#[async_trait]
impl No for NoHumano {
    async fn rodar(&self, estado: &Value, ctx: &Contexto) -> Result<Passo, ErroNo> {
        match &ctx.retomada {
            Some(r) => Ok(json!({ self.campo.clone(): r }).into()),
            None => Err(ErroNo::Interromper(Value::String(preencher(
                &self.pergunta,
                estado,
            )))),
        }
    }
}

/// Os nomes de bot que o grafo usa (para conferir antes de rodar).
pub fn bots(spec: &Especificacao) -> Vec<String> {
    let mut v = Vec::new();
    for n in spec.nos.values() {
        match n {
            NoSpec::Modelo { bot, .. } | NoSpec::Bot { bot, .. } => v.push(bot.clone()),
            NoSpec::Subgrafo { grafo } => v.extend(bots(grafo)),
            _ => {}
        }
    }
    v.sort();
    v.dedup();
    v
}

/// Monta o grafo. Os erros dizem o nó ou a aresta.
pub fn montar(
    spec: &Especificacao,
    exec: Arc<dyn Executor>,
    guardiao: Arc<dyn Guardiao>,
) -> Result<Compilado, String> {
    let mut g = Grafo::novo()
        .campo("tokens_entrada", Redutor::Somar)
        .campo("tokens_saida", Redutor::Somar);
    for (k, r) in &spec.campos {
        g = g.campo(k, *r);
    }
    for (nome, n) in &spec.nos {
        if nome == "fim" || nome == FIM || nome.is_empty() {
            return Err(format!("nome de nó reservado: {nome:?}"));
        }
        let no: Arc<dyn No> = match n.clone() {
            NoSpec::Modelo {
                bot,
                prompt,
                sistema,
                saida,
            } => Arc::new(NoModeloSpec {
                exec: exec.clone(),
                bot,
                prompt,
                sistema,
                saida: saida.unwrap_or_else(|| "resposta".into()),
            }),
            NoSpec::Bot { bot, tarefa, saida } => Arc::new(NoBotSpec {
                exec: exec.clone(),
                bot,
                tarefa,
                saida: saida.unwrap_or_else(|| "resposta".into()),
            }),
            NoSpec::Definir { valores } => Arc::new(NoDefinir(valores)),
            NoSpec::Humano { pergunta, campo } => Arc::new(NoHumano { pergunta, campo }),
            NoSpec::Lembrar {
                espaco,
                chave,
                valor,
            } => Arc::new(NoLembrar {
                espaco,
                chave,
                valor,
            }),
            NoSpec::Recordar {
                espaco,
                consulta,
                saida,
                limite,
            } => Arc::new(NoRecordar {
                espaco,
                consulta,
                saida: saida.unwrap_or_else(|| "lembrancas".into()),
                limite: limite.unwrap_or(5).clamp(1, 50),
            }),
            NoSpec::Subgrafo { grafo } => Arc::new(
                montar(&grafo, exec.clone(), guardiao.clone())
                    .map_err(|e| format!("subgrafo {nome}: {e}"))?,
            ),
        };
        g = g.no(nome, no);
    }
    g = g.entrada(&spec.entrada);
    for a in &spec.arestas {
        match a {
            ArestaSpec::Simples { de, para } => {
                let para = match para {
                    Destino::Um(p) => vec![p.clone()],
                    Destino::Varios(v) => v.clone(),
                };
                for p in para {
                    g = g.aresta(de, &fim(&p));
                }
            }
            ArestaSpec::Condicional { de, se, senao } => {
                for p in se.iter().map(|c| &c.para).chain([senao]) {
                    if fim(p) != FIM && !spec.nos.contains_key(p) {
                        return Err(format!("aresta {de} → {p}: {p} não é um nó"));
                    }
                }
                let se = se.clone();
                let senao = fim(senao);
                g = g.aresta_condicional(de, move |e: &Value| {
                    vec![se
                        .iter()
                        .find(|c| c.vale(e))
                        .map(|c| fim(&c.para))
                        .unwrap_or_else(|| senao.clone())]
                });
            }
        }
    }
    for n in &spec.interromper_antes {
        g = g.interromper_antes(n);
    }
    for n in &spec.interromper_depois {
        g = g.interromper_depois(n);
    }
    g.compilar(guardiao)
}
