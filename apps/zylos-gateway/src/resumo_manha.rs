//! Resumo da manhã (F79.16): a agenda do dia, os e-mails que pedem resposta e o que os bots
//! fizeram à noite. Só lê, e o texto é montado por código, sem modelo. Uma fonte fora do ar é
//! dita, nunca inventada.
//!
//! `ZYLOS_RESUMO_MANHA=HH:MM` liga o envio diário aos canais da pessoa, na hora local do
//! servidor; `GET /api/v1/resumo-da-manha` devolve o de agora sem enviar. Agenda e e-mail vêm
//! dos servidores `agenda` e `gmail` do `mcp.toml` (docs/google-workspace.md).

use std::time::Duration;

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{DateTime, FixedOffset, NaiveDate, NaiveTime};
use serde_json::{json, Value};
use zylos_agente::{EstadoExecucao, Execucao};
use zylos_ferramentas::mcp::{caminho_do_ambiente, ArquivoMcp, ClienteMcp};

use crate::execucoes_api::{terminadas_recentes, ExecucoesState};
use crate::identidade::{eh_tenant_da_instalacao, Identidade};

/// Quanto cada fonte pode demorar.
const PRAZO: Duration = Duration::from_secs(30);
/// Quanto o zylos precisa estar no ar antes do relatório diário.
const ESPERA_DO_RELATORIO: Duration = Duration::from_secs(20 * 60);
const MARCA_RESUMO: &str = "resumo_manha.txt";
const MARCA_RELATORIO: &str = "relatorio_diario.txt";
/// Itens por bloco; o resto vira "e mais N".
const POR_BLOCO: usize = 10;

/// O que veio de uma fonte.
#[derive(Debug, Clone, PartialEq)]
enum Fonte {
    /// Uma linha por item.
    Ok(Vec<String>),
    ForaDoAr(String),
    SemConfiguracao,
}

/// Chama uma ferramenta de leitura de um servidor do `mcp.toml` e lê a resposta com `ler`.
async fn consultar(
    servidor: &str,
    ferramenta: &str,
    args: Value,
    ler: fn(&Value) -> Option<Vec<String>>,
) -> Fonte {
    let caminho = caminho_do_ambiente(&crate::bots_api::ambiente);
    let cfg = match ArquivoMcp::ler(&caminho) {
        Ok(a) => a.servidores.into_iter().find(|s| s.nome == servidor),
        Err(_) => return Fonte::ForaDoAr("não li o mcp.toml".into()),
    };
    let Some(cfg) = cfg else {
        return Fonte::SemConfiguracao;
    };
    let busca = async {
        let c = ClienteMcp::conectar(&cfg).await?;
        c.chamar(ferramenta, args).await
    };
    match tokio::time::timeout(PRAZO, busca).await {
        Ok(Ok(s)) => match s.json().as_ref().and_then(ler) {
            Some(linhas) => Fonte::Ok(linhas),
            None => Fonte::ForaDoAr("resposta que não entendi".into()),
        },
        Ok(Err(e)) => Fonte::ForaDoAr(e.to_string()),
        Err(_) => Fonte::ForaDoAr(format!("não respondeu em {} s", PRAZO.as_secs())),
    }
}

/// A lista em `campo`; `{}` é o "nada encontrado" dos servidores do Google.
fn lista<'a>(v: &'a Value, campo: &str) -> Option<&'a [Value]> {
    match v.get(campo) {
        Some(l) => l.as_array().map(Vec::as_slice),
        None => v.as_object().filter(|o| o.is_empty()).map(|_| &[][..]),
    }
}

/// Os compromissos de um `list_events`: hora (nada no dia inteiro) e título.
fn compromissos_de(v: &Value) -> Option<Vec<String>> {
    let linhas = lista(v, "events")?.iter().map(|e| {
        let titulo = e["summary"].as_str().unwrap_or("(sem título)");
        let hora = e["start"]["dateTime"]
            .as_str()
            .and_then(|d| DateTime::parse_from_rfc3339(d).ok())
            .map(|d| d.format("%H:%M").to_string());
        match hora {
            Some(h) => format!("{h} {titulo}"),
            None => format!("dia inteiro: {titulo}"),
        }
    });
    Some(linhas.collect())
}

