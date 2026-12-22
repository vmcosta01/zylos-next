//! F56.7 de ponta a ponta com o binário: proposta → validar → aprovar → (código) → conferir →
//! arquivar, e os bloqueios no caminho (aprovar com problema, texto mudado depois da aprovação,
//! cenário sem teste que passou).

use std::fs;
use std::path::Path;
use std::process::Command;

fn zylos(raiz: &Path, args: &[&str]) -> (bool, String) {
    let mut todos: Vec<&str> = vec!["spec"];
    todos.extend_from_slice(args);
    let raiz_s = raiz.to_str().expect("caminho utf-8");
    todos.extend_from_slice(&["--raiz", raiz_s]);
    let out = Command::new(env!("CARGO_BIN_EXE_zylos-cli"))
        .args(&todos)
        .output()
        .expect("rodar zylos-cli");
    let texto = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), texto)
}

const ATUAL: &str =
    "# Busca\n\n### Requisito: Buscar por nome\nO sistema DEVE achar pelo nome.\n\n\
#### Cenário: nome exato\n- QUANDO busca \"ana\"\n- ENTÃO mostra Ana\n";

const DELTA: &str = "## ACRESCENTA Requisitos\n\n### Requisito: Buscar sem acento\n\
O sistema DEVE ignorar acentos.\nAceito: erro — busca sem resultado não é erro\n\n#### Cenário: sem acento\n- QUANDO busca \"jose\"\n\
- ENTÃO mostra José\n- TESTE: busca::sem_acento\n\n## ALTERA Requisitos\n\n\
### Requisito: Buscar por nome\nO sistema DEVE achar pelo nome, sem diferenciar maiúsculas.\n\
Aceito: erro — busca sem resultado não é erro\n\n#### Cenário: nome exato\n- QUANDO busca \"ANA\"\n- ENTÃO mostra Ana\n- TESTE: busca::maiusculas\n";

#[test]
fn ciclo_completo_com_bloqueios() {
    let dir = tempfile::tempdir().expect("tempdir");
    let raiz = dir.path();
    fs::create_dir_all(raiz.join("especificacoes/busca")).expect("mkdir");
    fs::write(raiz.join("especificacoes/busca/spec.md"), ATUAL).expect("spec");

    // Esqueleto: ainda incompleto, não valida nem aprova.
    let (ok, t) = zylos(raiz, &["nova", "acentos", "--capacidade", "busca"]);
    assert!(ok, "{t}");
    let (ok, t) = zylos(raiz, &["validar", "acentos"]);
    assert!(!ok, "esqueleto vazio não pode validar: {t}");
    let (ok, _) = zylos(raiz, &["aprovar", "acentos", "--por", "pessoa"]);
    assert!(!ok, "não aprova com problema");

    // Delta de verdade: valida e é aprovado.
    let pasta = raiz.join("mudancas/acentos");
    fs::write(pasta.join("especificacoes/busca/spec.md"), DELTA).expect("delta");
    let (ok, t) = zylos(raiz, &["validar", "acentos"]);
    assert!(ok, "{t}");
    let (ok, t) = zylos(
        raiz,
        &["conferir", "acentos", "--saida-testes", "/nao/existe"],
    );
    assert!(!ok && t.contains("ainda não foi aprovada"), "{t}");
    let (ok, t) = zylos(raiz, &["aprovar", "acentos", "--por", "pessoa"]);
    assert!(ok, "{t}");
    let (_, t) = zylos(raiz, &["estado", "acentos"]);
    assert!(t.contains("aprovada: pode escrever"), "{t}");

    // Texto mexido depois da aprovação: precisa aprovar de novo.
    let proposta = pasta.join("proposta.md");
    let original = fs::read_to_string(&proposta).expect("proposta");
    // Na seção "Por quê": texto solto em "## Dúvidas" (a última) é recusado (F60.2).
    let mexida = original.replacen("## Por quê\n", "## Por quê\nmais uma coisa\n", 1);
    assert_ne!(mexida, original);
    fs::write(&proposta, mexida).expect("mexer");
    let (_, t) = zylos(raiz, &["estado", "acentos"]);
    assert!(t.contains("mudou depois de aprovada"), "{t}");
    fs::write(&proposta, original).expect("voltar");

    // Depois do código: um teste falhou → não confere nem arquiva.
    let saida = raiz.join("saida.txt");
    fs::write(
        &saida,
        "test busca::sem_acento ... ok\ntest busca::maiusculas ... FAILED\n",
    )
    .expect("saida");
    let s = saida.to_str().expect("utf-8");
    let (ok, t) = zylos(raiz, &["conferir", "acentos", "--saida-testes", s]);
    assert!(!ok && t.contains("busca::maiusculas não passou"), "{t}");
    let (ok, _) = zylos(raiz, &["arquivar", "acentos", "--saida-testes", s]);
    assert!(!ok);
    assert!(pasta.exists(), "nada mudou");

    // Tudo passou: confere, arquiva e a especificação fica atualizada.
    fs::write(
        &saida,
        "test busca::sem_acento ... ok\ntest busca::maiusculas ... ok\n",
    )
    .expect("saida");
    let (ok, t) = zylos(raiz, &["conferir", "acentos", "--saida-testes", s]);
    assert!(ok && t.contains("2 cenário(s) provado(s)"), "{t}");
    let (ok, t) = zylos(raiz, &["arquivar", "acentos", "--saida-testes", s]);
    assert!(ok, "{t}");
    assert!(!pasta.exists());
    let nova = fs::read_to_string(raiz.join("especificacoes/busca/spec.md")).expect("nova");
    assert!(nova.contains("### Requisito: Buscar sem acento"), "{nova}");
    assert!(nova.contains("sem diferenciar maiúsculas"), "{nova}");
    assert!(
        !nova.contains("O sistema DEVE achar pelo nome.\n"),
        "{nova}"
    );
    let arquivadas: Vec<_> = fs::read_dir(raiz.join("mudancas/arquivo"))
        .expect("arquivo")
        .filter_map(|e| e.ok())
        .collect();
    assert_eq!(arquivadas.len(), 1);
    assert!(arquivadas[0].path().join("aprovacao.json").is_file());
}
