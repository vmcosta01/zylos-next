//! `navegador.explorar` (F34.24): percorre um site ou sistema web pelos links e monta o manual
//! dele: que telas existem, o que cada uma tem de campo e botão e para onde leva. Só abre
//! endereços; nunca clica em botão nem preenche campo.

use std::collections::{HashSet, VecDeque};

use super::*;
use crate::web::robots_permite;

const PADRAO: u64 = 8;
const MAXIMO: u64 = 20;
const MAX_MANUAL: usize = 16_000;

/// O que a tela mostra, sem o conteúdo dos campos. Nome de botão ou campo é o que a pessoa vê.
const OLHAR: &str = r#"(() => {
  const limpo = (t) => (t || '').replace(/\s+/g, ' ').trim().slice(0, 80);
  const visivel = (e) => { const r = e.getBoundingClientRect(); return r.width > 0 && r.height > 0; };
  const unicos = (l, n) => [...new Set(l.filter(Boolean))].slice(0, n);
  const rotulo = (e) => limpo(e.getAttribute('aria-label') || (e.labels && e.labels[0] && e.labels[0].innerText)
    || e.placeholder || e.title || e.name || e.id);
  const todos = (s) => [...document.querySelectorAll(s)].filter(visivel);
  return {
    titulo: limpo(document.title),
    secoes: unicos(todos('h1,h2,h3').map((e) => limpo(e.innerText)), 12),
    campos: unicos(todos('input,select,textarea').filter((e) => !['hidden', 'submit', 'button', 'image'].includes(e.type))
      .map((e) => { const r = rotulo(e); return r && `${r} (${e.tagName === 'SELECT' ? 'lista' : e.type})`; }), 20),
    botoes: unicos(todos('button,input[type=submit],input[type=button],[role=button]')
      .map((e) => limpo(e.innerText || e.value || e.getAttribute('aria-label'))), 20),
    links: [...document.querySelectorAll('a[href]')].slice(0, 400)
      .map((a) => ({ url: a.href, texto: limpo(a.innerText || a.getAttribute('aria-label')) })),
  };
})()"#;

/// Um link que se pode abrir sem mudar nada: mesmo site, sem cara de sair, apagar ou baixar.
fn seguro(base: &Url, u: &Url, texto: &str) -> bool {
    const EVITAR: [&str; 14] = [
        "logout",
        "signout",
        "sair",
        "logoff",
        "delete",
        "remove",
        "excluir",
        "apagar",
        "remover",
        "cancel",
        "unsubscribe",
        "comprar",
        "checkout",
        "add-to-cart",
    ];
    const ARQUIVOS: [&str; 12] = [
        ".pdf", ".zip", ".exe", ".msi", ".dmg", ".png", ".jpg", ".jpeg", ".gif", ".mp4", ".docx",
        ".xlsx",
    ];
    let alvo = format!("{}?{} {texto}", u.path(), u.query().unwrap_or_default()).to_lowercase();
    let palavras: Vec<&str> = alvo
        .split(|c: char| !c.is_alphanumeric() && c != '-')
        .collect();
    u.origin() == base.origin()
        && !EVITAR
            .iter()
            .any(|e| palavras.iter().any(|p| p.starts_with(e)))
        && !ARQUIVOS
            .iter()
            .any(|f| u.path().to_lowercase().ends_with(f))
}

/// Telas que só mudam um número (produto 1, produto 2) são uma só no manual.
fn molde(u: &Url) -> String {
    let caminho: Vec<String> = u
        .path()
        .split('/')
        .map(|s| {
            if s.chars().any(|c| c.is_ascii_digit()) {
                "#".to_string()
            } else {
                s.to_string()
            }
        })
        .collect();
    let mut chaves: Vec<String> = u.query_pairs().map(|(k, _)| k.into_owned()).collect();
    chaves.sort();
    format!("{}?{}", caminho.join("/"), chaves.join("&"))
}

fn lista(v: &Value) -> String {
    let itens: Vec<&str> = v
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    itens.join("; ")
}

