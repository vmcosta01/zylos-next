//! Catálogo único de operações (F56.8).
//!
//! As ferramentas do registro são as operações do zylos. Este módulo é o único lugar que diz,
//! para cada uma, o nome, o efeito (permissão), o risco e a versão, e o único caminho que as
//! executa: egress → aprovação → ferramenta → evidência. A API HTTP e o servidor MCP usam os
//! dois; o MCP só põe por cima a política do operador (F39.33) e o jeito de pedir aprovação
//! pelo cliente. Uma operação nova no registro aparece nos dois lugares sem código a mais.
//!
//! - `GET  /api/v1/operacoes` → o catálogo que esta pessoa vê
//! - `POST /api/v1/operacoes/:nome` → `{"argumentos": {...}, "versao": "…"}` executa uma;
//!   responde `{operacao, versao, execucao_id, erro, conteudo}` (403 recusada, 404 não existe,
//!   409 versão mudou). A evidência fica no livro com a etiqueta `execucao_id`.
//!
//! **Versão.** `versao` é um resumo (SHA-256, 12 caracteres) do nome, descrição, esquema e
//! efeito da operação. Se um mod, skill ou servidor MCP mudar a ferramenta, a versão muda.
//! Quem chama pode fixar a versão que conferiu: com outra versão no registro, nada roda
//! (HTTP 409). A versão usada vai no id da chamada gravado no livro de evidências
//! (`v<versao>-<uuid>`), então dá para saber depois qual versão rodou.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Extension, Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use zylos_agente::governanca::{CtxGov, Feito, Governanca, GovernancaEgress, Veredito};
use zylos_approval::{CreateApprovalRequest, MotivoAprovacao};
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Perfil};
use zylos_pensar::conversa::{ChamadaFerramenta, Parte};

use crate::execucoes_api::ExecucoesState;
use crate::identidade::Identidade;
use crate::tokens_pessoais::ViaTokenPessoal;

/// Escopo de token pessoal que abre as operações (o mesmo das ferramentas do MCP).
pub const ESCOPO: &str = crate::mcp_servidor_api::ESCOPO_FERRAMENTAS;
/// O "bot" dos pedidos de aprovação e das evidências das chamadas pela API.
pub const BOT_API: &str = "api";

/// Versão da operação: muda quando nome, descrição, esquema ou efeito mudam.
pub fn versao(p: &Perfil) -> String {
    let canonico = json!({
        "nome": p.nome,
        "descricao": p.descricao,
        "esquema": p.esquema,
        "efeito": p.efeito,
    });
    let h = Sha256::digest(canonico.to_string().as_bytes());
    hex::encode(h)[..12].to_string()
}

/// Risco em palavras, pelo efeito.
pub fn risco(e: Efeito) -> &'static str {
    match e {
        Efeito::Leitura | Efeito::Rede => "baixo",
        Efeito::EscritaLocal => "medio",
        Efeito::EscritaExterna => "alto",
        Efeito::Irreversivel => "irreversivel",
    }
}

/// De onde a operação vem, pelo prefixo do nome.
pub fn origem(nome: &str) -> &'static str {
    if nome.starts_with("mcp.") {
        "mcp"
    } else if nome.starts_with("integracoes.") {
        "integracao"
    } else {
        "nativa"
    }
}

/// A entrada do catálogo de uma operação.
pub fn entrada(p: &Perfil) -> Value {
    json!({
        "nome": p.nome,
        "descricao": p.descricao,
        "efeito": p.efeito,
        "risco": risco(p.efeito),
        "pede_aprovacao_por_padrao": p.pede_aprovacao_por_padrao(),
        "origem": origem(&p.nome),
        "versao": versao(p),
        "esquema": p.esquema,
        "tempo_limite_s": p.tempo_limite.as_secs_f64(),
    })
}

/// `escopos`: os do token pessoal; `None` = login ou modo local (vale o papel).
pub fn tem_escopo(escopos: Option<&[String]>) -> bool {
    escopos.is_none_or(|l| l.iter().any(|x| x == ESCOPO || x == "escrever"))
}

