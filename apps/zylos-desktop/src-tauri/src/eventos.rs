//! Ouve o gateway (F19.B2): uma conexão SSE com `GET /api/v1/eventos/painel`, com reconexão
//! automática, que mantém o [`Painel`] (pendências e execuções rodando) e repassa cada mudança
//! para a bandeja e as notificações.
//!
//! O gateway manda um `resumo` completo a cada conexão, então uma reconexão sempre corrige a
//! contagem mesmo que eventos tenham se perdido no meio.

use std::sync::{Arc, RwLock};
use std::time::Duration;

use futures_util::StreamExt;
use serde::Deserialize;
use serde_json::Value;
use tokio::sync::broadcast;

/// Uma chamada esperando uma pessoa (o mesmo formato do gateway).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Pendencia {
    pub execucao_id: String,
    pub bot: String,
    pub ferramenta: String,
    /// `aprovacao` ou `pergunta`.
    pub tipo: String,
    #[serde(default)]
    pub alto_risco: bool,
    #[serde(default)]
    pub resumo: String,
    #[serde(default)]
    pub pergunta: Option<String>,
}

/// Um projeto com algo esperando a pessoa (F31).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ProjetoEsperando {
    pub nome: String,
    #[serde(default)]
    pub precisa_de_voce: usize,
    #[serde(default)]
    pub cartoes: usize,
}

impl ProjetoEsperando {
    pub fn total(&self) -> usize {
        self.precisa_de_voce + self.cartoes
    }
}

/// O que o desktop sabe agora.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Painel {
    /// Da mais antiga para a mais nova.
    pub pendencias: Vec<Pendencia>,
    pub trabalhando: usize,
    pub conectado: bool,
    /// Projetos com conversas que precisam da pessoa ou cartões abertos.
    pub projetos: Vec<ProjetoEsperando>,
}

/// Estado do ícone da bandeja.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icone {
    Ok,
    Trabalhando,
    PrecisaDeVoce,
}

impl Painel {
    pub fn icone(&self) -> Icone {
        if !self.pendencias.is_empty() || !self.projetos.is_empty() {
            Icone::PrecisaDeVoce
        } else if self.trabalhando > 0 {
            Icone::Trabalhando
        } else {
            Icone::Ok
        }
    }

    /// Texto da dica do ícone.
    pub fn dica(&self) -> String {
        if !self.conectado {
            return "Zylos: sem conexão com o gateway".into();
        }
        let projetos: usize = self.projetos.iter().map(ProjetoEsperando::total).sum();
        if self.pendencias.is_empty() && projetos > 0 {
            return match projetos {
                1 => "Zylos: 1 decisão de projeto esperando você".into(),
                n => format!("Zylos: {n} decisões de projeto esperando você"),
            };
        }
        match self.pendencias.len() {
            0 if self.trabalhando > 0 => format!(
                "Zylos: {} {} trabalhando",
                self.trabalhando,
                if self.trabalhando == 1 {
                    "agente"
                } else {
                    "agentes"
                }
            ),
            0 => "Zylos: tudo em dia".into(),
            1 => "Zylos: 1 pedido esperando você".into(),
            n => format!("Zylos: {n} pedidos esperando você"),
        }
    }

    /// As 5 pendências mais recentes (para o submenu).
    pub fn recentes(&self) -> Vec<&Pendencia> {
        self.pendencias.iter().rev().take(5).collect()
    }

    /// Aplica um evento do gateway. Devolve o que a pessoa deve ficar sabendo (notificação).
    pub fn aplicar(&mut self, v: &Value) -> Option<Mudanca> {
        match v["tipo"].as_str()? {
            "resumo" => {
                self.pendencias =
                    serde_json::from_value(v["pendencias"].clone()).unwrap_or_default();
                self.trabalhando = v["trabalhando"].as_u64().unwrap_or(0) as usize;
                self.projetos = serde_json::from_value(v["projetos"].clone()).unwrap_or_default();
                None
            }
            "projetos" => {
                let novos: Vec<ProjetoEsperando> =
                    serde_json::from_value(v["projetos"].clone()).unwrap_or_default();
                // Avisa do primeiro projeto que passou a esperar mais do que antes.
                let cresceu = novos.iter().find(|n| {
                    self.projetos
                        .iter()
                        .find(|a| a.nome == n.nome)
                        .is_none_or(|a| n.total() > a.total())
                });
                let m = cresceu.map(|p| Mudanca::ProjetoPrecisa {
                    nome: p.nome.clone(),
                    total: p.total(),
                });
                self.projetos = novos;
                m
            }
            "pendencia_criada" => {
                let p: Pendencia = serde_json::from_value(v["pendencia"].clone()).ok()?;
                if self.pendencias.contains(&p) {
                    return None;
                }
                self.pendencias.push(p.clone());
                Some(Mudanca::NovaPendencia(p))
            }
            "pendencia_resolvida" => {
                let id = v["execucao_id"].as_str()?;
                self.pendencias.retain(|p| p.execucao_id != id);
                None
            }
            "atividade" => {
                self.trabalhando = v["trabalhando"].as_u64().unwrap_or(0) as usize;
                None
            }
            "execucao_concluida" => Some(Mudanca::Concluida {
                execucao_id: v["execucao_id"].as_str()?.to_string(),
                bot: v["bot"].as_str().unwrap_or("?").to_string(),
                duracao_s: v["duracao_s"].as_i64().unwrap_or(0),
            }),
            "execucao_falhou" => Some(Mudanca::Falhou {
                execucao_id: v["execucao_id"].as_str()?.to_string(),
                bot: v["bot"].as_str().unwrap_or("?").to_string(),
                erro: v["erro"].as_str().map(str::to_string),
            }),
            _ => None,
        }
    }
}

