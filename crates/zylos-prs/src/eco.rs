//! Anti-eco nos testes que bots escrevem (F58.11).
//!
//! Um bot que escreve o código e o teste tende a ajustar o teste ao que o código faz (eco),
//! e não ao que devia fazer. O sinal mais barato de que isso aconteceu é o teste ficar mais
//! frouxo: asserts que somem, testes ignorados ou apagados, `should_panic` tirado. Este módulo
//! classifica o diff ([`Mudanca`]); na fila, PR de bot que afrouxa teste não entra por regra:
//! pede o sim do Victor, com o motivo.

use std::collections::BTreeMap;

/// Que tipo de mudança o diff faz nos testes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mudanca {
    /// Não mexe em asserts nem em marcas de teste.
    Neutra,
    /// Arquivos novos só com acréscimos.
    Inicial,
    /// Troca asserts sem perder nenhum.
    Refator,
    /// Mais asserts ou testes do que antes.
    Aperto,
    /// Menos asserts, teste ignorado, apagado ou sem `should_panic`.
    Afrouxamento,
}

/// Contagem por arquivo, para o motivo.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Contagem {
    pub asserts_tirados: u32,
    pub asserts_postos: u32,
    pub testes_tirados: u32,
    pub testes_postos: u32,
    pub ignores_postos: u32,
    pub should_panic_tirados: u32,
    pub should_panic_postos: u32,
    pub novo: bool,
}

const ASSERTS: &[&str] = &[
    "assert!(",
    "assert_eq!(",
    "assert_ne!(",
    "assert_matches!(",
    "prop_assert!(",
    "prop_assert_eq!(",
    "prop_assert_ne!(",
    "debug_assert!(",
    "debug_assert_eq!(",
];

fn eh_assert(l: &str) -> bool {
    ASSERTS.iter().any(|a| l.contains(a))
}

/// Lê um diff unificado (`git diff`) e conta, por arquivo `.rs`, o que mudou nos testes.
pub fn contar(diff: &str) -> BTreeMap<String, Contagem> {
    let mut por: BTreeMap<String, Contagem> = BTreeMap::new();
    let mut atual: Option<String> = None;
    let mut novo = false;
    for linha in diff.lines() {
        if linha.starts_with("diff --git ") {
            atual = None;
            novo = false;
            continue;
        }
        if linha.starts_with("new file mode") {
            novo = true;
            continue;
        }
        if let Some(caminho) = linha.strip_prefix("+++ ") {
            let caminho = caminho.strip_prefix("b/").unwrap_or(caminho);
            atual =
                (caminho.ends_with(".rs") && caminho != "/dev/null").then(|| caminho.to_string());
            if let Some(c) = &atual {
                por.entry(c.clone()).or_default().novo = novo;
            }
            continue;
        }
        if linha.starts_with("--- ") || linha.starts_with("@@") {
            continue;
        }
        let Some(c) = atual.as_ref().and_then(|c| por.get_mut(c)) else {
            continue;
        };
        let (tirou, texto) = match linha.as_bytes().first() {
            Some(b'-') => (true, &linha[1..]),
            Some(b'+') => (false, &linha[1..]),
            _ => continue,
        };
        let t = texto.trim();
        if t.starts_with("//") {
            continue;
        }
        if eh_assert(t) {
            if tirou {
                c.asserts_tirados += 1;
            } else {
                c.asserts_postos += 1;
            }
        }
        if t.starts_with("#[test]") || t.starts_with("#[tokio::test") {
            if tirou {
                c.testes_tirados += 1;
            } else {
                c.testes_postos += 1;
            }
        }
        if t.starts_with("#[ignore") && !tirou {
            c.ignores_postos += 1;
        }
        if t.starts_with("#[should_panic") {
            if tirou {
                c.should_panic_tirados += 1;
            } else {
                c.should_panic_postos += 1;
            }
        }
    }
    por.retain(|_, c| {
        *c != Contagem {
            novo: c.novo,
            ..Contagem::default()
        }
    });
    por
}

