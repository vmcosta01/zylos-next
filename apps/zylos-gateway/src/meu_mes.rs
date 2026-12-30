//! "Meu mês" (F47.7): `GET /api/v1/resumo?meses=N` (1, 3, 6 ou 12) e `zylos resumo --meses N`.
//! Só a partir dos contadores das execuções (quando, bot, conversa, tarefa e custo): dia e hora
//! de pico, execuções, conversas, temas em %, custo por bot e 2 sugestões.

use std::collections::{BTreeMap, BTreeSet};

use axum::extract::{Query, State};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{DateTime, Datelike, FixedOffset, Timelike};
use serde::{Deserialize, Serialize};

use crate::execucoes_api::ExecucoesState;
use crate::identidade::Identidade;

/// Os contadores de uma execução que entram no resumo.
#[derive(Debug, Clone)]
pub struct Registro {
    pub quando: DateTime<FixedOffset>,
    pub bot: String,
    pub conversa: Option<String>,
    pub tarefa: String,
    pub custo_usd: f64,
}

/// O resumo do período.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Resumo {
    pub meses: u32,
    pub execucoes: usize,
    pub conversas: usize,
    /// "segunda" a "domingo".
    pub dia_de_pico: Option<String>,
    pub hora_de_pico: Option<u32>,
    /// Tema e % das execuções (1 casa), do maior para o menor.
    pub temas: Vec<(String, f64)>,
    pub custo_total_usd: f64,
    /// Bot e custo (2 casas), do maior para o menor.
    pub custo_por_bot: Vec<(String, f64)>,
    /// Duas quando houve execução.
    pub sugestoes: Vec<String>,
}

const DIAS: [&str; 7] = [
    "segunda", "terça", "quarta", "quinta", "sexta", "sábado", "domingo",
];

/// O tema da tarefa, pela primeira regra de palavras que casar.
pub fn tema(tarefa: &str) -> &'static str {
    const REGRAS: &[(&str, &[&str])] = &[
        (
            "código",
            &[
                "codigo", "código", "bug", "teste", "compilar", " pr ", "commit", "função",
                "refator",
            ],
        ),
        (
            "pesquisa",
            &[
                "pesquis", "busque", "procure", "compare", "análise", "analise",
            ],
        ),
        (
            "documentos",
            &[
                "documento",
                "pdf",
                "resum",
                "relatório",
                "relatorio",
                "texto",
                "escrev",
            ],
        ),
        (
            "mensagens",
            &[
                "email", "e-mail", "mensagem", "whatsapp", "telegram", "respond",
            ],
        ),
        (
            "dados",
            &[
                "planilha", "tabela", "csv", "dados", "gráfico", "grafico", "sql",
            ],
        ),
    ];
    // Pontuação vira espaço, para " pr " casar também em "abri o pr." e no fim da frase.
    let t = format!(
        " {} ",
        tarefa
            .to_lowercase()
            .replace(|c: char| c.is_ascii_punctuation() && c != '-', " ")
    );
    REGRAS
        .iter()
        .find(|(_, chaves)| chaves.iter().any(|c| t.contains(c)))
        .map_or("outros", |(nome, _)| nome)
}

fn casas(v: f64, n: i32) -> f64 {
    let f = 10f64.powi(n);
    (v * f).round() / f
}

/// Do maior para o menor; empate pelo nome.
fn ordenar(v: &mut [(String, f64)]) {
    v.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
}

/// O índice com mais contagem (empate = o menor índice).
fn pico(contagem: &[usize]) -> Option<usize> {
    let max = *contagem.iter().max()?;
    (max > 0)
        .then(|| contagem.iter().position(|c| *c == max))
        .flatten()
}

fn inicio_do_periodo<Tz: chrono::TimeZone>(agora: DateTime<Tz>, meses: u32) -> DateTime<Tz> {
    agora - chrono::Duration::days(i64::from(meses) * 30)
}

fn meses_validos(p: &Periodo) -> Option<u32> {
    let meses = p.meses.unwrap_or(1);
    [1, 3, 6, 12].contains(&meses).then_some(meses)
}

