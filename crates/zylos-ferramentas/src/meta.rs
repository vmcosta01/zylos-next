//! `meta.*` (93.19): Instagram e Página do Facebook pela ligação oficial da Meta.
//!
//! Só conta profissional e Página, com a credencial que a pessoa gera no painel da Meta: nenhum
//! caminho usa senha nem abre o site no navegador. Publicar e responder pedem o sim a cada vez.

pub mod graph;
pub mod radar;

use std::collections::{HashMap, VecDeque};
use std::io::Cursor;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};

use crate::http::{Corpo, Segredos};
use crate::{arquivos, Cancelamento, Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};
use graph::{id_da_resposta, Meta, Rede};

const MAX_LEGENDA: usize = 2200;
const MAX_IMAGEM: u64 = 8 * 1024 * 1024;
const MAX_VISTOS: usize = 2000;

pub fn ferramentas(meta: Meta) -> Vec<Arc<dyn Ferramenta>> {
    let vistos = Arc::new(Vistos::default());
    let rede = json!({ "type": "string", "enum": ["instagram", "facebook"] });
    let texto = |d: &str| json!({ "type": "string", "minLength": 1, "description": d });
    let mut v: Vec<Arc<dyn Ferramenta>> = vec![
        Arc::new(Ler {
            perfil: Perfil::novo(
                "meta.ler",
                "Lê a conta profissional do Instagram ou a Página do Facebook da pessoa: dados da \
                 conta, publicações, comentários, conversas, mensagens e números.",
                json!({
                    "type": "object",
                    "properties": {
                        "rede": rede,
                        "o_que": { "type": "string", "enum": [
                            "conta", "publicacoes", "comentarios", "conversas", "mensagens", "numeros"
                        ] },
                        "id": texto("da publicação (comentarios, numeros) ou da conversa (mensagens); numeros sem id é da conta toda"),
                        "limite": { "type": "integer", "minimum": 1, "maximum": 50, "default": 20 },
                        "depois": texto("o campo depois da resposta anterior, para continuar a lista"),
                    },
                    "required": ["rede", "o_que"],
                    "additionalProperties": false
                }),
                Efeito::Rede,
            )
            .com_conteudo_externo(),
            meta: meta.clone(),
            vistos: vistos.clone(),
        }),
        Arc::new(Publicar {
            perfil: Perfil::novo(
                "meta.publicar",
                "Publica no Instagram (conta profissional) ou na Página do Facebook da pessoa. O \
                 Instagram exige imagem ou vídeo. A pessoa aprova cada publicação.",
                json!({
                    "type": "object",
                    "properties": {
                        "rede": rede,
                        "texto": { "type": "string" },
                        "imagens": {
                            "type": "array", "minItems": 1, "maxItems": 10,
                            "items": {
                                "type": "object",
                                "properties": {
                                    "arquivo": texto("png ou jpg da pasta de trabalho"),
                                    "url": { "type": "string", "pattern": "^https://", "description": "imagem que já está na internet (jpg no Instagram)" },
                                    "descricao": { "type": "string", "maxLength": 1000, "description": "para quem não enxerga a imagem" },
                                },
                                "oneOf": [{ "required": ["arquivo"] }, { "required": ["url"] }],
                                "additionalProperties": false
                            }
                        },
                        "video": { "type": "string", "pattern": "^https://", "description": "vídeo que já está na internet" },
                        "link": { "type": "string", "pattern": "^https?://", "description": "só na Página do Facebook" },
                    },
                    "required": ["rede", "texto"],
                    "additionalProperties": false
                }),
                Efeito::Irreversivel,
            )
            .com_aprovacao_obrigatoria(true)
            .com_tempo_limite(Duration::from_secs(15 * 60)),
            meta: meta.clone(),
        }),
        Arc::new(Responder {
            perfil: Perfil::novo(
                "meta.responder",
                "Responde um comentário ou uma mensagem que meta.ler trouxe. Mensagem só até 24 \
                 horas depois da última da pessoa. Cada resposta espera o sim.",
                json!({
                    "type": "object",
                    "properties": {
                        "rede": rede,
                        "tipo": { "type": "string", "enum": ["comentario", "mensagem"] },
                        "id": texto("do comentário; na mensagem, o id de quem escreveu (from.id)"),
                        "texto": texto("a resposta, como vai sair"),
                    },
                    "required": ["rede", "tipo", "id", "texto"],
                    "additionalProperties": false
                }),
                Efeito::Irreversivel,
            )
            .com_aprovacao_obrigatoria(true),
            meta: meta.clone(),
            vistos,
        }),
    ];
    v.extend(radar::ferramentas(meta));
    v
}

