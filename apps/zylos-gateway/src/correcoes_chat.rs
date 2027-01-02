//! 84.8: 👍, 👎 e correções das respostas do bot no chat. Ficam no banco das conversas, só
//! nesta máquina, e viram aula apenas quando a pessoa exporta a lista (`zylos-bancada
//! correcoes`).
//!
//! - `GET|PUT /threads/:id/avaliacoes` — as da conversa; `PUT` troca o estado de uma resposta
//! - `PUT     /threads/:id/nao-aprender` — a conversa inteira fora (ou de volta)
//! - `GET     /correcoes` — todas; `DELETE /correcoes/:id` apaga uma
//! - `GET     /correcoes/exportar` — JSONL, sem as conversas fora e com segredos trocados

use axum::{
    extract::{Path, State},
    http::header::CONTENT_TYPE,
    response::{IntoResponse, Response},
    routing::{delete, get, put},
    Json, Router,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::json;
use zylos_contrato::historico::{MAX_TEXTO, MAX_TOTAL, MAX_TURNOS};
use zylos_egress::{tela, varredura};

use crate::identidade::Identidade;
use crate::threads_api::{err_response, run, ThreadsError, ThreadsStore, MAX_CONTENT};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Avaliacao {
    pub id: String,
    pub thread_id: String,
    /// Nome da conversa.
    pub conversa: String,
    /// Lugar da resposta na conversa, a partir de 0, sem contar as mensagens de sistema.
    pub posicao: usize,
    pub pergunta: String,
    pub resposta: String,
    pub gostou: Option<bool>,
    pub corrigida: Option<String>,
    pub nao_aprender: bool,
    pub criada_em: String,
}

/// O que a pessoa disse de uma resposta. Sem 👍, 👎 nem correção, a avaliação é apagada.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NovaAvaliacao {
    pub posicao: usize,
    pub resposta: String,
    #[serde(default)]
    pub gostou: Option<bool>,
    #[serde(default)]
    pub corrigida: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct NaoAprender {
    valor: bool,
}

/// Uma mensagem guardada com a avaliação, no formato das aulas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Fala {
    role: String,
    content: String,
}

/// Linha do arquivo exportado: o que `zylos-bancada correcoes` lê.
#[derive(Serialize)]
struct Exportada {
    id: String,
    conversa: String,
    mensagens: Vec<Fala>,
    resposta: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    corrigida: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    gostou: Option<bool>,
}

/// Avaliação como está no banco, com os textos originais.
struct Guardada {
    avaliacao: Avaliacao,
    mensagens: Vec<Fala>,
}

fn mudou() -> ThreadsError {
    ThreadsError::Invalid("a conversa mudou: recarregue e tente de novo".into())
}

fn limpo(texto: &str) -> String {
    tela::limpar(texto).into_owned()
}

/// A tela recebe o texto limpo; logo depois da resposta, ainda tem o original.
fn mesmo_texto(guardado: &str, na_tela: &str) -> bool {
    guardado == na_tela || tela::limpar(guardado) == na_tela
}

fn falas(conn: &Connection, thread_id: &str) -> Result<Vec<Fala>, ThreadsError> {
    let mut st = conn.prepare(
        "SELECT role, content FROM chat_messages
         WHERE thread_id = ?1 AND role IN ('user', 'assistant')
         ORDER BY created_at ASC, rowid ASC",
    )?;
    let linhas = st.query_map([thread_id], |r| {
        Ok(Fala {
            role: r.get(0)?,
            content: r.get(1)?,
        })
    })?;
    Ok(linhas.collect::<Result<_, _>>()?)
}

/// A conversa até a pergunta, com os mesmos limites do que vai ao modelo.
fn copia_ate(falas: &[Fala]) -> Vec<Fala> {
    let mut total = 0;
    let mut copia: Vec<Fala> = falas
        .iter()
        .rev()
        .take(MAX_TURNOS)
        .map(|f| Fala {
            role: f.role.clone(),
            content: f.content.chars().take(MAX_TEXTO).collect(),
        })
        .take_while(|f| {
            total += f.content.chars().count();
            total <= MAX_TOTAL
        })
        .collect();
    while copia.last().is_some_and(|f| f.role != "user") {
        copia.pop();
    }
    copia.reverse();
    copia
}

