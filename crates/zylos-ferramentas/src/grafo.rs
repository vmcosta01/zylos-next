//! Mapa de ligações do código (F38, itens 38.5 e 38.6), sobre o `zylos-grafo-codigo`.
//!
//! - `codigo.ligacoes`: quem chama um símbolo e o que ele chama, com arquivo, linha, trecho e
//!   confiança de cada ligação. Só responde com símbolos que existem no código lido.
//! - `codigo.impacto`: raio de impacto de uma mudança. Parte de nomes de símbolos, de um diff
//!   ou de uma ref git (`desde`), e lista quem é afetado, com a distância em chamadas.
//! - `codigo.empacotar_contexto` (F39.73): pacote de contexto de código que cabe num orçamento
//!   de tokens, com os símbolos mais relevantes para a pergunta (texto, importância no grafo e o que
//!   mudou no git, F39.74). Com o modelo barato do bot, acha pelo sentido da pergunta (F92.1).
//! - `codigo.resumir` (F92.1, em [`crate::busca_sentido`]): os resumos de que essa busca precisa.
//!
//! - `codigo.simbolo` (F39.47, em `grafo_simbolo`): definição, usos e testes numa chamada.
//!
//! Todas montam o grafo na hora (cerca de 2 s num repositório de 700 arquivos) numa
//! thread separada, e não escrevem nada no repositório; o que foi lido fica guardado como
//! memória do código (ver [`crate::mapa_codigo`]).

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_grafo_codigo::empacotar::{empacotar, tokens, Candidato, FonteDisco, NOME_FERRAMENTA};
use zylos_grafo_codigo::relevancia::{mudancas_do_log, Pesos, Relevancia};
use zylos_grafo_codigo::reversa::{comparar_retratos, Achado, Retrato};
use zylos_grafo_codigo::{
    linhas_do_diff, ArestaEvidencia, ErroGrafo, GrafoCodigo, OpcoesGrafo, RaioImpacto,
};

use crate::busca_sentido;
use crate::mapa_codigo;
use crate::programador::{git, git_ok, pasta_arg, rodar};
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// Ligações mostradas por lado (chamadores e chamados) em `codigo.ligacoes`.
const MAX_POR_LADO: usize = 60;

/// O grafo da pasta e o texto de cada arquivo lido.
pub(crate) type Lido = (GrafoCodigo, Vec<(String, String)>);

pub(crate) async fn ler_codigo(pasta: &Path) -> Result<Lido, ErroFerramenta> {
    let pasta = pasta.to_path_buf();
    tokio::task::spawn_blocking(move || {
        let lido = GrafoCodigo::construir_com_textos(&pasta, &OpcoesGrafo::default())?;
        lembrar(&pasta, &lido);
        Ok(lido)
    })
    .await
    .map_err(|e| ErroFerramenta::falhou(format!("montagem do grafo parou: {e}")))?
    .map_err(|e: ErroGrafo| ErroFerramenta::falhou(format!("grafo: {e}")))
}

pub(crate) async fn montar(pasta: &Path) -> Result<GrafoCodigo, ErroFerramenta> {
    ler_codigo(pasta).await.map(|(g, _)| g)
}

/// F39.63: o que foi lido vira a memória do código, se a guardada ficou para trás. Falha aqui
/// não atrapalha a ferramenta.
fn lembrar(pasta: &Path, (g, textos): &Lido) {
    let casa = casa();
    if !mapa_codigo::ligado() || mapa_codigo::em_dia(&casa, pasta) {
        return;
    }
    if let Err(e) = mapa_codigo::gravar(&casa, pasta, g, textos) {
        tracing::warn!(%e, "não guardei o mapa do código");
    }
}

pub(crate) fn casa() -> std::path::PathBuf {
    zylos_pensar::casa_zylos(&|n| std::env::var(n).ok())
}

/// Nome curto e estável de uma pasta, para o que o zylos guarda sobre ela em `<casa>/grafo/`.
pub(crate) fn chave_da_pasta(pasta: &Path) -> String {
    use sha2::{Digest, Sha256};
    let inteira = pasta.canonicalize().unwrap_or_else(|_| pasta.to_path_buf());
    let mut chave = hex::encode(Sha256::digest(inteira.to_string_lossy().as_bytes()));
    chave.truncate(16);
    chave
}

