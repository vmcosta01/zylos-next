//! `microsoft.*` (93.5): e-mail, agenda, tarefas e OneDrive da pessoa, pelo Microsoft Graph.
//! Guardar não avisa ninguém; o que chega a outra pessoa ou some daqui espera o sim.

use std::sync::Arc;

use async_trait::async_trait;
use chrono::{DateTime, Local, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta, TimeZone, Utc};
use reqwest::Method;
use serde_json::{json, Value};

use crate::conta::{rede_do_servico, Conta};
use crate::http::{Corpo, OpcoesHttp, Pedido};
use crate::{Cancelamento, Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// O nome do login guardado, o mesmo do conector na tela Integrações.
pub const LOGIN: &str = "microsoft";

#[derive(Clone)]
pub struct Enderecos {
    pub api: String,
    pub rede: OpcoesHttp,
}

impl Default for Enderecos {
    fn default() -> Self {
        Enderecos {
            api: "https://graph.microsoft.com/v1.0".into(),
            rede: rede_do_servico(),
        }
    }
}

pub fn ferramentas(e: Enderecos) -> Vec<Arc<dyn Ferramenta>> {
    let id =
        |d: &str| json!({ "type": "string", "pattern": "^[A-Za-z0-9_=!-]+$", "description": d });
    let texto = |d: &str| json!({ "type": "string", "minLength": 1, "description": d });
    let gente =
        json!({ "type": "array", "items": { "type": "string", "pattern": "^[^@\\s]+@[^@\\s]+$" } });
    vec![
        Arc::new(Ler {
            perfil: Perfil::novo(
                "microsoft.ler",
                "Lê a conta Microsoft da pessoa: os e-mails, um e-mail inteiro, a agenda, a lista \
                 de arquivos do OneDrive, as listas de tarefas e as tarefas de uma lista.",
                json!({
                    "type": "object",
                    "properties": {
                        "o_que": { "type": "string", "enum": ["emails", "email", "agenda", "arquivos", "listas", "tarefas"] },
                        "id": id("do e-mail (email), da pasta (arquivos) ou da lista (tarefas)"),
                        "busca": texto("em emails e arquivos"),
                        "de": texto("na agenda, AAAA-MM-DD; sem ela, hoje"),
                        "ate": texto("na agenda, AAAA-MM-DD; sem ela, 7 dias depois de `de`")
                    },
                    "required": ["o_que"],
                    "additionalProperties": false
                }),
                Efeito::Rede,
            )
            .com_conteudo_externo(),
            e: e.clone(),
        }),
        Arc::new(Guardar {
            perfil: Perfil::novo(
                "microsoft.guardar",
                "Guarda na conta Microsoft da pessoa um rascunho de e-mail, o rascunho de uma \
                 resposta, um evento só dela ou uma tarefa. Ninguém recebe nada; evento com \
                 convidados é microsoft.enviar.",
                json!({
                    "type": "object",
                    "properties": {
                        "o_que": { "type": "string", "enum": ["rascunho", "resposta", "evento", "tarefa"] },
                        "id": id("do e-mail respondido (resposta) ou da lista (tarefa)"),
                        "assunto": texto("do rascunho, do evento ou da tarefa"),
                        "texto": texto("o corpo"),
                        "para": gente.clone(),
                        "cc": gente.clone(),
                        "inicio": texto("do evento, RFC 3339"),
                        "fim": texto("do evento, ou o prazo da tarefa, RFC 3339"),
                        "lugar": texto("do evento")
                    },
                    "required": ["o_que"],
                    "additionalProperties": false
                }),
                Efeito::EscritaExterna,
            ),
            e: e.clone(),
        }),
        Arc::new(Enviar {
            perfil: Perfil::novo(
                "microsoft.enviar",
                "Envia um rascunho guardado ou cria um evento com convidados, que recebem o \
                 convite. Cada envio espera o sim. No rascunho, mande assunto, para, cc e texto \
                 iguais aos que microsoft.ler mostra: é o que a pessoa aprova.",
                json!({
                    "type": "object",
                    "properties": {
                        "o_que": { "type": "string", "enum": ["rascunho", "convite"] },
                        "id": id("do rascunho"),
                        "assunto": texto("do e-mail ou do evento"),
                        "para": { "type": "array", "minItems": 1, "items": gente["items"] },
                        "cc": gente,
                        "texto": { "type": "string" },
                        "inicio": texto("do convite, RFC 3339"),
                        "fim": texto("do convite, RFC 3339"),
                        "lugar": texto("do convite")
                    },
                    "required": ["o_que", "assunto", "para", "texto"],
                    "additionalProperties": false
                }),
                Efeito::Irreversivel,
            )
            .com_aprovacao_obrigatoria(true),
            e: e.clone(),
        }),
        Arc::new(Apagar {
            perfil: Perfil::novo(
                "microsoft.apagar",
                "Põe na lixeira um e-mail, um evento ou um arquivo do OneDrive da pessoa. Cada \
                 uso espera o sim.",
                json!({
                    "type": "object",
                    "properties": {
                        "o_que": { "type": "string", "enum": ["email", "evento", "arquivo"] },
                        "id": id("como microsoft.ler devolveu"),
                        "titulo": { "type": "string", "description": "o assunto ou o nome atual, que a pessoa vai ler" }
                    },
                    "required": ["o_que", "id", "titulo"],
                    "additionalProperties": false
                }),
                Efeito::EscritaExterna,
            )
            .com_aprovacao_obrigatoria(true),
            e,
        }),
    ]
}

fn invalido(m: impl Into<String>) -> ErroFerramenta {
    ErroFerramenta::ArgumentosInvalidos(m.into())
}

fn campo<'a>(a: &'a Value, c: &str) -> &'a str {
    a[c].as_str().unwrap_or_default()
}

