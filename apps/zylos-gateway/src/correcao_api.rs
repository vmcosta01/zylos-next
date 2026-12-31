//! F33 trilha C, 33.15 lote 2: o ciclo de correção pelos documentos ligado às peças reais.
//!
//! - **Executor e ensaio**: o `.runbook.yaml` do documento passo a passo, cada comando no
//!   `codigo.executar` (sandbox sem rede, F17) e antes no classificador de risco (34.1). Passo
//!   que pede pessoa ou comando arriscado para a execução sem virar falha.
//! - **Juiz e redator**: o modelo do bot (`ZYLOS_CORRECAO_BOT`, senão `ZYLOS_EVOLUCAO_BOT`; o
//!   juiz pode ser outro com `ZYLOS_CORRECAO_JUIZ_BOT`), dentro do teto diário da evolução
//!   (US$ 0,30, decisão de 02/12). Sem a evolução ligada o ciclo não chama modelo.
//! - **Nível 2**: correção de contrato, plano ou manifesto vira um pedido na caixa única
//!   (`documentos.corrigir`) que só dono ou admin decide; aprovar grava os arquivos se eles
//!   não mudaram desde a proposta e o portão ainda passa.
//!
//! Rota (`/api/v1`, só quem administra a instalação: muda arquivos do repositório):
//! - `POST /manifesto/corrigir` `{incidente | incidente_id, documento?, simular?, bot?}`.
//!
//! `ZYLOS_CORRECAO=auto` roda o ciclo sozinho para cada incidente novo do tenant local.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{extract::State, Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use zylos_documentos::correcao::{gravar_juntos, Ciclo, PassoExecutado, Situacao};
use zylos_documentos::metodo::{self, Decisao, Fase, Registro, RegistroEmMemoria};
use zylos_documentos::pecas::{
    Comando, EnsaioRunbook, ExecutorRunbook, JuizModelo, Modelo, RedatorModelo,
};
use zylos_documentos::portao::{self, Correcao};
use zylos_documentos::{Incidente, Indice};
use zylos_evidence_ledger::AppendRequest;

use crate::execucoes_api::ExecucoesState;
use crate::identidade::IdentidadeAdmin;

/// Nome de ferramenta dos pedidos de correção na caixa única.
pub const FERRAMENTA_CORRECAO: &str = "documentos.corrigir";
/// Saída máxima pedida ao modelo (para a reserva no teto diário).
const SAIDA_MAXIMA: u64 = 6000;
/// Custo reservado quando o modelo não tem preço na tabela.
const CUSTO_SEM_PRECO_USD: f64 = 0.05;

/// Roda comandos no `codigo.executar`, numa pasta de trabalho só do ciclo.
struct ComandoSandbox {
    st: ExecucoesState,
    pasta: PathBuf,
}