/// Uma tela em Markdown.
fn tela(n: usize, url: &str, v: &Value, vai_para: &[String]) -> String {
    let titulo = v["titulo"]
        .as_str()
        .filter(|t| !t.is_empty())
        .unwrap_or("(sem título)");
    let mut s = format!("## {n}. {titulo}\n{url}\n");
    for (nome, itens) in [
        ("Partes", lista(&v["secoes"])),
        ("Campos", lista(&v["campos"])),
        ("Botões", lista(&v["botoes"])),
        ("Leva para", vai_para.join("; ")),
    ] {
        if !itens.is_empty() {
            s.push_str(&format!("- {nome}: {itens}\n"));
        }
    }
    s
}

impl Sessoes {
    /// Percorre até `max` telas a partir de `url` e devolve `(manual, telas lidas)`.
    pub async fn explorar(
        &self,
        url: &str,
        max: usize,
        ctx: &Contexto,
    ) -> Result<(String, usize), ErroFerramenta> {
        let inicio = self.checar_url(url).await?;
        let aba = self.aba_isolada().await?;
        let feito = self.percorrer(&aba, inicio, max, ctx).await;
        let _ = aba.fechar().await;
        feito
    }

    async fn percorrer(
        &self,
        aba: &Aba,
        inicio: Url,
        max: usize,
        ctx: &Contexto,
    ) -> Result<(String, usize), ErroFerramenta> {
        let mut fila = VecDeque::from([inicio.clone()]);
        let mut vistos = HashSet::from([molde(&inicio)]);
        let mut base = inicio;
        let mut telas = Vec::new();
        let mut avisos = Vec::new();
        while let Some(u) = fila.pop_front() {
            if telas.len() >= max || ctx.cancelar.is_cancelled() {
                break;
            }
            if !robots_permite(&u, &self.web).await {
                avisos.push(format!("{u}: o robots.txt do site não permite"));
                continue;
            }
            ctx.avisar(format!("lendo a tela {} de até {max}", telas.len() + 1));
            let lida = async {
                aba.navegar(u.as_str()).await.map_err(falha)?;
                assentar(aba).await;
                let final_ = self.conferir_final(aba).await?;
                Ok::<_, ErroFerramenta>((final_, aba.avaliar(OLHAR).await.map_err(falha)?))
            }
            .await;
            let (final_, v) = match lida {
                Ok(x) => x,
                Err(e) if telas.is_empty() => return Err(e),
                Err(e) => {
                    avisos.push(format!("{u}: {e}"));
                    continue;
                }
            };
            if telas.is_empty() {
                // `exemplo.com` costuma mandar para `www.exemplo.com`: o site é o de chegada.
                base = Url::parse(&final_).unwrap_or(base);
            }
            let mut vai_para = Vec::new();
            for l in v["links"].as_array().into_iter().flatten() {
                let texto = l["texto"].as_str().unwrap_or_default();
                let Some(mut alvo) = l["url"].as_str().and_then(|s| Url::parse(s).ok()) else {
                    continue;
                };
                alvo.set_fragment(None);
                if !seguro(&base, &alvo, texto) {
                    continue;
                }
                if vistos.insert(molde(&alvo)) {
                    if !texto.is_empty() && vai_para.len() < 15 {
                        vai_para.push(format!("{texto} ({})", alvo.path()));
                    }
                    fila.push_back(alvo);
                }
            }
            telas.push(tela(telas.len() + 1, &final_, &v, &vai_para));
        }
        let mut manual = format!(
            "# Manual de {}\n{} telas lidas; {} links ficaram por abrir.\n\n{}",
            base.host_str().unwrap_or_default(),
            telas.len(),
            fila.len(),
            telas.join("\n")
        );
        if !avisos.is_empty() {
            manual.push_str(&format!(
                "\n## Não deu para ler\n- {}\n",
                avisos.join("\n- ")
            ));
        }
        if manual.chars().count() > MAX_MANUAL {
            manual = manual.chars().take(MAX_MANUAL).collect();
            manual.push_str("\n[… cortado; explore a partir de uma tela mais específica]");
        }
        Ok((manual, telas.len()))
    }
}

struct Explorar {
    perfil: Perfil,
    sessoes: Arc<Sessoes>,
}

