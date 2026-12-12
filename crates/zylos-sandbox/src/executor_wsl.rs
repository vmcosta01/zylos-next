//! Executor WSL2 (F17.6): roda Python, Node e Bash numa distro WSL só do zylos.
//!
//! `zylos-cli sandbox preparar-wsl` importa uma distro mínima (Alpine) com o nome
//! `zylos-sandbox`, instala `python3`, `nodejs`, `bash` e `util-linux`, cria o usuário
//! `zylos` (uid 1000, sem sudo) e grava um `/etc/wsl.conf` que **desliga a montagem
//! automática dos discos do Windows e a interoperabilidade** (o código lá dentro não vê
//! `C:\` nem chama `.exe`).
//!
//! Cada execução roda como root só o tempo de entrar num namespace novo de montagem e de
//! rede (`unshare --mount --net`: sem interface de rede além de `lo` desligada), monta
//! apenas a pasta de trabalho em `/work` e troca para o usuário `zylos` sem privilégios
//! (`setpriv --no-new-privs`) antes de rodar o código.
//!
//! O isolamento é mais fraco que o de um contêiner (o kernel da VM do WSL é compartilhado
//! com as outras distros), por isso a ferramenta que usa este executor
//! (`codigo.executar_wsl`) pede aprovação humana por padrão.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use async_trait::async_trait;

use crate::executor::{
    achar_no_path, caminho_simples, cortar, gravar_codigo, id_curto, Capacidades, Disponibilidade,
    ErroExecucao, Executor, Isolamento, Linguagem, PedidoExecucao, ResultadoExecucao,
};

pub const DISTRO: &str = "zylos-sandbox";
/// Versão do Alpine usada pelo `preparar-wsl`.
pub const ALPINE_VERSAO: &str = "3.20.3";

pub fn url_alpine() -> String {
    let serie: String = ALPINE_VERSAO
        .splitn(3, '.')
        .take(2)
        .collect::<Vec<_>>()
        .join(".");
    format!(
        "https://dl-cdn.alpinelinux.org/alpine/v{serie}/releases/x86_64/alpine-minirootfs-{ALPINE_VERSAO}-x86_64.tar.gz"
    )
}

