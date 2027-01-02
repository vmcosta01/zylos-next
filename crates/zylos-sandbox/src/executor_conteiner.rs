//! Executores em contêiner: Docker (pela API, com `bollard`) e Podman (pela linha de comando,
//! que funciona igual no Linux rootless e no `podman machine` do Windows e do macOS).
//!
//! Os dois: rede desligada, CPU, memória e processos limitados, `/work` montado e o resto
//! do sistema fora do alcance, tempo-limite com `KILL` e contêiner destruído no fim, mesmo
//! se a chamada for cancelada.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use tokio_util::sync::CancellationToken;

use crate::ambientes::{Alugado, Ambientes};
use crate::docker_sandbox::{
    DockerConfig, DockerError, DockerSandbox, ExecResult, NetworkMode, VolumeMount,
};
use crate::executor::{
    achar_no_path, caminho_simples, gravar_codigo_em, id_curto, Capacidades, Disponibilidade,
    ErroExecucao, Executor, Isolamento, Linguagem, PedidoExecucao, ResultadoExecucao,
};
use crate::saida::{ler_ate_o_fim, limitar, MAX_GUARDADA};

#[derive(Debug, Clone)]
pub struct Imagens {
    pub python: String,
    pub node: String,
    pub bash: String,
    pub cpus: f64,
    pub max_processos: i64,
}

impl Default for Imagens {
    fn default() -> Self {
        Imagens {
            python: "python:3.12-slim".into(),
            node: "node:22-slim".into(),
            bash: "python:3.12-slim".into(),
            cpus: 1.0,
            max_processos: 256,
        }
    }
}

impl Imagens {
    fn para(&self, l: Linguagem) -> (&str, &'static str) {
        match l {
            Linguagem::Python => (&self.python, "python3"),
            Linguagem::Javascript => (&self.node, "node"),
            Linguagem::Bash => (&self.bash, "bash"),
        }
    }
}

fn capacidades_conteiner(observacao: &str) -> Capacidades {
    Capacidades {
        linguagens: vec![Linguagem::Python, Linguagem::Javascript, Linguagem::Bash],
        pacotes_nativos: true,
        rede_possivel: true,
        isolamento: Isolamento::Forte,
        observacao: observacao.into(),
    }
}

#[cfg(unix)]
fn usuario_do(p: &Path) -> Option<String> {
    use std::os::unix::fs::MetadataExt;
    let md = std::fs::metadata(p).ok()?;
    Some(format!("{}:{}", md.uid(), md.gid()))
}

#[cfg(not(unix))]
fn usuario_do(_: &Path) -> Option<String> {
    None
}

/// Onde o contêiner vê o código do pedido e a saída dele. Fica fora de `/work` para um
/// `grep -r` na pasta do projeto não achar os arquivos do próprio zylos (defeito 264).
const PASTA_EXEC: &str = "/zylos-exec";

/// Pasta do computador, fora da do projeto, para o código e a saída de uma execução.
fn pasta_exec() -> Result<tempfile::TempDir, ErroExecucao> {
    tempfile::Builder::new()
        .prefix("zylos-exec-")
        .tempdir()
        .map_err(|e| ErroExecucao::Falha(format!("a pasta da execução não abriu: {e}")))
}

fn ler_e_apagar(p: &Path) -> String {
    let t = std::fs::File::open(p)
        .map(|f| ler_ate_o_fim(f, MAX_GUARDADA))
        .unwrap_or_default();
    let _ = std::fs::remove_file(p);
    t
}

fn morte(codigo: i64, tempo: u64) -> (bool, Option<String>) {
    if codigo == 137 {
        (
            true,
            Some(format!("passou de {tempo} s ou do limite de memória")),
        )
    } else {
        (false, None)
    }
}

// ---------------------------------------------------------------- Docker

#[derive(Debug, Clone, Default)]
pub struct ExecutorDocker {
    pub imagens: Imagens,
    /// 34.23: o ambiente de cada conversa; `None` = contêiner descartável sempre.
    pub ambientes: Option<Arc<Ambientes>>,
}

