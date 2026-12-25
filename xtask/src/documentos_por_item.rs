//! Todo item do plano com código diz quais documentos de operação o explicam:
//! `cargo xtask documentos`.
//!
//! Por que existe: até 2026-12-24, 826 itens tinham código e só 105 apareciam em algum runbook,
//! playbook, POP, POT ou SOAR. O `cobertura` cobra um documento por pacote; aqui a cobrança é por
//! item, na lista `docs/deriva/documentos-por-item.txt`:
//!
//! ```text
//! 76.2 runbooks/rb-x.md, playbooks/pop-y.md
//! 24.3 - # motivo de não precisar de documento
//! 76.5 pendente # o que falta escrever
//! ```
//!
//! O documento citado precisa existir e citar o item, então apagar a explicação também falha.
//! Vale para as linhas do TRACKRECORD (✅, 🟡, 🔵 e ❌) e para os itens entregues nos registros
//! de `docs/trackrecord.d/`: o PR que entrega um item já traz a linha. Fase fechada não aceita
//! `pendente`; um id que ainda não está no TRACKRECORD só é aceito como `pendente`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{bail, Context, Result};

const LISTA: &str = "docs/deriva/documentos-por-item.txt";
const REGISTROS: &str = "docs/trackrecord.d";

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Item {
    pub id: String,
    pub com_codigo: bool,
    pub fase_fechada: bool,
}

/// O que uma linha da lista diz do item.
enum Destino<'a> {
    Documentos(Vec<&'a str>),
    SemDocumento,
    Pendente,
}

fn ler_linha(linha: &str) -> Option<(&str, Destino<'_>)> {
    let (id, resto) = linha.split_once(' ')?;
    let (valor, motivo) = match resto.split_once('#') {
        Some((v, m)) => (v.trim(), m.trim()),
        None => (resto.trim(), ""),
    };
    let destino = match valor {
        "-" | "pendente" if motivo.is_empty() => return None,
        "-" => Destino::SemDocumento,
        "pendente" => Destino::Pendente,
        _ => {
            let docs: Vec<&str> = valor.split(',').map(str::trim).collect();
            if docs.iter().any(|d| d.is_empty()) {
                return None;
            }
            Destino::Documentos(docs)
        }
    };
    Some((id, destino))
}

fn linhas(lista: &str) -> impl Iterator<Item = &str> {
    lista
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
}

/// O id sem o `F` da fase: `F39.98` e `39.98` são o mesmo item.
fn sem_f(id: &str) -> &str {
    match id.strip_prefix('F') {
        Some(resto) if resto.starts_with(|c: char| c.is_ascii_digit()) => resto,
        _ => id,
    }
}

/// `texto` cita o id como palavra inteira: 76.1 não vale em 76.10, 176.1 nem 3.76.1.
fn cita(texto: &str, id: &str) -> bool {
    let id = sem_f(id);
    let numerico = id.starts_with(|c: char| c.is_ascii_digit());
    // Um ponto só separa quando não continua o número.
    let livre = |vizinho: Option<char>, seguinte: Option<char>| match vizinho {
        Some('.') => !seguinte.is_some_and(char::is_alphanumeric),
        Some(c) => !c.is_alphanumeric(),
        None => true,
    };
    texto.match_indices(id).any(|(i, _)| {
        let mut antes = texto[..i].chars().rev();
        let mut depois = texto[i + id.len()..].chars();
        let mut anterior = antes.next();
        if numerico && anterior == Some('F') {
            anterior = antes.next();
        }
        livre(anterior, antes.next()) && livre(depois.next(), depois.next())
    })
}

/// O item entregue numa linha de registro: `- 76.1 ✅ ...` ou `- **26.2** 🟡 ...`.
fn entregue(linha: &str) -> Option<&str> {
    let linha = linha.trim_start_matches(['-', '*', ' ']);
    let fim = linha.find([' ', '*', ':'])?;
    let resto = linha[fim..].trim_start_matches(['*', ':', ' ']);
    resto
        .starts_with(['✅', '🟡', '🔵', '❌'])
        .then_some(&linha[..fim])
}

