//! F33 trilha A no gateway: a evolução (`zylos-evolucao`) ligada às execuções e às rotas.
//!
//! - No começo de cada execução, as memórias do tenant entram no fim da mensagem de sistema
//!   ([`trecho_de_memoria`]).
//! - Quando uma execução de primeiro nível termina, o revisor roda em segundo plano
//!   ([`revisar_em_segundo_plano`]): grava o rastro bruto e, se a conversa tem sinais, chama o
//!   modelo do próprio bot dentro do teto diário (US$ 0,30).
//! - Cada mudança é um commit no `~/.zylos/conhecimento` e uma entrada `evolucao.mudanca` no
//!   livro de evidências.
//!
//! - Quando o dia vira, o resumo de ontem vai para `estado/resumos/<dia>.md` e, se algo
//!   mudou, para o Telegram ([`resumo_do_dia`]).
//!
//! Ambiente: `ZYLOS_EVOLUCAO` = `desligado` (não liga), `observar` (nível 0: só propõe) ou
//! vazio/`sozinho` (nível 1, o padrão aprovado em 02/12/2026).
//!
//! - Com o zylos ocioso, uma vez por dia, o laço de melhoria da F36 ([`laco_ocioso`]) tenta
//!   melhorar a skill de `estado/heldout/alvo.json` contra `estado/heldout/casos.json`
//!   (sub-teto US$ 0,05). `ZYLOS_EVOLUCAO_BOT` avalia, `ZYLOS_EVOLUCAO_PROPONENTE` (opcional,
//!   outro modelo) propõe; `ZYLOS_EVOLUCAO_LACO=desligado` desliga.
//!
//! - Trilha D (D.3): com `ZYLOS_CACADOR_REPO` apontando para o código do zylos, o caçador de
//!   falhas roda uma vez por dia ([`cacar_da_noite`]): `ZYLOS_CACADOR_BOT` caça e
//!   `ZYLOS_CACADOR_JUIZ` (outra família de modelo) julga. Noite sem caçada aparece no resumo
//!   como falha.
//!
//! ## Endpoints (sob `/api/v1`, só quem administra a instalação: o conhecimento é da máquina)
//! - `GET  /evolucao/resumo?dia=AAAA-MM-DD`  resumo do dia (JSON e `markdown`)
//! - `GET  /evolucao/historico?limite=N`     últimos commits do conhecimento
//! - `GET  /evolucao/propostas`              propostas (pendentes primeiro)
//! - `POST /evolucao/propostas/:id/aprovar`  aplica a proposta
//! - `POST /evolucao/propostas/:id/rejeitar` guarda como rejeitada
//! - `POST /evolucao/desfazer`               `{"commit": "..."}` ou `{"desde": "RFC 3339"}`;
//!   sem corpo, tudo que mudou sozinho hoje
//! - `GET  /evolucao/lacos`                  laços de melhoria pausados (36.9): retomam
//!   sozinhos na próxima volta, do ponto em que pararam
//! - `POST /evolucao/lacos/:id/descartar`    apaga o checkpoint: o laço recomeça do zero
//! - `POST /evolucao/cacar`                  caça falhas agora (trilha D)
//! - `GET  /evolucao/cacador?dia=AAAA-MM-DD`  relatório do caçador do dia

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use axum::{
    extract::{Path as Caminho, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use chrono::{DateTime, NaiveDate, Utc};
use serde::Deserialize;
use serde_json::json;
use zylos_evidence_ledger::AppendRequest;
use zylos_evolucao::cacador;
use zylos_evolucao::curador::{self, Contadores, Regras};
use zylos_evolucao::minerador::{self, Mineracao};
use zylos_evolucao::pesquisador::{Buscador, Pauta, Pesquisador, ResultadoBusca, Rodada};
use zylos_evolucao::{
    memoria, Conversa, ErroEvolucao, Evolucao, LivroEmMemoria, LivroEvolucao, Nivel, Pastas,
    Politica, RegistroEvolucao, ResumoDiario, Revisor, TIPO_EVIDENCIA,
};

use crate::identidade::IdentidadeAdmin;
use crate::livro::LivroGateway;

/// A evolução do gateway.
pub struct EvolucaoGateway {
    pub ev: Evolucao,
    pub contadores: Mutex<Contadores>,
    /// Pauta do pesquisador (33.6); uma tarefa mexe por vez.
    pub pauta: tokio::sync::Mutex<Pauta>,
    /// Quando o curador rodou pela última vez (`estado/curador.json`).
    pub curador_rodou: Mutex<Option<DateTime<Utc>>>,
}

/// O livro de evidências do gateway visto pela evolução.
struct LivroDoGateway(Arc<LivroGateway>);

#[async_trait]
impl LivroEvolucao for LivroDoGateway {
    async fn registrar(&self, r: &RegistroEvolucao) -> Result<String, String> {
        let payload = serde_json::to_value(r).map_err(|e| e.to_string())?;
        let e = self
            .0
            .anexar(AppendRequest {
                evidence_type: TIPO_EVIDENCIA.into(),
                actor: "zylos-evolucao".into(),
                description: r.motivo.clone(),
                payload,
                tags: vec![r.commit.clone()],
            })
            .await?;
        Ok(e.id)
    }
}

impl EvolucaoGateway {
    /// Abre na casa dada.
    pub fn abrir(
        casa: &Path,
        nivel: Nivel,
        livro: Option<Arc<LivroGateway>>,
    ) -> Result<Self, ErroEvolucao> {
        let livro: Arc<dyn LivroEvolucao> = match livro {
            Some(l) => Arc::new(LivroDoGateway(l)),
            None => Arc::new(LivroEmMemoria::default()),
        };
        let pastas = Pastas::na_casa(casa);
        let contadores = Contadores::abrir(pastas.contadores())?;
        let pauta = Pauta::abrir(pastas.pauta())?;
        let curador_rodou = std::fs::read_to_string(pastas.estado.join("curador.txt"))
            .ok()
            .and_then(|t| DateTime::parse_from_rfc3339(t.trim()).ok())
            .map(|d| d.with_timezone(&Utc));
        let ev = Evolucao::abrir(pastas, Politica { nivel }, livro)?;
        Ok(Self {
            ev,
            contadores: Mutex::new(contadores),
            pauta: tokio::sync::Mutex::new(pauta),
            curador_rodou: Mutex::new(curador_rodou),
        })
    }
}

/// Liga a evolução conforme `ZYLOS_EVOLUCAO`. Falha (sem `git`, pasta sem permissão) não
/// derruba o gateway: fica desligada e avisa no log.
pub fn do_ambiente(
    ambiente: &dyn Fn(&str) -> Option<String>,
    livro: Option<Arc<LivroGateway>>,
) -> Option<Arc<EvolucaoGateway>> {
    let modo = ambiente("ZYLOS_EVOLUCAO").unwrap_or_default();
    let nivel = match modo.trim() {
        "desligado" | "0" | "false" => return None,
        "observar" => Nivel::Observar,
        _ => Nivel::Sozinho,
    };
    let casa = zylos_pensar::casa_zylos(ambiente);
    match EvolucaoGateway::abrir(&casa, nivel, livro) {
        Ok(e) => {
            tracing::info!(nivel = ?nivel, pasta = %casa.join("conhecimento").display(), "evolução ligada");
            Some(Arc::new(e))
        }
        Err(e) => {
            tracing::warn!(erro = %e, "evolução desligada");
            None
        }
    }
}

/// O trecho de memória do tenant para o fim da mensagem de sistema.
pub fn trecho_de_memoria(evo: &EvolucaoGateway, tenant: &str) -> Option<String> {
    match memoria::para_prompt(evo.ev.conhecimento(), tenant) {
        Ok(t) => t,
        Err(e) => {
            tracing::warn!(erro = %e, "memória da evolução ilegível");
            None
        }
    }
}

/// Revisa uma execução terminada sem segurar quem chamou.
pub fn revisar_em_segundo_plano(
    evo: Arc<EvolucaoGateway>,
    cerebro: Arc<dyn zylos_agente::Cerebro>,
    precos: Arc<crate::precos::Precos>,
    conversa: Conversa,
) {
    let Ok(h) = tokio::runtime::Handle::try_current() else {
        return;
    };
    h.spawn(async move {
        let revisor = Revisor {
            cerebro,
            tarifa: Arc::new(move |p, m, e, s| precos.custo_usd(p, m, e, s)),
        };
        match revisor
            .revisar(&evo.ev, Some(&evo.contadores), &conversa)
            .await
        {
            Ok(rel) => {
                if !rel.pesquisar.is_empty() {
                    let mut p = evo.pauta.lock().await;
                    let origem = format!("{}#{}", conversa.bot, conversa.execucao_id);
                    for q in &rel.pesquisar {
                        p.anotar(q, &origem, Utc::now());
                    }
                    if let Err(e) = p.salvar() {
                        tracing::warn!(erro = %e, "pauta do pesquisador não gravada");
                    }
                }
                if rel.esgotou_agora {
                    tracing::warn!(
                        teto = evo.ev.orcamento().teto_usd(),
                        "evolução bateu o teto do dia e parou até amanhã"
                    );
                }
                tracing::debug!(execucao = %conversa.execucao_id, sinais = ?rel.sinais, memorias = rel.memorias.len(), "revisão feita");
            }
            Err(e) => tracing::warn!(erro = %e, execucao = %conversa.execucao_id, "revisão falhou"),
        }
    });
}

/// O `web.buscar` do registro de ferramentas do gateway.
struct BuscaDoGateway(crate::execucoes_api::ExecucoesState);

#[async_trait]
impl Buscador for BuscaDoGateway {
    async fn buscar(&self, consulta: &str) -> Result<Vec<ResultadoBusca>, String> {
        let reg = self
            .0
            .ferramentas
            .read()
            .map_err(|_| "registro de ferramentas travado".to_string())?
            .filtrar(|n| n == "web.buscar");
        let ctx = zylos_ferramentas::Contexto {
            id_execucao: "evolucao-pesquisador".into(),
            cancelar: tokio_util::sync::CancellationToken::new(),
            pasta_trabalho: None,
            bot: None,
            tenant: None,
            ..Default::default()
        };
        let saida = reg
            .chamar(
                "web.buscar",
                json!({"consulta": consulta, "max_resultados": 5}),
                &ctx,
            )
            .await
            .map_err(|e| e.to_string())?;
        Ok(saida
            .dados
            .as_ref()
            .and_then(|d| d["resultados"].as_array())
            .map(|l| {
                l.iter()
                    .map(|r| ResultadoBusca {
                        titulo: r["title"].as_str().unwrap_or_default().to_string(),
                        url: r["url"].as_str().unwrap_or_default().to_string(),
                        trecho: r["snippet"].as_str().unwrap_or_default().to_string(),
                    })
                    .collect()
            })
            .unwrap_or_default())
    }
}

/// Intervalo do laço ocioso.
pub const INTERVALO_OCIOSO: std::time::Duration = std::time::Duration::from_secs(600);

/// Uma volta do laço ocioso: com o zylos parado há 2 h, roda o curador (no máximo a cada 7
/// dias) e pesquisa um item vencido da pauta. Devolve o que o pesquisador fez.
pub async fn volta_ociosa(
    evo: &Arc<EvolucaoGateway>,
    st: &crate::execucoes_api::ExecucoesState,
    agora: DateTime<Utc>,
) -> Option<Rodada> {
    let regras = Regras::default();
    let (rodando, ultima) = crate::execucoes_api::atividade(st);
    let ultima = ultima.unwrap_or(agora - regras.ocioso_minimo);
    if rodando || agora - ultima < regras.ocioso_minimo {
        return None;
    }
    let rodou = *evo.curador_rodou.lock().unwrap_or_else(|e| e.into_inner());
    if curador::deve_rodar(agora, rodou, ultima, &regras) {
        let plano = {
            let g = evo.contadores.lock().unwrap_or_else(|e| e.into_inner());
            curador::planejar(&g, evo.ev.conhecimento(), agora, &regras)
        };
        let (rel, mudanca) = plano;
        if let Some(m) = mudanca {
            match evo.ev.propor(zylos_evolucao::Acao::Arquivar, m).await {
                Ok(zylos_evolucao::Desfecho::Aplicada { .. }) => {
                    let mut g = evo.contadores.lock().unwrap_or_else(|e| e.into_inner());
                    curador::marcar_arquivadas(&mut g, &rel);
                    let _ = g.salvar();
                }
                Ok(_) => {}
                Err(e) => tracing::warn!(erro = %e, "curador falhou"),
            }
        }
        *evo.curador_rodou.lock().unwrap_or_else(|e| e.into_inner()) = Some(agora);
        let _ = std::fs::write(
            evo.ev.pastas().estado.join("curador.txt"),
            agora.to_rfc3339(),
        );
        tracing::info!(
            paradas = rel.paradas.len(),
            arquivadas = rel.arquivadas.len(),
            "curador rodou"
        );
    }
    if let Some(r) = laco_ocioso(evo, st, agora).await {
        tracing::info!(
            fim = ?r.fim,
            aceitos = r.aceitos.len(),
            licoes = r.licoes,
            gasto_usd = r.gasto_usd,
            "laço de melhoria rodou"
        );
    }
    let mut pauta = evo.pauta.lock().await;
    let item = pauta.proximo(agora)?;
    let bot = std::env::var("ZYLOS_EVOLUCAO_BOT")
        .ok()
        .filter(|b| !b.trim().is_empty())
        .or_else(|| item.origem.split_once('#').map(|(b, _)| b.to_string()))?;
    let cerebro =
        match crate::execucoes_api::cerebro_do_bot(st, zylos_agente::TENANT_LOCAL, &bot).await {
            Ok(c) => c,
            Err(e) => {
                tracing::debug!(erro = %e, bot, "pesquisador sem modelo");
                return None;
            }
        };
    let precos = st.precos.clone();
    let p = Pesquisador {
        cerebro,
        tarifa: Arc::new(move |pr, m, e, s| precos.custo_usd(pr, m, e, s)),
        buscador: Arc::new(BuscaDoGateway(st.clone())),
    };
    match p.rodar_uma(&evo.ev, &mut pauta, agora).await {
        Ok(r) => Some(r),
        Err(e) => {
            tracing::warn!(erro = %e, "pesquisador falhou");
            None
        }
    }
}

/// Intervalo mínimo entre dois laços de melhoria ociosos.
pub const INTERVALO_LACO: chrono::Duration = chrono::Duration::hours(24);
/// Sub-teto de um laço ocioso (dentro do teto diário da evolução).
pub const SUB_TETO_LACO_USD: f64 = 0.05;

/// Onde fica a skill melhorada que não conseguiu ser gravada: `estado/laco-pendente/<skill>.md`.
fn caminho_pendente(estado: &Path, skill: &str) -> PathBuf {
    estado.join("laco-pendente").join(format!("{skill}.md"))
}

/// Guarda o texto melhorado para não perder o que o laço pagou para descobrir.
fn guardar_pendente(estado: &Path, skill: &str, texto: &str) -> std::io::Result<()> {
    let caminho = caminho_pendente(estado, skill);
    if let Some(pasta) = caminho.parent() {
        std::fs::create_dir_all(pasta)?;
    }
    std::fs::write(caminho, texto)
}

/// A mudança que grava a skill: sozinha se `propria`, senão vira proposta.
fn mudanca_da_skill(
    alvo: &zylos_evolucao::proponente::Alvo,
    caminho: String,
    novo: String,
    motivo: String,
) -> (zylos_evolucao::Acao, zylos_evolucao::Mudanca) {
    let acao = if alvo.propria {
        zylos_evolucao::Acao::SkillPropria
    } else {
        zylos_evolucao::Acao::SkillExterna
    };
    let m = zylos_evolucao::Mudanca {
        origem: zylos_evolucao::Origem::automatica("laco-melhoria"),
        motivo,
        acao: None,
        escritas: vec![zylos_evolucao::Escrita::texto(caminho, novo)],
    };
    (acao, m)
}

/// Regrava uma melhoria pendente (custo zero: nenhum modelo). `true` = gravou e apagou o pendente.
async fn aplicar_pendente(
    evo: &Arc<EvolucaoGateway>,
    alvo: &zylos_evolucao::proponente::Alvo,
) -> bool {
    let arquivo = caminho_pendente(&evo.ev.pastas().estado, &alvo.skill);
    let Ok(texto) = std::fs::read_to_string(&arquivo) else {
        return false;
    };
    let motivo = format!(
        "Nova tentativa de gravar a melhoria pendente da skill {}",
        alvo.skill
    );
    let (acao, m) = mudanca_da_skill(
        alvo,
        format!("skills/{}/SKILL.md", alvo.skill),
        texto,
        motivo,
    );
    match evo.ev.propor(acao, m).await {
        Ok(_) => {
            if let Err(e) = std::fs::remove_file(&arquivo) {
                tracing::warn!(erro = %e, "melhoria gravada, mas o pendente não foi apagado");
            }
            true
        }
        Err(e) => {
            tracing::warn!(erro = %e, "melhoria pendente ainda não pôde ser gravada");
            false
        }
    }
}

/// F36: com o zylos ocioso, roda um laço de melhoria sobre a skill de `estado/heldout/alvo.json`
/// contra os casos de `estado/heldout/casos.json` (no máximo uma vez por dia). Sem alvo, sem
/// casos, sem a skill ou sem `ZYLOS_EVOLUCAO_BOT`, não faz nada. `ZYLOS_EVOLUCAO_LACO=desligado`
/// desliga. Quem propõe pode ser outro bot (`ZYLOS_EVOLUCAO_PROPONENTE`), com outro modelo.
/// A skill melhorada vai para o conhecimento por `propor`: sozinha se `propria`, senão vira
/// proposta para a pessoa aprovar.
pub async fn laco_ocioso(
    evo: &Arc<EvolucaoGateway>,
    st: &crate::execucoes_api::ExecucoesState,
    agora: DateTime<Utc>,
) -> Option<zylos_evolucao::laco::RelatorioFinal> {
    use zylos_evolucao::laco::{rodar_laco, ConfigLaco};
    use zylos_evolucao::proponente::{ler_alvo, ler_casos, AvaliadorModelo, ProponenteModelo};

    if std::env::var("ZYLOS_EVOLUCAO_LACO").is_ok_and(|v| v.trim() == "desligado") {
        return None;
    }
    // Lê o alvo antes da marca de 24 h: uma melhoria que não conseguiu ser gravada fica
    // pendente e é regravada sem chamar modelo nenhum.
    let pasta = evo.ev.pastas().heldout();
    let alvo = ler_alvo(&pasta).ok().flatten()?;
    if caminho_pendente(&evo.ev.pastas().estado, &alvo.skill).exists() {
        aplicar_pendente(evo, &alvo).await;
        return None;
    }
    let marca = evo.ev.pastas().estado.join("laco-ultimo.txt");
    let ultimo = std::fs::read_to_string(&marca)
        .ok()
        .and_then(|s| DateTime::parse_from_rfc3339(s.trim()).ok())
        .map(|d| d.with_timezone(&Utc));
    if ultimo.is_some_and(|u| agora - u < INTERVALO_LACO) {
        return None;
    }
    let casos = ler_casos(&pasta).ok()?;
    if casos.is_empty() {
        return None;
    }
    let caminho = format!("skills/{}/SKILL.md", alvo.skill);
    let atual = evo.ev.conhecimento().ler(&caminho).ok().flatten()?;
    let bot = std::env::var("ZYLOS_EVOLUCAO_BOT")
        .ok()
        .filter(|b| !b.trim().is_empty())?;
    let juiz = crate::execucoes_api::cerebro_do_bot(st, zylos_agente::TENANT_LOCAL, &bot)
        .await
        .map_err(|e| tracing::debug!(erro = %e, bot, "laço sem modelo"))
        .ok()?;
    let proponente = match std::env::var("ZYLOS_EVOLUCAO_PROPONENTE")
        .ok()
        .filter(|b| !b.trim().is_empty())
    {
        Some(b) => crate::execucoes_api::cerebro_do_bot(st, zylos_agente::TENANT_LOCAL, &b)
            .await
            .map_err(|e| tracing::debug!(erro = %e, bot = b, "proponente sem modelo"))
            .ok()?,
        None => juiz.clone(),
    };
    // Marca antes de rodar: um laço que cai não tenta de novo a cada 10 minutos.
    let _ = std::fs::write(&marca, agora.to_rfc3339());

    let texto = Arc::new(Mutex::new(atual.clone()));
    let suporte = casos.iter().filter(|c| c.grupo == alvo.falha_alvo).count();
    // Preço do mais caro dos dois (juiz e proponente), para o sub-teto não ser estourado
    // quando o proponente é um modelo mais caro que o do bot.
    let preco = |c: &Arc<dyn zylos_agente::Cerebro>| {
        let (p, m) = (c.provedor().to_string(), c.modelo().to_string());
        let e = st.precos.custo_usd(&p, &m, 1_000_000, 0);
        let s = st.precos.custo_usd(&p, &m, 0, 1_000_000);
        match (e, s) {
            (Some(e), Some(s)) => (e + s) / 2.0,
            // Sem preço (local, assinatura): conta como barato, o sub-teto ainda limita.
            _ => 1.0,
        }
    };
    let usd_por_milhao = preco(&juiz).max(preco(&proponente));
    let cfg = ConfigLaco {
        id: format!("skill-{}", alvo.skill),
        dominio: alvo.skill.clone(),
        modo: alvo.modo,
        sub_teto_usd: SUB_TETO_LACO_USD,
        usd_por_milhao,
        suporte_do_alvo: suporte,
        regras: zylos_evolucao::portao::Regras {
            rodadas_total: 6,
            ..Default::default()
        },
    };
    let prop = ProponenteModelo {
        cerebro: proponente,
        alvo: alvo.clone(),
        texto_atual: texto.clone(),
        por_rodada: 3,
    };
    let av = AvaliadorModelo::novo(juiz, casos.clone(), texto.clone());
    let aval: Vec<_> = casos.iter().map(|c| c.para_aval()).collect();
    let adotado = texto.clone();
    let mut adotar = move |c: &zylos_evolucao::portao::Candidato| {
        *adotado.lock().unwrap_or_else(|e| e.into_inner()) = c.texto.clone();
    };
    let hoje = zylos_evolucao::orcamento::hoje_local();
    let rel = match rodar_laco(&evo.ev, &cfg, &prop, &av, &aval, hoje, &mut adotar).await {
        Ok(r) => r,
        Err(e) => {
            tracing::warn!(erro = %e, "laço de melhoria falhou");
            return None;
        }
    };
    let novo = texto.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if !rel.aceitos.is_empty() && novo.trim() != atual.trim() {
        let motivo = format!(
            "Laço de melhoria melhora a skill {} ({} edição(ões) aceita(s))",
            alvo.skill,
            rel.aceitos.len()
        );
        let (acao, m) = mudanca_da_skill(&alvo, caminho, novo.clone(), motivo);
        if let Err(e) = evo.ev.propor(acao, m).await {
            tracing::warn!(erro = %e, "laço não conseguiu gravar a skill; fica pendente");
            // Guarda o texto para regravar na próxima volta sem gastar com modelo de novo.
            if let Err(e) = guardar_pendente(&evo.ev.pastas().estado, &alvo.skill, &novo) {
                tracing::error!(erro = %e, "nem a melhoria pendente pôde ser guardada");
            }
        }
    }
    Some(rel)
}

/// Que dia resumir agora: o de ontem, uma vez, quando o dia local virou. Na primeira volta
/// (nada guardado) só marca hoje, para não mandar um resumo velho ao ligar.
pub fn dia_a_resumir(ultimo: Option<NaiveDate>, hoje: NaiveDate) -> (Option<NaiveDate>, NaiveDate) {
    match ultimo {
        Some(u) if u < hoje => (hoje.pred_opt(), hoje),
        Some(u) => (None, u),
        None => (None, hoje),
    }
}

/// Resumo diário (33.7): quando o dia vira, grava `estado/resumos/<dia>.md` e, se algo mudou
/// ou espera aprovação, manda pelo Telegram (`ZYLOS_TELEGRAM_CHATS` com ids).
pub async fn resumo_do_dia(evo: &Arc<EvolucaoGateway>, hoje: NaiveDate) -> Option<String> {
    let estado = evo.ev.pastas().estado.clone();
    let marca = estado.join("resumo.txt");
    let ultimo = std::fs::read_to_string(&marca)
        .ok()
        .and_then(|t| NaiveDate::parse_from_str(t.trim(), "%Y-%m-%d").ok());
    let (dia, novo) = dia_a_resumir(ultimo, hoje);
    if ultimo != Some(novo) {
        let _ = std::fs::write(&marca, novo.format("%Y-%m-%d").to_string());
    }
    let dia = dia?;
    let e = Arc::clone(evo);
    let r = tokio::task::spawn_blocking(move || ResumoDiario::montar(&e.ev, dia, &chrono::Local))
        .await
        .ok()?
        .map_err(|x| tracing::warn!(erro = %x, "resumo diário falhou"))
        .ok()?;
    let mut md = r.para_markdown();
    let mut avisar_mesmo_assim = false;
    if raiz_do_cacador().is_some() {
        let linha = cacador::situacao_da_noite(evo.ev.pastas(), dia);
        avisar_mesmo_assim = linha.starts_with("FALHA")
            || cacador::ler_relatorio(evo.ev.pastas(), dia)
                .is_some_and(|c| c.confirmados().next().is_some());
        md.push_str(&format!("\n## Caçador de falhas\n\n{linha}\n"));
    }
    let pasta = estado.join("resumos");
    let _ = std::fs::create_dir_all(&pasta);
    let _ = std::fs::write(pasta.join(format!("{}.md", dia.format("%Y-%m-%d"))), &md);
    if r.tem_novidade() || avisar_mesmo_assim {
        let n = crate::canais_api::avisar(&md).await;
        tracing::info!(%dia, chats = n, "resumo diário da evolução");
    }
    Some(md)
}

/// Quantas execuções terminadas o minerador olha de cada vez.
pub const MINERAR_ULTIMAS: usize = 500;

/// Minerador de erros (33.5): falhas do harness que se repetem viram casos herméticos em
/// `estado/casos` (conhecidos) ou `estado/heldout` (separados). Não gasta nada (replay sem
/// modelo).
pub async fn minerar_agora(
    evo: &Arc<EvolucaoGateway>,
    st: &crate::execucoes_api::ExecucoesState,
) -> Result<Mineracao, String> {
    let execucoes = crate::execucoes_api::terminadas_recentes(st, MINERAR_ULTIMAS);
    let perfis = zylos_ferramentas::Registro::padrao_do_ambiente(&|_| None);
    minerador::minerar(
        &execucoes,
        &perfis,
        evo.ev.pastas(),
        &zylos_evolucao::portao::Regras::default(),
    )
    .await
}

/// Mina uma vez por dia, quando o dia local vira (marca em `estado/minerador.txt`).
pub async fn minerar_do_dia(
    evo: &Arc<EvolucaoGateway>,
    st: &crate::execucoes_api::ExecucoesState,
    hoje: NaiveDate,
) -> Option<Mineracao> {
    let marca = evo.ev.pastas().estado.join("minerador.txt");
    let ultimo = std::fs::read_to_string(&marca)
        .ok()
        .and_then(|t| NaiveDate::parse_from_str(t.trim(), "%Y-%m-%d").ok());
    if ultimo == Some(hoje) {
        return None;
    }
    let _ = std::fs::write(&marca, hoje.format("%Y-%m-%d").to_string());
    match minerar_agora(evo, st).await {
        Ok(m) => {
            tracing::info!(
                execucoes = m.execucoes,
                grupos = m.grupos,
                novos = m.novos.len(),
                "minerador de erros"
            );
            Some(m)
        }
        Err(e) => {
            tracing::warn!(erro = %e, "minerador de erros falhou");
            None
        }
    }
}

/// Trilha D: onde está o código que o caçador lê (`ZYLOS_CACADOR_REPO`). Sem isso o caçador
/// está desligado e o resumo não fala dele.
pub fn raiz_do_cacador() -> Option<PathBuf> {
    std::env::var("ZYLOS_CACADOR_REPO")
        .ok()
        .filter(|r| !r.trim().is_empty())
        .map(|r| PathBuf::from(r.trim()))
}

/// `cargo check` sem travar o runtime: num runtime de várias linhas de execução, avisa o tokio
/// que esta vai ficar ocupada.
struct CargoNoFundo;

impl cacador::Checador for CargoNoFundo {
    fn cargo_check(&self, raiz: &Path, crate_: &str) -> Result<(), String> {
        let rodar = || cacador::CargoDeVerdade.cargo_check(raiz, crate_);
        match tokio::runtime::Handle::try_current() {
            Ok(h) if h.runtime_flavor() == tokio::runtime::RuntimeFlavor::MultiThread => {
                tokio::task::block_in_place(rodar)
            }
            _ => rodar(),
        }
    }
}

/// Os crates com testes, dos caçados há mais tempo (ou nunca) para os mais recentes.
pub fn ordem_da_cacada(pastas: &zylos_evolucao::Pastas, candidatos: &[String]) -> Vec<String> {
    let mut ultima: std::collections::BTreeMap<String, NaiveDate> = Default::default();
    if let Ok(ls) = std::fs::read_dir(cacador::pasta_do_cacador(pastas)) {
        for e in ls.flatten() {
            let Some(r) = std::fs::read_to_string(e.path())
                .ok()
                .and_then(|t| serde_json::from_str::<cacador::RelatorioCacada>(&t).ok())
            else {
                continue;
            };
            for c in r.crates {
                let d = ultima.entry(c).or_insert(r.dia);
                if r.dia > *d {
                    *d = r.dia;
                }
            }
        }
    }
    let mut v = candidatos.to_vec();
    v.sort_by(|a, b| (ultima.get(a), a).cmp(&(ultima.get(b), b)));
    v
}

fn bot_do_ambiente(var: &str) -> Option<String> {
    std::env::var(var)
        .ok()
        .filter(|b| !b.trim().is_empty())
        .map(|b| b.trim().to_string())
}

/// Caça agora (trilha D): monta caçador e juiz pelos bots do ambiente, roda, grava o relatório
/// e as propostas dos achados confirmados, e avisa se achou algo ou se não conseguiu caçar.
pub async fn cacar_agora(
    evo: &Arc<EvolucaoGateway>,
    st: &crate::execucoes_api::ExecucoesState,
    dia: NaiveDate,
) -> cacador::RelatorioCacada {
    let mut cfg = cacador::ConfigCacada::default();
    let r = match montar_cacada(st, &mut cfg).await {
        Err(motivo) => cacador::RelatorioCacada::sem_cacada(dia, &cfg, motivo),
        Ok((raiz, c, j)) => {
            let candidatos = cacador::crates_com_testes(&raiz);
            let ordem = ordem_da_cacada(evo.ev.pastas(), &candidatos);
            cacador::cacar(dia, &cfg, &raiz, &ordem, &*c, &*j, &CargoNoFundo).await
        }
    };
    if let Err(e) = cacador::gravar_relatorio(evo.ev.pastas(), &r) {
        tracing::warn!(erro = %e, "não gravei o relatório do caçador");
    }
    let mut propostas = 0;
    for j in r.confirmados() {
        match cacador::gravar_proposta(evo.ev.pastas(), j) {
            Ok(_) => propostas += 1,
            Err(e) => tracing::warn!(erro = %e, "não gravei a proposta do caçador"),
        }
    }
    tracing::info!(cacou = r.cacou, propostas, "caçador de falhas");
    if !r.cacou || propostas > 0 {
        crate::canais_api::avisar(&r.linha_de_resumo()).await;
    }
    r
}

async fn montar_cacada(
    st: &crate::execucoes_api::ExecucoesState,
    cfg: &mut cacador::ConfigCacada,
) -> Result<
    (
        PathBuf,
        Arc<dyn zylos_agente::Cerebro>,
        Arc<dyn zylos_agente::Cerebro>,
    ),
    String,
> {
    let raiz = raiz_do_cacador().ok_or("ZYLOS_CACADOR_REPO não diz onde está o código do zylos")?;
    if !raiz.join("Cargo.toml").is_file() {
        return Err(format!("{} não tem Cargo.toml", raiz.display()));
    }
    let bot_c = bot_do_ambiente("ZYLOS_CACADOR_BOT").ok_or("falta ZYLOS_CACADOR_BOT")?;
    let bot_j = bot_do_ambiente("ZYLOS_CACADOR_JUIZ").ok_or("falta ZYLOS_CACADOR_JUIZ")?;
    let c = crate::execucoes_api::cerebro_do_bot(st, zylos_agente::TENANT_LOCAL, &bot_c)
        .await
        .map_err(|e| format!("bot caçador {bot_c} sem modelo: {e}"))?;
    let j = crate::execucoes_api::cerebro_do_bot(st, zylos_agente::TENANT_LOCAL, &bot_j)
        .await
        .map_err(|e| format!("bot juiz {bot_j} sem modelo: {e}"))?;
    cfg.modelo_cacador = c.modelo().to_string();
    cfg.modelo_juiz = j.modelo().to_string();
    cfg.validar()?;
    Ok((raiz, c, j))
}

/// Caça uma vez por dia (marca em `estado/cacador.txt`), só com `ZYLOS_CACADOR_REPO`.
pub async fn cacar_da_noite(
    evo: &Arc<EvolucaoGateway>,
    st: &crate::execucoes_api::ExecucoesState,
    hoje: NaiveDate,
) -> Option<cacador::RelatorioCacada> {
    raiz_do_cacador()?;
    let marca = evo.ev.pastas().estado.join("cacador.txt");
    let ultimo = std::fs::read_to_string(&marca)
        .ok()
        .and_then(|t| NaiveDate::parse_from_str(t.trim(), "%Y-%m-%d").ok());
    if ultimo == Some(hoje) {
        return None;
    }
    let _ = std::fs::write(&marca, hoje.format("%Y-%m-%d").to_string());
    Some(cacar_agora(evo, st, hoje).await)
}

/// Liga o laço ocioso em segundo plano.
pub fn ligar_laco_ocioso(evo: Arc<EvolucaoGateway>, st: crate::execucoes_api::ExecucoesState) {
    let Ok(h) = tokio::runtime::Handle::try_current() else {
        return;
    };
    h.spawn(async move {
        let mut t = tokio::time::interval(INTERVALO_OCIOSO);
        t.tick().await;
        loop {
            t.tick().await;
            resumo_do_dia(&evo, chrono::Local::now().date_naive()).await;
            minerar_do_dia(&evo, &st, chrono::Local::now().date_naive()).await;
            cacar_da_noite(&evo, &st, chrono::Local::now().date_naive()).await;
            if let Some(r) = volta_ociosa(&evo, &st, Utc::now()).await {
                tracing::info!(rodada = ?r, "pesquisador");
            }
        }
    });
}

type Estado = Option<Arc<EvolucaoGateway>>;

fn desligada() -> Response {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        Json(json!({"error": "a evolução está desligada (ZYLOS_EVOLUCAO=desligado ou sem git)"})),
    )
        .into_response()
}

fn erro(e: ErroEvolucao) -> Response {
    let status = match e {
        ErroEvolucao::PropostaDesconhecida(_) | ErroEvolucao::CommitDesconhecido(_) => {
            StatusCode::NOT_FOUND
        }
        ErroEvolucao::CaminhoProibido(_) | ErroEvolucao::MudancaVazia => StatusCode::BAD_REQUEST,
        ErroEvolucao::Git { .. } => StatusCode::CONFLICT,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    };
    (status, Json(json!({"error": e.to_string()}))).into_response()
}

#[derive(Debug, Deserialize)]
struct ConsultaResumo {
    dia: Option<NaiveDate>,
}

async fn resumo(
    State(st): State<Estado>,
    _quem: IdentidadeAdmin,
    Query(q): Query<ConsultaResumo>,
) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    let dia = q.dia.unwrap_or_else(zylos_evolucao::orcamento::hoje_local);
    let r = tokio::task::spawn_blocking(move || ResumoDiario::montar(&evo.ev, dia, &chrono::Local))
        .await;
    match r {
        Ok(Ok(r)) => Json(json!({"resumo": r, "markdown": r.para_markdown()})).into_response(),
        Ok(Err(e)) => erro(e),
        Err(e) => erro(ErroEvolucao::Livro(e.to_string())),
    }
}

