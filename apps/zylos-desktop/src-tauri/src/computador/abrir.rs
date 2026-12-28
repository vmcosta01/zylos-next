//! Abrir programa e site (88.2): o que se abre sai da lista que a pessoa liberou; nada do
//! texto do modelo passa por interpretador de comandos nem vira argumento de programa.

use super::regras::{self, ControleComputador};

/// Nomes de navegadores conhecidos, em minúsculas.
const NAVEGADORES: &[&str] = &["chrome", "msedge", "firefox", "brave", "opera", "vivaldi"];

/// Recusa o que mudaria o sentido de um caminho ou viraria opção de programa.
fn nome_valido(s: &str) -> Result<(), String> {
    let proibido = |c: char| c.is_control() || matches!(c, '/' | '\\' | ':' | '"' | '%');
    if s.trim().is_empty() || s.chars().count() > 80 {
        return Err("o nome do programa deve ter de 1 a 80 caracteres".into());
    }
    if s.starts_with('-') || s.contains("..") || s.chars().any(proibido) {
        return Err("use só o nome do programa, sem pasta, opção nem aspas".into());
    }
    Ok(())
}

/// O nome pedido está escrito na lista do bot (nome inteiro, não só o começo)?
pub fn na_lista(regras: &ControleComputador, bot: &str, nome: &str) -> bool {
    regras
        .apps_do_bot(bot)
        .iter()
        .any(|l| regras::normalizar(l) == nome)
}

/// O programa pedido, normalizado, se este bot pode abrir: está escrito na lista dele (nome
/// inteiro, não só o começo) ou o bot está no modo computador inteiro.
pub fn programa(regras: &ControleComputador, bot: &str, pedido: &str) -> Result<String, String> {
    nome_valido(pedido)?;
    let nome = regras::normalizar(pedido);
    if na_lista(regras, bot, &nome) {
        return Ok(nome);
    }
    if !regras.inteiro(bot) {
        let liberados = regras.apps_do_bot(bot);
        let lista = match liberados {
            [] => String::new(),
            nomes => format!("; liberados: {}", nomes[..nomes.len().min(20)].join(", ")),
        };
        return Err(format!(
            "o programa \"{pedido}\" não está liberado para o bot {bot}{lista} (Preferências → Controle do computador)"
        ));
    }
    if regras::fora_do_inteiro(&nome) || regras.bloqueio(&nome).is_some() {
        return Err(regras::recusa_fora_do_inteiro(pedido));
    }
    Ok(nome)
}

/// O navegador em que este bot abre sites: o primeiro da lista dele; no modo computador
/// inteiro, sem navegador na lista, o primeiro instalado que `instalado` achar.
pub fn navegador(
    regras: &ControleComputador,
    bot: &str,
    instalado: impl Fn(&str) -> bool,
) -> Result<String, String> {
    let da_lista: Vec<String> = regras
        .apps_do_bot(bot)
        .iter()
        .map(|l| regras::normalizar(l))
        .filter(|n| NAVEGADORES.contains(&n.as_str()))
        .collect();
    if let Some(n) = da_lista.iter().find(|n| instalado(n)) {
        return Ok(n.clone());
    }
    if let Some(n) = da_lista.first() {
        return Ok(n.clone());
    }
    if regras.inteiro(bot) {
        if let Some(n) = NAVEGADORES.iter().find(|n| instalado(n)) {
            return Ok((*n).to_string());
        }
    }
    Err(format!(
        "nenhum navegador liberado para o bot {bot}: a pessoa precisa pôr um na lista ({})",
        NAVEGADORES.join(", ")
    ))
}

