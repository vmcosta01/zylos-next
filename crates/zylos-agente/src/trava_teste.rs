//! Trava de teste (F51.1): depois que um teste falhou nesta execução, mudar um arquivo de
//! teste pede aprovação da pessoa ("o teste estava errado ou o código?"). Sem falha antes,
//! editar teste passa como sempre. Evita o agente "consertar" a falha mudando a asserção.

use std::path::Path;

use serde_json::Value;
use zylos_ferramentas::Perfil;

/// O motivo que aparece no cartão de aprovação.
pub const MOTIVO: &str = "um teste falhou nesta execução e o agente quer mudar um arquivo de \
teste. O teste estava errado ou o código? Aprove só se o teste estava errado.";

/// O caminho parece arquivo de teste: pasta `tests/`, `test/`, `__tests__/`, `spec/` ou
/// `e2e/`; nome `*_test.*`, `*_tests.*`, `*_spec.*`, `*.test.*`, `*.spec.*`, `test_*.py` ou
/// `conftest.py`.
pub fn e_arquivo_de_teste(caminho: &str) -> bool {
    let c = caminho.replace('\\', "/").to_lowercase();
    let nome = c.rsplit('/').next().unwrap_or(&c);
    c.split('/')
        .rev()
        .skip(1)
        .any(|p| matches!(p, "tests" | "test" | "__tests__" | "spec" | "e2e"))
        || ["_test.", "_tests.", "_spec.", ".test.", ".spec."]
            .iter()
            .any(|f| nome.contains(f))
        || (nome.starts_with("test_") && nome.ends_with(".py"))
        || nome == "conftest.py"
}

/// Comandos de shell que mudam arquivo no lugar.
const EDITA_PELO_SHELL: &[&str] = &[
    "sed -i",
    "perl -pi",
    "perl -i",
    "tee ",
    "patch ",
    "git apply",
    "git checkout --",
    "git restore",
];

/// Quem roda comando (terminal, código, MCP) e muda arquivo de teste: `sed -i` e afins
/// citando um arquivo de teste, ou `>`/`>>` com um arquivo de teste logo depois.
fn teste_pelo_texto(perfil: &Perfil, argumentos: &Value) -> Option<String> {
    if !perfil.capacidades.age_pelo_texto() {
        return None;
    }
    let texto = argumentos.to_string().replace("\\n", " ");
    let palavras: Vec<&str> = texto
        .split(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | ';' | '&' | '|' | '(' | ')'))
        .filter(|p| !p.is_empty())
        .collect();
    let edita = EDITA_PELO_SHELL.iter().any(|m| texto.contains(m));
    palavras.iter().enumerate().find_map(|(i, p)| {
        let alvo = p.trim_start_matches('>');
        let redireciona = p.starts_with('>') || (i > 0 && palavras[i - 1].starts_with('>'));
        (e_arquivo_de_teste(alvo) && alvo.contains('.') && (edita || redireciona))
            .then(|| alvo.to_string())
    })
}

/// Arquivo `.rs` com módulo `#[cfg(test)]` cuja edição cita uma asserção.
fn mexe_em_assercao_rs(caminho: &str, argumentos: &Value, pasta: Option<&Path>) -> bool {
    if !caminho.ends_with(".rs") || !argumentos.to_string().contains("assert") {
        return false;
    }
    let p = Path::new(caminho);
    let p = match pasta {
        Some(base) if p.is_relative() => base.join(p),
        _ => p.to_path_buf(),
    };
    std::fs::read_to_string(p).is_ok_and(|t| t.contains("#[cfg(test)]"))
}

/// O arquivo de teste que esta chamada mudaria, se mudar algum.
pub fn teste_editado(perfil: &Perfil, argumentos: &Value, pasta: Option<&Path>) -> Option<String> {
    if perfil.efeito.so_le() {
        return None;
    }
    crate::piso_caminhos::caminhos_da_chamada(perfil, argumentos)
        .into_iter()
        .find(|c| e_arquivo_de_teste(c) || mexe_em_assercao_rs(c, argumentos, pasta))
        .or_else(|| teste_pelo_texto(perfil, argumentos))
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;
    use zylos_ferramentas::Efeito;

    #[test]
    fn reconhece_arquivos_de_teste() {
        for c in [
            "tests/laco.rs",
            "crates/x/tests/a.rs",
            "src/fila_test.rs",
            "src/fila_tests.rs",
            "app/test_api.py",
            "pkg/api_test.go",
            "web/a.test.ts",
            "web/a.spec.js",
            "web/__tests__/a.js",
            "C:\\repo\\tests\\a.rs",
        ] {
            assert!(e_arquivo_de_teste(c), "{c}");
        }
        for c in [
            "src/lib.rs",
            "src/testes_util.rs",
            "tests.md",
            "docs/testing.md",
            "src/contest.rs",
            "specs/DESIGN.md",
        ] {
            assert!(!e_arquivo_de_teste(c), "{c}");
        }
    }

    #[test]
    fn edicao_de_assercao_em_modulo_de_teste_conta() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(
            d.path().join("lib.rs"),
            "fn f() {}\n#[cfg(test)]\nmod t {}\n",
        )
        .unwrap();
        let escrever = Perfil::novo("arquivos.editar", "", json!({}), Efeito::EscritaLocal)
            .que_grava(&["caminho"]);
        let a = json!({"caminho": "lib.rs", "antes": "assert_eq!(f(), 1)", "depois": "assert_eq!(f(), 2)"});
        assert_eq!(
            teste_editado(&escrever, &a, Some(d.path())).as_deref(),
            Some("lib.rs")
        );
        let sem_assert = json!({"caminho": "lib.rs", "antes": "fn f() {}", "depois": "fn f() { }"});
        assert!(teste_editado(&escrever, &sem_assert, Some(d.path())).is_none());
        let terminal =
            Perfil::novo("terminal.rodar", "", json!({}), Efeito::EscritaLocal).que_roda_codigo();
        let sed = json!({"comando": "sed -i 's/2/3/' tests/conta.rs"});
        assert_eq!(
            teste_editado(&terminal, &sed, None).as_deref(),
            Some("tests/conta.rs")
        );
        let redireciona = json!({"comando": "echo x >tests/conta.rs"});
        assert!(teste_editado(&terminal, &redireciona, None).is_some());
        let roda = json!({"comando": "cargo test --test conta 2>&1 | tail; pytest tests/test_a.py > saida.txt"});
        assert!(teste_editado(&terminal, &roda, None).is_none());
        let ler = Perfil::novo("arquivos.ler", "", json!({}), Efeito::Leitura);
        assert!(teste_editado(&ler, &json!({"caminho": "tests/a.rs"}), None).is_none());
    }
}
