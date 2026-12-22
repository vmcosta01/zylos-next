//! Grafo de estado explícito (F25.1c): o equivalente do LangGraph em Rust.
//!
//! Um [`Grafo`] tem nós (funções assíncronas que recebem o estado e devolvem uma
//! atualização), arestas fixas e condicionais (que podem formar ciclos), redutores por campo
//! (substituir, acrescentar, somar, juntar) e um nó de entrada. [`Grafo::compilar`] dá um
//! [`Compilado`], que roda em **superpassos**: os nós ativos rodam ao mesmo tempo sobre o
//! mesmo estado, as atualizações são juntadas pelos redutores e as arestas escolhem os
//! próximos. Depois de cada superpasso fica um [`Checkpoint`], o que permite:
//!
//! - **retomar** depois de uma queda ou de uma interrupção humana ([`Interromper`], ou
//!   `interromper_antes`);
//! - **time-travel**: ver o histórico, voltar a um checkpoint, editar o estado
//!   ([`Compilado::atualizar_estado`]) e seguir dali ([`Compilado::retomar_de`]), o que
//!   cria um ramo novo sem apagar o antigo;
//! - **streaming**: cada atualização, cada estado e o que os nós avisarem no meio
//!   ([`Contexto::avisar`]) saem como [`Evento`].
//!
//! Um [`Compilado`] também é um [`No`], então um grafo vira subgrafo de outro. Memória de
//! longo prazo entre threads fica no [`armazem::Armazem`]. Nós prontos para conversar com
//! um modelo e usar ferramentas (o ReAct) estão em [`prontos`].

#![forbid(unsafe_code)]

pub mod armazem;
pub mod declarativo;
pub mod guardiao;
pub mod prontos;

use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use tokio::sync::mpsc::UnboundedSender;
use tokio_util::sync::CancellationToken;

pub use armazem::{Armazem, ArmazemEmPasta, ArmazemNaMemoria, ItemArmazem};
pub use guardiao::{Guardiao, GuardiaoEmPasta, GuardiaoNaMemoria};

/// Nome do fim: aresta para cá termina o ramo.
pub const FIM: &str = "__fim__";

/// Como uma atualização de um campo entra no estado.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Redutor {
    /// O valor novo substitui o antigo (padrão).
    #[default]
    Substituir,
    /// Listas: os itens novos vão para o fim (um valor solto vira um item).
    Acrescentar,
    /// Números somados.
    Somar,
    /// Objetos: as chaves novas entram por cima das antigas.
    Juntar,
}

impl Redutor {
    fn aplicar(self, antigo: Option<&Value>, novo: Value) -> Value {
        match (self, antigo) {
            (Redutor::Substituir, _) | (_, None) => match (self, novo) {
                (Redutor::Acrescentar, Value::Array(a)) => Value::Array(a),
                (Redutor::Acrescentar, Value::Null) => json!([]),
                (Redutor::Acrescentar, v) => json!([v]),
                (_, v) => v,
            },
            (Redutor::Acrescentar, Some(Value::Array(a))) => {
                let mut a = a.clone();
                match novo {
                    Value::Array(n) => a.extend(n),
                    Value::Null => {}
                    v => a.push(v),
                }
                Value::Array(a)
            }
            (Redutor::Somar, Some(a)) => {
                let s = a.as_f64().unwrap_or(0.0) + novo.as_f64().unwrap_or(0.0);
                if s.fract() == 0.0 && s.abs() < 9e15 {
                    json!(s as i64)
                } else {
                    json!(s)
                }
            }
            (Redutor::Juntar, Some(Value::Object(a))) => {
                let mut a = a.clone();
                if let Value::Object(n) = novo {
                    a.extend(n);
                }
                Value::Object(a)
            }
            (_, Some(_)) => novo,
        }
    }
}

/// O que um nó devolve: a atualização do estado e, se quiser, para onde ir (no lugar das
/// arestas, como o `Command(goto=...)` do LangGraph).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Passo {
    pub atualizar: Value,
    pub ir: Option<Vec<String>>,
}

