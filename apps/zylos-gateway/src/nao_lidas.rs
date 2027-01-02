//! F61.3: resposta "não lida" em todos os canais.
//!
//! Quando uma execução de primeiro nível termina (concluída ou com falha), o resultado entra
//! aqui como não lido e fica até a pessoa abrir: no cockpit ou no celular (abrir a execução,
//! `GET /api/v1/execucoes/:id`, ou `POST /api/v1/nao_lidas/:id/lida`) ou no Telegram (botão
//! "✓ Lida"). `GET /api/v1/nao_lidas` lista o que falta ler: quem ficou desligado vê ao voltar.
//!
//! O Telegram também recebe de novo o que não chegou: se a conversa pediu pelo Telegram e a
//! resposta não saiu (rede caída, Telegram fora) ou a execução passou do tempo de espera do
//! canal ("ainda estou trabalhando"), o entregador tenta outra vez, com intervalo crescente,
//! por até um dia.
//!
//! O registro fica na memória (lido do arquivo no primeiro uso) e é gravado em
//! `nao_lidas.json` na pasta de dados a cada mudança. Um gateway por pasta de dados.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::execucoes_api::ExecucoesState;
use crate::identidade::Identidade;

const ARQUIVO: &str = "nao_lidas.json";
/// Mais que isso, as mais antigas saem (o cockpit ainda tem o histórico).
const MAXIMO: usize = 500;
/// Até quando o entregador insiste num canal.
const DESISTE_EM_S: i64 = 24 * 3600;
/// Anotação de canal de uma execução que nunca terminou bem (cancelada, por exemplo).
const ANOTACAO_SOLTA_S: i64 = 7 * 24 * 3600;
const TAREFA_MAX: usize = 120;
const TEXTO_MAX: usize = 3500;

/// Para onde o resultado ainda precisa ir.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entrega {
    pub canal: String,
    pub conversa: String,
    pub entregue: bool,
    pub tentativas: u32,
    /// Próxima tentativa do entregador (segundos Unix).
    pub proxima: i64,
}

/// Um resultado não lido. `pronta = false` é só a anotação do canal, feita antes de a
/// execução terminar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub tenant: String,
    pub dono: String,
    pub bot: String,
    pub tarefa: String,
    /// `concluida` ou `falhou`.
    pub estado: String,
    pub texto: String,
    pub fim: i64,
    pub pronta: bool,
    #[serde(default)]
    pub canal: Option<Entrega>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Registro {
    pub itens: HashMap<String, Item>,
}

fn cortar(s: &str, n: usize) -> String {
    let s = s.trim();
    match s.char_indices().nth(n) {
        Some((i, _)) => format!("{}…", &s[..i]),
        None => s.to_string(),
    }
}

/// O item de uma execução que terminou, ou `None` se não entra (subexecução, conversa
/// temporária, cancelada, ainda rodando).
pub fn item_de(e: &zylos_agente::Execucao) -> Option<Item> {
    use zylos_agente::tipos::EstadoExecucao;
    if e.pai_id.is_some() || e.escolha.temporaria {
        return None;
    }
    let (estado, texto) = match e.estado {
        EstadoExecucao::Concluida => ("concluida", e.resposta.clone().unwrap_or_default()),
        EstadoExecucao::Falhou => (
            "falhou",
            match e.resposta.as_deref() {
                Some(r) if r.starts_with("Não terminei") => r.to_string(),
                _ => format!(
                    "Não deu: {}",
                    e.erro.clone().unwrap_or_else(|| "sem detalhe".into())
                ),
            },
        ),
        _ => return None,
    };
    Some(Item {
        tenant: e.tenant.clone(),
        dono: e.dono.clone(),
        bot: e.bot.clone(),
        tarefa: cortar(&e.tarefa, TAREFA_MAX),
        estado: estado.into(),
        texto: cortar(&texto, TEXTO_MAX),
        fim: e.atualizada_em.timestamp(),
        pronta: true,
        canal: None,
    })
}

