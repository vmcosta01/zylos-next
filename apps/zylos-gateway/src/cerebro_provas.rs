//! F110.6: a pergunta que o zylos não soube e a pessoa respondeu é feita de novo toda noite, só
//! na busca, sem modelo.
//!
//! - `GET /api/v1/cerebro/perguntas`: quantas são, a última rodada e as que pararam de ser achadas.
//! - `POST /api/v1/cerebro/perguntas/rodar`: pergunta agora.
//! - `DELETE /api/v1/cerebro/perguntas/:id`: não pergunta mais.
//!
//! "Não soube" é a pergunta de um dado em que a resposta diz que não achou. "Respondeu" é uma
//! página do caderno escrita depois dela com quase todas as palavras da pergunta. Ficam em
//! `.zylos/perguntas.json`, na pasta do caderno.
#![allow(
    clippy::result_large_err,
    reason = "o Err já é a resposta HTTP pronta, devolvida uma vez"
)]

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::time::Duration;

use axum::extract::{Path as Rota, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use chrono::{DateTime, Local, Timelike, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use zylos_agente::fato_sem_fonte::{nao_achou, pergunta_de_fato};
use zylos_agente::{EstadoExecucao, Execucao, TENANT_LOCAL};
use zylos_cerebro::cofre::Pagina;
use zylos_cerebro::Erro;
use zylos_rag::raizes;

use crate::caderno_api::{do_cerebro, sem_permissao, LUGAR};
use crate::cerebro_busca::{NaBusca, LIMITE_PADRAO};
use crate::execucoes_api::{atividade, ExecucoesState};
use crate::identidade::Identidade;

const ARQUIVO: &str = ".zylos/perguntas.json";
const CONFERE_A_CADA: Duration = Duration::from_secs(15 * 60);
/// Quantas execuções recentes são olhadas à procura do que o zylos não soube.
const RECENTES: usize = 500;
const MAX_PERGUNTAS: usize = 200;
const PARADO_POR_MINUTOS: i64 = 30;

static MUDANDO: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[derive(Debug, Default, Serialize, Deserialize)]
struct Livro {
    /// A última rodada.
    quando: Option<DateTime<Utc>>,
    perguntas: Vec<Pergunta>,
    /// As que a pessoa mandou parar.
    paradas: BTreeSet<String>,
    /// Quantas vezes algo foi esquecido: a rodada que começou antes não traz o nome de volta.
    #[serde(default)]
    esquecimentos: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Pergunta {
    /// O da execução que não soube responder.
    id: String,
    dono: String,
    pergunta: String,
    /// A página do caderno que responde.
    pagina: String,
    titulo: String,
    #[serde(default)]
    falhou: Option<Motivo>,
}

/// Por que a busca deixou de trazer a resposta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Motivo {
    /// A página foi apagada ou está na lixeira.
    PaginaSumiu,
    /// A página não fala mais do que a pergunta pede.
    PaginaMudou,
    /// A página responde, mas outros trechos ocupam as primeiras posições.
    OutrosNaFrente,
}

fn ler(pasta: &Path) -> Result<Livro, Erro> {
    match std::fs::read(pasta.join(ARQUIVO)) {
        Ok(b) => serde_json::from_slice(&b).map_err(|e| Erro::Invalido(format!("{ARQUIVO}: {e}"))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Livro::default()),
        Err(e) => Err(e.into()),
    }
}

fn mudar(pasta: &Path, muda: impl FnOnce(&mut Livro)) -> Result<(), Erro> {
    let _vez = MUDANDO
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut livro = ler(pasta)?;
    muda(&mut livro);
    crate::cerebro_reservados::gravar(&pasta.join(ARQUIVO), &json!(livro))
}

/// Tira as perguntas que citam um nome esquecido.
pub(crate) fn esquecer(pasta: &Path, cita: impl Fn(&str) -> bool) -> Result<(), Erro> {
    mudar(pasta, |l| {
        l.esquecimentos += 1;
        l.perguntas
            .retain(|p| !cita(&p.pergunta) && !cita(&p.titulo));
    })
}

/// Põe no livro as perguntas achadas por uma rodada, menos o que mudou enquanto ela buscava.
fn juntar(l: &mut Livro, mut novas: Vec<Pergunta>, esquecimentos: u64) {
    if l.esquecimentos != esquecimentos {
        return;
    }
    novas.retain(|n| !l.paradas.contains(&n.id) && l.perguntas.iter().all(|p| p.id != n.id));
    l.perguntas.extend(novas);
}

fn nao_soube(e: &Execucao) -> bool {
    let de_fora = e.escolha.texto_de_fora || e.escolha.tarefa_de_fora;
    e.estado == EstadoExecucao::Concluida
        && !e.escolha.temporaria
        && !de_fora
        && pergunta_de_fato(&e.tarefa)
        && e.resposta.as_deref().is_some_and(nao_achou)
}

/// O texto tem pelo menos dois terços das palavras da pergunta.
fn fala_disso(pergunta: &str, texto: &str) -> bool {
    let pedidas: HashSet<String> = raizes(pergunta).into_iter().collect();
    let do_texto: HashSet<String> = raizes(texto).into_iter().collect();
    let tem = pedidas.intersection(&do_texto).count();
    tem >= 2 && tem * 3 >= pedidas.len() * 2
}

fn depois_de(p: &Pagina, e: &Execucao) -> bool {
    DateTime::parse_from_rfc3339(&p.mudou_em).is_ok_and(|q| q > e.criada_em)
}

fn inteira(p: &Pagina) -> String {
    format!("{}\n{}", p.titulo, p.corpo)
}

/// A página, ou `None` se ela não existe mais.
async fn pagina(st: &ExecucoesState, tenant: &str, id: &str) -> Result<Option<Pagina>, Erro> {
    let (c, id) = (st.areas.cadernos.do_tenant(tenant)?, id.to_string());
    let lida = tokio::task::spawn_blocking(move || c.ler(&id)).await;
    match lida.map_err(|e| Erro::Invalido(e.to_string()))? {
        Ok(p) => Ok(Some(p)),
        Err(Erro::NaoExiste(_)) => Ok(None),
        Err(e) => Err(e),
    }
}

/// As buscas de uma rodada, uma por pessoa.
struct Buscas<'a> {
    st: &'a ExecucoesState,
    tenant: &'a str,
    abertas: HashMap<String, NaBusca>,
}

impl Buscas<'_> {
    /// As páginas que a busca do bot traz para a pergunta, na ordem. `None`: não deu para saber.
    async fn achadas(&mut self, dono: &str, pergunta: &str) -> Result<Option<Vec<String>>, Erro> {
        if !self.abertas.contains_key(dono) {
            let nova = NaBusca::abrir(self.st, self.tenant, dono).await;
            self.abertas
                .insert(dono.to_string(), nova.map_err(Erro::Invalido)?);
        }
        let Ok(r) = self.abertas[dono].buscar(pergunta, LIMITE_PADRAO).await else {
            return Ok(None);
        };
        if !r.sem_resposta.is_empty() {
            return Ok(None);
        }
        let do_caderno = r.achados.into_iter().filter(|a| a.lugar == LUGAR);
        Ok(Some(do_caderno.map(|a| a.id).collect()))
    }
}

