//! Uma amostra do Terminal-Bench 2.1 com o laço do zylos (item 80.9). Sem número no nome de
//! propósito: o noturno roda os numerados, e este leva horas e pede Docker.
//!
//! `ZYLOS_BOT=<bot> cargo run -p zylos-exemplos --example terminal_bench`
//!
//! O conteúdo das tarefas nunca é gravado nem impresso: os autores do banco pedem que ele não
//! vaze para dados de treino. Saem daqui só nomes, notas e números.
//!
//! - `ZYLOS_TB_MODO`: `agente` (padrão), `oraculo` (roda a solução oficial: tem de acertar) ou
//!   `vazio` (não faz nada: tem de errar). Os dois últimos conferem a própria bancada.
//! - `ZYLOS_TB_TAREFAS`: nomes separados por vírgula, no lugar da amostra.
//! - `ZYLOS_TB_DOCKER`: o comando do Docker, como `wsl docker`.
//! - `ZYLOS_TB_SAIDA`: o JSON dos resultados; o que já foi medido não roda de novo.
//! - `ZYLOS_TB_PARALELO`: tarefas ao mesmo tempo (padrão 2).
//! - `ZYLOS_TB_REFERENCIA`: nota publicada, em porcentagem, para comparar.

use std::path::Path;
use std::process::{ExitCode, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{bail, Context as _, Result};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::io::AsyncWriteExt;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;
use tokio_util::sync::CancellationToken;
use zylos_agente::{Cerebro, MotivoFim, PedidoExecucao};
use zylos_exemplos::{agente_com, cerebro, limites, modelo_real, CerebroRoteiro, Volta};
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro, Saida};

const BANCO: &str = "https://huggingface.co/datasets/harborframework/terminal-bench-2.1";
const LISTA: &str = "https://huggingface.co/api/datasets/harborframework/terminal-bench-2.1";
const REVISAO: &str = "3e235dff6880252a587fa479c09bcb1e16edf2eb";

/// As 15 primeiras, na ordem do sha256 de `zylos-80.9:<nome>`, entre as 66 tarefas de até
/// 2 núcleos, 4 GB e 30 min. O sorteio é fixo: ninguém escolheu tarefa fácil.
const AMOSTRA: &str = "dna-insert,cobol-modernization,chess-best-move,path-tracing,\
overfull-hbox,sparql-university,sqlite-with-gcov,fix-git,git-leak-recovery,sqlite-db-truncate,\
qemu-startup,password-recovery,largest-eigenval,kv-store-grpc,break-filter-js-from-html";

const SISTEMA: &str = "Você trabalha sozinho num terminal Linux, como root, dentro de um \
contêiner. Ninguém responde perguntas. Examine antes de mudar, confira o resultado rodando-o e só \
termine quando o pedido estiver cumprido. Processo que precisa continuar vivo vai para segundo \
plano, com a saída redirecionada para um arquivo.";

/// A saída vai para um arquivo: num cano, um servidor deixado em segundo plano seguraria o
/// comando até o prazo. Saída enorme volta só com as pontas.
const RODAR: &str = r#"f=$(mktemp); timeout -k 5 "$1" bash -c "$2" >"$f" 2>&1; c=$?
if [ "$(wc -c <"$f")" -le 1000000 ]; then cat "$f"; else head -c 500000 "$f"; tail -c 500000 "$f"; fi
rm -f "$f"; exit $c"#;

/// O código de saída do `timeout` quando o prazo vence.
const PRAZO: i32 = 124;