impl Registro {
    /// Arquivo ilegível vira registro vazio, com aviso: perder a marca é melhor que travar.
    fn ler(caminho: &std::path::Path) -> Registro {
        let Ok(b) = std::fs::read(caminho) else {
            return Registro::default();
        };
        serde_json::from_slice(&b).unwrap_or_else(|e| {
            tracing::warn!(erro = %e, "nao_lidas.json ilegível; começa sem não lidas");
            Registro::default()
        })
    }

    fn podar(&mut self, agora: i64) {
        self.itens
            .retain(|_, i| i.pronta || i.fim > agora - ANOTACAO_SOLTA_S);
        if self.itens.len() > MAXIMO {
            let mut fins: Vec<i64> = self.itens.values().map(|i| i.fim).collect();
            fins.sort_unstable();
            let corte = fins[fins.len() - MAXIMO];
            self.itens.retain(|_, i| i.fim >= corte);
        }
    }

    fn gravar(&mut self, caminho: &std::path::Path, agora: i64) {
        self.podar(agora);
        let r = (|| -> Result<(), String> {
            if let Some(p) = caminho.parent() {
                std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
            }
            let tmp = caminho.with_extension("json.tmp");
            let txt = serde_json::to_vec(self).map_err(|e| e.to_string())?;
            std::fs::write(&tmp, txt).map_err(|e| e.to_string())?;
            std::fs::rename(&tmp, caminho).map_err(|e| e.to_string())
        })();
        if let Err(e) = r {
            tracing::warn!(erro = %e, "não gravou nao_lidas.json");
        }
    }

    /// A execução terminou. Mantém o canal anotado antes (e se já foi entregue).
    pub fn registrar(&mut self, id: &str, mut item: Item) {
        if let Some(antes) = self.itens.remove(id) {
            item.canal = antes.canal;
        }
        self.itens.insert(id.to_string(), item);
    }

    /// A conversa `canal:conversa` espera este resultado. A primeira tentativa do entregador
    /// fica para daqui a dois minutos: quem anotou costuma mandar na hora.
    /// Uma anotação já entregue nesta mesma conversa fica como está (não manda de novo).
    pub fn anotar_canal(&mut self, id: &str, canal: &str, conversa: &str, agora: i64) {
        let item = self.itens.entry(id.to_string()).or_insert_with(|| Item {
            tenant: String::new(),
            dono: String::new(),
            bot: String::new(),
            tarefa: String::new(),
            estado: String::new(),
            texto: String::new(),
            fim: agora,
            pronta: false,
            canal: None,
        });
        if item
            .canal
            .as_ref()
            .is_some_and(|c| c.entregue && c.canal == canal && c.conversa == conversa)
        {
            return;
        }
        item.canal = Some(Entrega {
            canal: canal.into(),
            conversa: conversa.into(),
            entregue: false,
            tentativas: 0,
            proxima: agora + 120,
        });
    }

    /// A anotação ainda sem nenhuma tentativa desta conversa (a resposta que sai agora). Fica
    /// "em voo": o entregador só tenta depois de cinco minutos, para não mandar junto.
    pub fn a_entregar_na_conversa(
        &mut self,
        canal: &str,
        conversa: &str,
        agora: i64,
    ) -> Option<String> {
        let id = self
            .itens
            .iter()
            .filter(|(_, i)| {
                i.canal.as_ref().is_some_and(|c| {
                    c.canal == canal && c.conversa == conversa && !c.entregue && c.tentativas == 0
                })
            })
            .max_by_key(|(_, i)| i.fim)
            .map(|(id, _)| id.clone())?;
        if let Some(c) = self.itens.get_mut(&id).and_then(|i| i.canal.as_mut()) {
            c.proxima = c.proxima.max(agora + 300);
        }
        Some(id)
    }

    pub fn entregue(&mut self, id: &str) {
        if let Some(c) = self.itens.get_mut(id).and_then(|i| i.canal.as_mut()) {
            c.entregue = true;
        }
    }

    /// Não chegou: tenta de novo em 1, 2, 4… minutos, no máximo uma hora.
    pub fn falhou_entrega(&mut self, id: &str, agora: i64) {
        if let Some(c) = self.itens.get_mut(id).and_then(|i| i.canal.as_mut()) {
            c.tentativas = c.tentativas.saturating_add(1);
            let espera = 60i64.saturating_mul(1 << c.tentativas.min(6)).min(3600);
            c.proxima = agora + espera;
        }
    }