/// Classe de um arquivo.
pub fn classe(c: &Contagem) -> Mudanca {
    // A regra mora em `zylos-provado`, com prova formal do anneal (F58.14).
    match zylos_provado::classe_da_mudanca(
        c.asserts_tirados,
        c.asserts_postos,
        c.testes_tirados,
        c.testes_postos,
        c.ignores_postos,
        c.should_panic_tirados,
        c.should_panic_postos,
        c.novo,
    ) {
        zylos_provado::AFROUXAMENTO => Mudanca::Afrouxamento,
        zylos_provado::INICIAL => Mudanca::Inicial,
        zylos_provado::APERTO => Mudanca::Aperto,
        zylos_provado::REFATOR => Mudanca::Refator,
        _ => Mudanca::Neutra,
    }
}

/// Classe do diff inteiro (a pior dos arquivos) e, se afrouxa, os motivos por arquivo.
pub fn classificar(diff: &str) -> (Mudanca, Vec<String>) {
    let mut pior = Mudanca::Neutra;
    let mut motivos = Vec::new();
    for (arq, c) in contar(diff) {
        let k = classe(&c);
        if k == Mudanca::Afrouxamento {
            let mut partes = Vec::new();
            if c.asserts_tirados > c.asserts_postos {
                partes.push(format!(
                    "{} assert(s) a menos",
                    c.asserts_tirados - c.asserts_postos
                ));
            }
            if c.testes_tirados > c.testes_postos {
                partes.push(format!(
                    "{} teste(s) apagado(s)",
                    c.testes_tirados - c.testes_postos
                ));
            }
            if c.ignores_postos > 0 {
                partes.push(format!(
                    "{} teste(s) passou a ser ignorado",
                    c.ignores_postos
                ));
            }
            if c.should_panic_tirados > c.should_panic_postos {
                partes.push("should_panic tirado".to_string());
            }
            motivos.push(format!("{arq}: {}", partes.join(", ")));
        }
        pior = pior.max(k);
    }
    (pior, motivos)
}

/// Caminho de spec ou skill (F58.11).
pub fn e_spec_ou_skill(caminho: &str) -> bool {
    caminho.starts_with("specs/")
        || caminho.starts_with("skills/")
        || caminho.rsplit('/').next() == Some("SKILL.md")
}

/// F58.11, duas fontes além do código: PR que muda spec ou skill precisa, no corpo, de uma
/// linha "Fontes:" seguida de ao menos dois itens `- ...` que não citam arquivo mudado no PR
/// (a spec não pode ter como fonte o próprio corpo que mudou). `None` = ok ou nada a pedir.
pub fn fontes(corpo: &str, mudados: &[String]) -> Option<String> {
    if !mudados.iter().any(|m| e_spec_ou_skill(m)) {
        return None;
    }
    let mut linhas = corpo.lines().map(str::trim);
    linhas.find(|l| l.to_lowercase().starts_with("fontes:"));
    let validas = linhas
        .take_while(|l| !l.is_empty())
        .filter_map(|l| l.strip_prefix("- "))
        .filter(|item| !mudados.iter().any(|m| cita(item, m)))
        .count();
    (validas < 2)
        .then(|| format!("spec ou skill mudou sem duas fontes além do código (achei {validas})"))
}

/// O item cita o arquivo mudado: pelo caminho (sem `./` nem barras repetidas) ou pelo nome.
fn cita(item: &str, mudado: &str) -> bool {
    let mut normal = item.replace("./", "");
    while normal.contains("//") {
        normal = normal.replace("//", "/");
    }
    let nome = mudado.rsplit('/').next().unwrap_or(mudado);
    normal.contains(mudado) || normal.contains(nome)
}

/// Linha acrescentada que confere um caso que deve falhar ou ser negado.
fn confere_falha(l: &str) -> bool {
    [
        "assert!(!",
        "assert_ne!(",
        ".is_err()",
        ".is_none()",
        "Err(",
        "#[should_panic",
        ".unwrap_err()",
    ]
    .iter()
    .any(|p| l.contains(p))
        || (l.contains("matches!(") && l.contains("None"))
}

