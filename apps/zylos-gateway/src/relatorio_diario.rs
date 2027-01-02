//! 101.4: o relatório diário único. Uma vez por dia, mesmo quando está tudo bem, diz se o zylos
//! está de pé, o que ele consertou sozinho (F100), se a cópia de segurança saiu, que mensagem ficou
//! sem resposta e que serviço parou de responder. Montado por código, sem modelo. O que não deu
//! para conferir aparece como "não conferido", nunca como certo.
//!
//! Sai junto com o resumo da manhã (ver `resumo_manha::relogio`), num aviso só; com o resumo
//! desligado, sai sozinho na mesma hora. O último fica em `relatorio_diario.json` e aparece no
//! painel por `GET /api/v1/relatorio-diario`; o `POST` confere na hora. `ZYLOS_RELATORIO_DIARIO=0` desliga.

use std::time::Duration;

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{DateTime, FixedOffset, Utc};
use serde_json::{json, Value};
use zylos_agente::{EstadoExecucao, Execucao};
use zylos_sentinel::{HealthCheck, Severity};

use crate::aiops::Cuidados;
use crate::conferir_servicos::{Servico, Situacao};
use crate::execucoes_api::ExecucoesState;
use crate::identidade::{eh_tenant_da_instalacao, Identidade};
use crate::mensagens_abertas::Aberta;

const ARQUIVO: &str = "relatorio_diario.json";
/// Execução rodando sem nenhum passo novo há mais que isto está parada.
const PARADA_H: i64 = 1;

/// Uma parte do relatório: o que está certo fica em uma linha; o resto é dito item a item.
#[derive(Debug, Default, PartialEq)]
struct Parte {
    nome: &'static str,
    atencao: Vec<String>,
    nao_conferido: Vec<String>,
}

impl Parte {
    fn nova(nome: &'static str) -> Parte {
        Parte {
            nome,
            ..Default::default()
        }
    }
}

pub(crate) fn ligado() -> bool {
    crate::bots_api::ambiente("ZYLOS_RELATORIO_DIARIO").is_none_or(|v| v.trim() != "0")
}

fn montar(partes: &[Parte]) -> String {
    let lista = |itens: fn(&Parte) -> &Vec<String>| -> Vec<String> {
        partes
            .iter()
            .flat_map(|p| itens(p).iter().map(move |l| format!("- {}: {l}", p.nome)))
            .collect()
    };
    let (atencao, nao_conferido) = (lista(|p| &p.atencao), lista(|p| &p.nao_conferido));
    let certas: Vec<&str> = partes
        .iter()
        .filter(|p| p.atencao.is_empty() && p.nao_conferido.is_empty())
        .map(|p| p.nome)
        .collect();
    let cabecalho = match atencao.len() {
        0 if nao_conferido.is_empty() => "Relatório do zylos: está tudo certo.".to_string(),
        0 => "Relatório do zylos: nenhum problema no que deu para conferir.".to_string(),
        1 => "Relatório do zylos: 1 ponto pede atenção.".to_string(),
        n => format!("Relatório do zylos: {n} pontos pedem atenção."),
    };
    let mut blocos = vec![cabecalho];
    if !atencao.is_empty() {
        blocos.push(format!("Pede atenção\n{}", atencao.join("\n")));
    }
    if !nao_conferido.is_empty() {
        blocos.push(format!("Não conferido\n{}", nao_conferido.join("\n")));
    }
    if !certas.is_empty() {
        blocos.push(format!("Certo: {}.", certas.join(", ")));
    }
    blocos.join("\n\n")
}

/// O zylos por dentro: os bancos de dados e as vigias que gravam marcador.
fn parte_do_zylos(
    bancos: &std::collections::BTreeMap<String, String>,
    pasta_ilegivel: bool,
    vigias: &std::collections::BTreeMap<String, HealthCheck>,
) -> Parte {
    let mut p = Parte::nova("Funcionamento");
    if pasta_ilegivel {
        p.nao_conferido
            .push("não consegui ler a pasta de dados".into());
    }
    for (nome, _) in bancos.iter().filter(|(_, e)| *e != "ok") {
        p.atencao
            .push(format!("o arquivo de dados {nome} não abriu"));
    }
    for (nome, v) in vigias {
        let nome = match nome.as_str() {
            // Tem parte só dela.
            crate::backup::VERIFICACAO_BACKUP => continue,
            crate::saude::RECIBOS_SAIDA => "a conferência do que sai do computador",
            crate::saude::SENTINELA => "a vigia de segurança",
            crate::saude::FILA_PRS => "a fila de mudanças de código",
            crate::saude::LIMPEZA_MEMORIA => "a limpeza da memória dos bots",
            outro => outro,
        };
        match v.severity {
            Severity::Healthy => {}
            Severity::Warning => p.nao_conferido.push(format!("{nome} não rodou")),
            _ => p.atencao.push(format!("{nome} parou ou reprovou")),
        }
    }
    p
}

