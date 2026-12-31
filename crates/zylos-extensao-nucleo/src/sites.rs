use serde::{Deserialize, Serialize};

/// Site liberado pelo usuário.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Site {
    pub host: String,
    pub com_subdominios: bool,
}

/// Resultado da avaliação de uma URL contra a lista de sites liberados.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Veredito {
    Liberado,
    NaoLiberado,
    Bloqueado { motivo: String },
}

/// Sufixos curtos demais para liberar como domínio inteiro.
const SUFIXOS_CURTOS: &[&str] = &[
    "com",
    "org",
    "net",
    "br",
    "com.br",
    "gov.br",
    "jus.br",
    "org.br",
    "net.br",
    "adv.br",
    "app",
    "dev",
    "io",
    "co",
    "github.io",
    "vercel.app",
    "co.uk",
    "org.uk",
    "com.au",
    "co.jp",
    "com.pt",
    "com.ar",
];

/// Hosts bloqueados de fábrica, com subdomínios.
const BLOQUEADOS: &[&str] = &[
    "bb.com.br",
    "bancobrasil.com.br",
    "caixa.gov.br",
    "itau.com.br",
    "bradesco.com.br",
    "santander.com.br",
    "nubank.com.br",
    "inter.co",
    "bancointer.com.br",
    "btgpactual.com",
    "c6bank.com.br",
    "sicoob.com.br",
    "sicredi.com.br",
    "banestes.com.br",
    "picpay.com",
    "mercadopago.com.br",
    "paypal.com",
    "pagbank.com.br",
    "pagseguro.uol.com.br",
    "wise.com",
    "1password.com",
    "bitwarden.com",
    "lastpass.com",
    "dashlane.com",
    "keepersecurity.com",
    "pass.proton.me",
    "passwords.google.com",
    "accounts.google.com",
    "login.microsoftonline.com",
    "login.live.com",
    "sso.acesso.gov.br",
    "appleid.apple.com",
    "chromewebstore.google.com",
    "microsoftedge.microsoft.com",
];

/// Extrai o host de uma URL, já normalizado.
///
/// Aceita só `http` e `https`. Devolve o host em minúsculas, sem porta,
/// sem usuário e sem ponto final; IPv6 fica com os colchetes.
/// Qualquer dúvida devolve `None`.
pub fn host_da_url(url: &str) -> Option<String> {
    // O navegador trata `\` como `/` e apaga tabulação e quebra de linha: na dúvida, recusa.
    if url
        .chars()
        .any(|c| c == '\\' || c.is_whitespace() || c.is_control())
    {
        return None;
    }
    let (esquema, resto) = url.split_once("://")?;
    if !esquema.eq_ignore_ascii_case("http") && !esquema.eq_ignore_ascii_case("https") {
        return None;
    }
    let resto = resto.split(['?', '#']).next().unwrap_or("");
    let autoridade = resto.split('/').next().unwrap_or("");
    if autoridade.is_empty() {
        return None;
    }
    let host = autoridade.rsplit('@').next().unwrap_or("");
    if host.is_empty() {
        return None;
    }
    if host.starts_with('[') {
        let fim = host.find(']')?;
        let dentro = &host[1..fim];
        if dentro.is_empty()
            || !dentro
                .chars()
                .all(|c| c.is_ascii_hexdigit() || c == ':' || c == '.')
        {
            return None;
        }
        return Some(format!("[{}]", dentro.to_ascii_lowercase()));
    }
    let host = host.split(':').next().unwrap_or("");
    if host.is_empty() {
        return None;
    }
    if !host
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.')
    {
        return None;
    }
    let host = host.strip_suffix('.').unwrap_or(host);
    if host.is_empty() || host.starts_with('.') || host.ends_with('.') || host.contains("..") {
        return None;
    }
    Some(host.to_ascii_lowercase())
}

