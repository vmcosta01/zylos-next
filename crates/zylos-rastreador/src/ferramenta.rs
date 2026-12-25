//! `web.rastrear`: o agente rastreia um site e recebe os textos no espaço de trabalho.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_ferramentas::procedencia::Procedencia;
use zylos_ferramentas::web::OpcoesWeb;
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

use crate::adaptativo::Impressoes;
use crate::catalogo::{escolher, ler, EXTRATORES};
use crate::rastrear::{DonoDe, Extracao, Pedido, Rastreador, Renderizador};

/// Limites da ferramenta (o serviço por API aceita rastreamentos maiores).
pub const MAX_PAGINAS_FERRAMENTA: usize = 50;
const MAX_RESPOSTA: usize = 12_000;

pub struct Rastrear {
    perfil: Perfil,
    op: OpcoesWeb,
    renderizador: Option<Arc<dyn Renderizador>>,
    impressoes: Option<Arc<Impressoes>>,
}

impl Rastrear {
    pub fn novo(op: OpcoesWeb) -> Self {
        Rastrear {
            perfil: Perfil::novo(
                "web.rastrear",
                "Rastreia um site a partir de uma URL, seguindo os links do mesmo domínio, e \
                 grava cada página em Markdown no espaço de trabalho (pasta rastreio/). Com \
                 'consulta', prioriza as páginas sobre o assunto e devolve só os trechos \
                 relevantes. Lê também PDF e DOCX. Com 'extrair', tira campos de cada página por \
                 seletor CSS e grava em extraido.json; se o site mudou, reencontra o elemento \
                 e avisa. Use para ler documentação ou um site inteiro; para uma página só, \
                 use web.ler.",
                json!({
                    "type": "object",
                    "properties": {
                        "url": {"type": "string", "format": "uri"},
                        "consulta": {"type": "string"},
                        "modo": {"type": "string", "enum": ["bfs", "dfs", "melhor"]},
                        "profundidade": {"type": "integer", "minimum": 0, "maximum": 3},
                        "max_paginas": {"type": "integer", "minimum": 1, "maximum": MAX_PAGINAS_FERRAMENTA},
                        "incluir": {"type": "array", "items": {"type": "string"}, "maxItems": 20},
                        "excluir": {"type": "array", "items": {"type": "string"}, "maxItems": 20},
                        "extrair": {
                            "type": "object",
                            "properties": {
                                "base": {"type": "string", "description": "Seletor de cada item de uma lista; os campos são lidos dentro dele."},
                                "campos": {
                                    "type": "object",
                                    "minProperties": 1,
                                    "maxProperties": 40,
                                    "additionalProperties": {
                                        "type": "object",
                                        "properties": {
                                            "seletor": {"type": "string"},
                                            "atributo": {"type": "string"},
                                            "varios": {"type": "boolean"}
                                        },
                                        "required": ["seletor"],
                                        "additionalProperties": false
                                    }
                                }
                            },
                            "required": ["campos"],
                            "additionalProperties": false
                        }
                    },
                    "required": ["url"],
                    "additionalProperties": false
                }),
                Efeito::EscritaLocal,
            )
            .com_tempo_limite(Duration::from_secs(600)),
            op,
            renderizador: None,
            impressoes: None,
        }
    }

    /// Com o navegador e as impressões desta instalação.
    pub fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Self {
        let op = OpcoesWeb::do_ambiente(ambiente);
        let navegador = zylos_ferramentas::renderizar::do_ambiente(ambiente, &op);
        Self::novo(op)
            .com_renderizador(navegador)
            .com_impressoes(Impressoes::do_ambiente(ambiente))
    }

    /// O navegador para as páginas que dependem de JavaScript.
    pub fn com_renderizador(mut self, r: Option<Arc<dyn Renderizador>>) -> Self {
        self.renderizador = r;
        self
    }

    /// Onde ficam as impressões dos elementos entre uma execução e outra (69.4).
    pub fn com_impressoes(mut self, i: Option<Arc<Impressoes>>) -> Self {
        self.impressoes = i;
        self
    }
}

/// Ferramenta `web.extrair`: uma página pela API oficial do site ou pelo JSON-LD (75.15).
pub struct ExtrairSite {
    perfil: Perfil,
    op: OpcoesWeb,
}