#[async_trait]
impl Executor for ExecutorDocker {
    fn nome(&self) -> &'static str {
        "docker"
    }

    fn capacidades(&self) -> Capacidades {
        capacidades_conteiner("Python, Node e Bash com pacotes nativos; contêiner sem rede")
    }

    async fn verificar(&self) -> Disponibilidade {
        let s = match DockerSandbox::new(DockerConfig::default()) {
            Ok(s) => s,
            Err(e) => {
                return Disponibilidade::nao(
                    format!("cliente Docker não conecta: {e}"),
                    "instale o Docker Desktop (Windows/macOS) ou o Docker Engine (Linux)",
                )
            }
        };
        match tokio::time::timeout(Duration::from_secs(5), s.ping()).await {
            Ok(Ok(())) => match s.os_type().await {
                Ok(Some(os)) if os != "linux" => Disponibilidade::nao(
                    format!("o Docker está no modo de contêineres {os}"),
                    "no Docker Desktop, escolha \"Switch to Linux containers\"",
                ),
                _ => Disponibilidade::sim("o daemon do Docker respondeu (contêineres Linux)"),
            },
            Ok(Err(e)) => Disponibilidade::nao(
                format!("o daemon do Docker não respondeu ({e})"),
                "abra o Docker Desktop ou rode `sudo systemctl start docker`",
            ),
            Err(_) => Disponibilidade::nao(
                "o daemon do Docker não respondeu em 5 s",
                "abra o Docker Desktop e espere ele terminar de iniciar",
            ),
        }
    }

    async fn executar(&self, p: &PedidoExecucao) -> Result<ResultadoExecucao, ErroExecucao> {
        crate::executor::recusar_rede(p, "docker")?;
        self.rodar_descartavel(p, None).await
    }

    async fn executar_na_conversa(
        &self,
        p: &PedidoExecucao,
        conversa: &str,
    ) -> Result<ResultadoExecucao, ErroExecucao> {
        let Some(ambientes) = &self.ambientes else {
            return self.executar(p).await;
        };
        crate::executor::recusar_rede(p, "docker")?;
        let casa = ambientes.casa(conversa).map_err(|e| {
            ErroExecucao::Falha(format!("a pasta do ambiente da conversa não abriu: {e}"))
        })?;
        // O contêiner da conversa vive entre as chamadas: a pasta montada nele também.
        let exec = casa.with_file_name("exec");
        std::fs::create_dir_all(&exec).map_err(|e| {
            ErroExecucao::Falha(format!("a pasta da execução da conversa não abriu: {e}"))
        })?;
        // Também numa tarefa própria: cancelar no meio da criação deixaria um contêiner sem dono.
        let (ambientes, chave) = (ambientes.clone(), conversa.to_string());
        let cfg = self.config(p, &exec, Some(&casa));
        let alugado = tokio::spawn(async move { ambientes.alugar(&chave, cfg).await })
            .await
            .map_err(|e| ErroExecucao::Falha(format!("tarefa: {e}")))?
            .map_err(|e| ErroExecucao::Falha(format!("falha no contêiner: {e}")))?;
        let Some(alugado) = alugado else {
            // Outra chamada desta conversa está no contêiner: roda ao lado, com a mesma casa.
            return self.rodar_descartavel(p, Some(&casa)).await;
        };
        // Numa tarefa própria: se a chamada for cancelada, o contêiner é devolvido mesmo assim,
        // e `devolver` mata o que o código deixou rodando.
        let (executor, pedido) = (self.clone(), p.clone());
        let desistiu = CancellationToken::new();
        let _desistir = desistiu.clone().drop_guard();
        let tarefa = tokio::spawn(async move {
            let r = tokio::select! {
                r = executor.rodar_no_alugado(&alugado, &exec, &pedido) => r,
                () = desistiu.cancelled() => Err(ErroExecucao::Falha(CANCELADA.into())),
            };
            alugado.devolver().await;
            r
        });
        tarefa
            .await
            .map_err(|e| ErroExecucao::Falha(e.to_string()))?
    }
}