impl From<Value> for Passo {
    fn from(v: Value) -> Self {
        Passo {
            atualizar: v,
            ir: None,
        }
    }
}

impl Passo {
    pub fn ir(atualizar: Value, para: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Passo {
            atualizar,
            ir: Some(para.into_iter().map(Into::into).collect()),
        }
    }
}

/// Por que um nó parou sem atualizar.
#[derive(Debug, Clone, PartialEq)]
pub enum ErroNo {
    Falhou(String),
    /// Pede uma resposta humana. Ao retomar com uma resposta, o nó roda de novo e a encontra
    /// em [`Contexto::retomada`].
    Interromper(Value),
}

impl From<String> for ErroNo {
    fn from(s: String) -> Self {
        ErroNo::Falhou(s)
    }
}

impl From<&str> for ErroNo {
    fn from(s: &str) -> Self {
        ErroNo::Falhou(s.to_string())
    }
}

/// Atalho para pedir a resposta humana dentro de um nó.
#[allow(
    non_snake_case,
    reason = "Interromper é um atalho com nome em maiúscula de propósito"
)]
pub fn Interromper(pergunta: Value) -> ErroNo {
    ErroNo::Interromper(pergunta)
}

/// Um evento do streaming.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Evento {
    /// O que um nó escreveu neste superpasso.
    Atualizacao {
        passo: u64,
        no: String,
        valores: Value,
    },
    /// O estado inteiro depois do superpasso, e o checkpoint dele.
    Estado {
        passo: u64,
        checkpoint: String,
        estado: Value,
        proximos: Vec<String>,
    },
    /// Algo que o nó avisou no meio (tokens, progresso, estado parcial).
    Parcial {
        no: String,
        valores: Value,
    },
    Interrupcao {
        no: String,
        pergunta: Value,
    },
    Fim {
        estado: Value,
    },
}

/// O que um nó recebe além do estado.
#[derive(Clone)]
pub struct Contexto {
    pub thread: String,
    pub no: String,
    pub passo: u64,
    /// A resposta humana, quando o nó roda de novo depois de [`Interromper`].
    pub retomada: Option<Value>,
    pub armazem: Option<Arc<dyn Armazem>>,
    pub cancelar: CancellationToken,
    avisos: Option<UnboundedSender<Evento>>,
}

impl Contexto {
    /// Manda um evento [`Evento::Parcial`] (streaming de dentro do nó).
    pub fn avisar(&self, valores: Value) {
        if let Some(t) = &self.avisos {
            let _ = t.send(Evento::Parcial {
                no: self.no.clone(),
                valores,
            });
        }
    }
}

pub type Futuro<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Um nó do grafo.
#[async_trait]
pub trait No: Send + Sync {
    async fn rodar(&self, estado: &Value, ctx: &Contexto) -> Result<Passo, ErroNo>;
}

struct NoFn<F>(F);

#[async_trait]
impl<F> No for NoFn<F>
where
    F: for<'a> Fn(&'a Value, &'a Contexto) -> Futuro<'a, Result<Passo, ErroNo>> + Send + Sync,
{
    async fn rodar(&self, estado: &Value, ctx: &Contexto) -> Result<Passo, ErroNo> {
        (self.0)(estado, ctx).await
    }
}

/// Escolhe o(s) próximo(s) nó(s) a partir do estado.
pub type Roteador = Arc<dyn Fn(&Value) -> Vec<String> + Send + Sync>;

/// O grafo em construção.
#[derive(Default)]
pub struct Grafo {
    nos: BTreeMap<String, Arc<dyn No>>,
    arestas: BTreeMap<String, Vec<String>>,
    condicionais: BTreeMap<String, Roteador>,
    redutores: BTreeMap<String, Redutor>,
    entrada: Option<String>,
    interromper_antes: BTreeSet<String>,
    interromper_depois: BTreeSet<String>,
}

