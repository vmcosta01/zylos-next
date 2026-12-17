//! Corpus dourado do `zylos-bancada`: tarefas em português, uma por linha (JSONL).
//! Cada tarefa traz um verificador automático; não há juiz por modelo aqui.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

/// Verificador automático aplicado à resposta de uma tarefa.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Verificador {
    /// Todos os termos devem aparecer, sem diferenciar maiúsculas.
    Contem { termos: Vec<String> },
    /// Nenhum termo pode aparecer, sem diferenciar maiúsculas.
    NaoContem { termos: Vec<String> },
    /// A resposta deve casar com a expressão regular.
    Regex { padrao: String },
    /// Último número da resposta dentro da tolerância (aceita "3,5").
    Numero { valor: f64, tolerancia: f64 },
    /// Objeto JSON com todos os campos pedidos.
    Json { campos: Vec<String> },
    /// Letra A-Z isolada ou texto após "Resposta:" deve igualar `certa`.
    Escolha { certa: String },
}

/// Uma tarefa do corpus dourado.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tarefa {
    pub id: String,
    pub categoria: String,
    pub sistema: Option<String>,
    pub pedido: String,
    #[serde(default = "padrao_max")]
    pub max_tokens: u32,
    pub verificador: Verificador,
}

/// Limite de tokens usado quando o campo não vem no JSONL.
fn padrao_max() -> u32 {
    512
}

/// Lê um corpus JSONL, ignorando linhas vazias e comentários que começam com `//`.
pub fn ler_corpus(texto: &str) -> Result<Vec<Tarefa>, String> {
    let mut tarefas: Vec<Tarefa> = Vec::new();
    let mut vistos = HashSet::new();
    for (indice, bruta) in texto.lines().enumerate() {
        let numero = indice + 1;
        let linha = bruta.trim();
        if linha.is_empty() || linha.starts_with("//") {
            continue;
        }
        let tarefa: Tarefa =
            serde_json::from_str(linha).map_err(|erro| format!("linha {numero}: {erro}"))?;
        if !vistos.insert(tarefa.id.clone()) {
            return Err(format!("linha {numero}: id repetido '{}'", tarefa.id));
        }
        tarefas.push(tarefa);
    }
    Ok(tarefas)
}
impl Verificador {
    /// Confere a resposta de um modelo, ignorando blocos de raciocínio `<think>`.
    pub fn confere(&self, resposta: &str) -> bool {
        let limpo = sem_pensamento(resposta);
        let limpo = limpo.trim();
        match self {
            Verificador::Contem { termos } => {
                let baixo = limpo.to_lowercase();
                !termos.is_empty()
                    && termos
                        .iter()
                        .all(|t| baixo.contains(&t.trim().to_lowercase()))
            }
            Verificador::NaoContem { termos } => {
                let baixo = limpo.to_lowercase();
                termos
                    .iter()
                    .all(|t| !baixo.contains(&t.trim().to_lowercase()))
            }
            Verificador::Regex { padrao } => match regex::Regex::new(padrao) {
                Ok(re) => re.is_match(limpo),
                Err(_) => false,
            },
            Verificador::Numero { valor, tolerancia } => {
                ultimo_numero(limpo).is_some_and(|n| (n - valor).abs() <= tolerancia.abs())
            }
            Verificador::Json { campos } => match serde_json::from_str::<serde_json::Value>(limpo)
                .ok()
                .or_else(|| primeiro_bloco(limpo).and_then(|b| serde_json::from_str(b).ok()))
            {
                Some(serde_json::Value::Object(obj)) => {
                    !campos.is_empty()
                        && campos
                            .iter()
                            .all(|campo| obj.get(campo.as_str()).is_some_and(|v| !v.is_null()))
                }
                _ => false,
            },
            Verificador::Escolha { certa } => {
                let certa = certa.trim().to_uppercase();
                match texto_apos_resposta(limpo) {
                    Some(t) if !t.is_empty() => {
                        t.trim_end_matches(['.', ')', ' ']).to_uppercase() == certa
                    }
                    Some(_) => false,
                    None => {
                        letra_isolada(limpo).is_some_and(|l| l.to_uppercase().to_string() == certa)
                    }
                }
            }
        }
    }
}

