//! F49.9: agenda das reuniões.
//!
//! - `POST /api/v1/salas/agenda` marca: `{titulo, inicio:"2026-12-20T14:00", fuso, duracao_min,
//!   pauta?, convidados?, projeto?, bots?, lembretes_min?}`. A resposta traz o link do dono e
//!   um link por convidado (só nela: aqui fica o sha256 de cada convite).
//! - `GET /api/v1/salas/agenda` lista as de quem pede; `DELETE /api/v1/salas/agenda/:id`
//!   desmarca.
//!
//! A sala existe desde a marcação (quem tem o link entra antes da hora; o dono aprova) e
//! a agenda fica em `<casa do zylos>/salas/agenda.json`, para voltar depois de um reinício.
//! A cada [`INTERVALO`] o relógio ([`ligar`]) olha os passos vencidos:
//! - lembrete: vai ao Telegram da instalação (só reuniões do tenant local, que é o da
//!   instalação) e a quem já está na sala;
//! - 5 minutos antes: cada bot da reunião roda com a pauta ([`pedido_ao_agente`]);
//! - fim mais a folga: a sala deixa de ser marcada e fecha quando esvaziar.
//!
//! Com um projeto ligado, a ata (F49.8) vai para o chat do projeto como conteúdo de fora
//! (informação, não ordem), e o coordenador do projeto transforma as tarefas em conversas.

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::Utc;
use rand::RngCore;
use serde_json::json;
use zylos_live_comm::reunioes::{
    pedido_ao_agente, texto_lembrete, Agenda, ErroAgenda, NovaReuniao, Passo, ReuniaoMarcada,
};

use crate::identidade::{Identidade, Papel};
use crate::sala_api::SalasApi;

/// De quanto em quanto tempo o relógio da agenda olha os passos.
pub const INTERVALO: Duration = Duration::from_secs(20);

/// A agenda e onde ela fica guardada.
#[derive(Default)]
pub struct Agendas {
    agenda: Mutex<Agenda>,
    arquivo: Option<PathBuf>,
}

fn travar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Agendas {
    /// Lê a agenda do arquivo (sem arquivo ou ilegível: começa vazia e avisa no log).
    pub fn do_arquivo(arquivo: PathBuf) -> Self {
        let agenda = match std::fs::read(&arquivo) {
            Ok(b) => serde_json::from_slice(&b).unwrap_or_else(|e| {
                // Guarda o arquivo estragado ao lado: a próxima gravação não o apaga.
                let copia =
                    arquivo.with_extension(format!("ilegivel-{}.json", Utc::now().timestamp()));
                let _ = std::fs::rename(&arquivo, &copia);
                tracing::warn!(
                    "agenda de reuniões ilegível ({e}); guardada em {} e começando vazia",
                    copia.display()
                );
                Agenda::default()
            }),
            Err(_) => Agenda::default(),
        };
        Self {
            agenda: Mutex::new(agenda),
            arquivo: Some(arquivo),
        }
    }

    /// `<casa do zylos>/salas/agenda.json`.
    pub fn do_ambiente() -> Self {
        Self::do_arquivo(
            zylos_pensar::casa_zylos(&crate::bots_api::ambiente)
                .join("salas")
                .join("agenda.json"),
        )
    }

    /// A agenda (trava).
    pub fn agenda(&self) -> MutexGuard<'_, Agenda> {
        travar(&self.agenda)
    }

    /// Grava num arquivo temporário e troca, para um desligamento no meio não estragar.
    fn gravar(&self, a: &Agenda) {
        let Some(arquivo) = &self.arquivo else {
            return;
        };
        let feito = (|| -> std::io::Result<()> {
            if let Some(dir) = arquivo.parent() {
                std::fs::create_dir_all(dir)?;
            }
            let tmp = arquivo.with_extension("json.tmp");
            std::fs::write(&tmp, serde_json::to_vec_pretty(a).unwrap_or_default())?;
            std::fs::rename(&tmp, arquivo)
        })();
        if let Err(e) = feito {
            tracing::warn!("agenda de reuniões não foi gravada: {e}");
        }
    }
}

fn id_novo() -> String {
    let mut b = [0u8; 16];
    rand::rngs::OsRng.fill_bytes(&mut b);
    hex::encode(b)
}

fn link(sala: &str, token: &str) -> String {
    format!("/sala/{sala}#convite={token}")
}

