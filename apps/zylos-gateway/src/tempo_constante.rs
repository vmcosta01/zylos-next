//! Comparação em tempo constante para segredos (tokens, assinaturas, desafios PKCE).
//!
//! Não para no primeiro byte diferente, então o tempo da resposta não entrega o prefixo certo.
//! O tamanho pode vazar (comparar tamanhos diferentes devolve `false` na hora); por isso compare
//! valores de tamanho fixo (hash, HMAC) ou públicos no tamanho.

/// `true` se `a` e `b` são iguais, sem curto-circuito no conteúdo.
pub fn iguais(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compara() {
        assert!(iguais(b"abc", b"abc"));
        assert!(iguais(b"", b""));
        assert!(!iguais(b"abc", b"abd"));
        assert!(!iguais(b"abc", b"ab"));
        assert!(!iguais(b"", b"a"));
    }
}
