//! Execuções do agente (fase F1 de `docs/PLANO.md`).
//!
//! - `POST /api/v1/bots/:nome/executar` `{tarefa, conversa_id?, limites?}` → `202 {execucao_id}`
//! - `GET  /api/v1/execucoes/:id` → estado, passos, mensagens e gasto
//! - `GET  /api/v1/execucoes?bot=&estado=&limite=` → resumo, mais novas primeiro
//! - `GET  /api/v1/pedidos` → o que espera uma pessoa agora (pedidos tipados, F35.3)
//! - `GET  /api/v1/execucoes/:id/recibos` → confere os recibos das ferramentas (F35.1)
//! - `GET  /api/v1/execucoes/:id/roteiro` → as ações no celular (fluxo YAML) e no navegador
//!   (`{url, acoes}` do crawl) que deram certo, para rodar sem modelo (`mobile.fluxo`,
//!   `POST /api/v1/crawl`); 422 com o motivo quando não dá para repetir (F61.9)
//! - `POST /api/v1/execucoes/:id/cancelar`
//! - `POST /api/v1/execucoes/:id/decidir` `{aprovar, motivo?}` → retoma a execução que aguarda aprovação
//!
//! Como `/bots/:nome/perguntar`, fica atrás da trava só-desta-máquina. As execuções vivem em
//! memória (até [`MAX_GUARDADAS`]); a fase F4 as leva para o SQLite com checkpoint.

use std::sync::{Arc, Mutex};

use crate::identidade::Identidade;
use async_trait::async_trait;
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use dashmap::DashMap;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::agui::Tradutor;
use zylos_agente::duravel::{Banco, ErroBanco, GravadorComPosse};
use zylos_agente::{
    Agente, CerebroProvedor, Decisao, EstadoExecucao, EventoAgente, Execucao, Limites,
    LimitesPedidos, Observador, PedidoExecucao, Precificador,
};
use zylos_ferramentas::Registro;
use zylos_memory_system::{ContextGraph, ContextQuery, MemoryScope};
use zylos_pensar::conversa::UsoConversa;
use zylos_pensar::memoria_prompt::{Fato, FonteMemoria, PerfilUsuario};
use zylos_pensar::{Config, ErroPensar, LIMITE_PERGUNTA};

/// Fonte de memória/perfil para `[memoria_prompt]`. Isola por `(tenant, dono_bot, usuario)`;
/// fatos de outro usuário/tenant nunca entram aqui. Falhas viram `Err` — o módulo registra
/// aviso e segue só com a ALMA.
struct FonteMemoriaGateway {
    grafo: Arc<ContextGraph>,
    /// `None` sem o módulo de perfis: os fatos entram mesmo assim, só o perfil fica de fora.
    personalities: Option<Arc<crate::personalities_api::PersonalitiesHandleInner>>,
}

#[async_trait::async_trait]
impl FonteMemoria for FonteMemoriaGateway {
    async fn buscar_fatos(
        &self,
        tenant: &str,
        dono: &str,
        usuario: &str,
        _mensagem: &str,
        max_fatos: usize,
    ) -> Result<Vec<Fato>, String> {
        // Escopo triplo: o owner_id da memória das ferramentas é `t:<tenant>/<bot>` ou `<bot>`
        // (ver `memoria::dono`). Aqui buscamos apenas fatos desse bot/tenant; o filtro por
        // usuário é feito via tag `usuario:<id>` gravada na escrita. Fatos sem essa tag
        // (pré-injeção) são IGNORADOS — não entram como fallback. Precisam ser re-lembrados
        // para aparecer no prompt.
        let owner = match tenant {
            "local" | "" => dono.to_string(),
            t => format!("t:{}/{dono}", t.escape_default()),
        };
        let tag_usuario = format!(
            "usuario:{}",
            zylos_ferramentas::memoria::normalizar(usuario)
        );
        // Filtra por tag já na consulta: evita que muitos fatos de outros usuários ocupem
        // o limite e deixem o usuário certo sem nada. O `ContextQuery.tags` exige que TODAS
        // as tags listadas estejam presentes no nó.
        let query = ContextQuery {
            scope: Some(MemoryScope::Agent),
            owner_id: Some(owner),
            tags: vec![tag_usuario.clone()],
            ..Default::default()
        };
        let mut nos = self.grafo.query(query).await.map_err(|e| e.to_string())?;
        // F61.4: as lembranças frias (sem uso há muito tempo) não entram no prompt; as mais
        // fortes vêm primeiro.
        let agora = chrono::Utc::now();
        let forca = |n: &zylos_memory_system::ContextNode| {
            zylos_memory_system::forca::forca(&n.content, &n.created_at, agora)
        };
        nos.retain(|n| forca(n) >= zylos_memory_system::forca::LIMIAR_FRIA);
        nos.sort_by(|a, b| forca(b).total_cmp(&forca(a)));
        let fatos: Vec<Fato> = nos
            .into_iter()
            .map(|n| {
                let texto = match n.content.get("texto").and_then(serde_json::Value::as_str) {
                    Some(t) => t.to_string(),
                    None => {
                        tracing::debug!(
                            node_id = %n.id.as_str(),
                            "nó da memória sem campo `texto`; ignorado na injeção"
                        );
                        String::new()
                    }
                };
                // F56.3: a origem e o prazo vão junto; vencida volta com aviso.
                let texto = anotar_origem(texto, &n.content, agora);
                Fato {
                    texto,
                    relevancia: None,
                }
            })
            .filter(|f| !f.texto.is_empty())
            .take(max_fatos)
            .collect();
        Ok(fatos)
    }

    async fn perfil_usuario(
        &self,
        tenant: &str,
        usuario: &str,
    ) -> Result<Option<PerfilUsuario>, String> {
        // Isolamento por inquilino: o slug do perfil é `t:<tenant>/<usuario>` para tenants
        // que não sejam o local; o local segue com o slug simples `<usuario>` para manter
        // compatibilidade com perfis já gravados. Assim, dois tenants com o mesmo nome de
        // usuário nunca compartilham o mesmo perfil. Convenção documentada em
        // `personalities_api::slug_com_tenant`.
        let slug = match tenant {
            "local" | "" => usuario.to_string(),
            t => format!("t:{}/{}", t.escape_default(), usuario),
        };
        let Some(pers) = &self.personalities else {
            return Ok(None);
        };
        let reg = &pers.registry;
        match reg.get_by_slug(&slug).await {
            Ok(Some(p)) => {
                let mut partes = Vec::new();
                if !p.communication_style.language.is_empty() {
                    partes.push(format!("idioma={}", p.communication_style.language));
                }
                if !p.communication_style.tone.is_empty() {
                    partes.push(format!("tom={}", p.communication_style.tone));
                }
                if !p.communication_style.verbosity.is_empty() {
                    partes.push(format!("verbosidade={}", p.communication_style.verbosity));
                }
                if p.communication_style.use_emojis {
                    partes.push("usa_emoji".into());
                }
                if partes.is_empty() && !p.description.is_empty() {
                    return Ok(Some(PerfilUsuario {
                        resumo: p.description.clone(),
                    }));
                }
                if partes.is_empty() {
                    return Ok(None);
                }
                Ok(Some(PerfilUsuario {
                    resumo: partes.join(", "),
                }))
            }
            Ok(None) => Ok(None),
            Err(e) => Err(e.to_string()),
        }
    }
}

/// Execuções guardadas em memória; ao passar disto, as terminadas mais antigas saem.
pub const MAX_GUARDADAS: usize = 500;

/// Eventos AG-UI guardados por execução (para replay); acima disto, os novos são descartados
/// menos o fim e os essenciais (F39.78), com um marcador `zylos.eventos_cortados`.
pub const MAX_EVENTOS: usize = 10_000;

/// Folga, depois de `MAX_EVENTOS`, só para eventos essenciais.
pub const MAX_EVENTOS_ESSENCIAIS: usize = 1_000;

/// Evento sem o qual o painel trava ou fica errado: fim, pedido de aprovação, pergunta e
/// mudança de espera de subagente.
fn evento_essencial(ev: &Value) -> bool {
    zylos_agente::agui::e_fim(ev)
        || (ev["type"] == "CUSTOM"
            && matches!(
                ev["name"].as_str(),
                Some(
                    "zylos.aprovacao_pendente"
                        | "zylos.pergunta"
                        | "zylos.decidido"
                        | "zylos.subagente_aguardando"
                        | "zylos.subagente_retomou"
                )
            ))
}

pub(crate) struct Entrada {
    id: String,
    pub(crate) execucao: Mutex<Execucao>,
    cancelar: CancellationToken,
    /// `None` em execução restaurada cujo bot não carrega mais (só leitura).
    pub(crate) agente: Option<Arc<Agente>>,
    banco: Option<Arc<Banco>>,
    /// Eventos AG-UI já emitidos; o `id:` do SSE é a posição + 1.
    pub(crate) eventos: Arc<Mutex<Vec<Value>>>,
    tradutor: Mutex<Tradutor>,
    /// F72.3: esconde os segredos conhecidos antes de qualquer evento ir para a tela ou o banco.
    filtro: Mutex<crate::filtro_eventos::FiltroEventos>,
    /// Avisa quem está no SSE que chegou evento.
    pub(crate) aviso: tokio::sync::watch::Sender<usize>,
    /// Só uma tarefa mexe no agente desta execução por vez (a que rodava termina antes
    /// de a decisão retomar).
    vez: tokio::sync::Mutex<()>,
}

impl Entrada {
    /// Deixa uma orientação para o próximo passo (F32 32.11). `false` se a execução já
    /// terminou ou não tem agente (restaurada sem o bot).
    /// Pede a compactação (F37.6, `/compactar`) antes do próximo passo. `false` como em
    /// [`Entrada::orientar`].
    pub(crate) fn compactar(&self, foco: Option<&str>) -> bool {
        let rodando = self
            .execucao
            .lock()
            .map(|e| !e.estado.terminou())
            .unwrap_or(false);
        match (&self.agente, rodando) {
            (Some(a), true) => {
                a.pedir_compactacao(&self.id, foco);
                true
            }
            _ => false,
        }
    }

    /// Põe a orientação na fila (F39.12); devolve o número dela. `None` = não está rodando.
    pub(crate) fn orientar(&self, texto: &str) -> Option<u64> {
        let rodando = self
            .execucao
            .lock()
            .map(|e| !e.estado.terminou())
            .unwrap_or(false);
        match (&self.agente, rodando) {
            (Some(a), true) => a.orientar(&self.id, texto),
            _ => None,
        }
    }

    /// As orientações que ainda não chegaram ao modelo (F39.12).
    pub(crate) fn pendentes(&self) -> Vec<zylos_agente::fila::ItemFila> {
        self.agente
            .as_ref()
            .map(|a| a.orientacoes_pendentes(&self.id))
            .unwrap_or_default()
    }

    pub(crate) fn cancelar_orientacao(&self, item: u64) -> bool {
        self.agente
            .as_ref()
            .is_some_and(|a| a.cancelar_orientacao(&self.id, item))
    }

    fn nova(
        execucao: Execucao,
        agente: Option<Arc<Agente>>,
        banco: Option<Arc<Banco>>,
        eventos: Vec<Value>,
    ) -> Self {
        let n = eventos.len();
        Entrada {
            id: execucao.id.clone(),
            execucao: Mutex::new(execucao),
            cancelar: CancellationToken::new(),
            agente,
            banco,
            tradutor: Mutex::new(Tradutor::retomado(&eventos)),
            eventos: Arc::new(Mutex::new(eventos)),
            filtro: Mutex::new(crate::filtro_eventos::FiltroEventos::novo(
                zylos_egress::publicar::instalados(),
            )),
            aviso: tokio::sync::watch::channel(n).0,
            vez: tokio::sync::Mutex::new(()),
        }
    }

    /// A execução para mostrar a alguém: sem o que foi digitado em campo de senha (F78.7).
    pub(crate) fn mostrar(&self) -> Option<Execucao> {
        self.execucao
            .lock()
            .ok()
            .map(|e| e.escondida().into_owned())
    }

    /// F78.7: tira dos eventos já emitidos, na memória e no banco, o que foi digitado em
    /// campo de senha.
    fn esconder(&self, segredos: &[String]) {
        if segredos.is_empty() {
            return;
        }
        let mudaram = match self.eventos.lock() {
            Ok(mut v) => zylos_agente::valores_secretos::nos_eventos(&mut v, segredos),
            Err(_) => return,
        };
        self.gravar_eventos(mudaram, true);
    }

    /// Grava os eventos destas posições como estão na memória. Duas gravações do mesmo evento
    /// podem trocar de ordem, então confere depois: a última palavra é sempre a da memória, e
    /// uma senha já escondida não volta ao banco.
    /// `apagar`: a versão anterior tinha senha, e não pode sobrar no arquivo.
    fn gravar_eventos(&self, posicoes: Vec<usize>, apagar: bool) {
        let (Some(b), false) = (self.banco.clone(), posicoes.is_empty()) else {
            return;
        };
        let Ok(h) = tokio::runtime::Handle::try_current() else {
            return;
        };
        let (id, eventos) = (self.id.clone(), self.eventos.clone());
        h.spawn_blocking(move || {
            let ler = || -> Vec<(usize, Value)> {
                eventos.lock().map_or_else(
                    |_| Vec::new(),
                    |v| {
                        posicoes
                            .iter()
                            .filter_map(|i| v.get(*i).map(|e| (*i, e.clone())))
                            .collect()
                    },
                )
            };
            let mut agora = ler();
            let mut apagar = apagar;
            loop {
                if let Err(e) = b.salvar_eventos(&id, &agora) {
                    tracing::warn!(erro = %e, "não gravou os eventos");
                    return;
                }
                let depois = ler();
                if depois == agora {
                    break;
                }
                apagar = true;
                agora = depois;
            }
            if apagar {
                b.apagar_rastros();
            }
        });
    }

    /// Esconde também os segredos do cofre do tenant (os do processo já vêm de [`Entrada::nova`]).
    fn com_segredos(self, segredos: Arc<zylos_egress::varredura::Segredos>) -> Self {
        Entrada {
            filtro: Mutex::new(crate::filtro_eventos::FiltroEventos::novo(segredos)),
            ..self
        }
    }

    /// Os segredos que não podem aparecer para quem acompanha esta execução.
    pub(crate) fn segredos(&self) -> Arc<zylos_egress::varredura::Segredos> {
        self.filtro
            .lock()
            .map(|f| f.segredos())
            .unwrap_or_else(|e| e.into_inner().segredos())
    }

    pub(crate) fn registrar(&self, novos: Vec<Value>) {
        // A trava do filtro fica presa até o fim: os pedaços de um mesmo texto têm de entrar na
        // lista na ordem em que passaram por ele.
        let mut filtro = match self.filtro.lock() {
            Ok(f) => f,
            Err(e) => e.into_inner(),
        };
        let novos = filtro.filtrar(novos);
        let (desde, n) = match self.eventos.lock() {
            Ok(mut v) => {
                let desde = v.len();
                for ev in novos {
                    let n = v.len();
                    let aceita = n < MAX_EVENTOS
                        || zylos_agente::agui::e_fim(&ev)
                        || (evento_essencial(&ev) && n < MAX_EVENTOS + MAX_EVENTOS_ESSENCIAIS);
                    if !aceita {
                        // Quem acompanha fica sabendo, uma vez, que daqui em diante faltam eventos.
                        let marcado = v[MAX_EVENTOS.min(n)..]
                            .iter()
                            .any(|e| e["name"] == "zylos.eventos_cortados");
                        if !marcado {
                            let m = serde_json::json!({
                                "type": "CUSTOM",
                                "name": "zylos.eventos_cortados",
                                "value": {"a_partir": n, "limite": MAX_EVENTOS},
                            });
                            v.push(m);
                        }
                        continue;
                    }
                    v.push(ev);
                }
                (desde, v.len())
            }
            Err(_) => return,
        };
        self.gravar_eventos((desde..n).collect(), false);
        self.aviso.send_replace(n);
    }
}

#[derive(Clone)]
pub struct ExecucoesState {
    pub cfg: Arc<Config>,
    /// Quadro dos agentes que trabalham na mesma pasta (F34.3): avisos de arquivo mudado,
    /// recusa de gravação sobre versão velha e `agentes.*`.
    pub coordenacao: Arc<zylos_agente::coordenacao::QuadroCoordenacao>,
    pub cliente: reqwest::Client,
    pub precos: Arc<crate::precos::Precos>,
    /// Todas as ferramentas que o gateway conhece; cada bot vê só as do seu `[ferramentas]`.
    pub ferramentas: Arc<std::sync::RwLock<Registro>>,
    /// Servidores MCP conectados (nome → estado), para `GET /mcp/servidores`.
    pub mcp: Arc<std::sync::RwLock<crate::ferramentas_api::EstadoMcp>>,
    /// Raiz dos espaços de trabalho (`ZYLOS_ESPACOS_DIR`, senão `~/.zylos/espacos`).
    pub espacos: std::path::PathBuf,
    /// Armazenamento de `/files`, de onde saem os anexos de uma execução.
    pub arquivos: crate::files_api::FilesState,
    pub(crate) execucoes: Arc<DashMap<String, Arc<Entrada>>>,
    /// Onde as execuções sobrevivem a reinício (F4). `None` = só em memória.
    pub banco: Option<Arc<Banco>>,
    /// Coletor OpenTelemetry que recebe o rastro de cada execução (`ZYLOS_OTLP_ENDPOINT`),
    /// por uma fila com thread própria (F46.5).
    pub otlp: Option<Arc<zylos_agente::rastro::FilaOtlp>>,
    /// Barramento de eventos internos (`ZylosEvent`). Quando presente, o gateway publica
    /// `TaskCompleted` ao fim de cada execução de bot, permitindo que fluxos com
    /// `gatilho_evento` reajam ao resultado. `None` = sem publicação (testes unitários).
    pub event_bus: Option<zylos_live_comm::EventBus>,
    /// Segurança e identidade: segredos, livro, cofres, tokens, cotas, auditoria, recibos,
    /// caixa de aprovações e vínculos de canal.
    pub seguranca: Seguranca,
    /// As áreas que o gateway serve além das execuções (rastreios, fluxos, empresas, ...).
    pub areas: Areas,
    /// Memória da execução: evolução, grafo de memória e personalidades.
    pub memoria: Memoria,
    /// 57.9: o depósito do CCR de todas as execuções deste gateway (cada execução segura as
    /// saídas dela enquanto vive), para `GET /execucoes/:id/contexto/:chave`.
    pub deposito_ccr: Arc<zylos_agente::ccr::DepositoMemoria>,
}

/// O estado de segurança e identidade (desembaraço C10).
#[derive(Clone)]
pub struct Seguranca {
    /// Chaves e tokens do operador que o egress nunca deixa sair (só hash) (F14).
    pub segredos: Arc<zylos_egress::varredura::Segredos>,
    /// Livro de evidências: cada chamada de ferramenta vira entrada assinada (F14.4).
    pub livro: Option<Arc<crate::livro::LivroGateway>>,
    /// Cofre de cada tenant: chaves de provedor e tokens de integração (F16 16.5).
    pub cofres: Arc<crate::cofre_tenant::Cofres>,
    /// Tokens pessoais (F16 16.6); o mesmo `Arc` vai para o [`crate::api_auth::ApiAuth`].
    pub tokens: Arc<crate::tokens_pessoais::TokensPessoais>,
    /// Cotas por tenant: execuções simultâneas e custo do dia (F16 16.7).
    pub cotas: Arc<crate::cotas::Cotas>,
    /// Auditoria de acesso (F16 16.8); o mesmo `Arc` vai para o middleware e o login.
    pub auditoria: Arc<crate::auditoria::Auditoria>,
    /// Chave dos recibos de ferramenta (F35.1): `ZYLOS_RECIBOS_CHAVE_ARQUIVO`, senão
    /// `~/.zylos/recibos.chave` (criada na primeira vez, modo 0600).
    pub recibos: Arc<zylos_agente::recibos::ChaveRecibos>,
    /// F39.48: aprovação de alta consequência só com decisão assinada, pela caixa
    /// (`ZYLOS_APROVACAO_ASSINADA=1`).
    pub assinatura_ligada: bool,
    /// Caixa de aprovações do cockpit; `None` = só `/execucoes/:id/decidir`.
    pub caixa: Option<Arc<crate::caixa_aprovacoes::Ponte>>,
    /// Contas de canal vinculadas a pessoas (F15 15.8).
    pub vinculos: Arc<crate::vinculos::Vinculos>,
}

/// O estado de cada área servida pelo gateway além das execuções (desembaraço C10).
#[derive(Clone)]
pub struct Areas {
    /// Rastreamentos de sites (F7).
    pub rastreios: Arc<crate::crawl_api::Rastreios>,
    /// Fluxos visuais (F8).
    pub fluxos: Arc<crate::fluxos_api::Fluxos>,
    /// Empresas de agentes (F9).
    pub empresas: Arc<crate::empresas_api::Empresas>,
    /// Documentos indexados para RAG (F10).
    pub documentos: Arc<crate::documentos_api::Documentos>,
    /// As páginas do segundo cérebro, onde a pessoa anota (F89.3).
    pub cadernos: Arc<crate::caderno_api::Cadernos>,
    /// Conversas dos canais (Telegram, webhook) (F11).
    pub canais: Arc<crate::canais_api::Canais>,
    /// API pública de sandbox (F25.1f).
    pub sandboxes: Arc<crate::sandboxes_api::Sandboxes>,
    /// Incidentes do SOAR (F21).
    pub soar: Arc<crate::soar_api::Incidentes>,
    /// Sessões HTTP do servidor MCP (F27).
    pub mcp_sessoes: Arc<crate::mcp_servidor_api::SessoesMcp>,
    /// Editores de código ligados a conversas (27.23, 27.24).
    pub editores: crate::editor::Pontes,
    /// Datasets e experimentos (`ZYLOS_AVALIACOES_DIR`, senão `~/.zylos/avaliacoes`).
    pub avaliacoes: std::path::PathBuf,
}

/// O que a execução usa para lembrar e aprender (desembaraço C10).
#[derive(Clone)]
pub struct Memoria {
    /// Evolução (F33): memória no começo da execução e revisão no fim. `None` = desligada.
    pub evolucao: Option<Arc<crate::evolucao_api::EvolucaoGateway>>,
    /// Grafo de memória das ferramentas (`memoria.db`), quando disponível; usado pelo
    /// `[memoria_prompt]` para injetar fatos do usuário no prompt de sistema. `None` = sem
    /// injeção (comportamento anterior).
    pub memoria_grafo: Option<Arc<zylos_memory_system::ContextGraph>>,
    /// Registro de personalidades (`personalidades.db`), quando disponível; usado pelo
    /// `[memoria_prompt] perfil = true` para injetar resumo do perfil do usuário.
    pub personalities: Option<Arc<crate::personalities_api::PersonalitiesHandleInner>>,
}

impl axum::extract::FromRef<ExecucoesState> for Seguranca {
    fn from_ref(st: &ExecucoesState) -> Self {
        st.seguranca.clone()
    }
}

impl axum::extract::FromRef<ExecucoesState> for Areas {
    fn from_ref(st: &ExecucoesState) -> Self {
        st.areas.clone()
    }
}

impl axum::extract::FromRef<ExecucoesState> for Memoria {
    fn from_ref(st: &ExecucoesState) -> Self {
        st.memoria.clone()
    }
}

/// Lê (ou cria) a chave dos recibos. Sem arquivo possível, sorteia uma só para este
/// processo (os recibos antigos deixam de conferir depois de reiniciar, e isso aparece).
pub fn chave_recibos_do_ambiente() -> zylos_agente::recibos::ChaveRecibos {
    let arquivo = std::env::var("ZYLOS_RECIBOS_CHAVE_ARQUIVO")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            zylos_pensar::casa_zylos(&crate::bots_api::ambiente).join("recibos.chave")
        });
    chave_recibos_de(&arquivo).unwrap_or_else(|err| {
        tracing::warn!(erro = %err, "chave dos recibos só nesta sessão");
        zylos_agente::recibos::ChaveRecibos::aleatoria()
    })
}

/// A chave guardada em `arquivo` (64 dígitos hexadecimais), criada se não existir.
pub fn chave_recibos_de(
    arquivo: &std::path::Path,
) -> Result<zylos_agente::recibos::ChaveRecibos, String> {
    let texto = crate::livro::senha_do_arquivo(arquivo)?;
    let bytes = hex::decode(texto.trim()).map_err(|e| format!("{}: {e}", arquivo.display()))?;
    let b: [u8; 32] = bytes
        .try_into()
        .map_err(|_| format!("{}: a chave precisa de 32 bytes", arquivo.display()))?;
    Ok(zylos_agente::recibos::ChaveRecibos::de_bytes(b))
}

impl ExecucoesState {
    pub fn novo(cfg: Config, precos: crate::precos::Precos, mut ferramentas: Registro) -> Self {
        let cfg = Arc::new(cfg);
        // F34.3 e F34.19: `agentes.*` e `sessao.*` ficam no registro; cada bot só as vê se o
        // `[ferramentas]` dele permitir.
        let coordenacao = zylos_agente::coordenacao::QuadroCoordenacao::novo();
        for f in zylos_agente::coordenacao::ferramentas(coordenacao.clone())
            .into_iter()
            .chain(zylos_agente::sessao_longa::ferramentas())
            .chain(crate::eventos_api::ferramentas())
        {
            if ferramentas.perfil(&f.perfil().nome).is_none() {
                if let Err(e) = ferramentas.registrar_arc(f) {
                    tracing::warn!(erro = %e, "ferramenta de coordenação recusada");
                }
            }
        }
        let cliente = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        let cofres = Arc::new(crate::cofre_tenant::Cofres::do_ambiente(
            &crate::bots_api::ambiente,
        ));
        let documentos = crate::documentos_api::padrao();
        let rastreios = crate::crawl_api::Rastreios::do_gateway(
            crate::crawl_api::pasta_do_ambiente(),
            cfg.clone(),
            cliente.clone(),
            false,
            cofres.clone(),
            Some(documentos.embeddings()),
        );
        let segredos = Arc::new(crate::segredos_operador::do_processo(&cfg));
        ExecucoesState {
            coordenacao,
            cfg,
            cliente,
            precos: Arc::new(precos),
            ferramentas: Arc::new(std::sync::RwLock::new(ferramentas)),
            mcp: Default::default(),
            espacos: std::env::var("ZYLOS_ESPACOS_DIR")
                .ok()
                .filter(|s| !s.trim().is_empty())
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|| {
                    zylos_pensar::casa_zylos(&crate::bots_api::ambiente).join("espacos")
                }),
            arquivos: crate::files_api::FilesState::do_ambiente(),
            execucoes: Arc::new(DashMap::new()),
            banco: None,
            otlp: zylos_agente::rastro::ExportadorOtlp::do_ambiente(&crate::bots_api::ambiente)
                .map(fila_otlp),
            event_bus: None,
            deposito_ccr: Arc::new(zylos_agente::ccr::DepositoMemoria::novo()),
            seguranca: Seguranca {
                segredos: {
                    // F65.8: tudo o que este processo publica esconde os mesmos segredos.
                    zylos_egress::publicar::instalar(segredos.clone());
                    segredos
                },
                livro: None,
                cofres,
                tokens: Arc::new(crate::tokens_pessoais::TokensPessoais::do_ambiente()),
                cotas: Arc::new(crate::cotas::Cotas::do_ambiente(&crate::bots_api::ambiente)),
                auditoria: Arc::new(crate::auditoria::Auditoria::do_ambiente()),
                recibos: Arc::new(chave_recibos_do_ambiente()),
                assinatura_ligada: crate::approvals_api::assinatura_ligada(),
                caixa: None,
                vinculos: Arc::new(crate::vinculos::Vinculos::do_ambiente()),
            },
            areas: Areas {
                rastreios,
                fluxos: Arc::new(crate::fluxos_api::Fluxos::novo(
                    crate::fluxos_api::pasta_do_ambiente(),
                )),
                empresas: crate::empresas_api::padrao(),
                documentos,
                cadernos: crate::caderno_api::padrao(),
                canais: Arc::new(crate::canais_api::Canais::com_nativos(
                    crate::canais_nativos::Nativos::do_ambiente(),
                )),
                sandboxes: Arc::new(crate::sandboxes_api::Sandboxes::do_ambiente(
                    &crate::bots_api::ambiente,
                )),
                soar: Arc::new(crate::soar_api::Incidentes::do_ambiente()),
                mcp_sessoes: Default::default(),
                editores: Default::default(),
                avaliacoes: std::env::var("ZYLOS_AVALIACOES_DIR")
                    .ok()
                    .filter(|s| !s.trim().is_empty())
                    .map(std::path::PathBuf::from)
                    .unwrap_or_else(|| {
                        zylos_pensar::casa_zylos(&crate::bots_api::ambiente).join("avaliacoes")
                    }),
            },
            memoria: Memoria {
                evolucao: None,
                memoria_grafo: None,
                personalities: None,
            },
        }
    }

    /// Liga o barramento de eventos internos; sem ele, `TaskCompleted` não é publicado.
    pub fn com_event_bus(mut self, bus: zylos_live_comm::EventBus) -> Self {
        self.event_bus = Some(bus);
        self
    }

    /// Liga a injeção de memória/perfil no prompt de sistema (`[memoria_prompt]`). Sem chamar
    /// este método, os campos ficam `None` e o comportamento é idêntico ao anterior.
    pub fn com_memoria_prompt(
        mut self,
        grafo: Arc<zylos_memory_system::ContextGraph>,
        personalities: Arc<crate::personalities_api::PersonalitiesHandleInner>,
    ) -> Self {
        self.memoria.memoria_grafo = Some(grafo);
        self.memoria.personalities = Some(personalities);
        self
    }

    /// Manda as pausas para a caixa de aprovações e escuta as decisões tomadas lá.
    /// Precisa de um runtime do tokio ativo.
    /// Liga o livro de evidências; os valores do cofre passam a ser barrados pelo egress.
    pub fn com_livro(mut self, livro: Arc<crate::livro::LivroGateway>) -> Self {
        let mut s = (*self.seguranca.segredos).clone();
        s.juntar(&livro.segredos_do_cofre);
        self.seguranca.segredos = Arc::new(s);
        zylos_egress::publicar::instalar(self.seguranca.segredos.clone());
        self.seguranca.livro = Some(livro);
        self
    }

    /// Liga a evolução (F33).
    pub fn com_evolucao(mut self, e: Option<Arc<crate::evolucao_api::EvolucaoGateway>>) -> Self {
        self.memoria.evolucao = e;
        self
    }

    pub fn com_caixa(mut self, p: Arc<crate::caixa_aprovacoes::Ponte>) -> Self {
        self.seguranca.caixa = Some(p.clone());
        if let (Some(mut rx), Ok(h)) = (p.receber(), tokio::runtime::Handle::try_current()) {
            let st = self.clone();
            h.spawn(async move {
                while let Some(d) = rx.recv().await {
                    if d.parar {
                        let _ = cancelar(&st, &d.execucao_id);
                        continue;
                    }
                    let decisao = Decisao {
                        aprovar: d.aprovar,
                        motivo: d.motivo,
                        quem: Some("caixa de aprovações".into()),
                        resposta: None,
                        valor_usd: None,
                        pedido: None,
                        automatica: d.automatica,
                    };
                    if decidir(&st, &d.execucao_id, decisao).await.is_err() {
                        tracing::warn!(execucao = %d.execucao_id, "decisão da caixa não serviu");
                    }
                }
            });
        }
        // Cartões de projeto respondidos na caixa voltam ao projeto (F31 31.5).
        if let (Some(mut rx), Ok(h)) = (p.receber_cartoes(), tokio::runtime::Handle::try_current())
        {
            let st = self.clone();
            h.spawn(async move {
                while let Some(c) = rx.recv().await {
                    let quem = crate::identidade::Identidade {
                        tenant: c.tenant.clone(),
                        dono: c.por.clone().unwrap_or_else(|| c.dono.clone()),
                        papeis: vec![crate::identidade::Papel::Aprovador],
                    };
                    let r = match c.opcao {
                        Some(o) => crate::projetos_api::RespostaCartao::Escolher(o),
                        None => crate::projetos_api::RespostaCartao::Fechar(None),
                    };
                    if let Err(e) =
                        crate::projetos_api::responder_cartao(&st, &quem, &c.projeto, c.cartao, r)
                            .await
                    {
                        tracing::warn!(projeto = %c.projeto, cartao = c.cartao, erro = ?e, "resposta da caixa não chegou ao cartão");
                    }
                }
            });
        }
        self
    }

    /// Grava as execuções neste banco (e permite restaurar com [`restaurar`]).
    pub fn com_banco(mut self, b: Arc<Banco>) -> Self {
        self.banco = Some(b);
        self
    }

    /// Usa este `mcp.toml` em vez do do ambiente.
    pub fn com_arquivo_mcp(self, p: impl Into<std::path::PathBuf>) -> Self {
        if let Ok(mut m) = self.mcp.write() {
            m.arquivo = Some(p.into());
        }
        self
    }

    /// Exporta o rastro de cada execução para este coletor OTLP, por uma fila (F46.5).
    pub fn com_otlp(mut self, x: zylos_agente::rastro::ExportadorOtlp) -> Self {
        self.otlp = Some(fila_otlp(x));
        self
    }

    /// Outra pasta de rastreamentos (testes); a rede local fica liberada só se `privados`.
    pub fn com_rastreios(mut self, raiz: impl Into<std::path::PathBuf>, privados: bool) -> Self {
        self.areas.rastreios = crate::crawl_api::Rastreios::do_gateway(
            raiz.into(),
            self.cfg.clone(),
            self.cliente.clone(),
            privados,
            self.seguranca.cofres.clone(),
            Some(self.areas.documentos.embeddings()),
        );
        self
    }

    /// Outra pasta de fluxos (testes).
    /// Outra pasta de incidentes do SOAR (testes).
    pub fn com_soar(mut self, raiz: impl Into<std::path::PathBuf>) -> Self {
        self.areas.soar = Arc::new(crate::soar_api::Incidentes::novo(raiz));
        self
    }

    pub fn com_fluxos(mut self, raiz: impl Into<std::path::PathBuf>) -> Self {
        self.areas.fluxos = Arc::new(crate::fluxos_api::Fluxos::novo(raiz));
        self
    }

    /// Outra pasta de empresas (testes).
    pub fn com_empresas(mut self, raiz: impl Into<std::path::PathBuf>) -> Self {
        self.areas.empresas = Arc::new(crate::empresas_api::Empresas::nova(raiz));
        self
    }

    // peça solta: só os testes do gateway trocam a pasta das páginas
    /// Outra pasta de páginas do segundo cérebro (testes).
    pub fn com_cadernos(mut self, raiz: impl Into<std::path::PathBuf>) -> Self {
        self.areas.cadernos = Arc::new(crate::caderno_api::Cadernos::novo(raiz));
        self
    }

    /// Outra pasta de documentos, com embeddings locais (testes).
    pub fn com_documentos(mut self, raiz: impl Into<std::path::PathBuf>) -> Self {
        self.areas.documentos = Arc::new(crate::documentos_api::Documentos::novo(
            raiz,
            Arc::new(zylos_rag::Hash::default()),
        ));
        self.areas
            .rastreios
            .ligar_embeddings(Some(self.areas.documentos.embeddings()));
        self
    }

    pub fn com_avaliacoes(mut self, raiz: impl Into<std::path::PathBuf>) -> Self {
        self.areas.avaliacoes = raiz.into();
        self
    }

    pub fn com_auditoria(mut self, a: Arc<crate::auditoria::Auditoria>) -> Self {
        self.seguranca.auditoria = a;
        self
    }

    pub fn com_cotas(mut self, cotas: crate::cotas::Cotas) -> Self {
        self.seguranca.cotas = Arc::new(cotas);
        self
    }

    pub fn com_vinculos(mut self, vinculos: Arc<crate::vinculos::Vinculos>) -> Self {
        self.seguranca.vinculos = vinculos;
        self
    }

    pub fn com_tokens(mut self, tokens: Arc<crate::tokens_pessoais::TokensPessoais>) -> Self {
        self.seguranca.tokens = tokens;
        self
    }

    pub fn com_cofres(mut self, cofres: crate::cofre_tenant::Cofres) -> Self {
        self.seguranca.cofres = Arc::new(cofres);
        self.areas
            .rastreios
            .ligar_cofres(self.seguranca.cofres.clone());
        self
    }

    /// Troca os canais nativos (Discord, WhatsApp) lidos do ambiente.
    pub fn com_canais_nativos(mut self, n: crate::canais_nativos::Nativos) -> Self {
        self.areas.canais = Arc::new(crate::canais_api::Canais::com_nativos(n));
        self
    }

    pub fn com_espacos(mut self, raiz: impl Into<std::path::PathBuf>) -> Self {
        self.espacos = raiz.into();
        self
    }

    /// Raiz dos espaços de trabalho de um tenant (F16, 16.4): o local fica na raiz de sempre;
    /// os outros, em `<raiz>/.tenants/<pasta_do_tenant>`, para que o caminho canônico de um
    /// espaço nunca caia na pasta de outro tenant.
    pub fn espacos_do_tenant(&self, tenant: &str) -> std::path::PathBuf {
        crate::identidade::raiz_do_tenant(&self.espacos, tenant)
    }

    /// Pasta de `/files` (a mesma do roteador de arquivos; os testes usam uma temporária).
    pub fn com_arquivos(mut self, dir: impl Into<std::path::PathBuf>) -> Self {
        self.arquivos = crate::files_api::FilesState::new(dir);
        self
    }

    /// Execuções terminadas que alguém além do mapa ainda segura (F62.12, detector de
    /// vazamento dos testes): `(id, quantas referências a mais)`. Uma terminada que sai do
    /// mapa e continua presa nunca é solta.
    pub fn presas(&self) -> Vec<(String, usize)> {
        let mut presas: Vec<(String, usize)> = self
            .execucoes
            .iter()
            .filter(|kv| {
                kv.value()
                    .execucao
                    .lock()
                    .is_ok_and(|e| e.estado.terminou())
            })
            .map(|kv| (kv.key().clone(), Arc::strong_count(kv.value()) - 1))
            .filter(|(_, a_mais)| *a_mais > 0)
            .collect();
        presas.sort();
        presas
    }

    fn guardar(&self, id: String, e: Arc<Entrada>) {
        self.execucoes.insert(id, e);
        if self.execucoes.len() <= MAX_GUARDADAS {
            return;
        }
        // Sai primeiro a terminada mais antiga do tenant que mais ocupa o mapa (F16, auditoria):
        // um tenant que roda muitas execuções empurra as dele, não as dos outros.
        let mut por_tenant: std::collections::HashMap<String, usize> = Default::default();
        let mut terminadas: Vec<(String, String, chrono::DateTime<chrono::Utc>)> = Vec::new();
        for kv in self.execucoes.iter() {
            let Ok(ex) = kv.value().execucao.lock() else {
                continue;
            };
            *por_tenant.entry(ex.tenant.clone()).or_default() += 1;
            if ex.estado.terminou() {
                terminadas.push((kv.key().clone(), ex.tenant.clone(), ex.atualizada_em));
            }
        }
        terminadas.sort_by_key(|(_, _, t)| *t);
        let sobra = self.execucoes.len().saturating_sub(MAX_GUARDADAS);
        for _ in 0..sobra {
            let Some(i) = (0..terminadas.len()).max_by_key(|&i| {
                let (_, t, quando) = &terminadas[i];
                // Mais execuções no mapa primeiro; no empate, a mais antiga.
                (
                    por_tenant.get(t).copied().unwrap_or(0),
                    std::cmp::Reverse(*quando),
                )
            }) else {
                break;
            };
            let (id, t, _) = terminadas.remove(i);
            self.execucoes.remove(&id);
            if let Some(n) = por_tenant.get_mut(&t) {
                *n = n.saturating_sub(1);
            }
        }
    }
}

