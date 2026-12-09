//! `modelo.perguntar`: uma pergunta de uma volta só a um modelo ajudante que o bot liberou em
//! `[modelos] ajudantes` (por exemplo, um modelo barato da GhostCLI). Direto ou de dentro de
//! um programa do code mode, o que permite mandar várias perguntas em paralelo
//! (`Promise.all` / `zylos.paralelo`). Os tokens e o custo entram na conta da execução.

use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};
use zylos_pensar::conversa::{Mensagem, UsoConversa};

use crate::{Cerebro, Precificador};

/// Nome da ferramenta.
pub const PERGUNTAR: &str = "modelo.perguntar";

const MAX_PROMPT: usize = 60_000;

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
                 Modelos: {} (o primeiro é o padrão).",
                alvos.join(", ")
            ),
            json!({
                "type": "object",
                "properties": {
                    "prompt": {"type": "string", "minLength": 1, "maxLength": MAX_PROMPT},
                    "sistema": {"type": "string", "maxLength": 8000,
                                "description": "instrução de sistema (opcional)"},
                    "modelo": {"enum": alvos}
                },
                "required": ["prompt"],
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
        let prompt = a["prompt"].as_str().unwrap_or_default();
        let sistema = a["sistema"].as_str().unwrap_or_default();
        let msgs = [Mensagem::usuario(prompt)];
        let r = tokio::select! {
            biased;
            _ = ctx.cancelar.cancelled() => return Err(ErroFerramenta::Cancelada),
            r = ajudante.cerebro.pensar(sistema, &msgs, &[]) => r,
        }
        .map_err(|e| ErroFerramenta::falhou(format!("{}: {e:?}", ajudante.alvo)))?;
        let uso = r.uso.unwrap_or_default();
        let custo = r.uso.as_ref().and_then(|u| {
            self.precificador.as_ref().and_then(|p| {
                p.custo_usd(ajudante.cerebro.provedor(), ajudante.cerebro.modelo(), u)
            })
        });
        Ok(Saida::texto(r.texto()).com_dados(json!({
            "modelo": ajudante.alvo,
            "uso": uso_json(&uso),
            "custo_usd": custo,
        })))
    }
}

fn uso_json(u: &UsoConversa) -> Value {
    json!({
        "entrada": u.entrada,
        "saida": u.saida,
        "cache_lido": u.cache_lido,
        "cache_escrito": u.cache_escrito,
    })
}

/// O uso que `modelo.perguntar` deixou em `dados` (tokens, custo).
pub fn uso_de(dados: &Value) -> (UsoConversa, Option<f64>) {
    let n = |k: &str| dados["uso"][k].as_u64().unwrap_or(0);
    (
        UsoConversa {
            entrada: n("entrada"),
            saida: n("saida"),
            cache_lido: n("cache_lido"),
            cache_escrito: n("cache_escrito"),
            rapido: dados["uso"]["rapido"].as_bool().unwrap_or(false),
            cache_fora_da_entrada: false,
        },
        dados["custo_usd"].as_f64(),
    )
}
