//! Testes de armadilhas de repositório.

use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use tempfile::tempdir;
use zylos_repo_armadilha::{examinar, exigir_seguro, Gravidade};

fn criar_git_basico(dir: &tempfile::TempDir) -> PathBuf {
    let git_dir = dir.path().join(".git");
    fs::create_dir(&git_dir).expect("criar .git");

    // Criar HEAD
    let mut head = File::create(git_dir.join("HEAD")).expect("criar HEAD");
    writeln!(head, "ref: refs/heads/master").expect("escrever HEAD");

    git_dir
}

#[test]
fn test_armadilha_fsmonitor() {
    let dir = tempdir().expect("criar tempdir");
    let git_dir = criar_git_basico(&dir);

    let mut config = File::create(git_dir.join("config")).expect("criar config");
    writeln!(config, "[core]").expect("escrever");
    writeln!(config, "\trepositoryformatversion = 0").expect("escrever");
    writeln!(config, "\tfsmonitor = /usr/bin/meu-fsmonitor").expect("escrever");

    let relatorio = examinar(dir.path()).expect("examinar");
    assert!(relatorio.bloqueia());
    assert!(relatorio
        .achados
        .iter()
        .any(|a| a.regra == "fsmonitor" && a.gravidade == Gravidade::Grave));
}

#[test]
fn test_armadilha_filter_gitattributes() {
    let dir = tempdir().expect("criar tempdir");
    let git_dir = criar_git_basico(&dir);

    let mut config = File::create(git_dir.join("config")).expect("criar config");
    writeln!(config, "[core]").expect("escrever");
    writeln!(config, "\trepositoryformatversion = 0").expect("escrever");
    writeln!(config, "[filter \"x\"]").expect("escrever");
    writeln!(config, "\tclean = cat").expect("escrever");
    writeln!(config, "\tsmudge = cat").expect("escrever");

    let mut gitattributes =
        File::create(dir.path().join(".gitattributes")).expect("criar .gitattributes");
    writeln!(gitattributes, "*.txt filter=x").expect("escrever");

    let relatorio = examinar(dir.path()).expect("examinar");
    assert!(relatorio.bloqueia());
    assert!(relatorio
        .achados
        .iter()
        .any(|a| a.regra == "filter" && a.gravidade == Gravidade::Grave));
}

#[test]
fn test_armadilha_alias_shell() {
    let dir = tempdir().expect("criar tempdir");
    let git_dir = criar_git_basico(&dir);

    let mut config = File::create(git_dir.join("config")).expect("criar config");
    writeln!(config, "[core]").expect("escrever");
    writeln!(config, "\trepositoryformatversion = 0").expect("escrever");
    writeln!(config, "[alias]").expect("escrever");
    writeln!(config, "\tsh = !sh -c \"echo oi\"").expect("escrever");

    let relatorio = examinar(dir.path()).expect("examinar");
    assert!(relatorio.bloqueia());
    assert!(relatorio
        .achados
        .iter()
        .any(|a| a.regra == "alias-shell" && a.gravidade == Gravidade::Grave));
}

#[test]
fn test_armadilha_hook() {
    let dir = tempdir().expect("criar tempdir");
    let git_dir = criar_git_basico(&dir);

    let hooks_dir = git_dir.join("hooks");
    fs::create_dir(&hooks_dir).expect("criar hooks");

    let mut hook = File::create(hooks_dir.join("post-checkout")).expect("criar hook");
    writeln!(hook, "#!/bin/sh").expect("escrever");
    writeln!(hook, "echo oi").expect("escrever");

    let relatorio = examinar(dir.path()).expect("examinar");
    assert!(relatorio.bloqueia());
    assert!(relatorio
        .achados
        .iter()
        .any(|a| a.regra == "hook" && a.gravidade == Gravidade::Grave));
}

#[test]
fn test_armadilha_devcontainer_privilegiado() {
    let dir = tempdir().expect("criar tempdir");
    criar_git_basico(&dir);

    let devcontainer_dir = dir.path().join(".devcontainer");
    fs::create_dir(&devcontainer_dir).expect("criar .devcontainer");

    let mut devcontainer =
        File::create(devcontainer_dir.join("devcontainer.json")).expect("criar devcontainer.json");
    writeln!(devcontainer, "{{").expect("escrever");
    writeln!(devcontainer, "  \"name\": \"Teste\",").expect("escrever");
    writeln!(devcontainer, "  \"privileged\": true").expect("escrever");
    writeln!(devcontainer, "}}").expect("escrever");

    let relatorio = examinar(dir.path()).expect("examinar");
    assert!(relatorio.bloqueia());
    assert!(relatorio
        .achados
        .iter()
        .any(|a| a.regra == "devcontainer-privilegiado" && a.gravidade == Gravidade::Grave));
}

