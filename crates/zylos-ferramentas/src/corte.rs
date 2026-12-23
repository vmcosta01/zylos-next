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

/// F80.1: 1/3 do começo e 2/3 do fim de `t`, somando até `max` caracteres, com uma linha no
/// meio dizendo quanto saiu; `None` se `t` cabe. Não parte linha, a não ser que ela seja
/// comprida demais.
pub fn meio(t: &str, max: usize) -> Option<String> {
    let n = t.chars().count();
    if n <= max {
        return None;
    }
    let byte = |c: usize| t.char_indices().nth(c).map_or(t.len(), |(i, _)| i);
    let mut a = byte(max / 3);
    if let Some(i) = t[..a].rfind('\n').filter(|i| *i >= a / 2) {
        a = i + 1;
    }
    let mut b = byte(n - (max - max / 3));
    if let Some(i) = t[b..].find('\n').filter(|i| *i < (t.len() - b) / 2) {
        b += i + 1;
    }
    let (comeco, fora, fim) = (&t[..a], &t[a..b], &t[b..]);
    let quebra = if comeco.is_empty() || comeco.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    let caracteres = fora.chars().count();
    let nota = match fora.matches('\n').count() {
        0 => format!("[… {caracteres} caracteres omitidos do meio …]"),
        linhas => format!(
            "[… {linhas} linhas ({caracteres} caracteres) omitidas do meio; a saída tem {} linhas …]",
            t.lines().count()
        ),
    };
    Some(format!("{comeco}{quebra}{nota}\n{fim}"))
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
    fn meio_guarda_as_linhas_do_comeco_e_do_fim() {
        let mut t: String = (1..5_000).map(|i| format!("linha {i}: ação\n")).collect();
        t.push_str("FALHA: o valor esperado era 5");
        let s = meio(&t, 20_000).unwrap();
        assert!(s.starts_with("linha 1: ação\n"));
        assert!(s.ends_with("\nFALHA: o valor esperado era 5"));
        let (nota, resto): (Vec<&str>, Vec<&str>) = s.lines().partition(|l| l.starts_with("[… "));
        assert!(resto.iter().all(|l| t.lines().any(|x| x == *l)));
        let fora: usize = nota[0].split(' ').nth(1).unwrap().parse().unwrap();
        assert_eq!(resto.len() + fora, t.lines().count());
        assert!(resto.iter().map(|l| l.chars().count() + 1).sum::<usize>() <= 20_001);
    }

    #[test]
    fn meio_corta_linha_gigante_por_caractere() {
        assert_eq!(meio("ação", 4), None);
        assert_eq!(
            meio(&"ç".repeat(10), 6).unwrap(),
            "çç\n[… 4 caracteres omitidos do meio …]\nçççç"
        );
    }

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
