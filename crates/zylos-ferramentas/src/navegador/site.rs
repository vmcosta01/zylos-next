//! Roteiros de site (F93.7): `navegador.guardar_roteiro`, `.roteiros` e `.seguir_roteiro`.
//!
//! O bot faz a tarefa uma vez com as outras ferramentas `navegador.*`, guarda os passos com um
//! nome e depois os repete com outros valores. A repetição não adivinha: se o alvo de um passo
//! não está na página, igual e único, ela para e diz em qual. E não dá o passo que compra,
//! marca, assina ou envia: para antes dele, e quem decide é a pessoa.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use zylos_browser::cdp::{Aba, Elemento};

use super::{aperta_enter, assentar, falha, Sessoes, RISCO_JS, SO_LINK_JS};
use crate::guardados::{dono_do_contexto, Guardados};
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// Quanto se espera o alvo de um passo aparecer.
const ESPERA_ALVO: Duration = Duration::from_secs(10);
const NOME: &str = "^[a-z0-9_-]{1,60}$";

/// Endereços de partida, para o bot não procurar (nem errar) o site oficial. O caminho dentro
/// de cada um a pessoa mostra uma vez: ele muda, e muito fica atrás do login.
const SITES: [(&str, &str, &str); 6] = [
    ("comida", "iFood", "https://www.ifood.com.br/"),
    ("comida", "Rappi", "https://www.rappi.com.br/"),
    ("transporte", "Uber", "https://m.uber.com/"),
    ("consultas", "Doctoralia", "https://www.doctoralia.com.br/"),
    ("governo", "gov.br", "https://www.gov.br/pt-br"),
    ("governo", "Meu INSS", "https://meu.inss.gov.br/"),
];

/// Como reconhecer um elemento na próxima visita.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Marca {
    tag: String,
    tipo: String,
    texto: String,
    rotulo: String,
    nome: String,
}

impl Marca {
    fn descrever(&self) -> &str {
        [&self.texto, &self.rotulo, &self.nome, &self.tag]
            .into_iter()
            .find(|t| !t.is_empty())
            .map_or("", String::as_str)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "acao", rename_all = "snake_case")]
enum Acao {
    Clicar {
        marca: Marca,
    },
    /// O texto digitado não é guardado: vira um campo, preenchido a cada repetição.
    Digitar {
        marca: Marca,
        campo: String,
    },
    Tecla {
        tecla: String,
    },
}

