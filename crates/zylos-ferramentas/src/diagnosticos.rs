//! Junta diagnósticos repetidos de compiladores e linters.

use std::collections::HashMap;
use std::sync::OnceLock;

use regex::Regex;

/// Junta diagnósticos repetidos de um build: os iguais (mesmo nível, código e mensagem)
/// ficam só na primeira ocorrência, e logo depois uma linha com os outros lugares.
/// Devolve `None` se não há repetição.
pub fn juntar(texto: &str) -> Option<String> {
    let blocos = blocos_de(texto);
    let mut lugares: HashMap<&str, Vec<&str>> = HashMap::new();
    for b in &blocos {
        if let Bloco::Diagnostico { chave, lugar, .. } = b {
            lugares.entry(chave).or_default().push(lugar);
        }
    }
    if lugares.values().all(|l| l.len() == 1) {
        return None;
    }
    let mut saida: Vec<String> = Vec::new();
    let mut pulou = false;
    for b in &blocos {
        match b {
            // A linha em branco que separava um bloco retirado sai junto com ele.
            Bloco::Texto(l) if l.is_empty() && pulou => pulou = false,
            Bloco::Texto(l) => {
                pulou = false;
                saida.push(l.clone());
            }
            Bloco::Diagnostico { linhas, chave, .. } => {
                // A primeira ocorrência leva os lugares; as outras já não acham nada.
                let Some(onde) = lugares.remove(chave.as_str()) else {
                    // Diagnóstico de uma linha não tem linha em branco própria.
                    pulou = linhas.len() > 1;
                    continue;
                };
                pulou = false;
                saida.extend(linhas.iter().cloned());
                let outros = &onde[1..];
                if !outros.is_empty() {
                    let vezes = if outros.len() == 1 { "vez" } else { "vezes" };
                    saida.push(format!(
                        "[o mesmo diagnóstico mais {} {vezes}, em: {}]",
                        outros.len(),
                        outros.join(", ")
                    ));
                }
            }
        }
    }
    Some(saida.join("\n"))
}

enum Bloco {
    Texto(String),
    Diagnostico {
        linhas: Vec<String>,
        chave: String,
        lugar: String,
    },
}

/// Divide o texto em linhas soltas e diagnósticos (blocos do rustc ou linha única).
fn blocos_de(texto: &str) -> Vec<Bloco> {
    let linhas: Vec<&str> = texto.split('\n').collect();
    let mut blocos = Vec::new();
    let mut i = 0;
    while i < linhas.len() {
        let linha = linhas[i];
        if let Some((chave, lugar)) = diagnostico_de_linha(linha) {
            blocos.push(Bloco::Diagnostico {
                linhas: vec![linha.to_string()],
                chave,
                lugar,
            });
            i += 1;
        } else if let Some((chave, lugar, fim)) = bloco_rustc(&linhas, i) {
            blocos.push(Bloco::Diagnostico {
                linhas: linhas[i..fim].iter().map(|l| l.to_string()).collect(),
                chave,
                lugar,
            });
            i = fim;
        } else {
            blocos.push(Bloco::Texto(linha.to_string()));
            i += 1;
        }
    }
    blocos
}

/// Bloco do rustc começando em `i`: cabeçalho na coluna 0 e um `-->`; vai
/// até onde o corpo acaba. `None` se não é bloco ou não tem `-->` (resumo).
fn bloco_rustc(linhas: &[&str], i: usize) -> Option<(String, String, usize)> {
    let cabecalho = linhas[i];
    if !comeca_bloco(cabecalho) {
        return None;
    }
    let mut fim = i + 1;
    while fim < linhas.len() && continua_bloco(linhas[fim]) {
        fim += 1;
    }
    let mut lugar: Option<String> = None;
    let mut chave = String::new();
    for linha in &linhas[i..fim] {
        // Só o primeiro `-->`: os outros são de notas.
        if lugar.is_none() {
            lugar = lugar_de(linha).map(str::to_string);
        }
        let nota = linha.trim_start();
        if ["= note:", "= help:", "help:"]
            .iter()
            .any(|p| nota.starts_with(p))
        {
            chave.push_str(&normalizar(linha));
            chave.push('\n');
        }
    }
    let lugar = lugar?;
    chave.insert_str(0, &normalizar(cabecalho));
    Some((chave, lugar, fim))
}