/// 63.20: compara o mapa de agora com o retrato guardado da última leitura desta pasta
/// (em `<casa>/grafo/`, fora do repositório) e guarda o novo. Falha aqui não atrapalha a
/// ferramenta: só não há aviso.
async fn desde_a_ultima_leitura(pasta: &Path, g: &GrafoCodigo) -> Vec<Achado> {
    let agora = Retrato::de(g);
    let caminho = casa()
        .join("grafo")
        .join(format!("{}.json", chave_da_pasta(pasta)));
    tokio::task::spawn_blocking(move || {
        let achados = match Retrato::ler(&caminho) {
            Ok(Some(_)) if agora.arquivos.is_empty() => vec![],
            Ok(Some(antes)) => comparar_retratos(&antes, &agora),
            Ok(None) => vec![],
            Err(e) => {
                tracing::warn!(%e, "retrato do grafo ilegível; recomeça");
                vec![]
            }
        };
        // Leitura vazia (pasta errada, nada legível) não apaga o retrato bom: senão a próxima
        // leitura acusaria tudo como sumido.
        if agora.arquivos.is_empty() {
            return achados;
        }
        if let Err(e) = agora.gravar(&caminho) {
            tracing::warn!(%e, "não gravei o retrato do grafo");
        }
        achados
    })
    .await
    .unwrap_or_default()
}

/// Até 10 linhas sobre arquivos que sumiram ou mudaram de nome desde a última leitura.
fn texto_desde(achados: &[Achado]) -> String {
    if achados.is_empty() {
        return String::new();
    }
    let mut t = String::from("\nDesde a última leitura deste repositório:\n");
    for a in achados.iter().take(10) {
        t.push_str(&match a {
            Achado::Sumiu { arquivo } => format!("  {arquivo} sumiu\n"),
            Achado::MudouDeNome { de, para, .. } => format!("  {de} provavelmente virou {para}\n"),
        });
    }
    if achados.len() > 10 {
        t.push_str(&format!("  [e mais {}]\n", achados.len() - 10));
    }
    t
}

