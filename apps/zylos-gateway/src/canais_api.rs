//! Canais de conversa (F11): o bot responde no Telegram, ou em qualquer serviço ligado por
//! webhook, usando o mesmo motor do agente (ferramentas, limites e aprovação humana).
//!
//! - **Telegram** (`ZYLOS_TELEGRAM_TOKEN` + `ZYLOS_TELEGRAM_BOT`): o gateway busca as
//!   mensagens por *long polling* (não precisa de endereço público). Só conversa com os chats
//!   de `ZYLOS_TELEGRAM_CHATS` (ids separados por vírgula, ou `*` para todos). Pedido de
//!   aprovação chega com os botões Aprovar e Recusar; pergunta do agente chega com as opções.
//! - **Webhook** `POST /api/v1/canais/webhook/:bot` `{conversa, texto, quem?}` com o
//!   cabeçalho `x-zylos-segredo: $ZYLOS_CANAIS_SEGREDO`: devolve as respostas na hora. Serve
//!   de ponte para WhatsApp, Discord, Feishu e afins.
//!
//! Os canais são da instalação (F16): as conversas viram execuções do tenant local e o webhook
//! pede, além do segredo, quem administra a instalação (no modo local, qualquer pedido daqui).
//!
//! Cada conversa guarda as últimas trocas como histórico do agente. Enquanto uma execução
//! espera aprovação, a próxima mensagem ("sim" ou "não") decide; enquanto espera resposta,
//! a próxima mensagem é a resposta.
//!
//! **Preempção (F35.10):** se a mesma pessoa manda outra mensagem enquanto o bot ainda está
//! trabalhando na anterior, a execução anterior é cancelada sem responder nada, e uma nova
//! começa com as duas mensagens no histórico. Sai uma resposta só, já com o contexto novo.
//! `ZYLOS_CANAIS_PREEMPCAO=0` desliga (volta a enfileirar).

use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use dashmap::DashMap;
use serde_json::{json, Value};
use zylos_agente::{Decisao, EstadoExecucao};
use zylos_egress::tela;
use zylos_ferramentas::retomada::{com_linha_de_retomada, Resolvedor};
use zylos_pensar::conversa::{Mensagem, Parte};

use crate::execucoes_api::{
    decidir, esperar_fim_na_arvore, iniciar, problema_simples, ExecucoesState, Inicio,
};
use crate::identidade::IdentidadeAdmin;

/// Quantas mensagens do histórico de cada conversa vão para o agente.
const MAX_HISTORICO: usize = 20;
/// Quanto esperar a execução antes de responder "ainda trabalhando".
const ESPERA: Duration = Duration::from_secs(600);

/// O que fica pendente numa conversa.
#[derive(Debug, Clone, PartialEq)]
enum Pendente {
    /// Id da execução e do pedido que a pessoa viu (F72.14).
    Aprovacao(String, Option<String>),
    Pergunta(String, Option<String>),
}

#[derive(Default)]
struct Conversa {
    historico: Vec<Mensagem>,
    pendente: Option<Pendente>,
    /// Tenant de quem escreveu por último. Num grupo com pessoas de tenants diferentes, o
    /// histórico de um não vira contexto das tarefas do outro (F16, auditoria).
    tenant: Option<String>,
}

/// O estado dos canais: uma conversa por `canal:id`, com uma trava para as mensagens da
/// mesma conversa entrarem em ordem.
#[derive(Default)]
pub struct Canais {
    conversas: DashMap<String, Arc<tokio::sync::Mutex<Conversa>>>,
    /// Discord e WhatsApp nativos (F25.1k).
    pub nativos: crate::canais_nativos::Nativos,
    /// O Telegram ligado, para mandar os cartões de projeto (F31 31.5).
    telegram: std::sync::OnceLock<Telegram>,
    /// Cartões mandados ao Telegram: número curto do botão → (quem, projeto, cartão). O
    /// `callback_data` do Telegram tem 64 bytes, então o botão leva só o número.
    cartoes: DashMap<u64, (crate::identidade::Identidade, String, u64)>,
    proximo_cartao: std::sync::atomic::AtomicU64,
    /// Execução em andamento por conversa e quem a pediu (F35.10). Fica fora da trava da
    /// conversa para a mensagem nova poder cancelar a anterior.
    rodando: DashMap<String, (String, String)>,
    /// Execuções canceladas por preempção: terminam sem responder.
    preemptadas: DashMap<String, ()>,
    /// Última chegada que preempta por conversa: (quem, número). Cobre a janela em que a
    /// execução ainda prepara (vínculo, `iniciar`) e não está em `rodando` (defeito 117).
    chegadas: DashMap<String, (String, u64)>,
    proximo_numero: std::sync::atomic::AtomicU64,
}

impl Canais {
    pub fn com_nativos(nativos: crate::canais_nativos::Nativos) -> Self {
        Canais {
            nativos,
            ..Default::default()
        }
    }
}

fn preempcao_ligada() -> bool {
    !matches!(
        crate::bots_api::ambiente("ZYLOS_CANAIS_PREEMPCAO")
            .as_deref()
            .map(str::trim),
        Some("0") | Some("nao") | Some("não") | Some("false")
    )
}

/// A última mensagem da conversa é da mesma pessoa e chegou depois da `numero`?
fn chegou_outra_depois(quem: &str, numero: u64, ultima: Option<&(String, u64)>) -> bool {
    matches!(ultima, Some((dono, n)) if dono == quem && *n > numero)
}

/// Marca a execução como preemptada e a cancela pelo mesmo caminho de `preemptar`.
fn cancelar_por_preempcao(st: &ExecucoesState, id: &str) {
    tracing::info!(execucao = %id, "canal: mensagem nova cancela a anterior");
    st.areas.canais.preemptadas.insert(id.to_string(), ());
    let _ = crate::execucoes_api::cancelar(st, id);
}

/// Mensagem nova da mesma pessoa cancela a execução que ainda roda nesta conversa.
/// Devolve o número da chegada, que só fica registrada se ela preempta (comando não preempta).
fn preemptar(st: &ExecucoesState, chave: &str, quem: &str, msg: &str) -> u64 {
    let canais = &st.areas.canais;
    let numero = canais
        .proximo_numero
        .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
        + 1;
    if msg.starts_with('/') || !preempcao_ligada() {
        return numero;
    }
    let chegou = (quem.to_string(), numero);
    canais
        .chegadas
        .entry(chave.to_string())
        .and_modify(|ultima| {
            if ultima.1 < numero {
                *ultima = chegou.clone();
            }
        })
        .or_insert(chegou.clone());
    let Some((id, dono)) = st
        .areas
        .canais
        .rodando
        .get(chave)
        .map(|v| v.value().clone())
    else {
        return numero;
    };
    if dono != quem {
        return numero;
    }
    let rodando = st
        .execucoes
        .get(&id)
        .and_then(|e| e.value().execucao.lock().ok().map(|x| x.estado))
        .is_some_and(|s| matches!(s, EstadoExecucao::Rodando | EstadoExecucao::Pendente));
    if rodando {
        cancelar_por_preempcao(st, &id);
    }
    numero
}

/// Uma resposta para mandar de volta.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Resposta {
    Texto {
        texto: String,
    },
    /// Pede aprovação: quem recebe mostra "Aprovar" e "Recusar".
    Aprovacao {
        texto: String,
        execucao_id: String,
        pedido: Option<String>,
    },
    /// Pergunta do agente, com as opções (se houver).
    Pergunta {
        texto: String,
        opcoes: Vec<String>,
    },
    /// F37.1: a fila pede o sim para um PR num commit: "Pode entrar" e "Agora não".
    PedidoPr {
        texto: String,
        numero: u64,
        sha: String,
    },
}

/// O que o botão de aprovar leva: o começo do id do pedido, para um botão velho não responder a
/// um pedido novo (72.14). Sem pedido, o da execução.
pub(crate) fn id_do_botao<'a>(execucao_id: &'a str, pedido: Option<&'a str>) -> &'a str {
    let id = pedido.unwrap_or(execucao_id);
    id.get(..40).unwrap_or(id)
}

fn texto(t: impl Into<String>) -> Resposta {
    Resposta::Texto { texto: t.into() }
}

fn sim(t: &str) -> Option<bool> {
    let t = t.trim().trim_start_matches('/').to_lowercase();
    match t.as_str() {
        "sim" | "s" | "aprovar" | "aprovo" | "ok" | "pode" | "yes" | "y" | "👍" => Some(true),
        "não" | "nao" | "n" | "recusar" | "recuso" | "no" | "👎" => Some(false),
        _ => None,
    }
}