#[derive(Debug, Deserialize)]
struct ConsultaHistorico {
    limite: Option<usize>,
}

async fn historico(
    State(st): State<Estado>,
    _quem: IdentidadeAdmin,
    Query(q): Query<ConsultaHistorico>,
) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    let limite = q.limite.unwrap_or(50).clamp(1, 500);
    match tokio::task::spawn_blocking(move || evo.ev.conhecimento().historico(limite)).await {
        Ok(Ok(v)) => Json(json!({"commits": v})).into_response(),
        Ok(Err(e)) => erro(e),
        Err(e) => erro(ErroEvolucao::Livro(e.to_string())),
    }
}

async fn propostas(State(st): State<Estado>, _quem: IdentidadeAdmin) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    match evo.ev.propostas() {
        Ok(mut v) => {
            v.sort_by_key(|p| p.estado != zylos_evolucao::EstadoProposta::Pendente);
            Json(json!({"propostas": v})).into_response()
        }
        Err(e) => erro(e),
    }
}

async fn aprovar(
    State(st): State<Estado>,
    IdentidadeAdmin(quem): IdentidadeAdmin,
    Caminho(id): Caminho<String>,
) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    match evo.ev.aprovar(&id, &quem.dono).await {
        Ok(d) => Json(json!({"desfecho": d})).into_response(),
        Err(e) => erro(e),
    }
}