/// O que o agente que cuida do zylos (F100) fez e achou. `None` quando ele está desligado.
fn parte_dos_cuidados(c: Option<Result<Cuidados, String>>, fuso: FixedOffset) -> Parte {
    let mut p = Parte::nova("Cuidados do zylos");
    let hora = |em: DateTime<Utc>| em.with_timezone(&fuso).format("%d/%m às %H:%M").to_string();
    match c {
        None => p
            .nao_conferido
            .push("o agente que cuida do zylos está desligado".into()),
        Some(Err(_)) => p
            .nao_conferido
            .push("não consegui ler o registro dos reinícios e problemas".into()),
        Some(Ok(c)) => {
            for (em, causa) in c.reinicios {
                p.atencao
                    .push(format!("reiniciei sozinho em {}. Causa: {causa}", hora(em)));
            }
            for (em, causa) in c.problemas {
                p.atencao
                    .push(format!("achei um problema em {}: {causa}", hora(em)));
            }
        }
    }
    p
}

/// `v` é `None` quando a cópia automática está desligada.
fn parte_da_copia(v: Option<&HealthCheck>) -> Parte {
    let mut p = Parte::nova("Cópia de segurança");
    let Some(v) = v else {
        p.nao_conferido
            .push("a cópia automática está desligada".into());
        return p;
    };
    match (v.severity, v.reason.as_str()) {
        (Severity::Healthy, _) => {}
        (Severity::Warning, _) => p.nao_conferido.push("a última não foi conferida".into()),
        (_, "marcador_ausente") => p.atencao.push("nenhuma foi feita ainda".into()),
        (_, "verificacao_parou") => p.atencao.push("a última está atrasada".into()),
        (_, "verificacao_falhou") => p.atencao.push("a última deu errado".into()),
        _ => p
            .atencao
            .push("não dá para confiar no registro da última".into()),
    }
    p
}

fn parte_das_mensagens(
    abertas: Result<Vec<Aberta>, String>,
    nao_entregues: usize,
    paradas: &[String],
    fuso: FixedOffset,
) -> Parte {
    let mut p = Parte::nova("Mensagens");
    match abertas {
        Ok(v) => {
            for a in v {
                let quando = DateTime::<Utc>::from_timestamp(a.desde, 0)
                    .map(|d| d.with_timezone(&fuso).format("%d/%m às %H:%M").to_string())
                    .unwrap_or_default();
                p.atencao
                    .push(format!("uma no {} de {quando} ficou sem resposta", a.canal));
            }
        }
        Err(_) => p
            .nao_conferido
            .push("o registro das mensagens recebidas falhou".into()),
    }
    match nao_entregues {
        0 => {}
        1 => p
            .atencao
            .push("1 resposta ficou pronta e não chegou ao canal".into()),
        n => p.atencao.push(format!(
            "{n} respostas ficaram prontas e não chegaram ao canal"
        )),
    }
    p.atencao.extend(paradas.iter().cloned());
    p
}

/// As tarefas que dizem estar rodando, mas não andam. Não conta a que espera uma pessoa nem a
/// que espera o provedor voltar.
fn paradas(execucoes: &[Execucao], agora: DateTime<Utc>) -> Vec<String> {
    execucoes
        .iter()
        .filter(|e| {
            eh_tenant_da_instalacao(&e.tenant)
                && e.pai_id.is_none()
                && matches!(e.estado, EstadoExecucao::Rodando | EstadoExecucao::Pendente)
                && e.esperando_provedor_ate.is_none()
                && agora - e.atualizada_em >= chrono::Duration::hours(PARADA_H)
        })
        .map(|e| {
            let horas = (agora - e.atualizada_em).num_hours();
            format!("uma tarefa do bot {} está parada há {horas} h", e.bot)
        })
        .collect()
}

