//! `meta.anuncios`, `meta.criar_campanha` e `meta.mudar_campanha` (93.20): os anúncios da Meta.
//!
//! A verba fica na campanha, que nasce pausada. O conjunto e o anúncio nascem ativos dentro dela:
//! nada roda até a campanha ligar, e ligar é um passo só, com um sim só.

use std::sync::Arc;

use async_trait::async_trait;
use reqwest::Method;
use serde_json::{json, Value};

use crate::conta::{chave, rede_do_servico, Conta};
use crate::http::{Corpo, OpcoesHttp, Pedido};
use crate::{Cancelamento, Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

const SEGREDO: &str = "META_ANUNCIOS";

#[derive(Clone)]
pub struct Enderecos {
    pub api: String,
    pub rede: OpcoesHttp,
}

impl Default for Enderecos {
    fn default() -> Self {
        Enderecos {
            api: "https://graph.facebook.com/v27.0".into(),
            rede: rede_do_servico(),
        }
    }
}

pub fn ferramentas(e: Enderecos) -> Vec<Arc<dyn Ferramenta>> {
    let conta =
        json!({ "type": "string", "pattern": "^act_[0-9]+$", "description": "como act_123" });
    let campanha = json!({ "type": "string", "pattern": "^[0-9]+$" });
    let verba = json!({ "type": "integer", "minimum": 100, "maximum": 100_000_000 });
    // Só moedas que têm centavos: a Meta conta as outras em unidades inteiras.
    let moeda = json!({ "type": "string", "enum": ["BRL", "USD", "EUR"], "description": "a da conta de anúncio" });
    let lugares = |d: &str| json!({ "type": "array", "items": { "type": "string", "minLength": 1 }, "description": d });
    let idade = json!({ "type": "integer", "minimum": 18, "maximum": 65 });
    vec![
        Arc::new(Ler {
            perfil: Perfil::novo(
                "meta.anuncios",
                "Lê os anúncios da Meta: as contas de anúncio da pessoa, as campanhas de uma \
                 conta, os resultados de uma conta ou campanha, e os lugares para o público.",
                json!({
                    "type": "object",
                    "properties": {
                        "o_que": { "type": "string", "enum": ["contas", "campanhas", "resultados", "lugares"] },
                        "conta": conta.clone(),
                        "campanha": campanha.clone(),
                        "periodo": { "type": "string", "enum": ["hoje", "7_dias", "30_dias"], "default": "7_dias" },
                        "busca": { "type": "string", "minLength": 1, "description": "o nome da cidade, do estado ou do país" }
                    },
                    "required": ["o_que"],
                    "additionalProperties": false
                }),
                Efeito::Rede,
            )
            .com_conteudo_externo(),
            e: e.clone(),
        }),
        Arc::new(Criar {
            perfil: Perfil::novo(
                "meta.criar_campanha",
                "Monta uma campanha que anuncia uma publicação da Página do Facebook. Ela nasce \
                 pausada e não gasta nada até meta.mudar_campanha ligar.",
                json!({
                    "type": "object",
                    "properties": {
                        "conta": conta,
                        "nome": { "type": "string", "minLength": 1 },
                        "objetivo": { "type": "string", "enum": ["trafego", "alcance", "engajamento"] },
                        "publicacao": { "type": "string", "pattern": "^[0-9]+_[0-9]+$", "description": "o id que meta.publicar ou meta.ler devolveu para a Página" },
                        "verba_por_dia_centavos": verba.clone(),
                        "moeda": moeda.clone(),
                        "paises": lugares("siglas, como BR; sem lugar nenhum, o Brasil todo"),
                        "estados": lugares("a key que meta.anuncios achou"),
                        "cidades": lugares("a key que meta.anuncios achou"),
                        "idade_de": idade.clone(),
                        "idade_ate": idade,
                        "categoria": { "type": "string", "enum": ["nenhuma", "moradia", "emprego", "credito", "politica"], "description": "a Meta exige declarar anúncio destes assuntos" },
                        "termina_em": { "type": "string", "description": "RFC 3339; sem ela, roda até pausar" }
                    },
                    "required": ["conta", "nome", "objetivo", "publicacao", "verba_por_dia_centavos", "moeda", "categoria"],
                    "additionalProperties": false
                }),
                Efeito::EscritaExterna,
            ),
            e: e.clone(),
        }),
        Arc::new(Mudar {
            perfil: Perfil::novo(
                "meta.mudar_campanha",
                "Liga, pausa ou muda a verba de uma campanha da Meta. Cada uso espera o sim. Em \
                 ligar, informe a verba atual, lida antes em meta.anuncios; em verba, a nova. Pausar não \
                 pede verba.",
                json!({
                    "type": "object",
                    "properties": {
                        "campanha": campanha,
                        "nome": { "type": "string", "minLength": 1, "description": "o nome atual, que a pessoa vai ler" },
                        "acao": { "type": "string", "enum": ["ligar", "pausar", "verba"] },
                        "verba_por_dia_centavos": verba,
                        "moeda": moeda
                    },
                    "required": ["campanha", "nome", "acao"],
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

fn dinheiro(centavos: u64, moeda: &str) -> String {
    let simbolo = if moeda == "BRL" { "R$" } else { moeda };
    format!("{simbolo} {},{:02}", centavos / 100, centavos % 100)
}

struct Meta<'a> {
    api: &'a str,
    conta: Conta<'a>,
}

impl<'a> Meta<'a> {
    fn abrir(e: &'a Enderecos, ctx: &'a Contexto) -> Result<Meta<'a>, ErroFerramenta> {
        let onde = "é um token com ads_management e ads_read, gerado no painel de desenvolvedor \
                    da Meta (o token da Página não serve)";
        Ok(Meta {
            api: &e.api,
            conta: Conta {
                nome: "Meta",
                login: None,
                credencial: chave(ctx, SEGREDO, onde)?,
                cabecalho: ("Authorization", "Bearer "),
                rede: &e.rede,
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
                consulta: pares(consulta),
                corpo: None,
            })
            .await?;
        json_da_meta(r.status, &r.corpo, true)
    }

    async fn mandar(
        &mut self,
        caminho: &str,
        campos: &[(&str, &str)],
    ) -> Result<Value, ErroFerramenta> {
        let r = self
            .conta
            .mudar(Pedido {
                metodo: Method::POST,
                url: format!("{}/{caminho}", self.api),
                cabecalhos: vec![],
                consulta: vec![],
                corpo: Some(Corpo::Formulario(pares(campos))),
            })
            .await?;
        json_da_meta(r.status, &r.corpo, false)
    }

    async fn criar(
        &mut self,
        caminho: &str,
        campos: &[(&str, &str)],
    ) -> Result<String, ErroFerramenta> {
        let v = self.mandar(caminho, campos).await?;
        v["id"].as_str().map(str::to_string).ok_or_else(|| {
            ErroFerramenta::falhou("a Meta não disse o id; confira no Gerenciador de Anúncios")
        })
    }

    /// O sim foi dado a um valor numa moeda.
    async fn conferir_moeda(&mut self, conta: &str, moeda: &str) -> Result<(), ErroFerramenta> {
        let v = self.ler(conta, &[("fields", "currency")]).await?;
        if v["currency"] == moeda {
            return Ok(());
        }
        Err(invalido(format!(
            "nada foi feito: a conta de anúncio usa {}, e não {moeda}",
            campo(&v, "currency")
        )))
    }
}

fn pares(p: &[(&str, &str)]) -> Vec<(String, String)> {
    p.iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

fn json_da_meta(status: u16, corpo: &str, leitura: bool) -> Result<Value, ErroFerramenta> {
    let v: Value = serde_json::from_str(corpo).unwrap_or(Value::Null);
    if (200..300).contains(&status) && v.is_object() {
        return Ok(v);
    }
    let e = &v["error"];
    let motivo = ["error_user_msg", "message"]
        .iter()
        .find_map(|c| e[*c].as_str().filter(|t| !t.is_empty()))
        .unwrap_or("sem explicação");
    let codigo = e["code"].as_i64().unwrap_or(0);
    Err(match codigo {
        190 => ErroFerramenta::falhou(format!(
            "o token {SEGREDO} venceu ou não vale mais; a pessoa gera outro no painel de \
             desenvolvedor da Meta. A Meta disse: {motivo}"
        )),
        10 | 200..=299 => ErroFerramenta::falhou(format!(
            "a Meta não deixou: {motivo}. Confira se o token {SEGREDO} tem ads_management e \
             ads_read e se a pessoa administra a conta de anúncio"
        )),
        4 | 17 | 32 | 613 | 80000..=80014 if leitura => ErroFerramenta::passageiro(format!(
            "a Meta atingiu o limite de uso; tente mais tarde: {motivo}"
        )),
        _ => ErroFerramenta::falhou(format!("a Meta recusou (código {codigo}): {motivo}")),
    })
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
        let mut m = Meta::abrir(&self.e, ctx)?;
        let v = match campo(&a, "o_que") {
            "contas" => {
                let campos = "id,name,currency,account_status";
                m.ler("me/adaccounts", &[("fields", campos), ("limit", "50")])
                    .await?
            }
            "campanhas" => {
                let campos = "id,name,status,effective_status,objective,daily_budget";
                let caminho = format!("{}/campaigns", preciso(&a, "conta")?);
                m.ler(&caminho, &[("fields", campos), ("limit", "50")])
                    .await?
            }
            "resultados" => {
                let alvo = a["campanha"]
                    .as_str()
                    .or(a["conta"].as_str())
                    .ok_or_else(|| invalido("falta conta ou campanha"))?;
                let periodo = match campo(&a, "periodo") {
                    "hoje" => "today",
                    "30_dias" => "last_30d",
                    _ => "last_7d",
                };
                let consulta = [
                    (
                        "fields",
                        "campaign_id,campaign_name,impressions,reach,clicks,ctr,cpc,spend,actions",
                    ),
                    ("date_preset", periodo),
                    ("level", "campaign"),
                    ("limit", "50"),
                ];
                m.ler(&format!("{alvo}/insights"), &consulta).await?
            }
            _ => {
                let consulta = [
                    ("type", "adgeolocation"),
                    ("location_types", r#"["city","region","country"]"#),
                    ("q", preciso(&a, "busca")?),
                ];
                m.ler("search", &consulta).await?
            }
        };
        // O endereço da página seguinte (`paging.next`) pode trazer o token: não sai daqui.
        let dados = json!({ "itens": v["data"], "tem_mais": v["paging"]["next"].is_string() });
        Ok(Saida::texto(format!("{dados:#}")).com_dados(dados))
    }
}

struct Criar {
    perfil: Perfil,
    e: Enderecos,
}

#[async_trait]
impl Ferramenta for Criar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let (conta, nome) = (campo(&a, "conta"), campo(&a, "nome"));
        let publicacao = campo(&a, "publicacao");
        let pagina = publicacao.split('_').next().unwrap_or_default();
        let termina = a["termina_em"].as_str();
        if termina.is_some_and(|t| {
            !chrono::DateTime::parse_from_rfc3339(t).is_ok_and(|t| t > chrono::Utc::now())
        }) {
            return Err(invalido(
                "termina_em: use uma data futura em RFC 3339, como 2027-01-31T18:00:00-03:00",
            ));
        }
        let categoria =
            match campo(&a, "categoria") {
                "politica" => return Err(invalido(
                    "a Meta só aceita anúncio político de quem ela autorizou; faça no Gerenciador \
                     de Anúncios",
                )),
                "moradia" => Some("HOUSING"),
                "emprego" => Some("EMPLOYMENT"),
                "credito" => Some("FINANCIAL_PRODUCTS_SERVICES"),
                _ => None,
            };
        let publico = publico(&a, categoria.is_some())?.to_string();
        let (objetivo, meta, extra) = match campo(&a, "objetivo") {
            "trafego" => ("OUTCOME_TRAFFIC", "LINK_CLICKS", None),
            "alcance" => (
                "OUTCOME_AWARENESS",
                "REACH",
                Some(("promoted_object", json!({ "page_id": pagina }).to_string())),
            ),
            _ => (
                "OUTCOME_ENGAGEMENT",
                "POST_ENGAGEMENT",
                Some(("destination_type", "ON_POST".to_string())),
            ),
        };
        let verba = a["verba_por_dia_centavos"].as_u64().unwrap_or_default();
        let moeda = campo(&a, "moeda");

        let mut m = Meta::abrir(&self.e, ctx)?;
        m.conferir_moeda(conta, moeda).await?;
        // Primeiro o que mais falha (a publicação que não serve): sozinho, ele não aparece no
        // Gerenciador nem gasta.
        let criativo = m
            .criar(
                &format!("{conta}/adcreatives"),
                &[("name", nome), ("object_story_id", publicacao)],
            )
            .await?;
        let (verba_dia, categorias) = (verba.to_string(), json!(Vec::from_iter(categoria)));
        let categorias = categorias.to_string();
        let mut campos = vec![
            ("name", nome),
            ("objective", objetivo),
            ("status", "PAUSED"),
            ("daily_budget", &verba_dia),
            ("bid_strategy", "LOWEST_COST_WITHOUT_CAP"),
            ("special_ad_categories", &categorias),
        ];
        if categoria.is_some() {
            campos.push(("special_ad_category_country", r#"["BR"]"#));
        }
        let campanha = m.criar(&format!("{conta}/campaigns"), &campos).await?;

        let resto = async {
            let mut campos = vec![
                ("name", nome),
                ("campaign_id", campanha.as_str()),
                ("billing_event", "IMPRESSIONS"),
                ("optimization_goal", meta),
                ("targeting", &publico),
                ("status", "ACTIVE"),
            ];
            campos.extend(termina.map(|t| ("end_time", t)));
            campos.extend(extra.as_ref().map(|(k, v)| (*k, v.as_str())));
            let conjunto = m.criar(&format!("{conta}/adsets"), &campos).await?;
            let criativo = json!({ "creative_id": criativo }).to_string();
            let campos = [
                ("name", nome),
                ("adset_id", conjunto.as_str()),
                ("creative", &criativo),
                ("status", "ACTIVE"),
            ];
            m.criar(&format!("{conta}/ads"), &campos).await
        };
        resto.await.map_err(|e| {
            ErroFerramenta::falhou(format!(
                "a campanha {campanha} foi criada, pausada, mas ficou sem anúncio: {e}. Não gasta \
                 nada; a pessoa pode apagar no Gerenciador de Anúncios"
            ))
        })?;
        Ok(Saida::texto(format!(
            "Campanha \"{nome}\" montada e pausada (id {campanha}), com verba de {} por dia. Só \
             gasta depois de ligar.",
            dinheiro(verba, moeda)
        ))
        .com_dados(json!({ "campanha": campanha })))
    }
}

/// Quem vê o anúncio.
fn publico(a: &Value, categoria_especial: bool) -> Result<Value, ErroFerramenta> {
    let chaves = |c: &str| -> Vec<Value> {
        let itens = a[c].as_array().into_iter().flatten();
        itens.map(|k| json!({ "key": k })).collect()
    };
    let (estados, cidades) = (chaves("estados"), chaves("cidades"));
    let paises = match a["paises"].as_array().filter(|p| !p.is_empty()) {
        Some(p) => json!(p),
        None if estados.is_empty() && cidades.is_empty() => json!(["BR"]),
        None => json!([]),
    };
    let mut lugares = json!({});
    for (nome, valor) in [
        ("countries", paises),
        ("regions", json!(estados)),
        ("cities", json!(cidades)),
    ] {
        if valor != json!([]) {
            lugares[nome] = valor;
        }
    }
    let mut p = json!({
        "geo_locations": lugares,
        // Desligado: com ele, a Meta mostra o anúncio fora do público escolhido.
        "targeting_automation": { "advantage_audience": 0 },
    });
    let (de, ate) = (a["idade_de"].as_u64(), a["idade_ate"].as_u64());
    if categoria_especial && (de.is_some() || ate.is_some()) {
        return Err(invalido(
            "a Meta não deixa escolher idade em anúncio de moradia, emprego ou crédito",
        ));
    }
    if de.unwrap_or(18) > ate.unwrap_or(65) {
        return Err(invalido("idade_de é maior que idade_ate"));
    }
    if !categoria_especial {
        p["age_min"] = json!(de.unwrap_or(18));
        p["age_max"] = json!(ate.unwrap_or(65));
    }
    Ok(p)
}

struct Mudar {
    perfil: Perfil,
    e: Enderecos,
}

/// A verba e a moeda que a pessoa vai ler; pausar não precisa delas.
fn verba_lida(a: &Value) -> Result<(u64, &str), ErroFerramenta> {
    let verba = a["verba_por_dia_centavos"]
        .as_u64()
        .ok_or_else(|| invalido("falta verba_por_dia_centavos"))?;
    Ok((verba, preciso(a, "moeda")?))
}

#[async_trait]
impl Ferramenta for Mudar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn aprovacao_pelo_alvo(&self, a: &Value, _c: &Cancelamento) -> Option<String> {
        let nome = campo(a, "nome");
        if campo(a, "acao") == "pausar" {
            return Some(format!("Pausar a campanha \"{nome}\": ela para de gastar"));
        }
        let (verba, moeda) = verba_lida(a).ok()?;
        let valor = dinheiro(verba, moeda);
        let media = "em média por dia (num dia a Meta pode passar disso, e compensa na semana)";
        Some(if campo(a, "acao") == "ligar" {
            format!("Ligar a campanha \"{nome}\": passa a gastar até {valor} {media}")
        } else {
            format!("Mudar a verba da campanha \"{nome}\" para {valor} {media}")
        })
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let (campanha, acao) = (campo(&a, "campanha"), campo(&a, "acao"));
        let nova = if acao == "pausar" {
            None
        } else {
            Some(verba_lida(&a)?)
        };
        let mut m = Meta::abrir(&self.e, ctx)?;
        let v = m
            .ler(campanha, &[("fields", "name,daily_budget,account_id")])
            .await?;
        if v["name"] != a["nome"] {
            return Err(invalido(format!(
                "nada foi feito: a campanha {campanha} se chama \"{}\"",
                campo(&v, "name")
            )));
        }
        if let Some((verba, moeda)) = nova {
            let conta = format!("act_{}", campo(&v, "account_id"));
            m.conferir_moeda(&conta, moeda).await?;
            let atual = v["daily_budget"].as_str().and_then(|b| b.parse().ok());
            let atual: u64 = atual.filter(|b| *b > 0).ok_or_else(|| {
                invalido(
                    "nada foi feito: esta campanha não tem verba diária própria; mude no \
                     Gerenciador de Anúncios",
                )
            })?;
            if acao == "ligar" && atual != verba {
                return Err(invalido(format!(
                    "nada foi feito: a verba da campanha é {} por dia",
                    dinheiro(atual, moeda)
                )));
            }
        }
        let verba = nova.map(|(v, _)| v.to_string()).unwrap_or_default();
        let campos = match acao {
            "ligar" => ("status", "ACTIVE"),
            "pausar" => ("status", "PAUSED"),
            _ => ("daily_budget", verba.as_str()),
        };
        let r = m.mandar(campanha, &[campos]).await?;
        if r["success"] != true {
            return Err(ErroFerramenta::falhou(
                "a Meta não confirmou a mudança; confira no Gerenciador de Anúncios",
            ));
        }
        let nome = campo(&a, "nome");
        Ok(Saida::texto(match (acao, nova) {
            ("verba", Some((v, moeda))) => {
                format!(
                    "A verba de \"{nome}\" agora é {} por dia.",
                    dinheiro(v, moeda)
                )
            }
            ("ligar", _) => format!("Campanha \"{nome}\" ligada."),
            _ => format!("Campanha \"{nome}\" pausada."),
        }))
    }
}
