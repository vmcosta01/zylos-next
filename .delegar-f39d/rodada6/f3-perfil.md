Você é um engenheiro Rust sênior do zylos-next (workspace Rust 2021, rust-version 1.82). Um revisor independente e o compilador acharam problemas no código abaixo. Corrija SÓ os problemas listados, sem reescrever o resto. Regras: só Rust; identificadores e comentários em português sem acento nos identificadores; sem unsafe; sem unwrap/expect fora de testes; nada de crate nova; testes determinísticos e sem rede; sem dados pessoais; clippy limpo; não use APIs instáveis (nada de `str::as_str`).

FORMATO DA RESPOSTA (obrigatório, o transporte perde linhas curtas, por isso cada edição vai numa linha só):
Responda SÓ com linhas JSON (JSONL), uma por edição, sem cerca de código, sem texto antes ou depois:
{"arquivo":"caminho/do/arquivo.rs","antes":"trecho EXATO do arquivo atual","depois":"trecho novo"}
- "antes": linhas inteiras copiadas exatamente (espaços inclusive), o menor trecho que seja ÚNICO no arquivo; quebras de linha como \n dentro da string JSON.
- "depois": o trecho novo completo, sem omitir linhas.
- Para criar um arquivo novo: {"arquivo":"caminho","novo":"conteúdo completo"}.
- Para acrescentar no fim de um arquivo: {"arquivo":"caminho","fim":"texto"}.
- Na última linha, opcional: {"notas":"até 3 frases"}.

=== ESPECIFICAÇÃO ORIGINAL ===
TAREFA:
Item F39.16 (inspirado no memobase): perfil do usuário com fatos estáveis ("prefere Python", "fuso de Brasília"), sem depender de a busca achar a frase exata, e cada fato aponta para a execução e o passo que o geraram.