/// `prefixo.*` casa o prefixo; o resto é nome exato.
pub fn casa(padrao: &str, nome: &str) -> bool {
    match padrao.strip_suffix('*') {
        Some(p) => nome.starts_with(p),
        None => padrao == nome,
    }
}

/// As operações que esta pessoa vê. `filtro`: só estas (`prefixo.*` vale).
pub fn visiveis(
    st: &ExecucoesState,
    quem: &Identidade,
    escopos: Option<&[String]>,
    filtro: Option<&[String]>,
) -> Vec<Perfil> {
    if !tem_escopo(escopos) {
        return Vec::new();
    }
    let outro_tenant = quem.tenant != zylos_agente::TENANT_LOCAL;
    let Ok(r) = st.ferramentas.read() else {
        return Vec::new();
    };
    r.nomes()
        .filter(|n| !zylos_ferramentas::pedido_humano(n) && !zylos_ferramentas::interna(n))
        // As integrações da instalação não são de outro tenant (cada um tem o cofre dele).
        .filter(|n| !(outro_tenant && n.starts_with("integracoes.")))
        .filter(|n| filtro.is_none_or(|f| f.iter().any(|p| casa(p, n))))
        .filter_map(|n| r.perfil(n).cloned())
        .collect()
}

/// Quem decide a aprovação de uma chamada. `Ok(quem aprovou)`; `Err(motivo da recusa)`.
#[async_trait]
pub trait Aprovador: Send + Sync {
    async fn aprovar(
        &self,
        perfil: &Perfil,
        args: &Value,
        motivos_egress: &[String],
    ) -> Result<String, String>;
}

/// Onde a chamada roda.
pub struct Ambiente<'a> {
    pub execucao_id: String,
    /// O "bot" das evidências e da aprovação (`mcp`, `api`).
    pub bot: &'a str,
    /// Dono da memória das chamadas a `memoria.*`.
    pub dono_memoria: String,
    pub pasta: PathBuf,
    pub cancelar: zylos_mcp_servidor::CancellationToken,
    /// As regras do bot, quando a chamada é em nome dele. Sem elas vale o registro da
    /// instalação, e só o efeito da ferramenta decide a aprovação.
    pub regras: Option<Regras<'a>>,
}

/// O que um bot pode usar e o que ele precisa perguntar.
#[derive(Clone, Copy)]
pub struct Regras<'a> {
    pub ferramentas: &'a zylos_ferramentas::Registro,
    pub aprovacao: &'a zylos_pensar::bots::SecaoAprovacao,
    pub egress: &'a zylos_pensar::bots::SecaoEgress,
}

/// Como a chamada terminou.
#[derive(Debug)]
pub enum Fim {
    /// A ferramenta rodou (`erro` = ela mesma falhou).
    Feita {
        partes: Vec<Parte>,
        /// O estruturado da ferramenta, que não aparece no texto.
        dados: Option<Value>,
        erro: bool,
        versao: String,
    },
    /// Nada rodou: papel, argumentos, egress ou aprovação recusaram.
    Recusada(String),
    /// A versão fixada não é a do registro.
    VersaoMudou { pedida: String, atual: String },
    /// Não existe (ou esta pessoa não vê).
    Desconhecida,
}

/// O egress com o `[egress]` padrão e os segredos do operador e do cofre do tenant.
pub async fn governanca(st: &ExecucoesState, quem: &Identidade) -> GovernancaEgress {
    governanca_com(st, quem, &Default::default()).await
}

async fn governanca_com(
    st: &ExecucoesState,
    quem: &Identidade,
    egress: &zylos_pensar::bots::SecaoEgress,
) -> GovernancaEgress {
    let cofres = st.seguranca.cofres.clone();
    let t = quem.tenant.clone();
    let cofre = tokio::task::spawn_blocking(move || cofres.valores(&t))
        .await
        .ok()
        .and_then(Result::ok);
    let segredos = match cofre {
        Some(c) if !c.is_empty() => {
            let mut s = (*st.seguranca.segredos).clone();
            for v in c.values() {
                s.acrescentar(v);
            }
            Arc::new(s)
        }
        _ => st.seguranca.segredos.clone(),
    };
    let mut g = GovernancaEgress::novo(egress, segredos);
    if let Some(l) = &st.seguranca.livro {
        g = g.com_livro(l.clone());
    }
    g
}

