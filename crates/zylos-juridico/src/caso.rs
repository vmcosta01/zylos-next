//! O caso como grafo (F64.5): quem declarou o quê, onde há contradição, quem sabia de quê e
//! desde quando. Banco SQLite local, um por caso.
//!
//! Regras (do `/caso` do CÓRTEX):
//! - toda declaração aponta uma **chave** já cadastrada no índice do caso ("valor_do_contrato",
//!   "data_da_entrega"): chave nova não nasce implícita na ingestão;
//! - o **valor** declarado tem de aparecer no próprio trecho citado (como sequência de palavras,
//!   depois de normalizar): valor que não está no trecho é recusado, não guardado;
//! - **contradição** é mecânica: mesma chave, sobre a mesma coisa (declarações sem referência
//!   valem para o caso inteiro), valores diferentes depois de normalizados ("R$ 1.000,00" =
//!   "1 mil reais"). Na dúvida ela é apontada: conferir um aviso é barato, perder uma contradição
//!   não. Só não conta a mesma pessoa repetindo o que disse, com o nome ou o papel dela na frente;
//! - a guarda valor↔trecho prova que o valor está no texto citado, não que ele é verdade nem que
//!   o trecho o afirma ("não recebi R$ 1.000" também contém o valor);
//! - nada se apaga: aresta desfeita ganha `invalida_em` e o motivo (histórico bitemporal), e uma
//!   contradição desfeita não renasce na próxima varredura;
//! - "quem sabia" separa o **confirmado** (aresta `sabia_de`, com trecho que nomeia a pessoa) do
//!   **apenas crido** (estava no evento a que a declaração se refere), que nunca é gravado:
//!   é calculado na hora da consulta.

pub mod ligacoes;
mod quadro;
pub mod resumo;

use std::collections::HashSet;
use std::path::Path;

use chrono::NaiveDate;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::normas::sem_acento;

