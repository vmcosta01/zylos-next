//! Os tipos que os módulos da linguagem de telas dividem.

use serde_json::{json, Map, Value};

/// Uma expressão já lida.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    /// Literal do texto, ou o valor que o `@Each` pôs no lugar da variável.
    Valor(Valor),
    /// Nome de outra linha (`cabecalho`).
    Ref(String),
    /// Variável de estado, com o cifrão (`$filtro`).
    Estado(String),
    Lista(Vec<Expr>),
    Objeto(Vec<(String, Expr)>),
    /// `Tabela(...)`. Também `Query(...)` e `Mutation(...)`, que não são componentes.
    Componente(String, Vec<Expr>),
    /// `@Count(...)`, sem a arroba no nome. `Action(...)` cai aqui com ou sem arroba.
    Funcao(String, Vec<Expr>),
    Nao(Box<Expr>),
    Menos(Box<Expr>),
    Binario(Operador, Box<Expr>, Box<Expr>),
    /// Condição, valor se verdadeira, valor se falsa.
    Escolha(Box<Expr>, Box<Expr>, Box<Expr>),
    Campo(Box<Expr>, String),
    Indice(Box<Expr>, Box<Expr>),
    /// `$nome = expressão` dentro de uma expressão.
    Atribuir(String, Box<Expr>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operador {
    Ou,
    E,
    Igual,
    Diferente,
    Maior,
    Menor,
    MaiorIgual,
    MenorIgual,
    Mais,
    Menos,
    Vezes,
    Dividir,
    Resto,
}

/// Um valor calculado.
#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Logico(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(Vec<(String, Valor)>),
    Componente(Componente),
    Acoes(Vec<Acao>),
    /// Ligação de mão dupla com uma variável de estado (`$filtro`).
    Ligacao(String),
}

/// Um componente pronto para desenhar.
#[derive(Debug, Clone, PartialEq)]
pub struct Componente {
    pub tipo: String,
    /// A linha do programa em que ele foi escrito.
    pub linha: String,
    /// Na ordem da biblioteca; propriedade nula ou ausente não aparece.
    pub props: Vec<(String, Valor)>,
}

impl Componente {
    pub fn prop(&self, nome: &str) -> Option<&Valor> {
        self.props.iter().find(|(n, _)| n == nome).map(|(_, v)| v)
    }
}

/// Uma ação de botão. Os argumentos ficam por calcular: só valem na hora do clique.
#[derive(Debug, Clone, PartialEq)]
pub struct Acao {
    pub nome: String,
    pub args: Vec<Expr>,
}

/// Um erro que o programa causou. O resto da tela continua.
#[derive(Debug, Clone, PartialEq)]
pub struct Erro {
    /// `parser`, `runtime`, `query` ou `mutation`.
    pub origem: &'static str,
    pub codigo: &'static str,
    pub linha: Option<String>,
    pub componente: Option<String>,
    /// `/titulo`.
    pub caminho: Option<String>,
    pub mensagem: String,
}

/// Uma linha do programa: `nome = expressão`.
#[derive(Debug, Clone, PartialEq)]
pub struct Linha {
    pub nome: String,
    pub expr: Expr,
}

/// O programa lido do texto.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Programa {
    /// Uma por nome (vale a última), na ordem da primeira vez em que o nome aparece.
    pub linhas: Vec<Linha>,
    /// O texto terminou dentro de aspas ou de um parêntese aberto.
    pub incompleto: bool,
    /// Havia texto, mesmo que nenhuma linha tenha saído dele.
    pub tem_texto: bool,
}

impl Programa {
    pub fn linha(&self, nome: &str) -> Option<&Expr> {
        self.linhas.iter().find(|l| l.nome == nome).map(|l| &l.expr)
    }
}

impl Valor {
    /// Componente e ações viram nulo: só dados simples saem para uma ferramenta.
    pub fn para_json(&self) -> Value {
        match self {
            Valor::Nulo | Valor::Componente(_) | Valor::Acoes(_) => Value::Null,
            Valor::Logico(b) => json!(b),
            Valor::Numero(n) => numero_json(*n),
            Valor::Texto(t) => json!(t),
            Valor::Lista(l) => Value::Array(l.iter().map(Valor::para_json).collect()),
            Valor::Objeto(o) => Value::Object(
                o.iter()
                    .map(|(k, v)| (k.clone(), v.para_json()))
                    .collect::<Map<_, _>>(),
            ),
            Valor::Ligacao(n) => json!({ "$binding": n }),
        }
    }

    pub fn de_json(v: &Value) -> Valor {
        match v {
            Value::Null => Valor::Nulo,
            Value::Bool(b) => Valor::Logico(*b),
            Value::Number(n) => Valor::Numero(n.as_f64().unwrap_or(0.0)),
            Value::String(t) => Valor::Texto(t.clone()),
            Value::Array(l) => Valor::Lista(l.iter().map(Valor::de_json).collect()),
            Value::Object(o) => Valor::Objeto(
                o.iter()
                    .map(|(k, v)| (k.clone(), Valor::de_json(v)))
                    .collect(),
            ),
        }
    }

    pub fn texto(t: impl Into<String>) -> Valor {
        Valor::Texto(t.into())
    }
}

/// Inteiro sai sem casa decimal (`3`, não `3.0`).
fn numero_json(n: f64) -> Value {
    const LIMITE: f64 = 9_007_199_254_740_992.0;
    if n.fract() == 0.0 && n.abs() < LIMITE {
        json!(n as i64)
    } else {
        json!(n)
    }
}