/// As avaliações que `quem` pode alterar, da mais nova para a mais velha.
fn ler(
    conn: &Connection,
    quem: &Identidade,
    thread_id: Option<&str>,
) -> Result<Vec<Guardada>, ThreadsError> {
    let mut st = conn.prepare(
        "SELECT a.id, a.thread_id, t.name, a.posicao, a.mensagens, a.resposta, a.gostou,
                a.corrigida, t.nao_aprender, a.criada_em
         FROM chat_avaliacoes a JOIN chat_threads t ON t.id = a.thread_id
         WHERE t.tenant = ?1 AND (?2 OR t.dono = ?3) AND (?4 IS NULL OR t.id = ?4)
         ORDER BY a.criada_em DESC, a.rowid DESC",
    )?;
    let linhas = st.query_map(
        params![quem.tenant, quem.papel_amplo(), quem.dono, thread_id],
        |r| {
            let mensagens: String = r.get(4)?;
            let mensagens: Vec<Fala> = serde_json::from_str(&mensagens).map_err(|e| {
                rusqlite::Error::FromSqlConversionFailure(4, rusqlite::types::Type::Text, e.into())
            })?;
            Ok(Guardada {
                avaliacao: Avaliacao {
                    id: r.get(0)?,
                    thread_id: r.get(1)?,
                    conversa: r.get(2)?,
                    posicao: r.get(3)?,
                    pergunta: mensagens
                        .last()
                        .map(|f| f.content.clone())
                        .unwrap_or_default(),
                    resposta: r.get(5)?,
                    gostou: r.get(6)?,
                    corrigida: r.get(7)?,
                    nao_aprender: r.get(8)?,
                    criada_em: r.get(9)?,
                },
                mensagens,
            })
        },
    )?;
    Ok(linhas.collect::<Result<_, _>>()?)
}

fn para_a_tela(g: Guardada) -> Avaliacao {
    let a = g.avaliacao;
    Avaliacao {
        conversa: limpo(&a.conversa),
        pergunta: limpo(&a.pergunta),
        resposta: limpo(&a.resposta),
        corrigida: a.corrigida.as_deref().map(limpo),
        ..a
    }
}

impl ThreadsStore {
    /// Se a conversa está fora do ensino, e as avaliações de respostas que ainda estão nela.
    pub fn avaliacoes_da_thread(
        &self,
        quem: &Identidade,
        thread_id: &str,
    ) -> Result<(bool, Vec<Avaliacao>), ThreadsError> {
        let conn = self.lock();
        Self::checar_alteracao(&conn, quem, thread_id)?;
        let nao_aprender = conn.query_row(
            "SELECT nao_aprender FROM chat_threads WHERE id = ?1",
            [thread_id],
            |r| r.get(0),
        )?;
        let falas = falas(&conn, thread_id)?;
        let mut lista = ler(&conn, quem, Some(thread_id))?;
        lista.retain(|g| {
            let a = &g.avaliacao;
            falas
                .get(a.posicao)
                .is_some_and(|f| f.role == "assistant" && f.content == a.resposta)
        });
        Ok((nao_aprender, lista.into_iter().map(para_a_tela).collect()))
    }

