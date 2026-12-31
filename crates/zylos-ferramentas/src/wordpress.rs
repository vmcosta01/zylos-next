//! `wordpress.*` (93.14): site e blog no WordPress, pela API REST oficial.
//!
//! A senha de aplicativo viaja só por https, no cabeçalho Authorization. Criar sempre nasce
//! como rascunho; publicar pede o sim a cada vez, com o título conferido no site.

use std::sync::Arc;

use async_trait::async_trait;
use base64::Engine;
use chrono::{DateTime, Utc};
use image::ImageFormat;
use reqwest::Method;
use serde_json::{json, Value};

use crate::conta::{chave, Conta};
use crate::http::{Anexo, Corpo, OpcoesHttp, Pedido, Resposta};
use crate::{arquivos, Cancelamento, Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

const MAX_IMAGEM: u64 = 8 * 1024 * 1024;

pub fn ferramentas(rede: OpcoesHttp) -> Vec<Arc<dyn Ferramenta>> {
    vec![
        Arc::new(Ler {
            perfil: Perfil::novo(
                "wordpress.ler",
                "Lê o site da pessoa no WordPress: lista publicações ou páginas, ou lê \
                 uma inteira pelo id.",
                json!({
                    "type": "object",
                    "properties": {
                        "tipo": { "type": "string", "enum": ["post", "pagina"] },
                        "id": { "type": "integer", "minimum": 1, "description": "sem id, lista" },
                        "busca": { "type": "string", "minLength": 1, "description": "só na lista" },
                    },
                    "required": ["tipo"],
                    "additionalProperties": false
                }),
                Efeito::Rede,
            )
            .com_conteudo_externo(),
            rede: rede.clone(),
        }),
        Arc::new(Guardar {
            perfil: Perfil::novo(
                "wordpress.guardar",
                "Cria ou muda um rascunho no WordPress. Ao criar, título e conteúdo são \
                 obrigatórios. Com id, só muda o que ainda é rascunho; o que já está no ar \
                 ou agendado vai por wordpress.publicar.",
                json!({
                    "type": "object",
                    "properties": {
                        "tipo": { "type": "string", "enum": ["post", "pagina"] },
                        "id": { "type": "integer", "minimum": 1 },
                        "titulo": { "type": "string", "minLength": 1 },
                        "conteudo": { "type": "string", "minLength": 1 },
                        "resumo": { "type": "string" },
                        "imagem": { "type": "string", "description": "jpg, png ou webp da pasta de trabalho; vira a imagem de destaque" },
                        "descricao_da_imagem": { "type": "string", "maxLength": 1000 },
                    },
                    "required": ["tipo"],
                    "additionalProperties": false
                }),
                Efeito::EscritaExterna,
            ),
            rede: rede.clone(),
        }),
        Arc::new(Publicar {
            perfil: Perfil::novo(
                "wordpress.publicar",
                "Põe no ar ou agenda uma publicação ou página do WordPress. O título \
                 precisa ser exatamente o do site; a pessoa aprova cada vez.",
                json!({
                    "type": "object",
                    "properties": {
                        "tipo": { "type": "string", "enum": ["post", "pagina"] },
                        "id": { "type": "integer", "minimum": 1 },
                        "titulo": { "type": "string", "minLength": 1 },
                        "conteudo": { "type": "string", "minLength": 1, "description": "troca o texto de uma que já está no ar" },
                        "quando": { "type": "string", "description": "RFC 3339, no futuro; sem ele, vai ao ar agora" },
                    },
                    "required": ["tipo", "id", "titulo"],
                    "additionalProperties": false
                }),
                Efeito::EscritaExterna,
            )
            .com_aprovacao_obrigatoria(true),
            rede,
        }),
    ]
}

fn invalido(m: impl Into<String>) -> ErroFerramenta {
    ErroFerramenta::ArgumentosInvalidos(m.into())
}

fn campo<'a>(a: &'a Value, c: &str) -> &'a str {
    a[c].as_str().unwrap_or_default()
}

/// O tipo só vira caminho por match: post é posts, pagina é pages.
fn caminho_de(a: &Value) -> Result<&'static str, ErroFerramenta> {
    match campo(a, "tipo") {
        "post" => Ok("posts"),
        "pagina" => Ok("pages"),
        _ => Err(invalido("tipo: use post ou pagina")),
    }
}

struct Site<'a> {
    /// `https://site/wp-json/wp/v2`
    api: String,
    conta: Conta<'a>,
}