/// Procura respostas novas e faz de novo todas as perguntas.
async fn rodar(st: &ExecucoesState, tenant: &str) -> Result<(), Erro> {
    let pasta = st.areas.cadernos.pasta_do_tenant(tenant);
    let livro = ler(&pasta)?;
    let (banco, dele) = (st.banco.clone(), tenant.to_string());
    let recentes = tokio::task::spawn_blocking(move || match banco {
        Some(b) => b.carregar_do_tenant(&dele, RECENTES),
        None => Ok(Vec::new()),
    })
    .await
    .map_err(|e| Erro::Invalido(e.to_string()))?
    .map_err(|e| Erro::Invalido(e.to_string()))?;

    let mut buscas = Buscas {
        st,
        tenant,
        abertas: HashMap::new(),
    };
    let mut novas = Vec::new();
    for e in recentes
        .iter()
        .map(|g| &g.execucao)
        .filter(|e| nao_soube(e))
    {
        let ja = livro.paradas.contains(&e.id) || livro.perguntas.iter().any(|p| p.id == e.id);
        if ja || novas.iter().any(|n: &Pergunta| n.pergunta == e.tarefa) {
            continue;
        }
        let achadas = buscas.achadas(&e.dono, &e.tarefa).await?;
        for id in achadas.unwrap_or_default() {
            let Some(p) = pagina(st, tenant, &id).await? else {
                continue;
            };
            if depois_de(&p, e) && fala_disso(&e.tarefa, &inteira(&p)) {
                novas.push(Pergunta {
                    id: e.id.clone(),
                    dono: e.dono.clone(),
                    pergunta: e.tarefa.clone(),
                    pagina: id,
                    titulo: p.titulo,
                    falhou: None,
                });
                break;
            }
        }
    }

    let mut motivos = Vec::new();
    for p in &livro.perguntas {
        let motivo = match pagina(st, tenant, &p.pagina).await? {
            None => Some(Motivo::PaginaSumiu),
            Some(a) if !fala_disso(&p.pergunta, &inteira(&a)) => Some(Motivo::PaginaMudou),
            Some(_) => match buscas.achadas(&p.dono, &p.pergunta).await? {
                Some(a) if !a.contains(&p.pagina) => Some(Motivo::OutrosNaFrente),
                Some(_) => None,
                // Um lugar não respondeu: fica como estava.
                None => p.falhou,
            },
        };
        motivos.push((p.id.clone(), motivo));
    }

    // Relê: a pessoa pode ter mandado parar ou esquecer enquanto a busca rodava.
    mudar(&pasta, |l| {
        for (id, motivo) in motivos {
            if let Some(p) = l.perguntas.iter_mut().find(|p| p.id == id) {
                p.falhou = motivo;
            }
        }
        juntar(l, novas, livro.esquecimentos);
        let sobra = l.perguntas.len().saturating_sub(MAX_PERGUNTAS);
        l.perguntas.drain(..sobra);
        l.quando = Some(Utc::now());
    })
}

