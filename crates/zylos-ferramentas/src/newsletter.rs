//! `newsletter.*` (93.13): newsletter pelo Brevo.
//!
//! Ler não mostra e-mail de contato: só listas, remetentes e números. Enviar pede o sim a cada
//! uso, e confere no serviço o assunto, a lista e o número de pessoas antes de disparar.

use std::sync::Arc;

use async_trait::async_trait;
use reqwest::Method;
use serde_json::{json, Value};

use crate::conta::{chave, rede_do_servico, Conta};
use crate::http::{Corpo, OpcoesHttp, Pedido, Resposta};
use crate::{arquivos, Cancelamento, Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

#[derive(Clone)]
pub struct Brevo {
    pub api: String,
    pub rede: OpcoesHttp,
}

impl Default for Brevo {
    fn default() -> Self {
        Brevo {
            api: "https://api.brevo.com/v3".into(),
            rede: rede_do_servico(),
        }
    }
}

pub fn ferramentas(b: Brevo) -> Vec<Arc<dyn Ferramenta>> {
    let texto = |d: &str| json!({ "type": "string", "minLength": 1, "description": d });
    let id = |d: &str| json!({ "type": "integer", "minimum": 1, "description": d });
    vec![
        Arc::new(Ler {
            perfil: Perfil::novo(
                "newsletter.ler",
                "Lê as listas, os remetentes e as campanhas do Brevo. Com campanha, traz só os \
                 números dela: quantos receberam, abriram e clicaram. Nunca traz e-mail de \
                 contato.",
                json!({
                    "type": "object",
                    "properties": {
                        "campanha": id("a campanha, como newsletter.ler devolveu"),
                    },
                    "additionalProperties": false
                }),
                Efeito::Rede,
            )
            .com_conteudo_externo(),
            brevo: b.clone(),
        }),
        Arc::new(Montar {
            perfil: Perfil::novo(
                "newsletter.montar",
                "Cria um rascunho de campanha no Brevo, sem enviar. O conteúdo é o html ou \
                 um arquivo .html da pasta de trabalho: exatamente um dos dois.",
                json!({
                    "type": "object",
                    "properties": {
                        "assunto": texto("o assunto da campanha"),
                        "previa": { "type": "string", "description": "o texto de prévia, se houver" },
                        "html": { "type": "string", "minLength": 1, "description": "o conteúdo em HTML" },
                        "arquivo": texto("arquivo .html da pasta de trabalho"),
                        "lista": id("a lista"),
                        "remetente": id("quem assina"),
                    },
                    "required": ["assunto", "lista", "remetente"],
                    "additionalProperties": false
                }),
                Efeito::EscritaExterna,
            ),
            brevo: b.clone(),
        }),
        Arc::new(Enviar {
            perfil: Perfil::novo(
                "newsletter.enviar",
                "Envia um rascunho do Brevo agora. A pessoa aprova cada envio, e o que ela \
                 aprova é conferido no serviço antes de disparar.",
                json!({
                    "type": "object",
                    "properties": {
                        "campanha": id("a campanha"),
                        "assunto": texto("o assunto, exatamente como está no Brevo"),
                        "lista": texto("o nome da lista, exatamente como está no Brevo"),
                        "pessoas": id("quantas pessoas a lista tem"),
                    },
                    "required": ["campanha", "assunto", "lista", "pessoas"],
                    "additionalProperties": false
                }),
                Efeito::Irreversivel,
            )
            .com_aprovacao_obrigatoria(true),
            brevo: b,
        }),
    ]
}

fn invalido(m: impl Into<String>) -> ErroFerramenta {
    ErroFerramenta::ArgumentosInvalidos(m.into())
}

fn campo<'a>(a: &'a Value, c: &str) -> &'a str {
    a[c].as_str().unwrap_or_default()
}

fn resposta(v: Value) -> Result<Saida, ErroFerramenta> {
    Ok(Saida::texto(format!("{v:#}")).com_dados(v))
}