fn resumo_chamadas(e: &zylos_agente::Execucao) -> String {
    e.pendentes
        .iter()
        .map(|c| {
            let a = c.argumentos.to_string();
            let a: String = tela::escapar_json(&a).chars().take(300).collect();
            format!("• {} {a}", c.nome)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Trata uma mensagem que chegou de um canal e devolve o que responder. A chave da conversa
/// é `{canal}:{conversa}`: o webhook usa outra chave (ver `post_webhook`), para não
/// herdar o estado de um canal nativo com o mesmo nome.
pub async fn receber(
    st: &ExecucoesState,
    canal: &str,
    conversa: &str,
    bot: &str,
    quem: &str,
    msg: &str,
) -> Vec<Resposta> {
    receber_com_chave(
        st,
        canal,
        conversa,
        bot,
        quem,
        msg,
        &format!("{canal}:{conversa}"),
    )
    .await
}

async fn receber_com_chave(
    st: &ExecucoesState,
    canal: &str,
    conversa: &str,
    bot: &str,
    quem: &str,
    msg: &str,
    chave: &str,
) -> Vec<Resposta> {
    let msg = msg.trim();
    if msg.is_empty() {
        return Vec::new();
    }
    // F37.19: `/orientar texto` chega à execução que ainda roda, sem cancelar nem esperar.
    if let Some(t) = msg
        .strip_prefix("/orientar")
        .filter(|r| r.starts_with(char::is_whitespace))
    {
        return vec![texto(
            orientar_pelo_canal(st, chave, canal, quem, t.trim()).await,
        )];
    }
    let numero = preemptar(st, chave, quem, msg);
    let trava = st
        .areas
        .canais
        .conversas
        .entry(chave.to_string())
        .or_default()
        .clone();
    let mut c = trava.lock().await;
    // F15 15.8: a conta do canal precisa estar vinculada a uma pessoa do zylos.
    if let Some(codigo) = msg
        .strip_prefix("/vincular")
        .filter(|r| r.is_empty() || r.starts_with(char::is_whitespace))
    {
        return vec![texto(vincular(st, canal, quem, codigo.trim()).await)];
    }
    let v = st.seguranca.vinculos.clone();
    let (canal_dono, quem_dono) = (canal.to_string(), quem.to_string());
    let vinculo = tokio::task::spawn_blocking(move || v.de(&canal_dono, &quem_dono))
        .await
        .ok()
        .flatten();
    let Some(vinculo) = vinculo else {
        return vec![texto(SEM_VINCULO)];
    };
    let eu = vinculo.identidade();
    if c.tenant.as_deref() != Some(eu.tenant.as_str()) {
        c.historico.clear();
        c.tenant = Some(eu.tenant.clone());
    }
    if msg == "/start" {
        return vec![texto(format!(
            "Olá, {}! Mande sua pergunta ou tarefa.",
            eu.dono
        ))];
    }
    if msg == "/esquecer" {
        *c = Conversa::default();
        return vec![texto("Pronto, esqueci esta conversa.")];
    }
    // F61.15: acordar o PC de casa pelo zylos que fica ligado.
    if let Some(nome) = msg
        .strip_prefix("/acordar")
        .filter(|r| r.is_empty() || r.starts_with(char::is_whitespace))
    {
        return vec![texto(crate::acordar_api::no_canal(&eu, nome.trim()).await)];
    }
    // F41.15: comando com barra de um mod responde aqui, sem gastar o modelo. Mods rodam
    // código instalado pelo dono, então só quem administra a instalação usa pelo canal.
    if msg.starts_with('/') && c.pendente.is_none() && eu.administra_a_instalacao() {
        if let Some(r) = crate::mods_api::comando_no_canal(msg).await {
            return vec![texto(r)];
        }
    }
    let entrada = match c.pendente.clone() {
        Some(Pendente::Aprovacao(id, pedido)) => {
            let Some(aprovar) = sim(msg) else {
                return vec![texto(
                    "Responda \"sim\" para aprovar ou \"não\" para recusar.",
                )];
            };
            if !eu.pode_aprovar() || tenant_da_execucao(st, &id).as_deref() != Some(&eu.tenant) {
                return vec![texto(format!(
                    "{} não pode decidir esta aprovação.",
                    eu.dono
                ))];
            }
            if crate::execucoes_api::conferir_assinatura(st, &id, aprovar)
                .await
                .is_err()
            {
                return vec![texto(
                    "Esta aprovação exige sua assinatura local: aprove pela caixa de aprovações no computador.",
                )];
            }
            let d = Decisao {
                aprovar,
                motivo: (!aprovar).then(|| format!("recusado no {canal}")),
                quem: Some(eu.dono.clone()),
                resposta: None,
                valor_usd: None,
                pedido,
                automatica: false,
            };
            c.pendente = None;
            if decidir(st, &id, d).await.is_err() {
                return vec![texto("Essa aprovação já não estava mais pendente.")];
            }
            st.execucoes.get(&id).map(|e| e.value().clone())
        }
        Some(Pendente::Pergunta(id, pedido)) => {
            if !eu.pode_executar() || tenant_da_execucao(st, &id).as_deref() != Some(&eu.tenant) {
                return vec![texto(format!(
                    "{} não pode responder por esta execução.",
                    eu.dono
                ))];
            }
            let d = Decisao {
                aprovar: true,
                motivo: None,
                quem: Some(eu.dono.clone()),
                resposta: Some(msg.to_string()),
                valor_usd: None,
                pedido,
                automatica: false,
            };
            c.pendente = None;
            if decidir(st, &id, d).await.is_err() {
                return vec![texto("Essa pergunta já não estava mais pendente.")];
            }
            st.execucoes.get(&id).map(|e| e.value().clone())
        }
        None => {
            if !eu.pode_executar() {
                return vec![texto(format!(
                    "{} não tem papel para começar tarefas (precisa de operador ou admin).",
                    eu.dono
                ))];
            }
            // F89.12: "anota isso" vai para o caderno, sem gastar o modelo.
            if let Some(p) = crate::cerebro_anotar::pedido(msg) {
                let resposta = crate::cerebro_anotar::responder(
                    &st.areas.cadernos,
                    &eu.tenant,
                    uuid::Uuid::new_v4().to_string(),
                    canal,
                    p,
                    crate::cerebro_anotar::ultima(&c.historico),
                )
                .await;
                return vec![texto(resposta)];
            }
            let inicio = Inicio {
                vaga: crate::cotas::Vaga::Pessoa,
                profundidade_evento: 0,
                tarefa: msg.to_string(),
                historico: c.historico.clone(),
                conversa_id: Some(chave.to_string()),
                limites: Default::default(),
                id: None,
                pai: None,
                anexos: Vec::new(),
                quem: eu.clone(),
                sistema: None,
                cliente: Default::default(),
                modo: None,
                escolha: Default::default(),
                fim: Default::default(),
            };
            match iniciar(st, bot, inicio).await {
                Ok((_, e)) => {
                    c.historico.push(Mensagem::Usuario {
                        partes: vec![Parte::texto(msg)],
                    });
                    Some(e)
                }
                Err(r) => {
                    let corpo = axum::body::to_bytes(r.into_body(), 64 * 1024)
                        .await
                        .ok()
                        .and_then(|b| serde_json::from_slice::<Value>(&b).ok());
                    let d = corpo
                        .as_ref()
                        .and_then(|v| v["detail"].as_str())
                        .unwrap_or("erro ao começar");
                    return vec![texto(format!("Não consegui começar: {d}"))];
                }
            }
        }
    };
    let Some(entrada) = entrada else {
        return vec![texto("Não achei a execução desta conversa.")];
    };
    if let Ok(id) = entrada.execucao.lock().map(|x| x.id.clone()) {
        st.areas
            .canais
            .rodando
            .insert(chave.to_string(), (id.clone(), quem.to_string()));
        // A execução ainda preparava quando a segunda mensagem chegou: se ela é da
        // mesma pessoa e tem número maior, esta se cancela pelo mesmo caminho.
        let ultima = st
            .areas
            .canais
            .chegadas
            .get(chave)
            .map(|v| v.value().clone());
        if chegou_outra_depois(quem, numero, ultima.as_ref()) {
            cancelar_por_preempcao(st, &id);
        }
    }
    // Dá tempo de a retomada sair de "aguardando" antes de esperar de novo.
    tokio::time::sleep(Duration::from_millis(20)).await;
    // Um subagente esperando alguém também para aqui (B7): o pedido vai para o canal.
    let e = esperar_fim_na_arvore(st, &entrada, ESPERA).await;
    st.areas
        .canais
        .rodando
        .remove_if(chave, |_, (id, _)| *id == e.id);
    if st.areas.canais.preemptadas.remove(&e.id).is_some() {
        // Uma mensagem nova tomou o lugar desta: quem responde é a nova.
        return Vec::new();
    }
    // F61.3: o Telegram, o Discord (com token do bot) e o webhook de saída têm entregador;
    // se a resposta final não sair agora (ou a execução passar do tempo de espera), ele manda
    // de novo.
    if entrega_ligada(st, canal)
        && matches!(
            e.estado,
            EstadoExecucao::Concluida
                | EstadoExecucao::Falhou
                | EstadoExecucao::Rodando
                | EstadoExecucao::Pendente
        )
    {
        crate::nao_lidas::anotar_canal(&e.id, canal, conversa);
    }
    let respostas = match e.estado {
        EstadoExecucao::Concluida => {
            let r = e.resposta.clone().unwrap_or_default();
            let direta = crate::ajustes::ler_ou_padrao().resposta_direta;
            let r = if direta { sem_cerimonia(r) } else { r };
            c.historico.push(Mensagem::Assistente {
                partes: vec![Parte::texto(r.clone())],
                chamadas: vec![],
            });
            let n = c.historico.len();
            if n > MAX_HISTORICO {
                c.historico.drain(..n - MAX_HISTORICO);
            }
            let r = if r.trim().is_empty() || Resolvedor::padrao().extrair(&r).is_some() {
                r
            } else if let Some(linha) = linha_de_retomada(&e.passos) {
                com_linha_de_retomada(&r, &linha)
            } else {
                r
            };
            vec![texto(if r.trim().is_empty() {
                "(sem resposta)".into()
            } else {
                // F85.8: o canal não desenha a tela ao vivo.
                zylos_telas::so_texto::em_texto(&r)
            })]
        }
        EstadoExecucao::AguardandoAprovacao | EstadoExecucao::Travada => {
            let pedido = e.pedido.as_ref().map(|p| p.id.clone());
            c.pendente = Some(Pendente::Aprovacao(e.id.clone(), pedido.clone()));
            let texto = match (&e.trava, &e.pedido) {
                (Some(_), Some(p)) => format!("{}. {}", p.titulo, p.detalhe),
                _ => format!("Posso fazer isto?\n{}", resumo_chamadas(&e)),
            };
            vec![Resposta::Aprovacao {
                texto,
                execucao_id: e.id.clone(),
                pedido,
            }]
        }
        EstadoExecucao::AguardandoResposta => {
            use zylos_agente::pedidos::TipoPedido;
            // F35.3: segredo não se digita num canal de mensagens (fica no histórico do
            // Telegram); a pessoa abre o cockpit.
            if let Some(p) = e.pedido.as_ref().filter(|p| p.tipo == TipoPedido::Segredo) {
                return vec![texto(format!(
                    "{}. Por segurança, digite o segredo no cockpit do zylos, não aqui.",
                    p.titulo
                ))];
            }
            let (pergunta, opcoes) = match e.pedido.as_ref() {
                Some(p) if p.tipo != TipoPedido::Perguntar => (
                    if p.detalhe.is_empty() {
                        p.titulo.clone()
                    } else {
                        format!("{}: {}", p.titulo, p.detalhe)
                    },
                    p.opcoes.clone(),
                ),
                _ => {
                    let p = e
                        .pendentes
                        .iter()
                        .find(|c| c.nome == zylos_ferramentas::PERGUNTA);
                    (
                        p.and_then(|c| c.argumentos["pergunta"].as_str())
                            .unwrap_or("Preciso de uma resposta.")
                            .to_string(),
                        p.and_then(|c| c.argumentos["opcoes"].as_array())
                            .map(|l| {
                                l.iter()
                                    .filter_map(|o| o.as_str().map(str::to_string))
                                    .collect()
                            })
                            .unwrap_or_default(),
                    )
                }
            };
            c.pendente = Some(Pendente::Pergunta(
                e.id.clone(),
                e.pedido.as_ref().map(|p| p.id.clone()),
            ));
            vec![Resposta::Pergunta {
                texto: tela::marcar(&pergunta).into_owned(),
                opcoes: opcoes
                    .iter()
                    .map(|o| tela::marcar(o).into_owned())
                    .collect(),
            }]
        }
        // Com resumo parcial (B6), ele já começa dizendo por que não terminou.
        EstadoExecucao::Falhou | EstadoExecucao::Cancelada => match e.resposta.as_deref() {
            Some(r) if r.starts_with("Não terminei") => vec![texto(r.to_string())],
            _ => vec![texto(format!(
                "Não deu: {}",
                e.erro
                    .clone()
                    .unwrap_or_else(|| format!("{:?}", e.motivo_fim))
            ))],
        },
        EstadoExecucao::Rodando | EstadoExecucao::Pendente => vec![texto(
            "Ainda estou trabalhando nisso; acompanhe pelo cockpit.",
        )],
    };
    sem_segredos(st, &e.id, respostas)
}

/// F72.3: o canal também não mostra os segredos que esta execução conhece (os do processo e os
/// do cofre do tenant).
fn sem_segredos(st: &ExecucoesState, id: &str, mut respostas: Vec<Resposta>) -> Vec<Resposta> {
    let Some(segredos) = st.execucoes.get(id).map(|e| e.value().segredos()) else {
        return respostas;
    };
    for r in &mut respostas {
        let texto = match r {
            Resposta::Texto { texto }
            | Resposta::Aprovacao { texto, .. }
            | Resposta::Pergunta { texto, .. }
            | Resposta::PedidoPr { texto, .. } => texto,
        };
        if let Some(limpo) = zylos_egress::redator_fluxo::esconder(texto, &segredos) {
            *texto = limpo;
        }
    }
    respostas
}

const SEM_VINCULO: &str = "Esta conta ainda não está ligada a ninguém no zylos. No cockpit ou no \
app, aba Tokens, toque em \"Vincular Telegram\" (ou rode `zylos canais vincular`) e mande aqui: \
/vincular CÓDIGO";

/// O tenant de uma execução em memória.
fn tenant_da_execucao(st: &ExecucoesState, id: &str) -> Option<String> {
    let e = st.execucoes.get(id)?;
    let x = e.value().execucao.lock().ok()?;
    Some(x.tenant.clone())
}

/// `/orientar texto` num canal: a orientação entra na execução em andamento desta conversa.
async fn orientar_pelo_canal(
    st: &ExecucoesState,
    chave: &str,
    canal: &str,
    quem: &str,
    texto: &str,
) -> String {
    if texto.is_empty() {
        return "Escreva a orientação depois de /orientar.".into();
    }
    let v = st.seguranca.vinculos.clone();
    let (c, q) = (canal.to_string(), quem.to_string());
    let Some(vinculo) = tokio::task::spawn_blocking(move || v.de(&c, &q))
        .await
        .ok()
        .flatten()
    else {
        return SEM_VINCULO.into();
    };
    let eu = vinculo.identidade();
    let Some(id) = st
        .areas
        .canais
        .rodando
        .get(chave)
        .map(|v| v.value().0.clone())
    else {
        return "Não há tarefa rodando nesta conversa.".into();
    };
    if !eu.pode_executar() || tenant_da_execucao(st, &id).as_deref() != Some(&eu.tenant) {
        return format!("{} não pode orientar esta tarefa.", eu.dono);
    }
    let texto: String = texto.chars().take(4000).collect();
    let entregue = st
        .execucoes
        .get(&id)
        .map(|e| e.value().clone())
        .is_some_and(|e| {
            e.orientar(&format!("{} (pelo {canal}): {texto}", eu.dono))
                .is_some()
        });
    if entregue {
        "Mandei a orientação; ela entra antes do próximo passo.".into()
    } else {
        "A tarefa desta conversa já terminou.".into()
    }
}

/// `/vincular CÓDIGO` num canal.
async fn vincular(st: &ExecucoesState, canal: &str, quem: &str, codigo: &str) -> String {
    if codigo.is_empty() {
        return "Mande /vincular seguido do código que o zylos mostrou.".into();
    }
    let v = st.seguranca.vinculos.clone();
    let (canal, quem, codigo) = (canal.to_string(), quem.to_string(), codigo.to_string());
    match tokio::task::spawn_blocking(move || v.vincular(&codigo, &canal, &quem)).await {
        Ok(Ok(Some(vin))) => format!(
            "Pronto: esta conta agora age como {} (tenant {}).",
            vin.dono, vin.tenant
        ),
        Ok(Ok(None)) => "Código errado ou vencido. Gere outro no zylos.".into(),
        Ok(Err(e)) => {
            tracing::error!(erro = %e, "vínculo de canal falhou");
            "Não consegui vincular agora; tente de novo.".into()
        }
        Err(e) => {
            tracing::error!(erro = %e, "vínculo de canal falhou");
            "Não consegui vincular agora; tente de novo.".into()
        }
    }
}

/// Um botão "Aprovar"/"Recusar" apertado: só vale para a aprovação que ele mostrava. Um botão
/// de uma mensagem antiga não decide a aprovação que estiver pendente agora.
pub async fn receber_botao(
    st: &ExecucoesState,
    canal: &str,
    conversa: &str,
    bot: &str,
    quem: &str,
    aprovar: bool,
    execucao: &str,
) -> Vec<Resposta> {
    let chave = format!("{canal}:{conversa}");
    let atual = match st
        .areas
        .canais
        .conversas
        .get(&chave)
        .map(|c| c.value().clone())
    {
        Some(c) => c.lock().await.pendente.clone(),
        None => None,
    };
    match atual {
        Some(Pendente::Aprovacao(id, pedido))
            // O botão leva o começo do id do pedido; sem pedido, o da execução.
            if !execucao.is_empty()
                && pedido.as_deref().unwrap_or(&id).starts_with(execucao) =>
        {
            receber(
                st,
                canal,
                conversa,
                bot,
                quem,
                if aprovar { "sim" } else { "não" },
            )
            .await
        }
        _ => vec![texto(
            "Esse botão é de um pedido que já passou. Responda ao pedido mais recente.",
        )],
    }
}

pub fn rotas() -> Router<ExecucoesState> {
    Router::new().route("/canais/webhook/:bot", post(post_webhook))
}

/// Chave da conversa do webhook: `webhook/{canal}/{bot}:{conversa}`, cada parte codificada.
/// Assim o corpo não alcança a conversa de um canal nativo nem mistura bots (F34.15).
fn chave_do_webhook(canal: &str, bot: &str, conversa: &str) -> String {
    let parte = |t: &str| url::form_urlencoded::byte_serialize(t.as_bytes()).collect::<String>();
    format!(
        "webhook/{}/{}:{}",
        parte(canal),
        parte(bot),
        parte(conversa)
    )
}

/// Nome do canal que o webhook pode usar: o do corpo, para manter os vínculos já feitos. O
/// de um canal nativo vira `webhook:telegram`, para não herdar o vínculo de outra pessoa.
pub(crate) fn canal_do_webhook(canal: &str) -> String {
    let nome = canal.trim().to_lowercase();
    match nome.as_str() {
        "telegram" | "discord" | "whatsapp" => format!("webhook:{nome}"),
        _ => canal.to_string(),
    }
}

async fn post_webhook(
    State(st): State<ExecucoesState>,
    _quem: IdentidadeAdmin,
    Path(bot): Path<String>,
    cab: HeaderMap,
    Json(v): Json<Value>,
) -> Response {
    let Some(segredo) = crate::bots_api::ambiente("ZYLOS_CANAIS_SEGREDO").filter(|s| s.len() >= 16)
    else {
        return problema_simples(
            StatusCode::NOT_FOUND,
            "canal-desligado",
            "Webhook de canais desligado",
            "defina ZYLOS_CANAIS_SEGREDO (16 caracteres ou mais) para ligar".into(),
        );
    };
    let veio = cab
        .get("x-zylos-segredo")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("");
    if !crate::tempo_constante::iguais(veio.as_bytes(), segredo.as_bytes()) {
        return problema_simples(
            StatusCode::UNAUTHORIZED,
            "segredo-errado",
            "Segredo errado",
            "cabeçalho x-zylos-segredo ausente ou errado".into(),
        );
    }
    let (Some(conversa), Some(msg)) = (v["conversa"].as_str(), v["texto"].as_str()) else {
        return problema_simples(
            StatusCode::UNPROCESSABLE_ENTITY,
            "pedido-invalido",
            "Pedido inválido",
            "mande {conversa, texto}".into(),
        );
    };
    let quem = v["quem"].as_str().unwrap_or(conversa);
    let canal = v["canal"].as_str().unwrap_or("webhook");
    if canal.chars().count() > 32 || conversa.chars().count() > 200 {
        return problema_simples(
            StatusCode::UNPROCESSABLE_ENTITY,
            "pedido-invalido",
            "Pedido inválido",
            "canal até 32 caracteres e conversa até 200".into(),
        );
    }
    let chave = chave_do_webhook(canal, &bot, conversa);
    let canal = canal_do_webhook(canal);
    let aberta = crate::mensagens_abertas::abrir(&canal, conversa);
    let r = receber_com_chave(&st, &canal, conversa, &bot, quem, msg, &chave).await;
    crate::mensagens_abertas::fechar(&aberta);
    Json(json!({"respostas": r})).into_response()
}

/// Configuração do Telegram.
#[derive(Clone)]
pub struct Telegram {
    pub token: String,
    pub bot: String,
    /// `None` = todos os chats.
    pub chats: Option<Vec<i64>>,
    pub api: String,
}

impl std::fmt::Debug for Telegram {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Telegram")
            .field("bot", &self.bot)
            .field("chats", &self.chats)
            .finish_non_exhaustive()
    }
}

impl Telegram {
    /// Do ambiente. Sem `ZYLOS_TELEGRAM_CHATS` não liga: um bot aberto a qualquer pessoa
    /// precisa de `*` explícito.
    pub fn do_ambiente() -> Option<Self> {
        let v = |k: &str| {
            crate::bots_api::ambiente(k)
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        };
        let token = v("ZYLOS_TELEGRAM_TOKEN")?;
        let bot = v("ZYLOS_TELEGRAM_BOT")?;
        let chats = match v("ZYLOS_TELEGRAM_CHATS") {
            None => {
                tracing::warn!(
                    "ZYLOS_TELEGRAM_CHATS vazio: o Telegram fica desligado (use * para todos)"
                );
                return None;
            }
            Some(s) if s == "*" => None,
            Some(s) => Some(s.split(',').filter_map(|x| x.trim().parse().ok()).collect()),
        };
        Some(Telegram {
            token,
            bot,
            chats,
            api: v("ZYLOS_TELEGRAM_API").unwrap_or_else(|| "https://api.telegram.org".into()),
        })
    }

    fn url(&self, metodo: &str) -> String {
        format!(
            "{}/bot{}/{metodo}",
            self.api.trim_end_matches('/'),
            self.token
        )
    }
}

/// Grava o recibo de saída antes do envio. Retorna erro em texto se bloqueado.
fn recibo(url: &str, corpo: &[u8], chave: &str) -> std::result::Result<(), String> {
    use zylos_egress::recibo::{self, Consentimento, Destino, TipoDestino};
    let destino = Destino::de_url(TipoDestino::Conector, url);
    let consentimento = Consentimento::Configuracao {
        chave: chave.into(),
    };
    recibo::registrar(&destino, corpo, consentimento)
        .map(|_| ())
        .map_err(|b| format!("saída bloqueada antes do envio: {b:?}"))
}

/// Partes de até 4000 caracteres (o Telegram aceita 4096).
/// Parte em pedaços de 4000 caracteres, já limpo para a tela (F58.5: ANSI, controles, bidi).
fn partir(t: &str) -> Vec<String> {
    // F65.8: o que vai ao Telegram sai da versão mascarada (chaves, segredos do cofre e hash
    // deles).
    let cs: Vec<char> =
        zylos_egress::tela::limpar(&zylos_egress::publicar::limpo(&limpar_marcacao(t)))
            .chars()
            .collect();
    cs.chunks(4000).map(|c| c.iter().collect()).collect()
}

/// Blocos de chamada de ferramenta que o modelo às vezes deixa vazar no texto (F65.7c).
const MARCACOES: [(&str, &str); 6] = [
    ("<tool_call>", "</tool_call>"),
    ("<function_calls>", "</function_calls>"),
    ("<function_call>", "</function_call>"),
    ("<tool_use>", "</tool_use>"),
    ("<|tool_calls_section_begin|>", "<|tool_calls_section_end|>"),
    ("<|tool_call_begin|>", "<|tool_call_end|>"),
];

/// Tira do texto os blocos de [`MARCACOES`] (sem fechamento: até o fim) e as linhas que
/// começam com `[TOOL_CALLS]`.
fn limpar_marcacao(t: &str) -> String {
    let mut s = t.to_string();
    for (abre, fecha) in MARCACOES {
        while let Some(i) = s.find(abre) {
            let fim = s[i + abre.len()..]
                .find(fecha)
                .map_or(s.len(), |j| i + abre.len() + j + fecha.len());
            s.replace_range(i..fim, "");
        }
    }
    let linhas: Vec<&str> = s
        .lines()
        .filter(|l| !l.trim_start().starts_with("[TOOL_CALLS]"))
        .collect();
    let mut limpo = linhas.join("\n");
    while limpo.contains("\n\n\n") {
        limpo = limpo.replace("\n\n\n", "\n\n");
    }
    limpo.trim().to_string()
}

/// Quanto esperar antes de mandar de novo: só quando o Telegram garante que não entregou
/// (429 com `retry_after`). Erro 5xx ou de rede é ambíguo: a mensagem pode ter chegado, então
/// não reenvia (F65.7b).
fn reenviar_em(status: u16, corpo: &Value) -> Option<Duration> {
    let segundos = corpo["parameters"]["retry_after"].as_u64()?;
    (status == 429).then(|| Duration::from_secs(segundos.clamp(1, 60)))
}

/// Posta no Telegram; com 429 espera o `retry_after` e tenta de novo (até 3 vezes).
/// `true` se o Telegram aceitou.
async fn postar(cli: &reqwest::Client, url: &str, bytes: Vec<u8>) -> bool {
    for _ in 0..3 {
        let r = cli
            .post(url)
            .header("content-type", "application/json")
            .body(bytes.clone())
            .send()
            .await;
        let r = match r {
            Ok(r) => r,
            Err(e) => {
                tracing::warn!(erro = %e.without_url(), "telegram: sendMessage falhou (sem reenviar)");
                return false;
            }
        };
        let status = r.status();
        if status.is_success() {
            return true;
        }
        let corpo: Value = r.json().await.unwrap_or(Value::Null);
        match reenviar_em(status.as_u16(), &corpo) {
            Some(espera) => tokio::time::sleep(espera).await,
            None => {
                tracing::warn!(status = %status, "telegram: sendMessage recusado");
                return false;
            }
        }
    }
    false
}

/// Manda um texto simples num chat (o SOAR usa para avisar). `true` se o Telegram aceitou.
pub(crate) async fn enviar_texto(
    cli: &reqwest::Client,
    tg: &Telegram,
    chat: i64,
    texto: &str,
) -> bool {
    let mut ok = true;
    for parte in partir(texto) {
        let corpo = serde_json::json!({"chat_id": chat, "text": parte});
        let url = tg.url("sendMessage");
        let bytes = match serde_json::to_vec(&corpo) {
            Ok(b) => b,
            Err(e) => {
                tracing::warn!(erro = %e, "telegram: falha ao serializar corpo");
                ok = false;
                continue;
            }
        };
        if let Err(e) = recibo(&url, &bytes, "canal:telegram") {
            tracing::warn!(erro = %e, "telegram: sendMessage bloqueado");
            ok = false;
            continue;
        }
        ok &= postar(cli, &url, bytes).await;
    }
    ok
}

async fn enviar(cli: &reqwest::Client, tg: &Telegram, chat: i64, r: &Resposta) -> bool {
    enviar_com(cli, tg, chat, r, None).await
}

/// Como [`enviar`]; um texto com `lida` (id da execução) leva o botão "✓ Lida" (F61.3).
/// `true` se o Telegram aceitou todas as partes.
async fn enviar_com(
    cli: &reqwest::Client,
    tg: &Telegram,
    chat: i64,
    r: &Resposta,
    lida: Option<&str>,
) -> bool {
    let (t, teclado) = match r {
        Resposta::Texto { texto } => (
            texto.clone(),
            lida.map(|id| {
                json!({"inline_keyboard": [[
                    {"text": "✓ Lida", "callback_data": format!("{BOTAO_LIDA}{id}")}
                ]]})
            }),
        ),
        Resposta::Aprovacao {
            texto,
            execucao_id,
            pedido,
        } => {
            let id = id_do_botao(execucao_id, pedido.as_deref());
            (
                texto.clone(),
                Some(json!({"inline_keyboard": [[
                    {"text": "Aprovar", "callback_data": format!("sim:{id}")},
                    {"text": "Recusar", "callback_data": format!("nao:{id}")}
                ]]})),
            )
        }
        Resposta::PedidoPr { texto, numero, sha } => (
            texto.clone(),
            Some(json!({"inline_keyboard": [[
                {"text": "Pode entrar", "callback_data": format!("prsim:{numero}:{sha}")},
                {"text": "Agora não", "callback_data": format!("prnao:{numero}")}
            ]]})),
        ),
        Resposta::Pergunta { texto, opcoes } => (
            texto.clone(),
            (!opcoes.is_empty()).then(|| {
                json!({"keyboard": opcoes.iter().map(|o| vec![json!({"text": o})]).collect::<Vec<_>>(),
                       "one_time_keyboard": true, "resize_keyboard": true})
            }),
        ),
    };
    let partes = partir(&t);
    let n = partes.len();
    let mut chegou = true;
    for (i, p) in partes.into_iter().enumerate() {
        let mut corpo = json!({"chat_id": chat, "text": p});
        if i + 1 == n {
            if let Some(k) = &teclado {
                corpo["reply_markup"] = k.clone();
            }
        }
        let url = tg.url("sendMessage");
        let bytes = match serde_json::to_vec(&corpo) {
            Ok(b) => b,
            Err(e) => {
                tracing::warn!(erro = %e, "telegram: falha ao serializar corpo");
                chegou = false;
                continue;
            }
        };
        if let Err(e) = recibo(&url, &bytes, "canal:telegram") {
            tracing::warn!(erro = %e, "telegram: sendMessage bloqueado");
            chegou = false;
            continue;
        }
        if !postar(cli, &url, bytes).await {
            chegou = false;
        }
    }
    chegou
}

/// Onde fica o último `update_id` tratado deste bot (só letras, números, `-` e `_` no nome).
fn arquivo_offset(bot: &str) -> std::path::PathBuf {
    let nome: String = bot
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        .collect();
    crate::dados::caminho(&format!("telegram-{nome}.offset"))
}

/// O offset gravado; sem arquivo ou ilegível, 0 (o Telegram devolve o que não foi confirmado).
fn ler_offset(arquivo: &std::path::Path) -> i64 {
    std::fs::read_to_string(arquivo)
        .ok()
        .and_then(|t| t.trim().parse().ok())
        .unwrap_or(0)
}

fn gravar_offset(arquivo: &std::path::Path, offset: i64) {
    if let Some(pai) = arquivo.parent() {
        let _ = std::fs::create_dir_all(pai);
    }
    if let Err(e) =
        zylos_pensar::escrita_segura::gravar_atomico(arquivo, offset.to_string().as_bytes(), 5)
    {
        tracing::warn!("telegram: não gravei o offset: {e}");
    }
}

/// `callback_data` do botão "✓ Lida": `lida:<id da execução>`.
const BOTAO_LIDA: &str = "lida:";

/// Manda as respostas; a última, se for texto e houver resultado anotado desta conversa,
/// leva o botão "✓ Lida" e conta como entregue (ou fica para o entregador).
/// `true` se a resposta chegou, ou se o entregador das não lidas ficou de mandar de novo.
async fn enviar_respostas(
    cli: &reqwest::Client,
    tg: &Telegram,
    chat: i64,
    respostas: &[Resposta],
) -> bool {
    let mut ok = true;
    let n = respostas.len();
    let ultima_texto = matches!(respostas.last(), Some(Resposta::Texto { .. }));
    let lida = ultima_texto
        .then(|| crate::nao_lidas::a_entregar_na_conversa("telegram", &chat.to_string()))
        .flatten();
    for (i, r) in respostas.iter().enumerate() {
        let id = lida.as_deref().filter(|_| i + 1 == n);
        let chegou = enviar_com(cli, tg, chat, r, id).await;
        match id {
            Some(id) => crate::nao_lidas::entrega(id, chegou),
            None => ok &= chegou,
        }
    }
    ok
}

/// F61.3: de minuto em minuto, manda de novo ao Telegram os resultados que não chegaram.
fn ligar_entregador(tg: Telegram) {
    tokio::spawn(async move {
        let cli = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .unwrap_or_default();
        loop {
            tokio::time::sleep(Duration::from_secs(60)).await;
            for (id, item) in crate::nao_lidas::para_entregar("telegram") {
                let Some(chat) = item
                    .canal
                    .as_ref()
                    .and_then(|c| c.conversa.parse::<i64>().ok())
                else {
                    continue;
                };
                if tg.chats.as_ref().is_some_and(|ok| !ok.contains(&chat)) {
                    continue;
                }
                let r = Resposta::Texto {
                    texto: format!("Resultado pronto ({}):\n\n{}", item.tarefa, item.texto),
                };
                let chegou = enviar_com(&cli, &tg, chat, &r, Some(&id)).await;
                crate::nao_lidas::entrega(&id, chegou);
            }
        }
    });
}

/// "Anota aí: ..." no Telegram (F89.12): o chat e a resposta. `None`: não é um recado completo, e
/// a mensagem segue o caminho de sempre.
async fn anotar_do_telegram(
    st: &ExecucoesState,
    tg: &Telegram,
    u: &Value,
) -> Option<(i64, String)> {
    let m = &u["message"];
    let chat = m["chat"]["id"].as_i64()?;
    if tg.chats.as_ref().is_some_and(|ok| !ok.contains(&chat)) {
        return None;
    }
    let pedido = crate::cerebro_anotar::pedido(m["text"].as_str()?)?;
    // "Anota isso" respondendo a uma mensagem: é ela.
    let citada = m["reply_to_message"]["text"].as_str().map(str::to_string);
    if pedido.texto.is_none() && citada.is_none() {
        return None;
    }
    let (v, quem) = (st.seguranca.vinculos.clone(), m["from"]["id"].to_string());
    let eu = tokio::task::spawn_blocking(move || v.de("telegram", &quem))
        .await
        .ok()??
        .identidade();
    if !eu.pode_executar() {
        return None;
    }
    let chave = format!("telegram:{}:{}", tg.bot, u["update_id"]);
    let cadernos = &st.areas.cadernos;
    let resposta =
        crate::cerebro_anotar::responder(cadernos, &eu.tenant, chave, "telegram", pedido, citada)
            .await;
    Some((chat, resposta))
}

/// Liga o Telegram por long polling. Roda até o processo acabar. O primeiro Telegram
/// ligado também recebe os cartões dos projetos (F31 31.5).
pub fn telegram(st: ExecucoesState, tg: Telegram) -> tokio::task::JoinHandle<()> {
    let _ = st.areas.canais.telegram.set(tg.clone());
    tokio::spawn(async move {
        let cli = reqwest::Client::builder()
            .timeout(Duration::from_secs(60))
            .build()
            .unwrap_or_default();
        // F65.7a: até onde já leu fica gravado; antes vivia só na memória e uma queda no meio
        // de um lote fazia o bot responder de novo ao reiniciar.
        let arquivo = arquivo_offset(&tg.bot);
        let mut offset: i64 = ler_offset(&arquivo);
        tracing::info!(bot = %tg.bot, offset, "telegram ligado");
        loop {
            let r = cli
                .get(tg.url("getUpdates"))
                .query(&[("timeout", "30"), ("offset", &offset.to_string())])
                .send()
                .await;
            let v: Value = match r {
                Ok(r) => r.json().await.unwrap_or(Value::Null),
                Err(e) => {
                    tracing::warn!(erro = %e.without_url(), "telegram: getUpdates falhou");
                    tokio::time::sleep(Duration::from_secs(5)).await;
                    continue;
                }
            };
            let lista = v["result"].as_array().cloned().unwrap_or_default();
            if lista.is_empty() && v["ok"] != true {
                tokio::time::sleep(Duration::from_secs(2)).await;
            }
            for u in lista {
                // Antes de marcar como lida: depois de uma queda aqui, o Telegram manda de novo, e
                // a chave não deixa anotar duas vezes.
                let anotado = anotar_do_telegram(&st, &tg, &u).await;
                let proximo = offset.max(u["update_id"].as_i64().unwrap_or(0) + 1);
                if proximo != offset {
                    offset = proximo;
                    gravar_offset(&arquivo, offset);
                }
                if let Some((chat, texto)) = anotado {
                    let (tg, cli) = (tg.clone(), cli.clone());
                    tokio::spawn(async move {
                        enviar(&cli, &tg, chat, &Resposta::Texto { texto }).await;
                    });
                    continue;
                }
                let mut pr_botao = None;
                let mut cartao = None;
                let mut lida = None;
                let (chat, quem, texto, botao) = if let Some(cb) = u.get("callback_query") {
                    let dado = cb["data"].as_str().unwrap_or("");
                    pr_botao = botao_pr(dado);
                    cartao = botao_do_cartao(dado);
                    lida = dado.strip_prefix(BOTAO_LIDA).map(str::to_string);
                    let acq_url = tg.url("answerCallbackQuery");
                    let acq_corpo = json!({"callback_query_id": cb["id"]});
                    if let Ok(acq_bytes) = serde_json::to_vec(&acq_corpo) {
                        match recibo(&acq_url, &acq_bytes, "canal:telegram") {
                            Ok(()) => {
                                let _ = cli
                                    .post(&acq_url)
                                    .header("content-type", "application/json")
                                    .body(acq_bytes)
                                    .send()
                                    .await;
                            }
                            Err(e) => tracing::warn!("telegram: aviso não enviado: {e}"),
                        }
                    }
                    (
                        cb["message"]["chat"]["id"].as_i64(),
                        cb["from"]["id"].to_string(),
                        String::new(),
                        botao(dado),
                    )
                } else {
                    let m = &u["message"];
                    (
                        m["chat"]["id"].as_i64(),
                        m["from"]["id"].to_string(),
                        com_retomada(m),
                        None,
                    )
                };
                let Some(chat) = chat else { continue };
                if let Some(ok) = &tg.chats {
                    if !ok.contains(&chat) {
                        tracing::info!(chat, "telegram: chat fora de ZYLOS_TELEGRAM_CHATS");
                        continue;
                    }
                }
                if let Some(b) = pr_botao {
                    // O sim da fila de PRs só vale de um chat da lista explícita.
                    if tg.chats.is_none() {
                        tracing::info!(chat, "telegram: botão da fila sem ZYLOS_TELEGRAM_CHATS");
                        continue;
                    }
                    let (tg, cli) = (tg.clone(), cli.clone());
                    tokio::spawn(async move {
                        let texto = match b {
                            BotaoPr::Sim { numero, sha } => {
                                crate::prs_api::sim_por_botao(numero, &sha, "telegram").await
                            }
                            BotaoPr::Nao { numero } => crate::prs_api::nao_por_botao(numero).await,
                        };
                        enviar(&cli, &tg, chat, &Resposta::Texto { texto }).await;
                    });
                    continue;
                }
                if let Some(id) = lida {
                    let (tg, cli, st) = (tg.clone(), cli.clone(), st.clone());
                    tokio::spawn(async move {
                        // Só quem está vinculado à dona tira a marca (num grupo, outra
                        // pessoa do chat não).
                        let v = st.seguranca.vinculos.clone();
                        let q = quem.clone();
                        let eu = tokio::task::spawn_blocking(move || v.de("telegram", &q))
                            .await
                            .ok()
                            .flatten()
                            .map(|v| v.identidade());
                        let marcou = eu.is_some_and(|eu| {
                            crate::nao_lidas::lida_na_conversa(
                                &id,
                                "telegram",
                                &chat.to_string(),
                                &eu.tenant,
                                &eu.dono,
                            )
                        });
                        let texto = if marcou {
                            "Marcada como lida."
                        } else {
                            "Nada a marcar: já estava lida ou não é sua."
                        };
                        enviar(
                            &cli,
                            &tg,
                            chat,
                            &Resposta::Texto {
                                texto: texto.into(),
                            },
                        )
                        .await;
                    });
                    continue;
                }
                let (st, tg, cli) = (st.clone(), tg.clone(), cli.clone());
                if let Some((n, o)) = cartao {
                    tokio::spawn(async move {
                        let texto = escolher_pelo_telegram(&st, n, o).await;
                        enviar(&cli, &tg, chat, &Resposta::Texto { texto }).await;
                    });
                    continue;
                }
                tokio::spawn(async move {
                    let sca_url = tg.url("sendChatAction");
                    let sca_corpo = json!({"chat_id": chat, "action": "typing"});
                    if let Ok(sca_bytes) = serde_json::to_vec(&sca_corpo) {
                        match recibo(&sca_url, &sca_bytes, "canal:telegram") {
                            Ok(()) => {
                                let _ = cli
                                    .post(&sca_url)
                                    .header("content-type", "application/json")
                                    .body(sca_bytes)
                                    .send()
                                    .await;
                            }
                            Err(e) => tracing::warn!("telegram: aviso não enviado: {e}"),
                        }
                    }
                    let conversa = chat.to_string();
                    let aberta = crate::mensagens_abertas::abrir("telegram", &conversa);
                    let respostas = match botao {
                        Some((aprovar, id)) => {
                            receber_botao(&st, "telegram", &conversa, &tg.bot, &quem, aprovar, &id)
                                .await
                        }
                        None => receber(&st, "telegram", &conversa, &tg.bot, &quem, &texto).await,
                    };
                    if enviar_respostas(&cli, &tg, chat, &respostas).await {
                        crate::mensagens_abertas::fechar(&aberta);
                    }
                });
            }
        }
    })
}

/// Manda um aviso (sem conversa) aos chats do Telegram listados em `ZYLOS_TELEGRAM_CHATS`.
/// Com `*` (todos) não manda: não há lista de quem recebe. Devolve para quantos chats foi.
pub async fn avisar(texto: &str) -> usize {
    entregar(crate::presenca::Aviso::Texto(texto.to_string())).await
}

/// F37.1: manda um pedido de sim da fila de PRs, com os botões, aos chats listados. Com `*`
/// não manda (não há lista de quem pode aprovar). Devolve para quantos chats foi.
pub async fn avisar_pr(texto: &str, numero: u64, sha: &str) -> usize {
    entregar(crate::presenca::Aviso::Pr {
        texto: texto.to_string(),
        numero,
        sha: sha.to_string(),
    })
    .await
}

/// F56.10: com a pessoa no cockpit, o aviso fica guardado (o liberador manda quando ela sai);
/// conta os chats do mesmo jeito, para quem chamou saber que vai chegar.
async fn entregar(aviso: crate::presenca::Aviso) -> usize {
    let Some(chats) = Telegram::do_ambiente().and_then(|tg| tg.chats) else {
        return 0;
    };
    match crate::presenca::guardar_se_presente(aviso) {
        Some(aviso) => enviar_agora(aviso).await,
        None => chats.len(),
    }
}

/// Manda o aviso já, a todos os chats listados. Devolve para quantos foi.
pub async fn enviar_agora(aviso: crate::presenca::Aviso) -> usize {
    let Some(tg) = Telegram::do_ambiente() else {
        return 0;
    };
    let Some(chats) = tg.chats.clone() else {
        return 0;
    };
    let cli = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .unwrap_or_default();
    let r = match aviso {
        crate::presenca::Aviso::Texto(texto) => Resposta::Texto { texto },
        crate::presenca::Aviso::Pr { texto, numero, sha } => {
            Resposta::PedidoPr { texto, numero, sha }
        }
    };
    for chat in &chats {
        enviar(&cli, &tg, *chat, &r).await;
    }
    chats.len()
}

/// Botão da fila de PRs.
#[derive(Debug, Clone, PartialEq, Eq)]
enum BotaoPr {
    Sim { numero: u64, sha: String },
    Nao { numero: u64 },
}

/// `prsim:<numero>:<sha completo>` ou `prnao:<numero>`. O commit vai inteiro (cabe nos 64
/// bytes do `callback_data`): com um prefixo, um commit forjado com o mesmo começo herdaria o sim.
fn botao_pr(dado: &str) -> Option<BotaoPr> {
    if let Some(resto) = dado.strip_prefix("prsim:") {
        let (n, sha) = resto.split_once(':')?;
        let numero = n.parse().ok()?;
        (sha.len() == 40 && sha.chars().all(|c| c.is_ascii_hexdigit())).then(|| BotaoPr::Sim {
            numero,
            sha: sha.to_string(),
        })
    } else {
        let numero = dado.strip_prefix("prnao:")?.parse().ok()?;
        Some(BotaoPr::Nao { numero })
    }
}

/// O `callback_data` dos botões de aprovação: `sim:<id>` ou `nao:<id>`.
fn botao(dado: &str) -> Option<(bool, String)> {
    let (lado, id) = dado.split_once(':')?;
    let aprovar = match lado {
        "sim" => true,
        "nao" => false,
        _ => return None,
    };
    Some((aprovar, id.to_string()))
}

/// F61.3: se o canal tem como mandar de novo um resultado não lido. WhatsApp fica de fora
/// (a parte da Meta espera o celular, F29).
fn entrega_ligada(st: &ExecucoesState, canal: &str) -> bool {
    match canal {
        "telegram" => true,
        "discord" => st
            .areas
            .canais
            .nativos
            .discord
            .as_ref()
            .is_some_and(|d| d.token_bot.is_some()),
        "whatsapp" => false,
        _ => webhook_saida().is_some(),
    }
}

/// Webhook de saída (F61.3): `ZYLOS_CANAIS_WEBHOOK_SAIDA` (http ou https), assinado com
/// `ZYLOS_CANAIS_SEGREDO`. `(url, segredo)`.
pub fn webhook_saida() -> Option<(String, String)> {
    let url = crate::bots_api::ambiente("ZYLOS_CANAIS_WEBHOOK_SAIDA")
        .map(|s| s.trim().to_string())
        .filter(|u| u.starts_with("https://") || u.starts_with("http://"))?;
    let segredo = crate::bots_api::ambiente("ZYLOS_CANAIS_SEGREDO").filter(|s| s.len() >= 16)?;
    Some((url, segredo))
}

/// `sha256=<hex>`: HMAC-SHA256 do corpo com o segredo, no cabeçalho `x-zylos-assinatura`.
pub fn assinar(segredo: &str, corpo: &[u8]) -> String {
    use hmac::{Hmac, Mac};
    let mut m = <Hmac<sha2::Sha256> as Mac>::new_from_slice(segredo.as_bytes())
        .expect("HMAC aceita chave de qualquer tamanho");
    m.update(corpo);
    format!("sha256={}", hex::encode(m.finalize().into_bytes()))
}

/// Manda um resultado não lido ao webhook de saída: `POST {tipo: "resultado", canal,
/// conversa, execucao, tarefa, estado, texto}`. `true` com resposta 2xx.
pub async fn entregar_webhook(
    cli: &reqwest::Client,
    (url, segredo): (&str, &str),
    id: &str,
    item: &crate::nao_lidas::Item,
) -> bool {
    let Some(c) = item.canal.as_ref() else {
        return false;
    };
    let corpo = json!({
        "tipo": "resultado",
        "canal": c.canal,
        "conversa": c.conversa,
        "execucao": id,
        "tarefa": item.tarefa,
        "estado": item.estado,
        "texto": item.texto,
    });
    let Ok(bytes) = serde_json::to_vec(&corpo) else {
        return false;
    };
    if let Err(e) = recibo(url, &bytes, "canal:webhook") {
        tracing::warn!("{e}");
        return false;
    }
    cli.post(url)
        .header("content-type", "application/json")
        .header("x-zylos-assinatura", assinar(segredo, &bytes))
        .body(bytes)
        .send()
        .await
        .is_ok_and(|r| r.status().is_success())
}

/// Entregador do Discord e do webhook de saída: a cada minuto, o que está pronto e ainda não
/// chegou (mesmas regras do Telegram: espera crescente, desiste em 24 h).
fn ligar_entregador_outros(st: ExecucoesState) {
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(60)).await;
            for (id, item) in crate::nao_lidas::para_entregar_fora_do_telegram() {
                let Some(c) = item.canal.as_ref() else {
                    continue;
                };
                let texto = format!("Resultado pronto ({}):\n\n{}", item.tarefa, item.texto);
                let chegou = match c.canal.as_str() {
                    "discord" => match st.areas.canais.nativos.discord.as_ref() {
                        Some(dc) => {
                            crate::canais_nativos::entregar_discord(
                                &st.cliente,
                                dc,
                                &c.conversa,
                                &texto,
                            )
                            .await
                        }
                        None => continue,
                    },
                    "whatsapp" => continue,
                    _ => match webhook_saida() {
                        Some((url, segredo)) => {
                            entregar_webhook(&st.cliente, (&url, &segredo), &id, &item).await
                        }
                        None => continue,
                    },
                };
                crate::nao_lidas::entrega(&id, chegou);
            }
        }
    });
}

