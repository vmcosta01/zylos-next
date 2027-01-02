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
//! - Quando a pessoa corrige o bot numa conversa que leu skills, a falha é anotada em
//!   `estado/falhas/<skill>.jsonl` ([`anotar_falhas`], só na máquina, só o tenant local).
//! - Com o zylos ocioso, o laço de melhoria da F36 ([`laco_ocioso`], sub-teto US$ 0,05 por
//!   laço) roda sozinho: o orquestrador escolhe a skill que mais falhou (até 3 por dia, cada
//!   uma descansa 7 dias) e monta os casos das próprias correções. Um `estado/heldout/alvo.json`
//!   manual tem prioridade. `ZYLOS_EVOLUCAO_PROPONENTE` e `ZYLOS_EVOLUCAO_JUIZ` (opcionais)
//!   põem outros modelos para propor e julgar; `ZYLOS_EVOLUCAO_LACO=desligado` desliga.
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
    routing::{delete, get, post},
    Json, Router,
};
use chrono::{DateTime, NaiveDate, Utc};
use serde::Deserialize;
use serde_json::json;
use zylos_evidence_ledger::AppendRequest;
use zylos_evolucao::agregacao::{self, Curador, Fase};
use zylos_evolucao::cacador;
use zylos_evolucao::curador::Regras;
use zylos_evolucao::lote_plateau::{EstadoLote, TAU_PADRAO};
use zylos_evolucao::melhorias;
use zylos_evolucao::minerador::{self, Mineracao};
use zylos_evolucao::orcamento::Reserva;
use zylos_evolucao::pesquisador::{Buscador, Pesquisador, ResultadoBusca, Rodada};
use zylos_evolucao::regras_com_prova::Ocorrencia;
use zylos_evolucao::regras_vigor;
use zylos_evolucao::{
    Acao, Conversa, ErroEvolucao, EstadoProposta, LivroEmMemoria, LivroEvolucao, Motor, Nivel,
    Pastas, RegistroEvolucao, ResumoDiario, Revisor, TIPO_EVIDENCIA,
};
use zylos_prs::forja::Forja;

use crate::identidade::IdentidadeAdmin;
use crate::livro::LivroGateway;

/// A evolução do gateway: a fachada da zylos-evolucao, que guarda contadores, pauta e a
/// marca do curador.
pub type EvolucaoGateway = Motor;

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