const MAX_SAIDA: usize = 12_000;

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Modo {
    Agente,
    Oraculo,
    Vazio,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Resultado {
    nome: String,
    modo: Modo,
    modelo: String,
    /// `None`: a bancada falhou (veja `erro`), e a tarefa não conta.
    certo: Option<bool>,
    erro: Option<String>,
    passos: usize,
    tokens: u64,
    segundos: u64,
    fim: String,
}

/// O que interessa do `task.toml`.
#[derive(Deserialize)]
struct Ficha {
    environment: Ambiente,
    agent: Prazo,
    verifier: Prazo,
}

#[derive(Deserialize)]
struct Ambiente {
    docker_image: String,
    cpus: f64,
    memory_mb: u64,
}

#[derive(Deserialize)]
struct Prazo {
    timeout_sec: f64,
}

impl Prazo {
    fn segundos(&self) -> u64 {
        self.timeout_sec as u64
    }
}

async fn baixar(http: &reqwest::Client, url: &str) -> Result<Vec<u8>> {
    let mut tentativas = 0;
    loop {
        let r = http.get(url).send().await?;
        tentativas += 1;
        if r.status() != reqwest::StatusCode::TOO_MANY_REQUESTS || tentativas == 6 {
            return Ok(r.error_for_status()?.bytes().await?.to_vec());
        }
        let espera = r.headers().get("retry-after");
        let espera = espera.and_then(|v| v.to_str().ok()?.parse().ok());
        let espera = espera.unwrap_or(30).min(300);
        tokio::time::sleep(Duration::from_secs(espera)).await;
    }
}

/// Um arquivo da tarefa, só em memória.
async fn arquivo(http: &reqwest::Client, caminho: &str) -> Result<Vec<u8>> {
    baixar(http, &format!("{BANCO}/resolve/{REVISAO}/{caminho}")).await
}

/// Os arquivos de uma pasta da tarefa, com o caminho relativo a `tasks/<nome>/`.
async fn pasta(http: &reqwest::Client, nome: &str, qual: &str) -> Result<Vec<(String, Vec<u8>)>> {
    let url = format!("{LISTA}/tree/{REVISAO}/tasks/{nome}/{qual}?recursive=true");
    let itens: Vec<Value> = serde_json::from_slice(&baixar(http, &url).await?)?;
    let mut arquivos = Vec::new();
    for item in itens.iter().filter(|i| i["type"] == "file") {
        let caminho = item["path"].as_str().context("item sem caminho")?;
        let rel = relativo(nome, caminho).context("caminho fora da tarefa")?;
        arquivos.push((rel.to_string(), arquivo(http, caminho).await?));
    }
    Ok(arquivos)
}

fn relativo<'a>(nome: &str, caminho: &'a str) -> Option<&'a str> {
    let rel = caminho
        .strip_prefix("tasks/")?
        .strip_prefix(nome)?
        .strip_prefix('/')?;
    (!rel.split('/').any(|p| p.is_empty() || p == "..")).then_some(rel)
}

/// O contêiner de uma tarefa. Não recebe nenhuma variável de ambiente deste computador.
struct Conteiner {
    docker: Vec<String>,
    nome: String,
}

impl Conteiner {
    /// Roda `docker <args>`; `None` = passou do prazo.
    async fn docker(
        &self,
        args: &[&str],
        entrada: &[u8],
        prazo: u64,
    ) -> Result<Option<(i32, String)>> {
        let mut filho = tokio::process::Command::new(&self.docker[0])
            .args(&self.docker[1..])
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .context("não consegui rodar o Docker")?;
        let mut cano = filho.stdin.take().context("sem entrada")?;
        let trabalho = async {
            cano.write_all(entrada).await?;
            drop(cano);
            filho.wait_with_output().await
        };
        let Ok(saida) = tokio::time::timeout(Duration::from_secs(prazo), trabalho).await else {
            return Ok(None);
        };
        let saida = saida?;
        let mut texto = String::from_utf8_lossy(&saida.stdout).into_owned();
        texto.push_str(&String::from_utf8_lossy(&saida.stderr));
        Ok(Some((saida.status.code().unwrap_or(-1), texto)))
    }

    async fn subir(&self, a: &Ambiente) -> Result<()> {
        let (cpus, memoria) = (a.cpus.to_string(), format!("{}m", a.memory_mb));
        let mut args = vec!["run", "-d", "--rm", "--name", &self.nome];
        args.extend(["--cpus", &cpus, "--memory", &memoria, &a.docker_image]);
        args.extend(["sh", "-c", "sleep infinity"]);
        match self.docker(&args, b"", 1200).await? {
            Some((0, _)) => Ok(()),
            Some((_, saida)) => bail!("o contêiner não subiu: {}", cortar(&saida, 300)),
            None => bail!("a imagem não baixou em 20 min"),
        }
    }