impl Acao {
    fn descrever(&self) -> String {
        match self {
            Acao::Clicar { marca } => format!("clicar em \"{}\"", marca.descrever()),
            Acao::Digitar { marca, campo } => {
                format!("digitar {campo} em \"{}\"", marca.descrever())
            }
            Acao::Tecla { tecla } => format!("apertar {tecla}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Passo {
    #[serde(flatten)]
    acao: Acao,
    /// De que site era a página. O login do gov.br, por exemplo, passa por outro endereço.
    origem: String,
    /// Já na gravação a página pedia confirmação aqui.
    para: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct RoteiroSite {
    descricao: String,
    url: String,
    passos: Vec<Passo>,
    quando: DateTime<Utc>,
}

impl RoteiroSite {
    /// Os campos a preencher; o que é da pessoa (senha, cartão, código) não entra.
    fn campos(&self) -> Vec<&str> {
        let mut v = Vec::new();
        for p in self.passos.iter().filter(|p| !p.para) {
            if let Acao::Digitar { campo, .. } = &p.acao {
                if !v.contains(&campo.as_str()) {
                    v.push(campo.as_str());
                }
            }
        }
        v
    }
}

/// O que [`MARCA_JS`] viu do alvo, antes de a ação mexer na página.
pub(super) struct PassoLido {
    marca: Option<Marca>,
    iguais: u64,
    origem: String,
    para: bool,
}

impl PassoLido {
    pub(super) fn novo(lido: Value, para: bool) -> Self {
        PassoLido {
            iguais: lido["iguais"].as_u64().unwrap_or(0),
            origem: lido["origem"].as_str().unwrap_or_default().to_string(),
            marca: serde_json::from_value(lido["marca"].clone()).ok(),
            para,
        }
    }

    pub(super) fn sempre_para(mut self) -> Self {
        self.para = true;
        self
    }
}

/// Os passos desde o último `navegador.abrir` da execução.
pub(super) struct Gravacao {
    url: String,
    passos: Vec<Passo>,
    /// Por que não dá para repetir, se algum passo não tem alvo único.
    impedimento: Option<String>,
}

impl Gravacao {
    pub(super) fn nova(url: &str) -> Self {
        Gravacao {
            url: url.to_string(),
            passos: Vec::new(),
            impedimento: None,
        }
    }

    pub(super) fn clicou(&mut self, lido: PassoLido) {
        self.por(lido, |_, marca| Acao::Clicar { marca });
    }

    pub(super) fn digitou(&mut self, lido: PassoLido) {
        self.por(lido, |g, marca| Acao::Digitar {
            campo: g.nome_do_campo(&marca),
            marca,
        });
    }

    pub(super) fn apertou(&mut self, tecla: &str, origem: String, para: bool) {
        self.passos.push(Passo {
            acao: Acao::Tecla {
                tecla: tecla.to_string(),
            },
            origem,
            para,
        });
    }

    fn por(&mut self, lido: PassoLido, acao: impl FnOnce(&Self, Marca) -> Acao) {
        let n = self.passos.len() + 1;
        let Some(marca) = lido.marca else {
            self.impedimento
                .get_or_insert(format!("não consegui reconhecer o alvo do passo {n}"));
            return;
        };
        if lido.iguais != 1 {
            self.impedimento.get_or_insert(format!(
                "no passo {n}, a página tem {} elementos iguais a \"{}\"",
                lido.iguais,
                marca.descrever()
            ));
        }
        let acao = acao(self, marca);
        self.passos.push(Passo {
            acao,
            origem: lido.origem,
            para: lido.para,
        });
    }

    /// Nome do campo pelo rótulo dele: o mesmo alvo tem o mesmo nome; outro alvo, um número.
    fn nome_do_campo(&self, marca: &Marca) -> String {
        let bruto = [&marca.rotulo, &marca.nome]
            .into_iter()
            .find(|t| !t.is_empty())
            .map_or("campo", String::as_str);
        let mut base = String::new();
        for c in bruto.to_lowercase().chars() {
            let c = match c {
                'á' | 'à' | 'â' | 'ã' => 'a',
                'é' | 'ê' => 'e',
                'í' => 'i',
                'ó' | 'ô' | 'õ' => 'o',
                'ú' | 'ü' => 'u',
                'ç' => 'c',
                c => c,
            };
            if c.is_ascii_alphanumeric() {
                base.push(c);
            } else if !base.is_empty() && !base.ends_with('_') {
                base.push('_');
            }
        }
        base.truncate(40);
        let base = match base.trim_end_matches('_') {
            "" => "campo",
            b => b,
        };
        let de_outro = |nome: &str| {
            self.passos.iter().any(|p| {
                matches!(&p.acao, Acao::Digitar { marca: m, campo } if campo == nome && m != marca)
            })
        };
        let mut nome = base.to_string();
        let mut n = 2;
        while de_outro(&nome) {
            nome = format!("{base}_{n}");
            n += 1;
        }
        nome
    }
}

/// As funções da marca, uma só definição para gravar e para achar.
macro_rules! marca_js {
    ($corpo:literal) => {
        concat!(
            r#"(alvo, modo) => {
  if (!alvo) return null;
  const limpo = (s) => (s || '').replace(/\s+/g, ' ').trim().slice(0, 120);
  const visivel = (e) => { const r = e.getBoundingClientRect(); return r.width > 0 && r.height > 0 && getComputedStyle(e).visibility !== 'hidden'; };
  const botao = (e) => e.tagName !== 'INPUT' || ['submit', 'button', 'image', 'reset'].includes(e.type);
  const marca = (e) => {
    const campo = ['TEXTAREA', 'SELECT'].includes(e.tagName) || !botao(e);
    const id = e.id && !/\d/.test(e.id) ? e.id : '';
    return {
      tag: e.tagName.toLowerCase(),
      tipo: limpo(e.getAttribute('type') || e.getAttribute('role')),
      texto: campo ? '' : limpo(e.innerText || (e.tagName === 'INPUT' ? e.value : '')),
      rotulo: limpo((campo && e.labels && e.labels[0] ? e.labels[0].innerText : '') || e.getAttribute('aria-label') || e.placeholder || e.title),
      nome: limpo(e.getAttribute('name') || e.getAttribute('data-testid') || id),
    };
  };
  const mesma = (a, b) => ['tag', 'tipo', 'texto', 'rotulo', 'nome'].every((k) => a[k] === b[k]);
  const todos = (m) => [...document.querySelectorAll(m.tag)].filter((e) => visivel(e) && mesma(marca(e), m));
"#,
            $corpo,
            "\n}"
        )
    };
}

/// `(el) => {marca, iguais, origem}`: sobe até o botão, link ou campo que o elemento compõe.
pub(super) const MARCA_JS: &str = marca_js!(
    r#"  let el = (alvo.closest && alvo.closest('button,a,input,select,textarea,summary,label,[role=button],[role=link],[onclick]')) || alvo;
  if (el.tagName === 'LABEL' && el.control) el = el.control;
  const m = marca(el);
  return {marca: m, iguais: todos(m).length, origem: location.origin};"#
);

/// `(marca, modo) => {iguais, x, y, coberto, so_link, risco}` do único elemento com a marca.
const ACHAR_JS: &str = marca_js!(
    r#"  const achados = todos(alvo);
  if (achados.length !== 1) return {iguais: achados.length};
  const el = achados[0];
  el.scrollIntoView({block: 'center', inline: 'center', behavior: 'instant'});
  const r = el.getBoundingClientRect();
  const x = r.left + r.width / 2, y = r.top + r.height / 2;
  const topo = document.elementFromPoint(x, y);
  const coberto = !topo || !(el.contains(topo) || topo.contains(el) || [...(el.labels || [])].includes(topo.closest('label')));
  return {iguais: 1, x, y, coberto, so_link: SO_LINK(el), risco: RISCO(el, modo)};"#
);

pub fn ferramentas(sessoes: Arc<Sessoes>, pasta: PathBuf) -> Vec<Arc<dyn Ferramenta>> {
    let guardados = Arc::new(Guardados::nova(pasta));
    let nome = json!({"type": "string", "pattern": NOME});
    let mut seguir = Perfil::novo(
        "navegador.seguir_roteiro",
        "Repete num site um roteiro guardado (veja navegador.roteiros), com os valores de campos. Para antes de comprar, marcar, assinar ou enviar, e também se a página mudou.",
        json!({
            "type": "object",
            "properties": {
                "nome": nome,
                "campos": {"type": "object", "additionalProperties": {"type": "string", "maxLength": 5000}, "description": "o valor de cada campo do roteiro"},
                "a_partir_de": {"type": "integer", "minimum": 1, "description": "continua deste passo na página já aberta"}
            },
            "required": ["nome"],
            "additionalProperties": false
        }),
        Efeito::EscritaExterna,
    )
    // Sim lembrado só para os mesmos valores e o mesmo ponto de partida.
    .com_equivalencia(&["nome", "campos", "a_partir_de"]);
    seguir.tempo_limite = Duration::from_secs(300);
    let f = |perfil, qual| -> Arc<dyn Ferramenta> {
        Arc::new(FerramentaRoteiro {
            perfil,
            qual,
            sessoes: sessoes.clone(),
            guardados: guardados.clone(),
        })
    };
    vec![
        f(
            Perfil::novo(
                "navegador.guardar_roteiro",
                "Guarda com um nome o que você fez no site desde o último navegador.abrir, para repetir depois com navegador.seguir_roteiro. O que foi digitado não é guardado: vira campo. O mesmo nome substitui o anterior.",
                json!({
                    "type": "object",
                    "properties": {
                        "nome": nome,
                        "descricao": {"type": "string", "minLength": 1, "maxLength": 300, "description": "o que o roteiro faz"}
                    },
                    "required": ["nome", "descricao"],
                    "additionalProperties": false
                }),
                Efeito::EscritaLocal,
            ),
            Qual::Guardar,
        ),
        f(
            Perfil::novo(
                "navegador.roteiros",
                "Lista os roteiros de site guardados, com os campos de cada um, e o endereço oficial de sites comuns de comida, transporte, consultas e governo. Com apagar, apaga um roteiro.",
                json!({
                    "type": "object",
                    "properties": {"apagar": nome},
                    "additionalProperties": false
                }),
                Efeito::EscritaLocal,
            ),
            Qual::Listar,
        ),
        f(seguir, Qual::Seguir),
    ]
}

#[derive(Clone, Copy)]
enum Qual {
    Guardar,
    Listar,
    Seguir,
}

struct FerramentaRoteiro {
    perfil: Perfil,
    qual: Qual,
    sessoes: Arc<Sessoes>,
    guardados: Arc<Guardados<RoteiroSite>>,
}

#[async_trait]
impl Ferramenta for FerramentaRoteiro {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let id = if ctx.id_execucao.is_empty() {
            "sem-execucao"
        } else {
            ctx.id_execucao.as_str()
        };
        let dono = dono_do_contexto(ctx);
        match self.qual {
            Qual::Guardar => self.guardar(id, &dono, &a).await,
            Qual::Listar => self.listar(&dono, a["apagar"].as_str()),
            Qual::Seguir => {
                let r = self.seguir(id, &dono, &a, ctx).await;
                let r = match r {
                    Ok(s) => self.sessoes.conferir_login(id).await.map(|()| s),
                    erro => erro,
                };
                self.sessoes.sem_codigos(id, r).await
            }
        }
    }
}

impl FerramentaRoteiro {
    async fn guardar(&self, id: &str, dono: &str, a: &Value) -> Result<Saida, ErroFerramenta> {
        let gravacoes = self.sessoes.passos.lock().await;
        let g = gravacoes
            .get(id)
            .filter(|g| !g.passos.is_empty() || g.impedimento.is_some())
            .ok_or_else(|| {
                ErroFerramenta::falhou(
                    "nada para guardar: abra o site com navegador.abrir e faça a tarefa antes",
                )
            })?;
        if let Some(m) = &g.impedimento {
            return Err(ErroFerramenta::falhou(format!(
                "não dá para repetir sem adivinhar: {m}. Refaça a tarefa por outro caminho e guarde de novo"
            )));
        }
        let nome = a["nome"].as_str().unwrap_or_default();
        let r = RoteiroSite {
            descricao: a["descricao"].as_str().unwrap_or_default().to_string(),
            url: g.url.clone(),
            passos: g.passos.clone(),
            quando: Utc::now(),
        };
        self.guardados
            .gravar(dono, nome, &r)
            .map_err(ErroFerramenta::falhou)?;
        let mut texto = format!("Roteiro {nome} guardado. Começa em {}.\n", r.url);
        for (i, p) in r.passos.iter().enumerate() {
            let para = if p.para { " (para antes)" } else { "" };
            texto.push_str(&format!("{}. {}{para}\n", i + 1, p.acao.descrever()));
        }
        Ok(
            Saida::texto(format!("{texto}Campos: {}", lista(&r.campos())))
                .com_dados(json!({"nome": nome, "campos": r.campos(), "passos": r.passos.len()})),
        )
    }

    fn listar(&self, dono: &str, apagar: Option<&str>) -> Result<Saida, ErroFerramenta> {
        if let Some(nome) = apagar {
            let havia = self
                .guardados
                .apagar(dono, nome)
                .map_err(ErroFerramenta::falhou)?;
            return Ok(Saida::texto(if havia {
                format!("Roteiro {nome} apagado.")
            } else {
                format!("Não há roteiro {nome}.")
            }));
        }
        let meus = self.guardados.listar(dono);
        let mut texto = String::from(if meus.is_empty() {
            "Nenhum roteiro guardado. Faça a tarefa uma vez no site e use navegador.guardar_roteiro.\n"
        } else {
            "Roteiros guardados:\n"
        });
        for (nome, r) in &meus {
            texto.push_str(&format!(
                "- {nome}: {} ({}; campos: {})\n",
                r.descricao,
                r.url,
                lista(&r.campos())
            ));
        }
        texto.push_str("\nEndereços oficiais:\n");
        for (area, nome, url) in SITES {
            texto.push_str(&format!("- {area}: {nome}, {url}\n"));
        }
        Ok(Saida::texto(texto))
    }

    async fn seguir(
        &self,
        id: &str,
        dono: &str,
        a: &Value,
        ctx: &Contexto,
    ) -> Result<Saida, ErroFerramenta> {
        let s = &self.sessoes;
        let nome = a["nome"].as_str().unwrap_or_default();
        let r = self.guardados.ler(dono, nome).ok_or_else(|| {
            ErroFerramenta::falhou(format!("não há roteiro {nome}; veja navegador.roteiros"))
        })?;
        let inicio = a["a_partir_de"].as_u64().unwrap_or(1) as usize;
        if !(1..=r.passos.len()).contains(&inicio) {
            return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                "a_partir_de vai de 1 a {}",
                r.passos.len()
            )));
        }
        let valores = conferir_campos(&r, &a["campos"])?;
        let aba = if a["a_partir_de"].is_null() {
            let u = s.checar_url(&r.url).await?;
            s.abrir_pagina(id, &u, ctx).await?
        } else {
            s.aba_existente(id).await?
        };
        // A repetição não é uma demonstração nova.
        s.passos.lock().await.remove(id);
        for (i, p) in r.passos.iter().enumerate().skip(inicio - 1) {
            let n = i + 1;
            if ctx.cancelar.is_cancelled() {
                return Err(ErroFerramenta::falhou(format!(
                    "cancelado antes do passo {n}"
                )));
            }
            assentar(&aba).await;
            s.conferir_final(&aba).await?;
            s.conferir_login(id).await?;
            let mudou = |m: String| {
                ErroFerramenta::falhou(format!(
                    "a página mudou e o roteiro parou no passo {n} ({}): {m}. Os passos anteriores foram feitos; nada foi confirmado. Conte à pessoa; se ela quiser, faça a tarefa de novo e guarde com o mesmo nome",
                    p.acao.descrever()
                ))
            };
            let alvo = achar(&aba, p).await?.map_err(mudou)?;
            let motivo = match alvo["risco"].as_str() {
                Some(m) => Some(m.to_string()),
                None if p.para => Some(p.acao.descrever()),
                // O sim ao roteiro fica lembrado; o que age com o login da pessoa pede um a cada
                // vez (F32.14).
                None => s
                    .site_do_login(id)
                    .await
                    .filter(|_| age_no_login(&p.acao, &alvo))
                    .map(|site| format!("{} em {site}, com o login da pessoa", p.acao.descrever())),
            };
            if let Some(motivo) = motivo {
                let url = s.conferir_final(&aba).await?;
                return Ok(parada(&r, n, &motivo, &url));
            }
            let el = Elemento {
                x: alvo["x"].as_f64().unwrap_or_default(),
                y: alvo["y"].as_f64().unwrap_or_default(),
                descricao: p.acao.descrever(),
            };
            match &p.acao {
                Acao::Clicar { .. } => aba.clicar(&el).await.map_err(falha)?,
                Acao::Digitar { campo, .. } => {
                    let aviso = aba
                        .digitar_conferindo(&el, &valores[campo])
                        .await
                        .map_err(falha)?;
                    // Campo que só formata (CEP, telefone) segue; valor diferente do pedido, não.
                    if let Some(aviso) = aviso.filter(|t| t.starts_with("ATENÇÃO")) {
                        return Err(mudou(aviso.to_string()));
                    }
                }
                Acao::Tecla { tecla } => aba.tecla(tecla).await.map_err(falha)?,
            }
        }
        assentar(&aba).await;
        let url = s.conferir_final(&aba).await?;
        Ok(Saida::texto(format!(
            "Roteiro {nome} feito até o fim ({} passos). Agora em {url}. Use navegador.ler para ver a página.",
            r.passos.len()
        ))
        .com_dados(json!({"concluido": true, "url": url})))
    }
}