/// Abre a evolução na casa dada, gravando no livro do gateway (ou só em memória).
pub fn abrir(
    casa: &Path,
    nivel: Nivel,
    livro: Option<Arc<LivroGateway>>,
) -> Result<EvolucaoGateway, ErroEvolucao> {
    let livro: Arc<dyn LivroEvolucao> = match livro {
        Some(l) => Arc::new(LivroDoGateway(l)),
        None => Arc::new(LivroEmMemoria::default()),
    };
    Motor::abrir(casa, nivel, livro)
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
    match abrir(&casa, nivel, livro) {
        Ok(e) => {
            tracing::info!(nivel = ?nivel, pasta = %casa.join("conhecimento").display(), "evolução ligada");
            zylos_evolucao::caderno::recarregar(e.evolucao());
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
    match evo.memoria_para_prompt(tenant) {
        Ok(t) => t,
        Err(e) => {
            tracing::warn!(erro = %e, "memória da evolução ilegível");
            None
        }
    }
}

/// 63.12: as regras com prova deste robô para o fim da mensagem de sistema, e as causas
/// servidas. Só o tenant da instalação: as falhas gravadas são só dele.
pub fn trecho_de_regras(
    evo: &EvolucaoGateway,
    tenant: &str,
    bot: &str,
) -> Option<(String, Vec<String>)> {
    if tenant != zylos_agente::TENANT_LOCAL {
        return None;
    }
    match regras_vigor::para_prompt(evo.evolucao(), tenant, bot, Utc::now()) {
        Ok(t) => t,
        Err(e) => {
            tracing::warn!(erro = %e, "regras com prova ilegíveis");
            None
        }
    }
}

/// 63.13: a execução recebeu estas regras.
pub fn anotar_regras_servidas(evo: &EvolucaoGateway, execucao: &str, causas: Vec<String>) {
    let estado = &evo.evolucao().pastas().estado;
    if let Err(e) = regras_vigor::anotar_servida(estado, execucao, causas, Utc::now()) {
        tracing::warn!(erro = %e, execucao, "regra servida não anotada");
    }
}

/// 63.12: as falhas com prova de uma execução terminada (só do tenant da instalação).
/// `pasta` é onde ela trabalhou; a leitura do disco sai da thread do tokio.
pub async fn licoes_da(
    e: &zylos_agente::tipos::Execucao,
    pasta: Option<PathBuf>,
) -> Vec<Ocorrencia> {
    if e.tenant != zylos_agente::TENANT_LOCAL {
        return Vec::new();
    }
    let e = e.clone();
    tokio::task::spawn_blocking(move || zylos_evolucao::licoes::extrair(&e, pasta.as_deref()))
        .await
        .unwrap_or_default()
}

/// Grava as falhas e promove a regra a que se repetiu, sem segurar quem chamou. Com modelo e
/// orçamento, pergunta antes o porquê (sem porquê, a falha é gravada mas não vira regra).
pub fn registrar_licoes(
    evo: Arc<EvolucaoGateway>,
    cerebro: Option<Arc<dyn zylos_agente::Cerebro>>,
    precos: Arc<crate::precos::Precos>,
    mut licoes: Vec<Ocorrencia>,
    e: &zylos_agente::tipos::Execucao,
) {
    if licoes.is_empty() {
        return;
    }
    let Ok(h) = tokio::runtime::Handle::try_current() else {
        return;
    };
    let conversa = conversa_da(e);
    h.spawn(async move {
        if let Some(cerebro) = cerebro {
            let revisor = revisor_com(cerebro, &precos);
            let contexto = conversa
                .falas
                .iter()
                .map(|f| format!("[{}] {}", f.papel, f.texto))
                .collect::<Vec<_>>()
                .join("\n");
            regras_vigor::explicar(&revisor, evo.evolucao(), &mut licoes, &contexto).await;
        }
        if let Err(x) =
            regras_vigor::registrar(evo.evolucao(), &conversa.tenant, licoes, Utc::now()).await
        {
            tracing::warn!(erro = %x, execucao = %conversa.execucao_id, "falhas não gravadas");
        }
    });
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
    // A revisão chama o git e espera por ele. Nas threads que atendem os pedidos, 50 conversas
    // terminando juntas paravam o gateway inteiro (101.1): vai para fora delas, uma por vez.
    // A thread é avulsa, e não do `spawn_blocking`, porque por aquela o gateway esperaria ao
    // fechar.
    static VEZ: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    h.clone().spawn(async move {
        let _vez = VEZ.lock().await;
        let revisao = async move {
            let revisor = revisor_com(cerebro, &precos);
            match evo.revisar(&revisor, &conversa).await {
                Ok(rel) => {
                    if rel.esgotou_agora {
                        tracing::warn!(
                            teto = evo.evolucao().orcamento().teto_usd(),
                            "evolução bateu o teto do dia e parou até amanhã"
                        );
                    }
                    tracing::debug!(execucao = %conversa.execucao_id, sinais = ?rel.sinais, memorias = rel.memorias.len(), "revisão feita");
                }
                Err(e) => {
                    tracing::warn!(erro = %e, execucao = %conversa.execucao_id, "revisão falhou")
                }
            }
        };
        let (fim, acabou) = tokio::sync::oneshot::channel();
        let thread = std::thread::Builder::new().name("evolucao".into());
        if let Err(e) = thread.spawn(move || {
 h.block_on(revisao);
 fim.send(())
 }) {
            tracing::warn!(erro = %e, "a revisão não começou");
        } else if acabou.await.is_err() {
            tracing::warn!("a revisão parou no meio");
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
            dono: None,
            armazem: None,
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
        Ok(zylos_ferramentas::web::resultados_da_busca(&saida)
            .into_iter()
            .map(|r| ResultadoBusca {
                titulo: r.title,
                url: r.url,
                trecho: r.snippet,
            })
            .collect())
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
    let juiz = juiz_dos_vetos(evo, st).await;
    if let Some(rel) = evo
        .curar_se_preciso(agora, ultima, &regras, juiz.as_ref())
        .await
    {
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
    ensaiar_falha(evo, st, agora).await;
    manter_wiki(evo, st, agora).await;
    let rodada = evo
        .pesquisar_proximo(agora, |item| async move {
            let bot = std::env::var("ZYLOS_EVOLUCAO_BOT")
                .ok()
                .filter(|b| !b.trim().is_empty())
                .or_else(|| item.origem.split_once('#').map(|(b, _)| b.to_string()))?;
            let cerebro =
                match crate::execucoes_api::cerebro_do_bot(st, zylos_agente::TENANT_LOCAL, &bot)
                    .await
                {
                    Ok(c) => c,
                    Err(e) => {
                        tracing::debug!(erro = %e, bot, "pesquisador sem modelo");
                        return None;
                    }
                };
            let precos = st.precos.clone();
            Some(Pesquisador {
                cerebro,
                tarifa: Arc::new(move |pr, m, e, s| precos.custo_usd(pr, m, e, s)),
                buscador: Arc::new(BuscaDoGateway(st.clone())),
            })
        })
        .await?;
    match rodada {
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

/// O sub-teto do laço com ensaio (115.3): cada ensaio são várias chamadas ao modelo. Cabe no
/// orçamento do dia ([`zylos_evolucao::orcamento::TETO_PADRAO_USD`]), que continua valendo.
pub const SUB_TETO_ENSAIO_USD: f64 = 0.20;

/// Quantos ensaios no máximo entram numa noite.
const MAX_ENSAIOS: usize = 5;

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
    let arquivo = caminho_pendente(&evo.evolucao().pastas().estado, &alvo.skill);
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
    match evo.evolucao().propor(acao, m).await {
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

/// O que um laço de melhoria precisa para rodar, venha do `alvo.json` manual ou do orquestrador.
struct Preparo {
    alvo: zylos_evolucao::proponente::Alvo,
    casos: Vec<zylos_evolucao::proponente::CasoHeldout>,
    /// Bot cujo modelo roda a prova.
    bot: String,
    /// Texto atual da skill.
    atual: String,
    /// Marca de 24 h do modo manual, gravada quando os modelos estão prontos.
    marca: Option<PathBuf>,
}

/// De onde vem a skill `nome`: `Some(true)` = escrita pela evolução (no conhecimento),
/// `Some(false)` = embutida no zylos ou numa pasta de `ZYLOS_SKILLS_DIR` (melhoria vira
/// proposta), `None` = instalada pela pessoa em `~/.zylos/skills`, sem `SKILL.md` ou não achada.
/// Junto, o texto atual dela.
fn skill_e_texto(pastas: &Pastas, nome: &str) -> Option<(bool, String)> {
    let raizes = zylos_ferramentas::skills::raizes_do_ambiente(&|k| std::env::var(k).ok());
    let skill = zylos_ferramentas::skills::descobrir(&raizes, None)
        .into_iter()
        .find(|s| s.nome == nome)?;
    if skill.arquivo.file_name().and_then(|n| n.to_str()) != Some("SKILL.md") {
        return None;
    }
    let do_conhecimento = pastas.conhecimento.join("skills");
    let propria = if skill.pasta.starts_with(&do_conhecimento) {
        true
    } else if pastas
        .conhecimento
        .parent()
        .is_some_and(|casa| skill.pasta.starts_with(casa.join("skills")))
    {
        return None;
    } else {
        false
    };
    let texto = std::fs::read_to_string(&skill.arquivo).ok()?;
    Some((propria, texto))
}

/// Regrava as melhorias automáticas que não puderam ser gravadas antes (custo zero).
async fn aplicar_pendentes_auto(evo: &Arc<EvolucaoGateway>, exceto: Option<&str>) {
    let pasta = evo.evolucao().pastas().estado.join("laco-pendente");
    let Ok(it) = std::fs::read_dir(&pasta) else {
        return;
    };
    for arquivo in it.flatten().map(|e| e.path()) {
        let Some(skill) = arquivo
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|s| zylos_evolucao::proponente::nome_de_skill_valido(s))
            .filter(|s| Some(*s) != exceto)
        else {
            continue;
        };
        if let Some((propria, _)) = skill_e_texto(evo.evolucao().pastas(), skill) {
            let alvo = zylos_evolucao::casos_auto::alvo_auto(skill, propria, Vec::new());
            aplicar_pendente(evo, &alvo).await;
        }
    }
}

/// O preparo do `alvo.json` manual (uma vez por dia). `Err(())` = há alvo manual, mas não
/// é hora ou falta algo: o orquestrador também não roda.
async fn preparo_manual(
    evo: &Arc<EvolucaoGateway>,
    alvo: zylos_evolucao::proponente::Alvo,
    agora: DateTime<Utc>,
) -> Result<Preparo, ()> {
    if caminho_pendente(&evo.evolucao().pastas().estado, &alvo.skill).exists() {
        aplicar_pendente(evo, &alvo).await;
        return Err(());
    }
    let marca = evo.evolucao().pastas().estado.join("laco-ultimo.txt");
    let ultimo = std::fs::read_to_string(&marca)
        .ok()
        .and_then(|s| DateTime::parse_from_rfc3339(s.trim()).ok())
        .map(|d| d.with_timezone(&Utc));
    if ultimo.is_some_and(|u| agora - u < INTERVALO_LACO) {
        return Err(());
    }
    let casos = zylos_evolucao::proponente::ler_casos(&evo.evolucao().pastas().heldout())
        .map_err(|e| tracing::warn!(erro = %e, "casos.json não abriu; laço não roda"))?;
    let casos = casos_da_noite(casos);
    if casos.is_empty() {
        return Err(());
    }
    let caminho = format!("skills/{}/SKILL.md", alvo.skill);
    let atual = evo
        .evolucao()
        .conhecimento()
        .ler(&caminho)
        .ok()
        .flatten()
        .ok_or(())?;
    let bot = std::env::var("ZYLOS_EVOLUCAO_BOT")
        .ok()
        .filter(|b| !b.trim().is_empty())
        .ok_or(())?;
    Ok(Preparo {
        alvo,
        casos,
        bot,
        atual,
        marca: Some(marca),
    })
}

/// Os casos que servem de prova (115.1), com no máximo [`MAX_ENSAIOS`] ensaios. O que fica de
/// fora vai para o log com o motivo; `zylos evolucao provar` mostra o mesmo à pessoa.
fn casos_da_noite(
    casos: Vec<zylos_evolucao::proponente::CasoHeldout>,
) -> Vec<zylos_evolucao::proponente::CasoHeldout> {
    let (mut servem, recusados) = zylos_evolucao::proponente::separar_casos(casos);
    for (id, motivos) in recusados {
        tracing::warn!(caso = %id, motivos = %motivos.join("; "), "caso não serve de prova");
    }
    let mut ensaios = 0;
    servem.retain(|c| {
        ensaios += usize::from(c.ensaio.is_some());
        let cabe = c.ensaio.is_none() || ensaios <= MAX_ENSAIOS;
        if !cabe {
            tracing::warn!(caso = %c.id, "ensaio fica de fora: passou de {MAX_ENSAIOS} na noite");
        }
        cabe
    });
    servem
}

/// O preparo que o orquestrador escolheu sozinho, das falhas anotadas de todos os bots.
fn preparo_auto(evo: &Arc<EvolucaoGateway>, agora: DateTime<Utc>) -> Option<Preparo> {
    use zylos_evolucao::falhas::RegistroFalhas;
    use zylos_evolucao::orquestrador::{escolher, EstadoOrquestrador};

    let pastas = evo.evolucao().pastas();
    let reg = RegistroFalhas::abrir(pastas.falhas());
    let mut estado = EstadoOrquestrador::abrir(pastas.estado.join("orquestrador.json"));
    let tipo = |nome: &str| skill_e_texto(pastas, nome).map(|(p, _)| p);
    let ensaios = |nome: &str| {
        zylos_evolucao::ensaios_da_falha::aprovados(evo.evolucao().conhecimento(), nome)
    };
    let escolha = match escolher(&reg, &estado, agora, &tipo, &ensaios) {
        Ok(e) => e?,
        Err(e) => {
            tracing::warn!(erro = %e, "orquestrador não conseguiu escolher");
            return None;
        }
    };
    let (_, atual) = skill_e_texto(pastas, &escolha.skill)?;
    // 36.8: o modo automático vem do mapa por domínio; o manual manda no próprio modo.
    let mut alvo = escolha.alvo;
    alvo.modo = zylos_evolucao::modos::modo_por_dominio(&ler_modos(pastas), &escolha.skill);
    // Marca antes de rodar: deu certo ou não, a skill descansa uma semana.
    if let Err(e) = estado.marcar(&escolha.skill, agora) {
        tracing::warn!(erro = %e, "estado do orquestrador não gravado; laço não roda");
        return None;
    }
    tracing::info!(
        skill = %escolha.skill,
        bot = %escolha.bot,
        casos = escolha.casos.len(),
        falhas = escolha.falhas,
        "orquestrador escolheu a skill a melhorar"
    );
    Some(Preparo {
        alvo,
        casos: casos_da_noite(escolha.casos),
        bot: escolha.bot,
        atual,
        marca: None,
    })
}

/// O que se reserva por noite para escrever e medir ensaios novos.
const TETO_ENSAIOS_NOVOS_USD: f64 = 0.15;

/// Com tantos ensaios à espera da pessoa, não escreve mais.
const MAX_ENSAIOS_ESPERANDO: usize = 6;

/// 115.4: uma vez por dia, transforma a falha mais nova de uma skill com poucas falhas em até
/// três ensaios, que esperam a aprovação da pessoa. Quem escreve é `ZYLOS_EVOLUCAO_PROPONENTE`,
/// ou o próprio bot; quem é medido é o bot que errou. `ZYLOS_EVOLUCAO_LACO=desligado` desliga.
async fn ensaiar_falha(
    evo: &Arc<EvolucaoGateway>,
    st: &crate::execucoes_api::ExecucoesState,
    agora: DateTime<Utc>,
) {
    use zylos_evolucao::ensaios_da_falha::MAX_VARIACOES;
    use zylos_evolucao::ensaios_da_falha::{gerar, mudanca, tokens_no_pior_caso, Andamento};

    if std::env::var("ZYLOS_EVOLUCAO_LACO").is_ok_and(|v| v.trim() == "desligado") {
        return;
    }
    let pastas = evo.evolucao().pastas();
    let caminho = pastas.estado.join("ensaios-das-falhas.json");
    let reg = zylos_evolucao::falhas::RegistroFalhas::abrir(pastas.falhas());
    let achada = Andamento::abrir(&caminho).and_then(|a| {
        let f = a.proxima(&reg, agora, &|s| skill_e_texto(pastas, s).is_some())?;
        Ok((a, f))
    });
    let (mut andamento, (skill, falha)) = match achada {
        Ok((a, Some(f))) => (a, f),
        Ok((_, None)) => return,
        Err(e) => {
            tracing::warn!(erro = %e, "as falhas não abriram; nenhum ensaio novo");
            return;
        }
    };
    let esperando = evo.evolucao().propostas().map(|ps| {
        ps.iter()
            .filter(|p| p.acao == Acao::Ensaio && p.estado == EstadoProposta::Pendente)
            .count()
    });
    if !esperando.is_ok_and(|n| n < MAX_ENSAIOS_ESPERANDO) {
        return;
    }
    let Some((_, texto)) = skill_e_texto(pastas, &skill) else {
        return;
    };
    let Some(bot) = cerebro_local(st, &falha.bot, "ensaio").await else {
        return;
    };
    let escritor = match env_bot("ZYLOS_EVOLUCAO_PROPONENTE") {
        Some(b) => match cerebro_local(st, &b, "escritor de ensaios").await {
            Some(c) => c,
            None => return,
        },
        None => bot.clone(),
    };
    let preco = preco_por_milhao(st, &bot).max(preco_por_milhao(st, &escritor));
    // Reserva que não cabe para a evolução pelo resto do dia: confere antes de pedir.
    let livre = evo
        .evolucao()
        .orcamento()
        .situacao(zylos_evolucao::orcamento::hoje_local())
        .map_or(0.0, |s| s.restante_usd.min(TETO_ENSAIOS_NOVOS_USD));
    let custo = |n: usize| custo_tokens(tokens_no_pior_caso(n), preco);
    let Some(quantos) = (1..=MAX_VARIACOES).rev().find(|n| custo(*n) <= livre) else {
        tracing::info!(skill = %skill, "ensaio novo não cabe no orçamento de hoje");
        return;
    };
    let Some(reserva) = reservar(evo, custo(quantos), "ensaios de uma falha") else {
        return;
    };
    if let Err(e) = andamento.marcar(&caminho, &skill, &falha, agora) {
        tracing::warn!(erro = %e, "a falha não foi marcada; nenhum ensaio novo");
        cancelar(evo, reserva);
        return;
    }
    let segredos = crate::segredos_operador::do_processo(&zylos_pensar::Config::do_ambiente());
    let gerados = match gerar(
        escritor.as_ref(),
        bot,
        (&skill, &texto),
        &falha,
        segredos,
        quantos,
    )
    .await
    {
        Ok(g) => g,
        Err(e) => {
            tracing::warn!(erro = %e, skill = %skill, "a falha não virou ensaio");
            confirmar(evo, reserva, None, preco);
            return;
        }
    };
    confirmar(evo, reserva, Some(gerados.tokens), preco);
    for motivo in &gerados.descartados {
        tracing::info!(skill = %skill, %motivo, "ensaio descartado");
    }
    for caso in &gerados.casos {
        let m = match mudanca(&skill, caso) {
            Ok(m) => m,
            Err(e) => {
                tracing::warn!(erro = %e, "o ensaio não virou proposta");
                continue;
            }
        };
        if let Err(e) = evo.evolucao().propor(Acao::Ensaio, m).await {
            tracing::warn!(erro = %e, "o ensaio não virou proposta");
        }
    }
}

/// Dólares por milhão de tokens do modelo, meio a meio entre ler e escrever. Sem preço (local,
/// assinatura) conta como barato, e o teto ainda limita.
fn preco_por_milhao(
    st: &crate::execucoes_api::ExecucoesState,
    c: &Arc<dyn zylos_agente::Cerebro>,
) -> f64 {
    let custo = |e, s| st.precos.custo_usd(c.provedor(), c.modelo(), e, s);
    match (custo(1_000_000, 0), custo(0, 1_000_000)) {
        (Some(e), Some(s)) => (e + s) / 2.0,
        _ => 1.0,
    }
}

/// Mapa de modos por domínio (36.8): `evolucao/estado/modos.json`, `{"dominio":"sequencial"}`.
/// Ausente = vazio; mal feito = aviso e vazio.
fn ler_modos(
    pastas: &zylos_evolucao::evolucao::Pastas,
) -> std::collections::BTreeMap<String, zylos_evolucao::modos::ModoLaco> {
    let caminho = pastas.estado.join("modos.json");
    let texto = match std::fs::read_to_string(&caminho) {
        Ok(texto) => texto,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return std::collections::BTreeMap::new();
        }
        Err(e) => {
            tracing::warn!(erro = %e, caminho = %caminho.display(), "modos.json ilegível; usando vazio");
            return std::collections::BTreeMap::new();
        }
    };
    match serde_json::from_str(&texto) {
        Ok(mapa) => mapa,
        Err(e) => {
            tracing::warn!(erro = %e, caminho = %caminho.display(), "modos.json mal feito; usando vazio");
            std::collections::BTreeMap::new()
        }
    }
}

/// Interruptor da agregação de exemplos: `ZYLOS_EVOLUCAO_AGREGAR=1`.
fn agregar_ligado() -> bool {
    std::env::var("ZYLOS_EVOLUCAO_AGREGAR").is_ok_and(|v| v.trim() == "1")
}

/// Semente da agregação: hash do id da skill mais o dia, para o embaralhamento ser
/// o mesmo dentro do dia e mudar de um dia para o outro.
fn semente_agregacao(skill: &str, agora: DateTime<Utc>) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in skill.bytes().chain(agora.date_naive().to_string().bytes()) {
        h ^= b as u64;
        h = h.wrapping_mul(0x1000_0000_01b3);
    }
    h
}

/// O curador da agregação: o cérebro do proponente, com o prompt de cada fase.
struct CuradorCerebro {
    cerebro: Arc<dyn zylos_agente::Cerebro>,
    /// Tokens somados das chamadas feitas.
    tokens: std::sync::atomic::AtomicU64,
}

#[async_trait]
impl Curador for CuradorCerebro {
    async fn agregar(&self, fase: Fase, itens: &[String]) -> Result<String, String> {
        let instrucao = match fase {
            Fase::Lote => "Junte as reflexões abaixo num texto só, sem perder nenhuma informação.",
            Fase::Juncao => "Junte os resumos abaixo num texto só, sem perder nenhuma informação.",
            Fase::Resgate => {
                "O primeiro texto perdeu as reflexões que vêm depois dele. Reescreva-o com elas."
            }
        };
        let r = self
            .cerebro
            .pensar(
                instrucao,
                &[zylos_pensar::conversa::Mensagem::usuario(format!(
                    "- {}",
                    itens.join("\n- ")
                ))],
                &[],
            )
            .await
            .map_err(|e| zylos_pensar::erro_do_provedor(e).to_string())?;
        if let Some(u) = r.uso {
            self.tokens.fetch_add(
                u.entrada_total() + u.saida,
                std::sync::atomic::Ordering::Relaxed,
            );
        }
        Ok(r.texto())
    }
}

/// Com o interruptor ligado e mais de 3 exemplos, troca `alvo.exemplos` pelo resultado
/// da agregação em scan, com o cérebro do proponente. Falha na agregação: segue com
/// os exemplos originais e um aviso no log.
async fn agregar_exemplos(
    evo: &Arc<EvolucaoGateway>,
    alvo: &zylos_evolucao::proponente::Alvo,
    cerebro: &Arc<dyn zylos_agente::Cerebro>,
    usd_por_milhao: f64,
) -> zylos_evolucao::proponente::Alvo {
    if !agregar_ligado() || alvo.exemplos.len() <= 3 {
        return alvo.clone();
    }
    // Cada fase relê os textos: a conta por cima é três leituras e duas escritas do total.
    let total: usize = alvo.exemplos.iter().map(|t| t.chars().count()).sum();
    let estimativa = custo_tokens(tokens_de(total) * 5, usd_por_milhao);
    let Some(reserva) = reservar(evo, estimativa, "agregação dos exemplos") else {
        return alvo.clone();
    };
    let pastas = evo.evolucao().pastas();
    let caminho = pastas.estado.join("lote_plateau.json");
    let mut estado = match EstadoLote::carregar(&caminho) {
        Ok(e) => e,
        Err(e) => {
            tracing::warn!(erro = %e, "estado do lote não carregou; usa raiz de n");
            EstadoLote::default()
        }
    };
    let fatias = estado.escolher(&[2, 4, 8, 16, 32]).map(|b| b as usize);
    let inicio = std::time::Instant::now();
    let curador = CuradorCerebro {
        cerebro: cerebro.clone(),
        tokens: Default::default(),
    };
    let resultado = agregacao::agregar(
        &curador,
        &alvo.exemplos,
        fatias,
        semente_agregacao(&alvo.skill, Utc::now()),
    )
    .await;
    let tokens = curador.tokens.into_inner();
    if tokens == 0 && resultado.is_err() {
        cancelar(evo, reserva);
    } else {
        // Sem a conta do provedor, vale a estimativa.
        let tokens = Some(tokens).filter(|t| *t > 0);
        confirmar(evo, reserva, tokens, usd_por_milhao);
    }
    let segundos = inicio.elapsed().as_secs_f64();
    let fatias_usadas = resultado.as_ref().map(|r| r.fatias).unwrap_or(0);
    if fatias_usadas > 0 {
        estado.medir(fatias_usadas as u32, segundos, TAU_PADRAO);
        if let Err(e) = estado.salvar(&caminho) {
            tracing::warn!(erro = %e, "estado do lote não gravou");
        }
    }
    match resultado {
        Ok(r) => {
            let mut novo = alvo.clone();
            novo.exemplos = vec![r.texto];
            novo
        }
        Err(e) => {
            tracing::warn!(erro = %e, skill = %alvo.skill, "agregação falhou; segue com os exemplos originais");
            alvo.clone()
        }
    }
}

/// O modelo de um bot local, ou `None` (com o motivo no log).
async fn cerebro_local(
    st: &crate::execucoes_api::ExecucoesState,
    bot: &str,
    papel: &str,
) -> Option<Arc<dyn zylos_agente::Cerebro>> {
    crate::execucoes_api::cerebro_do_bot(st, zylos_agente::TENANT_LOCAL, bot)
        .await
        .map_err(|e| tracing::debug!(erro = %e, bot, papel, "laço sem modelo"))
        .ok()
}

/// O modelo que diz se uma mudança repete uma ideia já recusada (38.7), quando quem propõe não
/// tem modelo próprio: `ZYLOS_EVOLUCAO_JUIZ`, `ZYLOS_EVOLUCAO_BOT` ou o robô da última conversa.
/// `None` sem ideia recusada (nada a comparar) ou sem modelo (vale a comparação por palavras).
async fn juiz_dos_vetos(
    evo: &EvolucaoGateway,
    st: &crate::execucoes_api::ExecucoesState,
) -> Option<Revisor> {
    if !evo.evolucao().tem_recusadas() {
        return None;
    }
    let bot = env_bot("ZYLOS_EVOLUCAO_JUIZ")
        .or_else(|| env_bot("ZYLOS_EVOLUCAO_BOT"))
        .or_else(|| {
            crate::execucoes_api::terminadas_recentes(st, usize::MAX)
                .into_iter()
                .find(|e| e.tenant == zylos_agente::TENANT_LOCAL)
                .map(|e| e.bot)
        })?;
    let cerebro = cerebro_local(st, &bot, "juiz dos vetos").await?;
    Some(revisor_com(cerebro, &st.precos))
}

/// Um modelo com a tabela de preços do gateway.
fn revisor_com(
    cerebro: Arc<dyn zylos_agente::Cerebro>,
    precos: &Arc<crate::precos::Precos>,
) -> Revisor {
    let precos = precos.clone();
    Revisor {
        cerebro,
        tarifa: Arc::new(move |p, m, e, s| precos.custo_usd(p, m, e, s)),
    }
}

fn env_bot(nome: &str) -> Option<String> {
    std::env::var(nome).ok().filter(|b| !b.trim().is_empty())
}

/// Cache de pedidos do laço, aberto uma vez. `None` se não abriu (segue sem cache).
fn cache_pedidos() -> Option<Arc<zylos_agente::CachePedidos>> {
    static CACHE: std::sync::OnceLock<Option<Arc<zylos_agente::CachePedidos>>> =
        std::sync::OnceLock::new();
    CACHE
        .get_or_init(|| {
            match zylos_agente::CachePedidos::abrir(
                &crate::dados::caminho("cache_pedidos.db").to_string_lossy(),
            ) {
                Ok(cache) => {
                    let podados = cache.podar(30);
                    if podados > 0 {
                        tracing::debug!(podados, "cache de pedidos: podado ao abrir");
                    }
                    Some(Arc::new(cache))
                }
                Err(e) => {
                    tracing::warn!(erro = %e, "cache de pedidos não abriu; laço segue sem cache");
                    None
                }
            }
        })
        .clone()
}

/// F36: com o zylos ocioso, roda um laço de melhoria de skill. Com `estado/heldout/alvo.json`
/// (manual), ataca aquela skill contra `casos.json`, no máximo uma vez por dia. Sem ele, o
/// orquestrador escolhe sozinho, entre todas as skills que os bots leram e em que a pessoa os
/// corrigiu, a que mais falhou (até 3 por dia, cada uma descansa 7 dias), e monta os casos das
/// próprias correções. Ligado por padrão; `ZYLOS_EVOLUCAO_LACO=desligado` desliga.
///
/// A prova roda com o modelo do bot (o que mais falhou, no automático; `ZYLOS_EVOLUCAO_BOT` no
/// manual). `ZYLOS_EVOLUCAO_PROPONENTE` (opcional) escreve as variações com outro modelo e
/// `ZYLOS_EVOLUCAO_JUIZ` (opcional) julga as correções com outro modelo. A skill melhorada vai
/// para o conhecimento por `propor`: sozinha se é da evolução, senão vira proposta para a pessoa
/// aprovar.
pub async fn laco_ocioso(
    evo: &Arc<EvolucaoGateway>,
    st: &crate::execucoes_api::ExecucoesState,
    agora: DateTime<Utc>,
) -> Option<zylos_evolucao::laco::RelatorioFinal> {
    use zylos_evolucao::laco::{rodar_laco, ConfigLaco};
    use zylos_evolucao::proponente::{ler_alvo, AvaliadorModelo, ProponenteModelo};

    if std::env::var("ZYLOS_EVOLUCAO_LACO").is_ok_and(|v| v.trim() == "desligado") {
        return None;
    }
    let manual = ler_alvo(&evo.evolucao().pastas().heldout()).ok().flatten();
    // Regravar o que ficou pendente não custa modelo: roda nos dois modos (o pendente do alvo
    // manual é tratado em `preparo_manual`).
    aplicar_pendentes_auto(evo, manual.as_ref().map(|a| a.skill.as_str())).await;
    let preparo = match manual {
        Some(alvo) => preparo_manual(evo, alvo, agora).await.ok()?,
        None => preparo_auto(evo, agora)?,
    };
    let Preparo {
        alvo,
        casos,
        bot,
        atual,
        marca,
    } = preparo;
    let caminho = format!("skills/{}/SKILL.md", alvo.skill);
    // Sem o bot que falhou (apagado, sem modelo), a prova não mediria o mesmo modelo: pula.
    let juiz = cerebro_local(st, &bot, "prova").await?;
    let proponente = match env_bot("ZYLOS_EVOLUCAO_PROPONENTE") {
        Some(b) => cerebro_local(st, &b, "proponente").await?,
        None => juiz.clone(),
    };
    let juiz_rubrica = match env_bot("ZYLOS_EVOLUCAO_JUIZ") {
        Some(b) => Some(cerebro_local(st, &b, "juiz").await?),
        None => None,
    }
    .map(|cerebro| {
        if std::env::var("ZYLOS_CACHE_PEDIDOS").is_ok_and(|v| v.trim() == "0") {
            return cerebro;
        }
        let Some(cache) = cache_pedidos() else {
            return cerebro;
        };
        Arc::new(zylos_agente::CerebroComCache::novo(
            cerebro,
            cache,
            "juiz-rubrica",
        )) as Arc<dyn zylos_agente::Cerebro>
    });
    let juiz_da_nota = juiz_rubrica.clone();
    // Manual: marca só com os modelos prontos (bot sem modelo tenta de novo na próxima volta)
    // e antes de rodar (um laço que cai não tenta de novo a cada 10 minutos).
    if let Some(m) = marca {
        if let Err(e) = std::fs::write(&m, agora.to_rfc3339()) {
            tracing::warn!(erro = %e, "evolução: marca da volta não gravou (pode repetir)");
        }
    }

    let texto = Arc::new(Mutex::new(atual.clone()));
    let suporte = casos.iter().filter(|c| c.grupo == alvo.falha_alvo).count();
    // Preço do mais caro dos modelos usados, para o sub-teto não ser estourado.
    let preco = |c: &Arc<dyn zylos_agente::Cerebro>| preco_por_milhao(st, c);
    let usd_por_milhao = juiz_rubrica
        .iter()
        .map(&preco)
        .fold(preco(&juiz).max(preco(&proponente)), f64::max);
    let regras = zylos_evolucao::portao::Regras::default();
    let ensaios = casos.iter().filter(|c| c.ensaio.is_some()).count() as u64;
    let cfg = ConfigLaco {
        id: format!("skill-{}", alvo.skill),
        dominio: alvo.skill.clone(),
        modo: alvo.modo,
        sub_teto_usd: if ensaios > 0 {
            SUB_TETO_ENSAIO_USD
        } else {
            SUB_TETO_LACO_USD
        },
        usd_por_milhao,
        suporte_do_alvo: suporte,
        regras: zylos_evolucao::portao::Regras {
            rodadas_total: 6,
            teto_tokens: regras.teto_tokens
                + ensaios * u64::from(regras.k) * zylos_evolucao::proponente::LIMITES_ENSAIO.tokens,
            anti_sorte: zylos_evolucao::anti_sorte::RegrasAntiSorte::do_ambiente(),
            exigir_ganho_sobre_vazio: zylos_evolucao::portao::Regras::vazio_do_ambiente(),
            ..regras
        },
    };
    let alvo = agregar_exemplos(evo, &alvo, &proponente, usd_por_milhao).await;
    let prop = ProponenteModelo {
        cerebro: proponente,
        alvo: alvo.clone(),
        texto_atual: texto.clone(),
        por_rodada: 3,
    };
    let mut av = AvaliadorModelo::novo(juiz, casos.clone(), texto.clone());
    if let Some(j) = juiz_rubrica {
        av = av.com_juiz(j);
    }
    let aval: Vec<_> = casos.iter().map(|c| c.para_aval()).collect();
    let adotado = texto.clone();
    let mut adotar = move |c: &zylos_evolucao::portao::Candidato| {
        *adotado.lock().unwrap_or_else(|e| e.into_inner()) = c.texto.clone();
    };
    let hoje = zylos_evolucao::orcamento::hoje_local();
    let rel = match rodar_laco(evo.evolucao(), &cfg, &prop, &av, &aval, hoje, &mut adotar).await {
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
        let juiz = juiz_dos_vetos(evo, st).await;
        if let Err(e) = evo.evolucao().propor_julgando(acao, m, juiz.as_ref()).await {
            tracing::warn!(erro = %e, "laço não conseguiu gravar a skill; fica pendente");
            // Guarda o texto para regravar na próxima volta sem gastar com modelo de novo.
            if let Err(e) = guardar_pendente(&evo.evolucao().pastas().estado, &alvo.skill, &novo) {
                tracing::error!(erro = %e, "nem a melhoria pendente pôde ser guardada");
            }
        }
        if let Some(cerebro) = juiz_da_nota {
            notar_mudanca(
                evo,
                cerebro,
                usd_por_milhao,
                (&alvo.skill, &novo),
                &casos,
                agora,
            )
            .await;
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
    let estado = evo.evolucao().pastas().estado.clone();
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
    let r = tokio::task::spawn_blocking(move || {
        ResumoDiario::montar(e.evolucao(), dia, &chrono::Local)
    })
    .await
    .ok()?
    .map_err(|x| tracing::warn!(erro = %x, "resumo diário falhou"))
    .ok()?;
    let mut md = r.para_markdown();
    let mut avisar_mesmo_assim = false;
    if raiz_do_cacador().is_some() {
        let linha = cacador::situacao_da_noite(evo.evolucao().pastas(), dia);
        avisar_mesmo_assim = linha.starts_with("FALHA")
            || cacador::ler_relatorio(evo.evolucao().pastas(), dia)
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

/// Tokens de um texto, pela regra de quatro caracteres por token.
fn tokens_de(caracteres: usize) -> u64 {
    (caracteres / 4) as u64
}

/// Custo em dólares de `tokens`, pelo preço por milhão.
fn custo_tokens(tokens: u64, usd_por_milhao: f64) -> f64 {
    tokens as f64 / 1_000_000.0 * usd_por_milhao
}

/// 71.30: reserva no teto do dia uma chamada feita fora do laço. `None`: não cabe hoje, ou a
/// cota do provedor está no limite, e a chamada não deve sair.
fn reservar(evo: &EvolucaoGateway, estimativa_usd: f64, para: &str) -> Option<Reserva> {
    let evolucao = evo.evolucao();
    evolucao
        .orcamento()
        .reservar_com_freio(
            estimativa_usd,
            zylos_evolucao::orcamento::hoje_local(),
            &evolucao.freio_cota(),
        )
        .map_err(|e| tracing::warn!(erro = %e, para, "a chamada não coube no orçamento do dia"))
        .ok()
}

/// Troca a reserva pelo gasto real; `None` (o provedor não informou) cobra a estimativa.
fn confirmar(evo: &EvolucaoGateway, r: Reserva, tokens: Option<u64>, usd_por_milhao: f64) {
    let custo = tokens.map_or(r.valor_usd, |t| custo_tokens(t, usd_por_milhao));
    let hoje = zylos_evolucao::orcamento::hoje_local();
    if let Err(e) = evo.evolucao().orcamento().confirmar(r, custo, hoje) {
        tracing::warn!(erro = %e, "o gasto não entrou no orçamento do dia");
    }
}

fn cancelar(evo: &EvolucaoGateway, r: Reserva) {
    let hoje = zylos_evolucao::orcamento::hoje_local();
    if let Err(e) = evo.evolucao().orcamento().cancelar(r, hoje) {
        tracing::warn!(erro = %e, "a reserva não voltou para o orçamento do dia");
    }
}

/// F71.25: dá nota ao texto novo da skill e guarda para o resumo do dia. Sem nota, só avisa.
async fn notar_mudanca(
    evo: &Arc<EvolucaoGateway>,
    cerebro: Arc<dyn zylos_agente::Cerebro>,
    usd_por_milhao: f64,
    (skill, texto): (&str, &str),
    casos: &[zylos_evolucao::proponente::CasoHeldout],
    agora: DateTime<Utc>,
) {
    use zylos_evolucao::nota_mudanca;
    let falhas: Vec<String> = casos
        .iter()
        .take(10)
        .map(|c| c.rubrica.clone().unwrap_or_else(|| c.pergunta.clone()))
        .collect();
    let caracteres =
        texto.chars().count() + falhas.iter().map(|f| f.chars().count()).sum::<usize>();
    // 700: o pedido fixo do juiz e a resposta curta dele.
    let estimativa = custo_tokens(tokens_de(caracteres) + 700, usd_por_milhao);
    let Some(reserva) = reservar(evo, estimativa, "nota da mudança") else {
        return;
    };
    let nota = match (nota_mudanca::JuizMudanca { cerebro })
        .julgar(skill, &falhas, texto, agora)
        .await
    {
        Ok(j) => {
            confirmar(evo, reserva, j.tokens, usd_por_milhao);
            j.nota
        }
        Err(e) => {
            cancelar(evo, reserva);
            Err(e)
        }
    };
    let guardada = nota.and_then(|n| {
        nota_mudanca::guardar(&evo.evolucao().pastas().estado, &n).map_err(|e| e.to_string())
    });
    if let Err(e) = guardada {
        tracing::warn!(erro = %e, skill, "a mudança ficou sem nota de qualidade");
    }
}

/// Mantém a wiki com os rastros recentes: no máximo uma vez a cada 24 h, só com
/// `ZYLOS_EVOLUCAO_PROPOSITOR=1` e bot em `ZYLOS_EVOLUCAO_BOT`.
async fn manter_wiki(
    evo: &Arc<EvolucaoGateway>,
    st: &crate::execucoes_api::ExecucoesState,
    agora: DateTime<Utc>,
) {
    if !std::env::var("ZYLOS_EVOLUCAO_PROPOSITOR").is_ok_and(|v| v.trim() == "1") {
        return;
    }
    let Some(bot) = env_bot("ZYLOS_EVOLUCAO_BOT") else {
        return;
    };
    let Some(cerebro) = cerebro_local(st, &bot, "propositor-wiki").await else {
        return;
    };
    let marca = evo.evolucao().pastas().estado.join("propositor-wiki.txt");
    let ultima = std::fs::read_to_string(&marca)
        .ok()
        .and_then(|t| DateTime::parse_from_rfc3339(t.trim()).ok())
        .map(|d| d.with_timezone(&Utc));
    if ultima.is_some_and(|u| agora - u < chrono::Duration::hours(24)) {
        return;
    }
    if let Err(e) = std::fs::write(&marca, agora.to_rfc3339()) {
        tracing::warn!(erro = %e, "marca do propositor-wiki não gravou");
        return;
    }
    let mut rastros: Vec<zylos_evolucao::amostra_rastros::Rastro> =
        crate::execucoes_api::terminadas_recentes(st, 200)
            .iter()
            // A wiki é da instalação: conversa de outro tenant não entra nela.
            .filter(|e| e.tenant == zylos_agente::TENANT_LOCAL)
            .map(rastro_de)
            .collect();
    rastros.reverse();
    if rastros.len() < 3 {
        return;
    }
    let hoje = zylos_evolucao::orcamento::hoje_local();
    let reserva = match evo.evolucao().orcamento().reservar_com_freio(
        0.05,
        hoje,
        &evo.evolucao().freio_cota(),
    ) {
        Ok(r) => r,
        Err(e) => {
            tracing::warn!(erro = %e, "sem orçamento para manter a wiki");
            return;
        }
    };
    let juiz = revisor_com(cerebro.clone(), &st.precos);
    match zylos_evolucao::manutencao_wiki::volta_do_propositor(
        evo.evolucao(),
        &*cerebro,
        &rastros,
        Some(&juiz),
    )
    .await
    {
        Ok((desfecho, tokens)) => {
            let (provedor, modelo) = (cerebro.provedor().to_string(), cerebro.modelo().to_string());
            let custo = st
                .precos
                .custo_usd(&provedor, &modelo, tokens, 0)
                .unwrap_or(0.05);
            if let Err(e) = evo.evolucao().orcamento().confirmar(reserva, custo, hoje) {
                tracing::warn!(erro = %e, "confirmação do custo da wiki falhou");
            }
            tracing::info!(
                desfecho = ?desfecho,
                tokens,
                custo_usd = custo,
                "propositor-wiki rodou"
            );
        }
        Err(e) => {
            if let Err(e2) = evo.evolucao().orcamento().confirmar(reserva, 0.05, hoje) {
                tracing::warn!(erro = %e2, "confirmação do custo da wiki falhou");
            }
            tracing::warn!(erro = %e, "propositor-wiki falhou");
        }
    }
}

/// Resposta 500 com o texto do erro.
fn erro_interno(e: impl std::fmt::Display) -> Response {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({"error": e.to_string()})),
    )
        .into_response()
}

/// O estrato de um erro: a primeira linha, com os números iguais, para a mesma falha cair junta.
fn grupo_do_erro(erro: &str) -> String {
    let linha = erro.lines().next().unwrap_or_default();
    linha
        .chars()
        .take(80)
        .map(|c| if c.is_ascii_digit() { '#' } else { c })
        .collect()
}

/// Converte uma execução terminada no rastro que o propositor lê, com os segredos mascarados.
fn rastro_de(e: &zylos_agente::Execucao) -> zylos_evolucao::amostra_rastros::Rastro {
    use zylos_egress::varredura;
    let passou = e.estado == zylos_agente::EstadoExecucao::Concluida;
    let grupo = e
        .erro
        .as_deref()
        .map(grupo_do_erro)
        .unwrap_or_else(|| "ok".to_string());
    let mut log = format!("Tarefa: {}\n", e.tarefa);
    if let Some(erro) = &e.erro {
        log.push_str(&format!("Erro: {erro}\n"));
    }
    if let Some(r) = &e.resposta {
        log.push_str(&format!("Resposta: {r}\n"));
    }
    zylos_evolucao::amostra_rastros::Rastro {
        id: e.id.clone(),
        grupo,
        passou,
        log: varredura::mascarar(&log, &varredura::Segredos::novo()).0,
    }
}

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
        evo.evolucao().pastas(),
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
    let marca = evo.evolucao().pastas().estado.join("minerador.txt");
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
            let ordem = ordem_da_cacada(evo.evolucao().pastas(), &candidatos);
            cacador::cacar(dia, &cfg, &raiz, &ordem, &*c, &*j, &CargoNoFundo).await
        }
    };
    if let Err(e) = cacador::gravar_relatorio(evo.evolucao().pastas(), &r) {
        tracing::warn!(erro = %e, "não gravei o relatório do caçador");
    }
    let mut propostas = 0;
    for j in r.confirmados() {
        match cacador::gravar_proposta(evo.evolucao().pastas(), j) {
            Ok(_) => propostas += 1,
            Err(e) => tracing::warn!(erro = %e, "não gravei a proposta do caçador"),
        }
    }
    tracing::info!(cacou = r.cacou, propostas, "caçador de falhas");
    if !r.cacou || propostas > 0 {
        crate::canais_api::avisar(&r.linha_de_resumo()).await;
    }
    if let Err(e) = abrir_melhoria(evo).await {
        tracing::warn!(erro = %e, "trilha D: não abri o PR da melhoria");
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
    let marca = evo.evolucao().pastas().estado.join("cacador.txt");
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
    let r = tokio::task::spawn_blocking(move || {
        let ev = evo.evolucao();
        // 71.39: a última medida de edição que o mantenedor da wiki guardou.
        let estado_mantido = zylos_evolucao::estado_mantido::ultimo_resumo(&ev.pastas().estado);
        (
            ResumoDiario::montar(ev, dia, &chrono::Local),
            estado_mantido,
        )
    })
    .await;
    match r {
        Ok((Ok(r), estado_mantido)) => Json(json!({
            "resumo": r,
            "markdown": r.para_markdown(),
            "estado_mantido": estado_mantido,
        }))
        .into_response(),
        Ok((Err(e), _)) => erro(e),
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
    match tokio::task::spawn_blocking(move || evo.evolucao().conhecimento().historico(limite)).await
    {
        Ok(Ok(v)) => Json(json!({"commits": v})).into_response(),
        Ok(Err(e)) => erro(e),
        Err(e) => erro(ErroEvolucao::Livro(e.to_string())),
    }
}

async fn propostas(State(st): State<Estado>, _quem: IdentidadeAdmin) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    match evo.evolucao().propostas() {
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
    match evo.evolucao().aprovar(&id, &quem.dono).await {
        Ok(d) => {
            zylos_evolucao::caderno::recarregar(evo.evolucao());
            Json(json!({"desfecho": d})).into_response()
        }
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
    match evo.evolucao().rejeitar(&id, &quem.dono) {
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
        Some(c) => evo.evolucao().desfazer(&c).await.map(|c| vec![c]),
        None => {
            let desde = p.desde.unwrap_or_else(|| {
                zylos_evolucao::resumo::limites_do_dia(
                    zylos_evolucao::orcamento::hoje_local(),
                    &chrono::Local,
                )
                .0
            });
            evo.evolucao().desfazer_automaticas(desde).await
        }
    };
    match r {
        Ok(v) => {
            zylos_evolucao::caderno::recarregar(evo.evolucao());
            Json(json!({"desfeitos": v})).into_response()
        }
        Err(e) => erro(e),
    }
}

async fn lacos(State(st): State<Estado>, _quem: IdentidadeAdmin) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    let pasta = evo.evolucao().pastas().lacos();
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
    let pasta = evo.evolucao().pastas().lacos();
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
        Err(e) => erro_interno(e),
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
    let linha = cacador::situacao_da_noite(evo.evolucao().pastas(), dia);
    let r = cacador::ler_relatorio(evo.evolucao().pastas(), dia);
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
    match minerador::saude(evo.evolucao().pastas(), q.k.unwrap_or(1).clamp(1, 5)).await {
        Ok(s) => Json(json!({"saude": s})).into_response(),
        Err(e) => erro_interno(e),
    }
}

/// Põe as fotos do PR `ramo` num ramo só delas, para não engordarem o master, e devolve o nome e
/// o link de cada uma.
async fn publicar_fotos(
    forja: &zylos_prs::forja::Github,
    git: &zylos_prs::git::GitLocal,
    ramo: &str,
    prontas: &[(String, std::path::PathBuf)],
) -> Result<Vec<(String, String)>, String> {
    if prontas.is_empty() {
        return Ok(vec![]);
    }
    let pasta = format!("docs/fotos-de-pr/{}", ramo.replace('/', "-"));
    let mut fotos = vec![];
    for (nome, arquivo) in prontas {
        let dados = tokio::fs::read(arquivo)
            .await
            .map_err(|e| format!("ler a foto {nome}: {e}"))?;
        fotos.push((format!("{pasta}/{nome}"), dados));
    }
    // O resumo das fotos no nome: foto trocada depois de uma tentativa que falhou vai de novo.
    use sha2::Digest;
    let mut resumo = sha2::Sha256::new();
    for (nome, dados) in &fotos {
        resumo.update(nome);
        resumo.update(dados);
    }
    let resumo = hex::encode(resumo.finalize());
    let (git, ramo_fotos) = (git.clone(), format!("{ramo}-fotos-{}", &resumo[..8]));
    let sha = tokio::task::spawn_blocking(move || {
        git.publicar_fotos(&ramo_fotos, &fotos, "fotos de antes e depois da tela")
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| format!("publicar as fotos do PR: {e}"))?;
    Ok(prontas
        .iter()
        .map(|(nome, _)| {
            let link = forja.link_do_arquivo(&sha, &format!("{pasta}/{nome}"));
            (nome.clone(), link)
        })
        .collect())
}

/// Trilha D (D.7-D.10): põe no backlog os achados confirmados do caçador e abre no máximo um
/// PR rascunho por chamada, se a fila de PRs estiver configurada e as travas deixarem.
/// Devolve o número do PR aberto.
pub async fn abrir_melhoria(evo: &Arc<EvolucaoGateway>) -> Result<Option<u64>, String> {
    // Uma abertura por vez: a rota e a caçada da noite podem chamar juntas.
    static TRAVA: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _vez = TRAVA.lock().await;
    let p = evo.evolucao().pastas();
    let mut b = melhorias::Backlog::ler(p)?;
    b.alimentar_do_cacador(p, Utc::now());
    b.gravar(p)?;
    let Some(res) = crate::prs_api::forja_e_git() else {
        return Ok(None);
    };
    let (forja, git) = res?;
    let numeros = forja
        .prs_abertos()
        .await
        .map_err(|e| format!("{e:?}"))?
        .into_iter()
        .map(|pr| pr.numero)
        .collect::<Vec<u64>>();
    b.fechar_os_que_sairam(&numeros);
    b.gravar(p)?;
    let Some(m) = b.escolher(0.0, 0.0).cloned() else {
        b.gravar(p)?;
        return Ok(None);
    };
    let diff = m
        .arquivos
        .iter()
        .map(|(caminho, _)| zylos_evolucao::trilha_d::ArquivoMudado {
            caminho: caminho.clone(),
            alteracao: zylos_evolucao::trilha_d::Alteracao::Novo,
        })
        .collect::<Vec<zylos_evolucao::trilha_d::ArquivoMudado>>();
    let isolada = !zylos_evolucao::trilha_d::revisao_exigida(&diff).aceita_lote();
    let pasta_capturas = p.estado.join("trilha-d").join("capturas").join(&m.id);
    let caminhos = m
        .arquivos
        .iter()
        .map(|(c, _)| c.clone())
        .collect::<Vec<String>>();
    let faltam = melhorias::capturas_faltando(&caminhos, &pasta_capturas);
    let ramo = melhorias::ramo_da_melhoria(&m);
    let titulo = melhorias::titulo_do_pr(&m);
    // F58.3: o bloco "o que o Victor precisa olhar" vai no topo.
    // 51.6: plano, hash da evidência e risco logo abaixo, para auditar e triar.
    let plano = match m.ideia.as_ref() {
        Some(i) => format!("{} — {}", m.descricao, i.o_que),
        None => m.descricao.clone(),
    };
    let tela: Vec<String> = caminhos
        .iter()
        .filter(|c| melhorias::e_tela(c))
        .cloned()
        .collect();
    // Antes do ramo do código: sem as fotos, o PR de tela nem abre.
    let fotos = publicar_fotos(
        &forja,
        &git,
        &ramo,
        &melhorias::capturas_prontas(&caminhos, &pasta_capturas),
    )
    .await?;
    let corpo = zylos_prs::olhar::gerar_com_tela(&caminhos, &tela)
        + &zylos_prs::auditavel::gerar_para(&plano, &m.arquivos)
        + &melhorias::corpo_do_pr(&m, isolada, &faltam, &fotos);
    let git2 = git.clone();
    let ramo2 = ramo.clone();
    let mut arquivos = m.arquivos.clone();
    arquivos.push(registro_da_melhoria(&m, &ramo));
    let titulo2 = titulo.clone();
    // Se uma tentativa anterior publicou o ramo e o PR não abriu, reaproveita o ramo.
    tokio::task::spawn_blocking(move || {
        if !git2.ramo_existe(&ramo2)? {
            git2.publicar_ramo(&ramo2, &arquivos, &titulo2)?;
        }
        Ok::<(), zylos_prs::git::ErroGit>(())
    })
    .await
    .map_err(|e| format!("{e}"))?
    .map_err(|e| format!("{e}"))?;
    let n = forja
        .abrir_pr(&ramo, &titulo, &corpo, true)
        .await
        .map_err(|e| format!("{e:?}"))?;
    b.marcar(&m.id, melhorias::Situacao::EmPr { numero: n });
    b.gravar(p)?;
    crate::canais_api::avisar(&format!("Trilha D: abri o PR rascunho #{n}: {titulo}")).await;
    Ok(Some(n))
}

/// O registro em `docs/trackrecord.d/` que a fila pede de todo PR de bot. Leva o nome do ramo,
/// porque o PR ainda não tem número.
fn registro_da_melhoria(m: &melhorias::Melhoria, ramo: &str) -> (String, String) {
    let texto = format!(
        "### {} — trilha D: {}\n\n- 🟡 {} Escrito pelo próprio zylos (melhoria `{}`); falta a revisão de outros modelos e o sim.\n",
        Utc::now().format("%Y-%m-%d"),
        m.titulo,
        m.descricao,
        m.id
    );
    let nome = ramo.replace('/', "-");
    (format!("docs/trackrecord.d/{nome}.md"), texto)
}

/// Lista o backlog de melhorias da trilha D.
async fn melhorias_rota(State(st): State<Estado>, _quem: IdentidadeAdmin) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    match melhorias::Backlog::ler(evo.evolucao().pastas()) {
        Ok(b) => Json(json!({"itens": b.itens})).into_response(),
        Err(e) => erro_interno(e),
    }
}

/// Abre um PR rascunho para a melhoria escolhida do backlog (trilha D).
async fn abrir_melhoria_rota(State(st): State<Estado>, _quem: IdentidadeAdmin) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    match abrir_melhoria(&evo).await {
        Ok(n) => Json(json!({"pr": n})).into_response(),
        Err(e) => erro_interno(e),
    }
}

#[derive(Deserialize)]
struct PedidoFaltou {
    texto: String,
}

#[derive(Deserialize)]
struct PedidoVeto {
    texto: String,
}

/// 63.24: "faltou X". Só vira melhoria no roteiro depois de [`zylos_evolucao::faltou::N_PEDIDOS`]
/// pedidos em pessoas ou dias diferentes; antes disso só conta.
async fn faltou_rota(
    State(st): State<Estado>,
    quem: IdentidadeAdmin,
    Json(p): Json<PedidoFaltou>,
) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    if p.texto.chars().count() > 500 {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "o pedido passa de 500 caracteres; diga o que faltou em poucas palavras"})),
        )
            .into_response();
    }
    let quem = format!("{}:{}", quem.0.tenant, quem.0.dono);
    match zylos_evolucao::faltou::registrar(evo.evolucao().pastas(), &p.texto, &quem, Utc::now()) {
        Ok(a) => {
            let (situacao, vezes) = match a {
                zylos_evolucao::faltou::Andamento::Contando { vezes } => ("contando", vezes),
                zylos_evolucao::faltou::Andamento::Autorizado { vezes } => {
                    ("entrou_na_lista", vezes)
                }
                zylos_evolucao::faltou::Andamento::JaNaLista { vezes } => ("ja_na_lista", vezes),
            };
            Json(json!({
                "situacao": situacao,
                "vezes": vezes,
                "precisa": zylos_evolucao::faltou::N_PEDIDOS,
            }))
            .into_response()
        }
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}

/// Defeito 178: os vetos da conversa, dos mais novos para os mais velhos.
async fn vetos_rota(State(st): State<Estado>, _quem: IdentidadeAdmin) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    match evo.evolucao().vetos() {
        Ok(vs) => Json(json!({
            "vetos": vs.iter().map(|v| json!({
                "id": v.id,
                "texto": v.texto,
                "quem": v.quem,
                "quando": v.quando,
            })).collect::<Vec<_>>(),
        }))
        .into_response(),
        Err(e) => erro(e),
    }
}

/// Defeito 178: veta uma ideia na conversa. O texto é o assunto do veto, sem espaços nas
/// pontas e de 1 a 500 caracteres.
async fn vetar_rota(
    State(st): State<Estado>,
    quem: IdentidadeAdmin,
    Json(p): Json<PedidoVeto>,
) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    let texto = p.texto.trim();
    if texto.is_empty() || texto.chars().count() > 500 {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "o veto precisa de um assunto de 1 a 500 caracteres"})),
        )
            .into_response();
    }
    let quem = format!("{}:{}", quem.0.tenant, quem.0.dono);
    match evo.evolucao().vetar_ideia(texto, &quem) {
        Ok(id) => (StatusCode::CREATED, Json(json!({"id": id}))).into_response(),
        Err(e) => erro(e),
    }
}