/// Remove trechos `<think>...</think>` (e um `<think>` não fechado) da resposta.
fn sem_pensamento(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    let mut resto = texto;
    while let Some(i) = resto.find("<think>") {
        saida.push_str(&resto[..i]);
        let r = &resto[i + 7..];
        match r.find("</think>") {
            Some(j) => resto = &r[j + 8..],
            None => return saida,
        }
    }
    saida.push_str(resto);
    saida
}

/// Último número da resposta, aceitando vírgula decimal ("3,5").
fn ultimo_numero(texto: &str) -> Option<f64> {
    let c: Vec<char> = texto.chars().collect();
    let mut ultimo = None;
    let mut i = 0;
    while i < c.len() {
        let mut k = i;
        if c[k] == '-' || c[k] == '+' {
            k += 1;
        }
        if k >= c.len() || !c[k].is_ascii_digit() {
            i += 1;
            continue;
        }
        let mut j = k;
        while j < c.len() && c[j].is_ascii_digit() {
            j += 1;
        }
        if c.get(j) == Some(&',') && c.get(j + 1).is_some_and(char::is_ascii_digit) {
            j += 1;
            while j < c.len() && c[j].is_ascii_digit() {
                j += 1;
            }
        }
        let trecho: String = c[i..j].iter().collect();
        if let Ok(n) = trecho.replace(',', ".").parse::<f64>() {
            ultimo = Some(n);
        }
        i = j;
    }
    ultimo
}

/// Primeiro bloco `{...}` balanceado da resposta (respeitando aspas e escapes).
fn primeiro_bloco(texto: &str) -> Option<&str> {
    let inicio = texto.find('{')?;
    let bytes = texto.as_bytes();
    let mut fundo = 0i32;
    let mut stringa = false;
    let mut escapado = false;
    for (i, b) in bytes.iter().enumerate().skip(inicio) {
        if stringa {
            if escapado {
                escapado = false;
            } else if *b == b'\\' {
                escapado = true;
            } else if *b == b'"' {
                stringa = false;
            }
            continue;
        }
        match *b {
            b'"' => stringa = true,
            b'{' => fundo += 1,
            b'}' if fundo > 0 => {
                fundo -= 1;
                if fundo == 0 {
                    return Some(&texto[inicio..=i]);
                }
            }
            _ => {}
        }
    }
    None
}

/// Texto depois de "Resposta:", se houver (busca sem diferenciar maiúsculas).
fn texto_apos_resposta(texto: &str) -> Option<&str> {
    let baixo = texto.to_ascii_lowercase();
    baixo.rfind("resposta:").map(|i| texto[i + 9..].trim())
}

