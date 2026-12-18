//! F60.2 e F60.4 com o binário: dúvidas da proposta respondidas uma por vez (escopo e segurança
//! nunca pela recomendada) e o checklist do texto do requisito, ambos antes de aprovar.

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

fn zylos(raiz: &Path, args: &[&str]) -> (bool, String) {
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
    (out.status.success(), texto)
}

const PROPOSTA: &str = "# exportar\n\n## Por quê\nPedido.\n\n## Dúvidas\n\n\
### D1 [técnico] Qual formato?\n- a) CSV (recomendada)\n- b) JSON\n\n\
### D2 [escopo] Inclui apagados?\n- a) Não (recomendada)\n- b) Sim\n";

const DELTA_VAGO: &str = "## ACRESCENTA Requisitos\n\n### Requisito: Exportar\n\
O sistema DEVE exportar rápido.\n\n#### Cenário: ok\n- QUANDO pede\n- ENTÃO baixa\n";

const DELTA_BOM: &str = "## ACRESCENTA Requisitos\n\n### Requisito: Exportar\n\
O sistema DEVE exportar em até 5 s.\n\n#### Cenário: sem permissão\n- QUANDO pede sem acesso\n\
- ENTÃO recusa\n";

#[test]
fn esclarecer_e_checklist_antes_de_aprovar() {
    let dir = tempfile::tempdir().expect("tempdir");
    let raiz = dir.path();
    let (ok, t) = zylos(raiz, &["nova", "exportar", "--capacidade", "dados"]);
    assert!(ok, "{t}");
    let pasta = raiz.join("mudancas/exportar");
    let proposta = pasta.join("proposta.md");
    assert!(fs::read_to_string(&proposta)
        .unwrap()
        .contains("## Dúvidas"));
    fs::write(&proposta, PROPOSTA).unwrap();
    fs::write(pasta.join("especificacoes/dados/spec.md"), DELTA_VAGO).unwrap();

    // Sem terminal e sem respostas: erro claro, nada gravado.
    let (ok, t) = zylos(raiz, &["esclarecer", "exportar"]);
    assert!(!ok && t.contains("--respostas"), "{t}");

    // Aprovar com dúvidas pendentes e checklist sujo: recusado, dizendo o quê.
    let (ok, t) = zylos(raiz, &["aprovar", "exportar", "--por", "pessoa"]);
    assert!(!ok, "{t}");
    assert!(t.contains("D1 (técnico) sem resposta"), "{t}");
    assert!(t.contains("D2 (escopo) sem resposta"), "{t}");
    assert!(t.contains("CHK001 [medir]"), "{t}");

    // A recomendada só vale para o técnico; escopo continua esperando uma pessoa.
    let (ok, t) = zylos(raiz, &["esclarecer", "exportar", "--aceitar-recomendadas"]);
    assert!(ok, "{t}");
    assert!(
        t.contains("1 resposta(s)") && t.contains("D2 (escopo) sem resposta"),
        "{t}"
    );
    let texto = fs::read_to_string(&proposta).unwrap();
    assert!(texto.contains("- b) JSON\n- Resposta: a\n"), "{texto}");

    let (ok, t) = zylos(raiz, &["esclarecer", "exportar", "--respostas", "b,a"]);
    assert!(!ok && t.contains("só 1 dúvida(s) estão pendentes"), "{t}");
    let (ok, t) = zylos(raiz, &["esclarecer", "exportar", "--respostas", "b"]);
    assert!(ok, "{t}");
    assert!(fs::read_to_string(&proposta)
        .unwrap()
        .ends_with("- b) Sim\n- Resposta: b\n"));

    // Checklist: sujo com "rápido" sem número e sem caso de erro; limpo depois de reescrito.
    let (ok, t) = zylos(raiz, &["checklist", "exportar"]);
    assert!(!ok, "{t}");
    assert!(
        t.contains("CHK001 [medir] especificacoes/dados/spec.md › Requisito: Exportar"),
        "{t}"
    );
    assert!(t.contains("CHK002 [erro]"), "{t}");
    fs::write(pasta.join("especificacoes/dados/spec.md"), DELTA_BOM).unwrap();
    let (ok, t) = zylos(raiz, &["checklist", "exportar"]);
    assert!(ok && t.contains("checklist limpo"), "{t}");

    let (ok, t) = zylos(raiz, &["aprovar", "exportar", "--por", "pessoa"]);
    assert!(ok, "{t}");
}

#[test]
fn duvidas_demais_ou_mal_escritas_nao_validam() {
    let dir = tempfile::tempdir().expect("tempdir");
    let raiz = dir.path();
    zylos(raiz, &["nova", "x", "--capacidade", "dados"]);
    let pasta = raiz.join("mudancas/x");
    fs::write(pasta.join("especificacoes/dados/spec.md"), DELTA_BOM).unwrap();
    let mut proposta = String::from("# x\n\n## Dúvidas\n");
    for i in 1..=4 {
        proposta.push_str(&format!(
            "### D{i} [técnico] P?\n- a) x (recomendada)\n- b) y\n"
        ));
    }
    fs::write(pasta.join("proposta.md"), proposta).unwrap();
    let (ok, t) = zylos(raiz, &["validar", "x"]);
    assert!(!ok && t.contains("o limite é 3"), "{t}");
    let (ok, t) = zylos(raiz, &["esclarecer", "x", "--respostas", "a"]);
    assert!(!ok && t.contains("dúvidas mal escritas"), "{t}");
}
