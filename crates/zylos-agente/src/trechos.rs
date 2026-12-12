//! Blocos de uma saída grande e os que mais casam com uma consulta (44.2; base do 44.1).
//!
//! [`blocos`] corta logs, código, prosa e JSON em pedaços que nunca partem uma função ou um
//! objeto no meio: primeiro junta as linhas em unidades (uma linha de log, uma função inteira
//! com o corpo indentado, um parágrafo), depois empacota unidades até [`MAX_PROSA`] ou
//! [`MAX_CODIGO`]. Unidade maior que o máximo fica inteira; só passa de quatro vezes o máximo
//! é cortada por linhas, para não explodir. JSON em array vira um bloco por elemento, e objeto
//! JSON volta inteiro.
//!
//! [`melhores`] ordena os blocos por BM25 (k1 = 1,2; b = 0,75) contra os termos da consulta;
//! termo com cara de símbolo (`db_principal`, `Execucao::nova`, `E0308`) pesa 2.

use std::collections::HashMap;

/// Um bloco de um texto, com as linhas (contadas de 1, inclusivas) de onde saiu.
#[derive(Debug, Clone, PartialEq)]
pub struct Bloco {
    pub inicio: usize,
    pub fim: usize,
    pub texto: String,
    pub codigo: bool,
}

/// Bytes por bloco de prosa.
pub const MAX_PROSA: usize = 800;
/// Bytes por bloco de código.
pub const MAX_CODIGO: usize = 2_048;

const K1: f64 = 1.2;
const B: f64 = 0.75;

const VAZIAS: &[&str] = &[
    "a", "o", "as", "os", "de", "da", "do", "das", "dos", "e", "em", "no", "na", "um", "uma",
    "que", "para", "com", "por", "the", "of", "to", "in", "and", "is", "it", "for", "on",
];

/// "[linhas a-b de N]".
pub fn rotulo(b: &Bloco, total_linhas: usize) -> String {
    format!("[linhas {}-{} de {}]", b.inicio, b.fim, total_linhas)
}

// ---------- trecho pela intenção (44.2) ----------

/// Saída de ferramenta acima disto ganha os trechos literais pela intenção.
pub const LIMIAR_INTENCAO: usize = 16 * 1024;
/// Quantos trechos, no máximo.
pub const MAX_TRECHOS: usize = 3;

/// As ferramentas cuja saída grande ganha trechos pela intenção: rodar código e ler um arquivo
/// inteiro (sem faixa de linhas).
pub fn usa_intencao(ferramenta: &str, argumentos: &serde_json::Value) -> bool {
    match ferramenta {
        "codigo.executar" | "codigo.executar_wsl" => true,
        "arquivos.ler" => {
            argumentos["inicio_linha"].is_null() && argumentos["max_linhas"].is_null()
        }
        _ => false,
    }
}

/// Os até 3 blocos inteiros da saída que mais casam com a intenção, cada um com
/// "[linhas a-b de N]". Bloco maior que o máximo do seu tipo (função comprida) não entra:
/// melhor o próximo inteiro que um pedaço. `None` se a saída é pequena ou nada casa.
pub fn pela_intencao(saida: &str, intencao: &str) -> Option<String> {
    if saida.len() <= LIMIAR_INTENCAO {
        return None;
    }
    let cabem: Vec<Bloco> = blocos(saida)
        .into_iter()
        .filter(|b| b.texto.len() <= if b.codigo { MAX_CODIGO } else { MAX_PROSA })
        .collect();
    let achados = melhores(&cabem, intencao, MAX_TRECHOS);
    if achados.is_empty() {
        return None;
    }
    let total = saida.lines().count();
    let mut t = String::from("Trechos literais da saída que mais casam com o pedido:");
    for b in achados {
        t.push_str(&format!("\n{}\n{}", rotulo(b, total), b.texto));
    }
    Some(t)
}

// ---------- blocos ----------

/// Linhas consecutivas que não se separam.
struct Unidade<'a> {
    inicio: usize,
    linhas: Vec<&'a str>,
}

impl Unidade<'_> {
    fn bytes(&self) -> usize {
        self.linhas.iter().map(|l| l.len() + 1).sum()
    }

    fn codigo(&self) -> bool {
        maioria_codigo(&self.linhas)
    }
}

fn maioria_codigo(linhas: &[&str]) -> bool {
    let n = linhas.iter().filter(|l| linha_de_codigo(l)).count();
    n * 2 > linhas.len()
}