/// Normaliza uma entrada de site: domínio, `*.domínio` ou URL inteira.
///
/// Recusa `*`, `*.com`, `com.br`, host vazio e qualquer espaço.
pub fn normalizar(entrada: &str) -> Result<Site, String> {
    let entrada = entrada.trim();
    if entrada.is_empty() {
        return Err("site vazio".to_string());
    }
    if entrada.chars().any(|c| c.is_whitespace()) {
        return Err("site com espaço".to_string());
    }
    if entrada.contains("://") {
        let host = host_da_url(entrada).ok_or_else(|| "url inválida".to_string())?;
        return validar_host(&host, false);
    }
    if let Some(host) = entrada.strip_prefix("*.") {
        return validar_host(&host.to_ascii_lowercase(), true);
    }
    if entrada.contains('*') {
        return Err("use * apenas no início, como *.exemplo.com".to_string());
    }
    let host = entrada.to_ascii_lowercase();
    validar_host(&host, false)
}

fn validar_host(host: &str, com_subdominios: bool) -> Result<Site, String> {
    // Endereço numérico e `localhost` só valem exatos.
    if eh_ip(host) || host == "localhost" {
        if com_subdominios {
            return Err("endereço numérico não tem subdomínio".to_string());
        }
        return Ok(Site {
            host: host.to_string(),
            com_subdominios,
        });
    }
    let rotulo_ruim = |r: &str| {
        r.is_empty()
            || r.starts_with('-')
            || r.ends_with('-')
            || !r.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    };
    if host.split('.').any(rotulo_ruim) {
        return Err("endereço de site inválido".to_string());
    }
    if !host.contains('.') || SUFIXOS_CURTOS.contains(&host) {
        return Err("domínio largo demais".to_string());
    }
    Ok(Site {
        host: host.to_string(),
        com_subdominios,
    })
}

/// Avalia uma URL contra a lista de sites liberados.
///
/// Bloqueados de fábrica vencem liberados. URL sem host válido é bloqueada.
pub fn avaliar(url: &str, liberados: &[Site]) -> Veredito {
    let Some(host) = host_da_url(url) else {
        return Veredito::Bloqueado {
            motivo: "url sem host válido".to_string(),
        };
    };
    if eh_ip(&host) {
        if liberados.iter().any(|s| s.host == host) {
            return Veredito::Liberado;
        }
        return Veredito::NaoLiberado;
    }
    for bloqueado in BLOQUEADOS {
        if host == *bloqueado || host.ends_with(&format!(".{bloqueado}")) {
            return Veredito::Bloqueado {
                motivo: format!("{bloqueado} bloqueado de fábrica"),
            };
        }
    }
    if host.ends_with(".b.br") {
        return Veredito::Bloqueado {
            motivo: "host .b.br bloqueado de fábrica".to_string(),
        };
    }
    for site in liberados {
        if site.host == host {
            return Veredito::Liberado;
        }
        if site.com_subdominios && !eh_ip(&site.host) && host.ends_with(&format!(".{}", site.host))
        {
            return Veredito::Liberado;
        }
    }
    Veredito::NaoLiberado
}

/// Existe site bloqueado de fábrica dentro deste domínio?
pub(crate) fn tem_bloqueado_dentro(dominio: &str) -> bool {
    let fim = format!(".{dominio}");
    BLOQUEADOS.iter().any(|b| b.ends_with(&fim))
}

