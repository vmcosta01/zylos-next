//! Os resultados da pessoa no Google (93.11): Search Console, Analytics e Google Ads.
//!
//! O Google Ads não tem permissão só de leitura. Por isso o único pedido de dados que este
//! arquivo faz a ele é o `searchStream`, com a consulta montada aqui.

use std::sync::Arc;

use async_trait::async_trait;
use reqwest::Method;
use serde_json::{json, Map, Value};
use tokio_util::sync::CancellationToken;

use crate::http::{enviar, Corpo, OpcoesHttp, Pedido, RegraSegredo, Segredos};
use crate::{mcp_oauth, Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// O nome do login guardado, o mesmo do conector na tela Integrações.
pub const LOGIN: &str = "google_resultados";
const SEGREDO: &str = "GOOGLE_RESULTADOS";
const PAINEL_ADS: &str = "https://console.cloud.google.com/google/ads-apis/overview";

/// (serviço, divisão, nome dela no serviço). No Ads, o nome é o caminho do campo.
const DIVISOES: [(&str, &str, &str); 16] = [
    ("busca", "busca", "query"),
    ("busca", "pagina", "page"),
    ("busca", "dia", "date"),
    ("busca", "pais", "country"),
    ("busca", "aparelho", "device"),
    ("site", "pagina", "pagePath"),
    ("site", "origem", "sessionDefaultChannelGroup"),
    ("site", "dia", "date"),
    ("site", "pais", "country"),
    ("site", "aparelho", "deviceCategory"),
    ("site", "evento", "eventName"),
    ("anuncios", "campanha", "campaign.name"),
    ("anuncios", "grupo", "ad_group.name"),
    ("anuncios", "palavra", "ad_group_criterion.keyword.text"),
    ("anuncios", "dia", "segments.date"),
    ("anuncios", "aparelho", "segments.device"),
];

#[derive(Clone)]
pub struct Enderecos {
    pub busca: String,
    pub contas_do_site: String,
    pub site: String,
    pub anuncios: String,
    pub rede: OpcoesHttp,
}

impl Default for Enderecos {
    fn default() -> Self {
        // O JSON não pode vir cortado.
        const MAXIMO: usize = 8 * 1024 * 1024;
        Enderecos {
            busca: "https://www.googleapis.com".into(),
            contas_do_site: "https://analyticsadmin.googleapis.com".into(),
            site: "https://analyticsdata.googleapis.com".into(),
            anuncios: "https://googleads.googleapis.com".into(),
            rede: OpcoesHttp {
                max_bytes: MAXIMO,
                max_caracteres: MAXIMO,
                ..Default::default()
            },
        }
    }
}

/// O login só vai para o endereço do serviço pedido.
struct SoPara(url::Origin);

impl RegraSegredo for SoPara {
    fn pode(&self, _nome: &str, url: &url::Url) -> Result<(), String> {
        self.host_permitido(url)
    }

    fn host_permitido(&self, url: &url::Url) -> Result<(), String> {
        if url.origin() == self.0 {
            Ok(())
        } else {
            Err("endereço fora do serviço do Google".into())
        }
    }
}

struct Pergunta {
    servico: String,
    conta: String,
    de: String,
    ate: String,
    por: Vec<(String, &'static str)>,
    limite: usize,
}

#[derive(Default)]
struct Relatorio {
    metricas: Vec<&'static str>,
    totais: Map<String, Value>,
    linhas: Vec<Vec<Value>>,
}

fn invalido(m: impl Into<String>) -> ErroFerramenta {
    ErroFerramenta::ArgumentosInvalidos(m.into())
}

impl Pergunta {
    fn ler(a: &Value, conta: &str) -> Result<Self, ErroFerramenta> {
        let servico = a["servico"].as_str().unwrap_or_default().to_string();
        let ontem = chrono::Local::now().date_naive() - chrono::Duration::days(1);
        let data = |campo: &str, padrao| match a[campo].as_str() {
            Some(t) => chrono::NaiveDate::parse_from_str(t, "%Y-%m-%d")
                .map_err(|_| invalido(format!("{campo}: use uma data AAAA-MM-DD"))),
            None => Ok(padrao),
        };
        let ate = data("ate", ontem)?;
        let de = data("de", ate - chrono::Duration::days(27))?;
        if de > ate {
            return Err(invalido("`de` vem depois de `ate`"));
        }
        let mut por = Vec::new();
        for d in a["por"].as_array().into_iter().flatten() {
            let d = d.as_str().unwrap_or_default();
            let Some((.., nome)) = DIVISOES.iter().find(|x| x.0 == servico && x.1 == d) else {
                let aceitas: Vec<&str> = DIVISOES
                    .iter()
                    .filter(|x| x.0 == servico)
                    .map(|x| x.1)
                    .collect();
                return Err(invalido(format!(
                    "`por` em {servico} aceita: {}",
                    aceitas.join(", ")
                )));
            };
            por.push((d.to_string(), *nome));
        }
        Ok(Pergunta {
            servico,
            conta: conta.to_string(),
            de: de.to_string(),
            ate: ate.to_string(),
            por,
            limite: a["limite"].as_u64().unwrap_or(25) as usize,
        })
    }

    /// Uma linha além do limite, para saber se a lista foi cortada.
    fn pedir_linhas(&self) -> usize {
        self.limite + 1
    }

    fn gaql(&self, por: &[(String, &'static str)]) -> String {
        const METRICAS: &str = "metrics.impressions, metrics.clicks, metrics.cost_micros, \
                                metrics.conversions, customer.currency_code";
        let tem = |d: &str| por.iter().any(|(p, _)| p == d);
        // A tabela mais fina entre as pedidas.
        let tabela = [
            ("palavra", "keyword_view"),
            ("grupo", "ad_group"),
            ("campanha", "campaign"),
        ]
        .iter()
        .find(|(d, _)| tem(d))
        .map_or("customer", |(_, t)| t);
        let campos: String = por.iter().map(|(_, c)| format!("{c}, ")).collect();
        let mut q = format!(
            "SELECT {campos}{METRICAS} FROM {tabela} WHERE segments.date BETWEEN '{}' AND '{}'",
            self.de, self.ate
        );
        if !por.is_empty() {
            q += &format!(
                " ORDER BY metrics.cost_micros DESC LIMIT {}",
                self.pedir_linhas()
            );
        }
        q
    }
}

/// Os serviços mandam inteiros como texto.
fn numero(v: &Value) -> Value {
    let Some(t) = v.as_str() else {
        return if v.is_number() { v.clone() } else { json!(0) };
    };
    match (t.parse::<i64>(), t.parse::<f64>()) {
        (Ok(i), _) => json!(i),
        (_, Ok(f)) => json!(f),
        _ => json!(0),
    }
}

/// `metrics.cost_micros` → o valor em `/metrics/costMicros`.
fn campo_do_ads<'a>(linha: &'a Value, campo: &str) -> &'a Value {
    campo.split('.').fold(linha, |v, parte| {
        let mut nome = String::new();
        let mut maiuscula = false;
        for c in parte.chars() {
            if c == '_' {
                maiuscula = true;
            } else if std::mem::take(&mut maiuscula) {
                nome.extend(c.to_uppercase());
            } else {
                nome.push(c);
            }
        }
        &v[nome]
    })
}

/// O erro do Google em palavras; acesso ainda não liberado volta com o que a pessoa pede.
fn erro_do_google(status: u16, corpo: &str) -> ErroFerramenta {
    let v: Value = serde_json::from_str(corpo).unwrap_or(Value::Null);
    // O `searchStream` devolve o erro dentro de uma lista.
    let e = if v.is_array() {
        &v[0]["error"]
    } else {
        &v["error"]
    };
    let mensagem = e["message"].as_str().unwrap_or("sem explicação");
    if status == 429 || status >= 500 {
        return ErroFerramenta::passageiro(format!("o Google está ocupado: {mensagem}"));
    }
    let detalhes = || e["details"].as_array().into_iter().flatten();
    let motivos = detalhes()
        .flat_map(|d| d["errors"].as_array().into_iter().flatten())
        .filter_map(|x| x["errorCode"].as_object()?.values().next()?.as_str())
        .chain(detalhes().filter_map(|d| d["reason"].as_str()));
    let ligar = detalhes()
        .filter_map(|d| d["metadata"]["activationUrl"].as_str())
        .find(|u| {
            u.starts_with("https://console.cloud.google.com/")
                || u.starts_with("https://console.developers.google.com/")
        })
        .unwrap_or("https://console.cloud.google.com/apis/library");
    let conhecido = motivos.into_iter().find_map(|m| match m {
        "SERVICE_DISABLED" => Some(format!(
            "falta ligar esta API no seu projeto do Google Cloud: {ligar}"
        )),
        "ACCESS_TOKEN_SCOPE_INSUFFICIENT" => {
            Some("entre de novo na tela Integrações e marque todas as permissões".into())
        }
        "CLOUD_PROJECT_NOT_APPROVED_FOR_PRODUCTION" | "DEVELOPER_TOKEN_NOT_APPROVED" => {
            Some(format!(
                "o Google ainda não liberou o seu projeto para contas de anúncio reais: peça o \
                 nível Explorer em {PAINEL_ADS}"
            ))
        }
        "MISSING_TOS" => Some(format!(
            "falta aceitar os termos da API do Google Ads em {PAINEL_ADS}"
        )),
        "USER_PERMISSION_DENIED" => Some(
            "a conta do Google do login não alcança essa conta de anúncios; se ela fica dentro \
             de uma conta de administrador, use `conta` no formato gerente/cliente"
                .into(),
        ),
        "CUSTOMER_NOT_ENABLED" => {
            Some("essa conta de anúncios ainda não foi ativada ou foi encerrada".into())
        }
        _ => None,
    });
    ErroFerramenta::falhou(match (conhecido, status) {
        (Some(c), _) => format!("{c}. Resposta do Google: {mensagem}"),
        (None, 403) => format!(
            "quem administra o site no Search Console, ou a propriedade no Analytics (papel \
             Leitor), precisa dar acesso à conta do Google do login. Resposta do Google: \
             {mensagem}"
        ),
        _ => format!("o Google recusou: {mensagem}"),
    })
}

struct Google<'a> {
    e: &'a Enderecos,
    token: String,
    cancelar: &'a CancellationToken,
}

impl Google<'_> {
    async fn pedir(
        &mut self,
        base: &str,
        caminho: &str,
        corpo: Option<Value>,
        gerente: Option<&str>,
    ) -> Result<Value, ErroFerramenta> {
        let url = format!("{base}{caminho}");
        let origem = url::Url::parse(&url)
            .map_err(|_| invalido("conta inválida"))?
            .origin();
        let mut cabecalhos = vec![(
            "Authorization".to_string(),
            format!("Bearer {{{{cofre:{SEGREDO}}}}}"),
        )];
        if let Some(g) = gerente {
            cabecalhos.push(("login-customer-id".into(), g.into()));
        }
        let pedido = Pedido {
            metodo: if corpo.is_some() {
                Method::POST
            } else {
                Method::GET
            },
            url,
            cabecalhos,
            consulta: Vec::new(),
            corpo: corpo.map(Corpo::Json),
        };
        let regra = SoPara(origem);
        let mut renovou = false;
        loop {
            let s = Segredos::de_pares(&[(SEGREDO, self.token.as_str())]);
            let r = tokio::select! {
                r = enviar(&pedido, &self.e.rede, &s, &regra) => r?,
                _ = self.cancelar.cancelled() => return Err(ErroFerramenta::Cancelada),
            };
            if r.status == 401 && !renovou {
                renovou = true;
                self.token = mcp_oauth::renovar_agora(LOGIN, &reqwest::Client::new())
                    .await
                    .ok_or_else(sem_login)?;
                continue;
            }
            if r.status == 401 {
                return Err(sem_login());
            }
            if r.status != 200 {
                return Err(erro_do_google(r.status, &r.corpo));
            }
            if r.cortado {
                return Err(ErroFerramenta::falhou(
                    "a resposta do Google é grande demais; diminua o período ou o limite",
                ));
            }
            return serde_json::from_str(&r.corpo)
                .map_err(|_| ErroFerramenta::falhou("a resposta do Google não é JSON"));
        }
    }

    /// (conta para o próximo pedido, nome) de cada conta que o login alcança.
    async fn contas(&mut self, servico: &str) -> Result<Vec<(String, String)>, ErroFerramenta> {
        let texto = |v: &Value| v.as_str().unwrap_or_default().to_string();
        let lista = |v: &Value| v.as_array().cloned().unwrap_or_default();
        Ok(match servico {
            "busca" => {
                let v = self
                    .pedir(&self.e.busca, "/webmasters/v3/sites", None, None)
                    .await?;
                lista(&v["siteEntry"])
                    .iter()
                    .map(|s| (texto(&s["siteUrl"]), texto(&s["permissionLevel"])))
                    .collect()
            }
            "site" => {
                let mut contas = Vec::new();
                let mut pagina = String::new();
                loop {
                    let caminho = format!("/v1beta/accountSummaries?pageSize=200{pagina}");
                    let v = self
                        .pedir(&self.e.contas_do_site, &caminho, None, None)
                        .await?;
                    for c in lista(&v["accountSummaries"]) {
                        for p in lista(&c["propertySummaries"]) {
                            contas.push((
                                texto(&p["property"]).replace("properties/", ""),
                                format!(
                                    "{}, {}",
                                    texto(&c["displayName"]),
                                    texto(&p["displayName"])
                                ),
                            ));
                        }
                    }
                    match v["nextPageToken"].as_str().filter(|t| !t.is_empty()) {
                        Some(t) => pagina = format!("&pageToken={}", codificar(t)),
                        None => break contas,
                    }
                }
            }
            _ => {
                let v = self
                    .pedir(
                        &self.e.anuncios,
                        "/v26/customers:listAccessibleCustomers",
                        None,
                        None,
                    )
                    .await?;
                lista(&v["resourceNames"])
                    .iter()
                    .map(|c| (texto(c).replace("customers/", ""), String::new()))
                    .collect()
            }
        })
    }

    async fn busca(&mut self, p: &Pergunta) -> Result<Relatorio, ErroFerramenta> {
        const CAMPOS: [&str; 4] = ["clicks", "impressions", "ctr", "position"];
        let caminho = format!(
            "/webmasters/v3/sites/{}/searchAnalytics/query",
            codificar(&p.conta)
        );
        let mut r = Relatorio {
            metricas: vec!["cliques", "impressoes", "taxa_de_cliques", "posicao"],
            ..Default::default()
        };
        // O total vem de um pedido só dele: as linhas escondem as buscas raras.
        let mut pedidos: Vec<Vec<&str>> = vec![vec![]];
        if !p.por.is_empty() {
            pedidos.push(p.por.iter().map(|(_, d)| *d).collect());
        }
        for d in pedidos {
            let total = d.is_empty();
            let corpo = json!({
                "startDate": p.de, "endDate": p.ate, "dimensions": d,
                "rowLimit": if total { 1 } else { p.pedir_linhas() }
            });
            let v = self
                .pedir(&self.e.busca, &caminho, Some(corpo), None)
                .await?;
            for l in v["rows"].as_array().into_iter().flatten() {
                let numeros = CAMPOS.map(|c| numero(&l[c]));
                if total {
                    r.totalizar(numeros);
                } else {
                    let chaves = l["keys"].as_array().cloned().unwrap_or_default();
                    r.linhas.push(chaves.into_iter().chain(numeros).collect());
                }
            }
        }
        Ok(r)
    }

    async fn site(&mut self, p: &Pergunta) -> Result<Relatorio, ErroFerramenta> {
        const CAMPOS: [&str; 4] = ["activeUsers", "sessions", "screenPageViews", "keyEvents"];
        so_numeros(&p.conta)?;
        let nomes = |l: &[&str]| l.iter().map(|n| json!({"name": n})).collect::<Vec<_>>();
        let dimensoes: Vec<&str> = p.por.iter().map(|(_, d)| *d).collect();
        let corpo = json!({
            "dateRanges": [{"startDate": p.de, "endDate": p.ate}],
            "dimensions": nomes(&dimensoes),
            "metrics": nomes(&CAMPOS),
            "limit": p.pedir_linhas().to_string(),
            "metricAggregations": ["TOTAL"]
        });
        let caminho = format!("/v1beta/properties/{}:runReport", p.conta);
        let v = self
            .pedir(&self.e.site, &caminho, Some(corpo), None)
            .await?;
        let mut r = Relatorio {
            metricas: vec!["usuarios", "sessoes", "paginas_vistas", "eventos_chave"],
            ..Default::default()
        };
        let numeros = |l: &Value| [0, 1, 2, 3].map(|i| numero(&l["metricValues"][i]["value"]));
        let total = if p.por.is_empty() {
            &v["rows"][0]
        } else {
            &v["totals"][0]
        };
        if total["metricValues"].is_array() {
            r.totalizar(numeros(total));
        }
        if !p.por.is_empty() {
            for l in v["rows"].as_array().into_iter().flatten() {
                let chaves = (0..p.por.len()).map(|i| l["dimensionValues"][i]["value"].clone());
                r.linhas.push(chaves.chain(numeros(l)).collect());
            }
        }
        Ok(r)
    }

    async fn anuncios(&mut self, p: &Pergunta) -> Result<Relatorio, ErroFerramenta> {
        let conta = p.conta.replace('-', "");
        let (gerente, cliente) = match conta.split_once('/') {
            Some((g, c)) => (Some(g), c),
            None => (None, conta.as_str()),
        };
        so_numeros(cliente)?;
        gerente.map(so_numeros).transpose()?;
        let caminho = format!("/v26/customers/{cliente}/googleAds:searchStream");
        let mut r = Relatorio {
            metricas: vec!["impressoes", "cliques", "custo", "conversoes"],
            ..Default::default()
        };
        let numeros = |l: &Value| {
            let m = |c: &str| numero(campo_do_ads(l, c));
            let custo = m("metrics.cost_micros").as_f64().unwrap_or(0.0) / 1_000_000.0;
            [
                m("metrics.impressions"),
                m("metrics.clicks"),
                json!(custo),
                m("metrics.conversions"),
            ]
        };
        let mut consultas = vec![&[][..]];
        if !p.por.is_empty() {
            consultas.push(&p.por);
        }
        for por in consultas {
            let corpo = json!({"query": p.gaql(por)});
            let v = self
                .pedir(&self.e.anuncios, &caminho, Some(corpo), gerente)
                .await?;
            let blocos = v.as_array().into_iter().flatten();
            for l in blocos.flat_map(|b| b["results"].as_array().into_iter().flatten()) {
                if por.is_empty() {
                    r.totalizar(numeros(l));
                    let moeda = campo_do_ads(l, "customer.currency_code").clone();
                    r.totais.insert("moeda".into(), moeda);
                } else {
                    let chaves = por.iter().map(|(_, c)| campo_do_ads(l, c).clone());
                    r.linhas.push(chaves.chain(numeros(l)).collect());
                }
            }
        }
        Ok(r)
    }
}

