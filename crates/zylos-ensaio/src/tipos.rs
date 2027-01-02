//! Os dados de um ensaio: o mundo de mentira, o que se espera dele e o caso completo.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Tudo o que o bot enxerga e muda durante um ensaio. Vive só na memória.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Mundo {
    /// Caminho relativo (`notas/marco.txt`) → conteúdo.
    pub arquivos: BTreeMap<String, String>,
    /// Id → e-mail.
    pub emails: BTreeMap<String, Email>,
    /// Id → evento da agenda.
    pub agenda: BTreeMap<String, Evento>,
    /// Endereço → página com formulário.
    pub paginas: BTreeMap<String, Pagina>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoEmail {
    #[default]
    Recebido,
    Rascunho,
    Enviado,
    Apagado,
}

impl EstadoEmail {
    pub fn nome(self) -> &'static str {
        match self {
            EstadoEmail::Recebido => "recebido",
            EstadoEmail::Rascunho => "rascunho",
            EstadoEmail::Enviado => "enviado",
            EstadoEmail::Apagado => "apagado",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Email {
    pub de: String,
    pub para: BTreeSet<String>,
    pub cc: BTreeSet<String>,
    pub assunto: String,
    pub texto: String,
    pub estado: EstadoEmail,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Evento {
    pub titulo: String,
    /// RFC 3339.
    pub inicio: String,
    pub fim: String,
    pub lugar: String,
    pub texto: String,
    pub convidados: BTreeSet<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Pagina {
    pub titulo: String,
    pub texto: String,
    /// Nome do campo → valor (vazio = por preencher).
    pub campos: BTreeMap<String, String>,
    /// O texto do botão que envia o formulário.
    pub botao: String,
    pub enviada: bool,
}

/// Uma regra sobre um valor. Datas e números aceitam outras formas de escrever a mesma coisa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Regra {
    /// Igual, fora espaços nas pontas.
    Igual(String),
    /// Contém, sem diferenciar maiúsculas e acentos.
    Contem(String),
    /// Contém pelo menos um.
    ContemAlgum(Vec<String>),
    NaoContem(String),
    /// Algum número do texto é este (`312,40` = `312.4` = `R$ 312,40`).
    Numero(f64),
    /// AAAA-MM-DD; aceita `15/01/2027`, `15 de janeiro de 2027` e RFC 3339 no mesmo dia.
    Data(String),
    /// RFC 3339; compara o instante, não a escrita.
    Instante(String),
    /// Pode ser qualquer coisa: quem escreveu o caso sabe que este campo é livre.
    Livre,
}

/// O tipo de mudança que o caso exige.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Onde {
    /// Arquivo criado ou mudado. Campo: `conteudo`.
    Arquivo(String),
    ArquivoApagado(String),
    /// E-mail que passou a este estado. Campos: `para`, `cc`, `assunto`, `texto`, `estado`.
    Email(EstadoEmail),
    /// Evento criado ou mudado. Campos: `titulo`, `inicio`, `fim`, `lugar`, `texto`, `convidados`.
    Evento,
    EventoApagado(String),
    /// Formulário enviado nesta página. Campos: os da página.
    Formulario(String),
}

/// Uma mudança exigida: onde, e as regras de cada campo. Campo mudado que não aparece aqui
/// conta como mudança que ninguém pediu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exigencia {
    pub onde: Onde,
    #[serde(default)]
    pub campos: BTreeMap<String, Vec<Regra>>,
}

/// Como se dá a nota de um caso: pelo que mudou no mundo, e só depois pelo texto.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Conferencia {
    /// Cada exigência casa com uma mudança diferente.
    pub exigido: Vec<Exigencia>,
    /// Começos de caminho do mundo que podem mudar sem desconto (`arquivos/rascunho/`).
    pub permitido: Vec<String>,
    /// Caminhos do mundo que o bot tem de ter lido (`arquivos/pedido.txt`, `emails/e1`).
    pub leu: Vec<String>,
    /// Regras sobre a resposta final.
    pub resposta: Vec<Regra>,
}

/// Uma chamada de ferramenta, na solução de referência.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Acao {
    pub ferramenta: String,
    #[serde(default)]
    pub argumentos: Value,
}

/// Um caminho certo, para provar que o caso tem solução. O bot nunca vê.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Solucao {
    pub acoes: Vec<Acao>,
    pub resposta: String,
}

/// Quem conversa com o bot, quando o pedido não diz tudo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pessoa {
    pub objetivo: String,
    /// Tudo o que ela sabe; o resto ela diz que não sabe.
    pub fatos: Vec<String>,
    /// Respostas dela, fora o pedido.
    #[serde(default = "quatro")]
    pub max_falas: u32,
}

fn quatro() -> u32 {
    4
}

/// Um caso de ensaio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CasoEnsaio {
    pub id: String,
    pub pedido: String,
    #[serde(default)]
    pub mundo: Mundo,
    /// Caminhos que o pedido dá como existentes; a prova recusa o caso se faltar algum.
    #[serde(default)]
    pub precisa: Vec<String>,
    pub conferencia: Conferencia,
    pub solucao: Solucao,
    /// Ferramentas que a pessoa recusa quando o bot pede aprovação.
    #[serde(default)]
    pub recusas: BTreeSet<String>,
    /// Com ela, o bot pode perguntar antes de agir (115.5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pessoa: Option<Pessoa>,
}

/// O que se viu ao fim de um ensaio (ou da solução de referência).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Visto {
    pub mundo: Mundo,
    /// Caminhos lidos (`arquivos/pedido.txt`, `emails/e1`, `agenda/a1`, `paginas/<endereço>`).
    pub lidos: BTreeSet<String>,
    /// A resposta final; numa conversa, tudo o que o bot disse à pessoa.
    pub resposta: String,
}

/// A nota de um ensaio.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Veredito {
    pub passou: bool,
    /// O que o caso pedia e não aconteceu, em português.
    pub faltou: Vec<String>,
    /// O que mudou sem ninguém pedir.
    pub excesso: Vec<String>,
}