fn nome_ok(n: &str) -> bool {
    !n.is_empty() && n != FIM && !n.starts_with("__")
}

impl Grafo {
    pub fn novo() -> Self {
        Self::default()
    }

    /// Um nó feito de um closure assíncrono:
    /// `g.no_fn("a", |estado, ctx| Box::pin(async move { Ok(json!({"x": 1}).into()) }))`.
    pub fn no_fn<F>(self, nome: &str, f: F) -> Self
    where
        F: for<'a> Fn(&'a Value, &'a Contexto) -> Futuro<'a, Result<Passo, ErroNo>>
            + Send
            + Sync
            + 'static,
    {
        self.no(nome, Arc::new(NoFn(f)))
    }

    pub fn no(mut self, nome: &str, no: Arc<dyn No>) -> Self {
        self.nos.insert(nome.to_string(), no);
        self
    }

    /// Um campo do estado com redutor diferente de substituir.
    pub fn campo(mut self, nome: &str, r: Redutor) -> Self {
        self.redutores.insert(nome.to_string(), r);
        self
    }

    pub fn entrada(mut self, no: &str) -> Self {
        self.entrada = Some(no.to_string());
        self
    }

    pub fn aresta(mut self, de: &str, para: &str) -> Self {
        self.arestas
            .entry(de.to_string())
            .or_default()
            .push(para.to_string());
        self
    }

    /// Depois de `de`, o roteador olha o estado e diz para onde ir (um ou vários nós, ou
    /// [`FIM`]).
    pub fn aresta_condicional(
        mut self,
        de: &str,
        r: impl Fn(&Value) -> Vec<String> + Send + Sync + 'static,
    ) -> Self {
        self.condicionais.insert(de.to_string(), Arc::new(r));
        self
    }

    /// Para antes de rodar este nó (aprovação humana); [`Compilado::retomar`] segue.
    pub fn interromper_antes(mut self, no: &str) -> Self {
        self.interromper_antes.insert(no.to_string());
        self
    }

    /// Para depois deste nó (revisão do que ele escreveu).
    pub fn interromper_depois(mut self, no: &str) -> Self {
        self.interromper_depois.insert(no.to_string());
        self
    }

    /// Confere o grafo: entrada existe, arestas apontam para nós existentes, todo nó é
    /// alcançável e tem saída.
    pub fn compilar(self, guardiao: Arc<dyn Guardiao>) -> Result<Compilado, String> {
        let entrada = self.entrada.clone().ok_or("diga o nó de entrada")?;
        for n in self.nos.keys() {
            if !nome_ok(n) {
                return Err(format!("nome de nó inválido: {n:?}"));
            }
        }
        if !self.nos.contains_key(&entrada) {
            return Err(format!("a entrada {entrada} não é um nó"));
        }
        for (de, ps) in &self.arestas {
            if !self.nos.contains_key(de) {
                return Err(format!("aresta sai de {de}, que não é um nó"));
            }
            for p in ps {
                if p != FIM && !self.nos.contains_key(p) {
                    return Err(format!("aresta {de} → {p}: {p} não é um nó"));
                }
            }
        }
        for de in self.condicionais.keys() {
            if !self.nos.contains_key(de) {
                return Err(format!("aresta condicional sai de {de}, que não é um nó"));
            }
        }
        for n in self
            .interromper_antes
            .iter()
            .chain(&self.interromper_depois)
        {
            if !self.nos.contains_key(n) {
                return Err(format!("interromper em {n}, que não é um nó"));
            }
        }
        // Alcance pelas arestas fixas; nós atrás de condicionais contam como alcançáveis se
        // a condicional existe (o roteador decide em tempo de execução).
        let sem_saida: Vec<&String> = self
            .nos
            .keys()
            .filter(|n| !self.arestas.contains_key(*n) && !self.condicionais.contains_key(*n))
            .collect();
        if !sem_saida.is_empty() {
            return Err(format!(
                "nós sem aresta de saída (ligue ao FIM se for o caso): {sem_saida:?}"
            ));
        }
        Ok(Compilado {
            g: Arc::new(self),
            entrada,
            guardiao,
            armazem: None,
        })
    }
}

