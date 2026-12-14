//! O gateway como servidor MCP (F27, `docs/mcp.md`).
//!
//! - `POST /api/v1/mcp`: transporte HTTP "streamable". `tools/call` responde em SSE quando o
//!   cliente aceita `text/event-stream` (progresso e perguntas antes do resultado); o resto
//!   em JSON. `?perfil=hermes`, `?bot=X` e `?ferramentas=a,b` mudam o que aparece.
//! - `DELETE /api/v1/mcp`: encerra a sessão (`Mcp-Session-Id`).
//! - [`servir_stdio`]: o mesmo backend por stdio, dentro do processo (`zylos-gateway --mcp-stdio`).
//!
//! O protocolo mora em `zylos-mcp-servidor`; aqui está o [`Zylos`], o backend: ferramentas com
//! egress, aprovação na caixa única (F15) e evidência no livro (F14); bots como ferramentas
//! `bot.<nome>` (execuções normais); recursos (documentos, rastros, memória) e prompts
//! (personas); identidade por tenant e escopos `mcp:*` dos tokens pessoais (F16).

use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use axum::{
    body::Bytes,
    extract::{Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::post,
    Extension, Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use tokio::sync::mpsc;
use zylos_agente::governanca::{CtxGov, Feito, Governanca, GovernancaEgress, Veredito};
use zylos_agente::{Decisao, EstadoExecucao};
use zylos_approval::{ApprovalDecision, CreateApprovalRequest, MotivoAprovacao};
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta};
use zylos_mcp_servidor::{
    self as nucleo, codigo, ArgPrompt, Backend, CancellationToken, Conteudo, ConteudoRecurso, Ctx,
    Dicas, ErroMcp, Ferramenta, InfoServidor, MensagemPrompt, ModeloRecurso, Prompt, PromptObtido,
    Recurso, Resultado, Sessao,
};
use zylos_pensar::conversa::{ChamadaFerramenta, Parte};

use crate::execucoes_api::{ExecucoesState, Inicio};
use crate::identidade::Identidade;
use crate::tokens_pessoais::ViaTokenPessoal;

/// Escopos de token pessoal do MCP (F27.6).
pub const ESCOPO_FERRAMENTAS: &str = "mcp:ferramentas";
pub const ESCOPO_BOTS: &str = "mcp:bots";
/// O "bot" dos pedidos de aprovação e das evidências das chamadas diretas.
pub const BOT_MCP: &str = "mcp";
const PREFIXO_BOT: &str = "bot.";
/// Sessões HTTP paradas há mais que isto somem.
const SESSAO_OCIOSA: Duration = Duration::from_secs(6 * 3600);
const INTERVALO_PROGRESSO: Duration = Duration::from_secs(15);

fn segundos_do_ambiente(nome: &str, padrao: u64) -> Duration {
    Duration::from_secs(
        std::env::var(nome)
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .filter(|s| *s > 0)
            .unwrap_or(padrao),
    )
}

/// `ZYLOS_MCP_PRAZO_APROVACAO` (segundos, padrão 600).
pub fn prazo_aprovacao() -> Duration {
    segundos_do_ambiente("ZYLOS_MCP_PRAZO_APROVACAO", 600)
}

/// `ZYLOS_MCP_PRAZO_BOT` (segundos, padrão 1800).
pub fn prazo_bot() -> Duration {
    segundos_do_ambiente("ZYLOS_MCP_PRAZO_BOT", 1800)
}

/// Sessões abertas ao mesmo tempo por pessoa.
const SESSOES_POR_DONO: usize = 32;

/// Sessões HTTP abertas (ver `SESSOES_POR_DONO`).
#[derive(Default)]
pub struct SessoesMcp(dashmap::DashMap<String, (Arc<Sessao>, String, Instant)>);

impl SessoesMcp {
    fn pegar(&self, id: &str, dono: &str) -> Option<Arc<Sessao>> {
        let mut e = self.0.get_mut(id)?;
        if e.1 != dono {
            return None;
        }
        e.2 = Instant::now();
        Some(e.0.clone())
    }

    fn criar(&self, dono: &str) -> Arc<Sessao> {
        let agora = Instant::now();
        self.0
            .retain(|_, v| agora.duration_since(v.2) < SESSAO_OCIOSA);
        // No máximo SESSOES_POR_DONO abertas por pessoa: a mais parada sai.
        let mut minhas: Vec<(String, Instant)> = self
            .0
            .iter()
            .filter(|e| e.value().1 == dono)
            .map(|e| (e.key().clone(), e.value().2))
            .collect();
        if minhas.len() >= SESSOES_POR_DONO {
            minhas.sort_by_key(|(_, t)| *t);
            for (id, _) in minhas.iter().take(minhas.len() + 1 - SESSOES_POR_DONO) {
                if let Some((_, (s, _, _))) = self.0.remove(id) {
                    s.cancelar_tudo();
                }
            }
        }
        let id = uuid::Uuid::new_v4().to_string();
        let s = Sessao::nova(id.clone());
        self.0.insert(id, (s.clone(), dono.to_string(), agora));
        s
    }

    fn encerrar(&self, id: &str, dono: &str) -> bool {
        match self.0.remove_if(id, |_, v| v.1 == dono) {
            Some((_, (s, _, _))) => {
                s.cancelar_tudo();
                true
            }
            None => false,
        }
    }
}

/// O que aparece nesta conexão.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Opcoes {
    /// Só o bot X (um dos `expor_bots`; fora deles, só para quem administra a instalação).
    #[serde(default)]
    pub bot: Option<String>,
    /// Só estas ferramentas, separadas por vírgula; `prefixo.*` vale.
    #[serde(default)]
    pub ferramentas: Option<String>,
    /// `hermes` = perfil Hermes (27.7).
    #[serde(default)]
    pub perfil: Option<String>,
}

impl Opcoes {
    fn hermes(&self) -> bool {
        self.perfil.as_deref() == Some("hermes")
    }