/// Um erro por problema, com o id e o que fazer.
pub(crate) fn conferir(
    lista: &str,
    itens: &[Item],
    registros: &[String],
    docs: &BTreeMap<String, String>,
) -> Vec<String> {
    let por_id: BTreeMap<&str, &Item> = itens.iter().map(|i| (sem_f(&i.id), i)).collect();
    let mut erros = Vec::new();
    let mut vistos = BTreeSet::new();
    for linha in linhas(lista) {
        let Some((id, destino)) = ler_linha(linha) else {
            erros.push(format!(
                "linha malformada: `{linha}` (use `<id> <documentos>`, `<id> - # motivo` ou \
                 `<id> pendente # motivo`)"
            ));
            continue;
        };
        if !vistos.insert(sem_f(id)) {
            erros.push(format!(
                "{id}: aparece mais de uma vez; junte numa linha só"
            ));
            continue;
        }
        let Some(item) = por_id.get(sem_f(id)) else {
            // Item que ainda vem num PR aberto: a linha pode chegar antes dele.
            if matches!(destino, Destino::Pendente) {
                continue;
            }
            erros.push(format!(
                "{id}: não existe no TRACKRECORD; corrija o id ou tire a linha"
            ));
            continue;
        };
        match destino {
            Destino::SemDocumento => {}
            Destino::Pendente if item.fase_fechada => erros.push(format!(
                "{id}: a fase está fechada e o documento segue pendente; escreva o documento"
            )),
            Destino::Pendente => {}
            Destino::Documentos(citados) => {
                for d in citados {
                    match docs.get(d) {
                        None => erros.push(format!("{id}: o documento {d} não existe")),
                        Some(texto) if !cita(texto, id) => {
                            erros.push(format!("{id}: {d} não cita o item; explique-o lá"));
                        }
                        Some(_) => {}
                    }
                }
            }
        }
    }
    let entregues: BTreeSet<&str> = registros
        .iter()
        .flat_map(|r| r.lines())
        .filter_map(entregue)
        .map(sem_f)
        .collect();
    for item in itens {
        let id = sem_f(&item.id);
        if (item.com_codigo || entregues.contains(id)) && !vistos.contains(id) {
            erros.push(format!(
                "{}: tem código e nenhuma linha em {LISTA}; diga o documento que o explica",
                item.id
            ));
        }
    }
    erros
}

fn ler_pasta(raiz: &Path, pasta: &str, saida: &mut BTreeMap<String, String>) -> Result<()> {
    let dir = raiz.join(pasta);
    if !dir.is_dir() {
        return Ok(());
    }
    for entrada in fs::read_dir(&dir).with_context(|| format!("lendo {pasta}"))? {
        let entrada = entrada.with_context(|| format!("lendo {pasta}"))?;
        let nome = format!("{pasta}/{}", entrada.file_name().to_string_lossy());
        if entrada.path().is_dir() {
            ler_pasta(raiz, &nome, saida)?;
        } else {
            let bytes = fs::read(entrada.path()).with_context(|| format!("lendo {nome}"))?;
            saida.insert(nome, String::from_utf8_lossy(&bytes).into_owned());
        }
    }
    Ok(())
}

/// Erros e quantos itens estão `pendente`.
pub(crate) fn conferir_repositorio(raiz: &Path) -> Result<(Vec<String>, usize)> {
    let ler = |p: &str| fs::read_to_string(raiz.join(p)).with_context(|| format!("lendo {p}"));
    let itens = crate::trackrecord::itens(&ler("docs/TRACKRECORD.md")?);
    let lista = ler(LISTA)?;
    let mut registros = BTreeMap::new();
    ler_pasta(raiz, REGISTROS, &mut registros)?;
    registros.remove(&format!("{REGISTROS}/README.md"));
    let registros: Vec<String> = registros.into_values().collect();
    let mut docs = BTreeMap::new();
    for pasta in crate::cobertura::PASTAS_DOCS {
        ler_pasta(raiz, pasta, &mut docs)?;
    }
    let pendentes = linhas(&lista)
        .filter(|l| matches!(ler_linha(l), Some((_, Destino::Pendente))))
        .count();
    Ok((conferir(&lista, &itens, &registros, &docs), pendentes))
}

