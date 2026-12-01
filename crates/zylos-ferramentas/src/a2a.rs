//! Cliente A2A como ferramenta (F27 27.18 e 27.19).
//!
//! - `agente.a2a`: delega a qualquer agente A2A pela URL (cartão em
//!   `/.well-known/agent-card.json`), sem credencial; pede aprovação sempre.
//! - `agente.a2a.<nome>`: um agente de `~/.zylos/agentes_a2a.toml` (ou `ZYLOS_AGENTES_A2A`),
//!   com token lido de uma variável de ambiente; pede aprovação, a menos que a ficha diga
//!   `confiavel = true` (a lista de confiança).
//!
//! As duas mandam a tarefa para fora da máquina (egress varre `tarefa`). Com o fluxo SSE do
//! agente, cada mudança de estado e cada aviso dele viram progresso ao vivo no chat
//! (`CUSTOM zylos.progresso`, 27.19). `INPUT_REQUIRED` volta ao modelo com o `tarefa_id`
//! para responder na próxima chamada.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use serde::Deserialize;
use serde_json::{json, Value};
use zylos_a2a::cliente::{ClienteA2a, ErroCliente};
use zylos_a2a::{
    ConfigEnvio, EstadoTarefa, ItemFluxo, Mensagem, Papel, PedidoEnvio, RespostaEnvio,
};

use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

pub const A2A: &str = "agente.a2a";

/// Leitura de variáveis de ambiente na hora da chamada (o token de cada ficha).
pub type Ambiente = Arc<dyn Fn(&str) -> Option<String> + Send + Sync>;
const MINUTOS_PADRAO: u64 = 10;
const MINUTOS_MAX: u64 = 60;

/// Uma ficha de `agentes_a2a.toml`.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FichaA2a {
    pub nome: String,
    /// Base do agente ou endereço do cartão.
    pub url: String,
    /// Variável de ambiente com o token (Bearer). O token não fica no arquivo.
    #[serde(default)]
    pub token_env: Option<String>,
    /// Na lista de confiança: chama sem pedir aprovação.
    #[serde(default)]
    pub confiavel: bool,
    #[serde(default)]
    pub descricao: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Arquivo {
    #[serde(default)]
    agente: Vec<FichaA2a>,
}

pub fn caminho_padrao(ambiente: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    ambiente("ZYLOS_AGENTES_A2A")
        .filter(|v| !v.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| zylos_pensar::casa_zylos(ambiente).join("agentes_a2a.toml"))
}

fn nome_ok(n: &str) -> bool {
    !n.is_empty()
        && n.len() <= 40
        && n.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// Lê as fichas (arquivo ausente = nenhuma).
pub fn carregar(caminho: &Path) -> Result<Vec<FichaA2a>, String> {
    let texto = match std::fs::read_to_string(caminho) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
        Err(e) => return Err(format!("{}: {e}", caminho.display())),
    };
    let a: Arquivo = toml::from_str(&texto).map_err(|e| format!("{}: {e}", caminho.display()))?;
    for f in &a.agente {
        if !nome_ok(&f.nome) {
            return Err(format!(
                "nome de agente A2A inválido: \"{}\" (use a-z, 0-9, - e _)",
                f.nome
            ));
        }
    }
    Ok(a.agente)
}

pub struct AgenteA2a {
    perfil: Perfil,
    ficha: Option<FichaA2a>,
    ambiente: Ambiente,
}

fn esquema(com_url: bool) -> Value {
    let mut props = json!({
        "tarefa": {"type": "string", "minLength": 1, "maxLength": 20000,
                   "description": "O que pedir ao agente, com o contexto necessário (ou a resposta à pergunta dele)"},
        "tarefa_id": {"type": "string", "maxLength": 200,
                      "description": "Para responder a uma tarefa que pediu mais informação"},
        "contexto": {"type": "string", "maxLength": 200,
                     "description": "contextId de uma conversa anterior com o mesmo agente"},
        "minutos": {"type": "integer", "minimum": 1, "maximum": MINUTOS_MAX,
                    "description": "Tempo máximo (padrão 10)"}
    });
    let mut req = vec!["tarefa"];
    if com_url {
        props["url"] = json!({"type": "string", "format": "uri", "maxLength": 2000,
            "description": "Endereço do agente (base ou o próprio agent-card.json)"});
        req.push("url");
    }
    json!({"type": "object", "properties": props, "required": req, "additionalProperties": false})
}