/// Erro do banco do caso.
#[derive(Debug, thiserror::Error)]
pub enum ErroCaso {
    #[error("banco do caso: {0}")]
    Banco(#[from] rusqlite::Error),
    #[error("{0}")]
    Contrato(String),
}

const ESQUEMA: &str = "
CREATE TABLE IF NOT EXISTS chaves (chave TEXT PRIMARY KEY, descricao TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS pessoas (id TEXT PRIMARY KEY, nome TEXT NOT NULL, papel TEXT);
CREATE TABLE IF NOT EXISTS fontes (id TEXT PRIMARY KEY, descricao TEXT, data TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS eventos (id TEXT PRIMARY KEY, descricao TEXT NOT NULL, data TEXT);
CREATE TABLE IF NOT EXISTS declaracoes (
    id TEXT PRIMARY KEY,
    fonte_id TEXT NOT NULL REFERENCES fontes(id),
    pessoa_id TEXT NOT NULL REFERENCES pessoas(id),
    chave TEXT NOT NULL REFERENCES chaves(chave),
    valor TEXT NOT NULL,
    valor_normalizado TEXT NOT NULL,
    refere_se_a TEXT,
    trecho TEXT NOT NULL,
    pagina INTEGER
);
CREATE TABLE IF NOT EXISTS conclusoes (
    id TEXT PRIMARY KEY,
    texto TEXT NOT NULL,
    a_rever TEXT
);
CREATE TABLE IF NOT EXISTS conclusao_apoios (
    conclusao_id TEXT NOT NULL REFERENCES conclusoes(id),
    declaracao_id TEXT NOT NULL REFERENCES declaracoes(id),
    PRIMARY KEY (conclusao_id, declaracao_id)
);
CREATE TABLE IF NOT EXISTS arestas (
    id INTEGER PRIMARY KEY,
    tipo TEXT NOT NULL CHECK (tipo IN ('contradiz', 'sabia_de', 'participou_de')),
    origem TEXT NOT NULL,
    alvo TEXT NOT NULL,
    desde TEXT,
    trecho TEXT,
    fonte_id TEXT,
    criada_em TEXT NOT NULL DEFAULT (datetime('now')),
    invalida_em TEXT,
    motivo TEXT
);
-- Contradição desfeita não renasce: a unicidade vale também para as invalidadas.
CREATE UNIQUE INDEX IF NOT EXISTS uma_contradicao
    ON arestas (origem, alvo) WHERE tipo = 'contradiz';
CREATE UNIQUE INDEX IF NOT EXISTS uma_aresta_viva
    ON arestas (tipo, origem, alvo, COALESCE(desde, ''), COALESCE(trecho, ''))
    WHERE tipo <> 'contradiz' AND invalida_em IS NULL;
";

/// O lote a ingerir, como o agente monta a partir de um documento.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Lote {
    pub fonte: Fonte,
    #[serde(default)]
    pub pessoas: Vec<Pessoa>,
    #[serde(default)]
    pub declaracoes: Vec<Declaracao>,
    #[serde(default)]
    pub eventos: Vec<Evento>,
    #[serde(default)]
    pub participacoes: Vec<Participacao>,
    #[serde(default)]
    pub sabia_de: Vec<SabiaDe>,
    #[serde(default)]
    pub conclusoes: Vec<Conclusao>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Fonte {
    pub id: String,
    #[serde(default)]
    pub descricao: Option<String>,
    /// AAAA-MM-DD; `None` quando o documento não traz data (defeito 321).
    #[serde(default)]
    pub data: Option<String>,
}

impl Fonte {
    /// A data como o banco guarda: vazia quando o documento não traz.
    pub fn data(&self) -> &str {
        self.data.as_deref().unwrap_or_default().trim()
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Pessoa {
    pub id: String,
    pub nome: String,
    #[serde(default)]
    pub papel: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Declaracao {
    pub id: String,
    pub pessoa_id: String,
    pub chave: String,
    pub valor: String,
    /// Sobre o que a declaração fala (um evento, um contrato...). Só declarações sobre a mesma
    /// coisa podem se contradizer.
    #[serde(default)]
    pub refere_se_a: Option<String>,
    pub trecho: String,
    #[serde(default)]
    pub pagina: Option<u32>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Evento {
    pub id: String,
    pub descricao: String,
    #[serde(default)]
    pub data: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Participacao {
    pub pessoa_id: String,
    pub evento_id: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SabiaDe {
    pub pessoa_id: String,
    pub declaracao_id: String,
    /// AAAA-MM-DD.
    pub desde: String,
    /// O trecho que mostra que a pessoa sabia; tem de nomeá-la.
    pub trecho: String,
}

/// O que a ingestão fez.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Resultado {
    pub gravadas: Vec<String>,
    /// (id, motivo) do que foi recusado.
    pub recusadas: Vec<(String, String)>,
    pub contradicoes_novas: usize,
}

/// Uma contradição viva entre duas declarações.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Contradicao {
    pub aresta: i64,
    pub declaracao_a: String,
    pub declaracao_b: String,
}

/// Uma declaração como a consulta mostra.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Vista {
    pub id: String,
    /// O nome de quem declarou.
    pub pessoa: String,
    pub valor: String,
    pub refere_se_a: Option<String>,
}

/// Quem sabia de uma declaração.
#[derive(Debug, Clone, Default, Serialize)]
pub struct QuemSabia {
    /// (pessoa, desde), com trecho gravado.
    pub confirmados: Vec<(String, String)>,
    /// Pessoas que estavam no evento a que a declaração se refere, sem confirmação.
    pub apenas_crido: Vec<String>,
}

fn data_valida(s: &str) -> bool {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").is_ok()
}

/// As palavras normalizadas (sem acento, minúsculas, sem pontuação de borda).
fn tokens(s: &str) -> Vec<String> {
    sem_acento(s)
        .split_whitespace()
        .map(|t| {
            t.trim_matches(|c: char| !c.is_alphanumeric() && !matches!(c, '$' | '%' | '€' | '£'))
                .to_string()
        })
        .filter(|t| !t.is_empty())
        .collect()
}

const MOEDAS: &[(&str, &str)] = &[
    ("", ""),
    ("r$", ""),
    ("reais", ""),
    ("real", ""),
    ("€", "€"),
    ("euro", "€"),
    ("euros", "€"),
    ("£", "£"),
    ("libra", "£"),
    ("libras", "£"),
];
const MAGNITUDES: &[(&str, usize)] = &[
    ("milhoes", 6),
    ("bilhoes", 9),
    ("milhao", 6),
    ("bilhao", 9),
    ("mil", 3),
];

fn moeda(m: &str) -> Option<&'static str> {
    let m = m
        .strip_prefix("de")
        .filter(|r| MOEDAS.iter().any(|(k, _)| k == r))
        .unwrap_or(m);
    MOEDAS.iter().find(|(k, _)| *k == m).map(|(_, v)| *v)
}

/// A forma canônica de um valor para comparar: "R$ 1.000,00", "1000 reais" e "1 mil reais"
/// viram "1000"; "1,5 milhão" vira "1500000"; texto que não é valor fica só normalizado.
pub fn valor_normalizado(valor: &str) -> String {
    let junto: String = tokens(valor).concat();
    // Tira o ponto de milhar ("1.000" → "1000") sem tocar no decimal.
    let sem_milhar = crate::prova::normaliza(&junto);
    canonico(&sem_milhar).unwrap_or(sem_milhar)
}

fn canonico(s: &str) -> Option<String> {
    let (sinal, s) = match s.strip_prefix('-') {
        Some(r) => ("-", r),
        None => ("", s),
    };
    let (s, pct) = match s.strip_suffix('%') {
        Some(r) => (r, "%"),
        None => (s, ""),
    };
    let ini = s.find(|c: char| c.is_ascii_digit())?;
    let (prefixo, resto) = s.split_at(ini);
    let fim_num = resto
        .find(|c: char| !c.is_ascii_digit() && c != ',' && c != '.')
        .unwrap_or(resto.len());
    let (numero, sufixo) = resto.split_at(fim_num);
    // Um separador decimal só (vírgula ou ponto); mais de um é data ou outra coisa.
    let partes: Vec<&str> = numero.split([',', '.']).collect();
    let (inteiro, decimal) = match partes.as_slice() {
        [i] => (*i, ""),
        [i, d] => (*i, *d),
        _ => return None,
    };
    let (exp, sufixo) = MAGNITUDES
        .iter()
        .find_map(|(k, e)| sufixo.strip_prefix(k).map(|r| (*e, r)))
        .unwrap_or((0, sufixo));
    let marcador = moeda(if prefixo.is_empty() { sufixo } else { prefixo })?;
    if !prefixo.is_empty() && !sufixo.is_empty() && moeda(sufixo).is_none() {
        return None;
    }
    let digitos = format!("{inteiro}{decimal}");
    let ponto = inteiro.len() + exp;
    let (i, d) = if ponto >= digitos.len() {
        (
            format!("{digitos}{}", "0".repeat(ponto - digitos.len())),
            String::new(),
        )
    } else {
        (
            digitos[..ponto].to_string(),
            digitos[ponto..].trim_end_matches('0').to_string(),
        )
    };
    let i = i.trim_start_matches('0');
    let i = if i.is_empty() { "0" } else { i };
    Some(if d.is_empty() {
        format!("{sinal}{marcador}{i}{pct}")
    } else {
        format!("{sinal}{marcador}{i}.{d}{pct}")
    })
}

/// Uma conclusão do lote: o que se concluiu e em quais declarações se apoia.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Conclusao {
    pub id: String,
    pub texto: String,
    #[serde(default)]
    pub apoios: Vec<String>,
}

/// Uma conclusão vista: texto, apoios e o aviso de rever, se houver.
#[derive(Debug, Clone, Serialize)]
pub struct ConclusaoVista {
    pub id: String,
    pub texto: String,
    pub apoios: Vec<String>,
    pub a_rever: Option<String>,
}

/// O valor aparece no trecho? Compara com cada janela de palavras do trecho (até
/// max(8, palavras do valor)), já normalizadas: "R$ 1.000" casa com "a quantia de R$ 1.000,00".
pub fn valor_no_trecho(valor: &str, trecho: &str) -> bool {
    let alvo = valor_normalizado(valor);
    if alvo.chars().count() < 3 && !alvo.chars().any(|c| c.is_ascii_digit()) {
        // Valor curto demais para provar alguma coisa ("a", "x").
        return false;
    }
    let t = tokens(trecho);
    let teto = tokens(valor).len().max(8);
    (1..=teto).any(|w| {
        t.windows(w)
            .any(|janela| valor_normalizado(&janela.join(" ")) == alvo)
    })
}

/// O nome aparece no trecho como palavras inteiras?
fn nome_no_trecho(nome: &str, trecho: &str) -> bool {
    let n = tokens(nome);
    !n.is_empty() && tokens(trecho).windows(n.len()).any(|j| j == n.as_slice())
}

/// Os dois valores são o mesmo texto, e um só traz antes quem fala, ou um artigo ("A autora
/// entregou..." e "entregou...")? É o que sobra quando uma peça transcreve outra (defeito 327). Qualquer outra
/// palavra a mais ("não recebeu", "recebeu pela metade") pode mudar o sentido.
fn so_nomeia_quem_fala(a: &str, b: &str, nome: &str, papel: Option<&str>) -> bool {
    let (a, b) = (tokens(a), tokens(b));
    let (curto, longo) = if a.len() < b.len() { (a, b) } else { (b, a) };
    let Some(antes) = longo.strip_suffix(curto.as_slice()) else {
        return false;
    };
    let quem = match antes {
        [artigo, resto @ ..] if matches!(artigo.as_str(), "a" | "o" | "as" | "os") => resto,
        _ => antes,
    };
    !curto.is_empty()
        && [Some(nome), papel]
            .into_iter()
            .flatten()
            .any(|q| tokens(q).starts_with(quem))
}

/// Um caso aberto.
pub struct Caso {
    db: Connection,
}

impl Caso {
    /// Abre (ou cria) o banco do caso.
    pub fn abrir(caminho: &Path) -> Result<Self, ErroCaso> {
        Self::de_conexao(Connection::open(caminho)?)
    }

    /// Um caso só na memória (testes).
    pub fn em_memoria() -> Result<Self, ErroCaso> {
        Self::de_conexao(Connection::open_in_memory()?)
    }

    fn de_conexao(db: Connection) -> Result<Self, ErroCaso> {
        db.pragma_update(None, "foreign_keys", "ON")?;
        db.busy_timeout(std::time::Duration::from_secs(5))?;
        db.execute_batch(ESQUEMA)?;
        db.execute_batch(quadro::ESQUEMA)?;
        Ok(Self { db })
    }

    /// Cadastra uma chave no índice do caso.
    pub fn adicionar_chave(&self, chave: &str, descricao: &str) -> Result<(), ErroCaso> {
        let valida = !chave.is_empty()
            && chave
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        if !valida {
            return Err(ErroCaso::Contrato(format!(
                "chave '{chave}' inválida: use minúsculas, números e _"
            )));
        }
        self.db.execute(
            "INSERT INTO chaves (chave, descricao) VALUES (?1, ?2)
             ON CONFLICT(chave) DO UPDATE SET descricao = excluded.descricao",
            params![chave, descricao],
        )?;
        Ok(())
    }

    /// As chaves do índice do caso, com a descrição.
    pub fn chaves(&self) -> Result<Vec<(String, String)>, ErroCaso> {
        let mut st = self
            .db
            .prepare("SELECT chave, descricao FROM chaves ORDER BY rowid")?;
        let v = st
            .query_map([], |l| Ok((l.get(0)?, l.get(1)?)))?
            .collect::<Result<_, _>>()?;
        Ok(v)
    }

    fn chave_existe(&self, chave: &str) -> Result<bool, ErroCaso> {
        Ok(self
            .db
            .query_row("SELECT 1 FROM chaves WHERE chave = ?1", [chave], |_| Ok(()))
            .optional()?
            .is_some())
    }

    fn nome_da_pessoa(&self, id: &str) -> Result<Option<String>, ErroCaso> {
        Ok(self
            .db
            .query_row("SELECT nome FROM pessoas WHERE id = ?1", [id], |r| r.get(0))
            .optional()?)
    }

    /// Ingere um lote: valida o contrato, grava o que passa (cada item na sua transação) e
    /// procura contradições novas.
    pub fn ingerir(&mut self, lote: &Lote) -> Result<Resultado, ErroCaso> {
        let data = lote.fonte.data();
        if lote.fonte.id.is_empty() || !(data.is_empty() || data_valida(data)) {
            return Err(ErroCaso::Contrato(
                "fonte sem id ou com data fora do formato AAAA-MM-DD; documento sem data vai sem o \
                 campo data"
                    .into(),
            ));
        }
        for d in &lote.declaracoes {
            if !self.chave_existe(&d.chave)? {
                return Err(ErroCaso::Contrato(format!(
                    "chave '{}' não está no índice do caso: cadastre antes de ingerir",
                    d.chave
                )));
            }
        }
        let data_gravada: Option<String> = self
            .db
            .query_row(
                "SELECT data FROM fontes WHERE id = ?1",
                [&lote.fonte.id],
                |r| r.get(0),
            )
            .optional()?;
        if data_gravada.is_some_and(|d| !d.is_empty() && !data.is_empty() && d != data) {
            return Err(ErroCaso::Contrato(format!(
                "a fonte '{}' já existe com outra data",
                lote.fonte.id
            )));
        }
        let tx = self.db.transaction()?;
        tx.execute(
            "INSERT INTO fontes (id, descricao, data) VALUES (?1, ?2, ?3)
             ON CONFLICT(id) DO UPDATE SET
                data = CASE data WHEN '' THEN excluded.data ELSE data END,
                descricao = COALESCE(descricao, excluded.descricao)",
            params![lote.fonte.id, lote.fonte.descricao, data],
        )?;
        for p in &lote.pessoas {
            tx.execute(
                "INSERT INTO pessoas (id, nome, papel) VALUES (?1, ?2, ?3)
                 ON CONFLICT(id) DO NOTHING",
                params![p.id, p.nome, p.papel],
            )?;
        }
        for e in &lote.eventos {
            tx.execute(
                "INSERT INTO eventos (id, descricao, data) VALUES (?1, ?2, ?3)
                 ON CONFLICT(id) DO NOTHING",
                params![e.id, e.descricao, e.data],
            )?;
        }
        tx.commit()?;

        let mut r = Resultado::default();
        for d in &lote.declaracoes {
            if self.nome_da_pessoa(&d.pessoa_id)?.is_none() {
                r.recusadas.push((
                    d.id.clone(),
                    format!("pessoa '{}' desconhecida", d.pessoa_id),
                ));
                continue;
            }
            if !valor_no_trecho(&d.valor, &d.trecho) {
                r.recusadas
                    .push((d.id.clone(), "o valor não aparece no trecho citado".into()));
                continue;
            }
            let norm = valor_normalizado(&d.valor);
            let existente: Option<String> = self
                .db
                .query_row(
                    "SELECT valor_normalizado FROM declaracoes WHERE id = ?1",
                    [&d.id],
                    |row| row.get(0),
                )
                .optional()?;
            match existente {
                Some(v) if v == norm => continue,
                Some(_) => {
                    r.recusadas.push((
                        d.id.clone(),
                        "a declaração já existe com outro valor: não sobrescrevo".into(),
                    ));
                    continue;
                }
                None => {}
            }
            self.db.execute(
                "INSERT INTO declaracoes
                 (id, fonte_id, pessoa_id, chave, valor, valor_normalizado, refere_se_a, trecho, pagina)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    d.id, lote.fonte.id, d.pessoa_id, d.chave, d.valor, norm, d.refere_se_a,
                    d.trecho, d.pagina
                ],
            )?;
            r.gravadas.push(d.id.clone());
        }
        for p in &lote.participacoes {
            self.db.execute(
                "INSERT OR IGNORE INTO arestas (tipo, origem, alvo, fonte_id)
                 VALUES ('participou_de', ?1, ?2, ?3)",
                params![p.pessoa_id, p.evento_id, lote.fonte.id],
            )?;
        }
        for c in &lote.conclusoes {
            if c.apoios.is_empty() {
                r.recusadas
                    .push((c.id.clone(), "conclusão sem apoio".into()));
                continue;
            }
            let mut apoio_falta = None;
            for apoio in &c.apoios {
                let existe: Option<String> = self
                    .db
                    .query_row("SELECT id FROM declaracoes WHERE id = ?1", [apoio], |row| {
                        row.get(0)
                    })
                    .optional()?;
                if existe.is_none() {
                    apoio_falta = Some(apoio.clone());
                    break;
                }
            }
            if let Some(apoio) = apoio_falta {
                r.recusadas
                    .push((c.id.clone(), format!("apoio '{apoio}' não existe")));
                continue;
            }
            let mut apoios = c.apoios.clone();
            apoios.sort();
            apoios.dedup();
            // Reler o mesmo lote não conta como revisão: o aviso só sai se algo mudou.
            if self
                .conclusoes()?
                .iter()
                .any(|v| v.id == c.id && v.texto == c.texto && v.apoios == apoios)
            {
                r.gravadas.push(c.id.clone());
                continue;
            }
            self.db.execute(
                "INSERT INTO conclusoes (id, texto, a_rever) VALUES (?1, ?2, NULL)
                 ON CONFLICT(id) DO UPDATE SET texto = excluded.texto, a_rever = NULL",
                params![c.id, c.texto],
            )?;
            self.db.execute(
                "DELETE FROM conclusao_apoios WHERE conclusao_id = ?1",
                [&c.id],
            )?;
            for apoio in &apoios {
                self.db.execute(
                    "INSERT INTO conclusao_apoios (conclusao_id, declaracao_id)
                     VALUES (?1, ?2)",
                    params![c.id, apoio],
                )?;
            }
            r.gravadas.push(c.id.clone());
        }
        for s in &lote.sabia_de {
            let id = format!("sabia:{}:{}", s.pessoa_id, s.declaracao_id);
            let Some(nome) = self.nome_da_pessoa(&s.pessoa_id)? else {
                r.recusadas.push((id, "pessoa desconhecida".into()));
                continue;
            };
            if !data_valida(&s.desde) {
                r.recusadas
                    .push((id, "data 'desde' fora do formato AAAA-MM-DD".into()));
                continue;
            }
            if !nome_no_trecho(&nome, &s.trecho) {
                r.recusadas
                    .push((id, "o trecho não nomeia a pessoa".into()));
                continue;
            }
            let nova = self.db.execute(
                "INSERT OR IGNORE INTO arestas (tipo, origem, alvo, desde, trecho, fonte_id)
                 VALUES ('sabia_de', ?1, ?2, ?3, ?4, ?5)",
                params![
                    s.pessoa_id,
                    s.declaracao_id,
                    s.desde,
                    s.trecho,
                    lote.fonte.id
                ],
            )?;
            if nova == 1 {
                r.gravadas.push(id);
            }
        }
        r.contradicoes_novas = self.varrer_contradicoes()?;
        Ok(r)
    }

    /// Grava uma aresta `contradiz` para cada par (mesma chave, mesma referência, valores
    /// diferentes) que ainda não tem uma. Fica de fora o par em que a mesma pessoa só repete o
    /// que já disse (`so_nomeia_quem_fala`). Devolve quantas são novas.
    pub fn varrer_contradicoes(&self) -> Result<usize, ErroCaso> {
        let mut st = self.db.prepare(
            "SELECT a.id, b.id, a.valor, b.valor, a.pessoa_id = b.pessoa_id, p.nome, p.papel
             FROM declaracoes a JOIN declaracoes b
               ON a.chave = b.chave
              AND COALESCE(a.refere_se_a, '') = COALESCE(b.refere_se_a, '')
              AND a.valor_normalizado <> b.valor_normalizado
              AND a.id < b.id
             JOIN pessoas p ON p.id = a.pessoa_id
             WHERE NOT EXISTS (SELECT 1 FROM arestas e
                               WHERE e.tipo = 'contradiz' AND e.origem = a.id AND e.alvo = b.id)",
        )?;
        let pares = st
            .query_map([], |l| {
                let (a, b): (String, String) = (l.get(2)?, l.get(3)?);
                let (mesma, nome): (bool, String) = (l.get(4)?, l.get(5)?);
                let papel: Option<String> = l.get(6)?;
                let repete = mesma && so_nomeia_quem_fala(&a, &b, &nome, papel.as_deref());
                Ok((l.get::<_, String>(0)?, l.get::<_, String>(1)?, repete))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        let mut novas = 0;
        for (a, b, _) in pares.iter().filter(|(_, _, repete)| !repete) {
            novas += self.db.execute(
                "INSERT OR IGNORE INTO arestas (tipo, origem, alvo) VALUES ('contradiz', ?1, ?2)",
                [a, b],
            )?;
        }
        Ok(novas)
    }

    /// Corrige o valor de uma declaração e avisa as conclusões que se apoiavam nela.
    pub fn corrigir(
        &mut self,
        declaracao: &str,
        valor: &str,
        trecho: &str,
        motivo: &str,
    ) -> Result<Vec<ConclusaoVista>, ErroCaso> {
        if motivo.trim().is_empty() {
            return Err(ErroCaso::Contrato(
                "motivo da correção é obrigatório".into(),
            ));
        }
        if !valor_no_trecho(valor, trecho) {
            return Err(ErroCaso::Contrato(
                "o valor não aparece no trecho citado".into(),
            ));
        }
        let atual: Option<(String, String)> = self
            .db
            .query_row(
                "SELECT valor, valor_normalizado FROM declaracoes WHERE id = ?1",
                [declaracao],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let Some((valor_antigo, norm_antigo)) = atual else {
            return Err(ErroCaso::Contrato(format!(
                "declaração '{declaracao}' não existe"
            )));
        };
        let norm_novo = valor_normalizado(valor);
        let tx = self.db.transaction()?;
        tx.execute(
            "UPDATE declaracoes SET valor = ?2, valor_normalizado = ?3, trecho = ?4
             WHERE id = ?1",
            params![declaracao, valor, norm_novo, trecho],
        )?;
        if norm_antigo == norm_novo {
            tx.commit()?;
            return Ok(Vec::new());
        }
        let aviso = format!("{declaracao} mudou de \"{valor_antigo}\" para \"{valor}\": {motivo}");
        tx.execute(
            "UPDATE conclusoes SET a_rever = ?2
             WHERE id IN (SELECT conclusao_id FROM conclusao_apoios
                          WHERE declaracao_id = ?1)",
            params![declaracao, aviso],
        )?;
        // A contradição que a correção desfez volta se outra correção a refizer; a que a pessoa
        // desfez à mão continua desfeita.
        tx.execute(
            "UPDATE arestas SET
               invalida_em = CASE WHEN difere THEN NULL ELSE datetime('now') END,
               motivo = CASE WHEN difere THEN NULL ELSE 'corrigida: ' || ?2 END
             FROM (SELECT e.id AS aresta, a.valor_normalizado <> b.valor_normalizado AS difere
                   FROM arestas e JOIN declaracoes a ON a.id = e.origem
                                  JOIN declaracoes b ON b.id = e.alvo
                   WHERE e.tipo = 'contradiz' AND ?1 IN (e.origem, e.alvo)) AS par
             WHERE id = par.aresta
               AND (invalida_em IS NULL OR motivo LIKE 'corrigida: %')",
            params![declaracao, motivo],
        )?;
        tx.commit()?;
        self.varrer_contradicoes()?;
        let mut ligadas = self.conclusoes()?;
        ligadas.retain(|c| c.apoios.iter().any(|a| a == declaracao));
        Ok(ligadas)
    }

    /// A conclusão foi revista e continua valendo. `false` quando não havia o que rever.
    pub fn revisar(&self, conclusao: &str) -> Result<bool, ErroCaso> {
        Ok(self.db.execute(
            "UPDATE conclusoes SET a_rever = NULL WHERE id = ?1 AND a_rever IS NOT NULL",
            [conclusao],
        )? == 1)
    }

    /// As conclusões gravadas, com apoios e aviso de rever.
    pub fn conclusoes(&self) -> Result<Vec<ConclusaoVista>, ErroCaso> {
        let mut st = self
            .db
            .prepare("SELECT c.id, c.texto, c.a_rever FROM conclusoes c ORDER BY c.id")?;
        let mut apoios = self.db.prepare(
            "SELECT declaracao_id FROM conclusao_apoios
             WHERE conclusao_id = ?1 ORDER BY declaracao_id",
        )?;
        let mut v = st
            .query_map([], |r| {
                Ok(ConclusaoVista {
                    id: r.get(0)?,
                    texto: r.get(1)?,
                    a_rever: r.get(2)?,
                    apoios: Vec::new(),
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        for c in &mut v {
            c.apoios = apoios
                .query_map([&c.id], |r| r.get(0))?
                .collect::<Result<_, _>>()?;
        }
        Ok(v)
    }

    /// As contradições vivas de uma chave (ou de todas).
    pub fn contradicoes(&self, chave: Option<&str>) -> Result<Vec<Contradicao>, ErroCaso> {
        let mut st = self.db.prepare(
            "SELECT e.id, e.origem, e.alvo FROM arestas e JOIN declaracoes d ON d.id = e.origem
             WHERE e.tipo = 'contradiz' AND e.invalida_em IS NULL
               AND (?1 IS NULL OR d.chave = ?1)
             ORDER BY e.id",
        )?;
        let v = st
            .query_map([chave], |r| {
                Ok(Contradicao {
                    aresta: r.get(0)?,
                    declaracao_a: r.get(1)?,
                    declaracao_b: r.get(2)?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(v)
    }

    /// As declarações de uma chave: (id, pessoa, valor, referência).
    pub fn declaracoes(&self, chave: &str) -> Result<Vec<Vista>, ErroCaso> {
        let mut st = self.db.prepare(
            "SELECT d.id, p.nome, d.valor, d.refere_se_a FROM declaracoes d
             JOIN pessoas p ON p.id = d.pessoa_id WHERE d.chave = ?1 ORDER BY d.id",
        )?;
        let v = st
            .query_map([chave], |r| {
                Ok(Vista {
                    id: r.get(0)?,
                    pessoa: r.get(1)?,
                    valor: r.get(2)?,
                    refere_se_a: r.get(3)?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(v)
    }

    /// Textos do caso que apoiam números da peça (F66.8): valor e trecho de cada declaração.
    pub fn apoios(&self) -> Result<Vec<String>, ErroCaso> {
        let mut st = self
            .db
            .prepare("SELECT valor, trecho FROM declaracoes ORDER BY id")?;
        let linhas = st
            .query_map([], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        let mut saida = Vec::new();
        for (valor, trecho) in linhas {
            let mut linha = valor;
            if let Some(t) = trecho {
                if !t.is_empty() {
                    linha.push(' ');
                    linha.push_str(&t);
                }
            }
            saida.push(linha);
        }
        Ok(saida)
    }

    /// Quem sabia de uma declaração: os confirmados e os que só estavam no evento.
    pub fn quem_sabia(&self, declaracao: &str) -> Result<QuemSabia, ErroCaso> {
        let mut st = self.db.prepare(
            "SELECT origem, MIN(desde) FROM arestas
             WHERE tipo = 'sabia_de' AND alvo = ?1 AND invalida_em IS NULL
             GROUP BY origem ORDER BY 2, origem",
        )?;
        let confirmados: Vec<(String, String)> = st
            .query_map([declaracao], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<Result<_, _>>()?;
        let ja: HashSet<&str> = confirmados.iter().map(|(p, _)| p.as_str()).collect();
        let mut st = self.db.prepare(
            "SELECT DISTINCT e.origem FROM arestas e JOIN declaracoes d ON d.refere_se_a = e.alvo
             WHERE d.id = ?1 AND e.tipo = 'participou_de' AND e.invalida_em IS NULL
             ORDER BY e.origem",
        )?;
        let apenas_crido = st
            .query_map([declaracao], |r| r.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .filter(|p| !ja.contains(p.as_str()))
            .collect();
        Ok(QuemSabia {
            confirmados,
            apenas_crido,
        })
    }

    /// Desfaz uma aresta sem apagá-la. `false` quando ela não existe ou já estava desfeita.
    pub fn invalidar(&self, aresta: i64, motivo: &str) -> Result<bool, ErroCaso> {
        if motivo.trim().is_empty() {
            return Err(ErroCaso::Contrato("diga o motivo".into()));
        }
        Ok(self.db.execute(
            "UPDATE arestas SET invalida_em = datetime('now'), motivo = ?2
             WHERE id = ?1 AND invalida_em IS NULL",
            params![aresta, motivo],
        )? == 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lote(json: &str) -> Lote {
        serde_json::from_str(json).unwrap_or_default()
    }

    fn caso() -> Result<Caso, ErroCaso> {
        let c = Caso::em_memoria()?;
        c.adicionar_chave("valor_do_contrato", "valor combinado")?;
        Ok(c)
    }

    const LOTE: &str = r#"{
        "fonte": {"id": "f1", "data": "2026-03-01"},
        "pessoas": [{"id": "ana", "nome": "Ana Teste"}, {"id": "bia", "nome": "Bia Exemplo"}],
        "eventos": [{"id": "reuniao", "descricao": "reunião de assinatura"}],
        "participacoes": [{"pessoa_id": "bia", "evento_id": "reuniao"}],
        "declaracoes": [
            {"id": "d1", "pessoa_id": "ana", "chave": "valor_do_contrato", "valor": "R$ 1.000,00",
             "refere_se_a": "reuniao", "trecho": "combinamos a quantia de R$ 1.000,00 na reunião"},
            {"id": "d2", "pessoa_id": "bia", "chave": "valor_do_contrato", "valor": "2 mil reais",
             "refere_se_a": "reuniao", "trecho": "o valor foi de 2 mil reais, sem dúvida"},
            {"id": "d3", "pessoa_id": "bia", "chave": "valor_do_contrato", "valor": "R$ 5.000",
             "refere_se_a": "reuniao", "trecho": "não lembro o valor"}
        ],
        "sabia_de": [
            {"pessoa_id": "ana", "declaracao_id": "d2", "desde": "2026-02-10",
             "trecho": "Ana Teste recebeu a proposta de 2 mil"},
            {"pessoa_id": "bia", "declaracao_id": "d1", "desde": "2026-02-11",
             "trecho": "a outra parte recebeu"}
        ]
    }"#;

    #[test]
    fn valores_equivalentes() {
        assert_eq!(valor_normalizado("R$ 1.000,00"), "1000");
        assert_eq!(valor_normalizado("1 mil reais"), "1000");
        assert_eq!(valor_normalizado("1000"), "1000");
        assert_eq!(valor_normalizado("1,5 milhão"), "1500000");
        assert_eq!(valor_normalizado("€ 20"), "€20");
        assert_ne!(valor_normalizado("R$ 10,50"), valor_normalizado("R$ 1.050"));
        assert_eq!(valor_normalizado("12/03/2026"), "12/03/2026");
    }

    #[test]
    fn valor_tem_de_estar_no_trecho() {
        assert!(valor_no_trecho("R$ 1.000", "pagou R$ 1.000,00 em março"));
        assert!(valor_no_trecho("mil reais", "pagou mil reais"));
        assert!(!valor_no_trecho("R$ 5.000", "não lembro o valor"));
        assert!(!valor_no_trecho("x", "x"));
    }

    /// Defeito 321: a data obrigatória fazia o modelo inventar uma.
    #[test]
    fn fonte_sem_data_entra_e_a_data_pode_vir_depois() -> Result<(), ErroCaso> {
        let mut c = caso()?;
        let com = |data: &str| lote(&format!(r#"{{"fonte": {{"id": "f1"{data}}}}}"#));
        let gravada = |c: &Caso| -> Result<String, ErroCaso> {
            Ok(c.db.query_row("SELECT data FROM fontes", [], |l| l.get(0))?)
        };
        for sem in ["", r#", "data": null"#, r#", "data": """#] {
            c.ingerir(&com(sem))?;
            assert_eq!(gravada(&c)?, "");
        }
        assert!(c.ingerir(&com(r#", "data": "sem data""#)).is_err());
        c.ingerir(&com(r#", "data": "2026-03-01""#))?;
        c.ingerir(&com(r#", "descricao": "Contestação""#))?;
        c.ingerir(&com(r#", "descricao": "Outra""#))?;
        assert_eq!(gravada(&c)?, "2026-03-01");
        let sql = "SELECT descricao FROM fontes";
        let descricao: String = c.db.query_row(sql, [], |l| l.get(0))?;
        assert_eq!(descricao, "Contestação");
        assert!(c.ingerir(&com(r#", "data": "2026-03-02""#)).is_err());
        Ok(())
    }

    #[test]
    fn ingere_recusa_e_acha_a_contradicao() -> Result<(), ErroCaso> {
        let mut c = caso()?;
        let r = c.ingerir(&lote(LOTE))?;
        assert_eq!(r.gravadas, ["d1", "d2", "sabia:ana:d2"]);
        let motivos: Vec<&str> = r.recusadas.iter().map(|(id, _)| id.as_str()).collect();
        assert_eq!(motivos, ["d3", "sabia:bia:d1"]);
        assert_eq!(r.contradicoes_novas, 1);
        let ct = c.contradicoes(Some("valor_do_contrato"))?;
        assert_eq!(
            (ct[0].declaracao_a.as_str(), ct[0].declaracao_b.as_str()),
            ("d1", "d2")
        );
        // Reingerir o mesmo lote não duplica nada.
        let r2 = c.ingerir(&lote(LOTE))?;
        assert!(r2.gravadas.is_empty(), "{:?}", r2.gravadas);
        assert_eq!(r2.contradicoes_novas, 0);
        Ok(())
    }

    #[test]
    fn chave_fora_do_indice_e_valor_mudado_sao_recusados() -> Result<(), ErroCaso> {
        let mut c = Caso::em_memoria()?;
        assert!(matches!(c.ingerir(&lote(LOTE)), Err(ErroCaso::Contrato(_))));
        let mut c = caso()?;
        c.ingerir(&lote(LOTE))?;
        let mudado = LOTE.replace(r#""valor": "R$ 1.000,00""#, r#""valor": "a quantia""#);
        let r = c.ingerir(&lote(&mudado))?;
        assert!(r
            .recusadas
            .iter()
            .any(|(id, m)| id == "d1" && m.contains("outro valor")));
        Ok(())
    }

    #[test]
    fn valores_sobre_coisas_diferentes_nao_se_contradizem() -> Result<(), ErroCaso> {
        let mut c = caso()?;
        let outro = LOTE.replace(
            r#""refere_se_a": "reuniao", "trecho": "o valor foi"#,
            r#""refere_se_a": "aditivo", "trecho": "o valor foi"#,
        );
        assert_ne!(outro, LOTE);
        let r = c.ingerir(&lote(&outro))?;
        assert_eq!(r.contradicoes_novas, 0);
        Ok(())
    }

    /// Defeito 327: a petição que transcreve a inicial virava contradição.
    #[test]
    fn repetir_o_que_disse_nao_e_contradicao() -> Result<(), ErroCaso> {
        let novas = |quem: &str, a: &str, b: &str| -> Result<usize, ErroCaso> {
            let mut c = caso()?;
            let json = serde_json::json!({
                "fonte": {"id": "f1"},
                "pessoas": [{"id": "ana", "nome": "Transportes Ana Ltda", "papel": "autora"},
                            {"id": "bia", "nome": "Bia Exemplo", "papel": "ré"}],
                "declaracoes": [
                    {"id": "d1", "pessoa_id": "ana", "chave": "valor_do_contrato",
                     "valor": a, "trecho": a},
                    {"id": "d2", "pessoa_id": quem, "chave": "valor_do_contrato",
                     "valor": b, "trecho": b}
                ]
            });
            let r = c.ingerir(&lote(&json.to_string()))?;
            assert_eq!(r.gravadas.len(), 2);
            assert_eq!(c.varrer_contradicoes()?, 0);
            Ok(r.contradicoes_novas)
        };
        let dito = "entregou as mercadorias em doze de novembro";
        for igual in [
            "A autora",
            "Autora",
            "A Transportes Ana",
            "Transportes Ana Ltda",
        ] {
            let longo = format!("{igual} {dito}");
            assert_eq!(novas("ana", dito, &longo)?, 0, "{longo}");
            assert_eq!(novas("ana", &longo, dito)?, 0, "{longo}");
        }
        for outro in ["não", "A ré", "A autora não", "A autora quase"] {
            let longo = format!("{outro} {dito}");
            assert_eq!(novas("ana", dito, &longo)?, 1, "{longo}");
        }
        assert_eq!(novas("ana", dito, &format!("{dito} pela metade"))?, 1);
        // Outra pessoa dizendo o mesmo da autora continua apontado, para alguém conferir.
        assert_eq!(novas("bia", dito, &format!("A autora {dito}"))?, 1);
        Ok(())
    }

    #[test]
    fn contradicao_desfeita_nao_renasce() -> Result<(), ErroCaso> {
        let mut c = caso()?;
        c.ingerir(&lote(LOTE))?;
        let id = c.contradicoes(None)?[0].aresta;
        assert!(c.invalidar(id, "valores em moedas de datas diferentes")?);
        assert!(!c.invalidar(id, "de novo")?);
        assert_eq!(c.varrer_contradicoes()?, 0);
        assert!(c.contradicoes(None)?.is_empty());
        Ok(())
    }

    #[test]
    fn quem_sabia_separa_confirmado_de_apenas_crido() -> Result<(), ErroCaso> {
        let mut c = caso()?;
        c.ingerir(&lote(LOTE))?;
        let q = c.quem_sabia("d2")?;
        assert_eq!(
            q.confirmados,
            [("ana".to_string(), "2026-02-10".to_string())]
        );
        // Bia estava na reunião a que d2 se refere, mas ninguém confirmou que ela sabia.
        assert_eq!(q.apenas_crido, ["bia"]);
        assert_eq!(c.declaracoes("valor_do_contrato")?.len(), 2);
        // Outro trecho confirmando a mesma pessoa não a lista duas vezes; vale a data mais antiga.
        let mais = LOTE.replace("2026-02-10", "2026-01-05").replace(
            "Ana Teste recebeu a proposta de 2 mil",
            "Ana Teste já sabia da proposta",
        );
        c.ingerir(&lote(&mais))?;
        assert_eq!(
            c.quem_sabia("d2")?.confirmados,
            [("ana".to_string(), "2026-01-05".to_string())]
        );
        Ok(())
    }

    /// 96.9: a conclusão ligada ao fato corrigido fica a rever; a outra não.
    #[test]
    fn fato_corrigido_marca_so_a_conclusao_ligada() -> Result<(), ErroCaso> {
        let mut c = caso()?;
        c.ingerir(&lote(LOTE))?;
        let conclusoes = r#"{"fonte": {"id": "f1", "data": "2026-03-01"}, "conclusoes": [
            {"id": "c1", "texto": "cabe cobrar mil", "apoios": ["d1"]},
            {"id": "c2", "texto": "houve proposta maior", "apoios": ["d2"]},
            {"id": "c3", "texto": "solta"},
            {"id": "c4", "texto": "x", "apoios": ["nao-existe"]}]}"#;
        let r = c.ingerir(&lote(conclusoes))?;
        assert_eq!(r.gravadas, ["c1", "c2"]);
        assert_eq!(r.recusadas.len(), 2);

        // Mesmo valor escrito de outro jeito não muda o fato.
        assert!(c
            .corrigir("d1", "1 mil reais", "foi 1 mil reais", "grafia")?
            .is_empty());
        assert!(c.corrigir("d1", "R$ 9", "foi mil", "engano").is_err());
        assert!(c.corrigir("d1", "R$ 9", "foi R$ 9", " ").is_err());

        let ligadas = c.corrigir("d1", "2 mil reais", "eram 2 mil reais", "leitura errada")?;
        assert_eq!(ligadas.len(), 1);
        assert_eq!(ligadas[0].id, "c1");
        assert!(ligadas[0]
            .a_rever
            .as_deref()
            .is_some_and(|m| m.contains("leitura errada")));
        assert!(c.conclusoes()?[1].a_rever.is_none());
        // d1 e d2 passaram a concordar; se d1 voltar a diferir, a contradição volta.
        assert!(c.contradicoes(None)?.is_empty());
        c.corrigir("d1", "R$ 3.000", "eram R$ 3.000", "conferido")?;
        assert_eq!(c.contradicoes(None)?.len(), 1);

        // Reler o mesmo lote não tira o aviso; rever tira, e mudar o texto também.
        c.ingerir(&lote(conclusoes))?;
        assert!(c.conclusoes()?[0].a_rever.is_some());
        assert!(c.revisar("c1")?);
        assert!(!c.revisar("c1")?);
        c.corrigir("d1", "R$ 4.000", "eram R$ 4.000", "outra vez")?;
        c.ingerir(&lote(&conclusoes.replace("cobrar mil", "cobrar 4 mil")))?;
        assert!(c.conclusoes()?[0].a_rever.is_none());
        Ok(())
    }

    #[test]
    fn mesma_fonte_com_outra_data_e_recusada() -> Result<(), ErroCaso> {
        let mut c = caso()?;
        c.ingerir(&lote(LOTE))?;
        let outra = LOTE.replace("2026-03-01", "2026-04-01");
        assert!(matches!(
            c.ingerir(&lote(&outra)),
            Err(ErroCaso::Contrato(_))
        ));
        Ok(())
    }
}
