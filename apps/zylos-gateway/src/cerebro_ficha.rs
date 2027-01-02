//! A ficha do processo e do cliente (F89.10), montada na hora do que o zylos já leu. Só dono ou
//! admin, como o painel do dia; nenhum bot tem ferramenta para isto, porque a ficha tem nomes.
//!
//! - `GET /api/v1/cerebro/processos`: os processos conhecidos e a página de cada um.
//! - `GET /api/v1/cerebro/ficha?pagina=|processo=|cliente=`: as fichas e as conversas em que o
//!   número ou o nome aparece.
//! - `GET /api/v1/cerebro/ficha/mapa?processo=`: peças, pessoas e fatos ligados, cada um com a
//!   página de onde saiu (F92.6). Nada passa por modelo.
//! - `GET /api/v1/cerebro/ficha/peca?processo=&grau=&id=&original=`: o texto da peça ou, com
//!   `original=true`, o arquivo que veio do tribunal.

#![allow(
    clippy::result_large_err,
    reason = "o Err já é a resposta HTTP pronta, devolvida uma vez"
)]

use std::collections::BTreeMap;
use std::path::PathBuf;

use axum::extract::{Query, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use zylos_cerebro::cabecalho::Tipo;
use zylos_cerebro::cofre::{dobrar, Cerebro, Pagina};
use zylos_cerebro::Erro;
use zylos_juridico_ferramentas::dia::Dia;
use zylos_juridico_ferramentas::ficha::{numeros_em, Fichas};
use zylos_juridico_ferramentas::pje::{self, estado::conferir_numero};

use crate::busca_conversas::{Achado, BuscaConversas};
use crate::caderno_api::{falhou, invalido, no_cerebro, preenchido};
use crate::execucoes_api::{
    lista_de_pastas, pastas_fixas_dos_bots, problema_simples, ExecucoesState,
};
use crate::identidade::Identidade;
use crate::painel_dia_api::{config_em_uso, Ambiente, Base};
use crate::threads_api::ThreadsStore;

/// Fichas inteiras numa resposta; os outros processos do cliente vão só com o número.
const MAX_FICHAS: usize = 20;
const CONVERSAS: usize = 10;

#[derive(Clone)]
pub struct Fichario {
    pub execucoes: ExecucoesState,
    pub threads: ThreadsStore,
    pub busca: BuscaConversas,
    /// A pasta de dados do zylos, onde ficam o PJe lido e o painel do dia.
    pub casa: PathBuf,
    pub ambiente: Ambiente,
}

/// Router da ficha (montado dentro de `/api/v1`).
pub fn rotas(f: Fichario) -> Router {
    Router::new()
        .route("/cerebro/processos", get(get_processos))
        .route("/cerebro/ficha", get(get_ficha))
        .route("/cerebro/ficha/mapa", get(get_mapa))
        .route("/cerebro/ficha/peca", get(get_peca))
        .with_state(f)
}

fn so_dono_ou_admin(quem: &Identidade) -> Result<(), Response> {
    if quem.papel_amplo() {
        return Ok(());
    }
    Err(problema_simples(
        StatusCode::FORBIDDEN,
        "sem-permissao",
        "Sem permissão",
        "só o dono ou o admin vê a ficha dos processos".into(),
    ))
}

/// Roda `f` com os dados jurídicos do tenant, fora das threads do servidor.
async fn no_juridico<T: Send + 'static>(
    st: &Fichario,
    quem: &Identidade,
    f: impl FnOnce(&Fichas) -> anyhow::Result<T> + Send + 'static,
) -> Result<T, Response> {
    let base = Base {
        casa: st.casa.clone(),
        ambiente: st.ambiente.clone(),
    };
    let espacos = st.execucoes.espacos_do_tenant(&quem.tenant);
    let pasta_bots = st.execucoes.cfg.pasta_bots.clone();
    let quem = quem.clone();
    tokio::task::spawn_blocking(move || {
        let aprovadas = lista_de_pastas((base.ambiente)("ZYLOS_PASTAS_APROVADAS"));
        let fixas = pastas_fixas_dos_bots(&pasta_bots, &quem.tenant, &aprovadas);
        let config = config_em_uso(&Dia::novo(&base.casa, &quem.tenant), &quem, &base)?;
        let agora = chrono::Local::now().fixed_offset();
        let config = config.as_ref().map(|c| &c.0);
        f(&Fichas::novo(
            &base.casa,
            &quem.tenant,
            agora,
            config,
            &espacos,
            &fixas,
        )?)
    })
    .await
    .map_err(|e| falhou(&e.to_string()))?
    .map_err(|e| falhou(&format!("{e:#}")))
}

fn numeros_do_nome(p: &Pagina) -> Vec<String> {
    let nomes = format!("{} {}", p.titulo, p.apelidos.join(" "));
    numeros_em(&nomes).iter().map(|n| n.formatado()).collect()
}