/// Executa uma operação: papel → argumentos → versão → egress → aprovação → ferramenta →
/// evidência. `perfis`: as operações que quem chama vê (de [`visiveis`]).
#[allow(
    clippy::too_many_arguments,
    reason = "chamar recebe papel, argumentos, versão, saída e aprovação"
)]
pub async fn chamar(
    st: &ExecucoesState,
    quem: &Identidade,
    perfis: &[Perfil],
    nome: &str,
    args: Value,
    versao_fixada: Option<&str>,
    amb: Ambiente<'_>,
    aprovador: &dyn Aprovador,
) -> Fim {
    let Some(perfil) = perfis.iter().find(|p| p.nome == nome) else {
        return Fim::Desconhecida;
    };
    let atual = versao(perfil);
    if let Some(v) = versao_fixada.map(str::trim).filter(|v| !v.is_empty()) {
        if v != atual {
            return Fim::VersaoMudou {
                pedida: v.to_string(),
                atual,
            };
        }
    }
    if !perfil.efeito.so_le() && !quem.pode_executar() {
        return Fim::Recusada(format!("{nome} muda algo e o seu papel no zylos só lê"));
    }
    let registro = match (&amb.regras, st.ferramentas.read()) {
        (Some(r), _) => r.ferramentas.clone(),
        (None, Ok(r)) => r.clone(),
        (None, Err(_)) => return Fim::Recusada("registro de ferramentas indisponível".into()),
    };
    // O perfil pode ter mudado entre a listagem e agora: vale o do registro.
    match registro.perfil(nome) {
        Some(p) if versao(p) == atual => {}
        Some(p) => {
            return Fim::VersaoMudou {
                pedida: atual,
                atual: versao(p),
            }
        }
        None => return Fim::Desconhecida,
    }
    if let Err(e) = registro.validar(nome, &args) {
        return Fim::Recusada(e.to_string());
    }
    let gov = match &amb.regras {
        Some(r) => governanca_com(st, quem, r.egress).await,
        None => governanca(st, quem).await,
    };
    let chamada = ChamadaFerramenta {
        id: format!("v{atual}-{}", uuid::Uuid::new_v4()),
        nome: nome.to_string(),
        argumentos: args.clone(),
    };
    let cg = CtxGov {
        execucao_id: &amb.execucao_id,
        bot: amb.bot,
        custo_execucao_usd: None,
    };
    let decisao = gov.antes(&chamada, perfil, &cg).await;
    if let Veredito::Bloquear { motivo } = &decisao.veredito {
        let partes = vec![Parte::texto(motivo.clone())];
        let feito = Feito {
            passo: 1,
            partes: &partes,
            erro: true,
            decisao: &decisao,
            injecao_suspeita: false,
            aprovacao: None,
            detalhe: None,
        };
        let _ = gov.depois(&chamada, &feito, &cg).await;
        return Fim::Recusada(format!("bloqueado pelo egress: {motivo}"));
    }
    let mut motivos = match &decisao.veredito {
        Veredito::ExigirAprovacao { motivos } => motivos.clone(),
        _ => Vec::new(),
    };
    let dispensa = match &amb.regras {
        Some(r) => zylos_agente::dispensa_aprovacao_pelo_alvo(nome, r.aprovacao),
        None => false,
    };
    if !dispensa {
        if let Some(m) = registro
            .aprovacao_pelo_alvo(nome, &amb.execucao_id, &args, &amb.cancelar)
            .await
        {
            motivos.push(m);
        }
    }
    let mut aprovado_por: Option<String> = None;
    let pergunta = match &amb.regras {
        Some(r) => match zylos_agente::escolha_da_chamada(
            perfil,
            &args,
            r.aprovacao,
            r.ferramentas,
            !motivos.is_empty(),
            Some(&amb.pasta),
        ) {
            zylos_agente::modos::Escolha::Rodar => false,
            zylos_agente::modos::Escolha::Perguntar => true,
            zylos_agente::modos::Escolha::Negar(motivo) => return Fim::Recusada(motivo),
        },
        None => perfil.pede_aprovacao_por_padrao() || !motivos.is_empty(),
    };
    if pergunta {
        match aprovador.aprovar(perfil, &args, &motivos).await {
            Ok(q) => aprovado_por = Some(q),
            Err(motivo) => return Fim::Recusada(motivo),
        }
    }
    // Só a ponte recebe os segredos aqui: o banco do programa pode pedir senha, e ela lê só o
    // segredo que a pessoa indicou. As outras ferramentas não têm um `[http]` de bot que diga
    // para onde cada segredo pode ir.
    let segredos = if perfil.grupo() == "ponte" {
        match segredos_da_ponte(st, &quem.tenant).await {
            Ok(s) => s,
            Err(e) => return Fim::Recusada(e),
        }
    } else {
        Default::default()
    };
    let contexto = Contexto {
        id_execucao: amb.execucao_id.clone(),
        cancelar: amb.cancelar.clone(),
        pasta_trabalho: Some(amb.pasta),
        bot: Some(amb.dono_memoria),
        tenant: Some(quem.tenant.clone()),
        dono: Some(quem.dono.clone()),
        segredos,
        sem_confirmar_alvo: match &amb.regras {
            Some(r) => r
                .aprovacao
                .nunca
                .iter()
                .map(|p| p.trim().to_string())
                .filter(|p| !p.is_empty() && p != "*")
                .collect(),
            None => Vec::new(),
        },
        ..Default::default()
    };
    let (partes, dados, erro) = match registro.chamar(nome, args, &contexto).await {
        Ok(s) => (s.partes, s.dados, false),
        Err(ErroFerramenta::Desconhecida(_)) => return Fim::Desconhecida,
        Err(e) => (vec![Parte::texto(e.to_string())], None, true),
    };
    let feito = Feito {
        passo: 1,
        partes: &partes,
        erro,
        decisao: &decisao,
        injecao_suspeita: false,
        aprovacao: aprovado_por.as_deref().map(|q| (1, Some(q))),
        detalhe: None,
    };
    if let Some(Err(e)) = gov.depois(&chamada, &feito, &cg).await {
        tracing::warn!(erro = %e, operacao = nome, "evidência da operação não gravada");
    }
    Fim::Feita {
        partes,
        dados,
        erro,
        versao: atual,
    }
}