    fn filtro(&self) -> Option<Vec<String>> {
        self.ferramentas.as_ref().map(|f| {
            f.split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
    }
}

fn casa(padrao: &str, nome: &str) -> bool {
    match padrao.strip_suffix('*') {
        Some(p) => nome.starts_with(p),
        None => padrao == nome,
    }
}

/// O backend MCP do zylos para uma pessoa e uma conexão.
pub struct Zylos {
    pub st: ExecucoesState,
    pub quem: Identidade,
    /// Escopos do token pessoal; `None` = login ou modo local (vale o papel).
    pub escopos: Option<Vec<String>>,
    pub opcoes: Opcoes,
}

impl Zylos {
    fn tem_escopo(&self, e: &str) -> bool {
        match &self.escopos {
            None => true,
            Some(l) => l.iter().any(|x| x == e || x == "escrever"),
        }
    }

    fn pode_ferramentas(&self) -> bool {
        self.tem_escopo(ESCOPO_FERRAMENTAS)
    }

    fn pode_bots(&self) -> bool {
        self.tem_escopo(ESCOPO_BOTS) && self.quem.pode_executar()
    }

    /// Dono da memória das chamadas diretas (`memoria.*`): um por tenant, para um tenant não
    /// ler o que outro guardou pelo MCP.
    fn dono_da_memoria(&self) -> String {
        if self.quem.tenant == zylos_agente::TENANT_LOCAL {
            BOT_MCP.to_string()
        } else {
            format!("{BOT_MCP}@{}", self.quem.tenant)
        }
    }

    /// Bots cuja memória esta conexão pode ler: os que ela pode chamar; todos para quem
    /// administra a instalação.
    fn bots_com_memoria_visivel(&self) -> Vec<String> {
        if !self.pode_ferramentas() {
            return Vec::new();
        }
        if self.quem.administra_a_instalacao() {
            return zylos_pensar::bots::listar(&self.st.cfg.pasta_bots)
                .into_iter()
                .map(|b| b.nome)
                .collect();
        }
        self.bots()
    }

    /// A resposta do cliente MCP (elicitation) vale como decisão de aprovação?
    ///
    /// Quem responde o elicitation é o programa do cliente, não necessariamente uma pessoa:
    /// um cliente com prompt injection pode "aprovar" a si mesmo. Por isso, por padrão
    /// (`ZYLOS_MCP_APROVAR_NO_CLIENTE=local`), só vale no modo local sem login e sem token
    /// pessoal, onde quem está na máquina já decide pela caixa do loopback de qualquer jeito.
    /// `sim` vale também com login (para quem pode aprovar); `nao` nunca vale.
    fn aprova_pelo_cliente(&self) -> bool {
        let modo = std::env::var("ZYLOS_MCP_APROVAR_NO_CLIENTE").unwrap_or_default();
        let sem_login = std::env::var("ZYLOS_AUTH_SECRET")
            .map(|s| s.trim().is_empty())
            .unwrap_or(true);
        match modo.trim() {
            "nao" | "não" | "0" | "false" => false,
            "sim" | "1" | "true" => self.quem.pode_aprovar(),
            _ => {
                sem_login
                    && self.escopos.is_none()
                    && self.quem.tenant == zylos_agente::TENANT_LOCAL
                    && self.quem.pode_aprovar()
            }
        }
    }

    fn nome_cliente(ctx: &Ctx) -> String {
        ctx.sessao
            .nome_cliente()
            .unwrap_or_else(|| "um cliente MCP".to_string())
    }

    fn id_execucao(ctx: &Ctx) -> String {
        format!("mcp-{}", ctx.sessao.id)
    }

    /// As ferramentas nativas que esta conexão vê.
    fn nativas(&self) -> Vec<zylos_ferramentas::Perfil> {
        if !self.pode_ferramentas() {
            return Vec::new();
        }
        let filtro = self.opcoes.filtro();
        // Com `--bot` e sem `--ferramentas`, só o bot aparece.
        if self.opcoes.bot.is_some() && filtro.is_none() {
            return Vec::new();
        }
        let outro_tenant = self.quem.tenant != zylos_agente::TENANT_LOCAL;
        let Ok(r) = self.st.ferramentas.read() else {
            return Vec::new();
        };
        r.nomes()
            .filter(|n| !zylos_ferramentas::pedido_humano(n) && !zylos_ferramentas::interna(n))
            // As integrações da instalação não são de outro tenant (cada um tem o cofre dele).
            .filter(|n| !(outro_tenant && n.starts_with("integracoes.")))
            .filter(|n| filtro.as_ref().is_none_or(|f| f.iter().any(|p| casa(p, n))))
            .filter_map(|n| r.perfil(n).cloned())
            .collect()
    }

    /// Os bots desta conexão: `expor_bots` do `mcp.toml` mais o `--bot`, se existem.
    fn bots(&self) -> Vec<String> {
        if !self.pode_bots() {
            return Vec::new();
        }
        let expostos = || {
            let arq = zylos_ferramentas::mcp::caminho_do_ambiente(&|k| std::env::var(k).ok());
            zylos_ferramentas::mcp::ArquivoMcp::ler(&arq)
                .map(|a| a.mcp.expor_bots)
                .unwrap_or_else(|e| {
                    tracing::warn!(erro = %e, "mcp.toml com problema; nenhum bot exposto");
                    Vec::new()
                })
        };
        let mut nomes: Vec<String> = match &self.opcoes.bot {
            // `--bot` escolhe um dos expostos; fora da lista, só quem administra a instalação
            // (o dono no modo local). O `?bot=` vem do cliente: não pode abrir bot escondido.
            Some(b) if self.quem.administra_a_instalacao() || expostos().contains(b) => {
                vec![b.clone()]
            }
            Some(_) => Vec::new(),
            None if self.opcoes.hermes() => {
                // O Hermes orquestra qualquer bot (só quem administra a instalação chega aqui).
                zylos_pensar::bots::listar(&self.st.cfg.pasta_bots)
                    .into_iter()
                    .map(|b| b.nome)
                    .collect()
            }
            None => expostos(),
        };
        nomes.retain(|n| {
            zylos_pensar::bots::nome_valido(n) && self.st.cfg.pasta_bots.join(n).is_dir()
        });
        nomes.sort();
        nomes.dedup();
        nomes
    }

    fn ferramenta_de_bot(nome: &str) -> Ferramenta {
        let mut f = Ferramenta::nova(
            format!("{PREFIXO_BOT}{nome}"),
            format!(
                "Pede uma tarefa ao bot {nome} do zylos. Ele trabalha numa execução própria (com rastro e \
                 aprovações no zylos) e devolve a resposta."
            ),
            json!({
                "type": "object",
                "properties": {
                    "tarefa": {"type": "string", "minLength": 1, "description": "O que o bot deve fazer"},
                    "contexto": {"type": "string", "description": "Informação extra para a tarefa"},
                    "arquivos": {
                        "type": "array",
                        "maxItems": 10,
                        "description": "Nomes de arquivos já enviados ao zylos (/api/v1/files) ou {nome, conteudo} com o texto",
                        "items": {"oneOf": [
                            {"type": "string"},
                            {"type": "object", "properties": {
                                "nome": {"type": "string"}, "conteudo": {"type": "string"}
                            }, "required": ["nome", "conteudo"]}
                        ]}
                    }
                },
                "required": ["tarefa"]
            }),
        );
        f.titulo = Some(format!("Bot {nome}"));
        f.esquema_saida = Some(json!({
            "type": "object",
            "properties": {
                "resposta": {"type": ["string", "null"]},
                "execucao_id": {"type": "string"},
                "custo": {"type": ["number", "null"], "description": "Custo em dólares, quando conhecido"},
                "estado": {"type": "string"}
            },
            "required": ["execucao_id", "estado"]
        }));
        f.dicas = Some(Dicas {
            open_world_hint: true,
            ..Default::default()
        });
        f
    }

    fn ferramenta_nativa(p: &zylos_ferramentas::Perfil) -> Ferramenta {
        let pede = p.pede_aprovacao_por_padrao();
        let mut descricao = p.descricao.clone();
        if pede {
            descricao.push_str(" (Pede aprovação humana no zylos antes de rodar.)");
        }
        let mut f = Ferramenta::nova(p.nome.clone(), descricao, p.esquema.clone());
        f.dicas = Some(Dicas {
            read_only_hint: p.efeito.so_le(),
            destructive_hint: p.efeito == Efeito::Irreversivel,
            idempotent_hint: p.efeito == Efeito::Leitura,
            open_world_hint: matches!(p.efeito, Efeito::Rede | Efeito::EscritaExterna),
        });
        f
    }

    /// Chamada direta de uma ferramenta: egress → aprovação → ferramenta → evidência.
    async fn chamar_ferramenta(
        &self,
        ctx: &Ctx,
        nome: &str,
        args: Value,
    ) -> Result<Resultado, ErroMcp> {
        let Some(perfil) = self.nativas().into_iter().find(|p| p.nome == nome) else {
            return Err(ErroMcp::params(format!("ferramenta desconhecida: {nome}")));
        };
        if !perfil.efeito.so_le() && !self.quem.pode_executar() {
            return Ok(Resultado::falha(format!(
                "{nome} muda algo e o seu papel no zylos só lê"
            )));
        }
        let registro = match self.st.ferramentas.read() {
            Ok(r) => r.clone(),
            Err(_) => return Err(ErroMcp::interno("registro de ferramentas indisponível")),
        };
        if let Err(e) = registro.validar(nome, &args) {
            return Ok(Resultado::falha(e.to_string()));
        }
        let execucao_id = Self::id_execucao(ctx);
        let gov = self.governanca().await;
        let chamada = ChamadaFerramenta {
            id: uuid::Uuid::new_v4().to_string(),
            nome: nome.to_string(),
            argumentos: args.clone(),
        };
        let cg = CtxGov {
            execucao_id: &execucao_id,
            bot: BOT_MCP,
        };
        let decisao = gov.antes(&chamada, &perfil, &cg).await;
        if let Veredito::Bloquear { motivo } = &decisao.veredito {
            let partes = vec![Parte::texto(motivo.clone())];
            let feito = Feito {
                passo: 1,
                partes: &partes,
                erro: true,
                decisao: &decisao,
                injecao_suspeita: false,
                aprovacao: None,
            };
            let _ = gov.depois(&chamada, &feito, &cg).await;
            return Ok(Resultado::falha(format!("bloqueado pelo egress: {motivo}")));
        }
        let motivos = match &decisao.veredito {
            Veredito::ExigirAprovacao { motivos } => motivos.clone(),
            _ => Vec::new(),
        };
        let mut aprovado_por: Option<String> = None;
        if perfil.pede_aprovacao_por_padrao() || !motivos.is_empty() {
            match self.esperar_aprovacao(ctx, &perfil, &args, &motivos).await {
                Ok(quem) => aprovado_por = Some(quem),
                Err(motivo) => return Ok(Resultado::falha(motivo)),
            }
        }
        let pasta = self
            .st
            .espacos_do_tenant(&self.quem.tenant)
            .join(format!("mcp-{}", ctx.sessao.id));
        let contexto = Contexto {
            id_execucao: execucao_id.clone(),
            cancelar: ctx.cancelar.clone(),
            pasta_trabalho: Some(pasta),
            bot: Some(self.dono_da_memoria()),
            tenant: Some(self.quem.tenant.clone()),
            ..Default::default()
        };
        let (partes, erro) = match registro.chamar(nome, args, &contexto).await {
            Ok(s) => (s.partes, false),
            Err(ErroFerramenta::Desconhecida(n)) => {
                return Err(ErroMcp::params(format!("ferramenta desconhecida: {n}")))
            }
            Err(e) => (vec![Parte::texto(e.to_string())], true),
        };
        let feito = Feito {
            passo: 1,
            partes: &partes,
            erro,
            decisao: &decisao,
            injecao_suspeita: false,
            aprovacao: aprovado_por.as_deref().map(|q| (1, Some(q))),
        };
        if let Some(Err(e)) = gov.depois(&chamada, &feito, &cg).await {
            tracing::warn!(erro = %e, ferramenta = nome, "evidência da chamada MCP não gravada");
        }
        Ok(Resultado {
            conteudo: partes
                .into_iter()
                .filter_map(|p| match p {
                    Parte::Texto { texto } => Some(Conteudo::Texto(texto)),
                    Parte::Imagem { mime, base64 } => Some(Conteudo::Imagem { mime, base64 }),
                    // Raciocínio do modelo não sai pelo MCP.
                    Parte::Raciocinio { .. } => None,
                })
                .collect(),
            estruturado: None,
            erro,
        })
    }

    /// O egress com o `[egress]` padrão e os segredos do operador e do cofre do tenant.
    async fn governanca(&self) -> GovernancaEgress {
        let cofres = self.st.seguranca.cofres.clone();
        let t = self.quem.tenant.clone();
        let cofre = tokio::task::spawn_blocking(move || cofres.valores(&t))
            .await
            .ok()
            .and_then(Result::ok);
        let segredos = match cofre {
            Some(c) if !c.is_empty() => {
                let mut s = (*self.st.seguranca.segredos).clone();
                for v in c.values() {
                    s.acrescentar(v);
                }
                Arc::new(s)
            }
            _ => self.st.seguranca.segredos.clone(),
        };
        let mut g = GovernancaEgress::novo(&Default::default(), segredos);
        if let Some(l) = &self.st.seguranca.livro {
            g = g.com_livro(l.clone());
        }
        g
    }

    /// Abre o pedido na caixa e espera: decisão na caixa (cockpit, desktop, Telegram, CLI),
    /// resposta pelo elicitation do cliente, cancelamento ou prazo. `Ok(quem aprovou)`.
    async fn esperar_aprovacao(
        &self,
        ctx: &Ctx,
        perfil: &zylos_ferramentas::Perfil,
        args: &Value,
        motivos_egress: &[String],
    ) -> Result<String, String> {
        let Some(ponte) = self.st.seguranca.caixa.clone() else {
            return Err(format!(
                "{} pede aprovação e este zylos está sem caixa de aprovações",
                perfil.nome
            ));
        };
        let cliente = Self::nome_cliente(ctx);
        let categoria = if motivos_egress.is_empty() {
            crate::caixa_aprovacoes::categoria(perfil.efeito)
        } else {
            "send_message"
        };
        let mut texto_args = args.to_string();
        if texto_args.chars().count() > 160 {
            texto_args = format!("{}…", texto_args.chars().take(160).collect::<String>());
        }
        let prazo = prazo_aprovacao();
        let pedido = CreateApprovalRequest {
            bot_id: BOT_MCP.to_string(),
            tool_name: perfil.nome.clone(),
            action_category: categoria.to_string(),
            summary: format!("{cliente} (MCP) quer usar {} {texto_args}", perfil.nome),
            arguments_json: json!({
                "origem": "mcp",
                "sessao": ctx.sessao.id,
                "cliente": cliente,
                "ferramenta": perfil.nome,
                "argumentos": args,
            })
            .to_string(),
            expires_in_seconds: Some(prazo.as_secs()),
            tenant: Some(self.quem.tenant.clone()),
            dono: Some(self.quem.dono.clone()),
            hash_equivalencia: Some(zylos_approval::politica::hash_do_pedido(
                BOT_MCP,
                &perfil.nome,
                categoria,
                &args.to_string(),
            )),
            motivos: motivos_egress
                .iter()
                .map(|m| MotivoAprovacao::Egress { detalhe: m.clone() })
                .collect(),
            canal_origem: Some(zylos_approval::CanalAprovacao::Api),
            ..Default::default()
        };
        let (id, mut rx) = ponte
            .abrir_avulso(pedido)
            .await
            .map_err(|e| format!("não abri o pedido de aprovação: {e}"))?;
        let pelo_cliente = ctx.pode_perguntar() && self.aprova_pelo_cliente();
        ctx.progresso(&format!(
            "aguardando aprovação do pedido {id} no zylos (cockpit, desktop, Telegram ou CLI{})",
            if pelo_cliente {
                ", ou pela pergunta aqui"
            } else {
                ""
            }
        ));
        let mensagem = format!(
            "O zylos pede sua aprovação: {cliente} quer usar {} com {texto_args}.",
            perfil.nome
        );
        let pergunta = ctx.perguntar_aprovacao(&mensagem, prazo);
        tokio::pin!(pergunta);
        let mut perguntando = pelo_cliente;
        let ate = tokio::time::Instant::now() + prazo;
        let mut relogio = tokio::time::interval_at(
            tokio::time::Instant::now() + INTERVALO_PROGRESSO,
            INTERVALO_PROGRESSO,
        );
        let tenant = self.quem.tenant.clone();
        loop {
            tokio::select! {
                d = &mut rx => {
                    return match d {
                        Ok(d) if d.aprovar => Ok(self.quem_decidiu(&ponte, &id).await),
                        Ok(d) => Err(format!(
                            "{} foi recusada no zylos{}",
                            perfil.nome,
                            d.motivo.map(|m| format!(": {m}")).unwrap_or_default()
                        )),
                        Err(_) => Err("o pedido de aprovação sumiu".into()),
                    };
                }
                r = &mut pergunta, if perguntando => {
                    perguntando = false;
                    if let Some(aprovar) = r {
                        let decisao = if aprovar { ApprovalDecision::AllowOnce } else { ApprovalDecision::Refuse };
                        let motivo = Some(format!("respondido em {cliente}"));
                        match ponte
                            .store
                            .do_tenant(&tenant)
                            .decidir_com_regra(&id, decisao, motivo.clone(), Some(&self.quem.dono), None)
                            .await
                        {
                            Ok(_) => ponte.decidido_na_caixa(&id, decisao, motivo),
                            Err(e) => tracing::debug!(erro = %e, pedido = %id, "resposta do elicitation chegou depois da decisão"),
                        }
                    }
                }
                _ = relogio.tick() => {
                    ctx.progresso(&format!("ainda aguardando aprovação do pedido {id}"));
                }
                _ = ctx.cancelar.cancelled() => {
                    ponte.desistir_avulso(&id, &tenant, "cancelado pelo cliente MCP").await;
                    return Err("chamada cancelada antes da aprovação".into());
                }
                _ = tokio::time::sleep_until(ate) => {
                    ponte.desistir_avulso(&id, &tenant, "prazo do MCP venceu").await;
                    return Err(format!(
                        "ninguém aprovou {} em {} s; nada foi feito",
                        perfil.nome,
                        prazo.as_secs()
                    ));
                }
            }
        }
    }

    async fn quem_decidiu(&self, ponte: &crate::caixa_aprovacoes::Ponte, id: &str) -> String {
        ponte
            .store
            .do_tenant(&self.quem.tenant)
            .get(id)
            .await
            .ok()
            .and_then(|p| p.decidido_por)
            .unwrap_or_else(|| "caixa de aprovações".to_string())
    }

    /// `bot.<nome>`: uma execução normal do bot, esperada até o fim.
    async fn chamar_bot(&self, ctx: &Ctx, nome: &str, args: Value) -> Result<Resultado, ErroMcp> {
        if !self.bots().iter().any(|b| b == nome) {
            return Err(ErroMcp::params(format!(
                "ferramenta desconhecida: {PREFIXO_BOT}{nome}"
            )));
        }
        let Some(tarefa) = args["tarefa"].as_str().filter(|t| !t.trim().is_empty()) else {
            return Ok(Resultado::falha("falta `tarefa`"));
        };
        let mut tarefa = tarefa.to_string();
        if let Some(c) = args["contexto"].as_str().filter(|c| !c.trim().is_empty()) {
            tarefa.push_str("\n\nContexto:\n");
            tarefa.push_str(c);
        }
        let anexos = match self.anexos(&args["arquivos"]) {
            Ok(a) => a,
            Err(e) => return Ok(Resultado::falha(e)),
        };
        let inicio = Inicio {
            vaga: crate::cotas::Vaga::Pessoa,
            profundidade_evento: 0,
            tarefa,
            historico: Vec::new(),
            conversa_id: None,
            limites: Default::default(),
            id: None,
            pai: None,
            anexos,
            quem: self.quem.clone(),
            modo: None,
            escolha: Default::default(),
            sistema: None,
            cliente: Default::default(),
            fim: Default::default(),
        };
        let (id, entrada) = match crate::execucoes_api::iniciar(&self.st, nome, inicio).await {
            Ok(x) => x,
            Err(r) => {
                let status = r.status();
                let corpo = axum::body::to_bytes(r.into_body(), 64 * 1024)
                    .await
                    .ok()
                    .and_then(|b| serde_json::from_slice::<Value>(&b).ok());
                let detalhe = corpo
                    .as_ref()
                    .and_then(|v| v["detail"].as_str().or(v["error"].as_str()))
                    .unwrap_or("sem detalhe")
                    .to_string();
                return Ok(Resultado::falha(format!(
                    "o bot {nome} não começou (HTTP {}): {detalhe}",
                    status.as_u16()
                )));
            }
        };
        ctx.progresso(&format!("execução {id} do bot {nome} começou"));
        let cliente = Self::nome_cliente(ctx);
        let mut avisos = entrada.aviso.subscribe();
        let ate = tokio::time::Instant::now() + prazo_bot();
        let mut ultimo: Option<EstadoExecucao> = None;
        // Pendência já perguntada (a mesma pausa não vira duas perguntas).
        let mut perguntada: Option<usize> = None;
        loop {
            let e = match entrada.execucao.lock() {
                Ok(e) => e.clone(),
                Err(_) => return Err(ErroMcp::interno("execução indisponível")),
            };
            if e.estado.terminou() {
                let custo = e.gasto.custo_usd;
                let estado = serde_json::to_value(e.estado)
                    .ok()
                    .and_then(|v| v.as_str().map(str::to_string))
                    .unwrap_or_default();
                let ok = e.estado == EstadoExecucao::Concluida;
                let texto = if ok {
                    e.resposta.clone().unwrap_or_default()
                } else {
                    format!(
                        "a execução {id} terminou como {estado}: {}",
                        e.erro.clone().unwrap_or_else(|| "sem detalhe".into())
                    )
                };
                return Ok(Resultado {
                    conteudo: vec![Conteudo::Texto(texto)],
                    estruturado: Some(json!({
                        "resposta": e.resposta,
                        "execucao_id": id,
                        "custo": custo,
                        "estado": estado,
                    })),
                    erro: !ok,
                });
            }
            if ultimo != Some(e.estado) {
                ultimo = Some(e.estado);
                let msg = match e.estado {
                    EstadoExecucao::AguardandoAprovacao => format!(
                        "a execução {id} espera aprovação no zylos{}",
                        self.st
                            .seguranca
                            .caixa
                            .as_ref()
                            .and_then(|p| p.pedido_de(&id))
                            .map(|p| format!(" (pedido {p})"))
                            .unwrap_or_default()
                    ),
                    EstadoExecucao::AguardandoResposta => {
                        format!("a execução {id} fez uma pergunta")
                    }
                    outro => format!("execução {id}: {outro:?}"),
                };
                ctx.progresso(&msg);
            }
            let pendencia = e.pendentes.len() + e.passos.len();
            let perguntar =
                e.estado.aguardando() && ctx.pode_perguntar() && perguntada != Some(pendencia);
            let falta = ate.saturating_duration_since(tokio::time::Instant::now());
            if perguntar {
                perguntada = Some(pendencia);
                let pergunta = self.perguntar_pela_execucao(ctx, &e, &cliente, falta);
                tokio::select! {
                    d = pergunta => {
                        if let Some(d) = d {
                            if let Err(r) = crate::execucoes_api::decidir(&self.st, &id, d).await {
                                tracing::debug!(status = %r.status(), execucao = %id, "decisão pelo MCP chegou tarde");
                            }
                        }
                    }
                    _ = avisos.changed() => {}
                    _ = ctx.cancelar.cancelled() => {}
                }
            } else {
                tokio::select! {
                    _ = avisos.changed() => {}
                    _ = tokio::time::sleep(Duration::from_millis(500)) => {}
                    _ = ctx.cancelar.cancelled() => {}
                }
            }
            if ctx.cancelar.is_cancelled() {
                let _ = crate::execucoes_api::cancelar(&self.st, &id);
                return Ok(Resultado::falha(format!(
                    "chamada cancelada; a execução {id} foi cancelada"
                )));
            }
            if tokio::time::Instant::now() >= ate {
                return Ok(Resultado {
                    conteudo: vec![Conteudo::Texto(format!(
                        "a execução {id} continua rodando no zylos; acompanhe em /api/v1/execucoes/{id}"
                    ))],
                    estruturado: Some(json!({
                        "resposta": null, "execucao_id": id, "custo": null, "estado": "rodando"
                    })),
                    erro: true,
                });
            }
        }
    }

    /// Pergunta pelo elicitation o que a execução parada precisa: aprovar as chamadas ou
    /// responder a `humano.perguntar`.
    async fn perguntar_pela_execucao(
        &self,
        ctx: &Ctx,
        e: &zylos_agente::Execucao,
        cliente: &str,
        prazo: Duration,
    ) -> Option<Decisao> {
        let quem = Some(self.quem.dono.clone());
        let motivo = Some(format!("respondido em {cliente}"));
        if e.estado == EstadoExecucao::AguardandoResposta {
            let pergunta = e
                .pendentes
                .first()
                .and_then(|c| c.argumentos["pergunta"].as_str())
                .unwrap_or("O bot fez uma pergunta.");
            let r = ctx
                .canal
                .pedir(
                    "elicitation/create",
                    json!({
                        "message": format!("O bot {} pergunta: {pergunta}", e.bot),
                        "requestedSchema": {
                            "type": "object",
                            "properties": {"resposta": {"type": "string", "title": "Resposta"}},
                            "required": ["resposta"]
                        }
                    }),
                    prazo,
                )
                .await
                .ok()?;
            if r["action"] != "accept" {
                return None;
            }
            let resposta = r.pointer("/content/resposta")?.as_str()?.to_string();
            return Some(Decisao {
                aprovar: true,
                motivo,
                quem,
                resposta: Some(resposta),
                valor_usd: None,
            });
        }
        // Aprovar pelo cliente segue a mesma regra das ferramentas diretas.
        if !self.aprova_pelo_cliente() {
            return None;
        }
        let chamadas: Vec<String> = e
            .pendentes
            .iter()
            .map(|c| format!("{} {}", c.nome, c.argumentos))
            .collect();
        let aprovar = ctx
            .perguntar_aprovacao(
                &format!(
                    "O bot {} quer usar: {}. Aprovar?",
                    e.bot,
                    chamadas.join("; ")
                ),
                prazo,
            )
            .await?;
        Some(Decisao {
            aprovar,
            motivo,
            quem,
            resposta: None,
            valor_usd: None,
        })
    }

    /// Os `arquivos` de `bot.<nome>`: nomes do `/files` do tenant ou `{nome, conteudo}`.
    fn anexos(&self, v: &Value) -> Result<Vec<crate::files_api::Guardado>, String> {
        let Some(lista) = v.as_array() else {
            return Ok(Vec::new());
        };
        if lista.len() > 10 {
            return Err("no máximo 10 arquivos".into());
        }
        let arquivos = self.st.arquivos.do_tenant(&self.quem.tenant);
        lista
            .iter()
            .map(|a| match a {
                Value::String(nome) => arquivos
                    .guardado(&crate::files_api::Referencia {
                        folder: None,
                        name: nome.clone(),
                    })
                    .ok_or_else(|| format!("o arquivo {nome:?} não foi enviado ao zylos")),
                Value::Object(o) => {
                    let nome = o.get("nome").and_then(Value::as_str).unwrap_or("");
                    let conteudo = o.get("conteudo").and_then(Value::as_str).unwrap_or("");
                    if conteudo.len() > 2 * 1024 * 1024 {
                        return Err(format!("{nome}: conteúdo maior que 2 MB"));
                    }
                    arquivos.guardar("mcp", nome, conteudo.as_bytes())
                }
                _ => Err("cada arquivo é um nome ou {nome, conteudo}".into()),
            })
            .collect()
    }

    // ---- Perfil Hermes (27.7) ----

    fn ferramentas_hermes(&self) -> Vec<Ferramenta> {
        let mut v = Vec::new();
        let ler = |nome: &str, desc: &str, esquema: Value| {
            let mut f = Ferramenta::nova(nome, desc, esquema);
            f.dicas = Some(Dicas {
                read_only_hint: true,
                idempotent_hint: true,
                ..Default::default()
            });
            f
        };
        if self.pode_ferramentas() {
            v.push(ler(
                "hermes.skills.buscar",
                "Lista as skills do zylos (procedimentos prontos) que combinam com a consulta.",
                json!({"type": "object", "properties": {"consulta": {"type": "string"}}}),
            ));
            v.push(ler(
                "hermes.skills.ler",
                "Lê as instruções completas de uma skill do zylos.",
                json!({"type": "object", "properties": {"nome": {"type": "string"}}, "required": ["nome"]}),
            ));
            v.push(ler(
                "hermes.memoria.consultar",
                "Procura na memória de longo prazo de um bot do zylos.",
                json!({"type": "object", "properties": {
                    "bot": {"type": "string"}, "consulta": {"type": "string"}
                }, "required": ["bot"]}),
            ));
            v.push(Ferramenta::nova(
                "hermes.memoria.lembrar",
                "Guarda um fato na memória de longo prazo de um bot do zylos.",
                json!({"type": "object", "properties": {
                    "bot": {"type": "string"}, "texto": {"type": "string"}
                }, "required": ["bot", "texto"]}),
            ));
            v.push(Ferramenta::nova(
                "hermes.aprovacao.pedir",
                "Pede a uma pessoa, pela caixa de aprovações do zylos, que aprove uma ação do Hermes. Espera a decisão.",
                json!({"type": "object", "properties": {
                    "resumo": {"type": "string", "description": "O que vai ser feito"},
                    "detalhe": {"type": "string"},
                    "risco": {"type": "string", "enum": ["baixo", "medio", "alto"]}
                }, "required": ["resumo"]}),
            ));
        }
        if self.pode_bots() {
            let mut f = Ferramenta::nova(
                "hermes.orquestrar",
                "Entrega uma tarefa a um bot do zylos e espera a resposta (execução normal, com rastro e aprovações).",
                json!({"type": "object", "properties": {
                    "bot": {"type": "string"}, "tarefa": {"type": "string"}, "contexto": {"type": "string"}
                }, "required": ["bot", "tarefa"]}),
            );
            f.esquema_saida = Self::ferramenta_de_bot("x").esquema_saida;
            v.push(f);
        }
        v
    }

    /// Roda uma ferramenta nativa do registro como parte do perfil Hermes (sem aprovação:
    /// só leitura e memória local). Com `evidencia`, passa pelo egress antes (um segredo não
    /// vai parar na memória) e grava no livro depois, como as chamadas diretas.
    async fn nativa_direta(
        &self,
        ctx: &Ctx,
        nome: &str,
        bot: Option<String>,
        args: Value,
        evidencia: bool,
    ) -> Result<Resultado, ErroMcp> {
        let registro = match self.st.ferramentas.read() {
            Ok(r) => r.clone(),
            Err(_) => return Err(ErroMcp::interno("registro de ferramentas indisponível")),
        };
        let Some(perfil) = registro.perfil(nome).cloned() else {
            return Ok(Resultado::falha(format!(
                "{nome} não está ligada neste zylos"
            )));
        };
        let execucao_id = Self::id_execucao(ctx);
        let chamada = ChamadaFerramenta {
            id: uuid::Uuid::new_v4().to_string(),
            nome: nome.to_string(),
            argumentos: args.clone(),
        };
        let cg = CtxGov {
            execucao_id: &execucao_id,
            bot: BOT_MCP,
        };
        let gov = if evidencia {
            Some(self.governanca().await)
        } else {
            None
        };
        let decisao = match &gov {
            Some(g) => Some(g.antes(&chamada, &perfil, &cg).await),
            None => None,
        };
        if let (Some(g), Some(d)) = (&gov, &decisao) {
            if let Veredito::Bloquear { motivo } = &d.veredito {
                let partes = vec![Parte::texto(motivo.clone())];
                let feito = Feito {
                    passo: 1,
                    partes: &partes,
                    erro: true,
                    decisao: d,
                    injecao_suspeita: false,
                    aprovacao: None,
                };
                let _ = g.depois(&chamada, &feito, &cg).await;
                return Ok(Resultado::falha(format!("bloqueado pelo egress: {motivo}")));
            }
        }
        let contexto = Contexto {
            id_execucao: execucao_id.clone(),
            cancelar: ctx.cancelar.clone(),
            pasta_trabalho: None,
            bot,
            tenant: Some(self.quem.tenant.clone()),
            ..Default::default()
        };
        let (partes, erro) = match registro.chamar(nome, args, &contexto).await {
            Ok(s) => (s.partes, false),
            Err(e) => (vec![Parte::texto(e.to_string())], true),
        };
        if let (Some(g), Some(d)) = (&gov, &decisao) {
            let feito = Feito {
                passo: 1,
                partes: &partes,
                erro,
                decisao: d,
                injecao_suspeita: false,
                aprovacao: None,
            };
            if let Some(Err(e)) = g.depois(&chamada, &feito, &cg).await {
                tracing::warn!(erro = %e, ferramenta = nome, "evidência da chamada MCP não gravada");
            }
        }
        Ok(Resultado {
            conteudo: partes
                .into_iter()
                .filter_map(|p| match p {
                    Parte::Texto { texto } => Some(Conteudo::Texto(texto)),
                    Parte::Imagem { mime, base64 } => Some(Conteudo::Imagem { mime, base64 }),
                    // Raciocínio do modelo não sai pelo MCP.
                    Parte::Raciocinio { .. } => None,
                })
                .collect(),
            estruturado: None,
            erro,
        })
    }

    async fn chamar_hermes(
        &self,
        ctx: &Ctx,
        nome: &str,
        args: Value,
    ) -> Result<Resultado, ErroMcp> {
        if !self.ferramentas_hermes().iter().any(|f| f.nome == nome) {
            return Err(ErroMcp::params(format!("ferramenta desconhecida: {nome}")));
        }
        let texto = |k: &str| args[k].as_str().map(str::to_string);
        let bot_valido = |b: &Option<String>| {
            b.as_deref()
                .filter(|b| zylos_pensar::bots::nome_valido(b))
                .map(str::to_string)
        };
        match nome {
            "hermes.skills.buscar" => {
                let mut a = json!({});
                if let Some(c) = texto("consulta") {
                    a["consulta"] = json!(c);
                }
                self.nativa_direta(ctx, "skills.listar", None, a, true)
                    .await
            }
            "hermes.skills.ler" => {
                self.nativa_direta(
                    ctx,
                    "skills.ler",
                    None,
                    json!({"nome": texto("nome")}),
                    true,
                )
                .await
            }
            "hermes.memoria.consultar" => {
                let Some(bot) = bot_valido(&texto("bot")) else {
                    return Ok(Resultado::falha("nome de bot inválido"));
                };
                let consulta = texto("consulta").unwrap_or_default();
                self.nativa_direta(
                    ctx,
                    "memoria.buscar",
                    Some(bot),
                    json!({"consulta": consulta}),
                    true,
                )
                .await
            }
            "hermes.memoria.lembrar" => {
                if !self.quem.pode_executar() {
                    return Ok(Resultado::falha("o seu papel no zylos só lê"));
                }
                let Some(bot) = bot_valido(&texto("bot")) else {
                    return Ok(Resultado::falha("nome de bot inválido"));
                };
                self.nativa_direta(
                    ctx,
                    "memoria.lembrar",
                    Some(bot),
                    json!({"texto": texto("texto")}),
                    true,
                )
                .await
            }
            "hermes.aprovacao.pedir" => {
                let resumo = texto("resumo").unwrap_or_default();
                let risco = texto("risco").unwrap_or_else(|| "medio".into());
                let efeito = match risco.as_str() {
                    "alto" => Efeito::Irreversivel,
                    "baixo" => Efeito::EscritaLocal,
                    _ => Efeito::EscritaExterna,
                };
                let perfil = zylos_ferramentas::Perfil::novo(
                    format!("hermes: {}", resumo.chars().take(80).collect::<String>()),
                    "",
                    json!({}),
                    efeito,
                );
                Ok(
                    match self.esperar_aprovacao(ctx, &perfil, &args, &[]).await {
                        Ok(quem) => Resultado {
                            conteudo: vec![Conteudo::Texto(format!("aprovado por {quem}"))],
                            estruturado: Some(json!({"aprovado": true, "quem": quem})),
                            erro: false,
                        },
                        Err(motivo) => Resultado {
                            conteudo: vec![Conteudo::Texto(motivo.clone())],
                            estruturado: Some(json!({"aprovado": false, "motivo": motivo})),
                            erro: false,
                        },
                    },
                )
            }
            "hermes.orquestrar" => {
                let Some(bot) = bot_valido(&texto("bot")) else {
                    return Ok(Resultado::falha("nome de bot inválido"));
                };
                let mut a = json!({"tarefa": args["tarefa"]});
                if let Some(c) = texto("contexto") {
                    a["contexto"] = json!(c);
                }
                self.chamar_bot(ctx, &bot, a).await
            }
            _ => Err(ErroMcp::params(format!("ferramenta desconhecida: {nome}"))),
        }
    }

    // ---- Recursos (27.5) ----

    async fn ler_documentos(&self, resto: &str) -> Result<Vec<ConteudoRecurso>, ErroMcp> {
        let uri = format!("zylos://documentos/{resto}");
        let indice = self
            .st
            .areas
            .documentos
            .indice(&self.quem.tenant)
            .map_err(ErroMcp::interno)?;
        let (colecao, busca) = match resto.split_once("/buscar/") {
            Some((c, q)) => (decodificar(c), Some(decodificar(q))),
            None => (decodificar(resto), None),
        };
        let existe = indice
            .colecoes()
            .map_err(ErroMcp::interno)?
            .iter()
            .any(|c| c.nome == colecao);
        if !existe {
            return Err(ErroMcp::recurso_inexistente(&uri));
        }
        let v = match busca {
            Some(q) => {
                let achados = indice
                    .buscar(&colecao, &q, 8)
                    .await
                    .map_err(ErroMcp::interno)?;
                json!({"colecao": colecao, "consulta": q, "itens": achados})
            }
            None => {
                let docs = indice.documentos(&colecao).map_err(ErroMcp::interno)?;
                json!({"colecao": colecao, "documentos": docs})
            }
        };
        Ok(vec![ConteudoRecurso {
            uri,
            mime_type: Some("application/json".into()),
            text: serde_json::to_string_pretty(&v).unwrap_or_default(),
        }])
    }

    fn ler_rastro(&self, id: &str) -> Result<Vec<ConteudoRecurso>, ErroMcp> {
        let uri = format!("zylos://execucoes/{id}/rastro");
        let e = crate::execucoes_api::visivel(&self.st, &self.quem, id)
            .and_then(|x| x.execucao.lock().ok().map(|g| g.clone()))
            .ok_or_else(|| ErroMcp::recurso_inexistente(&uri))?;
        let v = json!({
            "execucao_id": e.id,
            "bot": e.bot,
            "estado": e.estado,
            "trace_id": zylos_agente::rastro::trace_id(&e.id),
            "spans": zylos_agente::rastro::spans(&e),
        });
        Ok(vec![ConteudoRecurso {
            uri,
            mime_type: Some("application/json".into()),
            text: serde_json::to_string_pretty(&v).unwrap_or_default(),
        }])
    }

    async fn ler_memoria(&self, ctx: &Ctx, bot: &str) -> Result<Vec<ConteudoRecurso>, ErroMcp> {
        let uri = format!("zylos://bots/{bot}/memoria");
        if !zylos_pensar::bots::nome_valido(bot)
            || !self.st.cfg.pasta_bots.join(bot).is_dir()
            || !self.bots_com_memoria_visivel().iter().any(|b| b == bot)
        {
            return Err(ErroMcp::recurso_inexistente(&uri));
        }
        let mut texto = String::new();
        let md = self.st.cfg.pasta_bots.join(bot).join("MEMORIA.md");
        if let Ok(t) = std::fs::read_to_string(&md) {
            texto.push_str(&t);
            texto.push_str("\n\n");
        }
        let r = self
            .nativa_direta(
                ctx,
                "memoria.buscar",
                Some(bot.to_string()),
                json!({"consulta": "", "limite": 20}),
                false,
            )
            .await?;
        if !r.erro {
            for c in r.conteudo {
                if let Conteudo::Texto(t) = c {
                    texto.push_str(&t);
                }
            }
        }
        if texto.trim().is_empty() {
            texto = "(memória vazia)".into();
        }
        Ok(vec![ConteudoRecurso {
            uri,
            mime_type: Some("text/markdown".into()),
            text: texto,
        }])
    }
}

/// `%XX` → byte (para nomes e consultas nas URIs).
fn decodificar(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(if b[i] == b'+' { b' ' } else { b[i] });
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn codificar(s: &str) -> String {
    s.bytes()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.' | b'~') {
                (c as char).to_string()
            } else {
                format!("%{c:02X}")
            }
        })
        .collect()
}

