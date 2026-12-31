//! `modelo.perguntar`: uma pergunta de uma volta só a um modelo ajudante que o bot liberou em
//! `[modelos] ajudantes` (por exemplo, um modelo barato da GhostCLI). Direto ou de dentro de
//! um programa do code mode, o que permite mandar várias perguntas em paralelo
//! (`Promise.all` / `zylos.paralelo`). Os tokens e o custo entram na conta da execução.

use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};
use zylos_pensar::conversa::{Mensagem, UsoConversa};

use crate::lote_modelo::{em_lote, Regra, PARALELO_PADRAO};
use crate::{Cerebro, Precificador};

/// Nome da ferramenta.
pub const PERGUNTAR: &str = "modelo.perguntar";

const MAX_PROMPT: usize = 60_000;
/// Perguntas de um lote (F71.21).
const MAX_LOTE: usize = 50;

/// Um modelo ajudante: o alvo como está no `bot.toml` (`"ghostcli/zai-org/GLM-5.3-Flash"`)
/// e o cérebro dele.
pub struct Ajudante {
    pub alvo: String,
    pub cerebro: Arc<dyn Cerebro>,
}

pub struct ModeloPerguntar {
    perfil: Perfil,
    ajudantes: Vec<Ajudante>,
    precificador: Option<Arc<dyn Precificador>>,
}

impl ModeloPerguntar {
    /// `None` sem ajudantes.
    pub fn novo(
        ajudantes: Vec<Ajudante>,
        precificador: Option<Arc<dyn Precificador>>,
    ) -> Option<Self> {
        if ajudantes.is_empty() {
            return None;
        }
        let alvos: Vec<&str> = ajudantes.iter().map(|a| a.alvo.as_str()).collect();
        let perfil = Perfil::novo(
            PERGUNTAR,
            format!(
                "Faz uma pergunta de uma volta só a um modelo ajudante e devolve a resposta em texto. \
                 Use para trabalho repetitivo e barato (resumir, classificar, extrair, traduzir), \
                 de preferência num programa com várias perguntas em paralelo. \
                 O modelo ajudante não vê a conversa nem as ferramentas: mande tudo no `prompt`. \
                 `prompts` manda várias perguntas de uma vez (até `paralelo` ao mesmo tempo, padrão \
                 5) e devolve um JSON com as respostas na mesma ordem. \
                 Modelos: {} (o primeiro é o padrão).",
                alvos.join(", ")
            ),
            json!({
                "type": "object",
                "properties": {
                    "prompt": {"type": "string", "minLength": 1, "maxLength": MAX_PROMPT},
                    "prompts": {"type": "array", "minItems": 1, "maxItems": MAX_LOTE,
                                "items": {"type": "string", "minLength": 1, "maxLength": MAX_PROMPT}},
                    "paralelo": {"type": "integer", "minimum": 1, "maximum": 8},
                    "sistema": {"type": "string", "maxLength": 8000,
                                "description": "instrução de sistema (opcional)"},
                    "modelo": {"enum": alvos}
                },
                "additionalProperties": false
            }),
            Efeito::Rede,
        );
        Some(ModeloPerguntar {
            perfil,
            ajudantes,
            precificador,
        })
    }
}

impl ModeloPerguntar {
    fn custo(&self, ajudante: &Ajudante, uso: &UsoConversa) -> Option<f64> {
        let p = self.precificador.as_ref()?;
        p.custo_usd(ajudante.cerebro.provedor(), ajudante.cerebro.modelo(), uso)
    }

    /// F71.21: várias perguntas ao mesmo tempo, com teto, e as respostas na ordem. A que
    /// falhou sai com `erro`, sem derrubar as outras.
    async fn em_lote(
        &self,
        ajudante: &Ajudante,
        sistema: &str,
        pedidos: &[String],
        paralelo: Option<u64>,
        ctx: &Contexto,
    ) -> Result<Saida, ErroFerramenta> {
        let regra = Regra {
            paralelo: paralelo.map_or(PARALELO_PADRAO, |n| n as usize),
            ..Default::default()
        };
        let (respostas, telemetria) = em_lote(
            ajudante.cerebro.as_ref(),
            sistema,
            pedidos,
            &regra,
            &ctx.cancelar,
        )
        .await;
        if ctx.cancelar.is_cancelled() {
            return Err(ErroFerramenta::Cancelada);
        }
        let mut uso = UsoConversa::default();
        let mut custo = None;
        let lista: Vec<Value> = respostas
            .into_iter()
            .map(|r| match r {
                Ok(r) => {
                    if let Some(u) = r.uso {
                        uso.entrada += u.entrada;
                        uso.saida += u.saida;
                        uso.cache_lido += u.cache_lido;
                        uso.cache_escrito += u.cache_escrito;
                        if let Some(c) = self.custo(ajudante, &u) {
                            custo = Some(custo.unwrap_or(0.0) + c);
                        }
                    }
                    json!({ "resposta": r.texto })
                }
                Err(e) => json!({ "erro": e.to_string() }),
            })
            .collect();
        Ok(
            Saida::texto(Value::from(lista).to_string()).com_dados(json!({
                "modelo": ajudante.alvo,
                "uso": uso,
                "custo_usd": custo,
                "telemetria": telemetria,
            })),
        )
    }
}

#[async_trait]
impl Ferramenta for ModeloPerguntar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let ajudante = match a["modelo"].as_str() {
            Some(m) => self
                .ajudantes
                .iter()
                .find(|x| x.alvo == m)
                .ok_or_else(|| ErroFerramenta::falhou(format!("modelo {m} não liberado")))?,
            None => &self.ajudantes[0],
        };
        let sistema = a["sistema"].as_str().unwrap_or_default();
        let prompt = match (a["prompt"].as_str(), a["prompts"].as_array()) {
            (Some(p), None) => p,
            (None, Some(l)) => {
                let pedidos: Vec<String> = l
                    .iter()
                    .map(|p| p.as_str().map(str::to_string))
                    .collect::<Option<Vec<String>>>()
                    .ok_or_else(|| {
                        ErroFerramenta::ArgumentosInvalidos(
                            "todo item de `prompts` precisa ser texto".into(),
                        )
                    })?;
                return self
                    .em_lote(ajudante, sistema, &pedidos, a["paralelo"].as_u64(), ctx)
                    .await;
            }
            _ => {
                return Err(ErroFerramenta::ArgumentosInvalidos(
                    "mande `prompt` ou `prompts`, um dos dois".into(),
                ))
            }
        };
        let msgs = [Mensagem::usuario(prompt)];
        let r = tokio::select! {
            biased;
            _ = ctx.cancelar.cancelled() => return Err(ErroFerramenta::Cancelada),
            r = ajudante.cerebro.pensar(sistema, &msgs, &[]) => r,
        }
        .map_err(|e| ErroFerramenta::falhou(format!("{}: {e:?}", ajudante.alvo)))?;
        let uso = r.uso.unwrap_or_default();
        let custo = r.uso.as_ref().and_then(|u| self.custo(ajudante, u));
        Ok(Saida::texto(r.texto()).com_dados(json!({
            "modelo": ajudante.alvo,
            "uso": uso,
            "custo_usd": custo,
        })))
    }
}

/// O uso que `modelo.perguntar` e `conselheiro.perguntar` deixam em `dados` (tokens, custo):
/// `uso` é o próprio [`UsoConversa`] serializado.
pub fn uso_de(dados: &Value) -> (UsoConversa, Option<f64>) {
    (
        serde_json::from_value(dados["uso"].clone()).unwrap_or_default(),
        dados["custo_usd"].as_f64(),
    )
}
