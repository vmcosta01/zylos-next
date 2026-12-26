//! 54.16: conserto só entra com o erro reproduzido 2 vezes antes e 2 vezes depois.
//!
//! O PR de conserto do próprio zylos grava em `.zylos/reproducao/<ramo>.json` as quatro rodadas
//! do mesmo comando pela interface real: duas com o erro (código diferente de zero) no código de
//! antes e duas sem o erro (código zero) no código do PR. Sem o arquivo, ou com rodadas a menos,
//! o PR fica fora da fila.

use serde::{Deserialize, Serialize};

use crate::modelo::Pr;

/// Uma rodada do comando que mostra o erro.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rodada {
    pub comando: String,
    pub codigo: i32,
    /// Começo da saída (já anonimizado por quem gravou).
    #[serde(default)]
    pub saida: String,
}

/// As rodadas de antes e de depois do conserto.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reproducao {
    #[serde(default)]
    pub antes: Vec<Rodada>,
    #[serde(default)]
    pub depois: Vec<Rodada>,
}

/// Rodadas exigidas de cada lado.
pub const RODADAS: usize = 2;

/// O PR é um conserto? Ramo `fix/`/`conserto/` ou título que começa com `fix`, `consert…` ou
/// `corrig…`/`correç…` (conserto, consertar, corrige, correção).
pub fn e_conserto(pr: &Pr) -> bool {
    let ramo = pr.ramo.to_lowercase();
    let titulo = pr.titulo.trim().to_lowercase();
    ["fix/", "conserto/", "zylos/fix-", "zylos/conserto-"]
        .iter()
        .any(|p| ramo.starts_with(p))
        || [
            "fix:", "fix(", "fix ", "consert", "corrig", "correç", "correc",
        ]
        .iter()
        .any(|p| titulo.starts_with(p))
}

/// Onde o PR grava a reprodução.
pub fn caminho(ramo: &str) -> String {
    let nome: String = ramo
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    format!(".zylos/reproducao/{nome}.json")
}

/// Confere as 4 rodadas: 2 com erro antes e 2 sem erro depois, todas do mesmo comando.
pub fn conferir(texto: Option<&str>) -> Result<(), String> {
    let texto = texto.ok_or("o conserto não registrou a reprodução do erro (54.16)")?;
    let r: Reproducao = serde_json::from_str(texto)
        .map_err(|e| format!("a reprodução registrada não é legível: {e} (54.16)"))?;
    let erros_antes = r.antes.iter().filter(|x| x.codigo != 0).count();
    let ok_depois = r.depois.iter().filter(|x| x.codigo == 0).count();
    if erros_antes < RODADAS {
        return Err(format!(
            "o erro foi reproduzido {erros_antes} vez(es) antes do conserto; precisa de {RODADAS} (54.16)"
        ));
    }
    if ok_depois < RODADAS || r.depois.iter().any(|x| x.codigo != 0) {
        return Err(format!(
            "depois do conserto o comando passou {ok_depois} vez(es) e falhou em outras; precisa de {RODADAS} sem erro (54.16)"
        ));
    }
    let comando = r.antes[0].comando.trim();
    if comando.is_empty()
        || r.antes
            .iter()
            .chain(&r.depois)
            .any(|x| x.comando.trim() != comando)
    {
        return Err("as rodadas de antes e de depois não usam o mesmo comando (54.16)".into());
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn rodada(codigo: i32) -> serde_json::Value {
        serde_json::json!({"comando": "zylos rodar caso-7", "codigo": codigo})
    }

    fn json(antes: &[i32], depois: &[i32]) -> String {
        serde_json::json!({
            "antes": antes.iter().map(|c| rodada(*c)).collect::<Vec<_>>(),
            "depois": depois.iter().map(|c| rodada(*c)).collect::<Vec<_>>(),
        })
        .to_string()
    }

    #[test]
    fn quatro_rodadas_certas_passam() {
        assert_eq!(conferir(Some(&json(&[1, 101], &[0, 0]))), Ok(()));
    }

    #[test]
    fn sem_registro_ou_com_rodadas_a_menos_bloqueia() {
        assert!(conferir(None).is_err());
        assert!(conferir(Some(&json(&[1], &[0, 0]))).is_err());
        assert!(conferir(Some(&json(&[1, 1], &[0]))).is_err());
        assert!(conferir(Some(&json(&[1, 1], &[0, 0, 1]))).is_err());
        assert!(conferir(Some("não é json")).is_err());
        let outro = r#"{"antes":[{"comando":"a","codigo":1},{"comando":"a","codigo":1}],
                        "depois":[{"comando":"b","codigo":0},{"comando":"b","codigo":0}]}"#;
        assert!(conferir(Some(outro)).is_err());
    }

    #[test]
    fn so_ramo_ou_titulo_de_conserto_conta() {
        let mut pr = Pr {
            numero: 1,
            titulo: String::new(),
            ramo: String::new(),
            base: "master".into(),
            sha: "a".repeat(40),
            autor: "zylos".into(),
            rascunho: false,
            de_fork: false,
            criado_em: String::new(),
        };
        pr.ramo = "feat/x".into();
        pr.titulo = "feat: coisa".into();
        assert!(!e_conserto(&pr));
        pr.titulo = "fixtures: atualizar".into();
        assert!(!e_conserto(&pr));
        pr.titulo = "fix(daemon): pid".into();
        assert!(e_conserto(&pr));
        pr.titulo = "x".into();
        pr.ramo = "fix/pid".into();
        assert!(e_conserto(&pr));
        assert_eq!(caminho("fix/pid"), ".zylos/reproducao/fix-pid.json");
    }
}