/// Liga os canais configurados no ambiente.
pub fn ligar(st: &ExecucoesState) {
    let discord_com_token = st
        .areas
        .canais
        .nativos
        .discord
        .as_ref()
        .is_some_and(|d| d.token_bot.is_some());
    if discord_com_token || webhook_saida().is_some() {
        ligar_entregador_outros(st.clone());
    }
    if let Some(tg) = Telegram::do_ambiente() {
        telegram(st.clone(), tg.clone());
        ligar_entregador(tg);
        // F56.10: os avisos guardados enquanto a pessoa estava no cockpit.
        crate::presenca::ligar_liberador(|aviso| async move {
            enviar_agora(aviso).await;
        });
    }
}

/// Texto e teclado do cartão no Telegram: um botão por opção, a recomendada com ★.
fn mensagem_do_cartao(
    projeto: &str,
    c: &zylos_empresa::projeto::Cartao,
    numero: u64,
) -> (String, Value) {
    let mut t = format!("Projeto {projeto}: {}", c.pergunta);
    if let Some(o) = c.opcoes.get(c.recomendada) {
        t.push_str(&format!("\n\nRecomendada: {}", o.rotulo));
        if !c.motivo.is_empty() {
            t.push_str(&format!(" ({})", c.motivo));
        }
    }
    for o in &c.opcoes {
        if !o.consequencia.is_empty() {
            t.push_str(&format!("\n• {}: {}", o.rotulo, o.consequencia));
        }
    }
    if c.sem_volta {
        t.push_str("\n\nO trabalho espera a sua escolha.");
    }
    let linhas: Vec<Vec<Value>> = c
        .opcoes
        .iter()
        .enumerate()
        .map(|(i, o)| {
            let rotulo = if i == c.recomendada {
                format!("★ {}", o.rotulo)
            } else {
                o.rotulo.clone()
            };
            vec![json!({"text": rotulo, "callback_data": format!("c:{numero}:{i}")})]
        })
        .collect();
    (t, json!({ "inline_keyboard": linhas }))
}