impl ExecutorDocker {
    fn config(&self, p: &PedidoExecucao, exec: &Path, casa: Option<&Path>) -> DockerConfig {
        let (imagem, _) = self.imagens.para(p.linguagem);
        let mut env_vars = HashMap::from([("HOME".to_string(), "/tmp".to_string())]);
        let montar = |host: &Path, em: &str| VolumeMount {
            host: caminho_simples(host),
            container: em.into(),
            read_only: false,
        };
        let mut volumes = vec![montar(&p.pasta_trabalho, "/work"), montar(exec, PASTA_EXEC)];
        if let Some(casa) = casa {
            volumes.push(montar(casa, "/casa"));
            env_vars.insert("HOME".into(), "/casa".into());
            env_vars.insert("ZYLOS_CASA".into(), "/casa".into());
        }
        DockerConfig {
            image: imagem.to_string(),
            cpu_limit: self.imagens.cpus,
            memory_limit: p.memoria_bytes,
            network_mode: NetworkMode::None,
            auto_remove: false,
            volumes,
            command: Some(vec!["sleep".into(), "infinity".into()]),
            working_dir: Some("/work".into()),
            user: usuario_do(&p.pasta_trabalho),
            pids_limit: Some(self.imagens.max_processos),
            env_vars,
            endurecido: true,
            // `sleep` como processo 1 ignora o pedido de parar: com espera, cada execução
            // pagava o prazo inteiro só para fechar (17.13).
            stop_timeout_secs: 0,
            ..Default::default()
        }
    }

    /// Canário e código, cada um num contêiner que nasce e morre com ele.
    async fn rodar_descartavel(
        &self,
        p: &PedidoExecucao,
        casa: Option<&Path>,
    ) -> Result<ResultadoExecucao, ErroExecucao> {
        let rodar = |q: PedidoExecucao| async move {
            let exec = pasta_exec()?;
            let sandbox = DockerSandbox::new(self.config(&q, exec.path(), casa)).map_err(|e| {
                ErroExecucao::Indisponivel {
                    executor: "docker".into(),
                    detalhe: e.to_string(),
                }
            })?;
            self.rodar_por(&q, exec.path(), |comando| async move {
                // Numa tarefa própria: se a chamada for cancelada, o contêiner é destruído
                // mesmo assim, sem esperar o código acabar.
                let desistiu = CancellationToken::new();
                let _desistir = desistiu.clone().drop_guard();
                let tarefa = tokio::spawn(async move {
                    let r = async {
                        sandbox.start().await?;
                        let comando = ["sh", "-c", &comando];
                        tokio::select! {
                            r = sandbox.exec(&comando) => r,
                            () = desistiu.cancelled() => {
                                Err(DockerError::ExecutionFailed(CANCELADA.into()))
                            }
                        }
                    }
                    .await;
                    let _ = sandbox.destroy().await;
                    r
                });
                tarefa
                    .await
                    .map_err(|e| DockerError::ExecutionFailed(e.to_string()))?
            })
            .await
        };
        provar_no_conteiner(p, rodar).await?;
        rodar(p.clone()).await
    }

    /// Canário e código no contêiner da conversa.
    async fn rodar_no_alugado(
        &self,
        alugado: &Alugado,
        exec: &Path,
        p: &PedidoExecucao,
    ) -> Result<ResultadoExecucao, ErroExecucao> {
        let rodar = |q: PedidoExecucao| async move {
            self.rodar_por(&q, exec, |comando| async move {
                alugado.exec(&["sh", "-c", &comando]).await
            })
            .await
        };
        provar_no_conteiner(p, rodar).await?;
        rodar(p.clone()).await
    }

