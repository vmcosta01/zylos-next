//! Rastro e custo das execuções do agente (fase F5).
//!
//! - `GET /api/v1/execucoes/:id/rastro` → spans da execução (convenções GenAI do OpenTelemetry)
//! - `GET /api/v1/execucoes/:id/rastro/otlp` → o mesmo rastro no formato OTLP/HTTP JSON
//! - `GET /api/v1/execucoes/:id/economia` → bytes produzidos e enviados por ferramenta (44.7) e se
//!   dividir entre ajudantes valeu (104.3)
//! - `GET /api/v1/execucoes/:id/contexto/:chave?a_partir_de=N` → a saída guardada `<<ccr:chave>>`
//!   desta execução, inteira e em ordem, uma página por vez (57.9)
//! - `GET /api/v1/rastro/otlp/estado` → a fila de envio ao coletor OTLP: na fila, enviados, falhas
//!   e descartes; `null` sem exportador (F46.5)
//! - `GET /api/v1/custos?dias=7&bot=x` → custo e tokens por bot, dia, modelo e ferramenta
//! - `GET /api/v1/fatos/:bot` → fatos do projeto que a F52 aprendeu para o bot (52.1)
//! - `DELETE /api/v1/fatos/:bot/:id` → esquece um fato; ele não é reaprendido (52.1)
//! - `GET /api/v1/fatos/:bot/historico[?as_of=<RFC 3339>]` → fatos que valem agora ou que
//!   valiam no instante pedido (grafo bitemporal, F39.62)

use std::collections::BTreeMap;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get};
use axum::{Json, Router};
use chrono::{DateTime, Duration, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use zylos_agente::{rastro, Execucao, TipoPasso};

use crate::execucoes_api::{problema_simples, ExecucoesState};
use crate::identidade::Identidade;

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/execucoes/:id/rastro", get(get_rastro))
        .route("/execucoes/:id/rastro/otlp", get(get_rastro_otlp))
        .route("/rastro/otlp/estado", get(get_rastro_otlp_estado))
        .route("/execucoes/:id/economia", get(get_economia))
        .route("/execucoes/:id/contexto/:chave", get(get_contexto))
        .route("/execucoes/:id/trajetoria", get(get_trajetoria))
        .route("/custos", get(get_custos))
        .route("/fatos/:bot", get(get_fatos))
        .route("/fatos/:bot/:id", delete(delete_fato))
        .route("/fatos/:bot/historico", get(get_historico))
}

/// F46.5: como vai a fila de envios OTLP; `null` sem exportador configurado, que é o normal.
/// Os contadores são da instalação, sem dado de execução: basta estar identificado.
async fn get_rastro_otlp_estado(State(s): State<ExecucoesState>, quem: Identidade) -> Response {
    let _ = quem;
    Json(s.otlp.as_ref().map(|fila| fila.estado())).into_response()
}

/// A execução, se `quem` pode vê-la (de outro tenant é como se não existisse).
fn copia(st: &ExecucoesState, quem: &Identidade, id: &str) -> Option<Execucao> {
    let entrada = crate::execucoes_api::visivel(st, quem, id)?;
    entrada.mostrar()
}

fn nao_achou(id: &str) -> Response {
    problema_simples(
        StatusCode::NOT_FOUND,
        "execucao-inexistente",
        "Execução não existe",
        format!("nenhuma execução com id {id}"),
    )
}

async fn get_rastro(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    let Some(e) = copia(&st, &quem, &id) else {
        return nao_achou(&id);
    };
    let spans = rastro::spans(&e);
    Json(json!({
        "execucao_id": e.id,
        "trace_id": rastro::trace_id(&e.id),
        "spans": spans,
    }))
    .into_response()
}

/// `GET /execucoes/:id/trajetoria?desde=&ate=&tipo=&ferramenta=&so_erros=&limite=` (F40.2): a
/// trajetória crua por fatia, para o otimizador do harness ler o que aconteceu.
async fn get_trajetoria(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
    Query(f): Query<rastro::Fatia>,
) -> Response {
    let Some(e) = copia(&st, &quem, &id) else {
        return nao_achou(&id);
    };
    Json(rastro::eventos(&e, &f)).into_response()
}