pub(crate) fn confianca(c: &impl serde::Serialize) -> String {
    serde_json::to_value(c)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

fn linha_de_aresta(a: &ArestaEvidencia, alvo: &str) -> String {
    format!(
        "    {}:{}  {}  ({})  {}\n",
        a.arquivo,
        a.linha,
        alvo,
        confianca(&a.confianca),
        a.trecho
    )
}

fn aresta_json(a: &ArestaEvidencia, alvo: &str) -> Value {
    json!({
        "arquivo": a.arquivo,
        "linha": a.linha,
        "simbolo": alvo,
        "confianca": a.confianca,
        "trecho": a.trecho,
    })
}

/// Nome de exibição: `Dono::nome` ou `nome`.
fn exibir(g: &GrafoCodigo, id: usize) -> String {
    let s = &g.simbolos[id];
    match &s.dono {
        Some(d) => format!("{d}::{}", s.nome),
        None => s.nome.clone(),
    }
}

pub struct Ligacoes {
    perfil: Perfil,
}

impl Default for Ligacoes {
    fn default() -> Self {
        Ligacoes {
            perfil: Perfil::novo(
                "codigo.ligacoes",
                "Quem chama um símbolo e o que ele chama, com arquivo, linha e trecho de cada \
                 ligação. Aceita 'nome' ou 'Dono::nome'. Confiança alta/média é ligação firme; \
                 baixa é possível (nome repetido em vários lugares). Com 'ate', responde o \
                 caminho de chamadas de 'simbolo' até ela.",
                json!({
                    "type": "object",
                    "properties": {
                        "caminho": {"type": "string", "description": "Pasta. Padrão: raiz do espaço."},
                        "simbolo": {"type": "string", "minLength": 1, "maxLength": 200},
                        "ate": {"type": "string", "minLength": 1, "maxLength": 200, "description": "Outra função: responde o caminho de chamadas de 'simbolo' até ela."},
                        "so_firmes": {"type": "boolean", "description": "Só ligações de confiança alta ou média. Padrão: false."}
                    },
                    "required": ["simbolo"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            ),
        }
    }
}

#[async_trait]
impl Ferramenta for Ligacoes {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let (_raiz, pasta) = pasta_arg(&a, ctx)?;
        let nome = a
            .get("simbolo")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| ErroFerramenta::ArgumentosInvalidos("falta 'simbolo'".into()))?
            .to_string();
        let so_firmes = a.get("so_firmes").and_then(Value::as_bool).unwrap_or(false);
        let ate = a
            .get("ate")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        let g = montar(&pasta).await?;
        let desde = desde_a_ultima_leitura(&pasta, &g).await;
        let achados: Vec<usize> = g.buscar(&nome).iter().map(|s| s.id).collect();
        if achados.is_empty() {
            return Ok(Saida::texto(format!(
                "Nenhum símbolo chamado {nome:?} no código lido ({} arquivos).{}",
                g.arquivos_lidos,
                texto_desde(&desde).trim_end()
            ))
            .com_dados(json!({"simbolos": [], "desde_a_ultima_leitura": desde})));
        }
        if let Some(ate) = &ate {
            let alvos: Vec<usize> = g.buscar(ate).iter().map(|s| s.id).collect();
            if alvos.is_empty() {
                return Ok(Saida::texto(format!(
                    "Nenhum símbolo chamado {ate:?} no código lido ({} arquivos).{}",
                    g.arquivos_lidos,
                    texto_desde(&desde).trim_end()
                ))
                .com_dados(json!({"simbolos": [], "desde_a_ultima_leitura": desde})));
            }
            return Ok(caminho_ate(&g, &achados, &alvos, so_firmes, &desde));
        }
        let firme = |x: &&ArestaEvidencia| !so_firmes || confianca(&x.confianca) != "baixa";
        let mut t = String::new();
        let mut dados = Vec::new();
        for id in achados.iter().take(10) {
            let s = &g.simbolos[*id];
            let chamadores: Vec<&ArestaEvidencia> =
                g.chamadores(*id).into_iter().filter(firme).collect();
            let chamados: Vec<&ArestaEvidencia> =
                g.chamados(*id).into_iter().filter(firme).collect();
            t.push_str(&format!(
                "{} ({}:{}-{})\n  chamado por {}:\n",
                exibir(&g, *id),
                s.arquivo,
                s.linha,
                s.linha_fim,
                chamadores.len()
            ));
            for x in chamadores.iter().take(MAX_POR_LADO) {
                t.push_str(&linha_de_aresta(x, &exibir(&g, x.de)));
            }
            t.push_str(&format!("  chama {}:\n", chamados.len()));
            for x in chamados.iter().take(MAX_POR_LADO) {
                let alvo = x
                    .para
                    .iter()
                    .map(|p| exibir(&g, *p))
                    .collect::<Vec<_>>()
                    .join(" | ");
                t.push_str(&linha_de_aresta(x, &alvo));
            }
            if chamadores.len() > MAX_POR_LADO || chamados.len() > MAX_POR_LADO {
                t.push_str(&format!("  [mostrando até {MAX_POR_LADO} por lado]\n"));
            }
            dados.push(json!({
                "simbolo": exibir(&g, *id),
                "arquivo": s.arquivo,
                "linha": s.linha,
                "chamadores": chamadores.iter().take(MAX_POR_LADO).map(|x| aresta_json(x, &exibir(&g, x.de))).collect::<Vec<_>>(),
                "chamados": chamados.iter().take(MAX_POR_LADO).map(|x| aresta_json(x, &x.para.iter().map(|p| exibir(&g, *p)).collect::<Vec<_>>().join(" | "))).collect::<Vec<_>>(),
            }));
        }
        if achados.len() > 10 {
            t.push_str(&format!(
                "[{} símbolos com esse nome; use 'Dono::nome' para escolher]\n",
                achados.len()
            ));
        }
        t.push_str(&texto_desde(&desde));
        Ok(Saida::texto(t.trim_end().to_string())
            .com_dados(json!({"simbolos": dados, "desde_a_ultima_leitura": desde})))
    }
}

/// O caminho de chamadas de um dos `de` até um dos `ate`, um passo por linha.
fn caminho_ate(
    g: &GrafoCodigo,
    de: &[usize],
    ate: &[usize],
    so_firmes: bool,
    desde: &[zylos_grafo_codigo::reversa::Achado],
) -> Saida {
    let passos = zylos_grafo_codigo::caminho::caminho(g, de, ate)
        .filter(|p| !so_firmes || p.iter().all(|x| confianca(&x.confianca) != "baixa"));
    let Some(passos) = passos else {
        return Saida::texto(format!(
            "Sem caminho de chamadas entre os dois no código lido. Função passada como valor \
             ou chamada por reflexão não aparece no mapa.\n{}",
            texto_desde(desde)
        ))
        .com_dados(json!({"caminho": [], "desde_a_ultima_leitura": desde}));
    };
    let mut t = String::new();
    let mut dados = Vec::new();
    for p in &passos {
        let (de, para) = (exibir(g, p.de), exibir(g, p.para));
        t.push_str(&format!(
            "{de} → {para}  {}:{} ({}) {}\n",
            p.arquivo,
            p.linha,
            confianca(&p.confianca),
            p.trecho
        ));
        dados.push(json!({
            "de": de, "para": para, "arquivo": p.arquivo, "linha": p.linha,
            "trecho": p.trecho, "confianca": p.confianca,
        }));
    }
    t.push_str(&texto_desde(desde));
    Saida::texto(t.trim_end()).com_dados(json!({"caminho": dados, "desde_a_ultima_leitura": desde}))
}

/// Ref git aceita em `desde`: sem traço no início e só caracteres de ref.
fn ref_valida(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 100
        && !s.starts_with('-')
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '/' | '~' | '^' | '-'))
}

