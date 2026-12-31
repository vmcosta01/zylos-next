//! `spotify.*` (93.9): buscar, tocar e montar lista na conta da pessoa.

use std::sync::Arc;

use async_trait::async_trait;
use reqwest::Method;
use serde_json::{json, Value};

use crate::conta::{rede_do_servico, Conta};
use crate::http::{Corpo, OpcoesHttp, Pedido};
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// O nome do login guardado, o mesmo do conector na tela Integrações.
pub const LOGIN: &str = "spotify";
/// Quantas faixas o Spotify aceita por pedido.
const LOTE: usize = 100;

#[derive(Clone)]
pub struct Enderecos {
    pub api: String,
    pub rede: OpcoesHttp,
}

impl Default for Enderecos {
    fn default() -> Self {
        Enderecos {
            api: "https://api.spotify.com/v1".into(),
            rede: rede_do_servico(),
        }
    }
}

pub fn ferramentas(e: Enderecos) -> Vec<Arc<dyn Ferramenta>> {
    let uris = json!({
        "type": "array",
        "minItems": 1,
        "items": { "type": "string", "pattern": "^spotify:[a-z]+:[A-Za-z0-9]+$" },
        "description": "como spotify.ler devolveu"
    });
    vec![
        Arc::new(Ler {
            perfil: Perfil::novo(
                "spotify.ler",
                "Lê o Spotify da pessoa: busca, os aparelhos, o que está tocando, as listas dela \
                 e as faixas de uma lista.",
                json!({
                    "type": "object",
                    "properties": {
                        "o_que": { "type": "string", "enum": ["busca", "aparelhos", "tocando", "listas", "faixas"] },
                        "busca": { "type": "string", "minLength": 1 },
                        "tipo": { "type": "string", "enum": ["track", "album", "artist", "playlist"], "description": "o que buscar; sem ele, faixa" },
                        "id": { "type": "string", "pattern": "^[A-Za-z0-9]+$", "description": "a lista, em faixas" }
                    },
                    "required": ["o_que"],
                    "additionalProperties": false
                }),
                Efeito::Rede,
            )
            .com_conteudo_externo(),
            e: e.clone(),
        }),
        Arc::new(Tocar {
            perfil: Perfil::novo(
                "spotify.tocar",
                "Controla o que toca no Spotify. Tocar sem uris continua de onde parou; com uris, \
                 toca as faixas, ou um só álbum, artista ou lista.",
                json!({
                    "type": "object",
                    "properties": {
                        "acao": { "type": "string", "enum": ["tocar", "pausar", "proxima", "anterior", "volume"] },
                        "uris": uris.clone(),
                        "aparelho": { "type": "string", "description": "o id do aparelho; sem ele, o que está ativo" },
                        "volume": { "type": "integer", "minimum": 0, "maximum": 100 }
                    },
                    "required": ["acao"],
                    "additionalProperties": false
                }),
                Efeito::EscritaExterna,
            )
            .com_equivalencia(&["acao"]),
            e: e.clone(),
        }),
        Arc::new(Lista {
            perfil: Perfil::novo(
                "spotify.lista",
                "Cria uma lista privada com o nome dado e põe as faixas, ou acrescenta as faixas \
                 a uma lista que já existe, pelo id. Mande nome ou id, um só.",
                json!({
                    "type": "object",
                    "properties": {
                        "nome": { "type": "string", "minLength": 1 },
                        "id": { "type": "string", "pattern": "^[A-Za-z0-9]+$" },
                        "uris": uris
                    },
                    "required": ["uris"],
                    "additionalProperties": false
                }),
                Efeito::EscritaExterna,
            ),
            e,
        }),
    ]
}

fn invalido(m: impl Into<String>) -> ErroFerramenta {
    ErroFerramenta::ArgumentosInvalidos(m.into())
}

fn itens(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}

struct Spotify<'a> {
    api: &'a str,
    conta: Conta<'a>,
}