/// Algo que pode virar notificação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mudanca {
    NovaPendencia(Pendencia),
    /// Um projeto passou a esperar mais decisões da pessoa.
    ProjetoPrecisa {
        nome: String,
        total: usize,
    },
    Concluida {
        execucao_id: String,
        bot: String,
        duracao_s: i64,
    },
    Falhou {
        execucao_id: String,
        bot: String,
        erro: Option<String>,
    },
}

/// Leitor de SSE: junta os pedaços que chegam e devolve o `data:` de cada evento completo.
#[derive(Default)]
pub struct LeitorSse {
    buffer: String,
    dados: Vec<String>,
}

impl LeitorSse {
    pub fn alimentar(&mut self, pedaco: &str) -> Vec<String> {
        self.buffer.push_str(&pedaco.replace("\r\n", "\n"));
        let mut prontos = Vec::new();
        while let Some(fim) = self.buffer.find('\n') {
            let linha: String = self.buffer.drain(..=fim).collect();
            let linha = linha.trim_end_matches('\n');
            if linha.is_empty() {
                if !self.dados.is_empty() {
                    prontos.push(self.dados.join("\n"));
                    self.dados.clear();
                }
            } else if let Some(d) = linha.strip_prefix("data:") {
                self.dados
                    .push(d.strip_prefix(' ').unwrap_or(d).to_string());
            }
            // `event:`, `id:`, `retry:` e comentários (`:`) não mudam nada aqui: o tipo vem no JSON.
        }
        prontos
    }
}

/// Conexão com o painel do gateway, compartilhada com a bandeja e os comandos.
pub struct Ouvinte {
    pub painel: RwLock<Painel>,
    mudancas: broadcast::Sender<Option<Mudanca>>,
}

impl Ouvinte {
    pub fn novo() -> Arc<Self> {
        Arc::new(Self {
            painel: RwLock::new(Painel::default()),
            mudancas: broadcast::channel(64).0,
        })
    }

    pub fn painel(&self) -> Painel {
        self.painel
            .read()
            .map(|p| p.clone())
            .unwrap_or_else(|e| e.into_inner().clone())
    }

    /// Cada mudança do painel: `Some` quando há algo para notificar, `None` quando só mudou a
    /// contagem (a bandeja redesenha nos dois casos).
    pub fn assinar(&self) -> broadcast::Receiver<Option<Mudanca>> {
        self.mudancas.subscribe()
    }

    fn com_painel<T>(&self, f: impl FnOnce(&mut Painel) -> T) -> T {
        let mut p = self.painel.write().unwrap_or_else(|e| e.into_inner());
        f(&mut p)
    }

    /// Conecta e fica ouvindo para sempre, reconectando com espera de 1 a 10 s.
    pub fn rodar(
        self: &Arc<Self>,
        http: reqwest::Client,
        url: impl Fn() -> String + Send + 'static,
        token: Option<String>,
    ) {
        let eu = self.clone();
        tauri::async_runtime::spawn(async move {
            let mut espera = 1u64;
            loop {
                let ok = eu.uma_conexao(&http, &url(), token.as_deref()).await;
                eu.com_painel(|p| p.conectado = false);
                let _ = eu.mudancas.send(None);
                espera = if ok { 1 } else { (espera * 2).min(10) };
                tokio::time::sleep(Duration::from_secs(espera)).await;
            }
        });
    }