impl Relatorio {
    fn totalizar(&mut self, numeros: [Value; 4]) {
        for (nome, n) in self.metricas.iter().zip(numeros) {
            self.totais.insert(nome.to_string(), n);
        }
    }
}

fn sem_login() -> ErroFerramenta {
    ErroFerramenta::falhou(
        "falta entrar na conta: conecte \"Google: resultados do site, da busca e dos anúncios\" \
         na tela Integrações",
    )
}

fn codificar(t: &str) -> String {
    url::form_urlencoded::byte_serialize(t.as_bytes()).collect()
}

fn so_numeros(conta: &str) -> Result<(), ErroFerramenta> {
    if !conta.is_empty() && conta.bytes().all(|b| b.is_ascii_digit()) {
        Ok(())
    } else {
        Err(invalido(
            "`conta` é o número que a lista mostra; chame sem `conta` para ver a lista",
        ))
    }
}

fn linha(celulas: impl Iterator<Item = String>) -> String {
    let c: Vec<String> = celulas
        .map(|c| c.replace(['\n', '\r'], " ").replace('|', "\\|"))
        .collect();
    format!("| {} |\n", c.join(" | "))
}

fn celula(v: &Value) -> String {
    match v {
        Value::String(t) => t.clone(),
        Value::Number(n) if n.is_f64() => {
            // Taxas são pequenas: quatro casas não escondem nenhuma.
            let t = format!("{:.4}", n.as_f64().unwrap_or_default());
            t.trim_end_matches('0').trim_end_matches('.').to_string()
        }
        Value::Null => String::new(),
        v => v.to_string(),
    }
}

