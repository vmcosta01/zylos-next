//! Rotina por demonstração (F35.9): a pessoa faz o fluxo uma vez no navegador e ele vira uma
//! skill que o zylos repete sozinho.
//!
//! [`Gravador::comecar`] liga, na aba, um ouvinte de cliques, campos preenchidos e Enter que
//! manda cada ação para cá pelo CDP (`Runtime.addBinding`, que sobrevive à troca de página).
//! [`Gravador::parar`] devolve os [`Passo`]s. **Segredos nunca são gravados:** campo de senha,
//! ou valor que pareça chave, CPF, cartão etc., vira um passo com `segredo: "<nome>"` e sem
//! valor; na hora de repetir, o valor vem do cofre (ou de quem estiver por perto).
//!
//! [`escrever_skill`] grava a pasta da skill (`SKILL.md` + `passos.json`) e [`reproduzir`]
//! repete os passos numa aba.

use std::path::Path;
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::sync::broadcast;
use zylos_egress::mascara::TIPOS_PADRAO;
use zylos_egress::varredura::{tipos_no_texto, Segredos};

use crate::cdp::{Aba, ErroCdp, Resultado};

const BINDING: &str = "zylosGravar";

const OUVINTE: &str = r#"(() => {
  if (window.__zylosGravando) return; window.__zylosGravando = true;
  const sel = (el) => {
    if (el.id) return '#' + CSS.escape(el.id);
    const t = el.tagName.toLowerCase();
    if (el.name) return t + '[name="' + el.name.replace(/"/g, '\\"') + '"]';
    const partes = [];
    let x = el;
    for (let i = 0; x && x.nodeType === 1 && i < 5; i++, x = x.parentElement) {
      let p = x.tagName.toLowerCase();
      if (x.id) { partes.unshift('#' + CSS.escape(x.id)); break; }
      const irmaos = x.parentElement ? [...x.parentElement.children].filter(c => c.tagName === x.tagName) : [];
      if (irmaos.length > 1) p += ':nth-of-type(' + (irmaos.indexOf(x) + 1) + ')';
      partes.unshift(p);
    }
    return partes.join(' > ');
  };
  const rotulo = (el) => ((el.labels && el.labels[0] && el.labels[0].innerText) || el.getAttribute('aria-label')
    || el.placeholder || el.innerText || el.value || el.name || '').trim().slice(0, 80);
  const mandar = (o) => { try { window.zylosGravar(JSON.stringify(o)); } catch (e) {} };
  const campo = (el) => el && el.matches && el.matches('input:not([type=submit]):not([type=button]):not([type=checkbox]):not([type=radio]),textarea,select');
  const preenchido = (el) => mandar({acao: 'digitar', seletor: sel(el), rotulo: rotulo(el), valor: el.value, senha: el.type === 'password'});
  document.addEventListener('change', e => { if (campo(e.target)) preenchido(e.target); }, true);
  document.addEventListener('click', e => {
    if (campo(e.target)) return;
    const el = (e.target.closest && e.target.closest('a,button,input,[role=button],[role=link],[onclick],label,summary')) || e.target;
    mandar({acao: 'clicar', seletor: sel(el), rotulo: rotulo(el)});
  }, true);
  document.addEventListener('keydown', e => {
    if (e.key === 'Enter' && campo(e.target) && e.target.tagName !== 'TEXTAREA') {
      preenchido(e.target);
      mandar({acao: 'tecla', tecla: 'Enter'});
    }
  }, true);
})()"#;

/// Um passo da rotina.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "acao", rename_all = "snake_case")]
pub enum Passo {
    Abrir {
        url: String,
    },
    Clicar {
        seletor: String,
        rotulo: String,
    },
    Digitar {
        seletor: String,
        rotulo: String,
        /// Texto comum. Vazio quando é segredo.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        valor: Option<String>,
        /// Nome do segredo que preenche o campo (vem do cofre ao repetir).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        segredo: Option<String>,
    },
    Tecla {
        tecla: String,
    },
}