fn itens(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}

impl Brevo {
    fn abrir<'a>(&'a self, ctx: &'a Contexto) -> Result<Conversa<'a>, ErroFerramenta> {
        Ok(Conversa {
            api: &self.api,
            conta: Conta {
                nome: "O Brevo",
                login: None,
                credencial: chave(
                    ctx,
                    "BREVO_CHAVE",
                    "a chave se cria em app.brevo.com, em Configurações → SMTP e API",
                )?,
                cabecalho: ("api-key", ""),
                rede: &self.rede,
                cancelar: &ctx.cancelar,
            },
        })
    }
}

struct Conversa<'a> {
    api: &'a str,
    conta: Conta<'a>,
}

impl Conversa<'_> {
    async fn ler(
        &mut self,
        caminho: &str,
        consulta: &[(&str, &str)],
    ) -> Result<Value, ErroFerramenta> {
        let r = self
            .conta
            .ler(Pedido {
                metodo: Method::GET,
                url: format!("{}/{caminho}", self.api),
                cabecalhos: vec![],
                consulta: consulta
                    .iter()
                    .map(|(k, v)| (k.to_string(), v.to_string()))
                    .collect(),
                corpo: None,
            })
            .await?;
        json_do_brevo(&r)
    }

    async fn campanha(&mut self, id: &Value) -> Result<Value, ErroFerramenta> {
        self.ler(
            &format!("emailCampaigns/{id}"),
            &[
                ("statistics", "globalStats"),
                ("excludeHtmlContent", "true"),
            ],
        )
        .await
    }

    async fn mandar(&mut self, caminho: &str, corpo: Value) -> Result<Value, ErroFerramenta> {
        let r = self
            .conta
            .mudar(Pedido {
                metodo: Method::POST,
                url: format!("{}/{caminho}", self.api),
                cabecalhos: vec![],
                consulta: vec![],
                corpo: Some(Corpo::Json(corpo)),
            })
            .await?;
        json_do_brevo(&r)
    }
}

/// O envio responde sem corpo: vira `null`.
fn json_do_brevo(r: &Resposta) -> Result<Value, ErroFerramenta> {
    let v: Value = serde_json::from_str(&r.corpo).unwrap_or(Value::Null);
    if (200..300).contains(&r.status) {
        return Ok(v);
    }
    Err(ErroFerramenta::falhou(format!(
        "o Brevo recusou (código {}): {}",
        r.status,
        campo(&v, "message")
    )))
}

struct Ler {
    perfil: Perfil,
    brevo: Brevo,
}

#[async_trait]
impl Ferramenta for Ler {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let mut brevo = self.brevo.abrir(ctx)?;
        if a["campanha"].is_u64() {
            let c = brevo.campanha(&a["campanha"]).await?;
            let n = &c["statistics"]["globalStats"];
            return resposta(json!({
                "assunto": c["subject"],
                "status": c["status"],
                "enviados": n["sent"],
                "entregues": n["delivered"],
                "abriram": n["uniqueViews"],
                "clicaram": n["uniqueClicks"],
                "sairam_da_lista": n["unsubscriptions"],
                "devolvidos_de_vez": n["hardBounces"],
                "devolvidos_por_ora": n["softBounces"],
                "reclamaram": n["complaints"],
            }));
        }
        let listas = brevo.ler("contacts/lists", &[("limit", "50")]).await?;
        let remetentes = brevo.ler("senders", &[]).await?;
        let campanhas = brevo
            .ler(
                "emailCampaigns",
                &[
                    ("limit", "20"),
                    ("excludeHtmlContent", "true"),
                    ("sort", "desc"),
                ],
            )
            .await?;
        // Campo a campo: o que o Brevo mandar a mais, como contatos, não chega ao modelo.
        resposta(json!({
            "listas": itens(&listas["lists"])
                .map(|l| json!({ "id": l["id"], "nome": l["name"], "pessoas": l["totalSubscribers"] }))
                .collect::<Vec<_>>(),
            "total_de_listas": listas["count"],
            "remetentes": itens(&remetentes["senders"])
                .filter(|r| r["active"] == true)
                .map(|r| json!({ "id": r["id"], "nome": r["name"], "email": r["email"] }))
                .collect::<Vec<_>>(),
            "ultimas_campanhas": itens(&campanhas["campaigns"])
                .map(|c| json!({ "id": c["id"], "assunto": c["subject"], "status": c["status"] }))
                .collect::<Vec<_>>(),
        }))
    }
}