#[async_trait]
impl Backend for Zylos {
    fn info(&self) -> InfoServidor {
        let instrucoes = if self.opcoes.hermes() {
            "Perfil Hermes do zylos: skills, memória dos bots, aprovação humana pela caixa do zylos e orquestração de bots."
        } else {
            "Ferramentas e bots do zylos. As que mudam algo fora da máquina pedem aprovação humana no zylos \
             (a chamada espera a decisão); cada chamada fica registrada no livro de evidências."
        };
        InfoServidor {
            nome: "zylos".into(),
            titulo: Some(
                if self.opcoes.hermes() {
                    "Zylos (Hermes)"
                } else {
                    "Zylos"
                }
                .into(),
            ),
            versao: env!("CARGO_PKG_VERSION").into(),
            instrucoes: Some(instrucoes.into()),
        }
    }

    fn tem_recursos(&self) -> bool {
        true
    }

    fn tem_prompts(&self) -> bool {
        !self.opcoes.hermes()
    }

    async fn ferramentas(&self, _ctx: &Ctx) -> Result<Vec<Ferramenta>, ErroMcp> {
        // F39.33: a política do operador decide quais ferramentas o cliente MCP vê e com
        // que nome; política com erro não expõe nada (falha fechada).
        let politica = politica().map_err(ErroMcp::interno)?;
        if self.opcoes.hermes() {
            // O perfil Hermes (27.7) também obedece à política (revisão GPTAstra da junção).
            let hermes = self.ferramentas_hermes();
            let candidatas: Vec<(String, String, bool)> = hermes
                .iter()
                .map(|f| (f.nome.clone(), f.descricao.clone(), so_le_hermes(f)))
                .collect();
            return Ok(politica
                .expor(&candidatas)
                .into_iter()
                .filter_map(|e| {
                    let mut f = hermes.iter().find(|f| f.nome == e.nome_real)?.clone();
                    f.nome = e.nome;
                    f.descricao = e.descricao;
                    Some(f)
                })
                .collect());
        }
        let nativas = self.nativas();
        let candidatas: Vec<(String, String, bool)> = nativas
            .iter()
            .map(|p| (p.nome.clone(), p.descricao.clone(), p.efeito.so_le()))
            .collect();
        let mut v: Vec<Ferramenta> = politica
            .expor(&candidatas)
            .into_iter()
            .filter_map(|e| {
                let p = nativas.iter().find(|p| p.nome == e.nome_real)?;
                let mut f = Self::ferramenta_nativa(p);
                f.nome = e.nome;
                if e.descricao != p.descricao {
                    f.descricao = e.descricao;
                }
                Some(f)
            })
            .collect();
        v.extend(self.bots().iter().map(|b| Self::ferramenta_de_bot(b)));
        Ok(v)
    }

