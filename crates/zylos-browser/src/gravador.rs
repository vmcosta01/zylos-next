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
use std::time::Duration;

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
  // O rótulo que envolve a lista traria junto o texto de todas as opções.
  const doRotulo = (l) => {
    if (!l.querySelector('select,textarea')) return l.innerText;
    const c = l.cloneNode(true);
    c.querySelectorAll('select,textarea,script,style').forEach(x => x.remove());
    return c.textContent.replace(/\s+/g, ' ');
  };
  const lista = (el) => el.tagName === 'SELECT';
  const rotulo = (el) => ((el.labels && el.labels[0] && doRotulo(el.labels[0])) || el.getAttribute('aria-label')
    || el.placeholder || (lista(el) ? '' : el.innerText || el.value) || el.name || '').trim().slice(0, 80);
  // F65.13: outros jeitos de achar o mesmo elemento, para quando a página mudar.
  const alts = (el) => {
    const v = [];
    const t = el.tagName.toLowerCase();
    const q = (x) => x.replace(/"/g, '\\"');
    if (el.id) v.push('#' + CSS.escape(el.id));
    if (el.name) v.push(t + '[name="' + q(el.name) + '"]');
    for (const a of ['data-testid', 'data-test', 'aria-label', 'placeholder', 'title']) {
      const x = el.getAttribute(a);
      if (x) v.push(t + '[' + a + '="' + q(x) + '"]');
    }
    const principal = sel(el);
    return [...new Set(v)].filter(x => x !== principal).slice(0, 5);
  };
  const mandar = (o) => { try { window.zylosGravar(JSON.stringify(o)); } catch (e) {} };
  const campo = (el) => el && el.matches && el.matches('input:not([type=submit]):not([type=button]):not([type=checkbox]):not([type=radio]),textarea,select');
  const preenchido = (el) => mandar({acao: 'digitar', seletor: sel(el), alternativos: alts(el), rotulo: rotulo(el), valor: lista(el) && el.selectedOptions[0] ? el.selectedOptions[0].text : el.value, senha: el.type === 'password'});
  document.addEventListener('change', e => { if (campo(e.target)) preenchido(e.target); }, true);
  document.addEventListener('click', e => {
    if (campo(e.target)) return;
    const el = (e.target.closest && e.target.closest('a,button,input,[role=button],[role=link],[onclick],label,summary')) || e.target;
    mandar({acao: 'clicar', seletor: sel(el), alternativos: alts(el), rotulo: rotulo(el)});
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
        /// Outros seletores que já acharam o elemento (F65.13), tentados depois do primeiro.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        alternativos: Vec<String>,
        /// Quando o passo está feito. Sem condição, o clique basta.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ate: Option<Condicao>,
    },
    Digitar {
        seletor: String,
        rotulo: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        alternativos: Vec<String>,
        /// Sem condição, o passo termina quando o campo fica com o texto digitado.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ate: Option<Condicao>,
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

/// Como saber que um passo terminou (F65.13).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Condicao {
    /// O texto aparece na página.
    Texto { texto: String },
    /// O campo fica com este valor.
    Valor { seletor: String, valor: String },
    /// O endereço da página passa a conter isto.
    Endereco { contem: String },
    /// Aparece um arquivo novo com esta extensão na pasta (download terminado).
    Download { pasta: String, extensao: String },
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
    // Seletor alternativo com dado sensível fica de fora, como o principal.
    let alternativos: Vec<String> = v["alternativos"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .filter(|t| {
                    !tipos_no_texto(t, segredos)
                        .iter()
                        .any(|x| TIPOS_PADRAO.contains(x))
                })
                .take(5)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    match v["acao"].as_str()? {
        "clicar" => Some(Passo::Clicar {
            seletor: txt("seletor"),
            rotulo: txt("rotulo"),
            alternativos,
            ate: None,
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
                    alternativos,
                    ate: None,
                    valor: None,
                }
            } else {
                Passo::Digitar {
                    seletor,
                    rotulo,
                    alternativos,
                    ate: None,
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

/// Campos digitados que aceitam outro valor ao repetir: o rótulo, ou o seletor sem rótulo.
pub fn campos_da_rotina(passos: &[Passo]) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for p in passos {
        let Passo::Digitar {
            seletor,
            rotulo,
            segredo: None,
            ..
        } = p
        else {
            continue;
        };
        let nome = if rotulo.trim().is_empty() {
            seletor
        } else {
            rotulo
        };
        if !v.contains(nome) {
            v.push(nome.clone());
        }
    }
    v
}

/// Troca o que será digitado num campo (160), pelo nome de [`campos_da_rotina`]. A condição
/// do passo que esperava o texto antigo passa a esperar o novo.
pub fn trocar_valor(passos: &mut [Passo], campo: &str, novo: &str) -> Result<(), String> {
    let campos = campos_da_rotina(passos);
    let Some(certo) = campos
        .iter()
        .find(|c| c.trim().to_lowercase() == campo.trim().to_lowercase())
    else {
        return Err(if campos.is_empty() {
            "esta rotina não tem campo digitado para trocar".into()
        } else {
            format!(
                "a rotina não tem o campo \"{campo}\"; campos: {}",
                campos.join(", ")
            )
        });
    };
    for p in passos {
        let Passo::Digitar {
            seletor,
            rotulo,
            valor,
            ate,
            segredo: None,
            ..
        } = p
        else {
            continue;
        };
        if rotulo != certo && !(rotulo.trim().is_empty() && seletor == certo) {
            continue;
        }
        let antigo = valor.replace(novo.to_string());
        match ate {
            Some(Condicao::Valor { valor: v, .. } | Condicao::Texto { texto: v })
                if Some(&*v) == antigo.as_ref() =>
            {
                *v = novo.to_string();
            }
            _ => {}
        }
    }
    Ok(())
}

/// Volta os textos digitados e as condições para os de `gravados`: o que se troca numa
/// repetição não muda a rotina guardada.
pub fn restaurar_valores(passos: &mut [Passo], gravados: &[Passo]) {
    for (p, g) in passos.iter_mut().zip(gravados) {
        if let (
            Passo::Digitar { valor, ate, .. },
            Passo::Digitar {
                valor: v, ate: a, ..
            },
        ) = (p, g)
        {
            valor.clone_from(v);
            ate.clone_from(a);
        }
    }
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
            Passo::Clicar {
                seletor, rotulo, ..
            } => {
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

/// Grava só o `passos.json` de uma skill (depois de [`reproduzir_aprendendo`]).
pub fn atualizar_passos(pasta: &Path, passos: &[Passo]) -> std::io::Result<()> {
    std::fs::write(
        pasta.join("passos.json"),
        serde_json::to_vec_pretty(&json!({ "passos": passos })).map_err(std::io::Error::other)?,
    )
}

/// Espera padrão de cada tentativa pela condição do passo.
pub const ESPERA_CONDICAO: Duration = Duration::from_secs(10);

/// Repete os passos numa aba. `segredo(nome)` dá o valor de cada segredo.
pub async fn reproduzir(
    aba: &Aba,
    passos: &[Passo],
    segredo: &dyn Fn(&str) -> Option<String>,
) -> Resultado<()> {
    let mut copia = passos.to_vec();
    reproduzir_aprendendo(aba, &mut copia, segredo, ESPERA_CONDICAO).await
}

/// Repete os passos e aprende (F65.13). Cada passo tenta o seletor, depois os alternativos e
/// por fim o rótulo; só termina quando a condição dele vale (até `espera` por tentativa).
/// Um alternativo que funcionou passa a ser o seletor do passo, e o antigo vira alternativo:
/// grave `passos` de volta com [`atualizar_passos`]. O erro diz o passo e o que foi tentado,
/// sem conteúdo da página.
pub async fn reproduzir_aprendendo(
    aba: &Aba,
    passos: &mut [Passo],
    segredo: &dyn Fn(&str) -> Option<String>,
    espera: Duration,
) -> Resultado<()> {
    for (i, p) in passos.iter_mut().enumerate() {
        match p {
            Passo::Abrir { url } => {
                aba.navegar(url).await?;
            }
            Passo::Tecla { tecla } => aba.tecla(tecla).await?,
            Passo::Clicar {
                seletor,
                rotulo,
                alternativos,
                ate,
            } => {
                let acao = Acao::Clicar;
                tentar(
                    aba,
                    i,
                    seletor,
                    rotulo,
                    alternativos,
                    ate.as_ref(),
                    &acao,
                    espera,
                )
                .await?;
            }
            Passo::Digitar {
                seletor,
                rotulo,
                alternativos,
                ate,
                valor,
                segredo: nome,
            } => {
                let texto = match (valor.as_ref(), nome.as_ref()) {
                    (Some(v), _) => v.clone(),
                    (None, Some(n)) => segredo(n).ok_or_else(|| {
                        ErroCdp::Protocolo(format!("falta o segredo {n} para repetir a rotina"))
                    })?,
                    (None, None) => String::new(),
                };
                let acao = Acao::Digitar(texto);
                tentar(
                    aba,
                    i,
                    seletor,
                    rotulo,
                    alternativos,
                    ate.as_ref(),
                    &acao,
                    espera,
                )
                .await?;
            }
        }
    }
    Ok(())
}

enum Acao {
    Clicar,
    Digitar(String),
}

/// Onde o elemento foi achado.
enum Achado {
    Seletor(String),
    Rotulo,
}

#[allow(
    clippy::too_many_arguments,
    reason = "função interna do laço; agrupar em struct só mudaria o nome"
)]
async fn tentar(
    aba: &Aba,
    indice: usize,
    seletor: &mut String,
    rotulo: &str,
    alternativos: &mut Vec<String>,
    ate: Option<&Condicao>,
    acao: &Acao,
    espera: Duration,
) -> Resultado<()> {
    let mut candidatos: Vec<Achado> = std::iter::once(seletor.clone())
        .chain(alternativos.iter().cloned())
        .filter(|s| !s.trim().is_empty())
        .map(Achado::Seletor)
        .collect();
    if !rotulo.trim().is_empty() {
        candidatos.push(Achado::Rotulo);
    }
    if let Some(Condicao::Download { pasta, .. }) = ate {
        aba.comando(
            "Page.setDownloadBehavior",
            json!({"behavior": "allow", "downloadPath": pasta}),
        )
        .await?;
    }
    let mut achou_algum = false;
    for c in candidatos {
        let el = match &c {
            Achado::Seletor(s) => aba.localizar(Some(s), None).await,
            Achado::Rotulo => aba.localizar(None, Some(rotulo)).await,
        };
        let Ok(el) = el else { continue };
        achou_algum = true;
        let antes = match ate {
            Some(Condicao::Download { pasta, .. }) => arquivos(pasta),
            _ => Vec::new(),
        };
        let condicao = match (ate, acao) {
            (Some(c), _) => Some(c.clone()),
            (None, Acao::Digitar(t)) => match &c {
                Achado::Seletor(s) => Some(Condicao::Valor {
                    seletor: s.clone(),
                    valor: t.clone(),
                }),
                Achado::Rotulo => None,
            },
            (None, Acao::Clicar) => None,
        };
        match acao {
            Acao::Clicar => aba.clicar(&el).await?,
            Acao::Digitar(t) => aba.digitar_conferindo(&el, t).await.map(drop)?,
        }
        let feito = match &condicao {
            None => true,
            Some(cond) => esperar(aba, cond, &antes, espera).await?,
        };
        if feito {
            if let Achado::Seletor(s) = c {
                aprender(seletor, alternativos, s);
            }
            return Ok(());
        }
    }
    Err(ErroCdp::Protocolo(if achou_algum {
        format!(
            "passo {}: o elemento foi achado, mas a condição de fim não aconteceu",
            indice + 1
        )
    } else {
        format!(
            "passo {}: não achei o elemento por nenhum seletor nem pelo rótulo",
            indice + 1
        )
    }))
}

/// O seletor que funcionou vira o principal; o antigo fica como alternativo.
fn aprender(seletor: &mut String, alternativos: &mut Vec<String>, funcionou: String) {
    if *seletor == funcionou {
        return;
    }
    alternativos.retain(|a| *a != funcionou);
    let antigo = std::mem::replace(seletor, funcionou);
    alternativos.insert(0, antigo);
    alternativos.truncate(5);
}

fn arquivos(pasta: &str) -> Vec<String> {
    std::fs::read_dir(pasta)
        .map(|l| {
            l.filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default()
}

async fn esperar(
    aba: &Aba,
    cond: &Condicao,
    antes: &[String],
    espera: Duration,
) -> Resultado<bool> {
    let fim = tokio::time::Instant::now() + espera;
    loop {
        if vale(aba, cond, antes).await? {
            return Ok(true);
        }
        if tokio::time::Instant::now() >= fim {
            return Ok(false);
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// A condição vale agora?
async fn vale(aba: &Aba, cond: &Condicao, antes: &[String]) -> Resultado<bool> {
    let js = |v: &str| serde_json::to_string(v).unwrap_or_else(|_| "\"\"".into());
    let expr = match cond {
        Condicao::Texto { texto } => format!(
            "(document.body ? document.body.innerText : '').includes({})",
            js(texto)
        ),
        Condicao::Valor { seletor, valor } => format!(
            "(() => {{ const e = document.querySelector({}); const v = {}; return !!e && (e.value === v || (e.tagName === 'SELECT' && [...e.selectedOptions].some(o => o.text === v || o.text.toLowerCase() === v.trim().toLowerCase()))); }})()",
            js(seletor),
            js(valor)
        ),
        Condicao::Endereco { contem } => format!("location.href.includes({})", js(contem)),
        Condicao::Download { pasta, extensao } => {
            let ext = extensao.trim_start_matches('.').to_lowercase();
            return Ok(arquivos(pasta).iter().any(|n| {
                !antes.contains(n)
                    && n.to_lowercase().ends_with(&format!(".{ext}"))
                    && !n.ends_with(".crdownload")
            }));
        }
    };
    // Durante a troca de página o contexto some: conta como "ainda não".
    Ok(aba.avaliar(&expr).await.ok().and_then(|v| v.as_bool()) == Some(true))
}

#[cfg(test)]
mod testes {
    use super::*;

    /// 160: a mesma rotina com outro texto, sem mudar o que ficou guardado.
    #[test]
    fn rotina_repete_com_outro_valor_e_guarda_o_original() {
        let digitar = |rotulo: &str, valor: Option<&str>, segredo: Option<&str>| Passo::Digitar {
            seletor: format!("#{}", rotulo.to_lowercase()),
            rotulo: rotulo.into(),
            alternativos: vec![],
            ate: valor.map(|v| Condicao::Valor {
                seletor: "#x".into(),
                valor: v.into(),
            }),
            valor: valor.map(str::to_string),
            segredo: segredo.map(str::to_string),
        };
        let gravados = vec![
            digitar("Cidade", Some("Vitória"), None),
            digitar("Senha", None, Some("senha")),
        ];
        assert_eq!(campos_da_rotina(&gravados), ["Cidade"]);
        let mut passos = gravados.clone();
        trocar_valor(&mut passos, "cidade", "Serra").unwrap();
        assert_eq!(passos[0], digitar("Cidade", Some("Serra"), None));
        assert_eq!(passos[1], gravados[1]);
        let e = trocar_valor(&mut passos, "Senha", "x").unwrap_err();
        assert!(e.contains("campos: Cidade"), "{e}");
        restaurar_valores(&mut passos, &gravados);
        assert_eq!(passos, gravados);
    }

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
                segredo: Some("senha_do_banco".into()),
                alternativos: Vec::new(),
                ate: None,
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
                rotulo: "campo".into(),
                alternativos: Vec::new(),
                ate: None,
            }
        );
    }

    #[test]
    fn alternativo_sensivel_fica_de_fora_e_o_que_funcionou_vira_principal() {
        let p = passo_do_evento(
            &json!({"acao": "clicar", "seletor": "#a", "rotulo": "Ok",
                    "alternativos": ["button[title=\"529.982.247-25\"]", "button[name=\"ok\"]"]}),
            &Segredos::novo(),
        )
        .unwrap();
        let Passo::Clicar { alternativos, .. } = &p else {
            panic!("{p:?}")
        };
        assert_eq!(alternativos, &vec!["button[name=\"ok\"]".to_string()]);
        let mut sel = "#a".to_string();
        let mut alts = vec!["#b".to_string(), "#c".to_string()];
        aprender(&mut sel, &mut alts, "#c".into());
        assert_eq!(sel, "#c");
        assert_eq!(alts, vec!["#a".to_string(), "#b".to_string()]);
        let v = serde_json::to_value(Passo::Clicar {
            seletor: "#x".into(),
            rotulo: "X".into(),
            alternativos: Vec::new(),
            ate: Some(Condicao::Texto {
                texto: "Pronto".into(),
            }),
        })
        .unwrap();
        assert_eq!(v["ate"], json!({"tipo": "texto", "texto": "Pronto"}));
        // passos.json antigo (sem os campos novos) continua legível.
        let velho: Passo =
            serde_json::from_value(json!({"acao": "clicar", "seletor": "#x", "rotulo": "X"}))
                .unwrap();
        assert!(matches!(velho, Passo::Clicar { ate: None, .. }));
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
                    alternativos: Vec::new(),
                    ate: None,
                },
            );
        }
        assert_eq!(v.len(), 1);
    }
}
