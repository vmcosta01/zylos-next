//! `meta.radar` e `meta.balanco` (93.21, 93.24): os posts que passaram da mediana, nas contas do
//! nicho e na da própria pessoa.
//!
//! As contas de fora vêm da Business Discovery, a leitura oficial: sem navegador nem raspagem, e
//! só de conta profissional.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use serde::Serialize;
use serde_json::{json, Value};

use super::campo;
use super::graph::{Meta, Rede};
use crate::http::Segredos;
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

const MIN_POR_CONTA: usize = 8;
const MIN_POSTS: usize = 40;
const MIN_CONTAS: usize = 6;
const MAX_LINHA: usize = 120;
/// Um pedido por conta ou por post, em sequência.
const TEMPO: Duration = Duration::from_secs(10 * 60);

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Post {
    pub conta: String,
    pub legenda: String,
    pub link: String,
    pub data: String,
    pub tipo: String,
    pub visualizacoes: Option<u64>,
    /// As outras medidas que a Meta deu. A que faltou não aparece.
    pub numeros: BTreeMap<String, u64>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Item {
    /// Quantas vezes a mediana de visualizações da conta.
    pub vezes: f64,
    #[serde(flatten)]
    pub post: Post,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Resumo {
    pub itens: Vec<Item>,
    /// Posts em que a Meta não disse as visualizações.
    pub sem_numero: usize,
    pub avisos: Vec<String>,
}

fn mediana(mut v: Vec<u64>) -> f64 {
    v.sort_unstable();
    let meio = v.len() / 2;
    if v.len() % 2 == 1 {
        v[meio] as f64
    } else {
        (v[meio - 1] as f64 + v[meio] as f64) / 2.0
    }
}

/// Do que mais passou da mediana da própria conta ao que menos passou.
pub fn ordenar(posts: Vec<Post>) -> Resumo {
    let mut por_conta: BTreeMap<String, Vec<u64>> = BTreeMap::new();
    for p in &posts {
        if let Some(n) = p.visualizacoes {
            por_conta.entry(p.conta.clone()).or_default().push(n);
        }
    }
    let mut avisos = Vec::new();
    let mut medianas = BTreeMap::new();
    for (conta, v) in por_conta {
        if v.len() < MIN_POR_CONTA {
            avisos.push(format!(
                "@{conta} só tem {} posts com número: amostra pequena",
                v.len()
            ));
        }
        let m = mediana(v);
        if m > 0.0 {
            medianas.insert(conta, m);
        } else {
            avisos.push(format!("@{conta} tem mediana zero e ficou de fora"));
        }
    }
    let sem_numero = posts.iter().filter(|p| p.visualizacoes.is_none()).count();
    let mut itens: Vec<Item> = posts
        .into_iter()
        .filter_map(|post| {
            let vezes = post.visualizacoes? as f64 / medianas.get(&post.conta)?;
            Some(Item { vezes, post })
        })
        .collect();
    itens.sort_by(|a, b| b.vezes.total_cmp(&a.vezes));
    Resumo {
        itens,
        sem_numero,
        avisos,
    }
}

fn post_de(conta: &str, v: &Value) -> Post {
    Post {
        conta: conta.into(),
        legenda: campo(v, "caption").into(),
        link: campo(v, "permalink").into(),
        data: campo(v, "timestamp").into(),
        tipo: campo(v, "media_product_type").into(),
        ..Default::default()
    }
}

/// A Meta recusou só este item; credencial, permissão e limite de uso valem para todos.
fn so_deste(e: &ErroFerramenta) -> bool {
    e.to_string().contains("recusou (código")
}

fn relatar(resumo: Resumo, mais: Value) -> Saida {
    let mut s = String::from("Vezes a mediana de visualizações da própria conta:");
    for i in &resumo.itens {
        let p = &i.post;
        let linha: String = p
            .legenda
            .lines()
            .next()
            .unwrap_or_default()
            .chars()
            .take(MAX_LINHA)
            .collect();
        let n = p.visualizacoes.unwrap_or_default();
        s.push_str(&format!(
            "\n{:.1}x, {n} visualizações, @{}: {linha}",
            i.vezes, p.conta
        ));
        if let (Some(c), Some(a)) = (
            p.numeros.get("shares"),
            p.numeros.get("reach").filter(|a| **a > 0),
        ) {
            let por_mil = *c as f64 * 1000.0 / *a as f64;
            s.push_str(&format!(
                " ({por_mil:.1} compartilhamentos por mil pessoas)"
            ));
        }
        s.push_str(&format!(" {}", p.link));
    }
    if resumo.itens.is_empty() {
        s.push_str("\nnenhum post para comparar");
    }
    if resumo.sem_numero > 0 {
        s.push_str(&format!(
            "\nPosts sem o número de visualizações: {}",
            resumo.sem_numero
        ));
    }
    for a in &resumo.avisos {
        s.push_str(&format!("\nAviso: {a}"));
    }
    let mut dados = json!(resumo);
    if let (Value::Object(d), Value::Object(m)) = (&mut dados, mais) {
        d.extend(m);
    }
    Saida::texto(s).com_dados(dados)
}

impl Meta {
    /// A conta profissional do Instagram ligada à Página.
    async fn instagram_da_pagina(&self, s: &Segredos) -> Result<String, ErroFerramenta> {
        let campos = [("fields", "instagram_business_account")];
        let v = self.ler(Rede::Facebook, "me", &campos, s).await?;
        v["instagram_business_account"]["id"]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| {
                ErroFerramenta::falhou(
                    "a Página do Facebook não está ligada a uma conta profissional do Instagram, \
                     e a Meta só deixa olhar outras contas por essa ligação. A pessoa liga as \
                     duas nas configurações da Página",
                )
            })
    }

    async fn descobrir(
        &self,
        id: &str,
        conta: &str,
        quantos: u64,
        s: &Segredos,
    ) -> Result<Vec<Post>, ErroFerramenta> {
        let campos = format!(
            "business_discovery.username({conta}){{username,followers_count,media_count,\
             media.limit({quantos}){{id,caption,permalink,timestamp,media_type,\
             media_product_type,like_count,comments_count,view_count}}}}"
        );
        let v = self
            .ler(Rede::Facebook, id, &[("fields", &campos)], s)
            .await?;
        let posts = v["business_discovery"]["media"]["data"].as_array();
        Ok(posts
            .into_iter()
            .flatten()
            .map(|p| Post {
                visualizacoes: p["view_count"].as_u64(),
                numeros: ["like_count", "comments_count"]
                    .iter()
                    .filter_map(|c| Some((c.to_string(), p[*c].as_u64()?)))
                    .collect(),
                ..post_de(conta, p)
            })
            .collect())
    }

    async fn medidas(
        &self,
        id: &str,
        reel: bool,
        s: &Segredos,
    ) -> Result<BTreeMap<String, u64>, ErroFerramenta> {
        let metricas = if reel {
            "views,reach,shares,saved,ig_reels_avg_watch_time"
        } else {
            "views,reach,shares,saved"
        };
        let caminho = format!("{id}/insights");
        let v = self
            .ler(Rede::Instagram, &caminho, &[("metric", metricas)], s)
            .await?;
        let lista = v["data"].as_array();
        Ok(lista
            .into_iter()
            .flatten()
            .filter_map(|m| {
                let n = m["values"][0]["value"].as_u64()?;
                Some((m["name"].as_str()?.to_string(), n))
            })
            .collect())
    }
}

struct Radar {
    perfil: Perfil,
    meta: Meta,
}

struct Balanco {
    perfil: Perfil,
    meta: Meta,
}

pub(super) fn ferramentas(meta: Meta) -> Vec<Arc<dyn Ferramenta>> {
    vec![
        Arc::new(Radar {
            perfil: Perfil::novo(
                "meta.radar",
                "Mostra os vídeos de outras contas profissionais do Instagram que passaram da \
                 mediana da própria conta. A pessoa diz as contas do nicho dela. Precisa da \
                 credencial da Página do Facebook.",
                json!({
                    "type": "object",
                    "properties": {
                        "contas": {
                            "type": "array", "minItems": 1, "maxItems": 12, "uniqueItems": true,
                            "items": { "type": "string", "pattern": "^[A-Za-z0-9._]{1,30}$" },
                            "description": "nomes de usuário, sem @"
                        },
                        "por_conta": { "type": "integer", "minimum": 8, "maximum": 30, "default": 12, "description": "posts mais recentes de cada uma" },
                    },
                    "required": ["contas"],
                    "additionalProperties": false
                }),
                Efeito::Rede,
            )
            .com_conteudo_externo()
            .com_tempo_limite(TEMPO),
            meta: meta.clone(),
        }),
        Arc::new(Balanco {
            perfil: Perfil::novo(
                "meta.balanco",
                "Mostra quais posts da conta profissional do Instagram da pessoa passaram da \
                 mediana dela, com alcance, salvamentos e compartilhamentos.",
                json!({
                    "type": "object",
                    "properties": {
                        "quantos": { "type": "integer", "minimum": 8, "maximum": 50, "default": 30, "description": "posts mais recentes" },
                    },
                    "additionalProperties": false
                }),
                Efeito::Rede,
            )
            .com_conteudo_externo()
            .com_tempo_limite(TEMPO),
            meta,
        }),
    ]
}

#[async_trait]
impl Ferramenta for Radar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let s = &ctx.segredos;
        let quantos = a["por_conta"].as_u64().unwrap_or(12);
        let id = self.meta.instagram_da_pagina(s).await?;
        let mut posts = Vec::new();
        let mut recusadas = BTreeMap::new();
        for conta in a["contas"].as_array().into_iter().flatten() {
            let conta = conta.as_str().unwrap_or_default();
            // O nome entra numa expressão da Meta: nada além do que um usuário pode ter.
            let vale = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_');
            if conta.is_empty() || !conta.chars().all(vale) {
                return Err(super::invalido(format!("{conta} não é um nome de usuário")));
            }
            match self.meta.descobrir(&id, conta, quantos, s).await {
                Ok(p) => posts.extend(p),
                Err(e) if so_deste(&e) => {
                    recusadas.insert(conta.to_string(), e.to_string());
                }
                Err(e) => return Err(e),
            }
        }
        let mut r = ordenar(posts);
        let contas: std::collections::BTreeSet<_> = r.itens.iter().map(|i| &i.post.conta).collect();
        if r.itens.len() < MIN_POSTS && contas.len() < MIN_CONTAS {
            r.avisos.push(format!(
                "{} vídeos de {} contas é amostra pequena para falar do nicho",
                r.itens.len(),
                contas.len()
            ));
        }
        for (conta, motivo) in &recusadas {
            r.avisos.push(format!(
                "@{conta} não pôde ser lida (só conta profissional aberta aparece): {motivo}"
            ));
        }
        r.avisos
            .push("as visualizações somam as de anúncio pago".into());
        Ok(relatar(r, json!({ "recusadas": recusadas })))
    }
}