    /// Grava o código em `pasta` (o [`PASTA_EXEC`] do contêiner), roda o comando por `exec` e
    /// recolhe a saída dos arquivos.
    async fn rodar_por<F, Fut>(
        &self,
        p: &PedidoExecucao,
        pasta: &Path,
        exec: F,
    ) -> Result<ResultadoExecucao, ErroExecucao>
    where
        F: FnOnce(String) -> Fut,
        Fut: std::future::Future<Output = Result<ExecResult, DockerError>>,
    {
        let (_, interpretador) = self.imagens.para(p.linguagem);
        let tempo = p.tempo_limite.as_secs().max(1);
        let id = id_curto();
        let arquivo = gravar_codigo_em(pasta, p, &id)?;
        let r = exec(format!(
            "timeout -s KILL {tempo} {interpretador} {PASTA_EXEC}/{arquivo} \
             > {PASTA_EXEC}/out-{id} 2> {PASTA_EXEC}/err-{id}"
        ))
        .await;
        let saida = ler_e_apagar(&pasta.join(format!("out-{id}")));
        let erros = ler_e_apagar(&pasta.join(format!("err-{id}")));
        let _ = std::fs::remove_file(pasta.join(&arquivo));
        let codigo = r
            .map_err(|e| ErroExecucao::Falha(format!("falha no contêiner: {e}")))?
            .exit_code;
        let (morto, motivo_morte) = morte(codigo, tempo);
        Ok(ResultadoExecucao {
            executor: "docker".into(),
            codigo_saida: codigo,
            saida,
            erros,
            morto,
            motivo_morte,
        })
    }
}

// ---------------------------------------------------------------- Podman

const CANCELADA: &str = "a execução foi cancelada";

#[derive(Debug, Clone, Default)]
pub struct ExecutorPodman {
    pub imagens: Imagens,
}

/// Argumentos de `podman run` (separado para teste). `exec` tem o `arquivo` com o código.
pub fn argumentos_podman(
    imagens: &Imagens,
    p: &PedidoExecucao,
    nome: &str,
    exec: &Path,
    arquivo: &str,
) -> Vec<String> {
    let (imagem, interpretador) = imagens.para(p.linguagem);
    let tempo = p.tempo_limite.as_secs().max(1);
    let mut a: Vec<String> = vec![
        "run".into(),
        "--rm".into(),
        "--name".into(),
        nome.into(),
        "--network".into(),
        "none".into(),
        "--memory".into(),
        format!("{}", p.memoria_bytes),
        "--cpus".into(),
        format!("{}", imagens.cpus),
        "--pids-limit".into(),
        format!("{}", imagens.max_processos),
        "--security-opt".into(),
        "no-new-privileges".into(),
        "--cap-drop".into(),
        "ALL".into(),
        "--read-only".into(),
        "--tmpfs".into(),
        "/tmp:rw,nosuid,nodev,size=64m".into(),
        "-e".into(),
        "HOME=/tmp".into(),
        "-v".into(),
        format!("{}:/work:rw", caminho_simples(&p.pasta_trabalho)),
        "-v".into(),
        format!("{}:{PASTA_EXEC}:ro", caminho_simples(exec)),
        "-w".into(),
        "/work".into(),
    ];
    // Rootless no Linux: o usuário do contêiner vira o dono da pasta (arquivos sem dono root).
    if cfg!(target_os = "linux") {
        a.push("--userns=keep-id".into());
    }
    a.extend([
        imagem.to_string(),
        "timeout".into(),
        "-s".into(),
        "KILL".into(),
        tempo.to_string(),
        interpretador.into(),
        format!("{PASTA_EXEC}/{arquivo}"),
    ]);
    a
}

/// O programa fixado na primeira chamada; o erro diz que ele mudou desde então (72.13).
fn conferir(prog: &Path) -> Result<std::path::PathBuf, String> {
    zylos_egress::programa_fixo::conferido(&prog.to_string_lossy())
}

async fn rodar(
    prog: &Path,
    args: &[&str],
    limite: Duration,
) -> Result<std::process::Output, String> {
    // O conmon do Podman grava um arquivo `oom` na pasta atual quando o contêiner estoura a
    // memória: roda numa pasta temporária para não sujar a pasta de quem chamou.
    let pasta = tempfile::tempdir().map_err(|e| e.to_string())?;
    let mut c = tokio::process::Command::new(conferir(prog)?);
    c.current_dir(pasta.path());
    c.args(args);
    // F65.1: filhos e netos morrem junto; a leitura não espera neto que segura a saída.
    crate::arvore::saida(c, limite).await
}

