//! F65.6: a tarefa só começa com briefing completo (junta a entrevista de tarefa da 47.1 e o
//! portão de pedido da 61.1 num só lugar, sem modelo).
//!
//! Antes de abrir um subagente (`agente.delegar`), [`conferir`] exige quatro coisas escritas:
//! de onde parte (estado inicial), aonde chega (estado alvo), quais arquivos pode mexer e o
//! "pronto quando" como **comando** que prova o resultado (o `verify:<cmd>` do
//! `specs/GOAL-CONTRACT.md`). Faltou alguma, a delegação é recusada com a lista do que falta,
//! e o modelo reescreve. No fim, o supervisor roda o "pronto quando" de novo
//! ([`verificar`]), na pasta onde o trabalho foi feito, e o resultado vai junto da resposta:
//! "o subagente disse que terminou" deixa de bastar.
//!
//! Com briefing nos argumentos, a conferência do texto vale sempre. Rodar o comando no fim é
//! executar algo que o modelo escolheu nesta máquina, então só acontece quando o operador liga
//! `ZYLOS_BRIEFING=1` (aí também toda delegação precisa de briefing); desligado, a resposta diz
//! que o "pronto quando" não foi conferido.
//!
//! O comando roda sem shell (sem `|`, `;`, `&&`, `>`, `$(`), com o ambiente limpo (só o que as
//! ferramentas de build precisam: nenhuma chave do gateway vaza para o teste), e a primeira
//! palavra precisa ser um executor de verificação conhecido ([`EXECUTORES`]); interpretadores
//! com código na linha (`python -c`, `node -e`) e `git -c` ficam de fora.

use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};

/// Chave do ambiente que torna o briefing obrigatório em toda delegação.
pub const CHAVE: &str = "ZYLOS_BRIEFING";
/// Tempo máximo da verificação final.
pub const LIMITE_VERIFICACAO: Duration = Duration::from_secs(600);
/// Caracteres mínimos de um estado (abaixo disso é rótulo, não descrição).
const MIN_ESTADO: usize = 15;
/// Saída guardada da verificação (o fim, que é onde ficam os erros).
const MAX_SAIDA: usize = 4000;

/// Primeiras palavras aceitas num "pronto quando".
pub const EXECUTORES: &[&str] = &[
    "cargo",
    "npm",
    "pnpm",
    "yarn",
    "pytest",
    "go",
    "make",
    "just",
    "test",
    "grep",
    "rg",
    "diff",
    "cmp",
    "jq",
    "git",
    "zylos",
    "zylos-cli",
    "dotnet",
    "mvn",
    "gradle",
    "ruff",
    "mypy",
    "tsc",
    "eslint",
];

/// Argumentos que transformam um executor em "rode este código" (`-c`, `-e`, `--eval`) ou
/// mudam a configuração na hora (`git -c core.pager=...`).
const ARGS_PROIBIDOS: &[&str] = &["-c", "-e", "--eval", "--exec", "--config", "-exec"];

/// Variáveis que passam para a verificação (o resto do ambiente do gateway fica de fora).
const AMBIENTE: &[&str] = &[
    "PATH",
    "HOME",
    "USERPROFILE",
    "TMPDIR",
    "TEMP",
    "TMP",
    "LANG",
    "SystemRoot",
    "SYSTEMROOT",
    "ComSpec",
    "PATHEXT",
    "WINDIR",
    "APPDATA",
    "LOCALAPPDATA",
    "CARGO_HOME",
    "RUSTUP_HOME",
    "RUSTUP_TOOLCHAIN",
    "CARGO_TARGET_DIR",
    "GOPATH",
    "GOCACHE",
    "GOMODCACHE",
];

/// O briefing de uma tarefa.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Briefing {
    /// Como as coisas estão antes de começar.
    #[serde(default)]
    pub estado_inicial: String,
    /// Como devem ficar no fim.
    #[serde(default)]
    pub estado_alvo: String,
    /// Arquivos ou pastas que a tarefa pode mudar (caminhos relativos ao repositório).
    #[serde(default)]
    pub arquivos: Vec<String>,
    /// Comando que prova o resultado (`verify:` opcional na frente); sai com 0 = pronto.
    #[serde(default)]
    pub pronto_quando: String,
}

/// O que falta num briefing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Falta {
    EstadoInicial,
    EstadoAlvo,
    Arquivos(String),
    ProntoQuando(String),
}