/// `wsl.exe --list --quiet` sai em UTF-16LE no Windows; às vezes em UTF-8 (versões novas
/// com `WSL_UTF8=1`). Aceita os dois.
pub fn ler_lista_wsl(bytes: &[u8]) -> Vec<String> {
    let utf16 = bytes.starts_with(&[0xff, 0xfe])
        || (bytes.len() >= 2 && bytes.iter().skip(1).step_by(2).take(8).all(|b| *b == 0));
    let texto = if utf16 {
        let u: Vec<u16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16_lossy(&u)
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    };
    texto
        .trim_start_matches('\u{feff}')
        .lines()
        .map(|l| l.trim().trim_matches('\0').to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

/// Script que roda como root dentro da distro para executar o código como `zylos`.
pub fn script_execucao(
    pasta_windows: &str,
    linguagem: Linguagem,
    arquivo: &str,
    tempo_s: u64,
    memoria_bytes: u64,
) -> Result<String, ErroExecucao> {
    if pasta_windows.contains(['\'', '"', '\n', '`', '$']) {
        return Err(ErroExecucao::Falha(
            "a pasta de trabalho tem caracteres que o WSL não aceita com segurança".into(),
        ));
    }
    let interp = match linguagem {
        Linguagem::Python => "python3",
        Linguagem::Javascript => "node",
        Linguagem::Bash => "bash",
    };
    // O V8 reserva muito espaço de endereço; limite de memória por `prlimit` só fora do Node.
    let limite = match linguagem {
        Linguagem::Javascript => String::new(),
        _ => format!("prlimit --as={memoria_bytes} -- "),
    };
    let interno = format!(
        "mount -t drvfs '{pasta_windows}' /work -o uid=1000,gid=1000 && cd /work && \
         exec setpriv --reuid=1000 --regid=1000 --clear-groups --no-new-privs \
         env -i HOME=/tmp PATH=/usr/local/bin:/usr/bin:/bin \
         {limite}timeout -s KILL {tempo_s} {interp} /work/{arquivo}"
    );
    Ok(format!(
        "exec unshare --mount --net --propagation private -- /bin/sh -c \"{interno}\""
    ))
}

/// Script de preparação (roda como root na distro recém-importada; precisa de rede só agora).
pub const SCRIPT_PREPARO: &str = "set -e; \
apk add --no-cache python3 nodejs bash util-linux coreutils >/dev/null; \
id zylos >/dev/null 2>&1 || adduser -D -u 1000 -s /bin/sh zylos; \
mkdir -p /work; \
printf '[automount]\\nenabled=false\\nmountFsTab=false\\n[interop]\\nenabled=false\\nappendWindowsPath=false\\n[network]\\ngenerateResolvConf=true\\n[user]\\ndefault=zylos\\n' > /etc/wsl.conf; \
python3 --version; node --version";

#[derive(Debug, Clone)]
pub struct ExecutorWsl {
    /// Onde guardar o disco da distro e o tar baixado.
    pub pasta_dados: PathBuf,
}

impl ExecutorWsl {
    pub fn novo(pasta_dados: impl Into<PathBuf>) -> Self {
        ExecutorWsl {
            pasta_dados: pasta_dados.into(),
        }
    }

    fn wsl() -> Option<PathBuf> {
        if !cfg!(windows) {
            return None;
        }
        achar_no_path("wsl").or_else(|| {
            let p = PathBuf::from(r"C:\Windows\System32\wsl.exe");
            p.is_file().then_some(p)
        })
    }

    async fn distros() -> Result<Vec<String>, String> {
        let wsl = Self::wsl().ok_or("wsl.exe não encontrado")?;
        let o = comando(&wsl, &["--list", "--quiet"], Duration::from_secs(20)).await?;
        if !o.status.success() {
            return Err(format!(
                "`wsl --list` falhou: {}",
                ler_lista_wsl(&o.stderr).join(" ")
            ));
        }
        Ok(ler_lista_wsl(&o.stdout))
    }

    /// Importa e configura a distro `zylos-sandbox`. Com `tar`, usa um arquivo local
    /// (máquina sem internet); senão baixa o Alpine e confere o SHA-256 publicado.
    pub async fn preparar(&self, tar: Option<&Path>) -> Result<String, ErroExecucao> {
        let wsl = Self::wsl().ok_or_else(|| ErroExecucao::Indisponivel {
            executor: "wsl".into(),
            detalhe: "o WSL só existe no Windows; instale com `wsl --install --no-distribution`"
                .into(),
        })?;
        let mut log = String::new();
        let ja = Self::distros().await.unwrap_or_default();
        if !ja.iter().any(|d| d == DISTRO) {
            let tar = match tar {
                Some(t) => t.to_path_buf(),
                None => self.baixar_alpine().await?,
            };
            let disco = self.pasta_dados.join("wsl").join(DISTRO);
            std::fs::create_dir_all(&disco).map_err(|e| ErroExecucao::Falha(e.to_string()))?;
            let o = comando(
                &wsl,
                &[
                    "--import",
                    DISTRO,
                    &disco.to_string_lossy(),
                    &tar.to_string_lossy(),
                    "--version",
                    "2",
                ],
                Duration::from_secs(600),
            )
            .await
            .map_err(ErroExecucao::Falha)?;
            if !o.status.success() {
                return Err(ErroExecucao::Falha(format!(
                    "`wsl --import` falhou: {}",
                    ler_lista_wsl(&o.stderr).join(" ")
                )));
            }
            log.push_str(&format!(
                "distro {DISTRO} importada em {}\n",
                disco.display()
            ));
        }
        let o = comando(
            &wsl,
            &[
                "-d",
                DISTRO,
                "-u",
                "root",
                "--exec",
                "/bin/sh",
                "-c",
                SCRIPT_PREPARO,
            ],
            Duration::from_secs(900),
        )
        .await
        .map_err(ErroExecucao::Falha)?;
        if !o.status.success() {
            return Err(ErroExecucao::Falha(format!(
                "a configuração da distro falhou: {}{}",
                String::from_utf8_lossy(&o.stdout),
                String::from_utf8_lossy(&o.stderr)
            )));
        }
        log.push_str(&String::from_utf8_lossy(&o.stdout));
        // Reinicia a distro para o wsl.conf valer (sem discos do Windows, sem interop).
        let _ = comando(&wsl, &["--terminate", DISTRO], Duration::from_secs(60)).await;
        log.push_str("pronto: discos do Windows e interop desligados na distro\n");
        Ok(log)
    }

    async fn baixar_alpine(&self) -> Result<PathBuf, ErroExecucao> {
        let url = url_alpine();
        let cli = reqwest::Client::new();
        let sha = cli
            .get(format!("{url}.sha256"))
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(|e| {
                ErroExecucao::Runtime(format!("não consegui baixar o hash do Alpine: {e}"))
            })?
            .text()
            .await
            .map_err(|e| ErroExecucao::Runtime(e.to_string()))?;
        let sha = sha
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        if sha.len() != 64 {
            return Err(ErroExecucao::Runtime(
                "o arquivo .sha256 do Alpine veio inválido".into(),
            ));
        }
        let destino = self
            .pasta_dados
            .join("runtimes")
            .join(format!("alpine-minirootfs-{ALPINE_VERSAO}-x86_64.tar.gz"));
        crate::executor_wasm::baixar_conferindo(&url, &sha, &destino).await?;
        Ok(destino)
    }
}

async fn comando(
    prog: &Path,
    args: &[&str],
    limite: Duration,
) -> Result<std::process::Output, String> {
    let mut c = tokio::process::Command::new(prog);
    c.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    match tokio::time::timeout(limite, c.output()).await {
        Ok(Ok(o)) => Ok(o),
        Ok(Err(e)) => Err(e.to_string()),
        Err(_) => Err(format!("não respondeu em {} s", limite.as_secs())),
    }
}

#[async_trait]
impl Executor for ExecutorWsl {
    fn nome(&self) -> &'static str {
        "wsl"
    }

    fn capacidades(&self) -> Capacidades {
        Capacidades {
            linguagens: vec![Linguagem::Python, Linguagem::Javascript, Linguagem::Bash],
            pacotes_nativos: true,
            rede_possivel: true,
            isolamento: Isolamento::Fraco,
            observacao: "distro WSL2 dedicada, sem rede, sem discos do Windows; isolamento \
                         mais fraco que contêiner, por isso pede aprovação"
                .into(),
        }
    }

    async fn verificar(&self) -> Disponibilidade {
        if !cfg!(windows) {
            return Disponibilidade::nao(
                "o WSL só existe no Windows",
                "neste sistema use Docker, Podman ou o modo WASM",
            );
        }
        if Self::wsl().is_none() {
            return Disponibilidade::nao(
                "wsl.exe não encontrado",
                "rode `wsl --install --no-distribution` como administrador e reinicie",
            );
        }
        match Self::distros().await {
            Ok(d) if d.iter().any(|x| x == DISTRO) => {
                Disponibilidade::sim(format!("distro {DISTRO} pronta"))
            }
            Ok(_) => Disponibilidade::nao(
                format!("a distro {DISTRO} não existe"),
                "rode `zylos-cli sandbox preparar-wsl`",
            ),
            Err(e) => Disponibilidade::nao(e, "confira o WSL com `wsl --status`"),
        }
    }

    async fn executar(&self, p: &PedidoExecucao) -> Result<ResultadoExecucao, ErroExecucao> {
        crate::executor::recusar_rede(p, "wsl")?;
        let wsl = Self::wsl().ok_or_else(|| ErroExecucao::Indisponivel {
            executor: "wsl".into(),
            detalhe: "o WSL só existe no Windows".into(),
        })?;
        let id = id_curto();
        let arquivo = gravar_codigo(p, &id)?;
        let tempo = p.tempo_limite.as_secs().max(1);
        let pasta = caminho_simples(&p.pasta_trabalho);
        let script = script_execucao(&pasta, p.linguagem, &arquivo, tempo, p.memoria_bytes)?;
        let r = comando(
            &wsl,
            &[
                "-d", DISTRO, "-u", "root", "--exec", "/bin/sh", "-c", &script,
            ],
            p.tempo_limite + Duration::from_secs(60),
        )
        .await;
        let _ = std::fs::remove_file(p.pasta_trabalho.join(&arquivo));
        let o = r.map_err(|e| ErroExecucao::Falha(format!("wsl {e}")))?;
        let codigo = o.status.code().map(i64::from).unwrap_or(137);
        let morto = morto_por_sinal(codigo);
        Ok(ResultadoExecucao {
            executor: "wsl".into(),
            codigo_saida: codigo,
            saida: cortar(&String::from_utf8_lossy(&o.stdout)),
            erros: cortar(&String::from_utf8_lossy(&o.stderr)),
            morto,
            motivo_morte: morto.then(|| format!("passou de {tempo} s ou do limite de memória")),
        })
    }
}

/// O `timeout -s KILL` roda com `exec`, então o próprio processo morre por SIGKILL e o
/// `wsl.exe` devolve o número do sinal (9), não o 137 que um shell devolveria. Os dois
/// valores querem dizer que o código foi morto (tempo ou memória). Medido num Windows real
/// com WSL 2.
fn morto_por_sinal(codigo: i64) -> bool {
    matches!(codigo, 9 | 137)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sigkill_vale_como_morto_com_ou_sem_shell() {
        assert!(morto_por_sinal(9));
        assert!(morto_por_sinal(137));
        assert!(!morto_por_sinal(0));
        assert!(!morto_por_sinal(1));
        assert!(!morto_por_sinal(124));
    }

    #[test]
    fn le_lista_utf16_e_utf8() {
        let mut b = vec![0xff, 0xfe];
        for c in "Ubuntu\r\nzylos-sandbox\r\n".encode_utf16() {
            b.extend_from_slice(&c.to_le_bytes());
        }
        assert_eq!(ler_lista_wsl(&b), vec!["Ubuntu", "zylos-sandbox"]);
        let b: Vec<u8> = "Ubuntu\r\n"
            .encode_utf16()
            .flat_map(|c| c.to_le_bytes())
            .collect();
        assert_eq!(ler_lista_wsl(&b), vec!["Ubuntu"]);
        assert_eq!(ler_lista_wsl(b"Debian\nzylos-sandbox\n").len(), 2);
    }

    #[test]
    fn script_sem_rede_so_work_e_sem_privilegio() {
        let s = script_execucao(
            r"C:\Users\usuario\.zylos\espaco\x",
            Linguagem::Python,
            ".zylos/run-a.py",
            9,
            268435456,
        )
        .unwrap();
        assert!(s.starts_with("exec unshare --mount --net"), "{s}");
        assert!(s.contains(r"mount -t drvfs 'C:\Users\usuario\.zylos\espaco\x' /work"));
        assert!(s.contains("setpriv --reuid=1000 --regid=1000 --clear-groups --no-new-privs"));
        assert!(
            s.contains("prlimit --as=268435456 -- timeout -s KILL 9 python3 /work/.zylos/run-a.py")
        );
        let node = script_execucao(r"C:\x", Linguagem::Javascript, "a.js", 3, 1).unwrap();
        assert!(!node.contains("prlimit"));
        assert!(script_execucao("C:\\x'; rm -rf /", Linguagem::Bash, "a", 1, 1).is_err());
    }

    #[test]
    fn preparo_desliga_discos_e_interop() {
        assert!(SCRIPT_PREPARO.contains("[automount]\\nenabled=false"));
        assert!(SCRIPT_PREPARO.contains("[interop]\\nenabled=false"));
        assert!(
            url_alpine().ends_with("v3.20/releases/x86_64/alpine-minirootfs-3.20.3-x86_64.tar.gz")
        );
    }

    #[tokio::test]
    async fn fora_do_windows_explica() {
        if cfg!(windows) {
            return;
        }
        let d = ExecutorWsl::novo("/tmp").verificar().await;
        assert!(!d.disponivel);
        assert!(d.detalhe.contains("só existe no Windows"));
    }
}