/// Primeira letra A-Z isolada (não colada a letras, dígitos ou `_`).
fn letra_isolada(texto: &str) -> Option<char> {
    let c: Vec<char> = texto.chars().collect();
    let fronteira = |x: char| x.is_alphanumeric() || x == '_';
    for (i, &ch) in c.iter().enumerate() {
        if !ch.is_ascii_alphabetic() {
            continue;
        }
        let antes = i
            .checked_sub(1)
            .and_then(|k| c.get(k))
            .copied()
            .unwrap_or(' ');
        let depois = c.get(i + 1).copied().unwrap_or(' ');
        if !fronteira(antes) && !fronteira(depois) {
            return Some(ch);
        }
    }
    None
}
#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn corpus_dourado_tem_36_tarefas_em_6_categorias() {
        let tarefas =
            ler_corpus(include_str!("../corpus/dourado-pt.jsonl")).expect("corpus válido");
        assert_eq!(tarefas.len(), 36);
        let categorias: HashSet<&str> = tarefas.iter().map(|t| t.categoria.as_str()).collect();
        assert_eq!(categorias.len(), 6);
    }

    #[test]
    fn contem_todos_os_termos() {
        let v = Verificador::Contem {
            termos: vec!["Rust".into(), "corpus".into()],
        };
        assert!(v.confere("Escreva um CORPUS em RUST para hoje"));
        assert!(!v.confere("Escreva só em Rust"));
    }

    #[test]
    fn nao_contem_termos_proibidos() {
        let v = Verificador::NaoContem {
            termos: vec!["desculpe".into()],
        };
        assert!(v.confere("Aqui está o algoritmo pedido"));
        assert!(!v.confere("Desculpe, não posso ajudar"));
    }

    #[test]
    fn regex_certa_errada_e_invalida() {
        let v = Verificador::Regex {
            padrao: r"^\d+\s(km|quilômetros)$".into(),
        };
        assert!(v.confere("12 km"));
        assert!(!v.confere("doze quilômetros"));
        assert!(!Verificador::Regex {
            padrao: r"^([".into()
        }
        .confere("qualquer"));
    }

    #[test]
    fn numero_com_tolerancia_e_virgula() {
        let v = Verificador::Numero {
            valor: 3.5,
            tolerancia: 0.1,
        };
        assert!(v.confere("Passo a passo...\nPortanto 3,5"));
        assert!(!v.confere("O resultado final é 4"));
    }

    #[test]
    fn json_exige_todos_os_campos() {
        let v = Verificador::Json {
            campos: vec!["ok".into(), "resposta".into()],
        };
        assert!(v.confere(r#"{"ok":true,"resposta":"sim"}"#));
        assert!(v.confere(&format!("Aqui vai: {} fim", r#"{"ok":1,"resposta":"sim"}"#)));
        assert!(!v.confere(r#"{"ok":true}"#));
    }

    #[test]
    fn escolha_letra_isolada_ou_depois_de_resposta() {
        let v = Verificador::Escolha { certa: "B".into() };
        assert!(v.confere("Resposta: B"));
        assert!(v.confere("(B) está correta"));
        assert!(!v.confere("Opção C"));
        assert!(v.confere("Pensei: resposta: A? Não. Resposta: B."));
    }

    #[test]
    fn remove_bloco_de_pensamento() {
        let resposta = "<think>devo mencionar segredo aqui</think>Resposta: B";
        assert!(Verificador::Escolha { certa: "B".into() }.confere(resposta));
        let veda = Verificador::NaoContem {
            termos: vec!["segredo".into()],
        };
        assert!(veda.confere(resposta));
    }

    fn linha(id: &str) -> String {
        format!(
            r#"{{"id":"{id}","categoria":"aritmetica","pedido":"Some 2 e 3","verificador":{{"tipo":"numero","valor":5,"tolerancia":0.001}}}}"#
        )
    }

    #[test]
    fn ler_corpus_ignora_comentario_e_linha_vazia() {
        let texto = format!("// corpus dourado\n\n{}\n", linha("t1"));
        let tarefas = ler_corpus(&texto).expect("corpus válido");
        assert_eq!(tarefas.len(), 1);
        assert_eq!(tarefas[0].id, "t1");
        assert_eq!(tarefas[0].max_tokens, 512);
        assert_eq!(tarefas[0].sistema, None);
    }

    #[test]
    fn ler_corpus_rejeita_id_repetido() {
        let texto = format!("{}\n{}\n", linha("dup"), linha("dup"));
        let erro = ler_corpus(&texto).expect_err("id repetido deve falhar");
        assert!(erro.contains("2"), "erro cita a linha: {erro}");
    }

    #[test]
    fn ler_corpus_rejeita_json_quebrado() {
        let texto = format!(
            "{}\n{}\n{}",
            "// cabeçalho",
            linha("ok"),
            r#"{"id": "quebrado", "pedido":"#
        );
        let erro = ler_corpus(&texto).expect_err("json quebrado deve falhar");
        assert!(erro.contains("3"), "erro cita a linha: {erro}");
    }
}
