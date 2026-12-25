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
    pub pasta: Option<String>,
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

pub fn montar(
    casca: Casca,
    comando: &str,
    marca: &str,
    avisa_pasta: bool,
) -> Result<String, String> {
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
            "zf=$?; printf '\\033]633;ZF1.%s%s.%s.%s.FZ\\007' '{a}' '{b}' \"$zf\" \
             \"$(printf %s \"$PWD\" | od -An -v -tx1 | tr -d ' \\n')\"; (exit $zf)"
        ),
        // `$?` diz se deu certo; o código só existe quando quem rodou foi um programa.
        // Guarda em $global:zfCodigo para o prompt seguinte não perder o código.
        Casca::PowerShell => format!(
            "$zf=$?; $zc=if ($zf) {{0}} elseif ($LASTEXITCODE) {{$LASTEXITCODE}} else {{1}}; \
             $global:zfCodigo=$zc; \
             [Console]::Write([char]27+']633;ZF1.{a}'+'{b}.'+$zc+'.'+\
             (-join ([Text.Encoding]::UTF8.GetBytes((Get-Location).ProviderPath) | \
             ForEach-Object {{ $_.ToString('x2') }}))+'.FZ'+[char]7)"
        ),
        Casca::Cmd if comando.contains('\n') => {
            return Err("cmd aceita só uma linha".to_string());
        }
        // `^` some na execução, então só a saída (não o eco) tem a marca inteira.
        // Se o shell já avisou a pasta, o marcador não precisa trazê-la.
        Casca::Cmd if !avisa_pasta => format!("echo ZF1.{a}^{b}.%errorlevel%.[%cd%].FZ"),
        Casca::Cmd => format!("echo ZF1.{a}^{b}.%errorlevel%.[].FZ"),
    });
    texto.push('\r');
    Ok(texto)
}

/// O primeiro marcador completo: a saída limpa que veio antes dele e o que ele diz.
///
/// Recebe o texto bruto do terminal. Bash e PowerShell mandam o marcador numa OSC; o cmd, como
/// texto comum.
pub fn achar_fim(bruto: &str, marca: &str) -> Option<(String, Fim)> {
    if let Some((ini, fim)) = achar_osc(bruto, marca) {
        return Some((saida_do_comando(&bruto[..ini], marca), fim));
    }
    let bruto = quebras_de_cursor(bruto);
    if let Some(ini) = bruto.find(&format!("ZF1.{marca}.")) {
        let (_, fim) = achar_texto(&crate::sem_ansi(&bruto[ini..]), marca)?;
        return Some((saida_do_comando(&bruto[..ini], marca), fim));
    }
    // Terminal estreito: o marcador do cmd veio partido no bruto.
    let limpo = crate::sem_ansi(&bruto);
    let (ini, fim) = achar_texto(&limpo, marca)?;
    Some((sem_eco(&limpo[..ini], marca), fim))
}

/// O que veio antes do marcador, limpo e sem o que há do prompt seguinte ao comando em
/// diante: dali até o marcador só existe o eco do nosso script.
fn saida_do_comando(antes: &str, marca: &str) -> String {
    let corte = antes
        .rfind("\x1b]633;D")
        .or_else(|| antes.rfind("\x1b]633;P;PastaCrua="))
        .unwrap_or(antes.len());
    sem_eco(&crate::sem_ansi(&antes[..corte]), marca)
}

/// Troca por `\n` o salto do cursor para a coluna 1 (`ESC[5;1H` ou `ESC[5H`): o Windows muda
/// de linha assim, e a última linha da saída grudaria na do eco. Só para o cmd: o PowerShell
/// redesenha com `ESC[1;1H` a cada tecla.
fn quebras_de_cursor(bruto: &str) -> String {
    let mut partes = bruto.split("\x1b[");
    let mut saida = partes.next().unwrap_or_default().to_string();
    for parte in partes {
        let fim = parte
            .find(|c: char| !c.is_ascii_digit() && c != ';')
            .unwrap_or(parte.len());
        let (numeros, resto) = parte.split_at(fim);
        match resto.strip_prefix('H') {
            Some(depois) if !numeros.contains(';') || numeros.ends_with(";1") => {
                if !saida.is_empty() && !saida.ends_with('\n') {
                    saida.push('\n');
                }
                saida.push_str(depois);
            }
            _ => {
                saida.push_str("\x1b[");
                saida.push_str(parte);
            }
        }
    }
    saida
}

/// Tira as linhas do eco adiantado do script: são as que têm a primeira metade da marca.
fn sem_eco(limpo: &str, marca: &str) -> String {
    let (a, _) = dividir_marca(marca);
    limpo
        .split_inclusive('\n')
        .filter(|l| a.is_empty() || !l.contains(&a))
        .collect()
}