impl ExtrairSite {
    pub fn novo(op: OpcoesWeb) -> Self {
        ExtrairSite {
            perfil: Perfil::novo(
                "web.extrair",
                "Lê uma página pela API oficial do site quando houver (GitHub, crates.io, PyPI, npm, \
                Wikipédia, Hacker News) ou pelo JSON-LD do HTML. Devolve um objeto enxuto com título, \
                texto, URL e campos do site. Use para uma página só; para um site inteiro, use web.rastrear.",
                json!({
                    "type": "object",
                    "properties": {
                        "url": {"type": "string", "format": "uri"},
                        "extrator": {"type": "string", "enum": EXTRATORES.iter().map(|e| e.nome).collect::<Vec<_>>()}
                    },
                    "required": ["url"],
                    "additionalProperties": false
                }),
                Efeito::Rede,
            ),
            op,
        }
    }
}

#[async_trait]
impl Ferramenta for ExtrairSite {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, _ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let url = a["url"].as_str().unwrap_or_default();
        let url = url::Url::parse(url)
            .map_err(|e| ErroFerramenta::ArgumentosInvalidos(format!("URL inválida: {e}")))?;
        let escolhido = escolher(&url, a["extrator"].as_str())
            .map_err(|e| ErroFerramenta::ArgumentosInvalidos(e.to_string()))?;
        // O genérico lê a página do site; os outros, a API oficial.
        let da_pagina = escolhido.extrator.generico;
        if da_pagina && !zylos_ferramentas::web::robots_permite(&url, &self.op).await {
            return Err(ErroFerramenta::falhou(format!(
                "robots.txt não permite {url}"
            )));
        }
        let pagina =
            zylos_ferramentas::web::baixar(&escolhido.url_api, &self.op, 2 * 1024 * 1024).await?;
        if !(200..300).contains(&pagina.status) {
            return Err(ErroFerramenta::falhou(format!(
                "{} respondeu {}",
                escolhido.url_api, pagina.status
            )));
        }
        let corpo = String::from_utf8_lossy(&pagina.corpo).into_owned();
        let dados = ler(&escolhido, &corpo).map_err(ErroFerramenta::falhou)?;
        let procedencia = if da_pagina {
            Procedencia::Local
        } else {
            Procedencia::ApiOficial
        };
        let texto: String = format!(
            "{}\n\n{}",
            dados
                .get("titulo")
                .and_then(Value::as_str)
                .unwrap_or_default(),
            dados
                .get("texto")
                .and_then(Value::as_str)
                .unwrap_or_default()
        )
        .chars()
        .take(2_000)
        .collect();
        Ok(Saida::texto(texto).com_dados(json!({
            "procedencia": procedencia,
            "extrator": escolhido.extrator.nome,
            "objeto": dados,
        })))
    }
}

/// Cada tenant e usuário só reencontra o que ele mesmo já leu.
fn dono_das_impressoes(ctx: &Contexto) -> DonoDe {
    let dono = json!([ctx.tenant, ctx.dono]).to_string();
    Arc::new(move |_| dono.clone())
}

/// Nome de arquivo `NNN-caminho.md` de uma página.
pub fn nome_arquivo(n: usize, url: &str) -> String {
    let caminho = url::Url::parse(url)
        .map(|u| u.path().trim_matches('/').to_string())
        .unwrap_or_default();
    let slug: String = caminho
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
        .chars()
        .take(60)
        .collect();
    let slug = if slug.is_empty() {
        "inicio".into()
    } else {
        slug
    };
    format!("{n:03}-{slug}.md")
}

