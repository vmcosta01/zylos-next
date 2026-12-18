//! `contexto.buscar` (44.1): busca em tudo o que as ferramentas devolveram nesta execução,
//! inclusive o que já saiu da conversa: o original guardado no depósito do CCR
//! (`<<ccr:CHAVE>>`) e os textos podados pela compactação (F39.18).
//!
//! O índice é montado da própria execução a cada busca (SQLite em memória), então vive
//! exatamente enquanto a execução existir e nunca mistura execuções. Os textos passam pelo
//! filtro de segredos do egress antes de entrar no índice e são cortados pelos blocos de
//! [`crate::trechos`] (função e objeto JSON inteiros). Duas listas, uma por palavra (FTS5
//! `unicode61 remove_diacritics 2`, sem `porter`) e uma por trigrama, se juntam por RRF
//! (k = 60). A correção de digitação só entra quando nada foi achado. Cinco trechos por
//! página; resposta vazia diz em quantas fontes procurou.

use std::collections::{HashMap, HashSet};
use std::time::Instant;

use rusqlite::{params, Connection};
use serde_json::Value;
use zylos_egress::varredura::{mascarar, Segredos};
use zylos_pensar::conversa::{Mensagem, Parte};

use crate::ccr::{marcadores_em, Deposito};
use crate::trechos::{blocos, rotulo, termos};
use crate::Execucao;

/// Trechos por página.
pub const POR_PAGINA: usize = 5;
const RRF_K: f64 = 60.0;
/// Quantos trechos cada lista traz antes da fusão.
const POR_LISTA: usize = 50;

/// Um texto que a busca cobre.
#[derive(Debug, Clone, PartialEq)]
pub struct Fonte {
    pub nome: String,
    pub texto: String,
}