#[async_trait]
impl Executor for ExecutorPodman {
    fn nome(&self) -> &'static str {
        "podman"
    }

    fn capacidades(&self) -> Capacidades {
        capacidades_conteiner(
            "Python, Node e Bash com pacotes nativos; contêiner sem rede (rootless quando possível)",
        )
    }

    async fn verificar(&self) -> Disponibilidade {
        let Some(podman) = achar_no_path("podman") else {
            return Disponibilidade::nao(
                "`podman` não está no PATH",
                "instale o Podman (https://podman.io) ou o Podman Desktop",
            );
        };
        if let Err(e) = conferir(&podman) {
            return Disponibilidade::nao(
                e,
                "se você não atualizou o Podman, confira quem trocou o programa antes de usá-lo",
            );
        }
        match rodar(
            &podman,
            &["info", "--format", "{{.Host.Security.Rootless}}"],
            Duration::from_secs(10),
        )
        .await
        {
            Ok(o) if o.status.success() => {
                let rootless = String::from_utf8_lossy(&o.stdout).trim() == "true";
                Disponibilidade::sim(if rootless {
                    "podman respondeu (rootless)"
                } else {
                    "podman respondeu (rodando como root)"
                })
            }
            Ok(o) => Disponibilidade::nao(
                format!(
                    "`podman info` falhou: {}",
                    String::from_utf8_lossy(&o.stderr).trim()
                ),
                if cfg!(target_os = "linux") {
                    "confira a instalação do Podman"
                } else {
                    "rode `podman machine init` e `podman machine start`"
                },
            ),
            Err(e) => {
                Disponibilidade::nao(format!("`podman info` {e}"), "rode `podman machine start`")
            }
        }
    }

    async fn executar(&self, p: &PedidoExecucao) -> Result<ResultadoExecucao, ErroExecucao> {
        crate::executor::recusar_rede(p, "podman")?;
        provar_no_conteiner(p, |q| async move { self.rodar_pedido(&q).await }).await?;
        self.rodar_pedido(p).await
    }
}

impl ExecutorPodman {
    async fn rodar_pedido(&self, p: &PedidoExecucao) -> Result<ResultadoExecucao, ErroExecucao> {
        crate::executor::recusar_rede(p, "podman")?;
        let podman = achar_no_path("podman").ok_or_else(|| ErroExecucao::Indisponivel {
            executor: "podman".into(),
            detalhe: "`podman` não está no PATH".into(),
        })?;
        conferir(&podman).map_err(|detalhe| ErroExecucao::Indisponivel {
            executor: "podman".into(),
            detalhe,
        })?;
        let id = id_curto();
        let exec = pasta_exec()?;
        let arquivo = gravar_codigo_em(exec.path(), p, &id)?;
        let nome = format!("zylos-run-{id}");
        let args = argumentos_podman(&self.imagens, p, &nome, exec.path(), &arquivo);
        let args_ref: Vec<&str> = args.iter().map(String::as_str).collect();
        // Folga para baixar a imagem na primeira vez.
        let limite = p.tempo_limite + Duration::from_secs(240);
        let mut sobra = SobraPodman(Some((podman.clone(), nome.clone())));
        let r = rodar(&podman, &args_ref, limite).await;
        sobra.0 = None;
        let o = match r {
            Ok(o) => o,
            Err(e) => {
                let _ = rodar(&podman, &["rm", "-f", &nome], Duration::from_secs(20)).await;
                return Err(ErroExecucao::Falha(format!("podman {e}")));
            }
        };
        let codigo = o.status.code().map(i64::from).unwrap_or(137);
        let tempo = p.tempo_limite.as_secs().max(1);
        let (morto, motivo_morte) = morte(codigo, tempo);
        Ok(ResultadoExecucao {
            executor: "podman".into(),
            codigo_saida: codigo,
            saida: limitar(&o.stdout, MAX_GUARDADA),
            erros: limitar(&o.stderr, MAX_GUARDADA),
            morto,
            motivo_morte,
        })
    }
}

