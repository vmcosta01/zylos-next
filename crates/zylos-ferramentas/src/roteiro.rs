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
    /// `opcional`, a falta do elemento encerra o passo sem erro. O elemento vem pelo `seletor`
    /// CSS ou, sem ele, pelo `texto_visivel` (botão, link ou rótulo, como em
    /// `navegador.clicar`).
    Clicar {
        #[serde(default)]
        seletor: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        texto_visivel: Option<String>,
        #[serde(default = "um")]
        vezes: u32,
        #[serde(default = "espera_padrao")]
        espera_ms: u64,
        #[serde(default)]
        opcional: bool,
    },
    /// Apaga o campo e digita o texto. O campo vem pelo `seletor` ou pelo `texto_visivel`.
    Digitar {
        #[serde(default)]
        seletor: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        texto_visivel: Option<String>,
        texto: String,
    },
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

/// O elemento de `clicar`/`digitar` para `Aba::localizar`: o seletor, se houver; senão o
/// texto visível.
pub fn alvo<'a>(
    seletor: &'a str,
    texto_visivel: &'a Option<String>,
) -> (Option<&'a str>, Option<&'a str>) {
    if seletor.trim().is_empty() {
        (
            None,
            texto_visivel.as_deref().filter(|t| !t.trim().is_empty()),
        )
    } else {
        (Some(seletor), None)
    }
}

