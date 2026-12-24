//! Busca em todas as conversas (79.9): os chats dos projetos e as threads avulsas.
//!
//! `GET /api/v1/conversas/buscar?q=...&limite=20` acha uma frase antiga, sem diferença de
//! acento, com o projeto, a data e o caminho até a mensagem. O índice (SQLite FTS5) é derivado:
//! a cada busca, só as fontes que mudaram são lidas de novo.
//!
//! Só entram na consulta as fontes que quem pede pode ver: os projetos do tenant e as threads
//! dele (ou todas, com papel amplo). A busca é da pessoa; não há ferramenta de bot para ela,
//! então a barreira entre projetos (35.6) continua valendo para os bots.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use rusqlite::{params, Connection, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};
use zylos_empresa::projeto::Autor;
use zylos_empresa::Loja;

use crate::execucoes_api::ExecucoesState;
use crate::identidade::Identidade;
use crate::threads_api::{ThreadsError, ThreadsStore};

const MIGRACOES: &[&str] = &[include_str!("../migracoes/busca_conversas/001_inicial.sql")];

enum Origem {
    Projeto(String),
    Thread(String),
}

/// Uma conversa que a busca cobre.
struct Fonte {
    /// `projeto:<tenant>/<nome>` ou `thread:<tenant>/<id>`.
    chave: String,
    titulo: String,
    origem: Origem,
    /// Muda quando a conversa muda.
    marca: String,
}

struct Linha {
    texto: String,
    tarefa: Option<u64>,
    msg: String,
    papel: &'static str,
    em: String,
}

/// Uma mensagem achada e o caminho até ela.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Achado {
    pub projeto: Option<String>,
    pub titulo: String,
    /// Conversa do projeto; `None` é o chat principal dele.
    pub conversa: Option<u64>,
    pub thread: Option<String>,
    pub mensagem: String,
    /// `pessoa`, `bot` ou `sistema`.
    pub papel: String,
    pub em: String,
    pub trecho: String,
}

#[derive(Debug)]
pub enum ErroBusca {
    Indice(rusqlite::Error),
    Threads(ThreadsError),
    Tarefa(tokio::task::JoinError),
}

impl std::fmt::Display for ErroBusca {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Indice(e) => write!(f, "índice das conversas: {e}"),
            Self::Threads(e) => write!(f, "threads: {e:?}"),
            Self::Tarefa(e) => write!(f, "a busca parou: {e}"),
        }
    }
}

impl std::error::Error for ErroBusca {}

impl From<rusqlite::Error> for ErroBusca {
    fn from(e: rusqlite::Error) -> Self {
        Self::Indice(e)
    }
}

impl From<tokio::task::JoinError> for ErroBusca {
    fn from(e: tokio::task::JoinError) -> Self {
        Self::Tarefa(e)
    }
}

impl From<ThreadsError> for ErroBusca {
    fn from(e: ThreadsError) -> Self {
        Self::Threads(e)
    }
}

/// O índice das conversas.
#[derive(Clone)]
pub struct BuscaConversas {
    conn: Arc<Mutex<Connection>>,
}