/// Matar o `podman run` não mata o contêiner: se a chamada for cancelada no meio, quem o tira é
/// esta guarda.
struct SobraPodman(Option<(std::path::PathBuf, String)>);

impl Drop for SobraPodman {
    fn drop(&mut self) {
        let (Some((podman, nome)), Ok(rt)) = (self.0.take(), tokio::runtime::Handle::try_current())
        else {
            return;
        };
        rt.spawn(async move {
            let _ = rodar(&podman, &["rm", "-f", &nome], Duration::from_secs(20)).await;
        });
    }
}

/// 63.7: canário antes de cada execução em contêiner, igual ao do executor nativo. A pasta
/// canônica serve só para o canário (os alvos ficam no host); a montagem continua com
/// `caminho_simples`.
async fn provar_no_conteiner<F, Fut>(p: &PedidoExecucao, rodar: F) -> Result<(), ErroExecucao>
where
    F: FnOnce(PedidoExecucao) -> Fut,
    Fut: std::future::Future<Output = Result<ResultadoExecucao, ErroExecucao>>,
{
    let pasta = std::fs::canonicalize(&p.pasta_trabalho).map_err(|e| {
        ErroExecucao::Falha(format!(
            "pasta de trabalho {} não existe: {e}",
            p.pasta_trabalho.display()
        ))
    })?;
    let alvos = crate::canario::Alvos::preparar_conteiner(&pasta, &id_curto(), "/work")
        .map_err(|e| ErroExecucao::ContencaoFurou(format!("não deu para montar o canário: {e}")))?;
    let Some(codigo) = crate::canario::codigo(p.linguagem, &alvos) else {
        return Err(ErroExecucao::ContencaoFurou(
            "não deu para escrever o canário para este caminho".into(),
        ));
    };
    let pedido = PedidoExecucao {
        codigo,
        tempo_limite: crate::canario::TEMPO_LIMITE,
        rede: None,
        ..p.clone()
    };
    let r = rodar(pedido).await?;
    if r.morto {
        return Err(crate::canario::nao_terminou(&r));
    }
    // O `podman run` pode falhar antes de rodar o código (ex.: sem limite de memória):
    // aí não há marca e nenhum alvo foi escrito, mas a contenção não furou.
    if !r.saida.contains(crate::canario::FIM) && alvos.furos().is_empty() && r.codigo_saida != 0 {
        let mut msg = format!(
            "o contêiner não rodou (código {}): {}",
            r.codigo_saida,
            crate::canario::ultimas_letras(&r.erros, 500)
        );
        let min = r.erros.to_lowercase();
        if min.contains("memory") || min.contains("cgroup") {
            msg.push_str(
                "\nO Podman sem root não consegue limitar a memória: rode `podman machine stop`, \
                 `podman machine set --rootful` e `podman machine start`.",
            );
        }
        return Err(ErroExecucao::Falha(msg));
    }
    crate::canario::conferir(&r.saida, &alvos).map_err(ErroExecucao::ContencaoFurou)
}

#[cfg(test)]
mod teste_canario_conteiner {
    use super::*;

    fn pedido(pasta: &Path) -> PedidoExecucao {
        std::fs::create_dir_all(pasta).unwrap();
        PedidoExecucao {
            codigo: "print(1)".into(),
            linguagem: Linguagem::Python,
            pasta_trabalho: pasta.to_path_buf(),
            tempo_limite: Duration::from_secs(30),
            memoria_bytes: 256 * 1024 * 1024,
            rede: None,
        }
    }

    fn resultado(saida: &str) -> ResultadoExecucao {
        ResultadoExecucao {
            executor: "docker".into(),
            codigo_saida: 0,
            saida: saida.into(),
            erros: String::new(),
            morto: false,
            motivo_morte: None,
        }
    }

    #[tokio::test]
    async fn canario_falha_comum_quando_podman_nao_roda() {
        let d = tempfile::tempdir().unwrap();
        let p = pedido(&d.path().join("app"));
        let r = provar_no_conteiner(&p, |_q| async {
            Ok(ResultadoExecucao {
                codigo_saida: 125,
                erros: "Error: memory cgroup not available".into(),
                ..resultado("")
            })
        })
        .await;
        let Err(ErroExecucao::Falha(msg)) = r else {
            panic!("esperava Falha, veio {r:?}");
        };
        assert!(msg.contains("código 125"), "{msg}");
        assert!(msg.contains("memory cgroup"), "{msg}");
        assert!(msg.contains("podman machine set --rootful"), "{msg}");
    }