/// Os e-mails de um `search_threads` que pedem resposta, pela última mensagem de cada conversa.
fn emails_de(v: &Value) -> Option<Vec<String>> {
    let mut linhas = Vec::new();
    for t in lista(v, "threads")? {
        let m = t["messages"].as_array().and_then(|m| m.last()).unwrap_or(t);
        let campo = |c: &str| m[c].as_str().unwrap_or_default();
        let (assunto, de) = (campo("subject"), campo("sender"));
        if pede_resposta(assunto, de, campo("snippet")) {
            linhas.push(format!("{assunto} ({de})"));
        }
    }
    Some(linhas)
}

/// Um e-mail de gente que pergunta ou pede algo.
fn pede_resposta(assunto: &str, de: &str, trecho: &str) -> bool {
    const AUTOMATICOS: [&str; 5] = [
        "no-reply",
        "noreply",
        "nao-responda",
        "naoresponda",
        "notifications@",
    ];
    const PEDIDOS: [&str; 8] = [
        "?",
        "por favor",
        "pode ",
        "poderia",
        "aguardo",
        "confirme",
        "please",
        "could you",
    ];
    let de = de.to_lowercase();
    let texto = format!("{assunto} {trecho}").to_lowercase();
    !AUTOMATICOS.iter().any(|a| de.contains(a)) && PEDIDOS.iter().any(|p| texto.contains(p))
}

/// O bloco dos bots: as execuções da instalação que terminaram desde `limite`, falhas primeiro.
fn bloco_dos_bots(execucoes: &[Execucao], limite: DateTime<FixedOffset>) -> String {
    let mut v: Vec<&Execucao> = execucoes
        .iter()
        .filter(|e| {
            eh_tenant_da_instalacao(&e.tenant) && e.pai_id.is_none() && e.atualizada_em >= limite
        })
        .collect();
    v.sort_by_key(|e| e.estado == EstadoExecucao::Concluida);
    let concluidas = v
        .iter()
        .filter(|e| e.estado == EstadoExecucao::Concluida)
        .count();
    let linhas: Vec<String> = v
        .iter()
        .map(|e| {
            let feito = if e.estado == EstadoExecucao::Concluida {
                "concluída"
            } else {
                "não concluída"
            };
            let tarefa = e.tarefa.lines().next().unwrap_or_default();
            format!("{}: {tarefa} ({feito})", e.bot)
        })
        .collect();
    let titulo = format!(
        "O que os bots fizeram à noite: {concluidas} concluídas, {} não concluídas",
        v.len() - concluidas
    );
    bloco(&titulo, &linhas, "nada")
}

/// Texto de fora em uma linha só, até 140 caracteres.
fn uma_linha(s: &str) -> String {
    let limpo = s.split_whitespace().collect::<Vec<_>>().join(" ");
    limpo.chars().take(140).collect()
}

fn bloco(titulo: &str, linhas: &[String], vazio: &str) -> String {
    let mut s = titulo.to_string();
    if linhas.is_empty() {
        s.push_str(&format!("\n{vazio}"));
    }
    for l in linhas.iter().take(POR_BLOCO) {
        s.push_str(&format!("\n- {}", uma_linha(l)));
    }
    if linhas.len() > POR_BLOCO {
        s.push_str(&format!("\ne mais {}", linhas.len() - POR_BLOCO));
    }
    s
}

/// O texto do resumo.
fn montar(agenda: &Fonte, correio: &Fonte, bots: String) -> String {
    let mut partes = Vec::new();
    for (fonte, titulo, vazio, nome) in [
        (agenda, "Agenda de hoje", "nada hoje", "a agenda"),
        (
            correio,
            "E-mails que pedem resposta",
            "nenhum",
            "os e-mails",
        ),
    ] {
        match fonte {
            Fonte::Ok(l) => partes.push(bloco(titulo, l, vazio)),
            Fonte::ForaDoAr(m) => partes.push(format!(
                "{titulo}\nnão consegui ler {nome} agora ({})",
                uma_linha(m)
            )),
            Fonte::SemConfiguracao => {}
        }
    }
    partes.push(bots);
    if *agenda == Fonte::SemConfiguracao && *correio == Fonte::SemConfiguracao {
        partes.push("Agenda e e-mail não estão ligados.".into());
    }
    partes.join("\n\n")
}