    async fn chamar(&self, ctx: &Ctx, nome: &str, args: Value) -> Result<Resultado, ErroMcp> {
        if !self.opcoes.hermes() {
            if let Some(bot) = nome.strip_prefix(PREFIXO_BOT) {
                return self.chamar_bot(ctx, bot, args).await;
            }
        }
        // F39.33: a política troca o nome que o cliente usou pelo real, recusa o que o
        // operador negou ou deixou só leitura, e põe os argumentos fixos por cima.
        let politica = politica().map_err(ErroMcp::interno)?;
        if self.opcoes.hermes() {
            let hermes = self.ferramentas_hermes();
            let so_le = |n: &str| hermes.iter().find(|f| f.nome == n).map(so_le_hermes);
            return match politica.decidir_chamada(nome, args, &so_le) {
                Ok((nome_real, args)) => self.chamar_hermes(ctx, &nome_real, args).await,
                Err(motivo) => recusa_da_politica(nome, motivo),
            };
        }
        let nativas = self.nativas();
        let so_le = |n: &str| {
            nativas
                .iter()
                .find(|p| p.nome == n)
                .map(|p| p.efeito.so_le())
        };
        let (nome_real, args) = match politica.decidir_chamada(nome, args, &so_le) {
            Ok(r) => r,
            Err(motivo) => return recusa_da_politica(nome, motivo),
        };
        self.chamar_ferramenta(ctx, &nome_real, args).await
    }