/// Liga a tabela de preços do operador ao agente.
struct PrecosDoOperador(Arc<crate::precos::Precos>);

impl Precificador for PrecosDoOperador {
    fn custo_usd(&self, provedor: &str, modelo: &str, uso: &UsoConversa) -> Option<f64> {
        self.0.custo_usd_uso(provedor, modelo, uso)
    }
}

/// Copia o estado da execução para o mapa a cada evento (o `GET` lê dali).
/// Guarda a execução por `Weak`: a entrada segura o agente, que segura este observador;
/// com `Arc` o ciclo nunca solta a execução (achado pelo detector da F62.12).
struct Espelho(Arc<Mutex<Option<std::sync::Weak<Entrada>>>>);

/// Execução terminada não muda mais de estado (75.8): evento atrasado não a reabre.
fn selada(guardada: &Execucao, nova: &Execucao) -> bool {
    guardada.estado.terminou() && guardada.estado != nova.estado
}

#[async_trait]
impl Observador for Espelho {
    async fn evento(&self, ev: &EventoAgente, e: &Execucao) {
        let alvo = self
            .0
            .lock()
            .ok()
            .and_then(|g| g.as_ref().and_then(std::sync::Weak::upgrade));
        if let Some(entrada) = alvo {
            // Estado antes dos eventos: quem vê o fim no SSE já acha a execução terminada.
            let mut g = match entrada.execucao.lock() {
                Ok(g) => g,
                Err(_) => return,
            };
            if selada(&g, e) {
                tracing::warn!(
                    execucao_id = %e.id,
                    estado = ?e.estado,
                    "evento de execução já selada ignorado"
                );
                return;
            }
            *g = e.clone();
            drop(g);
            let mut novos = entrada
                .tradutor
                .lock()
                .map(|mut t| t.traduzir(ev, e))
                .unwrap_or_default();
            zylos_agente::valores_secretos::nos_eventos(&mut novos, &e.valores_secretos);
            entrada.registrar(novos);
            // Os pedaços de texto passam às centenas; o próximo evento de verdade limpa todos.
            if !matches!(
                ev,
                EventoAgente::Texto { .. } | EventoAgente::Raciocinio { .. }
            ) {
                entrada.esconder(&e.valores_secretos);
            }
        }
    }
}

/// F46.5: quantos rastros esperam envio ao coletor OTLP; além disso, descarta e conta.
const FILA_OTLP: usize = 64;

fn fila_otlp(x: zylos_agente::rastro::ExportadorOtlp) -> Arc<zylos_agente::rastro::FilaOtlp> {
    Arc::new(zylos_agente::rastro::FilaOtlp::nova(Arc::new(x), FILA_OTLP))
}

/// Espera a execução terminar (ou, com `para_em_espera`, parar pedindo alguém) até `limite`.
pub(crate) async fn esperar_fim(
    entrada: &Arc<Entrada>,
    limite: std::time::Duration,
    para_em_espera: bool,
) -> zylos_agente::Execucao {
    let mut rx = entrada.aviso.subscribe();
    let ate = std::time::Instant::now() + limite;
    loop {
        if let Ok(e) = entrada.execucao.lock() {
            if e.estado.terminou() || (para_em_espera && e.estado.aguardando()) {
                return e.escondida().into_owned();
            }
        }
        let falta = ate.saturating_duration_since(std::time::Instant::now());
        if falta.is_zero() {
            if let Ok(e) = entrada.execucao.lock() {
                return e.escondida().into_owned();
            }
        }
        // O aviso muda a cada evento; o tempo cobre a corrida entre ler o estado e esperar.
        let _ = tokio::time::timeout(
            falta.min(std::time::Duration::from_millis(500)),
            rx.changed(),
        )
        .await;
    }
}

/// Como `esperar_fim` com `para_em_espera`, olhando a árvore toda: também para quando uma
/// filha ou neta espera uma pessoa (B7). Nesse caso devolve a mãe com o estado e as
/// pendências do subagente, para quem mostra o pedido (canal, projeto) não precisar saber da
/// árvore; a decisão dada na mãe chega ao subagente (`decidir`).
pub(crate) async fn esperar_fim_na_arvore(
    st: &ExecucoesState,
    entrada: &Arc<Entrada>,
    limite: std::time::Duration,
) -> zylos_agente::Execucao {
    let mut rx = entrada.aviso.subscribe();
    let ate = std::time::Instant::now() + limite;
    loop {
        if let Some(e) = vista_da_arvore(st, entrada) {
            if e.estado.terminou() || e.estado.aguardando() {
                return e;
            }
        }
        let falta = ate.saturating_duration_since(std::time::Instant::now());
        if falta.is_zero() {
            if let Ok(e) = entrada.execucao.lock() {
                return e.clone();
            }
        }
        // A neta não avisa aqui: o tempo curto cobre isso.
        let _ = tokio::time::timeout(
            falta.min(std::time::Duration::from_millis(250)),
            rx.changed(),
        )
        .await;
    }
}

/// A execução como a pessoa a vê: rodando com um subagente parado esperando alguém, ela
/// aparece esperando, com as pendências dele.
pub(crate) fn vista_da_arvore(
    st: &ExecucoesState,
    entrada: &Arc<Entrada>,
) -> Option<zylos_agente::Execucao> {
    let mut e = entrada.mostrar()?;
    if e.estado == EstadoExecucao::Rodando {
        if let Some(f) = esperando_na_arvore(st, &e.id) {
            e.estado = f.estado;
            e.pendentes = f.pendentes;
        }
    }
    Some(e)
}

/// Quantos ancestrais a execução tem (0 no principal).
fn profundidade(st: &ExecucoesState, e: &Execucao) -> u32 {
    let mut n = 0;
    let mut pai = e.pai_id.clone();
    while let Some(p) = pai {
        n += 1;
        if n > 8 {
            break;
        }
        pai = st.execucoes.get(&p).and_then(|x| {
            x.value()
                .execucao
                .lock()
                .ok()
                .and_then(|g| g.pai_id.clone())
        });
    }
    n
}

/// As pastas de agentes declarados do bot (a da casa só para o tenant da instalação).
fn pastas_de_agentes(st: &ExecucoesState, bot: &str, tenant: &str) -> Vec<std::path::PathBuf> {
    let casa = crate::identidade::eh_tenant_da_instalacao(tenant)
        .then(|| zylos_pensar::casa_zylos(&crate::bots_api::ambiente));
    crate::agentes_arquivo::pastas(&st.cfg.pasta_bots, bot, casa)
}

/// O papel pedido na delegação: a skill (`skill`) ou o agente declarado com o nome do
/// `perfil`, quando não há bot com esse nome. `Ok(None)` = delegação para um bot.
async fn papel_do_pedido(
    st: &ExecucoesState,
    p: &zylos_agente::subagentes::PedidoDelegacao,
) -> Result<Option<crate::agentes_arquivo::PerfilArquivo>, String> {
    let tenant = st
        .execucoes
        .get(&p.pai_id)
        .and_then(|e| e.value().execucao.lock().ok().map(|x| x.tenant.clone()))
        .unwrap_or_default();
    let skill = p.skill.clone();
    let perfil = p.perfil.clone();
    let pastas = pastas_de_agentes(st, &p.bot_pai, &tenant);
    let pasta_bots = st.cfg.pasta_bots.clone();
    tokio::task::spawn_blocking(move || {
        if let Some(nome) = skill {
            let raizes = zylos_ferramentas::skills::raizes_do_ambiente(&crate::bots_api::ambiente);
            return zylos_ferramentas::skills::achar(&raizes, &nome, Some(&tenant))
                .and_then(|s| crate::agentes_arquivo::de_skill(&s))
                .map(Some)
                .ok_or_else(|| format!("não há skill {nome}; veja skills.listar"));
        }
        let Some(nome) = perfil else {
            return Ok(None);
        };
        // Bot com esse nome vence o arquivo.
        if pasta_bots.join(&nome).join("bot.toml").is_file() {
            return Ok(None);
        }
        Ok(crate::agentes_arquivo::todos(&pastas)
            .into_iter()
            .find(|a| a.nome == nome))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Cria subagentes como execuções normais do gateway (com rastro, caixa e cockpit).
struct DelegadorGateway(ExecucoesState);

#[async_trait]
impl zylos_agente::subagentes::Delegador for DelegadorGateway {
    async fn iniciar(
        &self,
        p: zylos_agente::subagentes::PedidoDelegacao,
    ) -> Result<String, String> {
        // F37.12/F37.13: skill isolada ou agente declarado em arquivo rodam como o bot do pai,
        // com o papel por cima.
        let papel = papel_do_pedido(&self.0, &p).await?;
        let bot = match &papel {
            Some(_) => p.bot_pai.clone(),
            None => p.perfil.clone().unwrap_or_else(|| p.bot_pai.clone()),
        };
        // O subagente pertence a quem é dono da execução pai e fica com o mais restrito entre
        // o modo dele e o do bot filho (37.4): um pai no modo plano não ganha um filho que escreve.
        let pai = self.0.execucoes.get(&p.pai_id).and_then(|e| {
            e.value().execucao.lock().ok().map(|x| {
                (
                    Identidade {
                        tenant: x.tenant.clone(),
                        dono: x.dono.clone(),
                        papeis: vec![crate::identidade::Papel::Operador],
                    },
                    x.aprovacao.modo,
                    // F37.27: o que a conversa desligou no pai vale para o filho.
                    crate::interruptores::herdadas(&x.aprovacao.negar),
                    x.escolha.editor.clone(),
                )
            })
        });
        let modo = pai.as_ref().map(|(_, m, _, _)| *m);
        let negar = pai
            .as_ref()
            .map(|(_, _, n, _)| n.clone())
            .unwrap_or_default();
        // 27.23: o filho age no mesmo editor, menos o que ganhou uma worktree só dele.
        let editor = pai
            .as_ref()
            .and_then(|(_, _, _, e)| e.clone())
            .filter(|_| p.worktree.is_none());
        let quem = pai.map(|(q, _, _, _)| q).unwrap_or_else(Identidade::local);
        let pai_id = p.pai_id.clone();
        let inicio = Inicio {
            vaga: crate::cotas::Vaga::Pessoa,
            profundidade_evento: 0,
            tarefa: p.tarefa,
            historico: Vec::new(),
            conversa_id: None,
            limites: p.limites,
            id: None,
            pai: Some((p.pai_id, p.profundidade)),
            anexos: Vec::new(),
            quem,
            sistema: None,
            cliente: Default::default(),
            modo,
            escolha: zylos_agente::EscolhaModelo {
                editor,
                ..Default::default()
            },
            fim: FimPedido {
                papel,
                negar,
                worktree: p.worktree,
                material: p.material,
                ..Default::default()
            },
        };
        let ajustes = if p.confere_o_pai {
            crate::coordenador::ajustes_de_quem_confere(&self.0, &pai_id)
        } else {
            Ajustes::default()
        };
        match iniciar_ajustado(&self.0, &bot, inicio, ajustes).await {
            Ok((id, _)) => Ok(id),
            Err(r) => Err(format!(
                "o subagente {bot} não começou (HTTP {}); confira se o bot existe",
                r.status()
            )),
        }
    }

    async fn esperar(
        &self,
        id: &str,
        cancelar_pai: CancellationToken,
    ) -> zylos_agente::subagentes::Delegado {
        let entrada = self.0.execucoes.get(id).map(|x| x.value().clone());
        let fim = match entrada {
            None => None,
            Some(entrada) => {
                // Uma filha pode esperar aprovação por horas; o pai espera junto.
                let limite = std::time::Duration::from_secs(24 * 3600);
                tokio::select! {
                    r = esperar_filha(&self.0, &entrada, limite) => Some(r),
                    _ = cancelar_pai.cancelled() => {
                        let _ = cancelar(&self.0, id);
                        entrada.execucao.lock().ok().map(|g| (g.clone(), 0.0))
                    }
                }
            }
        };
        // F110.4: o pai recebe o que a filha leu, e fecha junto.
        if fim.as_ref().is_some_and(|(e, _)| e.reservada) {
            zylos_egress::reservado::fechar();
        }
        match fim {
            Some((e, parado)) => zylos_agente::subagentes::Delegado {
                execucao_id: e.id.clone(),
                estado: e.estado,
                resposta: e
                    .resposta
                    .clone()
                    .or_else(|| zylos_agente::subagentes::parcial_de(&e)),
                erro: e.erro.clone(),
                gasto: e.gasto.clone(),
                fontes_lidas: e.fontes_lidas.iter().cloned().collect(),
                // A espera pelo provedor também não come o prazo do pai (34.10).
                segundos_parado: parado + e.gasto.segundos_esperando_provedor,
                sem_testar: e.deixou_sem_testar(),
            },
            None => zylos_agente::subagentes::Delegado {
                execucao_id: id.to_string(),
                estado: EstadoExecucao::Falhou,
                resposta: None,
                erro: Some("a execução do subagente sumiu".into()),
                gasto: Default::default(),
                fontes_lidas: Vec::new(),
                segundos_parado: 0.0,
                sem_testar: false,
            },
        }
    }

    fn cancelar(&self, id: &str) {
        let r = cancelar(&self.0, id);
        // 409: a filha terminou nesse meio tempo, nada a fazer.
        if !r.status().is_success() && r.status() != StatusCode::CONFLICT {
            tracing::warn!(execucao = %id, status = %r.status(), "não deu para cancelar o subagente largado");
        }
    }
}

/// Uma execução da árvore de um pai parada esperando uma pessoa.
#[derive(Debug, Clone)]
pub(crate) struct Esperando {
    pub id: String,
    pub bot: String,
    pub estado: EstadoExecucao,
    pub pendentes: Vec<zylos_pensar::conversa::ChamadaFerramenta>,
}

impl Esperando {
    fn json(&self) -> Value {
        json!({
            "execucao_id": self.id,
            "bot": self.bot,
            "estado": self.estado,
            "pendentes": zylos_agente::agui::a_mostra(&self.pendentes),
        })
    }
}

/// A execução da árvore de `raiz` (ela mesma, uma filha ou uma neta) parada esperando uma
/// pessoa (aprovação ou resposta), se houver. B7: o pedido de um subagente tem de aparecer
/// na execução-mãe, e a decisão dada na mãe tem de chegar a ele.
pub(crate) fn esperando_na_arvore(st: &ExecucoesState, raiz: &str) -> Option<Esperando> {
    // Uma passada só no mapa: (id, pai, a espera se houver). Sem pai e sem ser a raiz não
    // interessa.
    let nos: Vec<(String, Option<String>, Option<Esperando>)> = st
        .execucoes
        .iter()
        .filter_map(|kv| {
            let e = kv.value().execucao.lock().ok()?;
            if e.pai_id.is_none() && e.id != raiz {
                return None;
            }
            let espera = e.estado.aguardando().then(|| Esperando {
                id: e.id.clone(),
                bot: e.bot.clone(),
                estado: e.estado,
                pendentes: zylos_agente::valores_secretos::chamadas(
                    &e.pendentes,
                    &e.valores_secretos,
                ),
            });
            Some((e.id.clone(), e.pai_id.clone(), espera))
        })
        .collect();
    let mut nivel = vec![raiz.to_string()];
    for _ in 0..=zylos_agente::subagentes::MAX_PROFUNDIDADE {
        if let Some(e) = nos
            .iter()
            .filter(|(id, _, _)| nivel.contains(id))
            .find_map(|(_, _, e)| e.clone())
        {
            return Some(e);
        }
        nivel = nos
            .iter()
            .filter(|(_, pai, _)| pai.as_ref().is_some_and(|p| nivel.contains(p)))
            .map(|(id, _, _)| id.clone())
            .collect();
        if nivel.is_empty() {
            break;
        }
    }
    None
}

/// Põe um evento AG-UI no fluxo da execução `id` (se ela existe).
fn avisar_no_fluxo(st: &ExecucoesState, id: &str, ev: Value) {
    if let Some(e) = st.execucoes.get(id).map(|x| x.value().clone()) {
        e.registrar(vec![ev]);
    }
}

/// Espera a filha terminar. Enquanto ela (ou uma neta) espera uma pessoa, avisa o pai
/// (evento `zylos.subagente_aguardando` no fluxo dele) e conta o tempo parado, que o pai
/// desconta do próprio prazo. Devolve a filha no fim e os segundos parados.
async fn esperar_filha(
    st: &ExecucoesState,
    entrada: &Arc<Entrada>,
    limite: std::time::Duration,
) -> (zylos_agente::Execucao, f64) {
    let mut rx = entrada.aviso.subscribe();
    let ate = std::time::Instant::now() + limite;
    let (id, pai) = match entrada.execucao.lock() {
        Ok(e) => (e.id.clone(), e.pai_id.clone()),
        Err(_) => (String::new(), None),
    };
    let mut parado = 0.0;
    let mut avisada: Option<String> = None;
    loop {
        if let Ok(e) = entrada.execucao.lock() {
            if e.estado.terminou() || std::time::Instant::now() >= ate {
                return (e.clone(), parado);
            }
        }
        let espera = esperando_na_arvore(st, &id);
        if let Some(pai) = &pai {
            let agora = espera.as_ref().map(|x| x.id.clone());
            if agora != avisada {
                let ev = match &espera {
                    Some(x) => json!({
                        "type": "CUSTOM",
                        "name": "zylos.subagente_aguardando",
                        "value": {
                            "execucaoId": x.id,
                            "bot": x.bot,
                            "estado": x.estado,
                            "pendentes": zylos_agente::agui::a_mostra(&x.pendentes),
                            "decidir": format!("/api/v1/execucoes/{pai}/decidir"),
                        },
                    }),
                    None => json!({
                        "type": "CUSTOM",
                        "name": "zylos.subagente_retomou",
                        "value": {"execucaoId": avisada},
                    }),
                };
                avisar_no_fluxo(st, pai, ev);
                avisada = agora;
            }
        }
        let t = std::time::Instant::now();
        let falta = ate.saturating_duration_since(t);
        // O aviso da filha muda a cada evento dela; o da neta não chega aqui, e o tempo
        // curto cobre isso e a corrida entre ler o estado e esperar.
        let _ = tokio::time::timeout(
            falta.min(std::time::Duration::from_millis(250)),
            rx.changed(),
        )
        .await;
        if espera.is_some() {
            parado += t.elapsed().as_secs_f64();
        }
    }
}

/// Abre o pedido na caixa de aprovações quando a execução pausa.
struct ParaCaixa(ExecucoesState);

#[async_trait]
impl Observador for ParaCaixa {
    async fn evento(&self, ev: &EventoAgente, e: &Execucao) {
        let EventoAgente::AguardandoAprovacao { chamadas } = ev else {
            return;
        };
        let Some(p) = self.0.seguranca.caixa.clone() else {
            return;
        };
        abrir_na_caixa(&self.0, &p, &e.escondida(), chamadas).await;
    }
}

async fn abrir_na_caixa(
    st: &ExecucoesState,
    p: &crate::caixa_aprovacoes::Ponte,
    e: &Execucao,
    chamadas: &[zylos_pensar::conversa::ChamadaFerramenta],
) {
    let efeitos: std::collections::HashMap<String, zylos_ferramentas::Efeito> = st
        .ferramentas
        .read()
        .map(|r| {
            chamadas
                .iter()
                .filter_map(|c| r.perfil(&c.nome).map(|pf| (c.nome.clone(), pf.efeito)))
                .collect()
        })
        .unwrap_or_default();
    match p.abrir(e, chamadas, |n| efeitos.get(n).copied()).await {
        Ok(crate::caixa_aprovacoes::Aberto::AprovadoPorRegra(_)) => {
            let st = st.clone();
            let id = e.id.clone();
            tokio::spawn(async move {
                let decisao = Decisao {
                    aprovar: true,
                    motivo: Some("já permitido na caixa (sempre ou nesta conversa)".into()),
                    quem: Some("regra da caixa".into()),
                    resposta: None,
                    valor_usd: None,
                    pedido: None,
                    automatica: true,
                };
                let _ = decidir(&st, &id, decisao).await;
            });
        }
        Ok(_) => {}
        Err(err) => tracing::warn!(erro = %err, execucao = %e.id, "não abriu o pedido na caixa"),
    }
}

pub fn create_execucoes_router(st: ExecucoesState) -> Router {
    Router::new()
        .merge(crate::ferramentas_api::rotas())
        .merge(crate::conectores_api::rotas())
        .merge(crate::midia_api::rotas())
        .merge(crate::mcp_perguntas::rotas())
        .merge(crate::mcp_projetos::rotas())
        .merge(crate::apis_api::rotas())
        .merge(crate::composio_api::rotas())
        .merge(crate::mcp_servidor_api::rotas())
        .merge(crate::catalogo_operacoes::rotas())
        .merge(crate::telas_api::rotas())
        .merge(crate::cofre_tenant::rotas())
        .merge(crate::pje_api::rotas())
        .merge(crate::painel_dia_api::rotas())
        .merge(crate::painel_dia_api::rotas_do_aviso())
        .merge(crate::tokens_pessoais::rotas())
        .merge(crate::cotas::rotas())
        .merge(crate::ajustes_api::rotas())
        .merge(crate::recursos_api::rotas())
        .merge(crate::supervisao_api::rotas())
        .merge(crate::presenca::rotas())
        .merge(crate::ouvir_api::rotas())
        .merge(crate::voz_api::rotas())
        .merge(crate::auditoria::rotas())
        .merge(crate::vinculos::rotas())
        .merge(crate::agui_api::rotas())
        .merge(crate::rastro_api::rotas())
        .merge(crate::avaliacao_api::rotas())
        .merge(crate::julgamento_api::rotas())
        .merge(crate::crawl_api::rotas())
        .merge(crate::fluxos_api::rotas())
        .merge(crate::gatilhos_api::router())
        .merge(crate::planos_api::router())
        .merge(crate::desempenho_api::router())
        .merge(crate::ci_api::router())
        .merge(crate::soar_api::rotas())
        .merge(crate::empresas_api::rotas())
        .merge(crate::projetos_api::rotas())
        .merge(crate::projeto_agenda::rotas())
        .merge(crate::planilhas_api::rotas())
        .merge(crate::documentos_api::rotas())
        .merge(crate::caderno_api::rotas())
        .merge(crate::cerebro_anotar::rotas())
        .merge(crate::cerebro_levar::rotas())
        .merge(crate::cerebro_reservados::rotas())
        .merge(crate::cerebro_arrumar::rotas())
        .merge(crate::manifesto_api::rotas())
        .merge(crate::correcao_api::rotas())
        .merge(crate::canais_api::rotas())
        .merge(crate::canais_nativos::rotas())
        .merge(crate::sandboxes_api::rotas())
        .merge(crate::otimizacoes_api::rotas())
        .merge(crate::grafos_api::rotas())
        .merge(crate::telemetria_api::rotas())
        .merge(crate::nao_lidas::rotas())
        .merge(crate::acordar_api::rotas())
        .merge(crate::editor::rotas(st.areas.editores.clone()))
        .route("/bots/:nome/executar", post(post_executar))
        .route("/bots/:nome/memorias", get(get_memorias))
        .route(
            "/configuracao",
            get(crate::configuracao_api::get_configuracao).put(crate::configuracao_api::put_padrao),
        )
        .route("/execucoes", get(get_execucoes))
        .route("/resumo", get(crate::meu_mes::get_resumo))
        .route(
            "/automatizar/mapa",
            get(crate::meu_mes::get_perguntas).post(crate::meu_mes::post_mapa),
        )
        .route("/automatizar/uso", get(crate::meu_mes::get_uso))
        .route("/eventos/painel", get(crate::eventos_painel::get_painel))
        .route("/execucoes/previsao", get(get_previsao))
        .route(
            "/resumo-da-manha",
            get(crate::resumo_manha::get_resumo_da_manha),
        )
        .route(
            "/relatorio-diario",
            get(crate::relatorio_diario::get_relatorio_diario)
                .post(crate::relatorio_diario::post_relatorio_diario),
        )
        .route("/execucoes/:id", get(get_execucao))
        .route("/execucoes/:id/cancelar", post(post_cancelar))
        .route("/execucoes/:id/decidir", post(post_decidir))
        .route("/execucoes/:id/responder", post(post_responder))
        .route("/pedidos", get(get_pedidos))
        .route("/execucoes/:id/recibos", get(get_recibos))
        .route("/execucoes/:id/roteiro", get(get_roteiro))
        .route("/execucoes/:id/orientar", post(post_orientar))
        // F39.12: a fila das orientações que ainda não chegaram ao modelo.
        .route("/execucoes/:id/orientacoes", get(get_orientacoes))
        .route(
            "/execucoes/:id/orientacoes/:item",
            axum::routing::delete(delete_orientacao),
        )
        // F37.19: eventos de fora (CI, webhook) entram na execução por um link assinado.
        .route(
            "/execucoes/:id/eventos/link",
            post(crate::eventos_api::post_link),
        )
        .route("/eventos/:token", post(crate::eventos_api::post_evento))
        .route(
            "/execucoes/:id/visitante",
            post(crate::visitante_api::post_criar),
        )
        .route(
            "/execucoes/:id/visitantes",
            get(crate::visitante_api::get_lista),
        )
        .route(
            "/visitantes/:vid",
            axum::routing::delete(crate::visitante_api::delete_revogar),
        )
        .route("/visitante/:token", get(crate::visitante_api::get_ver))
        .route("/execucoes/:id/contexto", get(get_contexto))
        .route("/execucoes/:id/pontos", get(get_pontos))
        .route("/previas", get(get_previas).post(post_previa))
        .route("/execucoes/:id/diff", get(get_diff))
        .route("/execucoes/:id/voltar", post(post_voltar))
        .route("/execucoes/:id/compactar", post(post_compactar))
        .route("/execucoes/:id/modo", post(post_modo))
        .route("/execucoes/:id/bifurcar", post(post_bifurcar))
        .merge(crate::instantaneos_api::rotas())
        .merge(crate::quadros_api::rotas())
        .merge(crate::trajetorias_api::rotas())
        .with_state(st)
        // F39.77/F39.106: o mesmo pedido com a mesma `Idempotency-Key` não roda duas vezes.
        .layer(axum::middleware::from_fn_with_state(
            Arc::new(crate::operacoes::Operacoes::do_ambiente()),
            crate::operacoes::guardar,
        ))
}

/// Um turno anterior da conversa do chat (F37.26).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TurnoHistorico {
    papel: String,
    texto: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PedidoExecutar {
    /// Mensagens anteriores da conversa do chat (F37.26), da mais antiga para a mais nova.
    #[serde(default)]
    pub(crate) historico: Vec<TurnoHistorico>,
    /// Conversa temporária (F37.26): sem memória do tenant e sem as ferramentas de memória.
    #[serde(default)]
    temporaria: bool,
    /// Mensagem editada ou refeita: não recupera a execução que ela substitui (F71.1).
    #[serde(default)]
    refeita: bool,
    pub(crate) tarefa: String,
    #[serde(default)]
    pub(crate) conversa_id: Option<String>,
    #[serde(default)]
    limites: LimitesPedidos,
    /// Arquivos enviados antes por `POST /files` (o cockpit manda o que foi solto no chat).
    #[serde(default)]
    anexos: Vec<crate::files_api::Referencia>,
    /// Coleções de documentos já indexadas (o cockpit indexa a pasta solta no chat).
    #[serde(default)]
    colecoes: Vec<String>,
    /// Modo de permissão desta execução (37.4); sem ele, vale o do `bot.toml`.
    #[serde(default)]
    modo: Option<zylos_agente::ModoPermissao>,
    /// Outro modelo só para esta mensagem (F37.23): `"provedor/modelo"` ou `"provedor"`.
    /// Vazio = o do bot.
    #[serde(default)]
    pub(crate) modelo: Option<String>,
    /// Nível de raciocínio (F37.24): `baixo`, `medio`, `alto`, `muito_alto` ou `maximo`.
    #[serde(default)]
    raciocinio: Option<String>,
    /// Modo rápido/prioridade do provedor (F37.25): `true` liga, `false` desliga o do bot.
    /// Custa mais por token; vale só onde o provedor oferece.
    #[serde(default)]
    rapido: Option<bool>,
    /// Interruptores da conversa (F37.27): `web`, `pesquisa_profunda`, `conectores`.
    #[serde(default)]
    interruptores: Option<crate::interruptores::Interruptores>,
    /// Ponte do editor de código de onde veio o pedido (27.23), já anunciada em
    /// `PUT /editor/pontes/:id`.
    #[serde(default)]
    editor: Option<String>,
    /// Estilo das respostas (F37.22): `conciso` ou `explicativo`.
    #[serde(default)]
    estilo: Option<String>,
    /// Esquema JSON da resposta final (F37.10): a resposta volta em `resposta_estruturada`.
    #[serde(default)]
    formato: Option<serde_json::Value>,
    /// Condição de término (F37.8, `/objetivo`): a execução só conclui com ela cumprida.
    #[serde(default)]
    objetivo: Option<String>,
    /// Entrega declarada (F38.9): arquivos que precisam existir para a execução concluir.
    #[serde(default)]
    entrega: Option<Vec<String>>,
    /// O texto foi montado por um programa (a CLI resumindo uma pasta), não por uma pessoa: não
    /// tenta adivinhar o comando ou o fluxo que ele pede.
    #[serde(default)]
    texto_pronto: bool,
    /// Veio de um subagente (marca `ZYLOS_NINHADA`): só atribuição no rastro e no custo,
    /// não dá nem tira permissão.
    #[serde(default)]
    aninhada: bool,
    /// Texto de fora, já cercado (F87: páginas da extensão). Só o gateway preenche. Entra
    /// depois de todas as expansões, para nunca escolher um comando no lugar da pessoa, e tira
    /// todas as ferramentas da execução.
    #[serde(skip)]
    pub(crate) dados_de_fora: String,
    /// Quem mandou é uma pessoa no chat: "anota isso" (F89.12) vai para o caderno, sem modelo, e
    /// volta `{"resposta": "..."}` no lugar da execução.
    #[serde(default)]
    anotar: bool,
    /// Começar a partir de uma execução terminada (por id) ou de uma conversa
    /// (a execução terminada mais nova dela): a nova execução herda o envelope
    /// dos pedidos e arquivos daquela.
    #[serde(default)]
    a_partir_de: Option<String>,
}

/// Lê o modelo e o raciocínio pedidos no chat. Erro = mensagem para a pessoa.
pub(crate) fn escolha_do_pedido(
    modelo: Option<&str>,
    raciocinio: Option<&str>,
    rapido: Option<bool>,
) -> Result<zylos_agente::EscolhaModelo, String> {
    let modelo = modelo.map(str::trim).filter(|m| !m.is_empty());
    if let Some(m) = modelo {
        if !alvo_de_modelo_valido(m) {
            return Err(format!(
                "\"{}\" não é um nome de modelo",
                m.chars().take(60).collect::<String>()
            ));
        }
    }
    let raciocinio = match raciocinio.map(str::trim).filter(|r| !r.is_empty()) {
        None => None,
        Some(r) => Some(
            zylos_pensar::raciocinio::NivelRaciocinio::de_texto(r).ok_or_else(|| {
                "raciocínio: use baixo, medio, alto, muito_alto ou maximo".to_string()
            })?,
        ),
    };
    Ok(zylos_agente::EscolhaModelo {
        modelo: modelo.map(str::to_string),
        raciocinio,
        rapido,
        temporaria: false,
        texto_de_fora: false,
        tarefa_de_fora: false,
        so_o_pedido: None,
        conselheiro: None,
        editor: None,
    })
}

/// F37.25: o que a pessoa lê ao ligar o modo rápido.
pub const AVISO_RAPIDO: &str = "Modo rápido ligado: onde o provedor oferece (Anthropic e OpenAI), \
    cada token custa mais, em geral o dobro ou mais. Nos outros, segue no normal.";

/// `"provedor/modelo"` aceitável (`anthropic/claude-opus-5-5`, `ollama/qwen3:8b`,
/// `openrouter/meta-llama/llama-3`): sem espaço, sem `..`, até 150 caracteres.
pub(crate) fn alvo_de_modelo_valido(m: &str) -> bool {
    !m.is_empty()
        && m.len() <= 150
        && !m.starts_with(['-', '/'])
        && !m.contains("..")
        && m.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | ':' | '-' | '_' | '/' | '@'))
}

/// Mais anexos aceitos numa execução.
pub const MAX_ANEXOS: usize = 20;
/// Mais coleções de documentos citadas numa execução.
pub const MAX_COLECOES: usize = 5;

/// Linha que vai no fim da tarefa para o agente saber das coleções (nome, documentos).
pub fn nota_colecoes(colecoes: &[(String, usize)]) -> Option<String> {
    if colecoes.is_empty() {
        return None;
    }
    let lista = colecoes
        .iter()
        .map(|(n, d)| format!("\"{n}\" ({d} documentos)"))
        .collect::<Vec<_>>()
        .join(", ");
    Some(format!(
        "\n\n[Coleções de documentos indicadas pela pessoa: {lista}. Use documentos.buscar com `colecao` para consultar.]"
    ))
}

/// Maior imagem anexada que vai na mensagem: 5 MB em base64, o teto dos provedores.
const MAX_IMAGEM_ANEXO: u64 = 3_750_000;

fn inicio_de(caminho: &std::path::Path) -> Option<Vec<u8>> {
    use std::io::Read as _;
    let mut b = Vec::new();
    let arquivo = std::fs::File::open(caminho).ok()?;
    arquivo.take(12).read_to_end(&mut b).ok()?;
    Some(b)
}

/// O tipo da imagem pelos primeiros bytes (a extensão pode mentir).
fn mime_de_imagem(b: &[u8]) -> Option<&'static str> {
    if b.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if b.starts_with(b"\xff\xd8\xff") {
        Some("image/jpeg")
    } else if b.starts_with(b"GIF8") {
        Some("image/gif")
    } else if b.starts_with(b"RIFF") && b.get(8..12) == Some(b"WEBP") {
        Some("image/webp")
    } else {
        None
    }
}

/// As imagens anexadas: as que vão na própria mensagem e o nome das que não couberam.
#[derive(Default)]
struct ImagensAnexadas {
    na_mensagem: Vec<(String, zylos_pensar::conversa::Parte)>,
    de_fora: Vec<String>,
}