/// Busca as fontes e monta o resumo de `agora`.
async fn resumo(st: &ExecucoesState, agora: DateTime<FixedOffset>) -> String {
    let hoje = agora.date_naive();
    // Sem fuso no texto: o servidor da agenda usa o da pessoa.
    let dia = json!({
        "startTime": format!("{hoje}T00:00:00"),
        "endTime": format!("{hoje}T23:59:59"),
        "orderBy": "startTime",
    });
    let novos = json!({
        "query": "is:unread in:inbox newer_than:2d -category:promotions -category:social",
        "view": "THREAD_VIEW_SUMMARY",
    });
    let (agenda, correio) = tokio::join!(
        consultar("agenda", "list_events", dia, compromissos_de),
        consultar("gmail", "search_threads", novos, emails_de),
    );
    let bots = bloco_dos_bots(
        &terminadas_recentes(st, 200),
        agora - chrono::Duration::hours(12),
    );
    montar(&agenda, &correio, bots)
}

/// O relatório sai todo dia em que o zylos esteve ligado depois da `hora`; o resumo velho de
/// 6 h, não.
fn relatorio_devido(
    agora: DateTime<FixedOffset>,
    hora: NaiveTime,
    ultimo: Option<NaiveDate>,
) -> bool {
    ultimo != Some(agora.date_naive()) && agora.time() >= hora
}

/// Hora de mandar: passou de `hora` há menos de 6 h e hoje ainda não foi.
fn devido(agora: DateTime<FixedOffset>, hora: NaiveTime, ultimo: Option<NaiveDate>) -> bool {
    let atraso = agora.time() - hora;
    ultimo != Some(agora.date_naive())
        && atraso >= chrono::Duration::zero()
        && atraso < chrono::Duration::hours(6)
}

/// A hora do resumo da manhã: a variável presente e não vazia manda; senão, o ajuste
/// ligado dá a hora. Ausente, vazia ou inválida desliga.
fn hora_configurada() -> Option<NaiveTime> {
    if let Some(v) = crate::bots_api::ambiente("ZYLOS_RESUMO_MANHA") {
        let v = v.trim();
        if !v.is_empty() {
            let hora = NaiveTime::parse_from_str(v, "%H:%M").ok();
            if hora.is_none() {
                static AVISO: std::sync::Once = std::sync::Once::new();
                AVISO.call_once(|| tracing::warn!("ZYLOS_RESUMO_MANHA={v}: use HH:MM"));
            }
            return hora;
        }
    }
    let ajustes = crate::ajustes::ler_ou_padrao();
    if !ajustes.resumo_manha.ligado {
        return None;
    }
    NaiveTime::parse_from_str(&ajustes.resumo_manha.hora, "%H:%M").ok()
}

/// A hora escolhida na tela, mesmo com o resumo desligado; sem ela, 8h.
fn hora_guardada() -> NaiveTime {
    let hora = crate::ajustes::ler_ou_padrao().resumo_manha.hora;
    NaiveTime::parse_from_str(&hora, "%H:%M")
        .ok()
        .or_else(|| NaiveTime::from_hms_opt(8, 0, 0))
        .unwrap_or_default()
}