fn invalido(m: impl Into<String>) -> ErroFerramenta {
    ErroFerramenta::ArgumentosInvalidos(m.into())
}

fn campo<'a>(a: &'a Value, c: &str) -> &'a str {
    a[c].as_str().unwrap_or_default()
}

fn rede(a: &Value) -> Result<Rede, ErroFerramenta> {
    match campo(a, "rede") {
        "instagram" => Ok(Rede::Instagram),
        "facebook" => Ok(Rede::Facebook),
        _ => Err(invalido("rede: use instagram ou facebook")),
    }
}

/// O que `meta.ler` trouxe de outras pessoas: o pedido de aprovação da resposta mostra a quem e
/// a quê ela responde.
#[derive(Default)]
struct Vistos(Mutex<(HashMap<Chave, Visto>, VecDeque<Chave>)>);

/// (rede, é mensagem, id do comentário ou de quem escreveu)
type Chave = (Rede, bool, String);

#[derive(Clone)]
struct Visto {
    tenant: Option<String>,
    autor: String,
    trecho: String,
}

impl Vistos {
    fn guardar(&self, c: Chave, v: Visto) {
        let mut g = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let (mapa, ordem) = &mut *g;
        if mapa.insert(c.clone(), v).is_none() {
            ordem.push_back(c);
        }
        if ordem.len() > MAX_VISTOS {
            if let Some(velho) = ordem.pop_front() {
                mapa.remove(&velho);
            }
        }
    }

    fn achar(&self, a: &Value) -> Option<Visto> {
        let c = (
            rede(a).ok()?,
            campo(a, "tipo") == "mensagem",
            campo(a, "id").to_string(),
        );
        let g = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        g.0.get(&c).cloned()
    }

    /// `itens` vem do mais novo para o mais velho: de cada pessoa fica a última mensagem.
    fn anotar(&self, r: Rede, mensagem: bool, itens: &Value, ctx: &Contexto) {
        for i in itens.as_array().into_iter().flatten().rev() {
            let de = &i["from"];
            let id = if mensagem { &de["id"] } else { &i["id"] };
            let Some(id) = id.as_str() else { continue };
            let nome = |v: &Value| v.as_str().map(str::to_string);
            let autor = nome(&i["username"])
                .or_else(|| nome(&de["username"]))
                .or_else(|| nome(&de["name"]));
            let trecho = nome(&i["text"]).or_else(|| nome(&i["message"]));
            let visto = Visto {
                tenant: ctx.tenant.clone(),
                autor: autor.unwrap_or_else(|| "alguém".into()),
                trecho: trecho.unwrap_or_default().chars().take(300).collect(),
            };
            self.guardar((r, mensagem, id.to_string()), visto);
        }
    }
}

struct Ler {
    perfil: Perfil,
    meta: Meta,
    vistos: Arc<Vistos>,
}

