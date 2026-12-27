//! Amostra do Terminal-Bench 2.1 (F80.9): zylos, Claude Code, `oraculo` e `vazio`, mesmo modelo,
//! mesmas tarefas.
//!
//! Sem `ZYLOS_TB_TAREFAS` (a pasta `tasks` de harbor-framework/terminal-bench-2-1) não faz nada.
//! Com ela, sobe o contêiner de cada tarefa de `ZYLOS_TB_LISTA` (ids com vírgula), põe o agente
//! dentro, e só depois copia e roda o teste da tarefa: o agente não vê o teste nem a solução.
//! `oraculo` copia a pasta `solution` para `/solution` e roda `bash /solution/solve.sh`;
//! `vazio` não faz nada. Os dois servem de conferência da bancada: `oraculo` tem de acertar tudo,
//! `vazio` tem de errar tudo. `ZYLOS_TB_BINARIO` é este mesmo programa compilado para
//! `x86_64-unknown-linux-musl`, `ZYLOS_TB_MODELO` é o modelo na GhostCLI, `ZYLOS_TB_VEZES` as
//! repetições (2), `ZYLOS_TB_AGENTES` quem roda (`zylos,claude`) e `ZYLOS_TB_SAIDA` a pasta dos
//! resultados (`target/terminal-bench`). A chave (`GHOSTCLI_API_KEY`) não entra no contêiner.
//! `ZYLOS_TB_DESTINO` troca o endereço da GhostCLI, para experimentar com um modelo de mentira.
//! `ZYLOS_TB_MINUTOS` (opcional) é o teto da rodada: um par que no pior caso passaria dele não
//! começa. `resultados.jsonl` é lido no começo: o que já tem nota não roda de novo.
//!
//! Amostra pequena: serve de indicação, não de posição na tabela oficial. Não publica nada.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use tokio::task::JoinSet;

#[cfg(unix)]
mod dentro;
mod repasse;

use repasse::Repasse;

const PREPARO: Duration = Duration::from_secs(900);
/// Preparo que se conta no pior caso de uma tarefa, com as imagens já baixadas.
const FOLGA: Duration = Duration::from_secs(300);
const AGENTES: [&str; 4] = ["zylos", "claude", "oraculo", "vazio"];
const INSTALAR_CLAUDE: &str = "set -e; command -v curl >/dev/null || \
{ apt-get update && apt-get install -y curl ca-certificates; }; \
curl -fsSL https://claude.ai/install.sh | bash; ~/.local/bin/claude --version";
// A tarefa entra pela entrada padrão: como argumento, texto que começa com traço vira opção.
const RODAR_CLAUDE: &str = "~/.local/bin/claude -p --dangerously-skip-permissions \
--output-format json < /tarefa/instruction.md > /saida/claude.json 2> /saida/claude.erro";

fn variavel(nome: &str, padrao: &str) -> String {
    std::env::var(nome)
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| padrao.to_string())
}

fn lista(texto: &str) -> Vec<&str> {
    texto
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect()
}

async fn docker(args: &[&str], limite: Duration) -> Result<String, String> {
    let mut c = tokio::process::Command::new("docker");
    c.args(args).kill_on_drop(true);
    let s = tokio::time::timeout(limite, c.output())
        .await
        .map_err(|_| format!("docker {} passou de {} s", args[0], limite.as_secs()))?
        .map_err(|e| format!("docker: {e}"))?;
    if s.status.success() {
        return Ok(String::from_utf8_lossy(&s.stdout).trim().to_string());
    }
    let erro = String::from_utf8_lossy(&s.stderr);
    let fim: Vec<&str> = erro.trim().lines().rev().take(3).collect();
    Err(format!(
        "docker {} saiu com {}: {}",
        args[0],
        s.status.code().unwrap_or(-1),
        fim.join(" | ")
    ))
}

struct Ficha {
    imagem: String,
    segundos: u64,
    segundos_teste: u64,
    cpus: String,
    memoria: String,
}

