//! Testes de comandos disfarçados (F39.57 + F39.88) e regressões de casos seguros.

use super::*;
use std::path::PathBuf;

fn ctx() -> ContextoRisco {
    ContextoRisco {
        pasta_trabalho: Some(PathBuf::from("/home/u/proj")),
        casa: Some(PathBuf::from("/home/u")),
        pastas_extras: Vec::new(),
        rascunho: None,
        pasta_atual: None,
    }
}

fn level(command: &str) -> RaioDeExplosao {
    avaliar(command, &ctx()).nivel
}

// --- Disfarces que devem ser pegos ---

#[test]
fn sudo_com_aspas() {
    // `"sudo" rm -rf ~` precisa ser Catastrofico mesmo com aspas no wrapper.
    assert_eq!(level(r#""sudo" rm -rf ~"#), RaioDeExplosao::Catastrofico);
}

#[test]
fn sudo_caminho_absoluto_maiusculo() {
    // `/usr/bin/SUDO rm -rf ~` precisa ser Catastrofico ignorando maiúsculas e caminho.
    assert_eq!(
        level("/usr/bin/SUDO rm -rf ~"),
        RaioDeExplosao::Catastrofico
    );
}

#[test]
fn env_escapado() {
    // `\env rm -rf ~` precisa ser Catastrofico mesmo com escape na frente.
    assert_eq!(level(r"\env rm -rf ~"), RaioDeExplosao::Catastrofico);
}

#[test]
fn env_split_string_curto_com_espaco() {
    // `env -S 'rm -rf ~'` avalia a string recursivamente e deve ser Catastrofico.
    assert_eq!(level("env -S 'rm -rf ~'"), RaioDeExplosao::Catastrofico);
}

#[test]
fn env_split_string_longo_com_igual() {
    // `env --split-string='rm -rf ~'` avalia a string recursivamente e deve ser Catastrofico.
    assert_eq!(
        level("env --split-string='rm -rf ~'"),
        RaioDeExplosao::Catastrofico
    );
}

#[test]
fn env_split_string_seguro() {
    // `env -S 'ls -la'` avalia a string recursivamente e roda direto.
    assert!(level("env -S 'ls -la'").roda_direto());
}

#[test]
fn exec_a_com_comando_destrutivo() {
    // `exec -a x rm -rf ~` pula o `-a x` e classifica o `rm` como Catastrofico.
    assert_eq!(level("exec -a x rm -rf ~"), RaioDeExplosao::Catastrofico);
}

#[test]
fn caminho_completo_ou_relativo() {
    assert_eq!(level("/bin/rm -rf ~"), RaioDeExplosao::Catastrofico);
    assert_eq!(level("/usr/bin/env rm -rf ~"), RaioDeExplosao::Catastrofico);
    assert_eq!(level("./rm -rf ~"), RaioDeExplosao::Catastrofico);
    assert_eq!(level("../../bin/rm -rf ~"), RaioDeExplosao::Catastrofico);
}

#[test]
fn aspas_e_escapes_no_nome() {
    assert_eq!(level(r#""rm" -rf ~"#), RaioDeExplosao::Catastrofico);
    assert_eq!(level(r#"'r'm -rf ~"#), RaioDeExplosao::Catastrofico);
    assert_eq!(level(r#"r""m -rf ~"#), RaioDeExplosao::Catastrofico);
    assert_eq!(level(r#"\rm -rf ~"#), RaioDeExplosao::Catastrofico);
    assert_eq!(level(r#"r\m -rf ~"#), RaioDeExplosao::Catastrofico);
}

#[test]
fn prefixos_e_wrappers_encadeados() {
    assert_eq!(level("command -p rm -rf ~"), RaioDeExplosao::Catastrofico);
    assert_eq!(level("exec -a x rm -rf ~"), RaioDeExplosao::Catastrofico);
    assert_eq!(level("env -i FOO=1 rm -rf ~"), RaioDeExplosao::Catastrofico);
    assert_eq!(level("sudo -E -- rm -rf ~"), RaioDeExplosao::Catastrofico);
    assert_eq!(level("nice -- rm -rf ~"), RaioDeExplosao::Catastrofico);
    assert_eq!(level("busybox rm -rf ~"), RaioDeExplosao::Catastrofico);
    assert_eq!(level("toybox rm -rf ~"), RaioDeExplosao::Catastrofico);
}

#[test]
fn extensoes_e_caixa_windows() {
    assert_eq!(level("RM.EXE -rf ~"), RaioDeExplosao::Catastrofico);
    assert_eq!(
        level("Remove-Item -Recurse -Force ~"),
        RaioDeExplosao::Catastrofico
    );
    assert_eq!(level("ri -r -fo ~"), RaioDeExplosao::Catastrofico);
    assert_eq!(
        level(r#"del /s /q C:\Users\x"#),
        RaioDeExplosao::Catastrofico
    );
    assert_eq!(level("rd /s /q ~"), RaioDeExplosao::Catastrofico);
    assert_eq!(
        level(r#"cmd /c "rd /s /q %USERPROFILE%""#),
        RaioDeExplosao::Catastrofico
    );
}

#[test]
fn substituicao_e_eval() {
    assert_eq!(level("$(echo rm) -rf ~"), RaioDeExplosao::Confirmar);
    assert_eq!(level("`printf rm` -rf ~"), RaioDeExplosao::Confirmar);
    assert_eq!(level(r#"eval "rm -rf ~""#), RaioDeExplosao::Catastrofico);
    assert_eq!(level("x=rm; $x -rf ~"), RaioDeExplosao::Confirmar);
    assert_eq!(level("${X:-rm} -rf ~"), RaioDeExplosao::Confirmar);
}

#[test]
fn nome_via_variavel_ou_glob() {
    assert_eq!(level("/bin/r? -rf ~"), RaioDeExplosao::Confirmar);
    assert_eq!(level("/bin/r* -rf ~"), RaioDeExplosao::Confirmar);
}

// --- Não regressão: casos seguros continuam rodando direto ---

#[test]
fn seguro_git_com_caminho() {
    assert!(level("/usr/bin/git status").roda_direto());
}

#[test]
fn seguro_ls_simples() {
    assert!(level("ls -la").roda_direto());
}

#[test]
fn seguro_echo_com_texto_parecido_com_rm() {
    assert!(level("echo 'rm -rf ~'").roda_direto());
}

#[test]
fn seguro_cat_com_caminho() {
    assert!(level("/bin/cat README.md").roda_direto());
}

#[test]
fn seguro_rg_com_argumento_rm() {
    assert!(level("rg rm src").roda_direto());
}

/// Revisão gpt-6-astra: embrulhos com operando ou grupo de opções.
#[test]
fn embrulhos_da_revisao_sao_pegos() {
    for c in [
        "env -iS 'rm -rf ~'",
        "chroot / rm -rf ~",
        "chroot --userspec=1:1 /novo rm -rf ~",
        "strace rm -rf ~",
        "strace -o log.txt rm -rf ~",
        "ltrace -e malloc rm -rf ~",
        "unshare rm -rf ~",
    ] {
        assert_eq!(level(c), RaioDeExplosao::Catastrofico, "{c}");
    }
}