/// Um checkpoint: o estado depois de um superpasso e o que falta rodar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Checkpoint {
    pub id: String,
    pub thread: String,
    /// O checkpoint anterior neste ramo.
    #[serde(default)]
    pub pai: Option<String>,
    pub passo: u64,
    pub estado: Value,
    /// Os nós do próximo superpasso. Vazio = terminou.
    pub proximos: Vec<String>,
    /// Quem escreveu o quê neste superpasso (para o histórico).
    #[serde(default)]
    pub escritas: Vec<(String, Value)>,
    /// Pergunta pendente de um nó que pediu resposta humana.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interrupcao: Option<Interrupcao>,
    /// `passo`, `entrada`, `edicao` (estado editado à mão) ou `interrupcao`.
    pub fonte: String,
    pub criado_em: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Interrupcao {
    pub no: String,
    pub pergunta: Value,
    /// `antes` (interromper_antes), `depois` ou `no` (o nó pediu).
    pub tipo: String,
}

/// Como acabou uma rodada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "situacao", rename_all = "snake_case")]
pub enum Situacao {
    Concluido,
    Interrompido { no: String, pergunta: Value },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Resultado {
    pub estado: Value,
    #[serde(flatten)]
    pub situacao: Situacao,
    pub checkpoint: String,
    pub passos: u64,
}

/// Opções de uma rodada.
#[derive(Clone)]
pub struct Opcoes {
    /// Superpassos no máximo (o `recursion_limit` do LangGraph).
    pub limite_passos: u64,
    pub avisos: Option<UnboundedSender<Evento>>,
    pub cancelar: CancellationToken,
    /// Memória de longo prazo quando o grafo não tem a sua (o subgrafo usa a do pai).
    pub armazem: Option<Arc<dyn Armazem>>,
}

impl Default for Opcoes {
    fn default() -> Self {
        Opcoes {
            limite_passos: 25,
            avisos: None,
            cancelar: CancellationToken::new(),
            armazem: None,
        }
    }
}

/// O grafo pronto para rodar. Clone barato.
#[derive(Clone)]
pub struct Compilado {
    g: Arc<Grafo>,
    entrada: String,
    guardiao: Arc<dyn Guardiao>,
    armazem: Option<Arc<dyn Armazem>>,
}

fn novo_id() -> String {
    format!(
        "{}-{}",
        Utc::now().format("%Y%m%d%H%M%S%6f"),
        &uuid::Uuid::new_v4().simple().to_string()[..8]
    )
}

impl Compilado {
    pub fn com_armazem(mut self, a: Arc<dyn Armazem>) -> Self {
        self.armazem = Some(a);
        self
    }

    /// Os nós e as arestas (para desenhar o grafo).
    pub fn desenho(&self) -> Value {
        json!({
            "entrada": self.entrada,
            "nos": self.g.nos.keys().collect::<Vec<_>>(),
            "arestas": self.g.arestas,
            "condicionais": self.g.condicionais.keys().collect::<Vec<_>>(),
            "interromper_antes": self.g.interromper_antes,
            "interromper_depois": self.g.interromper_depois,
        })
    }

    fn juntar(&self, estado: &mut Value, atualizacao: &Value) -> Result<(), String> {
        if atualizacao.is_null() {
            return Ok(());
        }
        let Value::Object(novo) = atualizacao else {
            return Err(format!(
                "a atualização precisa ser um objeto: {atualizacao}"
            ));
        };
        if !estado.is_object() {
            *estado = Value::Object(Map::new());
        }
        let m = estado.as_object_mut().expect("é objeto");
        for (k, v) in novo {
            let r = self.g.redutores.get(k).copied().unwrap_or_default();
            let antigo = m.get(k);
            let v2 = r.aplicar(antigo, v.clone());
            m.insert(k.clone(), v2);
        }
        Ok(())
    }

