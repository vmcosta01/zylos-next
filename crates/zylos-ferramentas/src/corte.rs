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

/// Uma linha de busca: `caminho:número:`. O caminho não pode ser só dígitos (um relógio
/// `12:30:45` não conta) nem URL, e a letra de unidade do Windows (`C:\x.rs:3:`) faz parte dele.
fn linha_de_busca(l: &str) -> bool {
    let b = l.as_bytes();
    let unidade = b.len() > 2 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\';
    let inicio = if unidade { 2 } else { 0 };
    let Some(fim) = l[inicio..].find(':').map(|i| i + inicio) else {
        return false;
    };
    let (caminho, resto) = (&l[..fim], &l[fim + 1..]);
    let Some((numero, achado)) = resto.split_once(':') else {
        return false;
    };
    if diagnostico(achado) {
        return false;
    }
    let so_digitos = |t: &str| t.bytes().all(|c| c.is_ascii_digit());
    !so_digitos(caminho) && !numero.is_empty() && so_digitos(numero)
}

/// O gcc e outros compiladores escrevem `arquivo:linha:coluna: error: ...`: tem cara de busca,
/// mas o erro que importa costuma estar no fim, e a amostra o esconderia.
fn diagnostico(achado: &str) -> bool {
    let sem_coluna = achado.trim_start_matches(|c: char| c.is_ascii_digit() || c == ':');
    let t = sem_coluna.trim_start();
    ["error:", "fatal error:", "warning:", "note:"]
        .iter()
        .any(|p| t.starts_with(p))
}

/// Amostra de uma lista de resultados de busca: só linhas inteiras do começo, até `max`
/// caracteres, e no fim a linha dizendo quantos de quantos vieram. `None` se `t` cabe em
/// `max` ou se não tem forma de busca (pelo menos 5 linhas não vazias, 90% delas de busca).
pub fn busca(t: &str, max: usize) -> Option<String> {
    if t.chars().count() <= max {
        return None;
    }
    let linhas: Vec<&str> = t.lines().filter(|l| !l.is_empty()).collect();
    let de_busca = linhas.iter().filter(|l| linha_de_busca(l)).count();
    if linhas.len() < 5 || de_busca * 10 < linhas.len() * 9 {
        return None;
    }
    let mut usados = 0;
    let n = linhas
        .iter()
        .take_while(|l| {
            usados += l.chars().count() + 1;
            usados <= max
        })
        .count();
    let amostra = match n {
        0 => linhas[0].chars().take(max).collect(),
        _ => linhas[..n].join("\n"),
    };
    let presentes = linhas[..n.max(1)]
        .iter()
        .filter(|l| linha_de_busca(l))
        .count();
    let total = linhas.iter().filter(|l| linha_de_busca(l)).count();
    Some(format!(
        "{amostra}\n[AMOSTRA: os primeiros {} de {} resultados; a lista foi cortada no fim]",
        presentes, total
    ))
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
    fn amostra_conta_so_resultados() {
        let mut t = String::new();
        for _ in 0..3 {
            t.push_str("cabeçalho de busca\n");
        }
        for i in 1..=40 {
            t.push_str(&format!("src/a.c:{i}:achado número {i}\n"));
        }
        let s = busca(&t, 500).unwrap();
        let vieram = s.lines().filter(|l| l.starts_with("src/a.c:")).count();
        assert!((1..40).contains(&vieram), "{s}");
        assert!(
            s.contains(&format!("os primeiros {vieram} de 40 resultados")),
            "{s}"
        );
    }

    #[test]
    fn saida_de_compilador_nao_vira_amostra() {
        let mut t: String = (1..50)
            .map(|i| format!("src/a.c:{i}:5: warning: variável sem uso\n"))
            .collect();
        t.push_str("src/a.c:99:1: error: falta ponto e vírgula\n");
        assert!(busca(&t, 500).is_none());
        assert!(meio(&t, 500).unwrap().contains("falta ponto e vírgula"));
    }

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
    fn busca_corta_no_fim_em_linha_inteira() {
        let mut t = String::new();
        for i in 1..=20 {
            t.push_str(&format!("src/arquivo.rs:{i}: achado {i}\n"));
        }
        let s = busca(&t, 100).unwrap();
        let linhas: Vec<&str> = s.lines().collect();
        assert_eq!(
            linhas[3],
            "[AMOSTRA: os primeiros 3 de 20 resultados; a lista foi cortada no fim]"
        );
        assert_eq!(linhas[0], "src/arquivo.rs:1: achado 1");
        assert_eq!(linhas[2], "src/arquivo.rs:3: achado 3");
        assert!(linhas[..3].iter().all(|l| linha_de_busca(l)));
    }

    #[test]
    fn linha_de_busca_com_dois_pontos_no_conteudo() {
        assert!(linha_de_busca("src/a.rs:12: fn f(a: u32) -> Vec<x::Y>"));
        assert!(!linha_de_busca("http://host:80:x"));
        assert!(!linha_de_busca("nota: 3: x"));
    }

    #[test]
    fn busca_conta_caminho_do_windows() {
        let mut t = String::new();
        for i in 1..=10 {
            t.push_str(&format!("C:\\projeto\\src\\y.rs:{i}: achado {i}\n"));
        }
        assert!(busca(&t, 50).is_some());
    }

    #[test]
    fn busca_nao_confunde_relogio_nem_log_comum() {
        let mut t = String::new();
        for i in 1..=10 {
            t.push_str(&format!("12:30:45: mensagem {i}\n"));
        }
        assert_eq!(busca(&t, 10), None);
        let mut t = String::new();
        for i in 1..=10 {
            t.push_str(&format!("linha {i} comum\n"));
        }
        assert_eq!(busca(&t, 10), None);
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