fn preciso<'a>(a: &'a Value, c: &str) -> Result<&'a str, ErroFerramenta> {
    a[c].as_str().ok_or_else(|| invalido(format!("falta {c}")))
}

fn itens(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}

struct Graph<'a> {
    api: &'a str,
    conta: Conta<'a>,
}

impl<'a> Graph<'a> {
    async fn abrir(e: &'a Enderecos, ctx: &'a Contexto) -> Result<Graph<'a>, ErroFerramenta> {
        Ok(Graph {
            api: &e.api,
            conta: Conta::do_login(LOGIN, "Microsoft 365 e Outlook", &e.rede, &ctx.cancelar)
                .await?,
        })
    }

    async fn ler(
        &mut self,
        caminho: &str,
        consulta: &[(&str, &str)],
    ) -> Result<Value, ErroFerramenta> {
        let r = self
            .conta
            .ler(Pedido {
                metodo: Method::GET,
                url: format!("{}/me/{caminho}", self.api),
                cabecalhos: vec![(
                    "Prefer".into(),
                    r#"outlook.body-content-type="text", outlook.timezone="UTC""#.into(),
                )],
                consulta: consulta
                    .iter()
                    .map(|(k, v)| (k.to_string(), v.to_string()))
                    .collect(),
                corpo: None,
            })
            .await?;
        json_do_graph(r.status, &r.corpo)
    }

    async fn mandar(
        &mut self,
        metodo: Method,
        caminho: &str,
        corpo: Option<Value>,
    ) -> Result<Value, ErroFerramenta> {
        let r = self
            .conta
            .mudar(Pedido {
                metodo,
                url: format!("{}/me/{caminho}", self.api),
                cabecalhos: vec![],
                consulta: vec![],
                corpo: corpo.map(Corpo::Json),
            })
            .await?;
        json_do_graph(r.status, &r.corpo)
    }
}