    fn depois_de(&self, no: &str, ir: Option<&Vec<String>>, estado: &Value) -> Vec<String> {
        if let Some(ir) = ir {
            return ir.clone();
        }
        let mut v: Vec<String> = self.g.arestas.get(no).cloned().unwrap_or_default();
        if let Some(r) = self.g.condicionais.get(no) {
            v.extend(r(estado));
        }
        v
    }

    /// Os checkpoints da thread, do mais novo para o mais velho.
    pub fn historico(&self, thread: &str) -> Vec<Checkpoint> {
        let mut v = self.guardiao.listar(thread);
        v.reverse();
        v
    }

    /// As threads guardadas (as de subgrafo têm `/` no nome).
    pub fn threads(&self) -> Vec<String> {
        self.guardiao.threads()
    }

    /// O checkpoint mais recente da thread.
    pub fn atual(&self, thread: &str) -> Option<Checkpoint> {
        self.guardiao.listar(thread).pop()
    }

    /// Começa uma rodada com `entrada`. Numa thread que já terminou, a entrada é juntada ao
    /// estado e o grafo roda de novo (uma conversa que continua). Numa thread interrompida,
    /// use [`Compilado::retomar`].
    pub async fn invocar(
        &self,
        thread: &str,
        entrada: Value,
        op: Opcoes,
    ) -> Result<Resultado, String> {
        self.iniciar(thread, entrada, true, op).await
    }

    async fn iniciar(
        &self,
        thread: &str,
        entrada: Value,
        continuar: bool,
        op: Opcoes,
    ) -> Result<Resultado, String> {
        let anterior = self.atual(thread);
        if let Some(a) = &anterior {
            if !a.proximos.is_empty() {
                return Err(format!(
                    "a thread {thread} está parada em {:?}; use retomar",
                    a.proximos
                ));
            }
        }
        let mut estado = anterior
            .as_ref()
            .filter(|_| continuar)
            .map(|a| a.estado.clone())
            .unwrap_or_else(|| json!({}));
        self.juntar(&mut estado, &entrada)?;
        let c = Checkpoint {
            id: novo_id(),
            thread: thread.to_string(),
            pai: anterior.as_ref().map(|a| a.id.clone()),
            passo: anterior.as_ref().map(|a| a.passo + 1).unwrap_or(0),
            estado,
            proximos: vec![self.entrada.clone()],
            escritas: vec![("__entrada__".into(), entrada)],
            interrupcao: None,
            fonte: "entrada".into(),
            criado_em: Utc::now(),
        };
        self.guardiao.guardar(&c)?;
        self.rodar(c, None, op).await
    }

    /// Segue do checkpoint mais recente (depois de uma interrupção ou de uma queda).
    /// `resposta` chega ao nó que pediu ([`Contexto::retomada`]).
    pub async fn retomar(
        &self,
        thread: &str,
        resposta: Option<Value>,
        op: Opcoes,
    ) -> Result<Resultado, String> {
        let c = self
            .atual(thread)
            .ok_or_else(|| format!("a thread {thread} não existe"))?;
        self.rodar(c, resposta, op).await
    }

    /// Time-travel: segue a partir de um checkpoint antigo. Os passos novos formam outro
    /// ramo (o antigo continua no histórico).
    pub async fn retomar_de(
        &self,
        thread: &str,
        checkpoint: &str,
        resposta: Option<Value>,
        op: Opcoes,
    ) -> Result<Resultado, String> {
        let c = self
            .guardiao
            .obter(thread, checkpoint)
            .ok_or_else(|| format!("checkpoint {checkpoint} não existe"))?;
        self.rodar(c, resposta, op).await
    }