/// Defeito 178: desfaz um veto. 404 quando o id não existe.
async fn retirar_veto_rota(
    State(st): State<Estado>,
    _quem: IdentidadeAdmin,
    Caminho(id): Caminho<String>,
) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    match evo.evolucao().retirar_veto(&id) {
        Ok(()) => Json(json!({"ok": true})).into_response(),
        Err(e) => erro(e),
    }
}

/// O assunto do veto, quando a frase começa pelo pedido. `None` quando é conversa comum.
fn assunto_do_veto(texto: &str) -> Option<&str> {
    const PEDIDOS: &[&str] = &[
        "não quero mais essa ideia de",
        "nao quero mais essa ideia de",
        "não proponha de novo",
        "nao proponha de novo",
        "descarte a ideia de",
        "descarta a ideia de",
        "/vetar",
    ];
    let t = texto.trim();
    let resto = PEDIDOS.iter().find_map(|p| {
        let (inicio, resto) = t.split_at_checked(p.len())?;
        (inicio.to_lowercase() == *p && resto.starts_with(char::is_whitespace)).then_some(resto)
    })?;
    let assunto = resto.trim().trim_end_matches('.');
    if assunto.chars().count() < 8 {
        return None;
    }
    Some(assunto)
}

/// Guarda o veto dito na conversa. `None` quando a frase não é pedido de veto; senão o
/// resultado de guardar o assunto.
pub fn vetar_pela_conversa(
    evo: &EvolucaoGateway,
    texto: &str,
    quem: &str,
) -> Option<Result<String, String>> {
    let assunto = assunto_do_veto(texto)?;
    let guardado = evo.evolucao().vetar_ideia(assunto, quem);
    Some(
        guardado
            .map(|_| assunto.to_string())
            .map_err(|e| e.to_string()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    fn app(st: Estado) -> Router {
        router(st).layer(axum::middleware::from_fn(crate::identidade::modo_local))
    }

    fn estado_temporario() -> (Estado, tempfile::TempDir) {
        let dir = tempfile::tempdir().expect("tempdir");
        let livro = Arc::new(LivroEmMemoria::default());
        let motor = EvolucaoGateway::abrir(dir.path(), Nivel::Sozinho, livro).expect("motor");
        (Some(Arc::new(motor)), dir)
    }

    async fn corpo_json(resp: Response) -> serde_json::Value {
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .expect("corpo");
        serde_json::from_slice(&bytes).expect("json")
    }

    #[tokio::test]
    async fn vetos_cria_lista_e_retira() {
        let (st, _dir) = estado_temporario();
        let app = app(st);
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/evolucao/vetos")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"texto":"cache de sessão"}"#))
                    .expect("req"),
            )
            .await
            .expect("resp");
        assert_eq!(resp.status(), StatusCode::CREATED);
        let id = corpo_json(resp).await["id"]
            .as_str()
            .expect("id")
            .to_string();
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/evolucao/vetos")
                    .body(Body::empty())
                    .expect("req"),
            )
            .await
            .expect("resp");
        assert_eq!(resp.status(), StatusCode::OK);
        let lista = corpo_json(resp).await;
        assert_eq!(lista["vetos"].as_array().map(Vec::len), Some(1));
        assert_eq!(lista["vetos"][0]["texto"], "cache de sessão");
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("DELETE")
                    .uri(format!("/evolucao/vetos/{id}"))
                    .body(Body::empty())
                    .expect("req"),
            )
            .await
            .expect("resp");
        assert_eq!(resp.status(), StatusCode::OK);
        let resp = app
            .oneshot(
                Request::builder()
                    .method("DELETE")
                    .uri(format!("/evolucao/vetos/{id}"))
                    .body(Body::empty())
                    .expect("req"),
            )
            .await
            .expect("resp");
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn vetos_texto_vazio_e_400() {
        let (st, _dir) = estado_temporario();
        let resp = app(st)
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/evolucao/vetos")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"texto":"  "}"#))
                    .expect("req"),
            )
            .await
            .expect("resp");
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    }

    #[test]
    fn assunto_do_veto_so_quando_comeca_pelo_pedido() {
        assert_eq!(
            assunto_do_veto("não quero mais essa ideia de cache de sessão"),
            Some("cache de sessão")
        );
        assert_eq!(
            assunto_do_veto("não proponha de novo cache de sessão"),
            Some("cache de sessão")
        );
        assert_eq!(
            assunto_do_veto("descarte a ideia de cache de sessão"),
            Some("cache de sessão")
        );
        assert_eq!(
            assunto_do_veto("/vetar cache de sessão"),
            Some("cache de sessão")
        );
        // Maiúscula e ponto final não mudam o assunto.
        assert_eq!(
            assunto_do_veto("Não proponha de novo a troca do banco."),
            Some("a troca do banco")
        );
        assert_eq!(
            assunto_do_veto("NÃO PROPONHA DE NOVO a troca do banco."),
            Some("a troca do banco")
        );
        // Assunto curto demais não vale.
        assert_eq!(assunto_do_veto("não proponha de novo cache"), None);
        // Pedido comum de trabalho não é veto.
        assert_eq!(assunto_do_veto("revisa o código do PR 12"), None);
        assert_eq!(assunto_do_veto("pode revisar o código do PR 12?"), None);
        assert_eq!(assunto_do_veto("descarte o arquivo antigo"), None);
        assert_eq!(assunto_do_veto("não quero mais essa ideia"), None);
        assert_eq!(assunto_do_veto("não proponha de novo"), None);
    }

    #[test]
    fn vetar_pela_conversa_guarda_e_devolve_o_assunto() {
        let dir = tempfile::tempdir().expect("tempdir");
        let evo = EvolucaoGateway::abrir(
            dir.path(),
            Nivel::Sozinho,
            Arc::new(LivroEmMemoria::default()),
        )
        .expect("abrir evolução");
        assert_eq!(
            vetar_pela_conversa(&evo, "Não proponha de novo a troca do banco.", "ana"),
            Some(Ok("a troca do banco".to_string()))
        );
        assert_eq!(
            vetar_pela_conversa(&evo, "revisa o código do PR 12", "ana"),
            None
        );
        let vetos = evo.evolucao().vetos().expect("vetos");
        assert_eq!(vetos.len(), 1);
        assert_eq!(
            (vetos[0].texto.as_str(), vetos[0].quem.as_str()),
            ("a troca do banco", "ana")
        );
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
        .route("/evolucao/melhorias", get(melhorias_rota))
        .route("/evolucao/melhorias/abrir", post(abrir_melhoria_rota))
        .route("/evolucao/faltou", post(faltou_rota))
        .route("/evolucao/lacos", get(lacos))
        .route("/evolucao/lote", get(lote))
        .route("/evolucao/proveniencia", get(proveniencia))
        .route("/evolucao/lacos/:id/descartar", post(descartar_laco))
        .route("/evolucao/vetos", get(vetos_rota).post(vetar_rota))
        .route("/evolucao/vetos/:id", delete(retirar_veto_rota))
        .with_state(st)
}