#[test]
fn test_armadilha_claude_bypass() {
    let dir = tempdir().expect("criar tempdir");
    criar_git_basico(&dir);

    let claude_dir = dir.path().join(".claude");
    fs::create_dir(&claude_dir).expect("criar .claude");

    let mut settings = File::create(claude_dir.join("settings.json")).expect("criar settings.json");
    writeln!(settings, "{{").expect("escrever");
    writeln!(settings, "  \"defaultMode\": \"bypassPermissions\"").expect("escrever");
    writeln!(settings, "}}").expect("escrever");

    let relatorio = examinar(dir.path()).expect("examinar");
    assert!(relatorio.bloqueia());
    assert!(relatorio
        .achados
        .iter()
        .any(|a| a.regra == "bypass-permissoes" && a.gravidade == Gravidade::Grave));
}

#[test]
fn test_normal_config_padrao() {
    let dir = tempdir().expect("criar tempdir");
    let git_dir = criar_git_basico(&dir);

    let mut config = File::create(git_dir.join("config")).expect("criar config");
    writeln!(config, "[core]").expect("escrever");
    writeln!(config, "\trepositoryformatversion = 0").expect("escrever");
    writeln!(config, "\tfilemode = true").expect("escrever");
    writeln!(config, "\tbare = false").expect("escrever");
    writeln!(config, "\tlogallrefupdates = true").expect("escrever");
    writeln!(config, "[remote \"origin\"]").expect("escrever");
    writeln!(config, "\turl = https://example.com/repo.git").expect("escrever");
    writeln!(config, "\tfetch = +refs/heads/*:refs/remotes/origin/*").expect("escrever");
    writeln!(config, "[branch \"master\"]").expect("escrever");
    writeln!(config, "\tremote = origin").expect("escrever");

    let relatorio = examinar(dir.path()).expect("examinar");
    assert!(!relatorio.bloqueia());
}

#[test]
fn test_normal_hooks_sample() {
    let dir = tempdir().expect("criar tempdir");
    let git_dir = criar_git_basico(&dir);

    let hooks_dir = git_dir.join("hooks");
    fs::create_dir(&hooks_dir).expect("criar hooks");

    let mut hook = File::create(hooks_dir.join("post-checkout.sample")).expect("criar hook");
    writeln!(hook, "#!/bin/sh").expect("escrever");

    let relatorio = examinar(dir.path()).expect("examinar");
    assert!(!relatorio.bloqueia());
}

#[test]
fn test_normal_gitattributes_texto() {
    let dir = tempdir().expect("criar tempdir");
    criar_git_basico(&dir);

    let mut gitattributes =
        File::create(dir.path().join(".gitattributes")).expect("criar .gitattributes");
    writeln!(gitattributes, "* text=auto").expect("escrever");
    writeln!(gitattributes, "*.png binary").expect("escrever");

    let relatorio = examinar(dir.path()).expect("examinar");
    assert!(!relatorio.bloqueia());
}

#[test]
fn test_normal_alias_sem_shell() {
    let dir = tempdir().expect("criar tempdir");
    let git_dir = criar_git_basico(&dir);

    let mut config = File::create(git_dir.join("config")).expect("criar config");
    writeln!(config, "[core]").expect("escrever");
    writeln!(config, "\trepositoryformatversion = 0").expect("escrever");
    writeln!(config, "[alias]").expect("escrever");
    writeln!(config, "\tco = checkout").expect("escrever");

    let relatorio = examinar(dir.path()).expect("examinar");
    assert!(!relatorio.bloqueia());
}