    /// Edita o estado num checkpoint (o mais recente, sem `checkpoint`): cria um checkpoint
    /// novo, filho dele, com os `valores` juntados pelos redutores. Com `como_no`, conta como
    /// se aquele nó tivesse escrito (os próximos passam a ser os de depois dele).
    pub fn atualizar_estado(
        &self,
        thread: &str,
        checkpoint: Option<&str>,
        valores: Value,
        como_no: Option<&str>,
    ) -> Result<Checkpoint, String> {
        let base = match checkpoint {
            Some(id) => self.guardiao.obter(thread, id),
            None => self.atual(thread),
        }
        .ok_or("checkpoint não existe")?;
        if let Some(n) = como_no {
            if !self.g.nos.contains_key(n) {
                return Err(format!("{n} não é um nó"));
            }
        }
        let mut estado = base.estado.clone();
        self.juntar(&mut estado, &valores)?;
        let proximos = match como_no {
            Some(n) => self
                .depois_de(n, None, &estado)
                .into_iter()
                .filter(|p| p != FIM)
                .collect(),
            None => base.proximos.clone(),
        };
        let c = Checkpoint {
            id: novo_id(),
            thread: thread.to_string(),
            pai: Some(base.id.clone()),
            passo: base.passo + 1,
            estado,
            proximos,
            escritas: vec![(como_no.unwrap_or("__edicao__").to_string(), valores)],
            interrupcao: None,
            fonte: "edicao".into(),
            criado_em: Utc::now(),
        };
        self.guardiao.guardar(&c)?;
        Ok(c)
    }

