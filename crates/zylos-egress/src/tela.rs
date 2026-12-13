//! Texto de modelo ou de ferramenta pronto para a tela (F58.5).
//!
//! Antes de mostrar no terminal, no cockpit, no Telegram ou num comentário de CI, tira o que
//! deixaria o texto se passar por saída do sistema: sequências ANSI (cores, apagar linha, título
//! da janela, link escondido OSC 8), controles C0/C1, retorno de carro sozinho (voltaria ao
//! início da linha e escreveria "✔ PASS" por cima) e controles bidi (embaralham a ordem que se
//! vê). ZWJ/ZWNJ e seletores de variação ficam: emoji e escritas reais usam.
//! Rascunho do GPTAstra (GhostCLI), conferido.

use std::borrow::Cow;
use std::str::Chars;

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

#[cfg(test)]
mod testes {
    use super::*;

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