A crate `crates/zylos-fatos` já existe (rusqlite, serde, serde_json, chrono, thiserror; dev: tempfile) e o `lib.rs` declara `pub mod perfil;`. Escreva `crates/zylos-fatos/src/perfil.rs`:
- Tabela `perfil_fato(id INTEGER PK, tenant TEXT, topico TEXT, subtopico TEXT, valor TEXT, origem_execucao TEXT NOT NULL, origem_passo INTEGER NOT NULL, criado_em TEXT, atualizado_em TEXT, ativo INTEGER)` com UNIQUE parcial (tenant, topico, subtopico) WHERE ativo=1. Tópicos são livres mas normalizados (minúsculas, sem acento, espaços viram _), ex.: `preferencias/linguagem`, `local/fuso`.
- `pub struct Perfil { conn }` com `abrir(&Path)`, `em_memoria()`.
- `pub struct Origem { pub execucao: String, pub passo: u32 }`; a origem é obrigatória e validada: `execucao` não vazia, só [A-Za-z0-9_-], até 64 chars. Para validar contra o rastro real, receba `&dyn Fn(&Origem) -> bool` (o chamador liga no rastro das chamadas 14.5/14.6); origem que o rastro não conhece é recusada.
- Operações do curador, exatamente três, num JSON verificado: `{"operacoes":[{"op":"adicionar","topico":"..","subtopico":"..","valor":".."},{"op":"atualizar","topico":"..","subtopico":"..","valor":".."},{"op":"descartar","topico":"..","subtopico":".."}]}` com `#[serde(deny_unknown_fields, tag="op", rename_all="lowercase")]`. `pub fn aplicar(&mut self, tenant, json: &str, origem: &Origem, rastro_conhece: &dyn Fn(&Origem)->bool, agora: DateTime<Utc>) -> Result<Relatorio>`: tudo numa transação; JSON inválido, op desconhecida, valor vazio ou com mais de 200 chars, ou que pareça segredo (contém "senha", "password", "token", "api key", "secret", ou palavra ≥24 chars com letras e dígitos) => recusa a operação (conta em `Relatorio.recusadas` com motivo) sem abortar as outras. `adicionar` em tópico já ativo com mesmo valor é no-op; com valor diferente vira atualizar. `atualizar` desativa a linha antiga (histórico fica) e cria a nova com a nova origem. `descartar` desativa.
- `fatos(&self, tenant) -> Result<Vec<FatoPerfil>>` (ativos, com origem) e `historico(&self, tenant, topico, subtopico)`.
- `pub fn para_prompt(fatos: &[FatoPerfil], limite_chars: usize) -> String`: bloco markdown "## Perfil" com linhas `- topico/subtopico: valor`, cortado no limite.
- `pub fn responder(fatos: &[FatoPerfil], pergunta: &str) -> Option<&FatoPerfil>`: casa por tópico/subtópico e sinônimos simples (linguagem/language, fuso/timezone, idioma/lingua, editor) — base da avaliação abaixo.
- Testes: as três operações; origem inválida ou desconhecida do rastro é recusada; segredo recusado; tenants isolados; histórico guarda o valor antigo. NÃO escreva o teste de avaliação com 20 conversas (outro colega faz em tests/). Escreva só os testes de unidade listados, curtos.
TAREFA:
Item F39.16 (perfil do usuário com proveniência). Outro colega escreve `crates/zylos-fatos/src/perfil.rs` com esta API pública (use exatamente isto):
- `zylos_fatos::perfil::Perfil::em_memoria() -> Result<Perfil, ErroPerfil>`
- `Perfil::aplicar(&mut self, tenant: &str, json: &str, origem: &Origem, rastro_conhece: &dyn Fn(&Origem) -> bool, agora: chrono::DateTime<chrono::Utc>) -> Result<Relatorio, ErroPerfil>`; JSON: `{"operacoes":[{"op":"adicionar","topico":"..","subtopico":"..","valor":".."},{"op":"atualizar",...},{"op":"descartar","topico":"..","subtopico":".."}]}`
- `pub struct Origem { pub execucao: String, pub passo: u32 }`
- `Perfil::fatos(&self, tenant: &str) -> Result<Vec<FatoPerfil>, ErroPerfil>` (ativos); `FatoPerfil { pub topico: String, pub subtopico: String, pub valor: String, .. }`
- `pub fn responder<'a>(fatos: &'a [FatoPerfil], pergunta: &str) -> Option<&'a FatoPerfil>`: casa a pergunta por tópico/subtópico e sinônimos simples (linguagem/language, fuso/timezone, idioma/lingua, editor).
Escreva SÓ `crates/zylos-fatos/tests/avaliacao_perfil.rs`: teste `perfil_supera_busca_crua` com 20 conversas sintéticas fixas. Cada conversa: 4-6 falas do usuário; um fato estável dito de forma indireta numa fala ("passo o dia escrevendo em Rust", "aqui são três horas a menos que Lisboa") e MUDADO numa fala posterior; uma pergunta posterior que NÃO repete as palavras das falas ("qual linguagem eu uso agora?"), e a resposta esperada (o valor mais novo). Use tópicos como preferencias/linguagem, local/fuso, preferencias/idioma, ferramentas/editor, preferencias/formato_resposta. Braço (a): para cada fala que contém o fato, o teste aplica à mão a operação do curador (adicionar na primeira, atualizar na mudança) com origem {execucao:"conv-NN", passo:i} e rastro que conhece tudo; depois `responder(&fatos, pergunta)` e compara o valor. Braço (b) busca crua: pega a fala com mais palavras em comum com a pergunta (minúsculas, sem pontuação) e conta acerto se o valor esperado aparece nela. Exija acerto(a) >= 18 e acerto(a) > acerto(b); imprima os dois números com println!. Frases genéricas, sem nomes de pessoas.

