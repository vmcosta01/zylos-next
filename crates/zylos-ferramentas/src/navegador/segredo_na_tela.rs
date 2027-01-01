//! Foto da página não pode levar senha nem chave: a imagem vai ao modelo e fica guardada, e
//! imagem não passa pela máscara de segredos do texto.

use serde_json::Value;

use zylos_browser::cdp::Aba;
use zylos_egress::varredura::{tipos_no_texto, Segredos, Tipo};

use super::{falha, Sessoes};
use crate::ErroFerramenta;

/// Devolve `{texto, senha}`. `texto` é o que a página mostra (também em shadow DOM aberto e
/// em iframe do mesmo site), com o valor dos campos visíveis. `senha` diz se há campo de senha
/// revelado: preenchido, visível e com tipo que não vira bolinhas (o botão "mostrar senha"
/// troca o tipo). Iframe de outro site não dá para ler.
const SEGREDO_NA_TELA: &str = r#"(() => {
  const TETO = 2000000;
  const PALAVRAS = ['senha', 'password', 'passwd', 'secret', 'token', 'apikey'];
  const AUTOCOMPLETE = ['current-password', 'new-password', 'one-time-code'];
  const visivel = (el) => {
    if (!el || el.nodeType !== 1) return false;
    const r = el.getBoundingClientRect();
    if (r.width <= 0 || r.height <= 0) return false;
    const cs = getComputedStyle(el);
    return cs.display !== 'none' && cs.visibility !== 'hidden' && cs.visibility !== 'collapse';
  };
  const eh_senha = (el) => {
    const ac = (el.getAttribute('autocomplete') || '').toLowerCase();
    if (AUTOCOMPLETE.includes(ac)) return true;
    const partes = [
      el.getAttribute('name') || '',
      el.getAttribute('id') || '',
      el.getAttribute('placeholder') || '',
      el.getAttribute('aria-label') || '',
    ];
    return partes.some((p) => {
      const t = p.replace(/([a-z0-9])([A-Z])/g, '$1 $2').replace(/api[ _-]?key/gi, 'apikey').toLowerCase();
      return PALAVRAS.some((w) => new RegExp('(^|[^a-z0-9])' + w + '([^a-z0-9]|$)').test(t));
    });
  };
  let texto = '';
  let senha = false;
  const ler = (raiz) => {
    if (!raiz) return;
    const t = [...(raiz.body ? [raiz.body] : raiz.children)].map((e) => e.innerText || '').join('\n') + '\n';
    if (texto.length < TETO) texto += t.slice(0, TETO - texto.length);
    for (const e of raiz.querySelectorAll('*')) {
      if (e.matches('input,textarea')) {
        const tipo = (e.getAttribute('type') || '').toLowerCase();
        if (visivel(e) && tipo !== 'password' && tipo !== 'hidden' && e.value) {
          if (texto.length < TETO) texto += '\n' + e.value.slice(0, TETO - texto.length);
          if (eh_senha(e)) senha = true;
        }
      }
      if (e.shadowRoot) ler(e.shadowRoot);
      if (e.matches('iframe')) {
        try { ler(e.contentDocument); } catch (_) {}
      }
    }
  };
  ler(document);
  return { texto, senha };
})()"#;

impl Sessoes {
    /// `true` se a página mostra uma senha ou chave: campo de senha revelado
    /// (`senha`) ou texto com chave de API ou senha anunciada (`texto`).
    pub(super) async fn segredo_na_tela(&self, aba: &Aba) -> Result<bool, ErroFerramenta> {
        let v = aba.avaliar(SEGREDO_NA_TELA).await.map_err(falha)?;
        Ok(tem_segredo(&v))
    }
}