/// Enviar e apagar respondem sem corpo.
fn json_do_graph(status: u16, corpo: &str) -> Result<Value, ErroFerramenta> {
    let v: Value = serde_json::from_str(corpo).unwrap_or(Value::Null);
    if (200..300).contains(&status) {
        return Ok(v);
    }
    let motivo = v["error"]["message"].as_str().unwrap_or("sem explicação");
    Err(ErroFerramenta::falhou(match status {
        403 => format!(
            "a Microsoft não deixou: {motivo}. Faltou permissão no login, ou o administrador da \
             empresa não liberou o aplicativo"
        ),
        404 => format!("não existe mais na conta Microsoft: {motivo}"),
        _ => format!("a Microsoft recusou (código {status}): {motivo}"),
    }))
}

fn pessoas(v: &Value) -> Vec<&str> {
    itens(v)
        .filter_map(|p| p["emailAddress"]["address"].as_str())
        .collect()
}

fn para_o_graph(lista: &Value) -> Vec<Value> {
    itens(lista)
        .map(|e| json!({ "emailAddress": { "address": e } }))
        .collect()
}

fn mesmas_pessoas(pedido: &Value, no_rascunho: &Value) -> bool {
    let ordenar = |v: Vec<&str>| {
        let mut v: Vec<_> = v.iter().map(|e| e.to_lowercase()).collect();
        v.sort();
        v
    };
    ordenar(itens(pedido).filter_map(Value::as_str).collect()) == ordenar(pessoas(no_rascunho))
}

/// A Microsoft troca quebras de linha e espaços ao guardar.
fn mesmo_texto(a: &str, b: &str) -> bool {
    a.split_whitespace().eq(b.split_whitespace())
}

fn dia(a: &Value, c: &str) -> Result<Option<NaiveDate>, ErroFerramenta> {
    a[c].as_str()
        .map(|t| {
            t.parse()
                .map_err(|_| invalido(format!("{c}: use AAAA-MM-DD")))
        })
        .transpose()
}