    /// Troca o que a pessoa disse da resposta. Guarda uma cópia da conversa até a pergunta,
    /// porque a conversa pode ser refeita depois.
    pub fn avaliar(
        &self,
        quem: &Identidade,
        thread_id: &str,
        nova: &NovaAvaliacao,
    ) -> Result<Option<Avaliacao>, ThreadsError> {
        let conn = self.lock();
        Self::checar_alteracao(&conn, quem, thread_id)?;
        let falas = falas(&conn, thread_id)?;
        let (antes, resposta) = falas
            .get(..=nova.posicao)
            .and_then(<[Fala]>::split_last)
            .map(|(resposta, antes)| (antes, resposta))
            .filter(|(_, r)| r.role == "assistant" && mesmo_texto(&r.content, &nova.resposta))
            .ok_or_else(mudou)?;
        if antes.last().is_none_or(|f| f.role != "user") {
            return Err(ThreadsError::Invalid(
                "esta resposta não vem logo depois de uma pergunta".into(),
            ));
        }
        let corrigida = nova.corrigida.as_deref().map(str::trim);
        if let Some(c) = corrigida {
            if c.is_empty() || c.len() > MAX_CONTENT {
                return Err(ThreadsError::Invalid(
                    "correção vazia ou longa demais".into(),
                ));
            }
            if mesmo_texto(resposta.content.trim(), c) {
                return Err(ThreadsError::Invalid(
                    "a correção está igual à resposta".into(),
                ));
            }
        }
        if nova.gostou.is_none() && corrigida.is_none() {
            conn.execute(
                "DELETE FROM chat_avaliacoes
                 WHERE thread_id = ?1 AND posicao = ?2 AND resposta = ?3",
                params![thread_id, nova.posicao, resposta.content],
            )?;
            return Ok(None);
        }
        let mensagens = serde_json::to_string(&copia_ate(antes))
            .map_err(|e| ThreadsError::Invalid(format!("não guardou a conversa: {e}")))?;
        let id: String = conn.query_row(
            "INSERT INTO chat_avaliacoes
                 (id, thread_id, posicao, mensagens, resposta, gostou, corrigida, criada_em)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT (thread_id, posicao, resposta) DO UPDATE SET
                 mensagens = excluded.mensagens, gostou = excluded.gostou,
                 corrigida = excluded.corrigida
             RETURNING id",
            params![
                uuid::Uuid::new_v4().to_string(),
                thread_id,
                nova.posicao,
                mensagens,
                resposta.content,
                nova.gostou,
                corrigida,
                chrono::Utc::now().to_rfc3339(),
            ],
            |r| r.get(0),
        )?;
        Ok(ler(&conn, quem, Some(thread_id))?
            .into_iter()
            .find(|g| g.avaliacao.id == id)
            .map(para_a_tela))
    }

    /// Tira a conversa inteira do que ensina o modelo, ou põe de volta.
    pub fn definir_nao_aprender(
        &self,
        quem: &Identidade,
        thread_id: &str,
        valor: bool,
    ) -> Result<(), ThreadsError> {
        let conn = self.lock();
        Self::checar_alteracao(&conn, quem, thread_id)?;
        conn.execute(
            "UPDATE chat_threads SET nao_aprender = ?1 WHERE id = ?2",
            params![valor, thread_id],
        )?;
        Ok(())
    }

    /// Quantas aprovações o bot recebeu desde `desde` (RFC3339 UTC), de todas as pessoas do tenant.
    pub fn aprovacoes_do_bot(
        &self,
        quem: &Identidade,
        bot: &str,
        desde: &str,
    ) -> Result<u32, ThreadsError> {
        let conn = self.lock();
        let n: i64 = conn.query_row(
            "SELECT COUNT(*) FROM chat_avaliacoes a
             JOIN chat_threads t ON t.id = a.thread_id
             WHERE t.tenant = ?1 AND t.bot_id = ?2 AND a.gostou = 1 AND a.criada_em >= ?3",
            params![quem.tenant, bot, desde],
            |r| r.get(0),
        )?;
        Ok(n.max(0) as u32)
    }

    pub fn correcoes(&self, quem: &Identidade) -> Result<Vec<Avaliacao>, ThreadsError> {
        let lista = ler(&self.lock(), quem, None)?;
        Ok(lista.into_iter().map(para_a_tela).collect())
    }

    pub fn apagar_correcao(&self, quem: &Identidade, id: &str) -> Result<(), ThreadsError> {
        let conn = self.lock();
        let thread_id: String = conn
            .query_row(
                "SELECT thread_id FROM chat_avaliacoes WHERE id = ?1",
                [id],
                |r| r.get(0),
            )
            .optional()?
            .ok_or(ThreadsError::NotFound)?;
        Self::checar_alteracao(&conn, quem, &thread_id)?;
        conn.execute("DELETE FROM chat_avaliacoes WHERE id = ?1", [id])?;
        Ok(())
    }