fn texto_do_raio(r: &RaioImpacto) -> String {
    let mut t = String::new();
    if r.alvos.is_empty() {
        return "Nenhum símbolo do código bate com a mudança pedida.".into();
    }
    t.push_str(&format!("Mudou: {}\n", r.alvos.join(", ")));
    if r.sites.is_empty() {
        t.push_str("Ninguém mais no código usa esses símbolos.\n");
    }
    let mut ultima = 0;
    for s in &r.sites {
        if s.distancia != ultima {
            ultima = s.distancia;
            t.push_str(&format!(
                "{}:\n",
                if ultima == 1 {
                    "Chamadores diretos".to_string()
                } else {
                    format!("A {ultima} chamadas de distância")
                }
            ));
        }
        t.push_str(&format!(
            "  {}:{}  {}  ({})  {}\n",
            s.arquivo,
            s.linha,
            s.simbolo,
            confianca(&s.confianca),
            s.trecho
        ));
    }
    t.push_str(&format!("Arquivos afetados: {}\n", r.arquivos.len()));
    if r.truncado {
        t.push_str("[lista cortada no limite; aumente 'limite' ou baixe 'profundidade']\n");
    }
    t.trim_end().to_string()
}

pub struct Impacto {
    perfil: Perfil,
}

impl Default for Impacto {
    fn default() -> Self {
        Impacto {
            perfil: Perfil::novo(
                "codigo.impacto",
                "Raio de impacto de uma mudança: quem chama o que mudou, direta ou \
                 indiretamente, com arquivo e linha. Passe uma fonte: 'simbolos' (nomes), \
                 'diff' (texto de git diff) ou 'desde' (ref git, ex.: HEAD~1).",
                json!({
                    "type": "object",
                    "properties": {
                        "caminho": {"type": "string", "description": "Pasta. Padrão: raiz do espaço."},
                        "simbolos": {"type": "array", "items": {"type": "string", "maxLength": 200}, "maxItems": 50},
                        "diff": {"type": "string", "maxLength": 200000},
                        "desde": {"type": "string", "maxLength": 100},
                        "profundidade": {"type": "integer", "minimum": 1, "maximum": 5},
                        "limite": {"type": "integer", "minimum": 1, "maximum": 1000}
                    },
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            ),
        }
    }
}

#[async_trait]
impl Ferramenta for Impacto {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let (raiz, pasta) = pasta_arg(&a, ctx)?;
        let simbolos: Vec<String> = a
            .get("simbolos")
            .and_then(Value::as_array)
            .map(|v| {
                v.iter()
                    .filter_map(Value::as_str)
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        let diff = a
            .get("diff")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty());
        let desde = a
            .get("desde")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let fontes = usize::from(!simbolos.is_empty())
            + usize::from(diff.is_some())
            + usize::from(desde.is_some());
        if fontes != 1 {
            return Err(ErroFerramenta::ArgumentosInvalidos(
                "passe uma fonte só: 'simbolos', 'diff' ou 'desde'".into(),
            ));
        }
        let profundidade = a
            .get("profundidade")
            .and_then(Value::as_u64)
            .unwrap_or(3)
            .clamp(1, 5) as usize;
        let limite = a
            .get("limite")
            .and_then(Value::as_u64)
            .unwrap_or(200)
            .clamp(1, 1000) as usize;
        let texto_diff = match (diff, desde) {
            (Some(d), _) => Some(d.to_string()),
            (None, Some(r)) => {
                if !ref_valida(r) {
                    return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                        "{r:?} não é uma ref git"
                    )));
                }
                Some(diff_desde(&pasta, &raiz, r, ctx).await?)
            }
            _ => None,
        };
        let g = montar(&pasta).await?;
        let r = match &texto_diff {
            Some(d) => g.raio_por_linhas(&linhas_do_diff(d), profundidade, limite),
            None => g.raio_por_simbolos(&simbolos, profundidade, limite),
        };
        let dados = serde_json::to_value(&r).unwrap_or_else(|_| json!({}));
        Ok(Saida::texto(texto_do_raio(&r)).com_dados(dados))
    }
}