fn parte_dos_servicos(servicos: Vec<Servico>) -> Parte {
    let mut p = Parte::nova("Serviços ligados");
    if servicos.is_empty() {
        p.nao_conferido.push("nenhum serviço está ligado".into());
    }
    for s in servicos {
        match s.situacao {
            Situacao::Ok => {}
            Situacao::Falhou(m) => p.atencao.push(format!("{}, {m}", s.nome)),
            Situacao::NaoConferido(m) => p.nao_conferido.push(format!("{}, {m}", s.nome)),
        }
    }
    p
}

/// Confere tudo agora, guarda para o painel e devolve o texto.
pub(crate) async fn fazer(st: &ExecucoesState, agora: DateTime<FixedOffset>) -> String {
    let utc = agora.with_timezone(&Utc);
    let (fuso, soar) = (*agora.offset(), st.clone());
    let locais = tokio::task::spawn_blocking(move || {
        let casa = zylos_pensar::casa_zylos(&crate::bots_api::ambiente);
        let (bancos, pasta_ilegivel) = crate::saude::bancos_da_pasta(&casa);
        let zylos = parte_do_zylos(
            &bancos,
            pasta_ilegivel.is_some(),
            &crate::saude::verificacoes(&casa, utc),
        );
        // A saúde aceita uma cópia de até 8 dias; aqui, um dia além do combinado já é atraso.
        let copia = crate::backup::agenda(
            &crate::bots_api::ambiente,
            &crate::ajustes::ler_ou_padrao().copia,
        )
        .map(|a| {
            zylos_sentinel::marcador::checar(
                &crate::backup::pasta_marcadores(&casa),
                crate::backup::VERIFICACAO_BACKUP,
                Duration::from_secs(a.horas.saturating_add(24).saturating_mul(3600)),
                utc,
            )
        });
        let cuidados = crate::aiops::cuidados_do_dia(&soar.areas.soar, utc);
        [
            zylos,
            parte_dos_cuidados(cuidados, fuso),
            parte_da_copia(copia.as_ref()),
        ]
    });
    let (locais, servicos) = tokio::join!(locais, crate::conferir_servicos::conferir(st));
    let execucoes: Vec<Execucao> = st
        .execucoes
        .iter()
        .filter_map(|kv| {
            let e = kv.value().execucao.lock().ok()?;
            (!e.estado.terminou()).then(|| e.clone())
        })
        .collect();
    let mut partes = match locais {
        Ok(p) => Vec::from(p),
        Err(_) => vec![Parte {
            nao_conferido: vec!["a conferência parou no meio".into()],
            ..Parte::nova("Funcionamento, cuidados e cópia de segurança")
        }],
    };
    partes.push(parte_das_mensagens(
        crate::mensagens_abertas::sem_resposta(),
        crate::nao_lidas::nao_entregues(),
        &paradas(&execucoes, utc),
        fuso,
    ));
    partes.push(parte_dos_servicos(servicos));
    let texto = montar(&partes);
    let guardar = json!({"quando": agora.to_rfc3339(), "texto": texto}).to_string();
    if let Err(e) = std::fs::write(crate::dados::caminho(ARQUIVO), guardar) {
        tracing::warn!(erro = %e, "não guardei o relatório diário para o painel");
    }
    texto
}

/// O relatório guardado, `{quando, texto}`, ou `null` antes do primeiro.
fn guardado() -> Response {
    let v: Option<Value> = std::fs::read(crate::dados::caminho(ARQUIVO))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok());
    Json(v).into_response()
}

/// `GET /api/v1/relatorio-diario`: o último relatório.
pub(crate) async fn get_relatorio_diario(quem: Identidade) -> Response {
    if !eh_tenant_da_instalacao(&quem.tenant) {
        return StatusCode::FORBIDDEN.into_response();
    }
    guardado()
}

