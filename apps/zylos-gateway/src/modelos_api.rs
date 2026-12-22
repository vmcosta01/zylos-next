//! `GET /api/v1/modelos?bot=nome` — a lista única de modelos para o seletor do chat (F37.23).
//!
//! Junta os modelos de todos os provedores com chave pronta (perguntando a cada um, em
//! paralelo, com o resultado guardado por 10 minutos), os do bot (principal e reservas) e o
//! preço de cada um quando a tabela do operador (`ZYLOS_PRECOS_FILE`) tem. Provedor que não
//! responde não derruba a lista: vai para `falhas` e o modelo padrão dele, se houver, entra.
//!
//! Nunca devolve chave nenhuma, só nomes.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use axum::extract::{Query, State};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::json;
use zylos_pensar::raciocinio::NivelRaciocinio;

use crate::bots_api::{ambiente, BotsState};
use crate::identidade::Identidade;

/// Quanto a lista de um provedor fica guardada.
const VALIDADE: Duration = Duration::from_secs(600);
/// Quanto se espera por um provedor antes de seguir sem ele.
const ESPERA: Duration = Duration::from_secs(8);
/// Mais modelos que isto por provedor: o resto fica de fora (OpenRouter tem centenas).
pub const MAX_POR_PROVEDOR: usize = 300;

#[derive(Debug, Deserialize)]
pub struct Consulta {
    #[serde(default)]
    bot: Option<String>,
}

/// Um modelo na lista.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ItemModelo {
    /// O que vai em `modelo` no `executar`: `"provedor/modelo"`.
    pub alvo: String,
    pub provedor: String,
    pub modelo: String,
    /// Dólares por milhão de tokens (entrada, saída), quando a tabela do operador tem.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entrada_por_milhao_usd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub saida_por_milhao_usd: Option<f64>,
    /// É o principal do bot consultado.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub do_bot: bool,
    /// Está nas reservas do bot consultado.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub reserva: bool,
}

/// Por provedor: quando foi lido e o que veio (a lista ou o motivo da falha).
type Guardadas = Mutex<HashMap<String, (Instant, Result<Vec<String>, String>)>>;

fn guardadas() -> &'static Guardadas {
    static G: OnceLock<Guardadas> = OnceLock::new();
    G.get_or_init(Default::default)
}

/// A falha também fica guardada, por menos tempo: provedor fora do ar não segura cada
/// abertura do chat por 8 segundos.
const VALIDADE_FALHA: Duration = Duration::from_secs(60);

async fn modelos_do_provedor(st: &BotsState, nome: &str) -> Result<Vec<String>, String> {
    guardada_ou(nome, || async {
        let r = tokio::time::timeout(
            ESPERA,
            zylos_pensar::listar_modelos(&st.cfg, &st.cliente, &ambiente, nome),
        )
        .await;
        match r {
            Ok(Ok(m)) => {
                // Na ordem do catálogo (os provedores põem os mais novos primeiro), sem
                // repetidos.
                let mut vistos = std::collections::HashSet::new();
                Ok(m.into_iter()
                    .filter(|x| crate::execucoes_api::alvo_de_modelo_valido(x))
                    .filter(|x| vistos.insert(x.clone()))
                    .take(MAX_POR_PROVEDOR)
                    .collect::<Vec<_>>())
            }
            Ok(Err(e)) => Err(e.to_string()),
            Err(_) => Err(format!("não respondeu em {} s", ESPERA.as_secs())),
        }
    })
    .await
}

/// A lista guardada do provedor, se ainda vale; senão pergunta com `buscar`. Várias telas
/// abrindo juntas com a lista vencida fazem uma pergunta só ao provedor (F62.7).
async fn guardada_ou<F, Fut>(nome: &str, buscar: F) -> Result<Vec<String>, String>
where
    F: Fn() -> Fut,
    Fut: std::future::Future<Output = Result<Vec<String>, String>>,
{
    static EM_VOO: OnceLock<zylos_ferramentas::em_voo::EmVoo<String, Result<Vec<String>, String>>> =
        OnceLock::new();
    let guardada = || {
        let g = guardadas().lock().unwrap_or_else(|e| e.into_inner());
        let (quando, r) = g.get(nome)?;
        let validade = if r.is_ok() { VALIDADE } else { VALIDADE_FALHA };
        (quando.elapsed() < validade).then(|| r.clone())
    };
    if let Some(r) = guardada() {
        return r;
    }
    EM_VOO
        .get_or_init(Default::default)
        .obter(nome.to_string(), || async {
            // Quem esperava a busca anterior terminar já acha a lista nova guardada.
            if let Some(r) = guardada() {
                return r;
            }
            let r = buscar().await;
            guardadas()
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(nome.to_string(), (Instant::now(), r.clone()));
            r
        })
        .await
}

