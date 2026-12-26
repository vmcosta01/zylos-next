//! As peças que uma tela pode usar, lidas de um LibrarySpec (JSON).

use crate::tipos::Valor;
use serde_json::Value;
use std::collections::BTreeMap;

/// O que um campo aceita.
#[derive(Debug, Clone, PartialEq)]
pub enum Tipo {
    Texto,
    Numero,
    Inteiro,
    Logico,
    /// Um dos valores listados.
    Opcoes(Vec<Valor>),
    Lista(Box<Tipo>),
    /// Um componente, qualquer que seja.
    Componente,
    Acao,
    Objeto,
    Qualquer,
}

/// Um campo de componente, função ou ação.
#[derive(Debug, Clone, PartialEq)]
pub struct Param {
    pub nome: String,
    pub tipo: Tipo,
    pub obrigatorio: bool,
    pub aceita_nulo: bool,
    pub padrao: Option<Valor>,
    /// Aceita ligação de mão dupla com uma variável (`$binding<...>`).
    pub liga: bool,
}

/// Função da casa: só faz conta, sem ler nem mudar nada fora dela.
pub type Corpo = fn(&[Valor]) -> Valor;

/// A biblioteca inteira.
#[derive(Debug, Clone, Default)]
pub struct Biblioteca {
    /// O componente que pode abrir a tela quando falta a linha `root`.
    pub raiz: Option<String>,
    pub componentes: BTreeMap<String, Vec<Param>>,
    pub funcoes: BTreeMap<String, (Vec<Param>, Corpo)>,
    pub acoes: BTreeMap<String, Vec<Param>>,
}

impl Biblioteca {
    /// Lê o LibrarySpec. A ordem dos campos é a da assinatura; o tipo, o do esquema.
    pub fn de_json(spec: &Value, corpos: &[(&str, Corpo)]) -> Result<Self, String> {
        let esquema = &spec["schema"];
        let componentes = secao(&spec["components"], |nome| &esquema["$defs"][nome])?;
        let acoes = secao(&spec["actions"], |nome| &esquema["actions"][nome]["params"])?;
        let funcoes = secao(&spec["functions"], |nome| {
            &esquema["functions"][nome]["params"]
        })?;
        let com_corpo = funcoes.into_iter().map(|(nome, params)| {
            match corpos.iter().find(|(n, _)| *n == nome) {
                Some((_, corpo)) => Ok((nome, (params, *corpo))),
                None => Err(format!("função {nome} sem corpo")),
            }
        });
        Ok(Self {
            raiz: spec["root"].as_str().map(str::to_string),
            componentes,
            funcoes: com_corpo.collect::<Result<_, _>>()?,
            acoes,
        })
    }

    /// `Metric(label*, value*)`: com `*`, os obrigatórios. É a dica que volta ao agente no erro.
    pub fn assinatura(&self, componente: &str) -> Option<String> {
        let params = self.componentes.get(componente)?.iter();
        let nomes = params.map(|p| format!("{}{}", p.nome, if p.obrigatorio { "*" } else { "" }));
        Some(format!(
            "{componente}({})",
            nomes.collect::<Vec<_>>().join(", ")
        ))
    }
}

fn secao<'a>(
    itens: &'a Value,
    esquema: impl Fn(&str) -> &'a Value,
) -> Result<BTreeMap<String, Vec<Param>>, String> {
    let Some(itens) = itens.as_object() else {
        return Ok(BTreeMap::new());
    };
    let ler = |(nome, item): (&String, &Value)| {
        let assinatura = item["signature"]
            .as_str()
            .ok_or_else(|| format!("{nome} sem assinatura"))?;
        Ok((nome.clone(), params(assinatura, esquema(nome))?))
    };
    itens.iter().map(ler).collect()
}

