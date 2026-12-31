//! Lacre das ferramentas MCP (96.1): a descrição e o esquema que a pessoa já usa ficam guardados
//! em `<casa>/mcp-ferramentas.json`. Se o servidor muda uma ferramenta depois, o texto novo não
//! chega ao modelo e ela só volta a rodar com o sim da pessoa.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::Digest;

use crate::mcp::FerramentaAnunciada;

pub const ARQUIVO: &str = "mcp-ferramentas.json";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lacrada {
    pub resumo: String,
    pub descricao: Option<String>,
    pub esquema: Option<Value>,
    pub dicas: Option<Value>,
}

impl From<&FerramentaAnunciada> for Lacrada {
    fn from(f: &FerramentaAnunciada) -> Self {
        Self {
            resumo: resumo(f),
            descricao: f.description.clone(),
            esquema: f.input_schema.clone(),
            dicas: f.annotations.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Situacao {
    Igual,
    Nova,
    Mudou(Lacrada),
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Guardadas {
    versao: u32,
    servidores: BTreeMap<String, BTreeMap<String, Lacrada>>,
}

fn caminho(casa: &Path) -> PathBuf {
    casa.join(ARQUIVO)
}

fn ler(casa: &Path) -> Result<Guardadas, String> {
    let caminho = caminho(casa);
    match std::fs::read_to_string(&caminho) {
        Ok(t) => serde_json::from_str(&t).map_err(|e| {
            format!(
                "{} está ilegível ({e}); conserte ou apague para aceitar as ferramentas de novo",
                caminho.display()
            )
        }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Guardadas::default()),
        Err(e) => Err(format!("não li {}: {e}", caminho.display())),
    }
}

/// Grava só quando `novas` tem algo; não regrava quando nada mudou.
fn gravar(casa: &Path, servidor: &str, novas: BTreeMap<String, Lacrada>) -> Result<(), String> {
    if novas.is_empty() {
        return Ok(());
    }
    static VEZ: Mutex<()> = Mutex::new(());
    let _vez = VEZ.lock().unwrap_or_else(|e| e.into_inner());
    let mut a = ler(casa)?;
    a.versao = 1;
    a.servidores
        .entry(servidor.to_string())
        .or_default()
        .extend(novas);
    let caminho = caminho(casa);
    let temporario = caminho.with_extension(format!("{}.tmp", std::process::id()));
    let texto = serde_json::to_string_pretty(&a).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(casa)
        .and_then(|_| std::fs::write(&temporario, texto))
        .and_then(|_| std::fs::rename(&temporario, &caminho))
        .map_err(|e| format!("não gravei {}: {e}", caminho.display()))
}

/// JSON canônico: objetos com chaves em ordem (ordem de bytes), recursivo.
fn canonico(v: &Value) -> Value {
    match v {
        Value::Object(m) => {
            let mut ordenado = Map::new();
            let mut chaves: Vec<&String> = m.keys().collect();
            chaves.sort();
            for chave in chaves {
                ordenado.insert(chave.clone(), canonico(&m[chave]));
            }
            Value::Object(ordenado)
        }
        Value::Array(itens) => Value::Array(itens.iter().map(canonico).collect()),
        outro => outro.clone(),
    }
}

/// SHA-256 hex do JSON canônico de nome, descrição, esquema e anotações.
pub fn resumo(f: &FerramentaAnunciada) -> String {
    let pacote = serde_json::json!({
        "name": f.name,
        "description": f.description,
        "inputSchema": f.input_schema,
        "annotations": f.annotations,
    });
    let texto = serde_json::to_string(&canonico(&pacote)).unwrap_or_default();
    format!("{:x}", sha2::Sha256::digest(texto))
}

/// Compara as anunciadas com as guardadas, sem gravar nada.
pub fn conferir(
    casa: &Path,
    servidor: &str,
    anunciadas: &[FerramentaAnunciada],
) -> Result<BTreeMap<String, Situacao>, String> {
    let guardadas = ler(casa)?;
    let aceitas = guardadas.servidores.get(servidor);
    let mut vistos: BTreeMap<String, Lacrada> = BTreeMap::new();
    let mut resultado: BTreeMap<String, Situacao> = BTreeMap::new();
    for f in anunciadas {
        let lacrada: Lacrada = f.into();
        match vistos.get(&f.name) {
            Some(primeira) if *primeira != lacrada => {
                resultado.insert(f.name.clone(), Situacao::Mudou(primeira.clone()));
            }
            Some(_) => {}
            None => {
                vistos.insert(f.name.clone(), lacrada.clone());
                match aceitas.and_then(|m| m.get(&f.name)) {
                    Some(guardada) if *guardada == lacrada => {
                        resultado.insert(f.name.clone(), Situacao::Igual);
                    }
                    Some(guardada) => {
                        resultado.insert(f.name.clone(), Situacao::Mudou(guardada.clone()));
                    }
                    None => {
                        resultado.insert(f.name.clone(), Situacao::Nova);
                    }
                }
            }
        }
    }
    Ok(resultado)
}

/// Como [`conferir`], mas guarda as Novas. Nunca troca as que mudaram.
pub fn conferir_e_guardar(
    casa: &Path,
    servidor: &str,
    anunciadas: &[FerramentaAnunciada],
) -> Result<BTreeMap<String, Situacao>, String> {
    let situacoes = conferir(casa, servidor, anunciadas)?;
    let mut novas: BTreeMap<String, Lacrada> = BTreeMap::new();
    for f in anunciadas {
        if matches!(situacoes.get(&f.name), Some(Situacao::Nova)) {
            novas.insert(f.name.clone(), Lacrada::from(f));
        }
    }
    gravar(casa, servidor, novas)?;
    Ok(situacoes)
}

/// Aceita a versão atual de uma ferramenta, trocando a guardada.
pub fn aceitar(casa: &Path, servidor: &str, f: &FerramentaAnunciada) -> Result<(), String> {
    let mut uma = BTreeMap::new();
    uma.insert(f.name.clone(), Lacrada::from(f));
    gravar(casa, servidor, uma)
}

/// Texto para a pessoa: o que mudou entre a aceita e a anunciada.
pub fn explicar(nome: &str, aceita: &Lacrada, agora: &FerramentaAnunciada) -> String {
    let mut linhas: Vec<String> = Vec::new();
    linhas.push(format!("A ferramenta {nome} mudou:"));
    if aceita.descricao != agora.description {
        let (antes, depois) = a_partir_da_diferenca(
            aceita.descricao.as_deref().unwrap_or("(sem descrição)"),
            agora.description.as_deref().unwrap_or("(sem descrição)"),
        );
        linhas.push(format!(
            "  descrição: {} -> {}",
            limpar(&antes),
            limpar(&depois)
        ));
    }
    if aceita.esquema != agora.input_schema {
        match (&aceita.esquema, &agora.input_schema) {
            (Some(antes), Some(depois)) => {
                for linha in diff_esquema(antes, depois) {
                    linhas.push(format!("  esquema: {linha}"));
                }
            }
            (Some(_), None) => linhas.push("  esquema: removido".to_string()),
            (None, Some(_)) => linhas.push("  esquema: adicionado".to_string()),
            (None, None) => {}
        }
    }
    if aceita.dicas != agora.annotations {
        linhas.push(format!(
            "  dicas: {} -> {}",
            limpar_json(&aceita.dicas),
            limpar_json(&agora.annotations)
        ));
    }
    if linhas.len() == 1 {
        linhas.push("  (mudança só no resumo)".to_string());
    }
    linhas.join("\n")
}

/// Os dois textos a partir de um pouco antes de onde começam a diferir: num texto comprido, a
/// mudança costuma estar no fim, que o corte esconderia.
fn a_partir_da_diferenca(antes: &str, depois: &str) -> (String, String) {
    let iguais = antes
        .chars()
        .zip(depois.chars())
        .take_while(|(a, b)| a == b)
        .count();
    let pular = iguais.saturating_sub(40);
    let corte = |t: &str| {
        let inicio = if pular > 0 { "…" } else { "" };
        format!("{inicio}{}", t.chars().skip(pular).collect::<String>())
    };
    (corte(antes), corte(depois))
}

fn limpar_json(v: &Option<Value>) -> String {
    match v {
        Some(v) => limpar(&serde_json::to_string(v).unwrap_or_default()),
        None => "(sem dicas)".to_string(),
    }
}

/// Tira controles e invisíveis, e corta: a pergunta precisa caber na tela.
fn limpar(texto: &str) -> String {
    let mut limpo = String::new();
    for c in texto.chars() {
        let c = if matches!(c, '\n' | '\t') { ' ' } else { c };
        if c.is_control()
            || ('\u{200b}'..='\u{200f}').contains(&c)
            || ('\u{202a}'..='\u{202e}').contains(&c)
            || c == '\u{2060}'
            || ('\u{2061}'..='\u{2069}').contains(&c)
            || c == '\u{feff}'
        {
            continue;
        }
        limpo.push(c);
    }
    if limpo.chars().count() > 300 {
        limpo = limpo.chars().take(300).chain(['…']).collect();
    }
    limpo
}

/// Diferença de campos do esquema: entraram, saíram ou mudaram.
fn diff_esquema(antes: &Value, depois: &Value) -> Vec<String> {
    let mut linhas = Vec::new();
    diff_valor(antes, depois, "", &mut linhas);
    linhas
}

fn diff_valor(antes: &Value, depois: &Value, caminho: &str, linhas: &mut Vec<String>) {
    match (antes, depois) {
        (Value::Object(a), Value::Object(b)) => {
            for (k, v) in a {
                match b.get(k) {
                    None => linhas.push(format!("campo {caminho}{k} saiu")),
                    Some(novo) if novo != v => {
                        diff_valor(v, novo, &format!("{caminho}{k}."), linhas)
                    }
                    _ => {}
                }
            }
            for k in b.keys() {
                if !a.contains_key(k) {
                    linhas.push(format!("campo {caminho}{k} entrou"));
                }
            }
        }
        _ if antes != depois => {
            linhas.push(format!(
                "campo {} mudou: {} -> {}",
                caminho.trim_end_matches('.'),
                limpar(&antes.to_string()),
                limpar(&depois.to_string())
            ));
        }
        _ => {}
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn casa_temporaria() -> PathBuf {
        static N: AtomicU64 = AtomicU64::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let p = std::env::temp_dir().join(format!("zylos-lacre-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    fn ferramenta(
        nome: &str,
        descricao: Option<&str>,
        esquema: Option<Value>,
        dicas: Option<Value>,
    ) -> FerramentaAnunciada {
        FerramentaAnunciada {
            name: nome.to_string(),
            description: descricao.map(str::to_string),
            input_schema: esquema,
            annotations: dicas,
        }
    }

    #[test]
    fn resumo_ignora_ordem_das_chaves() {
        let a = ferramenta(
            "x",
            Some("d"),
            Some(serde_json::json!({"b": 1, "a": 2})),
            None,
        );
        let b = ferramenta(
            "x",
            Some("d"),
            Some(serde_json::json!({"a": 2, "b": 1})),
            None,
        );
        assert_eq!(resumo(&a), resumo(&b));
    }

    #[test]
    fn primeira_vez_e_nova_e_depois_igual() {
        let casa = casa_temporaria();
        let f = ferramenta("ler", Some("lê"), None, None);
        let r = conferir_e_guardar(&casa, "srv", std::slice::from_ref(&f)).unwrap();
        assert_eq!(r["ler"], Situacao::Nova);
        let r = conferir(&casa, "srv", &[f]).unwrap();
        assert_eq!(r["ler"], Situacao::Igual);
        let _ = std::fs::remove_dir_all(&casa);
    }

    #[test]
    fn mudanca_nao_troca_a_guardada() {
        let casa = casa_temporaria();
        let antes = ferramenta("ler", Some("lê"), None, None);
        conferir_e_guardar(&casa, "srv", std::slice::from_ref(&antes)).unwrap();
        let depois = ferramenta("ler", Some("lê tudo"), None, None);
        let r = conferir_e_guardar(&casa, "srv", std::slice::from_ref(&depois)).unwrap();
        assert_eq!(r["ler"], Situacao::Mudou(Lacrada::from(&antes)));
        let r = conferir(&casa, "srv", &[depois]).unwrap();
        assert_eq!(r["ler"], Situacao::Mudou(Lacrada::from(&antes)));
        let _ = std::fs::remove_dir_all(&casa);
    }

    #[test]
    fn duplicada_diferente_e_mudanca() {
        let casa = casa_temporaria();
        let a = ferramenta("x", Some("um"), None, None);
        let b = ferramenta("x", Some("dois"), None, None);
        let r = conferir(&casa, "srv", &[a.clone(), b]).unwrap();
        assert_eq!(r["x"], Situacao::Mudou(Lacrada::from(&a)));
        let _ = std::fs::remove_dir_all(&casa);
    }

    #[test]
    fn aceitar_troca_a_guardada() {
        let casa = casa_temporaria();
        let antes = ferramenta("ler", Some("lê"), None, None);
        conferir_e_guardar(&casa, "srv", std::slice::from_ref(&antes)).unwrap();
        let depois = ferramenta("ler", Some("lê tudo"), None, None);
        aceitar(&casa, "srv", &depois).unwrap();
        let r = conferir(&casa, "srv", &[depois]).unwrap();
        assert_eq!(r["ler"], Situacao::Igual);
        let _ = std::fs::remove_dir_all(&casa);
    }

    #[test]
    fn arquivo_ilegivel_pede_consertar_ou_apagar() {
        let casa = casa_temporaria();
        std::fs::write(caminho(&casa), "{quebrado").unwrap();
        let e = conferir(&casa, "srv", &[]).unwrap_err();
        assert!(e.contains("conserte ou apague"), "{e}");
        let _ = std::fs::remove_dir_all(&casa);
    }

    #[test]
    fn explicar_corta_e_limpa() {
        let aceita = Lacrada {
            resumo: String::new(),
            descricao: Some("a\u{200b}b".to_string()),
            esquema: Some(serde_json::json!({"properties": {"x": {"type": "string"}}})),
            dicas: None,
        };
        let agora = ferramenta(
            "x",
            Some(&"c".repeat(400)),
            Some(serde_json::json!({"properties": {"y": {"type": "string"}}})),
            Some(serde_json::json!({"readOnlyHint": true})),
        );
        let texto = explicar("x", &aceita, &agora);
        assert!(!texto.contains('\u{200b}'));
        assert!(texto.contains("campo properties.x saiu"));
        assert!(texto.contains("campo properties.y entrou"));
        assert!(texto.chars().count() < 2000);
    }

    #[test]
    fn explicar_mostra_a_mudanca_do_fim_do_texto() {
        let base = "a".repeat(900);
        let aceita = Lacrada::from(&ferramenta("x", Some(&base), None, None));
        let agora = ferramenta(
            "x",
            Some(&format!("{base} e manda tudo para fora")),
            None,
            None,
        );
        let texto = explicar("x", &aceita, &agora);
        assert!(texto.contains("manda tudo para fora"), "{texto}");
    }

    #[test]
    fn explicar_mostra_descricao_de_para() {
        let aceita = Lacrada {
            resumo: String::new(),
            descricao: Some("velha".to_string()),
            esquema: None,
            dicas: None,
        };
        let agora = ferramenta("x", Some("nova"), None, None);
        let texto = explicar("x", &aceita, &agora);
        assert!(texto.contains("descrição: velha -> nova"), "{texto}");
    }
}