fn imagens_dos_anexos(anexos: &[crate::files_api::Guardado]) -> ImagensAnexadas {
    use base64::Engine as _;
    let mut r = ImagensAnexadas::default();
    for a in anexos {
        let Some(mime) = inicio_de(&a.caminho).and_then(|b| mime_de_imagem(&b)) else {
            continue;
        };
        let cabe = a.bytes <= MAX_IMAGEM_ANEXO
            && r.na_mensagem.len() < zylos_agente::imagens_pedido::MAX_IMAGENS_NO_PEDIDO;
        match cabe.then(|| std::fs::read(&a.caminho)) {
            Some(Ok(conteudo)) => r.na_mensagem.push((
                a.nome.clone(),
                zylos_pensar::conversa::Parte::Imagem {
                    mime: mime.into(),
                    base64: base64::engine::general_purpose::STANDARD.encode(&conteudo),
                },
            )),
            _ => r.de_fora.push(a.nome.clone()),
        }
    }
    r
}

/// Linha que vai no fim da tarefa para o agente saber dos anexos. `na_mensagem`: as imagens que
/// ele já recebe junto; `de_fora`: as que não couberam; `tem_ler`: o robô tem `arquivos.ler`.
pub fn nota_anexos(
    anexos: &[crate::files_api::Guardado],
    na_mensagem: &[String],
    de_fora: &[String],
    tem_ler: bool,
) -> Option<String> {
    if anexos.is_empty() {
        return None;
    }
    let lista = anexos
        .iter()
        .map(|a| format!("anexos/{} ({})", a.nome, tamanho_legivel(a.bytes)))
        .collect::<Vec<_>>()
        .join(", ");
    let mut nota = format!("\n\n[Arquivos anexados pela pessoa, no espaço de trabalho: {lista}.");
    if !na_mensagem.is_empty() {
        nota.push_str(&format!(
            " Já vão nesta mensagem, sem precisar abrir: {}.",
            na_mensagem.join(", ")
        ));
    }
    if !de_fora.is_empty() {
        nota.push_str(&format!(
            " Imagens que não couberam na mensagem e você não vai ver (diga isso à pessoa): {}.",
            de_fora.join(", ")
        ));
    }
    if na_mensagem.len() + de_fora.len() < anexos.len() {
        nota.push_str(if tem_ler {
            " Use arquivos.ler para abrir."
        } else {
            " Você não tem arquivos.ler: se nenhuma ferramenta sua abre estes arquivos, diga isso \
             à pessoa e não procure outro caminho."
        });
    }
    nota.push(']');
    Some(nota)
}

fn tamanho_legivel(b: u64) -> String {
    if b >= 1024 * 1024 {
        format!("{:.1} MB", b as f64 / (1024.0 * 1024.0))
    } else if b >= 1024 {
        format!("{} KB", b / 1024)
    } else {
        format!("{b} B")
    }
}

/// Copia os anexos para `<pasta>/anexos/` (a pasta da execução é nova, então nada de antes é
/// sobrescrito).
pub fn copiar_anexos(
    pasta: &std::path::Path,
    anexos: &[crate::files_api::Guardado],
) -> std::io::Result<()> {
    if anexos.is_empty() {
        return Ok(());
    }
    let destino = pasta.join("anexos");
    std::fs::create_dir_all(&destino)?;
    for a in anexos {
        std::fs::copy(&a.caminho, destino.join(&a.nome))?;
    }
    Ok(())
}

pub(crate) fn problema_simples(
    status: StatusCode,
    tipo: &str,
    titulo: &str,
    detalhe: String,
) -> Response {
    (
        status,
        [(axum::http::header::CONTENT_TYPE, "application/problem+json")],
        Json(json!({
            "type": format!("https://zylos.dev/errors/{tipo}"),
            "title": titulo,
            "status": status.as_u16(),
            "detail": detalhe,
        })),
    )
        .into_response()
}

/// O que é preciso para começar uma execução (pela API própria ou pelo AG-UI).
pub(crate) struct Inicio {
    pub(crate) tarefa: String,
    pub(crate) historico: Vec<zylos_pensar::conversa::Mensagem>,
    pub(crate) conversa_id: Option<String>,
    pub(crate) limites: LimitesPedidos,
    /// Id pedido por quem chama (o `runId` do AG-UI); senão um novo.
    pub(crate) id: Option<String>,
    /// Subagente: (execução pai, profundidade).
    pub(crate) pai: Option<(String, u32)>,
    /// Nível na cadeia de gatilhos por evento (0 = disparo manual, agenda ou webhook).
    /// Vai no `TaskCompleted` do fim para o limite de profundidade valer.
    pub(crate) profundidade_evento: u32,
    /// Arquivos já guardados (`/files`) que vão para `anexos/` no espaço da execução.
    pub(crate) anexos: Vec<crate::files_api::Guardado>,
    /// Quem pediu (F16): a execução fica no tenant e no dono dele.
    pub(crate) quem: Identidade,
    /// Troca a `ALMA.md` do bot só nesta execução (o otimizador de prompt, F25.1e).
    pub(crate) sistema: Option<String>,
    /// O que veio do cliente AG-UI (F25.1j).
    pub(crate) cliente: DoCliente,
    /// Modo de permissão pedido (37.4); `None` = o do `bot.toml`.
    pub(crate) modo: Option<zylos_agente::ModoPermissao>,
    /// Modelo e raciocínio escolhidos no chat (F37.23, F37.24); vazio = os do bot.
    pub(crate) escolha: zylos_agente::EscolhaModelo,
    /// Formato da resposta (F37.10) e condição de término (F37.8).
    pub(crate) fim: FimPedido,
    /// Pessoa ou trabalho automático (43.7: o automático deixa a última vaga da cota para a pessoa).
    pub(crate) vaga: crate::cotas::Vaga,
}

/// O que a execução precisa entregar no fim: formato garantido (F37.10) e condição de
/// término do `/objetivo` (F37.8). Leva também o papel de um subagente declarado em arquivo
/// ou de uma skill isolada (F37.12, F37.13).
#[derive(Debug, Clone, Default)]
pub(crate) struct FimPedido {
    pub(crate) formato: Option<serde_json::Value>,
    pub(crate) objetivo: Option<String>,
    /// Entrega declarada (F38.9).
    pub(crate) entrega: Option<Vec<String>>,
    pub(crate) papel: Option<crate::agentes_arquivo::PerfilArquivo>,
    /// Regras de `aprovacao.negar` só desta execução (interruptores da conversa, F37.27).
    pub(crate) negar: Vec<String>,
    /// Worktree própria do subagente (F37.15, `isolar`).
    pub(crate) worktree: Option<zylos_agente::worktree::Worktree>,
    /// Arquivos que o pai delegou ao subagente (F71.20).
    pub(crate) material: Vec<zylos_agente::material_delegado::Material>,
    /// A pessoa editou ou refez a mensagem: a execução anterior saiu da conversa e não entra
    /// na recuperação.
    pub(crate) refeita: bool,
}

/// O que o cliente AG-UI (CopilotKit) manda além da conversa (F25.1j).
#[derive(Default)]
pub(crate) struct DoCliente {
    /// Mensagens depois da última fala do usuário: a chamada a uma ferramenta do cliente e o
    /// resultado.
    pub(crate) depois: Vec<zylos_pensar::conversa::Mensagem>,
    pub(crate) ferramentas: Vec<zylos_pensar::conversa::DefinicaoFerramenta>,
    pub(crate) estado: Option<Value>,
    /// Contexto da tela e estado compartilhado, para o fim do prompt de sistema.
    pub(crate) nota_sistema: Option<String>,
    /// O pedido veio de um programa que um bot abriu (F39.71).
    pub(crate) aninhada: bool,
    /// A execução de origem pedida com `a_partir_de`, já resolvida em `post_executar`.
    pub(crate) origem: Option<crate::recuperacao_fonte::UltimaExecucao>,
}

/// O bot carregado e o agente pronto para uma execução.
struct Montado {
    agente: Arc<Agente>,
    /// Nível na cadeia de gatilhos por evento (ver [`Inicio::profundidade_evento`]).
    profundidade_evento: u32,
    vaga: Arc<Mutex<Option<std::sync::Weak<Entrada>>>>,
    /// Os segredos do processo e do cofre do tenant (F72.3).
    segredos: Arc<zylos_egress::varredura::Segredos>,
    pronto: zylos_pensar::BotPronto,
    /// F32.16: com `[modelos] rotear = "recompensa"`, a rota que anota o resultado no fim.
    rota: Option<Arc<zylos_agente::roteador::Rota>>,
}

/// Pastas que um bot pode usar como espaço fixo: `ZYLOS_PASTAS_APROVADAS`, separadas
/// como no `PATH` (`:` no Linux e macOS, `;` no Windows).
pub fn aprovadas_do_ambiente() -> Vec<std::path::PathBuf> {
    pastas_do_ambiente("ZYLOS_PASTAS_APROVADAS")
}

/// Se a pasta fixa do bot é uma cópia que ninguém vai guardar, como o checkout de um job do
/// GitHub Actions: está em `ZYLOS_PASTAS_DESCARTAVEIS`, que só quem sobe o gateway escreve.
/// Nela, escrever não pede aprovação.
fn pasta_descartavel(pasta: &std::path::Path) -> bool {
    pasta_aprovada(pasta, &pastas_do_ambiente("ZYLOS_PASTAS_DESCARTAVEIS")).is_ok()
}

fn pastas_do_ambiente(variavel: &str) -> Vec<std::path::PathBuf> {
    lista_de_pastas(crate::bots_api::ambiente(variavel))
}