#[async_trait]
impl Ferramenta for Ler {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        use Rede::{Facebook, Instagram};
        let r = rede(&a)?;
        let o_que = campo(&a, "o_que");
        let id = campo(&a, "id");
        if id.is_empty() && matches!(o_que, "comentarios" | "mensagens") {
            return Err(invalido(format!("{o_que} precisa do id")));
        }
        let limite = a["limite"].as_u64().unwrap_or(20).to_string();
        let s = &ctx.segredos;
        let mensagens = format!("messages.limit({limite}){{id,created_time,from,message}}");
        let (caminho, mut consulta) = match (o_que, r) {
            ("conta", _) => return resposta(self.meta.conta(r, s).await?),
            ("publicacoes", Instagram) => (
                "me/media".to_string(),
                vec![(
                    "fields",
                    "id,caption,media_type,permalink,timestamp,like_count,comments_count",
                )],
            ),
            ("publicacoes", Facebook) => (
                "me/posts".into(),
                vec![("fields", "id,message,permalink_url,created_time")],
            ),
            ("comentarios", Instagram) => (
                format!("{id}/comments"),
                vec![("fields", "id,text,username,timestamp")],
            ),
            ("comentarios", Facebook) => (
                format!("{id}/comments"),
                vec![
                    ("fields", "id,message,from,created_time"),
                    ("order", "reverse_chronological"),
                ],
            ),
            ("conversas", _) => {
                let mut c = vec![("fields", "id,updated_time,participants")];
                if r == Instagram {
                    c.push(("platform", "instagram"));
                }
                ("me/conversations".into(), c)
            }
            ("mensagens", _) => (id.to_string(), vec![("fields", mensagens.as_str())]),
            ("numeros", Instagram) if id.is_empty() => (
                "me/insights".into(),
                vec![
                    ("metric", "reach"),
                    ("period", "day"),
                    ("metric_type", "total_value"),
                ],
            ),
            ("numeros", Facebook) if id.is_empty() => (
                "me/insights".into(),
                vec![
                    ("metric", "page_posts_impressions_unique"),
                    ("period", "day"),
                ],
            ),
            ("numeros", Instagram) => (
                format!("{id}/insights"),
                vec![("metric", "reach,likes,comments,saved,shares")],
            ),
            ("numeros", Facebook) => (
                format!("{id}/insights"),
                vec![("metric", "post_reactions_by_type_total")],
            ),
            _ => return Err(invalido(format!("o_que desconhecido: {o_que}"))),
        };
        if matches!(o_que, "publicacoes" | "comentarios" | "conversas") {
            consulta.push(("limit", &limite));
            if let Some(d) = a["depois"].as_str() {
                consulta.push(("after", d));
            }
        }
        let mut v = self.meta.ler(r, &caminho, &consulta, s).await?;
        if o_que == "mensagens" {
            v = v["messages"].take();
        }
        if matches!(o_que, "comentarios" | "mensagens") {
            self.vistos.anotar(r, o_que == "mensagens", &v["data"], ctx);
        }
        // O endereço da página seguinte traz a credencial: só o cursor passa.
        let mut curto = json!({ "itens": v["data"].take() });
        if v["paging"]["next"].is_string() {
            curto["depois"] = v["paging"]["cursors"]["after"].take();
        }
        resposta(curto)
    }
}

fn resposta(v: Value) -> Result<Saida, ErroFerramenta> {
    Ok(Saida::texto(format!("{v:#}")).com_dados(v))
}

struct Publicar {
    perfil: Perfil,
    meta: Meta,
}

