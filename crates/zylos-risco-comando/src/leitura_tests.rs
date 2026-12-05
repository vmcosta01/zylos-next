use super::*;

macro_rules! assert_leitura {
    ($cmd:expr, $progs:expr, $caminhos:expr) => {
        let res = somente_leitura($cmd).expect(concat!("deveria ser leitura: ", $cmd));
        assert_eq!(res.programas, $progs, "programas divergem em: {}", $cmd);
        assert_eq!(res.caminhos, $caminhos, "caminhos divergem em: {}", $cmd);
    };
}

macro_rules! assert_nao_leitura {
    ($cmd:expr) => {
        assert!(
            somente_leitura($cmd).is_none(),
            "nao deveria ser leitura: {}",
            $cmd
        );
    };
}

#[test]
fn leitura_ls_simples() {
    assert_leitura!("ls", vec!["ls"], vec![] as Vec<String>);
}

#[test]
fn leitura_ls_caminho() {
    assert_leitura!("ls /tmp", vec!["ls"], vec!["/tmp".to_string()]);
}

#[test]
fn leitura_cat_arquivo() {
    assert_leitura!("cat foo.txt", vec!["cat"], vec!["foo.txt".to_string()]);
}

#[test]
fn leitura_git_status() {
    assert_leitura!("git status", vec!["git status"], vec![] as Vec<String>);
}

#[test]
fn leitura_git_log_pipe_head() {
    assert_leitura!(
        "git log | head",
        vec!["git log".to_string(), "head".to_string()],
        vec![] as Vec<String>
    );
}

#[test]
fn leitura_grep_arquivos() {
    assert_leitura!(
        "grep padrao arquivo.txt",
        vec!["grep"],
        vec!["arquivo.txt".to_string()]
    );
}

#[test]
fn leitura_rg_multiplos_arquivos() {
    assert_leitura!(
        "rg termo a.txt b.txt",
        vec!["rg"],
        vec!["a.txt".to_string(), "b.txt".to_string()]
    );
}

#[test]
fn leitura_find_diretorio() {
    assert_leitura!("find . -name '*.rs'", vec!["find"], vec![".".to_string()]);
}

#[test]
fn leitura_sed_n() {
    assert_leitura!(
        "sed -n '1,5p' arq.txt",
        vec!["sed"],
        vec!["arq.txt".to_string()]
    );
}

#[test]
fn leitura_cargo_metadata() {
    assert_leitura!(
        "cargo metadata",
        vec!["cargo metadata"],
        vec![] as Vec<String>
    );
}

#[test]
fn leitura_git_branch_lista() {
    assert_leitura!("git branch -a", vec!["git branch -a"], vec![] as Vec<String>);
}

#[test]
fn leitura_git_diff_arquivo() {
    assert_leitura!(
        "git diff main.rs",
        vec!["git diff main.rs"],
        vec!["main.rs".to_string()]
    );
}

#[test]
fn leitura_echo_sem_redirecionamento() {
    assert_leitura!("echo oi", vec!["echo"], vec![] as Vec<String>);
}

#[test]
fn leitura_pwd_e_date() {
    assert_leitura!(
        "pwd && date",
        vec!["pwd".to_string(), "date".to_string()],
        vec![] as Vec<String>
    );
}

#[test]
fn leitura_powershell_gci() {
    assert_leitura!(
        "Get-ChildItem C:\\temp",
        vec!["get-childitem"],
        vec!["C:\\temp".to_string()]
    );
}

#[test]
fn nao_leitura_git_status_redireciona() {
    assert_nao_leitura!("git status > x");
}

#[test]
fn nao_leitura_cat_pipe_sh() {
    assert_nao_leitura!("cat a | sh");
}

#[test]
fn nao_leitura_curl() {
    assert_nao_leitura!("curl http://x");
}

#[test]
fn nao_leitura_find_delete() {
    assert_nao_leitura!("find . -delete");
}

#[test]
fn nao_leitura_sed_inplace() {
    assert_nao_leitura!("sed -i s/a/b/ f");
}

#[test]
fn nao_leitura_git_branch_deleta() {
    assert_nao_leitura!("git branch -D x");
}

#[test]
fn nao_leitura_git_config_exec() {
    assert_nao_leitura!("git -c core.pager=sh log");
}

#[test]
fn nao_leitura_atribuicao_variavel() {
    assert_nao_leitura!("FOO=1 ls");
}

#[test]
fn nao_leitura_substituicao_comando() {
    assert_nao_leitura!("ls $(echo /)");
}

#[test]
fn nao_leitura_awk() {
    assert_nao_leitura!("awk '{print}' f");
}

#[test]
fn nao_leitura_git_diff_output() {
    assert_nao_leitura!("git diff --output=x");
}

#[test]
fn nao_leitura_rm_rf() {
    assert_nao_leitura!("rm -rf x");
}

#[test]
fn nao_leitura_wget() {
    assert_nao_leitura!("wget http://x");
}

#[test]
fn nao_leitura_fundo_e_rm() {
    assert_nao_leitura!("cat a & rm b");
}

#[test]
fn nao_leitura_python() {
    assert_nao_leitura!("python -c 1");
}
