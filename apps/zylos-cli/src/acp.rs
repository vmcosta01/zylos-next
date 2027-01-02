//! `zylos-cli acp --bot <nome>`: um bot do zylos como agente ACP (27.15, 27.20 a 27.22).
//!
//! O editor (Zed, JetBrains, Neovim, Emacs) abre este comando como processo filho e conversa
//! por stdio. Este processo é um cliente fino do gateway: cada `session/prompt` vira uma
//! execução do bot (`POST /bots/:nome/executar`), acompanhada por `GET /execucoes/:id`.
//! Execução, aprovação, rastro e evidência continuam no gateway, como no cockpit.
//!
//! - Falas do bot viram `agent_message_chunk`; cada ferramenta vira `tool_call` e o
//!   resultado, `tool_call_update` (com o diff quando a ferramenta escreve um arquivo).
//! - Quando a execução para numa aprovação, o pedido vai ao editor por
//!   `session/request_permission`. "Permitir uma vez" aprova; "Sempre permitir" aprova com
//!   `lembrar: bot` (a regra lembrada do F15); "Recusar" nega. A decisão vai pela rota única
//!   `POST /aprovacoes/:id/decidir`, com o editor no motivo (`acp:<editor>`). A mesma
//!   aprovação continua decidível no cockpit, no desktop e no Telegram: quem decidir primeiro
//!   vence.
//! - Modos: "perguntar" recusa tudo o que pede aprovação; "editar" pergunta ao editor;
//!   "autônomo" aprova sozinho o que o bot pedir (escolha explícita da pessoa no editor).
//! - Os arquivos, o terminal e os servidores MCP do editor viram ferramentas do bot pela ponte
//!   de [`crate::acp_editor`] (27.23 e 27.24).
//! - `session/cancel` cancela a execução no gateway.
//! - O histórico de cada sessão fica em `~/.zylos/acp/sessoes/<id>.json`: as próximas
//!   perguntas levam a conversa até ali, e `session/load` reabre a sessão no editor.
//!
//! O log vai só para o stderr: o stdout é do protocolo.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::Result;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_acp::agente::{servir, Motor, Permissao, Sessao};
use zylos_acp::MotivoFim;

use crate::acp_editor::Ponte;

/// Mais caracteres da conversa anterior levados em cada pergunta.
const MAX_HISTORICO: usize = 12_000;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Historico {
    bot: String,
    cwd: String,
    /// (pergunta, resposta, execução)
    turnos: Vec<(String, String, String)>,
}

#[derive(Default)]
struct EstadoSessao {
    historico: Historico,
    /// Execução parada numa pergunta do bot: a próxima fala da pessoa é a resposta.
    aguardando_resposta: Option<String>,
    /// O editor emprestando arquivos, terminal e servidores MCP às ferramentas do bot.
    ponte: Option<Ponte>,
}

pub struct MotorGateway {
    base: String,
    bot: String,
    http: reqwest::Client,
    pasta_sessoes: PathBuf,
    intervalo: Duration,
    sessoes: Mutex<HashMap<String, EstadoSessao>>,
}

fn url(base: &str, caminho: &str) -> String {
    format!("{}/api/v1/{}", base.trim_end_matches('/'), caminho)
}

/// O tipo de ferramenta do ACP para uma ferramenta do zylos.
pub fn tipo_da_ferramenta(nome: &str) -> &'static str {
    let tem = |p: &[&str]| p.iter().any(|x| nome.contains(x));
    if tem(&["apagar", "remover", "excluir"]) {
        "delete"
    } else if tem(&["mover", "renomear"]) {
        "move"
    } else if tem(&["escrever", "editar", "criar", "aplicar", "commit"]) {
        "edit"
    } else if tem(&["executar", "rodar", "testes.", "terminal", "comando"]) {
        "execute"
    } else if tem(&["buscar", "procurar", "mapa", "pesquisar"]) {
        "search"
    } else if nome.starts_with("web.") || nome.starts_with("navegador.") {
        "fetch"
    } else if tem(&["ler", "listar", "status", "diff", "obter"]) {
        "read"
    } else if nome.starts_with("plano.") {
        "think"
    } else {
        "other"
    }
}