impl Ficha {
    fn ler(pasta: &Path) -> Result<Ficha, String> {
        let texto = std::fs::read_to_string(pasta.join("task.toml")).map_err(|e| e.to_string())?;
        let t: toml::Value = toml::from_str(&texto).map_err(|e| e.to_string())?;
        let numero = |secao: &str, campo: &str| {
            let v = t.get(secao)?.get(campo)?;
            v.as_float().or(v.as_integer().map(|n| n as f64))
        };
        let falta = |campo: &str| format!("task.toml sem {campo}");
        Ok(Ficha {
            imagem: t
                .get("environment")
                .and_then(|a| a.get("docker_image")?.as_str())
                .ok_or_else(|| falta("docker_image"))?
                .to_string(),
            segundos: numero("agent", "timeout_sec").ok_or_else(|| falta("agent.timeout_sec"))?
                as u64,
            segundos_teste: numero("verifier", "timeout_sec").unwrap_or(900.0) as u64,
            cpus: numero("environment", "cpus").unwrap_or(1.0).to_string(),
            memoria: format!("{}m", numero("environment", "memory_mb").unwrap_or(2048.0)),
        })
    }
}

struct Medicao {
    tarefas: PathBuf,
    binario: String,
    modelo: String,
    saida: PathBuf,
    repasse: Repasse,
}

/// O que se sabe de uma execução. `certo` vazio = a medição falhou, não o agente.
#[derive(Default)]
struct Nota {
    certo: Option<bool>,
    segundos: u64,
    estourou: bool,
}

impl Medicao {
    /// O que o agente encontra em `/tarefa` e `/saida`: a instrução e, para o zylos, a ficha do
    /// modelo. Nada do teste nem da solução.
    fn preparar(&self, tarefa: &Path, pasta: &Path) -> std::io::Result<()> {
        let bot = pasta.join("saida/bots/tb");
        std::fs::create_dir_all(&bot)?;
        std::fs::create_dir_all(pasta.join("tarefa"))?;
        std::fs::copy(
            tarefa.join("instruction.md"),
            pasta.join("tarefa/instruction.md"),
        )?;
        std::fs::write(
            bot.join("bot.toml"),
            format!("provedor = \"repasse\"\nmodelo = \"{}\"\n", self.modelo),
        )?;
        std::fs::write(bot.join("ALMA.md"), "Você é um agente de terminal.\n")?;
        std::fs::write(
            pasta.join("saida/provedores.toml"),
            format!(
                "[[provedor]]\nnome = \"repasse\"\nlingua = \"openai_chat\"\nendereco = \"{}/v1\"\n\
                 rede_interna = true\nsuporta_ferramentas = true\nsuporta_streaming = true\n\
                 max_saida = 32000\n",
                self.endereco()
            ),
        )
    }

    fn endereco(&self) -> String {
        format!(
            "http://host.docker.internal:{}/{}",
            self.repasse.porta, self.repasse.segredo
        )
    }