/// `git diff --relative -U0 <ref>`: caminhos relativos à pasta, como os do grafo.
async fn diff_desde(
    pasta: &Path,
    raiz: &Path,
    r: &str,
    ctx: &Contexto,
) -> Result<String, ErroFerramenta> {
    let saida = rodar(
        git(pasta, raiz, &["diff", "--relative", "-U0", r, "--"]),
        ctx,
        Duration::from_secs(60),
    )
    .await?;
    if saida.codigo != Some(0) {
        return Err(ErroFerramenta::falhou(format!(
            "git diff falhou: {}",
            saida.erro.trim()
        )));
    }
    Ok(saida.saida)
}

pub struct EmpacotarContexto {
    perfil: Perfil,
}

impl Default for EmpacotarContexto {
    fn default() -> Self {
        EmpacotarContexto {
            perfil: Perfil::novo(
                NOME_FERRAMENTA,
                "Pacote de contexto de código que cabe num orçamento de tokens: os símbolos mais \
                 relevantes para a pergunta, com corpo inteiro, só assinatura ou só referência \
                 quando não cabem; cada omissão traz um marcador para arquivos.ler.",
                json!({
                    "type": "object",
                    "properties": {
                        "caminho": {"type": "string", "description": "Pasta. Padrão: raiz do espaço."},
                        "pergunta": {"type": "string", "minLength": 1, "maxLength": 2000},
                        "orcamento_tokens": {"type": "integer", "minimum": 100, "maximum": 20000, "description": "Teto de tokens do pacote. Padrão: 4000."},
                        "arquivos_recentes": {"type": "array", "items": {"type": "string"}, "maxItems": 20, "description": "Arquivos mexidos há pouco (sobem no ranking)."}
                    },
                    "required": ["pergunta"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            ),
        }
    }
}

#[async_trait]
impl Ferramenta for EmpacotarContexto {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let (raiz, pasta) = pasta_arg(&a, ctx)?;
        let pergunta = a
            .get("pergunta")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| ErroFerramenta::ArgumentosInvalidos("falta 'pergunta'".into()))?
            .to_string();
        let orcamento = a
            .get("orcamento_tokens")
            .and_then(Value::as_u64)
            .unwrap_or(4000)
            .clamp(100, 20_000) as usize;
        let recentes: Vec<String> = a
            .get("arquivos_recentes")
            .and_then(Value::as_array)
            .map(|v| {
                v.iter()
                    .filter_map(Value::as_str)
                    .map(String::from)
                    .collect()
            })
            .unwrap_or_default();
        let mut mudancas = o_que_mudou(&pasta, &raiz, ctx).await;
        mudancas.extend(recentes.into_iter().map(|a| (a, 1.0)));
        let mudancas = Arc::new(mudancas);
        let lido = Arc::new(ler_codigo(&pasta).await?);
        let achado = busca_sentido::procurar(ctx, &pasta, &lido, &mudancas, &pergunta).await?;
        // O que vai antes do pacote: os arquivos escolhidos ou o aviso.
        let (cands, cabeca, arquivos, gasto) = match achado {
            busca_sentido::Achado::Sentido {
                candidatos,
                arquivos,
                gasto,
            } => {
                let cabeca = format!("Arquivos mais prováveis: {}\n\n", arquivos.join(", "));
                (Some(candidatos), cabeca, arquivos, Some(gasto))
            }
            busca_sentido::Achado::Nada(aviso) => {
                let cabeca = aviso.map(|a| format!("{a}\n\n")).unwrap_or_default();
                (None, cabeca, vec![], None)
            }
        };
        let orcamento_pacote = orcamento.saturating_sub(tokens(&cabeca));
        let pacote = tokio::task::spawn_blocking(move || {
            let cands: Vec<Candidato> = cands.unwrap_or_else(|| {
                let (g, textos) = &*lido;
                Relevancia::nova(g, textos, &mudancas, &[&pergunta])
                    .simbolos(&pergunta, &Pesos::default(), 80)
                    .into_iter()
                    .map(Candidato::from)
                    .collect()
            });
            let fonte = FonteDisco { raiz: pasta };
            (!cands.is_empty()).then(|| empacotar(&cands, &fonte, orcamento_pacote))
        })
        .await
        .map_err(|e| ErroFerramenta::falhou(format!("empacotamento parou: {e}")))?;
        let Some(pacote) = pacote else {
            let mut dados = json!({"itens": []});
            if let Some(g) = gasto {
                g.nos_dados(&mut dados);
            }
            return Ok(Saida::texto("Nenhum símbolo relevante no código lido.").com_dados(dados));
        };
        let itens: Vec<Value> = pacote
            .itens
            .iter()
            .map(|i| {
                json!({
                    "nome": i.nome,
                    "arquivo": i.arquivo,
                    "linha": i.linha,
                    "linha_fim": i.linha_fim,
                    "nivel": i.nivel,
                    "tokens": i.tokens,
                })
            })
            .collect();
        let texto = cabeca + &pacote.texto;
        let mut dados = json!({
            "tokens": tokens(&texto),
            "orcamento": orcamento,
            "omitidos": pacote.omitidos,
            "itens": itens,
        });
        if let Some(g) = gasto {
            dados["arquivos"] = json!(arquivos);
            g.nos_dados(&mut dados);
        }
        Ok(Saida::texto(texto).com_dados(dados))
    }
}

/// F39.74: quanto cada arquivo mudou nos últimos 60 dias, de 0 a 1; o que ainda não foi para um
/// commit vale 1. Sem git, vazio: a busca segue sem esse sinal.
async fn o_que_mudou(pasta: &Path, raiz: &Path, ctx: &Contexto) -> HashMap<String, f64> {
    let log = [
        "log",
        "--since=60.days",
        "--max-count=2000",
        "--no-merges",
        "--relative",
        "--name-only",
        "--format=@%ct",
    ];
    let log = git_ok(pasta, raiz, &log, ctx).await.unwrap_or_default();
    let mut mudou = mudancas_do_log(&log, chrono::Utc::now().timestamp());
    let abertos = ["diff", "--relative", "--name-only", "HEAD"];
    let abertos = git_ok(pasta, raiz, &abertos, ctx).await.unwrap_or_default();
    mudou.extend(abertos.lines().map(|a| (a.to_string(), 1.0)));
    mudou
}

/// `codigo.ligacoes`, `codigo.impacto`, `codigo.empacotar_contexto`, `codigo.simbolo`,
/// `codigo.resumir` e `codigo.explicar`.
pub fn ferramentas() -> Vec<Arc<dyn Ferramenta>> {
    vec![
        Arc::new(Ligacoes::default()),
        Arc::new(Impacto::default()),
        Arc::new(EmpacotarContexto::default()),
        Arc::new(crate::grafo_simbolo::Simbolo::default()),
        Arc::new(busca_sentido::Resumir::default()),
        Arc::new(crate::explicar::Explicar::default()),
    ]
}

#[cfg(test)]
mod testes {
    use super::*;