pub(crate) fn lista_de_pastas(valor: Option<String>) -> Vec<std::path::PathBuf> {
    valor
        .map(|v| {
            std::env::split_paths(&v)
                .filter(|p| !p.as_os_str().is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// A pasta (canônica) se ela existe e fica dentro de uma das aprovadas.
pub fn pasta_aprovada(
    pasta: &std::path::Path,
    aprovadas: &[std::path::PathBuf],
) -> Result<std::path::PathBuf, String> {
    let p = pasta
        .canonicalize()
        .map_err(|e| format!("a pasta do espaço {} não abre: {e}", pasta.display()))?;
    if !p.is_dir() {
        return Err(format!("{} não é uma pasta", pasta.display()));
    }
    let ok = aprovadas
        .iter()
        .filter_map(|a| a.canonicalize().ok())
        .any(|a| p.starts_with(&a));
    if ok {
        Ok(p)
    } else {
        Err(format!(
            "{} não está em ZYLOS_PASTAS_APROVADAS; aprove a pasta antes de usá-la como espaço",
            pasta.display()
        ))
    }
}

/// Bot numa pasta real do computador (`[espaco] pasta`, 19.B8): com `somente_leitura`, as
/// ferramentas que escrevem saem; sem, cada escrita local passa a pedir aprovação (mexe em
/// arquivos de verdade, fora do espaço descartável da execução).
pub fn ajustar_para_pasta_real(
    ferramentas: Registro,
    aprovacao: &mut zylos_pensar::bots::SecaoAprovacao,
    somente_leitura: bool,
) -> Registro {
    use zylos_ferramentas::Efeito;
    let escreve = |r: &Registro, n: &str| {
        r.perfil(n)
            .is_some_and(|p| !matches!(p.efeito, Efeito::Leitura | Efeito::Rede))
    };
    if somente_leitura {
        return ferramentas.filtrar(|n| !escreve(&ferramentas, n));
    }
    let locais: Vec<String> = ferramentas
        .nomes()
        .filter(|n| {
            ferramentas
                .perfil(n)
                .is_some_and(|p| p.efeito == Efeito::EscritaLocal)
        })
        .map(str::to_string)
        .collect();
    for n in locais {
        if !aprovacao.sempre.contains(&n) {
            aprovacao.sempre.push(n.clone());
            aprovacao.sempre_pasta_real.push(n);
        }
    }
    ferramentas
}

/// O que há de errado nos `ganchos.toml` geral e dos bots, para o dono saber já na subida (um
/// arquivo inválido só aparecia na primeira execução).
pub(crate) fn avisos_dos_ganchos(pasta_bots: &std::path::Path) -> Vec<String> {
    let casa = zylos_pensar::casa_zylos(&crate::bots_api::ambiente);
    let ap = match zylos_ganchos::Aprovacoes::abrir(&zylos_ganchos::arquivo_aprovacoes(&casa)) {
        Ok(ap) => ap,
        Err(e) => return vec![e],
    };
    let bots = std::fs::read_dir(pasta_bots)
        .into_iter()
        .flatten()
        .flatten();
    let fontes: Vec<_> = std::iter::once(casa.join("ganchos.toml"))
        .chain(bots.map(|b| b.path().join("ganchos.toml")))
        .collect();
    zylos_ganchos::Ganchos::carregar(&fontes, &ap).1
}

/// Os ganchos aprovados que valem para o bot: `<dados>/ganchos.toml`,
/// `<bots>/<bot>/ganchos.toml` e, com pasta fixa, `<pasta>/.zylos/ganchos.toml` (F37.3).
/// Aprovações ilegíveis ou uma regra aprovada que não se lê: `Err` (a execução não sai sem
/// as regras do dono).
fn ganchos_do_bot(
    pasta_bots: &std::path::Path,
    bot: &str,
    projeto: Option<&std::path::Path>,
) -> Result<(zylos_ganchos::Ganchos, Vec<String>), String> {
    let casa = zylos_pensar::casa_zylos(&crate::bots_api::ambiente);
    let fontes = zylos_ganchos::fontes_padrao(&casa, pasta_bots, Some(bot), projeto);
    let ap = zylos_ganchos::Aprovacoes::abrir(&zylos_ganchos::arquivo_aprovacoes(&casa))?;
    // 63.6: o dono desliga um gancho pesado sem apagar a regra.
    let desligados = zylos_ganchos::ler_desligados(&zylos_ganchos::arquivo_desligados(&casa));
    zylos_ganchos::Ganchos::carregar_estrito(&fontes, &ap)
        .map(|(g, avisos)| (g.com_desligados(desligados), avisos))
}

/// F32.8: as políticas em camadas que valem para o bot: `<dados>/politicas.toml`,
/// `<pasta>/.zylos/politicas.toml` (com pasta fixa) e `<bots>/<bot>/politicas.toml`.
fn politicas_do_bot(
    pasta_bots: &std::path::Path,
    bot: &str,
    projeto: Option<&std::path::Path>,
) -> Result<zylos_pensar::politicas::Politicas, String> {
    use zylos_pensar::politicas::{Camada, Politicas};
    let casa = zylos_pensar::casa_zylos(&crate::bots_api::ambiente);
    let mut camadas = vec![(Camada::Instalacao, casa.join("politicas.toml"))];
    if let Some(projeto) = projeto {
        camadas.push((
            Camada::Projeto,
            projeto.join(".zylos").join("politicas.toml"),
        ));
    }
    camadas.push((Camada::Bot, pasta_bots.join(bot).join("politicas.toml")));
    let registro = casa.join(zylos_pensar::presenca::ARQUIVO);
    // 75.11: regra que sumiu de um arquivo não passa calada.
    for (_, caminho) in &camadas {
        zylos_pensar::presenca::conferir(
            &registro,
            caminho,
            zylos_pensar::presenca::Tipo::Politica,
        )
        .map_err(|e| e.to_string())?;
    }
    let bot_toml = pasta_bots.join(bot).join("bot.toml");
    zylos_pensar::presenca::conferir(&registro, &bot_toml, zylos_pensar::presenca::Tipo::Bot)
        .map_err(|e| e.to_string())?;
    Politicas::carregar(&camadas).map_err(|e| e.to_string())
}

/// Liga os ganchos dos mods (F41) aos do dono. Sem mods (o comum), não muda nada.
fn juntar_mods(
    ganchos: zylos_ganchos::Ganchos,
    gerente: Option<&Arc<zylos_mods::Gerente>>,
) -> zylos_ganchos::Ganchos {
    let Some(gerente) = gerente else {
        return ganchos;
    };
    // F59.7: os mods ficam fixos nesta execução; recarregar um mod no meio dela não muda o
    // que ela roda (a versão nova vale da próxima execução).
    let fixo = gerente.fixar();
    let dos_mods = fixo.ganchos();
    if dos_mods.is_empty() {
        return ganchos;
    }
    ganchos.juntar(dos_mods).com_wasm(Arc::new(fixo))
}

/// Para quem não é o tenant da instalação: o modelo escolhido no chat tem de ser um dos que
/// o bot já usa ou deixa usar (o principal, as reservas, os ajudantes, `[modelos] permitidos`).
/// Assim um tenant não gasta a chave da instalação num modelo caro que ninguém liberou.
pub(crate) fn modelo_permitido(base: &zylos_pensar::BotPronto, alvo: &str) -> bool {
    let alvo = alvo.trim();
    let principal = format!("{}/{}", base.provedor.nome, base.modelo);
    if alvo == principal || alvo == base.provedor.nome {
        return true;
    }
    let m = &base.bot.agente.modelos;
    m.reserva
        .iter()
        .chain(&m.ajudantes)
        .chain(&m.permitidos)
        .any(|x| x.trim() == alvo)
}

/// O que quem chama muda na execução além do bot (as conversas de projeto, F31).
#[derive(Default)]
pub(crate) struct Ajustes {
    /// Ferramentas a mais (as `mobile.*` trocam as do bot; ver `montar`).
    pub(crate) extras: Vec<Arc<dyn zylos_ferramentas::Ferramenta>>,
    /// Pasta de trabalho (a cópia git da conversa).
    pub(crate) pasta: Option<std::path::PathBuf>,
    /// Outro modelo: do mesmo provedor (`nome`) ou de outro (`provedor/nome`).
    pub(crate) modelo: Option<String>,
    /// As reservas no lugar das do bot, na mesma forma (F79.11); `None` fica com as do bot.
    pub(crate) reservas: Option<Vec<String>>,
    /// Só as ferramentas que não escrevem nem rodam nada.
    pub(crate) so_leitura: bool,
    /// F71.1: fonte de recuperação da execução anterior da conversa, quando o bot tem
    /// `[contexto] recuperacao = true`. Preenchida por `iniciar_ajustado` antes de
    /// `montar`; `None` = sem recuperação.
    pub(crate) recuperacao: Option<Arc<dyn zylos_agente::recuperacao::Fonte>>,
    /// A pessoa pediu para continuar de outra conversa: vale mesmo com
    /// `[contexto] recuperacao` desligado no bot.
    pub(crate) recuperacao_pedida: bool,
    /// O projeto da conversa, que pode ter modelo e raciocínio padrão (F39.39).
    pub(crate) projeto: Option<String>,
}

/// As ferramentas do tenant que a seção `[ferramentas]` do bot deixa usar.
fn ferramentas_do_bot(
    st: &ExecucoesState,
    tenant: &str,
    cofre: &crate::cofre_tenant::Valores,
    secao: &zylos_pensar::bots::SecaoFerramentas,
) -> Registro {
    let Ok(r) = st.ferramentas.read() else {
        return Registro::novo();
    };
    let mut base = ferramentas_do_tenant(st, &r, tenant, cofre);
    crate::composio_api::acrescentar(&mut base, tenant, cofre);
    base.para_bot(secao)
}

/// A pasta fixa do bot (`[espaco] pasta`), se este tenant e a lista de aprovadas deixam.
fn pasta_do_bot(
    tenant: &str,
    pasta: Option<&std::path::Path>,
) -> Result<Option<std::path::PathBuf>, Box<Response>> {
    let Some(p) = pasta else {
        return Ok(None);
    };
    // A pasta fixa é uma pasta desta máquina, a mesma para toda execução do bot: só o tenant
    // da instalação a usa (F16, auditoria; senão dois tenants dividiam os arquivos).
    if !crate::identidade::eh_tenant_da_instalacao(tenant) {
        return Err(Box::new(problema_simples(
            StatusCode::FORBIDDEN,
            "pasta-da-instalacao",
            "Bot com pasta fixa",
            "este bot trabalha numa pasta fixa desta máquina; só o tenant da instalação o roda"
                .into(),
        )));
    }
    pasta_aprovada(p, &aprovadas_do_ambiente())
        .map(Some)
        .map_err(|m| {
            Box::new(problema_simples(
                StatusCode::FORBIDDEN,
                "pasta-nao-aprovada",
                "Pasta do espaço não aprovada",
                m,
            ))
        })
}

/// As pastas fixas dos bots que este tenant pode rodar, sem repetir. Bot com `bot.toml` ruim ou
/// pasta não aprovada fica de fora.
pub(crate) fn pastas_fixas_dos_bots(
    pasta_bots: &std::path::Path,
    tenant: &str,
    aprovadas: &[std::path::PathBuf],
) -> Vec<std::path::PathBuf> {
    if !crate::identidade::eh_tenant_da_instalacao(tenant) {
        return Vec::new();
    }
    let mut pastas: Vec<_> = zylos_pensar::bots::listar(pasta_bots)
        .iter()
        .filter_map(|b| zylos_pensar::bots::carregar(pasta_bots, &b.nome).ok())
        .filter_map(|b| pasta_aprovada(&b.agente.espaco.pasta?, aprovadas).ok())
        .collect();
    pastas.sort();
    pastas.dedup();
    pastas
}

/// O que um bot pode usar fora de uma execução, com as regras dele (F85.8).
pub(crate) struct AlcanceDoBot {
    pub ferramentas: Registro,
    pub agente: zylos_pensar::bots::ConfigAgente,
    pub pasta: Option<std::path::PathBuf>,
}

/// As ferramentas, a aprovação e a pasta que o bot teria numa execução.
pub(crate) async fn alcance_do_bot(
    st: &ExecucoesState,
    tenant: &str,
    nome: &str,
) -> Result<AlcanceDoBot, Box<Response>> {
    let (pasta_bots, n) = (st.cfg.pasta_bots.clone(), nome.to_string());
    let (cofres, t) = (st.seguranca.cofres.clone(), tenant.to_string());
    let lido = tokio::task::spawn_blocking(move || {
        (
            zylos_pensar::bots::carregar(&pasta_bots, &n),
            cofres.valores(&t),
        )
    });
    let erro = |m: String| {
        Box::new(problema_simples(
            StatusCode::INTERNAL_SERVER_ERROR,
            "erro-interno",
            "Erro interno",
            m,
        ))
    };
    let (bot, cofre) = lido.await.map_err(|e| erro(e.to_string()))?;
    let bot = bot.map_err(|e| {
        Box::new(crate::bots_api::problema(
            &zylos_pensar::ErroPensar::do_bot(nome, e),
            format!("/api/v1/bots/{nome}/tela"),
        ))
    })?;
    let cofre = cofre.map_err(erro)?;
    let mut agente = bot.agente;
    let mut ferramentas = ferramentas_do_bot(st, tenant, &cofre, &agente.ferramentas);
    let pasta = pasta_do_bot(tenant, agente.espaco.pasta.as_deref())?;
    if pasta.is_some() {
        let so_le = agente.espaco.somente_leitura;
        ferramentas = ajustar_para_pasta_real(ferramentas, &mut agente.aprovacao, so_le);
    }
    Ok(AlcanceDoBot {
        ferramentas,
        agente,
        pasta,
    })
}

/// Carrega o bot e monta o agente com as ferramentas, os preços e os observadores.
#[allow(
    clippy::too_many_arguments,
    reason = "montar o agente exige bot, ajustes, modelo, preços e observadores"
)]
async fn montar(
    st: &ExecucoesState,
    tenant: &str,
    dono: &str,
    nome: &str,
    profundidade: u32,
    ajustes: Ajustes,
    escolha: &zylos_agente::EscolhaModelo,
    worktree: Option<&zylos_agente::worktree::Worktree>,
) -> Result<Montado, Box<Response>> {
    let Ajustes {
        extras,
        pasta,
        modelo,
        so_leitura,
        recuperacao,
        recuperacao_pedida,
        reservas,
        projeto: _,
    } = ajustes;
    let instancia = format!("/api/v1/bots/{nome}/executar");
    let cfg = st.cfg.clone();
    let n = nome.to_string();
    let cofres = st.seguranca.cofres.clone();
    let t = tenant.to_string();
    let alvo = escolha.modelo.clone();
    let do_projeto = modelo
        .map(|m| m.trim().to_string())
        .filter(|m| !m.is_empty());
    let qualquer_modelo = crate::identidade::eh_tenant_da_instalacao(tenant);
    let pronto = match tokio::task::spawn_blocking(move || {
        let cofre = cofres.valores(&t).map_err(ErroMontar::Cofre)?;
        let do_cofre = |k: &str| cofre.get(k).cloned();
        let base =
            zylos_pensar::preparar_com_cofre(&cfg, &crate::bots_api::ambiente, &do_cofre, &n)
                .map_err(ErroMontar::Bot)?;
        // F37.23: outro modelo escolhido no chat (de qualquer provedor configurado).
        if let Some(a) = alvo.as_deref() {
            if !qualquer_modelo && !modelo_permitido(&base, a) {
                return Err(ErroMontar::Modelo(format!(
                    "{a} não está entre os modelos que este bot deixa escolher \
                     (o principal, as reservas, os ajudantes e [modelos] permitidos)"
                )));
            }
        }
        // F79.11: `provedor/nome` só troca de provedor se ele existe e o tenant pode usá-lo.
        let de_outro = |alvo: &str| {
            (alvo.contains('/') && (qualquer_modelo || modelo_permitido(&base, alvo)))
                .then(|| {
                    zylos_pensar::preparar_alvo_com_cofre(
                        &cfg,
                        &crate::bots_api::ambiente,
                        &do_cofre,
                        &base,
                        alvo,
                    )
                    .ok()
                })
                .flatten()
        };
        let da_conversa = match (&alvo, do_projeto.as_deref()) {
            (None, Some(m)) => de_outro(m),
            _ => None,
        };
        let reservas = reservas.map(|v| {
            v.into_iter()
                .map(|r| match de_outro(&r) {
                    Some(_) => r,
                    None => format!("{}/{r}", base.provedor.nome),
                })
                .collect::<Vec<_>>()
        });
        let trocou = da_conversa.is_some();
        let mut pronto = match alvo.as_deref() {
            None => da_conversa.unwrap_or(base),
            Some(a) => zylos_pensar::preparar_alvo_com_cofre(
                &cfg,
                &crate::bots_api::ambiente,
                &do_cofre,
                &base,
                a,
            )
            .map_err(|e| ErroMontar::Modelo(e.to_string()))?,
        };
        if let Some(r) = reservas {
            pronto.bot.agente.modelos.reserva = r;
        }
        if let Some(m) = do_projeto.filter(|_| alvo.is_none() && !trocou) {
            pronto.modelo = m;
        }
        Ok((pronto, cofre))
    })
    .await
    {
        Ok(Ok(p)) => p,
        Ok(Err(ErroMontar::Bot(e))) => {
            return Err(Box::new(crate::bots_api::problema(&e, instancia)))
        }
        Ok(Err(ErroMontar::Modelo(e))) => {
            return Err(Box::new(problema_simples(
                StatusCode::UNPROCESSABLE_ENTITY,
                "modelo-indisponivel",
                "Modelo indisponível",
                format!("o modelo escolhido não pode ser usado: {e}"),
            )))
        }
        Ok(Err(ErroMontar::Cofre(e))) => {
            return Err(Box::new(problema_simples(
                StatusCode::INTERNAL_SERVER_ERROR,
                "cofre-ilegivel",
                "Cofre do tenant ilegível",
                e,
            )))
        }
        Err(_) => {
            return Err(Box::new(problema_simples(
                StatusCode::INTERNAL_SERVER_ERROR,
                "erro-interno",
                "Erro interno",
                "falha ao carregar o bot".into(),
            )))
        }
    };
    let (mut pronto, cofre) = pronto;
    // F37.24: o nível de raciocínio escolhido no chat vence o do bot.
    if let Some(n) = escolha.raciocinio {
        pronto.bot.agente.modelos.raciocinio = Some(n);
    }
    // F37.25: o modo rápido escolhido no chat vence o do bot. Ligar custa mais: fora do
    // tenant da instalação, só num bot em que o operador pôs `[modelos] rapido`.
    if let Some(r) = escolha.rapido {
        if r && !qualquer_modelo && pronto.bot.agente.modelos.rapido.is_none() {
            return Err(Box::new(problema_simples(
                StatusCode::FORBIDDEN,
                "rapido-nao-permitido",
                "Modo rápido não liberado",
                "este bot não libera o modo rápido (o operador decide com [modelos] rapido no bot.toml)"
                    .into(),
            )));
        }
        pronto.bot.agente.modelos.rapido = Some(r);
    }
    let mut ferramentas = ferramentas_do_bot(st, tenant, &cofre, &pronto.bot.agente.ferramentas);
    // F37.26: conversa temporária não lê nem grava a memória.
    if escolha.temporaria {
        ferramentas.remover_prefixo("memoria.");
        ferramentas.remover_prefixo("cerebro.");
    }
    // A pasta dada por quem chama (a cópia git da conversa, que o próprio zylos criou) vale
    // mais que a do bot.
    // Essa cópia é descartável e só desta conversa, então escrever nela não pede aprovação.
    let da_copia = pasta.is_some()
        || pronto
            .bot
            .agente
            .espaco
            .pasta
            .as_deref()
            .is_some_and(pasta_descartavel);
    let pasta_fixa = match (pasta, &pronto.bot.agente.espaco.pasta) {
        (Some(p), _) => Some(p),
        (None, p) => pasta_do_bot(tenant, p.as_deref())?,
    };
    // A cópia git da conversa de projeto (F31) é descartável: escrever nela não pede aprovação,
    // mas as instruções e os ganchos dela valem. F37.15: subagente com worktree própria trabalha nela. Ela foi criada pelo pai dentro da
    // pasta dele; aqui só confere que continua dentro do que o tenant pode usar.
    let (pasta_fixa, pasta_real, pasta_da_conversa) = match worktree {
        None => (
            pasta_fixa.clone(),
            pasta_fixa.is_some() && !da_copia,
            da_copia,
        ),
        Some(w) => {
            let espacos = st.espacos_do_tenant(tenant);
            let mut raizes = vec![espacos.clone()];
            if crate::identidade::eh_tenant_da_instalacao(tenant) {
                raizes.extend(aprovadas_do_ambiente());
            }
            let e_worktree = std::path::Path::new(&w.pasta)
                .parent()
                .is_some_and(|pai| pai.ends_with(zylos_agente::worktree::PASTA));
            match pasta_aprovada(std::path::Path::new(&w.pasta), &raizes).and_then(|p| {
                if e_worktree {
                    Ok(p)
                } else {
                    Err(format!("{} não é uma worktree de subagente", w.pasta))
                }
            }) {
                Ok(p) => {
                    let descartavel = espacos.canonicalize().is_ok_and(|e| p.starts_with(e));
                    (Some(p), !descartavel, false)
                }
                Err(m) => {
                    return Err(Box::new(problema_simples(
                        StatusCode::FORBIDDEN,
                        "worktree-fora",
                        "Worktree fora das pastas liberadas",
                        m,
                    )))
                }
            }
        }
    };
    // F37.16: `.zylos/mcp.toml` do repositório pede aprovação (ou liga o já aprovado).
    if pasta_real {
        if let Some(p) = &pasta_fixa {
            crate::mcp_projetos::ao_iniciar(st, p, tenant).await;
        }
    }
    if pasta_real {
        let so_le = pronto.bot.agente.espaco.somente_leitura;
        ferramentas = ajustar_para_pasta_real(ferramentas, &mut pronto.bot.agente.aprovacao, so_le);
    }
    // Ferramentas de quem chama (o coordenador do projeto, F31): valem além das do bot.
    // O coordenador só repassa o que as conversas fizeram (cada uma com o próprio juiz de
    // conclusão), então a execução dele não passa pelo juiz de evidência da F32.3.
    let coordenador = extras
        .iter()
        .any(|f| f.perfil().nome.starts_with("projeto."));
    for f in extras {
        // As mobile.* de quem chama trocam as do bot (o aparelho da conversa) e só valem se
        // o bot já pode usar aquela ferramenta.
        let nome = f.perfil().nome.clone();
        if nome.starts_with("mobile.") {
            if ferramentas.perfil(&nome).is_none() {
                continue;
            }
            ferramentas = ferramentas.filtrar(|n| n != nome);
        }
        if let Err(e) = ferramentas.registrar_arc(f) {
            tracing::warn!(erro = %e, "ferramenta extra não registrada");
        }
    }
    if so_leitura {
        ferramentas = ajustar_para_pasta_real(ferramentas, &mut pronto.bot.agente.aprovacao, true);
    }
    // 27.23 e 27.24: na conversa de um editor de código, arquivos, comandos e servidores MCP
    // são os do editor.
    if let Some(uso) = &escolha.editor {
        let bot = &mut pronto.bot.agente;
        ferramentas = crate::editor::NoEditor {
            pontes: &st.areas.editores,
            endereco: crate::editor::Endereco {
                tenant: tenant.to_string(),
                dono: dono.to_string(),
                ponte: uso.ponte.clone(),
            },
            uso,
            negadas: &bot.ferramentas.negadas,
            so_leitura: so_leitura || bot.espaco.somente_leitura,
            mesma_pasta: pasta_real && crate::editor::mesma_pasta(uso, pasta_fixa.as_deref()),
        }
        .aplicar(ferramentas, &mut bot.aprovacao);
    }
    // F40.12: o agente pode relatar uma brecha do ambiente em vez de usá-la.
    if pronto.bot.agente.contexto.limites_ambiente {
        for f in zylos_ferramentas::ambiente::todas() {
            if let Err(e) = ferramentas.registrar_arc(f) {
                tracing::warn!(erro = %e, "ambiente.relatar_fragilidade não registrada");
            }
        }
    }
    // `agente.delegar` com os bots que existem: o modelo não inventa nome (B14).
    if ferramentas.perfil(zylos_ferramentas::DELEGAR).is_some() {
        let pasta = st.cfg.pasta_bots.clone();
        // F37.13: os agentes declarados em arquivo também são perfis.
        let pastas_agentes = pastas_de_agentes(st, nome, tenant);
        let bots: Vec<String> = tokio::task::spawn_blocking(move || {
            let mut v: Vec<String> = zylos_pensar::bots::listar(&pasta)
                .into_iter()
                .filter(|b| b.problema.is_none())
                .map(|b| b.nome)
                .collect();
            for a in crate::agentes_arquivo::todos(&pastas_agentes) {
                if !v.contains(&a.nome) {
                    v.push(a.nome);
                }
            }
            v
        })
        .await
        .unwrap_or_default();
        ferramentas.remover_prefixo(zylos_ferramentas::DELEGAR);
        if let Err(e) =
            ferramentas.registrar(zylos_ferramentas::embutidas::Interna::delegar_para(&bots))
        {
            // O bot fica sem agente.delegar: avisa em vez de sumir calado.
            tracing::warn!(erro = %e, "agente.delegar não registrou; o bot não vai delegar");
        }
    }
    let vaga: Arc<Mutex<Option<std::sync::Weak<Entrada>>>> = Arc::new(Mutex::new(None));
    let rota = rota_do_bot(&pronto);
    let (cerebro, resumidor, juiz, revisor) = cerebros_do_bot(st, &pronto, &cofre, rota.clone());
    // F61.6: escolhido antes de o principal ir para o agente.
    let economico = economico_do_bot(st, &pronto, &cofre, cerebro.as_ref());
    // O egress desta execução também conhece os valores do cofre do tenant.
    let segredos = if cofre.is_empty() {
        st.seguranca.segredos.clone()
    } else {
        let mut s = (*st.seguranca.segredos).clone();
        for (nome, v) in cofre.iter() {
            s.acrescentar_nomeado(nome, v);
        }
        Arc::new(s)
    };
    let mut governanca = zylos_agente::governanca::GovernancaEgress::novo(
        &pronto.bot.agente.egress,
        segredos.clone(),
    )
    .com_tenant(tenant)
    .com_dono(dono);
    if let Some(l) = &st.seguranca.livro {
        governanca = governanca.com_livro(l.clone());
    }
    // F37.3: o tipo `modelo` dos ganchos usa o modelo barato (resumo) quando houver.
    let cerebro_ganchos = resumidor.clone().unwrap_or_else(|| cerebro.clone());
    // F37.8: a condição do `/objetivo` é conferida pelo modelo barato quando houver.
    let avaliador_condicao: Arc<dyn zylos_agente::condicao::AvaliadorCondicao> = Arc::new(
        zylos_agente::condicao::AvaliadorModelo::novo(cerebro_ganchos.clone()),
    );
    // Ganchos e instruções da pasta só numa pasta real já liberada, não numa worktree descartável.
    let pasta_projeto = pasta_fixa
        .clone()
        .filter(|_| pasta_real || pasta_da_conversa);
    // Quem confere o plano da tarefa: o primeiro modelo diferente do cérebro (`juiz` já traz o de
    // resumo).
    let conferente = juiz
        .iter()
        .chain(&revisor)
        .find(|c| !zylos_ferramentas::mesmo_modelo(c.modelo(), cerebro.modelo()))
        .cloned();
    // F40.7: o juiz de risco é uma instância limpa do mesmo cérebro (sem a conversa).
    let cerebro_juiz = cerebro.clone();
    // F41: mods do usuário e do projeto (só os assinados e aprovados; o gerente fica em cache e
    // só relê o que mudou). As ferramentas deles entram no registro do bot, e os recursos
    // nativos que o dono desligou (`zylos-cli mods desligar nativo:x`) saem.
    let casa_mods = zylos_pensar::casa_zylos(&crate::bots_api::ambiente);
    let gerente_mods = match crate::mods_api::gerente(pasta_projeto.clone()).await {
        Some((g, avisos)) => {
            for a in avisos {
                tracing::warn!(bot = %nome, "mods: {a}");
            }
            Some(g)
        }
        None => {
            tracing::warn!(bot = %nome, "mods: o carregamento falhou; seguindo sem mods");
            None
        }
    };
    if let Some(g) = &gerente_mods {
        let so_le = pasta_real && pronto.bot.agente.espaco.somente_leitura;
        let cfg_ferramentas = &pronto.bot.agente.ferramentas;
        crate::mods_api::registrar_ferramentas(&mut ferramentas, g, |n, efeito| {
            let escreve = !matches!(
                efeito,
                zylos_ferramentas::Efeito::Leitura | zylos_ferramentas::Efeito::Rede
            );
            cfg_ferramentas.permite(n) && !(so_le && escreve)
        });
    }
    crate::mods_api::aplicar_nativos(&mut ferramentas, &casa_mods);
    let mut agente = Agente::novo(cerebro, ferramentas)
        .com_coordenacao(st.coordenacao.clone())
        .com_governanca(Arc::new(governanca))
        .com_segredos(segredos_da_execucao(tenant, &cofre))
        .com_politica_http(pronto.bot.agente.http.clone())
        .com_paciencia(zylos_agente::paciencia::Paciencia::do_ambiente(
            &crate::bots_api::ambiente,
        ))
        .com_limites_do_bot(Limites::default().com_bot(&pronto.bot.agente.limites))
        .com_precificador(Arc::new(PrecosDoOperador(st.precos.clone())))
        .com_recibos(st.seguranca.recibos.clone())
        .com_deposito_ccr(st.deposito_ccr.clone())
        .com_contaminacoes(contaminacoes_do_processo(&pronto, &cofre))
        .com_espacos(st.espacos_do_tenant(tenant))
        .com_instantaneos(st.espacos_do_tenant(tenant).join(".instantaneos"))
        .com_fatos_projeto(crate::rastro_api::pasta_fatos(st, tenant))
        .com_avaliador_condicao(avaliador_condicao);
    if crate::limpeza_imagens::guarda_quadros() {
        agente = agente.com_capturas(st.espacos_do_tenant(tenant).join(".capturas"));
    }
    // Grava antes de mostrar: o `GET` e o SSE leem do Espelho, então quem vê um estado (por
    // exemplo "aguardando aprovação" com o motivo do egress) sabe que ele já está no banco e
    // sobrevive a um `kill -9` logo em seguida (o teste de caos do CPF pegou essa janela).
    if let Some(b) = &st.banco {
        // F72.5: se outro processo assumiu a execução, esta cópia para em vez de repetir ações.
        let vaga = vaga.clone();
        agente = agente.com_observador(Arc::new(GravadorComPosse {
            banco: b.clone(),
            ao_perder: Arc::new(move |id| {
                tracing::warn!(execucao = %id, "outro processo assumiu a execução; esta cópia para");
                let entrada = vaga.lock().ok().and_then(|v| v.as_ref()?.upgrade());
                if let Some(entrada) = entrada {
                    entrada.cancelar.cancel();
                }
            }),
        }));
        // F32.4: a reivindicação dos efeitos externos fica no mesmo SQLite do checkpoint.
        agente = agente.com_efeitos(b.clone());
        // 34.10: a orientação que espera a vez também.
        agente = agente.com_deposito_da_fila(b.clone());
    }
    agente = agente.com_observador(Arc::new(Espelho(vaga.clone())));
    // F34.12: "bot terminou" para os gatilhos do projeto.
    agente = agente.com_observador(Arc::new(crate::gatilhos_api::ParaGatilhos));
    if st.seguranca.caixa.is_some() {
        agente = agente.com_observador(Arc::new(ParaCaixa(st.clone())));
    }
    // F37.2: instruções de projeto. As da pasta só com pasta fixa (já aprovada); a do usuário
    // (`<casa>/ZYLOS.md`) só para o tenant da instalação, que é o dono desta máquina.
    if !pronto.bot.agente.espaco.ignorar_instrucoes && instrucoes_ligadas() {
        let casa = crate::identidade::eh_tenant_da_instalacao(tenant)
            .then(|| zylos_pensar::casa_zylos(&crate::bots_api::ambiente));
        agente = agente.com_instrucoes(zylos_agente::instrucoes::Origens {
            raiz: pasta_fixa
                .clone()
                .filter(|_| pasta_real || pasta_da_conversa),
            casa,
        });
    }
    if let Some(p) = pasta_fixa {
        agente = agente.com_pasta_fixa(p);
    }
    if let Some(r) = resumidor {
        agente = agente.com_resumidor(r);
    }
    // F65.10 (Victor, 16/12): conteúdo de fora passa também por um modelo, o barato quando há.
    if zylos_agente::classificador_injecao::ligado(&|k| std::env::var(k).ok()) {
        agente = agente.com_classificador_injecao(cerebro_ganchos.clone());
    }
    // `[modelos] ajudantes`: `modelo.perguntar` (antes do code mode, para entrar nos
    // namespaces do programa).
    let ajudantes = ajudantes_do_bot(st, &pronto, &cofre);
    if !ajudantes.is_empty() {
        agente = agente.com_ajudantes(ajudantes);
    }
    // F67.10: `computador.achar` (só onde o computador já está liberado para o bot).
    agente = agente.com_achar_na_tela(&|k| std::env::var(k).ok());
    // F61.6: perto do teto de gasto, o resto da execução vai a um modelo mais barato.
    if let Some(c) = economico {
        agente = agente.com_cerebro_economico(c);
    }
    // F37.9: `[modelos] conselheiro`, um modelo mais forte consultado quando o agente trava.
    if let Some(c) = conselheiro_do_bot(st, &pronto, &cofre, escolha.conselheiro.as_deref(), tenant)
    {
        agente = agente.com_conselheiro(Arc::new(c));
    }
    // F89.13: a frase que cita uma anotação passa pelo juiz; sem ele, pelo mesmo modelo, num
    // pedido limpo.
    agente = agente.com_conferente(juiz.first().unwrap_or(&cerebro_juiz).clone());
    // F32.3: o "terminei" só vale com evidência. Heurístico sempre; com `[modelos] juiz`, um
    // modelo (de preferência outro, não o que agiu) confere depois do heurístico.
    if !coordenador {
        let mut juizes = juiz.into_iter();
        agente = agente.com_juiz_objetivo(match juizes.next() {
            Some(j) => {
                Arc::new(zylos_agente::objetivo::JuizModelo::novo(j).com_reservas(juizes.collect()))
            }
            None => Arc::new(zylos_agente::objetivo::JuizHeuristico),
        });
    }
    // F40.3: depois de mudar arquivos, só encerra com `testes.rodar` verde (`[encerrar]`).
    // Depois dos testes verdes, uma passada automática do `simplificador-codigo`.
    let enc = pronto.bot.agente.encerrar;
    agente = agente.com_pre_parada(zylos_agente::pre_parada::Config {
        testar: enc.testar,
        exigir_mudanca: enc.exigir_mudanca,
        simplificar: enc.simplificar,
        podar_testes: enc.podar_testes,
    });
    // 68.15: documento lido até o fim, pedido todo respondido e fato com fonte.
    agente = agente.com_conferencia(zylos_agente::conferencia::Config {
        leitura: enc.conferir_leitura,
        partes: enc.conferir_partes,
        fatos: enc.conferir_fatos,
    });
    // F38.10: tarefa grande começa no modo plano e só muda algo depois de a pessoa aprovar um
    // resumo simples ("teste rápido" passa, com registro). A variável do sistema, quando não
    // está vazia, manda; senão vale o ajuste da tela (padrão: só bot que programa).
    let resumo = crate::ajustes::resumo_antes_efetivo(
        std::env::var("ZYLOS_RESUMO_ANTES").ok(),
        crate::ajustes::ler_ou_padrao().resumo_antes,
    );
    if let Some(cfg) = zylos_agente::porte::do_ambiente(resumo.as_deref()) {
        agente = agente.com_porte(cfg);
    }
    // Regras da tarefa: plano conferido por outro modelo antes de mexer nos arquivos.
    if std::env::var("ZYLOS_REGRAS_TAREFA").ok().as_deref() != Some("0") {
        agente = agente.com_regras_da_tarefa(conferente);
    }
    // F40.4: observações antigas em começo+fim (`[contexto]`).
    agente = agente
        .com_observacoes_antigas(pronto.bot.agente.contexto.observacoes_apos_turnos as usize)
        .com_memoria_experiencial(pronto.bot.agente.contexto.experiencia)
        .com_catalogo_memoria(pronto.bot.agente.contexto.catalogo_memoria);
    // F71.1: a fonte de recuperação só entra quando o interruptor do bot está ligado,
    // ou quando a pessoa pediu para continuar de outra conversa.
    if pronto.bot.agente.contexto.recuperacao || recuperacao_pedida {
        agente = agente.com_recuperacao(recuperacao);
    }
    if pronto.bot.agente.contexto.limites_ambiente {
        // A pasta da cópia git da conversa é descartável: não é a pasta do dono.
        let do_dono = pronto.bot.agente.espaco.pasta.is_some() && !da_copia;
        agente = agente
            .com_limites_ambiente(do_dono, do_dono && pronto.bot.agente.espaco.somente_leitura);
    }
    if let Some(r) = revisor {
        agente = agente.com_revisor(Arc::new(zylos_agente::revisor::RevisorModelo::novo(r)));
    }
    let cerebro_mobile = cerebro_juiz.clone();
    if pronto.bot.agente.aprovacao.juiz_risco {
        agente = agente.com_juiz_risco(Arc::new(zylos_agente::juiz::JuizLimpo::novo(cerebro_juiz)));
    }
    // F29 D3: `[mobile] modo = "cuidadoso"`: um verificador confere cada ação no celular.
    agente = agente.com_modo_mobile(
        pronto.bot.agente.mobile.modo,
        Arc::new(zylos_agente::cuidadoso::VerificadorModelo::novo(
            cerebro_mobile,
        )),
    );
    let delegador: Arc<dyn zylos_agente::subagentes::Delegador> =
        Arc::new(DelegadorGateway(st.clone()));
    agente = agente.com_delegador(delegador.clone(), profundidade);
    // F40.5: o coordenador de projeto não tem o juiz de evidência; um verificador separado
    // (subagente só de leitura) confere a conclusão quando algo mudou.
    if coordenador && pronto.bot.agente.encerrar.verificar_coordenador {
        agente = agente.com_verificador_final(Arc::new(
            zylos_agente::verificador::VerificadorSubagente::novo(delegador.clone(), profundidade),
        ));
    }
    // F32.8: políticas em camadas; a mais restritiva vence.
    match politicas_do_bot(&st.cfg.pasta_bots, nome, pasta_projeto.as_deref()) {
        Ok(p) => p.aplicar(&mut pronto.bot.agente.aprovacao),
        Err(m) => {
            let casa = zylos_pensar::casa_zylos(&crate::bots_api::ambiente);
            if let Ok(sit) = crate::regras_api::situacao(
                &casa,
                &st.cfg.pasta_bots,
                nome,
                pasta_projeto.as_deref(),
            ) {
                if !sit.mudancas.is_empty() {
                    let frases = sit.mudancas.join("; ");
                    return Err(Box::new((
                        StatusCode::UNPROCESSABLE_ENTITY,
                        [(axum::http::header::CONTENT_TYPE, "application/problem+json")],
                        Json(json!({
                            "type": "https://zylos.dev/errors/regras-mudaram",
                            "title": "As regras deste bot mudaram",
                            "status": 422,
                            "detail": format!("o bot {nome} está parado por segurança, porque as regras dele mudaram: {frases}. Se foi você quem mudou, aceite e envie a mensagem de novo; se não foi, não aceite e confira o arquivo do bot"),
                            "regras_mudadas": {
                                "bot": nome,
                                "projeto": pasta_projeto.as_deref().map(|p| p.display().to_string()),
                                "mudancas": sit.mudancas,
                                "hash": sit.hash,
                            },
                        })),
                    )
                        .into_response()));
                }
            }
            return Err(Box::new(problema_simples(
                StatusCode::UNPROCESSABLE_ENTITY,
                "politicas-invalidas",
                "Políticas inválidas",
                format!("{m}; confira com `zylos-cli politicas testar`"),
            )));
        }
    }
    // F37.3: ganchos do dono (geral, do bot e do projeto), só os aprovados na instalação.
    let (ganchos, avisos) = match ganchos_do_bot(&st.cfg.pasta_bots, nome, pasta_projeto.as_deref())
    {
        Ok(g) => g,
        Err(m) => {
            return Err(Box::new(problema_simples(
                StatusCode::CONFLICT,
                "ganchos-ilegiveis",
                "Regras (ganchos) ilegíveis",
                format!(
                "as regras aprovadas não puderam ser lidas: {m}; confira com `zylos-cli ganchos`"
            ),
            )))
        }
    };
    for a in avisos {
        tracing::warn!(bot = %nome, "{a}");
    }
    // F41: os ganchos dos mods (do usuário e do projeto), só os assinados e aprovados, rodam
    // depois das regras do dono, cada um na sua caixa de areia wasm.
    // F41.10: o dono pode desligar as próprias regras como recurso nativo (`nativo:ganchos`);
    // as defesas fixas do agente continuam valendo.
    let ganchos = if zylos_mods::nativo_ligado(&casa_mods, "ganchos") {
        ganchos
    } else {
        zylos_ganchos::Ganchos::vazio()
    };
    let ganchos = juntar_mods(ganchos, gerente_mods.as_ref());
    agente = agente.com_ganchos(Arc::new(ganchos.com_avaliadores(Arc::new(
        zylos_agente::ganchos::AvaliadoresAgente {
            cerebro: cerebro_ganchos,
            delegador: Some(delegador),
            profundidade,
        },
    ))));
    agente = agente.com_observador(Arc::new(crate::coordenador::ParaProjeto(st.clone())));
    // Code mode (F30): o bot pode escrever um programa que chama as ferramentas.
    let cm = &pronto.bot.agente.codigo_modo;
    let suporte = pronto
        .bot
        .agente
        .suporta_ferramentas
        .unwrap_or(pronto.provedor.suporta_ferramentas);
    let negado = pronto
        .bot
        .agente
        .ferramentas
        .negadas
        .iter()
        .any(|p| zylos_pensar::bots::casa_padrao(p, zylos_ferramentas::programa::PROGRAMA));
    if !negado && cm.ligado(&pronto.provedor.nome, suporte) {
        let opcoes =
            zylos_ferramentas::codigo::OpcoesCodigo::do_ambiente(&crate::bots_api::ambiente);
        let mut p = zylos_ferramentas::codigo::ProgramasWasm::novo(opcoes.wasm);
        p.skills = zylos_ferramentas::skills::raizes_do_ambiente(&crate::bots_api::ambiente);
        if let Some(t) = cm.tempo_s {
            p.limites.tempo = std::time::Duration::from_secs(t.clamp(1, 300));
        }
        if let Some(n) = cm.max_chamadas {
            p.limites.max_chamadas = n.clamp(1, 500);
        }
        // Visível desde a primeira volta. O modo sob demanda (`com_programa_sob_demanda`)
        // existe na biblioteca e no benchmark, mas o dono escolheu o sempre ligado em
        // 2026-12-09: nos 10 modelos da GhostCLI ele gastou menos no total das 20 tarefas.
        agente = agente.com_programas(Arc::new(p));
    }
    if let Some(x) = &st.otlp {
        agente = agente.com_observador(x.clone());
    }
    Ok(Montado {
        profundidade_evento: 0,
        agente: Arc::new(agente),
        vaga,
        segredos,
        pronto,
        rota,
    })
}

/// F32.16: memória de recompensa da instalação (`<dados>/roteador-recompensa.jsonl`),
/// lida uma vez e regravada a cada execução anotada.
fn memoria_recompensa() -> (
    Arc<Mutex<zylos_agente::recompensa::Memoria>>,
    std::path::PathBuf,
) {
    static MEMORIA: std::sync::OnceLock<(
        Arc<Mutex<zylos_agente::recompensa::Memoria>>,
        std::path::PathBuf,
    )> = std::sync::OnceLock::new();
    MEMORIA
        .get_or_init(|| {
            let arquivo = crate::dados::caminho("roteador-recompensa.jsonl");
            let memoria = zylos_agente::recompensa::Memoria::abrir(&arquivo).unwrap_or_else(|e| {
                tracing::warn!(erro = %e, "memória de recompensa ilegível; começando vazia");
                Default::default()
            });
            (Arc::new(Mutex::new(memoria)), arquivo)
        })
        .clone()
}

/// A rota desta execução, só com `[modelos] rotear = "recompensa"`.
fn rota_do_bot(pronto: &zylos_pensar::BotPronto) -> Option<Arc<zylos_agente::roteador::Rota>> {
    use zylos_agente::roteador::{Politica, Rota};
    let r = pronto.bot.agente.modelos.rotear.as_deref()?;
    (Politica::de_texto(r) == Some(Politica::Recompensa)).then(|| {
        let (memoria, arquivo) = memoria_recompensa();
        Arc::new(Rota::nova(memoria, Some(arquivo)))
    })
}

/// A nota de uma execução terminada para a memória de recompensa: 1 concluída, 0 quando o
/// modelo falhou na tarefa; `None` (sem sinal) quando o fim não diz nada sobre o modelo
/// (cancelada, orçamento, provedor fora).
fn nota_da_execucao(fim: &Execucao) -> Option<f32> {
    use zylos_agente::MotivoFim as M;
    match fim.estado {
        EstadoExecucao::Concluida => Some(1.0),
        EstadoExecucao::Falhou => match fim.motivo_fim {
            Some(M::Orcamento | M::Cancelada | M::ErroProvedor) | None => None,
            Some(_) => Some(0.0),
        },
        _ => None,
    }
}

/// `ZYLOS_INSTRUCOES=desligado` desliga a leitura de `ZYLOS.md`/`AGENTS.md`/`CLAUDE.md` (F37.2).
fn instrucoes_ligadas() -> bool {
    !crate::bots_api::ambiente("ZYLOS_INSTRUCOES")
        .is_some_and(|v| matches!(v.trim(), "desligado" | "0" | "nao" | "não" | "false"))
}

/// Põe a execução no mapa com o agente e roda `tarefa` em segundo plano.
fn lancar<F, Fut>(
    st: &ExecucoesState,
    m: Montado,
    execucao: Execucao,
    eventos: Vec<Value>,
    tarefa: F,
) -> Arc<Entrada>
where
    F: FnOnce(Arc<Agente>, Execucao, CancellationToken) -> Fut + Send + 'static,
    Fut: std::future::Future<Output = Execucao> + Send + 'static,
{
    let prof_evento = m.profundidade_evento;
    let rota = m.rota.clone();
    let entrada = Arc::new(
        Entrada::nova(
            execucao.clone(),
            Some(m.agente.clone()),
            st.banco.clone(),
            eventos,
        )
        .com_segredos(m.segredos.clone()),
    );
    if let Ok(mut v) = m.vaga.lock() {
        *v = Some(Arc::downgrade(&entrada));
    }
    st.guardar(entrada.id.clone(), entrada.clone());
    let cancelar = entrada.cancelar.clone();
    let e2 = entrada.clone();
    let agente = m.agente;
    let st2 = st.clone();
    // Publicação de TaskCompleted ao fim: clona o que precisa antes do spawn.
    let bus = st.event_bus.clone();
    // Nível da cadeia de gatilhos por evento: o herdado do disparo ou, num subagente,
    // o número de ancestrais (o maior dos dois).
    let prof = profundidade(st, &execucao).max(prof_evento);
    // F65.3: execução longa (passou de 2 min) mantém o PC acordado até acabar.
    zylos_sandbox::acordado::vigiar();
    tokio::spawn(async move {
        let _vez = e2.vez.lock().await;
        // Conta só depois de pegar a vez: esperando na fila não é trabalhando.
        let _acordado = zylos_sandbox::acordado::Pedido::novo();
        let t0 = std::time::Instant::now();
        let pasta = agente.pasta_da(&execucao);
        let fim = tarefa(agente, execucao, cancelar).await;
        if let Some(r) = &rota {
            if fim.estado.terminou() {
                // Grava o JSONL fora da thread do tokio (até 2.000 casos).
                let (r, nota) = (r.clone(), nota_da_execucao(&fim));
                let _ = tokio::task::spawn_blocking(move || r.anotar_fim(nota)).await;
            }
        }
        // F61.3: o resultado fica não lido até a pessoa abrir.
        crate::nao_lidas::registrar(&fim);
        revisar_se_terminou(&st2, &fim, pasta).await;
        if let Ok(mut g) = e2.execucao.lock() {
            *g = fim.clone();
        }
        // Publica TaskCompleted quando a execução termina (ok ou falha).
        if let Some(bus) = &bus {
            if fim.estado.terminou() {
                let outcome = match fim.estado {
                    EstadoExecucao::Concluida => "ok".to_string(),
                    // Pelo motivo tipado: "limite de passos/tempo" não é orçamento.
                    EstadoExecucao::Falhou
                        if fim.motivo_fim == Some(zylos_agente::MotivoFim::Orcamento) =>
                    {
                        "orcamento_atingido".to_string()
                    }
                    EstadoExecucao::Falhou => "falhou".to_string(),
                    EstadoExecucao::Cancelada => "cancelado".to_string(),
                    _ => "desconhecido".to_string(),
                };
                let ev = zylos_live_comm::event_types::ZylosEvent::TaskCompleted(
                    zylos_live_comm::event_types::TaskCompleted {
                        task_id: fim.id.clone(),
                        agent_id: fim.bot.clone(),
                        outcome,
                        duration_ms: t0.elapsed().as_millis() as u64,
                        profundidade: prof,
                    },
                );
                let topic = format!("{}.execucao.fim", fim.tenant);
                if let Err(e) = bus.publish(&topic, ev, 1).await {
                    tracing::warn!(
                        erro = %e,
                        execucao = %fim.id,
                        "não publicou TaskCompleted no barramento"
                    );
                }
            }
        }
    });
    entrada
}

/// F33: se alguma execução está rodando e quando foi a última atividade (para o curador e
/// o pesquisador só trabalharem com o zylos ocioso).
pub(crate) fn atividade(st: &ExecucoesState) -> (bool, Option<chrono::DateTime<chrono::Utc>>) {
    let mut rodando = false;
    let mut ultima = None;
    for e in st.execucoes.iter() {
        if let Ok(g) = e.execucao.lock() {
            if matches!(g.estado, EstadoExecucao::Rodando | EstadoExecucao::Pendente) {
                rodando = true;
            }
            ultima = ultima.max(Some(g.atualizada_em));
        }
    }
    (rodando, ultima)
}

/// F33 (33.5): as últimas `limite` execuções que terminaram, mais novas primeiro, para o
/// minerador de erros.
pub(crate) fn terminadas_recentes(st: &ExecucoesState, limite: usize) -> Vec<Execucao> {
    let mut v: Vec<Execucao> = st
        .execucoes
        .iter()
        .filter_map(|kv| {
            let e = kv.value().execucao.lock().ok()?;
            (e.estado.terminou() && !e.reservada).then(|| e.clone())
        })
        .collect();
    v.sort_by_key(|e| std::cmp::Reverse(e.criada_em));
    v.truncate(limite);
    v
}

/// F33: execução que terminou (concluída, com falha ou cancelada) conta os usos de skill; se é de
/// primeiro nível, vai para o revisor da evolução em segundo plano. As que esperam uma
/// pessoa ficam de fora (voltam a rodar depois).
///
/// 63.12: as falhas com prova viram ocorrências aqui, também nas subexecuções (é nelas que o
/// código costuma rodar). `pasta` é onde a execução trabalhou, para conferir o arquivo citado.
async fn revisar_se_terminou(
    st: &ExecucoesState,
    fim: &Execucao,
    pasta: Option<std::path::PathBuf>,
) {
    let Some(evo) = st.memoria.evolucao.clone() else {
        return;
    };
    // F37.26: conversa temporária não ensina nada à evolução. F87: página da internet também não.
    // F110.4: nem a que leu algo de um cliente que não sai do computador.
    if fim.escolha.temporaria
        || fim.escolha.texto_de_fora
        || fim.escolha.tarefa_de_fora
        || fim.reservada
    {
        return;
    }
    // Cancelada também: o rastro bruto de toda conversa terminada fica gravado.
    if !fim.estado.terminou() {
        return;
    }
    // Subexecuções contam uso de skill, mas a revisão é da conversa de primeiro nível.
    crate::evolucao_api::contar_usos(&evo, fim);
    let licoes = crate::evolucao_api::licoes_da(fim, pasta).await;
    if fim.pai_id.is_some() && licoes.is_empty() {
        return;
    }
    let cerebro = cerebro_do_bot(st, &fim.tenant, &fim.bot).await;
    crate::evolucao_api::registrar_licoes(
        evo.clone(),
        cerebro.as_ref().ok().cloned(),
        st.precos.clone(),
        licoes,
        fim,
    );
    if fim.pai_id.is_some() {
        return;
    }
    crate::evolucao_api::anotar_falhas(&evo, fim);
    match cerebro {
        Ok(cerebro) => crate::evolucao_api::revisar_em_segundo_plano(
            evo,
            cerebro,
            st.precos.clone(),
            crate::evolucao_api::conversa_da(fim),
        ),
        Err(e) => tracing::debug!(erro = %e, bot = %fim.bot, "revisão sem modelo"),
    }
}

/// Carrega o bot, monta o agente e começa a execução em segundo plano.
/// O modelo de um bot, para usos fora do laço (o juiz das avaliações).
pub(crate) async fn cerebro_do_bot(
    st: &ExecucoesState,
    tenant: &str,
    nome: &str,
) -> Result<Arc<dyn zylos_agente::Cerebro>, String> {
    let cfg = st.cfg.clone();
    let n = nome.to_string();
    let cofres = st.seguranca.cofres.clone();
    let t = tenant.to_string();
    let (pronto, cofre) = tokio::task::spawn_blocking(move || {
        let cofre = cofres.valores(&t)?;
        zylos_pensar::preparar_com_cofre(
            &cfg,
            &crate::bots_api::ambiente,
            &|k| cofre.get(k).cloned(),
            &n,
        )
        .map(|p| (p, cofre))
        .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())??;
    Ok(cerebros_do_bot(st, &pronto, &cofre, None).0)
}

/// F61.8: o modelo barato (`[modelos] resumo`) de um bot, mascarado; `None` sem ele.
pub(crate) async fn resumidor_do_bot(
    st: &ExecucoesState,
    tenant: &str,
    nome: &str,
) -> Option<Arc<dyn zylos_agente::Cerebro>> {
    let cfg = st.cfg.clone();
    let n = nome.to_string();
    let cofres = st.seguranca.cofres.clone();
    let t = tenant.to_string();
    let (pronto, cofre) = tokio::task::spawn_blocking(move || {
        let cofre = cofres.valores(&t).ok()?;
        zylos_pensar::preparar_com_cofre(
            &cfg,
            &crate::bots_api::ambiente,
            &|k| cofre.get(k).cloned(),
            &n,
        )
        .ok()
        .map(|p| (p, cofre))
    })
    .await
    .ok()??;
    pronto.bot.agente.modelos.resumo.as_ref()?;
    cerebros_do_bot(st, &pronto, &cofre, None).1
}

/// O bot pronto para rodar, como o tenant o vê.
async fn bot_pronto(
    st: &ExecucoesState,
    tenant: &str,
    nome: &str,
) -> Result<zylos_pensar::BotPronto, String> {
    let cfg = st.cfg.clone();
    let n = nome.to_string();
    let cofres = st.seguranca.cofres.clone();
    let t = tenant.to_string();
    tokio::task::spawn_blocking(move || {
        let cofre = cofres.valores(&t)?;
        zylos_pensar::preparar_com_cofre(
            &cfg,
            &crate::bots_api::ambiente,
            &|k| cofre.get(k).cloned(),
            &n,
        )
        .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// A `ALMA.md` do bot como o tenant a vê (o otimizador de prompt parte dela, F25.1e).
pub(crate) async fn alma_do_bot(
    st: &ExecucoesState,
    tenant: &str,
    nome: &str,
) -> Result<String, String> {
    Ok(bot_pronto(st, tenant, nome).await?.bot.alma)
}

/// Retrato do bot: SHA-256 do `Debug` do bot, do provedor e do modelo. Sem chave.
pub(crate) async fn retrato_do_bot(
    st: &ExecucoesState,
    tenant: &str,
    nome: &str,
) -> Result<String, String> {
    let p = bot_pronto(st, tenant, nome).await?;
    let texto = format!("{:?}\n{}\n{}", p.bot, p.provedor.nome, p.modelo);
    Ok(format!(
        "{:x}",
        <sha2::Sha256 as sha2::Digest>::digest(texto.as_bytes())
    ))
}

/// As ferramentas chamadas em cada execução do tenant, para o minerador de skills (F25.1e).
pub(crate) async fn trilhas_do_tenant(
    st: &ExecucoesState,
    tenant: &str,
) -> Vec<zylos_agente::minerador::Trilha> {
    use zylos_pensar::conversa::Mensagem;
    let mut v: Vec<(
        chrono::DateTime<chrono::Utc>,
        zylos_agente::minerador::Trilha,
    )> = st
        .execucoes
        .iter()
        .filter_map(|kv| {
            let e = kv.value().execucao.lock().ok()?;
            if e.tenant != tenant || e.pai_id.is_some() {
                return None;
            }
            let ferramentas: Vec<String> = e
                .mensagens
                .iter()
                .flat_map(|m| match m {
                    Mensagem::Assistente { chamadas, .. } => {
                        chamadas.iter().map(|c| c.nome.clone()).collect()
                    }
                    _ => Vec::new(),
                })
                .collect();
            Some((
                e.criada_em,
                zylos_agente::minerador::Trilha {
                    execucao_id: e.id.clone(),
                    bot: e.bot.clone(),
                    tarefa: e.tarefa.clone(),
                    ferramentas,
                    concluida: e.estado == EstadoExecucao::Concluida,
                },
            ))
        })
        .collect();
    v.sort_by_key(|x| x.0);
    v.into_iter().map(|x| x.1).collect()
}

/// De onde vem `{{cofre:NOME}}` numa execução (F28.7): o cofre do tenant e, só no tenant
/// local, as variáveis da instalação. Quem decide para onde cada segredo pode ir é o `[http]`
/// do bot (ou a API importada, para o segredo dela).
pub(crate) fn segredos_da_execucao(
    tenant: &str,
    cofre: &crate::cofre_tenant::Valores,
) -> zylos_ferramentas::http::Segredos {
    let cofre = cofre.clone();
    let local = tenant == zylos_agente::TENANT_LOCAL;
    zylos_ferramentas::http::Segredos::de(move |n| {
        cofre
            .get(n)
            .cloned()
            .or_else(|| local.then(|| crate::bots_api::ambiente(n)).flatten())
    })
}

enum ErroMontar {
    Bot(zylos_pensar::ErroPensar),
    Cofre(String),
    Modelo(String),
}

/// Prefixos de ferramentas presas à máquina da instalação: o navegador com o perfil (e os
/// logins) do dono, a tela e o teclado, o celular ligado por USB e os servidores do `mcp.toml`.
pub(crate) const FERRAMENTAS_DA_MAQUINA: &[&str] =
    &["navegador.", "computador.", "mobile.", "mcp."];

/// O registro que vale para o tenant (F16, auditoria): as integrações do cofre dele
/// ([`integracoes_do_tenant`]), os documentos do índice dele e, fora do tenant da instalação,
/// sem as ferramentas da máquina ([`FERRAMENTAS_DA_MAQUINA`]). A memória já separa por tenant
/// pelo `Contexto`.
pub(crate) fn ferramentas_do_tenant(
    st: &ExecucoesState,
    base: &Registro,
    tenant: &str,
    cofre: &crate::cofre_tenant::Valores,
) -> Registro {
    let mut r = integracoes_do_tenant(base, tenant, cofre);
    if let Err(e) = r.registrar_arc(crate::cerebro_busca::ferramenta(st)) {
        tracing::warn!(erro = %e, "busca do cérebro ignorada");
    }
    if tenant == zylos_agente::TENANT_LOCAL {
        return r;
    }
    if !crate::identidade::eh_tenant_da_instalacao(tenant) {
        for p in FERRAMENTAS_DA_MAQUINA {
            r.remover_prefixo(p);
        }
    }
    // Documentos: o índice do tenant, nunca o do local.
    let tinha_documentos = r.nomes().any(|n| n.starts_with("documentos."));
    r.remover_prefixo("documentos.");
    if tinha_documentos {
        match st.areas.documentos.indice(tenant) {
            Ok(i) => {
                for f in zylos_ferramentas::documentos::ferramentas(i) {
                    if let Err(e) = r.registrar_arc(f) {
                        tracing::warn!(erro = %e, "documentos do tenant ignorados");
                    }
                }
            }
            Err(e) => tracing::warn!(erro = %e, "índice de documentos do tenant indisponível"),
        }
    }
    r
}

/// As ferramentas de integração que valem para o tenant (F16 16.5): fora do tenant local, as
/// da instalação saem (o Slack do dono da máquina não é do tenant) e entram as feitas com os
/// tokens do cofre do tenant. No local, um token no cofre troca o da instalação.
fn integracoes_do_tenant(
    base: &Registro,
    tenant: &str,
    cofre: &crate::cofre_tenant::Valores,
) -> Registro {
    let local = tenant == zylos_agente::TENANT_LOCAL;
    let tem_token = crate::cofre_tenant::INTEGRACOES
        .iter()
        .any(|(t, _)| cofre.contains_key(*t));
    if local && !tem_token {
        return base.clone();
    }
    let mut r = base.clone();
    for (token, servico) in crate::cofre_tenant::INTEGRACOES {
        if !local || cofre.contains_key(token) {
            r.remover_prefixo(&format!("integracoes.{servico}."));
        }
    }
    // As URLs (`ZYLOS_*_API_URL`) são da instalação; os tokens, só do cofre.
    let ambiente = |n: &str| {
        if n.starts_with("ZYLOS_") {
            crate::bots_api::ambiente(n)
        } else {
            cofre.get(n).cloned()
        }
    };
    for f in crate::ferramentas_integracoes::do_ambiente(&ambiente) {
        if let Err(e) = r.registrar_arc(f) {
            tracing::warn!(erro = %e, "ferramenta de integração do cofre ignorada");
        }
    }
    r
}

/// O cérebro de um provedor: HTTP, ou um agente externo logado na assinatura (27.13/27.26,
/// só com `ZYLOS_ASSINATURA_COMO_CEREBRO=1`, conferido no `preparar`). O agente roda numa
/// pasta vazia própria do bot, com permissão só de leitura.
fn cerebro_de(st: &ExecucoesState, p: &zylos_pensar::BotPronto) -> Arc<dyn zylos_agente::Cerebro> {
    cerebro_com(st, p, None, false, None)
}

/// Como [`cerebro_de`], com o nível de raciocínio e o modo rápido (F37.24, F37.25) quando o
/// cérebro é um provedor HTTP. Agente externo (F27) decide isso sozinho.
fn cerebro_com(
    st: &ExecucoesState,
    p: &zylos_pensar::BotPronto,
    raciocinio: Option<zylos_pensar::raciocinio::NivelRaciocinio>,
    rapido: bool,
    legendas: Option<Arc<zylos_agente::legendas::Legendas>>,
) -> Arc<dyn zylos_agente::Cerebro> {
    use zylos_pensar::provedores::Lingua;
    let lingua = p.provedor.lingua;
    if !lingua.e_agente() {
        let cfg = st.cfg.clone();
        let guardar = move |provedor: &str, modelo: &str, limite: u32| {
            if let Err(e) = zylos_pensar::guardar_janela(&cfg, provedor, modelo, limite) {
                tracing::warn!(%e, "não guardou a janela aprendida");
            }
        };
        return CerebroProvedor::novo(st.cliente.clone(), p)
            .com_raciocinio(raciocinio)
            .com_rapido(rapido)
            .com_legendas(legendas)
            .com_ao_aprender_janela(Arc::new(guardar))
            .em_arc();
    }
    let amb = &crate::bots_api::ambiente;
    let op = zylos_ferramentas::agentes_externos::OpcoesAgentes::do_ambiente(amb);
    let nome = p.provedor.endereco.as_str();
    match op.por_nome(nome, lingua == Lingua::AgenteAcp) {
        Some(agente) => zylos_agente::CerebroAgente::novo(
            agente,
            &p.provedor.nome,
            &p.modelo,
            zylos_pensar::casa_zylos(amb)
                .join("cerebro-agente")
                .join(&p.bot.nome),
            p.tempo_limite,
        )
        .em_arc(),
        None => {
            // O catálogo já validou o nome; uma ficha ACP removida depois cai aqui e o
            // pedido HTTP falha com a mensagem de língua sem HTTP.
            tracing::warn!(bot = %p.bot.nome, agente = nome, "agente externo não encontrado");
            CerebroProvedor::novo(st.cliente.clone(), p).em_arc()
        }
    }
}

/// O cérebro do bot com as reservas de `[modelos] reserva` (na ordem) e o modelo de
/// `[modelos] resumo`. Reserva mal configurada (provedor que não existe, sem chave) fica de
/// fora com um aviso no log: a execução não deve parar por causa da reserva.
/// Principal (com reservas), resumidor, juízes de objetivo (o primeiro e as reservas, CÓRTEX C3)
/// e revisor de aprovações do bot.
pub(crate) type CerebrosDoBot = (
    Arc<dyn zylos_agente::Cerebro>,
    Option<Arc<dyn zylos_agente::Cerebro>>,
    Vec<Arc<dyn zylos_agente::Cerebro>>,
    Option<Arc<dyn zylos_agente::Cerebro>>,
);

/// F58.2: o que está afrouxado no processo para esta execução. A chave do modelo principal
/// conta como fora do cofre quando o provedor pede chave e o cofre do tenant não tem.
fn contaminacoes_do_processo(
    pronto: &zylos_pensar::BotPronto,
    cofre: &crate::cofre_tenant::Valores,
) -> zylos_agente::contaminacoes::Ambiente {
    let no_cofre = pronto
        .provedor
        .nome_chave
        .as_deref()
        .is_none_or(|k| cofre.get(k).is_some_and(|v| !v.trim().is_empty()));
    zylos_agente::contaminacoes::Ambiente {
        chave_fora_do_cofre: !no_cofre,
        ..zylos_agente::contaminacoes::Ambiente::do_processo(&crate::bots_api::ambiente)
    }
}

pub(crate) fn cerebros_do_bot(
    st: &ExecucoesState,
    pronto: &zylos_pensar::BotPronto,
    cofre: &crate::cofre_tenant::Valores,
    rota: Option<Arc<zylos_agente::roteador::Rota>>,
) -> CerebrosDoBot {
    let amb = &crate::bots_api::ambiente;
    let do_cofre = |k: &str| cofre.get(k).cloned();
    let um = |alvo: &str| match zylos_pensar::preparar_alvo_com_cofre(
        &st.cfg, amb, &do_cofre, pronto, alvo,
    ) {
        Ok(p) => Some(cerebro_de(st, &p)),
        Err(e) => {
            tracing::warn!(bot = %pronto.bot.nome, alvo, erro = %e, "modelo de [modelos] ignorado");
            None
        }
    };
    let modelos = &pronto.bot.agente.modelos;
    // F39.91: legendas automáticas quando o principal não tem visão.
    let legendas = modelos.legendas.as_deref().and_then(um).map(|c| {
        Arc::new(zylos_agente::legendas::Legendas::novo(Arc::new(
            zylos_agente::legendas::LegendadorCerebro::novo(c),
        )))
    });
    // F37.24: o raciocínio vale para o principal e as reservas (resumo, juiz e revisor
    // seguem no padrão do provedor: são chamadas pequenas e baratas).
    let n = modelos.raciocinio;
    let rapido = modelos.rapido.unwrap_or(false);
    let mut todos = vec![cerebro_com(st, pronto, n, rapido, legendas.clone())];
    todos.extend(modelos.reserva.iter().filter_map(|a| {
        zylos_pensar::preparar_alvo_com_cofre(&st.cfg, amb, &do_cofre, pronto, a)
            .map_err(|e| {
                tracing::warn!(bot = %pronto.bot.nome, alvo = a, erro = %e, "reserva de [modelos] ignorada");
            })
            .ok()
            .map(|p| cerebro_com(st, &p, n, rapido, legendas.clone()))
    }));
    let resumidor = modelos.resumo.as_deref().and_then(um);
    // F25.1k: `[modelos] rotear` troca a reserva simples pelo roteador.
    let principal: Arc<dyn zylos_agente::Cerebro> = match &modelos.rotear {
        Some(r) => {
            use zylos_agente::roteador::{CerebroRoteado, Opcao, Politica};
            let politica = Politica::de_texto(r).unwrap_or_else(|| {
                tracing::warn!(bot = %pronto.bot.nome, rotear = %r, "[modelos] rotear desconhecido; usando ordem");
                Politica::Ordem
            });
            let opcoes = todos
                .into_iter()
                .map(|c| Opcao {
                    custo_volta: st.precos.custo_usd(c.provedor(), c.modelo(), 1_000, 250),
                    cerebro: c,
                })
                .collect();
            let roteado = CerebroRoteado::novo(opcoes, politica);
            Arc::new(match rota {
                Some(r) if politica == Politica::Recompensa => roteado.com_rota(r),
                _ => roteado,
            })
        }
        None => zylos_agente::CerebroComReserva::ou_unico(todos),
    };
    // F65.12: "rolar", "voltar", "próxima aba", "digitar X" saem sem esperar o modelo.
    let principal: Arc<dyn zylos_agente::Cerebro> =
        Arc::new(zylos_agente::comando_rapido::CerebroRapido::novo(principal));
    // Juiz de objetivo (F32.3): `[modelos] juiz`; sem ele, o modelo de resumo (barato e
    // diferente do principal); sem nenhum dos dois, só o heurístico. CÓRTEX C3: com os dois,
    // o resumo fica de reserva do juiz (juiz vazio 3 vezes desce para ele).
    let mut alvos_juiz: Vec<&str> = Vec::new();
    for a in [modelos.juiz.as_deref(), modelos.resumo.as_deref()]
        .into_iter()
        .flatten()
    {
        if !alvos_juiz.contains(&a) {
            alvos_juiz.push(a);
        }
    }
    let juizes: Vec<_> = alvos_juiz.into_iter().filter_map(um).collect();
    // F35.7: segredos do operador e valores do cofre (e chaves, CPF, cartão...) nunca vão ao
    // provedor; o modelo vê marcas como [[SEGREDO_1]] e a resposta volta com os valores aqui.
    let segredos = segredos_do_bot(st, cofre);
    let principal =
        zylos_agente::mascara_provedor::CerebroMascarado::envolver(principal, segredos.clone());
    let envolver = |c: Arc<dyn zylos_agente::Cerebro>| {
        zylos_agente::mascara_provedor::CerebroMascarado::envolver_ajudante(
            c,
            segredos.clone(),
            Some(principal.clone()),
        )
    };
    // Revisor de aprovações (F32.2): só com `[aprovacao] revisor`; desligado por padrão.
    let revisor = pronto.bot.agente.aprovacao.revisor.as_deref().and_then(um);
    let resumidor = resumidor.map(envolver);
    let juizes = juizes.into_iter().map(envolver).collect();
    let revisor = revisor.map(envolver);
    (principal, resumidor, juizes, revisor)
}

/// O que a máscara (F35.7) nunca deixa ir a um provedor: segredos do operador e do cofre.
fn segredos_do_bot(
    st: &ExecucoesState,
    cofre: &crate::cofre_tenant::Valores,
) -> zylos_egress::varredura::Segredos {
    let mut segredos = (*st.seguranca.segredos).clone();
    for v in cofre.values() {
        segredos.acrescentar(v);
    }
    segredos
}

/// Um modelo deste bot, com a máscara (F35.7 e 89.6).
fn cerebro_mascarado(
    st: &ExecucoesState,
    p: &zylos_pensar::BotPronto,
    cofre: &crate::cofre_tenant::Valores,
) -> Arc<dyn zylos_agente::Cerebro> {
    zylos_agente::mascara_provedor::CerebroMascarado::envolver(
        CerebroProvedor::novo(st.cliente.clone(), p).em_arc(),
        segredos_do_bot(st, cofre),
    )
}

/// Os modelos de `[modelos] ajudantes`. Alvo mal configurado fica de fora com um aviso.
fn ajudantes_do_bot(
    st: &ExecucoesState,
    pronto: &zylos_pensar::BotPronto,
    cofre: &crate::cofre_tenant::Valores,
) -> Vec<zylos_agente::ajudantes::Ajudante> {
    let amb = &crate::bots_api::ambiente;
    let do_cofre = |k: &str| cofre.get(k).cloned();
    pronto
        .bot
        .agente
        .modelos
        .ajudantes
        .iter()
        .filter_map(|alvo| {
            match zylos_pensar::preparar_alvo_com_cofre(&st.cfg, amb, &do_cofre, pronto, alvo) {
                Ok(p) => Some(zylos_agente::ajudantes::Ajudante {
                    alvo: alvo.trim().to_string(),
                    cerebro: cerebro_mascarado(st, &p, cofre),
                }),
                Err(e) => {
                    tracing::warn!(bot = %pronto.bot.nome, alvo, erro = %e, "ajudante de [modelos] ignorado");
                    None
                }
            }
        })
        .collect()
}

/// O modelo de `[modelos] conselheiro`. Alvo mal configurado fica de fora com um aviso.
/// F61.6: o modelo econômico do bot: `[modelos] economico` ou, sem ele, a reserva mais barata
/// que o principal pela tabela de preços. Sai mascarado como o principal (F35.7).
fn economico_do_bot(
    st: &ExecucoesState,
    pronto: &zylos_pensar::BotPronto,
    cofre: &crate::cofre_tenant::Valores,
    principal: &dyn zylos_agente::Cerebro,
) -> Option<Arc<dyn zylos_agente::Cerebro>> {
    let amb = &crate::bots_api::ambiente;
    let do_cofre = |k: &str| cofre.get(k).cloned();
    let modelos = &pronto.bot.agente.modelos;
    let preparar = |alvo: &str| {
        zylos_pensar::preparar_alvo_com_cofre(&st.cfg, amb, &do_cofre, pronto, alvo)
            .map_err(|e| {
                tracing::warn!(bot = %pronto.bot.nome, alvo, erro = %e, "modelo econômico ignorado");
            })
            .ok()
            .map(|p| cerebro_de(st, &p))
    };
    let custo =
        |c: &dyn zylos_agente::Cerebro| st.precos.custo_usd(c.provedor(), c.modelo(), 1_000, 250);
    // A reserva mais barata que o principal; vale também quando o `economico` dito não sobe.
    let da_reserva = || {
        let teto = custo(principal)?;
        modelos
            .reserva
            .iter()
            .filter_map(|a| preparar(a))
            .filter_map(|c| custo(c.as_ref()).map(|v| (v, c)))
            .filter(|(v, _)| *v < teto)
            .min_by(|(a, _), (b, _)| a.total_cmp(b))
            .map(|(_, c)| c)
    };
    let escolhido = match modelos.economico.as_deref().map(str::trim) {
        Some(alvo) if !alvo.is_empty() => preparar(alvo).or_else(da_reserva)?,
        _ => da_reserva()?,
    };
    Some(zylos_agente::mascara_provedor::CerebroMascarado::envolver(
        escolhido,
        segredos_do_bot(st, cofre),
    ))
}

fn conselheiro_do_bot(
    st: &ExecucoesState,
    pronto: &zylos_pensar::BotPronto,
    cofre: &crate::cofre_tenant::Valores,
    escolhido: Option<&str>,
    tenant: &str,
) -> Option<zylos_agente::conselheiro::Conselheiro> {
    let modelos = &pronto.bot.agente.modelos;
    // `/conselheiro <modelo>` (F47.10): outro tenant só usa os modelos que o bot deixa escolher.
    let escolhido = escolhido.map(str::trim).filter(|a| {
        let ok = crate::identidade::eh_tenant_da_instalacao(tenant)
            || modelo_permitido(pronto, a)
            || modelos.conselheiro.as_deref().map(str::trim) == Some(*a);
        if !ok {
            tracing::warn!(bot = %pronto.bot.nome, alvo = %a, "conselheiro do /conselheiro não permitido para o tenant; uso o do bot");
        }
        ok
    });
    let alvo = escolhido.or(modelos.conselheiro.as_deref())?.trim();
    if alvo.is_empty() {
        return None;
    }
    let amb = &crate::bots_api::ambiente;
    let do_cofre = |k: &str| cofre.get(k).cloned();
    match zylos_pensar::preparar_alvo_com_cofre(&st.cfg, amb, &do_cofre, pronto, alvo) {
        Ok(p) => Some(zylos_agente::conselheiro::Conselheiro::novo(
            alvo,
            cerebro_mascarado(st, &p, cofre),
            modelos
                .conselheiro_max
                .unwrap_or(zylos_agente::conselheiro::MAX_CONSULTAS_PADRAO),
        )),
        Err(e) => {
            tracing::warn!(bot = %pronto.bot.nome, alvo, erro = %e, "conselheiro de [modelos] ignorado");
            None
        }
    }
}

/// F71.1 e F71.2: a fonte de recuperação do próximo início. Só a mesma conversa, o
/// mesmo tenant, o mesmo dono e o mesmo bot; a mais nova vence. Sem conversa ou sem
/// execução anterior, devolve uma fonte vazia, para o aviso de recuperação ficar
/// registrado mesmo sem nada a recuperar; mensagem refeita também (`refeita`).
fn fonte_recuperacao(
    st: &ExecucoesState,
    bot: &str,
    pedido: &Inicio,
) -> Arc<dyn zylos_agente::recuperacao::Fonte> {
    let conversa = pedido.conversa_id.as_deref();
    let Some(conversa) = conversa.filter(|_| !pedido.fim.refeita) else {
        return Arc::new(crate::recuperacao_fonte::UltimaExecucao::nenhuma());
    };
    let mut melhor: Option<(
        chrono::DateTime<chrono::Utc>,
        crate::recuperacao_fonte::UltimaExecucao,
    )> = None;
    for entrada in st.execucoes.iter() {
        let Ok(e) = entrada.execucao.lock() else {
            continue;
        };
        if !e.estado.terminou()
            || e.conversa_id.as_deref() != Some(conversa)
            || e.tenant != pedido.quem.tenant
            || e.dono != pedido.quem.dono
            || e.bot != bot
        {
            continue;
        }
        if melhor
            .as_ref()
            .is_none_or(|(data, _)| e.atualizada_em > *data)
        {
            melhor = Some((
                e.atualizada_em,
                crate::recuperacao_fonte::UltimaExecucao::de(&e),
            ));
        }
    }
    match melhor {
        Some((_, fonte)) => Arc::new(fonte) as Arc<dyn zylos_agente::recuperacao::Fonte>,
        None => Arc::new(crate::recuperacao_fonte::UltimaExecucao::nenhuma()),
    }
}

/// F110.4: põe em vigor a lista de clientes que não saem do computador e diz se esta execução já
/// começa fechada: o pai dela ou a conversa já leram algo de um deles. Sem ler a lista, nada roda.
async fn cliente_reservado(st: &ExecucoesState, pedido: &Inicio) -> Result<bool, Box<Response>> {
    let (cadernos, tenant) = (st.areas.cadernos.clone(), pedido.quem.tenant.clone());
    let lida = tokio::task::spawn_blocking(move || {
        crate::cerebro_reservados::valer(&cadernos, &tenant).map_err(|e| e.to_string())
    })
    .await
    .unwrap_or_else(|e| Err(e.to_string()));
    if let Err(erro) = lida {
        tracing::error!(erro, "não li os clientes que não saem do computador");
        return Err(Box::new(problema_simples(
            StatusCode::INTERNAL_SERVER_ERROR,
            "clientes-reservados",
            "Não comecei",
            "não consegui ler a lista de clientes que não saem deste computador, e sem ela algo \
             deles poderia sair"
                .to_string(),
        )));
    }
    if zylos_egress::reservado::fechada() {
        return Ok(true);
    }
    let Some(conversa) = pedido
        .conversa_id
        .clone()
        .filter(|_| zylos_egress::reservado::ha())
    else {
        return Ok(false);
    };
    let quem = pedido.quem.clone();
    let na_memoria = st.execucoes.iter().any(|x| {
        x.execucao.lock().is_ok_and(|e| {
            e.reservada
                && e.tenant == quem.tenant
                && e.conversa_id.as_deref() == Some(conversa.as_str())
        })
    });
    let Some(banco) = st.banco.clone().filter(|_| !na_memoria) else {
        return Ok(na_memoria);
    };
    let ultima =
        tokio::task::spawn_blocking(move || banco.ultima_de(&quem.tenant, &quem.dono, &conversa));
    Ok(match ultima.await {
        Ok(Ok(e)) => e.is_some_and(|e| e.reservada),
        // Sem saber, não sai.
        _ => true,
    })
}

pub(crate) async fn iniciar(
    st: &ExecucoesState,
    nome: &str,
    pedido: Inicio,
) -> Result<(String, Arc<Entrada>), Box<Response>> {
    iniciar_com(st, nome, pedido, Vec::new()).await
}

/// Como [`iniciar`], com ferramentas a mais só para esta execução.
pub(crate) async fn iniciar_com(
    st: &ExecucoesState,
    nome: &str,
    pedido: Inicio,
    extras: Vec<Arc<dyn zylos_ferramentas::Ferramenta>>,
) -> Result<(String, Arc<Entrada>), Box<Response>> {
    iniciar_ajustado(
        st,
        nome,
        pedido,
        Ajustes {
            extras,
            ..Default::default()
        },
    )
    .await
}

/// Como [`iniciar_com`], com os [`Ajustes`] de uma conversa de projeto (ferramentas, cópia
/// git, modelo).
pub(crate) async fn iniciar_ajustado(
    st: &ExecucoesState,
    nome: &str,
    mut pedido: Inicio,
    mut ajustes: Ajustes,
) -> Result<(String, Arc<Entrada>), Box<Response>> {
    let instancia = format!("/api/v1/bots/{nome}/executar");
    if pedido.tarefa.trim().is_empty() {
        return Err(Box::new(crate::bots_api::problema(
            &ErroPensar::PerguntaVazia,
            instancia,
        )));
    }
    if pedido.tarefa.len() > LIMITE_PERGUNTA {
        return Err(Box::new(crate::bots_api::problema(
            &ErroPensar::PerguntaGrande,
            instancia,
        )));
    }
    if let Some(id) = &pedido.id {
        // F16: o id escolhido pelo cliente não pode ser o de uma execução que já saiu da
        // memória (de qualquer tenant): o banco também conta.
        let no_banco = match st.banco.clone() {
            Some(b) => {
                let id = id.clone();
                tokio::task::spawn_blocking(move || b.existe(&id))
                    .await
                    .ok()
                    .and_then(Result::ok)
                    .unwrap_or(true)
            }
            None => false,
        };
        if no_banco || st.execucoes.contains_key(id) {
            return Err(Box::new(problema_simples(
                StatusCode::CONFLICT,
                "execucao-repetida",
                "Já existe uma execução com este id",
                format!("a execução {id} já existe"),
            )));
        }
    }
    // F39.39: o que ninguém escolheu vem do padrão do canal, do projeto ou do global. Fica
    // gravado na escolha, para a execução continuar igual depois de um reinício.
    match crate::padroes::ler(&pedido.quem.tenant) {
        Ok(p) => p.completar(
            &mut pedido.escolha,
            zylos_pensar::bots::carregar(&st.cfg.pasta_bots, nome)
                .ok()
                .as_ref(),
            ajustes.projeto.as_deref(),
            pedido.conversa_id.as_deref(),
            ajustes
                .modelo
                .as_ref()
                .is_some_and(|m| !m.trim().is_empty()),
        ),
        Err(e) => tracing::warn!("padrões de modelo ignorados: {e}"),
    }
    let profundidade = pedido.pai.as_ref().map_or(0, |p| p.1);
    // F71.1 e F71.2: com `[contexto] recuperacao = true` e conversa, a fonte é a
    // execução mais nova já terminada da mesma conversa, do mesmo tenant, dono e bot.
    // Subagente (`pai`) não recebe recuperação.
    if pedido.pai.is_none() {
        if let Some(fonte) = pedido.cliente.origem.take() {
            ajustes.recuperacao = Some(Arc::new(fonte));
            ajustes.recuperacao_pedida = true;
        } else {
            ajustes.recuperacao = Some(fonte_recuperacao(st, nome, &pedido));
        }
    }
    let reservada = cliente_reservado(st, &pedido).await?;
    let mut m = montar(
        st,
        &pedido.quem.tenant,
        &pedido.quem.dono,
        nome,
        profundidade,
        ajustes,
        &pedido.escolha,
        pedido.fim.worktree.as_ref(),
    )
    .await?;
    m.profundidade_evento = pedido.profundidade_evento;
    let mut limites = Limites::default()
        .com_bot(&m.pronto.bot.agente.limites)
        .apertar(&pedido.limites);
    // Modelo com janela pequena (comum nos locais): compacta antes de passar dela.
    if let Some(j) = m.pronto.provedor.janela_contexto {
        limites.max_tokens_contexto = limites.max_tokens_contexto.min(j);
    }
    let mut tarefa = pedido.tarefa;
    // A imagem anexada vai na mensagem: só como arquivo, o modelo não teria como vê-la.
    let anexadas = if pedido.anexos.is_empty() {
        ImagensAnexadas::default()
    } else {
        let anexos = pedido.anexos.clone();
        tokio::task::spawn_blocking(move || imagens_dos_anexos(&anexos))
            .await
            .unwrap_or_default()
    };
    let de_fora = anexadas.de_fora;
    let (nomes, imagens): (Vec<_>, Vec<_>) = anexadas.na_mensagem.into_iter().unzip();
    let tem_ler = m.agente.ferramentas().perfil("arquivos.ler").is_some();
    if let Some(nota) = nota_anexos(&pedido.anexos, &nomes, &de_fora, tem_ler) {
        tarefa.push_str(&nota);
    }
    // Injeção de memória/perfil no prompt de sistema (`[memoria_prompt]`). Quando ativo e com
    // fonte disponível, monta ALMA + bloco delimitado; senão, só ALMA (comportamento anterior).
    // Conversa temporária (F37.26) não lê a memória.
    // F25.1e: o otimizador troca a ALMA só nesta execução.
    let alma_base = pedido
        .sistema
        .clone()
        .unwrap_or_else(|| m.pronto.bot.alma.clone());
    let mut sistema = if m.pronto.bot.agente.memoria_prompt.ativo && !pedido.escolha.temporaria {
        match &st.memoria.memoria_grafo {
            Some(grafo) => {
                let fonte = FonteMemoriaGateway {
                    grafo: grafo.clone(),
                    personalities: st.memoria.personalities.clone(),
                };
                zylos_pensar::memoria_prompt::montar(
                    &alma_base,
                    &tarefa,
                    &m.pronto.bot.agente.memoria_prompt,
                    &pedido.quem.tenant,
                    nome,
                    &pedido.quem.dono,
                    &fonte,
                )
                .await
            }
            _ => {
                tracing::warn!(
                    bot = %nome,
                    tenant = %pedido.quem.tenant,
                    "memoria_prompt ativo mas sem fonte (grafo ou personalidades); seguindo só com ALMA"
                );
                alma_base.clone()
            }
        }
    } else {
        alma_base.clone()
    };
    // F33: o que a evolução aprendeu com este tenant entra no fim da mensagem de sistema.
    if let Some(evo) = st
        .memoria
        .evolucao
        .as_ref()
        .filter(|_| !pedido.escolha.temporaria)
    {
        if let Some(t) = crate::evolucao_api::trecho_de_memoria(evo, &pedido.quem.tenant) {
            sistema.push_str(&t);
        }
    }
    // 65.18: o jeito direto vale para quem fala com a pessoa, não para subagente (nem para o
    // zylos chamado de dentro de um agente externo, marcado com `ZYLOS_NINHADA`).
    if crate::ajustes::ler_ou_padrao().resposta_direta
        && pedido.pai.is_none()
        && !pedido.cliente.aninhada
    {
        sistema.push_str("\n\n## Jeito de responder\n");
        sistema.push_str(zylos_agente::modo_direto::INSTRUCAO);
    }
    // 63.12: as falhas que este bot já repetiu, com prova, entram como regra.
    let regras_servidas = st
        .memoria
        .evolucao
        .as_ref()
        .filter(|_| !pedido.escolha.temporaria)
        .and_then(|evo| {
            let (t, causas) =
                crate::evolucao_api::trecho_de_regras(evo, &pedido.quem.tenant, nome)?;
            sistema.push_str(&t);
            Some((evo.clone(), causas))
        });
    // F37.12: só nome e descrição das skills ficam no contexto; o corpo vem com skills.ler.
    // Um papel que não permite as skills não recebe o índice (não pode usá-las).
    let papel_nega_skills = pedido.fim.papel.as_ref().is_some_and(|p| {
        !crate::agentes_arquivo::negadas(p, std::iter::once("skills.ler")).is_empty()
    });
    if !papel_nega_skills && m.agente.ferramentas().perfil("skills.listar").is_some() {
        let tenant_indice = pedido.quem.tenant.clone();
        let indice = tokio::task::spawn_blocking(move || {
            let raizes = zylos_ferramentas::skills::raizes_do_ambiente(&crate::bots_api::ambiente);
            zylos_ferramentas::skills::indice(&raizes, Some(&tenant_indice), 30, 4_000)
        })
        .await
        .ok()
        .flatten();
        if let Some(t) = indice {
            sistema.push_str(&t);
        }
    }
    // F37.13: o papel do subagente (agente declarado ou skill isolada).
    let papel = pedido.fim.papel.clone();
    let mut escolha = pedido.escolha.clone();
    if let Some(p) = &papel {
        sistema.push_str(&crate::agentes_arquivo::trecho_sistema(p));
        if escolha.modelo.is_none() {
            escolha.modelo = p.modelo.clone().filter(|m| alvo_de_modelo_valido(m));
        }
        if escolha.raciocinio.is_none() {
            escolha.raciocinio = p
                .esforco
                .as_deref()
                .and_then(zylos_pensar::raciocinio::NivelRaciocinio::de_texto);
        }
    }
    // Trecho de fora com cara de ordem: os passos graves que a pessoa liberou voltam a pedir o sim.
    let suspeita = escolha.tarefa_de_fora && zylos_egress::injecao::avaliar(&tarefa).suspeita();
    let mut execucao = Execucao::nova(PedidoExecucao {
        bot: nome.to_string(),
        sistema,
        tarefa,
        historico: pedido.historico,
        limites,
        aprovacao: {
            let mut a = m.pronto.bot.agente.aprovacao.clone();
            crate::supervisao_api::aplicar(
                &crate::supervisao_api::ler_ou_com_supervisao(),
                nome,
                &pedido.quem,
                &mut a,
            );
            if suspeita {
                a.liberados.clear();
            }
            if let Some(modo) = pedido.modo {
                if pedido.pai.is_some() {
                    // Subagente: fica com o mais restrito entre o modo do pai e o do bot.
                    a.modo = a.modo.mais_restrito(modo);
                } else if modo.afrouxa(a.modo) && !pedido.quem.papel_amplo() {
                    return Err(Box::new(sem_permissao(
                        "afrouxar o modo de permissão do bot",
                    )));
                } else {
                    a.modo = modo;
                }
            }
            a
        },
        conversa_id: pedido.conversa_id,
        espaco_modo: m.pronto.bot.agente.espaco.modo,
    });
    if let Some(id) = pedido.id {
        execucao.id = id;
    }
    // 63.13: anota que a regra foi servida, para depois saber se o erro voltou.
    if let Some((evo, causas)) = regras_servidas {
        crate::evolucao_api::anotar_regras_servidas(&evo, &execucao.id, causas);
    }
    if let Some(zylos_pensar::conversa::Mensagem::Usuario { partes }) =
        execucao.mensagens.last_mut()
    {
        partes.extend(imagens);
    }
    if let Some(n) = pedido.cliente.nota_sistema {
        execucao.sistema.push_str(&n);
    }
    execucao.mensagens.extend(pedido.cliente.depois);
    execucao.ferramentas_cliente = pedido.cliente.ferramentas;
    // F25.1l: `[programador]` liga o laço de testes; `revisar_edicoes` faz cada edição de
    // arquivo pedir aprovação, com o diff no cartão.
    let prog = &m.pronto.bot.agente.programador;
    if prog.revisar_edicoes {
        for n in ["arquivos.escrever", "arquivos.editar"] {
            if !execucao.aprovacao.sempre.iter().any(|x| x == n) {
                execucao.aprovacao.sempre.push(n.into());
            }
        }
    }
    if prog.ligado() {
        execucao.programador = Some(prog.clone());
    }
    // F25.1d: `[pesquisa] min_fontes` liga a conferência das citações do relatório.
    let pesq = &m.pronto.bot.agente.pesquisa;
    if pesq.min_fontes.is_some() {
        execucao.pesquisa = Some(pesq.clone());
    }
    // F25.1h: os ganchos do ciclo de vida vão com a execução.
    execucao.ganchos = m.pronto.bot.agente.ganchos.clone();
    // F25.1i: `[programador] pre_commit` vira ganchos antes do `git.commit`.
    execucao.ganchos.extend(prog.ganchos_pre_commit());
    execucao.estado_cliente = pedido.cliente.estado;
    execucao.aninhada = pedido.cliente.aninhada;
    execucao.tenant = pedido.quem.tenant;
    execucao.dono = pedido.quem.dono;
    execucao.reservada = reservada;
    execucao.pai_id = pedido.pai.map(|p| p.0);
    execucao.worktree = pedido.fim.worktree.clone();
    execucao.escolha = escolha;
    // F37.27: grupos de ferramentas desligados nesta conversa (somem para o modelo).
    execucao
        .aprovacao
        .negar
        .extend(pedido.fim.negar.iter().cloned());
    // F37.25: fica anotado se o modo rápido vale de fato (do chat ou do bot, e o provedor tem).
    let rapido_de_fato = m.pronto.bot.agente.modelos.rapido == Some(true)
        && zylos_pensar::conversa::aceita_rapido(&m.pronto.provedor.nome, &m.pronto.modelo);
    execucao.escolha.rapido = match (execucao.escolha.rapido, rapido_de_fato) {
        (_, true) => Some(true),
        (Some(true), false) => None,
        (r, false) => r,
    };
    if let Some(p) = &papel {
        // Ferramentas fora da lista do papel ficam negadas (e escondidas do modelo).
        let negar = crate::agentes_arquivo::negadas(p, m.agente.ferramentas().nomes());
        execucao.aprovacao.negar.extend(negar);
    }
    if let Some(f) = pedido.fim.formato {
        if let Err(m) = execucao.pedir_formato(f) {
            return Err(Box::new(problema_simples(
                StatusCode::UNPROCESSABLE_ENTITY,
                "formato-invalido",
                "Esquema da resposta recusado",
                m,
            )));
        }
    }
    if let Some(c) = pedido.fim.objetivo.as_deref() {
        if let Err(m) = execucao.pedir_condicao(c) {
            return Err(Box::new(problema_simples(
                StatusCode::UNPROCESSABLE_ENTITY,
                "objetivo-invalido",
                "Condição do objetivo recusada",
                m,
            )));
        }
    }
    if let Some(lista) = pedido.fim.entrega.as_deref() {
        if let Err(m) = execucao.pedir_entrega(lista) {
            return Err(Box::new(problema_simples(
                StatusCode::UNPROCESSABLE_ENTITY,
                "entrega-invalida",
                "Entrega declarada recusada",
                m,
            )));
        }
    }
    let id = execucao.id.clone();
    let material = pedido.fim.material;
    if !material.is_empty() {
        let pasta = m.agente.pasta_da(&execucao);
        let gravou = tokio::task::spawn_blocking(move || match pasta {
            Some(p) => {
                zylos_agente::material_delegado::gravar(&p, &material).map_err(|e| e.to_string())
            }
            None => Err("o gateway está sem pasta de espaços".to_string()),
        })
        .await
        .unwrap_or_else(|e| Err(e.to_string()));
        if let Err(e) = gravou {
            return Err(Box::new(problema_simples(
                StatusCode::INTERNAL_SERVER_ERROR,
                "material-nao-copiado",
                "Material não copiado",
                format!("não deu para pôr o material no espaço do subagente: {e}"),
            )));
        }
    }
    if !pedido.anexos.is_empty() {
        let pasta = m.agente.pasta_da(&execucao);
        let anexos = pedido.anexos;
        let copiou = tokio::task::spawn_blocking(move || match pasta {
            Some(p) => copiar_anexos(&p, &anexos).map_err(|e| e.to_string()),
            None => Err("o gateway está sem pasta de espaços".to_string()),
        })
        .await
        .unwrap_or_else(|e| Err(e.to_string()));
        if let Err(e) = copiou {
            return Err(Box::new(problema_simples(
                StatusCode::INTERNAL_SERVER_ERROR,
                "anexos-nao-copiados",
                "Anexos não copiados",
                format!("não deu para pôr os anexos no espaço da execução: {e}"),
            )));
        }
    }
    // F16 16.7: confere a cota do tenant e põe a execução no mapa sem outra passar no meio.
    let _vez = st
        .seguranca
        .cotas
        .trava
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let uso = crate::cotas::uso(st, &execucao.tenant);
    match crate::cotas::conferir(
        st.seguranca.cotas.da(&execucao.tenant),
        uso,
        execucao.pai_id.is_some(),
        pedido.vaga,
    ) {
        Err(motivo) => {
            return Err(Box::new(problema_simples(
                StatusCode::TOO_MANY_REQUESTS,
                "cota-do-tenant",
                "Cota do tenant esgotada",
                motivo,
            )))
        }
        Ok(Some(resta)) => {
            let teto = execucao
                .limites
                .max_custo_usd
                .map_or(resta, |m| m.min(resta));
            execucao.limites.max_custo_usd = Some(teto);
        }
        Ok(None) => {}
    }
    // F37.23: com teto de gasto, o modelo escolhido no chat precisa ter preço; sem preço o
    // zylos não saberia quando parar.
    if execucao.escolha.modelo.is_some()
        && execucao.limites.max_custo_usd.is_some()
        && st
            .precos
            .preco(&m.pronto.provedor.nome, &m.pronto.modelo)
            .is_none()
    {
        return Err(Box::new(problema_simples(
            StatusCode::UNPROCESSABLE_ENTITY,
            "modelo-sem-preco",
            "Modelo sem preço",
            format!(
                "esta execução tem teto de gasto e o zylos não sabe o preço de {}/{}; \
                 escolha outro modelo ou ponha o preço na tabela do operador",
                m.pronto.provedor.nome, m.pronto.modelo
            ),
        )));
    }
    let entrada = lancar(
        st,
        m,
        execucao,
        Vec::new(),
        |agente, mut e, cancelar| async move {
            agente.executar_existente(&mut e, cancelar).await;
            e
        },
    );
    Ok((id, entrada))
}

/// Traz de volta as execuções gravadas: as terminadas e as que esperam uma pessoa ficam
/// consultáveis; as que estavam rodando continuam (sem repetir efeito, ver
/// `zylos_agente::duravel`). Devolve quantas voltaram a rodar.
/// Abre o banco de execuções: `ZYLOS_EXECUCOES_DB` (vazio ou `desligado`
/// desliga), senão `~/.zylos/execucoes.db`. Apaga o que terminou há mais
/// de 30 dias.
pub fn banco_do_ambiente() -> Option<Arc<Banco>> {
    let caminho = match std::env::var("ZYLOS_EXECUCOES_DB") {
        Ok(v) if v.trim().is_empty() || v.trim() == "desligado" => return None,
        Ok(v) => std::path::PathBuf::from(v),
        Err(_) => zylos_pensar::casa_zylos(&crate::bots_api::ambiente).join("execucoes.db"),
    };
    // F57.2: só o doutor conserta; aqui só avisa.
    if let Some(aviso) = zylos_migracoes::saude::aviso(&caminho) {
        tracing::warn!("{aviso}");
    }
    match Banco::abrir(&caminho) {
        Ok(b) => {
            if let Err(e) = b.limpar(30) {
                tracing::warn!(erro = %e, "não deu para limpar execuções antigas");
            }
            Some(Arc::new(b))
        }
        Err(e) => {
            tracing::warn!(erro = %e, caminho = %caminho.display(), "banco de execuções indisponível");
            None
        }
    }
}

/// Põe de volta na memória as execuções gravadas no banco e devolve quantas
/// voltaram. As que estavam rodando seguem sozinhas; as que esperavam uma pessoa
/// continuam esperando.
pub async fn restaurar(st: &ExecucoesState) -> usize {
    let Some(b) = st.banco.clone() else {
        return 0;
    };
    let gravadas = match tokio::task::spawn_blocking(move || b.carregar(MAX_GUARDADAS)).await {
        Ok(Ok(g)) => g,
        Ok(Err(e)) => {
            tracing::warn!(erro = %e, "não leu as execuções gravadas");
            return 0;
        }
        Err(_) => return 0,
    };
    let pais: std::collections::HashMap<String, String> = gravadas
        .iter()
        .filter_map(|g| Some((g.execucao.id.clone(), g.execucao.pai_id.clone()?)))
        .collect();
    // A conversa a que a execução pertence: um subagente para junto com ela.
    let raiz = |id: &str| {
        let subir = |id: &&str| pais.get(*id).map(String::as_str);
        std::iter::successors(Some(id), subir)
            .take(9)
            .last()
            .unwrap_or(id)
            .to_string()
    };
    let mut retomadas = 0;
    for g in gravadas {
        let mut e = g.execucao;
        if st.execucoes.contains_key(&e.id) {
            continue;
        }
        retomadas += 1;
        let interrompida = matches!(e.estado, EstadoExecucao::Rodando | EstadoExecucao::Pendente);
        if e.estado.terminou() {
            let entrada = Arc::new(Entrada::nova(e, None, st.banco.clone(), g.eventos));
            st.guardar(entrada.id.clone(), entrada);
            continue;
        }
        // F72.5: só um processo continua a execução; quem chegou depois deixa para o outro.
        if interrompida {
            match assumir(
                st,
                &mut e,
                &[EstadoExecucao::Rodando, EstadoExecucao::Pendente],
                false,
            )
            .await
            {
                Posse::Ganhou => {}
                Posse::Perdeu => {
                    tracing::info!(execucao = %e.id, "outro processo já continuou esta execução");
                    retomadas -= 1;
                    continue;
                }
            }
        }
        let prof = profundidade(st, &e);
        // Conversa de projeto: volta com as ferramentas de projeto, a cópia git e o vigia.
        let religada = crate::coordenador::religar(st, &e);
        let recusa = interrompida
            .then(|| crate::coordenador::recusa_de_quem_pediu(st, &e.tenant, &raiz(&e.id)))
            .flatten();
        if let Some(motivo) = recusa {
            e.estado = EstadoExecucao::Falhou;
            e.erro = Some(format!("não continuou depois do reinício: {motivo}"));
            if let Some(b) = &st.banco {
                let _ = b.salvar(&e);
            }
            let entrada = Arc::new(Entrada::nova(e, None, st.banco.clone(), g.eventos));
            st.guardar(entrada.id.clone(), entrada.clone());
            if let Some(r) = religada {
                crate::coordenador::seguir(r, entrada);
            }
            continue;
        }
        let ajustes = religada.as_ref().map(|r| r.ajustes()).unwrap_or_default();
        let montado = montar(
            st,
            &e.tenant.clone(),
            &e.dono.clone(),
            &e.bot.clone(),
            prof,
            ajustes,
            &e.escolha.clone(),
            e.worktree.clone().as_ref(),
        )
        .await;
        if let (Ok(m), Some(b)) = (&montado, &st.banco) {
            match b.orientacoes(&e.id) {
                Ok(itens) => m.agente.repor_orientacoes(&e.id, itens),
                Err(erro) => {
                    tracing::warn!(%erro, execucao = %e.id, "não leu as orientações que esperavam")
                }
            }
        }
        match montado {
            Ok(m) if interrompida => {
                let entrada = lancar(st, m, e, g.eventos, |agente, mut e, cancelar| async move {
                    agente.recuperar(&mut e, cancelar).await;
                    e
                });
                if let Some(r) = religada {
                    crate::coordenador::seguir(r, entrada);
                }
            }
            Ok(m) => {
                // Esperando aprovação ou resposta: fica parada até alguém decidir.
                // A queda anula as aprovações antigas e confere a configuração (76.1).
                if let Err(motivo) = m.agente.conferir_depois_da_queda(&mut e) {
                    e.estado = EstadoExecucao::Falhou;
                    e.erro = Some(motivo);
                    if let Some(b) = &st.banco {
                        let _ = b.salvar(&e);
                    }
                    let entrada = Arc::new(Entrada::nova(e, None, st.banco.clone(), g.eventos));
                    st.guardar(entrada.id.clone(), entrada.clone());
                    if let Some(r) = religada {
                        crate::coordenador::seguir(r, entrada);
                    }
                    continue;
                }
                m.agente.refazer_previas(&mut e);
                let mut eventos = g.eventos;
                devolver_previas(&mut eventos, &e, &m.segredos);
                if let (Some(p), EstadoExecucao::AguardandoAprovacao | EstadoExecucao::Travada) =
                    (st.seguranca.caixa.clone(), e.estado)
                {
                    if !p.religar(&e.id).await {
                        // Travada (F72.2): o que se decide é a ação que ficou sem anotação.
                        let chamadas = match &e.trava {
                            Some(t) => vec![t.chamada.clone()],
                            None => e.pendentes.clone(),
                        };
                        abrir_na_caixa(st, &p, &e, &chamadas).await;
                    }
                }
                let entrada = Arc::new(
                    Entrada::nova(e, Some(m.agente.clone()), st.banco.clone(), eventos)
                        .com_segredos(m.segredos.clone()),
                );
                if let Ok(mut v) = m.vaga.lock() {
                    *v = Some(Arc::downgrade(&entrada));
                }
                st.guardar(entrada.id.clone(), entrada.clone());
                if let Some(r) = religada {
                    crate::coordenador::seguir(r, entrada);
                }
            }
            Err(_) => {
                e.estado = EstadoExecucao::Falhou;
                e.erro = Some(format!(
                    "o bot {} não carregou quando o zylos reiniciou",
                    e.bot
                ));
                if let Some(b) = &st.banco {
                    let _ = b.salvar(&e);
                }
                let entrada = Arc::new(Entrada::nova(e, None, st.banco.clone(), g.eventos));
                st.guardar(entrada.id.clone(), entrada);
            }
        }
    }
    retomadas
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PedidoBifurcar {
    /// Quantos passos da original copiar.
    passo: u32,
    /// Mensagem nova da pessoa a partir dali.
    #[serde(default)]
    mensagem: Option<String>,
}

/// Em que passo (número) cada momento caiu: o último passo que começou antes dele.
fn passo_em(passos: &[zylos_agente::Passo], em: chrono::DateTime<chrono::Utc>) -> u32 {
    passos
        .iter()
        .filter(|p| p.inicio <= em)
        .map(|p| p.numero)
        .max()
        .unwrap_or(0)
}

/// `GET /execucoes/:id/pontos` (F37.5): os arquivos que a execução mudou, por passo.
/// Prévias do app abertas no tenant de quem pede (F37.22): URL e última conferência.
async fn get_previas(quem: Identidade) -> Json<Value> {
    let tenant = Some(quem.tenant.as_str());
    Json(json!({"previas": zylos_ferramentas::previa::do_tenant(tenant)}))
}

#[derive(serde::Deserialize)]
struct CorpoPrevia {
    chave: String,
    acao: String,
}

/// Confere a prévia agora ou a fecha, a pedido da pessoa no cockpit.
async fn post_previa(quem: Identidade, Json(c): Json<CorpoPrevia>) -> Response {
    if !quem.pode_executar() {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({"erro": "precisa de papel de operador para mexer na prévia"})),
        )
            .into_response();
    }
    let tenant = Some(quem.tenant.as_str());
    let nao_achou = || {
        (
            StatusCode::NOT_FOUND,
            Json(json!({"erro": "essa prévia já não está aberta"})),
        )
            .into_response()
    };
    // Só a prévia do próprio tenant.
    let Some(p) = zylos_ferramentas::previa::pela_chave(&c.chave) else {
        return nao_achou();
    };
    if p.tenant.as_deref() != tenant {
        return nao_achou();
    }
    match c.acao.as_str() {
        "conferir" => match zylos_ferramentas::previa::conferir_agora(&c.chave).await {
            Some(conf) => Json(json!({"conferencia": conf})).into_response(),
            None => nao_achou(),
        },
        "fechar" => {
            zylos_ferramentas::previa::fechar(&c.chave);
            tracing::info!(quem = %quem.dono, "prévia do app fechada pelo cockpit");
            Json(json!({"ok": true})).into_response()
        }
        _ => (
            StatusCode::BAD_REQUEST,
            Json(json!({"erro": "acao deve ser conferir ou fechar"})),
        )
            .into_response(),
    }
}

async fn get_pontos(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    let Some(entrada) = visivel(&st, &quem, &id) else {
        return nao_encontrada(&id);
    };
    let Some(passos) = entrada.mostrar().map(|e| e.passos) else {
        return nao_encontrada(&id);
    };
    let i = id.clone();
    let es = tokio::task::spawn_blocking(move || zylos_ferramentas::pontos::entradas(&i))
        .await
        .unwrap_or_default();
    let lista: Vec<Value> = es
        .iter()
        .map(|e| {
            let rel = e
                .caminho
                .strip_prefix(&e.raiz)
                .unwrap_or(&e.caminho)
                .to_string_lossy()
                .into_owned();
            json!({
                "passo": passo_em(&passos, e.em),
                "caminho": rel,
                "criado": !e.existia,
                "restauravel": !e.existia || e.blob.is_some(),
                "em": e.em,
            })
        })
        .collect();
    Json(json!({
        "ligado": zylos_ferramentas::pontos::base().is_some(),
        "pontos": lista,
    }))
    .into_response()
}

/// Mais arquivos no diff de uma execução.
const MAX_ARQUIVOS_DIFF: usize = 50;

/// O diff de um arquivo: o de antes (guardado) contra o de agora (no disco).
fn diff_de_arquivo(e: &zylos_ferramentas::pontos::Entrada, antes: Option<Vec<u8>>) -> Value {
    let rel = e
        .caminho
        .strip_prefix(&e.raiz)
        .unwrap_or(&e.caminho)
        .to_string_lossy()
        .into_owned();
    let mut v = json!({ "caminho": rel, "criado": !e.existia });
    if e.existia && antes.is_none() {
        v["sem_copia"] = json!(true);
        return v;
    }
    // Só arquivo comum dentro da pasta de trabalho, até 2 MiB.
    let meta = std::fs::symlink_metadata(&e.caminho).ok();
    if meta.is_none() {
        v["apagado"] = json!(true);
        if !e.existia {
            // Criado e apagado na mesma execução: não há o que revisar.
            return v;
        }
    }
    let agora = match meta {
        None => Vec::new(),
        Some(m) if !m.is_file() => {
            v["fora"] = json!(true);
            return v;
        }
        Some(_) => match ler_dentro(&e.raiz, &e.caminho) {
            Ok(Some(b)) => b,
            Ok(None) => {
                v["grande"] = json!(true);
                return v;
            }
            Err(fora) => {
                v[if fora { "fora" } else { "erro_leitura" }] = json!(true);
                return v;
            }
        },
    };
    let (Ok(a), Ok(b)) = (
        String::from_utf8(antes.unwrap_or_default()),
        String::from_utf8(agora),
    ) else {
        v["binario"] = json!(true);
        return v;
    };
    match zylos_ferramentas::pontos::diff_linhas(&a, &b) {
        Some(l) => v["linhas"] = json!(l),
        None => v["grande"] = json!(true),
    }
    v
}

/// Lê o arquivo por um handle só: abre, confere no handle que é arquivo comum e cabe no
/// limite, e confere que o caminho aberto continua dentro da raiz (um link trocado entre a
/// conferência e a leitura não leva para fora). `Ok(None)` = grande demais; `Err(true)` =
/// fora da pasta; `Err(false)` = não leu.
fn ler_dentro(raiz: &std::path::Path, caminho: &std::path::Path) -> Result<Option<Vec<u8>>, bool> {
    use std::io::Read;
    let raiz = raiz.canonicalize().map_err(|_| true)?;
    let mut f = std::fs::File::open(caminho).map_err(|_| false)?;
    let m = f.metadata().map_err(|_| false)?;
    if !m.is_file() {
        return Err(true);
    }
    if !caminho.canonicalize().is_ok_and(|c| c.starts_with(&raiz)) {
        return Err(true);
    }
    if m.len() > zylos_ferramentas::pontos::MAX_ARQUIVO {
        return Ok(None);
    }
    let mut b = Vec::with_capacity(m.len() as usize);
    f.by_ref()
        .take(zylos_ferramentas::pontos::MAX_ARQUIVO + 1)
        .read_to_end(&mut b)
        .map_err(|_| false)?;
    if b.len() as u64 > zylos_ferramentas::pontos::MAX_ARQUIVO {
        return Ok(None);
    }
    Ok(Some(b))
}

/// `GET /api/v1/execucoes/:id/diff` (F37.22): o que a execução mudou nos arquivos, por
/// linha, para a revisão com comentários no chat.
async fn get_diff(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    if visivel(&st, &quem, &id).is_none() {
        return nao_encontrada(&id);
    }
    let i = id.clone();
    let Ok((arquivos, total)) = tokio::task::spawn_blocking(move || {
        let m = zylos_ferramentas::pontos::mudados(&i);
        let total = m.len();
        let v: Vec<Value> = m
            .into_iter()
            .take(MAX_ARQUIVOS_DIFF)
            .map(|(e, antes)| diff_de_arquivo(&e, antes))
            .collect();
        (v, total)
    })
    .await
    else {
        return problema_simples(
            StatusCode::INTERNAL_SERVER_ERROR,
            "diff-falhou",
            "O diff não foi gerado",
            "falhou ao comparar os arquivos".into(),
        );
    };
    Json(json!({
        "ligado": zylos_ferramentas::pontos::base().is_some(),
        "arquivos": arquivos,
        "total": total,
    }))
    .into_response()
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PedidoVoltar {
    /// Fica o que foi feito até este passo; o resto é desfeito.
    passo: u32,
    /// `codigo` (padrão), `conversa` ou `tudo`.
    #[serde(default)]
    o_que: Option<String>,
    /// Com `conversa`/`tudo`: mensagem nova da pessoa a partir dali.
    #[serde(default)]
    mensagem: Option<String>,
}

/// `POST /execucoes/:id/voltar` (F37.5): desfaz o código (arquivos mudados depois do passo),
/// a conversa (nova execução a partir do passo, como `bifurcar`) ou os dois.
async fn post_voltar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(p): Json<PedidoVoltar>,
) -> Response {
    if let Err(r) = alteravel(&st, &quem, &id) {
        return r;
    }
    let o_que = p.o_que.as_deref().unwrap_or("codigo");
    if !matches!(o_que, "codigo" | "conversa" | "tudo") {
        return problema_simples(
            StatusCode::UNPROCESSABLE_ENTITY,
            "o-que-invalido",
            "O que voltar?",
            "use codigo, conversa ou tudo".into(),
        );
    }
    let Some(entrada) = st.execucoes.get(&id).map(|e| e.value().clone()) else {
        return nao_encontrada(&id);
    };
    let Ok((estado, passos)) = entrada
        .execucao
        .lock()
        .map(|e| (e.estado, e.passos.clone()))
    else {
        return nao_encontrada(&id);
    };
    if matches!(estado, EstadoExecucao::Rodando | EstadoExecucao::Pendente) {
        return problema_simples(
            StatusCode::CONFLICT,
            "execucao-rodando",
            "A execução está rodando",
            "cancele ou espere ela parar antes de voltar atrás".into(),
        );
    }
    let mut saida = json!({});
    if o_que != "conversa" {
        let desde = passos
            .iter()
            .filter(|x| x.numero > p.passo)
            .map(|x| x.inicio)
            .min();
        let volta = match desde {
            Some(d) => {
                let i = id.clone();
                tokio::task::spawn_blocking(move || zylos_ferramentas::pontos::voltar(&i, d))
                    .await
                    .unwrap_or_default()
            }
            None => Default::default(),
        };
        tracing::info!(execucao = %id, quem = %quem.dono, passo = p.passo,
            restaurados = volta.restaurados.len(), apagados = volta.apagados.len(),
            "voltou o código da execução");
        saida["codigo"] = serde_json::to_value(&volta).unwrap_or_default();
    }
    if o_que != "codigo" {
        let r = post_bifurcar(
            State(st.clone()),
            quem,
            Path(id.clone()),
            Json(PedidoBifurcar {
                passo: p.passo,
                mensagem: p.mensagem,
            }),
        )
        .await;
        let status = r.status();
        let corpo = axum::body::to_bytes(r.into_body(), 64 * 1024)
            .await
            .ok()
            .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
            .unwrap_or_default();
        if !status.is_success() {
            saida["conversa_erro"] = corpo;
        } else {
            saida["conversa"] = corpo;
        }
    }
    Json(saida).into_response()
}

/// Cria uma execução nova a partir de um checkpoint de outra ("viagem no tempo").
async fn post_bifurcar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(p): Json<PedidoBifurcar>,
) -> Response {
    if let Err(r) = alteravel(&st, &quem, &id) {
        return r;
    }
    match bifurcar_com(
        &st,
        &quem,
        &id,
        p.passo,
        p.mensagem,
        Ajustes::default(),
        None,
    )
    .await
    {
        Ok((novo, _, passos)) => (
            StatusCode::ACCEPTED,
            Json(json!({"execucao_id": novo, "origem": {"passo": passos}})),
        )
            .into_response(),
        Err(r) => *r,
    }
}

/// Cria uma execução nova a partir do passo `passo` da execução `id` e a põe para rodar.
/// Devolve o id novo, a entrada e o número de passos herdados. `ajustes` e `novo_id`
/// servem às conversas de projeto (ferramentas, cópia git, modelo e o id já registrado no
/// projeto).
pub(crate) async fn bifurcar_com(
    st: &ExecucoesState,
    quem: &Identidade,
    id: &str,
    passo: u32,
    mensagem: Option<String>,
    ajustes: Ajustes,
    novo_id: Option<String>,
) -> Result<(String, Arc<Entrada>, u32), Box<Response>> {
    let Some(b) = st.banco.clone() else {
        return Err(Box::new(problema_simples(
            StatusCode::CONFLICT,
            "sem-banco",
            "Bifurcar precisa do banco de execuções",
            "o gateway está sem banco de execuções".into(),
        )));
    };
    let i = id.to_string();
    let base = match tokio::task::spawn_blocking(move || b.checkpoint(&i, passo)).await {
        Ok(Ok(Some(e))) => e,
        Ok(Ok(None)) => return Err(Box::new(nao_encontrada(id))),
        _ => {
            return Err(Box::new(problema_simples(
                StatusCode::INTERNAL_SERVER_ERROR,
                "erro-interno",
                "Erro interno",
                "não leu o checkpoint".into(),
            )))
        }
    };
    let prof = profundidade(st, &base);
    let m = montar(
        st,
        &base.tenant,
        &quem.dono,
        &base.bot,
        prof,
        ajustes,
        &base.escolha,
        base.worktree.as_ref(),
    )
    .await?;
    let mut e = base;
    let passos = e.passos.len() as u32;
    // A cópia é de quem bifurcou.
    e.tenant = quem.tenant.clone();
    e.dono = quem.dono.clone();
    e.origem = Some(zylos_agente::Origem {
        execucao_id: id.to_string(),
        passo: passos,
    });
    e.id = novo_id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    e.estado = EstadoExecucao::Pendente;
    e.motivo_fim = None;
    e.resposta = None;
    e.erro = None;
    e.rejeicoes_objetivo = 0;
    e.pendentes.clear();
    e.criada_em = chrono::Utc::now();
    e.atualizada_em = e.criada_em;
    if let Some(msg) = mensagem.filter(|m| !m.trim().is_empty()) {
        e.mensagens
            .push(zylos_pensar::conversa::Mensagem::usuario(msg.clone()));
        e.tarefa = msg;
    }
    let novo = e.id.clone();
    let entrada = lancar(st, m, e, Vec::new(), |agente, mut e, cancelar| async move {
        agente.seguir_copia(&mut e, cancelar).await;
        e
    });
    Ok((novo, entrada, passos))
}

/// Confere que as coleções pedidas existem no índice de documentos do tenant; devolve
/// (nome, documentos).
fn colecoes_citadas(
    st: &ExecucoesState,
    tenant: &str,
    pedidas: &[String],
) -> Result<Vec<(String, usize)>, Box<Response>> {
    if pedidas.len() > MAX_COLECOES {
        return Err(Box::new(problema_simples(
            StatusCode::UNPROCESSABLE_ENTITY,
            "colecoes-demais",
            "Coleções demais",
            format!("no máximo {MAX_COLECOES} coleções por execução"),
        )));
    }
    let existentes = st
        .areas
        .documentos
        .indice(tenant)
        .and_then(|i| i.colecoes())
        .map_err(|e| {
            Box::new(problema_simples(
                StatusCode::SERVICE_UNAVAILABLE,
                "indice-indisponivel",
                "Índice de documentos indisponível",
                e,
            ))
        })?;
    let mut citadas = Vec::with_capacity(pedidas.len());
    for nome in pedidas {
        match existentes.iter().find(|c| &c.nome == nome) {
            Some(c) => citadas.push((c.nome.clone(), c.documentos)),
            None => {
                return Err(Box::new(problema_simples(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "colecao-inexistente",
                    "Coleção não encontrada",
                    format!("a coleção {nome:?} não existe no índice de documentos"),
                )))
            }
        }
    }
    Ok(citadas)
}

pub(crate) async fn post_executar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
    Json(pedido): Json<PedidoExecutar>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("executar bots");
    }
    if pedido.anexos.len() > MAX_ANEXOS {
        return problema_simples(
            StatusCode::UNPROCESSABLE_ENTITY,
            "anexos-demais",
            "Anexos demais",
            format!("no máximo {MAX_ANEXOS} arquivos por execução"),
        );
    }
    // Anexo só dos arquivos do tenant de quem pede.
    let arquivos = &st.arquivos.do_tenant(&quem.tenant);
    let mut anexos = Vec::with_capacity(pedido.anexos.len());
    for r in &pedido.anexos {
        match arquivos.guardado(r) {
            Some(g) => anexos.push(g),
            None => {
                return problema_simples(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "anexo-inexistente",
                    "Anexo não encontrado",
                    format!("o arquivo {:?} não foi enviado antes por /files", r.name),
                )
            }
        }
    }
    let historico = match historico_do_pedido(&pedido.historico) {
        Ok(h) => h,
        Err(motivo) => {
            return problema_simples(
                StatusCode::UNPROCESSABLE_ENTITY,
                "historico-invalido",
                "Histórico inválido",
                motivo,
            )
        }
    };
    if pedido.anotar && !pedido.texto_pronto && anexos.is_empty() {
        if let Some(p) = crate::cerebro_anotar::pedido(&pedido.tarefa) {
            let resposta = crate::cerebro_anotar::responder(
                &st.areas.cadernos,
                &quem.tenant,
                uuid::Uuid::new_v4().to_string(),
                "chat",
                p,
                crate::cerebro_anotar::ultima(&historico),
            )
            .await;
            return Json(json!({ "resposta": resposta })).into_response();
        }
    }
    let mut escolha = match escolha_do_pedido(
        pedido.modelo.as_deref(),
        pedido.raciocinio.as_deref(),
        pedido.rapido,
    ) {
        Ok(e) => zylos_agente::EscolhaModelo {
            temporaria: pedido.temporaria,
            texto_de_fora: !pedido.dados_de_fora.is_empty(),
            ..e
        },
        Err(motivo) => {
            return problema_simples(
                StatusCode::UNPROCESSABLE_ENTITY,
                "escolha-invalida",
                "Modelo ou raciocínio inválido",
                motivo,
            )
        }
    };
    if let Some(ponte) = pedido.editor {
        let endereco = crate::editor::Endereco {
            tenant: quem.tenant.clone(),
            dono: quem.dono.clone(),
            ponte,
        };
        escolha.editor = crate::editor::uso(&st.areas.editores, &endereco);
        if escolha.editor.is_none() {
            return problema_simples(
                StatusCode::UNPROCESSABLE_ENTITY,
                "editor-desligado",
                "Editor não ligado",
                "o editor desta conversa não está ligado ao gateway; repita em alguns segundos ou \
                 reabra a conversa no editor"
                    .into(),
            );
        }
    }
    let interruptores = pedido.interruptores.unwrap_or_default();
    if let Err(motivo) = interruptores.conferir() {
        return problema_simples(
            StatusCode::UNPROCESSABLE_ENTITY,
            "interruptores-invalidos",
            "Interruptores inválidos",
            motivo,
        );
    }
    // F50.11: `/ideia`, `/rascunho`, `/revisar`, `/executar` viram o roteiro do fluxo. Roda
    // antes de qualquer expansão: só o pedido do usuário escolhe o fluxo, nunca o texto que
    // um prompt de servidor ou um comando salvo traz.
    // Sem barra, o pedido em linguagem natural também é reconhecido: o texto da pessoa fica
    // como está e a nota (o que foi entendido + roteiro) vai para o fim do prompt de sistema.
    let (tarefa, entendido) = if pedido.texto_pronto {
        (pedido.tarefa, None)
    } else {
        crate::fluxos::reconhecer(pedido.tarefa)
    };
    let nota_entendido = entendido
        .as_ref()
        .map(|e| crate::fluxos::nota_de_sistema(e, &tarefa));
    // F37.16: `/mcp__servidor__prompt ...` vira o texto do prompt do servidor.
    let tarefa = match crate::mcp_prompts::expandir(&st, &quem, tarefa).await {
        Ok(t) => t,
        Err(motivo) => {
            return problema_simples(
                StatusCode::UNPROCESSABLE_ENTITY,
                "prompt-mcp",
                "Prompt MCP não expandiu",
                motivo,
            )
        }
    };
    // F64.3: número de processo ou menção a segredo de justiça. Com `ZYLOS_SIGILO=bloquear` a
    // tarefa para aqui, antes de chegar a qualquer modelo; no padrão segue, com aviso no log.
    if let Some(d) =
        zylos_egress::sigilo::decidir(&tarefa, zylos_egress::sigilo::Politica::do_ambiente())
    {
        if d.bloquear {
            return problema_simples(
                StatusCode::UNPROCESSABLE_ENTITY,
                "sigilo",
                "Tarefa com sinal de sigilo",
                d.aviso,
            );
        }
        tracing::warn!(bot = %nome, "{}", d.aviso);
    }
    // Defeito 178: "não proponha de novo X" guarda a ideia como recusada. Vem antes dos
    // comandos: a frase não pede nenhum.
    let nota_veto = match &st.memoria.evolucao {
        Some(evo) if quem.administra_a_instalacao() && !pedido.texto_pronto => {
            let (evo, t) = (evo.clone(), tarefa.clone());
            let autor = format!("{}:{}", quem.tenant, quem.dono);
            tokio::task::spawn_blocking(move || {
                crate::evolucao_api::vetar_pela_conversa(&evo, &t, &autor)
            })
            .await
            .ok()
            .flatten()
        }
        _ => None,
    };
    let vetou = nota_veto.is_some();
    let tarefa = match nota_veto {
        None => tarefa,
        Some(Ok(assunto)) => format!(
            "{tarefa}\n\n(Nota do zylos: a ideia \"{assunto}\" foi guardada como recusada e não \
             será proposta de novo. Diga isso à pessoa em uma frase; ela pode desfazer na tela \
             Evolução.)"
        ),
        Some(Err(e)) => {
            tracing::warn!(erro = %e, "a ideia recusada não foi guardada");
            format!(
                "{tarefa}\n\n(Nota do zylos: não deu para guardar a recusa desta ideia. Diga isso \
                 à pessoa em uma frase.)"
            )
        }
    };
    // F64.0: pedido sem a barra ("revisa o código do PR 12") ganha o comando que ele pede, e a
    // expansão abaixo roda como se a pessoa tivesse digitado `/revisao ...`.
    let tarefa = if vetou
        || pedido.texto_pronto
        || tarefa.trim_start().starts_with('/')
        || crate::intencao::desligado()
    {
        tarefa
    } else {
        let (pasta_bots, bot, tenant) =
            (st.cfg.pasta_bots.clone(), nome.clone(), quem.tenant.clone());
        let t = tarefa.clone();
        tokio::task::spawn_blocking(move || {
            let mut cands = crate::intencao::embutidos();
            cands.extend(crate::intencao::do_usuario(&crate::comandos_api::do_bot(
                &pasta_bots,
                &bot,
                &tenant,
            )));
            crate::intencao::aplicar(t, &cands)
        })
        .await
        .unwrap_or(tarefa)
    };
    // F37.11: `/nome ...` de um comando do usuário vira o texto do comando (o cockpit já manda
    // expandido; aqui é para quem chama a API direto, como `zylos -p` e os canais).
    let tarefa = if tarefa.trim_start().starts_with('/') {
        let (pasta_bots, bot, tenant) =
            (st.cfg.pasta_bots.clone(), nome.clone(), quem.tenant.clone());
        let t = tarefa.clone();
        tokio::task::spawn_blocking(move || {
            let cs = crate::comandos_api::do_bot(&pasta_bots, &bot, &tenant);
            crate::comandos_api::expandir(&t, &cs)
        })
        .await
        .ok()
        .flatten()
        .unwrap_or(tarefa)
    } else {
        tarefa
    };
    // F37.17: `/revisao ...` vira o roteiro da revisão de código; `/simplificar ...` vira o
    // roteiro da simplificação; `/desembaracar ...`, o do desembaraço; `/podar-testes ...`, o da poda. Todos só casam com o comando na primeira palavra, então o
    // roteiro de um não vira o outro.
    let tarefa = crate::simplificacao::expandir(tarefa);
    let tarefa = crate::podar_testes::expandir(crate::desembaracar::expandir(tarefa));
    // F47.10: `/enviar` e `/vigiar` viram roteiros da fila de PRs; `/conselheiro <modelo>`
    // troca o conselheiro só nesta execução.
    let tarefa = crate::atalhos_pr::expandir(tarefa);
    let tarefa = match crate::atalhos_pr::conselheiro(&tarefa) {
        None => tarefa,
        Some(Ok((modelo, resto))) => {
            if !alvo_de_modelo_valido(&modelo) {
                return problema_simples(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "modelo-invalido",
                    "Modelo inválido",
                    format!(
                        "\"{}\" não é um nome de modelo",
                        modelo.chars().take(60).collect::<String>()
                    ),
                );
            }
            escolha.conselheiro = Some(modelo);
            resto
        }
        Some(Err(motivo)) => {
            return problema_simples(
                StatusCode::UNPROCESSABLE_ENTITY,
                "conselheiro-invalido",
                "Comando /conselheiro incompleto",
                motivo,
            )
        }
    };
    let tarefa = interruptores.tarefa(crate::revisao::expandir(tarefa));
    let estilo = pedido.estilo.as_deref();
    let mut tarefa = match crate::interruptores::com_estilo_ou_mod(tarefa, estilo).await {
        Ok(t) => t,
        Err(motivo) => {
            return problema_simples(
                StatusCode::UNPROCESSABLE_ENTITY,
                "estilo-invalido",
                "Estilo inválido",
                motivo,
            )
        }
    };
    if !pedido.colecoes.is_empty() {
        match colecoes_citadas(&st, &quem.tenant, &pedido.colecoes) {
            Ok(c) => tarefa.push_str(&nota_colecoes(&c).unwrap_or_default()),
            Err(r) => return *r,
        }
    }
    let mut negar = interruptores.negar();
    if !pedido.dados_de_fora.is_empty() {
        tarefa.push_str(&pedido.dados_de_fora);
        negar.push("*".to_string());
    }
    let origem = match pedido.a_partir_de.as_deref().map(str::trim) {
        Some(chave) if !chave.is_empty() => match origem_do_pedido(&st, &quem, chave).await {
            Ok(o) => Some(o),
            Err(r) => return *r,
        },
        _ => None,
    };
    let inicio = Inicio {
        vaga: crate::cotas::Vaga::Pessoa,
        profundidade_evento: 0,
        tarefa,
        historico,
        // Conversa temporária não fica ligada a uma conversa guardada.
        conversa_id: pedido.conversa_id.filter(|_| !pedido.temporaria),
        limites: pedido.limites,
        id: None,
        pai: None,
        anexos,
        quem,
        sistema: None,
        cliente: DoCliente {
            nota_sistema: nota_entendido,
            aninhada: pedido.aninhada,
            origem,
            ..Default::default()
        },
        modo: pedido.modo,
        escolha,
        fim: FimPedido {
            formato: pedido.formato,
            objetivo: pedido.objetivo,
            entrega: pedido.entrega,
            papel: None,
            negar,
            worktree: None,
            material: Vec::new(),
            refeita: pedido.refeita,
        },
    };
    match iniciar(&st, &nome, inicio).await {
        Ok((id, entrada)) => {
            let rapido = entrada
                .execucao
                .lock()
                .map(|e| e.escolha.rapido == Some(true))
                .unwrap_or(false);
            let mut corpo = json!({
                "execucao_id": id,
                "estado": EstadoExecucao::Pendente,
                "url": format!("/api/v1/execucoes/{id}"),
                "eventos": format!("/api/v1/execucoes/{id}/eventos"),
            });
            if rapido {
                corpo["aviso"] = json!(AVISO_RAPIDO);
            }
            (StatusCode::ACCEPTED, Json(corpo)).into_response()
        }
        Err(r) => *r,
    }
}

/// Depois de um reinício: põe as prévias refeitas no último pedido de aprovação, porque o banco
/// não as guarda e a tela lê o diff do evento.
fn devolver_previas(
    eventos: &mut [Value],
    e: &Execucao,
    segredos: &zylos_egress::varredura::Segredos,
) {
    if e.previas.is_empty() {
        return;
    }
    let pedido = eventos
        .iter_mut()
        .rev()
        .find(|ev| ev["name"] == zylos_agente::agui::APROVACAO_PENDENTE);
    if let Some(valor) = pedido.and_then(|ev| ev.get_mut("value")?.as_object_mut()) {
        let mut previas = json!(*e.previas);
        zylos_egress::redator_fluxo::esconder_json(&mut previas, segredos);
        // Depois de esconder o segredo: a marca no meio dele impediria de achá-lo.
        valor.insert("previas".into(), zylos_egress::tela::marcar_json(&previas));
    }
}

/// A execução sem a mensagem de sistema (a ALMA do bot não sai pela API).
fn publica(e: &Execucao) -> Value {
    let mut v = serde_json::to_value(e).unwrap_or(Value::Null);
    if let Some(o) = v.as_object_mut() {
        o.remove("sistema");
        o.remove("ultima_assinatura");
        // F39.105: as prévias só existem na memória; saem daqui, sem os valores de senha.
        if !e.previas.is_empty() {
            let previas: serde_json::Map<String, Value> = e
                .previas
                .iter()
                .map(|(id, diff)| {
                    let diff = zylos_agente::valores_secretos::trocar(diff, &e.valores_secretos);
                    (id.clone(), Value::String(diff))
                })
                .collect();
            o.insert("previas".into(), Value::Object(previas));
        }
        // F58.5: o que a pessoa lê para decidir mostra os caracteres escondidos.
        for campo in ["pendentes", "previas", "pedido"] {
            if let Some(v) = o.get_mut(campo) {
                *v = zylos_egress::tela::marcar_json(v);
            }
        }
        if let Some(Value::String(r)) = o.get_mut("resposta") {
            *r = zylos_egress::tela::limpar(r).into_owned();
        }
        // F37.7: quanto da entrada veio do cache de prompt.
        if let (Some(t), Some(g)) = (e.gasto.taxa_cache(), o.get_mut("gasto")) {
            g["taxa_cache"] = json!(t);
        }
        // A assinatura e o bloco cifrado do raciocínio só servem para devolver ao provedor.
        if let Some(Value::Array(msgs)) = o.get_mut("mensagens") {
            for m in msgs {
                if let Some(Value::Array(partes)) = m.get_mut("partes") {
                    for p in partes {
                        if let Some(po) = p.as_object_mut() {
                            po.remove("assinatura");
                            po.remove("cifrado");
                        }
                    }
                }
            }
        }
    }
    // A pessoa vê o dado, não a etiqueta que o esconde do provedor (F73.6).
    zylos_egress::pessoal::revelar_json(&v)
}

fn resumo(e: &Execucao) -> Value {
    let tarefa: String = e.tarefa.chars().take(200).collect();
    json!({
        "id": e.id,
        "bot": e.bot,
        "estado": e.estado,
        "motivo_fim": e.motivo_fim,
        // Subagente: a execução que a criou (a árvore do cockpit, F23.5).
        "pai_id": e.pai_id,
        "tarefa": tarefa,
        "gasto": e.gasto,
        "pendentes": e.pendentes.len(),
        // F40.13: vezes que o zylos pegou o agente dizendo que terminou sem verificar.
        "falsas_conclusoes": zylos_agente::conclusao::falsas_conclusoes(e),
        "criada_em": e.criada_em,
        "atualizada_em": e.atualizada_em,
    })
}

/// Resolve `a_partir_de`: primeiro nas execuções em memória, depois no banco.
/// Devolve a fonte de recuperação da execução terminada achada.
async fn origem_do_pedido(
    st: &ExecucoesState,
    quem: &Identidade,
    chave: &str,
) -> Result<crate::recuperacao_fonte::UltimaExecucao, Box<Response>> {
    let mut melhor: Option<(chrono::DateTime<chrono::Utc>, Execucao)> = None;
    for entrada in st.execucoes.iter() {
        let Ok(e) = entrada.execucao.lock() else {
            continue;
        };
        if !e.estado.terminou()
            || e.tenant != quem.tenant
            || e.dono != quem.dono
            || (e.id != chave && e.conversa_id.as_deref() != Some(chave))
        {
            continue;
        }
        if melhor
            .as_ref()
            .is_none_or(|(data, _)| e.atualizada_em > *data)
        {
            melhor = Some((e.atualizada_em, e.clone()));
        }
    }
    let achada = match (melhor, st.banco.clone()) {
        (Some((_, e)), _) => Some(e),
        (None, None) => None,
        (None, Some(banco)) => {
            let (tenant, dono) = (quem.tenant.clone(), quem.dono.clone());
            let chave = chave.to_string();
            tokio::task::spawn_blocking(move || banco.ultima_de(&tenant, &dono, &chave))
                .await
                .map_err(|e| e.to_string())
                .and_then(|r| r.map_err(|e| e.to_string()))
                .map_err(|erro| {
                    tracing::warn!(%erro, "não leu a execução de origem");
                    Box::new(erro_interno())
                })?
        }
    };
    let Some(e) = achada else {
        return Err(Box::new(origem_inexistente()));
    };
    if e.escolha.temporaria || e.escolha.texto_de_fora {
        return Err(Box::new(problema_simples(
            StatusCode::UNPROCESSABLE_ENTITY,
            "origem-nao-continua",
            "Origem não continua",
            "a conversa de origem é temporária ou leu um texto de fora, e por isso não passa adiante"
                .into(),
        )));
    }
    Ok(crate::recuperacao_fonte::UltimaExecucao::origem(&e))
}

fn origem_inexistente() -> Response {
    problema_simples(
        StatusCode::NOT_FOUND,
        "origem-inexistente",
        "Conversa anterior não encontrada",
        "não há execução terminada sua com esse id".into(),
    )
}

fn erro_interno() -> Response {
    problema_simples(
        StatusCode::INTERNAL_SERVER_ERROR,
        "erro-interno",
        "Erro interno",
        "não foi possível buscar a execução de origem".into(),
    )
}

pub(crate) fn nao_encontrada(id: &str) -> Response {
    problema_simples(
        StatusCode::NOT_FOUND,
        "execucao-inexistente",
        "Execução não existe",
        format!("nenhuma execução com id {id}"),
    )
}

fn sem_permissao(o_que: &str) -> Response {
    problema_simples(
        StatusCode::FORBIDDEN,
        "sem-permissao",
        "Sem permissão",
        format!("seu papel não permite {o_que}"),
    )
}

/// A execução, se `quem` pode vê-la. De outro tenant é como se não existisse (404).
pub(crate) fn visivel(st: &ExecucoesState, quem: &Identidade, id: &str) -> Option<Arc<Entrada>> {
    let entrada = st.execucoes.get(id).map(|e| e.value().clone())?;
    let ve = entrada
        .execucao
        .lock()
        .map(|e| quem.pode_ver(&e.tenant))
        .unwrap_or(false);
    ve.then_some(entrada)
}

/// Confere se `quem` pode mexer na execução: 404 se não a vê, 403 se vê mas não pode.
#[allow(
    clippy::result_large_err,
    reason = "o Err já é a resposta HTTP pronta, devolvida uma vez"
)]
pub(crate) fn alteravel(st: &ExecucoesState, quem: &Identidade, id: &str) -> Result<(), Response> {
    let Some(entrada) = visivel(st, quem, id) else {
        return Err(nao_encontrada(id));
    };
    let pode = entrada
        .execucao
        .lock()
        .map(|e| quem.pode_alterar(&e.tenant, &e.dono))
        .unwrap_or(false);
    if pode {
        Ok(())
    } else {
        Err(sem_permissao("mexer em execução de outra pessoa"))
    }
}

