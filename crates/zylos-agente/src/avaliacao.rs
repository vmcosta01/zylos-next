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

use crate::prompt_juiz::CachePassos;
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
    /// O juiz não respondeu ou respondeu algo que não se lê (71.43): a nota não vale 0, ela
    /// não existe, e fica fora da média.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub indisponivel: bool,
}

/// Havia o que julgar e nenhuma nota saiu: o caso não tem nota, nem 0 nem outra.
pub fn sem_nota(notas: &[Nota]) -> bool {
    !notas.is_empty() && notas.iter().all(|n| n.indisponivel)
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
    let mut indisponivel = false;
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
                Err(e) => {
                    tracing::warn!(caso = %caso.id, "juiz indisponível: {e}");
                    indisponivel = true;
                    (0.0, Some(format!("caso {}: o juiz falhou: {e}", caso.id)))
                }
            },
        },
    };
    Nota {
        criterio: nome(c),
        nota,
        motivo,
        indisponivel,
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

/// Todas as notas do caso e a média das que existem (0 quando não há critério ou quando o
/// juiz não deu nenhuma: ver [`sem_nota`]).
pub async fn avaliar(caso: &Caso, resposta: &str, juiz: Option<&dyn Juiz>) -> (f64, Vec<Nota>) {
    let mut notas = Vec::new();
    for c in criterios_do_caso(caso) {
        notas.push(notar(&c, caso, resposta, juiz).await);
    }
    let validas: Vec<f64> = notas
        .iter()
        .filter(|n| !n.indisponivel)
        .map(|n| n.nota)
        .collect();
    let media = if validas.is_empty() {
        0.0
    } else {
        validas.iter().sum::<f64>() / validas.len() as f64
    };
    (media, notas)
}

/// Juiz que pergunta a um modelo e lê `{"nota": 0-10, "motivo": "..."}`.
///
/// Trabalha em duas passagens (71.13): a primeira transforma a rubrica em passos de avaliação,
/// uma vez por rubrica; a segunda dá a nota seguindo os passos. Sem passos, julga pela rubrica.
pub struct JuizModelo {
    cerebro: Arc<dyn Cerebro>,
    passos: CachePassos,
}

impl JuizModelo {
    /// Um juiz com o cache de passos vazio: use um por corrida.
    pub fn novo(cerebro: Arc<dyn Cerebro>) -> Self {
        Self {
            cerebro,
            passos: CachePassos::default(),
        }
    }
}

/// Teto de amostras por nota.
pub const MAX_AMOSTRAS: u32 = 20;

/// Versão do avaliador: suba quando a conta da nota mudar.
pub const VERSAO_AVALIADOR: u32 = 1;

/// A régua desta avaliação: o que define a nota, para comparar só com a mesma régua.
pub fn avaliador(casos: &[Caso], amostras: u32) -> serde_json::Value {
    let mut ordenados: Vec<&Caso> = casos.iter().collect();
    ordenados.sort_by(|a, b| a.id.cmp(&b.id));
    serde_json::json!({
        "versao": VERSAO_AVALIADOR,
        "instrucoes": SISTEMA_JUIZ,
        "amostras": amostras,
        "casos": ordenados,
    })
}

/// Pede a mesma nota `amostras` vezes e fica com a média (71.14), o que desfaz empates de nota
/// inteira. Só para avaliação, regressão e evolução: custa `amostras` vezes mais, por isso o
/// juiz de objetivo do laço (F32.3) não passa por aqui.
pub struct JuizAmostrado {
    juiz: Arc<dyn Juiz>,
    amostras: u32,
}

impl JuizAmostrado {
    /// Um juiz que pergunta `amostras` vezes (de 1 a [`MAX_AMOSTRAS`]).
    pub fn novo(juiz: Arc<dyn Juiz>, amostras: u32) -> Self {
        Self {
            juiz,
            amostras: amostras.clamp(1, MAX_AMOSTRAS),
        }
    }
}

#[async_trait]
impl Juiz for JuizAmostrado {
    async fn julgar(
        &self,
        rubrica: &str,
        caso: &Caso,
        resposta: &str,
    ) -> Result<(f64, String), String> {
        let mut notas = Vec::new();
        let mut motivo = String::new();
        let mut erro = String::new();
        for _ in 0..self.amostras {
            match self.juiz.julgar(rubrica, caso, resposta).await {
                Ok((n, m)) => {
                    if notas.is_empty() {
                        motivo = m;
                    }
                    notas.push(n);
                }
                Err(e) => erro = e,
            }
        }
        if notas.is_empty() {
            return Err(erro);
        }
        let media = notas.iter().sum::<f64>() / notas.len() as f64;
        Ok((
            media,
            format!(
                "média de {} de {} amostras; {motivo}",
                notas.len(),
                self.amostras
            ),
        ))
    }
}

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
    if !(0.0..=10.0).contains(&n) {
        return Err(format!("o juiz deu nota {n}, fora da escala de 0 a 10"));
    }
    Ok((n / 10.0, motivo))
}

