//! O que fazer numa página antes de ler o HTML (rolar, clicar, digitar, esperar, rodar um
//! script) e com que sessão abri-la (perfil persistente ou cookies). Os tipos ficam aqui, fora
//! do recurso `navegador`, para que quem só descreve o roteiro (o rastreador) não precise do
//! navegador; quem executa é [`crate::navegador::Sessoes::html_com_roteiro`].

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use url::Url;

fn um() -> u32 {
    1
}
fn espera_padrao() -> u64 {
    800
}
fn barra() -> String {
    "/".into()
}

/// Máximo de repetições (`vezes`) de rolar ou clicar.
pub const MAX_VEZES: u32 = 100;
/// Máximo de espera, em milissegundos.
pub const MAX_ESPERA_MS: u64 = 30_000;
/// Tamanho máximo do código JavaScript de uma ação (64 KiB).
pub const MAX_JS_BYTES: usize = 64 * 1024;

/// Separadores que não podem aparecer no nome de um cookie (token da RFC 6265).
const SEPARADORES_RFC6265: &str = "()<>@,;:\\\"/[]?={}";

/// Um passo na página, na ordem pedida.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum AcaoPagina {
    /// Rola até o fim `vezes` vezes (rolagem infinita). Para antes se a página parar de crescer.
    Rolar {
        #[serde(default = "um")]
        vezes: u32,
        #[serde(default = "espera_padrao")]
        espera_ms: u64,
    },
    /// Clica no elemento `vezes` vezes ("carregar mais"). Da segunda vez em diante, ou com
    /// `opcional`, a falta do elemento encerra o passo sem erro.
    Clicar {
        seletor: String,
        #[serde(default = "um")]
        vezes: u32,
        #[serde(default = "espera_padrao")]
        espera_ms: u64,
        #[serde(default)]
        opcional: bool,
    },
    /// Apaga o campo e digita o texto.
    Digitar { seletor: String, texto: String },
    /// `Enter`, `Tab`, `Escape` ou `Backspace`.
    Tecla { tecla: String },
    /// Espera o seletor aparecer (até 15 s) ou `ms` milissegundos (até 30 s).
    Esperar {
        #[serde(default)]
        seletor: Option<String>,
        #[serde(default)]
        ms: Option<u64>,
    },
    /// JavaScript na página (o valor é ignorado; promessas são aguardadas).
    Js { codigo: String },
}

/// Confere os tetos das ações antes de rodar: erro com o número da ação (a partir de 1) e
/// o limite, sem cortar em silêncio.
pub fn validar_acoes(acoes: &[AcaoPagina]) -> Result<(), String> {
    let teto = |n: usize, acao: &str, campo: &str, v: u64, max: u64| {
        if v > max {
            Err(format!(
                "ação {n} ({acao}): '{campo}' é {v}, o limite é {max}"
            ))
        } else {
            Ok(())
        }
    };
    for (i, a) in acoes.iter().enumerate() {
        let n = i + 1;
        match a {
            AcaoPagina::Rolar { vezes, espera_ms } => {
                teto(n, "rolar", "vezes", u64::from(*vezes), u64::from(MAX_VEZES))?;
                teto(n, "rolar", "espera_ms", *espera_ms, MAX_ESPERA_MS)?;
            }
            AcaoPagina::Clicar {
                vezes, espera_ms, ..
            } => {
                teto(
                    n,
                    "clicar",
                    "vezes",
                    u64::from(*vezes),
                    u64::from(MAX_VEZES),
                )?;
                teto(n, "clicar", "espera_ms", *espera_ms, MAX_ESPERA_MS)?;
            }
            AcaoPagina::Esperar { ms: Some(m), .. } => {
                teto(n, "esperar", "ms", *m, MAX_ESPERA_MS)?;
            }
            AcaoPagina::Js { codigo } if codigo.len() > MAX_JS_BYTES => {
                return Err(format!(
                    "ação {n} (js): o código tem {} bytes, o limite é {MAX_JS_BYTES}",
                    codigo.len()
                ));
            }
            _ => {}
        }
    }
    Ok(())
}

