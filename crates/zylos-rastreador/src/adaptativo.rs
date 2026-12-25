//! Seletores que se reencontram quando o site muda (F69.4). Enquanto o seletor CSS acha, fica
//! guardada uma impressão do elemento; se um dia não acha mais nada na mesma URL, o elemento
//! mais parecido entra no lugar e a troca é avisada.
//!
//! Adaptado do Scrapling (BSD-3-Clause, Copyright (c) 2024, Karim shoair); ver `NOTICE`.

use std::collections::{BTreeMap, HashSet};
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use dom_query::{Document, NodeId, NodeRef, Selection};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use url::Url;

use crate::extrair::EsquemaSeletores;

/// Abaixo disto, melhor o campo vazio do que o elemento errado.
const SEMELHANCA_MINIMA: f64 = 0.6;
/// Distância mínima para o segundo colocado: empate é ambíguo, não troca.
const FOLGA: f64 = 0.03;
const PRAZO_DIAS: i64 = 90;
const MAX_ELEMENTOS: usize = 20_000;
const MAX_IRMAOS: usize = 40;

/// Como o elemento era na última vez em que o seletor funcionou.
#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct Impressao {
    tag: String,
    texto: String,
    atributos: BTreeMap<String, String>,
    /// Tags da raiz até ele.
    caminho: Vec<String>,
    pai: Option<Pai>,
    irmaos: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct Pai {
    tag: String,
    texto: String,
    atributos: BTreeMap<String, String>,
}

/// Um seletor que não achava mais nada e o que entrou no lugar.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Troca {
    /// Nome do campo, ou `base`.
    pub campo: String,
    pub seletor: String,
    pub novo: String,
    pub semelhanca: f64,
}

impl Troca {
    pub fn aviso(&self) -> String {
        format!(
            "o site mudou: \"{}\" não acha mais {}; usei \"{}\" ({:.0}% parecido). Confira o valor",
            self.seletor,
            self.campo,
            self.novo,
            self.semelhanca * 100.0
        )
    }
}

pub struct Impressoes {
    banco: Mutex<Connection>,
}

impl Impressoes {
    /// `impressoes.db` na pasta de dados. Sem ela o rastreio segue, só não reencontra.
    pub fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Option<Arc<Self>> {
        let arquivo = zylos_pensar::casa_zylos(ambiente).join("impressoes.db");
        match Self::abrir(&arquivo) {
            Ok(i) => Some(Arc::new(i)),
            Err(e) => {
                tracing::warn!("seletores adaptativos desligados: {e}");
                None
            }
        }
    }

    pub fn abrir(arquivo: &Path) -> Result<Self, String> {
        if let Some(pasta) = arquivo.parent() {
            std::fs::create_dir_all(pasta).map_err(|e| e.to_string())?;
        }
        Self::preparar(Connection::open(arquivo).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())
    }

    fn preparar(banco: Connection) -> rusqlite::Result<Self> {
        banco.busy_timeout(std::time::Duration::from_secs(5))?;
        banco.execute_batch(
            "PRAGMA journal_mode=WAL;
             CREATE TABLE IF NOT EXISTS impressoes (
                 dono TEXT NOT NULL,
                 url TEXT NOT NULL,
                 identificador TEXT NOT NULL,
                 impressao TEXT NOT NULL,
                 visto_em INTEGER NOT NULL,
                 PRIMARY KEY (dono, url, identificador)
             );",
        )?;
        let s = Impressoes {
            banco: Mutex::new(banco),
        };
        s.podar()?;
        Ok(s)
    }

    /// Apaga o que não é visto há [`PRAZO_DIAS`]. Roda ao abrir e a cada página, para o prazo
    /// valer também num gateway que não reinicia.
    fn podar(&self) -> rusqlite::Result<()> {
        let limite = chrono::Utc::now().timestamp() - PRAZO_DIAS * 86_400;
        self.banco().execute(
            "DELETE FROM impressoes WHERE visto_em < ?1",
            params![limite],
        )?;
        Ok(())
    }