    async fn recursos(&self, _ctx: &Ctx) -> Result<Vec<Recurso>, ErroMcp> {
        let mut v = Vec::new();
        // Documentos, rastros e memória são do escopo `mcp:ferramentas` (docs/mcp.md §5).
        if !self.pode_ferramentas() {
            return Ok(v);
        }
        if let Ok(i) = self.st.areas.documentos.indice(&self.quem.tenant) {
            for c in i.colecoes().unwrap_or_default() {
                v.push(Recurso {
                    uri: format!("zylos://documentos/{}", codificar(&c.nome)),
                    name: format!("Documentos: {}", c.nome),
                    description: Some(format!(
                        "{} documentos, {} trechos",
                        c.documentos, c.pedacos
                    )),
                    mime_type: Some("application/json".into()),
                });
            }
        }
        let mut execucoes: Vec<zylos_agente::Execucao> = self
            .st
            .execucoes
            .iter()
            .filter_map(|e| e.value().execucao.lock().ok().map(|g| g.clone()))
            .filter(|e| self.quem.pode_ver(&e.tenant))
            .collect();
        execucoes.sort_by_key(|a| std::cmp::Reverse(a.atualizada_em));
        for e in execucoes.into_iter().take(20) {
            let tarefa: String = e.tarefa.chars().take(80).collect();
            v.push(Recurso {
                uri: format!("zylos://execucoes/{}/rastro", e.id),
                name: format!("Rastro: {} ({})", e.bot, e.id),
                description: Some(tarefa),
                mime_type: Some("application/json".into()),
            });
        }
        for b in self.bots_com_memoria_visivel() {
            v.push(Recurso {
                uri: format!("zylos://bots/{b}/memoria"),
                name: format!("Memória do bot {b}"),
                description: None,
                mime_type: Some("text/markdown".into()),
            });
        }
        Ok(v)
    }