/// O começo do dia no fuso do computador, como o Graph recebe.
fn comeco_do_dia(d: NaiveDate) -> String {
    let naive = d.and_time(NaiveTime::MIN);
    let local = Local.from_local_datetime(&naive).earliest();
    let utc = local.map_or(naive.and_utc(), |l| l.with_timezone(&Utc));
    utc.format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

/// A hora que o Graph manda em UTC, no fuso do computador; evento do dia inteiro só tem data.
fn quando(v: &Value, dia_inteiro: bool) -> String {
    let t = campo(v, "dateTime");
    match t.parse::<NaiveDateTime>() {
        Ok(d) if dia_inteiro => d.date().to_string(),
        Ok(d) => d.and_utc().with_timezone(&Local).to_rfc3339(),
        Err(_) => t.to_string(),
    }
}

fn hora(a: &Value, c: &str) -> Result<DateTime<chrono::FixedOffset>, ErroFerramenta> {
    DateTime::parse_from_rfc3339(preciso(a, c)?)
        .map_err(|_| invalido(format!("{c}: use RFC 3339, como 2027-01-31T18:00:00-03:00")))
}

fn evento(a: &Value) -> Result<Value, ErroFerramenta> {
    let (inicio, fim) = (hora(a, "inicio")?.to_utc(), hora(a, "fim")?.to_utc());
    if fim <= inicio {
        return Err(invalido("fim vem antes de inicio"));
    }
    let utc = |d: DateTime<Utc>| json!({ "dateTime": d.format("%Y-%m-%dT%H:%M:%S").to_string(), "timeZone": "UTC" });
    Ok(json!({
        "subject": preciso(a, "assunto")?,
        "body": { "contentType": "Text", "content": campo(a, "texto") },
        "start": utc(inicio),
        "end": utc(fim),
        "location": { "displayName": campo(a, "lugar") },
        "attendees": itens(&a["para"])
            .map(|e| json!({ "emailAddress": { "address": e }, "type": "required" }))
            .collect::<Vec<_>>(),
    }))
}

struct Ler {
    perfil: Perfil,
    e: Enderecos,
}

#[async_trait]
impl Ferramenta for Ler {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let mut g = Graph::abrir(&self.e, ctx).await?;
        let dados = match campo(&a, "o_que") {
            "emails" => {
                let busca = format!("\"{}\"", campo(&a, "busca").replace(['"', '\\'], " "));
                // O Graph não ordena uma busca: ela já vem por data.
                let ordem = match a["busca"].is_null() {
                    true => ("$orderby", "receivedDateTime desc"),
                    false => ("$search", busca.as_str()),
                };
                let campos =
                    "id,subject,from,receivedDateTime,isRead,isDraft,bodyPreview,hasAttachments";
                let v = g
                    .ler("messages", &[("$top", "20"), ("$select", campos), ordem])
                    .await?;
                itens(&v["value"])
                    .map(|m| {
                        json!({
                            "id": m["id"],
                            "assunto": m["subject"],
                            "de": m["from"]["emailAddress"]["address"],
                            "recebido": m["receivedDateTime"],
                            "lido": m["isRead"],
                            "rascunho": m["isDraft"],
                            "anexos": m["hasAttachments"],
                            "comeco": m["bodyPreview"],
                        })
                    })
                    .collect()
            }
            "email" => {
                let campos = "id,subject,from,toRecipients,ccRecipients,receivedDateTime,isDraft,hasAttachments,body";
                let v = g
                    .ler(
                        &format!("messages/{}", preciso(&a, "id")?),
                        &[("$select", campos)],
                    )
                    .await?;
                json!({
                    "id": v["id"],
                    "assunto": v["subject"],
                    "de": v["from"]["emailAddress"]["address"],
                    "para": pessoas(&v["toRecipients"]),
                    "cc": pessoas(&v["ccRecipients"]),
                    "recebido": v["receivedDateTime"],
                    "rascunho": v["isDraft"],
                    "anexos": v["hasAttachments"],
                    "texto": v["body"]["content"],
                })
            }
            "agenda" => {
                let de = dia(&a, "de")?.unwrap_or_else(|| Local::now().date_naive());
                let ate = dia(&a, "ate")?.unwrap_or(de + TimeDelta::days(7));
                if ate < de {
                    return Err(invalido("ate vem antes de de"));
                }
                let consulta = [
                    ("startDateTime", comeco_do_dia(de)),
                    ("endDateTime", comeco_do_dia(ate + TimeDelta::days(1))),
                ];
                let consulta = [
                    (consulta[0].0, consulta[0].1.as_str()),
                    (consulta[1].0, consulta[1].1.as_str()),
                    ("$top", "50"),
                    (
                        "$select",
                        "id,subject,start,end,isAllDay,location,attendees,isOrganizer",
                    ),
                    ("$orderby", "start/dateTime"),
                ];
                let v = g.ler("calendarView", &consulta).await?;
                itens(&v["value"])
                    .map(|e| {
                        let dia_inteiro = e["isAllDay"] == true;
                        json!({
                            "id": e["id"],
                            "assunto": e["subject"],
                            "inicio": quando(&e["start"], dia_inteiro),
                            "fim": quando(&e["end"], dia_inteiro),
                            "dia_inteiro": dia_inteiro,
                            "lugar": e["location"]["displayName"],
                            "convidados": pessoas(&e["attendees"]),
                            "organizo": e["isOrganizer"],
                        })
                    })
                    .collect()
            }
            "arquivos" => {
                let caminho = match (a["busca"].as_str(), a["id"].as_str()) {
                    (Some(b), _) => {
                        let b: String =
                            url::form_urlencoded::byte_serialize(b.replace('\'', "''").as_bytes())
                                .collect();
                        format!("drive/root/search(q='{}')", b.replace('+', "%20"))
                    }
                    (None, Some(id)) => format!("drive/items/{id}/children"),
                    (None, None) => "drive/root/children".to_string(),
                };
                let campos = "id,name,size,folder,webUrl,lastModifiedDateTime";
                let v = g
                    .ler(&caminho, &[("$top", "100"), ("$select", campos)])
                    .await?;
                itens(&v["value"])
                    .map(|f| {
                        json!({
                            "id": f["id"],
                            "nome": f["name"],
                            "pasta": f["folder"].is_object(),
                            "bytes": f["size"],
                            "mudou": f["lastModifiedDateTime"],
                            "link": f["webUrl"],
                        })
                    })
                    .collect()
            }
            "listas" => itens(&g.ler("todo/lists", &[]).await?["value"])
                .map(|l| json!({ "id": l["id"], "nome": l["displayName"] }))
                .collect(),
            _ => {
                let caminho = format!("todo/lists/{}/tasks", preciso(&a, "id")?);
                let v = g
                    .ler(&caminho, &[("$filter", "status ne 'completed'")])
                    .await?;
                itens(&v["value"])
                    .map(|t| {
                        json!({
                            "id": t["id"],
                            "titulo": t["title"],
                            "prazo": campo(&t["dueDateTime"], "dateTime").get(..10),
                        })
                    })
                    .collect()
            }
        };
        Ok(Saida::texto(format!("{dados:#}")).com_dados(dados))
    }
}

