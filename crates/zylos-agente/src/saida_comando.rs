//! Saída longa de um comando (F80.1): o modelo vê o começo e o fim, onde está o erro.
//!
//! A visão resumida do [`crate::ccr`] serve para listas e páginas. Comando que falhou não passa
//! por ela: chega inteiro até o limite e, acima dele, com o começo e o fim literais, o texto
//! inteiro no depósito e a nota de como ver o resto.

use std::time::Instant;

use serde_json::{json, Value};
use zylos_ferramentas::{corte, Comuns, Saida};
use zylos_pensar::conversa::Parte;

use crate::ccr::{self, Deposito};

/// O resultado é de um programa que rodou (código, testes)? `Some(true)` se ele falhou.
pub fn falhou(k: &Comuns) -> Option<bool> {
    (k.codigo_saida.is_some() || k.passou.is_some()).then(|| k.deu_errado())
}

/// Caracteres do fim da saída que ficam no passo como prova da falha.
const MAX_PROVA: usize = 4_000;

/// 63.12: a prova de que o comando falhou, para o passo: código de saída, se eram testes e o
/// fim da saída (é lá que o erro aparece). `None` se não é comando ou se ele deu certo.
pub fn prova(s: &Saida) -> Option<Value> {
    let k = s.comuns();
    if falhou(&k) != Some(true) {
        return None;
    }
    let texto = s.completa.clone().unwrap_or_else(|| {
        s.partes
            .iter()
            .filter_map(|p| match p {
                Parte::Texto { texto } => Some(texto.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    });
    let pular = texto.chars().count().saturating_sub(MAX_PROVA);
    // As ferramentas de teste chamam o código de saída de `codigo`.
    let codigo = k
        .codigo_saida
        .or_else(|| s.dados.as_ref().and_then(|d| d["codigo"].as_i64()));
    Some(json!({
        "codigo": codigo,
        "testes": k.passou == Some(false),
        "trecho": texto.chars().skip(pular).collect::<String>(),
    }))
}

/// Encurta para `max` caracteres. `completa` é a saída inteira quando a ferramenta já mandou só
/// o começo e o fim. Com `deposito`, devolve a chave do texto guardado.
pub fn encurtar(
    partes: &mut [Parte],
    completa: Option<String>,
    max: usize,
    deposito: Option<&dyn Deposito>,
) -> Option<String> {
    let texto = partes.iter_mut().find_map(|p| match p {
        Parte::Texto { texto } => Some(texto),
        _ => None,
    })?;
    let curto = corte::busca(texto, max).or_else(|| corte::meio(texto, max));
    if completa.is_none() && curto.is_none() {
        return None;
    }
    let mostrado = curto.unwrap_or_else(|| texto.clone());
    let inteiro = completa.unwrap_or_else(|| std::mem::take(texto));
    let Some(d) = deposito else {
        *texto = format!(
            "{mostrado}\n[para ver o que foi omitido, rode de novo gravando a saída num arquivo \
             e leia o arquivo por partes]"
        );
        return None;
    };
    let chave = ccr::chave(&inteiro);
    d.guardar_em(&chave, &inteiro, Instant::now());
    *texto = format!(
        "{mostrado}\n[saída guardada: {} linhas, {} caracteres. Marcador {}. Veja o que foi \
        omitido com {}]",
        inteiro.lines().count(),
        inteiro.chars().count(),
        ccr::marcador(&chave),
        ccr::comando_recuperar(&chave, &inteiro),
    );
    Some(chave)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn prova_so_do_comando_que_falhou_com_o_fim_da_saida() {
        let com = |dados: Value| prova(&Saida::texto("curta").com_dados(dados));
        assert!(prova(&Saida::texto("não é comando")).is_none());
        assert!(com(json!({"codigo_saida": 0})).is_none());
        assert!(com(json!({"passou": true, "codigo": 0})).is_none());
        assert_eq!(
            com(json!({"passou": false, "codigo": 1})).unwrap(),
            json!({"codigo": 1, "testes": true, "trecho": "curta"})
        );
        // Vale a saída inteira, não a encurtada, e fica o fim dela.
        let inteira = format!("{}ValueError: é", "x".repeat(MAX_PROVA));
        let p = prova(
            &Saida::texto("curta")
                .com_completa(inteira)
                .com_dados(json!({"codigo_saida": 2})),
        )
        .unwrap();
        assert_eq!(p["codigo"], 2);
        assert_eq!(p["testes"], false);
        let trecho = p["trecho"].as_str().unwrap();
        assert_eq!(trecho.chars().count(), MAX_PROVA);
        assert!(trecho.ends_with("ValueError: é"));
    }
}