    async fn rodar(
        &self,
        tarefa: &str,
        agente: &str,
        nome: &str,
        pasta: &Path,
    ) -> Result<Nota, String> {
        let origem = self.tarefas.join(tarefa);
        let ficha = Ficha::ler(&origem)?;
        // Uma tentativa anterior pode ter deixado a pasta ou o contêiner: começa do zero.
        let _ = std::fs::remove_dir_all(pasta);
        let _ = docker(&["rm", "-f", nome], PREPARO).await;
        self.preparar(&origem, pasta).map_err(|e| e.to_string())?;
        let recursos = ["--cpus", &ficha.cpus, "--memory", &ficha.memoria];
        let mut subir = vec!["run", "-d", "--name", nome];
        subir.extend(recursos);
        subir.extend(["--add-host", "host.docker.internal:host-gateway"]);
        subir.extend([ficha.imagem.as_str(), "sleep", "infinity"]);
        docker(&subir, PREPARO).await?;
        for parte in ["tarefa", "saida"] {
            let de = pasta.join(parte).display().to_string();
            docker(&["cp", &de, &format!("{nome}:/{parte}")], PREPARO).await?;
        }

        let endereco = self.endereco();
        let segundos = ficha.segundos.to_string();
        let mut ambiente = Vec::new();
        let comando = if agente == "oraculo" {
            // A solução só entra agora, depois do preparo: o agente não a vê antes.
            let de = origem.join("solution").display().to_string();
            docker(&["cp", &de, &format!("{nome}:/solution")], PREPARO).await?;
            "bash /solution/solve.sh > /saida/oraculo.log 2>&1"
        } else if agente == "vazio" {
            "true"
        } else if agente == "zylos" {
            let destino = format!("{nome}:/usr/local/bin/zylos-tb");
            docker(&["cp", &self.binario, &destino], PREPARO).await?;
            ambiente.extend([
                "ZYLOS_TB_DENTRO=1".to_string(),
                "ZYLOS_BOTS_DIR=/saida/bots".into(),
                "ZYLOS_PROVEDORES=/saida/provedores.toml".into(),
                "ZYLOS_DADOS=/tmp/zylos".into(),
                "HERMES_HOME=/tmp/hermes".into(),
                // Um pouco antes do corte, para dar tempo de gravar o resumo.
                format!("ZYLOS_TB_SEGUNDOS={}", ficha.segundos.saturating_sub(10)),
            ]);
            "/usr/local/bin/zylos-tb > /saida/zylos.log 2>&1"
        } else {
            docker(&["exec", nome, "bash", "-c", INSTALAR_CLAUDE], PREPARO).await?;
            ambiente.extend([
                "IS_SANDBOX=1".to_string(),
                format!("ANTHROPIC_BASE_URL={endereco}"),
                "ANTHROPIC_AUTH_TOKEN=repasse".into(),
                format!("ANTHROPIC_MODEL={}", self.modelo),
                format!("ANTHROPIC_DEFAULT_HAIKU_MODEL={}", self.modelo),
            ]);
            RODAR_CLAUDE
        };
        let mut exec = vec!["exec"];
        for v in &ambiente {
            exec.extend(["-e", v]);
        }
        // O `timeout` corre dentro: matar o `docker exec` daqui deixaria o agente trabalhando
        // enquanto o teste roda.
        exec.extend([nome, "timeout", "-k", "5", &segundos, "bash", "-c", comando]);
        let inicio = Instant::now();
        let fim = docker(&exec, Duration::from_secs(ficha.segundos + 60)).await;
        let segundos = inicio.elapsed().as_secs();
        if let Err(e) = &fim {
            eprintln!("  {nome}: {e}");
        }

        let trazer = pasta.join("depois").display().to_string();
        let _ = docker(&["cp", &format!("{nome}:/saida"), &trazer], PREPARO).await;
        Ok(Nota {
            certo: self
                .testar(&origem, nome, pasta, ficha.segundos_teste)
                .await?,
            segundos,
            estourou: segundos >= ficha.segundos,
        })
    }

    async fn testar(
        &self,
        origem: &Path,
        nome: &str,
        pasta: &Path,
        limite: u64,
    ) -> Result<Option<bool>, String> {
        // Um agente pode ter criado estas pastas: só vale o que o teste escrever.
        let limpar = "rm -rf /tests /logs/verifier && mkdir -p /logs/verifier";
        docker(&["exec", nome, "bash", "-c", limpar], PREPARO).await?;
        let testes = origem.join("tests").display().to_string();
        docker(&["cp", &testes, &format!("{nome}:/tests")], PREPARO).await?;
        let rodar = "bash /tests/test.sh > /logs/verifier/saida.txt 2>&1";
        let _ = docker(
            &["exec", nome, "bash", "-c", rodar],
            Duration::from_secs(limite),
        )
        .await;
        let trazer = pasta.join("teste").display().to_string();
        let _ = docker(&["cp", &format!("{nome}:/logs/verifier"), &trazer], PREPARO).await;
        let nota = docker(&["exec", nome, "cat", "/logs/verifier/reward.txt"], PREPARO).await;
        Ok(nota
            .ok()
            .and_then(|n| n.parse::<f64>().ok())
            .map(|n| n >= 1.0))
    }
}

