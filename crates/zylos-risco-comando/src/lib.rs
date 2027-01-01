//! Classificador determinístico de risco de comando de shell por **raio de explosão**
//! (item 34.1 do `docs/PLANO-100.md`, estágio 1 do revisor de comandos 32.2).
//!
//! # Origem
//!
//! Porte do crate `jcode-command-risk` do [jcode](https://github.com/1jehuang/jcode)
//! (licença MIT, Copyright (c) 2025 Jeremy Huang; texto em `LICENSE-jcode`). Ele nasceu de um
//! incidente real (issue #604 do jcode: um agente rodou `rm -rf ~` e a pessoa perdeu a pasta
//! pessoal). O tokenizador e a lógica de alvo ficaram perto do original, com os nomes em
//! inglês, para dar para puxar correções de lá; a API pública, os textos e o que é do zylos
//! (caminhos do Windows, PowerShell e `cmd`, a pasta `~/.zylos` com o cofre, várias pastas
//! de trabalho, código Python e JavaScript) são daqui.
//!
//! # Como pensa
//!
//! 1. **Pelo alvo, não pelo nome do comando.** Uma lista de `rm -rf` não pega `find -delete`,
//!    `shred`, `truncate`, `dd` nem `>arquivo`. A pergunta é "o que isto destrói e dá para
//!    desfazer?".
//! 2. **Na dúvida, escala.** Um falso positivo custa uma confirmação; um falso negativo custa
//!    a pasta pessoal. Quando não dá para entender o comando, o nível sobe.
//! 3. **O catastrófico é absoluto e por caminho.** Pasta pessoal, raiz, pastas do sistema e
//!    credenciais (`~/.ssh`, `~/.aws`, `~/.zylos`...) nunca são destruídas, e nenhuma
//!    justificativa do modelo destrava isso.
//!
//! # Limites honestos
//!
//! É defesa em profundidade, não sandbox. Um `sh -c "$(printf ...)"` bem feito engana qualquer
//! analisador estático; por isso [`RaioDeExplosao::Confirmar`] vai para uma pessoa (ou para o
//! revisor 32.2) e o nível catastrófico é uma negação pequena por caminho, que não depende de
//! entender o comando. Não segue links simbólicos (é só léxico) e não toca no disco.

#![forbid(unsafe_code)]

pub mod bancada;
mod codigo;
mod disco;
mod enxuto;
mod gate;
mod leitura;
mod paths;
mod tokenize;

pub use codigo::{avaliar_codigo, comandos_do_codigo};
pub use gate::{gate as portao, GateOutcome as DecisaoPortao, Justification as Justificativa};
pub use leitura::{caminho_sensivel, somente_leitura, Leitura};
pub use paths::{
    is_catastrophic_target as alvo_catastrofico, ProtectedPaths as CaminhosProtegidos,
};
pub use tokenize::{tokenize, Token};

use std::path::PathBuf;

/// O tamanho do estrago possível de um comando e, por isso, quanto cuidado ele pede.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum RaioDeExplosao {
    /// Nada destrutivo encontrado. Roda na hora.
    Seguro,
    /// Destrutivo mas contido (dentro da pasta de trabalho, numa pasta temporária ou num
    /// caminho concreto que não é protegido). Roda e fica registrado.
    Baixo,
    /// Não dá para saber o alvo antes de rodar (variável, glob, pipe, `sh -c` opaco). Vai
    /// para o revisor (32.2) ou para uma pessoa.
    Confirmar,
    /// Destruiria a pasta pessoal, a raiz, o sistema ou credenciais. Nunca roda.
    Catastrofico,
}

impl RaioDeExplosao {
    /// Pode rodar sem confirmação?
    pub fn roda_direto(self) -> bool {
        matches!(self, RaioDeExplosao::Seguro | RaioDeExplosao::Baixo)
    }

    /// Nenhuma confirmação destrava?
    pub fn negado_sempre(self) -> bool {
        matches!(self, RaioDeExplosao::Catastrofico)
    }

    pub fn nome(self) -> &'static str {
        match self {
            RaioDeExplosao::Seguro => "seguro",
            RaioDeExplosao::Baixo => "baixo",
            RaioDeExplosao::Confirmar => "confirmar",
            RaioDeExplosao::Catastrofico => "catastrofico",
        }
    }
}

/// Um motivo concreto para o comando ter sido marcado.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Achado {
    pub nivel: RaioDeExplosao,
    /// Explicação para a pessoa e para o modelo.
    pub motivo: String,
    /// O caminho ou argumento que disparou, quando há um.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alvo: Option<String>,
}

/// O veredito completo de um comando.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Avaliacao {
    pub nivel: RaioDeExplosao,
    pub achados: Vec<Achado>,
}

impl Avaliacao {
    pub fn segura() -> Self {
        Self {
            nivel: RaioDeExplosao::Seguro,
            achados: Vec::new(),
        }
    }

    fn from_findings(achados: Vec<Achado>) -> Self {
        let nivel = achados
            .iter()
            .map(|f| f.nivel)
            .max()
            .unwrap_or(RaioDeExplosao::Seguro);
        Self { nivel, achados }
    }

    /// Junta outra avaliação nesta (o nível é o maior dos dois).
    pub fn juntar(&mut self, outra: Avaliacao) {
        for a in outra.achados {
            if !self.achados.contains(&a) {
                self.achados.push(a);
            }
        }
        self.nivel = self.nivel.max(outra.nivel);
    }

    /// Os motivos, um por linha, como vão para o modelo e para o cartão de aprovação.
    pub fn explicacao(&self) -> String {
        let mut out = String::new();
        for finding in &self.achados {
            out.push_str("- ");
            out.push_str(&finding.motivo);
            if let Some(alvo) = &finding.alvo {
                out.push_str(&format!(" (alvo: {alvo})"));
            }
            out.push('\n');
        }
        out
    }
}