    fn banco(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.banco.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn ler(&self, chave: &Chave, identificador: &str) -> Result<Option<Impressao>, String> {
        let texto: Option<String> = self
            .banco()
            .query_row(
                "SELECT impressao FROM impressoes WHERE dono = ?1 AND url = ?2 AND identificador = ?3",
                params![chave.dono, chave.url, identificador],
                |l| l.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        Ok(texto.and_then(|t| serde_json::from_str(&t).ok()))
    }

    fn guardar(&self, chave: &Chave, identificador: &str, no: &NodeRef) -> Result<(), String> {
        let impressao = serde_json::to_string(&imprimir(no)).map_err(|e| e.to_string())?;
        self.banco()
            .execute(
                "INSERT INTO impressoes (dono, url, identificador, impressao, visto_em)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT (dono, url, identificador)
                 DO UPDATE SET impressao = excluded.impressao, visto_em = excluded.visto_em",
                params![
                    chave.dono,
                    chave.url,
                    identificador,
                    impressao,
                    chrono::Utc::now().timestamp()
                ],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Depois de uma troca a impressão fica a original (senão o erro se acumularia de troca em
    /// troca); só o prazo anda.
    fn renovar(&self, chave: &Chave, identificador: &str) -> Result<(), String> {
        self.banco()
            .execute(
                "UPDATE impressoes SET visto_em = ?4
                 WHERE dono = ?1 AND url = ?2 AND identificador = ?3",
                params![
                    chave.dono,
                    chave.url,
                    identificador,
                    chrono::Utc::now().timestamp()
                ],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Guarda a impressão do que o esquema acha e troca o seletor do que não acha mais. Devolve
    /// o esquema a usar e as trocas. Esquema com XPath passa igual.
    pub fn adaptar(
        &self,
        dono: &str,
        url: &Url,
        html: &str,
        e: &EsquemaSeletores,
    ) -> Result<(EsquemaSeletores, Vec<Troca>), String> {
        let xpath = e.base.as_deref().is_some_and(crate::extrair::eh_xpath)
            || e.campos.values().any(|c| c.caminho().is_some());
        if xpath {
            return Ok((e.clone(), Vec::new()));
        }
        self.podar().map_err(|e| e.to_string())?;
        let chave = Chave {
            dono,
            url: url_da_pagina(url),
        };
        let doc = Document::from(html);
        let mut novo = e.clone();
        let mut trocas = Vec::new();
        let corpo = doc.select("body");
        // Onde procurar os campos: em cada item da base, ou na página inteira.
        let mut escopo = corpo.clone();
        if let Some(base) = &e.base {
            let identificador = format!("base\u{1f}{base}");
            let achado =
                self.resolver(&chave, &identificador, &corpo, base, true, &HashSet::new())?;
            if let Some((seletor, semelhanca)) = achado {
                trocas.push(Troca {
                    campo: "base".into(),
                    seletor: base.clone(),
                    novo: seletor.clone(),
                    semelhanca,
                });
                novo.base = Some(seletor);
            }
            escopo = novo
                .base
                .as_deref()
                .and_then(|b| corpo.try_select(b))
                .unwrap_or_default();
        }
        // O elemento que outro campo já acha não serve de substituto.
        let de_outros: HashSet<NodeId> = e
            .campos
            .values()
            .filter_map(|c| escopo.try_select(&c.seletor))
            .flat_map(|s| s.nodes().iter().map(|n| n.id).collect::<Vec<_>>())
            .collect();
        for (nome, campo) in &e.campos {
            let base = e.base.as_deref().unwrap_or_default();
            let identificador = format!("{nome}\u{1f}{}\u{1f}{base}", campo.seletor);
            let achado = self.resolver(
                &chave,
                &identificador,
                &escopo,
                &campo.seletor,
                campo.varios,
                &de_outros,
            )?;
            if let Some((seletor, semelhanca)) = achado {
                trocas.push(Troca {
                    campo: nome.clone(),
                    seletor: campo.seletor.clone(),
                    novo: seletor.clone(),
                    semelhanca,
                });
                if let Some(c) = novo.campos.get_mut(nome) {
                    c.seletor = seletor;
                }
            }
        }
        Ok((novo, trocas))
    }

    /// `None` = fica o seletor como está: ele achou, nunca foi visto aqui, ou nada é parecido.
    /// `lista`: o seletor é de vários elementos iguais, que não competem entre si.
    fn resolver(
        &self,
        chave: &Chave,
        identificador: &str,
        escopo: &Selection,
        seletor: &str,
        lista: bool,
        ocupados: &HashSet<NodeId>,
    ) -> Result<Option<(String, f64)>, String> {
        // Campo sem seletor é o próprio item. O inválido também não acha nada, mas nunca teve
        // impressão guardada; quem o acusa é a extração.
        if seletor.trim().is_empty() {
            return Ok(None);
        }
        let achados = escopo.try_select(seletor);
        if let Some(no) = achados.as_ref().and_then(|a| a.nodes().first()) {
            self.guardar(chave, identificador, no)?;
            return Ok(None);
        }
        let Some(guardada) = self.ler(chave, identificador)? else {
            return Ok(None);
        };
        // Só o primeiro item: os outros têm os mesmos campos e empatariam com ele.
        let Some(raiz) = escopo.nodes().first() else {
            return Ok(None);
        };
        let achado = reencontrar(raiz, &guardada, lista, ocupados);
        if achado.is_some() {
            self.renovar(chave, identificador)?;
        }
        Ok(achado)
    }
}

struct Chave<'a> {
    dono: &'a str,
    url: String,
}

/// Sem fragmento nem marca de campanha: a mesma página tem uma chave só.
fn url_da_pagina(url: &Url) -> String {
    let mut limpa = url.clone();
    limpa.set_fragment(None);
    let pares: Vec<(String, String)> = url
        .query_pairs()
        .filter(|(k, _)| !k.starts_with("utm_") && !matches!(&**k, "gclid" | "fbclid"))
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    limpa.set_query(None);
    if !pares.is_empty() {
        limpa.query_pairs_mut().extend_pairs(pares);
    }
    limpa.into()
}

fn nome(no: &NodeRef) -> String {
    no.node_name()
        .map(|n| n.to_ascii_lowercase())
        .unwrap_or_default()
}

/// O texto do elemento e dos de dentro, com os espaços juntos, até cerca de `max` bytes.
fn texto(no: &NodeRef, max: usize) -> String {
    let mut s = String::new();
    for n in no.descendants_it().filter(NodeRef::is_text) {
        for palavra in n.text().split_whitespace() {
            if s.len() >= max {
                return s;
            }
            if !s.is_empty() {
                s.push(' ');
            }
            s.extend(palavra.chars().take(max.saturating_sub(s.len())));
        }
    }
    s
}

fn atributos(no: &NodeRef) -> BTreeMap<String, String> {
    no.attrs()
        .into_iter()
        .map(|a| {
            (
                a.name.local.to_string(),
                a.value.chars().take(200).collect(),
            )
        })
        .collect()
}

fn ancestrais<'a>(no: &NodeRef<'a>) -> impl Iterator<Item = NodeRef<'a>> {
    std::iter::successors(no.parent(), NodeRef::parent).filter(NodeRef::is_element)
}

fn imprimir(no: &NodeRef) -> Impressao {
    let mut caminho: Vec<String> = ancestrais(no).map(|n| nome(&n)).collect();
    caminho.reverse();
    caminho.push(nome(no));
    let pai = ancestrais(no).next();
    let irmaos = std::iter::successors(
        pai.as_ref().and_then(NodeRef::first_element_child),
        NodeRef::next_element_sibling,
    )
    .filter(|n| n.id != no.id)
    .take(MAX_IRMAOS)
    .map(|n| nome(&n))
    .collect();
    Impressao {
        tag: nome(no),
        texto: texto(no, 300),
        atributos: atributos(no),
        caminho,
        pai: pai.map(|p| Pai {
            tag: nome(&p),
            texto: texto(&p, 200),
            atributos: atributos(&p),
        }),
        irmaos,
    }
}

/// Quanto duas sequências têm em comum, na mesma ordem, de 0 a 1.
fn razao<T: PartialEq>(a: &[T], b: &[T]) -> f64 {
    let total = a.len() + b.len();
    if total == 0 {
        return 1.0;
    }
    let mut linha = vec![0usize; b.len() + 1];
    for x in a {
        let mut diagonal = 0;
        for (j, y) in b.iter().enumerate() {
            let acima = linha[j + 1];
            linha[j + 1] = if x == y {
                diagonal + 1
            } else {
                acima.max(linha[j])
            };
            diagonal = acima;
        }
    }
    2.0 * linha[b.len()] as f64 / total as f64
}

fn razao_texto(a: &str, b: &str) -> f64 {
    let partes = |t: &str| -> Vec<String> {
        t.split(|c: char| !c.is_alphanumeric())
            .filter(|p| !p.is_empty())
            .map(str::to_lowercase)
            .collect()
    };
    razao(&partes(a), &partes(b))
}

fn razao_atributos(a: &BTreeMap<String, String>, b: &BTreeMap<String, String>) -> f64 {
    let (ka, kb): (Vec<_>, Vec<_>) = (a.keys().collect(), b.keys().collect());
    let (va, vb): (Vec<_>, Vec<_>) = (a.values().collect(), b.values().collect());
    (razao(&ka, &kb) + razao(&va, &vb)) / 2.0
}

/// Média do que os dois têm em comum: tag, texto, atributos, lugar na página e vizinhança.
fn semelhanca(antes: &Impressao, agora: &Impressao) -> f64 {
    let igual = |a: &str, b: &str| f64::from(u8::from(a == b));
    let mut notas = vec![igual(&antes.tag, &agora.tag)];
    if !antes.texto.is_empty() {
        notas.push(razao_texto(&antes.texto, &agora.texto));
    }
    notas.push(razao_atributos(&antes.atributos, &agora.atributos));
    // Estes dizem mais que os outros atributos: contam de novo, cada um por si.
    for nome in ["class", "id", "href", "src"] {
        if let Some(a) = antes.atributos.get(nome) {
            let b = agora.atributos.get(nome).map_or("", String::as_str);
            notas.push(razao_texto(a, b));
        }
    }
    notas.push(razao(&antes.caminho, &agora.caminho));
    if let Some(a) = &antes.pai {
        match &agora.pai {
            Some(b) => {
                notas.push(igual(&a.tag, &b.tag));
                notas.push(razao_atributos(&a.atributos, &b.atributos));
                if !a.texto.is_empty() {
                    notas.push(razao_texto(&a.texto, &b.texto));
                }
            }
            None => notas.push(0.0),
        }
    }
    if !antes.irmaos.is_empty() {
        notas.push(razao(&antes.irmaos, &agora.irmaos));
    }
    notas.iter().sum::<f64>() / notas.len() as f64
}

/// O elemento de `raiz` mais parecido com o guardado e um seletor que leva até ele.
fn reencontrar(
    raiz: &NodeRef,
    guardada: &Impressao,
    lista: bool,
    ocupados: &HashSet<NodeId>,
) -> Option<(String, f64)> {
    let mut candidatos: Vec<(f64, NodeRef, Impressao)> = raiz
        .descendants_it()
        .filter(NodeRef::is_element)
        .take(MAX_ELEMENTOS)
        .filter(|n| !ocupados.contains(&n.id))
        .map(|n| {
            let i = imprimir(&n);
            (semelhanca(guardada, &i), n, i)
        })
        .filter(|(nota, ..)| *nota >= SEMELHANCA_MINIMA - FOLGA)
        .collect();
    // Estável: no empate, vale a ordem da página.
    candidatos.sort_by(|a, b| b.0.total_cmp(&a.0));
    let (nota, no, impressao) = candidatos.first()?;
    let mesma_lista = |i: &Impressao| {
        lista
            && i.caminho == impressao.caminho
            && i.atributos.get("class") == impressao.atributos.get("class")
    };
    let ambiguo = candidatos[1..]
        .iter()
        .take_while(|c| nota - c.0 < FOLGA)
        .any(|c| !mesma_lista(&c.2));
    if *nota < SEMELHANCA_MINIMA || ambiguo {
        return None;
    }
    let raiz = Selection::from(*raiz);
    let serve = |s: &String| {
        raiz.try_select(s).is_some_and(|achados| {
            let mut nos = achados.nodes().iter();
            if lista {
                nos.any(|n| n.id == no.id)
            } else {
                nos.next().is_some_and(|n| n.id == no.id)
            }
        })
    };
    let com_classes = format!("{}{}", impressao.tag, classes(no));
    let mut opcoes = Vec::new();
    if com_classes != impressao.tag {
        opcoes.push(com_classes);
    } else if let Some(pai) = no.parent().filter(|_| lista) {
        opcoes.push(format!(
            "{}{} > {}",
            nome(&pai),
            classes(&pai),
            impressao.tag
        ));
    }
    if !lista {
        opcoes.push(posicao(&raiz, no));
    }
    opcoes.into_iter().find(serve).map(|s| (s, *nota))
}

/// `.a.b`, sem as classes geradas por ferramenta quando há outras.
fn classes(no: &NodeRef) -> String {
    let todas = no.attr("class").unwrap_or_default().to_string();
    let gerada = |c: &str| {
        c.bytes().filter(u8::is_ascii_digit).count() > 5
            || ["css-", "sc-", "jss"].iter().any(|p| c.starts_with(p))
    };
    let (geradas, boas): (Vec<&str>, Vec<&str>) = todas.split_whitespace().partition(|c| gerada(c));
    let usar = if boas.is_empty() { geradas } else { boas };
    usar.iter().map(|c| format!(".{}", escapar(c))).collect()
}

/// Nome de classe como identificador CSS.
fn escapar(classe: &str) -> String {
    let mut s = String::new();
    for (i, c) in classe.chars().enumerate() {
        match c {
            // No começo, também depois de um hífen, um número só vale pelo código.
            '0'..='9' if i == 0 || (i == 1 && classe.starts_with('-')) => {
                s.push_str(&format!("\\{:x} ", c as u32))
            }
            c if c.is_ascii_alphanumeric() || c == '-' || c == '_' || !c.is_ascii() => s.push(c),
            c => s.extend(['\\', c]),
        }
    }
    s
}

/// Caminho por posição de dentro de `raiz` até o elemento.
fn posicao(raiz: &Selection, no: &NodeRef) -> String {
    let topo = raiz.nodes().first().map(|n| n.id);
    let mut partes: Vec<String> = std::iter::once(*no)
        .chain(ancestrais(no))
        .take_while(|n| Some(n.id) != topo)
        .map(|n| {
            let tag = nome(&n);
            let antes =
                std::iter::successors(n.prev_element_sibling(), NodeRef::prev_element_sibling)
                    .filter(|i| nome(i) == tag)
                    .count();
            format!("{tag}:nth-of-type({})", antes + 1)
        })
        .collect();
    partes.reverse();
    partes.join(" > ")
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::extrair::por_seletores;
    use serde_json::{json, Value};

    fn banco() -> Impressoes {
        Impressoes::preparar(Connection::open_in_memory().unwrap()).unwrap()
    }

    fn pagina() -> Url {
        Url::parse("https://loja.com/p/1?utm_source=x").unwrap()
    }

    fn esquema(v: Value) -> EsquemaSeletores {
        serde_json::from_value(v).unwrap()
    }

    /// Adapta e extrai, como o rastreador faz.
    fn ler(i: &Impressoes, html: &str, e: &EsquemaSeletores) -> (Value, Vec<Troca>) {
        let (novo, trocas) = i.adaptar("ana", &pagina(), html, e).unwrap();
        (por_seletores(html, &pagina(), &novo).unwrap(), trocas)
    }

    const ANTES: &str = r#"<body><div class="produto"><h1>Cafeteira</h1>
        <span class="preco">R$ 199,00</span><p>Faz café em cinco minutos</p></div></body>"#;
    const DEPOIS: &str = r#"<body><div class="produto"><h1>Cafeteira</h1>
        <b class="valor-novo">R$ 189,00</b><p>Faz café em cinco minutos</p></div></body>"#;

    #[test]
    fn preco_que_mudou_de_tag_e_reencontrado() {
        let i = banco();
        let e =
            esquema(json!({"campos": {"preco": {"seletor": ".preco"}, "nome": {"seletor": "h1"}}}));
        assert!(ler(&i, ANTES, &e).1.is_empty());
        // Duas vezes: a primeira troca não estraga a impressão guardada.
        for _ in 0..2 {
            let (v, trocas) = ler(&i, DEPOIS, &e);
            assert_eq!(v["preco"], "R$ 189,00");
            assert_eq!(trocas.len(), 1);
            assert_eq!(trocas[0].novo, "b.valor-novo");
            assert!(trocas[0].aviso().contains(".preco"));
        }
        assert!(ler(&i, ANTES, &e).1.is_empty());
    }

    #[test]
    fn lista_que_mudou_e_reencontrada_inteira() {
        let i = banco();
        let e = esquema(json!({"base": "div.item", "campos": {
            "nome": {"seletor": ".nome"}, "preco": {"seletor": ".preco"}}}));
        let montar = |abre: &str, fecha: &str, preco: &str| {
            let itens: String = [("Café", 10), ("Chá", 20), ("Mate", 30)]
                .iter()
                .map(|(n, p)| {
                    format!("{abre}<h2 class=\"nome\">{n}</h2><i class=\"{preco}\">{p}</i>{fecha}")
                })
                .collect();
            format!("<body><main id=\"lista\">{itens}</main><footer>fim</footer></body>")
        };
        let (v, _) = ler(&i, &montar("<div class=\"item\">", "</div>", "preco"), &e);
        assert_eq!(v.as_array().unwrap().len(), 3);
        let depois = montar(
            "<section class=\"item-novo css-1a2b\">",
            "</section>",
            "valor",
        );
        let (v, trocas) = ler(&i, &depois, &e);
        assert_eq!(trocas[0].novo, "section.item-novo");
        assert_eq!(v.as_array().unwrap().len(), 3, "{v} {trocas:?}");
        assert_eq!(v[2], json!({"nome": "Mate", "preco": "30"}));
    }

    #[test]
    fn sem_nada_parecido_o_campo_fica_vazio() {
        let i = banco();
        let e =
            esquema(json!({"campos": {"preco": {"seletor": ".preco"}, "nome": {"seletor": "h1"}}}));
        ler(&i, ANTES, &e);
        let (v, trocas) = ler(&i, "<body><h1>Cafeteira</h1><p>Esgotado</p></body>", &e);
        assert!(trocas.is_empty(), "{trocas:?}");
        assert!(v["preco"].is_null());
    }

    #[test]
    fn campo_que_so_falta_no_primeiro_item_nao_e_trocado() {
        let i = banco();
        let e = esquema(json!({"base": "li", "campos": {
            "nome": {"seletor": "b"}, "oferta": {"seletor": ".oferta"}}}));
        let item = |o: &str| format!("<li><b>Café</b><span class=\"cor\">azul</span>{o}</li>");
        let oferta = item("<span class=\"oferta\">-10%</span>");
        ler(&i, &format!("<body><ul>{oferta}{oferta}</ul></body>"), &e);
        let html = format!("<body><ul>{}{oferta}</ul></body>", item(""));
        let (v, trocas) = ler(&i, &html, &e);
        assert!(trocas.is_empty(), "{trocas:?}");
        assert!(v[0]["oferta"].is_null());
        assert_eq!(v[1]["oferta"], "-10%");
    }

    #[test]
    fn elemento_de_outro_campo_nao_serve() {
        let i = banco();
        let e = esquema(json!({"campos": {
            "de": {"seletor": ".preco-antigo"}, "por": {"seletor": ".preco"}}}));
        let html =
            |de: &str| format!("<body><div>{de}<span class=\"preco\">R$ 10</span></div></body>");
        ler(&i, &html("<span class=\"preco-antigo\">R$ 12</span>"), &e);
        let (v, trocas) = ler(&i, &html(""), &e);
        assert!(trocas.is_empty(), "{trocas:?}");
        assert!(v["de"].is_null());
    }

    #[test]
    fn cada_dono_e_cada_pagina_tem_as_suas() {
        let i = banco();
        let e = esquema(json!({"campos": {"preco": {"seletor": ".preco"}}}));
        ler(&i, ANTES, &e);
        let trocas = |dono: &str, url: &str| {
            i.adaptar(dono, &Url::parse(url).unwrap(), DEPOIS, &e)
                .unwrap()
                .1
                .len()
        };
        assert_eq!(trocas("ana", "https://loja.com/p/1#x"), 1);
        assert_eq!(trocas("beto", "https://loja.com/p/1"), 0);
        assert_eq!(trocas("ana", "https://loja.com/p/2"), 0);
    }

    #[test]
    fn impressao_velha_some() {
        let i = banco();
        let e = esquema(json!({"campos": {"preco": {"seletor": ".preco"}}}));
        ler(&i, ANTES, &e);
        i.banco()
            .execute("UPDATE impressoes SET visto_em = visto_em - 91 * 86400", [])
            .unwrap();
        assert!(ler(&i, DEPOIS, &e).1.is_empty());
    }

    #[test]
    fn xpath_e_seletor_invalido_passam_direto() {
        let i = banco();
        for s in ["//span[@class='preco']", "span[["] {
            let e = esquema(json!({"campos": {"preco": {"seletor": s}}}));
            assert_eq!(i.adaptar("ana", &pagina(), ANTES, &e).unwrap(), (e, vec![]));
        }
    }

    #[test]
    fn classe_vira_identificador() {
        assert_eq!(escapar("md:w-1/2"), "md\\:w-1\\/2");
        assert_eq!(escapar("2col"), "\\32 col");
        assert_eq!(escapar("-2col"), "-\\32 col");
    }
}