/// A página de cada processo: a que tem o número no título ou num apelido.
fn paginas_dos_processos(paginas: &[Pagina]) -> BTreeMap<String, Value> {
    let mut v = BTreeMap::new();
    for p in paginas {
        for n in numeros_do_nome(p) {
            v.entry(n)
                .or_insert_with(|| json!({"id": p.id, "titulo": p.titulo, "cliente": p.cliente}));
        }
    }
    v
}

/// As páginas do caderno inteiro: `listar` sem cliente só traz as gerais.
pub(crate) fn todas(c: &Cerebro) -> Result<Vec<Pagina>, Erro> {
    let mut paginas = c.listar(None)?;
    for cliente in c.clientes()? {
        let dele = c.listar(Some(&cliente))?;
        paginas.extend(dele.into_iter().filter(|p| p.cliente.is_some()));
    }
    Ok(paginas)
}

async fn get_processos(State(st): State<Fichario>, quem: Identidade) -> Result<Response, Response> {
    so_dono_ou_admin(&quem)?;
    let paginas = no_cerebro(&st.execucoes.areas.cadernos, &quem, todas).await?;
    let conhecidos = no_juridico(&st, &quem, Fichas::conhecidos).await?;
    let paginas = paginas_dos_processos(&paginas);
    let processos: Vec<Value> = conhecidos
        .iter()
        .map(|c| {
            let mut v = json!(c);
            v["pagina"] = paginas.get(&c.processo).cloned().unwrap_or_default();
            v
        })
        .collect();
    Ok(Json(json!({ "processos": processos })).into_response())
}

#[derive(Deserialize)]
struct Pedido {
    pagina: Option<String>,
    processo: Option<String>,
    cliente: Option<String>,
}

/// De quem é a ficha pedida.
struct Alvo {
    cliente: Option<String>,
    /// Como o cliente aparece nas peças: o nome e os apelidos.
    nomes: Vec<String>,
    processos: Vec<String>,
    paginas: BTreeMap<String, Value>,
}

fn alvo(c: &Cerebro, p: Pedido) -> Result<Alvo, Erro> {
    let paginas = todas(c)?;
    let mut a = Alvo {
        cliente: preenchido(p.cliente),
        nomes: Vec::new(),
        processos: numeros_em(p.processo.as_deref().unwrap_or_default())
            .iter()
            .map(|n| n.formatado())
            .collect(),
        paginas: paginas_dos_processos(&paginas),
    };
    if let Some(id) = preenchido(p.pagina) {
        let pagina = c.ler(&id)?;
        if pagina.tipo == Tipo::Cliente {
            a.cliente = Some(pagina.cliente.clone().unwrap_or(pagina.titulo.clone()));
            a.nomes.push(pagina.titulo.clone());
            a.nomes.extend(pagina.apelidos.clone());
        }
        a.processos.extend(numeros_do_nome(&pagina));
        if a.processos.is_empty() && pagina.tipo == Tipo::Processo {
            // O primeiro número do texto; os outros costumam ser de processos relacionados.
            let primeiro = numeros_em(&pagina.corpo);
            a.processos.extend(primeiro.first().map(|n| n.formatado()));
        }
    }
    if let Some(cliente) = &a.cliente {
        a.nomes.push(cliente.clone());
        let dele = |p: &&Pagina| p.cliente.as_ref() == Some(cliente);
        for p in paginas.iter().filter(dele) {
            if p.tipo == Tipo::Cliente {
                a.nomes.push(p.titulo.clone());
                a.nomes.extend(p.apelidos.clone());
            }
            a.processos.extend(numeros_do_nome(p));
        }
    }
    sem_repetir(&mut a.nomes);
    sem_repetir(&mut a.processos);
    Ok(a)
}

fn sem_repetir(v: &mut Vec<String>) {
    let mut vistos = std::collections::HashSet::new();
    v.retain(|x| vistos.insert(dobrar(x)));
}

async fn get_ficha(
    State(st): State<Fichario>,
    quem: Identidade,
    Query(p): Query<Pedido>,
) -> Result<Response, Response> {
    so_dono_ou_admin(&quem)?;
    let a = no_cerebro(&st.execucoes.areas.cadernos, &quem, move |c| alvo(c, p)).await?;
    if a.processos.is_empty() && a.cliente.is_none() {
        return Ok(
            Json(json!({"cliente": null, "fichas": [], "outros": [], "conversas": []}))
                .into_response(),
        );
    }
    let Alvo {
        cliente,
        nomes,
        mut processos,
        paginas,
    } = a;
    let da_pessoa = processos.len();
    let das_partes = nomes.clone();
    let (fichas, outros) = no_juridico(&st, &quem, move |f| {
        if !das_partes.is_empty() {
            let nomes: Vec<String> = das_partes.iter().map(|n| dobrar(n)).collect();
            for c in f.conhecidos()? {
                let e_parte = c.partes.iter().any(|p| nomes.contains(&dobrar(p)));
                if e_parte && !processos.contains(&c.processo) {
                    processos.push(c.processo);
                }
            }
        }
        let outros = processos.split_off(processos.len().min(MAX_FICHAS));
        let mut fichas = Vec::new();
        for (i, n) in processos.iter().enumerate() {
            let mut v = json!(f.do_processo(&conferir_numero(n)?)?);
            // Achado só pelo nome da parte: pode ser um homônimo.
            v["pelo_nome"] = (i >= da_pessoa).into();
            v["pagina"] = paginas.get(n).cloned().unwrap_or_default();
            fichas.push(v);
        }
        Ok((fichas, outros))
    })
    .await?;

    let mut frases = nomes;
    for f in &fichas {
        if let Some(n) = f["processo"].as_str().filter(|_| f["pelo_nome"] == false) {
            frases.push(n.to_string());
            frases.push(n.chars().filter(char::is_ascii_digit).collect());
        }
    }
    let conversas = conversas(&st, &quem, frases).await?;
    Ok(Json(json!({
        "cliente": cliente,
        "fichas": fichas,
        "outros": outros,
        "conversas": conversas,
    }))
    .into_response())
}

