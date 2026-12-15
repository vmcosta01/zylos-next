//! F52.4 (parte pura): estagnação e envelope de passos. Sem modelo: a fração de falhas que
//! repetem uma anterior (assinatura = ferramenta + erro normalizado do F40.1) aponta a
//! espiral; o envelope é o p90 dos passos das execuções que deram certo no projeto, com um
//! limite duro de [`LIMITE_DURO`] vezes que nenhum juiz veta. Ideias do TokenEconomizer
//! (Microsoft, MIT); nada copiado.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

use crate::assinaturas;
use crate::tipos::{Execucao, TipoPasso};

/// Passos acima de `LIMITE_DURO * p90` passam do envelope.
pub const LIMITE_DURO: f64 = 2.5;
/// Amostras mínimas para o envelope valer.
pub const AMOSTRAS_MIN: usize = 5;

/// É uma edição? `arquivos.editar*`/`arquivos.escrever*`, ou bash que grava pelo terminal.
pub fn eh_edicao(nome: &str, args: &Value) -> bool {
    if nome.starts_with("arquivos.editar") || nome.starts_with("arquivos.escrever") {
        return true;
    }
    if !nome.starts_with("codigo.executar") || args["linguagem"].as_str() != Some("bash") {
        return false;
    }
    let codigo = args["codigo"].as_str().unwrap_or("");
    [
        "sed -i",
        " > ",
        ">>",
        "tee ",
        "patch ",
        "git apply",
        "cat >",
        "perl -pi",
    ]
    .iter()
    .any(|m| codigo.contains(m))
}

/// Esforço que se repete numa execução.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Estagnacao {
    /// Falhas de ferramenta (fora de programa).
    pub falhas: u32,
    /// Falhas cuja assinatura já tinha aparecido antes.
    pub repetidas: u32,
    /// `repetidas / falhas` (0 sem falhas).
    pub fracao: f64,
    /// Edições feitas (ferramenta ou terminal).
    pub edicoes: u32,
    /// 3+ falhas, alguma assinatura 3+ vezes e metade ou mais repetidas.
    pub espiral: bool,
}

/// Mede a estagnação de uma execução. Edições não zeram a contagem.
pub fn medir(e: &Execucao) -> Estagnacao {
    let mut vezes: BTreeMap<String, u32> = BTreeMap::new();
    let (mut falhas, mut repetidas, mut edicoes) = (0u32, 0u32, 0u32);
    for p in &e.passos {
        let d = &p.detalhe;
        if p.tipo != TipoPasso::Ferramenta || !d["pai"].is_null() {
            continue;
        }
        let nome = d["nome"].as_str().unwrap_or("?");
        if eh_edicao(nome, &d["argumentos"]) {
            edicoes += 1;
        }
        if !d["erro"].as_bool().unwrap_or(false) {
            continue;
        }
        falhas += 1;
        let erro = assinaturas::normalizar_erro(d["erro_texto"].as_str().unwrap_or(""));
        let n = vezes.entry(format!("{nome}:{erro}")).or_default();
        if *n > 0 {
            repetidas += 1;
        }
        *n += 1;
    }
    let fracao = if falhas == 0 {
        0.0
    } else {
        f64::from(repetidas) / f64::from(falhas)
    };
    Estagnacao {
        falhas,
        repetidas,
        fracao,
        edicoes,
        espiral: falhas >= 3 && vezes.values().any(|n| *n >= 3) && fracao >= 0.5,
    }
}

/// Envelope de passos das execuções que deram certo.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Envelope {
    pub amostras: usize,
    /// p90 por posição (nearest-rank); só com [`AMOSTRAS_MIN`] amostras ou mais.
    pub p90: Option<u32>,
}

/// O envelope a partir dos passos das execuções de sucesso.
pub fn envelope(passos_de_sucesso: &[u32]) -> Envelope {
    let amostras = passos_de_sucesso.len();
    let p90 = (amostras >= AMOSTRAS_MIN).then(|| {
        let mut v = passos_de_sucesso.to_vec();
        v.sort_unstable();
        let pos = (0.9 * amostras as f64).ceil() as usize;
        v[pos.clamp(1, amostras) - 1]
    });
    Envelope { amostras, p90 }
}

/// Passou do limite duro do envelope? Sem envelope, nunca.
pub fn passou_limite_duro(env: &Envelope, passos: u32) -> bool {
    env.p90
        .is_some_and(|p90| f64::from(passos) > LIMITE_DURO * f64::from(p90))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn exec(passos: &[Value]) -> Execucao {
        let mut e = Execucao::nova(crate::PedidoExecucao {
            bot: "b".into(),
            sistema: String::new(),
            tarefa: "t".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        });
        for d in passos {
            let i = e.novo_passo(TipoPasso::Ferramenta, d.clone());
            e.fechar_passo(i);
        }
        e
    }

    fn falha(texto: &str) -> Value {
        json!({
            "nome": "codigo.executar",
            "argumentos": {"linguagem": "bash", "codigo": "cargo build"},
            "erro": true,
            "erro_texto": texto,
        })
    }

    #[test]
    fn espiral_com_mesmo_erro_tres_vezes() {
        let e = exec(&[
            falha("error[E0425]: cannot find value `x`"),
            json!({"nome": "codigo.executar", "argumentos": {"linguagem": "bash", "codigo": "sed -i 's/a/b/' src/lib.rs"}, "erro": false}),
            falha("error[E0425]: cannot find value `x`"),
            falha("error[E0425]: cannot find value `x`"),
        ]);
        let m = medir(&e);
        assert_eq!((m.falhas, m.repetidas, m.edicoes), (3, 2, 1));
        assert!(m.espiral);
    }

    #[test]
    fn erros_que_mudam_nao_sao_espiral() {
        let e = exec(&[
            falha("cannot find value `x`"),
            falha("mismatched types"),
            falha("unused import"),
        ]);
        let m = medir(&e);
        assert_eq!(m.repetidas, 0);
        assert!(!m.espiral);
    }

    #[test]
    fn chamadas_de_programa_ficam_fora() {
        let mut d = falha("boom");
        d["pai"] = json!("p1");
        let e = exec(&[d.clone(), d.clone(), d]);
        assert_eq!(medir(&e).falhas, 0);
    }

    #[test]
    fn edicao_pelo_terminal_conta() {
        let bash = |c: &str| json!({"linguagem": "bash", "codigo": c});
        assert!(eh_edicao("arquivos.editar", &json!({})));
        assert!(eh_edicao("arquivos.escrever", &json!({})));
        assert!(eh_edicao("codigo.executar", &bash("sed -i 's/a/b/' f")));
        assert!(eh_edicao("codigo.executar", &bash("echo x >> f")));
        assert!(eh_edicao("codigo.executar", &bash("git apply p.diff")));
        assert!(!eh_edicao("codigo.executar", &bash("ls")));
        assert!(!eh_edicao(
            "codigo.executar",
            &json!({"linguagem": "python", "codigo": "sed -i"})
        ));
    }

    #[test]
    fn envelope_e_limite_duro() {
        assert_eq!(envelope(&[1, 2, 3, 4]).p90, None);
        assert!(!passou_limite_duro(&envelope(&[1, 2, 3, 4]), 1_000));
        let env = envelope(&[10, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert_eq!(env.p90, Some(9));
        assert!(!passou_limite_duro(&env, 22));
        assert!(passou_limite_duro(&env, 23));
        assert_eq!(envelope(&[5, 5, 5, 5, 7]).p90, Some(7));
    }
}
