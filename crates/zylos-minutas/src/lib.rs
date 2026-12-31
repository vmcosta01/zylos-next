//! Contratos de ponta a ponta (F83): revisão cláusula por cláusula a partir de um lado, com cada
//! base legal conferida, e a minuta montada de uma proposta comercial sem inventar nada.
//!
//! Aqui não há rede nem modelo: cada parte escreve a instrução para o modelo e confere a resposta.
//! [`word`] junta tudo sobre o `.docx`; os bots usam por [`ferramentas`] e as pessoas por
//! `zylos contrato`.

pub mod clausulas;
pub mod conferencia;
pub mod ferramentas;
pub mod mecanica;
pub mod montar;
pub mod proposta;
pub mod revisao;
pub mod word;

// peça solta: usada pelo exemplo `banca_contratos`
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

/// O primeiro JSON da resposta de um modelo, a partir de `abre`. Aceita texto em volta e quebra de
/// linha crua dentro de um valor, que os modelos escrevem e o JSON proíbe.
pub(crate) fn json_da_resposta<T: serde::de::DeserializeOwned>(
    resposta: &str,
    abre: char,
) -> Result<T, String> {
    let inicio = resposta
        .find(abre)
        .ok_or_else(|| format!("a resposta não tem um JSON começado por {abre:?}"))?;
    let limpo: String = resposta[inicio..]
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    // Pelo `Value` porque o modelo às vezes repete um campo: aí vale o último.
    let valor: serde_json::Value = serde_json::Deserializer::from_str(&limpo)
        .into_iter()
        .next()
        .ok_or("a resposta não tem um JSON")?
        .map_err(|e| format!("a resposta não é o JSON pedido: {e}"))?;
    serde_json::from_value(valor).map_err(|e| format!("a resposta não é o JSON pedido: {e}"))
}