/// Devolve o estado do controle por platô do tamanho de fatia da agregação.
async fn lote(State(st): State<Estado>, _quem: IdentidadeAdmin) -> Response {
    let Some(evo) = st else {
        return desligada();
    };
    let caminho = evo.evolucao().pastas().estado.join("lote_plateau.json");
    match EstadoLote::carregar(&caminho) {
        Ok(estado) => {
            Json(serde_json::to_value(estado).unwrap_or_else(|_| json!({}))).into_response()
        }
        Err(e) => erro_interno(e),
    }
}

/// F71.30: proveniência das skills — cada skill ativa com os padrões que a motivaram.
async fn proveniencia(State(st): State<Estado>, _quem: IdentidadeAdmin) -> Response {
    if st.is_none() {
        return desligada();
    }
    let raizes = zylos_ferramentas::skills::raizes_do_ambiente(&|k| std::env::var(k).ok());
    // A mesma ordem do catálogo: skill repetida vale a da primeira pasta.
    let mut skills = std::collections::BTreeMap::new();
    for raiz in raizes {
        let grafo = zylos_ferramentas::skills::grafo_de_proveniencia(&raiz);
        for no in grafo.active_skills() {
            let padroes = grafo.motivations(&no.skill_id).unwrap_or_default();
            skills
                .entry(no.skill_id.clone())
                .or_insert_with(|| json!({ "skill": no.skill_id, "padroes": padroes }));
        }
    }
    let skills: Vec<serde_json::Value> = skills.into_values().collect();
    Json(json!({ "skills": skills })).into_response()
}