impl std::fmt::Display for Falta {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Falta::EstadoInicial => write!(
                f,
                "estado_inicial: descreva em uma frase como as coisas estão agora"
            ),
            Falta::EstadoAlvo => write!(
                f,
                "estado_alvo: descreva em uma frase como devem ficar no fim"
            ),
            Falta::Arquivos(m) => write!(f, "arquivos: {m}"),
            Falta::ProntoQuando(m) => write!(f, "pronto_quando: {m}"),
        }
    }
}

/// `ZYLOS_BRIEFING=1` (ou `sim`/`true`): toda delegação precisa de briefing.
pub fn obrigatorio() -> bool {
    std::env::var(CHAVE).is_ok_and(|v| matches!(v.trim(), "1" | "sim" | "true"))
}

fn vago(s: &str) -> bool {
    let t = s.trim().to_lowercase();
    t.chars().count() < MIN_ESTADO
        || [
            "tbd",
            "todo",
            "a definir",
            "...",
            "???",
            "n/a",
            "ver acima",
            "idem",
        ]
        .iter()
        .any(|v| t == *v || t.starts_with(&format!("{v} ")))
}

/// O comando do "pronto quando", já sem `verify:`, quebrado em palavras. `Err` explica por que
/// não serve.
pub fn comando(pronto_quando: &str) -> Result<Vec<String>, String> {
    let t = pronto_quando.trim();
    let t = t.strip_prefix("verify:").unwrap_or(t).trim();
    if t.is_empty() {
        return Err(
            "escreva o comando que prova que terminou (ex.: cargo test -p meu-crate)".into(),
        );
    }
    if let Some(c) = ["|", ";", "&&", "||", ">", "<", "`", "$(", "\n"]
        .iter()
        .find(|c| t.contains(**c))
    {
        return Err(format!(
            "um comando só, sem shell ({c} não vale); para mais de um passo, use um script do repositório"
        ));
    }
    let palavras = partir(t)?;
    let primeira = palavras.first().map(String::as_str).unwrap_or_default();
    let nome = Path::new(primeira)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(primeira);
    if let Some(a) = palavras.iter().skip(1).find(|a| {
        ARGS_PROIBIDOS
            .iter()
            .any(|p| a.as_str() == *p || (a.starts_with(p) && a[p.len()..].starts_with('=')))
    }) {
        return Err(format!(
            "{a:?} não vale no pronto quando (roda código ou muda a configuração na hora)"
        ));
    }
    let script = primeira.starts_with("./") && !primeira.contains("..");
    if !script && !EXECUTORES.contains(&nome) {
        return Err(format!(
            "precisa ser um comando que roda e sai com 0 quando está pronto; {primeira:?} não é um \
             executor conhecido (use {} ou ./script do repositório)",
            EXECUTORES[..6].join(", ")
        ));
    }
    Ok(palavras)
}

/// Divide respeitando aspas simples e duplas.
fn partir(t: &str) -> Result<Vec<String>, String> {
    let mut v = Vec::new();
    let mut atual = String::new();
    let mut aspas: Option<char> = None;
    let mut tem = false;
    for c in t.chars() {
        match (aspas, c) {
            (Some(a), c) if c == a => aspas = None,
            (Some(_), c) => atual.push(c),
            (None, '\'' | '"') => {
                aspas = Some(c);
                tem = true;
            }
            (None, c) if c.is_whitespace() => {
                if tem || !atual.is_empty() {
                    v.push(std::mem::take(&mut atual));
                    tem = false;
                }
            }
            (None, c) => atual.push(c),
        }
    }
    if aspas.is_some() {
        return Err("aspas sem fechar".into());
    }
    if tem || !atual.is_empty() {
        v.push(atual);
    }
    Ok(v)
}

fn conferir_arquivos(arquivos: &[String]) -> Option<String> {
    if arquivos.iter().all(|a| a.trim().is_empty()) {
        return Some("liste os arquivos ou pastas que a tarefa pode mudar".into());
    }
    for a in arquivos {
        let a = a.trim().replace('\\', "/");
        if a.starts_with('/') || a.chars().nth(1) == Some(':') || a.starts_with('~') {
            return Some(format!("{a:?}: use caminho relativo ao repositório"));
        }
        if a.split('/').any(|p| p == "..") {
            return Some(format!("{a:?}: não pode sair do repositório"));
        }
        if a == "." || a == "*" || a == "**" {
            return Some("\"tudo\" não é escopo: diga quais arquivos ou pastas".into());
        }
    }
    None
}