/// Uma imagem conferida, pronta para subir.
enum Imagem {
    Arquivo { bytes: Vec<u8>, tipo: &'static str },
    Url(String),
}

/// O Instagram só aceita JPEG: o PNG é convertido, com fundo branco no lugar do transparente.
fn carregar(p: &Path, nome: &str, r: Rede) -> Result<Imagem, ErroFerramenta> {
    let falhou = |m: String| ErroFerramenta::falhou(format!("{nome}: {m}"));
    let tamanho = std::fs::metadata(p)
        .map_err(|e| falhou(e.to_string()))?
        .len();
    if tamanho > MAX_IMAGEM {
        return Err(falhou("a imagem passa de 8 MB".into()));
    }
    let bytes = std::fs::read(p).map_err(|e| falhou(e.to_string()))?;
    let tipo = match image::guess_format(&bytes) {
        Ok(image::ImageFormat::Jpeg) => "image/jpeg",
        Ok(image::ImageFormat::Png) if r == Rede::Facebook => "image/png",
        Ok(image::ImageFormat::Png) => {
            let png = image::load_from_memory(&bytes).map_err(|e| falhou(e.to_string()))?;
            let mut fundo =
                image::RgbaImage::from_pixel(png.width(), png.height(), image::Rgba([255; 4]));
            image::imageops::overlay(&mut fundo, &png.to_rgba8(), 0, 0);
            let mut jpg = Vec::new();
            image::codecs::jpeg::JpegEncoder::new_with_quality(Cursor::new(&mut jpg), 92)
                .encode_image(&image::DynamicImage::ImageRgba8(fundo).to_rgb8())
                .map_err(|e| falhou(e.to_string()))?;
            return Ok(Imagem::Arquivo {
                bytes: jpg,
                tipo: "image/jpeg",
            });
        }
        _ => return Err(falhou("não é uma imagem png ou jpg".into())),
    };
    Ok(Imagem::Arquivo { bytes, tipo })
}

#[async_trait]
impl Ferramenta for Publicar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn aprovacao_pelo_alvo(&self, a: &Value, _c: &Cancelamento) -> Option<String> {
        let r = rede(a).ok()?;
        let mut m = match r {
            Rede::Instagram => "Publicar no Instagram".to_string(),
            Rede::Facebook => "Publicar na Página do Facebook".to_string(),
        };
        m.push_str(&format!(", com o texto: \"{}\"", campo(a, "texto")));
        let mut do_computador = false;
        for i in a["imagens"].as_array().into_iter().flatten() {
            do_computador |= i["arquivo"].is_string();
            let onde = i["arquivo"].as_str().unwrap_or_else(|| campo(i, "url"));
            m.push_str(&format!("\nImagem: {onde}"));
            if let Some(d) = i["descricao"].as_str() {
                m.push_str(&format!(" (descrição: {d})"));
            }
        }
        for (rotulo, c) in [("Vídeo", "video"), ("Link", "link")] {
            if let Some(v) = a[c].as_str() {
                m.push_str(&format!("\n{rotulo}: {v}"));
            }
        }
        if do_computador && r == Rede::Instagram {
            m.push_str(
                "\nO Instagram só busca imagens na internet: antes, a imagem sobe para a sua \
                 Página do Facebook sem aparecer nela, e o Facebook a apaga em cerca de um dia.",
            );
        }
        Some(m)
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let r = rede(&a)?;
        let s = &ctx.segredos;
        let texto = campo(&a, "texto");
        let (video, link) = (a["video"].as_str(), a["link"].as_str());
        let pedidas: Vec<&Value> = a["imagens"].as_array().into_iter().flatten().collect();
        // Tudo o que pode ser recusado é conferido antes do primeiro envio.
        if video.is_some() && !pedidas.is_empty() {
            return Err(invalido("vídeo e imagens não saem na mesma publicação"));
        }
        if link.is_some() && (video.is_some() || !pedidas.is_empty()) {
            return Err(invalido(
                "o link sai sozinho com o texto; com mídia, ponha o endereço dentro do texto",
            ));
        }
        if r == Rede::Instagram {
            if video.is_none() && pedidas.is_empty() {
                return Err(invalido(
                    "o Instagram só publica com imagem ou vídeo, e link só dentro do texto",
                ));
            }
            if texto.chars().count() > MAX_LEGENDA {
                return Err(invalido("a legenda do Instagram vai até 2200 caracteres"));
            }
        } else if texto.trim().is_empty() && video.is_none() && pedidas.is_empty() && link.is_none()
        {
            return Err(invalido("não há o que publicar"));
        }
        let mut imagens = Vec::new();
        for i in &pedidas {
            let imagem = match i["arquivo"].as_str() {
                Some(nome) => {
                    let p = arquivos::resolver(&arquivos::raiz(ctx)?, nome)?;
                    let nome = nome.to_string();
                    tokio::task::spawn_blocking(move || carregar(&p, &nome, r))
                        .await
                        .map_err(|e| ErroFerramenta::falhou(e.to_string()))??
                }
                None => Imagem::Url(campo(i, "url").to_string()),
            };
            imagens.push((imagem, campo(i, "descricao")));
        }
        self.meta.conta(r, s).await?;
        if r == Rede::Instagram
            && imagens
                .iter()
                .any(|(i, _)| matches!(i, Imagem::Arquivo { .. }))
        {
            self.meta.conta(Rede::Facebook, s).await.map_err(|e| {
                ErroFerramenta::falhou(format!(
                    "o Instagram só busca imagens na internet, e a do computador passa pela \
                     Página do Facebook: {e}"
                ))
            })?;
        }