    /// O que o entregador do `canal` manda agora: prontas, não entregues, na hora e com
    /// menos de um dia.
    pub fn para_entregar(&self, canal: &str, agora: i64) -> Vec<(String, Item)> {
        self.para_entregar_onde(|c| c == canal, agora)
    }

    /// Como [`Self::para_entregar`], para os canais que `canal_ok` aceita.
    pub fn para_entregar_onde(
        &self,
        canal_ok: impl Fn(&str) -> bool,
        agora: i64,
    ) -> Vec<(String, Item)> {
        let mut v: Vec<(String, Item)> = self
            .itens
            .iter()
            .filter(|(_, i)| {
                i.pronta
                    && i.fim > agora - DESISTE_EM_S
                    && i.canal
                        .as_ref()
                        .is_some_and(|c| canal_ok(&c.canal) && !c.entregue && c.proxima <= agora)
            })
            .map(|(id, i)| (id.clone(), i.clone()))
            .collect();
        v.sort_by_key(|(_, i)| i.fim);
        v
    }

    /// 101.4: prontas nas últimas 24 horas que, depois de 15 minutos, ainda não chegaram ao canal.
    pub fn nao_entregues(&self, agora: i64) -> usize {
        self.itens
            .values()
            .filter(|i| {
                i.pronta
                    && (900..=DESISTE_EM_S).contains(&(agora - i.fim))
                    && i.canal.as_ref().is_some_and(|c| !c.entregue)
            })
            .count()
    }

    /// As não lidas da pessoa, mais novas primeiro.
    pub fn da_pessoa(&self, tenant: &str, dono: &str) -> Vec<(String, Item)> {
        let mut v: Vec<(String, Item)> = self
            .itens
            .iter()
            .filter(|(_, i)| i.pronta && i.tenant == tenant && i.dono == dono)
            .map(|(id, i)| (id.clone(), i.clone()))
            .collect();
        v.sort_by_key(|(_, i)| std::cmp::Reverse(i.fim));
        v
    }

    /// Marca como lida se é da pessoa. `true` se saiu daqui.
    pub fn lida(&mut self, id: &str, tenant: &str, dono: &str) -> bool {
        let dela = self
            .itens
            .get(id)
            .is_some_and(|i| i.pronta && i.tenant == tenant && i.dono == dono);
        dela && self.itens.remove(id).is_some()
    }

    /// Marca como lida pelo botão: só na conversa que recebeu e por quem está vinculado à
    /// dona (num grupo, outra pessoa não tira a marca).
    pub fn lida_na_conversa(
        &mut self,
        id: &str,
        canal: &str,
        conversa: &str,
        tenant: &str,
        dono: &str,
    ) -> bool {
        let daqui = self.itens.get(id).is_some_and(|i| {
            i.tenant == tenant
                && i.dono == dono
                && i.canal
                    .as_ref()
                    .is_some_and(|c| c.canal == canal && c.conversa == conversa)
        });
        daqui && self.itens.remove(id).is_some()
    }
}

static REGISTRO: OnceLock<Mutex<Registro>> = OnceLock::new();

/// Mexe no registro; `gravar` diz se mudou (grava o arquivo).
fn com_registro<R>(gravar: bool, f: impl FnOnce(&mut Registro) -> R) -> R {
    let caminho = crate::dados::caminho(ARQUIVO);
    let m = REGISTRO.get_or_init(|| Mutex::new(Registro::ler(&caminho)));
    let mut r = m.lock().unwrap_or_else(|e| e.into_inner());
    let out = f(&mut r);
    if gravar {
        r.gravar(&caminho, chrono::Utc::now().timestamp());
    }
    out
}

fn agora() -> i64 {
    chrono::Utc::now().timestamp()
}

pub fn nao_entregues() -> usize {
    com_registro(false, |r| r.nao_entregues(agora()))
}

/// Chamado quando uma execução termina.
pub fn registrar(e: &zylos_agente::Execucao) {
    if let Some(item) = item_de(e) {
        com_registro(true, |r| r.registrar(&e.id, item));
    }
}