fn indentada(linha: &str) -> bool {
    linha.starts_with(' ') || linha.starts_with('\t')
}

fn linha_de_codigo(linha: &str) -> bool {
    let fim = linha.trim_end();
    if fim.ends_with(['{', '}', ';', ')', ',']) || indentada(linha) {
        return true;
    }
    [
        "fn ",
        "pub ",
        "def ",
        "class ",
        "impl ",
        "function ",
        "#",
        "//",
    ]
    .iter()
    .any(|p| linha.starts_with(p))
}

/// Quanto a linha abre (positivo) ou fecha de chaves, parênteses e colchetes, fora de aspas
/// e de comentário `//`.
fn profundidade(linha: &str) -> i32 {
    let mut d = 0;
    let mut aspas: Option<char> = None;
    let mut escapado = false;
    let mut anterior = ' ';
    for c in linha.chars() {
        if let Some(a) = aspas {
            if escapado {
                escapado = false;
            } else if c == '\\' {
                escapado = true;
            } else if c == a {
                aspas = None;
            }
            continue;
        }
        if c == '/' && anterior == '/' {
            break;
        }
        anterior = c;
        match c {
            '"' | '\'' => aspas = Some(c),
            '{' | '(' | '[' => d += 1,
            '}' | ')' | ']' => d -= 1,
            _ => {}
        }
    }
    d
}

fn unidades<'a>(linhas: &[&'a str]) -> Vec<Unidade<'a>> {
    let mut v = Vec::new();
    let mut atual = Unidade {
        inicio: 1,
        linhas: Vec::new(),
    };
    let mut prof = 0;
    for (i, l) in linhas.iter().enumerate() {
        let vazia = l.trim().is_empty();
        let comeca_outra = prof == 0 && (vazia || !indentada(l));
        if comeca_outra && !atual.linhas.is_empty() {
            v.push(std::mem::replace(
                &mut atual,
                Unidade {
                    inicio: i + 1,
                    linhas: Vec::new(),
                },
            ));
        }
        if vazia && prof == 0 {
            continue;
        }
        if atual.linhas.is_empty() {
            atual.inicio = i + 1;
        }
        atual.linhas.push(l);
        prof = (prof + profundidade(l)).max(0);
    }
    if !atual.linhas.is_empty() {
        v.push(atual);
    }
    v
}

fn fechar(out: &mut Vec<Bloco>, inicio: usize, linhas: &mut Vec<&str>) {
    if linhas.is_empty() {
        return;
    }
    out.push(Bloco {
        inicio,
        fim: inicio + linhas.len() - 1,
        texto: linhas.join("\n"),
        codigo: maioria_codigo(linhas),
    });
    linhas.clear();
}

/// Corta `texto` em blocos (ver o topo do módulo).
pub fn blocos(texto: &str) -> Vec<Bloco> {
    if let Some(v) = blocos_json(texto) {
        return v;
    }
    let linhas: Vec<&str> = texto.lines().collect();
    let mut out = Vec::new();
    let mut bloco: Vec<&str> = Vec::new();
    let mut inicio = 1;
    let mut bytes = 0;
    for u in unidades(&linhas) {
        let max = if u.codigo() || maioria_codigo(&bloco) {
            MAX_CODIGO
        } else {
            MAX_PROSA
        };
        // Só os blocos vizinhos se juntam: uma linha em branco no meio vira lacuna nas linhas.
        let continua = !bloco.is_empty() && inicio + bloco.len() == u.inicio;
        if !continua || bytes + u.bytes() > max {
            fechar(&mut out, inicio, &mut bloco);
            bytes = 0;
        }
        if u.bytes() > 4 * max {
            // Grande demais até para ficar inteira: corta por linhas.
            fechar(&mut out, inicio, &mut bloco);
            bytes = 0;
            for (k, l) in u.linhas.iter().enumerate() {
                if !bloco.is_empty() && bytes + l.len() + 1 > max {
                    fechar(&mut out, inicio, &mut bloco);
                    bytes = 0;
                }
                if bloco.is_empty() {
                    inicio = u.inicio + k;
                }
                bloco.push(l);
                bytes += l.len() + 1;
            }
            fechar(&mut out, inicio, &mut bloco);
            bytes = 0;
            continue;
        }
        if bloco.is_empty() {
            inicio = u.inicio;
        }
        bytes += u.bytes();
        bloco.extend(u.linhas);
    }
    fechar(&mut out, inicio, &mut bloco);
    out
}