impl<'a> Spotify<'a> {
    async fn abrir(e: &'a Enderecos, ctx: &'a Contexto) -> Result<Spotify<'a>, ErroFerramenta> {
        Ok(Spotify {
            api: &e.api,
            conta: Conta::do_login(LOGIN, "Spotify", &e.rede, &ctx.cancelar).await?,
        })
    }

    async fn pedir(
        &mut self,
        metodo: Method,
        caminho: &str,
        consulta: &[(&str, &str)],
        corpo: Option<Value>,
    ) -> Result<Value, ErroFerramenta> {
        let le = metodo == Method::GET;
        let pedido = Pedido {
            metodo,
            url: format!("{}/{caminho}", self.api),
            cabecalhos: vec![],
            consulta: consulta
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            corpo: corpo.map(Corpo::Json),
        };
        let r = if le {
            self.conta.ler(pedido).await?
        } else {
            self.conta.mudar(pedido).await?
        };
        // Os comandos de tocar respondem sem corpo, ou com um texto que não é JSON.
        let v = serde_json::from_str(&r.corpo).unwrap_or(Value::Null);
        if (200..300).contains(&r.status) {
            return Ok(v);
        }
        Err(erro_do_spotify(r.status, &v["error"]))
    }

    async fn ler(
        &mut self,
        caminho: &str,
        consulta: &[(&str, &str)],
    ) -> Result<Value, ErroFerramenta> {
        self.pedir(Method::GET, caminho, consulta, None).await
    }
}

fn erro_do_spotify(status: u16, e: &Value) -> ErroFerramenta {
    let mensagem = e["message"].as_str().unwrap_or("sem explicação");
    let premium =
        e["reason"] == "PREMIUM_REQUIRED" || mensagem.to_lowercase().contains("premium required");
    ErroFerramenta::falhou(match status {
        403 if premium => "o Spotify só deixa controlar a música em conta Premium; buscar e \
                           montar lista funcionam"
            .to_string(),
        403 => format!(
            "o Spotify recusou: {mensagem}. A conta pode não estar na lista de usuários do \
             aplicativo, ou o aparelho não aceita comando"
        ),
        404 if e["reason"] == "NO_ACTIVE_DEVICE" => {
            "nenhum aparelho ativo: abra o Spotify em algum aparelho".to_string()
        }
        _ => format!("o Spotify recusou (código {status}): {mensagem}"),
    })
}

fn faixa(v: &Value) -> Value {
    json!({
        "nome": v["name"],
        "artistas": itens(&v["artists"]).map(|a| &a["name"]).collect::<Vec<_>>(),
        "album": v["album"]["name"],
        "uri": v["uri"],
    })
}

fn nome_e_uri(v: &Value) -> Value {
    json!({ "nome": v["name"], "id": v["id"], "uri": v["uri"] })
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
        let mut s = Spotify::abrir(&self.e, ctx).await?;
        let dados = match a["o_que"].as_str().unwrap_or_default() {
            "busca" => {
                let busca = a["busca"].as_str().ok_or_else(|| invalido("falta busca"))?;
                let tipo = a["tipo"].as_str().unwrap_or("track");
                let v = s
                    .ler("search", &[("q", busca), ("type", tipo), ("limit", "10")])
                    .await?;
                let mostrar = if tipo == "track" { faixa } else { nome_e_uri };
                // O Spotify deixa `null` no lugar do que saiu do catálogo.
                itens(&v[format!("{tipo}s")]["items"])
                    .filter(|i| !i.is_null())
                    .map(mostrar)
                    .collect()
            }
            "aparelhos" => itens(&s.ler("me/player/devices", &[]).await?["devices"])
                .map(|d| {
                    json!({
                        "nome": d["name"],
                        "id": d["id"],
                        "tipo": d["type"],
                        "ativo": d["is_active"],
                        "volume": d["volume_percent"],
                    })
                })
                .collect(),
            "tocando" => {
                let v = s.ler("me/player", &[]).await?;
                if v["item"].is_null() {
                    return Ok(Saida::texto("Nada tocando."));
                }
                json!({
                    "tocando": v["is_playing"],
                    "aparelho": v["device"]["name"],
                    "faixa": faixa(&v["item"]),
                })
            }
            "listas" => itens(&s.ler("me/playlists", &[("limit", "50")]).await?["items"])
                .map(nome_e_uri)
                .collect(),
            _ => {
                let id = a["id"]
                    .as_str()
                    .ok_or_else(|| invalido("falta o id da lista"))?;
                let v = s
                    .ler(&format!("playlists/{id}/items"), &[("limit", "50")])
                    .await?;
                json!({
                    "total": v["total"],
                    "faixas": itens(&v["items"])
                        .map(|i| &i["item"])
                        .filter(|i| !i.is_null())
                        .map(faixa)
                        .collect::<Vec<_>>(),
                })
            }
        };
        Ok(Saida::texto(format!("{dados:#}")).com_dados(dados))
    }
}