    /// Roda um comando no contêiner. Prazo vencido devolve [`PRAZO`] e o que saiu até ali.
    async fn rodar(&self, comando: &str, prazo: u64) -> Result<(i32, String)> {
        let segundos = prazo.to_string();
        let args = ["exec", &self.nome, "sh", "-c", RODAR, "sh"];
        let args = [&args[..], &[&segundos, comando]].concat();
        let saida = self.docker(&args, b"", prazo + 30).await?;
        Ok(match saida {
            // O `timeout` sai com 124, ou 137 quando teve de matar.
            Some((137, texto)) => (PRAZO, texto),
            Some(fim) => fim,
            None => (PRAZO, String::new()),
        })
    }

    async fn copiar(&self, arquivos: &[(String, Vec<u8>)]) -> Result<()> {
        let gravar = r#"mkdir -p "$(dirname "$1")" && cat > "$1""#;
        for (rel, conteudo) in arquivos {
            let destino = format!("/{rel}");
            let args = ["exec", "-i", &self.nome, "sh", "-c", gravar, "sh", &destino];
            let saida = self.docker(&args, conteudo, 120).await?;
            if !matches!(saida, Some((0, _))) {
                bail!("não consegui pôr os arquivos da tarefa no contêiner");
            }
        }
        Ok(())
    }

    /// Põe os testes oficiais, roda e lê a nota.
    async fn conferir(&self, testes: &[(String, Vec<u8>)], prazo: u64) -> Result<bool> {
        // O agente pode ter deixado os dois caminhos prontos: a conferência começa do zero.
        self.rodar("rm -rf /tests /logs/verifier; mkdir -p /logs/verifier", 60)
            .await?;
        self.copiar(testes).await?;
        self.rodar("bash /tests/test.sh", prazo).await?;
        let nota = self.rodar("cat /logs/verifier/reward.txt", 60).await?;
        let nota = nota.1.trim().parse::<f64>().ok();
        Ok(nota.context("o verificador não deu nota")? >= 1.0)
    }
}

/// Guarda o começo e o fim de um texto longo.
fn cortar(texto: &str, max: usize) -> String {
    let total = texto.chars().count();
    if total <= max {
        return texto.to_string();
    }
    let inicio: String = texto.chars().take(max / 2).collect();
    let fim: String = texto.chars().skip(total - max / 2).collect();
    let fora = total - max / 2 * 2;
    format!("{inicio}\n[... {fora} caracteres fora ...]\n{fim}")
}

struct Terminal {
    perfil: Perfil,
    conteiner: Arc<Conteiner>,
}

impl Terminal {
    fn novo(conteiner: Arc<Conteiner>) -> Self {
        let perfil = Perfil::novo(
            "terminal.executar",
            "Roda um comando bash no contêiner e devolve o código de saída e o que ele escreveu. \
             Cada chamada começa na pasta do projeto, num bash novo.",
            json!({
                "type": "object",
                "properties": {
                    "comando": {"type": "string"},
                    "segundos": {"type": "integer", "minimum": 1, "maximum": 600,
                                 "description": "prazo; sem ele, 120"}
                },
                "required": ["comando"],
                "additionalProperties": false
            }),
            Efeito::EscritaLocal,
        );
        Terminal { perfil, conteiner }
    }
}

#[async_trait]
impl Ferramenta for Terminal {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, args: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        let comando = args["comando"].as_str().unwrap_or_default();
        let prazo = args["segundos"].as_u64().unwrap_or(120);
        let saida = self.conteiner.rodar(comando, prazo).await;
        let (codigo, texto) = saida.map_err(|e| ErroFerramenta::falhou(e.to_string()))?;
        let aviso = if codigo == PRAZO {
            format!(" (passou de {prazo} s e foi encerrado)")
        } else {
            String::new()
        };
        let texto = cortar(&texto, MAX_SAIDA);
        Ok(Saida::texto(format!("saída {codigo}{aviso}\n{texto}")))
    }
}

struct Bancada {
    http: reqwest::Client,
    docker: Vec<String>,
    modo: Modo,
    cerebro: Arc<dyn Cerebro>,
}