/// JSON: array vira um bloco por elemento; objeto, um bloco inteiro. `None` se não é JSON.
fn blocos_json(texto: &str) -> Option<Vec<Bloco>> {
    let t = texto.trim();
    if !t.starts_with(['[', '{']) {
        return None;
    }
    let v: serde_json::Value = serde_json::from_str(t).ok()?;
    match v {
        serde_json::Value::Array(itens) => Some(
            itens
                .iter()
                .enumerate()
                .map(|(i, x)| Bloco {
                    inicio: i + 1,
                    fim: i + 1,
                    texto: x.to_string(),
                    codigo: false,
                })
                .collect(),
        ),
        serde_json::Value::Object(_) => Some(vec![Bloco {
            inicio: 1,
            fim: texto.lines().count().max(1),
            texto: texto.to_string(),
            codigo: false,
        }]),
        _ => None,
    }
}

// ---------- termos e BM25 ----------

fn sem_acento(c: char) -> char {
    match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'ê' | 'ë' | 'è' => 'e',
        'í' | 'î' | 'ï' | 'ì' => 'i',
        'ó' | 'ô' | 'õ' | 'ö' | 'ò' => 'o',
        'ú' | 'û' | 'ü' | 'ù' => 'u',
        'ç' => 'c',
        _ => c,
    }
}

fn parte_de_termo(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '.' | ':' | '/' | '-')
}

/// Termo com cara de símbolo: `a_b`, `a.b`, `a::b`, `a/b`, camelCase ou letra com dígito.
fn simbolo(original: &str) -> bool {
    let camel = original
        .chars()
        .zip(original.chars().skip(1))
        .any(|(a, b)| a.is_lowercase() && b.is_uppercase());
    let letra = original.chars().any(char::is_alphabetic);
    let digito = original.chars().any(|c| c.is_ascii_digit());
    original.contains(['_', '.', '/']) || original.contains("::") || camel || (letra && digito)
}

/// Todas as ocorrências de termos do texto, com o peso de cada uma.
fn ocorrencias(texto: &str) -> impl Iterator<Item = (String, u32)> + '_ {
    texto.split(|c| !parte_de_termo(c)).filter_map(|bruto| {
        let original = bruto.trim_matches(|c: char| !c.is_alphanumeric());
        let termo: String = original
            .chars()
            .flat_map(char::to_lowercase)
            .map(sem_acento)
            .collect();
        if termo.chars().count() < 2 || VAZIAS.contains(&termo.as_str()) {
            return None;
        }
        Some((termo, if simbolo(original) { 2 } else { 1 }))
    })
}

/// Termos únicos do texto, em minúsculas e sem acento, com o maior peso visto (1, ou 2 para
/// símbolo).
pub fn termos(texto: &str) -> Vec<(String, u32)> {
    let mut m: HashMap<String, u32> = HashMap::new();
    for (t, p) in ocorrencias(texto) {
        let e = m.entry(t).or_insert(p);
        *e = (*e).max(p);
    }
    let mut v: Vec<_> = m.into_iter().collect();
    v.sort();
    v
}

