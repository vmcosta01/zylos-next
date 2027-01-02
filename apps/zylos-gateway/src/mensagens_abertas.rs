//! 101.2: mensagens que chegaram por um canal (Telegram, Discord, WhatsApp, webhook) e ainda
//! não tiveram resposta, para o relatório diário dizer quais ficaram sem ela.
//!
//! [`abrir`] anota a chegada e [`fechar`] tira a anotação quando a resposta saiu. Se o zylos
//! cair no meio, a anotação fica em `mensagens_abertas.json`. O texto da mensagem nunca é
//! guardado. Pedido de aprovação e pergunta também são resposta: quem espera é o zylos.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

use serde::{Deserialize, Serialize};

const ARQUIVO: &str = "mensagens_abertas.json";
/// Antes disso o bot ainda pode estar trabalhando (o canal espera até 10 minutos).
const ESPERA_S: i64 = 15 * 60;
/// O relatório é diário: a mais velha já foi dita no de ontem.
const JANELA_S: i64 = 24 * 3600;
const GUARDA_S: i64 = 7 * 24 * 3600;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Aberta {
    pub canal: String,
    pub conversa: String,
    /// Segundos Unix.
    pub desde: i64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Registro {
    abertas: BTreeMap<String, Aberta>,
    /// Por que o livro não merece confiança agora (não leu ou não gravou).
    #[serde(skip)]
    falha: Option<String>,
}

impl Registro {
    fn ler(caminho: &Path) -> Registro {
        let lido = match std::fs::read(caminho) {
            Ok(b) => serde_json::from_slice(&b).map_err(|e| e.to_string()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Registro::default()),
            Err(e) => Err(e.to_string()),
        };
        lido.unwrap_or_else(|e| {
            tracing::warn!(erro = %e, "{ARQUIVO} ilegível; começa vazio");
            Registro {
                falha: Some(e),
                ..Default::default()
            }
        })
    }

    fn gravar(&mut self, caminho: &Path, agora: i64) {
        self.abertas.retain(|_, a| a.desde > agora - GUARDA_S);
        let r = (|| -> std::io::Result<()> {
            if let Some(p) = caminho.parent() {
                std::fs::create_dir_all(p)?;
            }
            let tmp = caminho.with_extension("json.tmp");
            std::fs::write(&tmp, serde_json::to_vec(self)?)?;
            std::fs::rename(&tmp, caminho)
        })();
        self.falha = r.err().map(|e| e.to_string());
        if let Some(e) = &self.falha {
            tracing::warn!(erro = %e, "não gravou {ARQUIVO}");
        }
    }

    /// Abertas há mais de [`ESPERA_S`] e menos de [`JANELA_S`], mais antigas primeiro.
    fn sem_resposta(&self, agora: i64) -> Vec<Aberta> {
        let mut v: Vec<Aberta> = self
            .abertas
            .values()
            .filter(|a| (ESPERA_S..=JANELA_S).contains(&(agora - a.desde)))
            .cloned()
            .collect();
        v.sort_by_key(|a| a.desde);
        v
    }
}

static REGISTRO: OnceLock<Mutex<Registro>> = OnceLock::new();

fn com_registro<R>(f: impl FnOnce(&mut Registro, &Path, i64) -> R) -> R {
    let caminho = crate::dados::caminho(ARQUIVO);
    let m = REGISTRO.get_or_init(|| Mutex::new(Registro::ler(&caminho)));
    let mut r = m.lock().unwrap_or_else(|e| e.into_inner());
    f(&mut r, &caminho, chrono::Utc::now().timestamp())
}

/// Chegou uma mensagem. Devolve o id para [`fechar`].
pub fn abrir(canal: &str, conversa: &str) -> String {
    let id = uuid::Uuid::new_v4().to_string();
    com_registro(|r, caminho, agora| {
        r.abertas.insert(
            id.clone(),
            Aberta {
                canal: canal.into(),
                conversa: conversa.into(),
                desde: agora,
            },
        );
        r.gravar(caminho, agora);
    });
    id
}

/// A resposta saiu (ou uma mensagem mais nova da conversa tomou o lugar desta).
pub fn fechar(id: &str) {
    com_registro(|r, caminho, agora| {
        if r.abertas.remove(id).is_some() {
            r.gravar(caminho, agora);
        }
    });
}

/// As mensagens sem resposta das últimas 24 horas. `Err` quando o arquivo falhou: o relatório
/// diz "não conferido", nunca "tudo certo".
pub fn sem_resposta() -> Result<Vec<Aberta>, String> {
    com_registro(|r, _, agora| match &r.falha {
        Some(e) => Err(e.clone()),
        None => Ok(r.sem_resposta(agora)),
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    const T: i64 = 1_800_000_000;

    fn com_uma() -> Registro {
        let mut r = Registro::default();
        r.abertas.insert(
            "m1".into(),
            Aberta {
                canal: "telegram".into(),
                conversa: "42".into(),
                desde: T,
            },
        );
        r
    }

    #[test]
    fn a_mensagem_aberta_sobrevive_a_uma_queda_e_nao_leva_texto() {
        let d = tempfile::tempdir().unwrap();
        let arq = d.path().join(ARQUIVO);
        com_uma().gravar(&arq, T);
        let relido = Registro::ler(&arq);
        assert_eq!(relido.sem_resposta(T + ESPERA_S).len(), 1);
        let v: serde_json::Value = serde_json::from_slice(&std::fs::read(&arq).unwrap()).unwrap();
        assert_eq!(
            v,
            serde_json::json!({"abertas": {"m1": {"canal": "telegram", "conversa": "42", "desde": T}}})
        );
    }

    #[test]
    fn so_conta_entre_quinze_minutos_e_um_dia() {
        let r = com_uma();
        assert!(r.sem_resposta(T + ESPERA_S - 1).is_empty());
        assert_eq!(r.sem_resposta(T + JANELA_S).len(), 1);
        assert!(r.sem_resposta(T + JANELA_S + 1).is_empty());
    }

    #[test]
    fn arquivo_ilegivel_ou_que_nao_grava_deixa_a_falha_a_vista() {
        let d = tempfile::tempdir().unwrap();
        let arq = d.path().join(ARQUIVO);
        std::fs::write(&arq, "{").unwrap();
        assert!(Registro::ler(&arq).falha.is_some());
        // A pasta no lugar do arquivo impede a gravação.
        let mut r = com_uma();
        r.gravar(d.path(), T);
        assert!(r.falha.is_some());
        r.gravar(&d.path().join("outro.json"), T);
        assert!(r.falha.is_none());
    }
}