impl AgenteA2a {
    /// `agente.a2a` (qualquer URL, sem credencial, sempre com aprovação).
    pub fn generico(ambiente: Ambiente) -> Self {
        AgenteA2a {
            perfil: Perfil::novo(
                A2A,
                "Delega uma tarefa a um agente remoto pelo protocolo A2A (Agent2Agent): lê o \
                 cartão do agente na URL, manda a tarefa e devolve a resposta. A tarefa sai \
                 desta máquina. Se o agente pedir mais informação, chame de novo com \
                 `tarefa_id`.",
                esquema(true),
                Efeito::Rede,
            ),
            ficha: None,
            ambiente,
        }
        .acabamento(true)
    }

    /// `agente.a2a.<nome>` de uma ficha.
    pub fn da_ficha(f: FichaA2a, ambiente: Ambiente) -> Self {
        let descricao = format!(
            "Delega uma tarefa ao agente A2A \"{}\"{} e devolve a resposta. A tarefa sai \
             desta máquina. Se o agente pedir mais informação, chame de novo com `tarefa_id`.",
            f.nome,
            f.descricao
                .as_deref()
                .map(|d| format!(" ({d})"))
                .unwrap_or_default()
        );
        let pede = !f.confiavel;
        AgenteA2a {
            perfil: Perfil::novo(
                format!("{A2A}.{}", f.nome),
                descricao,
                esquema(false),
                Efeito::Rede,
            ),
            ficha: Some(f),
            ambiente,
        }
        .acabamento(pede)
    }

    fn acabamento(mut self, aprovacao: bool) -> Self {
        self.perfil = self
            .perfil
            .com_aprovacao_por_padrao(aprovacao)
            .com_envio_para_fora(true)
            .com_campos_sensiveis(&["tarefa"])
            .com_equivalencia(&["url", "contexto"])
            .com_tempo_limite(Duration::from_secs(MINUTOS_MAX * 60 + 60));
        self
    }
}

/// As ferramentas A2A: a genérica e uma por ficha. As fichas vêm de `ambiente`; o token é
/// lido na hora da chamada por `ambiente_na_chamada` (o do processo, no gateway).
pub fn ferramentas(
    ambiente: &dyn Fn(&str) -> Option<String>,
    ambiente_na_chamada: Ambiente,
) -> Vec<Arc<dyn Ferramenta>> {
    let fichas = carregar(&caminho_padrao(ambiente)).unwrap_or_else(|e| {
        tracing::warn!(erro = %e, "agentes A2A: arquivo ignorado");
        vec![]
    });
    let amb = ambiente_na_chamada;
    let mut v: Vec<Arc<dyn Ferramenta>> = vec![Arc::new(AgenteA2a::generico(amb.clone()))];
    v.extend(
        fichas
            .into_iter()
            .map(|f| Arc::new(AgenteA2a::da_ficha(f, amb.clone())) as _),
    );
    v
}

fn erro_cliente(e: ErroCliente) -> ErroFerramenta {
    ErroFerramenta::falhou(format!("agente A2A: {e}"))
}

/// O texto de um item do fluxo para o progresso ao vivo.
pub fn aviso_do_item(i: &ItemFluxo) -> Option<String> {
    let rotulo = |s: EstadoTarefa| match s {
        EstadoTarefa::Enviada => "recebida",
        EstadoTarefa::Trabalhando => "trabalhando",
        EstadoTarefa::Concluida => "concluída",
        EstadoTarefa::Falhou => "falhou",
        EstadoTarefa::Cancelada => "cancelada",
        EstadoTarefa::PedeEntrada => "pede mais informação",
        EstadoTarefa::Recusada => "recusada",
        EstadoTarefa::PedeAutorizacao => "aguardando autorização do lado dele",
        EstadoTarefa::Indefinido => "estado desconhecido",
    };
    match i {
        ItemFluxo::Task(t) => Some(format!("tarefa {}: {}", t.id, rotulo(t.status.state))),
        ItemFluxo::StatusUpdate(s) => Some(match &s.status.message {
            Some(m) if !m.texto().trim().is_empty() => {
                format!("{}: {}", rotulo(s.status.state), m.texto())
            }
            _ => rotulo(s.status.state).to_string(),
        }),
        ItemFluxo::ArtifactUpdate(a) => Some(format!(
            "resposta chegando ({} caracteres)",
            zylos_a2a::texto_das_partes(&a.artifact.parts)
                .chars()
                .count()
        )),
        ItemFluxo::Message(_) => None,
    }
}