    async fn modelos_de_recurso(&self, _ctx: &Ctx) -> Result<Vec<ModeloRecurso>, ErroMcp> {
        Ok(vec![
            ModeloRecurso {
                uri_template: "zylos://documentos/{colecao}/buscar/{consulta}".into(),
                name: "Busca nos documentos".into(),
                description: Some("Busca híbrida (palavras e significado) numa coleção".into()),
                mime_type: Some("application/json".into()),
            },
            ModeloRecurso {
                uri_template: "zylos://execucoes/{id}/rastro".into(),
                name: "Rastro de uma execução".into(),
                description: None,
                mime_type: Some("application/json".into()),
            },
            ModeloRecurso {
                uri_template: "zylos://bots/{bot}/memoria".into(),
                name: "Memória de um bot".into(),
                description: None,
                mime_type: Some("text/markdown".into()),
            },
        ])
    }

    async fn ler_recurso(&self, ctx: &Ctx, uri: &str) -> Result<Vec<ConteudoRecurso>, ErroMcp> {
        let Some(resto) = uri.strip_prefix("zylos://") else {
            return Err(ErroMcp::recurso_inexistente(uri));
        };
        if !self.pode_ferramentas() {
            return Err(ErroMcp::params(
                "este token não tem o escopo mcp:ferramentas (recursos)",
            ));
        }
        if let Some(r) = resto.strip_prefix("documentos/") {
            return self.ler_documentos(r).await;
        }
        if let Some(id) = resto
            .strip_prefix("execucoes/")
            .and_then(|r| r.strip_suffix("/rastro"))
        {
            return self.ler_rastro(id);
        }
        if let Some(bot) = resto
            .strip_prefix("bots/")
            .and_then(|r| r.strip_suffix("/memoria"))
        {
            return self.ler_memoria(ctx, bot).await;
        }
        Err(ErroMcp::recurso_inexistente(uri))
    }

