//! Conferências do plano aceito (76.3): hash do pedido, prazo e janela ao vivo.
//!
//! Tudo puro: quem lê a máquina e quem espera fica em `mod.rs`. Aqui só entra o que
//! já foi lido, para os testes não precisarem de tela.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use super::regras::Janela;

/// Teto do prazo de um pedido, mesmo que o campo peça mais: cobre `digitar` com 4.000 caracteres.
const PRAZO_TETO: Duration = Duration::from_secs(178);
/// Sem `prazo_unix_ms`, o pedido vale 25 s.
const PRAZO_PADRAO: Duration = Duration::from_secs(25);

/// Hash do plano aceito: sha256 hex do pedido com as chaves em ordem alfabética em todos os
/// níveis. O gateway faz a mesma conta (`zylos-ferramentas`, `computador::hash_plano`).
pub fn hash_plano(acao: &str, bot: &str, execucao: &str, argumentos: &Value) -> String {
    let plano = json!({
        "acao": acao, "argumentos": argumentos, "bot": bot, "execucao": execucao,
    });
    Sha256::digest(ordenar(&plano).to_string())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Cópia do valor com os objetos em ordem alfabética, com ou sem a feature `preserve_order`.
fn ordenar(v: &Value) -> Value {
    match v {
        Value::Object(m) => {
            let ordenado: BTreeMap<_, _> = m.iter().collect();
            ordenado
                .into_iter()
                .map(|(k, v)| (k.clone(), ordenar(v)))
                .collect::<Map<_, _>>()
                .into()
        }
        Value::Array(a) => a.iter().map(ordenar).collect(),
        outro => outro.clone(),
    }
}

/// Prazo de um pedido, em tempo de relógio monotônico.
#[derive(Debug, Clone, Copy)]
pub struct Prazo {
    pub fim: Instant,
}

impl Prazo {
    /// `prazo_unix_ms` vira `fim` a partir de `agora_unix_ms`, limitado a 178 s;
    /// sem o campo, 25 s. Um prazo já passado nasce vencido.
    pub fn novo(prazo_unix_ms: Option<u64>, agora_unix_ms: u64) -> Self {
        let duracao = prazo_unix_ms.map_or(PRAZO_PADRAO, |p| {
            Duration::from_millis(p.saturating_sub(agora_unix_ms)).min(PRAZO_TETO)
        });
        Self {
            fim: Instant::now() + duracao,
        }
    }

    pub fn acabou(&self) -> bool {
        Instant::now() >= self.fim
    }

    /// Quanto falta; zero se já venceu.
    pub fn falta(&self) -> Duration {
        self.fim.saturating_duration_since(Instant::now())
    }
}

/// A janela alvo ainda é a mesma de antes, na mesma posição e tamanho, e (com
/// ponto) ainda é a mais acima naquele ponto; sem ponto, ainda está em foco.
pub fn ao_vivo(antes: &Janela, agora: &[Janela], ponto: Option<(i32, i32)>) -> Result<(), String> {
    let j = agora
        .iter()
        .find(|j| j.id == antes.id)
        .ok_or_else(|| format!("a janela \"{}\" sumiu", antes.titulo))?;
    if j.pid != antes.pid {
        return Err(format!(
            "a janela \"{}\" não é mais a mesma (pid mudou)",
            antes.titulo
        ));
    }
    if j.minimizada {
        return Err(format!("a janela \"{}\" foi minimizada", antes.titulo));
    }
    if (j.x, j.y, j.largura, j.altura) != (antes.x, antes.y, antes.largura, antes.altura) {
        return Err(format!(
            "a janela \"{}\" mudou de lugar ou de tamanho",
            antes.titulo
        ));
    }
    match ponto {
        Some((x, y)) => {
            let topo = super::regras::janela_no_ponto(agora, x, y);
            if topo.is_none_or(|t| t.id != antes.id) {
                return Err(format!(
                    "outra janela passou por cima de \"{}\" em ({x},{y})",
                    antes.titulo
                ));
            }
        }
        None => {
            if !j.foco {
                return Err(format!("a janela \"{}\" perdeu o foco", antes.titulo));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    /// O mesmo vetor está no teste do outro lado do canal: as duas contas têm de bater.
    #[test]
    fn hash_do_plano_e_o_mesmo_dos_dois_lados() {
        let a = json!({"y": 2, "x": {"b": [1, {"d": 1, "c": "é"}], "a": null}});
        let b: Value =
            serde_json::from_str(r#"{"x": {"a": null, "b": [1, {"c": "é", "d": 1}]}, "y": 2}"#)
                .unwrap();
        let h = hash_plano("clicar", "bot", "e-1", &a);
        assert_eq!(
            h,
            "48a2c70f617192ed564b8f98e3a402845f7ce3297283ea134e177cc9996f3aa4"
        );
        assert_eq!(h, hash_plano("clicar", "bot", "e-1", &b));
        assert_ne!(h, hash_plano("clicar", "bot", "e-2", &a));
    }
    use serde_json::json;

    fn janela(id: u32, x: i32, y: i32, largura: u32, altura: u32, z: i32, foco: bool) -> Janela {
        Janela {
            dono: None,
            loja: String::new(),
            id,
            pid: 42,
            app: "notepad".into(),
            programa: String::new(),
            titulo: "doc.txt".into(),
            x,
            y,
            largura,
            altura,
            foco,
            minimizada: false,
            atravessa: false,
            z,
        }
    }

    #[test]
    fn hash_igual_com_chaves_em_outra_ordem() {
        let a = json!({"x": 1, "y": 2, "aninhado": {"b": 1, "a": 2}});
        let b = json!({"aninhado": {"a": 2, "b": 1}, "y": 2, "x": 1});
        assert_eq!(
            hash_plano("clicar", "bot", "exec", &a),
            hash_plano("clicar", "bot", "exec", &b)
        );
    }

    #[test]
    fn hash_diferente_com_argumento_mudado() {
        let a = json!({"x": 1, "y": 2});
        let b = json!({"x": 1, "y": 3});
        assert_ne!(
            hash_plano("clicar", "bot", "exec", &a),
            hash_plano("clicar", "bot", "exec", &b)
        );
        assert_ne!(
            hash_plano("clicar", "bot", "exec", &a),
            hash_plano("digitar", "bot", "exec", &a)
        );
    }

    #[test]
    fn hash_e_sha256_hex_de_64() {
        let h = hash_plano("clicar", "bot", "exec", &json!({"x": 1}));
        assert_eq!(h.len(), 64);
        assert!(h.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn prazo_tem_teto_e_padrao() {
        let agora = 1_000_000;
        // 10 minutos pedidos: teto de 178 s.
        let p = Prazo::novo(Some(agora + 600_000), agora);
        assert!(p.falta() <= Duration::from_secs(178));
        assert!(p.falta() > Duration::from_secs(54));
        // Sem o campo: 25 s.
        let p = Prazo::novo(None, agora);
        assert!(p.falta() <= Duration::from_secs(25));
        assert!(p.falta() > Duration::from_secs(24));
        // Prazo já passado nasce vencido.
        let p = Prazo::novo(Some(agora - 1), agora);
        assert!(p.acabou());
        assert_eq!(p.falta(), Duration::ZERO);
    }

    #[test]
    fn ao_vivo_tudo_igual() {
        let antes = janela(1, 10, 10, 400, 300, 2, true);
        let agora = vec![antes.clone()];
        assert!(ao_vivo(&antes, &agora, Some((20, 20))).is_ok());
        assert!(ao_vivo(&antes, &agora, None).is_ok());
    }

    #[test]
    fn ao_vivo_janela_moveu() {
        let antes = janela(1, 10, 10, 400, 300, 2, true);
        let agora = vec![janela(1, 50, 10, 400, 300, 2, true)];
        assert!(ao_vivo(&antes, &agora, Some((60, 20))).is_err());
    }

    #[test]
    fn ao_vivo_janela_sumiu() {
        let antes = janela(1, 10, 10, 400, 300, 2, true);
        assert!(ao_vivo(&antes, &[], Some((20, 20))).is_err());
    }

    #[test]
    fn ao_vivo_outra_por_cima() {
        let antes = janela(1, 10, 10, 400, 300, 2, true);
        let outra = janela(2, 0, 0, 800, 600, 9, false);
        let agora = vec![antes.clone(), outra];
        assert!(ao_vivo(&antes, &agora, Some((20, 20))).is_err());
        // Sem ponto, a outra por cima não importa: o foco continua da alvo.
        assert!(ao_vivo(&antes, &agora, None).is_ok());
    }

    #[test]
    fn ao_vivo_perdeu_o_foco() {
        let antes = janela(1, 10, 10, 400, 300, 2, true);
        let agora = vec![janela(1, 10, 10, 400, 300, 2, false)];
        assert!(ao_vivo(&antes, &agora, None).is_err());
        // Com ponto, o foco não é conferido.
        assert!(ao_vivo(&antes, &agora, Some((20, 20))).is_ok());
    }
}
