//! F60.1 e F60.3 com o binário: tarefas a partir da mudança aprovada (e retomada só com o que
//! falta), e a conferência entre spec, tarefas e regras do projeto antes de programar.

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

fn zylos(raiz: &Path, args: &[&str]) -> (Option<i32>, String) {
    let mut todos: Vec<&str> = vec!["spec"];
    todos.extend_from_slice(args);
    todos.extend_from_slice(&["--raiz", raiz.to_str().expect("caminho utf-8")]);
    let out = Command::new(env!("CARGO_BIN_EXE_zylos-cli"))
        .args(&todos)
        .stdin(Stdio::null())
        .output()
        .expect("rodar zylos-cli");
    let texto = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.code(), texto)
}

const CENARIO_UM: &str = "## ACRESCENTA Requisitos\n\n### Requisito: Exportar\n\
O sistema DEVE exportar em até 5 s.\n\n#### Cenário: sem permissão\n- QUANDO pede sem acesso\n\
- ENTÃO recusa\n- TESTE: exportar::recusa\n";

const CENARIO_DOIS: &str = "\n#### Cenário: arquivo grande\n- QUANDO pede 1 GB\n\
- ENTÃO recusa com erro de tamanho\n";

#[test]
fn tarefas_convergem_e_analise_barra_o_que_falta() {
    let dir = tempfile::tempdir().expect("tempdir");
    let raiz = dir.path();
    let (c, t) = zylos(raiz, &["nova", "exportar", "--capacidade", "dados"]);
    assert_eq!(c, Some(0), "{t}");
    let pasta = raiz.join("mudancas/exportar");
    let delta = pasta.join("especificacoes/dados/spec.md");
    fs::write(&delta, CENARIO_UM).unwrap();

    // Antes da aprovação não há tarefas.
    let (c, t) = zylos(raiz, &["tarefas", "exportar"]);
    assert_eq!(c, Some(1), "{t}");
    assert!(t.contains("ainda não foi aprovada"), "{t}");
    let (c, t) = zylos(raiz, &["aprovar", "exportar", "--por", "pessoa"]);
    assert_eq!(c, Some(0), "{t}");

    // Sem tarefas.md a análise acha o cenário sem tarefa e barra (código 2).
    let (c, t) = zylos(raiz, &["analisar", "exportar"]);
    assert_eq!(c, Some(2), "{t}");
    assert!(t.contains("[crítico] especificacoes/dados/spec.md › Requisito: Exportar: cenário \"sem permissão\" sem tarefa"), "{t}");

    let (c, t) = zylos(raiz, &["tarefas", "exportar"]);
    assert_eq!(c, Some(0), "{t}");
    assert!(t.contains("1 tarefa(s), 1 nova(s), 0 feita(s)"), "{t}");
    let arquivo = pasta.join("tarefas.md");
    let escrito = fs::read_to_string(&arquivo).unwrap();
    assert!(escrito.contains("- [ ] T001 [P] (dados › Exportar › sem permissão) Provar o cenário com teste e código — TESTE: exportar::recusa"), "{escrito}");
    let (c, t) = zylos(raiz, &["analisar", "exportar"]);
    assert_eq!((c, t.trim()), (Some(0), "sem achados"));

    // Caixinha marcada sem prova é apontada; com o teste passando conta como feita.
    fs::write(&arquivo, escrito.replace("- [ ] T001", "- [x] T001")).unwrap();
    let (_, t) = zylos(raiz, &["tarefas", "exportar"]);
    assert!(
        t.contains("T001 marcada sem teste que passou nem recibo"),
        "{t}"
    );
    let saida = raiz.join("saida.txt");
    fs::write(&saida, "test exportar::recusa ... ok\n").unwrap();
    let (_, t) = zylos(
        raiz,
        &[
            "tarefas",
            "exportar",
            "--saida-testes",
            saida.to_str().unwrap(),
        ],
    );
    assert!(
        t.contains("1 feita(s) com prova") && !t.contains("marcada sem"),
        "{t}"
    );

    // Cenário novo: aprova de novo e a retomada só acrescenta o que falta.
    fs::write(&delta, format!("{CENARIO_UM}{CENARIO_DOIS}")).unwrap();
    let (c, _) = zylos(raiz, &["tarefas", "exportar"]);
    assert_eq!(c, Some(1), "texto mudou: precisa aprovar de novo");
    zylos(raiz, &["aprovar", "exportar", "--por", "pessoa"]);
    let (c, t) = zylos(raiz, &["tarefas", "exportar"]);
    assert_eq!(c, Some(0), "{t}");
    assert!(t.contains("2 tarefa(s), 1 nova(s)"), "{t}");
    let depois = fs::read_to_string(&arquivo).unwrap();
    assert!(
        depois.contains("- [x] T001 [P]"),
        "a existente fica como estava: {depois}"
    );
    assert!(
        depois.contains("- [ ] T002 (dados › Exportar › arquivo grande)"),
        "{depois}"
    );

    // Regra do projeto: requisito que faz o que uma regra NUNCA proíbe barra o começo.
    fs::create_dir_all(raiz.join("especificacoes")).unwrap();
    fs::write(
        raiz.join("especificacoes/regras.md"),
        "# Regras\n\n- NUNCA recusa com erro de tamanho.\n",
    )
    .unwrap();
    let (c, t) = zylos(raiz, &["analisar", "exportar"]);
    assert_eq!(c, Some(2), "{t}");
    assert!(t.contains("vai contra regras.md linha 3"), "{t}");
}