struct Montar {
    perfil: Perfil,
    brevo: Brevo,
}

#[async_trait]
impl Ferramenta for Montar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let html = match (a["html"].as_str(), a["arquivo"].as_str()) {
            (Some(html), None) => html.to_string(),
            (None, Some(nome)) if nome.ends_with(".html") => {
                let caminho = arquivos::resolver(&arquivos::raiz(ctx)?, nome)?;
                std::fs::read_to_string(caminho)
                    .map_err(|e| ErroFerramenta::falhou(format!("{nome}: {e}")))?
            }
            _ => return Err(invalido("mande html ou arquivo .html, um só")),
        };
        let mut corpo = json!({
            "name": a["assunto"],
            "subject": a["assunto"],
            "sender": { "id": a["remetente"] },
            "htmlContent": html,
            "recipients": { "listIds": [a["lista"]] },
        });
        if a["previa"].is_string() {
            corpo["previewText"] = a["previa"].clone();
        }
        let v = self
            .brevo
            .abrir(ctx)?
            .mandar("emailCampaigns", corpo)
            .await?;
        Ok(Saida::texto(format!(
            "Rascunho criado (campanha {}). Nada foi enviado.",
            v["id"]
        ))
        .com_dados(json!({ "id": v["id"] })))
    }
}

struct Enviar {
    perfil: Perfil,
    brevo: Brevo,
}

#[async_trait]
impl Ferramenta for Enviar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn aprovacao_pelo_alvo(&self, a: &Value, _c: &Cancelamento) -> Option<String> {
        Some(format!(
            "envia agora para {} pessoas da lista \"{}\"; não dá para desfazer",
            a["pessoas"],
            campo(a, "lista")
        ))
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let recusar = |motivo: String| {
            Err(ErroFerramenta::falhou(format!(
                "nada foi enviado: {motivo}"
            )))
        };
        let mut brevo = self.brevo.abrir(ctx)?;
        let c = brevo.campanha(&a["campanha"]).await?;
        if c["status"] != "draft" {
            return recusar(format!(
                "a campanha está em {}, e não em rascunho",
                c["status"]
            ));
        }
        let para = &c["recipients"];
        let listas: Vec<&Value> = itens(&para["lists"]).collect();
        let [id] = listas[..] else {
            return recusar(format!("a campanha tem {} listas, e não uma", listas.len()));
        };
        if itens(&para["segments"]).next().is_some() {
            return recusar("a campanha vai para um segmento, e não para a lista inteira".into());
        }
        let lista = brevo.ler(&format!("contacts/lists/{id}"), &[]).await?;
        // O sim foi dado ao que está nos argumentos: tem de ser o que o Brevo vai fazer.
        for (o_que, pedido, no_brevo) in [
            ("o assunto", &a["assunto"], &c["subject"]),
            ("a lista", &a["lista"], &lista["name"]),
            (
                "o número de pessoas",
                &a["pessoas"],
                &lista["totalSubscribers"],
            ),
        ] {
            if pedido != no_brevo {
                return recusar(format!("no Brevo, {o_que} é {no_brevo}, e não {pedido}"));
            }
        }
        brevo
            .mandar(
                &format!("emailCampaigns/{}/sendNow", a["campanha"]),
                json!({}),
            )
            .await?;
        Ok(Saida::texto(format!(
            "Enviado para {} pessoas da lista \"{}\".",
            a["pessoas"],
            campo(&a, "lista")
        )))
    }
}