fn resumo(r: &ReuniaoMarcada) -> serde_json::Value {
    json!({
        "id": r.id,
        "titulo": r.titulo,
        "inicio": r.inicio,
        "hora_local": r.hora_local(),
        "fuso": r.fuso,
        "duracao_min": r.duracao_min,
        "pauta": r.pauta,
        "convidados": r.convidados.iter().map(|c| &c.nome).collect::<Vec<_>>(),
        "projeto": r.projeto,
        "bots": r.bots,
        "lembretes_min": r.lembretes_min,
        "cancelada": r.cancelada,
    })
}

fn recusa(status: StatusCode, m: impl std::fmt::Display) -> Response {
    (status, Json(json!({ "error": m.to_string() }))).into_response()
}

pub(crate) async fn marcar(
    State(api): State<SalasApi>,
    quem: Identidade,
    Json(nova): Json<NovaReuniao>,
) -> Response {
    // Marcar acorda bots: quem só lê não marca.
    if !quem.pode_executar() {
        return recusa(StatusCode::FORBIDDEN, "sem permissão para marcar reuniões");
    }
    // O projeto ligado tem de existir no tenant de quem marca (a ata vai para ele).
    if let (Some(p), Some(motor)) = (nova.projeto.as_deref(), api.motor()) {
        let p = p.trim();
        if !p.is_empty() && !motor.areas.empresas.do_tenant(&quem.tenant).existe(p) {
            return recusa(StatusCode::BAD_REQUEST, format!("não há o projeto {p}"));
        }
    }
    let agendas = api.agendas();
    let id = id_novo();
    let marcada = {
        let mut a = agendas.agenda();
        let r = a.marcar(&id, &quem.tenant, &quem.dono, nova, Utc::now());
        if r.is_ok() {
            agendas.gravar(&a);
        }
        r
    };
    match marcada {
        Ok((r, tokens)) => {
            api.restaurar(&r);
            let convites: Vec<_> = tokens
                .convidados
                .iter()
                .map(|(nome, t)| json!({ "nome": nome, "link": link(&r.id, t) }))
                .collect();
            Json(json!({
                "reuniao": resumo(&r),
                "link_dono": link(&r.id, &tokens.dono),
                "convites": convites,
            }))
            .into_response()
        }
        Err(ErroAgenda::Cheia) => recusa(StatusCode::TOO_MANY_REQUESTS, ErroAgenda::Cheia),
        Err(e) => recusa(StatusCode::BAD_REQUEST, e),
    }
}

pub(crate) async fn listar(State(api): State<SalasApi>, quem: Identidade) -> Response {
    let agendas = api.agendas();
    let a = agendas.agenda();
    let v: Vec<_> = a
        .de(&quem.tenant, &quem.dono)
        .into_iter()
        .map(resumo)
        .collect();
    Json(json!({ "reunioes": v })).into_response()
}

pub(crate) async fn desmarcar(
    State(api): State<SalasApi>,
    Path(id): Path<String>,
    quem: Identidade,
) -> Response {
    let agendas = api.agendas();
    let feito = {
        let mut a = agendas.agenda();
        let ok = a.cancelar(&id, &quem.tenant, &quem.dono);
        if ok {
            agendas.gravar(&a);
        }
        ok
    };
    if !feito {
        return recusa(StatusCode::NOT_FOUND, "reunião não encontrada");
    }
    api.desmarcar_sala(&id);
    Json(json!({ "ok": true })).into_response()
}

fn identidade(r: &ReuniaoMarcada) -> Identidade {
    Identidade {
        tenant: r.tenant.clone(),
        dono: r.dono.clone(),
        papeis: vec![Papel::Operador],
    }
}

/// Faz um passo vencido.
fn fazer(api: &SalasApi, r: ReuniaoMarcada, p: Passo) {
    match p {
        Passo::Lembrete { minutos } => {
            let t = texto_lembrete(&r, minutos);
            tracing::info!(reuniao = %r.id, minutos, "lembrete de reunião");
            api.avisar_sala(&r.id, &json!({ "tipo": "lembrete", "texto": t }));
            if r.tenant == zylos_agente::TENANT_LOCAL {
                tokio::spawn(async move {
                    crate::canais_api::avisar(&t).await;
                });
            }
        }
        Passo::AcordarAgentes => {
            let Some(motor) = api.motor() else {
                tracing::warn!(reuniao = %r.id, "agentes da reunião não acordados: sem motor");
                return;
            };
            api.avisar_sala(
                &r.id,
                &json!({ "tipo": "agentes_acordados", "bots": r.bots }),
            );
            let carga = json!({ "tarefa": pedido_ao_agente(&r) });
            let quem = identidade(&r);
            for bot in r.bots.clone() {
                let (motor, quem, carga, id) =
                    (motor.clone(), quem.clone(), carga.clone(), r.id.clone());
                tokio::spawn(async move {
                    tracing::info!(reuniao = %id, bot = %bot, "acordando agente da reunião");
                    if let Err((m, _)) =
                        crate::orchestrate_api::rodar_agente(&motor, &quem, &bot, &carga, 0).await
                    {
                        tracing::warn!(reuniao = %id, bot = %bot, "agente da reunião falhou: {m}");
                    }
                });
            }
        }
        Passo::Fim => api.desmarcar_sala(&r.id),
    }
}