    async fn prompts(&self, _ctx: &Ctx) -> Result<Vec<Prompt>, ErroMcp> {
        if !self.pode_ferramentas() {
            return Ok(Vec::new());
        }
        Ok(zylos_empresa::personas::PERSONAS
            .iter()
            .map(|p| Prompt {
                name: format!("persona.{}", p.id),
                description: Some(format!("{}: {}", p.titulo, p.resumo)),
                arguments: vec![ArgPrompt {
                    name: "tarefa".into(),
                    description: Some("O que pedir nesta persona".into()),
                    required: false,
                }],
            })
            .collect())
    }

    async fn prompt(
        &self,
        _ctx: &Ctx,
        nome: &str,
        args: &Map<String, Value>,
    ) -> Result<PromptObtido, ErroMcp> {
        if !self.pode_ferramentas() {
            return Err(ErroMcp::params(
                "este token não tem o escopo mcp:ferramentas (prompts)",
            ));
        }
        let p = nome
            .strip_prefix("persona.")
            .and_then(zylos_empresa::personas::buscar)
            .ok_or_else(|| ErroMcp::params(format!("prompt desconhecido: {nome}")))?;
        let mut texto = format!("Trabalhe como {} ({}).\n\n{}", p.titulo, p.resumo, p.alma);
        if let Some(t) = args
            .get("tarefa")
            .and_then(Value::as_str)
            .filter(|t| !t.trim().is_empty())
        {
            texto.push_str("\n\nTarefa: ");
            texto.push_str(t);
        }
        Ok(PromptObtido {
            descricao: Some(p.titulo.to_string()),
            mensagens: vec![MensagemPrompt {
                papel: "user".into(),
                texto,
            }],
        })
    }
}

// ---- Transporte HTTP ----

pub fn rotas() -> Router<ExecucoesState> {
    Router::new().route("/mcp", post(post_mcp).delete(delete_mcp).get(get_mcp))
}

fn token_fixo_ok(cab: &HeaderMap) -> bool {
    let Some(esperado) = std::env::var("ZYLOS_MCP_TOKEN")
        .ok()
        .filter(|t| !t.is_empty())
    else {
        return true;
    };
    let veio = cab
        .get("x-zylos-mcp-token")
        .or_else(|| cab.get("authorization"))
        .and_then(|v| v.to_str().ok())
        .map(|v| v.strip_prefix("Bearer ").unwrap_or(v));
    veio.is_some_and(|t| crate::tempo_constante::iguais(t.as_bytes(), esperado.as_bytes()))
}

