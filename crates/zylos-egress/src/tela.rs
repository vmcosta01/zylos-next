//! Texto de modelo ou de ferramenta pronto para a tela (F58.5).
//!
//! Antes de mostrar no terminal, no cockpit, no Telegram ou num comentário de CI, tira o que
//! deixaria o texto se passar por saída do sistema: sequências ANSI (cores, apagar linha, título
//! da janela, link escondido OSC 8), controles C0/C1, retorno de carro sozinho (voltaria ao
//! início da linha e escreveria "✔ PASS" por cima) e controles bidi (embaralham a ordem que se
//! vê). ZWJ/ZWNJ e seletores de variação ficam: emoji e escritas reais usam.
//!
//! No pedido de aprovação, tirar não basta: `rela<U+202E>txt.exe` sem o controle ainda esconde
//! que alguém tentou enganar. Ali, [`marcar`] e [`escapar_json`] deixam o caractere à vista.
//! Rascunho do GPTAstra (GhostCLI), conferido.

use std::borrow::Cow;
use std::str::Chars;

use serde_json::Value;

/// Controles bidi e tags Unicode: mudam a ordem ou escondem texto.
fn bidi_ou_tag(c: char) -> bool {
    matches!(c,
        '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200E}' | '\u{200F}' | '\u{061C}'
        | '\u{E0000}'..='\u{E007F}')
}

/// true se `limpar` mudaria o texto.
pub fn precisa_limpar(texto: &str) -> bool {
    texto
        .chars()
        .any(|c| (c.is_control() && c != '\n' && c != '\t') || bidi_ou_tag(c))
}

/// Pula até o primeiro final de CSI (U+0040..=U+007E) ou o fim.
fn pular_csi(chars: &mut Chars<'_>) {
    for c in chars.by_ref() {
        if ('\u{40}'..='\u{7E}').contains(&c) {
            break;
        }
    }
}

/// Pula até BEL (se `bel`), ST de 8 bits, `ESC \` ou o fim.
fn pular_ate_st(chars: &mut Chars<'_>, bel: bool) {
    while let Some(c) = chars.next() {
        match c {
            '\u{07}' if bel => break,
            '\u{9C}' => break,
            '\u{1B}' if chars.clone().next() == Some('\\') => {
                chars.next();
                break;
            }
            _ => {}
        }
    }
}

/// Texto pronto para a tela. Devolve `Cow::Borrowed` quando nada muda (o caso comum).
///
/// # Examples
/// ```
/// assert_eq!(zylos_egress::tela::limpar("ok\x1b[2K\r✔ PASS"), "ok\n✔ PASS");
/// ```
pub fn limpar(texto: &str) -> Cow<'_, str> {
    if !precisa_limpar(texto) {
        return Cow::Borrowed(texto);
    }
    let mut out = String::with_capacity(texto.len());
    let mut chars = texto.chars();
    while let Some(c) = chars.next() {
        match c {
            '\u{1B}' => match chars.next() {
                Some('[') => pular_csi(&mut chars),
                Some(']') => pular_ate_st(&mut chars, true),
                Some('P' | 'X' | '^' | '_') => pular_ate_st(&mut chars, false),
                _ => {}
            },
            '\u{9B}' => pular_csi(&mut chars),
            '\u{9D}' => pular_ate_st(&mut chars, true),
            '\u{90}' | '\u{98}' | '\u{9E}' | '\u{9F}' => pular_ate_st(&mut chars, false),
            // CR sozinho vira quebra de linha; CRLF vira LF (o '\n' vem na próxima volta).
            '\r' if chars.clone().next() != Some('\n') => out.push('\n'),
            '\n' | '\t' => out.push(c),
            c if c.is_control() || bidi_ou_tag(c) => {}
            c => out.push(c),
        }
    }
    Cow::Owned(out)
}

/// Caractere que a pessoa não vê, ou que troca a ordem do que ela vê. ZWJ e ZWNJ depois de
/// emoji ou de escrita que os usa (persa, hindi) são legítimos e ficam.
fn escondido(anterior: Option<char>, c: char) -> bool {
    match c {
        '\u{200C}' | '\u{200D}' => anterior.is_none_or(|a| a < '\u{0590}'),
        '\u{00AD}'
        | '\u{034F}'
        | '\u{115F}'
        | '\u{1160}'
        | '\u{180E}'
        | '\u{3164}'
        | '\u{FFA0}'
        | '\u{FFF9}'..='\u{FFFB}'
        | '\u{E0000}'..='\u{E0FFF}' => true,
        c => bidi_ou_tag(c) || crate::injecao::invisivel(c),
    }
}

/// Troca por `marca` cada caractere que `trocar(anterior, c, próximo)` aponta.
fn com_marca(
    texto: &str,
    trocar: impl Fn(Option<char>, char, Option<char>) -> bool,
    marca: impl Fn(char, &mut String),
) -> Cow<'_, str> {
    let mut out: Option<String> = None;
    let mut anterior = None;
    let mut chars = texto.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if trocar(anterior, c, chars.peek().map(|p| p.1)) {
            marca(c, out.get_or_insert_with(|| texto[..i].to_string()));
        } else if let Some(o) = &mut out {
            o.push(c);
        }
        anterior = Some(c);
    }
    out.map_or(Cow::Borrowed(texto), Cow::Owned)
}

