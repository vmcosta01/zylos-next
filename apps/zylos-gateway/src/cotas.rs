//! Cotas por tenant (fase F16, tarefa 16.7), além dos limites por bot e por empresa.
//!
//! - `max_simultaneas`: execuções de topo (subagentes não contam) rodando ao mesmo tempo
//!   (pendente ou rodando; esperar uma pessoa não ocupa vaga).
//! - `max_custo_diario_usd`: soma do custo das execuções do tenant criadas hoje (UTC),
//!   subagentes incluídos. Uma execução nova só começa se ainda sobra, e o que sobra vira o
//!   teto de custo dela.
//! - `max_sandboxes`: sandboxes da API `/sandboxes` vivos ao mesmo tempo (F25.1f; sem cota,
//!   vale o limite da instalação, `ZYLOS_SANDBOX_MAX_POR_TENANT`, padrão 5).
//!
//! Padrão para todos: `ZYLOS_COTA_SIMULTANEAS`, `ZYLOS_COTA_CUSTO_DIARIO_USD` e
//! `ZYLOS_COTA_SANDBOXES` (sem elas, sem
//! cota). Por tenant: `PUT /api/v1/cotas/:tenant` (quem administra a instalação), guardado em
//! `ZYLOS_COTAS_ARQUIVO`, senão `~/.zylos/cotas.json`. `GET /api/v1/cotas` mostra ao tenant a
//! cota e o uso dele.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Mutex, RwLock};

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, put},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::execucoes_api::ExecucoesState;
use crate::identidade::{Identidade, IdentidadeAdmin};

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cota {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_simultaneas: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_custo_diario_usd: Option<f64>,
    /// Sandboxes da API `/sandboxes` vivos ao mesmo tempo (F25.1f).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_sandboxes: Option<u32>,
}

impl Cota {
    /// Os campos desta cota, com os que faltam vindos de `padrao`.
    fn sobre(self, padrao: Cota) -> Cota {
        Cota {
            max_simultaneas: self.max_simultaneas.or(padrao.max_simultaneas),
            max_custo_diario_usd: self.max_custo_diario_usd.or(padrao.max_custo_diario_usd),
            max_sandboxes: self.max_sandboxes.or(padrao.max_sandboxes),
        }
    }
}

/// Quanto o tenant usa agora.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub struct Uso {
    pub simultaneas: u32,
    pub custo_hoje_usd: f64,
}

pub struct Cotas {
    arquivo: PathBuf,
    padrao: Cota,
    por_tenant: RwLock<BTreeMap<String, Cota>>,
    /// Conferir a cota e pôr a execução no mapa sem outra passar no meio.
    pub trava: Mutex<()>,
}

impl std::fmt::Debug for Cotas {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Cotas")
            .field("padrao", &self.padrao)
            .finish()
    }
}

impl Cotas {
    pub fn novo(arquivo: impl Into<PathBuf>, padrao: Cota) -> Self {
        let arquivo = arquivo.into();
        let por_tenant = std::fs::read_to_string(&arquivo)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        Cotas {
            arquivo,
            padrao,
            por_tenant: RwLock::new(por_tenant),
            trava: Mutex::new(()),
        }
    }

    pub fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Self {
        let arquivo = ambiente("ZYLOS_COTAS_ARQUIVO")
            .filter(|v| !v.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| zylos_pensar::casa_zylos(ambiente).join("cotas.json"));
        let padrao = Cota {
            max_simultaneas: ambiente("ZYLOS_COTA_SIMULTANEAS")
                .and_then(|v| v.trim().parse().ok())
                .filter(|n| *n > 0),
            max_custo_diario_usd: ambiente("ZYLOS_COTA_CUSTO_DIARIO_USD")
                .and_then(|v| v.trim().parse().ok())
                .filter(|n: &f64| n.is_finite() && *n > 0.0),
            max_sandboxes: ambiente("ZYLOS_COTA_SANDBOXES").and_then(|v| v.trim().parse().ok()),
        };
        Self::novo(arquivo, padrao)
    }

