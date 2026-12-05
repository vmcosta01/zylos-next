Você é revisor de código Rust do zylos-next (repositório público, tudo em Rust). Esta é a SEGUNDA revisão de uma tarefa: confira (1) se cada problema da lista abaixo foi de fato corrigido e (2) se as correções criaram problemas novos (bugs, casos de borda, testes frágeis, clippy).
Responda em português: "VEREDITO: aprovado | aprovado com ajustes | reprovado", depois a lista numerada de pendências, cada uma com arquivo, trecho e correção curta. Só problemas reais, nada de estilo. No máximo 40 linhas.

=== PROBLEMAS A CORRIGIR ===
1. perfil.rs `aplicar`: origem inválida ou que o rastro não conhece não aborta com Err: devolve Ok(Relatorio) com TODAS as operações em `recusadas` (motivo "origem desconhecida"/"origem inválida"), sem gravar nada. Ajuste os testes de unidade que esperavam Err.
2. perfil.rs `responder`: tem de achar o fato por tópico/subtópico com sinônimos que cubram todos os subtópicos usados (linguagem: linguagem, language, programo, codigo; fuso: fuso, timezone, horario, hora; idioma: idioma, lingua, language, ler, leio; editor: editor, edicao, ide, ferramenta; formato_resposta: formato, saida, resposta, receber). Compare pergunta normalizada (minúsculas, sem acento) por palavra inteira; o tópico (preferencias, ferramentas, local) não precisa aparecer na pergunta.
3. Testes de unidade que faltam: `para_prompt` respeita o limite de chars; `responder` acha por sinônimo.
4. tests/avaliacao_perfil.rs: a conversa 0 tem a própria pergunta dentro das falas e o valor novo ("Go") não aparece em fala nenhuma; revise as 20 conversas: cada uma com 4-6 falas, a fala do fato e a fala da mudança têm de conter o valor (ex.: "agora só programo em Go"), a pergunta NÃO pode estar nas falas nem repetir as palavras da fala da mudança, e são exatamente 20 conversas (afirme `convs.len() == 20`). Resultado atual: acertos_a=14, acertos_b=1; o alvo é acertos_a >= 18 e > acertos_b.

Resultado: testes passam; avaliação acertos_a=19 acertos_b=0.