#[async_trait]
impl Ferramenta for Balanco {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let s = &ctx.segredos;
        let quantos = a["quantos"].as_u64().unwrap_or(30).to_string();
        let conta = self.meta.conta(Rede::Instagram, s).await?;
        let conta = campo(&conta, "username");
        let consulta = [
            (
                "fields",
                "id,caption,permalink,timestamp,media_type,media_product_type",
            ),
            ("limit", quantos.as_str()),
        ];
        let v = self
            .meta
            .ler(Rede::Instagram, "me/media", &consulta, s)
            .await?;
        let mut posts = Vec::new();
        let mut falhas = 0;
        for p in v["data"].as_array().into_iter().flatten() {
            let mut post = post_de(conta, p);
            match self
                .meta
                .medidas(campo(p, "id"), post.tipo == "REELS", s)
                .await
            {
                Ok(mut n) => {
                    post.visualizacoes = n.remove("views");
                    post.numeros = n;
                    posts.push(post);
                }
                Err(e) if so_deste(&e) => falhas += 1,
                Err(e) => return Err(e),
            }
        }
        let mut r = ordenar(posts);
        if falhas > 0 {
            r.avisos
                .push(format!("a Meta não deu os números de {falhas} posts"));
        }
        Ok(relatar(r, json!({ "falhas": falhas })))
    }
}