        let (id, permanente) = match r {
            Rede::Instagram => (
                self.no_instagram(texto, video, imagens, ctx).await?,
                "permalink",
            ),
            Rede::Facebook => (
                self.na_pagina(texto, video, link, imagens, s).await?,
                "permalink_url",
            ),
        };
        // Já saiu: ficar sem o endereço não desfaz a publicação.
        let endereco = match self.meta.ler(r, &id, &[("fields", permanente)], s).await {
            Ok(v) => v[permanente].as_str().map(|u| match u.strip_prefix('/') {
                Some(resto) => format!("https://www.facebook.com/{resto}"),
                None => u.to_string(),
            }),
            Err(_) => None,
        };
        let onde = endereco
            .as_deref()
            .unwrap_or("a Meta ainda não deu o endereço");
        Ok(
            Saida::texto(format!("Publicado no {}: {onde} (id {id})", r.nome()))
                .com_dados(json!({ "id": id, "url": endereco })),
        )
    }
}

fn formulario(campos: &[(&str, &str)]) -> Corpo {
    Corpo::Formulario(
        campos
            .iter()
            .filter(|(_, v)| !v.is_empty())
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
    )
}

impl Publicar {
    /// Manda, e devolve o id do que a Meta criou.
    async fn criar(
        &self,
        r: Rede,
        caminho: &str,
        campos: &[(&str, &str)],
        s: &Segredos,
    ) -> Result<String, ErroFerramenta> {
        let v = self.meta.mandar(r, caminho, formulario(campos), s).await?;
        id_da_resposta(&v)
    }

    async fn no_instagram(
        &self,
        texto: &str,
        video: Option<&str>,
        imagens: Vec<(Imagem, &str)>,
        ctx: &Contexto,
    ) -> Result<String, ErroFerramenta> {
        let r = Rede::Instagram;
        let s = &ctx.segredos;
        let recipiente = if let Some(v) = video {
            let campos = [
                ("media_type", "REELS"),
                ("video_url", v),
                ("caption", texto),
            ];
            self.criar(r, "me/media", &campos, s).await?
        } else {
            let uma = imagens.len() == 1;
            let mut ids = Vec::new();
            for (imagem, descricao) in imagens {
                let url = match imagem {
                    Imagem::Url(u) => u,
                    Imagem::Arquivo { bytes, tipo } => {
                        let foto = self.meta.subir_foto(bytes, tipo, "", s).await?;
                        self.meta.endereco_da_foto(&foto, s).await?
                    }
                };
                let resto = if uma {
                    ("caption", texto)
                } else {
                    ("is_carousel_item", "true")
                };
                let campos = [("image_url", url.as_str()), ("alt_text", descricao), resto];
                ids.push(self.criar(r, "me/media", &campos, s).await?);
            }
            if uma {
                ids.remove(0)
            } else {
                for id in &ids {
                    self.meta.esperar_recipiente(id, s, &ctx.cancelar).await?;
                }
                let filhas = ids.join(",");
                let campos = [
                    ("media_type", "CAROUSEL"),
                    ("children", filhas.as_str()),
                    ("caption", texto),
                ];
                self.criar(r, "me/media", &campos, s).await?
            }
        };
        ctx.avisar("O Instagram está preparando a mídia.");
        self.meta
            .esperar_recipiente(&recipiente, s, &ctx.cancelar)
            .await?;
        self.criar(
            r,
            "me/media_publish",
            &[("creation_id", recipiente.as_str())],
            s,
        )
        .await
    }