fn params(assinatura: &str, esquema: &Value) -> Result<Vec<Param>, String> {
    let dentro = assinatura
        .split_once('(')
        .and_then(|(_, r)| r.rsplit_once(')'))
        .ok_or_else(|| format!("assinatura sem parênteses: {assinatura}"))?
        .0;
    let obrigatorios = esquema["required"].as_array();
    let campos = separar(dentro).into_iter().map(|campo| {
        let (nome, tipo) = campo
            .split_once(':')
            .ok_or_else(|| format!("campo sem tipo em {assinatura}: {campo}"))?;
        let nome = nome.trim().trim_end_matches('?');
        let campo = &esquema["properties"][nome];
        if campo.is_null() {
            return Err(format!("{nome} não está no esquema de {assinatura}"));
        }
        let opcoes = campo["anyOf"].as_array().map_or(&[][..], Vec::as_slice);
        let nulo = |v: &Value| v["type"] == "null";
        Ok(Param {
            nome: nome.to_string(),
            tipo: tipo_de(campo),
            obrigatorio: obrigatorios.is_some_and(|o| o.iter().any(|n| n == nome)),
            aceita_nulo: nulo(campo) || opcoes.iter().any(nulo),
            padrao: campo.get("default").map(Valor::de_json),
            liga: tipo.trim().starts_with("$binding"),
        })
    });
    campos.collect()
}

/// Separa por vírgula, menos as de dentro de `<>`, `{}` e aspas.
fn separar(t: &str) -> Vec<&str> {
    let (mut fundo, mut aspas) = (0, false);
    let partes = t.split(|c| {
        match c {
            '"' => aspas = !aspas,
            '<' | '{' if !aspas => fundo += 1,
            '>' | '}' if !aspas => fundo -= 1,
            _ => {}
        }
        c == ',' && !aspas && fundo == 0
    });
    partes.filter(|p| !p.trim().is_empty()).collect()
}

fn tipo_de(e: &Value) -> Tipo {
    if let Some(opcoes) = e["enum"].as_array() {
        return Tipo::Opcoes(opcoes.iter().map(Valor::de_json).collect());
    }
    if let Some(alvo) = e["$ref"].as_str() {
        return if alvo.ends_with("/ActionExpression") {
            Tipo::Acao
        } else {
            Tipo::Componente
        };
    }
    if let Some(opcoes) = e["anyOf"].as_array() {
        let mut opcoes = opcoes.iter().filter(|o| o["type"] != "null");
        // Todas as opções são peças (ou ações). Mistura de tipos vale como qualquer um.
        return match opcoes.next().map(tipo_de) {
            Some(t) if opcoes.all(|o| tipo_de(o) == t) => t,
            _ => Tipo::Qualquer,
        };
    }
    match e["type"].as_str() {
        Some("string") => Tipo::Texto,
        Some("number") => Tipo::Numero,
        Some("integer") => Tipo::Inteiro,
        Some("boolean") => Tipo::Logico,
        Some("object") => Tipo::Objeto,
        Some("array") => Tipo::Lista(Box::new(tipo_de(&e["items"]))),
        _ => Tipo::Qualquer,
    }
}

impl Tipo {
    /// Se o valor serve. Os itens de uma lista são conferidos um a um por quem avalia.
    pub fn aceita(&self, v: &Valor) -> bool {
        match self {
            Tipo::Texto => matches!(v, Valor::Texto(_)),
            Tipo::Numero => matches!(v, Valor::Numero(_)),
            Tipo::Inteiro => matches!(v, Valor::Numero(n) if n.fract() == 0.0),
            Tipo::Logico => matches!(v, Valor::Logico(_)),
            Tipo::Opcoes(o) => o.contains(v),
            Tipo::Lista(_) => matches!(v, Valor::Lista(_)),
            // Ação num lugar restrito (`@A | @B`) também passa: a restrição é só para o agente.
            Tipo::Componente => matches!(v, Valor::Componente(_) | Valor::Acoes(_)),
            Tipo::Acao => matches!(v, Valor::Acoes(_) | Valor::Lista(_)),
            Tipo::Objeto => matches!(v, Valor::Objeto(_)),
            Tipo::Qualquer => true,
        }
    }
}