/// As linhas de rodadas anteriores que já têm nota. O resto (erro da medição, linha cortada) roda
/// de novo.
fn com_nota(texto: &str) -> Vec<Value> {
    texto
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|v| v["certo"].is_boolean())
        .collect()
}

fn nota(feitas: &[Value], tarefa: &str, agente: &str, vez: u32, modelo: &str) -> Option<bool> {
    feitas
        .iter()
        .find(|v| {
            v["tarefa"] == tarefa
                && v["agente"] == agente
                && v["vez"] == vez
                && v["modelo"] == modelo
        })
        .and_then(|v| v["certo"].as_bool())
}

/// Se uma tarefa ainda cabe na rodada, contando o pior caso dela.
fn cabe(passou: Duration, ficha: &Ficha, teto: Option<Duration>) -> bool {
    let pior = Duration::from_secs(ficha.segundos + ficha.segundos_teste) + FOLGA;
    teto.is_none_or(|teto| passou + pior <= teto)
}

async fn medir(m: &Medicao, tarefa: &str, agente: &str, vez: u32) -> Value {
    let nome = format!("zylos-tb-{tarefa}-{agente}-{vez}");
    let pasta = m.saida.join(&nome);
    let r = m.rodar(tarefa, agente, &nome, &pasta).await;
    let _ = docker(&["rm", "-f", &nome], PREPARO).await;
    let (nota, erro) = match r {
        Ok(nota) => (nota, None),
        Err(e) => (Nota::default(), Some(e)),
    };
    json!({
        "tarefa": tarefa,
        "agente": agente,
        "vez": vez,
        "modelo": m.modelo,
        "certo": nota.certo,
        "segundos": nota.segundos,
        "estourou": nota.estourou,
        "erro": erro,
    })
}