fn mostrar(p: &Pergunta, mut r: Relatorio) -> Saida {
    let cortada = r.linhas.len() > p.limite;
    r.linhas.truncate(p.limite);
    let mut t = format!("{}, {} a {}\n\n", p.conta, p.de, p.ate);
    if r.totais.is_empty() {
        t += "O Google não tem dados deste período.\n";
    } else {
        t += "Total informado pelo Google: ";
        let totais: Vec<String> = r
            .totais
            .iter()
            .map(|(k, v)| format!("{k} {}", celula(v)))
            .collect();
        t += &totais.join(", ");
        t += "\n";
    }
    if !r.linhas.is_empty() {
        let cabecalho = p.por.iter().map(|(d, _)| d.clone());
        let cabecalho = cabecalho.chain(r.metricas.iter().map(|m| m.to_string()));
        t += "\n";
        t += &linha(cabecalho);
        t += &"|---".repeat(p.por.len() + r.metricas.len());
        t += "|\n";
        for l in &r.linhas {
            t += &linha(l.iter().map(celula));
        }
    }
    if cortada {
        t += &format!(
            "\nHá mais linhas: estas são as {} primeiras (`limite`).\n",
            p.limite
        );
    }
    Saida::texto(t).com_dados(json!({
        "servico": p.servico, "conta": p.conta, "de": p.de, "ate": p.ate,
        "totais": r.totais, "linhas": r.linhas, "cortada": cortada
    }))
}