async fn rejeitar(
    State(st): State<Estado>,
    IdentidadeAdmin(quem): IdentidadeAdmin,
    Caminho(id): Caminho<String>,
) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    match evo.ev.rejeitar(&id, &quem.dono) {
        Ok(p) => Json(json!({"proposta": p})).into_response(),
        Err(e) => erro(e),
    }
}

#[derive(Debug, Default, Deserialize)]
struct PedidoDesfazer {
    commit: Option<String>,
    desde: Option<DateTime<Utc>>,
}

async fn desfazer(
    State(st): State<Estado>,
    _quem: IdentidadeAdmin,
    corpo: Option<Json<PedidoDesfazer>>,
) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    let p = corpo.map(|Json(p)| p).unwrap_or_default();
    let r = match p.commit {
        Some(c) => evo.ev.desfazer(&c).await.map(|c| vec![c]),
        None => {
            let desde = p.desde.unwrap_or_else(|| {
                zylos_evolucao::resumo::limites_do_dia(
                    zylos_evolucao::orcamento::hoje_local(),
                    &chrono::Local,
                )
                .0
            });
            evo.ev.desfazer_automaticas(desde).await
        }
    };
    match r {
        Ok(v) => Json(json!({"desfeitos": v})).into_response(),
        Err(e) => erro(e),
    }
}