fn lista(nomes: &[&str]) -> String {
    if nomes.is_empty() {
        "nenhum".into()
    } else {
        nomes.join(", ")
    }
}

fn conferir_campos(
    r: &RoteiroSite,
    dados: &Value,
) -> Result<std::collections::HashMap<String, String>, ErroFerramenta> {
    let nomes = r.campos();
    let vazio = serde_json::Map::new();
    let dados = dados.as_object().unwrap_or(&vazio);
    let certo = dados.len() == nomes.len() && nomes.iter().all(|n| dados.contains_key(*n));
    if !certo {
        return Err(ErroFerramenta::ArgumentosInvalidos(format!(
            "este roteiro pede exatamente estes campos: {}",
            lista(&nomes)
        )));
    }
    dados
        .iter()
        .map(|(k, v)| {
            v.as_str()
                .map(|t| (k.clone(), t.to_string()))
                .ok_or_else(|| ErroFerramenta::ArgumentosInvalidos(format!("{k} tem de ser texto")))
        })
        .collect()
}

/// Com o login da pessoa, só abrir link corre solto. O campo digitado ela viu ao aprovar.
fn age_no_login(acao: &Acao, alvo: &Value) -> bool {
    match acao {
        Acao::Clicar { .. } => alvo["so_link"] != true,
        Acao::Digitar { .. } => false,
        Acao::Tecla { tecla } => aperta_enter(&json!({"tecla": tecla})),
    }
}