struct Resultados {
    perfil: Perfil,
    enderecos: Enderecos,
}

pub fn ferramenta(enderecos: Enderecos) -> Arc<dyn Ferramenta> {
    let mut divisoes: Vec<&str> = DIVISOES.iter().map(|d| d.1).collect();
    divisoes.sort_unstable();
    divisoes.dedup();
    let perfil = Perfil::novo(
        "google.resultados",
        "Lê os resultados da pessoa no Google: a busca (Search Console), o site (Analytics) e os \
         anúncios (Google Ads). Só lê: não cria anúncio nem muda verba. Sem `conta`, lista as \
         contas; sem datas, os últimos 28 dias até ontem.",
        json!({
            "type": "object",
            "properties": {
                "servico": {"type": "string", "enum": ["busca", "site", "anuncios"]},
                "conta": {
                    "type": "string",
                    "description": "Como a lista mostra. Nos anúncios de uma conta de administrador: gerente/cliente."
                },
                "de": {"type": "string", "description": "AAAA-MM-DD"},
                "ate": {"type": "string", "description": "AAAA-MM-DD"},
                "por": {
                    "type": "array",
                    "items": {"type": "string", "enum": divisoes},
                    "maxItems": 3,
                    "uniqueItems": true,
                    "description": "busca: busca, pagina, dia, pais, aparelho. site: pagina, origem, dia, pais, aparelho, evento. anuncios: campanha, grupo, palavra, dia, aparelho."
                },
                "limite": {"type": "integer", "minimum": 1, "maximum": 200}
            },
            "required": ["servico"],
            "additionalProperties": false
        }),
        Efeito::Rede,
    )
    .com_conteudo_externo();
    Arc::new(Resultados { perfil, enderecos })
}