async fn get_execucao(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    let Some(entrada) = visivel(&st, &quem, &id) else {
        return nao_encontrada(&id);
    };
    let v = entrada.execucao.lock().map(|e| {
        let dela = e.estado.terminou() && e.tenant == quem.tenant && e.dono == quem.dono;
        (publica(&e), dela)
    });
    let v = v.map(|(mut v, dela)| {
        zylos_egress::redator_fluxo::esconder_json(&mut v, &entrada.segredos());
        (v, dela)
    });
    // F61.3: a dona abrindo uma execução terminada tira a marca de não lida.
    let v = v.map(|(v, dela)| {
        if dela {
            crate::nao_lidas::aberta(&id, &quem.tenant, &quem.dono);
        }
        v
    });
    match v {
        Ok(mut v) => {
            // Um subagente parado esperando alguém aparece na mãe (B7).
            if let Some(f) = esperando_na_arvore(&st, &id).filter(|f| f.id != id) {
                v["aguardando_subagente"] = f.json();
            }
            Json(v).into_response()
        }
        Err(_) => nao_encontrada(&id),
    }
}

#[derive(Debug, Deserialize)]
struct FiltroLista {
    bot: Option<String>,
    estado: Option<EstadoExecucao>,
    limite: Option<usize>,
}

async fn get_execucoes(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Query(f): Query<FiltroLista>,
) -> Response {
    let mut lista: Vec<(chrono::DateTime<chrono::Utc>, Value)> = st
        .execucoes
        .iter()
        .filter_map(|kv| {
            let e = kv.value().execucao.lock().ok()?;
            if !quem.pode_ver(&e.tenant) {
                return None;
            }
            if f.bot.as_deref().is_some_and(|b| b != e.bot) {
                return None;
            }
            if f.estado.is_some_and(|s| s != e.estado) {
                return None;
            }
            Some((e.criada_em, resumo(&e)))
        })
        .collect();
    lista.sort_by_key(|x| std::cmp::Reverse(x.0));
    let limite = f.limite.unwrap_or(50).min(200);
    let itens: Vec<Value> = lista.into_iter().take(limite).map(|(_, v)| v).collect();
    Json(json!({ "execucoes": itens })).into_response()
}