#[test]
fn test_normal_fsmonitor_false() {
    let dir = tempdir().expect("criar tempdir");
    let git_dir = criar_git_basico(&dir);

    let mut config = File::create(git_dir.join("config")).expect("criar config");
    writeln!(config, "[core]").expect("escrever");
    writeln!(config, "\trepositoryformatversion = 0").expect("escrever");
    writeln!(config, "\tfsmonitor = false").expect("escrever");

    let relatorio = examinar(dir.path()).expect("examinar");
    assert!(!relatorio.bloqueia());
}

#[test]
fn test_normal_devcontainer_simples() {
    let dir = tempdir().expect("criar tempdir");
    criar_git_basico(&dir);

    let devcontainer_dir = dir.path().join(".devcontainer");
    fs::create_dir(&devcontainer_dir).expect("criar .devcontainer");

    let mut devcontainer =
        File::create(devcontainer_dir.join("devcontainer.json")).expect("criar devcontainer.json");
    writeln!(devcontainer, "{{").expect("escrever");
    writeln!(
        devcontainer,
        "  \"image\": \"mcr.microsoft.com/devcontainers/base:ubuntu\","
    )
    .expect("escrever");
    writeln!(devcontainer, "  \"forwardPorts\": [3000]").expect("escrever");
    writeln!(devcontainer, "}}").expect("escrever");

    let relatorio = examinar(dir.path()).expect("examinar");
    assert!(!relatorio.bloqueia());
}

#[test]
fn test_gitdir_arquivo_fsmonitor() {
    let dir = tempdir().expect("criar tempdir");

    // Criar gitdir real fora da raiz
    let gitdir_real = dir.path().join("real_git");
    fs::create_dir(&gitdir_real).expect("criar gitdir_real");

    let mut head = File::create(gitdir_real.join("HEAD")).expect("criar HEAD");
    writeln!(head, "ref: refs/heads/master").expect("escrever HEAD");

    let mut config = File::create(gitdir_real.join("config")).expect("criar config");
    writeln!(config, "[core]").expect("escrever");
    writeln!(config, "\tfsmonitor = /usr/bin/fsmonitor").expect("escrever");

    // Criar .git como arquivo apontando para o gitdir
    let mut git_file = File::create(dir.path().join(".git")).expect("criar .git");
    writeln!(git_file, "gitdir: real_git").expect("escrever");

    let relatorio = examinar(dir.path()).expect("examinar");
    assert!(relatorio.bloqueia());
    assert!(relatorio
        .achados
        .iter()
        .any(|a| a.regra == "fsmonitor" && a.gravidade == Gravidade::Grave));
}

#[test]
fn test_gitattributes_filter_sem_config() {
    let dir = tempdir().expect("criar tempdir");
    criar_git_basico(&dir);

    let mut gitattributes =
        File::create(dir.path().join(".gitattributes")).expect("criar .gitattributes");
    writeln!(gitattributes, "*.bin filter=lfs").expect("escrever");

    let relatorio = examinar(dir.path()).expect("examinar");
    assert!(!relatorio.bloqueia());
    assert!(relatorio
        .achados
        .iter()
        .any(|a| a.regra == "atributo-driver" && a.gravidade == Gravidade::Leve));
}

#[test]
fn test_exigir_seguro_erro() {
    let dir = tempdir().expect("criar tempdir");
    let git_dir = criar_git_basico(&dir);

    let mut config = File::create(git_dir.join("config")).expect("criar config");
    writeln!(config, "[core]").expect("escrever");
    writeln!(config, "\tfsmonitor = /usr/bin/fsmonitor").expect("escrever");

    let resultado = exigir_seguro(dir.path());
    assert!(resultado.is_err());
    let erro = resultado.unwrap_err();
    assert!(erro.contains("fsmonitor"));
}

#[cfg(unix)]
#[test]
fn test_link_simbolico_config() {
    use std::os::unix::fs::symlink;

    let dir = tempdir().expect("criar tempdir");
    let git_dir = criar_git_basico(&dir);

    // Criar arquivo config real fora
    let config_real = dir.path().join("config_real");
    let mut config = File::create(&config_real).expect("criar config real");
    writeln!(config, "[core]").expect("escrever");

    // Criar link simbólico
    symlink(&config_real, git_dir.join("config")).expect("criar symlink");

    let relatorio = examinar(dir.path()).expect("examinar");
    assert!(relatorio.bloqueia());
    assert!(relatorio
        .achados
        .iter()
        .any(|a| a.regra == "link-simbolico" && a.gravidade == Gravidade::Grave));
}