impl BuscaConversas {
    pub fn open(caminho: &str) -> Result<Self, ErroBusca> {
        let conn = Connection::open(caminho)?;
        zylos_migracoes::aplicar_nomeado(&conn, "busca_conversas", MIGRACOES)?;
        conn.execute_batch("CREATE TEMP TABLE visiveis (chave TEXT PRIMARY KEY)")?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    /// Abre o arquivo de `ZYLOS_BUSCA_CONVERSAS_DB` (padrão `<pasta de dados>/busca_conversas.db`).
    pub fn from_env() -> Result<Self, ErroBusca> {
        Self::open(&crate::dados::caminho_ou(
            "ZYLOS_BUSCA_CONVERSAS_DB",
            "busca_conversas.db",
        ))
    }

    /// As mensagens que têm todas as palavras de `q`, das conversas que `quem` pode ver.
    /// `loja` é a do tenant de `quem`.
    pub fn buscar(
        &self,
        loja: &Loja,
        threads: &ThreadsStore,
        quem: &Identidade,
        q: &str,
        limite: usize,
    ) -> Result<Vec<Achado>, ErroBusca> {
        let Some(consulta) = expressao(q) else {
            return Ok(Vec::new());
        };
        let fontes = fontes_visiveis(loja, threads, quem)?;
        let mut conn = self.conn.lock().unwrap_or_else(|p| p.into_inner());
        let tx = conn.transaction()?;
        esquecer_apagadas(&tx, loja, threads, quem)?;
        tx.execute("DELETE FROM visiveis", [])?;
        for f in &fontes {
            tx.execute("INSERT INTO visiveis (chave) VALUES (?1)", [&f.chave])?;
            atualizar(&tx, f, loja, threads, quem)?;
        }
        let achados = consultar(&tx, &fontes, &consulta, limite)?;
        tx.commit()?;
        Ok(achados)
    }
}

fn chave_do_projeto(tenant: &str, nome: &str) -> String {
    format!("projeto:{tenant}/{nome}")
}

fn chave_da_thread(tenant: &str, id: &str) -> String {
    format!("thread:{tenant}/{id}")
}

fn fontes_visiveis(
    loja: &Loja,
    threads: &ThreadsStore,
    quem: &Identidade,
) -> Result<Vec<Fonte>, ErroBusca> {
    let mut fontes: Vec<Fonte> = loja
        .listar()
        .into_iter()
        .filter_map(|e| {
            Some(Fonte {
                chave: chave_do_projeto(&quem.tenant, &e.nome),
                marca: loja.marca_do_chat(&e.nome)?,
                titulo: e.nome.clone(),
                origem: Origem::Projeto(e.nome),
            })
        })
        .collect();
    fontes.extend(threads.proprias(quem)?.into_iter().map(|t| Fonte {
        chave: chave_da_thread(&quem.tenant, &t.id),
        marca: format!(
            "{}:{}",
            t.message_count,
            t.last_message_at.unwrap_or_default()
        ),
        titulo: t.name,
        origem: Origem::Thread(t.id),
    }));
    Ok(fontes)
}

/// Tira do índice os projetos e as threads deste tenant que não existem mais.
fn esquecer_apagadas(
    tx: &Transaction,
    loja: &Loja,
    threads: &ThreadsStore,
    quem: &Identidade,
) -> Result<(), ErroBusca> {
    let mut existem: Vec<String> = loja
        .listar()
        .iter()
        .map(|e| chave_do_projeto(&quem.tenant, &e.nome))
        .collect();
    existem.extend(
        threads
            .list(quem)?
            .iter()
            .map(|t| chave_da_thread(&quem.tenant, &t.id)),
    );
    let do_tenant = [
        chave_do_projeto(&quem.tenant, ""),
        chave_da_thread(&quem.tenant, ""),
    ];
    let guardadas: Vec<String> = tx
        .prepare("SELECT chave FROM fontes")?
        .query_map([], |r| r.get(0))?
        .collect::<Result<_, _>>()?;
    for chave in guardadas {
        if do_tenant.iter().any(|p| chave.starts_with(p.as_str())) && !existem.contains(&chave) {
            tx.execute("DELETE FROM mensagens WHERE fonte = ?1", [&chave])?;
            tx.execute("DELETE FROM fontes WHERE chave = ?1", [&chave])?;
        }
    }
    Ok(())
}

/// Indexa a fonte de novo, se ela mudou desde a última busca.
fn atualizar(
    tx: &Transaction,
    f: &Fonte,
    loja: &Loja,
    threads: &ThreadsStore,
    quem: &Identidade,
) -> Result<(), ErroBusca> {
    let guardada: Option<String> = tx
        .query_row(
            "SELECT marca FROM fontes WHERE chave = ?1",
            [&f.chave],
            |r| r.get(0),
        )
        .optional()?;
    if guardada.as_ref() == Some(&f.marca) {
        return Ok(());
    }
    let linhas = match &f.origem {
        Origem::Projeto(nome) => do_projeto(loja, nome),
        Origem::Thread(id) => da_thread(threads, quem, id)?,
    };
    tx.execute("DELETE FROM mensagens WHERE fonte = ?1", [&f.chave])?;
    let mut inserir = tx.prepare_cached(
        "INSERT INTO mensagens (texto, fonte, tarefa, msg, papel, em)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
    )?;
    for l in linhas.iter().filter(|l| !l.texto.trim().is_empty()) {
        inserir.execute(params![
            l.texto,
            f.chave,
            l.tarefa.map(|t| t as i64),
            l.msg,
            l.papel,
            l.em
        ])?;
    }
    tx.execute(
        "INSERT OR REPLACE INTO fontes (chave, marca) VALUES (?1, ?2)",
        params![f.chave, f.marca],
    )?;
    Ok(())
}

fn do_projeto(loja: &Loja, nome: &str) -> Vec<Linha> {
    loja.chat(nome, None)
        .into_iter()
        .map(|m| Linha {
            texto: m.texto,
            tarefa: m.tarefa,
            msg: m.id.to_string(),
            papel: match m.autor {
                Autor::Pessoa { .. } | Autor::Fora { .. } => "pessoa",
                Autor::Coordenador | Autor::Conversa { .. } => "bot",
                Autor::Sistema => "sistema",
            },
            em: m.em,
        })
        .collect()
}

fn da_thread(
    threads: &ThreadsStore,
    quem: &Identidade,
    id: &str,
) -> Result<Vec<Linha>, ThreadsError> {
    let linhas = threads.messages(quem, id)?.into_iter().map(|m| Linha {
        texto: m.content,
        tarefa: None,
        msg: m.id,
        papel: match m.role.as_str() {
            "user" => "pessoa",
            "assistant" => "bot",
            _ => "sistema",
        },
        em: m.created_at,
    });
    Ok(linhas.collect())
}

fn consultar(
    tx: &Transaction,
    fontes: &[Fonte],
    consulta: &str,
    limite: usize,
) -> rusqlite::Result<Vec<Achado>> {
    let por_chave: HashMap<&str, &Fonte> = fontes.iter().map(|f| (f.chave.as_str(), f)).collect();
    let mut st = tx.prepare_cached(
        "SELECT fonte, tarefa, msg, papel, em, snippet(mensagens, 0, '', '', '…', 24)
         FROM mensagens
         WHERE mensagens MATCH ?1 AND fonte IN (SELECT chave FROM visiveis)
         ORDER BY bm25(mensagens), em DESC
         LIMIT ?2",
    )?;
    let mut linhas = st.query(params![consulta, limite as i64])?;
    let mut achados = Vec::new();
    while let Some(r) = linhas.next()? {
        let chave: String = r.get(0)?;
        let Some(f) = por_chave.get(chave.as_str()) else {
            continue;
        };
        let (projeto, thread) = match &f.origem {
            Origem::Projeto(nome) => (Some(nome.clone()), None),
            Origem::Thread(id) => (None, Some(id.clone())),
        };
        achados.push(Achado {
            projeto,
            titulo: f.titulo.clone(),
            conversa: r.get::<_, Option<i64>>(1)?.map(|t| t as u64),
            thread,
            mensagem: r.get(2)?,
            papel: r.get(3)?,
            em: r.get(4)?,
            trecho: r.get(5)?,
        });
    }
    Ok(achados)
}

/// As palavras entre aspas (nada na consulta é operador do FTS5), a última como começo de
/// palavra. `None` quando não há letra nem número para procurar.
fn expressao(q: &str) -> Option<String> {
    let palavras: Vec<String> = q
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .map(|p| format!("\"{p}\""))
        .collect();
    (!palavras.is_empty()).then(|| format!("{}*", palavras.join(" ")))
}

#[derive(Clone)]
struct Estado {
    execucoes: ExecucoesState,
    threads: ThreadsStore,
    busca: BuscaConversas,
}

#[derive(Deserialize)]
struct Pedido {
    #[serde(default)]
    q: String,
    limite: Option<usize>,
}

async fn get_buscar(
    State(st): State<Estado>,
    quem: Identidade,
    Query(p): Query<Pedido>,
) -> Response {
    let limite = p.limite.unwrap_or(20).clamp(1, 50);
    let loja = st.execucoes.areas.empresas.do_tenant(&quem.tenant);
    let achados = tokio::task::spawn_blocking(move || {
        st.busca.buscar(&loja, &st.threads, &quem, &p.q, limite)
    })
    .await
    .unwrap_or_else(|e| Err(e.into()));
    match achados {
        Ok(achados) => Json(serde_json::json!({ "achados": achados })).into_response(),
        Err(e) => {
            tracing::error!("{e}");
            let corpo = serde_json::json!({"error": "não consegui buscar nas conversas"});
            (StatusCode::INTERNAL_SERVER_ERROR, Json(corpo)).into_response()
        }
    }
}

/// Router de `/conversas/buscar` (montado dentro de `/api/v1`).
pub fn router(execucoes: ExecucoesState, threads: ThreadsStore, busca: BuscaConversas) -> Router {
    Router::new()
        .route("/conversas/buscar", get(get_buscar))
        .with_state(Estado {
            execucoes,
            threads,
            busca,
        })
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::identidade::Papel;

    struct Cena {
        _dir: tempfile::TempDir,
        loja: Loja,
        threads: ThreadsStore,
        busca: BuscaConversas,
    }

    fn cena() -> Cena {
        let dir = tempfile::tempdir().unwrap();
        Cena {
            loja: Loja::nova(dir.path()),
            _dir: dir,
            threads: ThreadsStore::open(":memory:").unwrap(),
            busca: BuscaConversas::open(":memory:").unwrap(),
        }
    }

    impl Cena {
        fn achar(&self, quem: &Identidade, q: &str) -> Vec<Achado> {
            self.busca
                .buscar(&self.loja, &self.threads, quem, q, 20)
                .unwrap()
        }
    }

    fn operador(tenant: &str, dono: &str) -> Identidade {
        Identidade {
            tenant: tenant.into(),
            dono: dono.into(),
            papeis: vec![Papel::Operador],
        }
    }

    #[test]
    fn frase_antiga_do_projeto_e_achada_sem_acento() {
        let c = cena();
        let site: zylos_empresa::Empresa = toml::from_str(
            r#"
nome = "site"
missao = "um site"
[[cargos]]
id = "dona"
titulo = "Dona"
bot = "dona"
"#,
        )
        .unwrap();
        c.loja.gravar(&site).unwrap();
        let pessoa = Autor::Pessoa { nome: "Ana".into() };
        let texto = "A Reunião de Orçamento ficou para sexta";
        c.loja.postar("site", pessoa, texto, Some(7), None).unwrap();
        let achados = c.achar(&operador("t1", "ana"), "reuniao de orcam");
        assert_eq!(achados.len(), 1, "{achados:?}");
        assert_eq!(achados[0].projeto.as_deref(), Some("site"));
        assert_eq!(achados[0].conversa, Some(7));
        assert_eq!(achados[0].papel, "pessoa");
        assert_eq!(achados[0].trecho, "A Reunião de Orçamento ficou para sexta");
    }

    #[test]
    fn conversa_de_outro_dono_nunca_aparece() {
        let c = cena();
        let ana = operador("t1", "ana");
        let bruno = operador("t1", "bruno");
        let de_fora = operador("t10", "ana");
        let t = c.threads.create(&ana, "compras", "bot").unwrap();
        c.threads
            .add_message(&ana, &t.id, "user", "comprar o anel escondido")
            .unwrap();
        assert_eq!(c.achar(&ana, "anel")[0].thread, Some(t.id.clone()));
        assert!(c.achar(&bruno, "anel").is_empty());
        assert!(c.achar(&de_fora, "anel").is_empty());
        let mut chefe = operador("t1", "carla");
        chefe.papeis = vec![Papel::Admin];
        assert_eq!(c.achar(&chefe, "anel").len(), 1);

        c.threads.delete(&ana, &t.id).unwrap();
        assert!(c.achar(&ana, "anel").is_empty());
    }

    #[test]
    fn mensagem_trocada_vale_so_a_versao_nova() {
        let c = cena();
        let ana = operador("t1", "ana");
        let t = c.threads.create(&ana, "nota", "bot").unwrap();
        c.threads.add_message(&ana, &t.id, "user", "azul").unwrap();
        assert_eq!(c.achar(&ana, "azul").len(), 1);
        c.threads.cortar(&ana, &t.id, 0).unwrap();
        c.threads.add_message(&ana, &t.id, "user", "verde").unwrap();
        assert!(c.achar(&ana, "azul").is_empty());
        assert_eq!(c.achar(&ana, "verde").len(), 1);
    }

    #[test]
    fn sinais_na_consulta_nao_sao_operadores() {
        assert_eq!(expressao("  \"* ( ").as_deref(), None);
        assert_eq!(
            expressao("a \"b\" OR c*").as_deref(),
            Some("\"a\" \"b\" \"OR\" \"c\"*")
        );
    }
}