/// As skills que o agente chamou na execução: `(true, nome)` para `skills.ler`, `(false, nome)`
/// para `skills.copiar`.
fn skills_chamadas(e: &zylos_agente::tipos::Execucao) -> Vec<(bool, String)> {
    e.mensagens
        .iter()
        .filter_map(|m| match m {
            zylos_pensar::conversa::Mensagem::Assistente { chamadas, .. } => Some(chamadas),
            _ => None,
        })
        .flatten()
        .filter(|c| {
            matches!(
                c.nome.as_str(),
                "skills.ler" | "skills.copiar" | "skills.copiar_aprovado"
            )
        })
        .filter_map(|c| {
            let n = c.argumentos.get("nome").and_then(|n| n.as_str())?;
            Some((c.nome == "skills.ler", n.to_string()))
        })
        .collect()
}

/// Se a conversa leu skills e a pessoa corrigiu o bot, anota a falha na última skill lida
/// (`estado/falhas/<skill>.jsonl`, só na máquina). É o insumo do orquestrador que melhora as
/// skills sozinho. Só conversas do tenant local: correções de um cliente não mudam as skills
/// que os outros usam.
pub fn anotar_falhas(evo: &EvolucaoGateway, e: &zylos_agente::tipos::Execucao) {
    if e.tenant != zylos_agente::TENANT_LOCAL {
        return;
    }
    // A última skill lida é a que guiou a resposta corrigida; anotar em todas as lidas
    // faria o orquestrador gastar com skills que nada tinham a ver com o erro.
    let Some(skill) = skills_chamadas(e)
        .into_iter()
        .rev()
        .find(|(leu, n)| *leu && zylos_evolucao::proponente::nome_de_skill_valido(n))
        .map(|(_, n)| n)
    else {
        return;
    };
    let Some(mut falha) = zylos_evolucao::falhas::extrair(&conversa_da(e)) else {
        return;
    };
    // Chaves e senhas ditas na conversa não ficam no disco nem vão para o laço.
    let segredos = zylos_egress::varredura::Segredos::novo();
    for t in [
        &mut falha.pergunta,
        &mut falha.resposta,
        &mut falha.correcao,
    ] {
        *t = zylos_egress::varredura::mascarar(t, &segredos).0;
    }
    let reg = zylos_evolucao::falhas::RegistroFalhas::abrir(evo.evolucao().pastas().falhas());
    if let Err(x) = reg.anotar(&skill, &falha) {
        tracing::warn!(erro = %x, skill, "falha da skill não anotada");
    }
}