impl Bancada {
    /// Mede uma tarefa. Falha da bancada vira `erro`, nunca nota zero.
    async fn medir(&self, nome: &str) -> Resultado {
        let inicio = Instant::now();
        let mut r = Resultado {
            nome: nome.to_string(),
            modo: self.modo,
            modelo: self.cerebro.modelo().to_string(),
            certo: None,
            erro: None,
            passos: 0,
            tokens: 0,
            segundos: 0,
            fim: String::new(),
        };
        let conteiner = Arc::new(Conteiner {
            docker: self.docker.clone(),
            nome: format!("zylos-tb-{nome}-{}", std::process::id()),
        });
        match self.tentar(nome, &conteiner, &mut r).await {
            Ok(certo) => r.certo = Some(certo),
            Err(e) => {
                let erro = format!("{e:#}");
                r.erro = Some(erro.split_whitespace().collect::<Vec<_>>().join(" "));
            }
        }
        let _ = conteiner
            .docker(&["rm", "-f", &conteiner.nome], b"", 60)
            .await;
        r.segundos = inicio.elapsed().as_secs();
        r
    }

    async fn tentar(&self, nome: &str, c: &Arc<Conteiner>, r: &mut Resultado) -> Result<bool> {
        let ficha = arquivo(&self.http, &format!("tasks/{nome}/task.toml")).await?;
        let ficha: Ficha = toml::from_str(&String::from_utf8(ficha)?)?;
        let testes = pasta(&self.http, nome, "tests").await?;
        c.subir(&ficha.environment).await?;
        let prazo = ficha.agent.segundos();
        match self.modo {
            Modo::Vazio => {}
            Modo::Oraculo => {
                c.copiar(&pasta(&self.http, nome, "solution").await?)
                    .await?;
                c.rodar("bash /solution/solve.sh", prazo).await?;
            }
            Modo::Agente => {
                let pedido = arquivo(&self.http, &format!("tasks/{nome}/instruction.md")).await?;
                self.agir(String::from_utf8(pedido)?, prazo, c, r).await?;
            }
        }
        c.conferir(&testes, ficha.verifier.segundos()).await
    }

    async fn agir(
        &self,
        tarefa: String,
        prazo: u64,
        c: &Arc<Conteiner>,
        r: &mut Resultado,
    ) -> Result<()> {
        let mut registro = Registro::novo();
        registro
            .registrar(Terminal::novo(c.clone()))
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        let agente = agente_com(self.cerebro.clone(), registro);
        let mut l = limites();
        l.max_passos = 150;
        l.max_segundos = prazo;
        l.max_custo_usd = None;
        l.max_tokens_contexto = 150_000;
        let pedido = PedidoExecucao {
            bot: "terminal-bench".into(),
            sistema: SISTEMA.into(),
            tarefa,
            historico: vec![],
            limites: l,
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        };
        let execucao = agente.executar(pedido, CancellationToken::new());
        match tokio::time::timeout(Duration::from_secs(prazo + 60), execucao).await {
            Ok(e) => {
                r.passos = e.passos.len();
                r.tokens = e.gasto.tokens_entrada_total + e.gasto.tokens_saida;
                r.fim = e.motivo_fim.map_or(String::new(), |m| format!("{m:?}"));
                // Provedor fora do ar não é erro do agente: a tarefa roda de novo depois.
                if e.motivo_fim == Some(MotivoFim::ErroProvedor) {
                    let erro = e.erro.as_deref().unwrap_or_default();
                    bail!("o modelo não respondeu: {}", cortar(erro, 200));
                }
            }
            Err(_) => r.fim = "passou do prazo".to_string(),
        }
        Ok(())
    }
}

/// Intervalo de Wilson de 95%, em porcentagem.
fn wilson(acertos: usize, total: usize) -> (f64, f64) {
    if total == 0 {
        return (0.0, 100.0);
    }
    let (n, z) = (total as f64, 1.96_f64);
    let p = acertos as f64 / n;
    let meio = p + z * z / (2.0 * n);
    let folga = z * (p * (1.0 - p) / n + z * z / (4.0 * n * n)).sqrt();
    let base = 1.0 + z * z / n;
    (
        ((meio - folga) / base).max(0.0) * 100.0,
        ((meio + folga) / base).min(1.0) * 100.0,
    )
}

/// Resultados da mesma rodada; erro da bancada fica de fora, para rodar de novo.
fn aproveitar(todos: Vec<Resultado>, modo: Modo, modelo: &str) -> Vec<Resultado> {
    todos
        .into_iter()
        .filter(|r| r.modo == modo && r.modelo == modelo && r.certo.is_some())
        .collect()
}