#[async_trait]
impl Ferramenta for Rastrear {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let raiz = zylos_ferramentas::arquivos::raiz(ctx)?;
        let mut pedido = Pedido::novo(a["url"].as_str().unwrap_or_default());
        pedido.consulta = a["consulta"].as_str().map(str::to_string);
        pedido.modo = match a["modo"].as_str() {
            Some("dfs") => crate::Modo::Dfs,
            Some("melhor") => crate::Modo::Melhor,
            Some("bfs") => crate::Modo::Bfs,
            _ if pedido.consulta.is_some() => crate::Modo::Melhor,
            _ => crate::Modo::Bfs,
        };
        pedido.profundidade = a["profundidade"].as_u64().unwrap_or(2).min(3) as u32;
        pedido.max_paginas =
            (a["max_paginas"].as_u64().unwrap_or(20) as usize).clamp(1, MAX_PAGINAS_FERRAMENTA);
        let lista = |k: &str| -> Vec<String> {
            a[k].as_array()
                .map(|l| {
                    l.iter()
                        .filter_map(|x| x.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default()
        };
        pedido.incluir = lista("incluir");
        pedido.excluir = lista("excluir");
        if let Some(x) = a.get("extrair") {
            let esquema = serde_json::from_value(x.clone())
                .map_err(|e| ErroFerramenta::ArgumentosInvalidos(format!("extrair: {e}")))?;
            pedido.extracao = Some(Extracao::Seletores(esquema));
        }
        let mut r = Rastreador::novo(raiz.join(".zylos").join("rastreios"), self.op.clone());
        if let Some(n) = &self.renderizador {
            r = r.com_renderizador(n.clone());
        }
        if let Some(i) = &self.impressoes {
            r = r.com_impressoes(i.clone(), dono_das_impressoes(ctx));
        }
        let e = r
            .criar(pedido)
            .map_err(ErroFerramenta::ArgumentosInvalidos)?;
        let e = r
            .rodar(&e.id, ctx.cancelar.clone(), None)
            .await
            .map_err(ErroFerramenta::falhou)?;
        let paginas = r.paginas(&e.id, 1, MAX_PAGINAS_FERRAMENTA);
        if paginas.is_empty() {
            let motivo = e
                .erros
                .first()
                .map(|x| format!("{}: {}", x.url, x.erro))
                .unwrap_or_else(|| "nenhuma página lida".into());
            return Err(ErroFerramenta::falhou(motivo));
        }
        let host = url::Url::parse(&e.pedido.url)
            .ok()
            .and_then(|u| u.host_str().map(str::to_string))
            .unwrap_or_else(|| "site".into());
        let pasta_rel = format!("rastreio/{host}");
        let pasta = raiz.join(&pasta_rel);
        std::fs::create_dir_all(&pasta).map_err(|x| ErroFerramenta::falhou(x.to_string()))?;
        let mut indice = format!("# Rastreio de {}\n\n", e.pedido.url);
        let mut resposta = format!(
            "{} página(s) de {} gravadas em {pasta_rel}/ ({}).\n\n",
            paginas.len(),
            e.pedido.url,
            e.motivo.clone().unwrap_or_default()
        );
        let mut arquivos = Vec::new();
        for p in &paginas {
            let nome = nome_arquivo(p.n, &p.url);
            // 75.16: quem lê (o modelo, o juiz) sabe quando a prova é fraca.
            let prova = if p.procedencia.prova_fraca() {
                format!(" [prova fraca: {}]", p.procedencia.rotulo())
            } else {
                String::new()
            };
            let conteudo = format!(
                "# {}\n\nFonte: {}{prova}\n\n{}\n",
                p.documento.titulo, p.url, p.documento.markdown
            );
            std::fs::write(pasta.join(&nome), conteudo)
                .map_err(|x| ErroFerramenta::falhou(x.to_string()))?;
            indice.push_str(&format!("- [{}]({nome}) {}\n", p.documento.titulo, p.url));
            arquivos.push(format!("{pasta_rel}/{nome}"));
            let linha = match &p.ajustado {
                Some(t) if !t.is_empty() => {
                    format!("## {} ({}){prova}\n{}\n\n", p.documento.titulo, p.url, t)
                }
                Some(_) => String::new(),
                None => format!(
                    "- {} ({}){prova} → {pasta_rel}/{nome}\n",
                    p.documento.titulo, p.url
                ),
            };
            if resposta.len() + linha.len() <= MAX_RESPOSTA {
                resposta.push_str(&linha);
            }
        }
        if e.pedido.extracao.is_some() {
            let extraido: Vec<Value> = paginas
                .iter()
                .map(|p| {
                    json!({
                        "url": p.url,
                        "dados": p.extraido,
                        "erro": p.erro_extracao,
                        "trocas": p.trocas,
                    })
                })
                .collect();
            let nome = format!("{pasta_rel}/extraido.json");
            let corpo = serde_json::to_vec_pretty(&extraido)
                .map_err(|x| ErroFerramenta::falhou(x.to_string()))?;
            std::fs::write(raiz.join(&nome), corpo)
                .map_err(|x| ErroFerramenta::falhou(x.to_string()))?;
            resposta.push_str(&format!("\nCampos extraídos em {nome}.\n"));
            for p in &paginas {
                for t in &p.trocas {
                    resposta.push_str(&format!("Aviso: {} em {}\n", t.aviso(), p.url));
                }
            }
            arquivos.push(nome);
        }
        std::fs::write(pasta.join("INDICE.md"), indice)
            .map_err(|x| ErroFerramenta::falhou(x.to_string()))?;
        if !e.erros.is_empty() {
            resposta.push_str(&format!("\n{} página(s) com erro.\n", e.erros.len()));
        }
        Ok(Saida::texto(resposta).com_dados(json!({
            "paginas": paginas.len(),
            "arquivos": arquivos,
            "erros": e.erros.len(),
        })))
    }
}