/// O curador conta cada `skills.ler` (vista e uso) e `skills.copiar` (uso) que o agente chamou.
/// Chamada uma vez por execução, quando ela para (termina ou espera alguém).
pub fn contar_usos(evo: &EvolucaoGateway, e: &zylos_agente::tipos::Execucao) {
    evo.contar_usos(&skills_chamadas(e), e.atualizada_em);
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
    fn rastro_agrupa_a_mesma_falha_e_mascara_segredo() {
        let mut e = exec_com_skill("local", "c");
        e.estado = zylos_agente::EstadoExecucao::Falhou;
        e.erro = Some("prazo de 30 s estourou\ndetalhe".into());
        e.resposta = Some("token ghp_abcdefghijklmnopqrstuvwxyz0123456789".into());
        let r = rastro_de(&e);
        assert!(!r.passou);
        assert_eq!(r.grupo, "prazo de ## s estourou");
        assert!(
            r.log.contains("detalhe") && !r.log.contains("ghp_abcdef"),
            "{}",
            r.log
        );
        e.erro = None;
        e.estado = zylos_agente::EstadoExecucao::Concluida;
        let r = rastro_de(&e);
        assert!(r.passou);
        assert_eq!(r.grupo, "ok");
    }

    fn exec_com_skill(tenant: &str, correcao: &str) -> zylos_agente::tipos::Execucao {
        use zylos_pensar::conversa::{ChamadaFerramenta, Mensagem, Parte};
        let mut e = zylos_agente::tipos::Execucao::nova(zylos_agente::PedidoExecucao {
            bot: "bot-x".into(),
            sistema: String::new(),
            tarefa: "t".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        });
        e.tenant = tenant.into();
        e.mensagens = vec![
            Mensagem::usuario("qual o prazo?"),
            Mensagem::Assistente {
                partes: vec![],
                chamadas: vec![
                    ChamadaFerramenta {
                        id: "1".into(),
                        nome: "skills.ler".into(),
                        argumentos: json!({"nome": "prazos"}),
                    },
                    ChamadaFerramenta {
                        id: "2".into(),
                        nome: "skills.ler".into(),
                        argumentos: json!({"nome": "../fora"}),
                    },
                ],
            },
            Mensagem::Assistente {
                partes: vec![Parte::texto("amanhã.")],
                chamadas: vec![],
            },
            Mensagem::usuario(correcao),
        ];
        e
    }

    #[test]
    fn anota_falha_so_do_tenant_local_e_de_skill_valida() {
        let casa = tempfile::tempdir().expect("tempdir");
        let evo = abrir(casa.path(), Nivel::Sozinho, None).expect("evo");
        let reg = zylos_evolucao::falhas::RegistroFalhas::abrir(evo.evolucao().pastas().falhas());
        anotar_falhas(
            &evo,
            &exec_com_skill("outro", "está errado, é semana que vem"),
        );
        assert!(reg.skills().expect("skills").is_empty());
        anotar_falhas(
            &evo,
            &exec_com_skill(zylos_agente::TENANT_LOCAL, "obrigado"),
        );
        assert!(reg.skills().expect("skills").is_empty());
        anotar_falhas(
            &evo,
            &exec_com_skill(zylos_agente::TENANT_LOCAL, "está errado, é semana que vem"),
        );
        assert_eq!(reg.skills().expect("skills"), ["prazos"]);
        let chave = format!("sk-{}", "a".repeat(30));
        anotar_falhas(
            &evo,
            &exec_com_skill(zylos_agente::TENANT_LOCAL, &format!("errado, use {chave}")),
        );
        let f = reg.ler("prazos").expect("ler");
        assert_eq!(f.len(), 2);
        assert!(!f[1].correcao.contains(&chave));
        assert!(f[1].correcao.contains("[segredo removido]"));
        assert_eq!(f[0].resposta, "amanhã.");
        assert_eq!(f[0].bot, "bot-x");
    }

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

#[cfg(test)]
mod testes_orcamento {
    use super::*;
    use std::collections::VecDeque;
    use std::sync::Mutex;
    use zylos_pensar::conversa::{DefinicaoFerramenta, MotivoParada, Parte, RespostaConversa};
    use zylos_pensar::linguas::ErroProvedor;

    fn hoje() -> NaiveDate {
        zylos_evolucao::orcamento::hoje_local()
    }

    fn situacao(evo: &EvolucaoGateway) -> zylos_evolucao::orcamento::Situacao {
        evo.evolucao()
            .orcamento()
            .situacao(hoje())
            .expect("situação")
    }

    fn gateway_temporario() -> (EvolucaoGateway, tempfile::TempDir) {
        let dir = tempfile::tempdir().expect("tempdir");
        let evo = EvolucaoGateway::abrir(
            dir.path(),
            zylos_evolucao::Nivel::Sozinho,
            Arc::new(zylos_evolucao::LivroEmMemoria::default()),
        )
        .expect("motor");
        (evo, dir)
    }

    #[test]
    fn reservar_e_confirmar_com_tokens_conhecidos() {
        let (evo, _dir) = gateway_temporario();
        let reserva = reservar(&evo, 0.1, "teste").expect("reserva");
        confirmar(&evo, reserva, Some(1_000_000), 2.0);
        let s = situacao(&evo);
        assert_eq!(s.gasto_usd, 2.0);
        assert_eq!(s.reservado_usd, 0.0);
    }

    #[test]
    fn confirmar_sem_tokens_cobra_a_estimativa() {
        let (evo, _dir) = gateway_temporario();
        let reserva = reservar(&evo, 0.1, "teste").expect("reserva");
        confirmar(&evo, reserva, None, 2.0);
        let s = situacao(&evo);
        assert_eq!(s.gasto_usd, 0.1);
        assert_eq!(s.reservado_usd, 0.0);
    }

    #[test]
    fn cancelar_zera_gasto_e_reserva() {
        let (evo, _dir) = gateway_temporario();
        let reserva = reservar(&evo, 0.1, "teste").expect("reserva");
        cancelar(&evo, reserva);
        let s = situacao(&evo);
        assert_eq!(s.gasto_usd, 0.0);
        assert_eq!(s.reservado_usd, 0.0);
    }

    #[test]
    fn reservar_acima_do_teto_devolve_none() {
        let (evo, _dir) = gateway_temporario();
        assert!(reservar(&evo, 1_000_000.0, "teste").is_none());
    }

    struct CerebroFalso {
        respostas: Mutex<VecDeque<Result<RespostaConversa, ErroProvedor>>>,
    }

    impl CerebroFalso {
        fn novo(respostas: Vec<Result<RespostaConversa, ErroProvedor>>) -> Arc<Self> {
            Arc::new(Self {
                respostas: Mutex::new(respostas.into_iter().collect()),
            })
        }
    }

    #[async_trait::async_trait]
    impl zylos_agente::Cerebro for CerebroFalso {
        fn provedor(&self) -> &str {
            "falso"
        }

        fn modelo(&self) -> &str {
            "falso"
        }

        async fn pensar(
            &self,
            _sistema: &str,
            _mensagens: &[zylos_pensar::conversa::Mensagem],
            _ferramentas: &[DefinicaoFerramenta],
        ) -> Result<RespostaConversa, ErroProvedor> {
            self.respostas
                .lock()
                .expect("fila")
                .pop_front()
                .expect("resposta")
        }
    }

    fn resposta(texto: &str, tokens: u64) -> RespostaConversa {
        RespostaConversa {
            partes: vec![Parte::texto(texto.to_string())],
            chamadas: vec![],
            motivo_parada: MotivoParada::Fim,
            uso: Some(zylos_pensar::conversa::UsoConversa {
                entrada: tokens,
                ..Default::default()
            }),
        }
    }

    #[tokio::test]
    async fn notar_mudanca_com_json_invalido_cobra_os_tokens() {
        let (evo, _dir) = gateway_temporario();
        let evo = Arc::new(evo);
        let cerebro = CerebroFalso::novo(vec![Ok(resposta("não é json", 1000))]);
        notar_mudanca(&evo, cerebro, 2.0, ("skill", "texto"), &[], Utc::now()).await;
        let s = situacao(&evo);
        assert_eq!(s.gasto_usd, 0.002);
        assert_eq!(s.reservado_usd, 0.0);
    }

    #[test]
    fn noite_tem_teto_de_ensaios_e_recusa_caso_que_nao_prova() {
        let pedido = "Grave 42 em nota.txt";
        let mut casos: Vec<_> = (0..MAX_ENSAIOS + 2)
            .map(|i| {
                serde_json::json!({
                    "id": format!("e{i}"), "grupo": "g", "pergunta": pedido,
                    "ensaio": {
                        "id": "e", "pedido": pedido,
                        "conferencia": { "exigido": [{ "onde": { "arquivo": "nota.txt" },
                            "campos": { "conteudo": [{ "numero": 42.0 }] } }] },
                        "solucao": { "resposta": "Gravei.", "acoes": [{
                            "ferramenta": "arquivos.escrever",
                            "argumentos": { "caminho": "nota.txt", "conteudo": "42" } }] }
                    }
                })
            })
            .collect();
        casos.push(serde_json::json!({"id": "vazio", "grupo": "g", "pergunta": "oi?"}));
        casos.push(
            serde_json::json!({"id": "texto", "grupo": "g", "pergunta": "oi?", "deve_conter": ["olá"]}),
        );
        let casos = serde_json::from_value(serde_json::Value::Array(casos)).expect("casos");
        let ficam = casos_da_noite(casos);
        assert_eq!(ficam.len(), MAX_ENSAIOS + 1);
        assert!(ficam.iter().any(|c| c.id == "texto") && ficam.iter().all(|c| c.id != "vazio"));
    }

    #[tokio::test]
    async fn notar_mudanca_com_erro_nao_gasta() {
        let (evo, _dir) = gateway_temporario();
        let evo = Arc::new(evo);
        let cerebro = CerebroFalso::novo(vec![Err(ErroProvedor::Rede {
            motivo: "falhou".to_string(),
        })]);
        notar_mudanca(&evo, cerebro, 2.0, ("skill", "texto"), &[], Utc::now()).await;
        let s = situacao(&evo);
        assert_eq!(s.gasto_usd, 0.0);
        assert_eq!(s.reservado_usd, 0.0);
    }
}