async fn lacos(State(st): State<Estado>, _quem: IdentidadeAdmin) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    let pasta = evo.ev.pastas().lacos();
    match tokio::task::spawn_blocking(move || zylos_evolucao::retomada::listar(&pasta)).await {
        Ok(Ok(v)) => {
            let lacos: Vec<_> = v
                .iter()
                .map(|cp| {
                    json!({
                        "id": cp.id,
                        "rodada": cp.laco.rodada,
                        "sem_ganho": cp.laco.sem_ganho,
                        "recusados": cp.laco.recusados.len(),
                        "atualizado": cp.atualizado,
                    })
                })
                .collect();
            Json(json!({"lacos": lacos})).into_response()
        }
        Ok(Err(e)) => erro(e),
        Err(e) => erro(ErroEvolucao::Livro(e.to_string())),
    }
}

async fn descartar_laco(
    State(st): State<Estado>,
    _quem: IdentidadeAdmin,
    Caminho(id): Caminho<String>,
) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    // Recusa já na borda; `retomada` também saneia (só [A-Za-z0-9_-]).
    if id.is_empty()
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return (StatusCode::BAD_REQUEST, "id de laço inválido").into_response();
    }
    let pasta = evo.ev.pastas().lacos();
    let alvo = id.clone();
    match tokio::task::spawn_blocking(move || zylos_evolucao::retomada::encerrar(&pasta, &alvo))
        .await
    {
        Ok(Ok(())) => Json(json!({"descartado": id})).into_response(),
        Ok(Err(e)) => erro(e),
        Err(e) => erro(ErroEvolucao::Livro(e.to_string())),
    }
}

