//! Comando com fim marcado (76.9): o texto digitado termina com uma linha que imprime a
//! marca, o código de saída e a pasta. O eco do terminal mostra a marca partida em duas,
//! então só a saída de verdade casa.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Casca {
    Bash,
    PowerShell,
    Cmd,
}

impl Casca {
    pub fn do_programa(programa: &str) -> Option<Casca> {
        // Só o nome base importa: caminho, .exe e maiúsculas não mudam a casca.
        let base = programa.rsplit(['/', '\\']).next()?.to_ascii_lowercase();
        match base.strip_suffix(".exe").unwrap_or(&base) {
            "bash" | "sh" | "zsh" => Some(Casca::Bash),
            "powershell" | "pwsh" => Some(Casca::PowerShell),
            "cmd" => Some(Casca::Cmd),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fim {
    pub codigo: i32,
    pub pasta: String,
}

fn validar(comando: &str) -> Result<(), String> {
    if comando.trim().is_empty() {
        return Err("comando vazio".to_string());
    }
    if comando
        .chars()
        .any(|c| c.is_control() && c != '\n' && c != '\t')
    {
        return Err("comando com caractere de controle".to_string());
    }
    Ok(())
}

fn dividir_marca(marca: &str) -> (String, String) {
    let meio = marca.len() / 2;
    // Não partir no meio de um caractere UTF-8.
    let mut corte = meio;
    while corte > 0 && !marca.is_char_boundary(corte) {
        corte -= 1;
    }
    (marca[..corte].to_string(), marca[corte..].to_string())
}

/// Faz o shell avisar sozinho: env para bash/cmd, args para PowerShell.
///
/// Nunca troca variável que quem abriu já pôs em `env` (nome sem diferenciar
/// maiúsculas). O PowerShell só ganha o script quando todo argumento já
/// presente é `-NoLogo` ou `-NoProfile`; com `-Command` já presente, não muda.
pub fn integrar(casca: Casca, args: &mut Vec<String>, env: &mut Vec<(String, String)>) {
    fn tem_env(env: &[(String, String)], nome: &str) -> bool {
        env.iter().any(|(k, _)| k.eq_ignore_ascii_case(nome))
    }
    match casca {
        Casca::Bash => {
            // As duas andam juntas: só com o aviso de começo, o terminal ficaria "ocupado" para sempre.
            if !tem_env(env, "PROMPT_COMMAND") && !tem_env(env, "PS0") {
                env.push((
                    "PROMPT_COMMAND".into(),
                    r#"printf '\033]633;D;%s\007\033]633;P;PastaCrua=%s\007' "$?" "$PWD""#.into(),
                ));
                env.push(("PS0".into(), r#"\e]633;C\a"#.into()));
            }
        }
        Casca::Cmd => {
            if !tem_env(env, "PROMPT") {
                env.push(("PROMPT".into(), r#"$e]633;P;PastaCrua=$P$e\$P$G"#.into()));
            }
        }
        Casca::PowerShell => {
            if !args
                .iter()
                .all(|a| a.eq_ignore_ascii_case("-NoLogo") || a.eq_ignore_ascii_case("-NoProfile"))
            {
                return;
            }
            args.push("-NoExit".into());
            args.push("-Command".into());
            args.push(script_powershell().into());
        }
    }
}

/// Script do PowerShell: guarda o prompt original e o substitui por um que
/// emite as marcas 633. Sem aspas duplas: passa por linha de comando do Windows.
fn script_powershell() -> &'static str {
    concat!(
        "$global:zfPrompt=$function:prompt; ",
        "function global:prompt { ",
        "$zfOk=$?; ",
        "$zfCode=if ($zfOk) {0} elseif ($LASTEXITCODE) {$LASTEXITCODE} else {1}; ",
        "if ($null -ne $global:zfCodigo) { $zfCode=$global:zfCodigo; $global:zfCodigo=$null }; ",
        "[char]27+']633;D;'+$zfCode+[char]7+[char]27+']633;P;PastaCrua='+(Get-Location).ProviderPath+[char]7+(& $global:zfPrompt) ",
        "}"
    )
}

pub fn montar(casca: Casca, comando: &str, marca: &str) -> Result<String, String> {
    validar(comando)?;
    if marca.is_empty() || marca.contains(['.', '\r', '\n']) {
        return Err("marca inválida".to_string());
    }
    let (a, b) = dividir_marca(marca);
    let mut texto = comando.replace('\n', "\r");
    texto.push('\r');
    texto.push_str(&match casca {
        // `$?` é o primeiro argumento a ser expandido: ainda é o do comando da pessoa.
        // Guarda o código antes do printf e devolve o mesmo, para o prompt seguinte
        // (PROMPT_COMMAND) não ver o código do printf.
        Casca::Bash => format!(
            "zf=$?; printf 'ZF1.%s%s.%s.%s.FZ\\n' '{a}' '{b}' \"$zf\" \
             \"$(printf %s \"$PWD\" | od -An -tx1 | tr -d ' \\n')\"; (exit $zf)"
        ),
        // `$?` diz se deu certo; o código só existe quando quem rodou foi um programa.
        // Guarda em $global:zfCodigo para o prompt seguinte não perder o código.
        Casca::PowerShell => format!(
            "$zf=$?; $zc=if ($zf) {{0}} elseif ($LASTEXITCODE) {{$LASTEXITCODE}} else {{1}}; \
             $global:zfCodigo=$zc; \
             'ZF1.{{0}}{{1}}.{{2}}.{{3}}.FZ' -f '{a}','{b}',$zc,\
             (-join ([Text.Encoding]::UTF8.GetBytes((Get-Location).ProviderPath) | \
             ForEach-Object {{ $_.ToString('x2') }}))"
        ),
        Casca::Cmd if comando.contains('\n') => {
            return Err("cmd aceita só uma linha".to_string());
        }
        // `^` some na execução, então só a saída (não o eco) tem a marca inteira.
        Casca::Cmd => format!("echo ZF1.{a}^{b}.%errorlevel%.[%cd%].FZ"),
    });
    texto.push('\r');
    Ok(texto)
}

/// O primeiro marcador `ZF1.<marca>.<código>.<pasta>.FZ` completo: onde começa e o que diz.
pub fn achar_fim(texto_limpo: &str, marca: &str) -> Option<(usize, Fim)> {
    // O terminal pode quebrar a linha no meio do marcador: removemos \r e \n
    // só para procurar, mas o índice devolvido é o byte no texto original.
    let mut limpo = String::with_capacity(texto_limpo.len());
    let mut mapa: Vec<usize> = Vec::with_capacity(texto_limpo.len());
    for (i, c) in texto_limpo.char_indices() {
        if c == '\r' || c == '\n' {
            continue;
        }
        // Uma entrada por byte: o índice de `match_indices` é em bytes.
        mapa.extend(std::iter::repeat_n(i, c.len_utf8()));
        limpo.push(c);
    }
    let prefixo = format!("ZF1.{marca}.");
    limpo.match_indices(&prefixo).find_map(|(ini, _)| {
        let (codigo, resto) = limpo[ini + prefixo.len()..].split_once('.')?;
        Some((
            *mapa.get(ini)?,
            Fim {
                codigo: codigo.parse().ok()?,
                pasta: ler_pasta(resto)?,
            },
        ))
    })
}

/// Pasta em hexadecimal (bash e PowerShell) ou entre colchetes (cmd), seguida de `.FZ`.
fn ler_pasta(resto: &str) -> Option<String> {
    if let Some(r) = resto.strip_prefix('[') {
        return r.split_once("].FZ").map(|(pasta, _)| pasta.to_string());
    }
    let bytes = hex::decode(resto.split_once(".FZ")?.0).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Write;
    use std::process::{Command, Stdio};

    #[test]
    fn do_programa_varios_formatos() {
        assert_eq!(Casca::do_programa("bash"), Some(Casca::Bash));
        assert_eq!(Casca::do_programa("/bin/sh"), Some(Casca::Bash));
        assert_eq!(
            Casca::do_programa("C:\\Windows\\System32\\cmd.exe"),
            Some(Casca::Cmd)
        );
        assert_eq!(
            Casca::do_programa("POWERSHELL.EXE"),
            Some(Casca::PowerShell)
        );
        assert_eq!(Casca::do_programa("pwsh"), Some(Casca::PowerShell));
        assert_eq!(Casca::do_programa("fish"), None);
    }

    #[test]
    fn eco_nao_casa() {
        for (casca, prog) in [
            (Casca::Bash, "sh"),
            (Casca::PowerShell, "pwsh"),
            (Casca::Cmd, "cmd"),
        ] {
            let texto = montar(casca, "true", "MARCA").unwrap();
            assert!(achar_fim(&texto, "MARCA").is_none(), "{prog}: {texto:?}");
        }
    }

    #[test]
    fn marcador_com_quebra_no_meio() {
        let texto = "ZF1.MARCA.0.2f746d70.FZ";
        let quebrado = "ZF1.MA\r\nRCA.0.2f746d70.FZ";
        assert_eq!(achar_fim(quebrado, "MARCA"), achar_fim(texto, "MARCA"));
        assert_eq!(achar_fim(quebrado, "MARCA").unwrap().1.pasta, "/tmp");
    }

    #[test]
    fn incompleto_e_none() {
        assert_eq!(achar_fim("ZF1.MARCA.0.2f", "MARCA"), None);
        assert_eq!(achar_fim("ZF1.MARCA.0.2f746d70", "MARCA"), None);
        assert_eq!(achar_fim("ZF1.MARCA.0.2f746d70.F", "MARCA"), None);
    }

    #[test]
    fn pasta_com_espaco_e_acento_em_hex() {
        let pasta = "/tmp/pasta com acento ç";
        let hex: String = pasta.bytes().map(|b| format!("{b:02x}")).collect();
        let texto = format!("ZF1.M.3.{hex}.FZ");
        let (ini, fim) = achar_fim(&texto, "M").unwrap();
        assert_eq!(ini, 0);
        assert_eq!(fim.codigo, 3);
        assert_eq!(fim.pasta, pasta);
    }

    #[test]
    fn pasta_entre_colchetes_e_codigo_negativo() {
        let texto = "ZF1.M.-2.[/tmp/pasta com espaço].FZ";
        let (_, fim) = achar_fim(texto, "M").unwrap();
        assert_eq!(fim.codigo, -2);
        assert_eq!(fim.pasta, "/tmp/pasta com espaço");
    }

    #[test]
    fn integrar_bash_nao_troca_env_existente() {
        let mut args = Vec::new();
        let mut env = vec![("prompt_command".into(), "echo oi".into())];
        integrar(Casca::Bash, &mut args, &mut env);
        assert_eq!(env, vec![("prompt_command".into(), "echo oi".into())]);
    }

    #[test]
    fn integrar_bash_sem_env() {
        let mut args = Vec::new();
        let mut env = Vec::new();
        integrar(Casca::Bash, &mut args, &mut env);
        assert_eq!(
            env,
            vec![
                (
                    "PROMPT_COMMAND".into(),
                    r#"printf '\033]633;D;%s\007\033]633;P;PastaCrua=%s\007' "$?" "$PWD""#.into()
                ),
                ("PS0".into(), r#"\e]633;C\a"#.into()),
            ]
        );
    }

    #[test]
    fn integrar_cmd_nao_troca_env_existente() {
        let mut args = Vec::new();
        let mut env = vec![("prompt".into(), "$P$G".into())];
        integrar(Casca::Cmd, &mut args, &mut env);
        assert_eq!(env, vec![("prompt".into(), "$P$G".into())]);
        let mut env = Vec::new();
        integrar(Casca::Cmd, &mut args, &mut env);
        assert_eq!(
            env,
            vec![("PROMPT".into(), r#"$e]633;P;PastaCrua=$P$e\$P$G"#.into())]
        );
    }

    #[test]
    fn integrar_powershell_acrescenta_script() {
        let mut args = vec!["-NoLogo".into(), "-noprofile".into()];
        let mut env = Vec::new();
        integrar(Casca::PowerShell, &mut args, &mut env);
        assert_eq!(args[..2], ["-NoLogo", "-noprofile"]);
        assert_eq!(args[2], "-NoExit");
        assert_eq!(args[3], "-Command");
        let script = &args[4];
        assert!(!script.contains('"'), "{script:?}");
        assert!(
            script.contains("$global:zfPrompt=$function:prompt"),
            "{script:?}"
        );
        assert!(script.contains("function global:prompt"), "{script:?}");
        assert!(script.contains("[char]27+']633;D;'"), "{script:?}");
        assert!(script.contains("PastaCrua="), "{script:?}");
        assert!(script.contains("$global:zfCodigo"), "{script:?}");
    }

    #[test]
    fn integrar_powershell_com_command_nao_muda() {
        let mut args = vec!["-NoLogo".into(), "-Command".into(), "Get-Date".into()];
        let mut env = Vec::new();
        integrar(Casca::PowerShell, &mut args, &mut env);
        assert_eq!(args, vec!["-NoLogo", "-Command", "Get-Date"]);
    }

    #[test]
    fn montar_erros() {
        assert!(montar(Casca::Bash, " ", "M").is_err());
        assert!(montar(Casca::Bash, "a\rb", "M").is_err());
        assert!(montar(Casca::Cmd, "a\nb", "M").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn sh_de_verdade() {
        let texto = montar(Casca::Bash, "cd /tmp\nfalse", "M").unwrap();
        let mut filho = Command::new("sh")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        filho
            .stdin
            .take()
            .unwrap()
            .write_all(texto.replace('\r', "\n").as_bytes())
            .unwrap();
        let saida = filho.wait_with_output().unwrap();
        let texto_limpo = String::from_utf8_lossy(&saida.stdout);
        let (_, fim) = achar_fim(&texto_limpo, "M").unwrap();
        assert_eq!(fim.codigo, 1);
        assert_eq!(fim.pasta, "/tmp");
    }
}