async fn segredos_da_ponte(
    st: &ExecucoesState,
    tenant: &str,
) -> Result<zylos_ferramentas::http::Segredos, String> {
    let (cofres, t) = (st.seguranca.cofres.clone(), tenant.to_string());
    let cofre = tokio::task::spawn_blocking(move || cofres.valores(&t))
        .await
        .map_err(|e| format!("cofre: {e}"))??;
    Ok(crate::execucoes_api::segredos_da_execucao(tenant, &cofre))
}

/// O pedido de aprovação de uma operação na caixa única.
#[allow(
    clippy::too_many_arguments,
    reason = "o pedido de aprovação leva todos os dados da operação"
)]
pub fn pedido_de_aprovacao(
    quem: &Identidade,
    bot: &str,
    perfil: &Perfil,
    args: &Value,
    motivos_egress: &[String],
    resumo: String,
    origem: Value,
    prazo: Duration,
) -> CreateApprovalRequest {
    let categoria = if motivos_egress.is_empty() {
        crate::caixa_aprovacoes::categoria(perfil.efeito)
    } else {
        "send_message"
    };
    let mut arguments = origem;
    arguments["ferramenta"] = json!(perfil.nome);
    arguments["argumentos"] = args.clone();
    let (summary, arguments_json) =
        crate::caixa_aprovacoes::a_mostra(&resumo, &arguments.to_string());
    CreateApprovalRequest {
        bot_id: bot.to_string(),
        tool_name: perfil.nome.clone(),
        action_category: categoria.to_string(),
        summary,
        arguments_json,
        expires_in_seconds: Some(prazo.as_secs()),
        tenant: Some(quem.tenant.clone()),
        dono: Some(quem.dono.clone()),
        hash_equivalencia: Some(zylos_approval::politica::hash_do_pedido(
            bot,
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
    }
}

/// Argumentos curtos para o resumo do pedido (160 caracteres).
pub fn resumo_args(args: &Value) -> String {
    let t = args.to_string();
    if t.chars().count() > 160 {
        format!("{}…", t.chars().take(160).collect::<String>())
    } else {
        t
    }
}

/// Quem decidiu o pedido (para a evidência).
pub async fn quem_decidiu(
    ponte: &crate::caixa_aprovacoes::Ponte,
    tenant: &str,
    id: &str,
) -> String {
    ponte
        .store
        .do_tenant(tenant)
        .get(id)
        .await
        .ok()
        .and_then(|p| p.decidido_por)
        .unwrap_or_else(|| "caixa de aprovações".to_string())
}

/// `ZYLOS_OPERACOES_PRAZO_APROVACAO` (segundos, padrão 600).
pub fn prazo_aprovacao() -> Duration {
    Duration::from_secs(
        std::env::var("ZYLOS_OPERACOES_PRAZO_APROVACAO")
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .filter(|s| *s > 0)
            .unwrap_or(600),
    )
}

/// Aprovação pela caixa única (cockpit, desktop, Telegram, CLI), esperando até o prazo.
pub(crate) struct PelaCaixa<'a> {
    pub st: &'a ExecucoesState,
    pub quem: &'a Identidade,
    /// O "bot" do pedido (`api`, ou o bot em nome de quem a chamada é feita).
    pub bot: &'a str,
    /// De onde veio, para a pessoa ler no pedido (`API`, `tela do bot vendas`).
    pub origem: String,
}

#[async_trait]
impl Aprovador for PelaCaixa<'_> {
    async fn aprovar(
        &self,
        perfil: &Perfil,
        args: &Value,
        motivos_egress: &[String],
    ) -> Result<String, String> {
        let Some(ponte) = self.st.seguranca.caixa.clone() else {
            return Err(format!(
                "{} pede aprovação e este zylos está sem caixa de aprovações",
                perfil.nome
            ));
        };
        let prazo = prazo_aprovacao();
        let pedido = pedido_de_aprovacao(
            self.quem,
            self.bot,
            perfil,
            args,
            motivos_egress,
            format!(
                "{} ({}) quer usar {} {}",
                self.quem.dono,
                self.origem,
                perfil.nome,
                resumo_args(args)
            ),
            json!({ "origem": self.origem.to_lowercase() }),
            prazo,
        );
        let (id, rx) = ponte
            .abrir_avulso(pedido)
            .await
            .map_err(|e| format!("não abri o pedido de aprovação: {e}"))?;
        match tokio::time::timeout(prazo, rx).await {
            Ok(Ok(d)) if d.aprovar => Ok(quem_decidiu(&ponte, &self.quem.tenant, &id).await),
            Ok(Ok(d)) => Err(format!(
                "{} foi recusada no zylos{}",
                perfil.nome,
                d.motivo.map(|m| format!(": {m}")).unwrap_or_default()
            )),
            Ok(Err(_)) => Err("o pedido de aprovação sumiu".into()),
            Err(_) => {
                ponte
                    .desistir_avulso(&id, &self.quem.tenant, "prazo da API venceu")
                    .await;
                Err(format!(
                    "ninguém aprovou {} em {} s; nada foi feito",
                    perfil.nome,
                    prazo.as_secs()
                ))
            }
        }
    }
}

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/operacoes", get(get_operacoes))
        .route("/operacoes/:nome", post(post_operacao))
}

