//! Cortes de texto que não quebram caractere UTF-8 (saídas de ferramenta grandes demais).

/// Os primeiros `max` caracteres; se cortou, acrescenta `nota(total_de_caracteres)`.
pub(crate) fn inicio(t: &str, max: usize, nota: impl FnOnce(usize) -> String) -> String {
    let n = t.chars().count();
    if n <= max {
        return t.to_string();
    }
    let mut s: String = t.chars().take(max).collect();
    s.push_str(&nota(n));
    s
}

/// Os últimos `max` caracteres; se cortou, põe `nota(total_de_caracteres)` antes.
pub(crate) fn fim(t: &str, max: usize, nota: impl FnOnce(usize) -> String) -> String {
    let n = t.chars().count();
    if n <= max {
        return t.to_string();
    }
    let s: String = t.chars().skip(n - max).collect();
    format!("{}{s}", nota(n))
}

/// Corta `s` em no máximo `max` bytes, recuando até uma fronteira de caractere; `true` se cortou.
pub(crate) fn truncar_bytes(s: &mut String, max: usize) -> bool {
    if s.len() <= max {
        return false;
    }
    let mut c = max;
    while !s.is_char_boundary(c) {
        c -= 1;
    }
    s.truncate(c);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corta_por_caractere_e_por_byte() {
        assert_eq!(inicio("ação", 10, |n| format!("[{n}]")), "ação");
        assert_eq!(inicio("ação", 2, |n| format!("[{n}]")), "aç[4]");
        assert_eq!(fim("ação", 2, |n| format!("[{n}]")), "[4]ão");
        let mut s = "aç".to_string(); // 'ç' ocupa 2 bytes: cortar em 2 recua para 1
        assert!(truncar_bytes(&mut s, 2));
        assert_eq!(s, "a");
        let mut s = "ok".to_string();
        assert!(!truncar_bytes(&mut s, 5));
        assert_eq!(s, "ok");
    }
}