    /// As avaliações em JSONL, sem as conversas fora do ensino e com chaves e senhas trocadas:
    /// as de formato conhecido e as de `segredos`.
    pub fn exportar_correcoes(
        &self,
        quem: &Identidade,
        segredos: &varredura::Segredos,
    ) -> Result<String, ThreadsError> {
        let lista = ler(&self.lock(), quem, None)?;
        let mascarar = |texto: &str| varredura::mascarar(texto, segredos).0;
        let mut saida = String::new();
        for g in lista.into_iter().filter(|g| !g.avaliacao.nao_aprender) {
            let a = g.avaliacao;
            let linha = Exportada {
                id: a.id,
                conversa: a.thread_id,
                mensagens: g
                    .mensagens
                    .into_iter()
                    .map(|f| Fala {
                        content: mascarar(&f.content),
                        role: f.role,
                    })
                    .collect(),
                resposta: mascarar(&a.resposta),
                corrigida: a.corrigida.as_deref().map(mascarar),
                gostou: a.gostou,
            };
            saida += &serde_json::to_string(&linha)
                .map_err(|e| ThreadsError::Invalid(format!("não exportou: {e}")))?;
            saida.push('\n');
        }
        Ok(saida)
    }
}

async fn da_thread(
    State(s): State<ThreadsStore>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    match run(move || s.avaliacoes_da_thread(&quem, &id)).await {
        Ok((nao_aprender, avaliacoes)) => {
            Json(json!({ "nao_aprender": nao_aprender, "avaliacoes": avaliacoes })).into_response()
        }
        Err(e) => err_response(e),
    }
}

async fn avaliar(
    State(s): State<ThreadsStore>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(nova): Json<NovaAvaliacao>,
) -> Response {
    match run(move || s.avaliar(&quem, &id, &nova)).await {
        Ok(a) => Json(json!({ "avaliacao": a })).into_response(),
        Err(e) => err_response(e),
    }
}

async fn nao_aprender(
    State(s): State<ThreadsStore>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(NaoAprender { valor }): Json<NaoAprender>,
) -> Response {
    match run(move || s.definir_nao_aprender(&quem, &id, valor)).await {
        Ok(()) => Json(json!({ "nao_aprender": valor })).into_response(),
        Err(e) => err_response(e),
    }
}

async fn todas(State(s): State<ThreadsStore>, quem: Identidade) -> Response {
    match run(move || s.correcoes(&quem)).await {
        Ok(lista) => Json(json!({ "avaliacoes": lista })).into_response(),
        Err(e) => err_response(e),
    }
}

async fn apagar(
    State(s): State<ThreadsStore>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    match run(move || s.apagar_correcao(&quem, &id)).await {
        Ok(()) => Json(json!({ "apagada": true })).into_response(),
        Err(e) => err_response(e),
    }
}

async fn exportar(State(s): State<ThreadsStore>, quem: Identidade) -> Response {
    let r = run(move || {
        let segredos = crate::segredos_operador::do_processo(&zylos_pensar::Config::do_ambiente());
        s.exportar_correcoes(&quem, &segredos)
    })
    .await;
    match r {
        Ok(texto) => (
            [(CONTENT_TYPE, "application/x-ndjson; charset=utf-8")],
            texto,
        )
            .into_response(),
        Err(e) => err_response(e),
    }
}