fn relatorio(resultados: &[Resultado], referencia: Option<f64>) -> String {
    let mut t = String::from(
        "| tarefa | resultado | passos | tokens | segundos | fim |\n|---|---|---|---|---|---|\n",
    );
    for r in resultados {
        let nota = match r.certo {
            Some(true) => "certo",
            Some(false) => "errado",
            None => r.erro.as_deref().unwrap_or("erro"),
        };
        t.push_str(&format!(
            "| {} | {nota} | {} | {} | {} | {} |\n",
            r.nome, r.passos, r.tokens, r.segundos, r.fim
        ));
    }
    let total = resultados.iter().filter(|r| r.certo.is_some()).count();
    let acertos = resultados.iter().filter(|r| r.certo == Some(true)).count();
    let (de, ate) = wilson(acertos, total);
    t.push_str(&format!(
        "\nAcertou {acertos} de {total} (95%: de {de:.0}% a {ate:.0}%); {} sem medida por falha da bancada.\n",
        resultados.len() - total
    ));
    if let Some(x) = referencia {
        let onde = if (de..=ate).contains(&x) {
            "dentro"
        } else {
            "fora"
        };
        t.push_str(&format!("A nota publicada, {x}%, fica {onde} do intervalo. Amostra pequena: indicação, não posição na tabela.\n"));
    }
    t
}

fn variavel(nome: &str) -> Option<String> {
    std::env::var(nome).ok().filter(|v| !v.trim().is_empty())
}

fn lista(texto: &str) -> Vec<String> {
    let itens = texto.split(',').map(|n| n.trim().to_string());
    itens.filter(|n| !n.is_empty()).collect()
}