/// Tudo o que as ferramentas devolveram nesta execução, com o que saiu da conversa.
pub fn fontes(e: &Execucao, deposito: &dyn Deposito, agora: Instant) -> Vec<Fonte> {
    let mut nomes: HashMap<&str, &str> = HashMap::new();
    for m in &e.mensagens {
        if let Mensagem::Assistente { chamadas, .. } = m {
            for c in chamadas {
                nomes.insert(&c.id, &c.nome);
            }
        }
    }
    let mut v = Vec::new();
    let mut depositos = Vec::new();
    let mut vistas = HashSet::new();
    for m in &e.mensagens {
        let Mensagem::ResultadoFerramenta {
            id_chamada, partes, ..
        } = m
        else {
            continue;
        };
        let ferramenta = nomes.get(id_chamada.as_str()).copied().unwrap_or("?");
        // Buscas anteriores não entram: repetiriam trechos que já estão nas outras fontes.
        if ferramenta == zylos_ferramentas::CONTEXTO_BUSCAR {
            continue;
        }
        let texto = partes
            .iter()
            .filter_map(|p| match p {
                Parte::Texto { texto } => Some(texto.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n");
        // A visão compacta (cabeça, cauda, forma, trechos) só repete o original do depósito:
        // indexar as duas cópias empurra a resposta certa para baixo.
        let mut coberta = false;
        for chave in marcadores_em(&texto) {
            if !vistas.insert(chave.clone()) {
                coberta = true;
                continue;
            }
            if let Some(original) = deposito.ler_em(&chave, agora) {
                coberta = true;
                depositos.push(Fonte {
                    nome: format!("{ferramenta} <<ccr:{chave}>>"),
                    texto: original,
                });
            }
        }
        if !coberta {
            v.push(Fonte {
                nome: format!("{ferramenta} ({id_chamada})"),
                texto,
            });
        }
    }
    v.extend(depositos);
    v.extend(e.arquivo_contexto.itens.iter().map(|a| Fonte {
        nome: format!("{} [arquivado {}]", a.ferramenta, a.chave),
        texto: a.texto.clone(),
    }));
    v
}

/// Executa a ferramenta: `consulta` e `pagina` (≥ 1, padrão 1).
pub fn executar(e: &Execucao, deposito: &dyn Deposito, args: &Value) -> Result<String, String> {
    let consulta = args["consulta"].as_str().unwrap_or_default().trim();
    if consulta.is_empty() {
        return Err("informe consulta".into());
    }
    let pagina = args["pagina"].as_u64().unwrap_or(1).max(1) as usize;
    buscar(&fontes(e, deposito, Instant::now()), consulta, pagina)
}

/// O texto que volta ao modelo; `Err` só se o SQLite falhar.
pub fn buscar(fontes: &[Fonte], consulta: &str, pagina: usize) -> Result<String, String> {
    let con = indexar(fontes).map_err(|e| e.to_string())?;
    let mut palavras: Vec<String> = termos(consulta).into_iter().map(|(t, _)| t).collect();
    let mut achados = fundidos(&con, &palavras).map_err(|e| e.to_string())?;
    let mut nota = String::new();
    if achados.is_empty() {
        let corrigidas = corrigir(&con, &palavras).map_err(|e| e.to_string())?;
        if corrigidas != palavras {
            let trocas: Vec<String> = palavras
                .iter()
                .zip(&corrigidas)
                .filter(|(a, b)| a != b)
                .map(|(a, b)| format!("\"{a}\" → \"{b}\""))
                .collect();
            nota = format!(" (corrigi: {})", trocas.join(", "));
            palavras = corrigidas;
            achados = fundidos(&con, &palavras).map_err(|e| e.to_string())?;
        }
    }
    let n = achados.len();
    if n == 0 {
        return Ok(format!(
            "Nada encontrado para \"{consulta}\" em {} fontes desta execução (resultados de \
             ferramentas, depósitos <<ccr>> e textos podados).",
            fontes.len()
        ));
    }
    let inicio = (pagina - 1) * POR_PAGINA;
    if inicio >= n {
        return Ok(format!(
            "Só há {n} resultados para \"{consulta}\"; a página {pagina} está vazia."
        ));
    }
    let fim = (inicio + POR_PAGINA).min(n);
    let mut t = format!(
        "Resultados {}-{fim} de {n} para \"{consulta}\"{nota} nas saídas desta execução:",
        inicio + 1
    );
    for id in &achados[inicio..fim] {
        let (fonte, rot, texto): (String, String, String) = con
            .query_row(
                "SELECT fonte, rotulo, texto FROM blocos WHERE id = ?1",
                params![id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .map_err(|e| e.to_string())?;
        t.push_str(&format!("\n\n[{fonte} · {rot}]\n{texto}"));
    }
    if fim < n {
        t.push_str(&format!("\n\nHá mais: peça pagina={}.", pagina + 1));
    }
    Ok(t)
}

/// O índice em memória: blocos já sem segredos, por palavra e por trigrama.
fn indexar(fontes: &[Fonte]) -> rusqlite::Result<Connection> {
    let mut con = Connection::open_in_memory()?;
    con.execute_batch(
        "CREATE TABLE blocos(id INTEGER PRIMARY KEY, fonte TEXT NOT NULL, rotulo TEXT NOT NULL, texto TEXT NOT NULL);
         CREATE VIRTUAL TABLE palavras USING fts5(texto, content='blocos', content_rowid='id', tokenize='unicode61 remove_diacritics 2');
         CREATE VIRTUAL TABLE trigramas USING fts5(texto, content='blocos', content_rowid='id', tokenize='trigram remove_diacritics 1');
         CREATE VIRTUAL TABLE vocabulario USING fts5vocab(palavras, 'row');",
    )?;
    let segredos = Segredos::novo();
    let tx = con.transaction()?;
    for f in fontes {
        let (limpo, _) = mascarar(&f.texto, &segredos);
        let total = limpo.lines().count().max(1);
        for b in blocos(&limpo) {
            tx.execute(
                "INSERT INTO blocos(fonte, rotulo, texto) VALUES (?1, ?2, ?3)",
                params![f.nome, rotulo(&b, total), b.texto],
            )?;
            let id = tx.last_insert_rowid();
            tx.execute(
                "INSERT INTO palavras(rowid, texto) VALUES (?1, ?2)",
                params![id, b.texto],
            )?;
            tx.execute(
                "INSERT INTO trigramas(rowid, texto) VALUES (?1, ?2)",
                params![id, b.texto],
            )?;
        }
    }
    tx.commit()?;
    Ok(con)
}

/// `"a" OR "b"` com aspas internas dobradas; vazio se não há termo.
fn expressao<'a>(palavras: impl Iterator<Item = &'a String>) -> String {
    palavras
        .map(|p| format!("\"{}\"", p.replace('"', "\"\"")))
        .collect::<Vec<_>>()
        .join(" OR ")
}

fn lista(con: &Connection, tabela: &'static str, expr: &str) -> rusqlite::Result<Vec<i64>> {
    if expr.is_empty() {
        return Ok(Vec::new());
    }
    let sql = format!(
        "SELECT rowid FROM {tabela} WHERE {tabela} MATCH ?1 ORDER BY bm25({tabela}) LIMIT {POR_LISTA}"
    );
    let mut st = con.prepare(&sql)?;
    let ids = st.query_map(params![expr], |r| r.get(0))?;
    ids.collect()
}

/// As duas listas juntas por RRF, da maior nota para a menor (empate: o bloco que vem antes).
fn fundidos_com_nota(con: &Connection, palavras: &[String]) -> rusqlite::Result<Vec<(i64, f64)>> {
    let por_palavra = lista(con, "palavras", &expressao(palavras.iter()))?;
    let longas = palavras.iter().filter(|p| p.chars().count() >= 3);
    let por_trigrama = lista(con, "trigramas", &expressao(longas))?;
    let mut notas: HashMap<i64, f64> = HashMap::new();
    for l in [&por_palavra, &por_trigrama] {
        for (pos, id) in l.iter().enumerate() {
            *notas.entry(*id).or_insert(0.0) += 1.0 / (RRF_K + (pos + 1) as f64);
        }
    }
    let mut v: Vec<(i64, f64)> = notas.into_iter().collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    Ok(v)
}

/// Só os ids de [`fundidos_com_nota`].
fn fundidos(con: &Connection, palavras: &[String]) -> rusqlite::Result<Vec<i64>> {
    Ok(fundidos_com_nota(con, palavras)?
        .into_iter()
        .map(|(id, _)| id)
        .collect())
}

/// Um trecho achado, com a nota RRF.
#[derive(Debug, Clone, PartialEq)]
pub struct Achado {
    pub nota: f64,
    pub fonte: String,
    pub rotulo: String,
    pub texto: String,
}

/// Os trechos que casam com `consulta`, da maior nota para a menor, sem correção de digitação
/// (a lembrança empurrada da 44.6 decide pelo corte da nota).
pub fn notas(fontes: &[Fonte], consulta: &str) -> Result<Vec<Achado>, String> {
    let con = indexar(fontes).map_err(|e| e.to_string())?;
    let palavras: Vec<String> = termos(consulta).into_iter().map(|(t, _)| t).collect();
    fundidos_com_nota(&con, &palavras)
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|(id, nota)| {
            con.query_row(
                "SELECT fonte, rotulo, texto FROM blocos WHERE id = ?1",
                params![id],
                |r| {
                    Ok(Achado {
                        nota,
                        fonte: r.get(0)?,
                        rotulo: r.get(1)?,
                        texto: r.get(2)?,
                    })
                },
            )
            .map_err(|e| e.to_string())
        })
        .collect()
}

/// Cada palavra vira a do vocabulário do índice mais perto dela (até 2 letras de distância).
fn corrigir(con: &Connection, palavras: &[String]) -> rusqlite::Result<Vec<String>> {
    let mut st = con.prepare("SELECT term FROM vocabulario")?;
    let vocabulario: Vec<String> = st
        .query_map([], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(palavras
        .iter()
        .map(|p| {
            vocabulario
                .iter()
                .filter(|v| v.chars().count().abs_diff(p.chars().count()) <= 2)
                .map(|v| (distancia(p, v), v))
                .filter(|(d, _)| *d <= 2)
                .min()
                .map_or_else(|| p.clone(), |(_, v)| v.clone())
        })
        .collect())
}

/// Distância de Levenshtein, por caractere.
fn distancia(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut anterior: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut atual = vec![i + 1; b.len() + 1];
        for (j, cb) in b.iter().enumerate() {
            let troca = anterior[j] + usize::from(ca != *cb);
            atual[j + 1] = troca.min(anterior[j + 1] + 1).min(atual[j] + 1);
        }
        anterior = atual;
    }
    anterior[b.len()]
}

#[cfg(test)]
mod testes {
    use super::*;

    fn f(nome: &str, texto: &str) -> Fonte {
        Fonte {
            nome: nome.into(),
            texto: texto.into(),
        }
    }

    #[test]
    fn notas_vem_em_ordem_e_com_nota() {
        let fs = [
            f("a (1)", "log de inicializacao do servidor"),
            f("b (2)", "deploy falhou: timeout no servico pagamentos"),
            f("c (3)", "timeout curto"),
        ];
        let r = notas(&fs, "deploy pagamentos timeout").expect("busca");
        assert_eq!(r[0].fonte, "b (2)", "{r:?}");
        assert!(r.windows(2).all(|p| p[0].nota >= p[1].nota), "{r:?}");
        assert!(r.iter().all(|a| a.nota > 0.0) && r.iter().all(|a| a.fonte != "a (1)"));
    }

    #[test]
    fn trecho_certo_vem_primeiro() {
        let fs = [
            f("a (1)", "log de inicializacao do servidor"),
            f("b (2)", "deploy falhou: timeout no servico pagamentos-api"),
            f("c (3)", "conexao estabelecida com sucesso na porta 8080"),
        ];
        let r = buscar(&fs, "por que o deploy da pagamentos-api falhou", 1).unwrap();
        assert!(r.starts_with("Resultados 1-1 de 1"), "{r}");
        assert!(
            r.contains("[b (2) · [linhas 1-1 de 1]]\ndeploy falhou"),
            "{r}"
        );
    }

    #[test]
    fn segredo_nunca_aparece_no_trecho() {
        let fs = [f(
            "x (1)",
            "chave OPENAI sk-proj-abcdefghijklmnopqrstuvwxyz0123456789ABCD usada no deploy",
        )];
        let r = buscar(&fs, "deploy chave sk-proj", 1).unwrap();
        assert!(!r.contains("abcdefghij"), "{r}");
        assert!(r.contains("[segredo removido]"), "{r}");
    }

    #[test]
    fn corrige_digitacao_so_sem_resultado() {
        let fs = [f("db (1)", "migracao do banco concluida")];
        let r = buscar(&fs, "migarcao", 1).unwrap();
        assert!(r.contains("(corrigi: \"migarcao\" → \"migracao\")"), "{r}");
        assert!(r.contains("migracao do banco"), "{r}");
        assert!(!buscar(&fs, "migracao", 1).unwrap().contains("corrigi"));
    }

    #[test]
    fn vazio_diz_o_escopo() {
        let fs = [f("a", "texto um"), f("b", "texto dois")];
        let r = buscar(&fs, "inexistentezzz", 1).unwrap();
        assert!(
            r.starts_with("Nada encontrado para \"inexistentezzz\" em 2 fontes"),
            "{r}"
        );
    }

    #[test]
    fn pagina_de_cinco_em_cinco() {
        let fs: Vec<Fonte> = (1..=7)
            .map(|i| f(&format!("f{i}"), &format!("alfa {i}")))
            .collect();
        let p1 = buscar(&fs, "alfa", 1).unwrap();
        assert!(p1.ends_with("Há mais: peça pagina=2."), "{p1}");
        assert_eq!(p1.matches("[f").count(), 5);
        let p2 = buscar(&fs, "alfa", 2).unwrap();
        assert!(p2.starts_with("Resultados 6-7 de 7"), "{p2}");
        assert!(buscar(&fs, "alfa", 3)
            .unwrap()
            .starts_with("Só há 7 resultados"));
    }

    #[test]
    fn json_volta_como_objeto_inteiro() {
        let fs = [f(
            "api (1)",
            r#"[{"id":1,"status":"ok"},{"id":2,"status":"erro grave"}]"#,
        )];
        let r = buscar(&fs, "erro grave", 1).unwrap();
        assert!(r.contains(r#"{"id":2,"status":"erro grave"}"#), "{r}");
        assert!(!r.contains(r#""id":1"#), "{r}");
    }

    #[test]
    fn distancia_de_levenshtein() {
        assert_eq!(distancia("migarcao", "migracao"), 2);
        assert_eq!(distancia("", "abc"), 3);
        assert_eq!(distancia("igual", "igual"), 0);
    }
}