pub(crate) fn rodar() -> Result<()> {
    let (erros, pendentes) = conferir_repositorio(&crate::raiz())?;
    if !erros.is_empty() {
        bail!(
            "{} problema(s) em {LISTA}:\n  - {}",
            erros.len(),
            erros.join("\n  - ")
        );
    }
    println!("Todo item com código aponta o documento que o explica ({pendentes} pendentes).");
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn item(id: &str, com_codigo: bool, fase_fechada: bool) -> Item {
        Item {
            id: id.into(),
            com_codigo,
            fase_fechada,
        }
    }

    fn um(lista: &str, itens: &[Item], registros: &[&str]) -> Vec<String> {
        let docs = BTreeMap::from([("runbooks/a.md".to_string(), "explica o 76.2".to_string())]);
        let registros: Vec<String> = registros.iter().map(|r| r.to_string()).collect();
        conferir(lista, itens, &registros, &docs)
    }

    #[test]
    fn lista_certa_passa() {
        let itens = [
            item("76.2", true, true),
            item("24.3", true, true),
            item("76.5", true, false),
            item("76.9", false, false),
        ];
        let lista = "# comentário\n76.2 runbooks/a.md\n24.3 - # só teste\n76.5 pendente # falta\n\
                     90.1 pendente # vem num PR aberto\n";
        assert_eq!(um(lista, &itens, &[]), Vec::<String>::new());
    }

    #[test]
    fn cada_regra_reprova() {
        let aberta = [item("76.2", true, false)];
        for (lista, itens, trecho) in [
            ("76.2 -", &aberta[..], "malformada"),
            ("76.2 pendente #", &aberta[..], "malformada"),
            ("76.2 runbooks/a.md,", &aberta[..], "malformada"),
            (
                "76.2 runbooks/a.md\n76.2 - # x",
                &aberta[..],
                "mais de uma vez",
            ),
            (
                "76.2 runbooks/a.md\n99.9 - # x",
                &aberta[..],
                "não existe no TRACKRECORD",
            ),
            ("", &aberta[..], "nenhuma linha"),
            (
                "76.2 runbooks/b.md",
                &aberta[..],
                "runbooks/b.md não existe",
            ),
            (
                "76.3 runbooks/a.md",
                &[item("76.3", true, false)][..],
                "não cita",
            ),
            (
                "76.2 pendente # x",
                &[item("76.2", true, true)][..],
                "fase está fechada",
            ),
        ] {
            let erros = um(lista, itens, &[]);
            assert!(
                erros.iter().any(|e| e.contains(trecho)),
                "{lista}: {erros:?}"
            );
        }
    }

    #[test]
    fn item_entregue_no_registro_cobra_a_linha() {
        let itens = [item("F39.98", false, false), item("26.2", false, false)];
        for registro in [
            "- 39.98 ✅ feito",
            "* **F39.98** 🟡 falta aceite",
            "- F39.98: ✅ x",
            "- F39.98 🔵 falta auditoria",
        ] {
            let erros = um("", &itens, &[registro]);
            assert_eq!(erros.len(), 1, "{registro}: {erros:?}");
            assert!(erros[0].starts_with("F39.98"));
        }
        assert!(um("", &itens, &["- 39.98 ⬜ ainda não", "texto com 26.2 ✅"]).is_empty());
    }

    #[test]
    fn id_so_vale_como_palavra_inteira() {
        for sim in [
            "76.1",
            "(76.1)",
            "F76.1",
            "76.1.",
            "itens 76.1, 76.2",
            "`76.1`",
        ] {
            assert!(cita(sim, "76.1"), "{sim}");
        }
        for nao in ["76.10", "176.1", "76.1a", "3.76.1", "76.1.2", "xF76.1"] {
            assert!(!cita(nao, "76.1"), "{nao}");
        }
        assert!(cita("item 39.98", "F39.98"));
        assert!(!cita("C22", "C2"));
    }

    /// É este teste que põe a checagem no `cargo test`; o job "aneis" roda o comando.
    #[test]
    fn repositorio_todo_item_aponta_documento() {
        let (erros, _) = conferir_repositorio(&crate::raiz()).unwrap();
        assert!(
            erros.is_empty(),
            "rode `cargo xtask documentos`:\n{}",
            erros.join("\n")
        );
    }
}
