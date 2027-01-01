//! Os comandos da F98 com programas de verdade e defeitos plantados.
#![cfg(target_os = "linux")]

use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Output};

/// Grava por outro processo: gravar aqui e executar logo depois falha às vezes com "Text file
/// busy", porque um teste vizinho herda o arquivo aberto.
fn programa(pasta: &Path, nome: &str, corpo: &str) {
    let arquivo = pasta.join(nome);
    let s = Command::new("sh")
        .args(["-c", "printf '#!/bin/sh\\n%s\\n' \"$1\" > \"$2\"", "sh"])
        .arg(corpo)
        .arg(&arquivo)
        .status()
        .unwrap();
    assert!(s.success());
    std::fs::set_permissions(&arquivo, std::fs::Permissions::from_mode(0o755)).unwrap();
}

fn medicao(pasta: &Path, args: &[&str]) -> (Option<i32>, String) {
    let Output {
        status,
        stdout,
        stderr,
    } = Command::new(env!("CARGO_BIN_EXE_zylos-medicao"))
        .args(args)
        .current_dir(pasta)
        .output()
        .unwrap();
    let texto = String::from_utf8_lossy(&stdout) + String::from_utf8_lossy(&stderr);
    (status.code(), texto.into_owned())
}

#[test]
fn comparar_prova_o_rapido_e_recusa_o_que_muda_o_resultado() {
    let d = tempfile::tempdir().unwrap();
    programa(d.path(), "lento", "echo nota: 100; echo marca $1");
    programa(d.path(), "rapido", "echo nota: 50; echo marca $1");
    programa(d.path(), "errado", "echo nota: 1; echo marca outra");
    let comparar = |mudanca: &str| {
        let args = [
            "comparar",
            "--original",
            "./lento",
            "--mudanca",
            mudanca,
            "--nota",
            "nota:",
            "--resultado",
            "marca",
            "--",
            "abc",
        ];
        medicao(d.path(), &args)
    };
    let (codigo, texto) = comparar("./rapido");
    assert_eq!(codigo, Some(0), "{texto}");
    assert!(texto.contains("ganho de 50.0%"), "{texto}");
    let (codigo, texto) = comparar("./errado");
    assert_eq!(codigo, Some(1), "{texto}");
    assert!(texto.contains("o resultado mudou"), "{texto}");
    let (codigo, texto) = comparar("./lento");
    assert_eq!(codigo, Some(1), "{texto}");
    let (codigo, _) = comparar("./nao-existe");
    assert_eq!(codigo, Some(2));
}

#[test]
fn comparar_com_nota_exige_dizer_o_que_conferir() {
    let d = tempfile::tempdir().unwrap();
    let args = [
        "comparar",
        "--original",
        "a",
        "--mudanca",
        "b",
        "--nota",
        "x",
        "--",
    ];
    let (codigo, texto) = medicao(d.path(), &args);
    assert_eq!(codigo, Some(2));
    assert!(texto.contains("--sem-conferencia"), "{texto}");
}

#[test]
fn crescimento_classifica_tres_programas_conhecidos() {
    let d = tempfile::tempdir().unwrap();
    programa(d.path(), "fixo", "echo nota: 40");
    programa(d.path(), "linear", "echo nota: $((20 + $1))");
    programa(d.path(), "quadrado", "echo nota: $((20 + $1 * $1))");
    for (nome, esperado, codigo) in [
        ("./fixo", "constante", 0),
        ("./linear", "linear", 0),
        ("./quadrado", "quadrático", 1),
    ] {
        let args = [
            "crescimento",
            "--tamanhos",
            "10,20,40,80",
            "--prever",
            "160",
            "--nota",
            "nota:",
            "--",
            nome,
            "{n}",
        ];
        let (c, texto) = medicao(d.path(), &args);
        assert_eq!(c, Some(codigo), "{nome}: {texto}");
        assert!(texto.contains(esperado), "{nome}: {texto}");
        if nome == "./quadrado" {
            assert!(texto.contains("previsto para 160: 25620.0"), "{texto}");
        }
    }
}

/// O serviço atende um pedido por vez, que é um arquivo; `guarda` diz o que ele faz com os dados.
fn servico(pasta: &Path, guarda: &str) {
    programa(
        pasta,
        "servico",
        &format!(
            "tudo=\nbloco=$(head -c 200000 /dev/zero | tr '\\0' x)\n\
             while :; do if [ -e pedido ]; then {guarda}; rm pedido; else sleep 0.005; fi; done"
        ),
    );
    programa(
        pasta,
        "trabalho",
        "touch pedido; while [ -e pedido ]; do sleep 0.005; done",
    );
}

fn memoria(pasta: &Path) -> (Option<i32>, String) {
    let args = [
        "memoria",
        "--servico",
        "./servico",
        "--por-lote",
        "3",
        "--",
        "./trabalho",
    ];
    medicao(pasta, &args)
}

#[test]
fn memoria_acha_o_vazamento_plantado() {
    let d = tempfile::tempdir().unwrap();
    servico(d.path(), "tudo=$tudo$bloco");
    let (codigo, texto) = memoria(d.path());
    assert_eq!(codigo, Some(1), "{texto}");
    assert!(texto.contains("não para de crescer"), "{texto}");
}

#[test]
fn memoria_passa_o_servico_que_nao_guarda() {
    let d = tempfile::tempdir().unwrap();
    servico(d.path(), "tudo=$bloco");
    let (codigo, texto) = memoria(d.path());
    assert_eq!(codigo, Some(0), "{texto}");
}

fn git(pasta: &Path, args: &[&str]) -> String {
    let s = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t.invalid"])
        .args(args)
        .current_dir(pasta)
        .output()
        .unwrap();
    assert!(
        s.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&s.stderr)
    );
    String::from_utf8(s.stdout).unwrap().trim().to_string()
}

#[test]
fn regressao_acha_a_versao_que_ficou_lenta_e_nao_deixa_copia() {
    let d = tempfile::tempdir().unwrap();
    git(d.path(), &["init", "-q", "-b", "master"]);
    for i in 0..12 {
        let corpo = match i {
            // A lentidão plantada.
            7.. => format!("echo nota: 150 # {i}"),
            4 => "exit 1".to_string(),
            _ => format!("echo nota: 100 # {i}"),
        };
        programa(d.path(), "prog", &corpo);
        git(d.path(), &["add", "-A"]);
        git(d.path(), &["commit", "-q", "-m", &format!("versão {i}")]);
    }
    let regressao = |boa: &str, lenta: &str| {
        let args = [
            "regressao",
            "--boa",
            boa,
            "--lenta",
            lenta,
            "--nota",
            "nota:",
            "--",
            "./prog",
        ];
        medicao(d.path(), &args)
    };
    let (codigo, texto) = regressao("HEAD~11", "HEAD");
    assert_eq!(codigo, Some(0), "{texto}");
    let fim = texto.split("a lentidão entrou aqui:").nth(1).unwrap();
    assert_eq!(fim.trim().lines().count(), 1, "{texto}");
    assert!(fim.contains("versão 7"), "{texto}");

    let (codigo, texto) = regressao("HEAD~11", "HEAD~6");
    assert_eq!(codigo, Some(1), "{texto}");
    assert_eq!(git(d.path(), &["worktree", "list"]).lines().count(), 1);
}