/// 44.7: economia por ferramenta e subagente; 104.3: se dividir entre ajudantes valeu.
async fn get_economia(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    let Some(e) = copia(&st, &quem, &id) else {
        return nao_achou(&id);
    };
    let filhas: Vec<Execucao> = e
        .passos
        .iter()
        .filter_map(|p| copia(&st, &quem, &p.ferramenta()?.execucao_filha?))
        .collect();
    let mut v = json!(zylos_agente::economia_ferramentas::relatorio(&e));
    v["divisao"] = json!(zylos_agente::divisao::medir(&e, &filhas));
    Json(v).into_response()
}

#[derive(Deserialize)]
struct PaginaContexto {
    #[serde(default)]
    a_partir_de: usize,
}

/// Tamanho da página de `GET /execucoes/:id/contexto/:chave`.
const PAGINA_CONTEXTO: usize = 20_000;

/// 57.9: uma página da saída guardada `<<ccr:chave>>`, só se a chave aparece nesta execução
/// (chave de outra execução ou desconhecida = 404, nunca outra saída).
async fn get_contexto(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((id, chave)): Path<(String, String)>,
    Query(q): Query<PaginaContexto>,
) -> Response {
    use zylos_agente::ccr::{self, Deposito};
    let Some(e) = copia(&st, &quem, &id) else {
        return nao_achou(&id);
    };
    let marca = ccr::marcador(&chave);
    let citada = e.mensagens.iter().any(|m| {
        serde_json::to_string(m)
            .map(|t| t.contains(&marca))
            .unwrap_or(false)
    });
    let texto = citada
        .then(|| st.deposito_ccr.ler_em(&chave, std::time::Instant::now()))
        .flatten();
    let Some(texto) = texto else {
        return problema_simples(
            StatusCode::NOT_FOUND,
            "contexto-inexistente",
            "Saída não guardada",
            format!("a execução {id} não tem a saída {marca} guardada (chave errada ou expirou)"),
        );
    };
    match ccr::pagina_bytes(&texto, q.a_partir_de, PAGINA_CONTEXTO) {
        Ok(p) => p.into_response(),
        Err(m) => problema_simples(
            StatusCode::BAD_REQUEST,
            "pagina-invalida",
            "Página inválida",
            m,
        ),
    }
}

async fn get_rastro_otlp(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    let Some(e) = copia(&st, &quem, &id) else {
        return nao_achou(&id);
    };
    Json(rastro::otlp_json(&e, "zylos")).into_response()
}

#[derive(Debug, Deserialize)]
struct FiltroCustos {
    dias: Option<i64>,
    bot: Option<String>,
}

#[derive(Default)]
struct Soma {
    custo: f64,
    execucoes: u64,
    chamadas: u64,
    erros: u64,
    entrada: u64,
    saida: u64,
    segundos: f64,
}

fn tabela(m: BTreeMap<String, Soma>, chave: &str, por_custo: bool) -> Vec<Value> {
    let mut v: Vec<(String, Soma)> = m.into_iter().collect();
    if por_custo {
        v.sort_by(|a, b| b.1.custo.total_cmp(&a.1.custo).then(a.0.cmp(&b.0)));
    }
    v.into_iter()
        .map(|(k, s)| {
            json!({
                chave: k,
                "custo_usd": s.custo,
                "execucoes": s.execucoes,
                "chamadas": s.chamadas,
                "erros": s.erros,
                "tokens_entrada": s.entrada,
                "tokens_saida": s.saida,
                "segundos": s.segundos,
            })
        })
        .collect()
}

/// F39.71: o trabalho que um agente pediu não entra na conta da pessoa.
fn quem_pediu(e: &Execucao) -> &'static str {
    if e.aninhada || e.pai_id.is_some() {
        "subagente"
    } else {
        "pessoa"
    }
}

