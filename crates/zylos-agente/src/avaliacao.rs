//! Avaliação de respostas (fase F5): datasets, critérios e notas.
//!
//! Um [`Dataset`] tem casos (entrada, resposta esperada opcional e critérios). Cada
//! [`Criterio`] dá uma nota de 0 a 1: `exato`, `contem`, `nao_contem`, `regex`, `json_schema`
//! e `juiz` (um modelo lê a rubrica e dá a nota, estilo "LLM como juiz"). A nota do caso é a
//! média dos critérios; sem critério nenhum e com `esperado`, vale `contem` do esperado.

use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use zylos_pensar::conversa::Mensagem;

use crate::Cerebro;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Criterio {
    /// A resposta inteira igual (sem espaços nas pontas).
    Exato {
        valor: String,
    },
    /// A resposta contém o texto (sem diferenciar maiúsculas).
    Contem {
        valor: String,
    },
    NaoContem {
        valor: String,
    },
    Regex {
        padrao: String,
    },
    /// A resposta é JSON e segue o esquema.
    JsonSchema {
        esquema: Value,
    },
    /// Um modelo dá a nota seguindo a rubrica.
    Juiz {
        rubrica: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Caso {
    #[serde(default)]
    pub id: String,
    pub entrada: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub esperado: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub criterios: Vec<Criterio>,
    /// De onde veio (execução que virou caso), se veio.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub execucao_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Dataset {
    pub id: String,
    pub nome: String,
    #[serde(default)]
    pub descricao: String,
    #[serde(default)]
    pub casos: Vec<Caso>,
}

/// A nota de um critério.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Nota {
    pub criterio: String,
    /// De 0 a 1.
    pub nota: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motivo: Option<String>,
}

/// Quem dá a nota do critério `juiz`.
#[async_trait]
pub trait Juiz: Send + Sync {
    /// Devolve (nota de 0 a 1, motivo).
    async fn julgar(
        &self,
        rubrica: &str,
        caso: &Caso,
        resposta: &str,
    ) -> Result<(f64, String), String>;
}

fn nome(c: &Criterio) -> String {
    match c {
        Criterio::Exato { .. } => "exato",
        Criterio::Contem { .. } => "contem",
        Criterio::NaoContem { .. } => "nao_contem",
        Criterio::Regex { .. } => "regex",
        Criterio::JsonSchema { .. } => "json_schema",
        Criterio::Juiz { .. } => "juiz",
    }
    .to_string()
}

fn sim(b: bool) -> f64 {
    if b {
        1.0
    } else {
        0.0
    }
}

/// Confere se o critério é válido (regex compila, esquema é esquema) antes de guardar.
pub fn validar(c: &Criterio) -> Result<(), String> {
    match c {
        Criterio::Regex { padrao } => regex::Regex::new(padrao)
            .map(|_| ())
            .map_err(|e| format!("regex inválida: {e}")),
        Criterio::JsonSchema { esquema } => jsonschema::JSONSchema::compile(esquema)
            .map(|_| ())
            .map_err(|e| format!("esquema inválido: {e}")),
        Criterio::Juiz { rubrica } if rubrica.trim().is_empty() => {
            Err("o juiz precisa de uma rubrica".into())
        }
        _ => Ok(()),
    }
}

/// Tira o JSON de dentro de um bloco ```json ... ``` se vier assim.
fn json_da_resposta(r: &str) -> Option<Value> {
    let t = r.trim();
    if let Ok(v) = serde_json::from_str(t) {
        return Some(v);
    }
    let ini = t.find('{').or_else(|| t.find('['))?;
    let fim = t.rfind('}').or_else(|| t.rfind(']'))?;
    (fim > ini)
        .then(|| serde_json::from_str(&t[ini..=fim]).ok())
        .flatten()
}

/// A nota de um critério (o `juiz` só com `Some(juiz)`; sem ele a nota é 0 com o motivo).
pub async fn notar(c: &Criterio, caso: &Caso, resposta: &str, juiz: Option<&dyn Juiz>) -> Nota {
    let r = resposta.trim();
    let (nota, motivo) = match c {
        Criterio::Exato { valor } => (sim(r == valor.trim()), None),
        Criterio::Contem { valor } => (sim(r.to_lowercase().contains(&valor.to_lowercase())), None),
        Criterio::NaoContem { valor } => {
            (sim(!r.to_lowercase().contains(&valor.to_lowercase())), None)
        }
        Criterio::Regex { padrao } => match regex::Regex::new(padrao) {
            Ok(re) => (sim(re.is_match(r)), None),
            Err(e) => (0.0, Some(format!("regex inválida: {e}"))),
        },
        Criterio::JsonSchema { esquema } => match (
            jsonschema::JSONSchema::compile(esquema),
            json_da_resposta(r),
        ) {
            (Err(e), _) => (0.0, Some(format!("esquema inválido: {e}"))),
            (_, None) => (0.0, Some("a resposta não é JSON".into())),
            (Ok(s), Some(v)) => {
                let erros: Vec<String> = match s.validate(&v) {
                    Ok(()) => Vec::new(),
                    Err(es) => es.map(|e| e.to_string()).take(3).collect(),
                };
                if erros.is_empty() {
                    (1.0, None)
                } else {
                    (0.0, Some(erros.join("; ")))
                }
            }
        },
        Criterio::Juiz { rubrica } => match juiz {
            None => (0.0, Some("sem juiz configurado".into())),
            Some(j) => match j.julgar(rubrica, caso, r).await {
                Ok((n, m)) => (n.clamp(0.0, 1.0), Some(m)),
                Err(e) => (0.0, Some(format!("o juiz falhou: {e}"))),
            },
        },
    };
    Nota {
        criterio: nome(c),
        nota,
        motivo,
    }
}

/// Os critérios que valem para o caso.
pub fn criterios_do_caso(caso: &Caso) -> Vec<Criterio> {
    if !caso.criterios.is_empty() {
        return caso.criterios.clone();
    }
    match &caso.esperado {
        Some(e) if !e.trim().is_empty() => vec![Criterio::Contem { valor: e.clone() }],
        _ => Vec::new(),
    }
}

/// Todas as notas do caso e a média (0 quando não há critério).
pub async fn avaliar(caso: &Caso, resposta: &str, juiz: Option<&dyn Juiz>) -> (f64, Vec<Nota>) {
    let mut notas = Vec::new();
    for c in criterios_do_caso(caso) {
        notas.push(notar(&c, caso, resposta, juiz).await);
    }
    let media = if notas.is_empty() {
        0.0
    } else {
        notas.iter().map(|n| n.nota).sum::<f64>() / notas.len() as f64
    };
    (media, notas)
}

/// Juiz que pergunta a um modelo e lê `{"nota": 0-10, "motivo": "..."}`.
pub struct JuizModelo(pub Arc<dyn Cerebro>);

const SISTEMA_JUIZ: &str = "Você avalia respostas de um assistente. Leia a rubrica, a pergunta, \
a resposta esperada (se houver) e a resposta dada. Responda só com JSON no formato \
{\"nota\": <0 a 10>, \"motivo\": \"<uma frase>\"}. Seja rigoroso: 10 só quando a resposta \
cumpre a rubrica por inteiro.";

/// Lê a nota (0 a 10) que o juiz escreveu e devolve de 0 a 1.
pub fn ler_veredito(texto: &str) -> Result<(f64, String), String> {
    let v = json_da_resposta(texto).ok_or_else(|| format!("o juiz não respondeu JSON: {texto}"))?;
    let n = v["nota"]
        .as_f64()
        .or_else(|| v["nota"].as_str().and_then(|s| s.trim().parse().ok()))
        .ok_or("o juiz não deu nota")?;
    let motivo = v["motivo"].as_str().unwrap_or_default().to_string();
    Ok(((n / 10.0).clamp(0.0, 1.0), motivo))
}

#[async_trait]
impl Juiz for JuizModelo {
    async fn julgar(
        &self,
        rubrica: &str,
        caso: &Caso,
        resposta: &str,
    ) -> Result<(f64, String), String> {
        let mut pedido = format!("Rubrica:\n{rubrica}\n\nPergunta:\n{}\n\n", caso.entrada);
        if let Some(e) = &caso.esperado {
            pedido.push_str(&format!("Resposta esperada:\n{e}\n\n"));
        }
        pedido.push_str(&format!("Resposta dada:\n{resposta}\n"));
        let r = self
            .0
            .pensar(SISTEMA_JUIZ, &[Mensagem::usuario(pedido)], &[])
            .await
            .map_err(|e| zylos_pensar::erro_do_provedor(e).to_string())?;
        ler_veredito(&r.texto())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn caso() -> Caso {
        Caso {
            id: "1".into(),
            entrada: "quanto é 2+2?".into(),
            esperado: Some("4".into()),
            criterios: vec![],
            execucao_id: None,
        }
    }

    struct JuizFixo(f64);

    #[async_trait]
    impl Juiz for JuizFixo {
        async fn julgar(&self, _: &str, _: &Caso, _: &str) -> Result<(f64, String), String> {
            Ok((self.0, "ok".into()))
        }
    }

    #[tokio::test]
    async fn criterios_simples() {
        let c = caso();
        assert_eq!(avaliar(&c, "Dá 4.", None).await.0, 1.0);
        assert_eq!(avaliar(&c, "Dá 5.", None).await.0, 0.0);
        let n = |cr: Criterio, r: &'static str| {
            let c = c.clone();
            async move { notar(&cr, &c, r, None).await.nota }
        };
        assert_eq!(n(Criterio::Exato { valor: "4".into() }, " 4 ").await, 1.0);
        assert_eq!(
            n(
                Criterio::NaoContem {
                    valor: "erro".into()
                },
                "ERRO"
            )
            .await,
            0.0
        );
        assert_eq!(
            n(
                Criterio::Regex {
                    padrao: r"^\d+$".into()
                },
                "42"
            )
            .await,
            1.0
        );
        let esquema = json!({"type": "object", "required": ["x"]});
        assert_eq!(
            n(
                Criterio::JsonSchema {
                    esquema: esquema.clone()
                },
                "aqui: ```json\n{\"x\": 1}\n```"
            )
            .await,
            1.0
        );
        assert_eq!(n(Criterio::JsonSchema { esquema }, "{\"y\": 1}").await, 0.0);
        assert!(validar(&Criterio::Regex { padrao: "(".into() }).is_err());
        assert!(validar(&Criterio::Juiz {
            rubrica: " ".into()
        })
        .is_err());
    }

    #[tokio::test]
    async fn juiz_e_media() {
        let mut c = caso();
        c.criterios = vec![
            Criterio::Contem { valor: "4".into() },
            Criterio::Juiz {
                rubrica: "explica?".into(),
            },
        ];
        let (m, notas) = avaliar(&c, "4", Some(&JuizFixo(0.5))).await;
        assert_eq!(notas.len(), 2);
        assert!((m - 0.75).abs() < 1e-9);
        let (m, notas) = avaliar(&c, "4", None).await;
        assert_eq!(m, 0.5);
        assert_eq!(notas[1].motivo.as_deref(), Some("sem juiz configurado"));
    }

    #[test]
    fn veredito() {
        assert_eq!(
            ler_veredito(r#"{"nota": 8, "motivo": "bom"}"#).unwrap(),
            (0.8, "bom".into())
        );
        assert_eq!(ler_veredito("Claro! {\"nota\": \"10\"}").unwrap().0, 1.0);
        assert!(ler_veredito("sem json").is_err());
    }

    #[test]
    fn criterio_em_json() {
        let c: Criterio = serde_json::from_value(json!({"tipo": "contem", "valor": "x"})).unwrap();
        assert_eq!(c, Criterio::Contem { valor: "x".into() });
    }
}