#[async_trait]
impl Juiz for JuizModelo {
    async fn julgar(
        &self,
        rubrica: &str,
        caso: &Caso,
        resposta: &str,
    ) -> Result<(f64, String), String> {
        // Sem os passos a nota ainda sai, só com critério mais frouxo.
        let passos = self
            .passos
            .obter(
                self.cerebro.as_ref(),
                "avaliacao",
                "avaliar a resposta de um assistente",
                rubrica,
            )
            .await
            .unwrap_or_else(|e| {
                tracing::debug!("sem passos de avaliação: {e}");
                Vec::new()
            });
        let mut pedido = format!("Rubrica:\n{rubrica}\n\n");
        if !passos.is_empty() {
            pedido.push_str("Passos da avaliação:\n");
            for (i, p) in passos.iter().enumerate() {
                pedido.push_str(&format!("{}. {p}\n", i + 1));
            }
            pedido.push('\n');
        }
        pedido.push_str(&format!("Pergunta:\n{}\n\n", caso.entrada));
        if let Some(e) = &caso.esperado {
            pedido.push_str(&format!("Resposta esperada:\n{e}\n\n"));
        }
        pedido.push_str(&format!("Resposta dada:\n{resposta}\n"));
        let r = self
            .cerebro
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

    #[test]
    fn avaliador_ordena_e_reage_a_mudancas() {
        let mut b = caso();
        b.id = "2".into();
        b.entrada = "quanto é 3+3?".into();
        let a = avaliador(&[b.clone(), caso()], 1);
        let b2 = avaliador(&[caso(), b.clone()], 1);
        assert_eq!(a, b2, "a ordem dos casos não muda a régua");
        assert_eq!(a["casos"][0]["id"], "1");
        assert_eq!(a["casos"][1]["id"], "2");
        assert_eq!(a["versao"], VERSAO_AVALIADOR);
        assert_eq!(a["amostras"], 1);
        assert_eq!(a["instrucoes"], SISTEMA_JUIZ);
        let mut mudado = caso();
        mudado.entrada = "outra pergunta".into();
        assert_ne!(
            a,
            avaliador(&[mudado, b.clone()], 1),
            "mudar um caso muda a régua"
        );
        assert_ne!(
            a,
            avaliador(&[caso(), b], 2),
            "mudar as amostras muda a régua"
        );
    }

    struct JuizFixo(f64);

    #[async_trait]
    impl Juiz for JuizFixo {
        async fn julgar(&self, _: &str, _: &Caso, _: &str) -> Result<(f64, String), String> {
            Ok((self.0, "ok".into()))
        }
    }

    /// Responde na ordem da fila e guarda o que perguntaram.
    struct CerebroFila {
        fila: std::sync::Mutex<Vec<&'static str>>,
        pedidos: std::sync::Mutex<Vec<String>>,
    }

    fn cerebro(fila: &[&'static str]) -> Arc<CerebroFila> {
        let mut fila = fila.to_vec();
        fila.reverse();
        Arc::new(CerebroFila {
            fila: std::sync::Mutex::new(fila),
            pedidos: Default::default(),
        })
    }

    #[async_trait]
    impl Cerebro for CerebroFila {
        async fn pensar(
            &self,
            _: &str,
            mensagens: &[Mensagem],
            _: &[zylos_pensar::conversa::DefinicaoFerramenta],
        ) -> Result<zylos_pensar::conversa::RespostaConversa, zylos_pensar::linguas::ErroProvedor>
        {
            self.pedidos
                .lock()
                .unwrap()
                .push(format!("{:?}", mensagens));
            let texto = self.fila.lock().unwrap().pop().ok_or_else(|| {
                zylos_pensar::linguas::ErroProvedor::Rede {
                    motivo: "fora do ar".into(),
                }
            })?;
            Ok(zylos_pensar::conversa::RespostaConversa {
                partes: vec![zylos_pensar::conversa::Parte::texto(texto)],
                chamadas: vec![],
                motivo_parada: zylos_pensar::conversa::MotivoParada::Fim,
                uso: None,
            })
        }
        fn provedor(&self) -> &str {
            "falso"
        }
        fn modelo(&self) -> &str {
            "falso"
        }
    }

    fn caso_com_juiz(id: &str) -> Caso {
        Caso {
            id: id.into(),
            criterios: vec![Criterio::Juiz {
                rubrica: "explica?".into(),
            }],
            ..caso()
        }
    }

    #[tokio::test]
    async fn os_passos_vao_no_pedido_da_nota_e_valem_para_o_caso_seguinte() {
        let c = cerebro(&[
            "1. Confira a conta",
            r#"{"nota": 8, "motivo": "bom"}"#,
            r#"{"nota": 6, "motivo": "curto"}"#,
        ]);
        let juiz = JuizModelo::novo(c.clone());
        assert_eq!(avaliar(&caso_com_juiz("a"), "4", Some(&juiz)).await.0, 0.8);
        assert_eq!(avaliar(&caso_com_juiz("b"), "4", Some(&juiz)).await.0, 0.6);
        let pedidos = c.pedidos.lock().unwrap();
        assert_eq!(pedidos.len(), 3, "uma geração de passos e duas notas");
        assert!(pedidos[1].contains("Confira a conta"));
        assert!(pedidos[2].contains("Confira a conta"));
    }

    #[tokio::test]
    async fn nota_fora_da_escala_e_indisponivel_e_nao_cem_por_cento() {
        let c = caso_com_juiz("a8");
        let juiz = JuizModelo::novo(cerebro(&["1. Confira.", r#"{"nota": 57, "motivo": "x"}"#]));
        let (_, notas) = avaliar(&c, "4", Some(&juiz)).await;
        assert!(notas.iter().any(|n| n.indisponivel), "{notas:?}");
        assert!(notas.iter().all(|n| !n.indisponivel || n.nota == 0.0));
    }

    #[tokio::test]
    async fn nota_ilegivel_e_indisponivel_e_nao_zero() {
        let juiz = JuizModelo::novo(cerebro(&["1. Confira", "achei ótimo"]));
        let mut c = caso_com_juiz("a7");
        c.criterios.push(Criterio::Contem { valor: "4".into() });
        let (media, notas) = avaliar(&c, "4", Some(&juiz)).await;
        assert_eq!(media, 1.0, "só o critério que tem nota conta");
        assert!(notas[0].indisponivel);
        assert!(notas[0].motivo.as_deref().unwrap().contains("a7"));
        assert!(!sem_nota(&notas));
        let (_, notas) = avaliar(&caso_com_juiz("a8"), "4", Some(&juiz)).await;
        assert!(sem_nota(&notas));
    }

    struct JuizEmFila(std::sync::Mutex<Vec<Result<f64, String>>>);

    #[async_trait]
    impl Juiz for JuizEmFila {
        async fn julgar(&self, _: &str, _: &Caso, _: &str) -> Result<(f64, String), String> {
            self.0
                .lock()
                .unwrap()
                .pop()
                .unwrap()
                .map(|n| (n, "ok".into()))
        }
    }

    #[tokio::test]
    async fn amostras_viram_media_sem_contar_a_que_falhou() {
        let fila = JuizEmFila(std::sync::Mutex::new(vec![
            Ok(0.5),
            Err("caiu".into()),
            Ok(1.0),
        ]));
        let juiz = JuizAmostrado::novo(Arc::new(fila), 3);
        let (media, notas) = avaliar(&caso_com_juiz("a"), "4", Some(&juiz)).await;
        assert_eq!(media, 0.75);
        assert!(notas[0]
            .motivo
            .as_deref()
            .unwrap()
            .contains("2 de 3 amostras"));
        let quebrado = JuizEmFila(std::sync::Mutex::new(vec![Err("caiu".into())]));
        let juiz = JuizAmostrado::novo(Arc::new(quebrado), 1);
        assert!(sem_nota(
            &avaliar(&caso_com_juiz("a"), "4", Some(&juiz)).await.1
        ));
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
        assert_eq!(ler_veredito(r#"{"nota": 0}"#).unwrap().0, 0.0);
        for fora in [
            r#"{"nota": 57}"#,
            r#"{"nota": -1}"#,
            r#"{"nota": "10.5"}"#,
            r#"{"nota": "NaN"}"#,
        ] {
            assert!(ler_veredito(fora).is_err(), "{fora}");
        }
    }

    #[test]
    fn criterio_em_json() {
        let c: Criterio = serde_json::from_value(json!({"tipo": "contem", "valor": "x"})).unwrap();
        assert_eq!(c, Criterio::Contem { valor: "x".into() });
    }
}
