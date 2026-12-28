//! `variaveis`: toda `ZYLOS_...` de produção está no registro ou na lista de fora da tela.

use std::collections::BTreeSet;
use std::path::Path;

use anyhow::{bail, Context, Result};

const REGISTRO: &str = "apps/zylos-gateway/recursos.toml";
const LISTA: &str = "docs/deriva/variaveis-fora-da-tela.txt";
const CLASSIFICAR: &str = "CLASSIFICAR";

/// Variáveis achadas no código, com o arquivo e a linha de cada uma.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Achada {
    caminho: String,
    linha: usize,
    nome: String,
}

/// Uma linha da lista de fora da tela.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Entrada {
    nome: String,
    motivo: String,
}

/// Variáveis do registro: `variavel` e `precisa` (com `A|B`) de cada `[[recurso]]`.
fn do_registro(texto: &str) -> Result<BTreeSet<String>> {
    let toml: toml::Table = texto.parse().with_context(|| format!("ler {REGISTRO}"))?;
    let recursos = toml
        .get("recurso")
        .and_then(|r| r.as_array())
        .with_context(|| format!("{REGISTRO} sem [[recurso]]"))?;
    let mut nomes = BTreeSet::new();
    for r in recursos {
        if let Some(variavel) = r.get("variavel").and_then(|v| v.as_str()) {
            nomes.insert(variavel.to_string());
        }
        if let Some(precisa) = r.get("precisa").and_then(|p| p.as_array()) {
            for item in precisa.iter().filter_map(|v| v.as_str()) {
                nomes.extend(item.split('|').map(String::from));
            }
        }
    }
    Ok(nomes)
}

/// Nomes de variáveis em texto entre aspas, fora de comentários de linha e de
/// módulos de teste (`#[cfg(test)]` seguido de `mod`).
fn nomes_no_texto(texto: &str) -> Vec<(usize, String)> {
    let mut achadas = Vec::new();
    let mut em_teste = false;
    let mut linhas = (1..).zip(texto.lines()).peekable();
    while let Some((n, linha)) = linhas.next() {
        if em_teste {
            em_teste = linha != "}";
            continue;
        }
        if linha.starts_with("#[cfg(test)]") {
            em_teste = linhas
                .peek()
                .is_some_and(|(_, l)| l.starts_with("mod ") && l.trim_end().ends_with('{'));
            continue;
        }
        for trecho in entre_aspas(linha) {
            if eh_variavel(trecho) {
                achadas.push((n, trecho.to_string()));
            }
        }
    }
    achadas
}

/// O que está entre aspas na linha, até um `//` de comentário (o de uma URL não conta).
fn entre_aspas(linha: &str) -> Vec<&str> {
    let bytes = linha.as_bytes();
    let (mut trechos, mut aberto, mut i) = (Vec::new(), None, 0);
    while i < bytes.len() {
        match (bytes[i], aberto) {
            (b'\\', _) => i += 1,
            (b'"', None) => aberto = Some(i + 1),
            (b'"', Some(inicio)) => {
                trechos.push(&linha[inicio..i]);
                aberto = None;
            }
            (b'\'', None) if bytes[i..].starts_with(b"'\"'") => i += 2,
            (b'/', None) if bytes.get(i + 1) == Some(&b'/') => break,
            _ => {}
        }
        i += 1;
    }
    trechos
}