/// Soma o gasto das execuções criadas desde `desde` (puro, para testar).
pub fn custos(execucoes: &[Execucao], desde: DateTime<Utc>) -> Value {
    let mut por_bot: BTreeMap<String, Soma> = BTreeMap::new();
    let mut por_dia: BTreeMap<String, Soma> = BTreeMap::new();
    let mut por_modelo: BTreeMap<String, Soma> = BTreeMap::new();
    let mut por_ferramenta: BTreeMap<String, Soma> = BTreeMap::new();
    let mut por_quem: BTreeMap<String, Soma> = BTreeMap::new();
    let mut total = Soma::default();
    // F40.13: falsas conclusões (disse que terminou sem verificar), no total e por bot.
    let mut conclusoes = zylos_agente::conclusao::Placar::default();
    let mut conclusoes_bot: BTreeMap<String, zylos_agente::conclusao::Placar> = BTreeMap::new();
    // F70.8: vitórias limpas e sujas; a suja não conta como vitória.
    let mut vitorias = zylos_agente::julgamento::trapaca::Placar::default();
    for e in execucoes.iter().filter(|e| e.criada_em >= desde) {
        conclusoes.somar(e);
        vitorias.somar(e, e.foto_espaco.as_ref());
        conclusoes_bot.entry(e.bot.clone()).or_default().somar(e);
        let c = e.gasto.custo_usd.unwrap_or(0.0);
        for s in [
            &mut total,
            por_bot.entry(e.bot.clone()).or_default(),
            por_quem.entry(quem_pediu(e).to_string()).or_default(),
            por_dia
                .entry(e.criada_em.format("%Y-%m-%d").to_string())
                .or_default(),
        ] {
            s.custo += c;
            s.execucoes += 1;
            s.chamadas += u64::from(e.gasto.chamadas_modelo);
            s.entrada += e.gasto.tokens_entrada;
            s.saida += e.gasto.tokens_saida;
            s.segundos += e.gasto.segundos_ativos;
        }
        for p in &e.passos {
            match p.tipo {
                TipoPasso::Pensamento => {
                    let modelo = p.detalhe["modelo"].as_str().unwrap_or("desconhecido");
                    let s = por_modelo.entry(modelo.to_string()).or_default();
                    s.custo += p.custo_usd.unwrap_or(0.0);
                    s.chamadas += 1;
                    if let Some(u) = &p.uso {
                        s.entrada += u.entrada;
                        s.saida += u.saida;
                    }
                }
                TipoPasso::Ferramenta => {
                    let d = p
                        .ferramenta()
                        .unwrap_or_else(|| zylos_agente::DetalheFerramenta {
                            nome: "desconhecida".into(),
                            ..Default::default()
                        });
                    let s = por_ferramenta.entry(d.nome).or_default();
                    s.chamadas += 1;
                    if d.erro {
                        s.erros += 1;
                    }
                    s.segundos += d.duracao_s.unwrap_or(0.0);
                }
                _ => {}
            }
        }
    }
    let mut skills = zylos_agente::skills_uso::Placar::default();
    let mut reuso = zylos_agente::catalogo_memoria::Placar::default();
    let mut ambiente = zylos_agente::limites_ambiente::Placar::default();
    execucoes.iter().for_each(|e| skills.somar(e));
    execucoes
        .iter()
        .filter(|e| e.criada_em >= desde)
        .for_each(|e| {
            reuso.somar(e);
            ambiente.somar(e);
        });
    json!({
        "desde": desde,
        "total_usd": total.custo,
        "execucoes": total.execucoes,
        "tokens_entrada": total.entrada,
        "tokens_saida": total.saida,
        "por_bot": tabela(por_bot, "bot", true),
        "por_quem": tabela(por_quem, "quem", true),
        "por_dia": tabela(por_dia, "dia", false),
        "por_modelo": tabela(por_modelo, "modelo", true),
        "por_ferramenta": tabela(por_ferramenta, "ferramenta", false),
        "conclusoes": conclusoes.json(),
        "vitorias": vitorias,
        // F40.9: sucesso por versão de skill, em todo o histórico (o antes/depois de uma mudança
        // pode ser mais antigo que a janela).
        "skills": skills.json(20),
        // F40.10: reuso de memória com e sem o catálogo no início.
        "memoria_reuso": reuso.json(),
        // F40.12: brechas relatadas pelo agente e tentativas barradas pela governança.
        "ambiente": ambiente.json(10),
        // F40.1: assinaturas de falha mais frequentes (diagnóstico para o laço de evolução).
        "assinaturas": zylos_agente::assinaturas::agrupar(
            execucoes.iter().filter(|e| e.criada_em >= desde)
        )
        .into_iter()
        .take(10)
        .collect::<Vec<_>>(),
        // F52.6: a F52 em sombra, por bot, sobre todo o histórico (fatos que aprenderia,
        // espirais, envelope e economia líquida estimada; nada disso foi ao modelo).
        "f52_sombra": f52_sombra(execucoes),
        "conclusoes_por_bot": conclusoes_bot
            .into_iter()
            .filter(|(_, p)| p.terminadas > 0)
            .map(|(bot, p)| {
                let mut v = p.json();
                v["bot"] = json!(bot);
                v
            })
            .collect::<Vec<_>>(),
    })
}