/// `"provedor/modelo"` do bot, como o `executar` entende.
fn alvo(provedor: &str, modelo: &str) -> String {
    format!("{provedor}/{modelo}")
}

/// Monta a lista: modelos por provedor (na ordem do catálogo), o do bot e as reservas
/// marcados, preço quando há. Separado para os testes.
pub fn montar_lista(
    por_provedor: &[(String, Vec<String>)],
    do_bot: Option<&str>,
    reservas: &[String],
    precos: &crate::precos::Precos,
) -> Vec<ItemModelo> {
    let mut vistos: BTreeMap<String, ()> = BTreeMap::new();
    let mut lista = Vec::new();
    let mut por: Vec<(String, Vec<String>)> = por_provedor.to_vec();
    // O do bot e as reservas entram mesmo que o provedor não tenha listado (lista curta,
    // modelo escondido, provedor fora do ar).
    for a in do_bot
        .into_iter()
        .chain(reservas.iter().map(String::as_str))
    {
        if let Some((p, Some(m))) = zylos_pensar::bots::separar_alvo(a) {
            match por.iter_mut().find(|(n, _)| *n == p) {
                Some((_, ms)) if !ms.contains(&m) => ms.insert(0, m),
                Some(_) => {}
                None => por.push((p, vec![m])),
            }
        }
    }
    for (p, ms) in &por {
        for m in ms {
            let a = alvo(p, m);
            if vistos.insert(a.clone(), ()).is_some() {
                continue;
            }
            let preco = precos.preco(p, m);
            lista.push(ItemModelo {
                do_bot: do_bot == Some(a.as_str()),
                reserva: reservas.iter().any(|r| r.trim() == a),
                alvo: a,
                provedor: p.clone(),
                modelo: m.clone(),
                entrada_por_milhao_usd: preco.map(|x| x.entrada_por_milhao_usd),
                saida_por_milhao_usd: preco.map(|x| x.saida_por_milhao_usd),
            });
        }
    }
    lista
}

/// `GET /api/v1/modelos?bot=nome`.
pub async fn get_modelos_todos(
    State(st): State<BotsState>,
    _quem: Identidade,
    Query(q): Query<Consulta>,
) -> Response {
    let cfg = st.cfg.clone();
    let bot = q
        .bot
        .filter(|b| zylos_pensar::bots::nome_valido(b))
        .map(|b| (b, cfg.pasta_bots.clone()));
    // Disco e arquivo de chaves fora do executor async.
    let lido = tokio::task::spawn_blocking(move || {
        let provedores = zylos_pensar::listar_provedores(&cfg, &ambiente).unwrap_or_default();
        let bot = bot.and_then(|(b, pasta)| zylos_pensar::bots::carregar(&pasta, &b).ok());
        (provedores, bot)
    })
    .await;
    let Ok((provedores, bot)) = lido else {
        return Json(json!({"modelos": [], "falhas": [], "niveis": niveis()})).into_response();
    };
    let prontos: Vec<_> = provedores.into_iter().filter(|p| p.chave_pronta).collect();
    let respostas = futures_util::future::join_all(prontos.iter().map(|p| {
        let st = &st;
        async move { (p, modelos_do_provedor(st, &p.nome).await) }
    }))
    .await;
    let mut por_provedor = Vec::new();
    let mut falhas = Vec::new();
    for (p, r) in respostas {
        match r {
            Ok(m) => por_provedor.push((p.nome.clone(), m)),
            Err(motivo) => {
                falhas.push(json!({"provedor": p.nome, "motivo": motivo}));
                por_provedor.push((
                    p.nome.clone(),
                    p.modelo_padrao.clone().into_iter().collect(),
                ));
            }
        }
    }
    let padrao_de = |prov: &str| {
        prontos
            .iter()
            .find(|p| p.nome == prov)
            .and_then(|p| p.modelo_padrao.clone())
    };
    let (do_bot, reservas, raciocinio) = match &bot {
        Some(b) => {
            let m = b.modelo.clone().or_else(|| padrao_de(&b.provedor));
            (
                m.map(|m| alvo(&b.provedor, &m)),
                b.agente.modelos.reserva.clone(),
                b.agente.modelos.raciocinio,
            )
        }
        None => (None, Vec::new(), None),
    };
    let lista = montar_lista(&por_provedor, do_bot.as_deref(), &reservas, &st.precos);
    Json(json!({
        "modelos": lista,
        "falhas": falhas,
        "niveis": niveis(),
        "bot": bot.as_ref().map(|_| json!({
            "modelo": do_bot,
            "raciocinio": raciocinio.map(NivelRaciocinio::chave),
        })),
    }))
    .into_response()
}