/// Lê o botão de um cartão: `c:<número>:<opção>`.
fn botao_do_cartao(dado: &str) -> Option<(u64, usize)> {
    let mut p = dado.strip_prefix("c:")?.splitn(2, ':');
    Some((p.next()?.parse().ok()?, p.next()?.parse().ok()?))
}

/// Manda o cartão para os chats do Telegram (31.5). Só os cartões da instalação (tenant
/// local) e só para chats listados em `ZYLOS_TELEGRAM_CHATS`: com `*` não há a quem mandar.
pub(crate) async fn cartao_no_telegram(
    st: &ExecucoesState,
    quem: &crate::identidade::Identidade,
    projeto: &str,
    c: &zylos_empresa::projeto::Cartao,
) {
    let Some(tg) = st.areas.canais.telegram.get() else {
        return;
    };
    let Some(chats) = tg.chats.as_ref().filter(|c| !c.is_empty()) else {
        return;
    };
    if quem.tenant != zylos_agente::TENANT_LOCAL || c.opcoes.is_empty() {
        return;
    }
    let n = st
        .areas
        .canais
        .proximo_cartao
        .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        + 1;
    st.areas
        .canais
        .cartoes
        .insert(n, (quem.clone(), projeto.to_string(), c.id));
    let (texto, teclado) = mensagem_do_cartao(projeto, c, n);
    let cli = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
        .unwrap_or_default();
    for chat in chats {
        let corpo = json!({"chat_id": chat, "text": texto, "reply_markup": teclado});
        let url = tg.url("sendMessage");
        let bytes = match serde_json::to_vec(&corpo) {
            Ok(b) => b,
            Err(e) => {
                tracing::warn!(erro = %e, "telegram: falha ao serializar cartão");
                continue;
            }
        };
        if let Err(e) = recibo(&url, &bytes, "canal:telegram") {
            tracing::warn!(erro = %e, "telegram: cartão bloqueado");
            continue;
        }
        if let Err(e) = cli
            .post(&url)
            .header("content-type", "application/json")
            .body(bytes)
            .send()
            .await
        {
            tracing::warn!(erro = %e.without_url(), "telegram: cartão não foi");
        }
    }
}