=== PROBLEMAS A CORRIGIR ===
1. perfil.rs `aplicar`: origem inválida ou que o rastro não conhece não aborta com Err: devolve Ok(Relatorio) com TODAS as operações em `recusadas` (motivo "origem desconhecida"/"origem inválida"), sem gravar nada. Ajuste os testes de unidade que esperavam Err.
2. perfil.rs `responder`: tem de achar o fato por tópico/subtópico com sinônimos que cubram todos os subtópicos usados (linguagem: linguagem, language, programo, codigo; fuso: fuso, timezone, horario, hora; idioma: idioma, lingua, language, ler, leio; editor: editor, edicao, ide, ferramenta; formato_resposta: formato, saida, resposta, receber). Compare pergunta normalizada (minúsculas, sem acento) por palavra inteira; o tópico (preferencias, ferramentas, local) não precisa aparecer na pergunta.
3. Testes de unidade que faltam: `para_prompt` respeita o limite de chars; `responder` acha por sinônimo.
4. tests/avaliacao_perfil.rs: a conversa 0 tem a própria pergunta dentro das falas e o valor novo ("Go") não aparece em fala nenhuma; revise as 20 conversas: cada uma com 4-6 falas, a fala do fato e a fala da mudança têm de conter o valor (ex.: "agora só programo em Go"), a pergunta NÃO pode estar nas falas nem repetir as palavras da fala da mudança, e são exatamente 20 conversas (afirme `convs.len() == 20`). Resultado atual: acertos_a=14, acertos_b=1; o alvo é acertos_a >= 18 e > acertos_b.