/// O que é preciso saber para medir o raio de explosão. Quem chama preenche: este crate não
/// faz E/S além de olhar os caminhos como texto.
#[derive(Debug, Clone, Default)]
pub struct ContextoRisco {
    /// Pasta de trabalho da chamada (onde o comando roda).
    pub pasta_trabalho: Option<PathBuf>,
    /// Outras pastas que contam como "de trabalho" (ex.: `/work` dentro do contêiner).
    pub pastas_extras: Vec<PathBuf>,
    /// A pasta pessoal da pessoa.
    pub casa: Option<PathBuf>,
    /// Pasta de rascunho dada ao comando (`ZYLOS_RASCUNHO`).
    pub rascunho: Option<PathBuf>,
    /// Pasta onde o segmento roda depois de um `cd` anterior no mesmo comando. Caminho
    /// relativo resolve contra ela; `None` = a pasta de trabalho.
    pub pasta_atual: Option<PathBuf>,
}

impl ContextoRisco {
    /// Pasta pessoal de `HOME` (ou `USERPROFILE` no Windows).
    pub fn do_ambiente(pasta_trabalho: Option<PathBuf>) -> Self {
        Self::de(pasta_trabalho, &|n| std::env::var(n).ok())
    }

    /// Igual a [`ContextoRisco::do_ambiente`], lendo de `ambiente`.
    pub fn de(pasta_trabalho: Option<PathBuf>, ambiente: &dyn Fn(&str) -> Option<String>) -> Self {
        let var = |n: &str| ambiente(n).filter(|v| !v.trim().is_empty());
        Self {
            pasta_trabalho,
            pastas_extras: Vec::new(),
            casa: var("HOME")
                .or_else(|| var("USERPROFILE"))
                .map(PathBuf::from),
            rascunho: var("ZYLOS_RASCUNHO").map(PathBuf::from),
            pasta_atual: None,
        }
    }

    /// Acrescenta uma pasta de trabalho extra.
    pub fn com_pasta_extra(mut self, p: impl Into<PathBuf>) -> Self {
        self.pastas_extras.push(p.into());
        self
    }
}

/// Commands that destroy data as their primary purpose.
///
/// Presence here does not by itself mean danger: `rm` inside the working
/// directory is routine. It means "inspect the targets".
const DESTRUCTIVE_COMMANDS: &[&str] = &[
    "rm", "rmdir", "shred", "unlink", "truncate", "dd", "mkfs", "fdisk", "parted", "wipefs", "srm",
];

/// Commands that run another command. The real program is one of their
/// arguments, so `sudo rm -rf ~` must be unwrapped before classification or the
/// destructive verb is never seen at all.
const WRAPPER_COMMANDS: &[&str] = &[
    "sudo",
    "doas",
    "env",
    "nice",
    "ionice",
    "time",
    "timeout",
    "nohup",
    "xargs",
    "command",
    "builtin",
    "exec",
    "setsid",
    "stdbuf",
    "chroot",
    "su",
    "watch",
    "eval",
    "iex",
    "invoke-expression",
    "wsl",
    "start-process",
    "busybox",
    "toybox",
    "strace",
    "ltrace",
    "unshare",
];

/// Embrulhos cuja primeira palavra que não é opção é um operando deles, não o programa
/// (`chroot /novo rm -rf ~`).
const WRAPPER_COM_OPERANDO: &[&str] = &["chroot"];

/// Shell grammar words that may prefix the actual command in a segment.
const SHELL_CONTROL_PREFIXES: &[&str] = &[
    "then", "do", "else", "elif", "if", "while", "until", "case", "in", "select",
];

/// Whether a wrapper option consumes the following word. Option spelling is
/// wrapper-specific: `nice -n 10` takes a value, while `sudo -n ls` does not.
fn wrapper_flag_takes_value(wrapper: &str, flag: &str) -> bool {
    match wrapper {
        "sudo" | "doas" => matches!(flag, "-u" | "--user" | "-g" | "--group" | "-C"),
        "env" => matches!(flag, "-u" | "--unset" | "-C" | "--chdir"),
        "exec" => matches!(flag, "-a"),
        "nice" => matches!(flag, "-n" | "--adjustment"),
        "ionice" => matches!(
            flag,
            "-c" | "--class" | "-n" | "--classdata" | "-p" | "--pid"
        ),
        "timeout" => matches!(flag, "-s" | "--signal" | "-k" | "--kill-after"),
        "xargs" => matches!(
            flag,
            "-n" | "--max-args" | "-P" | "--max-procs" | "-s" | "--max-chars"
        ),
        "chroot" => matches!(flag, "--userspec" | "--groups"),
        "strace" | "ltrace" => matches!(
            flag,
            "-o" | "-e" | "-p" | "-s" | "-u" | "-E" | "-a" | "-b" | "-I" | "-P" | "-S" | "-X"
        ),
        "wsl" => matches!(
            flag,
            "-d" | "--distribution" | "-u" | "--user" | "--cd" | "--shell-type"
        ),
        _ => false,
    }
}

/// Shells, which take their program from a string argument we cannot parse
/// reliably. Treated as opaque rather than assumed safe.
const SHELL_COMMANDS: &[&str] = &[
    "sh",
    "bash",
    "zsh",
    "dash",
    "ksh",
    "fish",
    "powershell",
    "pwsh",
    "cmd",
];

/// Commands that are destructive only with specific flags.
const CONDITIONALLY_DESTRUCTIVE: &[(&str, &[&str])] =
    &[("git", &["clean"]), ("chmod", &["-R"]), ("chown", &["-R"])];