#[derive(Debug, Deserialize)]
struct ConsultaSaude {
    k: Option<u32>,
}

/// Mina agora (33.5). Precisa do estado das execuções, que o gateway põe numa extensão.
async fn minerar(
    State(st): State<Estado>,
    _quem: IdentidadeAdmin,
    execucoes: Option<axum::Extension<crate::execucoes_api::ExecucoesState>>,
) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    let Some(axum::Extension(ex)) = execucoes else {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({"error": "o minerador precisa das execuções do gateway"})),
        )
            .into_response();
    };
    match minerar_agora(&evo, &ex).await {
        Ok(m) => Json(json!({"mineracao": m})).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e}))).into_response(),
    }
}

/// Caça agora (trilha D). Precisa das execuções do gateway, para achar os bots.
async fn cacar_rota(
    State(st): State<Estado>,
    _quem: IdentidadeAdmin,
    execucoes: Option<axum::Extension<crate::execucoes_api::ExecucoesState>>,
) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    let Some(axum::Extension(ex)) = execucoes else {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({"error": "o caçador precisa das execuções do gateway"})),
        )
            .into_response();
    };
    let r = cacar_agora(&evo, &ex, zylos_evolucao::orcamento::hoje_local()).await;
    Json(json!({"relatorio": r, "linha": r.linha_de_resumo()})).into_response()
}