/// Caminhos citados nos argumentos (para o editor abrir o arquivo), já absolutos.
fn locais(args: &Value, cwd: &std::path::Path) -> Vec<String> {
    ["caminho", "arquivo", "path"]
        .iter()
        .filter_map(|k| args[k].as_str())
        .map(|c| {
            let p = std::path::Path::new(c);
            if p.is_absolute() {
                c.to_string()
            } else {
                cwd.join(p).to_string_lossy().into_owned()
            }
        })
        .collect()
}

/// O texto das partes de uma mensagem, sem o raciocínio do modelo (esse vai como
/// `agent_thought_chunk`; misturado, o editor mostrava o pensamento como resposta e repetia o
/// final, aceite de 2026-12-08).
fn texto_das_partes(m: &Value) -> String {
    partes_do_tipo(m, |t| t != "raciocinio")
}

/// O raciocínio visível da mensagem (partes `raciocinio`).
fn raciocinio_das_partes(m: &Value) -> String {
    partes_do_tipo(m, |t| t == "raciocinio")
}

fn partes_do_tipo(m: &Value, quer: impl Fn(&str) -> bool) -> String {
    m["partes"]
        .as_array()
        .map(|ps| {
            ps.iter()
                .filter(|p| quer(p["tipo"].as_str().unwrap_or("texto")))
                .filter_map(|p| p["texto"].as_str())
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default()
}

impl MotorGateway {
    pub fn novo(base: &str, bot: &str, pasta_sessoes: PathBuf) -> Result<Self> {
        Ok(MotorGateway {
            base: base.to_string(),
            bot: bot.to_string(),
            http: crate::http::cliente(Duration::from_secs(60))?,
            pasta_sessoes,
            intervalo: Duration::from_millis(400),
            sessoes: Mutex::new(HashMap::new()),
        })
    }

    #[cfg(test)]
    fn com_intervalo(mut self, d: Duration) -> Self {
        self.intervalo = d;
        self
    }

    fn arquivo(&self, id: &str) -> Option<PathBuf> {
        id.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
            .then(|| self.pasta_sessoes.join(format!("{id}.json")))
    }

    fn guardar(&self, id: &str) {
        let h = self
            .sessoes
            .lock()
            .ok()
            .and_then(|s| s.get(id).map(|e| e.historico.clone()));
        if let (Some(h), Some(arq)) = (h, self.arquivo(id)) {
            let _ = std::fs::create_dir_all(&self.pasta_sessoes);
            let _ = std::fs::write(arq, serde_json::to_vec_pretty(&h).unwrap_or_default());
        }
    }

    async fn pedir(&self, r: reqwest::RequestBuilder) -> Result<Value, String> {
        let r = r.send().await.map_err(|e| format!("gateway: {e}"))?;
        let st = r.status();
        let t = r.text().await.unwrap_or_default();
        let v: Value = serde_json::from_str(&t).unwrap_or(Value::Null);
        if st.is_success() {
            Ok(v)
        } else {
            Err(format!(
                "gateway respondeu {st}: {}",
                v["detail"]
                    .as_str()
                    .or(v["error"].as_str())
                    .unwrap_or(t.trim())
            ))
        }
    }

    /// A pergunta com a conversa anterior (o gateway não guarda o histórico da conversa).
    fn tarefa(&self, h: &Historico, cwd: &std::path::Path, fala: &str) -> String {
        let mut anterior = String::new();
        for (p, r, _) in h.turnos.iter().rev() {
            let t = format!("Pessoa: {p}\nVocê: {r}\n\n");
            if anterior.len() + t.len() > MAX_HISTORICO {
                break;
            }
            anterior.insert_str(0, &t);
        }
        let mut s = String::new();
        if !anterior.is_empty() {
            s.push_str(&format!(
                "Conversa até aqui (pelo editor):\n\n{anterior}---\n\n"
            ));
        }
        s.push_str(fala);
        s.push_str(&format!(
            "\n\n(Pedido feito de um editor de código; pasta aberta: {})",
            cwd.display()
        ));
        s
    }

    /// Decide os pendentes da execução pelo editor (ou pelo modo).
    async fn aprovacoes(&self, s: &Sessao, exec_id: &str, e: &Value) -> Result<(), String> {
        let pendentes = crate::executar::a_decidir(e);
        let lista = self
            .pedir(
                self.http
                    .get(url(&self.base, "aprovacoes?estado=pendente&limite=500")),
            )
            .await
            .unwrap_or(Value::Null);
        let canonicas: Vec<Value> = lista["aprovacoes"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|a| a["execucao_id"] == exec_id)
            .cloned()
            .collect();
        if pendentes.is_empty() {
            return Ok(());
        }
        // Um lote de chamadas é uma decisão só no zylos (a aprovação canônica pode juntar
        // várias ferramentas). Então o editor decide o lote inteiro de uma vez, vendo todas
        // as ferramentas, e a mesma decisão vale para cada aprovação desta execução: uma
        // recusa nunca fica para trás enquanto outra decisão libera o lote.
        let canal = s.editor.canal_origem();
        let nomes: Vec<&str> = pendentes
            .iter()
            .map(|p| p["nome"].as_str().unwrap_or("?"))
            .collect();
        let tipos: HashSet<&str> = nomes.iter().map(|n| tipo_da_ferramenta(n)).collect();
        let tipo = if tipos.len() == 1 {
            tipos.into_iter().next().unwrap_or("other")
        } else {
            "other"
        };
        let mut lugares: Vec<String> = pendentes
            .iter()
            .flat_map(|p| locais(&p["argumentos"], &s.cwd))
            .collect();
        lugares.dedup();
        let call_id = match pendentes.as_slice() {
            [um] => um["id"]
                .as_str()
                .map(str::to_string)
                .unwrap_or_else(|| format!("{exec_id}-0")),
            _ => format!("{exec_id}-lote"),
        };
        let entrada = match pendentes.as_slice() {
            [um] => um["argumentos"].clone(),
            _ => Value::Array(
                pendentes
                    .iter()
                    .map(|p| json!({"ferramenta": p["nome"], "argumentos": p["argumentos"]}))
                    .collect(),
            ),
        };
        let titulo = if nomes.len() == 1 {
            format!("{} (pede aprovação)", nomes[0])
        } else {
            format!(
                "{} chamadas juntas: {} (pedem aprovação)",
                nomes.len(),
                nomes.join(", ")
            )
        };
        let decisao = match s.modo().as_str() {
            "perguntar" => Permissao::Recusada,
            "autonomo" => Permissao::UmaVez,
            _ => {
                s.pedir_permissao(json!({
                    "toolCallId": call_id,
                    "title": titulo,
                    "kind": tipo,
                    "status": "pending",
                    "rawInput": entrada,
                    "locations": lugares.iter().map(|l| json!({"path": l})).collect::<Vec<_>>(),
                }))
                .await
            }
        };
        let motivo = format!("decidido no editor ({canal}, modo {})", s.modo());
        let corpo = match decisao {
            Permissao::UmaVez => json!({"decisao": "aprovar", "motivo": motivo}),
            Permissao::Sempre => {
                json!({"decisao": "aprovar", "lembrar": "bot", "motivo": motivo})
            }
            Permissao::Recusada | Permissao::Cancelada => {
                json!({"decisao": "negar", "motivo": motivo})
            }
        };
        let ids: Vec<&str> = canonicas.iter().filter_map(|a| a["id"].as_str()).collect();
        let resultados = if ids.is_empty() {
            // Gateway sem a caixa única: a rota antiga decide a execução inteira.
            vec![
                self.pedir(
                    self.http
                        .post(url(&self.base, &format!("execucoes/{exec_id}/decidir")))
                        .json(&json!({"aprovar": decisao.aprovada(), "motivo": motivo})),
                )
                .await,
            ]
        } else {
            let mut v = Vec::new();
            for id in ids {
                v.push(
                    self.pedir(
                        self.http
                            .post(url(&self.base, &format!("aprovacoes/{id}/decidir")))
                            .json(&corpo),
                    )
                    .await,
                );
            }
            v
        };
        // Alguém já decidiu por outro canal: quem decidiu primeiro vence.
        for r in resultados {
            if let Err(e) = r {
                tracing::info!(erro = %e, "decisão do editor não aplicada");
            }
        }
        Ok(())
    }
}

#[async_trait]
impl Motor for MotorGateway {
    fn info(&self) -> Value {
        json!({"name": "zylos", "title": format!("zylos ({})", self.bot), "version": env!("CARGO_PKG_VERSION")})
    }

    fn carrega_sessoes(&self) -> bool {
        true
    }

    fn mcp_http(&self) -> bool {
        true
    }

    async fn nova_sessao(&self, s: &Sessao, mcp: Vec<Value>) -> Result<(), String> {
        // Confere o gateway e o bot antes de abrir a sessão.
        let bots = self.pedir(self.http.get(url(&self.base, "bots"))).await?;
        let existe = bots["bots"]
            .as_array()
            .or(bots.as_array())
            .into_iter()
            .flatten()
            .any(|b| b["nome"] == self.bot.as_str() || b == self.bot.as_str());
        if !existe && !bots.is_null() {
            return Err(format!("o bot {} não existe neste gateway", self.bot));
        }
        let ponte = Ponte::abrir(self.http.clone(), &self.base, s.clone(), &mcp).await;
        if let Ok(mut m) = self.sessoes.lock() {
            m.insert(
                s.id.clone(),
                EstadoSessao {
                    historico: Historico {
                        bot: self.bot.clone(),
                        cwd: s.cwd.to_string_lossy().into(),
                        turnos: vec![],
                    },
                    aguardando_resposta: None,
                    ponte,
                },
            );
        }
        Ok(())
    }

    async fn carregar_sessao(&self, s: &Sessao, mcp: Vec<Value>) -> Result<(), String> {
        let arq = self.arquivo(&s.id).ok_or("id de sessão inválido")?;
        let h: Historico = serde_json::from_slice(
            &std::fs::read(&arq).map_err(|_| format!("sessão {} não encontrada", s.id))?,
        )
        .map_err(|e| e.to_string())?;
        for (p, r, _) in &h.turnos {
            s.fala_do_usuario(p);
            s.texto(r);
        }
        let ponte = Ponte::abrir(self.http.clone(), &self.base, s.clone(), &mcp).await;
        if let Ok(mut m) = self.sessoes.lock() {
            m.insert(
                s.id.clone(),
                EstadoSessao {
                    historico: h,
                    aguardando_resposta: None,
                    ponte,
                },
            );
        }
        Ok(())
    }

    async fn prompt(
        &self,
        s: &Sessao,
        blocos: Vec<Value>,
        cancelar: CancellationToken,
    ) -> Result<MotivoFim, String> {
        let fala = zylos_acp::texto_dos_blocos(&blocos);
        let (historico, aguardando, ponte) = {
            let mut m = self.sessoes.lock().map_err(|_| "trava")?;
            let e = m.entry(s.id.clone()).or_default();
            (
                e.historico.clone(),
                e.aguardando_resposta.take(),
                e.ponte.as_ref().map(|p| p.id().to_string()),
            )
        };
        let exec_id = match aguardando {
            Some(id) => {
                self.pedir(
                    self.http
                        .post(url(&self.base, &format!("execucoes/{id}/responder")))
                        .json(&json!({"resposta": fala})),
                )
                .await?;
                id
            }
            None => {
                let mut corpo = json!({"tarefa": self.tarefa(&historico, &s.cwd, &fala), "conversa_id": s.id, "plateia": "pessoa"});
                if let Some(id) = ponte {
                    corpo["editor"] = json!(id);
                }
                let v = self
                    .pedir(
                        self.http
                            .post(url(&self.base, &format!("bots/{}/executar", self.bot)))
                            .json(&corpo),
                    )
                    .await?;
                v["execucao_id"]
                    .as_str()
                    .ok_or("o gateway não devolveu execucao_id")?
                    .to_string()
            }
        };

        let mut vistas = 0usize;
        let mut chamadas: HashMap<String, (String, Value)> = HashMap::new();
        let mut decididas: HashSet<String> = HashSet::new();
        loop {
            if cancelar.is_cancelled() {
                let _ = self
                    .pedir(
                        self.http
                            .post(url(&self.base, &format!("execucoes/{exec_id}/cancelar"))),
                    )
                    .await;
                return Ok(MotivoFim::Cancelado);
            }
            let e = self
                .pedir(
                    self.http
                        .get(url(&self.base, &format!("execucoes/{exec_id}"))),
                )
                .await?;
            let msgs = e["mensagens"].as_array().cloned().unwrap_or_default();
            for m in msgs.iter().skip(vistas) {
                match m["papel"].as_str() {
                    Some("assistente") => {
                        let r = raciocinio_das_partes(m);
                        if !r.trim().is_empty() {
                            s.pensamento(&r);
                        }
                        let t = texto_das_partes(m);
                        if !t.trim().is_empty() {
                            s.texto(&t);
                        }
                        for c in m["chamadas"].as_array().into_iter().flatten() {
                            let id = c["id"].as_str().unwrap_or("").to_string();
                            let nome = c["nome"].as_str().unwrap_or("?").to_string();
                            s.ferramenta(
                                &id,
                                &nome,
                                tipo_da_ferramenta(&nome),
                                &c["argumentos"],
                                &locais(&c["argumentos"], &s.cwd),
                            );
                            chamadas.insert(id, (nome, c["argumentos"].clone()));
                        }
                    }
                    Some("resultado_ferramenta") => {
                        let id = m["id_chamada"].as_str().unwrap_or("").to_string();
                        let mut conteudo = vec![
                            json!({"type": "content", "content": {"type": "text", "text": texto_das_partes(m)}}),
                        ];
                        // Escrita de arquivo: o editor mostra o diff.
                        if let Some((nome, args)) = chamadas.get(&id) {
                            if tipo_da_ferramenta(nome) == "edit" {
                                if let (Some(c), Some(novo)) =
                                    (args["caminho"].as_str(), args["conteudo"].as_str())
                                {
                                    conteudo.push(json!({"type": "diff", "path": locais(&json!({"caminho": c}), &s.cwd)[0], "oldText": null, "newText": novo}));
                                }
                            }
                        }
                        s.ferramenta_atualizada(
                            &id,
                            if m["erro"] == true {
                                "failed"
                            } else {
                                "completed"
                            },
                            conteudo,
                        );
                    }
                    _ => {}
                }
            }
            vistas = vistas.max(msgs.len());
            match e["estado"].as_str().unwrap_or("") {
                "concluida" | "falhou" | "cancelada" => {
                    let resposta = e["resposta"].as_str().unwrap_or("").to_string();
                    let ja_dita = msgs
                        .iter()
                        .rev()
                        .find(|m| m["papel"] == "assistente")
                        .map(texto_das_partes)
                        .unwrap_or_default();
                    if !resposta.is_empty() && resposta.trim() != ja_dita.trim() {
                        s.texto(&resposta);
                    }
                    if e["estado"] == "falhou" {
                        s.texto(&format!(
                            "\n\n(a execução falhou: {})",
                            e["erro"].as_str().unwrap_or("sem detalhe")
                        ));
                    }
                    if let Ok(mut m) = self.sessoes.lock() {
                        if let Some(st) = m.get_mut(&s.id) {
                            st.historico
                                .turnos
                                .push((fala.clone(), resposta, exec_id.clone()));
                        }
                    }
                    self.guardar(&s.id);
                    return Ok(match (e["estado"].as_str(), e["motivo_fim"].as_str()) {
                        (Some("cancelada"), _) => MotivoFim::Cancelado,
                        (_, Some(m)) if m.contains("passos") => MotivoFim::LimitePassos,
                        (_, Some(m)) if m.contains("tokens") => MotivoFim::LimiteTokens,
                        _ => MotivoFim::Fim,
                    });
                }
                "aguardando_aprovacao" | "travada" => {
                    let marca = format!(
                        "{}#{}#{}",
                        e["atualizada_em"], e["pedido"]["id"], e["pendentes"]
                    );
                    if decididas.insert(marca) {
                        self.aprovacoes(s, &exec_id, &e).await?;
                    }
                }
                "aguardando_resposta" => {
                    let pergunta = e["pendentes"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .find(|c| c["argumentos"]["pergunta"].is_string())
                        .map(|c| zylos_ferramentas::embutidas::pergunta_em_texto(&c["argumentos"]))
                        .unwrap_or_else(|| "O bot fez uma pergunta.".to_string());
                    s.texto(&format!("\n\n{pergunta}"));
                    if let Ok(mut m) = self.sessoes.lock() {
                        if let Some(st) = m.get_mut(&s.id) {
                            st.aguardando_resposta = Some(exec_id.clone());
                        }
                    }
                    return Ok(MotivoFim::Fim);
                }
                _ => {}
            }
            tokio::select! {
                _ = tokio::time::sleep(self.intervalo) => {}
                _ = cancelar.cancelled() => {}
            }
        }
    }
}

/// Pasta das sessões: `~/.zylos/acp/sessoes`.
pub fn pasta_sessoes() -> PathBuf {
    zylos_pensar::casa_zylos(&|k| std::env::var(k).ok())
        .join("acp")
        .join("sessoes")
}

/// Atende o editor no stdin/stdout até ele fechar.
pub async fn acp(base: &str, bot: &str) -> Result<()> {
    let motor = MotorGateway::novo(base, bot, pasta_sessoes())?;
    servir(Arc::new(motor), tokio::io::stdin(), tokio::io::stdout()).await;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::extract::{Path, State};

    #[test]
    fn raciocinio_nao_vira_resposta() {
        let m = json!({"papel": "assistente", "partes": [
            {"tipo": "raciocinio", "texto": "Okay, the user wants 144."},
            {"tipo": "texto", "texto": "144"}
        ]});
        assert_eq!(texto_das_partes(&m), "144");
        assert_eq!(raciocinio_das_partes(&m), "Okay, the user wants 144.");
        // Parte sem tipo conta como texto.
        assert_eq!(
            texto_das_partes(&json!({"partes": [{"texto": "oi"}]})),
            "oi"
        );
    }
    use axum::routing::{get, post};
    use axum::{Json, Router};
    use zylos_acp::cliente::{opcao_por_tipo, Anfitriao, ClienteAcp};

    #[derive(Default)]
    struct Falso {
        tarefas: Mutex<Vec<String>>,
        decisoes: Mutex<Vec<Value>>,
        consultas: Mutex<u32>,
    }

    type St = Arc<Falso>;

    async fn executar(State(f): State<St>, Json(c): Json<Value>) -> Json<Value> {
        f.tarefas
            .lock()
            .unwrap()
            .push(c["tarefa"].as_str().unwrap().to_string());
        *f.consultas.lock().unwrap() = 0;
        Json(json!({"execucao_id": "e1"}))
    }

    async fn execucao(State(f): State<St>, Path(_id): Path<String>) -> Json<Value> {
        let decidida = !f.decisoes.lock().unwrap().is_empty();
        let n = {
            let mut c = f.consultas.lock().unwrap();
            *c += 1;
            *c
        };
        let chamar = json!({"papel": "assistente", "partes": [{"tipo": "texto", "texto": "Vou escrever."}],
            "chamadas": [{"id": "c1", "nome": "arquivos.escrever", "argumentos": {"caminho": "nota.txt", "conteudo": "oi\n"}}]});
        if !decidida || n < 2 {
            return Json(
                json!({"id": "e1", "estado": "aguardando_aprovacao", "atualizada_em": "t1",
                "mensagens": [chamar], "pendentes": [{"id": "c1", "nome": "arquivos.escrever", "argumentos": {"caminho": "nota.txt", "conteudo": "oi\n"}}]}),
            );
        }
        Json(
            json!({"id": "e1", "estado": "concluida", "resposta": "Escrevi nota.txt.", "atualizada_em": "t2",
            "mensagens": [chamar,
                {"papel": "resultado_ferramenta", "id_chamada": "c1", "partes": [{"tipo": "texto", "texto": "ok"}], "erro": false},
                {"papel": "assistente", "partes": [{"tipo": "texto", "texto": "Escrevi nota.txt."}], "chamadas": []}],
            "pendentes": []}),
        )
    }

    async fn aprovacoes() -> Json<Value> {
        Json(
            json!({"aprovacoes": [{"id": "ap1", "execucao_id": "e1", "tool_name": "arquivos.escrever"},
                                   {"id": "outra", "execucao_id": "e9", "tool_name": "x"}]}),
        )
    }

    async fn decidir(
        State(f): State<St>,
        Path(id): Path<String>,
        Json(c): Json<Value>,
    ) -> Json<Value> {
        assert_eq!(id, "ap1");
        f.decisoes.lock().unwrap().push(c);
        Json(json!({}))
    }

    async fn bots() -> Json<Value> {
        Json(json!({"bots": [{"nome": "programador"}]}))
    }

    struct Editor {
        atualizacoes: Mutex<Vec<Value>>,
        permissoes: Mutex<Vec<Value>>,
    }

    #[async_trait]
    impl Anfitriao for Editor {
        fn capacidades(&self) -> Value {
            json!({"fs": {"readTextFile": false, "writeTextFile": false}, "terminal": false})
        }
        fn atualizacao(&self, _s: &str, u: &Value) {
            self.atualizacoes.lock().unwrap().push(u.clone());
        }
        async fn permissao(&self, _s: &str, t: &Value, o: &[Value]) -> Option<String> {
            self.permissoes.lock().unwrap().push(t.clone());
            opcao_por_tipo(o, &["allow_always"])
        }
    }

    #[tokio::test]
    async fn bot_no_editor_pede_permissao_e_guarda_a_conversa() {
        let f: St = Arc::new(Falso::default());
        let app = Router::new()
            .route("/api/v1/bots", get(bots))
            .route("/api/v1/bots/:nome/executar", post(executar))
            .route("/api/v1/execucoes/:id", get(execucao))
            .route("/api/v1/aprovacoes", get(aprovacoes))
            .route("/api/v1/aprovacoes/:id/decidir", post(decidir))
            .with_state(f.clone());
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });

        let pasta = tempfile::tempdir().unwrap();
        let motor = Arc::new(
            MotorGateway::novo(&base, "programador", pasta.path().join("sessoes"))
                .unwrap()
                .com_intervalo(Duration::from_millis(20)),
        );
        let (a, b) = tokio::io::duplex(1 << 16);
        let (la, ea) = tokio::io::split(a);
        let (lb, eb) = tokio::io::split(b);
        tokio::spawn(servir(motor.clone(), la, ea));
        let editor = Arc::new(Editor {
            atualizacoes: Mutex::new(vec![]),
            permissoes: Mutex::new(vec![]),
        });
        let cli = ClienteAcp::conectar(lb, eb, editor.clone()).await.unwrap();
        assert_eq!(cli.info["agentInfo"]["title"], "zylos (programador)");
        let (sid, _) = cli.nova_sessao(pasta.path(), vec![]).await.unwrap();
        let fim = cli
            .prompt(
                &sid,
                vec![json!({"type": "text", "text": "escreva a nota"})],
            )
            .await
            .unwrap();
        assert_eq!(fim, MotivoFim::Fim);

        // A permissão foi pedida ao editor e virou a decisão canônica com a regra lembrada.
        let p = editor.permissoes.lock().unwrap().clone();
        assert_eq!(p.len(), 1);
        assert_eq!(p[0]["kind"], "edit");
        let d = f.decisoes.lock().unwrap().clone();
        assert_eq!(d[0]["decisao"], "aprovar");
        assert_eq!(d[0]["lembrar"], "bot");
        assert!(
            d[0]["motivo"].as_str().unwrap().contains("acp:zylos"),
            "{d:?}"
        );

        tokio::time::sleep(Duration::from_millis(50)).await;
        let u = editor.atualizacoes.lock().unwrap().clone();
        let tipos: Vec<&str> = u
            .iter()
            .filter_map(|x| x["sessionUpdate"].as_str())
            .collect();
        assert!(
            tipos.contains(&"tool_call") && tipos.contains(&"tool_call_update"),
            "{tipos:?}"
        );
        let diff = u
            .iter()
            .find(|x| x["sessionUpdate"] == "tool_call_update")
            .unwrap();
        assert_eq!(diff["content"][1]["type"], "diff");
        let textos: String = u
            .iter()
            .filter(|x| x["sessionUpdate"] == "agent_message_chunk")
            .filter_map(|x| x["content"]["text"].as_str())
            .collect();
        // A resposta final não sai repetida.
        assert_eq!(textos.matches("Escrevi nota.txt.").count(), 1, "{textos}");

        // Segunda pergunta leva a conversa anterior.
        cli.prompt(&sid, vec![json!({"type": "text", "text": "e agora?"})])
            .await
            .unwrap();
        let t = f.tarefas.lock().unwrap().clone();
        assert!(
            t[1].contains("Pessoa: escreva a nota") && t[1].contains("Você: Escrevi nota.txt."),
            "{}",
            t[1]
        );

        // session/load reabre pelo arquivo.
        assert!(pasta
            .path()
            .join("sessoes")
            .join(format!("{sid}.json"))
            .is_file());
        cli.carregar_sessao(&sid, pasta.path(), vec![])
            .await
            .unwrap();
    }

    /// Duas chamadas pendentes numa aprovação canônica só (`tool_name` "a, b"): o editor
    /// decide o lote uma vez, vendo as duas, e a recusa vale para o lote inteiro.
    #[tokio::test]
    async fn lote_de_chamadas_e_decidido_uma_vez() {
        #[derive(Default)]
        struct Lote {
            decisoes: Mutex<Vec<(String, Value)>>,
        }
        type L = Arc<Lote>;
        async fn executar(Json(_c): Json<Value>) -> Json<Value> {
            Json(json!({"execucao_id": "e2"}))
        }
        async fn execucao(State(f): State<L>, Path(_id): Path<String>) -> Json<Value> {
            if f.decisoes.lock().unwrap().is_empty() {
                let pend = json!([
                    {"id": "c1", "nome": "arquivos.escrever", "argumentos": {"caminho": "a.txt", "conteudo": "1"}},
                    {"id": "c2", "nome": "shell.executar", "argumentos": {"comando": "rm -rf x"}}]);
                return Json(json!({"id": "e2", "estado": "aguardando_aprovacao",
                    "mensagens": [], "pendentes": pend}));
            }
            Json(
                json!({"id": "e2", "estado": "concluida", "resposta": "Não fiz.",
                "mensagens": [{"papel": "assistente", "partes": [{"tipo": "texto", "texto": "Não fiz."}], "chamadas": []}],
                "pendentes": []}),
            )
        }
        async fn aprovacoes() -> Json<Value> {
            Json(json!({"aprovacoes": [
                {"id": "lote1", "execucao_id": "e2", "tool_name": "arquivos.escrever, shell.executar"}]}))
        }
        async fn decidir(
            State(f): State<L>,
            Path(id): Path<String>,
            Json(c): Json<Value>,
        ) -> Json<Value> {
            f.decisoes.lock().unwrap().push((id, c));
            Json(json!({}))
        }
        struct Recusa(Mutex<Vec<Value>>);
        #[async_trait]
        impl Anfitriao for Recusa {
            fn capacidades(&self) -> Value {
                json!({})
            }
            fn atualizacao(&self, _s: &str, _u: &Value) {}
            async fn permissao(&self, _s: &str, t: &Value, o: &[Value]) -> Option<String> {
                self.0.lock().unwrap().push(t.clone());
                opcao_por_tipo(o, &["reject_once"])
            }
        }

        let f: L = Arc::default();
        let app = Router::new()
            .route("/api/v1/bots", get(bots))
            .route("/api/v1/bots/:nome/executar", post(executar))
            .route("/api/v1/execucoes/:id", get(execucao))
            .route("/api/v1/aprovacoes", get(aprovacoes))
            .route("/api/v1/aprovacoes/:id/decidir", post(decidir))
            .with_state(f.clone());
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        let pasta = tempfile::tempdir().unwrap();
        let motor = Arc::new(
            MotorGateway::novo(&base, "programador", pasta.path().join("sessoes"))
                .unwrap()
                .com_intervalo(Duration::from_millis(20)),
        );
        let (a, b) = tokio::io::duplex(1 << 16);
        let (la, ea) = tokio::io::split(a);
        let (lb, eb) = tokio::io::split(b);
        tokio::spawn(servir(motor, la, ea));
        let editor = Arc::new(Recusa(Mutex::new(vec![])));
        let cli = ClienteAcp::conectar(lb, eb, editor.clone()).await.unwrap();
        let (sid, _) = cli.nova_sessao(pasta.path(), vec![]).await.unwrap();
        cli.prompt(&sid, vec![json!({"type": "text", "text": "faça"})])
            .await
            .unwrap();

        let p = editor.0.lock().unwrap().clone();
        assert_eq!(p.len(), 1, "o lote é uma pergunta só: {p:?}");
        let titulo = p[0]["title"].as_str().unwrap();
        assert!(
            titulo.contains("arquivos.escrever") && titulo.contains("shell.executar"),
            "{titulo}"
        );
        assert_eq!(p[0]["rawInput"].as_array().unwrap().len(), 2);
        let d = f.decisoes.lock().unwrap().clone();
        assert_eq!(d.len(), 1, "{d:?}");
        assert_eq!(d[0].0, "lote1");
        assert_eq!(d[0].1["decisao"], "negar");
    }

    #[test]
    fn tipos_das_ferramentas() {
        assert_eq!(tipo_da_ferramenta("arquivos.escrever"), "edit");
        assert_eq!(tipo_da_ferramenta("arquivos.ler"), "read");
        assert_eq!(tipo_da_ferramenta("codigo.executar"), "execute");
        assert_eq!(tipo_da_ferramenta("web.buscar"), "search");
        assert_eq!(tipo_da_ferramenta("web.ler"), "fetch");
        assert_eq!(tipo_da_ferramenta("arquivos.apagar"), "delete");
        assert_eq!(tipo_da_ferramenta("slack.enviar"), "other");
    }
}