    fn ctx(d: &Path) -> Contexto {
        Contexto {
            id_execucao: "t".into(),
            pasta_trabalho: Some(d.to_path_buf()),
            ..Default::default()
        }
    }

    fn repo() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("src")).unwrap();
        std::fs::write(
            d.path().join("src/lib.rs"),
            "pub fn base() -> u32 {\n    1\n}\n\npub fn meio() -> u32 {\n    base() + 1\n}\n\npub fn topo() -> u32 {\n    meio() * 2\n}\n",
        )
        .unwrap();
        d
    }

    #[tokio::test]
    async fn empacotar_contexto_cabe_no_orcamento() {
        let d = repo();
        let s = EmpacotarContexto::default()
            .executar(
                json!({"pergunta": "meio", "orcamento_tokens": 200}),
                &ctx(d.path()),
            )
            .await
            .unwrap();
        let dados = s.dados.clone().unwrap();
        assert!(dados["tokens"].as_u64().unwrap() <= 200, "{dados}");
        assert_eq!(dados["itens"][0]["nome"], "meio", "{dados}");
        let texto = match &s.partes[0] {
            zylos_pensar::conversa::Parte::Texto { texto } => texto.clone(),
            _ => String::new(),
        };
        assert!(texto.contains("src/lib.rs"), "{texto}");
    }

    #[tokio::test]
    async fn ligacoes_mostra_chamadores_e_chamados() {
        let d = repo();
        let s = Ligacoes::default()
            .executar(json!({"simbolo": "meio"}), &ctx(d.path()))
            .await
            .unwrap();
        let dados = s.dados.unwrap();
        let x = &dados["simbolos"][0];
        assert_eq!(x["chamadores"][0]["simbolo"], "topo", "{dados}");
        assert_eq!(x["chamados"][0]["simbolo"], "base", "{dados}");
        assert_eq!(x["chamados"][0]["linha"], 6);
    }

    #[tokio::test]
    async fn ligacoes_com_ate_mostra_o_caminho() {
        let d = repo();
        let s = Ligacoes::default()
            .executar(json!({"simbolo": "topo", "ate": "base"}), &ctx(d.path()))
            .await
            .unwrap();
        let dados = s.dados.unwrap();
        let c = dados["caminho"].as_array().unwrap();
        let passo = |i: usize| (c[i]["de"].as_str().unwrap(), c[i]["para"].as_str().unwrap());
        assert_eq!(c.len(), 2, "{dados}");
        assert_eq!((passo(0), passo(1)), (("topo", "meio"), ("meio", "base")));
    }

    #[tokio::test]
    async fn ligacoes_de_simbolo_que_nao_existe_nao_inventa() {
        let d = repo();
        let s = Ligacoes::default()
            .executar(json!({"simbolo": "fantasma"}), &ctx(d.path()))
            .await
            .unwrap();
        assert_eq!(s.dados.unwrap()["simbolos"], json!([]));
    }

    #[tokio::test]
    async fn impacto_por_simbolo_e_por_diff() {
        let d = repo();
        let s = Impacto::default()
            .executar(json!({"simbolos": ["base"]}), &ctx(d.path()))
            .await
            .unwrap();
        let dados = s.dados.unwrap();
        let sites: Vec<(String, u64)> = dados["sites"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| {
                (
                    x["simbolo"].as_str().unwrap().to_string(),
                    x["distancia"].as_u64().unwrap(),
                )
            })
            .collect();
        assert!(sites.contains(&("meio".into(), 1)), "{dados}");
        assert!(sites.contains(&("topo".into(), 2)), "{dados}");

        let diff = "diff --git a/src/lib.rs b/src/lib.rs\n--- a/src/lib.rs\n+++ b/src/lib.rs\n@@ -2 +2 @@\n-    1\n+    2\n";
        let s = Impacto::default()
            .executar(json!({"diff": diff, "profundidade": 1}), &ctx(d.path()))
            .await
            .unwrap();
        let dados = s.dados.unwrap();
        assert_eq!(dados["alvos"][0], "base", "{dados}");
        assert_eq!(dados["sites"].as_array().unwrap().len(), 1, "{dados}");
    }

    #[tokio::test]
    async fn impacto_exige_uma_fonte_e_ref_segura() {
        let d = repo();
        let e = Impacto::default()
            .executar(json!({}), &ctx(d.path()))
            .await
            .unwrap_err();
        assert!(matches!(e, ErroFerramenta::ArgumentosInvalidos(_)));
        let e = Impacto::default()
            .executar(json!({"desde": "--output=/tmp/x"}), &ctx(d.path()))
            .await
            .unwrap_err();
        assert!(matches!(e, ErroFerramenta::ArgumentosInvalidos(_)));
    }

    #[test]
    fn texto_desde_a_ultima_leitura() {
        assert_eq!(texto_desde(&[]), "");
        let t = texto_desde(&[
            Achado::Sumiu {
                arquivo: "src/a.rs".into(),
            },
            Achado::MudouDeNome {
                de: "src/b.rs".into(),
                para: "src/c.rs".into(),
                semelhanca: 0.9,
            },
        ]);
        assert!(
            t.contains("src/a.rs sumiu") && t.contains("src/b.rs provavelmente virou src/c.rs"),
            "{t}"
        );
    }
}