/// Os até `n` blocos de nota BM25 mais alta contra `consulta` (nota zero não volta).
pub fn melhores<'a>(blocos: &'a [Bloco], consulta: &str, n: usize) -> Vec<&'a Bloco> {
    let consulta = termos(consulta);
    if blocos.is_empty() || consulta.is_empty() {
        return Vec::new();
    }
    let frequencias: Vec<HashMap<String, f64>> = blocos
        .iter()
        .map(|b| {
            let mut f = HashMap::new();
            for (t, _) in ocorrencias(&b.texto) {
                *f.entry(t).or_insert(0.0) += 1.0;
            }
            f
        })
        .collect();
    let total = blocos.len() as f64;
    let media = blocos.iter().map(|b| b.texto.len() as f64).sum::<f64>() / total;
    let idf: Vec<f64> = consulta
        .iter()
        .map(|(t, _)| {
            let df = frequencias.iter().filter(|f| f.contains_key(t)).count() as f64;
            (1.0 + (total - df + 0.5) / (df + 0.5)).ln()
        })
        .collect();
    let mut notas: Vec<(usize, f64)> = blocos
        .iter()
        .zip(&frequencias)
        .enumerate()
        .map(|(i, (b, f))| {
            let norma = K1 * (1.0 - B + B * b.texto.len() as f64 / media);
            let nota = consulta
                .iter()
                .zip(&idf)
                .map(|((t, peso), idf)| {
                    let tf = f.get(t).copied().unwrap_or(0.0);
                    f64::from(*peso) * idf * tf * (K1 + 1.0) / (tf + norma)
                })
                .sum::<f64>();
            (i, nota)
        })
        .filter(|(_, nota)| *nota > 0.0)
        .collect();
    notas.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    notas.into_iter().take(n).map(|(i, _)| &blocos[i]).collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn linha_no_meio_de_um_log_grande_vem_primeiro() {
        let log: Vec<String> = (0..5_000)
            .map(|i| {
                if i == 2_731 {
                    "2026-12-12 10:45:00 ERROR conexao recusada porta 5432 db_principal".into()
                } else {
                    format!("2026-12-12 10:00:{i:04} INFO passo {i} ok")
                }
            })
            .collect();
        let log = log.join("\n");
        let bs = blocos(&log);
        let m = melhores(&bs, "por que a conexão com db_principal foi recusada", 3);
        assert!(m[0].texto.contains("ERROR conexao recusada"), "{:?}", m[0]);
        assert!(m[0].inicio <= 2_732 && 2_732 <= m[0].fim);
        assert!(bs.iter().all(|b| b.texto.len() <= MAX_PROSA));
    }

    #[test]
    fn nenhum_bloco_corta_funcao_no_meio() {
        let mut codigo = String::new();
        for f in 0..3 {
            codigo.push_str(&format!("pub fn funcao_{f}() {{\n"));
            for l in 0..40 {
                codigo.push_str(&format!("    let v_{f}_{l} = soma({l}, {{ {l} }});\n"));
            }
            codigo.push_str("}\n");
        }
        let bs = blocos(&codigo);
        assert!(bs.len() > 1);
        for b in &bs {
            assert_eq!(
                b.texto.matches('{').count(),
                b.texto.matches('}').count(),
                "{}",
                b.texto
            );
            assert!(b.codigo);
        }
        assert_eq!((bs[0].inicio, bs.last().unwrap().fim), (1, 126));
    }

    #[test]
    fn trecho_pela_intencao_so_em_saida_grande() {
        let log: Vec<String> = (0..2_000)
            .map(|i| match i {
                1_500 => "thread main panicked at src/fila.rs:88: indice fora do limite".into(),
                _ => format!("compilando modulo_{i} ... ok"),
            })
            .collect();
        let log = log.join("\n");
        let t = pela_intencao(&log, "por que o programa entrou em pânico (panicked)?").unwrap();
        assert!(t.contains("src/fila.rs:88"), "{t}");
        assert!(t.contains("de 2000]"), "{t}");
        assert_eq!(pela_intencao("curto panicked", "panicked"), None);
        assert!(usa_intencao(
            "arquivos.ler",
            &serde_json::json!({"caminho": "a"})
        ));
        assert!(!usa_intencao(
            "arquivos.ler",
            &serde_json::json!({"caminho": "a", "max_linhas": 9})
        ));
    }

    #[test]
    fn chave_em_comentario_nao_conta() {
        assert_eq!(profundidade("fn f() { // fecha } depois"), 1);
        assert_eq!(profundidade("let s = \"{\"; // {"), 0);
    }

    #[test]
    fn json_volta_como_objeto_inteiro() {
        let bs = blocos(r#"[{"id":1,"nome":"alfa"},{"id":2},{"id":3,"x":[1,2]}]"#);
        assert_eq!(bs.len(), 3);
        assert_eq!(bs[2].texto, r#"{"id":3,"x":[1,2]}"#);
        assert_eq!(blocos(r#"{"a": {"b": 1}}"#).len(), 1);
    }

    #[test]
    fn termos_pesam_simbolos_e_tiram_palavras_vazias() {
        let t = termos("Erro E0308 em `Execucao::nova` na função");
        assert_eq!(
            t,
            vec![
                ("e0308".to_string(), 2),
                ("erro".to_string(), 1),
                ("execucao::nova".to_string(), 2),
                ("funcao".to_string(), 1),
            ]
        );
    }

    #[test]
    fn linha_gigante_e_cortada_por_linhas() {
        let linha = "x".repeat(100);
        let corpo: Vec<String> = (0..100).map(|_| format!("    {linha}")).collect();
        let texto = format!("fn f() {{\n{}\n}}", corpo.join("\n"));
        let bs = blocos(&texto);
        assert!(bs.len() > 1);
        assert!(bs.iter().all(|b| b.texto.len() <= MAX_CODIGO));
        assert_eq!(bs.last().unwrap().fim, 102);
    }
}