/// Nome do segredo a partir do rótulo do campo: "Senha do banco" → `senha_do_banco`.
fn nome_segredo(rotulo: &str, seletor: &str) -> String {
    let base = if rotulo.trim().is_empty() {
        seletor
    } else {
        rotulo
    };
    let s: String = base
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    let s = s.trim_matches('_').to_string();
    let mut limpo = String::new();
    for c in s.chars() {
        if !(c == '_' && limpo.ends_with('_')) {
            limpo.push(c);
        }
    }
    if limpo.is_empty() {
        "segredo".into()
    } else {
        limpo.chars().take(40).collect()
    }
}

/// Transforma o que o ouvinte mandou num passo, escondendo segredos.
fn passo_do_evento(v: &Value, segredos: &Segredos) -> Option<Passo> {
    // Rótulo e seletor também vão para o arquivo: dado sensível neles vira "campo".
    let txt = |k: &str| {
        let t = v[k].as_str().unwrap_or_default().to_string();
        let sensivel = matches!(k, "rotulo" | "seletor")
            && tipos_no_texto(&t, segredos)
                .iter()
                .any(|x| TIPOS_PADRAO.contains(x));
        if sensivel {
            "campo".to_string()
        } else {
            t
        }
    };
    match v["acao"].as_str()? {
        "clicar" => Some(Passo::Clicar {
            seletor: txt("seletor"),
            rotulo: txt("rotulo"),
        }),
        "tecla" => Some(Passo::Tecla {
            tecla: txt("tecla"),
        }),
        "digitar" => {
            let valor = txt("valor");
            let (seletor, rotulo) = (txt("seletor"), txt("rotulo"));
            let sensivel = v["senha"].as_bool() == Some(true)
                || tipos_no_texto(&valor, segredos)
                    .iter()
                    .any(|t| TIPOS_PADRAO.contains(t));
            Some(if sensivel {
                Passo::Digitar {
                    segredo: Some(nome_segredo(&rotulo, &seletor)),
                    seletor,
                    rotulo,
                    valor: None,
                }
            } else {
                Passo::Digitar {
                    seletor,
                    rotulo,
                    valor: Some(valor),
                    segredo: None,
                }
            })
        }
        _ => None,
    }
}

/// Junta passos repetidos (o Enter e o `change` mandam o mesmo campo duas vezes).
fn acrescentar(passos: &mut Vec<Passo>, p: Passo) {
    if let (Some(Passo::Digitar { seletor: a, .. }), Passo::Digitar { seletor: b, .. }) =
        (passos.last(), &p)
    {
        if a == b {
            passos.pop();
        }
    }
    // Um clique no rótulo seguido do campo é ruído: o campo já vem no `digitar`.
    passos.push(p);
}

/// Gravação em andamento numa aba.
pub struct Gravador {
    passos: Arc<Mutex<Vec<Passo>>>,
    tarefa: tokio::task::JoinHandle<()>,
}