/// De madrugada, uma vez; se o computador fica desligado à noite, na primeira folga do dia.
fn esta_na_hora(ultima: Option<DateTime<Utc>>, agora: DateTime<Local>) -> bool {
    let horas = ultima.map_or(i64::MAX, |u| (agora.to_utc() - u).num_hours());
    horas >= 36 || (horas >= 18 && agora.hour() < 6)
}

fn parado(st: &ExecucoesState) -> bool {
    let (rodando, ultima) = atividade(st);
    !rodando && ultima.is_none_or(|u| (Utc::now() - u).num_minutes() >= PARADO_POR_MINUTOS)
}

pub async fn manter(st: ExecucoesState) {
    loop {
        tokio::time::sleep(CONFERE_A_CADA).await;
        let feito = match ler(&st.areas.cadernos.pasta_do_tenant(TENANT_LOCAL)) {
            Ok(l) if esta_na_hora(l.quando, Local::now()) && parado(&st) => {
                rodar(&st, TENANT_LOCAL).await
            }
            Ok(_) => Ok(()),
            Err(e) => Err(e),
        };
        if let Err(erro) = feito {
            tracing::warn!(%erro, "as perguntas respondidas não foram conferidas");
        }
    }
}

pub fn rotas(st: ExecucoesState) -> Router {
    Router::new()
        .route("/cerebro/perguntas", get(get_perguntas))
        .route("/cerebro/perguntas/rodar", post(post_rodar))
        .route("/cerebro/perguntas/:id", delete(delete_pergunta))
        .with_state(st)
}