#[tokio::main]
async fn main() {
    #[cfg(unix)]
    if std::env::var("ZYLOS_TB_DENTRO").as_deref() == Ok("1") {
        dentro::rodar().await;
        return;
    }
    let inicio = Instant::now();
    let pasta_tarefas = variavel("ZYLOS_TB_TAREFAS", "");
    if pasta_tarefas.is_empty() {
        println!("sem ZYLOS_TB_TAREFAS: nada a medir");
        return;
    }
    let obrigatoria = |nome: &str| match variavel(nome, "") {
        v if v.is_empty() => panic!("falta {nome}"),
        v => v,
    };
    let quais = obrigatoria("ZYLOS_TB_LISTA");
    let quem = variavel("ZYLOS_TB_AGENTES", "zylos,claude");
    let (tarefas, agentes) = (lista(&quais), lista(&quem));
    if let Some(a) = agentes.iter().find(|a| !AGENTES.contains(a)) {
        panic!("agente desconhecido: {a} (vale {})", AGENTES.join(", "));
    }
    // `oraculo` e `vazio` conferem a bancada sem gastar modelo.
    let se = |precisa: bool, nome: &str| match precisa {
        true => obrigatoria(nome),
        false => String::new(),
    };
    let com_zylos = agentes.contains(&"zylos");
    let com_modelo = com_zylos || agentes.contains(&"claude");
    let vezes: u32 = variavel("ZYLOS_TB_VEZES", "2").parse().expect("vezes");
    let teto = match variavel("ZYLOS_TB_MINUTOS", "").as_str() {
        "" => None,
        m => Some(Duration::from_secs(
            60 * m.parse::<u64>().expect("ZYLOS_TB_MINUTOS é um número"),
        )),
    };
    let m = Arc::new(Medicao {
        tarefas: pasta_tarefas.into(),
        binario: se(com_zylos, "ZYLOS_TB_BINARIO"),
        modelo: se(com_modelo, "ZYLOS_TB_MODELO"),
        saida: variavel("ZYLOS_TB_SAIDA", "target/terminal-bench").into(),
        repasse: repasse::abrir(
            se(com_modelo, "GHOSTCLI_API_KEY"),
            variavel("ZYLOS_TB_DESTINO", "https://ghostcli.cloud"),
        )
        .await,
    });
    std::fs::create_dir_all(&m.saida).expect("pasta da saída");
    let resultados = m.saida.join("resultados.jsonl");
    let mut feitas = com_nota(&std::fs::read_to_string(&resultados).unwrap_or_default());
    let mut arquivo = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&resultados)
        .expect("abrir os resultados");
    let mut adiadas = 0;
    for vez in 1..=vezes {
        for tarefa in &tarefas {
            let mut faltam = agentes.clone();
            faltam.retain(|a| nota(&feitas, tarefa, a, vez, &m.modelo).is_none());
            if faltam.is_empty() {
                continue;
            }
            let ficha = Ficha::ler(&m.tarefas.join(tarefa));
            if ficha.is_ok_and(|f| !cabe(inicio.elapsed(), &f, teto)) {
                adiadas += 1;
                continue;
            }
            // Ao mesmo tempo: os dois pegam o serviço do modelo nas mesmas condições.
            let falhas = m.repasse.falhas();
            let mut par = JoinSet::new();
            for agente in faltam {
                let (m, tarefa, agente) = (m.clone(), tarefa.to_string(), agente.to_string());
                par.spawn(async move { medir(&m, &tarefa, &agente, vez).await });
            }
            let mut linhas = par.join_all().await;
            let falhas = m.repasse.falhas() - falhas;
            for linha in &mut linhas {
                // O contador é um só: vale para o par.
                linha["falhas_do_modelo"] = json!(falhas);
                println!("{linha}");
                writeln!(arquivo, "{linha}").expect("gravar o resultado");
            }
            feitas.extend(linhas.into_iter().filter(|v| v["certo"].is_boolean()));
        }
    }
    for agente in &agentes {
        let notas: Vec<bool> = tarefas
            .iter()
            .flat_map(|t| (1..=vezes).map(move |vez| (t, vez)))
            .filter_map(|(t, vez)| nota(&feitas, t, agente, vez, &m.modelo))
            .collect();
        let certos = notas.iter().filter(|n| **n).count();
        println!("{agente}: {certos} de {} certos", notas.len());
    }
    if adiadas > 0 {
        println!("{adiadas} ficaram para outra rodada, por falta de tempo");
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn retomada_so_pula_o_que_ja_tem_nota_do_mesmo_modelo() {
        let linha = |agente: &str, certo: Value| json!({"tarefa": "t", "agente": agente, "vez": 1, "modelo": "m", "certo": certo});
        let texto = format!(
            "{}\n{}\n{{\"tarefa\": \"t\", \"age\n",
            linha("zylos", json!(false)),
            linha("claude", Value::Null)
        );
        let feitas = com_nota(&texto);
        assert_eq!(nota(&feitas, "t", "zylos", 1, "m"), Some(false));
        assert_eq!(nota(&feitas, "t", "claude", 1, "m"), None);
        assert_eq!(nota(&feitas, "t", "zylos", 2, "m"), None);
        assert_eq!(nota(&feitas, "t", "zylos", 1, "outro"), None);
    }

    #[test]
    fn tarefa_que_passaria_da_hora_nao_comeca() {
        let ficha = Ficha {
            imagem: String::new(),
            segundos: 900,
            segundos_teste: 600,
            cpus: String::new(),
            memoria: String::new(),
        };
        let minutos = |n: u64| Duration::from_secs(60 * n);
        assert!(cabe(minutos(500), &ficha, None));
        assert!(cabe(minutos(30), &ficha, Some(minutos(60))));
        assert!(!cabe(minutos(31), &ficha, Some(minutos(60))));
    }
}
