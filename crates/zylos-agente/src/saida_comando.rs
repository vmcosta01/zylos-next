//! Saída longa de um comando (F80.1): o modelo vê o começo e o fim, onde está o erro.
//!
//! A visão resumida do [`crate::ccr`] serve para listas e páginas. Comando que falhou não passa
//! por ela: chega inteiro até o limite e, acima dele, com o começo e o fim literais, o texto
//! inteiro no depósito e a nota de como ver o resto.

use std::time::Instant;

use zylos_ferramentas::{corte, Comuns};
use zylos_pensar::conversa::Parte;

use crate::ccr::{self, Deposito};

/// O resultado é de um programa que rodou (código, testes)? `Some(true)` se ele falhou.
pub fn falhou(k: &Comuns) -> Option<bool> {
    (k.codigo_saida.is_some() || k.passou.is_some()).then(|| k.deu_errado())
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
    let curto = corte::meio(texto, max);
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
         omitido com contexto.recuperar {{\"chave\": \"{chave}\", \"de\": 1, \"ate\": 200}} ou \
         {{\"chave\": \"{chave}\", \"busca\": \"texto\"}}]",
        inteiro.lines().count(),
        inteiro.chars().count(),
        ccr::marcador(&chave),
    );
    Some(chave)
}