/// As rotas daqui, que `create_threads_router` junta às das conversas.
pub(crate) fn rotas() -> Router<ThreadsStore> {
    Router::new()
        .route("/threads/:id/avaliacoes", get(da_thread).put(avaliar))
        .route("/threads/:id/nao-aprender", put(nao_aprender))
        .route("/correcoes", get(todas))
        .route("/correcoes/exportar", get(exportar))
        .route("/correcoes/:id", delete(apagar))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::identidade::Papel;

    fn quem(tenant: &str, dono: &str) -> Identidade {
        Identidade {
            tenant: tenant.into(),
            dono: dono.into(),
            papeis: vec![Papel::Operador],
        }
    }

    fn exportar(s: &ThreadsStore, quem: &Identidade) -> String {
        let mut segredos = varredura::Segredos::novo();
        segredos.acrescentar("senha-do-operador-99");
        s.exportar_correcoes(quem, &segredos).unwrap()
    }

    /// Uma conversa da Ana com duas perguntas e duas respostas.
    fn conversa() -> (ThreadsStore, Identidade, String) {
        let s = ThreadsStore::open(":memory:").unwrap();
        let ana = quem("local", "ana");
        let id = s.create(&ana, "Prazos", "bot").unwrap().id;
        for (role, texto) in [
            ("user", "qual o prazo?"),
            ("assistant", "são 10 dias"),
            ("system", "aviso"),
            ("user", "e em dobro?"),
            ("assistant", "são \u{1b}[31m20 dias"),
        ] {
            s.add_message(&ana, &id, role, texto).unwrap();
        }
        (s, ana, id)
    }

    fn nova(
        posicao: usize,
        resposta: &str,
        gostou: Option<bool>,
        corrigida: Option<&str>,
    ) -> NovaAvaliacao {
        NovaAvaliacao {
            posicao,
            resposta: resposta.into(),
            gostou,
            corrigida: corrigida.map(str::to_string),
        }
    }

    #[test]
    fn trocar_de_ideia_mantem_a_mesma_avaliacao() {
        let (s, ana, t) = conversa();
        let avaliar = |g, c| s.avaliar(&ana, &t, &nova(1, "são 10 dias", g, c)).unwrap();
        let a = avaliar(Some(true), None).unwrap();
        assert_eq!(
            (a.pergunta.as_str(), a.gostou),
            ("qual o prazo?", Some(true))
        );
        let b = avaliar(Some(false), Some(" são 15 dias úteis ")).unwrap();
        assert_eq!((&b.id, &b.criada_em), (&a.id, &a.criada_em));
        assert_eq!(b.corrigida.as_deref(), Some("são 15 dias úteis"));
        assert_eq!(s.avaliacoes_da_thread(&ana, &t).unwrap().1, vec![b]);
        assert!(avaliar(None, None).is_none());
        assert!(s.correcoes(&ana).unwrap().is_empty());
    }

    #[test]
    fn aprovacoes_do_bot_conta_so_gostou_desde_a_data() {
        let (s, ana, t) = conversa();
        let desde = "2000-01-01T00:00:00+00:00";
        s.avaliar(&ana, &t, &nova(1, "são 10 dias", Some(true), None))
            .unwrap();
        s.avaliar(
            &ana,
            &t,
            &nova(3, "são \u{1b}[31m20 dias", Some(false), None),
        )
        .unwrap();
        assert_eq!(s.aprovacoes_do_bot(&ana, "bot", desde).unwrap(), 1);
        // Outro bot não conta.
        assert_eq!(s.aprovacoes_do_bot(&ana, "outro", desde).unwrap(), 0);
        // Antes de `desde` não conta.
        assert_eq!(
            s.aprovacoes_do_bot(&ana, "bot", "2999-01-01T00:00:00+00:00")
                .unwrap(),
            0
        );
    }

    #[test]
    fn vale_o_texto_da_tela_e_a_posicao_sem_as_de_sistema() {
        let (s, ana, t) = conversa();
        let na_tela = limpo("são \u{1b}[31m20 dias");
        assert_ne!(na_tela, "são \u{1b}[31m20 dias");
        let a = s
            .avaliar(&ana, &t, &nova(3, &na_tela, Some(true), None))
            .unwrap()
            .unwrap();
        assert_eq!(
            (a.pergunta.as_str(), &a.resposta),
            ("e em dobro?", &na_tela)
        );
        assert_eq!(s.avaliacoes_da_thread(&ana, &t).unwrap().1.len(), 1);
    }

    #[test]
    fn recusa_o_que_nao_bate_com_a_conversa() {
        let (s, ana, t) = conversa();
        for ruim in [
            nova(1, "outra coisa", Some(true), None),
            nova(0, "qual o prazo?", Some(true), None),
            nova(9, "são 10 dias", Some(true), None),
            nova(usize::MAX, "são 10 dias", Some(true), None),
            nova(1, "são 10 dias", None, Some("  ")),
            nova(1, "são 10 dias", None, Some("são 10 dias ")),
        ] {
            let r = s.avaliar(&ana, &t, &ruim);
            assert!(matches!(r, Err(ThreadsError::Invalid(_))), "{ruim:?}");
        }
        assert!(s.correcoes(&ana).unwrap().is_empty());
    }

    #[test]
    fn correcao_fica_quando_a_conversa_e_refeita_e_some_quando_e_apagada() {
        let (s, ana, t) = conversa();
        s.avaliar(&ana, &t, &nova(1, "são 10 dias", None, Some("são 15")))
            .unwrap();
        s.cortar(&ana, &t, 1).unwrap();
        s.add_message(&ana, &t, "assistant", "são 15 dias").unwrap();
        assert!(s.avaliacoes_da_thread(&ana, &t).unwrap().1.is_empty());
        assert_eq!(s.correcoes(&ana).unwrap()[0].resposta, "são 10 dias");
        s.delete(&ana, &t).unwrap();
        assert!(s.correcoes(&ana).unwrap().is_empty());
    }

    #[test]
    fn exportado_traz_a_conversa_sem_segredo_e_sem_as_marcadas() {
        let (s, ana, t) = conversa();
        let chave = format!("sk-ant-api03-{}", "a1B2c3D4".repeat(10));
        let corrigida = format!("são 15, chave {chave}, senha-do-operador-99");
        s.avaliar(&ana, &t, &nova(1, "são 10 dias", None, Some(&corrigida)))
            .unwrap();
        let texto = exportar(&s, &ana);
        assert!(!texto.contains(&chave), "{texto}");
        assert!(!texto.contains("senha-do-operador"), "{texto}");
        let linha: serde_json::Value = serde_json::from_str(texto.trim()).unwrap();
        assert_eq!(linha["conversa"], t.as_str());
        assert_eq!(
            linha["mensagens"],
            json!([{ "role": "user", "content": "qual o prazo?" }])
        );
        assert!(linha.get("gostou").is_none());

        s.definir_nao_aprender(&ana, &t, true).unwrap();
        assert!(exportar(&s, &ana).is_empty());
        assert!(s.correcoes(&ana).unwrap()[0].nao_aprender);
        s.definir_nao_aprender(&ana, &t, false).unwrap();
        assert_eq!(exportar(&s, &ana), texto);
    }

    #[test]
    fn so_a_dona_ve_e_mexe() {
        let (s, ana, t) = conversa();
        let boa = nova(1, "são 10 dias", Some(true), None);
        let id = s.avaliar(&ana, &t, &boa).unwrap().unwrap().id;
        for outra in [quem("local", "bia"), quem("acme", "ana")] {
            assert!(s.avaliar(&outra, &t, &boa).is_err());
            assert!(s.avaliacoes_da_thread(&outra, &t).is_err());
            assert!(s.definir_nao_aprender(&outra, &t, true).is_err());
            assert!(s.apagar_correcao(&outra, &id).is_err());
            assert!(s.correcoes(&outra).unwrap().is_empty());
            assert!(exportar(&s, &outra).is_empty());
        }
        s.apagar_correcao(&ana, &id).unwrap();
        assert!(s.correcoes(&ana).unwrap().is_empty());
    }

    #[test]
    fn copia_comeca_numa_pergunta_e_respeita_o_limite() {
        let falas: Vec<Fala> = (0..MAX_TURNOS + 5)
            .map(|i| Fala {
                role: if i % 2 == 0 { "user" } else { "assistant" }.into(),
                content: i.to_string(),
            })
            .collect();
        let copia = copia_ate(&falas[..MAX_TURNOS + 3]);
        assert!(copia.len() <= MAX_TURNOS);
        assert_eq!(copia[0].role, "user");
        assert_eq!(copia.last(), falas.get(MAX_TURNOS + 2));
    }
}