/// Política do operador para o servidor MCP (`ZYLOS_MCP_POLITICA`, arquivo TOML). Lida a
/// cada pedido para valer na hora em que o arquivo muda. Arquivo com erro recusa tudo
/// (falha fechada) em vez de liberar sem política.
/// Recusa da política para o cliente MCP: nome que não existe (ou o real escondido por uma
/// reescrita) e argumentos fora de objeto são erro de parâmetro (-32602), como sem política;
/// o resto (negada, só leitura, fixo trocado) volta como resultado com `isError`.
fn recusa_da_politica(nome: &str, motivo: String) -> Result<Resultado, ErroMcp> {
    use zylos_ferramentas::politica_mcp::{ARGS_NAO_OBJETO, DESCONHECIDA};
    match motivo.as_str() {
        DESCONHECIDA => Err(ErroMcp::params(format!("ferramenta desconhecida: {nome}"))),
        ARGS_NAO_OBJETO => Err(ErroMcp::params(motivo)),
        _ => Ok(Resultado::falha(motivo)),
    }
}

/// Só lê, para a política: a dica `read_only_hint` que o perfil Hermes anuncia.
fn so_le_hermes(f: &Ferramenta) -> bool {
    f.dicas.as_ref().is_some_and(|d| d.read_only_hint)
}

fn politica() -> Result<zylos_ferramentas::politica_mcp::PoliticaMcp, String> {
    zylos_ferramentas::politica_mcp::PoliticaMcp::do_ambiente()
        .map_err(|e| format!("política MCP (ZYLOS_MCP_POLITICA) com erro, nada liberado: {e}"))
}

fn erro_http(status: StatusCode, codigo: i64, msg: &str) -> Response {
    (
        status,
        Json(nucleo::erro(&Value::Null, &ErroMcp::novo(codigo, msg))),
    )
        .into_response()
}

fn aceita_sse(cab: &HeaderMap) -> bool {
    cab.get(header::ACCEPT)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.contains("text/event-stream"))
}

async fn get_mcp() -> Response {
    // Sem fluxo SSE solto (a especificação deixa responder 405).
    (
        StatusCode::METHOD_NOT_ALLOWED,
        [(header::ALLOW, "POST, DELETE")],
    )
        .into_response()
}

async fn delete_mcp(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    cab: HeaderMap,
) -> Response {
    let Some(id) = cab.get("mcp-session-id").and_then(|v| v.to_str().ok()) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    if st.areas.mcp_sessoes.encerrar(id, &quem.dono) {
        StatusCode::NO_CONTENT.into_response()
    } else {
        StatusCode::NOT_FOUND.into_response()
    }
}

async fn post_mcp(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    via: Option<Extension<ViaTokenPessoal>>,
    Query(opcoes): Query<Opcoes>,
    cab: HeaderMap,
    corpo: Bytes,
) -> Response {
    if !token_fixo_ok(&cab) {
        return (StatusCode::UNAUTHORIZED, "token MCP inválido").into_response();
    }
    if opcoes.hermes() && !quem.administra_a_instalacao() {
        return erro_http(
            StatusCode::FORBIDDEN,
            codigo::PEDIDO_INVALIDO,
            "o perfil Hermes é de quem administra a instalação",
        );
    }
    let escopos = via.map(|Extension(v)| v.escopos);
    if let Some(e) = &escopos {
        if !e
            .iter()
            .any(|x| x == ESCOPO_FERRAMENTAS || x == ESCOPO_BOTS || x == "escrever")
        {
            return erro_http(
                StatusCode::FORBIDDEN,
                codigo::PEDIDO_INVALIDO,
                "este token pessoal não tem escopo mcp:ferramentas nem mcp:bots",
            );
        }
    }
    let msg: Value = match serde_json::from_slice(&corpo) {
        Ok(v) => v,
        Err(e) => {
            return erro_http(
                StatusCode::BAD_REQUEST,
                codigo::PARSE,
                &format!("JSON inválido: {e}"),
            )
        }
    };
    let id_sessao = cab
        .get("mcp-session-id")
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    let backend = Arc::new(Zylos {
        st: st.clone(),
        quem: quem.clone(),
        escopos,
        opcoes,
    });
    match nucleo::tipo(&msg) {
        nucleo::Tipo::Pedido if msg["method"] == "initialize" => {
            let sessao = st.areas.mcp_sessoes.criar(&quem.dono);
            let (tx, _rx) = mpsc::unbounded_channel();
            let r =
                nucleo::tratar(backend.as_ref(), &sessao, msg, tx, CancellationToken::new()).await;
            ([("mcp-session-id", sessao.id.clone())], Json(r)).into_response()
        }
        tipo => {
            // Sessão desconhecida: 404 manda o cliente começar de novo (especificação).
            let sessao = match &id_sessao {
                Some(id) => match st.areas.mcp_sessoes.pegar(id, &quem.dono) {
                    Some(s) => s,
                    None => {
                        return erro_http(
                            StatusCode::NOT_FOUND,
                            codigo::PEDIDO_INVALIDO,
                            "sessão MCP inexistente; faça initialize de novo",
                        )
                    }
                },
                // Clientes simples sem sessão: uma sessão de uma chamada só.
                None => Sessao::nova(format!("avulsa-{}", uuid::Uuid::new_v4())),
            };
            match tipo {
                nucleo::Tipo::Notificacao | nucleo::Tipo::Resposta => {
                    nucleo::receber(&sessao, &msg);
                    StatusCode::ACCEPTED.into_response()
                }
                nucleo::Tipo::Invalida => erro_http(
                    StatusCode::BAD_REQUEST,
                    codigo::PEDIDO_INVALIDO,
                    "mensagem JSON-RPC inválida",
                ),
                nucleo::Tipo::Pedido => {
                    responder_pedido(backend, sessao, msg, aceita_sse(&cab)).await
                }
            }
        }
    }
}

/// Cancela a chamada quando o cliente some (a resposta SSE é largada).
struct CancelarAoSoltar(CancellationToken);

impl Drop for CancelarAoSoltar {
    fn drop(&mut self) {
        self.0.cancel();
    }
}

async fn responder_pedido(b: Arc<Zylos>, sessao: Arc<Sessao>, msg: Value, sse: bool) -> Response {
    let (tx, mut rx) = mpsc::unbounded_channel::<Value>();
    let cancelar = CancellationToken::new();
    let longo = msg["method"] == "tools/call";
    let tarefa = {
        let (b, s, tx, c) = (b.clone(), sessao.clone(), tx.clone(), cancelar.clone());
        tokio::spawn(async move {
            let r = nucleo::tratar(b.as_ref(), &s, msg, tx.clone(), c).await;
            let _ = tx.send(r);
        })
    };
    drop(tx);
    if !(sse && longo) {
        // JSON: só a resposta final (progresso e perguntas não têm por onde ir). Se o cliente
        // desistir da conexão, o axum solta este futuro e a guarda cancela a chamada (uma
        // aprovação dada depois não roda a ferramenta para ninguém).
        let _guarda = CancelarAoSoltar(cancelar);
        let mut ultima = Value::Null;
        while let Some(m) = rx.recv().await {
            if nucleo::tipo(&m) == nucleo::Tipo::Resposta {
                ultima = m;
            }
        }
        let _ = tarefa.await;
        return Json(ultima).into_response();
    }
    let guarda = CancelarAoSoltar(cancelar);
    let fluxo = async_stream::stream! {
        let _guarda = guarda;
        while let Some(m) = rx.recv().await {
            let fim = nucleo::tipo(&m) == nucleo::Tipo::Resposta;
            yield Ok::<_, std::convert::Infallible>(
                axum::response::sse::Event::default().event("message").data(m.to_string()),
            );
            if fim {
                break;
            }
        }
    };
    axum::response::sse::Sse::new(fluxo)
        .keep_alive(axum::response::sse::KeepAlive::default())
        .into_response()
}

// ---- Transporte stdio dentro do processo (`zylos-gateway --mcp-stdio`) ----

/// Atende um cliente MCP por stdin/stdout com o motor deste processo e a identidade local.
pub async fn servir_stdio(st: ExecucoesState, opcoes: Opcoes) -> std::io::Result<()> {
    let b = Arc::new(Zylos {
        st,
        quem: Identidade::local(),
        escopos: None,
        opcoes,
    });
    nucleo::stdio::servir(b, tokio::io::stdin(), tokio::io::stdout()).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn padroes_e_uris() {
        assert!(casa("web.*", "web.buscar"));
        assert!(casa("matematica.calcular", "matematica.calcular"));
        assert!(!casa("web.*", "arquivos.ler"));
        assert_eq!(decodificar("Manual%20do%20Produto"), "Manual do Produto");
        assert_eq!(
            decodificar(&codificar("Manual do Produto/ç")),
            "Manual do Produto/ç"
        );
        assert_eq!(decodificar("a%2"), "a%2");
    }
}