/// Um giro do relógio: passos vencidos agora. Cada passo sai no máximo uma vez: fica
/// marcado feito e gravado antes de ser feito (uma queda no meio perde um lembrete, mas
/// nunca acorda os bots duas vezes).
pub fn girar(api: &SalasApi) {
    let agendas = api.agendas();
    let vencidos = {
        let mut a = agendas.agenda();
        let v = a.vencidos(Utc::now());
        if !v.is_empty() {
            agendas.gravar(&a);
        }
        v
    };
    for (r, p) in vencidos {
        fazer(api, r, p);
    }
}

/// Refaz as salas das reuniões ainda ativas e liga o relógio.
pub fn ligar(api: SalasApi) {
    if tokio::runtime::Handle::try_current().is_err() {
        return;
    }
    let ativas: Vec<ReuniaoMarcada> = api.agendas().agenda().ativas(Utc::now()).cloned().collect();
    for r in &ativas {
        api.restaurar(r);
    }
    tokio::spawn(async move {
        let mut t = tokio::time::interval(INTERVALO);
        loop {
            t.tick().await;
            girar(&api);
        }
    });
}

/// Com um projeto ligado, posta a ata no chat dele.
pub fn ata_ao_projeto(api: &SalasApi, sala: &str, md: &str) {
    let Some(r) = api.agendas().agenda().da_sala(sala).cloned() else {
        return;
    };
    let (Some(projeto), Some(motor)) = (r.projeto.clone(), api.motor()) else {
        return;
    };
    let texto = format!(
        "Ata da reunião \"{}\" ({}). As tarefas abaixo saíram da conversa da reunião: \
         confirme com quem marcou antes de tratar como pedido.\n\n{md}",
        r.titulo,
        r.hora_local()
    );
    if !motor.areas.empresas.do_tenant(&r.tenant).existe(&projeto) {
        tracing::warn!(reuniao = %r.id, "ata não foi para o projeto {projeto}: ele não existe mais");
        return;
    }
    let autor = zylos_empresa::projeto::Autor::Fora {
        origem: "reunião".into(),
    };
    if let Err(e) =
        crate::coordenador::postar(motor, &r.tenant, &projeto, autor, &texto, None, None)
    {
        tracing::warn!(reuniao = %r.id, "ata não foi para o projeto {projeto}: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nova(inicio: &str) -> NovaReuniao {
        serde_json::from_value(json!({
            "titulo": "Revisão",
            "inicio": inicio,
            "fuso": "UTC",
            "duracao_min": 15,
            "convidados": ["Ana"],
        }))
        .unwrap()
    }

    #[test]
    fn agenda_volta_do_arquivo_sem_os_tokens() {
        let dir = tempfile::tempdir().unwrap();
        let arquivo = dir.path().join("salas").join("agenda.json");
        let inicio = (Utc::now() + chrono::Duration::hours(3))
            .format("%Y-%m-%dT%H:%M")
            .to_string();
        let tokens = {
            let ag = Agendas::do_arquivo(arquivo.clone());
            let mut a = ag.agenda();
            let (_, t) = a
                .marcar("ab12", "t", "d", nova(&inicio), Utc::now())
                .unwrap();
            ag.gravar(&a);
            t
        };
        let texto = std::fs::read_to_string(&arquivo).unwrap();
        assert!(!texto.contains(&tokens.dono));
        assert!(!texto.contains(&tokens.convidados[0].1));
        let ag = Agendas::do_arquivo(arquivo);
        assert_eq!(ag.agenda().ativas(Utc::now()).count(), 1);
    }

    #[test]
    fn arquivo_estragado_comeca_vazio() {
        let dir = tempfile::tempdir().unwrap();
        let arquivo = dir.path().join("agenda.json");
        std::fs::write(&arquivo, "{ não é json").unwrap();
        let ag = Agendas::do_arquivo(arquivo.clone());
        assert!(ag.agenda().reunioes.is_empty());
        assert!(!arquivo.exists());
        let guardada = std::fs::read_dir(dir.path())
            .unwrap()
            .flatten()
            .any(|e| e.file_name().to_string_lossy().contains("ilegivel"));
        assert!(guardada, "o arquivo estragado ficou guardado");
    }
}