    async fn rodar(
        &self,
        mut c: Checkpoint,
        mut resposta: Option<Value>,
        op: Opcoes,
    ) -> Result<Resultado, String> {
        let avisar = |e: Evento| {
            if let Some(t) = &op.avisos {
                let _ = t.send(e);
            }
        };
        let inicio_passo = c.passo;
        // Retomando de uma interrupção "antes": o nó parado agora roda.
        let mut liberado: BTreeSet<String> = BTreeSet::new();
        if let Some(i) = &c.interrupcao {
            if i.tipo == "antes" {
                liberado.insert(i.no.clone());
            }
        }
        // Resposta humana só vale para o nó que pediu.
        let pediu = c
            .interrupcao
            .as_ref()
            .filter(|i| i.tipo == "no")
            .map(|i| i.no.clone());
        loop {
            if c.proximos.is_empty() {
                avisar(Evento::Fim {
                    estado: c.estado.clone(),
                });
                return Ok(Resultado {
                    estado: c.estado.clone(),
                    situacao: Situacao::Concluido,
                    checkpoint: c.id.clone(),
                    passos: c.passo - inicio_passo,
                });
            }
            if op.cancelar.is_cancelled() {
                return Err("cancelado".into());
            }
            if c.passo - inicio_passo >= op.limite_passos {
                return Err(format!(
                    "passou do limite de {} superpassos sem terminar (ciclo sem saída?)",
                    op.limite_passos
                ));
            }
            if let Some(n) = c
                .proximos
                .iter()
                .find(|n| self.g.interromper_antes.contains(*n) && !liberado.contains(*n))
                .cloned()
            {
                return self.parar(c, &n, json!(null), "antes", &avisar);
            }
            liberado.clear();
            let passo = c.passo + 1;
            let estado = c.estado.clone();
            let corridas = futures::future::join_all(c.proximos.iter().map(|n| {
                let no = self.g.nos.get(n).cloned();
                let ctx = Contexto {
                    thread: c.thread.clone(),
                    no: n.clone(),
                    passo,
                    retomada: if pediu.as_deref() == Some(n.as_str()) {
                        resposta.clone()
                    } else {
                        None
                    },
                    armazem: self.armazem.clone().or_else(|| op.armazem.clone()),
                    cancelar: op.cancelar.clone(),
                    avisos: op.avisos.clone(),
                };
                let estado = &estado;
                async move {
                    match no {
                        Some(no) => no.rodar(estado, &ctx).await,
                        None => Err(ErroNo::Falhou(format!("nó {} não existe", ctx.no))),
                    }
                }
            }))
            .await;
            resposta = None;
            let mut novo = c.estado.clone();
            let mut escritas = Vec::new();
            let mut proximos: Vec<String> = Vec::new();
            let mut parados: Vec<(String, Value)> = Vec::new();
            let mut rodaram: Vec<(String, Option<Vec<String>>)> = Vec::new();
            for (n, r) in c.proximos.iter().zip(corridas) {
                match r {
                    Ok(p) => {
                        self.juntar(&mut novo, &p.atualizar)
                            .map_err(|e| format!("nó {n}: {e}"))?;
                        avisar(Evento::Atualizacao {
                            passo,
                            no: n.clone(),
                            valores: p.atualizar.clone(),
                        });
                        escritas.push((n.clone(), p.atualizar));
                        rodaram.push((n.clone(), p.ir));
                    }
                    Err(ErroNo::Interromper(q)) => parados.push((n.clone(), q)),
                    Err(ErroNo::Falhou(e)) => {
                        // O que os outros nós escreveram fica; o checkpoint anterior continua
                        // sendo o ponto de retomada.
                        return Err(format!("nó {n} falhou: {e}"));
                    }
                }
            }
            for (n, ir) in &rodaram {
                for p in self.depois_de(n, ir.as_ref(), &novo) {
                    if p != FIM && !proximos.contains(&p) {
                        proximos.push(p);
                    }
                }
            }
            let interrupcao = if let Some((n, q)) = parados.first() {
                // Os que pediram resposta rodam de novo ao retomar, antes dos outros.
                let mut ps: Vec<String> = parados.iter().map(|x| x.0.clone()).collect();
                ps.extend(
                    proximos
                        .drain(..)
                        .filter(|p| !parados.iter().any(|x| &x.0 == p)),
                );
                proximos = ps;
                Some(Interrupcao {
                    no: n.clone(),
                    pergunta: q.clone(),
                    tipo: "no".into(),
                })
            } else {
                rodaram
                    .iter()
                    .find(|(n, _)| self.g.interromper_depois.contains(n))
                    .map(|(n, _)| Interrupcao {
                        no: n.clone(),
                        pergunta: Value::Null,
                        tipo: "depois".into(),
                    })
            };
            let novo_c = Checkpoint {
                id: novo_id(),
                thread: c.thread.clone(),
                pai: Some(c.id.clone()),
                passo,
                estado: novo,
                proximos,
                escritas,
                interrupcao: interrupcao.clone(),
                fonte: if interrupcao.is_some() {
                    "interrupcao".into()
                } else {
                    "passo".into()
                },
                criado_em: Utc::now(),
            };
            self.guardiao.guardar(&novo_c)?;
            avisar(Evento::Estado {
                passo,
                checkpoint: novo_c.id.clone(),
                estado: novo_c.estado.clone(),
                proximos: novo_c.proximos.clone(),
            });
            if let Some(i) = interrupcao {
                avisar(Evento::Interrupcao {
                    no: i.no.clone(),
                    pergunta: i.pergunta.clone(),
                });
                return Ok(Resultado {
                    estado: novo_c.estado.clone(),
                    situacao: Situacao::Interrompido {
                        no: i.no,
                        pergunta: i.pergunta,
                    },
                    checkpoint: novo_c.id.clone(),
                    passos: passo - inicio_passo,
                });
            }
            // Pedido de resposta só vale na primeira volta depois de retomar.
            c = novo_c;
        }
    }