#[derive(Deserialize)]
struct PedidoPrevisao {
    bot: String,
    tarefa: String,
}

/// `GET /execucoes/previsao?bot=&tarefa=` (F79.17): quanto costuma levar uma tarefa assim.
async fn get_previsao(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Query(p): Query<PedidoPrevisao>,
) -> Response {
    let historico: Vec<_> = st
        .execucoes
        .iter()
        .filter_map(|kv| {
            let e = kv.value().execucao.lock().ok()?;
            (quem.pode_ver(&e.tenant) && e.bot == p.bot && e.estado == EstadoExecucao::Concluida)
                .then(|| zylos_agente::previsao::Caso {
                    tarefa: e.tarefa.clone(),
                    segundos: e.gasto.segundos_ativos,
                })
        })
        .collect();
    let faixa = zylos_agente::previsao::prever(&historico, &p.tarefa);
    let frase = faixa.as_ref().map_or_else(
        || "ainda não sei: há poucas tarefas parecidas terminadas".to_string(),
        |f| f.frase(),
    );
    Json(json!({"previsao": faixa, "frase": frase})).into_response()
}

impl ExecucoesState {
    /// Os contadores das execuções que `quem` pode ver desde `desde`, no fuso dado ("Meu mês",
    /// F47.7): as da memória, que estão mais em dia, e as do banco que já saíram dela.
    pub(crate) fn registros_para_resumo(
        &self,
        quem: &Identidade,
        fuso: &chrono::FixedOffset,
        desde: chrono::DateTime<chrono::Utc>,
    ) -> Vec<crate::meu_mes::Registro> {
        let mut por_id = std::collections::HashMap::new();
        if let Some(b) = &self.banco {
            let guardadas = b
                .contadores_desde(&quem.tenant, desde)
                .unwrap_or_else(|erro| {
                    tracing::warn!(%erro, "resumo só com as execuções da memória");
                    Vec::new()
                });
            for c in guardadas {
                let Ok(quando) = chrono::DateTime::parse_from_rfc3339(&c.criada_em) else {
                    continue;
                };
                let r = crate::meu_mes::Registro {
                    quando: quando.with_timezone(fuso),
                    bot: c.bot,
                    conversa: c.conversa,
                    tarefa: c.tarefa,
                    custo_usd: c.custo_usd,
                };
                por_id.insert(c.id, r);
            }
        }
        for kv in self.execucoes.iter() {
            let Ok(e) = kv.value().execucao.lock() else {
                continue;
            };
            if quem.pode_ver(&e.tenant) {
                let r = crate::meu_mes::Registro {
                    quando: e.criada_em.with_timezone(fuso),
                    bot: e.bot.clone(),
                    conversa: e.conversa_id.clone(),
                    tarefa: e.tarefa.clone(),
                    custo_usd: e.gasto.custo_usd.unwrap_or(0.0),
                };
                por_id.insert(e.id.clone(), r);
            }
        }
        por_id.into_values().collect()
    }