=== crates/zylos-fatos/src/perfil.rs (atual) ===
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection};
use serde::Deserialize;
use std::path::Path;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum Erro {
    #[error("banco: {0}")]
    Banco(#[from] rusqlite::Error),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("{0}")]
    Regra(String),
}

pub type Resultado<T> = std::result::Result<T, Erro>;

#[derive(Debug, Clone)]
pub struct Origem {
    pub execucao: String,
    pub passo: u32,
}

impl Origem {
    pub fn validar(&self) -> Resultado<()> {
        if self.execucao.is_empty() || self.execucao.len() > 64 {
            return Err(Erro::Regra("execucao vazia ou maior que 64".into()));
        }
        if !self.execucao.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
            return Err(Erro::Regra("execucao com caractere invalido".into()));
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct FatoPerfil {
    pub id: i64,
    pub topico: String,
    pub subtopico: String,
    pub valor: String,
    pub origem: Origem,
    pub criado_em: String,
    pub atualizado_em: String,
}

#[derive(Debug, Default)]
pub struct Relatorio {
    pub aplicadas: u32,
    pub recusadas: Vec<String>,
}

#[derive(Deserialize)]
struct Lote {
    operacoes: Vec<Operacao>,
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase", deny_unknown_fields)]
enum Operacao {
    Adicionar { topico: String, subtopico: String, valor: String },
    Atualizar { topico: String, subtopico: String, valor: String },
    Descartar { topico: String, subtopico: String },
}

pub struct Perfil {
    conn: Connection,
}

fn normalizar(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ã' | 'â' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            ' ' => '_',
            _ => c,
        })
        .collect()
}

fn parece_segredo(valor: &str) -> bool {
    let v = valor.to_lowercase();
    let palavras = ["senha", "password", "token", "api key", "secret"];
    if palavras.iter().any(|p| v.contains(p)) {
        return true;
    }
    for parte in v.split_whitespace() {
        if parte.len() >= 24 && parte.chars().any(char::is_alphabetic) && parte.chars().any(char::is_numeric) {
            return true;
        }
    }
    false
}

fn validar_valor(valor: &str) -> Resultado<()> {
    if valor.is_empty() || valor.len() > 200 {
        return Err(Erro::Regra("valor vazio ou maior que 200 chars".into()));
    }
    if parece_segredo(valor) {
        return Err(Erro::Regra("valor parece segredo".into()));
    }
    Ok(())
}

impl Perfil {
    pub fn abrir(caminho: &Path) -> Resultado<Self> {
        let conn = Connection::open(caminho)?;
        Self::init(&conn)?;
        Ok(Self { conn })
    }

    pub fn em_memoria() -> Resultado<Self> {
        let conn = Connection::open_in_memory()?;
        Self::init(&conn)?;
        Ok(Self { conn })
    }

    fn init(conn: &Connection) -> Resultado<()> {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS perfil_fato(
                id INTEGER PRIMARY KEY,
                tenant TEXT NOT NULL,
                topico TEXT NOT NULL,
                subtopico TEXT NOT NULL,
                valor TEXT NOT NULL,
                origem_execucao TEXT NOT NULL,
                origem_passo INTEGER NOT NULL,
                criado_em TEXT NOT NULL,
                atualizado_em TEXT NOT NULL,
                ativo INTEGER NOT NULL DEFAULT 1
            );
            CREATE UNIQUE INDEX IF NOT EXISTS idx_perfil_unico
            ON perfil_fato(tenant, topico, subtopico) WHERE ativo=1;"
        )?;
        Ok(())
    }

    pub fn aplicar(
        &mut self,
        tenant: &str,
        json: &str,
        origem: &Origem,
        rastro_conhece: &dyn Fn(&Origem) -> bool,
        agora: DateTime<Utc>,
    ) -> Resultado<Relatorio> {
        origem.validar()?;
        if !rastro_conhece(origem) {
            return Err(Erro::Regra("origem desconhecida no rastro".into()));
        }
        let lote: Lote = serde_json::from_str(json)?;
        let mut rel = Relatorio::default();
        let ts = agora.to_rfc3339();
        let tx = self.conn.transaction()?;

        for op in lote.operacoes {
            let res = match op {
                Operacao::Adicionar { topico, subtopico, valor } => {
                    if let Err(e) = validar_valor(&valor) {
                        rel.recusadas.push(e.to_string());
                        continue;
                    }
                    let t = normalizar(&topico);
                    let st = normalizar(&subtopico);
                    let row = tx.query_row(
                        "SELECT id, valor FROM perfil_fato WHERE tenant=?1 AND topico=?2 AND subtopico=?3 AND ativo=1",
                        params![tenant, t, st], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
                    );
                    match row {
                        Ok((id, v)) if v == valor => { let _ = id; } // no-op
                        Ok((id, _)) => {
                            tx.execute("UPDATE perfil_fato SET ativo=0 WHERE id=?1", params![id])?;
                            tx.execute(
                                "INSERT INTO perfil_fato(tenant,topico,subtopico,valor,origem_execucao,origem_passo,criado_em,atualizado_em,ativo) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,1)",
                                params![tenant, t, st, valor, origem.execucao, origem.passo, ts, ts],
                            )?;
                        }
                        Err(rusqlite::Error::QueryReturnedNoRows) => {
                            tx.execute(
                                "INSERT INTO perfil_fato(tenant,topico,subtopico,valor,origem_execucao,origem_passo,criado_em,atualizado_em,ativo) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,1)",
                                params![tenant, t, st, valor, origem.execucao, origem.passo, ts, ts],
                            )?;
                        }
                        Err(e) => return Err(e.into()),
                    }
                    Ok(())
                }
                Operacao::Atualizar { topico, subtopico, valor } => {
                    if let Err(e) = validar_valor(&valor) {
                        rel.recusadas.push(e.to_string());
                        continue;
                    }
                    let t = normalizar(&topico);
                    let st = normalizar(&subtopico);
                    let row = tx.query_row(
                        "SELECT id FROM perfil_fato WHERE tenant=?1 AND topico=?2 AND subtopico=?3 AND ativo=1",
                        params![tenant, t, st], |r| r.get::<_, i64>(0)
                    );
                    match row {
                        Ok(id) => {
                            tx.execute("UPDATE perfil_fato SET ativo=0 WHERE id=?1", params![id])?;
                            tx.execute(
                                "INSERT INTO perfil_fato(tenant,topico,subtopico,valor,origem_execucao,origem_passo,criado_em,atualizado_em,ativo) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,1)",
                                params![tenant, t, st, valor, origem.execucao, origem.passo, ts, ts],
                            )?;
                        }
                        Err(rusqlite::Error::QueryReturnedNoRows) => {
                            rel.recusadas.push("fato nao encontrado para atualizar".into());
                            continue;
                        }
                        Err(e) => return Err(e.into()),
                    }
                    Ok(())
                }
                Operacao::Descartar { topico, subtopico } => {
                    let t = normalizar(&topico);
                    let st = normalizar(&subtopico);
                    tx.execute(
                        "UPDATE perfil_fato SET ativo=0 WHERE tenant=?1 AND topico=?2 AND subtopico=?3 AND ativo=1",
                        params![tenant, t, st],
                    )?;
                    Ok(())
                }
            };
            match res {
                Ok(()) => rel.aplicadas += 1,
                Err(Erro::Regra(m)) => rel.recusadas.push(m),
                Err(e) => return Err(e),
            }
        }
        tx.commit()?;
        Ok(rel)
    }

    pub fn fatos(&self, tenant: &str) -> Resultado<Vec<FatoPerfil>> {
        let mut stmt = self.conn.prepare(
            "SELECT id,topico,subtopico,valor,origem_execucao,origem_passo,criado_em,atualizado_em FROM perfil_fato WHERE tenant=?1 AND ativo=1"
        )?;
        let rows = stmt.query_map(params![tenant], |r| {
            Ok(FatoPerfil {
                id: r.get(0)?,
                topico: r.get(1)?,
                subtopico: r.get(2)?,
                valor: r.get(3)?,
                origem: Origem { execucao: r.get(4)?, passo: r.get(5)? },
                criado_em: r.get(6)?,
                atualizado_em: r.get(7)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        Ok(out)
    }

    pub fn historico(&self, tenant: &str, topico: &str, subtopico: &str) -> Resultado<Vec<FatoPerfil>> {
        let t = normalizar(topico);
        let st = normalizar(subtopico);
        let mut stmt = self.conn.prepare(
            "SELECT id,topico,subtopico,valor,origem_execucao,origem_passo,criado_em,atualizado_em FROM perfil_fato WHERE tenant=?1 AND topico=?2 AND subtopico=?3 ORDER BY id"
        )?;
        let rows = stmt.query_map(params![tenant, t, st], |r| {
            Ok(FatoPerfil {
                id: r.get(0)?, topico: r.get(1)?, subtopico: r.get(2)?, valor: r.get(3)?,
                origem: Origem { execucao: r.get(4)?, passo: r.get(5)? },
                criado_em: r.get(6)?, atualizado_em: r.get(7)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        Ok(out)
    }
}

pub fn para_prompt(fatos: &[FatoPerfil], limite_chars: usize) -> String {
    let mut out = String::from("## Perfil\n");
    for f in fatos {
        let linha = format!("- {}/{}: {}\n", f.topico, f.subtopico, f.valor);
        if out.len() + linha.len() > limite_chars {
            break;
        }
        out.push_str(&linha);
    }
    out
}

pub fn responder<'a>(fatos: &'a [FatoPerfil], pergunta: &str) -> Option<&'a FatoPerfil> {
    let p = normalizar(pergunta);
    let sinonimos: &[(&[&str], &[&str])] = &[
        (&["linguagem", "language"], &["preferencias"]),
        (&["fuso", "timezone"], &["local"]),
        (&["idioma", "lingua"], &["preferencias"]),
        (&["editor"], &["preferencias"]),
    ];
    fatos.iter().find(|f| {
        if p.contains(&f.subtopico) || p.contains(&f.topico) { return true; }
        sinonimos.iter().any(|(subs, tops)| {
            subs.iter().any(|s| p.contains(s)) && tops.iter().any(|t| f.topico.contains(t))
        })
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    use chrono::Utc;

    fn origem_ok() -> Origem { Origem { execucao: "exec-1".into(), passo: 1 } }
    fn rastro_ok(_: &Origem) -> bool { true }
    fn rastro_nao(_: &Origem) -> bool { false }

    #[test]
    fn adicionar_e_listar() {
        let mut p = Perfil::em_memoria().unwrap();
        let json = r#"{"operacoes":[{"op":"adicionar","topico":"Preferências Linguagem","subtopico":"principal","valor":"Rust"}]}"#;
        let rel = p.aplicar("t1", json, &origem_ok(), &rastro_ok, Utc::now()).unwrap();
        assert_eq!(rel.aplicadas, 1);
        let f = p.fatos("t1").unwrap();
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].topico, "preferencias_linguagem");
        assert_eq!(f[0].valor, "Rust");
    }

    #[test]
    fn atualizar_guarda_historico() {
        let mut p = Perfil::em_memoria().unwrap();
        let j1 = r#"{"operacoes":[{"op":"adicionar","topico":"local","subtopico":"fuso","valor":"UTC"}]}"#;
        p.aplicar("t1", j1, &origem_ok(), &rastro_ok, Utc::now()).unwrap();
        let j2 = r#"{"operacoes":[{"op":"atualizar","topico":"local","subtopico":"fuso","valor":"BRT"}]}"#;
        p.aplicar("t1", j2, &origem_ok(), &rastro_ok, Utc::now()).unwrap();
        assert_eq!(p.fatos("t1").unwrap()[0].valor, "BRT");
        assert_eq!(p.historico("t1", "local", "fuso").unwrap().len(), 2);
    }

    #[test]
    fn descartar_desativa() {
        let mut p = Perfil::em_memoria().unwrap();
        let j = r#"{"operacoes":[{"op":"adicionar","topico":"x","subtopico":"y","valor":"z"}]}"#;
        p.aplicar("t1", j, &origem_ok(), &rastro_ok, Utc::now()).unwrap();
        let j2 = r#"{"operacoes":[{"op":"descartar","topico":"x","subtopico":"y"}]}"#;
        p.aplicar("t1", j2, &origem_ok(), &rastro_ok, Utc::now()).unwrap();
        assert!(p.fatos("t1").unwrap().is_empty());
    }

    #[test]
    fn origem_invalida_recusada() {
        let mut p = Perfil::em_memoria().unwrap();
        let o = Origem { execucao: "".into(), passo: 1 };
        let j = r#"{"operacoes":[{"op":"adicionar","topico":"a","subtopico":"b","valor":"c"}]}"#;
        assert!(p.aplicar("t1", j, &o, &rastro_ok, Utc::now()).is_err());
    }

    #[test]
    fn origem_desconhecida_recusada() {
        let mut p = Perfil::em_memoria().unwrap();
        let j = r#"{"operacoes":[{"op":"adicionar","topico":"a","subtopico":"b","valor":"c"}]}"#;
        assert!(p.aplicar("t1", j, &origem_ok(), &rastro_nao, Utc::now()).is_err());
    }

    #[test]
    fn segredo_recusado() {
        let mut p = Perfil::em_memoria().unwrap();
        let j = r#"{"operacoes":[{"op":"adicionar","topico":"a","subtopico":"b","valor":"minha senha é 123"}]}"#;
        let rel = p.aplicar("t1", j, &origem_ok(), &rastro_ok, Utc::now()).unwrap();
        assert_eq!(rel.recusadas.len(), 1);
        assert_eq!(rel.aplicadas, 0);
    }

    #[test]
    fn tenants_isolados() {
        let mut p = Perfil::em_memoria().unwrap();
        let j = r#"{"operacoes":[{"op":"adicionar","topico":"a","subtopico":"b","valor":"c"}]}"#;
        p.aplicar("t1", j, &origem_ok(), &rastro_ok, Utc::now()).unwrap();
        p.aplicar("t2", j, &origem_ok(), &rastro_ok, Utc::now()).unwrap();
        assert_eq!(p.fatos("t1").unwrap().len(), 1);
        assert_eq!(p.fatos("t2").unwrap().len(), 1);
    }
}

=== crates/zylos-fatos/tests/avaliacao_perfil.rs (atual) ===
use chrono::{TimeZone, Utc};
use zylos_fatos::perfil::{responder, FatoPerfil, Origem, Perfil};

#[derive(Clone)]
struct Conversa {
    falas: Vec<&'static str>,
    fato_idx: usize,
    mudanca_idx: usize,
    topico: &'static str,
    subtopico: &'static str,
    valor_ini: &'static str,
    valor_novo: &'static str,
    pergunta: &'static str,
}

fn conversas() -> Vec<Conversa> {
    vec![
        Conversa { falas: vec!["passo o dia escrevendo em Rust", "gosto de tipagem forte", "e voce", "qual linguagem uso agora", "preciso compilar rapido"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "linguagem", valor_ini: "Rust", valor_novo: "Go", pergunta: "qual linguagem uso agora" },
        Conversa { falas: vec!["aqui sao tres horas a menos que lisboa", "trabalho remoto", "reunioes de manha", "mudei para toquio", "qual meu fuso atual"], fato_idx: 0, mudanca_idx: 3, topico: "local", subtopico: "fuso", valor_ini: "UTC-3", valor_novo: "UTC+9", pergunta: "qual meu fuso atual" },
        Conversa { falas: vec!["prefiro documentacao em portugues", "leio artigos tecnicos", "traduzo tudo", "agora so leio em ingles", "em qual idioma prefiro ler"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "idioma", valor_ini: "portugues", valor_novo: "ingles", pergunta: "em qual idioma prefiro ler" },
        Conversa { falas: vec!["uso neovim para tudo", "atalhos personalizados", "plugins minimos", "mudei para helix", "qual editor utilizo atualmente"], fato_idx: 0, mudanca_idx: 3, topico: "ferramentas", subtopico: "editor", valor_ini: "neovim", valor_novo: "helix", pergunta: "qual editor utilizo atualmente" },
        Conversa { falas: vec!["sempre responda em markdown", "listas e tabelas", "sem texto longo", "agora prefiro json puro", "qual formato de saida quero"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "formato_resposta", valor_ini: "markdown", valor_novo: "json", pergunta: "qual formato de saida quero" },
        Conversa { falas: vec!["programo muito em python", "scripts rapidos", "analise de dados", "agora migrei para rust", "qual linguagem utilizo hoje"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "linguagem", valor_ini: "python", valor_novo: "rust", pergunta: "qual linguagem utilizo hoje" },
        Conversa { falas: vec!["meu horario base e utc+1", "coordeno com asia", "reunioes tarde", "mudei para utc-5", "qual timezone estou usando"], fato_idx: 0, mudanca_idx: 3, topico: "local", subtopico: "fuso", valor_ini: "UTC+1", valor_novo: "UTC-5", pergunta: "qual timezone estou usando" },
        Conversa { falas: vec!["todo conteudo em espanhol", "equipe latina", "documentos internos", "agora exigem ingles", "qual lingua devo usar nas respostas"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "idioma", valor_ini: "espanhol", valor_novo: "ingles", pergunta: "qual lingua devo usar nas respostas" },
        Conversa { falas: vec!["escrevo codigo no vscode", "extensoes basicas", "tema escuro", "troquei para zed", "qual ferramenta de edicao uso"], fato_idx: 0, mudanca_idx: 3, topico: "ferramentas", subtopico: "editor", valor_ini: "vscode", valor_novo: "zed", pergunta: "qual ferramenta de edicao uso" },
        Conversa { falas: vec!["quero respostas curtas em texto", "sem formatacao", "direto ao ponto", "agora prefiro blocos de codigo", "como quero receber as informacoes"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "formato_resposta", valor_ini: "texto", valor_novo: "codigo", pergunta: "como quero receber as informacoes" },
        Conversa { falas: vec!["desenvolvo sistemas em java", "spring boot", "microsservicos", "mudei para typescript", "qual linguagem programo agora"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "linguagem", valor_ini: "java", valor_novo: "typescript", pergunta: "qual linguagem programo agora" },
        Conversa { falas: vec!["estou no fuso de londres", "horario de verao", "sincronizo com brasil", "agora moro em sydney", "qual meu fuso horario"], fato_idx: 0, mudanca_idx: 3, topico: "local", subtopico: "fuso", valor_ini: "UTC+0", valor_novo: "UTC+11", pergunta: "qual meu fuso horario" },
        Conversa { falas: vec!["prefiro interface em frances", "menus traduzidos", "erros localizados", "voltei para portugues", "qual idioma da interface uso"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "idioma", valor_ini: "frances", valor_novo: "portugues", pergunta: "qual idioma da interface uso" },
        Conversa { falas: vec!["edito arquivos com emacs", "org mode", "atalhos antigos", "mudei para sublime", "qual editor de texto utilizo"], fato_idx: 0, mudanca_idx: 3, topico: "ferramentas", subtopico: "editor", valor_ini: "emacs", valor_novo: "sublime", pergunta: "qual editor de texto utilizo" },
        Conversa { falas: vec!["retorne dados em yaml", "configuracoes legiveis", "indentacao clara", "agora quero xml", "qual formato de resposta prefiro"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "formato_resposta", valor_ini: "yaml", valor_novo: "xml", pergunta: "qual formato de resposta prefiro" },
        Conversa { falas: vec!["codifico diariamente em c++", "performance maxima", "controle manual", "migrei para kotlin", "qual linguagem de programacao uso"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "linguagem", valor_ini: "c++", valor_novo: "kotlin", pergunta: "qual linguagem de programacao uso" },
        Conversa { falas: vec!["trabalho no fuso utc-8", "costa oeste", "reunioes noturnas", "mudei para utc+2", "qual e o meu timezone"], fato_idx: 0, mudanca_idx: 3, topico: "local", subtopico: "fuso", valor_ini: "UTC-8", valor_novo: "UTC+2", pergunta: "qual e o meu timezone" },
        Conversa { falas: vec!["toda comunicacao em alemao", "relatorios tecnicos", "equipe local", "agora usam italiano", "qual lingua utilizo para comunicar"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "idioma", valor_ini: "alemao", valor_novo: "italiano", pergunta: "qual lingua utilizo para comunicar" },
        Conversa { falas: vec!["programo usando intellij", "inspecoes ativas", "refatoracao facil", "troquei para fleet", "qual ambiente de desenvolvimento uso"], fato_idx: 0, mudanca_idx: 3, topico: "ferramentas", subtopico: "editor", valor_ini: "intellij", valor_novo: "fleet", pergunta: "qual ambiente de desenvolvimento uso" },
        Conversa { falas: vec!["quero saidas em csv", "tabelas simples", "importar em planilha", "agora prefiro toml", "qual formato de dado desejo"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "formato_resposta", valor_ini: "csv", valor_novo: "toml", pergunta: "qual formato de dado desejo" },
    ]
}

fn limpar(texto: &str) -> Vec<String> {
    let mut atual = String::new();
    for c in texto.chars() {
        if c.is_alphanumeric() || c.is_whitespace() {
            atual.push(c.to_ascii_lowercase());
        }
    }
    atual.split_whitespace().map(|s| s.to_string()).collect()
}

#[test]
fn perfil_supera_busca_crua() {
    let convs = conversas();
    let mut acertos_a = 0;
    let mut acertos_b = 0;

    for (n, c) in convs.iter().enumerate() {
        let mut perfil = Perfil::em_memoria().expect("perfil valido");
        let tenant = "teste";
        let rastro = |_: &Origem| true;

        for (i, fala) in c.falas.iter().enumerate() {
            let origem = Origem { execucao: format!("conv-{n:02}"), passo: i as u32 };
            let tempo = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap() + chrono::Duration::seconds(i as i64);

            if i == c.fato_idx {
                let json = format!(
                    r#"{{"operacoes":[{{"op":"adicionar","topico":"{}","subtopico":"{}","valor":"{}"}}]}}"#,
                    c.topico, c.subtopico, c.valor_ini
                );
                perfil.aplicar(tenant, &json, &origem, &rastro, tempo).expect("aplicar adicionar");
            } else if i == c.mudanca_idx {
                let json = format!(
                    r#"{{"operacoes":[{{"op":"atualizar","topico":"{}","subtopico":"{}","valor":"{}"}}]}}"#,
                    c.topico, c.subtopico, c.valor_novo
                );
                perfil.aplicar(tenant, &json, &origem, &rastro, tempo).expect("aplicar atualizar");
            }
        }

        let fatos = perfil.fatos(tenant).expect("ler fatos");
        if let Some(resp) = responder(&fatos, c.pergunta) {
            if resp.valor.to_lowercase() == c.valor_novo.to_lowercase() {
                acertos_a += 1;
            }
        }

        let perg_palavras = limpar(c.pergunta);
        let mut melhor_sobreposicao = 0;
        let mut melhor_fala = "";
        for fala in &c.falas {
            let palavras = limpar(fala);
            let sobreposicao = perg_palavras.iter().filter(|p| palavras.contains(p)).count();
            if sobreposicao > melhor_sobreposicao {
                melhor_sobreposicao = sobreposicao;
                melhor_fala = fala;
            }
        }
        if melhor_sobreposicao > 0 && melhor_fala.to_lowercase().contains(&c.valor_novo.to_lowercase()) {
            acertos_b += 1;
        }
    }

    println!("acertos_a={acertos_a} acertos_b={acertos_b}");
    assert!(acertos_a >= 18, "braco a insuficiente: {acertos_a}");
    assert!(acertos_a > acertos_b, "perfil nao superou busca crua: a={acertos_a} b={acertos_b}");
}