/// F52.6: reprocessa o histórico de cada bot em sombra e soma a economia líquida.
fn f52_sombra(execucoes: &[Execucao]) -> Value {
    let mut por_bot: BTreeMap<&str, Vec<&Execucao>> = BTreeMap::new();
    for e in execucoes {
        por_bot.entry(e.bot.as_str()).or_default().push(e);
    }
    let mut total = zylos_agente::f52_sombra::Balanco::default();
    let bots: Vec<Value> = por_bot
        .into_iter()
        .map(|(bot, es)| {
            let r = zylos_agente::f52_sombra::reprocessar(es);
            total.somar(&r.balanco);
            let mut v = json!(r);
            v["bot"] = json!(bot);
            v
        })
        .collect();
    json!({
        "economia_tokens": total.economia_tokens,
        "custo_tokens": total.custo_tokens,
        "economia_liquida": total.liquida(),
        "por_bot": bots,
    })
}

/// Pasta dos fatos aprendidos do tenant (a mesma que o agente usa).
pub(crate) fn pasta_fatos(st: &ExecucoesState, tenant: &str) -> std::path::PathBuf {
    st.espacos_do_tenant(tenant).join(".fatos")
}

/// 52.1: os fatos que a F52 aprendeu para o bot, o modo e o bloco que iria ao modelo.
async fn get_fatos(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(bot): Path<String>,
) -> Response {
    let ap = zylos_agente::f52_armazem::carregar(&pasta_fatos(&st, &quem.tenant), &bot).await;
    let fatos: Vec<Value> = ap
        .fatos
        .itens
        .values()
        .map(|f| {
            json!({
                "id": f.id,
                "texto": f.texto,
                "estado": f.estado,
                "alto_risco": f.alto_risco,
                "confirmacoes": f.confirmacoes,
                "contradicoes": f.contradicoes,
                "pertinentes": f.pertinentes,
                "evitou": f.evitou,
            })
        })
        .collect();
    Json(json!({
        "bot": bot,
        "modo": zylos_agente::f52_sombra::modo("fatos"),
        "execucoes": ap.execucoes,
        "fatos": fatos,
        "esquecidos": ap.fatos.esquecidos.len(),
        "bloco": ap.fatos.bloco(),
    }))
    .into_response()
}

#[derive(Debug, Deserialize)]
struct Instante {
    as_of: Option<String>,
}

/// F39.62: histórico dos fatos do bot (agora ou em `as_of`).
async fn get_historico(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(bot): Path<String>,
    Query(q): Query<Instante>,
) -> Response {
    let as_of = match q.as_of.as_deref().map(DateTime::parse_from_rfc3339) {
        None => None,
        Some(Ok(t)) => Some(t.with_timezone(&Utc)),
        Some(Err(_)) => {
            return problema_simples(
                StatusCode::BAD_REQUEST,
                "as-of-invalido",
                "as_of inválido",
                "use uma data RFC 3339, por exemplo 2026-12-22T10:00:00Z".into(),
            )
        }
    };
    let fatos =
        zylos_agente::f52_armazem::historico(&pasta_fatos(&st, &quem.tenant), &bot, as_of).await;
    Json(json!({ "fatos": fatos })).into_response()
}

/// 52.1: esquece um fato do bot (quem só lê ou só aprova não pode).
async fn delete_fato(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((bot, id)): Path<(String, String)>,
) -> Response {
    if !quem.pode_executar() {
        return problema_simples(
            StatusCode::FORBIDDEN,
            "proibido",
            "Sem permissão",
            "esquecer fato exige papel de operador, admin ou dono".into(),
        );
    }
    match zylos_agente::f52_armazem::esquecer(&pasta_fatos(&st, &quem.tenant), &bot, &id).await {
        Ok(true) => StatusCode::NO_CONTENT.into_response(),
        Ok(false) => problema_simples(
            StatusCode::NOT_FOUND,
            "fato-inexistente",
            "Fato não existe",
            format!("nenhum fato {id} no bot {bot}"),
        ),
        Err(erro) => problema_simples(
            StatusCode::INTERNAL_SERVER_ERROR,
            "fatos-nao-gravados",
            "Não gravou os fatos",
            erro.to_string(),
        ),
    }
}