/// O resumo dos `meses` (de 30 dias) que terminam em `agora`.
pub fn resumir(registros: &[Registro], agora: DateTime<FixedOffset>, meses: u32) -> Resumo {
    let inicio = inicio_do_periodo(agora, meses);
    let r: Vec<&Registro> = registros
        .iter()
        .filter(|r| r.quando > inicio && r.quando <= agora)
        .collect();
    let n = r.len();
    // Execução sem conversa conta como uma conversa própria.
    let com_conversa: BTreeSet<&str> = r.iter().filter_map(|x| x.conversa.as_deref()).collect();
    let conversas = com_conversa.len() + r.iter().filter(|x| x.conversa.is_none()).count();
    let (mut dias, mut horas) = ([0usize; 7], [0usize; 24]);
    let mut temas: BTreeMap<&str, usize> = BTreeMap::new();
    let mut bots: BTreeMap<&str, f64> = BTreeMap::new();
    for x in &r {
        dias[x.quando.weekday().num_days_from_monday() as usize] += 1;
        horas[x.quando.hour() as usize] += 1;
        *temas.entry(tema(&x.tarefa)).or_default() += 1;
        *bots.entry(&x.bot).or_default() += x.custo_usd;
    }
    let mut temas: Vec<(String, f64)> = temas
        .into_iter()
        .map(|(t, c)| (t.to_string(), casas(c as f64 * 100.0 / n.max(1) as f64, 1)))
        .collect();
    ordenar(&mut temas);
    let total: f64 = bots.values().sum();
    let mut custo_por_bot: Vec<(String, f64)> = bots
        .into_iter()
        .map(|(b, c)| (b.to_string(), casas(c, 2)))
        .collect();
    ordenar(&mut custo_por_bot);
    let hora_de_pico = pico(&horas).map(|h| h as u32);
    let mut sugestoes = Vec::new();
    if n > 0 {
        if let Some((bot, c)) = custo_por_bot
            .first()
            .filter(|(_, c)| total > 0.0 && *c > total / 2.0)
        {
            sugestoes.push(format!(
                "O bot {bot} ficou com {}% do custo: veja se ele pode usar um modelo mais barato ou o conselheiro só quando travar.",
                casas(c * 100.0 / total, 0)
            ));
        }
        if let Some((t, p)) = temas.iter().find(|(t, p)| t != "outros" && *p >= 30.0) {
            sugestoes.push(format!(
                "{p}% das tarefas foram de {t}: vale guardar o jeito de fazer como skill (zylos entrevistar)."
            ));
        }
        if let Some(h) = hora_de_pico {
            sugestoes.push(format!(
                "O pico é às {h}h: agende rotinas pesadas fora desse horário."
            ));
        }
        sugestoes.push(format!(
            "Rode zylos resumo --meses {meses} de novo no mês que vem para comparar."
        ));
        sugestoes.truncate(2);
    }
    Resumo {
        meses,
        execucoes: n,
        conversas,
        dia_de_pico: pico(&dias).map(|d| DIAS[d].to_string()),
        hora_de_pico,
        temas,
        custo_total_usd: casas(total, 2),
        custo_por_bot,
        sugestoes,
    }
}

#[derive(Deserialize)]
pub(crate) struct Periodo {
    meses: Option<u32>,
}

/// `GET /api/v1/resumo?meses=N`: só as execuções que quem pede pode ver, no fuso desta máquina.
pub(crate) async fn get_resumo(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Query(p): Query<Periodo>,
) -> Response {
    let Some(meses) = meses_validos(&p) else {
        return crate::execucoes_api::problema_simples(
            axum::http::StatusCode::UNPROCESSABLE_ENTITY,
            "periodo-invalido",
            "Período inválido",
            "meses tem que ser 1, 3, 6 ou 12".into(),
        );
    };
    let fuso = *chrono::Local::now().offset();
    let agora = chrono::Utc::now();
    let desde = inicio_do_periodo(agora, meses);
    let resumo = tokio::task::spawn_blocking(move || {
        let registros = st.registros_para_resumo(&quem, &fuso, desde);
        resumir(&registros, agora.with_timezone(&fuso), meses)
    });
    match resumo.await {
        Ok(r) => Json(r).into_response(),
        Err(e) => crate::execucoes_api::problema_simples(
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            "resumo-falhou",
            "O resumo falhou",
            e.to_string(),
        ),
    }
}

/// `GET /api/v1/automatizar/uso?meses=N`: sugestões de automação a partir das execuções de quem pede.
pub(crate) async fn get_uso(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Query(p): Query<Periodo>,
) -> Response {
    let Some(meses) = meses_validos(&p) else {
        return crate::execucoes_api::problema_simples(
            axum::http::StatusCode::UNPROCESSABLE_ENTITY,
            "periodo-invalido",
            "Período inválido",
            "meses tem que ser 1, 3, 6 ou 12".into(),
        );
    };
    let agora = chrono::Utc::now();
    let desde = inicio_do_periodo(agora, meses);
    let uso = tokio::task::spawn_blocking(move || {
        let usos = st.usos_da_pessoa(&quem, desde);
        let execucoes = usos.len();
        let sugestoes = zylos_skills::automatizar::sugerir(&usos, meses * 30);
        serde_json::json!({
            "meses": meses,
            "execucoes": execucoes,
            "sugestoes": sugestoes,
        })
    });
    match uso.await {
        Ok(r) => Json(r).into_response(),
        Err(e) => crate::execucoes_api::problema_simples(
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            "uso-falhou",
            "A leitura do uso falhou",
            e.to_string(),
        ),
    }
}

/// Máximo de tarefas num mapa de automação.
const MAX_TAREFAS: usize = 200;
/// Minutos por mês acima disso não existem (um mês tem ~44.640).
const MAX_MINUTOS: f64 = 100_000.0;