pub fn anotar_canal(id: &str, canal: &str, conversa: &str) {
    com_registro(true, |r| r.anotar_canal(id, canal, conversa, agora()));
}

pub fn a_entregar_na_conversa(canal: &str, conversa: &str) -> Option<String> {
    com_registro(true, |r| r.a_entregar_na_conversa(canal, conversa, agora()))
}

/// Resultado de uma tentativa de entrega.
pub fn entrega(id: &str, chegou: bool) {
    com_registro(true, |r| {
        if chegou {
            r.entregue(id)
        } else {
            r.falhou_entrega(id, agora())
        }
    });
}

pub fn para_entregar(canal: &str) -> Vec<(String, Item)> {
    com_registro(false, |r| r.para_entregar(canal, agora()))
}

/// Os prontos para entregar nos canais fora do Telegram (Discord e webhook).
pub fn para_entregar_fora_do_telegram() -> Vec<(String, Item)> {
    com_registro(false, |r| {
        r.para_entregar_onde(|c| c != "telegram", agora())
    })
}

/// A pessoa abriu a execução (cockpit ou celular).
pub fn aberta(id: &str, tenant: &str, dono: &str) {
    com_registro(true, |r| r.lida(id, tenant, dono));
}

pub fn lida_na_conversa(id: &str, canal: &str, conversa: &str, tenant: &str, dono: &str) -> bool {
    com_registro(true, |r| {
        r.lida_na_conversa(id, canal, conversa, tenant, dono)
    })
}

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/nao_lidas", get(get_lista))
        .route("/nao_lidas/:id/lida", post(post_lida))
}

/// `GET /api/v1/nao_lidas`: os resultados que a pessoa ainda não abriu.
async fn get_lista(quem: Identidade) -> Response {
    let v: Vec<serde_json::Value> = com_registro(false, |r| r.da_pessoa(&quem.tenant, &quem.dono))
        .into_iter()
        .map(|(id, i)| {
            json!({
                "id": id,
                "bot": i.bot,
                "tarefa": i.tarefa,
                "estado": i.estado,
                "fim": i.fim,
                "resumo": cortar(&i.texto, 200),
            })
        })
        .collect();
    Json(json!({"nao_lidas": v})).into_response()
}