/// Há um Telegram para mandar avisos a esta pessoa? (só a instalação, com chats listados)
pub(crate) fn telegram_para_avisos(
    st: &ExecucoesState,
    quem: &crate::identidade::Identidade,
) -> bool {
    quem.tenant == zylos_agente::TENANT_LOCAL
        && st
            .areas
            .canais
            .telegram
            .get()
            .and_then(|t| t.chats.as_ref())
            .is_some_and(|c| !c.is_empty())
}

/// Manda um aviso em texto para os chats do Telegram (resumo de quem está fora, 31.6).
pub(crate) async fn aviso_no_telegram(
    st: &ExecucoesState,
    quem: &crate::identidade::Identidade,
    texto: &str,
) {
    if !telegram_para_avisos(st, quem) {
        return;
    }
    let Some(tg) = st.areas.canais.telegram.get() else {
        return;
    };
    let cli = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
        .unwrap_or_default();
    for chat in tg.chats.iter().flatten() {
        enviar(
            &cli,
            tg,
            *chat,
            &Resposta::Texto {
                texto: texto.to_string(),
            },
        )
        .await;
    }
}

/// A pessoa tocou num botão de cartão no Telegram: responde o cartão no projeto.
async fn escolher_pelo_telegram(st: &ExecucoesState, numero: u64, opcao: usize) -> String {
    let Some((quem, projeto, id)) = st.areas.canais.cartoes.get(&numero).map(|v| v.clone()) else {
        return "Esse cartão não está mais aqui (o gateway reiniciou?). Responda no projeto."
            .into();
    };
    match crate::projetos_api::responder_cartao(
        st,
        &quem,
        &projeto,
        id,
        crate::projetos_api::RespostaCartao::Escolher(opcao),
    )
    .await
    {
        Ok(c) => {
            let r = c
                .opcoes
                .get(opcao)
                .map(|o| o.rotulo.clone())
                .unwrap_or_default();
            format!("Anotado no projeto {projeto}: \"{r}\".")
        }
        Err((_, _, m)) => format!("Não deu: {m}"),
    }
}