/// Relatório do caçador de um dia (padrão: hoje).
async fn relatorio_cacador(
    State(st): State<Estado>,
    _quem: IdentidadeAdmin,
    Query(q): Query<ConsultaResumo>,
) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    let dia = q.dia.unwrap_or_else(zylos_evolucao::orcamento::hoje_local);
    let linha = cacador::situacao_da_noite(evo.ev.pastas(), dia);
    let r = cacador::ler_relatorio(evo.ev.pastas(), dia);
    Json(json!({"relatorio": r, "linha": linha})).into_response()
}

/// O harness de agora nos casos minerados (replay hermético, sem gasto).
async fn saude(
    State(st): State<Estado>,
    _quem: IdentidadeAdmin,
    Query(q): Query<ConsultaSaude>,
) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    match minerador::saude(evo.ev.pastas(), q.k.unwrap_or(1).clamp(1, 5)).await {
        Ok(s) => Json(json!({"saude": s})).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e}))).into_response(),
    }
}

/// As rotas (estado próprio; vira `Router<()>` para o `.merge`).
pub fn router(st: Estado) -> Router {
    Router::new()
        .route("/evolucao/resumo", get(resumo))
        .route("/evolucao/historico", get(historico))
        .route("/evolucao/propostas", get(propostas))
        .route("/evolucao/propostas/:id/aprovar", post(aprovar))
        .route("/evolucao/propostas/:id/rejeitar", post(rejeitar))
        .route("/evolucao/desfazer", post(desfazer))
        .route("/evolucao/saude", get(saude))
        .route("/evolucao/minerar", post(minerar))
        .route("/evolucao/cacar", post(cacar_rota))
        .route("/evolucao/cacador", get(relatorio_cacador))
        .route("/evolucao/lacos", get(lacos))
        .route("/evolucao/lacos/:id/descartar", post(descartar_laco))
        .with_state(st)
}