struct Guardar {
    perfil: Perfil,
    e: Enderecos,
}

#[async_trait]
impl Ferramenta for Guardar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let o_que = campo(&a, "o_que");
        if o_que != "rascunho" && !(a["para"].is_null() && a["cc"].is_null()) {
            return Err(invalido(
                "para e cc são só do rascunho; evento com convidados é microsoft.enviar",
            ));
        }
        let (caminho, corpo) = match o_que {
            "rascunho" => (
                "messages".to_string(),
                json!({
                    "subject": preciso(&a, "assunto")?,
                    "body": { "contentType": "Text", "content": campo(&a, "texto") },
                    "toRecipients": para_o_graph(&a["para"]),
                    "ccRecipients": para_o_graph(&a["cc"]),
                }),
            ),
            "resposta" => (
                format!("messages/{}/createReply", preciso(&a, "id")?),
                json!({ "comment": preciso(&a, "texto")? }),
            ),
            "evento" => ("events".to_string(), evento(&a)?),
            _ => {
                let mut tarefa = json!({ "title": preciso(&a, "assunto")? });
                if !a["texto"].is_null() {
                    tarefa["body"] = json!({ "contentType": "text", "content": a["texto"] });
                }
                if !a["fim"].is_null() {
                    // O prazo é um dia, o que a pessoa escreveu: em UTC ele viraria outro.
                    let dia = hora(&a, "fim")?.date_naive();
                    tarefa["dueDateTime"] =
                        json!({ "dateTime": format!("{dia}T00:00:00"), "timeZone": "UTC" });
                }
                (format!("todo/lists/{}/tasks", preciso(&a, "id")?), tarefa)
            }
        };
        let v = Graph::abrir(&self.e, ctx)
            .await?
            .mandar(Method::POST, &caminho, Some(corpo))
            .await?;
        let id = v["id"].as_str().ok_or_else(|| {
            ErroFerramenta::falhou("a Microsoft não disse o id; confira na conta antes de repetir")
        })?;
        Ok(
            Saida::texto(format!("Guardado: {o_que}, id {id}. Ninguém recebeu nada."))
                .com_dados(json!({ "id": id })),
        )
    }
}

struct Enviar {
    perfil: Perfil,
    e: Enderecos,
}

