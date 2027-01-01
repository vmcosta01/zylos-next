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
    assert_leitura!("git branch -a", vec!["git branch"], vec![] as Vec<String>);
}

#[test]
fn leitura_git_diff_arquivo() {
    assert_leitura!(
        "git diff main.rs",
        vec!["git diff"],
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
        vec!["C:/temp".to_string()]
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

/// Casos da revisão Opus do T2: opções que gravam, rodam programa ou vazam segredo.
#[test]
fn nao_leitura_opcoes_que_gravam_ou_rodam() {
    for comando in [
        "rg --pre ./x.sh segredo .",
        "rg --pre=./x.sh segredo .",
        "ag --pager ./x.sh termo",
        "tree -o saida.txt",
        "tree --output=saida.txt",
        "sort -o/tmp/x entrada.txt",
        "sort -uo saida entrada.txt",
        "sort --output=/tmp/x entrada.txt",
        "sort --compress-program=./x entrada.txt",
        "diff --output=/tmp/x a b",
        "uniq lista.txt saida.txt",
        "sed -n -f script.sed entrada.txt",
        "sed -n --file=script.sed entrada.txt",
        "git grep -O./x texto",
        "git grep --open-files-in-pager=./x texto",
        "git log --ext-diff HEAD",
        "git log --textconv HEAD",
        "git --config-env=core.pager=X log",
        "git tag v1.0-nova",
        "date -s 2000-01-01",
        "date --set=2000-01-01",
        "file -C -m magia",
        "env",
        "printenv",
        "cat ~/.ssh/id_rsa",
        "cat .env",
        "grep senha /etc/shadow",
        "head chave.pem",
    ] {
        assert!(
            somente_leitura(comando).is_none(),
            "devia exigir aprovação: {comando}"
        );
    }
}

#[test]
fn leitura_continua_valendo_depois_da_revisao() {
    for comando in [
        "rg termo src",
        "tree -L 2",
        "sort -u lista.txt",
        "uniq lista.txt",
        "date +%Y",
        "git tag -l",
        "git tag",
        "git log --oneline -5",
        "sed -n 1,5p arquivo.txt",
    ] {
        assert!(
            somente_leitura(comando).is_some(),
            "devia ser leitura: {comando}"
        );
    }
}

#[test]
fn sed_olha_so_o_script() {
    assert!(somente_leitura("sed -n 1,5p /home/dev/relatorio-web.txt").is_some());
    for c in [
        "sed -n 's/a/b/w saida' f.txt",
        "sed -n -e p -e 'w x' f.txt",
        "sed -n --expression=1e f.txt",
    ] {
        assert!(somente_leitura(c).is_none(), "{c}");
    }
}

#[test]
fn senha_disfarcada_nao_e_leitura_livre() {
    for c in [
        "cat ~/.ss''h/config",
        "cat .e\"nv\"",
        "cat .e*",
        "cat {.env,x}",
        "ls /home/u/.ssh",
        "head -c 9 .e?v",
        "grep -R senha .",
        "grep -rR senha .",
        "grep --dereference-recursive x .",
        "rg -L senha",
        "rg --follow senha",
        "ag -f senha",
        "find -L . -name x",
        "find . -follow",
        "tree -l",
        "du -L .",
        "ls -RL .",
        "ls -R -L .",
    ] {
        assert!(somente_leitura(c).is_none(), "{c}");
    }
    for c in [
        "grep -L x a.txt",
        "grep -rn x src",
        "rg -l x src",
        "rg '[a-z]+' src",
        "ls -L a",
        "ls *.rs",
        "du -sh .",
        "tree -L 2",
        "find . -name '*.rs'",
    ] {
        assert!(somente_leitura(c).is_some(), "{c}");
    }
    for c in [
        "C:\\Users\\u\\.ssh",
        ".env::$DATA",
        ".env. ",
        "a/.aws/x",
        "chave.pem",
    ] {
        assert!(caminho_sensivel(c), "{c}");
    }
    assert!(!caminho_sensivel("src/ambiente.rs"));
    let l = somente_leitura("grep --file=a.txt x b.txt").unwrap();
    assert_eq!(l.palavras, ["--file=a.txt", "a.txt", "x", "b.txt"]);
}
