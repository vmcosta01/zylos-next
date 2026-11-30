//! Porta de depuração da WebView2 para os testes de ponta a ponta no Windows.
//!
//! O msedgedriver só acha a WebView2 do app pela porta de depuração do Chromium. A variável
//! `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` não bastou no runner, então o próprio app passa
//! `--remote-debugging-port` quando `ZYLOS_DESKTOP_PORTA_DEPURACAO` está definida. Sem a
//! variável nada muda. A porta só escuta em 127.0.0.1, e quem define variáveis de ambiente do
//! processo do usuário já controla o app de qualquer jeito.

/// A variável que liga a porta.
pub const VARIAVEL: &str = "ZYLOS_DESKTOP_PORTA_DEPURACAO";

/// O que o wry passa por padrão; quem troca os argumentos precisa repetir.
const PADRAO_WRY: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection";

/// Os argumentos da WebView2 para o valor da variável, ou `None` se ela não vale uma porta.
pub fn argumentos(valor: Option<&str>) -> Option<String> {
    let porta: u16 = valor?.trim().parse().ok().filter(|p| *p != 0)?;
    Some(format!("{PADRAO_WRY} --remote-debugging-port={porta}"))
}

/// Os argumentos para o ambiente atual.
pub fn do_ambiente() -> Option<String> {
    argumentos(std::env::var(VARIAVEL).ok().as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn porta_valida_liga_a_depuracao_e_mantem_o_padrao() {
        let a = argumentos(Some(" 9333 ")).unwrap();
        assert!(a.contains("--remote-debugging-port=9333"));
        assert!(a.contains(PADRAO_WRY));
    }

    #[test]
    fn sem_variavel_ou_valor_ruim_nao_muda_nada() {
        assert_eq!(argumentos(None), None);
        assert_eq!(argumentos(Some("")), None);
        assert_eq!(argumentos(Some("abc")), None);
        assert_eq!(argumentos(Some("0")), None);
        assert_eq!(argumentos(Some("70000")), None);
    }
}