#[async_trait]
impl Ferramenta for Enviar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn aprovacao_pelo_alvo(&self, a: &Value, _c: &Cancelamento) -> Option<String> {
        let nomes = |c: &str| {
            let v: Vec<_> = itens(&a[c]).filter_map(Value::as_str).collect();
            v.join(", ")
        };
        let mut quem = nomes("para");
        if !nomes("cc").is_empty() {
            quem = format!("{quem}, com cópia para {}", nomes("cc"));
        }
        let assunto = campo(a, "assunto");
        Some(if campo(a, "o_que") == "convite" {
            format!(
                "Convidar {quem} para \"{assunto}\", em {}",
                campo(a, "inicio")
            )
        } else {
            format!("Enviar o e-mail \"{assunto}\" para {quem}")
        })
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        if campo(&a, "o_que") == "convite" {
            if !a["cc"].is_null() || !a["id"].is_null() {
                return Err(invalido("convite não tem cc nem id: ponha todos em para"));
            }
            let corpo = evento(&a)?;
            Graph::abrir(&self.e, ctx)
                .await?
                .mandar(Method::POST, "events", Some(corpo))
                .await?;
            return Ok(Saida::texto("Convite enviado."));
        }
        let caminho = format!("messages/{}", preciso(&a, "id")?);
        let mut g = Graph::abrir(&self.e, ctx).await?;
        let campos = "subject,isDraft,toRecipients,ccRecipients,bccRecipients,hasAttachments,body";
        let v = g.ler(&caminho, &[("$select", campos)]).await?;
        // A pessoa aprovou o que leu nos argumentos.
        let diferente = if v["isDraft"] != true {
            Some("isto não é um rascunho")
        } else if v["subject"] != a["assunto"] {
            Some("o assunto do rascunho é outro")
        } else if !mesmas_pessoas(&a["para"], &v["toRecipients"])
            || !mesmas_pessoas(&a["cc"], &v["ccRecipients"])
        {
            Some("os destinatários do rascunho são outros")
        } else if !pessoas(&v["bccRecipients"]).is_empty() {
            Some("o rascunho tem cópia oculta; a pessoa envia pelo Outlook")
        } else if v["hasAttachments"] == true {
            Some("o rascunho tem anexo, que não aparece no pedido; a pessoa envia pelo Outlook")
        } else if !mesmo_texto(campo(&a, "texto"), campo(&v["body"], "content")) {
            Some("o texto do rascunho é outro")
        } else {
            None
        };
        if let Some(motivo) = diferente {
            return Err(invalido(format!(
                "nada foi enviado: {motivo}. Leia de novo com microsoft.ler"
            )));
        }
        g.mandar(Method::POST, &format!("{caminho}/send"), None)
            .await?;
        Ok(Saida::texto("E-mail enviado."))
    }
}

struct Apagar {
    perfil: Perfil,
    e: Enderecos,
}

#[async_trait]
impl Ferramenta for Apagar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn aprovacao_pelo_alvo(&self, a: &Value, _c: &Cancelamento) -> Option<String> {
        let o_que = match campo(a, "o_que") {
            "email" => "o e-mail",
            "evento" => "o evento",
            _ => "o arquivo do OneDrive",
        };
        Some(format!("Apagar {o_que} \"{}\"", campo(a, "titulo")))
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let id = campo(&a, "id");
        let (caminho, campos, titulo) = match campo(&a, "o_que") {
            "email" => (format!("messages/{id}"), "subject", "subject"),
            "evento" => (
                format!("events/{id}"),
                "subject,attendees,isOrganizer",
                "subject",
            ),
            _ => (format!("drive/items/{id}"), "name", "name"),
        };
        let mut g = Graph::abrir(&self.e, ctx).await?;
        let v = g.ler(&caminho, &[("$select", campos)]).await?;
        if campo(&v, titulo) != campo(&a, "titulo") {
            return Err(invalido(format!(
                "nada foi apagado: o título é \"{}\"",
                campo(&v, titulo)
            )));
        }
        if v["isOrganizer"] == true && !pessoas(&v["attendees"]).is_empty() {
            return Err(invalido(
                "nada foi apagado: os convidados receberiam um cancelamento. A pessoa cancela \
                 pelo Outlook",
            ));
        }
        if campo(&a, "o_que") == "email" {
            let lixeira = json!({ "destinationId": "deleteditems" });
            g.mandar(Method::POST, &format!("{caminho}/move"), Some(lixeira))
                .await?;
        } else {
            g.mandar(Method::DELETE, &caminho, None).await?;
        }
        Ok(Saida::texto("Está na lixeira."))
    }
}