/// 65.18: a resposta sem abertura nem despedida; se só havia isso, fica a original.
fn sem_cerimonia(r: String) -> String {
    let aparada = zylos_agente::modo_direto::aparar(&r);
    if aparada.is_empty() {
        r
    } else {
        aparada
    }
}

/// Texto da mensagem do Telegram, com a linha de retomada da mensagem
/// respondida quando ela é do bot e o texto da pessoa não traz linha própria.
fn com_retomada(m: &Value) -> String {
    let texto = m["text"].as_str().unwrap_or("");
    if texto.is_empty() || texto.starts_with('/') {
        return texto.to_string();
    }
    let respondida = &m["reply_to_message"];
    let do_bot = respondida["from"]["is_bot"].as_bool() == Some(true);
    let resolvedor = Resolvedor::padrao();
    let linha = respondida["text"]
        .as_str()
        .filter(|_| do_bot && resolvedor.extrair(texto).is_none())
        .and_then(|r| resolvedor.extrair(r))
        .and_then(|t| resolvedor.formatar(&t));
    match linha {
        Some(l) => format!("{texto}\n\n{l}"),
        None => texto.to_string(),
    }
}

/// Última linha de retomada reconhecida, de baixo para cima, nos passos de
/// ferramenta; `detalhe` é JSON livre, então a busca visita as strings.
fn linha_de_retomada(passos: &[zylos_agente::Passo]) -> Option<String> {
    let resolvedor = Resolvedor::padrao();
    for passo in passos.iter().rev() {
        if passo.tipo != zylos_agente::TipoPasso::Ferramenta {
            continue;
        }
        if let Some(linha) = buscar_linha(&resolvedor, &passo.detalhe) {
            return Some(linha);
        }
    }
    None
}