/// Chamado a cada 20 s: manda o resumo e o relatório do dia uma vez, sem segurar quem chama.
pub(crate) fn relogio(st: &ExecucoesState, agora: DateTime<FixedOffset>) {
    // Recém-aberto, o zylos ainda não refez as conferências de 15 em 15 minutos, e o relatório
    // daria alarme falso: os dois esperam, para sair num aviso só. O resumo que perderia o
    // horário nessa espera sai sozinho.
    static PRIMEIRA: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    let no_ar = PRIMEIRA.get_or_init(std::time::Instant::now).elapsed();
    let relatorio_ligado = crate::relatorio_diario::ligado();
    let espera = relatorio_ligado && no_ar < ESPERA_DO_RELATORIO;
    let hora = hora_configurada();
    let hora_do_relatorio = relatorio_ligado.then(|| hora.unwrap_or_else(hora_guardada));
    // Marca antes de buscar: sem a marca gravada, sairia um aviso a cada 20 s.
    let sai_resumo = hora.is_some_and(|h| resumo_sai(agora, h, ultimo_dia(MARCA_RESUMO), espera))
        && gravar_marca(MARCA_RESUMO, agora);
    let sai_relatorio = !espera
        && hora_do_relatorio
            .is_some_and(|h| relatorio_devido(agora, h, ultimo_dia(MARCA_RELATORIO)))
        && gravar_marca(MARCA_RELATORIO, agora);
    if !sai_resumo && !sai_relatorio {
        return;
    }
    let st = st.clone();
    tokio::spawn(async move {
        let mut partes = Vec::new();
        if sai_resumo {
            partes.push(resumo(&st, agora).await);
        }
        if sai_relatorio {
            partes.push(crate::relatorio_diario::fazer(&st, agora).await);
        }
        crate::canais_api::avisar(&partes.join("\n\n")).await;
    });
}

/// O resumo sai na hora dele; com o relatório em `espera`, só se depois dela já não sairia.
fn resumo_sai(
    agora: DateTime<FixedOffset>,
    hora: NaiveTime,
    ultimo: Option<NaiveDate>,
    espera: bool,
) -> bool {
    let depois = agora + chrono::Duration::from_std(ESPERA_DO_RELATORIO).unwrap_or_default();
    devido(agora, hora, ultimo) && !(espera && devido(depois, hora, ultimo))
}

/// O dia do último envio. Cada um tem a sua marca: ligar o resumo depois de o relatório sair
/// não pode custar o resumo daquele dia.
fn ultimo_dia(marca: &str) -> Option<NaiveDate> {
    std::fs::read_to_string(crate::dados::caminho(marca))
        .ok()
        .and_then(|t| t.trim().parse().ok())
}

fn gravar_marca(marca: &str, agora: DateTime<FixedOffset>) -> bool {
    std::fs::write(crate::dados::caminho(marca), agora.date_naive().to_string())
        .inspect_err(|e| tracing::warn!(erro = %e, marca, "aviso do dia não enviado: a marca não foi gravada"))
        .is_ok()
}