fn eh_variavel(trecho: &str) -> bool {
    trecho.starts_with("ZYLOS_")
        && trecho.len() > "ZYLOS_".len()
        && trecho
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

/// Compara as variáveis achadas com o registro e a lista. Devolve os
/// problemas, um por linha, prontos para imprimir.
fn conferir(achadas: &[Achada], registro: &BTreeSet<String>, lista: &[Entrada]) -> Vec<String> {
    let mut problemas = Vec::new();
    let mut vistos = BTreeSet::new();
    for achada in achadas {
        if !vistos.insert(&achada.nome)
            || registro.contains(&achada.nome)
            || lista.iter().any(|e| e.nome == achada.nome)
        {
            continue;
        }
        problemas.push(format!(
            "{}:{}: {} não está no registro nem na lista: adicione-a em {REGISTRO} ou em {LISTA} com um motivo curto",
            achada.caminho, achada.linha, achada.nome
        ));
    }
    for entrada in lista {
        if !achadas.iter().any(|a| a.nome == entrada.nome) {
            problemas.push(format!(
                "linha obsoleta em {LISTA}: {} já não existe no código: remova-a ou atualize o código",
                entrada.nome
            ));
        }
        if registro.contains(&entrada.nome) {
            problemas.push(format!(
                "{} está no registro e na lista: deixe-a só em {REGISTRO}",
                entrada.nome
            ));
        }
        if entrada.motivo == CLASSIFICAR {
            problemas.push(format!(
                "{} tem motivo CLASSIFICAR em {LISTA}: classifique-a no registro ou escreva o motivo",
                entrada.nome
            ));
        }
    }
    problemas
}

fn eh_ignorado(caminho: &str) -> bool {
    caminho
        .split('/')
        .any(|p| ["tests", "examples", "benches", "e2e", "navegador"].contains(&p))
}

fn ler_lista(texto: &str) -> Result<Vec<Entrada>> {
    let mut entradas = Vec::new();
    let mut vistos = BTreeSet::new();
    for (n, linha) in (1..).zip(texto.lines()) {
        let linha = linha.trim();
        if linha.is_empty() || linha.starts_with('#') {
            continue;
        }
        let Some((nome, motivo)) = linha.split_once(' ').filter(|(n, _)| eh_variavel(n)) else {
            bail!("{LISTA}:{n}: escreva `ZYLOS_NOME motivo`: {linha}");
        };
        if !vistos.insert(nome.to_string()) {
            bail!("{LISTA}:{n}: linha repetida: {linha}");
        }
        entradas.push(Entrada {
            nome: nome.to_string(),
            motivo: motivo.to_string(),
        });
    }
    Ok(entradas)
}

fn varrer(raiz: &Path) -> Result<Vec<Achada>> {
    let saida = std::process::Command::new("git")
        .args(["ls-files", "-z", "--", "apps/*.rs", "crates/*.rs"])
        .current_dir(raiz)
        .output()
        .context("rodar git ls-files")?;
    if !saida.status.success() {
        bail!(
            "git ls-files falhou:\n{}",
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    let mut achadas = Vec::new();
    for caminho in String::from_utf8_lossy(&saida.stdout).split('\0') {
        if caminho.is_empty() || eh_ignorado(caminho) {
            continue;
        }
        let texto = std::fs::read_to_string(raiz.join(caminho))
            .with_context(|| format!("ler {caminho}"))?;
        for (linha, nome) in nomes_no_texto(&texto) {
            achadas.push(Achada {
                caminho: caminho.to_string(),
                linha,
                nome,
            });
        }
    }
    achadas.sort();
    Ok(achadas)
}

/// A lista refeita: tira o que sumiu, acrescenta o que falta e guarda os motivos já escritos.
fn refazer(achadas: &[Achada], registro: &BTreeSet<String>, lista: &[Entrada]) -> String {
    let nomes: BTreeSet<&String> = achadas.iter().map(|a| &a.nome).collect();
    let mut texto = String::from(
        "# Variáveis ZYLOS_ que não são recurso desligado de fábrica (90.5): NOME motivo.\n\
         # Recurso que nasce desligado vai em apps/zylos-gateway/recursos.toml, para aparecer na tela.\n",
    );
    for nome in nomes.into_iter().filter(|n| !registro.contains(*n)) {
        let motivo = lista
            .iter()
            .find(|e| &e.nome == nome)
            .map_or(CLASSIFICAR, |e| e.motivo.as_str());
        texto.push_str(&format!("{nome} {motivo}\n"));
    }
    texto
}

pub fn rodar(mut args: Vec<String>) -> Result<()> {
    let base = crate::chave(&mut args, "--base");
    if let Some(a) = args.first() {
        bail!("argumento desconhecido: {a}");
    }
    let raiz = crate::raiz();
    let achadas = varrer(&raiz)?;
    let ler = |p: &str| std::fs::read_to_string(raiz.join(p)).with_context(|| format!("ler {p}"));
    let registro = do_registro(&ler(REGISTRO)?)?;
    let lista = ler_lista(&ler(LISTA)?)?;
    if base {
        std::fs::write(raiz.join(LISTA), refazer(&achadas, &registro, &lista))
            .with_context(|| format!("gravar {LISTA}"))?;
        println!("variaveis: {LISTA} gravado; troque cada {CLASSIFICAR} pelo motivo");
        return Ok(());
    }
    let problemas = conferir(&achadas, &registro, &lista);
    if problemas.is_empty() {
        println!(
            "variaveis: ok ({} no registro, {} na lista)",
            registro.len(),
            lista.len()
        );
        return Ok(());
    }
    bail!(
        "variaveis: {} problema(s)\n{}",
        problemas.len(),
        problemas.join("\n")
    )
}

#[cfg(test)]
mod testes {
    use super::*;

    fn achada(nome: &str) -> Achada {
        Achada {
            caminho: "apps/x/src/lib.rs".to_string(),
            linha: 1,
            nome: nome.to_string(),
        }
    }

    #[test]
    fn variavel_nova_reprova() {
        let achadas = vec![achada("ZYLOS_NOVA")];
        let registro = BTreeSet::new();
        let lista: Vec<Entrada> = Vec::new();
        let problemas = conferir(&achadas, &registro, &lista);
        assert_eq!(problemas.len(), 1);
        assert!(problemas[0].contains("ZYLOS_NOVA"));
    }

    #[test]
    fn no_registro_passa() {
        let achadas = vec![achada("ZYLOS_LISTEN")];
        let mut registro = BTreeSet::new();
        registro.insert("ZYLOS_LISTEN".to_string());
        let lista: Vec<Entrada> = Vec::new();
        assert!(conferir(&achadas, &registro, &lista).is_empty());
    }

    #[test]
    fn na_lista_com_motivo_passa() {
        let achadas = vec![achada("ZYLOS_LISTEN")];
        let registro = BTreeSet::new();
        let lista = vec![Entrada {
            nome: "ZYLOS_LISTEN".to_string(),
            motivo: "endereço em que o gateway atende".to_string(),
        }];
        assert!(conferir(&achadas, &registro, &lista).is_empty());
    }

    #[test]
    fn em_modulo_de_teste_nao_conta() {
        let texto = "let _ = env::var(\"ZYLOS_FORA\");\n#[cfg(test)]\nmod testes {\n fn t() { let _ = env::var(\"ZYLOS_DENTRO\"); }\n}\n";
        let achadas = nomes_no_texto(texto);
        assert_eq!(achadas.len(), 1);
        assert_eq!(achadas[0].1, "ZYLOS_FORA");
    }

    #[test]
    fn url_e_aspas_escapadas_nao_escondem_a_variavel() {
        let nomes = |t: &str| {
            nomes_no_texto(t)
                .into_iter()
                .map(|a| a.1)
                .collect::<Vec<_>>()
        };
        assert_eq!(nomes(r#"f("https://x", "ZYLOS_A")"#), ["ZYLOS_A"]);
        assert_eq!(
            nomes(r#"f("a \"b\"", "ZYLOS_A") // "ZYLOS_B""#),
            ["ZYLOS_A"]
        );
        assert_eq!(nomes(r#"f('"', "ZYLOS_A")"#), ["ZYLOS_A"]);
        assert_eq!(nomes(r#"f("a\\", "ZYLOS_A")"#), ["ZYLOS_A"]);
    }

    #[test]
    fn base_preserva_motivos() {
        let lista = ler_lista("# nota\nZYLOS_A pasta\nZYLOS_SUMIU pasta\n").unwrap();
        let achadas = [achada("ZYLOS_A"), achada("ZYLOS_B"), achada("ZYLOS_C")];
        let registro = BTreeSet::from(["ZYLOS_C".to_string()]);
        let nova = refazer(&achadas, &registro, &lista);
        assert!(
            nova.ends_with("ZYLOS_A pasta\nZYLOS_B CLASSIFICAR\n"),
            "{nova}"
        );
        assert_eq!(
            conferir(&achadas, &registro, &ler_lista(&nova).unwrap()).len(),
            1
        );
    }

    #[test]
    fn linha_sem_motivo_ou_repetida_reprova() {
        for ruim in ["ZYLOS_A", "ZYLOS_A ", "OUTRA pasta", "ZYLOS_A x\nZYLOS_A y"] {
            assert!(ler_lista(ruim).is_err(), "{ruim}");
        }
    }

    #[test]
    fn registro_com_alternativas() {
        let r =
            do_registro("[[recurso]]\nvariavel = \"ZYLOS_A\"\nprecisa = [\"ZYLOS_B|ZYLOS_C\"]\n");
        assert_eq!(r.unwrap().len(), 3);
    }

    #[test]
    fn arvore_em_dia() {
        rodar(Vec::new()).unwrap();
    }
}