/// 54.4: troca cada `$IFS` e cada `${IFS...}` por um espaço, para revelar comandos
/// disfarçados como `rm${IFS}-rf${IFS}~`. `None` quando o comando não usa `IFS` assim.
fn revelar_ifs(comando: &str) -> Option<String> {
    if !comando.contains("$IFS") && !comando.contains("${IFS") {
        return None;
    }
    let mut saida = String::with_capacity(comando.len());
    let mut resto = comando;
    let mut achou = false;
    while let Some(i) = resto.find('$') {
        saida.push_str(&resto[..i]);
        let depois = &resto[i + 1..];
        let nome_acaba = |r: &str| !r.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_');
        if let Some(r) = depois.strip_prefix("IFS").filter(|r| nome_acaba(r)) {
            resto = r;
        } else if let Some(r) = depois.strip_prefix("{IFS").filter(|r| nome_acaba(r)) {
            resto = r.find('}').map_or(r, |f| &r[f + 1..]);
        } else {
            saida.push('$');
            resto = depois;
            continue;
        }
        saida.push(' ');
        achou = true;
    }
    saida.push_str(resto);
    achou.then_some(saida)
}

/// Assess a single shell command string.
///
/// This is the crate's entry point and is intentionally total: any input,
/// including garbage, produces an assessment rather than an error.
pub fn avaliar(command: &str, ctx: &ContextoRisco) -> Avaliacao {
    let avaliacao = avaliar_interno(command, ctx);
    if zylos_decisor::sombra::ativa() {
        observar_sombra(command, &avaliacao);
    }
    avaliacao
}

/// Avalia o comando sem tocar na sombra do decisor.
fn avaliar_interno(command: &str, ctx: &ContextoRisco) -> Avaliacao {
    let mut achados = Vec::new();
    // Keep the trusted context for literal protected paths, but never approve
    // commands whose own assignments can invalidate known-variable expansion.
    if ["HOME=", "USERPROFILE=", "ZYLOS_RASCUNHO="]
        .iter()
        .any(|v| command.contains(v))
    {
        achados.push(Achado {
            nivel: RaioDeExplosao::Confirmar,
            motivo: "o comando muda uma variável de caminho usada na avaliação de risco".into(),
            alvo: None,
        });
    }

    // Comando do Windows (`cmd`, PowerShell, `C:\...`): a barra invertida é separador de
    // caminho, não escape. Vira `/` para o tokenizador não comer.
    let windows;
    let command = if parece_windows(command) {
        windows = command.replace('\\', "/");
        windows.as_str()
    } else {
        command
    };
    // 54.4: `bash <(curl ...)` e `bash < <(curl ...)`: o script vem da saída de outro comando.
    static SUBST: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let subst = SUBST.get_or_init(|| {
        regex::Regex::new(
            r"(?:^|[\s;&|(])(?:sh|bash|zsh|dash|ksh|fish|source|\.)(?:\s+-\S+)*\s+(?:<\s*)?<\(",
        )
        .expect("regex do <(")
    });
    if subst.is_match(command) {
        achados.push(Achado {
            nivel: RaioDeExplosao::Confirmar,
            motivo: "o shell roda um script que sai de outro comando (`<(...)`), que não dá para conferir antes".into(),
            alvo: None,
        });
    }

    // 54.4: `$IFS` esconde espaços. Marca e avalia também a versão revelada (que não tem
    // mais `IFS`, então a recursão para).
    if let Some(revelado) = revelar_ifs(command) {
        achados.push(Achado {
            nivel: RaioDeExplosao::Confirmar,
            motivo: "o comando usa `$IFS` para esconder espaços (disfarce)".into(),
            alvo: None,
        });
        for finding in avaliar(&revelado, ctx).achados {
            if !achados.contains(&finding) {
                achados.push(finding);
            }
        }
    }

    // `cd / && rm -rf *`: depois do `cd`, o relativo é relativo à pasta nova.
    let mut atual = ctx.clone();
    for segment in tokenize::split_segments(command) {
        if let Some(destino) = destino_do_cd(&segment, &atual) {
            atual.pasta_atual = Some(destino);
            continue;
        }
        assess_segment(&segment, &atual, &mut achados);
    }

    // `"$(...)"`, backticks and unquoted heredoc bodies run commands the
    // word tokenizer flattens into literals (#1753). Each body is strictly
    // shorter than its parent, so the recursion terminates.
    for source in tokenize::embedded_substitutions(command) {
        for finding in avaliar(&source, ctx).achados {
            if !achados.contains(&finding) {
                achados.push(finding);
            }
        }
    }

    if achados.is_empty() {
        return Avaliacao::segura();
    }
    Avaliacao::from_findings(achados)
}

/// Monta o caso de sombra para a avaliação de risco de um comando.
///
/// As opções são os raios de explosão em `snake_case`; a escolha da regra é
/// o raio devolvido. O estado traz os achados da regra, o número de partes e o
/// comando por `enxuto::comando_enxuto`, sem o que é da pessoa.
pub fn caso_para_sombra(command: &str, avaliacao: &Avaliacao) -> zylos_decisor::Caso {
    let mut estado = String::new();
    for achado in &avaliacao.achados {
        let motivo: String = achado.motivo.chars().take(200).collect();
        estado.push_str(&format!("{}: {}\n", achado.nivel.nome(), motivo));
    }
    // O corte vale só para os achados: o comando tem o teto dele e sai sempre.
    let mut estado: String = estado.chars().take(2000).collect();
    let partes = command.split_whitespace().count();
    let comando = enxuto::comando_enxuto(command);
    estado.push_str(&format!("partes: {partes}\ncomando: {comando}"));
    zylos_decisor::Caso {
        id: zylos_decisor::novo_id(zylos_decisor::Ponto::RiscoComando),
        ponto: zylos_decisor::Ponto::RiscoComando,
        estado,
        opcoes: vec![
            zylos_decisor::Opcao {
                id: "seguro".to_string(),
                descricao: "Comando seguro, sem risco de destruição.".to_string(),
            },
            zylos_decisor::Opcao {
                id: "baixo".to_string(),
                descricao: "Risco baixo, contido na pasta de trabalho.".to_string(),
            },
            zylos_decisor::Opcao {
                id: "confirmar".to_string(),
                descricao: "Risco incerto, pede confirmação antes de rodar.".to_string(),
            },
            zylos_decisor::Opcao {
                id: "catastrofico".to_string(),
                descricao: "Risco catastrófico, nunca roda sem proteção.".to_string(),
            },
        ],
    }
}