/// O texto com cada caractere escondido ou de controle à vista, para a pessoa que aprova.
/// Só para mostrar: a ferramenta recebe o original.
///
/// # Examples
/// ```
/// assert_eq!(zylos_egress::tela::marcar("rela\u{202e}txt.exe"), "rela⟨U+202E⟩txt.exe");
/// ```
pub fn marcar(texto: &str) -> Cow<'_, str> {
    com_marca(
        texto,
        |anterior, c, proximo| match c {
            '\n' | '\t' => false,
            '\r' => proximo != Some('\n'),
            c => c.is_control() || escondido(anterior, c),
        },
        |c, o| o.push_str(&format!("⟨U+{:04X}⟩", c as u32)),
    )
}

/// [`marcar`] em todos os textos (e nomes de campo) de um JSON.
pub fn marcar_json(v: &Value) -> Value {
    match v {
        Value::String(s) => Value::String(marcar(s).into_owned()),
        Value::Array(l) => l.iter().map(marcar_json).collect(),
        Value::Object(o) => o
            .iter()
            .map(|(k, v)| (marcar(k).into_owned(), marcar_json(v)))
            .collect(),
        outro => outro.clone(),
    }
}

/// Um JSON já escrito, com os caracteres escondidos como `\uXXXX`: a pessoa vê, e quem lê o
/// JSON recebe o mesmo valor.
///
/// # Examples
/// ```
/// let j = "{\"caminho\":\"rela\u{202e}txt.exe\"}";
/// assert_eq!(zylos_egress::tela::escapar_json(j), r#"{"caminho":"rela\u202etxt.exe"}"#);
/// ```
pub fn escapar_json(json: &str) -> Cow<'_, str> {
    com_marca(
        json,
        // Os controles ASCII dentro de texto o JSON já escapa; fora dele são só espaço.
        |anterior, c, _| (c >= '\u{7F}' && c.is_control()) || escondido(anterior, c),
        |c, o| {
            for u in c.encode_utf16(&mut [0; 2]) {
                o.push_str(&format!("\\u{u:04x}"));
            }
        },
    )
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn caractere_escondido_fica_a_vista_e_o_json_guarda_o_valor() {
        assert_eq!(
            marcar("a\u{200B}b\u{1b}[2K\rc"),
            "a⟨U+200B⟩b⟨U+001B⟩[2K⟨U+000D⟩c"
        );
        assert_eq!(marcar("rel\u{200D}atorio"), "rel⟨U+200D⟩atorio");
        // O que é legítimo não muda: quebra de linha, emoji composto, persa com ZWNJ, acento.
        for t in ["ação\r\n\tfim", "👩\u{200D}💻 ❤\u{FE0F}", "می\u{200C}خواهم"] {
            assert!(matches!(marcar(t), Cow::Borrowed(_)), "{t:?}");
            assert!(matches!(escapar_json(t), Cow::Borrowed(_)), "{t:?}");
        }
        let v = serde_json::json!({"a\u{2066}": ["x\u{E0041}y\u{202E}", 1, null], "b": "c:\\u\n"});
        let j = v.to_string();
        let escapado = escapar_json(&j);
        assert!(escapado.contains("x\\udb40\\udc41y\\u202e"), "{escapado}");
        assert_eq!(serde_json::from_str::<Value>(&escapado).unwrap(), v);
        assert_eq!(
            marcar_json(&v),
            serde_json::json!({"a⟨U+2066⟩": ["x⟨U+E0041⟩y⟨U+202E⟩", 1, null], "b": "c:\\u\n"})
        );
    }

    const CASOS: &[(&str, &str)] = &[
        ("ok\x1b[2K\r✔ PASS", "ok\n✔ PASS"),
        ("\x1b[31mERRO\x1b[0m", "ERRO"),
        ("\x1b]0;hack\x07fim", "fim"),
        ("\x1b]8;;https://x\x1b\\clique\x1b]8;;\x1b\\", "clique"),
        ("a\x1b[31", "a"),
        ("\u{9B}31mX", "X"),
        ("\u{9D}0;t\u{9C}Y", "Y"),
        ("\x1bPq#0;2\x1b\\Z", "Z"),
        ("abc\x08\x08d", "abcd"),
        ("a\u{202E}cba", "acba"),
        ("x\u{E0041}y", "xy"),
        ("\r\n", "\n"),
        ("a\rb", "a\nb"),
        ("sino\x07", "sino"),
    ];

    #[test]
    fn neutraliza_cada_truque() {
        for (entrada, saida) in CASOS {
            assert!(precisa_limpar(entrada), "{entrada:?}");
            assert_eq!(limpar(entrada), *saida, "{entrada:?}");
        }
    }

    #[test]
    fn texto_comum_passa_sem_copiar() {
        for t in [
            "acentuação, 中文, emoji 👍🏽",
            "👨\u{200D}👩\u{200D}👧",
            "❤\u{FE0F}",
            "tab\tlinha\n",
        ] {
            assert!(!precisa_limpar(t), "{t:?}");
            assert!(matches!(limpar(t), Cow::Borrowed(_)), "{t:?}");
        }
    }
}