impl<'a> Site<'a> {
    fn abrir(rede: &'a OpcoesHttp, ctx: &'a Contexto) -> Result<Site<'a>, ErroFerramenta> {
        let site = chave(ctx, "WORDPRESS_SITE", "é o endereço do site, com https://")?;
        let usuario = chave(ctx, "WORDPRESS_USUARIO", "é o nome de usuário no WordPress")?;
        let senha = chave(
            ctx,
            "WORDPRESS_SENHA",
            "é a senha de aplicativo, criada no painel do site em Usuários → Perfil",
        )?;
        let url = url::Url::parse(&site).map_err(|e| {
            ErroFerramenta::falhou(format!("WORDPRESS_SITE não é um endereço: {e}"))
        })?;
        if url.scheme() != "https" && !rede.permitir_privados {
            return Err(ErroFerramenta::falhou(
                "o site precisa ser https: sem isso a senha viaja aberta",
            ));
        }
        Ok(Site {
            api: format!("{}/wp-json/wp/v2", site.trim_end_matches('/')),
            conta: Conta {
                nome: "O WordPress",
                login: None,
                credencial: base64::engine::general_purpose::STANDARD
                    .encode(format!("{usuario}:{senha}")),
                cabecalho: ("Authorization", "Basic "),
                rede,
                cancelar: &ctx.cancelar,
            },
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
                url: format!("{}/{caminho}", self.api),
                cabecalhos: vec![],
                consulta: consulta
                    .iter()
                    .map(|(k, v)| (k.to_string(), v.to_string()))
                    .collect(),
                corpo: None,
            })
            .await?;
        json_do_site(&r)
    }

    /// Uma publicação com os textos como estão guardados, e não como o site os mostra.
    async fn publicacao(&mut self, caminho: &str, id: u64) -> Result<Value, ErroFerramenta> {
        self.ler(&format!("{caminho}/{id}"), &[("context", "edit")])
            .await
    }

    async fn mandar(&mut self, caminho: &str, corpo: Corpo) -> Result<Value, ErroFerramenta> {
        let r = self
            .conta
            .mudar(Pedido {
                metodo: Method::POST,
                url: format!("{}/{caminho}", self.api),
                cabecalhos: vec![],
                consulta: vec![],
                corpo: Some(corpo),
            })
            .await?;
        json_do_site(&r)
    }
}

fn json_do_site(r: &Resposta) -> Result<Value, ErroFerramenta> {
    let v: Option<Value> = serde_json::from_str(&r.corpo).ok();
    let erro = v.as_ref().map_or("", |v| campo(v, "message"));
    match (r.status, &v) {
        (200..=299, Some(v)) => Ok(v.clone()),
        (401, _) => Err(ErroFerramenta::falhou(format!(
            "o site recusou a senha de aplicativo (401). Ela se cria no painel, em Usuários → \
             Perfil. {erro}"
        ))),
        // Um site em WordPress responde em JSON até quando recusa.
        (_, None) => Err(sem_api()),
        (404, Some(v)) if v["code"] == "rest_no_route" => Err(sem_api()),
        (codigo, _) => Err(ErroFerramenta::falhou(format!(
            "o WordPress recusou (código {codigo}): {erro}"
        ))),
    }
}

fn sem_api() -> ErroFerramenta {
    ErroFerramenta::falhou(
        "a API do WordPress não respondeu neste endereço: confira WORDPRESS_SITE, se os links \
         permanentes do site não estão em \"Simples\" e se um plugin de segurança não a desligou",
    )
}

/// `raw` é o texto guardado; `rendered` troca traços e aspas por códigos de HTML.
fn texto_de<'a>(v: &'a Value, campo: &str) -> &'a str {
    let t = &v[campo];
    t["raw"]
        .as_str()
        .or_else(|| t["rendered"].as_str())
        .unwrap_or_default()
}

/// A imagem da pasta de trabalho, com o nome que o WordPress exige para aceitar o tipo.
fn imagem_de(ctx: &Contexto, nome: &str, descricao: &str) -> Result<Corpo, ErroFerramenta> {
    let falhou = |e: std::io::Error| ErroFerramenta::falhou(format!("{nome}: {e}"));
    let caminho = arquivos::resolver(&arquivos::raiz(ctx)?, nome)?;
    if std::fs::metadata(&caminho).map_err(falhou)?.len() > MAX_IMAGEM {
        return Err(ErroFerramenta::falhou("a imagem passa de 8 MB"));
    }
    let bytes = std::fs::read(&caminho).map_err(falhou)?;
    let tipo = match image::guess_format(&bytes) {
        Ok(ImageFormat::Jpeg) => "jpeg",
        Ok(ImageFormat::Png) => "png",
        Ok(ImageFormat::WebP) => "webp",
        _ => return Err(invalido("a imagem precisa ser jpg, png ou webp")),
    };
    Ok(Corpo::Multipart {
        campos: vec![("alt_text".into(), descricao.into())],
        arquivo: Anexo {
            campo: "file".into(),
            nome: format!("imagem.{tipo}"),
            tipo: format!("image/{tipo}"),
            bytes,
        },
    })
}

fn resposta(v: Value) -> Result<Saida, ErroFerramenta> {
    Ok(Saida::texto(format!("{v:#}")).com_dados(v))
}

struct Ler {
    perfil: Perfil,
    rede: OpcoesHttp,
}

