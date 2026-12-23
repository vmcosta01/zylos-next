//! Contratos de ponta a ponta (F83): revisão cláusula por cláusula a partir de um lado, com cada
//! base legal conferida, e a minuta montada de uma proposta comercial sem inventar nada.
//!
//! Aqui não há rede nem modelo: cada parte escreve a instrução para o modelo e confere a resposta.
//! [`word`] junta tudo sobre o `.docx`; os bots usam por [`ferramentas`] e as pessoas por
//! `zylos contrato`.

pub mod conferencia;
pub mod ferramentas;
pub mod mecanica;
pub mod montar;
pub mod proposta;
pub mod revisao;
pub mod word;

/// As linhas de um contrato que chegou como texto, sem numeração automática.
pub fn linhas_de_texto(texto: &str) -> Vec<zylos_word::vista::Linha> {
    texto
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| zylos_word::vista::Linha {
            numero: None,
            texto: l.to_string(),
        })
        .collect()
}

/// O texto de fora sem as linhas "===" que separam os dados da instrução.
pub(crate) fn sem_cerca(texto: &str) -> String {
    texto.replace("===", "= = =")
}