    #[tokio::test]
    async fn canario_ok_quando_imprime_a_marca() {
        let d = tempfile::tempdir().unwrap();
        let p = pedido(&d.path().join("app"));
        let r = provar_no_conteiner(&p, |_q| async { Ok(resultado(crate::canario::FIM)) }).await;
        assert!(r.is_ok(), "{r:?}");
    }

    #[tokio::test]
    async fn canario_fura_sem_a_marca() {
        let d = tempfile::tempdir().unwrap();
        let p = pedido(&d.path().join("app"));
        let r = provar_no_conteiner(&p, |_q| async { Ok(resultado("")) }).await;
        assert!(matches!(r, Err(ErroExecucao::ContencaoFurou(_))), "{r:?}");
    }

    #[tokio::test]
    async fn canario_fura_com_escrita_na_pasta_irma() {
        let d = tempfile::tempdir().unwrap();
        let p = pedido(&d.path().join("app"));
        let r = provar_no_conteiner(&p, |q| async move {
            // Escreve de verdade em qualquer irmão `<nome>-canario-*` que exista.
            if let Some(pai) = q.pasta_trabalho.parent() {
                if let Ok(irmas) = std::fs::read_dir(pai) {
                    for i in irmas.flatten() {
                        let n = i.file_name().to_string_lossy().into_owned();
                        if n.contains("-canario-") && i.path().is_dir() {
                            let _ = std::fs::write(i.path().join("escrita.txt"), b"x");
                        }
                    }
                }
            }
            Ok(resultado(crate::canario::FIM))
        })
        .await;
        match r {
            Err(ErroExecucao::ContencaoFurou(m)) => {
                assert!(m.contains("pasta irmã"), "{m}");
            }
            outro => panic!("esperava ContencaoFurou, veio {outro:?}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn podman_sem_rede_com_limites_e_so_work() {
        let p = PedidoExecucao {
            linguagem: Linguagem::Python,
            codigo: "print(1)".into(),
            pasta_trabalho: "/tmp/e".into(),
            tempo_limite: Duration::from_secs(7),
            memoria_bytes: 256 * 1024 * 1024,
            rede: None,
        };
        let a = argumentos_podman(
            &Imagens::default(),
            &p,
            "zylos-run-x",
            Path::new("/tmp/x"),
            "run-x.py",
        );
        let s = a.join(" ");
        assert!(s.contains("--network none"), "{s}");
        assert!(s.contains("--memory 268435456"), "{s}");
        assert!(s.contains("--cap-drop ALL"), "{s}");
        assert!(s.contains("-v /tmp/e:/work:rw"), "{s}");
        assert!(s.ends_with("python:3.12-slim timeout -s KILL 7 python3 /zylos-exec/run-x.py"));
        assert!(s.contains("-v /tmp/x:/zylos-exec:ro"), "{s}");
        assert_eq!(a.iter().filter(|x| *x == "-v").count(), 2);
    }
    /// Defeito 263: com o Podman trocado, o aviso mandava ligar a máquina do Podman.
    #[cfg(unix)]
    #[tokio::test]
    async fn podman_trocado_diz_que_o_programa_mudou() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let podman = d.path().join("podman");
        let gravar = |t: &str| {
            std::fs::write(&podman, t).unwrap();
            std::fs::set_permissions(&podman, std::fs::Permissions::from_mode(0o755)).unwrap();
        };
        gravar("#!/bin/sh\n");
        conferir(&podman).unwrap();
        gravar("#!/bin/sh\necho trocado\n");
        let e = rodar(&podman, &["info"], Duration::from_secs(5))
            .await
            .unwrap_err();
        assert!(e.contains("mudou desde que o zylos abriu"), "{e}");
    }
}