/// Espera o alvo do passo, no site certo. `Ok(Err)` = a página não é mais a da gravação.
async fn achar(aba: &Aba, p: &Passo) -> Result<Result<Value, String>, ErroFerramenta> {
    let js = match &p.acao {
        Acao::Clicar { marca } | Acao::Digitar { marca, .. } => {
            let modo = match p.acao {
                Acao::Clicar { .. } => "clicar",
                _ => "digitar",
            };
            format!(
                "(() => {{ const RISCO = {RISCO_JS}, SO_LINK = {SO_LINK_JS}; return ({ACHAR_JS})({}, '{modo}'); }})()",
                json!(marca)
            )
        }
        Acao::Tecla { tecla } if aperta_enter(&json!({"tecla": tecla})) => {
            format!("({{iguais: 1, risco: ({RISCO_JS})(document.activeElement, 'enter')}})")
        }
        Acao::Tecla { .. } => "({iguais: 1})".to_string(),
    };
    let js = format!(
        "({{origem: location.origin, login: [...document.querySelectorAll('input[type=password]')].some((e) => e.offsetWidth > 0), alvo: {js}}})"
    );
    let inicio = Instant::now();
    loop {
        // No meio de uma troca de página não há quem responda: tenta de novo.
        let v = aba.avaliar(&js).await.unwrap_or_default();
        let alvo = &v["alvo"];
        let motivo = if v["origem"] != json!(p.origem) {
            format!(
                "era {}, agora é {}",
                p.origem,
                v["origem"].as_str().unwrap_or("outra página")
            )
        } else if alvo["iguais"] == 0 || alvo.is_null() {
            "não está mais na página".to_string()
        } else if alvo["iguais"] != 1 {
            format!("há {} iguais e não sei qual é", alvo["iguais"])
        } else if alvo["coberto"] == true {
            "há outra coisa por cima dele, como um aviso".to_string()
        } else {
            return Ok(Ok(alvo.clone()));
        };
        if inicio.elapsed() >= ESPERA_ALVO {
            return Ok(Err(if v["login"] == true {
                format!("{motivo}; o site está pedindo login, que é com a pessoa")
            } else {
                motivo
            }));
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
}

fn parada(r: &RoteiroSite, n: usize, motivo: &str, url: &str) -> Saida {
    let como = match &r.passos[n - 1].acao {
        Acao::Clicar { .. } => "navegador.clicar",
        Acao::Digitar { .. } => "navegador.digitar (ou navegador.preencher_codigo, se for código)",
        Acao::Tecla { .. } => "navegador.tecla",
    };
    let depois = if n < r.passos.len() {
        format!(" Para seguir depois disso: a_partir_de {}.", n + 1)
    } else {
        String::new()
    };
    Saida::texto(format!(
        "Parei antes do passo {n}: {motivo}. Este passo não foi dado. Leia a página com navegador.ler e mostre à pessoa o que vai ser feito, com valores, datas e endereço. Só com o sim dela use {como}.{depois}"
    ))
    .com_dados(json!({"parou_em": n, "motivo": motivo, "url": url}))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn lido(rotulo: &str, nome: &str, iguais: u64, para: bool) -> PassoLido {
        PassoLido::novo(
            json!({
                "marca": {"tag": "input", "tipo": "text", "texto": "", "rotulo": rotulo, "nome": nome},
                "iguais": iguais, "origem": "https://exemplo.com"
            }),
            para,
        )
    }

    fn roteiro(g: Gravacao) -> RoteiroSite {
        RoteiroSite {
            descricao: String::new(),
            url: g.url,
            passos: g.passos,
            quando: Utc::now(),
        }
    }

    #[test]
    fn campo_ganha_nome_do_rotulo() {
        let mut g = Gravacao::nova("https://exemplo.com");
        g.digitou(lido("Endereço de entrega:", "a", 1, false));
        g.digitou(lido("Endereço de entrega:", "b", 1, false));
        g.digitou(lido("Endereço de entrega:", "a", 1, false));
        g.digitou(lido("", "???", 1, false));
        g.digitou(lido("Senha", "", 1, true));
        let r = roteiro(g);
        assert_eq!(
            r.campos(),
            ["endereco_de_entrega", "endereco_de_entrega_2", "campo"]
        );
        assert!(conferir_campos(&r, &json!({"campo": "x"})).is_err());
        let todos = json!({"endereco_de_entrega": "1", "endereco_de_entrega_2": "2", "campo": "3"});
        assert_eq!(conferir_campos(&r, &todos).unwrap()["campo"], "3");
    }

    #[test]
    fn alvo_repetido_impede_de_guardar() {
        let mut g = Gravacao::nova("https://exemplo.com");
        g.clicou(lido("Adicionar", "", 3, false));
        assert!(g.impedimento.unwrap().contains("3 elementos iguais"));
    }

    #[test]
    fn roteiro_vai_e_volta_do_arquivo() {
        let mut g = Gravacao::nova("https://exemplo.com");
        g.clicou(lido("Buscar", "", 1, false));
        g.apertou("Enter", "https://exemplo.com".into(), true);
        let r = roteiro(g);
        let texto = serde_json::to_string(&r).unwrap();
        assert_eq!(serde_json::from_str::<RoteiroSite>(&texto).unwrap(), r);
    }
}