    async fn na_pagina(
        &self,
        texto: &str,
        video: Option<&str>,
        link: Option<&str>,
        imagens: Vec<(Imagem, &str)>,
        s: &Segredos,
    ) -> Result<String, ErroFerramenta> {
        let r = Rede::Facebook;
        if let Some(v) = video {
            let campos = [("file_url", v), ("description", texto)];
            return self.criar(r, "me/videos", &campos, s).await;
        }
        let mut fotos = Vec::new();
        for (n, (imagem, descricao)) in imagens.into_iter().enumerate() {
            let id = match imagem {
                Imagem::Arquivo { bytes, tipo } => {
                    self.meta.subir_foto(bytes, tipo, descricao, s).await?
                }
                Imagem::Url(u) => {
                    let campos = [
                        ("url", u.as_str()),
                        ("published", "false"),
                        ("alt_text_custom", descricao),
                    ];
                    self.criar(r, "me/photos", &campos, s).await?
                }
            };
            fotos.push((
                format!("attached_media[{n}]"),
                json!({ "media_fbid": id }).to_string(),
            ));
        }
        let mut campos = vec![("message", texto), ("link", link.unwrap_or_default())];
        campos.extend(fotos.iter().map(|(k, v)| (k.as_str(), v.as_str())));
        self.criar(r, "me/feed", &campos, s).await
    }
}

struct Responder {
    perfil: Perfil,
    meta: Meta,
    vistos: Arc<Vistos>,
}

#[async_trait]
impl Ferramenta for Responder {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn aprovacao_pelo_alvo(&self, a: &Value, _c: &Cancelamento) -> Option<String> {
        let r = rede(a).ok()?;
        let texto = campo(a, "texto");
        let v = self.vistos.achar(a)?;
        let o_que = match campo(a, "tipo") {
            "mensagem" => "a mensagem",
            _ => "o comentário",
        };
        Some(format!(
            "Responder no {} {o_que} de {}: \"{}\"\nResposta: \"{texto}\"",
            r.nome(),
            v.autor,
            v.trecho
        ))
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let r = rede(&a)?;
        let (id, texto) = (campo(&a, "id"), campo(&a, "texto"));
        let visto = self
            .vistos
            .achar(&a)
            .filter(|v| v.tenant == ctx.tenant)
            .ok_or_else(|| {
                invalido("não li nada com este id; leia antes com meta.ler e use o id que ele deu")
            })?;
        let (caminho, corpo) = match (campo(&a, "tipo"), r) {
            ("mensagem", _) => {
                let mut c = json!({ "recipient": { "id": id }, "message": { "text": texto } });
                if r == Rede::Facebook {
                    c["messaging_type"] = json!("RESPONSE");
                }
                ("me/messages".to_string(), Corpo::Json(c))
            }
            (_, Rede::Instagram) => (format!("{id}/replies"), formulario(&[("message", texto)])),
            (_, Rede::Facebook) => (format!("{id}/comments"), formulario(&[("message", texto)])),
        };
        let v = self.meta.mandar(r, &caminho, corpo, &ctx.segredos).await?;
        Ok(Saida::texto(format!(
            "Resposta enviada a {} no {}.",
            visto.autor,
            r.nome()
        ))
        .com_dados(json!({ "id": v["id"].as_str().or(v["message_id"].as_str()) })))
    }
}
