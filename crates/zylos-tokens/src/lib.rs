//! Contagem de tokens num lugar só (F74.1).
//!
//! - [`Tokenizador`] (feature `tokenizador`): conta de verdade, com o `tokenizer.json` do
//!   modelo de busca.
//! - [`Aproximado`]: a queda para quem não tem o modelo, por caracteres e com razão medida.
//! - [`estimar`]: o orçamento dos modelos de conversa, cujo tokenizador o zylos não tem.

pub mod fidelidade;

/// Caracteres por token do multilingual-e5 em português, medido no corpus da avaliação da
/// busca (`evals/rag/corpus`): 2,98 (de 2,67 a 3,66 por documento; prosa jurídica dá 3,8).
/// Conferido pelo teste `razao_do_aproximado`, em `zylos-rag`.
pub const CARACTERES_POR_TOKEN: f64 = 3.0;

/// Conta os tokens de um texto.
pub trait Contador: Send + Sync {
    /// O nome entra na receita do corte: trocar de contador muda os pedaços.
    fn nome(&self) -> String;
    fn contar(&self, texto: &str) -> usize;
    /// `false` quando a contagem é estimada por caracteres.
    fn exato(&self) -> bool;
}

/// Caracteres ÷ [`CARACTERES_POR_TOKEN`], arredondado para cima.
#[derive(Debug, Default, Clone, Copy)]
pub struct Aproximado;

impl Contador for Aproximado {
    fn nome(&self) -> String {
        "aproximado".into()
    }

    fn contar(&self, texto: &str) -> usize {
        (texto.chars().count() as f64 / CARACTERES_POR_TOKEN).ceil() as usize
    }

    fn exato(&self) -> bool {
        false
    }
}

/// Estimativa para modelos de conversa: 4 caracteres por token, arredondado para cima.
pub fn estimar(texto: &str) -> usize {
    texto.chars().count().div_ceil(4)
}

/// O tokenizador do modelo, lido de um `tokenizer.json`, sem cortar nem completar o texto.
#[cfg(feature = "tokenizador")]
pub struct Tokenizador {
    nome: String,
    tok: tokenizers::Tokenizer,
}

#[cfg(feature = "tokenizador")]
impl Tokenizador {
    /// O nome é o da pasta do arquivo (`multilingual-e5-large`).
    pub fn abrir(caminho: &std::path::Path) -> Result<Self, String> {
        let erro = |e| format!("tokenizador: {}: {e}", caminho.display());
        let mut tok = tokenizers::Tokenizer::from_file(caminho).map_err(erro)?;
        tok.with_truncation(None).map_err(erro)?;
        tok.with_padding(None);
        let nome = caminho
            .parent()
            .and_then(|p| p.file_name())
            .map_or_else(|| "tokenizador".into(), |n| n.to_string_lossy().into());
        Ok(Tokenizador { nome, tok })
    }
}

#[cfg(feature = "tokenizador")]
impl Contador for Tokenizador {
    fn nome(&self) -> String {
        self.nome.clone()
    }

    fn contar(&self, texto: &str) -> usize {
        match self.tok.encode_fast(texto, false) {
            Ok(c) => c.len(),
            Err(_) => Aproximado.contar(texto),
        }
    }

    fn exato(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conta_caracteres_e_nao_bytes() {
        assert_eq!((Aproximado.contar(""), estimar("")), (0, 0));
        assert_eq!((Aproximado.contar("é"), estimar("éééé")), (1, 1));
        assert_eq!((Aproximado.contar("abcd"), estimar("abcde")), (2, 2));
        assert!(!Aproximado.exato());
    }

    #[cfg(feature = "tokenizador")]
    #[test]
    fn tokenizador_do_arquivo() {
        let pasta = std::env::temp_dir().join(format!("zylos-tokens-{}", std::process::id()));
        std::fs::create_dir_all(&pasta).unwrap();
        let arq = pasta.join("tokenizer.json");
        std::fs::write(
            &arq,
            r#"{"version":"1.0","truncation":null,"padding":null,"added_tokens":[],"normalizer":null,
               "pre_tokenizer":{"type":"Whitespace"},"post_processor":null,"decoder":null,
               "model":{"type":"WordLevel","vocab":{"ola":0,"mundo":1,"[UNK]":2},"unk_token":"[UNK]"}}"#,
        )
        .unwrap();
        let t = Tokenizador::abrir(&arq).unwrap();
        assert_eq!(t.contar("ola mundo"), 2);
        assert!(t.exato() && t.nome().starts_with("zylos-tokens-"));
        std::fs::remove_dir_all(&pasta).unwrap();
        let e = Tokenizador::abrir(&arq).err().unwrap();
        assert!(e.contains("tokenizer.json"), "{e}");
    }
}