impl Gravador {
    /// Começa a gravar. `segredos` são valores conhecidos (do cofre) que nunca podem ir
    /// para o arquivo, além de senha e dados que o detector reconhece.
    pub async fn comecar(aba: &Aba, segredos: Segredos) -> Resultado<Gravador> {
        let mut ev = aba.eventos();
        aba.comando("Runtime.enable", json!({})).await?;
        aba.comando("Page.enable", json!({})).await?;
        aba.comando("Runtime.addBinding", json!({ "name": BINDING }))
            .await?;
        aba.comando(
            "Page.addScriptToEvaluateOnNewDocument",
            json!({ "source": OUVINTE }),
        )
        .await?;
        aba.avaliar(OUVINTE).await?;
        let url = aba.url().await.unwrap_or_default();
        let passos = Arc::new(Mutex::new(Vec::new()));
        if !url.is_empty() && url != "about:blank" {
            passos.lock().map(|mut p| p.push(Passo::Abrir { url })).ok();
        }
        let sessao = aba.sessao().to_string();
        let p2 = passos.clone();
        let tarefa = tokio::spawn(async move {
            loop {
                match ev.recv().await {
                    Ok((Some(s), m, params)) if s == sessao && m == "Runtime.bindingCalled" => {
                        if params["name"] != BINDING {
                            continue;
                        }
                        let Some(v) = params["payload"]
                            .as_str()
                            .and_then(|t| serde_json::from_str::<Value>(t).ok())
                        else {
                            continue;
                        };
                        if let Some(p) = passo_do_evento(&v, &segredos) {
                            if let Ok(mut l) = p2.lock() {
                                acrescentar(&mut l, p);
                            }
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(n)) => {
                        tracing::warn!(
                            perdidos = n,
                            "gravação: eventos perdidos; confira os passos"
                        );
                    }
                    Ok(_) => {}
                    Err(_) => break,
                }
            }
        });
        Ok(Gravador { passos, tarefa })
    }

    /// Os passos gravados até agora.
    pub fn passos(&self) -> Vec<Passo> {
        self.passos.lock().map(|p| p.clone()).unwrap_or_default()
    }

    /// Para de gravar e devolve os passos.
    pub async fn parar(self) -> Vec<Passo> {
        // Dá tempo de chegarem os últimos eventos.
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        self.tarefa.abort();
        self.passos()
    }
}

/// Os segredos que a rotina precisa para rodar.
pub fn segredos_da_rotina(passos: &[Passo]) -> Vec<String> {
    let mut v: Vec<String> = passos
        .iter()
        .filter_map(|p| match p {
            Passo::Digitar {
                segredo: Some(s), ..
            } => Some(s.clone()),
            _ => None,
        })
        .collect();
    v.sort();
    v.dedup();
    v
}

/// Grava a skill em `pasta`: `SKILL.md` com as instruções em linguagem simples e
/// `passos.json` com os passos (sem nenhum segredo).
pub fn escrever_skill(
    pasta: &Path,
    nome: &str,
    descricao: &str,
    passos: &[Passo],
) -> std::io::Result<()> {
    std::fs::create_dir_all(pasta)?;
    let mut md = format!(
        "---\nname: {nome}\ndescription: {}\n---\n\n# {nome}\n\nRotina gravada por demonstração. Repita os passos com as ferramentas `navegador.*` \
         (ou rode `passos.json` com o reprodutor do zylos).\n\n",
        descricao.replace('\n', " ")
    );
    let segs = segredos_da_rotina(passos);
    if !segs.is_empty() {
        md.push_str(&format!(
            "Segredos necessários (nunca escreva o valor aqui; peça ao cofre ou a uma pessoa): {}.\n\n",
            segs.iter().map(|s| format!("`{s}`")).collect::<Vec<_>>().join(", ")
        ));
    }
    md.push_str("## Passos\n\n");
    for (i, p) in passos.iter().enumerate() {
        let linha = match p {
            Passo::Abrir { url } => format!("Abra `{url}`."),
            Passo::Clicar { seletor, rotulo } => {
                format!("Clique em \"{rotulo}\" (`{seletor}`).")
            }
            Passo::Digitar {
                seletor,
                rotulo,
                valor: Some(v),
                ..
            } => format!("No campo \"{rotulo}\" (`{seletor}`), digite \"{v}\"."),
            Passo::Digitar {
                seletor,
                rotulo,
                segredo,
                ..
            } => format!(
                "No campo \"{rotulo}\" (`{seletor}`), digite o segredo `{}`.",
                segredo.as_deref().unwrap_or("segredo")
            ),
            Passo::Tecla { tecla } => format!("Aperte {tecla}."),
        };
        md.push_str(&format!("{}. {linha}\n", i + 1));
    }
    std::fs::write(pasta.join("SKILL.md"), md)?;
    std::fs::write(
        pasta.join("passos.json"),
        serde_json::to_vec_pretty(&json!({ "passos": passos })).unwrap_or_default(),
    )
}

/// Lê os passos de uma skill gravada.
pub fn ler_passos(pasta: &Path) -> std::io::Result<Vec<Passo>> {
    let v: Value = serde_json::from_slice(&std::fs::read(pasta.join("passos.json"))?)
        .map_err(std::io::Error::other)?;
    serde_json::from_value(v["passos"].clone()).map_err(std::io::Error::other)
}

/// Repete os passos numa aba. `segredo(nome)` dá o valor de cada segredo.
pub async fn reproduzir(
    aba: &Aba,
    passos: &[Passo],
    segredo: &dyn Fn(&str) -> Option<String>,
) -> Resultado<()> {
    for p in passos {
        match p {
            Passo::Abrir { url } => {
                aba.navegar(url).await?;
            }
            Passo::Clicar { seletor, rotulo } => {
                let el = match aba.localizar(Some(seletor), None).await {
                    Ok(e) => e,
                    Err(_) => aba.localizar(None, Some(rotulo)).await?,
                };
                aba.clicar(&el).await?;
            }
            Passo::Digitar {
                seletor,
                rotulo,
                valor,
                segredo: nome,
            } => {
                let texto = match (valor, nome) {
                    (Some(v), _) => v.clone(),
                    (None, Some(n)) => segredo(n).ok_or_else(|| {
                        ErroCdp::Protocolo(format!("falta o segredo {n} para repetir a rotina"))
                    })?,
                    (None, None) => String::new(),
                };
                let el = match aba.localizar(Some(seletor), None).await {
                    Ok(e) => e,
                    Err(_) => aba.localizar(None, Some(rotulo)).await?,
                };
                aba.digitar(&el, &texto, true).await?;
            }
            Passo::Tecla { tecla } => aba.tecla(tecla).await?,
        }
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn senha_e_cpf_viram_segredo_e_texto_comum_fica() {
        let s = Segredos::novo();
        let senha = passo_do_evento(
            &json!({"acao": "digitar", "seletor": "#senha", "rotulo": "Senha do banco", "valor": "hunter2!!", "senha": true}),
            &s,
        )
        .unwrap();
        assert_eq!(
            senha,
            Passo::Digitar {
                seletor: "#senha".into(),
                rotulo: "Senha do banco".into(),
                valor: None,
                segredo: Some("senha_do_banco".into())
            }
        );
        let cpf = passo_do_evento(
            &json!({"acao": "digitar", "seletor": "#doc", "rotulo": "CPF", "valor": "529.982.247-25"}),
            &s,
        )
        .unwrap();
        assert!(matches!(cpf, Passo::Digitar { valor: None, .. }));
        let nome = passo_do_evento(
            &json!({"acao": "digitar", "seletor": "#nome", "rotulo": "Nome", "valor": "Ana"}),
            &s,
        )
        .unwrap();
        assert!(matches!(nome, Passo::Digitar { valor: Some(_), .. }));
    }

    #[test]
    fn dado_sensivel_no_rotulo_nao_vai_para_o_arquivo() {
        let p = passo_do_evento(
            &json!({"acao": "clicar", "seletor": "#x", "rotulo": "Confirmar CPF 529.982.247-25"}),
            &Segredos::novo(),
        )
        .unwrap();
        assert_eq!(
            p,
            Passo::Clicar {
                seletor: "#x".into(),
                rotulo: "campo".into()
            }
        );
    }

    #[test]
    fn campo_repetido_vira_um_passo() {
        let mut v = Vec::new();
        for _ in 0..2 {
            acrescentar(
                &mut v,
                Passo::Digitar {
                    seletor: "#a".into(),
                    rotulo: "".into(),
                    valor: Some("x".into()),
                    segredo: None,
                },
            );
        }
        assert_eq!(v.len(), 1);
    }
}