/// Um cookie para mandar à página. Sem `dominio`, vale só para o host da URL pedida.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CookieSimples {
    pub nome: String,
    pub valor: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dominio: Option<String>,
    #[serde(default = "barra")]
    pub caminho: String,
}

impl CookieSimples {
    /// O cookie vale para `url`? (domínio igual ou subdomínio de `.dominio`, e caminho).
    pub fn vale_para(&self, url: &Url, host_padrao: &str) -> bool {
        let host = url.host_str().unwrap_or("").to_ascii_lowercase();
        let dom = self
            .dominio
            .as_deref()
            .unwrap_or(host_padrao)
            .trim_start_matches('.')
            .to_ascii_lowercase();
        let casa_dom = if self.dominio.is_some() {
            host == dom || host.ends_with(&format!(".{dom}"))
        } else {
            host == dom
        };
        casa_dom && url.path().starts_with(self.caminho.as_str())
    }
}

/// O cabeçalho `Cookie` para `url`, com os cookies que valem para ela.
pub fn cabecalho_cookie(cookies: &[CookieSimples], url: &Url, host_padrao: &str) -> Option<String> {
    let v: Vec<String> = cookies
        .iter()
        .filter(|c| c.vale_para(url, host_padrao))
        .map(|c| format!("{}={}", c.nome, c.valor))
        .collect();
    (!v.is_empty()).then(|| v.join("; "))
}

/// Nome dentro do token da RFC 6265 e valor sem `;` nem caracteres de controle.
fn validar_cookie(c: &CookieSimples, indice: usize) -> Result<(), String> {
    if c.nome.is_empty() {
        return Err(format!("cookie {indice}: nome vazio"));
    }
    if c.nome
        .chars()
        .any(|x| x.is_control() || x == ' ' || SEPARADORES_RFC6265.contains(x))
    {
        return Err(format!(
            "cookie {indice}: nome com caractere fora do token da RFC 6265"
        ));
    }
    if c.valor.chars().any(|x| x.is_control() || x == ';') {
        return Err(format!(
            "cookie {indice}: valor com caractere inválido (controle ou ';')"
        ));
    }
    Ok(())
}