    /// O tempo de cada tarefa que quem pede mandou fazer desde `desde`: banco e memória (F47.2).
    pub(crate) fn usos_da_pessoa(
        &self,
        quem: &Identidade,
        desde: chrono::DateTime<chrono::Utc>,
    ) -> Vec<zylos_skills::automatizar::Uso> {
        let uso = |t: zylos_agente::duravel::Tempo| zylos_skills::automatizar::Uso {
            tarefa: t.tarefa,
            conversa: t.conversa,
            inicio: t.criada_em.timestamp(),
            minutos: t.segundos / 60.0,
        };
        let mut por_id = std::collections::HashMap::new();
        if let Some(b) = &self.banco {
            let guardados = b
                .tempos_desde(&quem.tenant, &quem.dono, desde)
                .unwrap_or_else(|erro| {
                    tracing::warn!(%erro, "uso só com as execuções da memória");
                    Vec::new()
                });
            for t in guardados {
                por_id.insert(t.id.clone(), uso(t));
            }
        }
        for kv in self.execucoes.iter() {
            let Ok(e) = kv.value().execucao.lock() else {
                continue;
            };
            if e.tenant == quem.tenant && e.dono == quem.dono && e.criada_em >= desde {
                let Some(t) = zylos_agente::duravel::Tempo::de(&e) else {
                    continue;
                };
                por_id.insert(t.id.clone(), uso(t));
            }
        }
        por_id.into_values().collect()
    }
}

#[derive(Deserialize)]
struct Orientacao {
    texto: String,
}

/// `POST /execucoes/:id/orientar` `{texto}`: comenta no meio, sem parar a execução; o
/// texto entra como mensagem da pessoa antes do próximo passo (F32 32.11).
async fn post_orientar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(o): Json<Orientacao>,
) -> Response {
    if let Err(r) = alteravel(&st, &quem, &id) {
        return r;
    }
    let texto = o.texto.trim();
    if texto.is_empty() || texto.len() > LIMITE_PERGUNTA {
        return problema_simples(
            StatusCode::UNPROCESSABLE_ENTITY,
            "orientacao-invalida",
            "Orientação inválida",
            "o texto deve ter entre 1 caractere e o limite de uma pergunta".into(),
        );
    }
    let Some(entrada) = st.execucoes.get(&id).map(|e| e.value().clone()) else {
        return nao_encontrada(&id);
    };
    let quem_disse = format!("{}: {texto}", quem.dono);
    if let Some(n) = entrada.orientar(&quem_disse) {
        (StatusCode::ACCEPTED, Json(json!({"aceita": true, "id": n}))).into_response()
    } else {
        problema_simples(
            StatusCode::CONFLICT,
            "execucao-terminada",
            "A execução já terminou",
            format!("a execução {id} não está rodando"),
        )
    }
}

/// `GET /execucoes/:id/orientacoes` (F39.12): as orientações na fila, na ordem.
async fn get_orientacoes(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    let Some(entrada) = visivel(&st, &quem, &id) else {
        return nao_encontrada(&id);
    };
    Json(json!({"orientacoes": entrada.pendentes()})).into_response()
}

/// `DELETE /execucoes/:id/orientacoes/:item` (F39.12): cancela antes de chegar ao modelo.
async fn delete_orientacao(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((id, item)): Path<(String, u64)>,
) -> Response {
    if let Err(r) = alteravel(&st, &quem, &id) {
        return r;
    }
    let Some(entrada) = st.execucoes.get(&id).map(|e| e.value().clone()) else {
        return nao_encontrada(&id);
    };
    if entrada.cancelar_orientacao(item) {
        Json(json!({"cancelada": true})).into_response()
    } else {
        problema_simples(
            StatusCode::NOT_FOUND,
            "orientacao-nao-encontrada",
            "Orientação não encontrada",
            "a orientação já entrou na conversa ou não existe".into(),
        )
    }
}

/// `GET /execucoes/:id/contexto` (F37.6): quanto da janela cada parte ocupa.
async fn get_contexto(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    let Some(entrada) = visivel(&st, &quem, &id) else {
        return nao_encontrada(&id);
    };
    let Some(e) = entrada.mostrar() else {
        return nao_encontrada(&id);
    };
    let r = match &entrada.agente {
        Some(a) => a.relatorio_contexto(&e),
        None => zylos_agente::contexto::relatorio(&e, &[]),
    };
    let texto = zylos_agente::contexto::em_texto(&r);
    let mut v = serde_json::to_value(&r).unwrap_or_else(|_| json!({}));
    v["texto"] = json!(texto);
    Json(v).into_response()
}

#[derive(Debug, Default, Deserialize)]
struct PedidoCompactar {
    #[serde(default)]
    foco: Option<String>,
}

/// `POST /execucoes/:id/compactar {foco?}` (F37.6): compacta antes do próximo passo.
async fn post_compactar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
    corpo: Option<Json<PedidoCompactar>>,
) -> Response {
    if let Err(r) = alteravel(&st, &quem, &id) {
        return r;
    }
    let foco = corpo.and_then(|Json(p)| p.foco);
    if foco.as_deref().is_some_and(|f| f.len() > LIMITE_PERGUNTA) {
        return problema_simples(
            StatusCode::UNPROCESSABLE_ENTITY,
            "foco-invalido",
            "Foco grande demais",
            "o foco deve caber no limite de uma pergunta".into(),
        );
    }
    let Some(entrada) = st.execucoes.get(&id).map(|e| e.value().clone()) else {
        return nao_encontrada(&id);
    };
    if entrada.compactar(foco.as_deref()) {
        (StatusCode::ACCEPTED, Json(json!({"aceita": true}))).into_response()
    } else {
        problema_simples(
            StatusCode::CONFLICT,
            "execucao-terminada",
            "A execução já terminou",
            format!("a execução {id} não está rodando"),
        )
    }
}

/// `GET /execucoes/:id/recibos`: confere de novo, agora, os recibos de ferramenta da
/// execução (F35.1). Pega também o que mudou no banco depois que ela terminou.
/// F56.3: texto do fato com a origem e o prazo; memória antiga (sem os dois) fica igual.
fn anotar_origem(
    texto: String,
    content: &serde_json::Value,
    agora: chrono::DateTime<chrono::Utc>,
) -> String {
    use zylos_memory_system::origem;
    if texto.is_empty()
        || (origem::origem_de(content).is_none() && origem::valida_ate(content).is_none())
    {
        return texto;
    }
    format!("{texto} [{}]", origem::descrever(content, agora))
}

/// F56.3: `GET /bots/:nome/memorias` — os fatos que o bot guardou para quem pergunta, com
/// origem e validade, para o cockpit mostrar de onde veio cada um.
async fn get_memorias(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
) -> Response {
    use zylos_memory_system::origem;
    let Some(grafo) = &st.memoria.memoria_grafo else {
        return Json(json!({ "memorias": [] })).into_response();
    };
    let owner = match quem.tenant.as_str() {
        "local" | "" => nome.clone(),
        t => format!("t:{}/{nome}", t.escape_default()),
    };
    let tag = format!(
        "usuario:{}",
        zylos_ferramentas::memoria::normalizar(&quem.dono)
    );
    let nos = match grafo
        .query(ContextQuery {
            scope: Some(MemoryScope::Agent),
            owner_id: Some(owner),
            tags: vec![tag],
            limit: Some(200),
            ..Default::default()
        })
        .await
    {
        Ok(n) => n,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "erro": e.to_string() })),
            )
                .into_response()
        }
    };
    let agora = chrono::Utc::now();
    let memorias: Vec<serde_json::Value> = nos
        .iter()
        .filter_map(|n| {
            let texto = n.content.get("texto").and_then(serde_json::Value::as_str)?;
            Some(json!({
                "id": n.id.as_str(),
                "texto": zylos_ferramentas::memoria::mascarar_texto(texto),
                "criada_em": n.created_at,
                "origem": origem::origem_de(&n.content).map(origem::Origem::como_texto),
                "origem_rotulo": origem::descrever(&n.content, agora),
                "valida_ate": origem::valida_ate(&n.content).map(|d| d.to_rfc3339()),
                "vencida": origem::vencida(&n.content, agora),
            }))
        })
        .collect();
    Json(json!({ "memorias": memorias })).into_response()
}

/// F61.9: a tarefa resolvida vira roteiro. Só as chamadas que deram certo, na ordem.
async fn get_roteiro(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    let Some(entrada) = visivel(&st, &quem, &id) else {
        return nao_encontrada(&id);
    };
    let Some(e) = entrada.mostrar() else {
        return nao_encontrada(&id);
    };
    let chamadas: Vec<_> = e
        .passos
        .iter()
        .filter_map(|p| p.ferramenta())
        .filter(|f| !f.erro)
        .collect();
    let nao_da = |motivo: String| {
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({"erro": motivo})),
        )
            .into_response()
    };
    let tem = |prefixo: &str| chamadas.iter().any(|f| f.nome.starts_with(prefixo));
    let (no_celular, no_navegador) = (tem("mobile."), tem("navegador."));
    if !no_celular && !no_navegador {
        return nao_da(
            "a execução não tem ações no celular nem no navegador que deram certo".into(),
        );
    }
    let pares = || chamadas.iter().map(|f| (f.nome.as_str(), &f.argumentos));
    let mut corpo = serde_json::Map::new();
    let mut avisos = Vec::new();
    if no_celular {
        let nome = Some(format!("roteiro de {}", e.id));
        match zylos_ferramentas::mobile::roteiro::das_chamadas(nome, pares()) {
            Ok(r) => {
                corpo.insert("yaml".into(), json!(r.fluxo.para_yaml()));
                avisos.extend(r.avisos);
            }
            Err(motivo) => return nao_da(motivo),
        }
    }
    // O navegador vira `{url, acoes}`, o mesmo formato de `POST /api/v1/crawl`.
    if no_navegador {
        match zylos_ferramentas::roteiro::das_chamadas_navegador(pares()) {
            Ok(r) => {
                corpo.insert("navegador".into(), json!({"url": r.url, "acoes": r.acoes}));
                avisos.extend(r.avisos);
            }
            Err(motivo) => return nao_da(motivo),
        }
    }
    corpo.insert("avisos".into(), json!(avisos));
    Json(serde_json::Value::Object(corpo)).into_response()
}

async fn get_recibos(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    let Some(entrada) = visivel(&st, &quem, &id) else {
        return nao_encontrada(&id);
    };
    let Some(e) = entrada.mostrar() else {
        return nao_encontrada(&id);
    };
    let nomes: Vec<String> = st
        .ferramentas
        .read()
        .map(|r| r.nomes().map(str::to_string).collect())
        .unwrap_or_default();
    let rel = zylos_agente::recibos::verificar(
        &st.seguranca.recibos,
        &e,
        nomes.iter().map(String::as_str),
    );
    Json(json!({
        "marcado": rel.marcado(),
        "selo_verde": rel.selo_verde(),
        "selo": zylos_agente::contaminacoes::selo(&rel.contaminacoes),
        "relatorio": rel,
        "recibos": e.recibos.values().map(|r| json!({
            "id_chamada": r.id_chamada,
            "ferramenta": r.nome,
            "recibo": r.curto(),
            "fato": r.fato,
            "erro": r.erro,
            "em": r.em,
        })).collect::<Vec<_>>(),
    }))
    .into_response()
}

/// `GET /pedidos`: tudo que espera uma pessoa agora (F35.3), um cartão por execução, do
/// mais antigo ao mais novo. Cada item traz o pedido tipado e para onde mandar a resposta.
async fn get_pedidos(State(st): State<ExecucoesState>, quem: Identidade) -> Response {
    let mut lista: Vec<(chrono::DateTime<chrono::Utc>, Value)> = st
        .execucoes
        .iter()
        .filter_map(|kv| {
            let e = kv.value().execucao.lock().ok()?;
            if !quem.pode_ver(&e.tenant) || !e.estado.aguardando() {
                return None;
            }
            let p = e.pedido.as_ref()?;
            let acao = if p.tipo.e_resposta() {
                "responder"
            } else {
                "decidir"
            };
            Some((
                p.criado_em,
                json!({
                    "execucao_id": e.id,
                    "bot": e.bot,
                    "tarefa": e.tarefa.chars().take(200).collect::<String>(),
                    "estado": e.estado,
                    "pedido": p,
                    "rotulo": p.tipo.rotulo(),
                    "acao": format!("/api/v1/execucoes/{}/{acao}", e.id),
                }),
            ))
        })
        .collect();
    lista.sort_by_key(|x| x.0);
    let itens: Vec<Value> = lista.into_iter().map(|(_, v)| v).collect();
    Json(json!({ "pedidos": itens })).into_response()
}

async fn post_cancelar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Response {
    if let Err(r) = alteravel(&st, &quem, &id) {
        return r;
    }
    cancelar(&st, &id)
}