pub(super) fn ferramenta(sessoes: Arc<Sessoes>) -> Arc<dyn Ferramenta> {
    let perfil = Perfil::novo(
        "navegador.explorar",
        "Percorre um site ou sistema web e devolve o manual dele: as telas, os campos e botões de cada uma e para onde levam. Só abre links do mesmo site; não clica em botão nem preenche nada. Use antes de trabalhar num sistema desconhecido.",
        json!({
            "type": "object",
            "properties": {
                "url": {"type": "string", "minLength": 1, "maxLength": 4000},
                "max_telas": {"type": "integer", "minimum": 1, "maximum": MAXIMO, "description": "Padrão 8"}
            },
            "required": ["url"],
            "additionalProperties": false
        }),
        Efeito::Rede,
    )
    .com_tempo_limite(Duration::from_secs(300));
    Arc::new(Explorar { perfil, sessoes })
}

#[async_trait]
impl Ferramenta for Explorar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let max = a["max_telas"].as_u64().unwrap_or(PADRAO).clamp(1, MAXIMO) as usize;
        let url = a["url"].as_str().unwrap_or_default();
        let (manual, telas) = self.sessoes.explorar(url, max, ctx).await?;
        Ok(Saida::texto(manual).com_dados(json!({"telas": telas})))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn u(s: &str) -> Url {
        Url::parse(s).unwrap()
    }

    #[test]
    fn so_segue_link_que_nao_muda_nada() {
        let b = u("https://a.com/");
        assert!(seguro(&b, &u("https://a.com/pedidos"), "Pedidos"));
        assert!(seguro(&b, &u("https://a.com/x"), "Associados"));
        for (l, t) in [
            ("https://b.com/", "Fora"),
            ("https://a.com/logout", ""),
            ("https://a.com/conta?acao=excluir", ""),
            ("https://a.com/x", "Sair"),
            ("https://a.com/manual.PDF", "Manual"),
        ] {
            assert!(!seguro(&b, &u(l), t), "{l} {t}");
        }
    }

    #[test]
    fn telas_iguais_contam_uma_vez() {
        assert_eq!(
            molde(&u("https://a.com/p/12?q=1")),
            molde(&u("https://a.com/p/7?q=2"))
        );
        assert_ne!(
            molde(&u("https://a.com/p/12")),
            molde(&u("https://a.com/c/12"))
        );
    }

    #[tokio::test]
    async fn monta_o_manual_sem_clicar() {
        if zylos_browser::cdp::achar_executavel().is_none() {
            eprintln!("sem Chrome: teste pulado");
            return;
        }
        let _um = crate::navegador::UM_CHROME.lock().await;
        let visto = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
        let v = visto.clone();
        let app = axum::Router::new().fallback(move |uri: axum::http::Uri| async move {
            v.lock().unwrap().push(uri.path().to_string());
            axum::response::Html(match uri.path() {
                "/" => {
                    "<title>Início</title><h1>Clínica</h1><a href=/pacientes>Pacientes</a> \
                        <a href=/sair>Sair</a><button onclick=\"fetch('/gravou')\">Gravar</button>"
                }
                "/pacientes" => {
                    "<title>Pacientes</title><label>Nome <input name=n></label>\
                        <a href=/paciente/1>Ana</a> <a href=/paciente/2>Bia</a>"
                }
                _ => "<title>Ficha</title><p>ficha</p>",
            })
        });
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let end = format!("http://{}/", l.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        let web = OpcoesWeb {
            permitir_privados: true,
            ..Default::default()
        };
        let s = Sessoes::nova(Default::default(), web);
        let (m, n) = s.explorar(&end, 10, &Contexto::default()).await.unwrap();
        s.fechar_navegador_se(|| true).await;
        assert_eq!(n, 3, "{m}");
        for t in ["Clínica", "Gravar", "Nome (text)", "Pacientes (/pacientes)"] {
            assert!(m.contains(t), "falta {t}: {m}");
        }
        let visto = visto.lock().unwrap();
        assert!(
            !visto.iter().any(|p| p == "/sair" || p == "/gravou"),
            "{visto:?}"
        );
    }
}