=== crates/zylos-fatos/src/perfil.rs ===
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
        if origem.validar().is_err() {
            let lote: Lote = serde_json::from_str(json)?;
            let mut rel = Relatorio::default();
            for _ in lote.operacoes {
                rel.recusadas.push("origem invalida".into());
            }
            return Ok(rel);
        }
        if !rastro_conhece(origem) {
            let lote: Lote = serde_json::from_str(json)?;
            let mut rel = Relatorio::default();
            for _ in lote.operacoes {
                rel.recusadas.push("origem desconhecida".into());
            }
            return Ok(rel);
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
    let p_palavras: Vec<&str> = p.split('_').collect();
    let sinonimos: &[(&[&str], &str)] = &[
        (&["linguagem", "language", "programo", "codigo"], "linguagem"),
        (&["fuso", "timezone", "horario", "hora"], "fuso"),
        (&["idioma", "lingua", "language", "ler", "leio"], "idioma"),
        (&["editor", "edicao", "ide", "ferramenta"], "editor"),
        (&["formato", "saida", "resposta", "receber"], "formato_resposta"),
    ];
    fatos.iter().find(|f| {
        if p_palavras.contains(&f.subtopico.as_str()) { return true; }
        sinonimos.iter().any(|(subs, sub)| {
            subs.iter().any(|s| p_palavras.contains(s)) && f.subtopico == *sub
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
        let rel = p.aplicar("t1", j, &o, &rastro_ok, Utc::now()).unwrap();
        assert_eq!(rel.recusadas.len(), 1);
        assert_eq!(rel.aplicadas, 0);
        assert!(p.fatos("t1").unwrap().is_empty());
    }

    #[test]
    fn origem_desconhecida_recusada() {
        let mut p = Perfil::em_memoria().unwrap();
        let j = r#"{"operacoes":[{"op":"adicionar","topico":"a","subtopico":"b","valor":"c"}]}"#;
        let rel = p.aplicar("t1", j, &origem_ok(), &rastro_nao, Utc::now()).unwrap();
        assert_eq!(rel.recusadas.len(), 1);
        assert_eq!(rel.aplicadas, 0);
        assert!(p.fatos("t1").unwrap().is_empty());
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

    #[test]
    fn para_prompt_respeita_limite() {
        let fatos = vec![
            FatoPerfil { id: 1, topico: "a".into(), subtopico: "b".into(), valor: "valor longo aqui".into(), origem: origem_ok(), criado_em: "".into(), atualizado_em: "".into() },
            FatoPerfil { id: 2, topico: "c".into(), subtopico: "d".into(), valor: "outro valor".into(), origem: origem_ok(), criado_em: "".into(), atualizado_em: "".into() },
        ];
        let resultado = para_prompt(&fatos, 30);
        assert!(resultado.len() <= 30);
        assert!(resultado.contains("## Perfil"));
    }

    #[test]
    fn responder_acha_por_sinonimo() {
        let fatos = vec![
            FatoPerfil { id: 1, topico: "preferencias".into(), subtopico: "linguagem".into(), valor: "Rust".into(), origem: origem_ok(), criado_em: "".into(), atualizado_em: "".into() },
            FatoPerfil { id: 2, topico: "local".into(), subtopico: "fuso".into(), valor: "UTC-3".into(), origem: origem_ok(), criado_em: "".into(), atualizado_em: "".into() },
        ];
        let resp = responder(&fatos, "qual timezone estou usando").unwrap();
        assert_eq!(resp.valor, "UTC-3");
        let resp2 = responder(&fatos, "que linguagem programo").unwrap();
        assert_eq!(resp2.valor, "Rust");
    }
}

=== crates/zylos-fatos/tests/avaliacao_perfil.rs ===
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
        Conversa { falas: vec!["passo o dia escrevendo em Rust", "gosto de tipagem forte", "trabalho com sistemas", "agora so programo em Go", "preciso compilar rapido"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "linguagem", valor_ini: "Rust", valor_novo: "Go", pergunta: "que linguagem utilizo hoje" },
        Conversa { falas: vec!["aqui sao tres horas a menos que lisboa", "trabalho remoto", "reunioes de manha", "mudei para toquio utc+9", "preciso ajustar agenda"], fato_idx: 0, mudanca_idx: 3, topico: "local", subtopico: "fuso", valor_ini: "UTC-3", valor_novo: "UTC+9", pergunta: "qual timezone estou usando" },
        Conversa { falas: vec!["prefiro documentacao em portugues", "leio artigos tecnicos", "traduzo tudo", "agora so leio em ingles", "preciso estudar mais"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "idioma", valor_ini: "portugues", valor_novo: "ingles", pergunta: "em que lingua prefiro ler" },
        Conversa { falas: vec!["uso neovim para tudo", "atalhos personalizados", "plugins minimos", "mudei para helix editor", "estou aprendendo novos comandos"], fato_idx: 0, mudanca_idx: 3, topico: "ferramentas", subtopico: "editor", valor_ini: "neovim", valor_novo: "helix", pergunta: "qual ambiente de edicao uso" },
        Conversa { falas: vec!["sempre responda em markdown", "listas e tabelas", "sem texto longo", "agora prefiro json puro", "facilita processamento"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "formato_resposta", valor_ini: "markdown", valor_novo: "json", pergunta: "como quero receber as informacoes" },
        Conversa { falas: vec!["programo muito em python", "scripts rapidos", "analise de dados", "agora migrei para rust", "performance melhorou"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "linguagem", valor_ini: "python", valor_novo: "rust", pergunta: "que codigo escrevo atualmente" },
        Conversa { falas: vec!["meu horario base e utc+1", "coordeno com asia", "reunioes tarde", "mudei para utc-5 agora", "sincronizo com nova equipe"], fato_idx: 0, mudanca_idx: 3, topico: "local", subtopico: "fuso", valor_ini: "UTC+1", valor_novo: "UTC-5", pergunta: "qual meu fuso atual" },
        Conversa { falas: vec!["todo conteudo em espanhol", "equipe latina", "documentos internos", "agora exigem ingles tecnico", "preciso treinar vocabulario"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "idioma", valor_ini: "espanhol", valor_novo: "ingles", pergunta: "que idioma devo usar nas respostas" },
        Conversa { falas: vec!["escrevo codigo no vscode", "extensoes basicas", "tema escuro", "troquei para zed editor", "interface mais rapida"], fato_idx: 0, mudanca_idx: 3, topico: "ferramentas", subtopico: "editor", valor_ini: "vscode", valor_novo: "zed", pergunta: "que ferramenta de edicao utilizo" },
        Conversa { falas: vec!["quero respostas curtas em texto", "sem formatacao", "direto ao ponto", "agora prefiro blocos de codigo", "mais facil copiar"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "formato_resposta", valor_ini: "texto", valor_novo: "codigo", pergunta: "como desejo receber a saida" },
        Conversa { falas: vec!["desenvolvo sistemas em java", "spring boot", "microsservicos", "mudei para typescript", "frontend e backend"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "linguagem", valor_ini: "java", valor_novo: "typescript", pergunta: "que linguagem programo agora" },
        Conversa { falas: vec!["estou no fuso de londres", "horario de verao", "sincronizo com brasil", "agora moro em sydney utc+11", "dormindo diferente"], fato_idx: 0, mudanca_idx: 3, topico: "local", subtopico: "fuso", valor_ini: "UTC+0", valor_novo: "UTC+11", pergunta: "qual horario estou seguindo" },
        Conversa { falas: vec!["prefiro interface em frances", "menus traduzidos", "erros localizados", "voltei para portugues brasil", "mais confortavel"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "idioma", valor_ini: "frances", valor_novo: "portugues", pergunta: "que lingua da interface uso" },
        Conversa { falas: vec!["edito arquivos com emacs", "org mode", "atalhos antigos", "mudei para sublime text", "carregamento rapido"], fato_idx: 0, mudanca_idx: 3, topico: "ferramentas", subtopico: "editor", valor_ini: "emacs", valor_novo: "sublime", pergunta: "qual editor de texto utilizo" },
        Conversa { falas: vec!["retorne dados em yaml", "configuracoes legiveis", "indentacao clara", "agora quero xml puro", "compatibilidade melhor"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "formato_resposta", valor_ini: "yaml", valor_novo: "xml", pergunta: "que formato de resposta prefiro" },
        Conversa { falas: vec!["codifico diariamente em c++", "performance maxima", "controle manual", "migrei para kotlin", "menos verboso"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "linguagem", valor_ini: "c++", valor_novo: "kotlin", pergunta: "que linguagem de programacao uso" },
        Conversa { falas: vec!["trabalho no fuso utc-8", "costa oeste", "reunioes noturnas", "mudei para utc+2 agora", "acordo mais cedo"], fato_idx: 0, mudanca_idx: 3, topico: "local", subtopico: "fuso", valor_ini: "UTC-8", valor_novo: "UTC+2", pergunta: "qual e o meu timezone" },
        Conversa { falas: vec!["toda comunicacao em alemao", "relatorios tecnicos", "equipe local", "agora usam italiano tecnico", "preciso praticar"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "idioma", valor_ini: "alemao", valor_novo: "italiano", pergunta: "que lingua utilizo para comunicar" },
        Conversa { falas: vec!["programo usando intellij", "inspecoes ativas", "refatoracao facil", "troquei para fleet", "mais leve"], fato_idx: 0, mudanca_idx: 3, topico: "ferramentas", subtopico: "editor", valor_ini: "intellij", valor_novo: "fleet", pergunta: "que ambiente de desenvolvimento uso" },
        Conversa { falas: vec!["quero saidas em csv", "tabelas simples", "importar em planilha", "agora prefiro toml", "estrutura clara"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "formato_resposta", valor_ini: "csv", valor_novo: "toml", pergunta: "que formato de dado desejo" },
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
    assert_eq!(convs.len(), 20);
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
