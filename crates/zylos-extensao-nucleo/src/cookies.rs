//! Quais cookies de um site vão para o login de um bot (F32.14). A extensão e o gateway usam a
//! mesma regra; o gateway confere de novo, sem confiar no que chegou.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::sites::{avaliar, host_da_url, tem_bloqueado_dentro, Site, Veredito};

/// Login copiado não dura mais que isto, mesmo que o site desse mais.
pub const VALIDADE_MAXIMA_S: f64 = 30.0 * 24.0 * 3600.0;

/// Mais que isto num site só não é login.
const MAXIMO: usize = 300;

/// Um cookie, nos nomes do `chrome.cookies`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Cookie {
    pub name: String,
    pub value: String,
    pub domain: String,
    pub path: String,
    pub host_only: bool,
    pub secure: bool,
    pub http_only: bool,
    pub same_site: String,
    /// Segundos desde 1970. Sem ele, o cookie vale até o navegador fechar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expiration_date: Option<f64>,
}

/// O valor é a sessão da pessoa: nunca aparece em log nem em mensagem de erro.
impl fmt::Debug for Cookie {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Cookie")
            .field("name", &self.name)
            .field("domain", &self.domain)
            .finish_non_exhaustive()
    }
}

/// Os cookies que entram no login de `site`: só os dele e os dos subdomínios dele. Cookie que o
/// navegador mandaria também a um site bloqueado de fábrica fica de fora.
pub fn do_site(site: &str, cookies: Vec<Cookie>, agora_s: f64) -> Result<Vec<Cookie>, String> {
    let liberado = [Site {
        host: site.to_string(),
        com_subdominios: true,
    }];
    let serve = |c: &Cookie| {
        let dominio = c.domain.trim_start_matches('.');
        let url = format!("https://{dominio}/");
        host_da_url(&url).as_deref() == Some(dominio)
            && avaliar(&url, &liberado) == Veredito::Liberado
            && (c.host_only || !tem_bloqueado_dentro(dominio))
            && c.path.starts_with('/')
            && c.expiration_date.is_none_or(|fim| fim > agora_s)
    };
    let mut escolhidos: Vec<Cookie> = cookies.into_iter().filter(serve).collect();
    if escolhidos.is_empty() {
        return Err(format!(
            "não há login de {site} para copiar neste navegador"
        ));
    }
    if escolhidos.len() > MAXIMO {
        return Err(format!("{site} tem cookies demais para copiar"));
    }
    for c in &mut escolhidos {
        let limite = agora_s + VALIDADE_MAXIMA_S;
        c.expiration_date = c.expiration_date.map(|fim| fim.min(limite));
    }
    Ok(escolhidos)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn cookie(domain: &str, fim: Option<f64>) -> Cookie {
        Cookie {
            name: "sessao".into(),
            value: "valor-falso".into(),
            domain: domain.into(),
            path: "/".into(),
            host_only: !domain.starts_with('.'),
            secure: true,
            http_only: true,
            same_site: "lax".into(),
            expiration_date: fim,
        }
    }

    fn dominios(site: &str, lista: &[&str]) -> Vec<String> {
        let c = lista.iter().map(|d| cookie(d, None)).collect();
        let ok = do_site(site, c, 0.0).unwrap_or_default();
        ok.into_iter().map(|c| c.domain).collect()
    }

    #[test]
    fn so_o_site_escolhido() {
        let lista = [
            "exemplo.com",
            ".exemplo.com",
            "app.exemplo.com",
            "exemploruim.com",
            "exemplo.com.outro.net",
            ".com",
            "exemplo.com/@outro.net",
            "",
        ];
        assert_eq!(dominios("exemplo.com", &lista), lista[..3]);
        // O do domínio de cima valeria em mais sites que o escolhido.
        assert_eq!(dominios("app.exemplo.com", &lista), ["app.exemplo.com"]);
    }

    #[test]
    fn nada_que_abra_site_bloqueado() {
        let lista = [
            ".google.com",
            "google.com",
            "docs.google.com",
            "accounts.google.com",
        ];
        assert_eq!(
            dominios("google.com", &lista),
            ["google.com", "docs.google.com"]
        );
    }

    #[test]
    fn validade_tem_teto_e_vencido_nao_entra() {
        let fins = [None, Some(50.0), Some(200.0), Some(1e12)];
        let c = fins.map(|f| cookie("exemplo.com", f)).to_vec();
        let ok = do_site("exemplo.com", c, 100.0).unwrap();
        let ficaram: Vec<_> = ok.iter().map(|c| c.expiration_date).collect();
        assert_eq!(
            ficaram,
            [None, Some(200.0), Some(100.0 + VALIDADE_MAXIMA_S)]
        );
        assert!(do_site("exemplo.com", vec![], 0.0).is_err());
    }

    #[test]
    fn o_valor_nunca_aparece_no_log() {
        let c = cookie("exemplo.com", None);
        assert!(!format!("{c:?}").contains("valor-falso"));
        let muitos = vec![c; MAXIMO + 1];
        let e = do_site("exemplo.com", muitos, 0.0).unwrap_err();
        assert!(!e.contains("valor-falso"), "{e}");
    }
}