/// A OSC `ESC ] 633;ZF1.<marca>.<código>.<pasta>.FZ`, fechada por BEL ou `ESC \`.
fn achar_osc(bruto: &str, marca: &str) -> Option<(usize, Fim)> {
    let prefixo = format!("\x1b]633;ZF1.{marca}.");
    bruto.match_indices(&prefixo).find_map(|(ini, _)| {
        let (conteudo, depois) = bruto[ini + prefixo.len()..].split_once(".FZ")?;
        if !depois.starts_with('\x07') && !depois.starts_with("\x1b\\") {
            return None;
        }
        let (codigo, pasta) = conteudo.split_once('.')?;
        let bytes = hex::decode(pasta).ok()?;
        Some((
            ini,
            Fim {
                codigo: codigo.parse().ok()?,
                pasta: Some(String::from_utf8_lossy(&bytes).into_owned()),
            },
        ))
    })
}

/// O marcador do cmd, `ZF1.<marca>.<código>.[<pasta>].FZ`, num texto já sem escapes.
fn achar_texto(limpo: &str, marca: &str) -> Option<(usize, Fim)> {
    // O terminal pode quebrar a linha no meio do marcador: removemos \r e \n
    // só para procurar, mas o índice devolvido é o byte no texto recebido.
    let mut junto = String::with_capacity(limpo.len());
    let mut mapa: Vec<usize> = Vec::with_capacity(limpo.len());
    for (i, c) in limpo.char_indices() {
        if c == '\r' || c == '\n' {
            continue;
        }
        // Uma entrada por byte: o índice de `match_indices` é em bytes.
        mapa.extend(std::iter::repeat_n(i, c.len_utf8()));
        junto.push(c);
    }
    let prefixo = format!("ZF1.{marca}.");
    junto.match_indices(&prefixo).find_map(|(ini, _)| {
        let (codigo, resto) = junto[ini + prefixo.len()..].split_once('.')?;
        // Sem o `].FZ` o marcador ainda está chegando.
        let (pasta, _) = resto.strip_prefix('[')?.split_once("].FZ")?;
        Some((
            *mapa.get(ini)?,
            Fim {
                codigo: codigo.parse().ok()?,
                pasta: (!pasta.is_empty()).then(|| pasta.to_string()),
            },
        ))
    })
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
            let texto = montar(casca, "true", "MARCA", true).unwrap();
            assert!(achar_fim(&texto, "MARCA").is_none(), "{prog}: {texto:?}");
        }
    }

    #[test]
    fn cmd_cursor_move_linha_e_marca_partida() {
        let bruto = "um\r\ndois\r\ntres\x1b[5;1HMEU>echo ZF1.MA^RCA.%errorlevel%.[%cd%].FZ\r\nZF1.MA\r\nRCA.0.[C:\\x].FZ\r\n";
        let (saida, fim) = achar_fim(bruto, "MARCA").unwrap();
        assert_eq!(saida, "um\ndois\ntres\n");
        assert_eq!(fim.codigo, 0);
        assert_eq!(fim.pasta.as_deref(), Some("C:\\x"));
    }

    #[test]
    fn cmd_cursor_sem_coluna_e_sem_linha_vazia() {
        let bruto =
            "um\r\n\x1b[2HMEU>echo ZF1.MA^RCA.%errorlevel%.[%cd%].FZ\r\nZF1.MARCA.0.[C:\\x].FZ\r\n";
        let (saida, fim) = achar_fim(bruto, "MARCA").unwrap();
        assert_eq!(saida, "um\n");
        assert_eq!(fim.pasta.as_deref(), Some("C:\\x"));
    }

    #[test]
    fn cmd_uma_linha_so() {
        let bruto =
            "um\x1b[2;1HMEU>echo ZF1.MA^RCA.%errorlevel%.[%cd%].FZ\r\nZF1.MARCA.0.[C:\\x].FZ\r\n";
        let (saida, fim) = achar_fim(bruto, "MARCA").unwrap();
        assert_eq!(saida, "um\n");
        assert_eq!(fim.codigo, 0);
        assert_eq!(fim.pasta.as_deref(), Some("C:\\x"));
    }

    #[test]
    fn salto_para_outra_coluna_nao_quebra_linha() {
        assert_eq!(
            quebras_de_cursor("a\x1b[5;11Hb\x1b[31mc\x1b[7H"),
            "a\x1b[5;11Hb\x1b[31mc\n"
        );
    }

    #[test]
    fn marcador_com_quebra_no_meio() {
        let texto = "ZF1.MARCA.0.[/tmp].FZ";
        let quebrado = "ZF1.MA\r\nRCA.0.[/tmp].FZ";
        assert_eq!(achar_fim(quebrado, "MARCA"), achar_fim(texto, "MARCA"));
        assert_eq!(
            achar_fim(quebrado, "MARCA").unwrap().1.pasta,
            Some("/tmp".into())
        );
    }

    #[test]
    fn incompleto_e_none() {
        assert_eq!(achar_fim("ZF1.MARCA.0.[/t", "MARCA"), None);
        assert_eq!(achar_fim("ZF1.MARCA.0.[]", "MARCA"), None);
        assert_eq!(achar_fim("\x1b]633;ZF1.MARCA.0.2f746d70.FZ", "MARCA"), None);
    }

    #[test]
    fn pasta_com_espaco_e_acento_em_hex() {
        let pasta = "/tmp/pasta com acento ç";
        let hex: String = pasta.bytes().map(|b| format!("{b:02x}")).collect();
        let texto = format!("\x1b]633;ZF1.M.3.{hex}.FZ\x07");
        let (saida, fim) = achar_fim(&texto, "M").unwrap();
        assert_eq!(saida, "");
        assert_eq!(fim.codigo, 3);
        assert_eq!(fim.pasta, Some(pasta.into()));
    }

    #[test]
    fn pasta_entre_colchetes_e_codigo_negativo() {
        let texto = "ZF1.M.-2.[/tmp/pasta com espaço].FZ";
        let (_, fim) = achar_fim(texto, "M").unwrap();
        assert_eq!(fim.codigo, -2);
        assert_eq!(fim.pasta, Some("/tmp/pasta com espaço".into()));
    }

    #[test]
    fn cmd_sem_integracao_traz_a_pasta() {
        let texto = montar(Casca::Cmd, "dir", "M", false).unwrap();
        assert!(texto.contains("[%cd%]"), "{texto:?}");
        let texto = montar(Casca::Cmd, "dir", "M", true).unwrap();
        assert!(texto.contains(".[].FZ"), "{texto:?}");
    }

    #[test]
    fn osc_com_pasta_de_300_caracteres() {
        let pasta = format!("/tmp/{}", "a".repeat(300));
        let hex: String = pasta.bytes().map(|b| format!("{b:02x}")).collect();
        let texto = format!("antes\x1b]633;ZF1.MARCA.0.{hex}.FZ\x07depois");
        let (saida, fim) = achar_fim(&texto, "MARCA").unwrap();
        assert_eq!(saida, "antes");
        assert_eq!(fim.codigo, 0);
        assert_eq!(fim.pasta, Some(pasta));
    }

    #[test]
    fn osc_com_terminador_esc_barra() {
        let texto = "x\x1b]633;ZF1.M.2.2f746d70.FZ\x1b\\y";
        let (saida, fim) = achar_fim(texto, "M").unwrap();
        assert_eq!(saida, "x");
        assert_eq!(fim.codigo, 2);
        assert_eq!(fim.pasta, Some("/tmp".into()));
    }

    #[test]
    fn a_saida_para_no_prompt_seguinte_e_perde_o_eco() {
        let osc = "\x1b]633;ZF1.MARCA.0.2f746d70.FZ\x07";
        // O prompt de depois do marcador não conta.
        let texto = format!(
            "eco 'MA' 'RCA'\r\ndir\r\noi\r\n\x1b]633;D;0\x07PS> $zf=$?{osc}\x1b]633;D;0\x07PS> "
        );
        assert_eq!(achar_fim(&texto, "MARCA").unwrap().0, "dir\noi\n");
        let texto = "dir\r\noi\r\n\x1b]633;P;PastaCrua=C:\\\x1b\\C:\\>echo ZF1.MA^RCA.%errorlevel%.[].FZ\r\nZF1.MARCA.0.[].FZ\r\n\x1b]633;P;PastaCrua=C:\\\x1b\\C:\\>";
        assert_eq!(achar_fim(texto, "MARCA").unwrap().0, "dir\noi\n");
    }

    #[test]
    fn cmd_colchetes_vazios_e_com_pasta() {
        let (_, fim) = achar_fim("ZF1.M.0.[].FZ", "M").unwrap();
        assert_eq!(fim.pasta, None);
        let (_, fim) = achar_fim("ZF1.M.0.[C:\\a b].FZ", "M").unwrap();
        assert_eq!(fim.pasta, Some("C:\\a b".into()));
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
        assert!(montar(Casca::Bash, " ", "M", true).is_err());
        assert!(montar(Casca::Bash, "a\rb", "M", true).is_err());
        assert!(montar(Casca::Cmd, "a\nb", "M", true).is_err());
    }

    #[test]
    fn montar_bash_e_powershell_usam_osc() {
        let texto = montar(Casca::Bash, "true", "MARCA", true).unwrap();
        assert!(
            texto.contains(r"'\033]633;ZF1.%s%s.%s.%s.FZ\007' 'MA' 'RCA'"),
            "{texto:?}"
        );
        assert!(texto.contains("(exit $zf)"), "{texto:?}");
        let texto = montar(Casca::PowerShell, "true", "MARCA", true).unwrap();
        assert!(texto.contains("[char]27+']633;ZF1.MA'+'RCA.'"), "{texto:?}");
        assert!(texto.contains("$global:zfCodigo=$zc"), "{texto:?}");
        assert!(texto.contains("[Console]::Write"), "{texto:?}");
    }

    #[cfg(unix)]
    #[test]
    fn sh_de_verdade() {
        let texto = montar(Casca::Bash, "cd /tmp\nfalse", "M", true).unwrap();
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
        assert_eq!(fim.pasta, Some("/tmp".into()));
    }
}