#[derive(Deserialize)]
pub(crate) struct PedidoMapa {
    tarefas: Vec<zylos_skills::automatizar::Tarefa>,
}

/// `POST /api/v1/automatizar/mapa` (F47.2 na tela): as 4 perguntas e o mapa ordenado por ganho.
/// Só faz a conta (nada é gravado); `GET` devolve só as perguntas.
pub(crate) async fn post_mapa(_quem: Identidade, Json(p): Json<PedidoMapa>) -> Response {
    if p.tarefas.len() > MAX_TAREFAS
        || p.tarefas
            .iter()
            .any(|t| t.nome.chars().count() > 200 || t.minutos_por_mes > MAX_MINUTOS)
    {
        return crate::execucoes_api::problema_simples(
            axum::http::StatusCode::UNPROCESSABLE_ENTITY,
            "mapa-grande-demais",
            "Mapa grande demais",
            format!("até {MAX_TAREFAS} tarefas, com nome de até 200 caracteres e até {MAX_MINUTOS} minutos por mês"),
        );
    }
    match zylos_skills::automatizar::mapa(&p.tarefas) {
        Ok(linhas) => Json(serde_json::json!({
            "perguntas": zylos_skills::automatizar::PERGUNTAS,
            "linhas": linhas,
        }))
        .into_response(),
        Err(e) => crate::execucoes_api::problema_simples(
            axum::http::StatusCode::UNPROCESSABLE_ENTITY,
            "tarefa-invalida",
            "Tarefa inválida",
            e,
        ),
    }
}

/// `GET /api/v1/automatizar/mapa`: as 4 perguntas da rubrica, para a tela.
pub(crate) async fn get_perguntas(_quem: Identidade) -> Response {
    Json(serde_json::json!({"perguntas": zylos_skills::automatizar::PERGUNTAS})).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(quando: &str, bot: &str, conversa: Option<&str>, tarefa: &str, custo: f64) -> Registro {
        Registro {
            quando: DateTime::parse_from_rfc3339(quando).unwrap(),
            bot: bot.into(),
            conversa: conversa.map(String::from),
            tarefa: tarefa.into(),
            custo_usd: custo,
        }
    }

    /// Dados de exemplo contados à mão.
    #[test]
    fn numeros_batem_com_a_contagem_a_mao() {
        let agora = DateTime::parse_from_rfc3339("2026-12-15T20:00:00-03:00").unwrap();
        let dados = vec![
            // 2026-12-14 é segunda.
            r(
                "2026-12-14T09:10:00-03:00",
                "dev",
                Some("c1"),
                "corrija o bug do login",
                1.0,
            ),
            r(
                "2026-12-14T09:40:00-03:00",
                "dev",
                Some("c1"),
                "rode os testes",
                2.0,
            ),
            r(
                "2026-12-14T15:00:00-03:00",
                "pesq",
                Some("c2"),
                "pesquise preços",
                0.5,
            ),
            r(
                "2026-12-15T09:05:00-03:00",
                "dev",
                None,
                "faça o commit",
                0.25,
            ),
            r(
                "2026-12-15T11:00:00-03:00",
                "escritor",
                None,
                "escreva o relatório",
                0.25,
            ),
            // Fora do período de 1 mês.
            r(
                "2026-10-01T09:00:00-03:00",
                "dev",
                Some("c9"),
                "bug antigo",
                100.0,
            ),
        ];
        let s = resumir(&dados, agora, 1);
        assert_eq!(s.execucoes, 5);
        assert_eq!(s.conversas, 4); // c1, c2 e duas sem conversa
        assert_eq!(s.dia_de_pico.as_deref(), Some("segunda"));
        assert_eq!(s.hora_de_pico, Some(9));
        assert_eq!(
            s.temas,
            vec![
                ("código".into(), 60.0),
                ("documentos".into(), 20.0),
                ("pesquisa".into(), 20.0)
            ]
        );
        assert_eq!(s.custo_total_usd, 4.0);
        assert_eq!(s.custo_por_bot[0], ("dev".into(), 3.25));
        assert_eq!(s.sugestoes.len(), 2);
        assert!(
            s.sugestoes[0].starts_with("O bot dev ficou com 81% do custo"),
            "{:?}",
            s.sugestoes
        );
        assert!(s.sugestoes[1].starts_with("60% das tarefas foram de código"));
        // Com 12 meses o registro antigo entra.
        assert_eq!(resumir(&dados, agora, 12).execucoes, 6);
        let vazio = resumir(&[], agora, 3);
        assert!(vazio.execucoes == 0 && vazio.sugestoes.is_empty() && vazio.hora_de_pico.is_none());
    }

    #[test]
    fn temas() {
        assert_eq!(tema("Atualize a PLANILHA"), "dados");
        assert_eq!(tema("responda o e-mail"), "mensagens");
        assert_eq!(tema("abri o pr."), "código");
        assert_eq!(tema("aprender"), "outros");
        assert_eq!(tema("oi"), "outros");
    }
}
