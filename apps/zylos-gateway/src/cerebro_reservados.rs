//! F110.4: os clientes que não saem deste computador.
//!
//! - `GET /api/v1/cerebro/clientes` diz quais são, em `reservados`.
//! - `POST /api/v1/cerebro/clientes/reservar` `{cliente, reservado}` liga e desliga.
//!
//! A lista fica na pasta do caderno, em `.zylos/reservados.json`. O que ela protege (o nome, os
//! apelidos e os números das páginas do cliente) vai para [`zylos_egress::reservado`], que barra
//! o envio a modelo de fora. Cada execução nova relê tudo: um apelido escrito agora já vale.
#![allow(
    clippy::result_large_err,
    reason = "o Err já é a resposta HTTP pronta, devolvida uma vez"
)]

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use axum::extract::State;
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use zylos_cerebro::Erro;
use zylos_egress::reservado;

use crate::caderno_api::{do_cerebro, falhou, sem_permissao, Cadernos};
use crate::execucoes_api::{Areas, ExecucoesState};
use crate::identidade::{Identidade, PASTA_TENANTS};

const ARQUIVO: &str = ".zylos/reservados.json";

static MUDANDO: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub(crate) fn ler(pasta: &Path) -> Result<BTreeSet<String>, Erro> {
    match std::fs::read(pasta.join(ARQUIVO)) {
        Ok(b) => serde_json::from_slice(&b).map_err(|e| Erro::Invalido(format!("{ARQUIVO}: {e}"))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(BTreeSet::new()),
        Err(e) => Err(e.into()),
    }
}

/// Muda a lista com `muda`.
pub(crate) fn mudar(pasta: &Path, muda: impl FnOnce(&mut BTreeSet<String>)) -> Result<(), Erro> {
    let _vez = MUDANDO
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let antes = ler(pasta)?;
    let mut lista = antes.clone();
    muda(&mut lista);
    if lista == antes {
        return Ok(());
    }
    gravar(&pasta.join(ARQUIVO), &json!(lista))
}

/// Grava um arquivo do `.zylos` do caderno por inteiro ou deixa o que estava.
pub(crate) fn gravar(destino: &Path, conteudo: &Value) -> Result<(), Erro> {
    let dir = destino.parent().unwrap_or(destino);
    std::fs::create_dir_all(dir)?;
    let mut t = tempfile::NamedTempFile::new_in(dir)?;
    std::io::Write::write_all(&mut t, conteudo.to_string().as_bytes())?;
    t.as_file().sync_all()?;
    t.persist(destino).map_err(|e| Erro::Arquivo(e.error))?;
    Ok(())
}

/// Põe em vigor a lista de um tenant. Lê arquivos: chamar fora das threads do servidor.
pub(crate) fn valer(cadernos: &Cadernos, tenant: &str) -> Result<(), Erro> {
    // Uma de cada vez: quem leu a lista antes de uma marca nova não pode valer por último.
    static VALENDO: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _vez = VALENDO.lock().unwrap_or_else(|e| e.into_inner());
    let pasta = cadernos.pasta_do_tenant(tenant);
    let lista = ler(&pasta)?;
    let mut citacoes: Vec<String> = lista.iter().cloned().collect();
    if !lista.is_empty() {
        // Se as páginas não abrem, valem os nomes e o que já valia.
        let clientes = cadernos
            .conhecidos(tenant)
            .inspect_err(|_| reservado::somar(tenant, &citacoes))?;
        citacoes.extend(lista.iter().flat_map(|c| clientes.jeitos_de_citar(c)));
    }
    reservado::definir(tenant, &citacoes);
    // O que a partida pôs no lugar, sem saber o nome do tenant, já não vale.
    reservado::definir(&da_partida(&pasta), &[]);
    Ok(())
}

fn da_partida(pasta: &Path) -> String {
    format!("pasta:{}", pasta.display())
}

/// Na partida, as listas de todos os tenants.
pub(crate) fn valer_todas(cadernos: &Cadernos) {
    let local = cadernos.pasta_do_tenant(zylos_agente::TENANT_LOCAL);
    let pastas: Vec<PathBuf> = std::fs::read_dir(local.join(PASTA_TENANTS))
        .map(|d| d.flatten().map(|i| i.path()).collect())
        .unwrap_or_default();
    // O nome de um tenant não sai da pasta dele: até a primeira execução dele, valem os nomes.
    for pasta in pastas {
        match ler(&pasta) {
            Ok(l) if l.is_empty() => {}
            Ok(l) => {
                let nomes: Vec<String> = l.into_iter().collect();
                reservado::definir(&da_partida(&pasta), &nomes);
            }
            Err(e) => tracing::error!(erro = %e, "não li os clientes que não saem do computador"),
        }
    }
    if let Err(e) = valer(cadernos, zylos_agente::TENANT_LOCAL) {
        tracing::error!(erro = %e, "não li os clientes que não saem do computador");
    }
}

pub fn rotas() -> Router<ExecucoesState> {
    Router::new().route(
        "/cerebro/clientes/reservar",
        axum::routing::post(post_reservar),
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reserva {
    cliente: String,
    reservado: bool,
}

async fn post_reservar(
    State(st): State<Areas>,
    quem: Identidade,
    Json(p): Json<Reserva>,
) -> Result<Json<Value>, axum::response::Response> {
    if !quem.pode_executar() {
        return Err(sem_permissao());
    }
    let feito = tokio::task::spawn_blocking(move || {
        let c = &st.cadernos;
        let pasta = c.pasta_do_tenant(&quem.tenant);
        // Desmarcar vale também para quem já não tem página.
        if p.reservado && !c.do_tenant(&quem.tenant)?.clientes()?.contains(&p.cliente) {
            return Err(Erro::NaoExiste(format!("cliente {}", p.cliente)));
        }
        mudar(&pasta, |lista| {
            if p.reservado {
                lista.insert(p.cliente);
            } else {
                lista.remove(&p.cliente);
            }
        })?;
        valer(c, &quem.tenant)?;
        ler(&pasta)
    });
    let lista = feito
        .await
        .map_err(|e| falhou(&e.to_string()))?
        .map_err(do_cerebro)?;
    Ok(Json(json!({ "reservados": lista })))
}

#[cfg(test)]
#[path = "cerebro_reservados/testes.rs"]
mod testes;