#[tokio::main]
async fn main() -> Result<ExitCode> {
    let modo = variavel("ZYLOS_TB_MODO").unwrap_or_else(|| "agente".into());
    let modo: Modo = serde_json::from_value(json!(modo.trim()))
        .context("ZYLOS_TB_MODO é agente, oraculo ou vazio")?;
    if modo == Modo::Agente && !modelo_real() {
        println!("Sem ZYLOS_BOT não há o que medir: o Terminal-Bench pede um modelo de verdade.");
        return Ok(ExitCode::SUCCESS);
    }
    let docker = variavel("ZYLOS_TB_DOCKER").unwrap_or_else(|| "docker".into());
    let bancada = Arc::new(Bancada {
        http: reqwest::Client::builder()
            .timeout(Duration::from_secs(300))
            .build()?,
        docker: docker.split_whitespace().map(String::from).collect(),
        modo,
        cerebro: cerebro(CerebroRoteiro::novo(|_| Volta::Texto(String::new()))),
    });
    let destino =
        variavel("ZYLOS_TB_SAIDA").unwrap_or_else(|| "target/terminal-bench.json".to_string());
    let destino = Path::new(&destino);
    let antigos = match std::fs::read(destino) {
        Ok(b) => serde_json::from_slice(&b).context("resultados anteriores ilegíveis")?,
        Err(_) => Vec::new(),
    };
    let mut resultados = aproveitar(antigos, modo, bancada.cerebro.modelo());

    let vagas = variavel("ZYLOS_TB_PARALELO").and_then(|v| v.trim().parse().ok());
    let vagas = Arc::new(Semaphore::new(vagas.unwrap_or(2).max(1)));
    let nomes = lista(&variavel("ZYLOS_TB_TAREFAS").unwrap_or_else(|| AMOSTRA.into()));
    resultados.retain(|r| nomes.contains(&r.nome));
    let mut rodando = JoinSet::new();
    for nome in nomes {
        if resultados.iter().any(|r| r.nome == nome) {
            continue;
        }
        let (bancada, vagas) = (bancada.clone(), vagas.clone());
        rodando.spawn(async move {
            let _vaga = vagas.acquire_owned().await;
            bancada.medir(&nome).await
        });
    }
    if let Some(mae) = destino.parent() {
        std::fs::create_dir_all(mae)?;
    }
    while let Some(r) = rodando.join_next().await {
        let r = r?;
        println!("{}: {:?} em {} s", r.nome, r.certo, r.segundos);
        resultados.push(r);
        std::fs::write(destino, serde_json::to_vec_pretty(&resultados)?)?;
    }
    let referencia = variavel("ZYLOS_TB_REFERENCIA").and_then(|v| v.trim().parse().ok());
    println!("\n{}", relatorio(&resultados, referencia));

    let esperado = match modo {
        Modo::Agente => return Ok(ExitCode::SUCCESS),
        Modo::Oraculo => Some(true),
        Modo::Vazio => Some(false),
    };
    Ok(ExitCode::from(u8::from(
        resultados.iter().any(|r| r.certo != esperado),
    )))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn resultado(nome: &str, certo: Option<bool>) -> Resultado {
        Resultado {
            nome: nome.into(),
            modo: Modo::Agente,
            modelo: "m".into(),
            certo,
            erro: certo.is_none().then(|| "sem Docker".to_string()),
            passos: 1,
            tokens: 10,
            segundos: 2,
            fim: String::new(),
        }
    }

    #[test]
    fn ficha_aceita_numero_inteiro_e_com_ponto() {
        let ficha = |cpus: &str, prazo: &str| {
            let texto = format!("[environment]\ndocker_image = \"i\"\ncpus = {cpus}\nmemory_mb = 2048\ngpus = 0\n[agent]\ntimeout_sec = {prazo}\n[verifier]\ntimeout_sec = 60\n");
            toml::from_str::<Ficha>(&texto).map(|f| (f.environment.cpus, f.agent.segundos()))
        };
        assert_eq!(ficha("1", "900.0").unwrap(), (1.0, 900));
        assert_eq!(ficha("1.5", "900").unwrap(), (1.5, 900));
        assert!(ficha("\"muitas\"", "900").is_err());
    }

    #[test]
    fn saida_longa_guarda_as_pontas_sem_quebrar_acento() {
        let curto = cortar(&format!("a{}z", "é".repeat(100)), 10);
        assert_eq!(
            curto,
            "aéééé\n[... 92 caracteres fora ...]\néééé".to_string() + "z"
        );
        assert_eq!(cortar("ção", 3), "ção");
    }

    #[test]
    fn arquivo_so_entra_de_dentro_da_tarefa() {
        assert_eq!(relativo("x", "tasks/x/tests/a/b.sh"), Some("tests/a/b.sh"));
        assert_eq!(relativo("x", "tasks/x/tests/../../y"), None);
        assert_eq!(relativo("x", "tasks/xy/tests/a"), None);
    }

    #[test]
    fn retomada_refaz_falha_da_bancada_e_nao_mistura_rodadas() {
        let outro_modo = Resultado {
            modo: Modo::Oraculo,
            ..resultado("c", Some(true))
        };
        let todos = vec![
            resultado("a", Some(false)),
            resultado("b", None),
            outro_modo,
        ];
        let ficam = aproveitar(todos.clone(), Modo::Agente, "m");
        assert_eq!(ficam.len(), 1);
        assert_eq!(ficam[0].nome, "a");
        assert!(aproveitar(todos, Modo::Agente, "outro").is_empty());
    }

    #[test]
    fn falha_da_bancada_nao_conta_como_erro_do_agente() {
        let r = [
            resultado("a", Some(true)),
            resultado("b", Some(false)),
            resultado("c", None),
        ];
        let t = relatorio(&r, Some(88.0));
        assert!(t.contains("Acertou 1 de 2"), "{t}");
        assert!(t.contains("1 sem medida"), "{t}");
        assert!(t.contains("dentro do intervalo"), "{t}");
    }

    #[test]
    fn intervalo_bate_com_valores_conhecidos() {
        let perto = |(a, b): (f64, f64), (c, d): (f64, f64)| {
            assert!((a - c).abs() < 0.1 && (b - d).abs() < 0.1, "{a} {b}");
        };
        perto(wilson(0, 10), (0.0, 27.8));
        perto(wilson(10, 10), (72.2, 100.0));
        perto(wilson(12, 15), (54.8, 93.0));
        perto(wilson(0, 0), (0.0, 100.0));
    }

    #[test]
    fn a_amostra_tem_quinze_tarefas_diferentes() {
        let nomes: std::collections::BTreeSet<String> = lista(AMOSTRA).into_iter().collect();
        assert_eq!(nomes.len(), 15);
    }
}