#[async_trait]
impl Ferramenta for AgenteA2a {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, args: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let s = |k: &str| {
            args[k]
                .as_str()
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(str::to_string)
        };
        let (url, token, titulo) = match &self.ficha {
            Some(f) => {
                let token = match &f.token_env {
                    Some(v) => Some(
                        (self.ambiente)(v)
                            .filter(|t| !t.trim().is_empty())
                            .ok_or_else(|| {
                                ErroFerramenta::falhou(format!(
                                    "o agente {} pede o token na variável {v}, que está vazia",
                                    f.nome
                                ))
                            })?,
                    ),
                    None => None,
                };
                (f.url.clone(), token, f.nome.clone())
            }
            None => {
                let u = s("url")
                    .ok_or_else(|| ErroFerramenta::ArgumentosInvalidos("falta url".into()))?;
                if !(u.starts_with("https://") || u.starts_with("http://")) {
                    return Err(ErroFerramenta::ArgumentosInvalidos(
                        "url precisa começar com http:// ou https://".into(),
                    ));
                }
                // Proteção contra SSRF, como em `web.ler`: a URL vem do modelo.
                let alvo = reqwest::Url::parse(&zylos_a2a::cliente::url_do_cartao(&u))
                    .map_err(|e| ErroFerramenta::ArgumentosInvalidos(format!("url: {e}")))?;
                let op = crate::web::OpcoesWeb {
                    permitir_privados: (self.ambiente)("ZYLOS_WEB_PERMITIR_PRIVADOS").as_deref()
                        == Some("1"),
                    ..Default::default()
                };
                crate::web::resolver_seguro(&alvo, &op).await?;
                (u.clone(), None, u)
            }
        };
        let minutos = args["minutos"]
            .as_u64()
            .unwrap_or(MINUTOS_PADRAO)
            .clamp(1, MINUTOS_MAX);
        let cliente = ClienteA2a::descobrir(&url, token, Duration::from_secs(60))
            .await
            .map_err(erro_cliente)?;
        ctx.avisar(format!(
            "falando com {} ({})",
            cliente.cartao.name,
            cliente.url()
        ));
        let mut m = Mensagem::nova(Papel::Usuario, s("tarefa").unwrap_or_default());
        m.task_id = s("tarefa_id");
        m.context_id = s("contexto");
        let pedido = PedidoEnvio {
            message: m,
            configuration: Some(ConfigEnvio {
                accepted_output_modes: vec!["text/plain".into()],
                ..Default::default()
            }),
            ..Default::default()
        };
        let id_visto: Arc<Mutex<Option<String>>> = Arc::default();
        let fluxo = cliente.cartao.capabilities.streaming == Some(true);
        let trabalho = async {
            if fluxo {
                let id_visto = id_visto.clone();
                cliente
                    .enviar_fluxo(&pedido, move |i| {
                        if let ItemFluxo::Task(t) = i {
                            if let Ok(mut g) = id_visto.lock() {
                                *g = Some(t.id.clone());
                            }
                        }
                        if let Some(a) = aviso_do_item(i) {
                            ctx.avisar(a);
                        }
                    })
                    .await
            } else {
                cliente.enviar(&pedido).await
            }
        };
        let r = tokio::select! {
            r = tokio::time::timeout(Duration::from_secs(minutos * 60), trabalho) => match r {
                Ok(r) => r.map_err(erro_cliente)?,
                Err(_) => {
                    let id = id_visto.lock().ok().and_then(|g| g.clone());
                    if let Some(id) = &id { let _ = cliente.cancelar(id).await; }
                    return Err(ErroFerramenta::falhou(format!(
                        "o agente A2A passou de {minutos} min{}",
                        id.map(|i| format!(" (tarefa {i} cancelada)")).unwrap_or_default()
                    )));
                }
            },
            _ = ctx.cancelar.cancelled() => {
                if let Some(id) = id_visto.lock().ok().and_then(|g| g.clone()) {
                    let _ = cliente.cancelar(&id).await;
                }
                return Err(ErroFerramenta::falhou("cancelada"));
            }
        };
        let t = match r {
            RespostaEnvio::Message(m) => {
                return Ok(
                    Saida::texto(format!("Agente {titulo} respondeu:\n\n{}", m.texto()))
                        .com_dados(json!({"url": cliente.url(), "contexto": m.context_id})),
                );
            }
            RespostaEnvio::Task(t) => t,
        };
        let dados = json!({
            "url": cliente.url(),
            "tarefa_id": t.id,
            "contexto": t.context_id,
            "estado": t.status.state,
        });
        let texto = t.texto();
        let cab = format!("Agente {titulo}, tarefa {}", t.id);
        match t.status.state {
            EstadoTarefa::Concluida => {
                Ok(Saida::texto(format!("{cab}: concluída.\n\n{texto}")).com_dados(dados))
            }
            EstadoTarefa::PedeEntrada => Ok(Saida::texto(format!(
                "{cab}: o agente pede mais informação:\n\n{texto}\n\nPara responder, chame de \
                 novo com tarefa_id = \"{}\".",
                t.id
            ))
            .com_dados(dados)),
            EstadoTarefa::PedeAutorizacao => Ok(Saida::texto(format!(
                "{cab}: aguardando autorização do lado do agente{}. Tente de novo mais tarde \
                 com tarefa_id = \"{}\" ou peça à pessoa para autorizar lá.",
                if texto.is_empty() {
                    String::new()
                } else {
                    format!(" ({texto})")
                },
                t.id
            ))
            .com_dados(dados)),
            EstadoTarefa::Trabalhando | EstadoTarefa::Enviada => Ok(Saida::texto(format!(
                "{cab}: ainda trabalhando quando a resposta voltou{}",
                if texto.is_empty() {
                    String::new()
                } else {
                    format!(":\n\n{texto}")
                }
            ))
            .com_dados(dados)),
            s => Err(ErroFerramenta::falhou(format!(
                "{cab}: terminou como {s:?}{}",
                if texto.is_empty() {
                    String::new()
                } else {
                    format!(": {texto}")
                }
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fichas_e_aprovacao_pela_lista_de_confianca() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("a.toml");
        assert!(carregar(&p).unwrap().is_empty());
        std::fs::write(
            &p,
            "[[agente]]\nnome = \"pesquisa\"\nurl = \"https://x.dev/a2a/p\"\nconfiavel = true\n\n\
             [[agente]]\nnome = \"fora\"\nurl = \"https://y.dev\"\ntoken_env = \"TK\"\n",
        )
        .unwrap();
        let f = carregar(&p).unwrap();
        let amb: Ambiente = Arc::new(|_| None);
        let conf = AgenteA2a::da_ficha(f[0].clone(), amb.clone());
        let fora = AgenteA2a::da_ficha(f[1].clone(), amb.clone());
        let gen = AgenteA2a::generico(amb);
        assert_eq!(conf.perfil.nome, "agente.a2a.pesquisa");
        assert!(!conf.perfil.pede_aprovacao_por_padrao());
        assert!(fora.perfil.pede_aprovacao_por_padrao());
        assert!(gen.perfil.pede_aprovacao_por_padrao());
        assert!(
            gen.perfil.envia_para_fora
                && gen.perfil.esquema["required"] == json!(["tarefa", "url"])
        );
        std::fs::write(&p, "[[agente]]\nnome = \"../x\"\nurl = \"u\"\n").unwrap();
        assert!(carregar(&p).is_err());
    }
}