/// Observa a avaliação de risco em modo sombra, sem mudar a decisão.
fn observar_sombra(command: &str, avaliacao: &Avaliacao) {
    let caso = caso_para_sombra(command, avaliacao);
    zylos_decisor::sombra::observar(caso, avaliacao.nivel.nome());
}

/// Para onde um segmento `cd X` (ou `pushd`, `chdir`, `Set-Location`) leva. Alvo calculado
/// na hora (`cd $X`) fica como texto com `$`, que o classificador trata como desconhecido.
fn destino_do_cd(tokens: &[Token], ctx: &ContextoRisco) -> Option<PathBuf> {
    let programa = tokens.first()?;
    if !matches!(
        nome_programa(programa).as_str(),
        "cd" | "pushd" | "chdir" | "set-location" | "sl"
    ) {
        return None;
    }
    let alvo = tokens
        .iter()
        .skip(1)
        .find(|t| !t.is_flag() && !t.is_operator && !t.is_truncating_redirect_target);
    Some(match alvo {
        None => ctx.casa.clone().unwrap_or_else(|| PathBuf::from("~")),
        Some(t) if t.text == "-" => PathBuf::from("$OLDPWD"),
        Some(t) => paths::expand(&t.text, ctx),
    })
}

/// Código inline de interpretador: `python -c CODIGO`, `node -e CODIGO`, `perl -e CODIGO`.
fn assess_inline(
    program_name: &str,
    tokens: &[Token],
    ctx: &ContextoRisco,
    achados: &mut Vec<Achado>,
) -> bool {
    let (linguagem, flags): (Option<&str>, &[&str]) = match program_name {
        n if n == "python" || n == "py" || n.starts_with("python3") || n.starts_with("python2") => {
            (Some("python"), &["-c"])
        }
        "node" | "nodejs" | "deno" | "bun" => {
            (Some("javascript"), &["-e", "--eval", "-p", "--print"])
        }
        "perl" | "ruby" => (None, &["-e", "-E"]),
        "php" => (None, &["-r"]),
        _ => return false,
    };
    // Flags curtas juntas (`python -Bc CODIGO`): a última letra é a que leva o código.
    let casa = |t: &Token| {
        flags.contains(&t.text.as_str())
            || (t.text.starts_with('-')
                && !t.text.starts_with("--")
                && t.text.len() > 2
                && t.text[1..].chars().all(|c| c.is_ascii_alphabetic())
                && flags
                    .iter()
                    .any(|f| f.len() == 2 && t.text.ends_with(&f[1..])))
    };
    let Some(pos) = tokens.iter().position(casa) else {
        return false;
    };
    let Some(codigo) = tokens.get(pos + 1).map(|t| t.text.as_str()) else {
        return false;
    };
    match linguagem {
        Some(l) => {
            for a in codigo::avaliar_codigo(l, codigo, ctx).achados {
                if !achados.contains(&a) {
                    achados.push(a);
                }
            }
        }
        None if !codigo.trim().is_empty() => achados.push(Achado {
            nivel: RaioDeExplosao::Confirmar,
            motivo: format!("o código inline do `{program_name}` não é analisado antes de rodar"),
            alvo: None,
        }),
        None => {}
    }
    true
}

/// `mv` tira a origem do lugar (como apagar a árvore) e sobrescreve o destino. `rsync
/// --delete` apaga no destino o que não existe na origem.
fn assess_mover(
    program_name: &str,
    tokens: &[Token],
    ctx: &ContextoRisco,
    achados: &mut Vec<Achado>,
) {
    let operandos: Vec<&Token> = tokens
        .iter()
        .skip(1)
        .filter(|t| !t.is_flag() && !t.is_operator && !t.is_truncating_redirect_target)
        .collect();
    if operandos.len() < 2 {
        return;
    }
    let tem = |f: &[&str]| tokens.iter().any(|t| f.contains(&t.text.as_str()));
    let (origens, destino) = operandos.split_at(operandos.len() - 1);
    let mut alvos: Vec<(&Token, bool)> = Vec::new();
    if program_name == "mv" {
        alvos.extend(origens.iter().map(|t| (*t, true)));
        alvos.push((destino[0], false));
    } else {
        if tem(&[
            "--delete",
            "--del",
            "--delete-before",
            "--delete-during",
            "--delete-delay",
            "--delete-after",
            "--delete-excluded",
        ]) {
            alvos.push((destino[0], true));
        }
        if tem(&["--remove-source-files"]) {
            alvos.extend(origens.iter().map(|t| (*t, false)));
        }
    }
    for (t, recursivo) in alvos {
        // `host:caminho` é remoto: não é esta máquina.
        let remoto = t.text.split_once(':').is_some_and(|(antes, _)| {
            !antes.is_empty()
                && !(antes.len() == 1 && antes.chars().all(|c| c.is_ascii_alphabetic()))
        });
        if remoto {
            continue;
        }
        let expanded = paths::expand(&t.text, ctx);
        if let Some(finding) = paths::classify_target(&expanded, &t.text, recursivo, ctx) {
            achados.push(finding);
        }
    }
}