/// Decisão pura sobre a resposta do JavaScript: `senha` `true` conta; senão, o
/// `texto` passa pela varredura e vale se houver `Tipo::ChaveApi` ou `Tipo::Senha`.
/// Resposta fora do formato esperado conta como segredo (falha fechada).
fn tem_segredo(v: &Value) -> bool {
    let Some(obj) = v.as_object() else {
        return true;
    };
    if obj.get("senha").and_then(Value::as_bool).unwrap_or(false) {
        return true;
    }
    let Some(texto) = obj.get("texto").and_then(Value::as_str) else {
        return true;
    };
    let tipos = tipos_no_texto(texto, &Segredos::novo());
    if tipos.contains(&Tipo::ChaveApi) {
        return true;
    }
    if !tipos.contains(&Tipo::Senha) {
        return false;
    }
    // A varredura marca "Senha: <palavra comum>" mesmo sem dígito nem símbolo;
    // aqui o valor que é palavra comum não é segredo.
    zylos_egress::varredura::senhas(texto, true)
        .into_iter()
        .any(|trecho| {
            texto[trecho]
                .chars()
                .any(|c| c.is_ascii_digit() || c.is_ascii_punctuation())
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn decide_pelo_que_a_pagina_mostra() {
        let chave = format!("Sua chave: {}{}", "ghp_", "a1B2".repeat(9));
        let casos = [
            (json!({"texto": chave, "senha": false}), true),
            (json!({"texto": "Senha: Casa@2024", "senha": false}), true),
            (json!({"texto": "", "senha": true}), true),
            (
                json!({"texto": "Senha: Esqueci minha senha", "senha": false}),
                false,
            ),
            (
                json!({"texto": "Entrar\nUsuário\nSenha", "senha": false}),
                false,
            ),
            // Resposta estranha: na dúvida, sem foto.
            (json!(42), true),
            (json!({"texto": 1, "senha": false}), true),
            (json!({"senha": false}), true),
        ];
        for (v, esperado) in casos {
            assert_eq!(tem_segredo(&v), esperado, "{v}");
        }
    }

    /// Com navegador de verdade e página local. Pula sem Chrome.
    #[tokio::test]
    async fn foto_so_sai_com_a_senha_escondida() {
        if zylos_browser::cdp::achar_executavel().is_none() {
            eprintln!("sem navegador; pulando");
            return;
        }
        let _um = crate::navegador::UM_CHROME.lock().await;
        let app = axum::Router::new().route(
            "/",
            axum::routing::get(|| async {
                axum::response::Html(
                    r#"<main><p>Entrar</p><input id="s" name="novaSenha" type="password" value="abacate">
<button id="b" onclick="s.type = s.type == 'text' ? 'password' : 'text'">mostrar</button>
<div id="d"></div><button id="k" onclick="d.attachShadow({mode: 'open'}).innerHTML = '<p>Senha: Casa@2024</p>'">chave</button></main>"#,
                )
            }),
        );
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let end = format!("http://{}/", l.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        let s = Sessoes::nova(
            Default::default(),
            crate::web::OpcoesWeb {
                permitir_privados: true,
                ..Default::default()
            },
        );
        let fs = crate::navegador::ferramentas(s);
        let ctx = crate::Contexto {
            id_execucao: "e1".into(),
            ..Default::default()
        };
        let usar = |nome: &str, a: Value| {
            let f = fs.iter().find(|f| f.perfil().nome == nome).unwrap().clone();
            let ctx = ctx.clone();
            async move { f.executar(a, &ctx).await }
        };
        usar("navegador.abrir", json!({"url": end})).await.unwrap();
        for (botao, sai) in [("", true), ("#b", false), ("#b", true), ("#k", false)] {
            if !botao.is_empty() {
                usar("navegador.clicar", json!({"seletor": botao}))
                    .await
                    .unwrap();
            }
            let r = usar("navegador.captura", json!({})).await;
            assert_eq!(r.is_ok(), sai, "{botao}: {:?}", r.err());
        }
        usar("navegador.fechar", json!({})).await.unwrap();
    }
}