/// O portão: tudo o que falta, na ordem do briefing. Vazio = pode começar.
pub fn conferir(b: &Briefing) -> Result<(), Vec<Falta>> {
    let mut faltas = Vec::new();
    if vago(&b.estado_inicial) {
        faltas.push(Falta::EstadoInicial);
    }
    if vago(&b.estado_alvo) {
        faltas.push(Falta::EstadoAlvo);
    }
    if let Some(m) = conferir_arquivos(&b.arquivos) {
        faltas.push(Falta::Arquivos(m));
    }
    if let Err(m) = comando(&b.pronto_quando) {
        faltas.push(Falta::ProntoQuando(m));
    }
    if faltas.is_empty() {
        Ok(())
    } else {
        Err(faltas)
    }
}

/// Texto da recusa, para o modelo reescrever.
pub fn texto_recusa(faltas: &[Falta]) -> String {
    let mut t =
        String::from("briefing incompleto; a tarefa não começa sem ele. Preencha `briefing` com:");
    for f in faltas {
        t.push_str("\n- ");
        t.push_str(&f.to_string());
    }
    t
}

/// O briefing escrito para o subagente, no fim da tarefa.
pub fn para_a_tarefa(b: &Briefing) -> String {
    format!(
        "\n\n---\nBriefing\n- de onde parte: {}\n- aonde chegar: {}\n- pode mudar só: {}\n- \
         pronto quando este comando sair com 0 (o supervisor roda de novo no fim): {}",
        b.estado_inicial.trim(),
        b.estado_alvo.trim(),
        b.arquivos.join(", "),
        b.pronto_quando.trim()
    )
}

/// Resultado da verificação final.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Verificacao {
    pub comando: String,
    pub passou: bool,
    /// Código de saída (`None` = não chegou a sair: tempo esgotado ou não rodou).
    pub codigo: Option<i32>,
    /// Fim da saída (stdout + stderr).
    pub saida: String,
}

impl Verificacao {
    /// Linha para a resposta ao pai.
    pub fn texto(&self) -> String {
        if self.passou {
            format!(
                "Pronto quando conferido pelo supervisor: `{}` saiu com 0.",
                self.comando
            )
        } else {
            let fim: String = self
                .saida
                .lines()
                .rev()
                .take(15)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect::<Vec<_>>()
                .join("\n");
            format!(
                "Pronto quando NÃO passou na conferência do supervisor: `{}` ({}). O trabalho não está pronto.\n{fim}",
                self.comando,
                self.codigo.map_or("não terminou".into(), |c| format!("saiu com {c}"))
            )
        }
    }
}