/// O curador conta cada `skills.ler` (vista e uso) e `skills.copiar` (uso) que o agente chamou.
/// Chamada uma vez por execução, quando ela para (termina ou espera alguém).
pub fn contar_usos(evo: &EvolucaoGateway, e: &zylos_agente::tipos::Execucao) {
    let chamadas: Vec<(bool, String)> = e
        .mensagens
        .iter()
        .filter_map(|m| match m {
            zylos_pensar::conversa::Mensagem::Assistente { chamadas, .. } => Some(chamadas),
            _ => None,
        })
        .flatten()
        .filter(|c| c.nome == "skills.ler" || c.nome == "skills.copiar")
        .filter_map(|c| {
            let n = c.argumentos.get("nome").and_then(|n| n.as_str())?;
            Some((c.nome == "skills.ler", n.to_string()))
        })
        .collect();
    if chamadas.is_empty() {
        return;
    }
    let mut g = evo.contadores.lock().unwrap_or_else(|x| x.into_inner());
    for (leu, n) in &chamadas {
        // Ler a skill é vê-la e segui-la; copiar é usá-la noutro lugar.
        if *leu {
            g.vista(n, e.atualizada_em);
        }
        g.uso(n, e.atualizada_em);
    }
    if let Err(x) = g.salvar() {
        tracing::warn!(erro = %x, "contadores das skills não gravados");
    }
}