fn buscar_linha(resolvedor: &Resolvedor, valor: &Value) -> Option<String> {
    match valor {
        Value::String(s) => resolvedor.extrair(s).and_then(|t| resolvedor.formatar(&t)),
        Value::Array(itens) => itens.iter().find_map(|v| buscar_linha(resolvedor, v)),
        Value::Object(mapa) => mapa.values().find_map(|v| buscar_linha(resolvedor, v)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn webhook_tem_chave_e_canal_proprios() {
        assert_ne!(
            chave_do_webhook("a/b", "c", "x"),
            chave_do_webhook("a", "b/c", "x")
        );
        assert_ne!(
            chave_do_webhook("webhook", "um", "x"),
            chave_do_webhook("webhook", "dois", "x")
        );
        assert_eq!(canal_do_webhook(" Telegram "), "webhook:telegram");
        assert_eq!(canal_do_webhook("intranet"), "intranet");
    }

    #[test]
    fn assinatura_do_webhook_e_hmac_sha256() {
        assert_eq!(
            assinar("segredo-de-teste-1234", br#"{"a":1}"#),
            "sha256=c90eb1a156ab8c05d6ab424c5224564d5315efef901adb65c7caf699bd17ad3f"
        );
    }

    #[test]
    fn telegram_recebe_texto_limpo() {
        // F58.5: ANSI, retorno de carro e bidi não chegam ao Telegram.
        assert_eq!(partir("ok\x1b[31m\r\u{202E}x"), vec!["ok\nx".to_string()]);
    }

    #[test]
    fn sem_cerimonia_tira_a_abertura_mas_nunca_esvazia() {
        assert_eq!(
            sem_cerimonia("Claro! O prazo é dia 7.".into()),
            "O prazo é dia 7."
        );
        assert_eq!(sem_cerimonia("Claro!".into()), "Claro!");
    }

    #[test]
    fn com_retomada_responde_a_bot_sem_linha_propria() {
        let m = json!({
            "text": "e agora?",
            "reply_to_message": {
                "from": {"is_bot": true},
                "text": "feito\n`claude --resume abc123`"
            }
        });
        assert_eq!(com_retomada(&m), "e agora?\n\n`claude --resume abc123`");
    }

    #[test]
    fn com_retomada_ignora_resposta_a_pessoa() {
        let m = json!({
            "text": "e agora?",
            "reply_to_message": {
                "from": {"is_bot": false},
                "text": "`claude --resume abc123`"
            }
        });
        assert_eq!(com_retomada(&m), "e agora?");
    }

    #[test]
    fn com_retomada_ignora_comando() {
        let m = json!({
            "text": "/ajuda",
            "reply_to_message": {
                "from": {"is_bot": true},
                "text": "`claude --resume abc123`"
            }
        });
        assert_eq!(com_retomada(&m), "/ajuda");
    }

    #[test]
    fn com_retomada_ignora_sem_linha_na_respondida() {
        let m = json!({
            "text": "e agora?",
            "reply_to_message": {
                "from": {"is_bot": true},
                "text": "feito"
            }
        });
        assert_eq!(com_retomada(&m), "e agora?");
    }

    #[test]
    fn com_retomada_ignora_quando_texto_tem_linha_propria() {
        let m = json!({
            "text": "e agora?\n`codex resume xyz789`",
            "reply_to_message": {
                "from": {"is_bot": true},
                "text": "`claude --resume abc123`"
            }
        });
        assert_eq!(com_retomada(&m), "e agora?\n`codex resume xyz789`");
    }

    #[test]
    fn com_retomada_texto_vazio_continua_vazio() {
        let m = json!({
            "text": "",
            "reply_to_message": {
                "from": {"is_bot": true},
                "text": "`claude --resume abc123`"
            }
        });
        assert_eq!(com_retomada(&m), "");
    }

    #[test]
    fn linha_de_retomada_sem_linha() {
        let passos = vec![zylos_agente::Passo {
            numero: 1,
            tipo: zylos_agente::TipoPasso::Ferramenta,
            inicio: chrono::Utc::now(),
            fim: None,
            uso: None,
            custo_usd: None,
            detalhe: json!({"saida": "feito"}),
        }];
        assert_eq!(linha_de_retomada(&passos), None);
    }

    #[test]
    fn linha_de_retomada_a_mais_nova_ganha() {
        let passos = vec![
            zylos_agente::Passo {
                numero: 1,
                tipo: zylos_agente::TipoPasso::Ferramenta,
                inicio: chrono::Utc::now(),
                fim: None,
                uso: None,
                custo_usd: None,
                detalhe: json!({"saida": "`claude --resume velha12`"}),
            },
            zylos_agente::Passo {
                numero: 2,
                tipo: zylos_agente::TipoPasso::Ferramenta,
                inicio: chrono::Utc::now(),
                fim: None,
                uso: None,
                custo_usd: None,
                detalhe: json!({"saida": "`codex resume nova12`"}),
            },
        ];
        assert_eq!(
            linha_de_retomada(&passos),
            Some("`codex resume nova12`".to_string())
        );
    }

    #[test]
    fn botoes_da_fila_de_prs() {
        assert_eq!(
            botao_pr(&format!("prsim:42:{}", "a1".repeat(20))),
            Some(BotaoPr::Sim {
                numero: 42,
                sha: "a1".repeat(20)
            })
        );
        assert_eq!(botao_pr("prsim:42:abcdef123456"), None);
        assert_eq!(botao_pr(&format!("prsim:42:{}a", "a1".repeat(20))), None);
        assert_eq!(
            botao_pr(&format!("prsim:42:{}g{}", "a".repeat(20), "a".repeat(19))),
            None
        );
        assert_eq!(botao_pr("prnao:9"), Some(BotaoPr::Nao { numero: 9 }));
        assert_eq!(botao_pr("prsim:42:abc"), None);
        assert_eq!(botao_pr("prsim:42:zzzzzzzz"), None);
        assert_eq!(botao_pr("sim:1"), None);
        assert_eq!(botao_pr("prnao:x"), None);
    }

    #[test]
    fn entende_sim_e_nao() {
        assert_eq!(sim("Sim"), Some(true));
        assert_eq!(sim("/aprovar"), Some(true));
        assert_eq!(sim(" não "), Some(false));
        assert_eq!(sim("talvez"), None);
    }

    #[test]
    fn parte_mensagens_longas() {
        let t = "a".repeat(9000);
        let p = partir(&t);
        assert_eq!(p.len(), 3);
        assert_eq!(p[2].len(), 1000);
    }

    #[test]
    fn cartao_vira_botoes_com_a_recomendada_marcada() {
        use zylos_empresa::projeto::{Cartao, Opcao};
        let c = Cartao {
            id: 3,
            pergunta: "Qual cor?".into(),
            opcoes: vec![
                Opcao {
                    rotulo: "Azul".into(),
                    consequencia: "fica igual ao logo".into(),
                },
                Opcao {
                    rotulo: "Verde".into(),
                    consequencia: String::new(),
                },
            ],
            recomendada: 0,
            motivo: "combina".into(),
            tarefa: None,
            sem_volta: false,
            criado_em: String::new(),
            escolha: None,
        };
        let (t, k) = mensagem_do_cartao("site", &c, 7);
        assert!(t.starts_with("Projeto site: Qual cor?"));
        assert!(t.contains("Recomendada: Azul (combina)"));
        assert!(t.contains("• Azul: fica igual ao logo"));
        assert_eq!(k["inline_keyboard"][0][0]["text"], "★ Azul");
        assert_eq!(k["inline_keyboard"][1][0]["callback_data"], "c:7:1");
        assert_eq!(botao_do_cartao("c:7:1"), Some((7, 1)));
        assert_eq!(botao_do_cartao("sim:abc"), None);
        assert_eq!(botao_do_cartao("c:x:1"), None);
    }

    #[test]
    fn offset_gravado_sobrevive_ao_reinicio() {
        let d = tempfile::tempdir().expect("pasta");
        let arq = d.path().join("sub").join("telegram-b.offset");
        assert_eq!(ler_offset(&arq), 0, "sem arquivo começa do 0");
        gravar_offset(&arq, 4242);
        assert_eq!(ler_offset(&arq), 4242);
        std::fs::write(&arq, "lixo").expect("grava");
        assert_eq!(ler_offset(&arq), 0);
        assert!(arquivo_offset("meu bot/../x")
            .to_string_lossy()
            .ends_with("telegram-meubotx.offset"));
    }

    #[test]
    fn so_reenvia_quando_o_telegram_garante_que_nao_entregou() {
        let com = json!({"ok": false, "parameters": {"retry_after": 7}});
        assert_eq!(reenviar_em(429, &com), Some(Duration::from_secs(7)));
        assert_eq!(reenviar_em(429, &json!({"ok": false})), None);
        assert_eq!(reenviar_em(502, &com), None, "5xx é ambíguo");
        assert_eq!(reenviar_em(400, &com), None);
    }

    #[test]
    fn chave_vazada_sai_mascarada_no_telegram() {
        let chave = format!("ghp_{}", "B".repeat(36));
        let partes = partir(&format!("o token é {chave}, cuidado"));
        assert_eq!(partes.len(), 1);
        assert!(!partes[0].contains(&chave), "{}", partes[0]);
        assert!(partes[0].contains("[segredo removido]"));
    }

    #[test]
    fn marcacao_de_ferramenta_vazada_sai_do_texto() {
        let t = "Pronto.\n<tool_call>{\"name\": \"x\"}</tool_call>\n\n\n\nFeito o envio.\n[TOOL_CALLS] [{\"a\":1}]";
        assert_eq!(limpar_marcacao(t), "Pronto.\n\nFeito o envio.");
        assert_eq!(limpar_marcacao("oi <function_calls><invoke>"), "oi");
        assert_eq!(limpar_marcacao("texto normal <b>"), "texto normal <b>");
        assert_eq!(
            partir("<|tool_call_begin|>x<|tool_call_end|>ok"),
            vec!["ok"]
        );
    }

    #[test]
    fn token_nao_aparece_no_debug() {
        let t = Telegram {
            token: "123:segredo".into(),
            bot: "b".into(),
            chats: None,
            api: "x".into(),
        };
        assert!(!format!("{t:?}").contains("segredo"));
    }
}