#[async_trait]
impl Ferramenta for Resultados {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let conta = a["conta"].as_str().filter(|c| !c.trim().is_empty());
        let pergunta = Pergunta::ler(&a, conta.unwrap_or_default())?;
        let token = mcp_oauth::token_valido(LOGIN, &reqwest::Client::new())
            .await
            .ok_or_else(sem_login)?;
        let mut g = Google {
            e: &self.enderecos,
            token,
            cancelar: &ctx.cancelar,
        };
        if conta.is_none() {
            let contas = g.contas(&pergunta.servico).await?;
            let mut t = String::from(if contas.is_empty() {
                "O login não alcança nenhuma conta neste serviço."
            } else {
                "Contas que o login alcança:\n"
            });
            for (id, nome) in &contas {
                t += &format!("- {id} {nome}\n");
            }
            return Ok(Saida::texto(t).com_dados(json!({
                "servico": pergunta.servico,
                "contas": contas.iter().map(|c| &c.0).collect::<Vec<_>>()
            })));
        }
        let r = match pergunta.servico.as_str() {
            "busca" => g.busca(&pergunta).await?,
            "site" => g.site(&pergunta).await?,
            _ => g.anuncios(&pergunta).await?,
        };
        Ok(mostrar(&pergunta, r))
    }
}