/// As conversas em que uma das `frases` aparece, da mais nova para a mais antiga, cada uma com a
/// mensagem que melhor casa.
async fn conversas(
    st: &Fichario,
    quem: &Identidade,
    frases: Vec<String>,
) -> Result<Vec<Achado>, Response> {
    let loja = st.execucoes.areas.empresas.do_tenant(&quem.tenant);
    let (threads, busca, quem) = (st.threads.clone(), st.busca.clone(), quem.clone());
    let achados = tokio::task::spawn_blocking(move || {
        let frases: Vec<&str> = frases.iter().map(String::as_str).collect();
        busca.buscar_frases(&loja, &threads, &quem, &frases, CONVERSAS * 10)
    })
    .await
    .map_err(|e| falhou(&e.to_string()))?
    .map_err(|e| falhou(&e.to_string()))?;
    let mut uma_de_cada: Vec<Achado> = Vec::new();
    for a in achados {
        let mesma =
            |b: &Achado| (&b.projeto, b.conversa, &b.thread) == (&a.projeto, a.conversa, &a.thread);
        if !uma_de_cada.iter().any(mesma) {
            uma_de_cada.push(a);
        }
    }
    uma_de_cada.truncate(CONVERSAS);
    uma_de_cada.sort_by(|a, b| b.em.cmp(&a.em));
    Ok(uma_de_cada)
}

#[derive(Deserialize)]
struct DoMapa {
    processo: String,
}

async fn get_mapa(
    State(st): State<Fichario>,
    quem: Identidade,
    Query(p): Query<DoMapa>,
) -> Result<Response, Response> {
    so_dono_ou_admin(&quem)?;
    let numero = conferir_numero(&p.processo).map_err(|e| invalido(e.to_string()))?;
    let Some((mapa, casos_com_erro)) = no_juridico(&st, &quem, move |f| f.mapa(&numero)).await?
    else {
        return Err(problema_simples(
            StatusCode::NOT_FOUND,
            "autos-nao-guardados",
            "Autos não guardados",
            "os autos deste processo não estão guardados no zylos".into(),
        ));
    };
    let mut v = json!(mapa);
    v["casos_com_erro"] = casos_com_erro.into();
    Ok(Json(v).into_response())
}

#[derive(Deserialize)]
struct DaPeca {
    processo: String,
    grau: u8,
    id: String,
    #[serde(default)]
    original: bool,
}

async fn get_peca(
    State(st): State<Fichario>,
    quem: Identidade,
    Query(p): Query<DaPeca>,
) -> Result<Response, Response> {
    so_dono_ou_admin(&quem)?;
    let numero = conferir_numero(&p.processo).map_err(|e| invalido(e.to_string()))?;
    let (casa, tenant) = (st.casa.clone(), quem.tenant.clone());
    let achada = tokio::task::spawn_blocking(move || {
        let Some(peca) = pje::peca(&casa, &tenant, &numero, p.grau, &p.id)? else {
            return Ok(None);
        };
        let bytes = p
            .original
            .then(|| std::fs::read(&peca.arquivo))
            .transpose()?;
        anyhow::Ok(Some((peca, bytes)))
    })
    .await
    .map_err(|e| falhou(&e.to_string()))?
    .map_err(|e| falhou(&format!("{e:#}")))?;
    let Some((peca, bytes)) = achada else {
        return Err(problema_simples(
            StatusCode::NOT_FOUND,
            "peca-nao-guardada",
            "Peça não guardada",
            "esta peça não está guardada no zylos".into(),
        ));
    };
    let Some(bytes) = bytes else {
        return Ok(Json(json!({
            "descricao": peca.descricao,
            "data": peca.data,
            "paginado": peca.paginado,
            "paginas": peca.paginas,
        }))
        .into_response());
    };
    let nome = peca.arquivo.file_name().unwrap_or_default();
    // Sempre baixado, nunca aberto na página: a peça é um arquivo de fora.
    let cabecalhos = [
        (header::CONTENT_TYPE, "application/octet-stream".to_string()),
        (
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{}\"", nome.to_string_lossy()),
        ),
        (header::CACHE_CONTROL, "no-store".to_string()),
    ];
    Ok((cabecalhos, bytes).into_response())
}