/// `POST /api/v1/relatorio-diario`: confere agora, sem mandar aviso.
pub(crate) async fn post_relatorio_diario(
    State(st): State<ExecucoesState>,
    quem: Identidade,
) -> Response {
    if !quem.administra_a_instalacao() {
        return StatusCode::FORBIDDEN.into_response();
    }
    fazer(&st, chrono::Local::now().fixed_offset()).await;
    guardado()
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::collections::BTreeMap;

    fn fuso() -> FixedOffset {
        FixedOffset::west_opt(3 * 3600).unwrap()
    }

    fn vigia(s: Severity, razao: &str) -> HealthCheck {
        HealthCheck::new("marcador_verificacao", "x", s, razao, None, 0)
    }

    #[test]
    fn tudo_certo_cabe_em_duas_linhas() {
        let partes = [
            parte_do_zylos(
                &BTreeMap::from([("a.db".into(), "ok".into())]),
                false,
                &BTreeMap::new(),
            ),
            parte_da_copia(Some(&vigia(Severity::Healthy, "verificou"))),
            parte_das_mensagens(Ok(vec![]), 0, &[], fuso()),
        ];
        assert_eq!(
            montar(&partes),
            "Relatório do zylos: está tudo certo.\n\n\
             Certo: Funcionamento, Cópia de segurança, Mensagens."
        );
    }

    #[test]
    fn o_que_nao_deu_para_conferir_nunca_sai_como_certo() {
        for p in [
            parte_da_copia(None),
            parte_dos_cuidados(None, fuso()),
            parte_dos_cuidados(Some(Err("x".into())), fuso()),
            parte_das_mensagens(Err("disco".into()), 0, &[], fuso()),
            parte_dos_servicos(vec![]),
            parte_dos_servicos(vec![Servico {
                nome: "agenda".into(),
                situacao: Situacao::NaoConferido("programa local".into()),
            }]),
            parte_do_zylos(&BTreeMap::new(), true, &BTreeMap::new()),
        ] {
            let t = montar(&[p]);
            assert!(t.contains("Não conferido\n- "), "{t}");
            assert!(!t.contains("tudo certo") && !t.contains("Certo:"), "{t}");
        }
    }

    #[test]
    fn cada_problema_e_dito() {
        let servico = Servico {
            nome: "openai".into(),
            situacao: Situacao::Falhou("a chave foi recusada (HTTP 401)".into()),
        };
        let aberta = Aberta {
            canal: "telegram".into(),
            conversa: "42".into(),
            desde: 1_800_000_000,
        };
        let em = DateTime::from_timestamp(1_800_000_000, 0).unwrap();
        let cuidados = Cuidados {
            reinicios: vec![(em, "travou".into())],
            problemas: vec![(em, "falta espaço".into())],
        };
        let t = montar(&[
            parte_do_zylos(
                &BTreeMap::from([("execucoes.db".into(), "erro: x".into())]),
                false,
                &BTreeMap::from([(
                    crate::saude::SENTINELA.to_string(),
                    vigia(Severity::Critical, "verificacao_parou"),
                )]),
            ),
            parte_dos_cuidados(Some(Ok(cuidados)), fuso()),
            parte_da_copia(Some(&vigia(Severity::Critical, "verificacao_parou"))),
            parte_das_mensagens(Ok(vec![aberta]), 2, &[], fuso()),
            parte_dos_servicos(vec![servico]),
        ]);
        assert_eq!(
            t,
            "Relatório do zylos: 8 pontos pedem atenção.\n\nPede atenção\n\
             - Funcionamento: o arquivo de dados execucoes.db não abriu\n\
             - Funcionamento: a vigia de segurança parou ou reprovou\n\
             - Cuidados do zylos: reiniciei sozinho em 15/01 às 05:00. Causa: travou\n\
             - Cuidados do zylos: achei um problema em 15/01 às 05:00: falta espaço\n\
             - Cópia de segurança: a última está atrasada\n\
             - Mensagens: uma no telegram de 15/01 às 05:00 ficou sem resposta\n\
             - Mensagens: 2 respostas ficaram prontas e não chegaram ao canal\n\
             - Serviços ligados: openai, a chave foi recusada (HTTP 401)"
        );
    }

    #[test]
    fn parada_e_a_que_nao_anda_nem_espera_ninguem() {
        let agora = Utc::now();
        let nova = |estado, horas| {
            let mut e = Execucao::nova(zylos_agente::PedidoExecucao {
                bot: "redator".into(),
                sistema: String::new(),
                tarefa: "x".into(),
                historico: Vec::new(),
                limites: Default::default(),
                aprovacao: Default::default(),
                conversa_id: None,
                espaco_modo: Default::default(),
            });
            e.estado = estado;
            e.atualizada_em = agora - chrono::Duration::hours(horas);
            e
        };
        let mut sem_provedor = nova(EstadoExecucao::Rodando, 2);
        sem_provedor.esperando_provedor_ate = Some(agora);
        let v = paradas(
            &[
                nova(EstadoExecucao::Rodando, 3),
                nova(EstadoExecucao::Rodando, 0),
                nova(EstadoExecucao::AguardandoAprovacao, 3),
                sem_provedor,
            ],
            agora,
        );
        assert_eq!(v, ["uma tarefa do bot redator está parada há 3 h"]);
    }
}