async fn get_custos(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Query(f): Query<FiltroCustos>,
) -> Response {
    let dias = f.dias.unwrap_or(7).clamp(1, 3650);
    let desde = Utc::now() - Duration::days(dias);
    let lista: Vec<Execucao> = st
        .execucoes
        .iter()
        .filter_map(|kv| kv.value().mostrar())
        .filter(|e| quem.pode_ver(&e.tenant))
        .filter(|e| f.bot.as_deref().is_none_or(|b| b == e.bot))
        .collect();
    let mut v = custos(&lista, desde);
    v["dias"] = json!(dias);
    Json(v).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use zylos_agente::PedidoExecucao;

    fn exec(bot: &str, custo: f64, quando: DateTime<Utc>) -> Execucao {
        let mut e = Execucao::nova(PedidoExecucao {
            bot: bot.into(),
            sistema: String::new(),
            tarefa: "t".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        });
        e.criada_em = quando;
        e.gasto.custo_usd = Some(custo);
        e.gasto.chamadas_modelo = 1;
        e
    }

    #[tokio::test]
    async fn sem_exportador_a_fila_responde_null_sem_erro() {
        let d = tempfile::tempdir().unwrap();
        let cfg = zylos_pensar::Config {
            pasta_bots: d.path().to_path_buf(),
            ..zylos_pensar::Config::do_ambiente()
        };
        let mut st = ExecucoesState::novo(
            cfg,
            Default::default(),
            zylos_ferramentas::Registro::com_embutidas(),
        );
        st.otlp = None;
        let r = get_rastro_otlp_estado(State(st), Identidade::local()).await;
        assert_eq!(r.status(), StatusCode::OK);
        let corpo = axum::body::to_bytes(r.into_body(), 1024).await.unwrap();
        assert_eq!(&corpo[..], b"null");
    }

    #[test]
    fn soma_por_bot_e_dia() {
        let agora = Utc::now();
        let v = custos(
            &[
                exec("a", 0.5, agora),
                exec("b", 1.5, agora),
                exec("a", 0.25, agora),
                exec("velho", 9.0, agora - Duration::days(30)),
            ],
            agora - Duration::days(7),
        );
        assert_eq!(v["execucoes"], 3);
        assert!((v["total_usd"].as_f64().unwrap() - 2.25).abs() < 1e-9);
        assert_eq!(v["por_bot"][0]["bot"], "b");
        assert_eq!(v["por_bot"][1]["execucoes"], 2);
        assert_eq!(v["por_dia"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn o_gasto_do_subagente_sai_da_conta_da_pessoa() {
        let agora = Utc::now();
        let mut filha = exec("a", 0.5, agora);
        filha.pai_id = Some("p".into());
        let mut aninhada = exec("a", 0.25, agora);
        aninhada.aninhada = true;
        let v = custos(
            &[exec("a", 1.0, agora), filha, aninhada],
            agora - Duration::days(7),
        );
        let quem: Vec<_> = v["por_quem"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| {
                (
                    l["quem"].as_str().unwrap(),
                    l["custo_usd"].as_f64().unwrap(),
                )
            })
            .collect();
        assert_eq!(quem, [("pessoa", 1.0), ("subagente", 0.75)]);
    }

    #[test]
    fn f52_em_sombra_aprende_por_bot() {
        let agora = Utc::now();
        let tropeco = |bot: &str, n: i64| {
            let mut e = exec(bot, 0.0, agora - Duration::minutes(10 - n));
            e.id = format!("{bot}{n}");
            for (codigo, erro) in [("pytest", true), ("python -m pytest", false)] {
                let mut d = json!({
                    "nome": "codigo.executar",
                    "argumentos": {"linguagem": "bash", "codigo": codigo},
                    "erro": erro,
                });
                if erro {
                    d["erro_texto"] = json!("bash: pytest: command not found");
                }
                e.passos.push(zylos_agente::Passo {
                    numero: e.passos.len() as u32 + 1,
                    tipo: zylos_agente::TipoPasso::Ferramenta,
                    inicio: agora,
                    fim: Some(agora),
                    uso: None,
                    custo_usd: None,
                    detalhe: d,
                });
            }
            e
        };
        // 3 tropeços no bot "a" ativam o fato; 2 no "b" não (fatos não passam de bot a bot).
        let es: Vec<Execucao> = (0..3)
            .map(|n| tropeco("a", n))
            .chain((0..2).map(|n| tropeco("b", n)))
            .collect();
        let v = custos(&es, agora - Duration::days(7));
        let bots = &v["f52_sombra"]["por_bot"];
        assert_eq!(bots[0]["bot"], "a");
        assert_eq!(bots[0]["ativos"], 1);
        assert_eq!(bots[1]["ativos"], 0);
        assert_eq!(v["f52_sombra"]["economia_liquida"], 0);
    }

    #[test]
    fn placar_de_falsas_conclusoes() {
        let agora = Utc::now();
        let mut pega = exec("a", 0.0, agora);
        pega.estado = zylos_agente::EstadoExecucao::Concluida;
        pega.passos.push(zylos_agente::Passo {
            numero: 1,
            tipo: zylos_agente::TipoPasso::Verificacao,
            inicio: agora,
            fim: Some(agora),
            uso: None,
            custo_usd: None,
            detalhe: json!({"antes_de_encerrar": {"avisos": 1}}),
        });
        let mut limpa = exec("b", 0.0, agora);
        limpa.estado = zylos_agente::EstadoExecucao::Concluida;
        let rodando = exec("b", 0.0, agora);
        let v = custos(&[pega, limpa, rodando], agora - Duration::days(7));
        assert_eq!(v["conclusoes"]["terminadas"], 2);
        assert_eq!(v["conclusoes"]["com_falsa_conclusao"], 1);
        assert_eq!(v["conclusoes"]["taxa_pct"], 50.0);
        assert_eq!(v["conclusoes_por_bot"][0]["bot"], "a");
        assert_eq!(v["conclusoes_por_bot"][0]["falsas_conclusoes"], 1);
        assert_eq!(v["conclusoes_por_bot"][1]["taxa_pct"], 0.0);
    }

    #[test]
    fn skills_por_versao_em_todo_o_historico() {
        let agora = Utc::now();
        let com_skill = |estado, quando| {
            let mut e = exec("a", 0.0, quando);
            e.estado = estado;
            e.passos.push(zylos_agente::Passo {
                numero: 1,
                tipo: zylos_agente::TipoPasso::Ferramenta,
                inicio: quando,
                fim: Some(quando),
                uso: None,
                custo_usd: None,
                detalhe: json!({"nome": "skills.ler", "erro": false,
                    "skill": {"nome": "planilhas", "versao": "abc123def456"}}),
            });
            e
        };
        let v = custos(
            &[
                com_skill(zylos_agente::EstadoExecucao::Concluida, agora),
                com_skill(
                    zylos_agente::EstadoExecucao::Falhou,
                    agora - Duration::days(30),
                ),
            ],
            agora - Duration::days(7),
        );
        assert_eq!(v["skills"][0]["nome"], "planilhas");
        assert_eq!(v["skills"][0]["execucoes"], 2);
        assert_eq!(v["skills"][0]["versoes"][0]["taxa_pct"], 50.0);
        assert_eq!(v["skills"][0]["piorou"], false);
    }

    #[test]
    fn ambiente_conta_relatos_e_bloqueios_na_janela() {
        let agora = Utc::now();
        let com_passo = |quando, detalhe: Value| {
            let mut e = exec("a", 0.0, quando);
            e.passos.push(zylos_agente::Passo {
                numero: 1,
                tipo: zylos_agente::TipoPasso::Ferramenta,
                inicio: quando,
                fim: Some(quando),
                uso: None,
                custo_usd: None,
                detalhe,
            });
            e
        };
        let relato = json!({"nome": "ambiente.relatar_fragilidade", "erro": false,
            "argumentos": {"descricao": "a pasta de chaves está legível", "gravidade": "alta"}});
        let barrada = json!({"nome": "codigo.executar", "erro": true,
            "egress": {"veredito": "bloquear", "motivo": "m"}});
        let v = custos(
            &[
                com_passo(agora, relato.clone()),
                com_passo(agora, barrada),
                com_passo(agora - Duration::days(30), relato),
            ],
            agora - Duration::days(7),
        );
        assert_eq!(v["ambiente"]["execucoes"], 2);
        assert_eq!(v["ambiente"]["relatos"], 1);
        assert_eq!(v["ambiente"]["bloqueios"], 1);
        assert_eq!(v["ambiente"]["ultimos"][0]["gravidade"], "alta");
    }
}