fn situacao(st: &ExecucoesState, quem: &Identidade) -> Result<Json<Value>, Response> {
    let livro = ler(&st.areas.cadernos.pasta_do_tenant(&quem.tenant)).map_err(do_cerebro)?;
    let dele = livro.perguntas.iter().filter(|p| p.dono == quem.dono);
    let (falhas, certas): (Vec<_>, Vec<_>) = dele.partition(|p| p.falhou.is_some());
    Ok(Json(json!({
        "quando": livro.quando,
        "certas": certas.len(),
        "falhas": falhas.iter().map(|p| json!({
            "id": p.id,
            "pergunta": p.pergunta,
            "pagina": p.pagina,
            "titulo": p.titulo,
            "motivo": p.falhou,
        })).collect::<Vec<_>>(),
    })))
}

async fn get_perguntas(
    State(st): State<ExecucoesState>,
    quem: Identidade,
) -> Result<Json<Value>, Response> {
    situacao(&st, &quem)
}

async fn post_rodar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
) -> Result<Json<Value>, Response> {
    if !quem.pode_executar() {
        return Err(sem_permissao());
    }
    rodar(&st, &quem.tenant).await.map_err(do_cerebro)?;
    situacao(&st, &quem)
}

async fn delete_pergunta(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Rota(id): Rota<String>,
) -> Result<StatusCode, Response> {
    if !quem.pode_executar() {
        return Err(sem_permissao());
    }
    mudar(&st.areas.cadernos.pasta_do_tenant(&quem.tenant), |l| {
        let antes = l.perguntas.len();
        l.perguntas.retain(|p| p.id != id || p.dono != quem.dono);
        if l.perguntas.len() < antes {
            l.paradas.insert(id);
        }
    })
    .map_err(do_cerebro)?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod testes {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn roda_de_madrugada_ou_quando_passou_da_hora() {
        let as_ = |dia, hora| Local.with_ymd_and_hms(2026, 5, dia, hora, 0, 0).unwrap();
        assert!(esta_na_hora(None, as_(2, 15)));
        let ultima = Some(as_(1, 3).to_utc());
        assert!(!esta_na_hora(ultima, as_(1, 5)));
        assert!(!esta_na_hora(ultima, as_(1, 23)));
        assert!(esta_na_hora(ultima, as_(2, 1)));
        assert!(esta_na_hora(ultima, as_(2, 16)));
    }

    #[test]
    fn so_conta_como_resposta_o_que_tem_as_palavras_da_pergunta() {
        let p = "Qual o telefone da Marina Prado?";
        assert!(fala_disso(p, "O telefone da Marina Prado é 3333-0000"));
        assert!(!fala_disso(p, "A Marina viajou ontem"));
    }

    #[test]
    fn esquecer_tira_a_pergunta_com_o_nome() {
        let d = tempfile::tempdir().unwrap();
        let p = |id: &str, pergunta: &str| Pergunta {
            id: id.into(),
            dono: "d".into(),
            pergunta: pergunta.into(),
            pagina: "x".into(),
            titulo: "Sala".into(),
            falhou: None,
        };
        mudar(d.path(), |l| {
            l.perguntas = vec![p("1", "quem é Zuleica?"), p("2", "qual o prazo?")]
        })
        .unwrap();
        esquecer(d.path(), |t| t.contains("Zuleica")).unwrap();
        let bruto = std::fs::read_to_string(d.path().join(ARQUIVO)).unwrap();
        assert!(
            !bruto.contains("Zuleica") && bruto.contains("prazo"),
            "{bruto}"
        );
        // A rodada que começou antes do esquecer não traz a pergunta de volta.
        mudar(d.path(), |l| juntar(l, vec![p("1", "quem é Zuleica?")], 0)).unwrap();
        assert_eq!(ler(d.path()).unwrap().perguntas.len(), 1);
        // Duas rodadas juntas não repetem, e a parada não volta.
        mudar(d.path(), |l| {
            l.paradas.insert("3".into());
            let e = l.esquecimentos;
            juntar(
                l,
                vec![p("2", "qual o prazo?"), p("3", "a"), p("4", "b")],
                e,
            );
            let ids: Vec<_> = l.perguntas.iter().map(|p| p.id.as_str()).collect();
            assert_eq!(ids, ["2", "4"]);
        })
        .unwrap();
    }
}