fn niveis() -> Vec<serde_json::Value> {
    NivelRaciocinio::TODOS
        .iter()
        .map(|n| json!({"chave": n.chave(), "rotulo": n.rotulo()}))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn telas_juntas_perguntam_uma_vez_ao_provedor() {
        let perguntas = std::sync::atomic::AtomicUsize::new(0);
        let buscar = || async {
            perguntas.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            tokio::time::sleep(Duration::from_millis(50)).await;
            Ok(vec!["m1".to_string()])
        };
        let nome = "provedor-do-teste-em-voo";
        let (a, b, c) = tokio::join!(
            guardada_ou(nome, buscar),
            guardada_ou(nome, buscar),
            guardada_ou(nome, buscar)
        );
        assert_eq!(perguntas.load(std::sync::atomic::Ordering::SeqCst), 1);
        assert_eq!(a, Ok(vec!["m1".to_string()]));
        assert_eq!((a.clone(), a), (b, c));
        // Depois, a lista guardada responde sem perguntar de novo.
        assert!(guardada_ou(nome, buscar).await.is_ok());
        assert_eq!(perguntas.load(std::sync::atomic::Ordering::SeqCst), 1);
    }

    #[test]
    fn lista_junta_provedores_bot_e_precos() {
        let precos = crate::precos::Precos::de_json(
            r#"{"modelos":{"claude-opus-5-5":{"entrada_por_milhao_usd":4.0,"saida_por_milhao_usd":20.0}}}"#,
        )
        .unwrap();
        let por = vec![
            (
                "anthropic".to_string(),
                vec![
                    "claude-opus-5-5".to_string(),
                    "claude-haiku-5-5".to_string(),
                ],
            ),
            (
                "ghostcli".to_string(),
                vec!["z-ai/glm-5.3-flash".to_string()],
            ),
        ];
        let reservas = vec!["ollama/qwen3:8b".to_string()];
        let l = montar_lista(&por, Some("anthropic/claude-opus-5-5"), &reservas, &precos);
        let alvos: Vec<&str> = l.iter().map(|i| i.alvo.as_str()).collect();
        assert_eq!(
            alvos,
            [
                "anthropic/claude-opus-5-5",
                "anthropic/claude-haiku-5-5",
                "ghostcli/z-ai/glm-5.3-flash",
                "ollama/qwen3:8b"
            ]
        );
        assert!(l[0].do_bot && !l[0].reserva);
        assert_eq!(l[0].entrada_por_milhao_usd, Some(4.0));
        assert_eq!(l[1].entrada_por_milhao_usd, None);
        assert!(l[3].reserva);
        assert_eq!(l[2].modelo, "z-ai/glm-5.3-flash");
    }

    #[test]
    fn modelo_do_bot_fora_da_lista_entra_primeiro() {
        let por = vec![("openai".to_string(), vec!["gpt-a".to_string()])];
        let l = montar_lista(&por, Some("openai/gpt-escondido"), &[], &Default::default());
        assert_eq!(l[0].alvo, "openai/gpt-escondido");
        assert!(l[0].do_bot);
        assert_eq!(l.len(), 2);
    }
}