/// Roda o "pronto quando" em `pasta`, sem shell, com tempo limite. Se o processo não terminar a
/// tempo, é morto e conta como não pronto.
pub async fn verificar(b: &Briefing, pasta: &Path, limite: Duration) -> Verificacao {
    let texto = b.pronto_quando.trim().to_string();
    let falhou = |codigo, saida: String| Verificacao {
        comando: texto.clone(),
        passou: false,
        codigo,
        saida,
    };
    let palavras = match comando(&b.pronto_quando) {
        Ok(p) => p,
        Err(m) => return falhou(None, m),
    };
    let mut c = tokio::process::Command::new(&palavras[0]);
    c.args(&palavras[1..])
        .env_clear()
        .envs(
            AMBIENTE
                .iter()
                .filter_map(|k| std::env::var_os(k).map(|v| (*k, v))),
        )
        .current_dir(pasta)
        .stdin(std::process::Stdio::null())
        .kill_on_drop(true);
    let saida = match tokio::time::timeout(limite, c.output()).await {
        Err(_) => return falhou(None, format!("não terminou em {} s", limite.as_secs())),
        Ok(Err(e)) => return falhou(None, format!("não rodou: {e}")),
        Ok(Ok(s)) => s,
    };
    let mut junto = String::from_utf8_lossy(&saida.stdout).into_owned();
    junto.push_str(&String::from_utf8_lossy(&saida.stderr));
    let corte = junto.len().saturating_sub(MAX_SAIDA);
    let corte = (corte..=junto.len())
        .find(|i| junto.is_char_boundary(*i))
        .unwrap_or(0);
    Verificacao {
        comando: texto,
        passou: saida.status.success(),
        codigo: saida.status.code(),
        saida: junto[corte..].to_string(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn completo() -> Briefing {
        Briefing {
            estado_inicial: "o parser de datas ignora o fuso horário".into(),
            estado_alvo: "o parser lê o fuso e converte para UTC".into(),
            arquivos: vec!["crates/datas/src/parser.rs".into()],
            pronto_quando: "verify: cargo test -p datas fuso".into(),
        }
    }

    #[test]
    fn briefing_completo_passa() {
        assert_eq!(conferir(&completo()), Ok(()));
    }

    #[test]
    fn quatro_briefings_incompletos_sao_quatro_recusas() {
        let casos = [
            Briefing {
                estado_inicial: "tbd".into(),
                ..completo()
            },
            Briefing {
                estado_alvo: "melhorar".into(),
                ..completo()
            },
            Briefing {
                arquivos: vec![],
                ..completo()
            },
            Briefing {
                pronto_quando: "quando os testes passarem".into(),
                ..completo()
            },
        ];
        let esperado = [
            Falta::EstadoInicial,
            Falta::EstadoAlvo,
            Falta::Arquivos(String::new()),
            Falta::ProntoQuando(String::new()),
        ];
        for (b, e) in casos.iter().zip(esperado) {
            let faltas = conferir(b).expect_err("incompleto é recusado");
            assert_eq!(faltas.len(), 1, "{faltas:?}");
            assert_eq!(
                std::mem::discriminant(&faltas[0]),
                std::mem::discriminant(&e)
            );
        }
        // Vazio: as quatro faltas de uma vez, numa mensagem só.
        let todas = conferir(&Briefing::default()).unwrap_err();
        assert_eq!(todas.len(), 4);
        let t = texto_recusa(&todas);
        for campo in ["estado_inicial", "estado_alvo", "arquivos", "pronto_quando"] {
            assert!(t.contains(campo), "{t}");
        }
    }

    #[test]
    fn pronto_quando_precisa_ser_um_comando_sem_shell() {
        assert!(comando("cargo test").is_ok());
        assert!(comando("./scripts/conferir.sh --rapido").is_ok());
        assert_eq!(
            comando("grep -q 'fuso horário' src/x.rs").unwrap(),
            ["grep", "-q", "fuso horário", "src/x.rs"]
        );
        assert!(comando("cargo test | tail -1").is_err());
        assert!(comando("cargo test; rm -rf /").is_err());
        assert!(comando("rm -rf target").is_err());
        assert!(comando("os testes passam").is_err());
        assert!(comando("../fora.sh").is_err());
        assert!(comando("python -c 'import os'").is_err());
        assert!(comando("git -c core.pager=x log").is_err());
        assert!(comando("make --eval=x").is_err());
        assert!(comando("grep 'sem fim").is_err());
    }

    #[test]
    fn arquivos_ficam_dentro_do_repositorio() {
        for ruim in ["/etc/passwd", "C:\\x", "../fora", "~/x", "*"] {
            let b = Briefing {
                arquivos: vec![ruim.into()],
                ..completo()
            };
            assert!(
                matches!(conferir(&b).unwrap_err()[..], [Falta::Arquivos(_)]),
                "{ruim}"
            );
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn verificacao_roda_de_novo_e_ve_o_resultado() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("saida.txt"), "pronto\n").unwrap();
        let b = Briefing {
            pronto_quando: "grep -q pronto saida.txt".into(),
            ..completo()
        };
        let v = verificar(&b, d.path(), Duration::from_secs(10)).await;
        assert!(v.passou, "{v:?}");
        std::fs::write(d.path().join("saida.txt"), "pela metade\n").unwrap();
        let v = verificar(&b, d.path(), Duration::from_secs(10)).await;
        assert!(!v.passou);
        assert_eq!(v.codigo, Some(1));
        assert!(v.texto().contains("NÃO passou"));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn verificacao_que_trava_conta_como_nao_pronta() {
        let d = tempfile::tempdir().unwrap();
        // `test` não trava; um script do repositório que dorme, sim.
        let s = d.path().join("dorme.sh");
        std::fs::write(&s, "#!/bin/sh\nsleep 30\n").unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&s, std::fs::Permissions::from_mode(0o755)).unwrap();
        let b = Briefing {
            pronto_quando: "./dorme.sh".into(),
            ..completo()
        };
        let v = verificar(&b, d.path(), Duration::from_millis(300)).await;
        assert!(!v.passou);
        assert_eq!(v.codigo, None);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn verificacao_nao_ve_as_chaves_do_gateway() {
        let d = tempfile::tempdir().unwrap();
        let s = d.path().join("ve.sh");
        std::fs::write(&s, "#!/bin/sh\ntest -z \"$ZYLOS_TESTE_SEGREDO_BRIEFING\"\n").unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&s, std::fs::Permissions::from_mode(0o755)).unwrap();
        // Variável só deste teste.
        std::env::set_var("ZYLOS_TESTE_SEGREDO_BRIEFING", "chave");
        let b = Briefing {
            pronto_quando: "./ve.sh".into(),
            ..completo()
        };
        let v = verificar(&b, d.path(), Duration::from_secs(10)).await;
        assert!(v.passou, "a chave vazou para a verificação: {v:?}");
    }
}