pub(crate) fn problema(status: StatusCode, detalhe: impl Into<String>) -> Response {
    (status, Json(json!({ "detail": detalhe.into() }))).into_response()
}

async fn get_operacoes(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    via: Option<Extension<ViaTokenPessoal>>,
) -> Json<Value> {
    let escopos = via.map(|Extension(v)| v.escopos);
    let lista: Vec<Value> = visiveis(&st, &quem, escopos.as_deref(), None)
        .iter()
        .map(entrada)
        .collect();
    Json(json!({ "operacoes": lista }))
}

#[derive(Deserialize)]
struct PedidoOperacao {
    #[serde(default = "objeto_vazio")]
    argumentos: Value,
    #[serde(default)]
    versao: Option<String>,
}

fn objeto_vazio() -> Value {
    json!({})
}

async fn post_operacao(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    via: Option<Extension<ViaTokenPessoal>>,
    Path(nome): Path<String>,
    Json(p): Json<PedidoOperacao>,
) -> Response {
    let escopos = via.map(|Extension(v)| v.escopos);
    let perfis = visiveis(&st, &quem, escopos.as_deref(), None);
    let execucao_id = format!("api-{}", uuid::Uuid::new_v4());
    let dono_memoria = if quem.tenant == zylos_agente::TENANT_LOCAL {
        BOT_API.to_string()
    } else {
        format!("{BOT_API}@{}", quem.tenant)
    };
    let amb = Ambiente {
        pasta: st.espacos_do_tenant(&quem.tenant).join(&execucao_id),
        execucao_id: execucao_id.clone(),
        bot: BOT_API,
        dono_memoria,
        cancelar: Default::default(),
        regras: None,
    };
    let aprovador = PelaCaixa {
        st: &st,
        quem: &quem,
        bot: BOT_API,
        origem: "API".into(),
    };
    let fim = chamar(
        &st,
        &quem,
        &perfis,
        &nome,
        p.argumentos,
        p.versao.as_deref(),
        amb,
        &aprovador,
    )
    .await;
    match fim {
        Fim::Feita {
            partes,
            erro,
            versao,
            ..
        } => {
            let conteudo: Vec<Value> = partes
                .into_iter()
                .filter_map(|p| match p {
                    Parte::Texto { texto } => {
                        // Fica na máquina: a pessoa vê o dado, não a etiqueta (F73.6).
                        let texto = zylos_egress::pessoal::revelar(&texto);
                        Some(json!({"tipo": "texto", "texto": texto}))
                    }
                    Parte::Imagem { mime, base64 } => {
                        Some(json!({"tipo": "imagem", "mime": mime, "base64": base64}))
                    }
                    // Raciocínio de modelo não sai pela API.
                    Parte::Raciocinio { .. } | Parte::Bloco { .. } => None,
                })
                .collect();
            Json(json!({
                "operacao": nome,
                "versao": versao,
                "execucao_id": execucao_id,
                "erro": erro,
                "conteudo": conteudo,
            }))
            .into_response()
        }
        Fim::Recusada(m) => problema(StatusCode::FORBIDDEN, m),
        Fim::VersaoMudou { pedida, atual } => problema(
            StatusCode::CONFLICT,
            format!("{nome} mudou: você fixou a versão {pedida} e a atual é {atual}; confira e chame de novo"),
        ),
        Fim::Desconhecida => problema(
            StatusCode::NOT_FOUND,
            format!("operação desconhecida: {nome}"),
        ),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn versao_muda_com_o_esquema_e_nao_com_o_tempo() {
        let mut p = Perfil::novo("x.y", "faz", json!({"type":"object"}), Efeito::Leitura);
        let v1 = versao(&p);
        assert_eq!(v1.len(), 12);
        p.tempo_limite = Duration::from_secs(99);
        assert_eq!(versao(&p), v1);
        p.esquema = json!({"type":"object","properties":{"a":{"type":"string"}}});
        assert_ne!(versao(&p), v1);
    }

    #[test]
    fn risco_pelo_efeito() {
        assert_eq!(risco(Efeito::Leitura), "baixo");
        assert_eq!(risco(Efeito::Irreversivel), "irreversivel");
    }
}