/// F58.11, dupla polaridade (aproximação estática): arquivo `.rs` em que o diff põe teste
/// novo precisa, nas linhas acrescentadas, de ao menos um caso que deve falhar. Teste que só
/// confere o caminho feliz costuma ser eco do código. Devolve um motivo por arquivo.
pub fn polaridade(diff: &str) -> Vec<String> {
    let mut por: BTreeMap<String, (bool, bool)> = BTreeMap::new();
    let mut atual: Option<String> = None;
    for linha in diff.lines() {
        if linha.starts_with("diff --git ") {
            atual = None;
            continue;
        }
        if let Some(caminho) = linha.strip_prefix("+++ ") {
            let caminho = caminho.strip_prefix("b/").unwrap_or(caminho);
            atual = caminho.ends_with(".rs").then(|| caminho.to_string());
            continue;
        }
        let (Some(arq), Some(texto)) = (&atual, linha.strip_prefix('+')) else {
            continue;
        };
        let t = texto.trim();
        if t.starts_with("//") {
            continue;
        }
        let (teste_novo, falha) = por.entry(arq.clone()).or_default();
        *teste_novo |= t.starts_with("#[test]") || t.starts_with("#[tokio::test");
        // Só conta a partir do primeiro teste novo: `Err(` no código de produção do mesmo
        // arquivo não vale como caso de falha do teste.
        *falha |= *teste_novo && confere_falha(t);
    }
    por.into_iter()
        .filter(|(_, (teste_novo, falha))| *teste_novo && !*falha)
        .map(|(arq, _)| format!("{arq}: teste novo sem caso que deve falhar (dupla polaridade)"))
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn diff(arq: &str, novo: bool, linhas: &[&str]) -> String {
        let mut d = format!("diff --git a/{arq} b/{arq}\n");
        if novo {
            d.push_str("new file mode 100644\n--- /dev/null\n");
        } else {
            d.push_str(&format!("--- a/{arq}\n"));
        }
        d.push_str(&format!("+++ b/{arq}\n@@ -1,3 +1,3 @@\n"));
        for l in linhas {
            d.push_str(l);
            d.push('\n');
        }
        d
    }

    #[test]
    fn tirar_assert_e_afrouxar() {
        let d = diff(
            "crates/a/tests/t.rs",
            false,
            &[
                " fn t() {",
                "-    assert_eq!(x, 2);",
                "-    assert!(y);",
                "+    assert!(y);",
            ],
        );
        let (k, m) = classificar(&d);
        assert_eq!(k, Mudanca::Afrouxamento);
        assert_eq!(m, vec!["crates/a/tests/t.rs: 1 assert(s) a menos"]);
    }

    #[test]
    fn trocar_should_panic_por_um_mais_estrito_nao_afrouxa() {
        let linhas = &[
            "-#[should_panic]",
            "+#[should_panic(expected = \"vazio\")]",
            " #[test]",
        ];
        let (k, _) = classificar(&diff("src/lib.rs", false, linhas));
        assert_ne!(k, Mudanca::Afrouxamento);
    }

    #[test]
    fn ignorar_apagar_teste_ou_tirar_should_panic_afrouxa() {
        for linhas in [
            &["+#[ignore]", " #[test]"][..],
            &["-#[test]", "-fn velho() {}"][..],
            &["-#[should_panic]", " #[test]"][..],
        ] {
            let (k, m) = classificar(&diff("src/lib.rs", false, linhas));
            assert_eq!(k, Mudanca::Afrouxamento, "{linhas:?}");
            assert_eq!(m.len(), 1);
        }
    }

    #[test]
    fn aperto_inicial_refator_e_neutra() {
        let aperto = diff("src/lib.rs", false, &["+    assert!(novo);", "+#[test]"]);
        assert_eq!(classificar(&aperto).0, Mudanca::Aperto);
        let inicial = diff(
            "tests/novo.rs",
            true,
            &["+#[test]", "+fn a() { assert!(true); }"],
        );
        assert_eq!(classificar(&inicial).0, Mudanca::Inicial);
        let refator = diff(
            "src/lib.rs",
            false,
            &["-    assert_eq!(a, 1);", "+    assert_eq!(a, UM);"],
        );
        assert_eq!(classificar(&refator).0, Mudanca::Refator);
        let neutra = diff("src/lib.rs", false, &["-let a = 1;", "+let a = 2;"]);
        assert_eq!(classificar(&neutra).0, Mudanca::Neutra);
    }

    #[test]
    fn comentario_e_arquivo_que_nao_e_rust_nao_contam() {
        let d = diff("src/lib.rs", false, &["-    // assert!(x);"]);
        assert_eq!(classificar(&d).0, Mudanca::Neutra);
        let d = diff("docs/a.md", false, &["-assert!(x)"]);
        assert_eq!(classificar(&d).0, Mudanca::Neutra);
    }

    #[test]
    fn spec_precisa_de_duas_fontes_que_nao_sejam_o_proprio_arquivo() {
        let mudados = vec!["specs/regra.md".to_string()];
        let ok = "texto\nFontes:\n- https://exemplo.org/a\n- issue #12\n\n- solto";
        assert_eq!(fontes(ok, &mudados), None);
        let um = "Fontes:\n- https://exemplo.org/a\n";
        assert!(fontes(um, &mudados).unwrap().contains("achei 1"));
        for eco in [
            "- ver specs/regra.md",
            "- ./specs//regra.md",
            "- a regra.md",
        ] {
            let corpo = format!("fontes:\n{eco}\n- https://exemplo.org/a\n");
            assert!(fontes(&corpo, &mudados).is_some(), "{eco}");
        }
        assert!(fontes("", &mudados).unwrap().contains("achei 0"));
        assert_eq!(fontes("", &["src/lib.rs".to_string()]), None);
        assert!(e_spec_ou_skill("crates/a/skills/x/SKILL.md"));
        assert!(!e_spec_ou_skill("docs/SKILL.md.bak"));
    }

    #[test]
    fn teste_novo_precisa_de_caso_que_deve_falhar() {
        let so_feliz = diff("src/a.rs", false, &["+#[test]", "+fn a() { assert!(x); }"]);
        assert_eq!(
            polaridade(&so_feliz),
            vec!["src/a.rs: teste novo sem caso que deve falhar (dupla polaridade)"]
        );
        let dois_lados = diff("src/a.rs", false, &["+#[test]", "+fn a() { assert!(!x); }"]);
        assert!(polaridade(&dois_lados).is_empty());
        let sem_teste_novo = diff("src/a.rs", false, &["+fn b() { assert!(x); }"]);
        assert!(polaridade(&sem_teste_novo).is_empty());
        let erro_no_codigo = diff(
            "src/a.rs",
            false,
            &["+    return Err(e);", "+#[test]", "+fn a() { assert!(x); }"],
        );
        assert_eq!(polaridade(&erro_no_codigo).len(), 1);
        let comentado = diff("src/a.rs", false, &["+#[test]", "+// assert!(!x);"]);
        assert_eq!(polaridade(&comentado).len(), 1);
        let nao_rust = diff("docs/a.md", false, &["+#[test]"]);
        assert!(polaridade(&nao_rust).is_empty());
    }

    #[test]
    fn pior_arquivo_manda_no_diff_inteiro() {
        let d = format!(
            "{}{}",
            diff("src/a.rs", false, &["+    assert!(a);"]),
            diff("src/b.rs", false, &["-    assert!(b);"])
        );
        let (k, m) = classificar(&d);
        assert_eq!(k, Mudanca::Afrouxamento);
        assert_eq!(m, vec!["src/b.rs: 1 assert(s) a menos"]);
    }
}