/// O site pedido: só http e https, sem usuário nem senha. Quem abre usa o texto do `Url`, que
/// já escapa espaço e aspas.
pub fn site(regras: &ControleComputador, url: &str) -> Result<reqwest::Url, String> {
    if url.chars().count() > 2000 {
        return Err("o endereço passa de 2000 caracteres".into());
    }
    let u = reqwest::Url::parse(url.trim()).map_err(|e| format!("endereço inválido: {e}"))?;
    if !matches!(u.scheme(), "http" | "https") {
        return Err("só abro endereços http e https".into());
    }
    let Some(host) = u.host_str() else {
        return Err("o endereço não tem site".into());
    };
    if !u.username().is_empty() || u.password().is_some() {
        return Err("o endereço não pode levar usuário nem senha".into());
    }
    if let Some(b) = regras.bloqueio(host) {
        return Err(format!("o site está bloqueado (endereço com \"{b}\")"));
    }
    if u.as_str()
        .chars()
        .any(|c| c.is_control() || c == ' ' || c == '"')
    {
        return Err("o endereço tem caractere proibido".into());
    }
    Ok(u)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn regras(apps: &[&str], inteiro: bool) -> ControleComputador {
        let mut r = ControleComputador::default();
        r.apps_por_bot
            .insert("bot".into(), apps.iter().map(|s| s.to_string()).collect());
        if inteiro {
            r.computador_inteiro.push("bot".into());
        }
        r
    }

    #[test]
    fn programa_so_da_lista_e_pelo_nome_inteiro() {
        let r = regras(&["Bloco de Notas", "notepad"], false);
        assert_eq!(programa(&r, "bot", "NOTEPAD.exe").unwrap(), "notepad");
        assert_eq!(
            programa(&r, "bot", "bloco de notas").unwrap(),
            "bloco de notas"
        );
        for p in ["notepad++", "note", "calc"] {
            assert!(programa(&r, "bot", p).is_err(), "{p}");
        }
        assert!(programa(&r, "outro", "notepad").is_err());
    }

    #[test]
    fn recusa_lista_os_liberados() {
        let r = regras(&["Calculadora", "Bloco de Notas"], false);
        let e = programa(&r, "bot", "Paint").unwrap_err();
        assert!(e.contains("liberados: Calculadora, Bloco de Notas"), "{e}");
        let r = regras(&[], false);
        let e = programa(&r, "bot", "Paint").unwrap_err();
        assert!(!e.contains("liberados:"), "{e}");
    }

    #[test]
    fn nomes_que_virariam_caminho_ou_opcao_sao_recusados() {
        let longo = "a".repeat(81);
        for p in [
            "", " ", "-x", "a/b", "a\\b", "c:a", "a\"b", "a..b", "a\tb", "%x%", &longo,
        ] {
            assert!(
                programa(&regras(&[p], true), "bot", p).is_err(),
                "{p:?} mesmo na lista"
            );
        }
    }

    #[test]
    fn modo_inteiro_abre_o_que_nao_esta_na_lista_menos_terminais_e_senhas() {
        let r = regras(&[], true);
        assert_eq!(programa(&r, "bot", "excel").unwrap(), "excel");
        for p in [
            "cmd",
            "PowerShell",
            "Windows PowerShell ISE",
            "Prompt de Comando",
            "regedit",
            "KeePass",
            "Banco do Brasil",
        ] {
            assert!(programa(&r, "bot", p).is_err(), "{p}");
        }
        assert!(programa(&regras(&["cmd"], true), "bot", "cmd").is_ok());
    }

    #[test]
    fn navegador_da_lista_ou_o_instalado_no_modo_inteiro() {
        let r = regras(&["notepad", "Firefox", "chrome"], false);
        assert_eq!(navegador(&r, "bot", |_| false).unwrap(), "firefox");
        let r = regras(&["notepad"], false);
        assert!(navegador(&r, "bot", |_| true).is_err());
        let r = regras(&[], true);
        assert_eq!(navegador(&r, "bot", |n| n == "msedge").unwrap(), "msedge");
        assert!(navegador(&r, "bot", |_| false).is_err());
    }

    #[test]
    fn navegador_prefere_o_primeiro_instalado_da_lista() {
        let r = regras(&["Firefox", "chrome"], false);
        assert_eq!(navegador(&r, "bot", |n| n == "chrome").unwrap(), "chrome");
        assert_eq!(navegador(&r, "bot", |_| false).unwrap(), "firefox");
    }

    #[test]
    fn site_so_http_sem_senha_e_fora_dos_bloqueados() {
        let r = ControleComputador::default();
        let abre = |u: &str| site(&r, u);
        assert!(abre("https://exemplo.com/caminho?q=1").is_ok());
        assert!(!abre("http://exemplo.com/a b\"c")
            .unwrap()
            .as_str()
            .contains(['"', ' ']));
        for u in [
            "file:///etc/passwd",
            "javascript:alert(1)",
            "https://u:s@x.com",
            "https://u@x.com",
            "https://",
            "exemplo.com",
            "https://www.nubank.com.br",
            "https://banco.exemplo.com",
        ] {
            assert!(abre(u).is_err(), "{u}");
        }
        assert!(abre(&format!("https://exemplo.com/{}", "a".repeat(2000))).is_err());
    }
}