/// `POST /api/v1/nao_lidas/:id/lida`.
async fn post_lida(quem: Identidade, Path(id): Path<String>) -> Response {
    if com_registro(true, |r| r.lida(&id, &quem.tenant, &quem.dono)) {
        StatusCode::NO_CONTENT.into_response()
    } else {
        (
            StatusCode::NOT_FOUND,
            Json(json!({"type": "nao-encontrada", "title": "Não lida não encontrada"})),
        )
            .into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(tenant: &str, dono: &str, fim: i64) -> Item {
        Item {
            tenant: tenant.into(),
            dono: dono.into(),
            bot: "b".into(),
            tarefa: "t".into(),
            estado: "concluida".into(),
            texto: "ok".into(),
            fim,
            pronta: true,
            canal: None,
        }
    }

    #[test]
    fn fora_do_telegram_pega_discord_e_webhook() {
        let mut r = Registro::default();
        for (id, canal) in [("e1", "telegram"), ("e2", "discord"), ("e3", "webhook")] {
            r.registrar(id, item("t", "ana", 10));
            r.anotar_canal(id, canal, "c", 10);
        }
        let ids: Vec<String> = r
            .para_entregar_onde(|c| c != "telegram", 200)
            .into_iter()
            .map(|(id, _)| id)
            .collect();
        assert_eq!(ids.len(), 2);
        assert!(!ids.contains(&"e1".to_string()));
    }

    #[test]
    fn so_a_dona_ve_e_marca_como_lida() {
        let mut r = Registro::default();
        r.registrar("e1", item("t", "ana", 10));
        r.registrar("e2", item("t", "bia", 20));
        assert_eq!(r.da_pessoa("t", "ana").len(), 1);
        assert!(!r.lida("e1", "t", "bia"));
        assert!(!r.lida("e1", "outro", "ana"));
        assert!(r.lida("e1", "t", "ana"));
        assert!(r.da_pessoa("t", "ana").is_empty());
        assert!(!r.lida("e1", "t", "ana"));
    }

    #[test]
    fn anotacao_antes_ou_depois_do_fim_guarda_o_canal() {
        let mut r = Registro::default();
        // Antes: o canal esperou e a execução terminou depois.
        r.anotar_canal("e1", "telegram", "42", 0);
        assert!(
            r.da_pessoa("t", "ana").is_empty(),
            "anotação não é não lida"
        );
        assert!(r.para_entregar("telegram", 1000).is_empty());
        r.registrar("e1", item("t", "ana", 100));
        let v = r.para_entregar("telegram", 1000);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].0, "e1");
        // Depois: terminou e o canal anotou na hora de responder.
        r.registrar("e2", item("t", "ana", 200));
        r.anotar_canal("e2", "telegram", "42", 200);
        assert_eq!(r.itens["e2"].tarefa, "t");
        assert_eq!(
            r.a_entregar_na_conversa("telegram", "42", 200).as_deref(),
            Some("e2")
        );
        // Em voo: o entregador espera quem anotou mandar.
        let tem = |r: &Registro, t| {
            r.para_entregar("telegram", t)
                .iter()
                .any(|(id, _)| id == "e2")
        };
        assert!(!tem(&r, 499));
        assert!(tem(&r, 500));
        // Entregue e anotada de novo na mesma conversa: não volta a mandar.
        r.entregue("e2");
        r.anotar_canal("e2", "telegram", "42", 600);
        assert!(r.itens["e2"].canal.as_ref().unwrap().entregue);
    }

    #[test]
    fn entregue_para_e_falha_tenta_de_novo_com_intervalo() {
        let mut r = Registro::default();
        r.registrar("e1", item("t", "ana", 0));
        r.anotar_canal("e1", "telegram", "42", 0);
        r.falhou_entrega("e1", 0);
        assert!(r.para_entregar("telegram", 119).is_empty());
        assert_eq!(r.para_entregar("telegram", 120).len(), 1);
        r.falhou_entrega("e1", 120);
        assert!(r.para_entregar("telegram", 359).is_empty());
        assert!(r.a_entregar_na_conversa("telegram", "42", 360).is_none());
        r.entregue("e1");
        assert!(r.para_entregar("telegram", 10_000).is_empty());
        // Entregue ainda é não lida até a pessoa abrir.
        assert_eq!(r.da_pessoa("t", "ana").len(), 1);
        // Depois de um dia o entregador desiste.
        r.registrar("e2", item("t", "ana", 0));
        r.anotar_canal("e2", "telegram", "42", 0);
        assert!(r.para_entregar("telegram", DESISTE_EM_S + 1).is_empty());
    }

    #[test]
    fn botao_so_vale_na_conversa_que_recebeu() {
        let mut r = Registro::default();
        r.registrar("e1", item("t", "ana", 0));
        r.anotar_canal("e1", "telegram", "42", 0);
        assert!(!r.lida_na_conversa("e1", "telegram", "43", "t", "ana"));
        assert!(!r.lida_na_conversa("e1", "telegram", "42", "t", "bia"));
        assert!(r.lida_na_conversa("e1", "telegram", "42", "t", "ana"));
        assert!(r.itens.is_empty());
    }

    #[test]
    fn poda_tira_anotacao_solta_e_passa_do_maximo() {
        let mut r = Registro::default();
        r.anotar_canal("solta", "telegram", "42", 0);
        for n in 0..(MAXIMO as i64 + 3) {
            r.registrar(&format!("e{n}"), item("t", "ana", ANOTACAO_SOLTA_S + n));
        }
        r.podar(ANOTACAO_SOLTA_S + 10);
        assert_eq!(r.itens.len(), MAXIMO);
        assert!(!r.itens.contains_key("solta"));
        assert!(!r.itens.contains_key("e0"));
    }

    #[test]
    fn corta_texto_longo_sem_quebrar_caractere() {
        let s = "é".repeat(TAREFA_MAX + 5);
        let c = cortar(&s, TAREFA_MAX);
        assert_eq!(c.chars().count(), TAREFA_MAX + 1);
        assert!(c.ends_with('…'));
    }
}