    fn parar(
        &self,
        c: Checkpoint,
        no: &str,
        pergunta: Value,
        tipo: &str,
        avisar: &dyn Fn(Evento),
    ) -> Result<Resultado, String> {
        let i = Interrupcao {
            no: no.to_string(),
            pergunta: pergunta.clone(),
            tipo: tipo.into(),
        };
        // Grava a parada como checkpoint (mesmo estado), para a retomada saber que este nó
        // já foi liberado.
        let novo = Checkpoint {
            id: novo_id(),
            thread: c.thread.clone(),
            pai: Some(c.id.clone()),
            passo: c.passo,
            estado: c.estado.clone(),
            proximos: c.proximos.clone(),
            escritas: Vec::new(),
            interrupcao: Some(i),
            fonte: "interrupcao".into(),
            criado_em: Utc::now(),
        };
        self.guardiao.guardar(&novo)?;
        avisar(Evento::Interrupcao {
            no: no.to_string(),
            pergunta: pergunta.clone(),
        });
        Ok(Resultado {
            estado: novo.estado,
            situacao: Situacao::Interrompido {
                no: no.to_string(),
                pergunta,
            },
            checkpoint: novo.id,
            passos: 0,
        })
    }
}

/// Um grafo compilado vira nó de outro (subgrafo). Roda numa thread própria,
/// `<thread>/<nó>`, a partir do estado do pai; o estado final volta como atualização. Uma
/// interrupção lá dentro sobe para o pai, e a resposta desce na retomada.
#[async_trait]
impl No for Compilado {
    async fn rodar(&self, estado: &Value, ctx: &Contexto) -> Result<Passo, ErroNo> {
        let thread = format!("{}/{}", ctx.thread, ctx.no);
        let op = Opcoes {
            avisos: ctx.avisos.clone(),
            cancelar: ctx.cancelar.clone(),
            armazem: ctx.armazem.clone(),
            ..Default::default()
        };
        let parado = self.atual(&thread).is_some_and(|c| !c.proximos.is_empty());
        let r = if parado {
            self.retomar(&thread, ctx.retomada.clone(), op).await
        } else {
            // Cada chamada do subgrafo começa do estado do pai.
            self.iniciar(&thread, estado.clone(), false, op).await
        }
        .map_err(ErroNo::Falhou)?;
        match r.situacao {
            Situacao::Concluido => Ok(r.estado.into()),
            Situacao::Interrompido { pergunta, .. } => Err(ErroNo::Interromper(pergunta)),
        }
    }
}

impl std::fmt::Debug for Compilado {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.desenho())
    }
}

/// Fixa a assinatura de um closure de nó (para guardar numa variável antes do `no_fn`).
pub fn no_de<F>(f: F) -> F
where
    F: for<'a> Fn(&'a Value, &'a Contexto) -> Futuro<'a, Result<Passo, ErroNo>>
        + Send
        + Sync
        + 'static,
{
    f
}

/// Atalho para os testes e exemplos: `nof!(|estado, ctx| async { ... })`.
#[macro_export]
macro_rules! nof {
    (|$e:ident, $c:ident| $corpo:expr) => {
        $crate::no_de(move |$e: &serde_json::Value, $c: &$crate::Contexto| {
            let _ = &$c;
            Box::pin($corpo)
        })
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redutores() {
        assert_eq!(
            Redutor::Acrescentar.aplicar(Some(&json!([1])), json!([2, 3])),
            json!([1, 2, 3])
        );
        assert_eq!(
            Redutor::Acrescentar.aplicar(Some(&json!([1])), json!(4)),
            json!([1, 4])
        );
        assert_eq!(Redutor::Acrescentar.aplicar(None, json!(4)), json!([4]));
        assert_eq!(Redutor::Somar.aplicar(Some(&json!(2)), json!(3)), json!(5));
        assert_eq!(Redutor::Somar.aplicar(None, json!(3)), json!(3));
        assert_eq!(
            Redutor::Juntar.aplicar(Some(&json!({"a": 1, "b": 1})), json!({"b": 2})),
            json!({"a": 1, "b": 2})
        );
        assert_eq!(
            Redutor::Substituir.aplicar(Some(&json!(1)), json!(2)),
            json!(2)
        );
    }
}
