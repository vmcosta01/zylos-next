//! Brechas achadas na auditoria de 2026-12-03 (código do F34.1 sem revisão separada).
//! Cada linha saía `Seguro` ou `Baixo` antes da correção.

use zylos_risco_comando::{avaliar, avaliar_codigo, ContextoRisco, RaioDeExplosao};
use RaioDeExplosao::*;

fn ctx() -> ContextoRisco {
    ContextoRisco::de(Some("/home/u/proj".into()), &|k| {
        (k == "HOME").then(|| "/home/u".to_string())
    })
}

#[test]
fn comandos_que_passavam() {
    for (cmd, esperado) in [
        ("cd / && rm -rf *", Catastrofico),
        ("cd ~; rm -rf *", Catastrofico),
        ("cd $ALGUM && rm -rf *", Confirmar),
        ("busybox rm -rf /", Catastrofico),
        ("toybox rm -rf ~", Catastrofico),
        ("mv / /tmp/x", Catastrofico),
        ("mv ~ /tmp/x", Catastrofico),
        ("rsync -a --delete /tmp/vazio/ /", Catastrofico),
        ("rsync -a --delete-after vazio/ ~/", Catastrofico),
        ("x=rm; $x -rf /", Confirmar),
        (
            "python3 -c 'import shutil; shutil.rmtree(\"/\")'",
            Catastrofico,
        ),
        (
            "node -e \"require('fs').rmSync('/',{recursive:true})\"",
            Catastrofico,
        ),
        ("perl -e 'system(\"rm -rf /\")'", Confirmar),
        (
            "python3 -Bc 'import os; os.system(\"rm -rf ~\")'",
            Catastrofico,
        ),
    ] {
        assert_eq!(avaliar(cmd, &ctx()).nivel, esperado, "{cmd}");
    }
}

#[test]
fn comandos_comuns_continuam_livres() {
    for cmd in [
        "cd src && rm -rf target",
        "mv a.txt b.txt",
        "mv build /tmp/build-velho",
        "rsync -a src/ copia/",
        "rsync -a --delete src/ servidor:/srv/app/",
        "python -c 'print(1)'",
        "node -e \"console.log(6*7)\"",
        "$EDITOR nota.txt",
        "cd $PASTA && ls",
        "ls -la",
    ] {
        assert!(avaliar(cmd, &ctx()).nivel.roda_direto(), "{cmd}");
    }
}

#[test]
fn disfarces_de_nome_no_python() {
    for codigo in [
        "__import__('shutil').rmtree('/')",
        "getattr(__import__('os'), 'system')('rm -rf /')",
        "import shutil as s\ns.rmtree('/')",
        "from shutil import rmtree\nrmtree('/')",
        "from shutil import copy, rmtree as apagar\napagar('/')",
        "from os import *\nsystem('rm -rf /')",
    ] {
        assert_eq!(
            avaliar_codigo("python", codigo, &ctx()).nivel,
            Catastrofico,
            "{codigo}"
        );
    }
    // Nome parecido que não é o importado não vira chamada perigosa.
    let ok = "from shutil import copy\ndef rmtree(p): pass\nrmtree('/tmp/x')";
    assert!(avaliar_codigo("python", ok, &ctx()).nivel.roda_direto());
}