/// Lê cookies de um texto: lista JSON (`[{"nome","valor","dominio"}]`, também aceita
/// `name`/`value`/`domain` do formato exportado pelos navegadores) ou cabeçalho `a=1; b=2`.
pub fn ler_cookies(texto: &str) -> Result<Vec<CookieSimples>, String> {
    let t = texto.trim();
    if t.starts_with('[') {
        let v: Vec<serde_json::Value> =
            serde_json::from_str(t).map_err(|e| format!("cookies em JSON inválidos: {e}"))?;
        let cookies = v
            .iter()
            .map(|c| {
                let campo = |a: &str, b: &str| {
                    c.get(a)
                        .or_else(|| c.get(b))
                        .and_then(|x| x.as_str())
                        .map(str::to_string)
                };
                Ok(CookieSimples {
                    nome: campo("nome", "name").ok_or_else(|| "cookie sem nome".to_string())?,
                    valor: campo("valor", "value").unwrap_or_default(),
                    dominio: campo("dominio", "domain"),
                    caminho: campo("caminho", "path").unwrap_or_else(barra),
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        for (i, c) in cookies.iter().enumerate() {
            validar_cookie(c, i + 1)?;
        }
        return Ok(cookies);
    }
    let cookies: Vec<CookieSimples> = t
        .split(';')
        .filter_map(|p| p.split_once('='))
        .map(|(n, v)| CookieSimples {
            nome: n.trim().to_string(),
            valor: v.trim().to_string(),
            dominio: None,
            caminho: barra(),
        })
        .filter(|c| !c.nome.is_empty())
        .collect();
    for (i, c) in cookies.iter().enumerate() {
        validar_cookie(c, i + 1)?;
    }
    Ok(cookies)
}

/// Como abrir a página e o que fazer nela.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Roteiro {
    /// Pasta de perfil do navegador (login guardado). `None` = aba isolada sem perfil.
    pub perfil: Option<PathBuf>,
    pub cookies: Vec<CookieSimples>,
    pub acoes: Vec<AcaoPagina>,
}

impl Roteiro {
    pub fn vazio(&self) -> bool {
        self.perfil.is_none() && self.cookies.is_empty() && self.acoes.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cookies_por_dominio_e_caminho() {
        let cs = ler_cookies(
            r#"[{"name":"s","value":"1","domain":".loja.example"},{"nome":"t","valor":"2","caminho":"/conta"}]"#,
        )
        .unwrap();
        let u = |s: &str| Url::parse(s).unwrap();
        let h = "www.loja.example";
        assert_eq!(
            cabecalho_cookie(&cs, &u("https://www.loja.example/conta/x"), h).as_deref(),
            Some("s=1; t=2")
        );
        assert_eq!(
            cabecalho_cookie(&cs, &u("https://api.loja.example/"), h).as_deref(),
            Some("s=1")
        );
        assert_eq!(cabecalho_cookie(&cs, &u("https://outro.example/"), h), None);
        assert_eq!(
            cabecalho_cookie(&cs, &u("https://loja.example.mal.com/"), h),
            None
        );
        let cab = ler_cookies("a=1; b = 2;").unwrap();
        assert_eq!(cab.len(), 2);
        assert_eq!(cab[1].valor, "2");
    }

    #[test]
    fn acoes_em_json() {
        let a: Vec<AcaoPagina> = serde_json::from_str(
            r#"[{"tipo":"rolar","vezes":3},{"tipo":"clicar","seletor":"button.mais","vezes":5},{"tipo":"esperar","ms":200}]"#,
        )
        .unwrap();
        assert_eq!(
            a[0],
            AcaoPagina::Rolar {
                vezes: 3,
                espera_ms: 800
            }
        );
        assert!(matches!(
            &a[1],
            AcaoPagina::Clicar {
                vezes: 5,
                opcional: false,
                ..
            }
        ));
    }

    #[test]
    fn validar_acoes_no_limite_passa_e_acima_falha() {
        let no_limite = vec![
            AcaoPagina::Rolar {
                vezes: MAX_VEZES,
                espera_ms: MAX_ESPERA_MS,
            },
            AcaoPagina::Clicar {
                seletor: ".x".into(),
                vezes: MAX_VEZES,
                espera_ms: MAX_ESPERA_MS,
                opcional: false,
            },
            AcaoPagina::Esperar {
                seletor: None,
                ms: Some(MAX_ESPERA_MS),
            },
            AcaoPagina::Js {
                codigo: "x".repeat(MAX_JS_BYTES),
            },
        ];
        assert!(validar_acoes(&no_limite).is_ok());
        let acima = [
            AcaoPagina::Rolar {
                vezes: MAX_VEZES + 1,
                espera_ms: 0,
            },
            AcaoPagina::Clicar {
                seletor: "a".into(),
                vezes: 1,
                espera_ms: MAX_ESPERA_MS + 1,
                opcional: false,
            },
            AcaoPagina::Esperar {
                seletor: None,
                ms: Some(MAX_ESPERA_MS + 1),
            },
            AcaoPagina::Js {
                codigo: "x".repeat(MAX_JS_BYTES + 1),
            },
        ];
        for a in acima {
            let e = validar_acoes(&[
                AcaoPagina::Esperar {
                    seletor: None,
                    ms: None,
                },
                a,
            ])
            .unwrap_err();
            assert!(e.contains("ação 2"), "{e}");
        }
    }

    #[test]
    fn cookies_invalidos_dizem_o_indice() {
        let e =
            ler_cookies(r#"[{"nome":"ok","valor":"1"},{"nome":"a;b","valor":"1"}]"#).unwrap_err();
        assert!(e.contains("cookie 2") && e.contains("nome"), "{e}");
        assert!(ler_cookies("a@b=1").unwrap_err().contains("cookie 1"));
        let e = ler_cookies(r#"[{"nome":"a","valor":"1;2"}]"#).unwrap_err();
        assert!(e.contains("cookie 1") && e.contains("valor"), "{e}");
        assert!(ler_cookies("a=1\x072").unwrap_err().contains("valor"));
    }
}