    /// Uma conexão até cair. `true` se chegou a receber algo.
    async fn uma_conexao(&self, http: &reqwest::Client, base: &str, token: Option<&str>) -> bool {
        let mut req = http
            .get(format!(
                "{}/api/v1/eventos/painel",
                base.trim_end_matches('/')
            ))
            .header("Accept", "text/event-stream")
            // Sem tempo-limite total: a conexão fica aberta; o keep-alive do gateway chega a cada 15 s.
            .timeout(Duration::from_secs(60 * 60 * 24 * 365));
        if let Some(t) = token {
            req = req.bearer_auth(t);
        }
        let Ok(resp) = req.send().await else {
            return false;
        };
        if !resp.status().is_success() {
            tracing::warn!("painel de eventos respondeu {}", resp.status());
            return false;
        }
        let mut leitor = LeitorSse::default();
        let mut fluxo = resp.bytes_stream();
        let mut recebeu = false;
        loop {
            // Mais de 45 s sem nada (nem keep-alive): conexão morta.
            let pedaco = match tokio::time::timeout(Duration::from_secs(45), fluxo.next()).await {
                Ok(Some(Ok(b))) => b,
                _ => return recebeu,
            };
            for dados in leitor.alimentar(&String::from_utf8_lossy(&pedaco)) {
                let Ok(v) = serde_json::from_str::<Value>(&dados) else {
                    continue;
                };
                recebeu = true;
                let m = self.com_painel(|p| {
                    p.conectado = true;
                    p.aplicar(&v)
                });
                let _ = self.mudancas.send(m);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn pend(id: &str, risco: bool) -> Value {
        json!({"execucao_id": id, "bot": "pesquisador", "ferramenta": "integracoes.slack.enviar",
               "tipo": "aprovacao", "alto_risco": risco, "resumo": "{\"canal\":\"#vendas\"}", "pergunta": null})
    }

    #[test]
    fn leitor_sse_junta_pedacos_e_ignora_comentarios() {
        let mut l = LeitorSse::default();
        assert!(l
            .alimentar(": keep-alive\n\nevent: resumo\nid: 1\nda")
            .is_empty());
        let r = l.alimentar("ta: {\"tipo\":\"resumo\"}\r\n\r\ndata: a\ndata: b\n\n");
        assert_eq!(
            r,
            vec![r#"{"tipo":"resumo"}"#.to_string(), "a\nb".to_string()]
        );
    }

    #[test]
    fn painel_conta_pendencias_e_escolhe_icone() {
        let mut p = Painel {
            conectado: true,
            ..Default::default()
        };
        assert_eq!(p.icone(), Icone::Ok);
        assert_eq!(p.dica(), "Zylos: tudo em dia");
        p.aplicar(&json!({"tipo": "resumo", "pendencias": [], "trabalhando": 2}));
        assert_eq!(p.icone(), Icone::Trabalhando);
        assert_eq!(p.dica(), "Zylos: 2 agentes trabalhando");

        let m = p.aplicar(&json!({"tipo": "pendencia_criada", "pendencia": pend("a", true)}));
        assert!(matches!(m, Some(Mudanca::NovaPendencia(ref x)) if x.alto_risco));
        // Repetido não duplica nem notifica de novo.
        assert_eq!(
            p.aplicar(&json!({"tipo": "pendencia_criada", "pendencia": pend("a", true)})),
            None
        );
        p.aplicar(&json!({"tipo": "pendencia_criada", "pendencia": pend("b", false)}));
        assert_eq!(p.icone(), Icone::PrecisaDeVoce);
        assert_eq!(p.dica(), "Zylos: 2 pedidos esperando você");
        assert_eq!(p.recentes()[0].execucao_id, "b");

        p.aplicar(&json!({"tipo": "pendencia_resolvida", "execucao_id": "a"}));
        p.aplicar(&json!({"tipo": "pendencia_resolvida", "execucao_id": "b"}));
        p.aplicar(&json!({"tipo": "atividade", "trabalhando": 0}));
        assert_eq!(p.icone(), Icone::Ok);

        let m = p.aplicar(
            &json!({"tipo": "execucao_falhou", "execucao_id": "c", "bot": "x", "erro": "401"}),
        );
        assert_eq!(
            m,
            Some(Mudanca::Falhou {
                execucao_id: "c".into(),
                bot: "x".into(),
                erro: Some("401".into())
            })
        );
        // Um resumo novo (reconexão) substitui tudo.
        p.aplicar(&json!({"tipo": "resumo", "pendencias": [pend("z", false)], "trabalhando": 0}));
        assert_eq!(p.pendencias.len(), 1);
    }

    #[test]
    fn projetos_esperando_acendem_o_icone_e_avisam_quando_crescem() {
        let mut p = Painel {
            conectado: true,
            ..Default::default()
        };
        p.aplicar(
            &json!({"tipo": "resumo", "pendencias": [], "trabalhando": 0,
            "projetos": [{"nome": "site", "precisa_de_voce": 1, "cartoes": 0}]}),
        );
        assert_eq!(p.icone(), Icone::PrecisaDeVoce);
        assert_eq!(p.dica(), "Zylos: 1 decisão de projeto esperando você");
        // Mesmo total: sem aviso novo.
        assert_eq!(
            p.aplicar(&json!({"tipo": "projetos",
                "projetos": [{"nome": "site", "precisa_de_voce": 1, "cartoes": 0}]})),
            None
        );
        let m = p.aplicar(&json!({"tipo": "projetos",
            "projetos": [{"nome": "site", "precisa_de_voce": 1, "cartoes": 2}]}));
        assert_eq!(
            m,
            Some(Mudanca::ProjetoPrecisa {
                nome: "site".into(),
                total: 3
            })
        );
        assert_eq!(p.dica(), "Zylos: 3 decisões de projeto esperando você");
        // Diminuiu ou sumiu: nada a avisar.
        assert_eq!(
            p.aplicar(&json!({"tipo": "projetos", "projetos": []})),
            None
        );
        assert_eq!(p.icone(), Icone::Ok);
    }

    #[test]
    fn sem_conexao_diz_na_dica() {
        assert_eq!(Painel::default().dica(), "Zylos: sem conexão com o gateway");
    }
}