fn comeca_bloco(linha: &str) -> bool {
    ["error: ", "error[", "warning: ", "warning["]
        .iter()
        .any(|p| linha.starts_with(p))
}

/// O corpo do bloco é recuado, numerado (`10 | ...`) ou uma nota; texto solto depois dele não é.
fn continua_bloco(linha: &str) -> bool {
    linha.starts_with(|c: char| c.is_whitespace() || c.is_ascii_digit() || c == '.')
        || linha.starts_with("help:")
        || linha.starts_with("note:")
}

/// O lugar de uma linha `--> caminho:linha:coluna`.
fn lugar_de(linha: &str) -> Option<&str> {
    let resto = linha.trim_start().strip_prefix("-->")?;
    let resto = resto.trim();
    Some(resto)
}

/// Diagnóstico de uma linha só (gcc/clang, eslint, tsc): `caminho:linha:coluna: error: msg` ou
/// `caminho(linha,coluna): error TS2322: msg`. Devolve (chave, lugar).
fn diagnostico_de_linha(linha: &str) -> Option<(String, String)> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r"^(\S.*?(?::\d+(?::\d+)?|\(\d+,\d+\))): ((?:fatal )?(?:error|warning)\b.*)$")
            .expect("regex fixa")
    });
    let c = re.captures(linha)?;
    Some((normalizar(&c[2]), c[1].to_string()))
}

fn normalizar(texto: &str) -> String {
    texto.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn tres_avisos_iguais_viram_um() {
        let texto = "warning: variável `x` não usada\n --> a.rs:10:5\n\nwarning: variável `x` não usada\n --> b.rs:3:1\n\nwarning: variável `x` não usada\n --> c.rs:7:2\n";
        let juntado = juntar(texto).expect("deve juntar");
        assert_eq!(
            juntado,
            "warning: variável `x` não usada\n --> a.rs:10:5\n[o mesmo diagnóstico mais 2 vezes, em: b.rs:3:1, c.rs:7:2]\n"
        );
    }

    #[test]
    fn nomes_diferentes_nao_se_juntam() {
        let texto = "warning: variável `x` não usada\n --> a.rs:10:5\n\nwarning: variável `y` não usada\n --> b.rs:3:1\n";
        assert_eq!(juntar(texto), None);
    }

    #[test]
    fn tsc_e_gcc_de_uma_linha() {
        let texto = "src/a.ts(10,5): error TS2322: tipo errado\nsrc/b.ts(3,1): error TS2322: tipo errado\nsrc/c.c:10:5: error: tipo errado\nsrc/d.c:3:1: error: tipo errado\n";
        let juntado = juntar(texto).expect("deve juntar");
        assert_eq!(
            juntado,
            "src/a.ts(10,5): error TS2322: tipo errado\n[o mesmo diagnóstico mais 1 vez, em: src/b.ts(3,1)]\nsrc/c.c:10:5: error: tipo errado\n[o mesmo diagnóstico mais 1 vez, em: src/d.c:3:1]\n"
        );
    }

    #[test]
    fn sem_repeticao_devolve_none() {
        let texto = "compilando...\nerror: algo falhou\n";
        assert_eq!(juntar(texto), None);
    }

    #[test]
    fn o_que_esta_em_volta_nao_muda() {
        let texto = "antes\nwarning: variável `x` não usada\n --> a.rs:10:5\n\ndepois\nwarning: variável `x` não usada\n --> b.rs:3:1\nfim\n";
        let juntado = juntar(texto).expect("deve juntar");
        assert_eq!(
            juntado,
            "antes\nwarning: variável `x` não usada\n --> a.rs:10:5\n[o mesmo diagnóstico mais 1 vez, em: b.rs:3:1]\n\ndepois\nfim\n"
        );
    }
}
