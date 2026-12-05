// lsp/posicao.rs — conversão entre colunas UTF-16 (LSP) e caracteres, e busca de linhas.

/// Converte uma coluna em unidades UTF-16 (0-based, padrão LSP) para índice em caracteres.
/// Satura no fim da linha.
pub fn utf16_para_char(linha: &str, col_utf16: u32) -> u32 {
    let mut unidades = 0u32;
    for (i, c) in linha.chars().enumerate() {
        let n = c.len_utf16() as u32;
        if unidades + n > col_utf16 {
            return i as u32;
        }
        unidades += n;
    }
    linha.chars().count() as u32
}

/// Converte uma coluna em caracteres (0-based) para unidades UTF-16 (padrão LSP).
/// Satura no fim da linha.
pub fn char_para_utf16(linha: &str, col_char: u32) -> u32 {
    linha
        .chars()
        .take(col_char as usize)
        .map(|c| c.len_utf16() as u32)
        .sum()
}

/// Retorna a linha `n0` (0-based) do texto, sem `\r`. String vazia se não existir.
pub fn linha_de(texto: &str, n0: u32) -> &str {
    texto.lines().nth(n0 as usize).unwrap_or("")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emoji_ocupa_duas_unidades_utf16() {
        let linha = "aé😀b"; // 😀 = 2 unidades UTF-16
                             // UTF-16: a(0) é(1) 😀(2..4) b(4)
        assert_eq!(utf16_para_char(linha, 2), 2); // início do 😀
        assert_eq!(utf16_para_char(linha, 3), 2); // segunda metade do 😀 continua no mesmo char
        assert_eq!(utf16_para_char(linha, 4), 3); // 'b'
        assert_eq!(char_para_utf16(linha, 2), 2);
        assert_eq!(char_para_utf16(linha, 3), 4); // 'b' está na unidade 4
    }

    #[test]
    fn coluna_alem_do_fim_satura() {
        let linha = "abc";
        assert_eq!(utf16_para_char(linha, 100), 3);
        assert_eq!(char_para_utf16(linha, 100), 3);
    }

    #[test]
    fn linha_de_com_crlf() {
        let texto = "primeira\r\nsegunda\n";
        assert_eq!(linha_de(texto, 0), "primeira");
        assert_eq!(linha_de(texto, 1), "segunda");
        assert_eq!(linha_de(texto, 2), "");
        assert_eq!(linha_de(texto, 999), "");
    }
}