    /// A cota que vale para o tenant.
    pub fn da(&self, tenant: &str) -> Cota {
        self.por_tenant
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .get(tenant)
            .copied()
            .unwrap_or_default()
            .sobre(self.padrao)
    }

    pub fn definir(&self, tenant: &str, cota: Cota) -> Result<(), String> {
        let mut g = self.por_tenant.write().unwrap_or_else(|e| e.into_inner());
        if cota == Cota::default() {
            g.remove(tenant);
        } else {
            g.insert(tenant.to_string(), cota);
        }
        let texto = serde_json::to_string_pretty(&*g).map_err(|e| e.to_string())?;
        if let Some(p) = self.arquivo.parent() {
            std::fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
        }
        let tmp = self.arquivo.with_extension("json.novo");
        std::fs::write(&tmp, texto)
            .and_then(|_| std::fs::rename(&tmp, &self.arquivo))
            .map_err(|e| format!("{}: {e}", self.arquivo.display()))
    }
}

/// O uso do tenant agora, pelas execuções em memória.
pub fn uso(st: &ExecucoesState, tenant: &str) -> Uso {
    let hoje = chrono::Utc::now().date_naive();
    let mut u = Uso::default();
    for e in st.execucoes.iter() {
        let Ok(x) = e.value().execucao.lock() else {
            continue;
        };
        if x.tenant != tenant {
            continue;
        }
        // As que esperam uma pessoa (aprovação, resposta) também ocupam vaga: senão um tenant
        // acumula execuções paradas sem teto (F16, auditoria).
        if x.pai_id.is_none() && !x.estado.terminou() {
            u.simultaneas += 1;
        }
        if x.criada_em.date_naive() == hoje {
            u.custo_hoje_usd += x.gasto.custo_usd.unwrap_or(0.0);
        }
    }
    // F16 (auditoria): as execuções de hoje que já saíram da memória (o mapa guarda no máximo
    // 500, de todos os tenants) também contam; senão bastava rodar muitas baratas para apagar
    // as caras da conta.
    if let Some(b) = &st.banco {
        let inicio = hoje
            .and_hms_opt(0, 0, 0)
            .map(|d| d.and_utc())
            .unwrap_or_else(chrono::Utc::now);
        match b.custos_desde(tenant, inicio) {
            Ok(v) => {
                for (id, custo) in v {
                    if !st.execucoes.contains_key(&id) {
                        u.custo_hoje_usd += custo;
                    }
                }
            }
            Err(e) => tracing::warn!(erro = %e, "custo do dia no banco ilegível"),
        }
    }
    u
}

/// Que vaga a execução ocupa (43.7): o trabalho automático deixa a última vaga da cota para a pessoa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Vaga {
    /// Pedido de uma pessoa (chat, API, coordenador respondendo).
    #[default]
    Pessoa,
    /// Trabalho que ninguém está esperando agora (conversas abertas pelo coordenador,
    /// avaliação, porta do GitHub).
    Automatica,
}

/// Pode começar mais uma? `Ok(Some(r))`: sim, com no máximo `r` dólares; `Ok(None)`: sim,
/// sem teto do tenant; `Err`: o motivo.
pub fn conferir(cota: Cota, uso: Uso, subagente: bool, vaga: Vaga) -> Result<Option<f64>, String> {
    if let Some(m) = cota.max_simultaneas {
        // O automático deixa a última vaga livre para a pessoa (com cota 1 não há o que reservar).
        let limite = match vaga {
            Vaga::Pessoa => m,
            Vaga::Automatica => m.saturating_sub(1).max(1),
        };
        if !subagente && uso.simultaneas >= limite {
            let reserva = if limite < m {
                "; a última vaga fica para pedido de pessoa"
            } else {
                ""
            };
            return Err(format!(
                "o tenant já tem {} execuções rodando (cota: {m}){reserva}",
                uso.simultaneas
            ));
        }
    }
    match cota.max_custo_diario_usd {
        None => Ok(None),
        Some(m) if uso.custo_hoje_usd >= m => Err(format!(
            "o tenant já gastou US$ {:.4} hoje (cota diária: US$ {m:.4})",
            uso.custo_hoje_usd
        )),
        Some(m) => Ok(Some(m - uso.custo_hoje_usd)),
    }
}

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/cotas", get(get_cotas))
        .route("/cotas/:tenant", put(put_cota))
}