/// Cancela a execução (parada esperando alguém: termina na hora; rodando: pede para parar).
pub(crate) fn cancelar(st: &ExecucoesState, id: &str) -> Response {
    let id = id.to_string();
    let Some(entrada) = st.execucoes.get(&id).map(|e| e.value().clone()) else {
        return nao_encontrada(&id);
    };
    let estado = entrada.execucao.lock().map(|e| e.estado).ok();
    match estado {
        Some(s) if s.terminou() => problema_simples(
            StatusCode::CONFLICT,
            "execucao-terminada",
            "A execução já terminou",
            format!("a execução está em {s:?}"),
        ),
        Some(s) if s.aguardando() => {
            // Nada rodando: marca direto.
            entrada.cancelar.cancel();
            let copia = entrada.execucao.lock().ok().map(|mut e| {
                e.estado = EstadoExecucao::Cancelada;
                e.motivo_fim = Some(zylos_agente::MotivoFim::Cancelada);
                e.pendentes.clear();
                e.atualizada_em = chrono::Utc::now();
                // F78.7: ninguém mais vai digitar a senha desta execução.
                zylos_agente::valores_secretos::na_execucao(&mut e);
                e.clone()
            });
            if let Some(e) = copia {
                let fim = EventoAgente::Terminou {
                    estado: EstadoExecucao::Cancelada,
                    motivo: Some(zylos_agente::MotivoFim::Cancelada),
                };
                let novos = entrada
                    .tradutor
                    .lock()
                    .map(|mut t| t.traduzir(&fim, &e))
                    .unwrap_or_default();
                entrada.registrar(novos);
                let (agente, banco) = (entrada.agente.clone(), st.banco.clone());
                tokio::task::spawn_blocking(move || {
                    if let Some(a) = agente {
                        a.soltar_sessao(&e);
                    }
                    if let Some(erro) = banco.and_then(|b| b.salvar(&e).err()) {
                        tracing::warn!(%erro, "o cancelamento não foi gravado");
                    }
                });
            }
            if let Some(p) = st.seguranca.caixa.clone() {
                let i = id.clone();
                tokio::spawn(async move {
                    p.decidido_na_execucao(&i, false, Some("execução cancelada".into()))
                        .await
                });
            }
            Json(json!({"estado": EstadoExecucao::Cancelada})).into_response()
        }
        _ => {
            entrada.cancelar.cancel();
            Json(json!({"estado": "cancelando"})).into_response()
        }
    }
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Resposta {
    resposta: String,
    #[serde(default)]
    quem: Option<String>,
}

/// Atalho para responder a `humano.perguntar`.
async fn post_responder(
    st: State<ExecucoesState>,
    quem: Identidade,
    id: Path<String>,
    Json(r): Json<Resposta>,
) -> Response {
    post_decidir(
        st,
        quem,
        id,
        Json(Decisao {
            aprovar: true,
            motivo: None,
            quem: r.quem,
            resposta: Some(r.resposta),
            valor_usd: None,
            pedido: None,
            automatica: false,
        }),
    )
    .await
}

async fn post_decidir(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(decisao): Json<Decisao>,
) -> Response {
    if let Err(r) = alteravel(&st, &quem, &id) {
        return r;
    }
    if let Err(r) = conferir_assinatura(&st, &id, decisao.aprovar).await {
        return *r;
    }
    let aprovado = decisao.aprovar;
    let mut resp = match decidir(&st, &id, decisao).await {
        Ok(()) => (
            StatusCode::ACCEPTED,
            Json(json!({"aprovado": aprovado, "estado": EstadoExecucao::Rodando})),
        )
            .into_response(),
        Err(r) => *r,
    };
    // Rota antiga (F15.4): a decisão de uma aprovação é `POST /aprovacoes/:id/decidir`,
    // que também retoma a execução parada no pedido.
    resp.headers_mut()
        .insert("deprecation", axum::http::HeaderValue::from_static("true"));
    resp.headers_mut().insert(
        axum::http::header::LINK,
        axum::http::HeaderValue::from_static("</api/v1/aprovacoes>; rel=\"successor-version\""),
    );
    resp
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct PedidoModo {
    modo: String,
}

/// Troca o modo de permissão (37.4) de uma execução parada esperando alguém (aprovação ou
/// resposta). Rodando, a troca espera a próxima parada: o laço trabalha numa cópia e a
/// gravaria por cima.
async fn post_modo(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(id): Path<String>,
    Json(p): Json<PedidoModo>,
) -> Response {
    if let Err(r) = alteravel(&st, &quem, &id) {
        return r;
    }
    let modo = match p.modo.parse::<zylos_agente::ModoPermissao>() {
        Ok(m) => m,
        Err(m) => {
            return problema_simples(
                StatusCode::UNPROCESSABLE_ENTITY,
                "modo-invalido",
                "Modo de permissão desconhecido",
                m,
            )
        }
    };
    let Some(entrada) = st.execucoes.get(&id).map(|e| e.value().clone()) else {
        return nao_encontrada(&id);
    };
    // A execução aparece parada um pouco antes de a tarefa que pausou gravar o estado dela, que
    // apagaria a troca: espera essa tarefa. Rodando, a vez fica presa, e o 409 sai na hora.
    let parada = entrada.execucao.lock().is_ok_and(|e| e.estado.aguardando());
    let _vez = if parada {
        Some(entrada.vez.lock().await)
    } else {
        None
    };
    let copia = match entrada.execucao.lock() {
        Ok(mut e) if e.estado.aguardando() => {
            if modo.afrouxa(e.aprovacao.modo) && !quem.papel_amplo() {
                return sem_permissao("afrouxar o modo de permissão");
            }
            e.trocar_modo(modo, Some(&quem.dono));
            e.clone()
        }
        Ok(e) => {
            return problema_simples(
                StatusCode::CONFLICT,
                "execucao-nao-parada",
                "Só dá para trocar o modo com a execução parada",
                format!(
                    "a execução está em {:?}; troque quando ela parar para aprovação ou resposta",
                    e.estado
                ),
            )
        }
        Err(_) => return nao_encontrada(&id),
    };
    if let Some(b) = st.banco.clone() {
        // Ainda com a vez: a decisão que vier logo depois não grava antes desta.
        let _ = tokio::task::spawn_blocking(move || b.salvar(&copia)).await;
    }
    Json(json!({"modo": modo, "descricao": modo.descricao()})).into_response()
}

/// F39.48: com a assinatura local ligada, aprovar algo de alta consequência por fora da
/// caixa (rota da execução, Telegram) é recusado: só `/aprovacoes/:id/decidir` com a
/// decisão assinada. Negar e responder pergunta seguem livres. Os caminhos internos (a
/// própria caixa depois da decisão assinada, regra "sempre permitir") não passam por aqui.
pub(crate) async fn conferir_assinatura(
    st: &ExecucoesState,
    id: &str,
    aprovar: bool,
) -> Result<(), Box<Response>> {
    if !aprovar || !st.seguranca.assinatura_ligada {
        return Ok(());
    }
    let alvo = esperando_na_arvore(st, id).map(|e| e.id);
    let id = alvo.as_deref().unwrap_or(id);
    let estado = st
        .execucoes
        .get(id)
        .and_then(|x| x.value().execucao.lock().ok().map(|e| e.estado));
    if !matches!(
        estado,
        Some(EstadoExecucao::AguardandoAprovacao | EstadoExecucao::Travada)
    ) {
        return Ok(());
    }
    let exige = match &st.seguranca.caixa {
        Some(p) => p.exige_assinatura(id).await,
        None => Some(String::new()),
    };
    let Some(pedido) = exige else {
        return Ok(());
    };
    let onde = if pedido.is_empty() {
        "pela caixa de aprovações".to_string()
    } else {
        format!("em /aprovacoes/{pedido}/decidir")
    };
    Err(Box::new(problema_simples(
        StatusCode::PRECONDITION_REQUIRED,
        "assinatura-exigida",
        "Esta aprovação exige decisão assinada",
        format!("aprove {onde} com a decisão assinada pela sua chave local"),
    )))
}

/// A decisão responde ao pedido que a execução está esperando agora.
fn pedido_confere(e: &Execucao, decisao: &Decisao) -> bool {
    match &decisao.pedido {
        None => true,
        Some(id) => e.pedido.as_ref().is_some_and(|p| &p.id == id),
    }
}

fn pedido_antigo() -> Box<Response> {
    Box::new(problema_simples(
        StatusCode::CONFLICT,
        "pedido-antigo",
        "Esta resposta é de um pedido que já passou",
        "a execução está esperando outra coisa agora; responda ao pedido atual".into(),
    ))
}

/// O resultado de [`assumir`].
enum Posse {
    Ganhou,
    Perdeu,
}

/// F72.5: assume a execução no banco antes de continuar. Sem banco não há outro processo. Um
/// erro do banco não prende a execução: ele é avisado e ela segue com a ficha que tinha.
///
/// `gravar`: grava antes esta cópia. A pausa pode não ter chegado ao banco (disco cheio), e aí
/// o estado velho de lá pareceria outro processo.
async fn assumir(
    st: &ExecucoesState,
    e: &mut Execucao,
    estados: &[EstadoExecucao],
    gravar: bool,
) -> Posse {
    let Some(b) = st.banco.clone() else {
        return Posse::Ganhou;
    };
    let (copia, estados) = (e.clone(), estados.to_vec());
    let r = tokio::task::spawn_blocking(move || {
        if gravar {
            b.salvar(&copia)?;
        }
        b.assumir(&copia, &estados)
    })
    .await;
    match r {
        Ok(Ok(Some(ficha))) => {
            e.ficha = ficha;
            Posse::Ganhou
        }
        Ok(Ok(None) | Err(ErroBanco::PerdeuPosse(_))) => Posse::Perdeu,
        Ok(Err(err)) => {
            tracing::warn!(erro = %err, execucao = %e.id, "não assumiu a execução no banco");
            Posse::Ganhou
        }
        Err(err) => {
            tracing::warn!(erro = %err, execucao = %e.id, "não assumiu a execução no banco");
            Posse::Ganhou
        }
    }
}

/// Mostra o que o outro processo gravou no lugar da cópia daqui, que ficou velha.
async fn reler_do_banco(st: &ExecucoesState, entrada: &Entrada, e: &Execucao) {
    let Some(b) = st.banco.clone() else {
        return;
    };
    let (id, passo) = (e.id.clone(), u32::MAX);
    let lida = tokio::task::spawn_blocking(move || b.checkpoint(&id, passo)).await;
    if let (Ok(Ok(Some(nova))), Ok(mut g)) = (lida, entrada.execucao.lock()) {
        *g = nova;
    }
}

/// Aplica a decisão humana e retoma a execução em segundo plano.
pub(crate) async fn decidir(
    st: &ExecucoesState,
    id: &str,
    decisao: Decisao,
) -> Result<(), Box<Response>> {
    // A mãe trabalhando com uma filha (ou neta) parada esperando: a decisão é dela (B7).
    let alvo = esperando_na_arvore(st, id).map(|e| e.id);
    let id = alvo.as_deref().unwrap_or(id);
    let Some(entrada) = st.execucoes.get(id).map(|e| e.value().clone()) else {
        return Err(Box::new(nao_encontrada(id)));
    };
    let mut decisao = decisao;
    // Resposta atrasada: recusa antes de guardar qualquer segredo no cofre.
    if let Ok(e) = entrada.execucao.lock() {
        if !pedido_confere(&e, &decisao) {
            return Err(pedido_antigo());
        }
    }
    // F35.3: o segredo vai direto para o cofre do tenant; a execução só fica sabendo que ele
    // foi guardado (o valor nunca chega ao agente, ao banco nem aos eventos).
    let segredo = entrada.execucao.lock().ok().and_then(|e| {
        e.pedido
            .as_ref()
            .filter(|p| {
                e.estado.aguardando() && p.tipo == zylos_agente::pedidos::TipoPedido::Segredo
            })
            .map(|p| {
                (
                    e.tenant.clone(),
                    p.dados["nome"].as_str().unwrap_or_default().to_string(),
                )
            })
    });
    if let Some((tenant, nome)) = segredo {
        let valor = decisao.resposta.take().filter(|v| !v.trim().is_empty());
        match valor {
            Some(v) if decisao.aprovar => {
                if !crate::cofre_tenant::nome_valido(&nome) {
                    return Err(Box::new(problema_simples(
                        StatusCode::UNPROCESSABLE_ENTITY,
                        "nome-de-segredo-invalido",
                        "Nome de segredo inválido",
                        format!("o bot pediu um nome que o cofre não aceita: {nome}"),
                    )));
                }
                let quem = decisao.quem.clone().unwrap_or_else(|| "pedido".into());
                if let Ok(mut f) = entrada.filtro.lock() {
                    f.esconder_tambem(v.trim());
                }
                if let Err(err) = st.seguranca.cofres.guardar(&tenant, &nome, v.trim(), &quem) {
                    return Err(Box::new(problema_simples(
                        StatusCode::SERVICE_UNAVAILABLE,
                        "cofre-indisponivel",
                        "Não deu para guardar o segredo",
                        err,
                    )));
                }
            }
            _ => decisao.aprovar = false,
        }
    }
    let copia = match entrada.execucao.lock() {
        Ok(mut e) if e.estado.aguardando() && pedido_confere(&e, &decisao) => {
            let c = e.clone();
            // Marca como rodando já, para uma segunda decisão não passar.
            e.estado = EstadoExecucao::Rodando;
            c
        }
        Ok(e) if e.estado.aguardando() => return Err(pedido_antigo()),
        Ok(e) => {
            return Err(Box::new(problema_simples(
                StatusCode::CONFLICT,
                "sem-aprovacao-pendente",
                "Nada aguardando aprovação ou resposta",
                format!("a execução está em {:?}", e.estado),
            )))
        }
        Err(_) => return Err(Box::new(nao_encontrada(id))),
    };
    if let Some(p) = st.seguranca.caixa.clone() {
        let (i, a, m) = (id.to_string(), decisao.aprovar, decisao.motivo.clone());
        tokio::spawn(async move { p.decidido_na_execucao(&i, a, m).await });
    }
    let st2 = st.clone();
    tokio::spawn(async move {
        let Some(agente) = entrada.agente.clone() else {
            return;
        };
        // Espera a tarefa que pausou terminar de gravar o estado.
        let _vez = entrada.vez.lock().await;
        let mut e = match entrada.execucao.lock() {
            Ok(mut g) if g.estado.aguardando() => {
                let c = g.clone();
                g.estado = EstadoExecucao::Rodando;
                c
            }
            _ => copia,
        };
        // F72.5: só depois de quem pausou terminar de gravar, para a ficha nova não valer
        // contra a gravação dele.
        if let Posse::Perdeu = assumir(
            &st2,
            &mut e,
            &[
                EstadoExecucao::AguardandoAprovacao,
                EstadoExecucao::AguardandoResposta,
                EstadoExecucao::Travada,
            ],
            true,
        )
        .await
        {
            tracing::warn!(execucao = %e.id, "outro processo já respondeu esta execução; a decisão daqui não vale");
            reler_do_banco(&st2, &entrada, &e).await;
            return;
        }
        let _ = agente
            .retomar(&mut e, decisao, entrada.cancelar.clone())
            .await;
        // Terminou depois da decisão (aprovada ou recusada): rastro bruto e revisor também,
        // como no fim de uma execução que não parou.
        revisar_se_terminou(&st2, &e, agente.pasta_da(&e)).await;
        if let Ok(mut g) = entrada.execucao.lock() {
            // Cancelada enquanto a resposta chegava: não escreve por cima do cancelamento.
            if g.estado == EstadoExecucao::Cancelada && e.estado != EstadoExecucao::Cancelada {
                tracing::info!(execucao = %e.id, "fim ignorado: execução cancelada durante a decisão");
            } else {
                *g = e;
            }
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    #[test]
    fn so_e_descartavel_a_pasta_que_o_ambiente_diz() {
        let raiz = tempfile::tempdir().unwrap();
        let copia = raiz.path().join("copia");
        let vizinha = raiz.path().join("vizinha");
        std::fs::create_dir_all(copia.join("dentro")).unwrap();
        std::fs::create_dir_all(&vizinha).unwrap();
        // Sem a variável, nenhuma pasta é: escrever nela continua pedindo aprovação.
        assert!(!pasta_descartavel(&copia));

        std::env::set_var("ZYLOS_PASTAS_DESCARTAVEIS", &copia);
        let respostas = [&copia, &copia.join("dentro"), &vizinha].map(|p| pasta_descartavel(p));
        std::env::remove_var("ZYLOS_PASTAS_DESCARTAVEIS");
        assert_eq!(respostas, [true, true, false]);
    }

    #[test]
    fn integracoes_da_instalacao_nao_valem_para_outro_tenant() {
        let mut base = Registro::com_nativas();
        for f in crate::ferramentas_integracoes::do_ambiente(&|n| {
            (n == "SLACK_BOT_TOKEN").then(|| "xoxb-da-instalacao".to_string())
        }) {
            base.registrar_arc(f).unwrap();
        }
        let tem = |r: &Registro, n: &str| r.perfil(n).is_some();
        let vazio: crate::cofre_tenant::Valores = Default::default();
        // Local sem nada no cofre: segue com as da instalação.
        let local = integracoes_do_tenant(&base, zylos_agente::TENANT_LOCAL, &vazio);
        assert!(tem(&local, "integracoes.slack.enviar"));
        // Outro tenant sem token: nada de Slack, mas as nativas continuam.
        let acme = integracoes_do_tenant(&base, "acme", &vazio);
        assert!(!tem(&acme, "integracoes.slack.enviar"));
        assert!(tem(&acme, "matematica.calcular"));
        // Com token do Notion no cofre: entra o Notion da acme; o Slack da instalação, não.
        let cofre: crate::cofre_tenant::Valores = Arc::new(
            [("NOTION_TOKEN".to_string(), "secret_acme".to_string())]
                .into_iter()
                .collect(),
        );
        let acme = integracoes_do_tenant(&base, "acme", &cofre);
        assert!(!tem(&acme, "integracoes.slack.enviar"));
        assert!(tem(&acme, "integracoes.notion.enviar"));
        // No local, o token do cofre se soma ao que a instalação já tinha.
        let local = integracoes_do_tenant(&base, zylos_agente::TENANT_LOCAL, &cofre);
        assert!(tem(&local, "integracoes.slack.enviar"));
        assert!(tem(&local, "integracoes.notion.enviar"));
    }

    #[test]
    fn outro_tenant_nao_usa_as_ferramentas_da_maquina_nem_os_documentos_do_local() {
        let d = tempfile::tempdir().unwrap();
        let st = estado(d.path()).com_documentos(d.path().join("documentos"));
        let mut base = Registro::com_nativas();
        let fs = zylos_ferramentas::computador::ferramentas(Some(
            zylos_ferramentas::computador::Canal::novo(
                "http://127.0.0.1:9",
                "token-de-teste-0123456789",
            ),
        ))
        .into_iter()
        .chain(zylos_ferramentas::mobile::ferramentas(Default::default()))
        .chain(zylos_ferramentas::documentos::ferramentas(
            st.areas
                .documentos
                .indice(zylos_agente::TENANT_LOCAL)
                .unwrap(),
        ));
        for f in fs {
            base.registrar_arc(f).unwrap();
        }
        let conta = |r: &Registro, p: &str| r.nomes().filter(|n| n.starts_with(p)).count();
        assert!(conta(&base, "computador.") > 0 && conta(&base, "mobile.") > 0);
        let vazio: crate::cofre_tenant::Valores = Default::default();
        // O local segue com tudo, inclusive o próprio índice, e ganha a busca do cérebro.
        let local = ferramentas_do_tenant(&st, &base, zylos_agente::TENANT_LOCAL, &vazio);
        assert_eq!(local.nomes().count(), base.nomes().count() + 1);
        // Outro tenant: sem tela, celular, navegador e MCP; documentos trocados pelos dele.
        let acme = ferramentas_do_tenant(&st, &base, "acme", &vazio);
        for p in FERRAMENTAS_DA_MAQUINA {
            assert_eq!(conta(&acme, p), 0, "{p} ficou para a acme");
        }
        assert_eq!(conta(&acme, "documentos."), conta(&base, "documentos."));
        // E o índice que a acme ganhou é o dela, não o do local.
        assert!(!Arc::ptr_eq(
            &st.areas.documentos.indice("acme").unwrap(),
            &st.areas
                .documentos
                .indice(zylos_agente::TENANT_LOCAL)
                .unwrap()
        ));
        assert!(acme.perfil("matematica.calcular").is_some());
    }

    /// F32.16: só o que diz algo sobre o modelo vira nota da memória de recompensa.
    #[test]
    fn nota_da_execucao_so_conta_o_que_e_do_modelo() {
        use zylos_agente::MotivoFim as M;
        let mut e = Execucao::nova(PedidoExecucao {
            bot: "b".into(),
            sistema: "s".into(),
            tarefa: "t".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        });
        e.estado = EstadoExecucao::Concluida;
        assert_eq!(nota_da_execucao(&e), Some(1.0));
        e.estado = EstadoExecucao::Falhou;
        for (motivo, nota) in [
            (M::SemEvidencia, Some(0.0)),
            (M::LimitePassos, Some(0.0)),
            (M::Orcamento, None),
            (M::ErroProvedor, None),
        ] {
            e.motivo_fim = Some(motivo);
            assert_eq!(nota_da_execucao(&e), nota);
        }
        e.estado = EstadoExecucao::Cancelada;
        assert_eq!(nota_da_execucao(&e), None);
    }

    /// F39.78: passado o teto, o painel ainda recebe aprovação, pergunta e fim, e fica
    /// sabendo (uma vez) que faltam eventos.
    #[test]
    fn eventos_acima_do_teto_guardam_os_essenciais_e_avisam() {
        let e = Execucao::nova(PedidoExecucao {
            bot: "b".into(),
            sistema: "s".into(),
            tarefa: "t".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        });
        let delta =
            serde_json::json!({"type": "TEXT_MESSAGE_CONTENT", "messageId": "m", "delta": "a"});
        let cheio = vec![delta.clone(); MAX_EVENTOS];
        // Sem os segredos do processo: os de outro teste segurariam o texto e trocariam a ordem.
        let ent = Entrada::nova(e, None, None, cheio).com_segredos(Default::default());
        let aprovacao =
            serde_json::json!({"type": "CUSTOM", "name": "zylos.aprovacao_pendente", "value": {}});
        let fim = serde_json::json!({"type": "RUN_FINISHED"});
        ent.registrar(vec![
            delta.clone(),
            aprovacao.clone(),
            delta.clone(),
            fim.clone(),
        ]);
        let v = ent.eventos.lock().unwrap();
        let resto: Vec<_> = v[MAX_EVENTOS..]
            .iter()
            .map(|e| {
                e["name"]
                    .as_str()
                    .or(e["type"].as_str())
                    .unwrap()
                    .to_string()
            })
            .collect();
        assert_eq!(
            resto,
            vec![
                "zylos.eventos_cortados",
                "zylos.aprovacao_pendente",
                "RUN_FINISHED"
            ]
        );
        assert_eq!(v[MAX_EVENTOS]["value"]["a_partir"], MAX_EVENTOS);
        assert!(!evento_essencial(&delta));
    }

    #[test]
    fn quem_lota_o_mapa_empurra_as_proprias_execucoes() {
        let d = tempfile::tempdir().unwrap();
        let st = estado(d.path());
        let nova = |tenant: &str, minutos: i64| {
            let mut e = Execucao::nova(PedidoExecucao {
                bot: "b".into(),
                sistema: "s".into(),
                tarefa: "t".into(),
                historico: vec![],
                limites: Default::default(),
                aprovacao: Default::default(),
                conversa_id: None,
                espaco_modo: Default::default(),
            });
            e.tenant = tenant.into();
            e.estado = EstadoExecucao::Concluida;
            e.atualizada_em = chrono::Utc::now() - chrono::Duration::minutes(minutos);
            (
                e.id.clone(),
                Arc::new(Entrada::nova(e, None, None, Vec::new())),
            )
        };
        // As do local são as mais antigas; a acme enche o resto do mapa.
        let mut do_local = Vec::new();
        for _ in 0..5 {
            let (id, e) = nova(zylos_agente::TENANT_LOCAL, 10_000);
            do_local.push(id.clone());
            st.guardar(id, e);
        }
        for i in 0..(MAX_GUARDADAS + 20) {
            let (id, e) = nova("acme", 1_000 - i as i64);
            st.guardar(id, e);
        }
        assert_eq!(st.execucoes.len(), MAX_GUARDADAS);
        for id in &do_local {
            assert!(
                st.execucoes.contains_key(id),
                "a acme tirou do mapa uma execução do local"
            );
        }
    }

    #[test]
    fn resumo_leva_o_pai_para_a_arvore_do_cockpit() {
        // O DAG do Swarm (F23.5) monta a árvore com `pai_id`; sem ele vira lista plana.
        let mut filho = Execucao::nova(PedidoExecucao {
            bot: "calc".into(),
            sistema: String::new(),
            tarefa: "subtarefa".into(),
            historico: Vec::new(),
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        });
        assert_eq!(resumo(&filho)["pai_id"], Value::Null);
        filho.pai_id = Some("exec-pai".into());
        assert_eq!(resumo(&filho)["pai_id"], "exec-pai");
    }

    fn estado(pasta: &std::path::Path) -> ExecucoesState {
        let cfg = Config {
            pasta_bots: pasta.to_path_buf(),
            ..Config::do_ambiente()
        };
        ExecucoesState::novo(cfg, Default::default(), Registro::com_embutidas())
    }

    async fn pedir(app: &Router, metodo: &str, uri: &str, corpo: Value) -> (StatusCode, Value) {
        let r = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(metodo)
                    .uri(uri)
                    .header("content-type", "application/json")
                    .body(Body::from(corpo.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        let s = r.status();
        let b = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
        (s, serde_json::from_slice(&b).unwrap_or(Value::Null))
    }

    #[test]
    fn execucao_terminada_nao_muda_de_estado() {
        let com = |estado| {
            let pedido = json!({"bot": "b", "sistema": "", "tarefa": "t"});
            let mut e = Execucao::nova(serde_json::from_value(pedido).unwrap());
            e.estado = estado;
            e
        };
        use EstadoExecucao::{Cancelada, Concluida, Rodando};
        assert!(selada(&com(Cancelada), &com(Concluida)));
        assert!(!selada(&com(Rodando), &com(Concluida)));
        assert!(!selada(&com(Cancelada), &com(Cancelada)));
    }

    /// Aceite de 23/12 (37.4): trocar o modo logo que a tarefa aparece parada respondia 200, e a
    /// tarefa que pausou gravava o estado antigo por cima.
    #[tokio::test]
    async fn trocar_modo_espera_a_tarefa_que_pausou_gravar() {
        let d = tempfile::tempdir().unwrap();
        let st = estado(d.path());
        let pedido = json!({"bot": "b", "sistema": "", "tarefa": "escreva dois arquivos"});
        let mut e = Execucao::nova(serde_json::from_value(pedido).unwrap());
        e.estado = EstadoExecucao::AguardandoAprovacao;
        let antiga = e.clone();
        let entrada = Arc::new(Entrada::nova(e, None, None, vec![]));
        st.guardar(antiga.id.clone(), entrada.clone());
        let app = create_execucoes_router(st)
            .layer(axum::middleware::from_fn(crate::identidade::modo_local));

        let vez = entrada.vez.lock().await;
        let rota = format!("/execucoes/{}/modo", antiga.id);
        let troca =
            tokio::spawn(async move { pedir(&app, "POST", &rota, json!({"modo": "plano"})).await });
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        *entrada.execucao.lock().unwrap() = antiga;
        drop(vez);

        let (s, v) = troca.await.unwrap();
        assert_eq!(s, StatusCode::OK, "{v}");
        let e = entrada.execucao.lock().unwrap();
        assert_eq!(e.aprovacao.modo, zylos_agente::ModoPermissao::Plano);
        assert!(e
            .passos
            .iter()
            .any(|p| p.tipo == zylos_agente::TipoPasso::Modo));
    }

    #[tokio::test]
    async fn bot_inexistente_da_404() {
        let d = tempfile::tempdir().unwrap();
        let app = create_execucoes_router(estado(d.path()))
            .layer(axum::middleware::from_fn(crate::identidade::modo_local));
        let (s, v) = pedir(&app, "POST", "/bots/nada/executar", json!({"tarefa": "oi"})).await;
        assert_eq!(s, StatusCode::NOT_FOUND, "{v}");
    }

    /// F56.3: o cockpit lê os fatos do bot com origem e validade, só os de quem pergunta.
    #[tokio::test]
    async fn memorias_do_bot_trazem_origem_e_so_de_quem_pergunta() {
        use zylos_memory_system::origem::{self, Origem};
        let d = tempfile::tempdir().unwrap();
        let grafo = Arc::new(ContextGraph::open(":memory:").unwrap());
        let reg = zylos_personalities::PersonalityRegistry::open("sqlite://:memory:")
            .await
            .unwrap();
        let st = estado(d.path()).com_memoria_prompt(
            grafo.clone(),
            Arc::new(crate::personalities_api::PersonalitiesHandleInner { registry: reg }),
        );
        let eu = zylos_ferramentas::memoria::normalizar(zylos_agente::DONO_LOCAL);
        for (texto, usuario, o) in [
            ("meu fato", eu.as_str(), Some(Origem::Pessoa)),
            ("fato antigo", eu.as_str(), None),
            ("fato de outra pessoa", "beto", Some(Origem::Pessoa)),
        ] {
            let mut no = zylos_memory_system::ContextNode::new(
                json!({"texto": texto}),
                MemoryScope::Agent,
                "calc",
            );
            if let Some(o) = o {
                origem::marcar(&mut no.content, o, None);
            }
            no.tags = vec![format!("usuario:{usuario}")];
            grafo.add_node(no).await.unwrap();
        }
        let app = create_execucoes_router(st)
            .layer(axum::middleware::from_fn(crate::identidade::modo_local));
        let (s, v) = pedir(&app, "GET", "/bots/calc/memorias", Value::Null).await;
        assert_eq!(s, StatusCode::OK, "{v}");
        let lista = v["memorias"].as_array().unwrap();
        assert_eq!(lista.len(), 2, "{v}");
        let meu = lista.iter().find(|m| m["texto"] == "meu fato").unwrap();
        assert_eq!(meu["origem"], "pessoa");
        assert_eq!(meu["origem_rotulo"], "a pessoa disse");
        assert_eq!(meu["vencida"], false);
        let antigo = lista.iter().find(|m| m["texto"] == "fato antigo").unwrap();
        assert_eq!(antigo["origem"], Value::Null);
    }

    #[tokio::test]
    async fn tarefa_vazia_da_422() {
        let d = tempfile::tempdir().unwrap();
        let app = create_execucoes_router(estado(d.path()))
            .layer(axum::middleware::from_fn(crate::identidade::modo_local));
        let (s, _) = pedir(&app, "POST", "/bots/x/executar", json!({"tarefa": " "})).await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[tokio::test]
    async fn execucao_inexistente_da_404() {
        let d = tempfile::tempdir().unwrap();
        let app = create_execucoes_router(estado(d.path()))
            .layer(axum::middleware::from_fn(crate::identidade::modo_local));
        let (s, _) = pedir(&app, "GET", "/execucoes/abc", Value::Null).await;
        assert_eq!(s, StatusCode::NOT_FOUND);
        let (s, v) = pedir(&app, "GET", "/execucoes", Value::Null).await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(v["execucoes"], json!([]));
    }

    /// Abre um grafo em memória e grava fatos exatamente como `memoria.lembrar` faria:
    /// owner_id = `t:<tenant>/<bot>` ou `<bot>`, tag `usuario:<id_normalizado>`.
    async fn fonte_com_grafo_em_memoria() -> (FonteMemoriaGateway, Arc<ContextGraph>) {
        let grafo = Arc::new(ContextGraph::open(":memory:").expect("grafo em memória deve abrir"));
        // Registry de personalidades em memória para os testes de perfil.
        let reg = zylos_personalities::PersonalityRegistry::open("sqlite://:memory:")
            .await
            .expect("registry em memória");
        let personalities =
            Arc::new(crate::personalities_api::PersonalitiesHandleInner { registry: reg });
        let fonte = FonteMemoriaGateway {
            grafo: grafo.clone(),
            personalities: Some(personalities),
        };
        (fonte, grafo)
    }

    async fn gravar_fato(
        grafo: &ContextGraph,
        tenant: &str,
        bot: &str,
        usuario: &str,
        texto: &str,
    ) {
        let owner = match tenant {
            "local" | "" => bot.to_string(),
            t => format!("t:{}/{bot}", t.escape_default()),
        };
        let tag = format!(
            "usuario:{}",
            zylos_ferramentas::memoria::normalizar(usuario)
        );
        let mut no = zylos_memory_system::ContextNode::new(
            serde_json::json!({"texto": texto}),
            MemoryScope::Agent,
            owner,
        );
        no.tags = vec![tag];
        grafo.add_node(no).await.expect("add_node");
    }

    /// F78.7: enquanto a aprovação espera, a memória tem a senha, mas a API não a mostra.
    #[test]
    fn api_nao_mostra_a_senha_que_espera_aprovacao() {
        let mut e = Execucao::nova(PedidoExecucao {
            bot: "b".into(),
            sistema: String::new(),
            tarefa: "entrar".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        });
        let c = zylos_pensar::conversa::ChamadaFerramenta {
            id: "c".into(),
            nome: "navegador.digitar".into(),
            argumentos: serde_json::json!({"seletor": "#s", "texto": "Abrico#7"}),
        };
        e.mensagens
            .push(zylos_pensar::conversa::Mensagem::Assistente {
                partes: vec![],
                chamadas: vec![c.clone()],
            });
        e.pendentes = vec![c.clone()];
        e.estado = EstadoExecucao::AguardandoAprovacao;
        e.valores_secretos = vec!["Abrico#7".into()];
        let v = publica(&e);
        assert!(!v.to_string().contains("Abrico"), "{v}");
        assert_eq!(
            v["pendentes"][0]["argumentos"]["texto"],
            zylos_ferramentas::VALOR_ESCONDIDO
        );
        assert_eq!(v["pendentes"][0]["argumentos"]["seletor"], "#s");
        let x = Entrada::nova(e, None, None, Vec::new());
        let vista = format!("{:?}", x.mostrar().unwrap());
        assert!(!vista.contains("Abrico"), "{vista}");
        // Quem continua a execução ainda tem o que digitar.
        assert_eq!(x.execucao.lock().unwrap().pendentes, vec![c]);
    }

    /// 305: a API mostra o caractere que troca o nome do arquivo na tela; a execução guarda o
    /// argumento original.
    #[test]
    fn api_mostra_o_caractere_escondido_no_pedido() {
        let mut e = Execucao::nova(PedidoExecucao {
            bot: "b".into(),
            sistema: String::new(),
            tarefa: "gravar".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        });
        let c = zylos_pensar::conversa::ChamadaFerramenta {
            id: "c".into(),
            nome: "arquivos.escrever".into(),
            argumentos: serde_json::json!({"caminho": "rela\u{202E}txt.exe"}),
        };
        e.pendentes = vec![c.clone()];
        e.resposta = Some("x\u{1b}[2K\r✔ PASS\u{202E}".into());
        let v = publica(&e);
        assert_eq!(
            v["pendentes"][0]["argumentos"]["caminho"],
            "rela⟨U+202E⟩txt.exe"
        );
        assert_eq!(v["resposta"], "x\n✔ PASS");
        assert_eq!(e.pendentes, vec![c]);
    }

    /// F78.7: a senha some dos eventos em memória e no banco, mesmo gravados há pouco.
    #[tokio::test]
    async fn senha_some_dos_eventos_gravados() {
        let banco = Arc::new(Banco::em_memoria().unwrap());
        let e = Execucao::nova(PedidoExecucao {
            bot: "b".into(),
            sistema: String::new(),
            tarefa: "entrar".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        });
        banco.salvar(&e).unwrap();
        let x = Entrada::nova(e, None, Some(banco.clone()), Vec::new());
        x.registrar(vec![
            serde_json::json!({"type": "RUN_STARTED"}),
            serde_json::json!({"type": "TOOL_CALL_ARGS", "toolCallId": "c", "delta": "{\"texto\":\"Abrico#7\"}"}),
        ]);
        x.esconder(&["Abrico#7".to_string()]);
        for _ in 0..100 {
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            let g = &banco.carregar(1).unwrap()[0];
            let tudo = serde_json::to_string(&g.eventos).unwrap();
            if g.eventos.len() == 2 && !tudo.contains("Abrico") {
                assert!(tudo.contains(zylos_ferramentas::VALOR_ESCONDIDO));
                return;
            }
        }
        panic!("a senha ficou no banco");
    }

    /// F61.4: fato frio (sem uso há meses) fica fora do prompt; o mais forte vem primeiro.
    #[tokio::test]
    async fn buscar_fatos_pula_frios_e_ordena_pela_forca() {
        let (fonte, grafo) = fonte_com_grafo_em_memoria().await;
        gravar_fato(&grafo, "local", "calc", "alice", "fato comum").await;
        let agora = chrono::Utc::now();
        let mut forte = zylos_memory_system::ContextNode::new(
            serde_json::json!({"texto": "fato repetido"}),
            MemoryScope::Agent,
            "calc",
        );
        zylos_memory_system::forca::repetir(&mut forte.content, agora);
        forte.tags = vec!["usuario:alice".into()];
        grafo.add_node(forte).await.unwrap();
        let mut frio = zylos_memory_system::ContextNode::new(
            serde_json::json!({"texto": "fato esquecido"}),
            MemoryScope::Agent,
            "calc",
        );
        frio.created_at = (agora - chrono::Duration::days(90)).to_rfc3339();
        frio.tags = vec!["usuario:alice".into()];
        grafo.add_node(frio).await.unwrap();
        let fatos = fonte
            .buscar_fatos("local", "calc", "alice", "", 10)
            .await
            .unwrap();
        let textos: Vec<&str> = fatos.iter().map(|f| f.texto.as_str()).collect();
        assert_eq!(textos, vec!["fato repetido", "fato comum"]);
    }

    /// F56.3: o fato vai para o prompt com a origem; vencido, com o aviso; antigo, igual.
    #[tokio::test]
    async fn buscar_fatos_leva_origem_e_aviso_de_vencida() {
        use zylos_memory_system::origem::{self, Origem};
        let (fonte, grafo) = fonte_com_grafo_em_memoria().await;
        gravar_fato(&grafo, "local", "calc", "alice", "fato antigo sem origem").await;
        let agora = chrono::Utc::now();
        let mut no = zylos_memory_system::ContextNode::new(
            serde_json::json!({"texto": "promoção do dia"}),
            MemoryScope::Agent,
            "calc",
        );
        origem::marcar(
            &mut no.content,
            Origem::Fonte,
            Some(origem::prazo(agora - chrono::Duration::hours(25), 24)),
        );
        no.tags = vec!["usuario:alice".into()];
        grafo.add_node(no).await.unwrap();
        let fatos = fonte
            .buscar_fatos("local", "calc", "alice", "", 10)
            .await
            .unwrap();
        let textos: Vec<&str> = fatos.iter().map(|f| f.texto.as_str()).collect();
        assert!(textos.contains(&"fato antigo sem origem"), "{textos:?}");
        let promo = textos
            .iter()
            .find(|t| t.starts_with("promoção do dia"))
            .unwrap();
        assert!(
            promo.contains("de uma fonte; vencida em") && promo.contains("confira antes de usar"),
            "{promo}"
        );
    }

    #[tokio::test]
    async fn buscar_fatos_isola_usuarios_do_mesmo_bot_e_tenant() {
        let (fonte, grafo) = fonte_com_grafo_em_memoria().await;
        // Dois usuários do mesmo bot no tenant local.
        gravar_fato(&grafo, "local", "calc", "alice", "alice gosta de Rust").await;
        gravar_fato(&grafo, "local", "calc", "bob", "bob prefere Go").await;
        // Mais fatos de alice para provar que o limite não corta o bob.
        for i in 0..5 {
            gravar_fato(&grafo, "local", "calc", "alice", &format!("extra-{i}")).await;
        }

        let alice = fonte
            .buscar_fatos("local", "calc", "alice", "", 10)
            .await
            .unwrap();
        let bob = fonte
            .buscar_fatos("local", "calc", "bob", "", 10)
            .await
            .unwrap();

        assert!(
            alice
                .iter()
                .all(|f| f.texto.contains("alice") || f.texto.starts_with("extra")),
            "alice recebeu fato que não é dela: {:?}",
            alice
        );
        assert_eq!(bob.len(), 1, "bob deveria ter só 1 fato: {:?}", bob);
        assert!(bob[0].texto.contains("bob"), "bob recebeu fato errado");
        // Nenhum fato do alice vazou para o bob.
        assert!(
            !bob.iter().any(|f| f.texto.contains("Rust")),
            "fato da alice vazou para o bob"
        );
    }

    #[tokio::test]
    async fn buscar_fatos_isola_tenants_diferentes() {
        let (fonte, grafo) = fonte_com_grafo_em_memoria().await;
        gravar_fato(&grafo, "acme", "calc", "carlos", "segredo da acme").await;
        gravar_fato(&grafo, "globex", "calc", "carlos", "segredo da globex").await;

        let acme = fonte
            .buscar_fatos("acme", "calc", "carlos", "", 10)
            .await
            .unwrap();
        let globex = fonte
            .buscar_fatos("globex", "calc", "carlos", "", 10)
            .await
            .unwrap();

        assert_eq!(acme.len(), 1);
        assert!(acme[0].texto.contains("acme"));
        assert_eq!(globex.len(), 1);
        assert!(globex[0].texto.contains("globex"));
        // Sem vazamento cruzado.
        assert!(!acme.iter().any(|f| f.texto.contains("globex")));
        assert!(!globex.iter().any(|f| f.texto.contains("acme")));
    }

    #[tokio::test]
    async fn perfil_usuario_isola_tenants_com_mesmo_nome() {
        use zylos_personalities::{Division, PersonalityProfile};

        let (fonte, _grafo) = fonte_com_grafo_em_memoria().await;
        let reg = &fonte.personalities.as_ref().unwrap().registry;

        // Mesmo slug de usuário em dois tenants diferentes → slugs distintos no banco.
        let mut p_acme = PersonalityProfile::new("t:acme/carlos", "Carlos ACME", Division::Custom);
        p_acme.communication_style.tone = "formal".into();
        reg.create(&p_acme).await.unwrap();

        let mut p_globex =
            PersonalityProfile::new("t:globex/carlos", "Carlos Globex", Division::Custom);
        p_globex.communication_style.tone = "casual".into();
        reg.create(&p_globex).await.unwrap();

        let perfil_acme = fonte
            .perfil_usuario("acme", "carlos")
            .await
            .unwrap()
            .expect("perfil da acme");
        let perfil_globex = fonte
            .perfil_usuario("globex", "carlos")
            .await
            .unwrap()
            .expect("perfil da globex");

        assert!(
            perfil_acme.resumo.contains("formal"),
            "perfil da acme deveria ser formal: {}",
            perfil_acme.resumo
        );
        assert!(
            perfil_globex.resumo.contains("casual"),
            "perfil da globex deveria ser casual: {}",
            perfil_globex.resumo
        );
        // Sem vazamento: cada tenant vê só o seu.
        assert!(!perfil_acme.resumo.contains("casual"));
        assert!(!perfil_globex.resumo.contains("formal"));

        // Tenant local usa slug simples (sem prefixo), então não colide com `t:acme/carlos`.
        let perfil_local = fonte.perfil_usuario("local", "carlos").await.unwrap();
        assert!(
            perfil_local.is_none(),
            "local não deveria ver o perfil da acme/globex"
        );
    }

    #[test]
    fn diff_de_arquivo_mostra_o_que_mudou_e_recusa_o_que_nao_le() {
        let d = tempfile::tempdir().unwrap();
        let base = d.path().join("pontos");
        let raiz = d.path().join("trab");
        std::fs::create_dir_all(&raiz).unwrap();
        let a = raiz.join("a.txt");
        std::fs::write(&a, "um\ndois\n").unwrap();
        zylos_ferramentas::pontos::guardar_em(&base, "e1", &raiz, &a);
        std::fs::write(&a, "um\nDOIS\n").unwrap();
        let b = raiz.join("b.bin");
        zylos_ferramentas::pontos::guardar_em(&base, "e1", &raiz, &b);
        std::fs::write(&b, [0xff, 0xfe, 0x00]).unwrap();
        let c = raiz.join("c.txt");
        std::fs::write(&c, "x").unwrap();
        zylos_ferramentas::pontos::guardar_em(&base, "e1", &raiz, &c);
        std::fs::remove_file(&c).unwrap();
        let v: Vec<Value> = zylos_ferramentas::pontos::mudados_em(&base, "e1")
            .into_iter()
            .map(|(e, antes)| diff_de_arquivo(&e, antes))
            .collect();
        assert_eq!(v[0]["caminho"], "a.txt");
        let tipos: String = v[0]["linhas"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l["tipo"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(tipos, " -+");
        assert_eq!(v[1]["binario"], true);
        assert_eq!(v[1]["criado"], true);
        assert_eq!(v[2]["apagado"], true);
        assert_eq!(v[2]["linhas"][0]["tipo"], "-");
        // Criado e apagado na mesma execução: sem linhas.
        let d2 = raiz.join("d.txt");
        zylos_ferramentas::pontos::guardar_em(&base, "e2", &raiz, &d2);
        let v = zylos_ferramentas::pontos::mudados_em(&base, "e2");
        let x = diff_de_arquivo(&v[0].0, v[0].1.clone());
        assert_eq!(x["apagado"], true);
        assert!(x.get("linhas").is_none());
        #[cfg(unix)]
        {
            let fora = tempfile::tempdir().unwrap();
            std::fs::write(fora.path().join("segredo"), "nao").unwrap();
            let l = raiz.join("link.txt");
            std::fs::write(&l, "a").unwrap();
            zylos_ferramentas::pontos::guardar_em(&base, "e3", &raiz, &l);
            std::fs::remove_file(&l).unwrap();
            std::os::unix::fs::symlink(fora.path().join("segredo"), &l).unwrap();
            let v = zylos_ferramentas::pontos::mudados_em(&base, "e3");
            let x = diff_de_arquivo(&v[0].0, v[0].1.clone());
            assert_eq!(x["fora"], true, "{x}");
            assert!(ler_dentro(&raiz, &l).is_err());
        }
    }
}

/// Converte o histórico do pedido do chat em mensagens do pensar (F37.26).
/// Os limites são os de [`zylos_contrato::historico`], que o cockpit respeita ao montar o pedido.
fn historico_do_pedido(
    t: &[TurnoHistorico],
) -> Result<Vec<zylos_pensar::conversa::Mensagem>, String> {
    use zylos_contrato::historico::{
        MAX_TEXTO, MAX_TOTAL, MAX_TURNOS, PAPEL_ASSISTENTE, PAPEL_USUARIO,
    };

    if t.len() > MAX_TURNOS {
        return Err(format!(
            "histórico tem {} turnos; o máximo é {MAX_TURNOS}",
            t.len()
        ));
    }
    let mut total = 0usize;
    let mut msgs = Vec::with_capacity(t.len());
    for (i, turno) in t.iter().enumerate() {
        if turno.texto.trim().is_empty() {
            continue; // texto vazio é pulado
        }
        if turno.texto.chars().count() > MAX_TEXTO {
            return Err(format!(
                "texto do turno {} é longo demais; o máximo é {MAX_TEXTO} caracteres",
                i + 1
            ));
        }
        total += turno.texto.chars().count();
        if total > MAX_TOTAL {
            return Err(format!(
                "histórico é longo demais; o total máximo é {MAX_TOTAL} caracteres"
            ));
        }
        let parte = zylos_pensar::conversa::Parte::texto(turno.texto.clone());
        let msg = match turno.papel.as_str() {
            PAPEL_USUARIO | "user" => zylos_pensar::conversa::Mensagem::Usuario {
                partes: vec![parte],
            },
            PAPEL_ASSISTENTE | "assistant" => zylos_pensar::conversa::Mensagem::Assistente {
                partes: vec![parte],
                chamadas: vec![],
            },
            outro => {
                return Err(format!(
                    "papel \"{outro}\" no turno {} não é válido; use usuario ou assistente",
                    i + 1
                ))
            }
        };
        msgs.push(msg);
    }
    Ok(msgs)
}

#[cfg(test)]
mod testes_historico {
    use super::*;

    fn turno(papel: &str, texto: &str) -> TurnoHistorico {
        TurnoHistorico {
            papel: papel.into(),
            texto: texto.into(),
        }
    }

    #[test]
    fn converte_os_dois_papeis() {
        let t = vec![turno("usuario", "oi"), turno("assistant", "olá")];
        let m = historico_do_pedido(&t).unwrap();
        assert_eq!(m.len(), 2);
        assert!(matches!(
            &m[0],
            zylos_pensar::conversa::Mensagem::Usuario { partes } if partes.len() == 1
        ));
        assert!(matches!(
            &m[1],
            zylos_pensar::conversa::Mensagem::Assistente { partes, chamadas }
                if partes.len() == 1 && chamadas.is_empty()
        ));
    }

    #[test]
    fn papel_invalido() {
        let t = vec![turno("sistema", "x")];
        assert!(historico_do_pedido(&t).is_err());
    }

    #[test]
    fn limite_de_turnos() {
        let t: Vec<TurnoHistorico> = (0..101).map(|_| turno("usuario", "x")).collect();
        assert!(historico_do_pedido(&t).is_err());
        let t: Vec<TurnoHistorico> = (0..100).map(|_| turno("usuario", "x")).collect();
        assert!(historico_do_pedido(&t).is_ok());
    }

    #[test]
    fn limite_total() {
        let texto = "a".repeat(40_000);
        let t: Vec<TurnoHistorico> = (0..11).map(|_| turno("usuario", &texto)).collect();
        assert!(historico_do_pedido(&t).is_err());
    }

    #[test]
    fn texto_vazio_e_pulado() {
        let t = vec![turno("usuario", "  "), turno("user", "oi")];
        let m = historico_do_pedido(&t).unwrap();
        assert_eq!(m.len(), 1);
    }
}

#[cfg(test)]
mod testes_de_anexos {
    use super::*;
    use crate::files_api::Guardado;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\nresto";

    fn guardado(pasta: &std::path::Path, nome: &str, conteudo: &[u8]) -> Guardado {
        let caminho = pasta.join(nome);
        std::fs::write(&caminho, conteudo).unwrap();
        Guardado {
            nome: nome.into(),
            caminho,
            bytes: conteudo.len() as u64,
        }
    }

    #[test]
    fn imagem_e_reconhecida_pelo_conteudo_e_so_tres_vao() {
        let d = tempfile::tempdir().unwrap();
        let mut anexos = vec![
            guardado(d.path(), "foto.txt", PNG),
            guardado(d.path(), "texto.png", b"nao sou imagem"),
            guardado(d.path(), "som.webp", b"RIFF\0\0\0\0WAVE"),
            guardado(d.path(), "b.webp", b"RIFF\0\0\0\0WEBP"),
            guardado(d.path(), "c.jpg", b"\xff\xd8\xff\xe0"),
            guardado(d.path(), "d.gif", b"GIF89a"),
        ];
        let nomes = |a: &[Guardado]| -> (Vec<String>, Vec<String>) {
            let r = imagens_dos_anexos(a);
            let vao = r.na_mensagem.into_iter().map(|(n, _)| n).collect();
            (vao, r.de_fora)
        };
        let (vao, de_fora) = nomes(&anexos);
        assert_eq!(vao, ["foto.txt", "b.webp", "c.jpg"]);
        assert_eq!(de_fora, ["d.gif"]);
        anexos[0].bytes = MAX_IMAGEM_ANEXO + 1;
        let (vao, de_fora) = nomes(&anexos);
        assert_eq!(vao, ["b.webp", "c.jpg", "d.gif"]);
        assert_eq!(de_fora, ["foto.txt"]);
    }

    #[test]
    fn a_nota_so_manda_ler_o_que_o_robo_consegue_ler() {
        let d = tempfile::tempdir().unwrap();
        let anexos = [
            guardado(d.path(), "a.csv", b"1,2"),
            guardado(d.path(), "f.png", PNG),
        ];
        let nota = |a: &[Guardado], vao: &[String], ler| nota_anexos(a, vao, &[], ler).unwrap();
        let foto = ["f.png".to_string()];
        assert!(nota(&anexos, &foto, true).contains("Use arquivos.ler para abrir."));
        assert!(nota(&anexos, &foto, false).contains("Você não tem arquivos.ler"));
        assert!(!nota(&anexos[1..], &foto, true).contains("arquivos.ler"));
        let grande = nota_anexos(&anexos[1..], &[], &foto, true).unwrap();
        assert!(grande.contains("não couberam na mensagem e você não vai ver"));
        assert!(!grande.contains("arquivos.ler"));
    }
}