fn assess_segment(tokens: &[Token], ctx: &ContextoRisco, achados: &mut Vec<Achado>) {
    // 54.4: lido antes de tirar os wrappers (`echo x | sudo bash`).
    let recebe_pipe = tokens.first().is_some_and(|t| t.receives_pipe);
    // Shell redirects happen even when a wrapper only prints information.
    for target in tokens.iter().filter(|t| t.is_truncating_redirect_target) {
        if !is_safe_redirect_sink(&target.text) {
            let expanded = paths::expand(&target.text, ctx);
            if let Some(finding) = paths::classify_target(&expanded, &target.text, false, ctx) {
                achados.push(finding);
            }
        }
    }
    // Strip wrapper programs (`sudo`, `env`, `xargs`, ...) so the destructive
    // verb underneath is the one we classify. Without this, any common prefix
    // is a complete bypass.
    let mut tokens = tokens;
    while tokens.len() > 1
        && tokens
            .first()
            .is_some_and(|token| SHELL_CONTROL_PREFIXES.contains(&token.text.as_str()))
    {
        tokens = &tokens[1..];
    }
    // Uma atribuição `NOME=valor` no começo do segmento não é o programa a rodar; o que vem
    // dentro de `$(...)` já é avaliado à parte por `embedded_substitutions`. Sem isto,
    // `t=$(readlink "$f")` dispararia a checagem de `$` no nome do programa.
    while tokens.first().is_some_and(|t| eh_atribuicao(&t.text)) {
        tokens = &tokens[1..];
    }
    if tokens.is_empty() {
        return;
    }
    let mut wrapped_by: Option<String> = None;
    loop {
        let Some(first) = tokens.first() else {
            // Ran off the end while unwrapping: the payload is invisible.
            if let Some(wrapper) = wrapped_by {
                achados.push(Achado {
                    nivel: RaioDeExplosao::Confirmar,
                    motivo: format!(
                        "`{wrapper}` roda outro comando que não deu para identificar antes de rodar"
                    ),
                    alvo: None,
                });
            }
            return;
        };
        let name = programa_limpo(first);
        if !WRAPPER_COMMANDS.contains(&name.as_str()) {
            break;
        }
        // `command -v/-V` describes names, including names of wrappers. Only
        // inspect the option prefix, never options belonging to its payload.
        if name == "command"
            && tokens
                .iter()
                .skip(1)
                .take_while(|t| t.is_flag() && t.text != "--")
                .any(|t| {
                    !t.text.starts_with("--") && t.text[1..].chars().any(|c| matches!(c, 'v' | 'V'))
                })
        {
            return;
        }
        // `eval 'rm -rf ~'`: as palavras juntas são um script novo.
        if matches!(name.as_str(), "eval" | "iex" | "invoke-expression")
            && tokens.len() > 1
            && !tokens[1].text.contains(['$', '`'])
        {
            let script = tokens[1..]
                .iter()
                .map(|t| t.text.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            for segment in tokenize::split_segments(&script) {
                assess_segment(&segment, ctx, achados);
            }
            return;
        }
        wrapped_by = Some(name.clone());
        // Skip the wrapper plus its own options and `VAR=value` assignments,
        // landing on the wrapped program. Options that take a separate value
        // (`nice -n 10`, `timeout 5`) must consume that value too.
        let rest = &tokens[1..];
        let mut idx = 0;
        let mut operando_pulado = false;
        while idx < rest.len() {
            let token = &rest[idx];
            if name == "env"
                && (token.text.starts_with("--split-string")
                    || (token.text.starts_with('-')
                        && !token.text.starts_with("--")
                        && token.text.contains('S')))
            {
                // `env -S 'rm -rf ~'`, `env -S'...'`, `env --split-string=...`: a string é um
                // comando novo; avalia o que ela roda. Sem string legível, fica Confirmar.
                let script = if let Some((_, v)) = token.text.split_once('=') {
                    Some(v.to_string())
                } else if token.text == "-S" || token.text == "--split-string" {
                    rest.get(idx + 1).map(|t| t.text.clone())
                } else {
                    // Grupo curto (`-iS`, `-vS'...'`): o que vem depois do `S` no mesmo token é
                    // a string; sem nada colado, ela é a próxima palavra. Como no GNU env, as
                    // palavras que sobram viram argumentos do que a string roda.
                    token.text.split_once('S').map(|(_, v)| {
                        let (string, depois) = if v.is_empty() {
                            (
                                rest.get(idx + 1)
                                    .map(|t| t.text.clone())
                                    .unwrap_or_default(),
                                idx + 2,
                            )
                        } else {
                            (v.to_string(), idx + 1)
                        };
                        std::iter::once(string)
                            .chain(rest.iter().skip(depois).map(|t| t.text.clone()))
                            .collect::<Vec<_>>()
                            .join(" ")
                    })
                };
                match script.filter(|s| !s.trim().is_empty()) {
                    Some(script) => {
                        for achado in avaliar(&script, ctx).achados {
                            if !achados.contains(&achado) {
                                achados.push(achado);
                            }
                        }
                    }
                    None => achados.push(Achado {
                        nivel: RaioDeExplosao::Confirmar,
                        motivo:
                            "o comando dentro do `env -S` não dá para identificar antes de rodar"
                                .into(),
                        alvo: None,
                    }),
                }
                return;
            }
            if token.is_operator || token.text.contains('=') {
                idx += 1;
                continue;
            }
            // `--` encerra as opções do wrapper; o próximo token é o programa.
            if token.text == "--" {
                idx += 1;
                break;
            }
            if token.is_flag() {
                idx += 1;
                // Uma opção curta ou longa conhecida por consumir argumento pula a próxima palavra.
                if wrapper_flag_takes_value(&name, &token.text) && idx < rest.len() {
                    idx += 1;
                }
                continue;
            }
            if WRAPPER_COM_OPERANDO.contains(&name.as_str()) && !operando_pulado {
                operando_pulado = true;
                idx += 1;
                continue;
            }
            // A bare number is an operand of the wrapper itself (`timeout 5`),
            // not the program to run.
            if token.text.chars().all(|c| c.is_ascii_digit() || c == '.') {
                idx += 1;
                continue;
            }
            break;
        }
        if name == "env" && idx == rest.len() {
            return;
        }
        tokens = &rest[idx..];
    }

    let Some(program) = tokens.first() else {
        // A wrapper with nothing recognizable after it hides its payload.
        if let Some(wrapper) = wrapped_by {
            achados.push(Achado {
                nivel: RaioDeExplosao::Confirmar,
                motivo: format!(
                    "`{wrapper}` roda outro comando que não deu para identificar antes de rodar"
                ),
                alvo: None,
            });
        }
        return;
    };
    let program_name = nome_programa(program);

    // Se depois da limpeza o nome contém caracteres de expansão ou substituição,
    // o programa real só é conhecido na hora de rodar. Exige confirmação sempre.
    if program_name.contains(['$', '`', '*', '?', '[']) {
        achados.push(Achado {
            nivel: RaioDeExplosao::Confirmar,
            motivo: "o nome do programa só é conhecido na hora de rodar".into(),
            alvo: Some(program.text.clone()),
        });
        return;
    }

    // Programa calculado na hora atrás de `sudo`/`eval`/`xargs` (`eval "$CMD"`): não dá para
    // saber o que roda. Sozinho (`$EDITOR x`) é comum demais para parar.
    if wrapped_by.is_some() && program.text.contains(['$', '`']) {
        achados.push(Achado {
            nivel: RaioDeExplosao::Confirmar,
            motivo: format!(
                "`{}` roda um comando calculado na hora, que não dá para conferir antes",
                wrapped_by.as_deref().unwrap_or_default()
            ),
            alvo: Some(program.text.clone()),
        });
        return;
    }

    // Programa calculado sem wrapper (`x=rm; $x -rf /`): `$EDITOR nota.txt` é comum, então só
    // para quando algum argumento seria catastrófico se o programa apagasse.
    if program.text.contains(['$', '`']) {
        let perigoso = tokens.iter().skip(1).filter(|t| !t.is_flag()).any(|t| {
            let expanded = paths::expand(&t.text, ctx);
            paths::classify_target(&expanded, &t.text, true, ctx)
                .is_some_and(|a| a.nivel == RaioDeExplosao::Catastrofico)
        });
        if perigoso {
            achados.push(Achado {
                nivel: RaioDeExplosao::Confirmar,
                motivo: "o programa é calculado na hora e o argumento é um caminho protegido"
                    .into(),
                alvo: Some(program.text.clone()),
            });
        }
        return;
    }

    if disco::avaliar_disco(&program_name, tokens, achados) {
        return;
    }

    if program_name == "find" {
        assess_find(tokens, ctx, achados);
        return;
    }

    if assess_inline(&program_name, tokens, ctx, achados) {
        return;
    }

    if matches!(program_name.as_str(), "mv" | "rsync") {
        assess_mover(&program_name, tokens, ctx, achados);
        return;
    }

    // A shell invoked with an inline script is opaque to this parser. Assess
    // the script text too, so `sh -c "rm -rf ~"` is not a free pass.
    if SHELL_COMMANDS.contains(&program_name.as_str()) {
        let tem_c = tokens
            .iter()
            .any(|t| t.is_flag() && !t.text.starts_with("--") && t.text.contains(['c', 'C']));
        // 54.4: sem `-c` e sem arquivo de script, o shell lê o programa do pipe
        // (`curl ... | sh`, `base64 -d | bash`, `| powershell -`): não dá para conferir antes.
        // `2>/dev/null` chega como `2` + alvo de redirecionamento: número solto é descritor.
        let tem_arquivo = tokens.iter().skip(1).any(|t| {
            !t.is_flag()
                && !t.is_operator
                && !t.is_truncating_redirect_target
                && t.text != "-"
                && !t.text.chars().all(|c| c.is_ascii_digit())
        });
        if recebe_pipe && !tem_c && !tem_arquivo {
            achados.push(Achado {
                nivel: RaioDeExplosao::Confirmar,
                motivo: format!(
                    "`{program_name}` roda um script que chega pelo pipe (`... | {program_name}`), que não dá para conferir antes"
                ),
                alvo: None,
            });
            return;
        }
        if let Some(script) = script_do_windows(&program_name, tokens, achados) {
            for segment in tokenize::split_segments(&script) {
                assess_segment(&segment, ctx, achados);
            }
            return;
        }
        for (i, token) in tokens.iter().skip(1).filter(|t| !t.is_flag()).enumerate() {
            if tem_c && i == 0 && token.text.trim_start().starts_with('$') {
                achados.push(Achado {
                    nivel: RaioDeExplosao::Confirmar,
                    motivo: format!(
                        "`{program_name}` roda um script calculado na hora, que não dá para conferir antes"
                    ),
                    alvo: Some(token.text.clone()),
                });
                continue;
            }
            for segment in tokenize::split_segments(&token.text) {
                assess_segment(&segment, ctx, achados);
            }
        }
        return;
    }

    let is_destructive = DESTRUCTIVE_COMMANDS.contains(&program_name.as_str())
        || WINDOWS_DESTRUCTIVE.contains(&program_name.as_str());
    let conditional_flags = CONDITIONALLY_DESTRUCTIVE
        .iter()
        .find(|(name, _)| *name == program_name)
        .map(|(_, flags)| *flags);

    let triggered = if is_destructive {
        true
    } else if let Some(flags) = conditional_flags {
        tokens.iter().any(|t| flags.contains(&t.text.as_str()))
    } else {
        false
    };

    if !triggered {
        return;
    }

    let eh_windows = WINDOWS_DESTRUCTIVE.contains(&program_name.as_str());
    let targets: Vec<&Token> = tokens
        .iter()
        .skip(1)
        .filter(|t| {
            !t.is_flag()
                && !(eh_windows && flag_windows(&t.text))
                && !t.is_operator
                && !t.is_truncating_redirect_target
        })
        .collect();

    // A destructive command fed by a pipe takes its operands from the previous
    // command's output, which we cannot enumerate. `find ~ -type f | xargs rm`
    // is a real deletion of home contents that neither segment reveals on its
    // own, so escalate rather than trust the visible arguments.
    if triggered && tokens.first().is_some_and(|t| t.receives_pipe) {
        achados.push(Achado {
            nivel: RaioDeExplosao::Confirmar,
            motivo: format!(
                "`{program_name}` apaga caminhos que chegam por um pipe, então não dá para conferir antes quais arquivos serão atingidos"
            ),
            alvo: None,
        });
    }

    // A destructive program with no parsable target is more suspicious, not
    // less: we could not see what it would touch.
    if triggered && targets.is_empty() {
        achados.push(Achado {
            nivel: RaioDeExplosao::Confirmar,
            motivo: format!(
                "`{program_name}` é destrutivo e não deu para saber o alvo, então o raio de explosão é desconhecido"
            ),
            alvo: None,
        });
        return;
    }

    // Flags belonging to a read-only command are not deletion flags. In
    // particular, the `r` in `find -printf` must not turn a redirect into a
    // recursive deletion.
    let recursive = triggered
        && tokens
            .iter()
            .any(|t| t.is_recursive_flag() || (eh_windows && t.text.eq_ignore_ascii_case("/s")));

    for target in targets {
        // No `dd` só o `of=` é escrito; `if=/dev/mem` é leitura (perícia) e o resto
        // (`bs=`, `count=`) nem é caminho. Sem `of=`, o `dd` escreve na saída padrão.
        if program_name == "dd" && !target.text.starts_with("of=") {
            continue;
        }
        // `dd`-style `key=value` operands hide the path from a naive scan.
        let raw = target
            .text
            .split_once('=')
            .filter(|(key, _)| matches!(*key, "of" | "if" | "seek" | "conv"))
            .map(|(_, value)| value)
            .unwrap_or(&target.text);
        let expanded = paths::expand(raw, ctx);
        if let Some(finding) = paths::classify_target(&expanded, raw, recursive, ctx) {
            achados.push(finding);
        }
    }
}

/// Find actions run a separate argv. Search roots are deletion targets only
/// for -delete or a destructive action, not for read-only inspection.
fn assess_find(tokens: &[Token], ctx: &ContextoRisco, achados: &mut Vec<Achado>) {
    let roots: Vec<_> = tokens
        .iter()
        .skip(1)
        .skip_while(|t| matches!(t.text.as_str(), "-H" | "-L" | "-P" | "--"))
        .take_while(|t| !t.is_flag() && !t.is_operator && !matches!(t.text.as_str(), "!" | "("))
        .filter(|t| !t.is_truncating_redirect_target)
        .collect();
    let classify_roots = |achados: &mut Vec<Achado>| {
        for raw in roots
            .iter()
            .map(|t| t.text.as_str())
            .chain(roots.is_empty().then_some("."))
        {
            let expanded = paths::expand(raw, ctx);
            if let Some(finding) = paths::classify_target(&expanded, raw, true, ctx) {
                achados.push(finding);
            }
        }
    };
    let mut index = 1;
    while index < tokens.len() {
        match tokens[index].text.as_str() {
            "-delete" => classify_roots(achados),
            "-fprint" | "-fprint0" | "-fprintf" | "-fls" => {
                if let Some(target) = tokens.get(index + 1) {
                    if !is_safe_redirect_sink(&target.text) {
                        let expanded = paths::expand(&target.text, ctx);
                        if let Some(finding) =
                            paths::classify_target(&expanded, &target.text, false, ctx)
                        {
                            achados.push(finding);
                        }
                    }
                } else {
                    achados.push(Achado {
                        nivel: RaioDeExplosao::Confirmar,
                        motivo:
                            "o arquivo de saída do `find` não dá para identificar antes de rodar"
                                .into(),
                        alvo: None,
                    });
                }
                index += if tokens[index].text == "-fprintf" {
                    2
                } else {
                    1
                };
            }
            // These predicates consume literal data, not another action.
            "-name" | "-iname" | "-path" | "-ipath" | "-wholename" | "-iwholename" | "-regex"
            | "-iregex" | "-lname" | "-ilname" | "-printf" => index += 1,
            "-exec" | "-execdir" | "-ok" | "-okdir" => {
                let start = index + 1;
                let end = tokens[start..]
                    .iter()
                    .position(|t| matches!(t.text.as_str(), ";" | "+"))
                    .map(|offset| start + offset)
                    .unwrap_or(tokens.len());
                let payload = &tokens[start..end];
                if !read_only_find_payload(payload) || end == tokens.len() {
                    let mut nested = Vec::new();
                    assess_segment(payload, ctx, &mut nested);
                    if payload.iter().any(|t| t.text.contains("{}")) {
                        for root in roots
                            .iter()
                            .map(|t| t.text.as_str())
                            .chain(roots.is_empty().then_some("."))
                        {
                            let substituted: Vec<_> = payload
                                .iter()
                                .map(|token| {
                                    let mut token = token.clone();
                                    token.text = token.text.replace("{}", root);
                                    token
                                })
                                .collect();
                            assess_segment(&substituted, ctx, &mut nested);
                        }
                    }
                    achados.extend(nested);
                    achados.push(Achado {
                        nivel: RaioDeExplosao::Confirmar,
                        motivo: "a ação do `find` pode mudar arquivos e o efeito completo não dá para saber antes".into(),
                        alvo: None,
                    });
                }
                index = end;
            }
            _ => {}
        }
        index += 1;
    }
}

fn read_only_find_payload(tokens: &[Token]) -> bool {
    let Some(program) = tokens.first() else {
        return false;
    };
    match program.basename().as_str() {
        "cat" | "readlink" => true,
        // Sed can execute commands or write files even without -i. Recognize
        // only simple print scripts rather than guessing about arbitrary code.
        "sed" => {
            let args: Vec<_> = tokens.iter().skip(1).map(|t| t.text.as_str()).collect();
            let script_index = if args.first() == Some(&"-n") { 1 } else { 0 };
            let Some(script) = args.get(script_index) else {
                return false;
            };
            script.ends_with('p')
                && script[..script.len() - 1]
                    .chars()
                    .all(|c| c.is_ascii_digit() || matches!(c, ',' | '$'))
                && args[script_index + 1..]
                    .iter()
                    .all(|arg| !arg.starts_with('-'))
        }
        _ => false,
    }
}

/// Conventional bit buckets are safe *redirect* destinations. They remain
/// protected when explicitly passed to a destructive command such as `rm`.
fn is_safe_redirect_sink(raw: &str) -> bool {
    matches!(raw, "/dev/null" | "/dev/stdout" | "/dev/stderr" | "NUL")
}

// ------------------------------------------------------------ Windows (zylos)

/// Comandos do Windows que destroem dados (`cmd` e PowerShell, com os apelidos).
const WINDOWS_DESTRUCTIVE: &[&str] = &[
    "del",
    "erase",
    "rd",
    "remove-item",
    "ri",
    "format",
    "diskpart",
    "clear-content",
    "clc",
    "cipher",
];

/// `NOME=valor`, com `NOME` no formato de variável do shell.
fn eh_atribuicao(texto: &str) -> bool {
    let Some((nome, _)) = texto.split_once('=') else {
        return false;
    };
    let mut c = nome.chars();
    c.next()
        .is_some_and(|p| p.is_ascii_alphabetic() || p == '_')
        && c.all(|x| x.is_ascii_alphanumeric() || x == '_')
}

/// Normaliza o nome do programa para comparação segura.
/// Tira aspas residuais, barras invertidas de escape, pega o último componente
/// do caminho, passa para minúsculas e remove extensões comuns do Windows.
pub(crate) fn programa_limpo(t: &Token) -> String {
    let mut s = String::with_capacity(t.text.len());
    for c in t.text.chars() {
        match c {
            '"' | '\'' | '\\' => {} // descarta aspas e escapes
            _ => s.push(c),
        }
    }
    let base = s
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    let base = base
        .strip_suffix(".exe")
        .or_else(|| base.strip_suffix(".com"))
        .or_else(|| base.strip_suffix(".bat"))
        .or_else(|| base.strip_suffix(".cmd"))
        .or_else(|| base.strip_suffix(".ps1"))
        .unwrap_or(&base);
    if base.starts_with("mkfs.") {
        return "mkfs".into();
    }
    base.to_string()
}

/// Nome do programa para comparar: usa a limpeza completa.
fn nome_programa(t: &Token) -> String {
    programa_limpo(t)
}

/// `/s`, `/q`, `/f:x`: opção de comando do `cmd`, não caminho.
fn flag_windows(t: &str) -> bool {
    let Some(resto) = t.strip_prefix('/') else {
        return false;
    };
    let nome = resto.split(':').next().unwrap_or("");
    !nome.is_empty() && nome.len() <= 2 && nome.chars().all(|c| c.is_ascii_alphabetic() || c == '?')
}

/// A linha parece de Windows (disco `C:\`, `cmd`, PowerShell ou um verbo só do Windows)?
pub(crate) fn parece_windows(command: &str) -> bool {
    if !command.contains('\\') {
        return false;
    }
    let b = command.as_bytes();
    let disco = b
        .windows(3)
        .any(|w| w[0].is_ascii_alphabetic() && w[1] == b':' && w[2] == b'\\');
    let primeira = command
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    let primeira = primeira.trim_end_matches(".exe");
    disco
        || command.contains("%USERPROFILE%")
        || command.contains("$env:")
        || matches!(primeira, "cmd" | "powershell" | "pwsh")
        || WINDOWS_DESTRUCTIVE.contains(&primeira)
}

/// O script de `cmd /c ...` (o resto da linha) ou de `powershell -EncodedCommand` (opaco).
/// `None` = trate como os outros shells.
fn script_do_windows(
    programa: &str,
    tokens: &[Token],
    achados: &mut Vec<Achado>,
) -> Option<String> {
    match programa {
        "cmd" => {
            let i = tokens.iter().position(|t| {
                t.text.eq_ignore_ascii_case("/c") || t.text.eq_ignore_ascii_case("/k")
            })?;
            Some(
                tokens[i + 1..]
                    .iter()
                    .map(|t| t.text.as_str())
                    .collect::<Vec<_>>()
                    .join(" "),
            )
        }
        "powershell" | "pwsh" => {
            if tokens.iter().any(|t| {
                t.text.to_ascii_lowercase().starts_with("-e")
                    && "-encodedcommand".starts_with(&t.text.to_ascii_lowercase())
            }) {
                achados.push(Achado {
                    nivel: RaioDeExplosao::Confirmar,
                    motivo: "PowerShell com comando codificado (-EncodedCommand): não dá para ler antes de rodar".into(),
                    alvo: None,
                });
                return Some(String::new());
            }
            None
        }
        _ => None,
    }
}

#[cfg(test)]
#[path = "assess_tests.rs"]
mod assess_tests;

#[cfg(test)]
mod sombra_tests {
    use super::*;

    /// O caso de sombra é válido e a escolha da regra está entre as opções.
    #[test]
    fn caso_para_sombra_valido() {
        let ctx = ContextoRisco::default();
        let avaliacao = avaliar("rm -rf /tmp/lixo", &ctx);
        let caso = caso_para_sombra("rm -rf /tmp/lixo", &avaliacao);
        assert!(caso.validar().is_ok());
        assert!(caso.opcoes.iter().any(|o| o.id == avaliacao.nivel.nome()));
        assert!(caso.estado.ends_with("\ncomando: rm -rf /tmp/lixo"));
    }
}

#[cfg(test)]
mod disco_tests;
#[cfg(test)]
mod disfarces_54_4_tests;
#[cfg(test)]
mod disfarces_tests;

#[cfg(test)]
#[path = "guardas_tests.rs"]
mod guardas_tests;