async fn get_cotas(State(st): State<ExecucoesState>, quem: Identidade) -> Response {
    let cota = st.seguranca.cotas.da(&quem.tenant);
    Json(json!({
        "tenant": quem.tenant,
        "cota": cota,
        "uso": uso(&st, &quem.tenant),
    }))
    .into_response()
}

async fn put_cota(
    State(st): State<ExecucoesState>,
    _quem: IdentidadeAdmin,
    Path(tenant): Path<String>,
    Json(c): Json<Cota>,
) -> Response {
    let ruim = |m: &str| (StatusCode::BAD_REQUEST, Json(json!({ "error": m }))).into_response();
    if tenant.trim().is_empty() || tenant.len() > 128 {
        return ruim("tenant vazio ou grande demais");
    }
    if c.max_simultaneas == Some(0) {
        return ruim("max_simultaneas precisa ser maior que zero (ou fora, para sem cota)");
    }
    if c.max_custo_diario_usd
        .is_some_and(|v| !v.is_finite() || v <= 0.0)
    {
        return ruim("max_custo_diario_usd precisa ser maior que zero (ou fora, para sem cota)");
    }
    match st.seguranca.cotas.definir(&tenant, c) {
        Ok(()) => Json(json!({ "tenant": tenant, "cota": st.seguranca.cotas.da(&tenant) }))
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e })),
        )
            .into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conferir_simultaneas_e_custo() {
        let cota = Cota {
            max_simultaneas: Some(2),
            max_custo_diario_usd: Some(1.0),
            ..Default::default()
        };
        let u = |s, c| Uso {
            simultaneas: s,
            custo_hoje_usd: c,
        };
        let (p, a) = (Vaga::Pessoa, Vaga::Automatica);
        assert_eq!(conferir(cota, u(0, 0.25), false, a), Ok(Some(0.75)));
        // 43.7: com 1 das 2 vagas ocupada, o automático espera e a pessoa ainda começa.
        assert!(conferir(cota, u(1, 0.0), false, a).is_err());
        assert_eq!(conferir(cota, u(1, 0.0), false, p), Ok(Some(1.0)));
        assert!(
            conferir(cota, u(2, 0.0), false, p).is_err(),
            "a cota vale para todos"
        );
        let uma = Cota {
            max_simultaneas: Some(1),
            ..Default::default()
        };
        assert_eq!(
            conferir(uma, u(0, 0.0), false, a),
            Ok(None),
            "cota 1 não reserva"
        );
        assert_eq!(
            conferir(cota, u(3, 0.0), true, a),
            Ok(Some(1.0)),
            "subagente não ocupa vaga"
        );
        assert!(
            conferir(cota, u(0, 1.0), true, p).is_err(),
            "custo vale para todos"
        );
        assert_eq!(conferir(Cota::default(), u(99, 99.0), false, a), Ok(None));
    }

    #[test]
    fn cota_do_tenant_vence_o_padrao_e_fica_no_arquivo() {
        let d = tempfile::tempdir().unwrap();
        let arq = d.path().join("cotas.json");
        let padrao = Cota {
            max_simultaneas: Some(5),
            max_custo_diario_usd: None,
            ..Default::default()
        };
        let c = Cotas::novo(&arq, padrao);
        assert_eq!(c.da("acme"), padrao);
        c.definir(
            "acme",
            Cota {
                max_simultaneas: None,
                max_custo_diario_usd: Some(2.0),
                ..Default::default()
            },
        )
        .unwrap();
        let esperado = Cota {
            max_simultaneas: Some(5),
            max_custo_diario_usd: Some(2.0),
            ..Default::default()
        };
        assert_eq!(c.da("acme"), esperado);
        assert_eq!(Cotas::novo(&arq, padrao).da("acme"), esperado, "relido");
        c.definir("acme", Cota::default()).unwrap();
        assert_eq!(Cotas::novo(&arq, padrao).da("acme"), padrao);
    }
}
