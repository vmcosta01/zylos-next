//! F49.11: a tela que alguém mostra ao agente da reunião.
//!
//! O navegador tira uma foto da tela compartilhada (JPEG) e manda pelo WebSocket da sala em
//! pedaços de até [`MAX_PEDACO`] (o WebSocket aceita no máximo 64 KiB por mensagem):
//! `{"tipo":"tela_parte","n":0,"total":5,"dados":"<base64>"}`. Quando o último chega, a
//! foto inteira é conferida (base64 válido, começa como JPEG, até [`MAX_TELA`]) e fica com
//! a sala por [`VALIDADE`]: a próxima vez que o agente for chamado, ele vê a foto junto
//! com a pergunta. Só vale com o agente ligado, e todos na chamada são avisados.

use std::time::{Duration, Instant};

use base64::Engine;
use serde::Deserialize;

/// Maior pedaço (caracteres de base64) numa mensagem.
pub const MAX_PEDACO: usize = 48 * 1024;
/// Mais pedaços que isto, a foto é recusada.
pub const MAX_PEDACOS: usize = 32;
/// Maior foto aceita (bytes do JPEG).
pub const MAX_TELA: usize = 1024 * 1024;
/// Por quanto tempo a foto vale para o agente.
pub const VALIDADE: Duration = Duration::from_secs(10 * 60);

/// Um pedaço da foto.
#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum PedidoTela {
    TelaParte {
        n: usize,
        total: usize,
        dados: String,
    },
}

/// A foto de uma sala.
#[derive(Debug, Clone)]
pub struct Tela {
    /// JPEG em base64.
    pub base64: String,
    /// Quem mostrou.
    pub quem: String,
    /// Quando chegou.
    pub em: Instant,
}

impl Tela {
    /// Ainda vale?
    pub fn valida(&self, agora: Instant) -> bool {
        agora.duration_since(self.em) < VALIDADE
    }
}

/// Junta os pedaços de uma conexão.
#[derive(Debug, Default)]
pub struct Montagem {
    total: usize,
    partes: Vec<Option<String>>,
}

impl Montagem {
    /// Põe um pedaço. Devolve `Ok(Some(base64))` quando a foto está completa e conferida;
    /// `Err` recusa (e zera a montagem). Pedaço 0 começa uma foto nova.
    pub fn por(&mut self, n: usize, total: usize, dados: String) -> Result<Option<String>, String> {
        let r = self.por_sem_zerar(n, total, dados);
        if !matches!(r, Ok(None)) {
            *self = Self::default();
        }
        r
    }

    fn por_sem_zerar(
        &mut self,
        n: usize,
        total: usize,
        dados: String,
    ) -> Result<Option<String>, String> {
        if total == 0 || total > MAX_PEDACOS || n >= total {
            return Err("pedaço da tela fora da conta".into());
        }
        if dados.len() > MAX_PEDACO || dados.is_empty() {
            return Err("pedaço da tela grande demais".into());
        }
        if n == 0 {
            self.total = total;
            self.partes = vec![None; total];
        } else if self.total != total || self.partes.is_empty() {
            return Err("pedaço da tela fora de ordem".into());
        }
        self.partes[n] = Some(dados);
        if self.partes.iter().any(Option::is_none) {
            return Ok(None);
        }
        let junto: String = self.partes.iter().flatten().map(String::as_str).collect();
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(junto.as_bytes())
            .map_err(|_| "a tela não veio em base64".to_string())?;
        if bytes.len() > MAX_TELA {
            return Err("a foto da tela é grande demais".into());
        }
        if !bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
            return Err("a foto da tela precisa ser JPEG".into());
        }
        Ok(Some(junto))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jpeg(tam: usize) -> String {
        let mut b = vec![0xFF, 0xD8, 0xFF, 0xE0];
        b.resize(tam, 7);
        base64::engine::general_purpose::STANDARD.encode(b)
    }

    fn pedacos(s: &str, tam: usize) -> Vec<String> {
        s.as_bytes()
            .chunks(tam)
            .map(|c| String::from_utf8(c.to_vec()).unwrap())
            .collect()
    }

    #[test]
    fn junta_os_pedacos_em_ordem() {
        let foto = jpeg(100_000);
        let ps = pedacos(&foto, MAX_PEDACO);
        let total = ps.len();
        let mut m = Montagem::default();
        let mut fim = None;
        for (i, p) in ps.into_iter().enumerate() {
            fim = m.por(i, total, p).unwrap();
        }
        assert_eq!(fim.as_deref(), Some(foto.as_str()));
    }

    #[test]
    fn recusa_o_que_nao_presta() {
        let mut m = Montagem::default();
        assert!(m.por(1, 2, "AAAA".into()).is_err(), "sem o começo");
        assert!(m.por(0, MAX_PEDACOS + 1, "AAAA".into()).is_err());
        assert!(m.por(0, 1, "x".repeat(MAX_PEDACO + 1)).is_err());
        let png = base64::engine::general_purpose::STANDARD.encode([0x89, b'P', b'N', b'G']);
        assert!(m.por(0, 1, png).is_err(), "não é JPEG");
        assert!(m.por(0, 1, "%%%%".into()).is_err(), "não é base64");
        let grande = jpeg(MAX_TELA + 10);
        let ps = pedacos(&grande, MAX_PEDACO);
        let total = ps.len();
        assert!(total <= MAX_PEDACOS);
        let mut r = Ok(None);
        for (i, p) in ps.into_iter().enumerate() {
            r = m.por(i, total, p);
        }
        assert!(r.is_err(), "grande demais");
    }

    #[test]
    fn le_o_pedido() {
        let p: PedidoTela =
            serde_json::from_str(r#"{"tipo":"tela_parte","n":0,"total":1,"dados":"AA"}"#).unwrap();
        assert_eq!(
            p,
            PedidoTela::TelaParte {
                n: 0,
                total: 1,
                dados: "AA".into()
            }
        );
    }
}