/// Como o elemento aparece numa mensagem: o seletor ou o texto entre aspas.
pub fn descrever_alvo(seletor: &str, texto_visivel: &Option<String>) -> String {
    match alvo(seletor, texto_visivel) {
        (Some(s), _) => s.to_string(),
        (None, Some(t)) => format!("\"{t}\""),
        (None, None) => "(sem alvo)".into(),
    }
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
                seletor,
                texto_visivel,
                vezes,
                espera_ms,
                ..
            } => {
                if alvo(seletor, texto_visivel) == (None, None) {
                    return Err(format!("ação {n} (clicar): falta seletor ou texto_visivel"));
                }
                teto(
                    n,
                    "clicar",
                    "vezes",
                    u64::from(*vezes),
                    u64::from(MAX_VEZES),
                )?;
                teto(n, "clicar", "espera_ms", *espera_ms, MAX_ESPERA_MS)?;
            }
            AcaoPagina::Digitar {
                seletor,
                texto_visivel,
                ..
            } if alvo(seletor, texto_visivel) == (None, None) => {
                return Err(format!(
                    "ação {n} (digitar): falta seletor ou texto_visivel"
                ));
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

/// Tarefa no navegador resolvida uma vez vira roteiro sem modelo (F61.9): a URL aberta e as
/// ações, para `POST /api/v1/crawl` (`acoes`) ou um perfil de login.
#[derive(Debug, Clone, PartialEq)]
pub struct RoteiroNavegador {
    pub url: String,
    pub acoes: Vec<AcaoPagina>,
    pub avisos: Vec<String>,
}

/// Valor que fica no lugar de um texto digitado num campo de senha: o nome no cofre do tenant.
pub const SENHA_DO_COFRE: &str = "{{cofre:SENHA}}";

/// Monta o roteiro a partir das chamadas `navegador.*` que deram certo, na ordem. Leituras
/// (`ler`, `retrato`, `captura`, `fechar`) ficam de fora. Clique ou digitação pela ref `@eN`
/// do retrato não dá para repetir (a ref muda a cada retrato): vira erro com o motivo.
pub fn das_chamadas_navegador<'a>(
    chamadas: impl IntoIterator<Item = (&'a str, &'a serde_json::Value)>,
) -> Result<RoteiroNavegador, String> {
    let mut url = None::<String>;
    let mut acoes = Vec::new();
    let mut avisos = Vec::new();
    for (i, (ferramenta, args)) in chamadas.into_iter().enumerate() {
        let n = i + 1;
        let texto = |k: &str| {
            args.get(k)
                .and_then(serde_json::Value::as_str)
                .map(str::to_string)
                .filter(|t| !t.trim().is_empty())
        };
        let alvo_estavel = || -> Result<(String, Option<String>), String> {
            if let Some(sel) = texto("seletor") {
                return Ok((sel, None));
            }
            if let Some(t) = texto("texto_visivel") {
                return Ok((String::new(), Some(t)));
            }
            if texto("ref").is_some() {
                return Err(format!(
                    "chamada {n} ({ferramenta}): usou a ref @eN do retrato, que muda a cada leitura; refaça pelo seletor ou pelo texto visível"
                ));
            }
            Err(format!("chamada {n} ({ferramenta}): sem alvo"))
        };
        match ferramenta {
            "navegador.abrir" => match (&url, texto("url")) {
                (None, Some(u)) => url = Some(u),
                (Some(_), Some(u)) if acoes.is_empty() => url = Some(u),
                (Some(_), Some(_)) => {
                    return Err(format!(
                        "chamada {n}: abriu outra página depois de agir na primeira; o roteiro do navegador roda numa página só"
                    ))
                }
                (_, None) => {}
            },
            "navegador.clicar" => {
                let (seletor, texto_visivel) = alvo_estavel()?;
                acoes.push(AcaoPagina::Clicar {
                    seletor,
                    texto_visivel,
                    vezes: 1,
                    espera_ms: espera_padrao(),
                    opcional: false,
                });
            }
            "navegador.digitar" => {
                let (seletor, texto_visivel) = alvo_estavel()?;
                let nome = format!("{seletor} {}", texto_visivel.as_deref().unwrap_or_default())
                    .to_lowercase();
                let secreto = [
                    "senha", "password", "passwd", "pass", "pwd", "secret", "segredo", "pin",
                    "token", "codigo", "código", "otp",
                ]
                    .iter()
                    .any(|p| nome.contains(p));
                let valor = texto("texto").unwrap_or_default();
                let valor = if (secreto || valor.contains(crate::VALOR_ESCONDIDO)) && !valor.contains("{{cofre:") {
                    avisos.push(format!(
                        "chamada {n}: o campo parece de senha; troque SENHA em {SENHA_DO_COFRE} pelo nome no cofre e rode como login de perfil (crawl/perfis)"
                    ));
                    SENHA_DO_COFRE.to_string()
                } else {
                    valor
                };
                acoes.push(AcaoPagina::Digitar {
                    seletor,
                    texto_visivel,
                    texto: valor,
                });
                if args.get("enter").and_then(serde_json::Value::as_bool) == Some(true) {
                    acoes.push(AcaoPagina::Tecla {
                        tecla: "Enter".into(),
                    });
                }
            }
            "navegador.tecla" => {
                if let Some(t) = texto("tecla") {
                    acoes.push(AcaoPagina::Tecla { tecla: t });
                }
            }
            "navegador.ler" | "navegador.retrato" | "navegador.captura" | "navegador.fechar"
            | "navegador.explorar" => {}
            outra if outra.starts_with("navegador.") => avisos.push(format!(
                "chamada {n}: {outra} não vira ação do roteiro; confira se a tarefa precisava dela"
            )),
            _ => {}
        }
    }
    let Some(url) = url else {
        return Err("a execução não abriu nenhuma página no navegador".into());
    };
    Ok(RoteiroNavegador { url, acoes, avisos })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roteiro_do_navegador_pelas_chamadas() {
        use serde_json::json;
        let c = [
            (
                "navegador.abrir",
                json!({"url": "https://exemplo.test/entrar"}),
            ),
            ("navegador.retrato", json!({})),
            (
                "navegador.digitar",
                json!({"seletor": "#usuario", "texto": "ana"}),
            ),
            (
                "navegador.digitar",
                json!({"texto_visivel": "Senha", "texto": "segredo", "enter": true}),
            ),
            ("navegador.clicar", json!({"texto_visivel": "Relatórios"})),
            ("navegador.tecla", json!({"tecla": "Escape"})),
        ];
        let r = das_chamadas_navegador(c.iter().map(|(f, a)| (*f, a))).unwrap();
        assert_eq!(r.url, "https://exemplo.test/entrar");
        assert_eq!(r.acoes.len(), 5, "{:?}", r.acoes);
        assert_eq!(
            r.acoes[1],
            AcaoPagina::Digitar {
                seletor: String::new(),
                texto_visivel: Some("Senha".into()),
                texto: SENHA_DO_COFRE.into(),
            }
        );
        assert_eq!(
            r.acoes[2],
            AcaoPagina::Tecla {
                tecla: "Enter".into()
            }
        );
        assert!(
            matches!(&r.acoes[3], AcaoPagina::Clicar { texto_visivel: Some(t), .. } if t == "Relatórios")
        );
        assert_eq!(r.avisos.len(), 1);
        assert!(!format!("{r:?}").contains("segredo"));
        validar_acoes(&r.acoes).unwrap();
        // Volta pelo JSON do crawl sem perder o texto visível.
        let ida: Vec<AcaoPagina> =
            serde_json::from_value(serde_json::to_value(&r.acoes).unwrap()).unwrap();
        assert_eq!(ida, r.acoes);

        let por_ref = [
            ("navegador.abrir", json!({"url": "https://exemplo.test"})),
            ("navegador.clicar", json!({"ref": "@e3"})),
        ];
        let e = das_chamadas_navegador(por_ref.iter().map(|(f, a)| (*f, a))).unwrap_err();
        assert!(e.contains("ref @eN"), "{e}");
        let duas = [
            ("navegador.abrir", json!({"url": "https://a.test"})),
            ("navegador.clicar", json!({"seletor": "a"})),
            ("navegador.abrir", json!({"url": "https://b.test"})),
        ];
        assert!(das_chamadas_navegador(duas.iter().map(|(f, a)| (*f, a))).is_err());
        assert!(das_chamadas_navegador([]).is_err());
        let curto = [
            ("navegador.abrir", json!({"url": "https://a.test"})),
            (
                "navegador.digitar",
                json!({"seletor": "#pass", "texto": "x1"}),
            ),
            ("navegador.outra", json!({})),
        ];
        let r = das_chamadas_navegador(curto.iter().map(|(f, a)| (*f, a))).unwrap();
        assert!(
            matches!(&r.acoes[0], AcaoPagina::Digitar { texto, .. } if texto == SENHA_DO_COFRE)
        );
        assert_eq!(r.avisos.len(), 2, "{:?}", r.avisos);
    }

    #[test]
    fn clicar_sem_alvo_nao_passa() {
        let sem: Vec<AcaoPagina> =
            serde_json::from_value(serde_json::json!([{"tipo": "clicar"}])).unwrap();
        assert!(validar_acoes(&sem).unwrap_err().contains("falta seletor"));
        let por_texto: Vec<AcaoPagina> = serde_json::from_value(
            serde_json::json!([{"tipo": "digitar", "texto_visivel": "Busca", "texto": "x"}]),
        )
        .unwrap();
        validar_acoes(&por_texto).unwrap();
    }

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
                texto_visivel: None,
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
                texto_visivel: None,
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