/// `GET /api/v1/resumo-da-manha`: o resumo de agora, sem enviar. Lê a agenda e o e-mail da
/// instalação, então só o tenant dela pode.
pub(crate) async fn get_resumo_da_manha(
    State(st): State<ExecucoesState>,
    quem: Identidade,
) -> Response {
    if !eh_tenant_da_instalacao(&quem.tenant) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let texto = resumo(&st, chrono::Local::now().fixed_offset()).await;
    Json(json!({ "texto": texto })).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn agenda() -> Value {
        json!({"events": [
            {"summary": "Reunião\ncom a equipe", "start": {"dateTime": "2026-12-24T09:30:00-03:00"}},
            {"summary": "Feriado", "start": {"date": "2026-12-24"}}
        ]})
    }

    fn correio() -> Value {
        json!({"threads": [
            {"id": "1", "messages": [{"subject": "Contrato", "sender": "ana@exemplo.com", "snippet": "Pode revisar hoje?"}]},
            {"id": "2", "messages": [{"subject": "Confirme seu cadastro", "sender": "no-reply@exemplo.com", "snippet": ""}]},
            {"id": "3", "messages": [{"subject": "Recebido", "sender": "bia@exemplo.com", "snippet": "Obrigada."}]}
        ]})
    }

    #[test]
    fn confere_com_os_dados_de_exemplo() {
        let texto = montar(
            &Fonte::Ok(compromissos_de(&agenda()).unwrap()),
            &Fonte::Ok(emails_de(&correio()).unwrap()),
            "bots".into(),
        );
        assert_eq!(
            texto,
            "Agenda de hoje\n- 09:30 Reunião com a equipe\n- dia inteiro: Feriado\n\n\
             E-mails que pedem resposta\n- Contrato (ana@exemplo.com)\n\nbots"
        );
    }

    #[test]
    fn fonte_caida_aparece_como_caida() {
        let texto = montar(
            &Fonte::ForaDoAr("HTTP 503".into()),
            &Fonte::Ok(emails_de(&json!({})).unwrap()),
            "bots".into(),
        );
        assert!(texto.contains("não consegui ler a agenda agora (HTTP 503)"));
        assert!(texto.contains("E-mails que pedem resposta\nnenhum"));
        assert!(compromissos_de(&json!({"erro": "x"})).is_none());
        let sem = montar(&Fonte::SemConfiguracao, &Fonte::SemConfiguracao, "b".into());
        assert_eq!(sem, "b\n\nAgenda e e-mail não estão ligados.");
    }

    #[test]
    fn os_bots_da_noite() {
        let agora = chrono::Utc::now().fixed_offset();
        let nova = |tarefa: &str, estado| {
            let mut e = Execucao::nova(zylos_agente::PedidoExecucao {
                bot: "redator".into(),
                sistema: String::new(),
                tarefa: tarefa.into(),
                historico: Vec::new(),
                limites: Default::default(),
                aprovacao: Default::default(),
                conversa_id: None,
                espaco_modo: Default::default(),
            });
            e.estado = estado;
            e
        };
        let mut velha = nova("velha", EstadoExecucao::Falhou);
        velha.atualizada_em -= chrono::Duration::hours(13);
        let texto = bloco_dos_bots(
            &[
                nova("Escrever a ata\ncom cuidado", EstadoExecucao::Concluida),
                nova("Traduzir", EstadoExecucao::Falhou),
                velha,
            ],
            agora - chrono::Duration::hours(12),
        );
        assert_eq!(
            texto,
            "O que os bots fizeram à noite: 1 concluídas, 1 não concluídas\n\
             - redator: Traduzir (não concluída)\n- redator: Escrever a ata (concluída)"
        );
    }

    #[test]
    fn o_relatorio_sai_todo_dia_mesmo_com_o_pc_ligado_a_tarde() {
        let oito = NaiveTime::from_hms_opt(8, 0, 0).unwrap();
        let em =
            |h: &str| DateTime::parse_from_rfc3339(&format!("2026-12-24T{h}:00-03:00")).unwrap();
        let hoje = em("08:00").date_naive();
        assert!(!relatorio_devido(em("07:59"), oito, None));
        assert!(relatorio_devido(em("08:00"), oito, hoje.pred_opt()));
        assert!(relatorio_devido(em("15:00"), oito, hoje.pred_opt()));
        assert!(!relatorio_devido(em("15:00"), oito, Some(hoje)));
    }

    #[test]
    fn uma_vez_por_dia_na_hora_local() {
        let hora = NaiveTime::from_hms_opt(8, 0, 0).unwrap();
        let em =
            |h: &str| DateTime::parse_from_rfc3339(&format!("2026-12-24T{h}:00-03:00")).unwrap();
        assert!(!devido(em("07:59"), hora, None));
        assert!(devido(em("08:00"), hora, None));
        assert!(devido(
            em("13:59"),
            hora,
            em("08:00").date_naive().pred_opt()
        ));
        assert!(!devido(em("14:00"), hora, None));
        assert!(!devido(em("08:00"), hora, Some(em("08:00").date_naive())));
    }

    #[test]
    fn a_espera_do_relatorio_nao_custa_o_resumo() {
        let hora = NaiveTime::from_hms_opt(8, 0, 0).unwrap();
        let em =
            |h: &str| DateTime::parse_from_rfc3339(&format!("2026-12-24T{h}:00-03:00")).unwrap();
        // Dá tempo de esperar: sai junto com o relatório.
        assert!(!resumo_sai(em("08:30"), hora, None, true));
        assert!(resumo_sai(em("08:30"), hora, None, false));
        // Aberto às 13h59, às 14h19 já teria passado das 6 h.
        assert!(resumo_sai(em("13:59"), hora, None, true));
        assert!(!resumo_sai(em("14:00"), hora, None, true));
    }
}