fn texto_da_saida(s: &zylos_ferramentas::Saida) -> String {
    s.partes
        .iter()
        .filter_map(|p| match p {
            zylos_pensar::conversa::Parte::Texto { texto } => Some(texto.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

impl Comando for ComandoSandbox {
    async fn rodar(&self, id: &str, comando: &str, tempo_s: u64) -> PassoExecutado {
        let base = PassoExecutado {
            id: id.into(),
            comando: comando.into(),
            ..Default::default()
        };
        let reg = match self.st.ferramentas.read() {
            Ok(r) => r.filtrar(|n| n == "codigo.executar"),
            Err(_) => {
                return PassoExecutado {
                    saida: "registro de ferramentas travado".into(),
                    ..base
                }
            }
        };
        let ctx = zylos_ferramentas::Contexto {
            id_execucao: format!("correcao-{id}"),
            cancelar: tokio_util::sync::CancellationToken::new(),
            pasta_trabalho: Some(self.pasta.clone()),
            bot: None,
            tenant: None,
            ..Default::default()
        };
        match reg
            .chamar(
                "codigo.executar",
                json!({"linguagem": "bash", "codigo": comando, "tempo_limite_s": tempo_s}),
                &ctx,
            )
            .await
        {
            Ok(s) => {
                let codigo = s
                    .dados
                    .as_ref()
                    .and_then(|d| d["codigo_saida"].as_i64())
                    .map(|c| c as i32);
                PassoExecutado {
                    saida: texto_da_saida(&s),
                    codigo,
                    ok: codigo == Some(0),
                    ..base
                }
            }
            // Sem sandbox ou comando negado: não rodou, então não prova nada (código `None`).
            Err(e) => PassoExecutado {
                saida: format!("não rodou no sandbox: {e}"),
                ..base
            },
        }
    }
}

/// O modelo de um bot, pago do teto diário da evolução.
struct ModeloGateway {
    cerebro: Arc<dyn zylos_agente::Cerebro>,
    precos: Arc<crate::precos::Precos>,
    evo: Arc<crate::evolucao_api::EvolucaoGateway>,
}

impl Modelo for ModeloGateway {
    async fn completar(&self, sistema: &str, texto: &str) -> Result<String, String> {
        let provedor = self.cerebro.provedor().to_string();
        let modelo = self.cerebro.modelo().to_string();
        let entrada = ((sistema.len() + texto.len()) / 3) as u64;
        let estimativa = self
            .precos
            .custo_usd(&provedor, &modelo, entrada, SAIDA_MAXIMA)
            .unwrap_or(CUSTO_SEM_PRECO_USD);
        let hoje = zylos_evolucao::orcamento::hoje_local();
        let orc = self.evo.evolucao().orcamento();
        let reserva = orc
            .reservar(estimativa, hoje)
            .map_err(|e| format!("teto diário da evolução: {e}"))?;
        let r = self
            .cerebro
            .pensar(
                sistema,
                &[zylos_pensar::conversa::Mensagem::usuario(texto)],
                &[],
            )
            .await;
        match r {
            Ok(r) => {
                let custo = r
                    .uso
                    .as_ref()
                    .and_then(|u| {
                        self.precos
                            .custo_usd(&provedor, &modelo, u.entrada, u.saida)
                    })
                    .unwrap_or(reserva.valor_usd);
                let _ = orc.confirmar(reserva, custo, hoje);
                Ok(r.texto())
            }
            Err(e) => {
                let _ = orc.cancelar(reserva, hoje);
                Err(format!("{e:?}"))
            }
        }
    }
}

/// As decisões do ciclo no livro do gateway (ou em memória, sem livro).
struct RegistroGateway(Option<Arc<crate::livro::LivroGateway>>, RegistroEmMemoria);

impl Registro for RegistroGateway {
    async fn registrar(&self, d: &Decisao) -> Result<String, String> {
        let Some(l) = &self.0 else {
            return self.1.registrar(d).await;
        };
        let e = l
            .anexar(AppendRequest {
                evidence_type: metodo::EVIDENCIA_DECISAO.into(),
                actor: "zylos-documentos".into(),
                description: format!("{}: {}", d.fase.nome(), d.decisao),
                payload: serde_json::to_value(d).map_err(|e| e.to_string())?,
                tags: vec![
                    "f33".into(),
                    "correcao".into(),
                    format!("ciclo:{}", d.ciclo),
                    format!("fase:{}", d.fase.nome()),
                ],
            })
            .await?;
        Ok(e.id)
    }
}

/// O pedido da rota.
#[derive(Debug, Default, Deserialize)]
pub struct PedidoCorrigir {
    #[serde(default)]
    pub incidente: Option<Value>,
    #[serde(default)]
    pub incidente_id: Option<String>,
    #[serde(default)]
    pub documento: Option<String>,
    #[serde(default)]
    pub simular: bool,
    #[serde(default)]
    pub bot: Option<String>,
}

fn variavel(nome: &str) -> Option<String> {
    std::env::var(nome).ok().filter(|v| !v.trim().is_empty())
}

/// Roda o ciclo para um incidente do tenant. Devolve o relatório e, no nível 2, o pedido.
pub async fn rodar(
    st: &ExecucoesState,
    tenant: &str,
    dono: &str,
    p: PedidoCorrigir,
) -> Result<Value, (StatusCode, String)> {
    let raiz = crate::manifesto_api::raiz().ok_or((
        StatusCode::NOT_FOUND,
        "pasta dos documentos não encontrada: defina ZYLOS_MANIFESTO_DIR".to_string(),
    ))?;
    let inc_json = match (&p.incidente, &p.incidente_id) {
        (Some(v), _) => v.clone(),
        (None, Some(id)) => st.areas.soar.ler(tenant, id).ok_or((
            StatusCode::NOT_FOUND,
            format!("incidente {id} não existe neste tenant"),
        ))?,
        (None, None) => {
            return Err((
                StatusCode::BAD_REQUEST,
                "mande incidente ou incidente_id".into(),
            ))
        }
    };
    let inc = Incidente::do_json(&inc_json);
    let evo = st.memoria.evolucao.clone().ok_or((
        StatusCode::CONFLICT,
        "a evolução está desligada: o ciclo usa o teto diário dela para o modelo".to_string(),
    ))?;
    let bot = p
        .bot
        .clone()
        .or_else(|| variavel("ZYLOS_CORRECAO_BOT"))
        .or_else(|| variavel("ZYLOS_EVOLUCAO_BOT"))
        .ok_or((
            StatusCode::BAD_REQUEST,
            "sem bot para o redator: mande bot ou defina ZYLOS_CORRECAO_BOT".to_string(),
        ))?;
    let bot_juiz = variavel("ZYLOS_CORRECAO_JUIZ_BOT").unwrap_or_else(|| bot.clone());
    let cerebro = |b: String| async move {
        crate::execucoes_api::cerebro_do_bot(st, tenant, &b)
            .await
            .map_err(|e| (StatusCode::BAD_REQUEST, format!("bot {b}: {e}")))
    };
    let redator = ModeloGateway {
        cerebro: cerebro(bot).await?,
        precos: st.precos.clone(),
        evo: evo.clone(),
    };
    let juiz = ModeloGateway {
        cerebro: cerebro(bot_juiz).await?,
        precos: st.precos.clone(),
        evo,
    };
    let trabalho =
        tempfile::tempdir().map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let shell = ComandoSandbox {
        st: st.clone(),
        pasta: trabalho.path().to_path_buf(),
    };
    let r2 = raiz.clone();
    let indice = tokio::task::spawn_blocking(move || Indice::montar(&r2))
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let registro = RegistroGateway(st.seguranca.livro.clone(), RegistroEmMemoria::default());
    let ciclo = Ciclo {
        raiz: &raiz,
        indice: &indice,
        executor: &ExecutorRunbook {
            raiz: &raiz,
            comando: &shell,
        },
        juiz: &JuizModelo {
            modelo: &juiz,
            raiz: &raiz,
        },
        redator: &RedatorModelo { modelo: &redator },
        ensaio: &EnsaioRunbook {
            raiz: &raiz,
            comando: &shell,
        },
        registro: &registro,
        gravar: !p.simular,
    };
    let rel = ciclo.rodar_em(&inc, p.documento.as_deref()).await;
    let mut pedido = Value::Null;
    if rel.situacao == Situacao::AguardandoAprovacao && !p.simular {
        match abrir_pedido(st, tenant, dono, &raiz, &rel).await {
            Ok(id) => pedido = json!(id),
            Err(e) => tracing::warn!(erro = %e, "correção: pedido de aprovação não abriu"),
        }
    }
    Ok(json!({ "relatorio": rel, "pedido_aprovacao": pedido }))
}

/// Põe a correção de nível 2 na caixa única. Guarda o hash de cada arquivo de agora: na
/// aprovação, arquivo que mudou no meio do caminho faz a correção ser recusada.
async fn abrir_pedido(
    st: &ExecucoesState,
    tenant: &str,
    dono: &str,
    raiz: &Path,
    rel: &zylos_documentos::correcao::RelatorioCiclo,
) -> Result<String, String> {
    let caixa = st
        .seguranca
        .caixa
        .as_ref()
        .ok_or("a caixa de aprovações está desligada")?;
    let base: BTreeMap<String, String> = rel
        .correcoes
        .iter()
        .map(|c| {
            (
                c.caminho.clone(),
                metodo::hash(&std::fs::read_to_string(raiz.join(&c.caminho)).unwrap_or_default()),
            )
        })
        .collect();
    let arquivos: Vec<&str> = rel.correcoes.iter().map(|c| c.caminho.as_str()).collect();
    let resumo = format!(
        "Correção de documento depois do incidente \"{}\": {} (precisa de você: muda contrato, plano ou manifesto)",
        rel.incidente.titulo,
        arquivos.join(" + ")
    );
    let args = json!({
        "documento": rel.documento,
        "incidente": rel.incidente.id,
        "correcoes": rel.correcoes,
        "base": base,
        "motivo": rel.veredito.as_ref().map(|v| v.motivo.clone()),
        (crate::orchestrate_api::EXIGE_PAPEL_AMPLO): true,
    });
    let store = caixa.store.do_tenant(tenant);
    let id = store
        .create(zylos_approval::CreateApprovalRequest {
            bot_id: "zylos-documentos".into(),
            tool_name: FERRAMENTA_CORRECAO.into(),
            action_category: "low_risk".into(),
            summary: resumo,
            arguments_json: args.to_string(),
            tenant: Some(tenant.to_string()),
            dono: Some(dono.to_string()),
            ..Default::default()
        })
        .await
        .map_err(|e| e.to_string())?;
    caixa.avisos.criado(&store, &id).await;
    Ok(id)
}

/// Confere e grava uma correção aprovada na caixa. Recusa se algum arquivo mudou desde a
/// proposta ou se o portão não passa mais.
pub fn aplicar_aprovada(raiz: &Path, arguments_json: &str) -> Result<Vec<String>, String> {
    let a: Value = serde_json::from_str(arguments_json).map_err(|e| e.to_string())?;
    let correcoes: Vec<Correcao> =
        serde_json::from_value(a["correcoes"].clone()).map_err(|e| e.to_string())?;
    let base: BTreeMap<String, String> =
        serde_json::from_value(a["base"].clone()).unwrap_or_default();
    for c in &correcoes {
        let agora =
            metodo::hash(&std::fs::read_to_string(raiz.join(&c.caminho)).unwrap_or_default());
        if base.get(&c.caminho) != Some(&agora) {
            return Err(format!(
                "{} mudou desde a proposta: rode o ciclo de novo",
                c.caminho
            ));
        }
    }
    let indice = Indice::montar(raiz);
    let doc = a["documento"]
        .as_str()
        .and_then(|d| indice.documento(d))
        .ok_or("o documento da proposta não está mais no índice")?;
    let p = portao::conferir(raiz, &indice, doc, &correcoes);
    if !p.passou {
        return Err(format!("o portão recusou agora: {}", p.motivos.join("; ")));
    }
    gravar_juntos(raiz, &correcoes).map_err(|e| e.to_string())?;
    Ok(correcoes.into_iter().map(|c| c.caminho).collect())
}

/// O livro do gateway, para registrar a aplicação de uma correção aprovada na caixa. A caixa
/// nasce antes do estado das execuções: guarda esta vaga e o livro entra nela depois.
#[derive(Clone, Default)]
pub struct LivroDaCorrecao(Arc<std::sync::OnceLock<Arc<crate::livro::LivroGateway>>>);

impl LivroDaCorrecao {
    /// Liga o livro das execuções às correções aprovadas na caixa.
    pub fn ligar(&self, st: &ExecucoesState) {
        if let Some(l) = &st.seguranca.livro {
            let _ = self.0.set(l.clone());
        }
    }
}

/// Chamado quando a caixa aprova um pedido `documentos.corrigir`: grava e registra.
pub async fn aprovado_na_caixa(
    pedido: &zylos_approval::ApprovalRequest,
    quem: Option<&str>,
    livro: &LivroDaCorrecao,
) {
    let Some(raiz) = crate::manifesto_api::raiz() else {
        tracing::warn!("correção aprovada sem pasta de documentos");
        return;
    };
    let args = pedido.arguments_json.clone();
    // Uma correção aprovada por vez: conferir hashes, portão e gravar sem outra no meio.
    static UMA_POR_VEZ: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let r = tokio::task::spawn_blocking(move || {
        let _g = UMA_POR_VEZ.lock().unwrap_or_else(|e| e.into_inner());
        aplicar_aprovada(&raiz, &args)
    })
    .await
    .unwrap_or_else(|e| Err(e.to_string()));
    let ciclo = serde_json::from_str::<Value>(&pedido.arguments_json)
        .ok()
        .and_then(|a| a["incidente"].as_str().map(str::to_string))
        .unwrap_or_else(|| "sem-id".into());
    let d = match &r {
        Ok(arqs) => Decisao::nova(
            &ciclo,
            Fase::Aplicar,
            "aplicada depois da aprovação",
            format!("aprovada por {}", quem.unwrap_or("?")),
        )
        .com_evidencia(&arqs.join("\n"))
        .resultado("ok"),
        Err(e) => Decisao::nova(
            &ciclo,
            Fase::Aplicar,
            "aprovada mas não aplicada",
            e.clone(),
        )
        .resultado("recusado"),
    };
    if let Err(e) = &r {
        tracing::error!(erro = %e, pedido = %pedido.id, "correção aprovada não aplicada: rode o ciclo de novo");
    }
    let livro = livro.0.get().cloned();
    if livro.is_none() {
        tracing::warn!(pedido = %pedido.id, "correção aprovada: livro desligado, a decisão não fica registrada");
    }
    if let Err(e) = RegistroGateway(livro, RegistroEmMemoria::default())
        .registrar(&d)
        .await
    {
        tracing::warn!(erro = %e, pedido = %pedido.id, "correção aprovada: decisão não foi para o livro");
    }
}

/// `ZYLOS_CORRECAO=auto`: roda o ciclo em segundo plano para um incidente novo.
pub fn em_segundo_plano(st: &ExecucoesState, tenant: &str, inc: &Value) {
    if variavel("ZYLOS_CORRECAO").as_deref() != Some("auto") || tenant != zylos_agente::TENANT_LOCAL
    {
        return;
    }
    let (st, tenant, inc) = (st.clone(), tenant.to_string(), inc.clone());
    tokio::spawn(async move {
        let p = PedidoCorrigir {
            incidente: Some(inc),
            ..Default::default()
        };
        match rodar(&st, &tenant, "zylos", p).await {
            Ok(v) => {
                tracing::info!(situacao = %v["relatorio"]["situacao"], "correção automática rodou")
            }
            Err((_, e)) => tracing::debug!(erro = %e, "correção automática não rodou"),
        }
    });
}

async fn post_corrigir(
    State(st): State<ExecucoesState>,
    IdentidadeAdmin(quem): IdentidadeAdmin,
    Json(p): Json<PedidoCorrigir>,
) -> Response {
    match rodar(&st, &quem.tenant, &quem.dono, p).await {
        Ok(v) => Json(v).into_response(),
        Err((s, e)) => (s, Json(json!({"erro": e}))).into_response(),
    }
}

pub fn rotas() -> Router<ExecucoesState> {
    Router::new().route("/manifesto/corrigir", post(post_corrigir))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn repo() -> tempfile::TempDir {
        let d = tempfile::tempdir().expect("tmp");
        let r = d.path();
        let esc = |rel: &str, c: &str| {
            let p = r.join(rel);
            std::fs::create_dir_all(p.parent().expect("pai")).expect("pasta");
            std::fs::write(p, c).expect("gravar");
        };
        esc("PRD.md", "# PRD\n\nA tela aceita senha.\n");
        esc("Cargo.toml", "[workspace]\nmembers = []\n");
        d
    }

    fn args(raiz: &Path, novo: &str) -> String {
        json!({
            "documento": "PRD.md",
            "incidente": "inc-1",
            "correcoes": [{"caminho": "PRD.md", "novo": novo}],
            "base": {"PRD.md": metodo::hash(&std::fs::read_to_string(raiz.join("PRD.md")).expect("prd"))},
        })
        .to_string()
    }

    #[test]
    fn aprovada_grava_quando_nada_mudou() {
        let d = repo();
        let a = args(d.path(), "# PRD\n\nA tela aceita senha e chave.\n");
        assert_eq!(
            aplicar_aprovada(d.path(), &a),
            Ok(vec!["PRD.md".to_string()])
        );
        assert!(std::fs::read_to_string(d.path().join("PRD.md"))
            .expect("prd")
            .contains("chave"));
    }

    #[test]
    fn aprovada_recusa_se_o_arquivo_mudou_no_meio() {
        let d = repo();
        let a = args(d.path(), "# PRD\n\nA tela aceita senha e chave.\n");
        std::fs::write(d.path().join("PRD.md"), "# PRD\n\nOutra pessoa mudou.\n").expect("w");
        let e = aplicar_aprovada(d.path(), &a).expect_err("recusa");
        assert!(e.contains("mudou desde a proposta"), "{e}");
    }

    #[test]
    fn aprovada_recusa_se_o_portao_nao_passa() {
        let d = repo();
        let a = args(d.path(), "sem título nenhum\n");
        let e = aplicar_aprovada(d.path(), &a).expect_err("recusa");
        assert!(e.contains("portão"), "{e}");
        assert!(std::fs::read_to_string(d.path().join("PRD.md"))
            .expect("prd")
            .contains("aceita senha."));
    }
}