#[async_trait]
impl Ferramenta for Ler {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let caminho = caminho_de(&a)?;
        let mut site = Site::abrir(&self.rede, ctx)?;
        if let Some(id) = a["id"].as_u64() {
            let v = site.publicacao(caminho, id).await?;
            return resposta(json!({
                "id": v["id"],
                "status": v["status"],
                "link": v["link"],
                "titulo": texto_de(&v, "title"),
                "conteudo": texto_de(&v, "content"),
                "resumo": texto_de(&v, "excerpt"),
            }));
        }
        let mut consulta = vec![
            ("context", "edit"),
            ("status", "any"),
            ("per_page", "20"),
            ("_fields", "id,status,title,link,modified"),
        ];
        if let Some(busca) = a["busca"].as_str() {
            consulta.push(("search", busca));
        }
        let v = site.ler(caminho, &consulta).await?;
        let itens: Vec<Value> = v
            .as_array()
            .into_iter()
            .flatten()
            .map(|i| {
                json!({
                    "id": i["id"],
                    "status": i["status"],
                    "titulo": texto_de(i, "title"),
                    "link": i["link"],
                    "mudou": i["modified"],
                })
            })
            .collect();
        resposta(json!(itens))
    }
}

struct Guardar {
    perfil: Perfil,
    rede: OpcoesHttp,
}

#[async_trait]
impl Ferramenta for Guardar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let mut caminho = caminho_de(&a)?.to_string();
        let mut corpo = json!({ "status": "draft" });
        for (nosso, deles) in [
            ("titulo", "title"),
            ("conteudo", "content"),
            ("resumo", "excerpt"),
        ] {
            if a[nosso].is_string() {
                corpo[deles] = a[nosso].clone();
            }
        }
        let mut site = Site::abrir(&self.rede, ctx)?;
        if let Some(id) = a["id"].as_u64() {
            let atual = site.publicacao(&caminho, id).await?;
            if atual["status"] != "draft" {
                return Err(ErroFerramenta::falhou(format!(
                    "\"{}\" não é mais rascunho (está em {}): o que já está no ar muda por \
                     wordpress.publicar",
                    texto_de(&atual, "title"),
                    campo(&atual, "status")
                )));
            }
            caminho = format!("{caminho}/{id}");
        } else if corpo["title"].is_null() || corpo["content"].is_null() {
            return Err(invalido("para criar, mande titulo e conteudo"));
        }
        if let Some(nome) = a["imagem"].as_str() {
            let imagem = imagem_de(ctx, nome, campo(&a, "descricao_da_imagem"))?;
            corpo["featured_media"] = site.mandar("media", imagem).await?["id"].clone();
        }
        let v = site.mandar(&caminho, Corpo::Json(corpo)).await?;
        Ok(Saida::texto(format!(
            "Rascunho guardado (id {}). Ninguém vê ainda; quem entrou no painel vê em {}",
            v["id"],
            campo(&v, "link")
        ))
        .com_dados(json!({ "id": v["id"], "link": v["link"] })))
    }
}

struct Publicar {
    perfil: Perfil,
    rede: OpcoesHttp,
}

#[async_trait]
impl Ferramenta for Publicar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn aprovacao_pelo_alvo(&self, a: &Value, _c: &Cancelamento) -> Option<String> {
        let titulo = campo(a, "titulo");
        let quando = a["quando"]
            .as_str()
            .map_or("agora".to_string(), |q| format!("em {q}"));
        Some(format!("põe \"{titulo}\" no site, para todos, {quando}"))
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let caminho = caminho_de(&a)?;
        let id = a["id"].as_u64().ok_or_else(|| invalido("falta o id"))?;
        let mut corpo = json!({ "status": "publish" });
        if let Some(quando) = a["quando"].as_str() {
            let instante = DateTime::parse_from_rfc3339(quando)
                .map_err(|_| invalido("quando: use uma data como 2027-01-05T12:00:00-03:00"))?
                .to_utc();
            if instante <= Utc::now() {
                return Err(invalido("quando precisa ser no futuro"));
            }
            corpo["status"] = json!("future");
            corpo["date_gmt"] = json!(instante.format("%Y-%m-%dT%H:%M:%S").to_string());
        }
        if a["conteudo"].is_string() {
            corpo["content"] = a["conteudo"].clone();
        }
        let mut site = Site::abrir(&self.rede, ctx)?;
        // O sim foi dado ao título: o id sozinho não diz à pessoa o que vai ao ar.
        let atual = site.publicacao(caminho, id).await?;
        let titulo = texto_de(&atual, "title");
        if titulo != campo(&a, "titulo") {
            return Err(ErroFerramenta::falhou(format!(
                "nada foi publicado: no site, o título do {id} é \"{titulo}\""
            )));
        }
        let v = site
            .mandar(&format!("{caminho}/{id}"), Corpo::Json(corpo))
            .await?;
        // Quem não pode publicar tem o texto guardado como "pending".
        let estado = match campo(&v, "status") {
            "publish" => "No ar",
            "future" => "Agendado",
            outro => {
                return Err(ErroFerramenta::falhou(format!(
                    "o WordPress não publicou: deixou em \"{outro}\". Este usuário pode não ter \
                     permissão para publicar"
                )))
            }
        };
        let link = campo(&v, "link");
        Ok(Saida::texto(format!("{estado}: {link}")).com_dados(json!({ "id": id, "link": link })))
    }
}