struct Tocar {
    perfil: Perfil,
    e: Enderecos,
}

#[async_trait]
impl Ferramenta for Tocar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let volume = a["volume"].to_string();
        let mut consulta = Vec::new();
        if let Some(aparelho) = a["aparelho"].as_str() {
            consulta.push(("device_id", aparelho));
        }
        let (metodo, caminho, corpo) = match a["acao"].as_str().unwrap_or_default() {
            "tocar" => (Method::PUT, "play", Some(o_que_tocar(&a["uris"])?)),
            "pausar" => (Method::PUT, "pause", None),
            "proxima" => (Method::POST, "next", None),
            "anterior" => (Method::POST, "previous", None),
            _ if a["volume"].is_null() => return Err(invalido("falta o volume, de 0 a 100")),
            _ => {
                consulta.push(("volume_percent", &volume));
                (Method::PUT, "volume", None)
            }
        };
        Spotify::abrir(&self.e, ctx)
            .await?
            .pedir(metodo, &format!("me/player/{caminho}"), &consulta, corpo)
            .await?;
        Ok(Saida::texto("Feito."))
    }
}

/// Faixas vão juntas; álbum, artista e lista tocam um por vez.
fn o_que_tocar(uris: &Value) -> Result<Value, ErroFerramenta> {
    let lista: Vec<&str> = itens(uris).filter_map(Value::as_str).collect();
    if lista.is_empty() {
        return Ok(json!({}));
    }
    if lista.iter().all(|u| e_faixa(u)) {
        return Ok(json!({ "uris": lista }));
    }
    match lista[..] {
        [uma] => Ok(json!({ "context_uri": uma })),
        _ => Err(invalido(
            "várias uris, só de faixas; álbum, artista ou lista vai sozinho",
        )),
    }
}

fn e_faixa(uri: &str) -> bool {
    uri.starts_with("spotify:track:") || uri.starts_with("spotify:episode:")
}

struct Lista {
    perfil: Perfil,
    e: Enderecos,
}

#[async_trait]
impl Ferramenta for Lista {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let uris: Vec<&str> = itens(&a["uris"]).filter_map(Value::as_str).collect();
        if !uris.iter().all(|u| e_faixa(u)) {
            return Err(invalido("numa lista só entram faixas"));
        }
        let (nome, id) = (a["nome"].as_str(), a["id"].as_str());
        if nome.is_some() == id.is_some() {
            return Err(invalido("mande nome ou id, um só"));
        }
        let mut s = Spotify::abrir(&self.e, ctx).await?;
        let id = match id {
            Some(id) => id.to_string(),
            None => {
                let corpo = json!({ "name": nome, "public": false });
                let v = s
                    .pedir(Method::POST, "me/playlists", &[], Some(corpo))
                    .await?;
                v["id"]
                    .as_str()
                    .ok_or_else(|| ErroFerramenta::falhou("o Spotify não disse o id da lista"))?
                    .to_string()
            }
        };
        for (n, lote) in uris.chunks(LOTE).enumerate() {
            s.pedir(
                Method::POST,
                &format!("playlists/{id}/items"),
                &[],
                Some(json!({ "uris": lote })),
            )
            .await
            .map_err(|e| {
                ErroFerramenta::falhou(format!(
                    "a lista {id} existe e recebeu {} das {} faixas; depois: {e}",
                    n * LOTE,
                    uris.len()
                ))
            })?;
        }
        Ok(
            Saida::texto(format!("{} faixas na lista {id}.", uris.len()))
                .com_dados(json!({ "id": id })),
        )
    }
}