/// A conversa de uma execução terminada, para o revisor.
pub fn conversa_da(e: &zylos_agente::tipos::Execucao) -> Conversa {
    Conversa::das_mensagens(
        &e.id,
        &e.tenant,
        &e.bot,
        e.atualizada_em,
        &e.mensagens,
        e.estado == zylos_agente::tipos::EstadoExecucao::Concluida,
    )
}

#[cfg(test)]
mod testes_pendente {
    use super::*;

    #[test]
    fn caminho_pendente_fica_em_laco_pendente() {
        let p = caminho_pendente(Path::new("/estado"), "minha-skill");
        assert_eq!(p, PathBuf::from("/estado/laco-pendente/minha-skill.md"));
    }

    #[test]
    fn guardar_pendente_cria_pasta_e_sobrescreve() -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;
        guardar_pendente(dir.path(), "skill-x", "primeiro")?;
        guardar_pendente(dir.path(), "skill-x", "segundo")?;
        let lido = std::fs::read_to_string(caminho_pendente(dir.path(), "skill-x"))?;
        assert_eq!(lido, "segundo");
        Ok(())
    }
}

#[cfg(test)]
mod testes_cacador {
    use super::*;

    #[test]
    fn ordem_poe_nunca_cacados_primeiro_e_depois_os_mais_antigos() -> Result<(), String> {
        let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
        let pastas = zylos_evolucao::Pastas::na_casa(dir.path());
        let cfg = cacador::ConfigCacada::default();
        let dia = |d: u32| NaiveDate::from_ymd_opt(2026, 12, d).ok_or("dia");
        let mut r = cacador::RelatorioCacada::sem_cacada(dia(1)?, &cfg, "x");
        r.crates = vec!["crates/b".into(), "crates/c".into()];
        cacador::gravar_relatorio(&pastas, &r)?;
        let mut r = cacador::RelatorioCacada::sem_cacada(dia(3)?, &cfg, "x");
        r.crates = vec!["crates/c".into()];
        cacador::gravar_relatorio(&pastas, &r)?;
        let cand: Vec<String> = ["crates/c", "crates/b", "crates/a"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(
            ordem_da_cacada(&pastas, &cand),
            vec!["crates/a", "crates/b", "crates/c"]
        );
        Ok(())
    }
}