fn eh_ip(host: &str) -> bool {
    if host.starts_with('[') {
        return true;
    }
    let partes: Vec<&str> = host.split('.').collect();
    if partes.len() != 4 {
        return false;
    }
    partes
        .iter()
        .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn site(host: &str, com_subdominios: bool) -> Site {
        Site {
            host: host.to_string(),
            com_subdominios,
        }
    }

    #[test]
    fn host_e_o_mesmo_que_o_navegador_abre() {
        for (url, host) in [
            ("https://Exemplo.COM:8443/caminho?x=1", "exemplo.com"),
            ("https://exemplo.com./", "exemplo.com"),
            ("https://exemplo.com@malicioso.com/", "malicioso.com"),
            (
                "https://malicioso.com/?u=https://exemplo.com",
                "malicioso.com",
            ),
            ("https://malicioso.com#@exemplo.com", "malicioso.com"),
            (
                "https://exemplo.com.malicioso.com",
                "exemplo.com.malicioso.com",
            ),
            ("https://[2001:DB8::1]:8443/", "[2001:db8::1]"),
        ] {
            assert_eq!(host_da_url(url).as_deref(), Some(host), "{url}");
        }
    }

    #[test]
    fn endereco_duvidoso_nao_tem_host() {
        for url in [
            "file:///etc/passwd",
            "chrome://extensions",
            "javascript:alert(1)",
            "https://exemplo.com\\@malicioso.com",
            "https://exemplo.com\t@malicioso.com",
            "https://exemplo.com @malicioso.com",
            "https://exemplo..com",
            "https://éxemplo.com",
            "https:///exemplo.com",
            "",
        ] {
            assert_eq!(host_da_url(url), None, "{url}");
            assert!(matches!(
                avaliar(url, &[site("exemplo.com", true)]),
                Veredito::Bloqueado { .. }
            ));
        }
    }

    #[test]
    fn normaliza_o_que_a_pessoa_digita() {
        assert_eq!(normalizar(" Exemplo.com "), Ok(site("exemplo.com", false)));
        assert_eq!(normalizar("*.exemplo.com"), Ok(site("exemplo.com", true)));
        assert_eq!(
            normalizar("https://www.exemplo.com/a?b=1"),
            Ok(site("www.exemplo.com", false))
        );
        assert_eq!(
            normalizar("http://localhost:3000/"),
            Ok(site("localhost", false))
        );
        assert_eq!(normalizar("127.0.0.1"), Ok(site("127.0.0.1", false)));
    }

    #[test]
    fn recusa_site_largo_ou_malformado() {
        for entrada in [
            "",
            "*",
            "*.com",
            "com.br",
            "*.com.br",
            "https://com.br/",
            "exemplo",
            "a b.com",
            "*.127.0.0.1",
            "ex*mplo.com",
            "-a.com",
            "exemplo.com/caminho",
        ] {
            assert!(normalizar(entrada).is_err(), "{entrada}");
        }
    }

    #[test]
    fn so_o_site_liberado_passa() {
        let liberados = [
            site("exemplo.com", false),
            site("tribunal.jus.br", true),
            site("127.0.0.1", true),
        ];
        assert_eq!(
            avaliar("https://exemplo.com/a", &liberados),
            Veredito::Liberado
        );
        assert_eq!(
            avaliar("https://sub.exemplo.com/", &liberados),
            Veredito::NaoLiberado
        );
        assert_eq!(
            avaliar("https://pje.tribunal.jus.br/", &liberados),
            Veredito::Liberado
        );
        assert_eq!(
            avaliar("https://outrotribunal.jus.br/", &liberados),
            Veredito::NaoLiberado
        );
        assert_eq!(avaliar("http://127.0.0.1/", &liberados), Veredito::Liberado);
        assert_eq!(
            avaliar("http://x.127.0.0.1/", &liberados),
            Veredito::NaoLiberado
        );
    }

    #[test]
    fn bloqueado_de_fabrica_vence_a_liberacao() {
        let liberados = [
            site("bb.com.br", true),
            site("banco.b.br", true),
            site("naobb.com.br", false),
        ];
        for url in [
            "https://bb.com.br/",
            "https://www2.bb.com.br/",
            "https://www.banco.b.br/",
        ] {
            assert!(
                matches!(avaliar(url, &liberados), Veredito::Bloqueado { .. }),
                "{url}"
            );
        }
        assert_eq!(
            avaliar("https://naobb.com.br/", &liberados),
            Veredito::Liberado
        );
    }
}
