//! Ponte com o android_world (116 tarefas, Apache-2.0): roda as tarefas do
//! servidor HTTP deles com o agente do zylos e grava uma linha JSONL por tarefa.
//!
//! As formas das respostas foram conferidas com o servidor real: a leitura
//! fica isolada nas três funções puras `nomes_de`, `objetivo_de` e `nota_de`,
//! tolerantes a mais de uma forma, e forma desconhecida é erro claro.
//!
//! Uso: `cargo run --example android_world -- --url http://127.0.0.1:5000
//! --saida resultados.jsonl [--limite N] [--indices N] [--prazo-segundos N]`
//! `--limite` corta a lista de nomes; `--indices N` usa os índices
//! `0..N` de cada tarefa (padrão: só o 0). O servidor só pode ser loopback.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::process::Command;

const PRAZO_PADRAO: Duration = Duration::from_secs(600);

/// Preparar uma tarefa mexe no emulador (instala, limpa, semeia dados) e pode levar minutos.
const PRAZO_HTTP: Duration = Duration::from_secs(300);

// ---------------------------------------------------------------------------
// Leitura tolerante das respostas.
// ---------------------------------------------------------------------------

/// Nomes das tarefas: lista de textos, lista de objetos com `task_type`,
/// ou objeto com um campo de lista (ex.: `{"tasks": [...]}`).
pub fn nomes_de(v: &Value) -> Result<Vec<String>, String> {
    if let Some(lista) = v.as_array() {
        return lista.iter().map(nome_de_item).collect();
    }
    if let Some(lista) = v
        .as_object()
        .and_then(|o| o.values().find_map(Value::as_array))
    {
        return lista.iter().map(nome_de_item).collect();
    }
    Err(format!("forma de lista de tarefas não reconhecida: {v}"))
}

fn nome_de_item(v: &Value) -> Result<String, String> {
    if let Some(s) = v.as_str() {
        return Ok(s.to_string());
    }
    if let Some(s) = v.get("task_type").and_then(Value::as_str) {
        return Ok(s.to_string());
    }
    Err(format!("item de tarefa sem nome: {v}"))
}

/// Objetivo da tarefa: texto solto ou objeto com `goal`.
pub fn objetivo_de(v: &Value) -> Result<String, String> {
    if let Some(s) = v.as_str() {
        return Ok(s.to_string());
    }
    if let Some(s) = v.get("goal").and_then(Value::as_str) {
        return Ok(s.to_string());
    }
    Err(format!("objetivo não reconhecido: {v}"))
}

/// Nota da tarefa: número solto ou objeto com `score`.
pub fn nota_de(v: &Value) -> Result<f64, String> {
    if let Some(n) = v.as_f64() {
        return Ok(n);
    }
    if let Some(n) = v.get("score").and_then(Value::as_f64) {
        return Ok(n);
    }
    Err(format!("nota não reconhecida: {v}"))
}

// ---------------------------------------------------------------------------
// Agente.
// ---------------------------------------------------------------------------

/// O que o agente devolveu: o custo em USD (`None` sem preço conhecido) e, quando o
/// objetivo era uma pergunta, a resposta a entregar ao servidor.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Cumprido {
    pub custo_usd: Option<f64>,
    pub resposta: Option<String>,
}

#[async_trait]
pub trait Agente: Send + Sync {
    /// Cumpre o objetivo no aparelho e devolve o que foi medido. Quem chama põe o prazo e
    /// descarta a chamada quando ele estoura.
    async fn cumprir(&self, objetivo: &str) -> Result<Cumprido, String>;
}

/// Agente real: `<zylos> -p <prompt> --saida json` (veja `sem_tela.rs`).
/// O processo morre quando a chamada é descartada (`kill_on_drop`).
pub struct AgenteZylos {
    pub binario: String,
    pub bot: Option<String>,
    pub aparelho: String,
}

#[async_trait]
impl Agente for AgenteZylos {
    async fn cumprir(&self, objetivo: &str) -> Result<Cumprido, String> {
        let prompt = format!(
            "Aparelho: {}\n\nObjetivo: {}\n\nSe o objetivo for uma pergunta, a resposta final tem de conter só o valor pedido, no formato que o objetivo pede, sem explicação nem formatação, porque um programa confere o texto; se for uma ação, basta dizer que terminou. O objetivo vem em inglês: a resposta não deve ser traduzida.",
            self.aparelho, objetivo
        );
        let mut comando = Command::new(&self.binario);
        if let Some(bot) = &self.bot {
            comando.arg("--bot").arg(bot);
        }
        let saida = comando
            .arg("-p")
            .arg(&prompt)
            .arg("--saida")
            .arg("json")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .output()
            .await
            .map_err(|e| format!("não consegui rodar `{}`: {e}", self.binario))?;
        let texto = String::from_utf8_lossy(&saida.stdout);
        cumprido_do_agente(&texto).map_err(|e| {
            let erro = String::from_utf8_lossy(&saida.stderr);
            format!("{e} (saiu com {}) {}", saida.status, erro.trim())
        })
    }
}

/// O que o agente devolveu no JSON de `zylos -p --saida json`: o custo e, quando houver,
/// a resposta. Parar num limite (3) ou à espera de uma pessoa (2) é resultado do agente,
/// e a nota do aparelho decide. O resto é quebra.
fn cumprido_do_agente(texto: &str) -> Result<Cumprido, String> {
    let v: Value =
        serde_json::from_str(texto.trim()).map_err(|e| format!("saída do agente: {e}"))?;
    match v["codigo_saida"].as_i64() {
        Some(0 | 2 | 3) => Ok(Cumprido {
            custo_usd: v["gasto"]["custo_usd"].as_f64(),
            resposta: v["resposta"]
                .as_str()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string),
        }),
        _ => Err(format!("agente falhou: {}", v["erro"])),
    }
}

// ---------------------------------------------------------------------------
// Servidor do android_world.
// ---------------------------------------------------------------------------

fn codificado(tarefa: &str) -> String {
    url::form_urlencoded::byte_serialize(tarefa.as_bytes()).collect()
}

fn alvo(tarefa: &str, indice: u64) -> String {
    format!("task_type={}&task_idx={indice}", codificado(tarefa))
}

pub struct Servidor {
    base: String,
    http: reqwest::Client,
}

impl Servidor {
    pub fn novo(base: &str) -> Result<Self, String> {
        let url = url::Url::parse(base).map_err(|e| format!("URL inválida `{base}`: {e}"))?;
        // Só loopback: o servidor fala com o emulador local; nada de rede.
        match url.host() {
            Some(url::Host::Ipv4(ip)) if ip.is_loopback() => {}
            Some(url::Host::Ipv6(ip)) if ip.is_loopback() => {}
            Some(url::Host::Domain("localhost")) => {}
            _ => return Err(format!("URL `{base}` não é loopback")),
        }
        let http = reqwest::Client::builder()
            .timeout(PRAZO_HTTP)
            .build()
            .map_err(|e| format!("não consegui criar o cliente HTTP: {e}"))?;
        Ok(Self {
            base: base.trim_end_matches('/').to_string(),
            http,
        })
    }

    async fn pedir(
        &self,
        metodo: Method,
        caminho: &str,
        corpo: Option<&str>,
    ) -> Result<Value, String> {
        let erro = |e: reqwest::Error| format!("{metodo} {caminho}: {e}");
        let mut requisicao = self
            .http
            .request(metodo.clone(), format!("{}{caminho}", self.base));
        if let Some(corpo) = corpo {
            requisicao = requisicao
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .body(corpo.to_string());
        }
        let resp = requisicao.send().await.map_err(erro)?;
        let status = resp.status();
        let texto = resp.text().await.map_err(erro)?;
        if !status.is_success() {
            return Err(format!("{metodo} {caminho}: HTTP {status}: {texto}"));
        }
        serde_json::from_str(&texto).map_err(|e| format!("{metodo} {caminho}: JSON: {e}"))
    }

    async fn get(&self, caminho: &str) -> Result<Value, String> {
        self.pedir(Method::GET, caminho, None).await
    }

    async fn post(&self, caminho: &str) -> Result<Value, String> {
        self.pedir(Method::POST, caminho, None).await
    }

    /// Entrega a resposta de uma pergunta ao servidor, antes da nota.
    pub async fn responder(&self, texto: &str) -> Result<(), String> {
        let corpo = serde_json::json!({"action_type": "answer", "text": texto}).to_string();
        self.pedir(Method::POST, "/execute_action", Some(&corpo))
            .await?;
        Ok(())
    }

    pub async fn saudavel(&self) -> Result<(), String> {
        self.get("/health").await?;
        Ok(())
    }

    pub async fn nomes(&self) -> Result<Vec<String>, String> {
        let v = self.get("/suite/task_list?max_index=-1").await?;
        nomes_de(&v)
    }

    pub async fn quantidade(&self, tarefa: &str) -> Result<u64, String> {
        let v = self
            .get(&format!(
                "/suite/task_length?task_type={}",
                codificado(tarefa)
            ))
            .await?;
        v.as_u64()
            .or_else(|| v.get("length").and_then(Value::as_u64))
            .ok_or_else(|| format!("quantidade não reconhecida para `{tarefa}`: {v}"))
    }

    pub async fn resetar(&self) -> Result<(), String> {
        self.post("/reset?go_home=true").await?;
        Ok(())
    }

    pub async fn inicializar(&self, tarefa: &str, indice: u64) -> Result<(), String> {
        self.post(&format!("/task/initialize?{}", alvo(tarefa, indice)))
            .await?;
        Ok(())
    }

    pub async fn objetivo(&self, tarefa: &str, indice: u64) -> Result<String, String> {
        let v = self
            .get(&format!("/task/goal?{}", alvo(tarefa, indice)))
            .await?;
        objetivo_de(&v)
    }

    pub async fn nota(&self, tarefa: &str, indice: u64) -> Result<f64, String> {
        let v = self
            .get(&format!("/task/score?{}", alvo(tarefa, indice)))
            .await?;
        nota_de(&v)
    }

    pub async fn desmontar(&self, tarefa: &str, indice: u64) -> Result<(), String> {
        self.post(&format!("/task/tear_down?{}", alvo(tarefa, indice)))
            .await?;
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Registro JSONL e resumo.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Estado {
    Ok,
    Falhou,
    Invalida,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Linha {
    pub tarefa: String,
    pub indice: u64,
    pub nota: Option<f64>,
    pub segundos: f64,
    pub custo_usd: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub erro: Option<String>,
    pub estado: Estado,
}

/// O que já foi gravado, com a última linha de cada tarefa: a repetição de uma inválida
/// substitui a anterior.
pub fn ler_linhas(caminho: &Path) -> Result<BTreeMap<(String, u64), Linha>, String> {
    let texto = match std::fs::read_to_string(caminho) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("não li `{}`: {e}", caminho.display())),
    };
    let mut linhas = BTreeMap::new();
    for (n, linha) in texto.lines().enumerate() {
        if linha.trim().is_empty() {
            continue;
        }
        let l: Linha = serde_json::from_str(linha)
            .map_err(|e| format!("linha {} de `{}`: {e}", n + 1, caminho.display()))?;
        linhas.insert((l.tarefa.clone(), l.indice), l);
    }
    Ok(linhas)
}

/// Resumo em Markdown: total, acerto sobre as válidas, inválidas à parte,
/// custo e a lista das que falharam.
pub fn resumo<'a>(linhas: impl IntoIterator<Item = &'a Linha>) -> String {
    let linhas: Vec<&Linha> = linhas.into_iter().collect();
    let total = linhas.len();
    let validas = linhas
        .iter()
        .filter(|l| l.estado != Estado::Invalida)
        .count();
    let acertos = linhas.iter().filter(|l| l.estado == Estado::Ok).count();
    let invalidas = total - validas;
    let custo: f64 = linhas.iter().filter_map(|l| l.custo_usd).sum();
    let taxa = if validas == 0 {
        "sem tarefas válidas".to_string()
    } else {
        format!("{:.1}%", 100.0 * acertos as f64 / validas as f64)
    };
    let mut s = format!(
 "# android_world\n\n- total: {total}\n- válidas: {validas}\n- acertos: {acertos} ({taxa})\n- inválidas: {invalidas}\n- custo: ${custo:.4}\n"
  );
    let falharam: Vec<&&Linha> = linhas
        .iter()
        .filter(|l| l.estado == Estado::Falhou)
        .collect();
    if falharam.is_empty() {
        s.push_str("\nNenhuma tarefa falhou.\n");
    } else {
        s.push_str("\n## Falharam\n\n");
        for l in falharam {
            s.push_str(&format!(
                "- `{}` índice {} (nota {})\n",
                l.tarefa,
                l.indice,
                l.nota.unwrap_or(f64::NAN)
            ));
        }
    }
    s
}

// ---------------------------------------------------------------------------
// Fluxo de uma tarefa.
// ---------------------------------------------------------------------------

/// Roda uma tarefa e grava a linha na hora. O desmonte acontece SEMPRE que a montagem foi
/// tentada, inclusive em erro ou prazo.
pub async fn rodar_tarefa(
    servidor: &Servidor,
    agente: &dyn Agente,
    (tarefa, indice): (&str, u64),
    prazo: Duration,
    saida: &mut std::fs::File,
) -> Result<Linha, String> {
    let inicio = Instant::now();
    let mut linha = Linha {
        tarefa: tarefa.to_string(),
        indice,
        nota: None,
        segundos: 0.0,
        custo_usd: None,
        erro: None,
        estado: Estado::Invalida,
    };
    match servidor.resetar().await {
        Ok(()) => {
            linha.erro = medir(servidor, agente, prazo, &mut linha).await.err();
            if let Err(e) = servidor.desmontar(tarefa, indice).await {
                // A nota já saiu e continua valendo; a próxima tarefa começa com um reset.
                linha.erro.get_or_insert(format!("desmonte: {e}"));
            }
        }
        Err(e) => linha.erro = Some(e),
    }
    gravar(saida, linha, inicio)
}

/// Monta, roda o agente e dá a nota. `Err` com nota na linha é aviso; sem nota, a tarefa
/// fica inválida.
async fn medir(
    servidor: &Servidor,
    agente: &dyn Agente,
    prazo: Duration,
    linha: &mut Linha,
) -> Result<(), String> {
    servidor.inicializar(&linha.tarefa, linha.indice).await?;
    let objetivo = servidor.objetivo(&linha.tarefa, linha.indice).await?;
    // Agente que quebrou (rede, chave) não diz nada sobre a capacidade: fica inválida. Prazo
    // estourado é resultado do agente: a nota sai do jeito que o aparelho ficou.
    let aviso = match tokio::time::timeout(prazo, agente.cumprir(&objetivo)).await {
        Ok(cumprido) => {
            let cumprido = cumprido?;
            linha.custo_usd = cumprido.custo_usd;
            if let Some(texto) = cumprido.resposta {
                servidor.responder(&texto).await?;
            }
            None
        }
        Err(_) => Some(format!(
            "agente passou do prazo de {} s; custo não medido",
            prazo.as_secs()
        )),
    };
    let nota = servidor.nota(&linha.tarefa, linha.indice).await?;
    linha.nota = Some(nota);
    linha.estado = if nota >= 1.0 {
        Estado::Ok
    } else {
        Estado::Falhou
    };
    aviso.map_or(Ok(()), Err)
}

fn gravar(saida: &mut std::fs::File, mut linha: Linha, inicio: Instant) -> Result<Linha, String> {
    linha.segundos = inicio.elapsed().as_secs_f64();
    let texto =
        serde_json::to_string(&linha).map_err(|e| format!("não serializei a linha: {e}"))?;
    writeln!(saida, "{texto}").map_err(|e| format!("não gravei a linha: {e}"))?;
    saida
        .flush()
        .map_err(|e| format!("não gravei a linha: {e}"))?;
    Ok(linha)
}

// ---------------------------------------------------------------------------
// Entrada.
// ---------------------------------------------------------------------------

struct Opcoes {
    url: String,
    saida: PathBuf,
    limite: Option<usize>,
    indices: u64,
    prazo: Duration,
    binario: String,
    bot: Option<String>,
    aparelho: String,
}

fn opcoes(args: &[String]) -> Result<Opcoes, String> {
    let mut url = "http://127.0.0.1:5000".to_string();
    let mut saida = PathBuf::from("resultados.jsonl");
    let mut limite = None;
    let mut indices = 1;
    let mut prazo = PRAZO_PADRAO;
    let mut binario = "zylos".to_string();
    let mut bot = None;
    let mut aparelho = "celular".to_string();
    let mut args = args.iter();
    while let Some(nome) = args.next() {
        let valor = args
            .next()
            .ok_or_else(|| format!("`{nome}` sem valor ou desconhecido"))?;
        let numero = || {
            valor
                .parse::<u64>()
                .map_err(|e| format!("`{nome} {valor}` não é número: {e}"))
        };
        match nome.as_str() {
            "--url" => url = valor.clone(),
            "--saida" => saida = PathBuf::from(valor),
            "--limite" => limite = Some(numero()? as usize),
            "--indices" => indices = numero()?,
            "--prazo-segundos" => prazo = Duration::from_secs(numero()?),
            "--binario" => binario = valor.clone(),
            "--bot" => bot = Some(valor.clone()),
            "--aparelho" => aparelho = valor.clone(),
            _ => return Err(format!("argumento desconhecido: `{nome}`")),
        }
    }
    if indices == 0 {
        return Err("`--indices` precisa ser pelo menos 1".to_string());
    }
    Ok(Opcoes {
        url,
        saida,
        limite,
        indices,
        prazo,
        binario,
        bot,
        aparelho,
    })
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let o = match opcoes(&args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("erro: {e}");
            std::process::exit(2);
        }
    };
    if let Err(e) = rodar(&o).await {
        eprintln!("erro: {e}");
        std::process::exit(1);
    }
}

/// Põe as tarefas do mesmo app (vizinhas na lista deles) longe umas das outras: uma rodada
/// interrompida ainda passa por quase todos os apps, e o placar parcial não pende para um só.
fn espalhar(nomes: Vec<String>) -> Vec<String> {
    const PASSO: usize = 7;
    (0..PASSO)
        .flat_map(|k| nomes.iter().skip(k).step_by(PASSO))
        .cloned()
        .collect()
}

async fn rodar(o: &Opcoes) -> Result<(), String> {
    let servidor = Servidor::novo(&o.url)?;
    servidor.saudavel().await?;
    let mut nomes = espalhar(servidor.nomes().await?);
    if let Some(limite) = o.limite {
        nomes.truncate(limite);
    }
    let mut linhas = ler_linhas(&o.saida)?;
    let mut saida = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&o.saida)
        .map_err(|e| format!("não abri `{}`: {e}", o.saida.display()))?;
    let agente = AgenteZylos {
        binario: o.binario.clone(),
        bot: o.bot.clone(),
        aparelho: o.aparelho.clone(),
    };
    for nome in &nomes {
        // Quantidade real do servidor; `--indices` só corta o que já existe.
        let total = servidor.quantidade(nome).await?;
        let ate = o.indices.min(total);
        for indice in 0..ate {
            let chave = (nome.clone(), indice);
            if linhas
                .get(&chave)
                .is_some_and(|l| l.estado != Estado::Invalida)
            {
                continue;
            }
            let l = rodar_tarefa(&servidor, &agente, (nome, indice), o.prazo, &mut saida)
                .await
                .map_err(|e| format!("tarefa `{nome}` índice {indice}: {e}"))?;
            linhas.insert(chave, l);
        }
    }
    println!("{}", resumo(linhas.values()));
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use axum::Router;
    use serde_json::json;
    use std::sync::{Arc, Mutex};

    type Chamadas = Arc<Mutex<Vec<(String, Option<String>)>>>;

    /// Servidor falso: anota cada caminho (e o corpo, quando houver) e responde como o
    /// verdadeiro; `quebra` é o caminho que devolve erro 500.
    fn falso(nota: f64, quebra: &'static str) -> (Router, Chamadas) {
        let chamadas: Chamadas = Arc::default();
        let c = chamadas.clone();
        let app = Router::new().fallback(move |uri: axum::http::Uri, corpo: String| {
            let c = c.clone();
            async move {
                let caminho = uri.path().to_string();
                c.lock()
                    .unwrap()
                    .push((caminho.clone(), (!corpo.is_empty()).then(|| corpo.clone())));
                if caminho == quebra {
                    return Err(axum::http::StatusCode::INTERNAL_SERVER_ERROR);
                }
                Ok(axum::Json(match caminho.as_str() {
                    "/task/goal" => json!({"goal": "abra o relógio"}),
                    "/task/score" => json!(nota),
                    _ => json!({}),
                }))
            }
        });
        (app, chamadas)
    }

    const TUDO: [&str; 5] = [
        "/reset",
        "/task/initialize",
        "/task/goal",
        "/task/score",
        "/task/tear_down",
    ];

    const TUDO_COM_RESPOSTA: [&str; 6] = [
        "/reset",
        "/task/initialize",
        "/task/goal",
        "/execute_action",
        "/task/score",
        "/task/tear_down",
    ];

    fn caminhos(chamadas: &Chamadas) -> Vec<String> {
        chamadas
            .lock()
            .unwrap()
            .iter()
            .map(|(c, _)| c.clone())
            .collect()
    }

    async fn subir(app: Router) -> String {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let addr = listener.local_addr().expect("addr");
        tokio::spawn(async move {
            axum::serve(listener, app).await.expect("serve");
        });
        format!("http://{addr}")
    }

    /// Agente falso: demora `.0` e devolve `.1`.
    struct AgenteFalso(Duration, Result<Cumprido, String>);

    #[async_trait]
    impl Agente for AgenteFalso {
        async fn cumprir(&self, _objetivo: &str) -> Result<Cumprido, String> {
            tokio::time::sleep(self.0).await;
            self.1.clone()
        }
    }

    async fn rodar_uma(app: Router, agente: AgenteFalso) -> Linha {
        let servidor = Servidor::novo(&subir(app).await).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let caminho = dir.path().join("r.jsonl");
        let mut saida = std::fs::File::create(&caminho).unwrap();
        let prazo = Duration::from_millis(200);
        let l = rodar_tarefa(&servidor, &agente, ("a", 0), prazo, &mut saida)
            .await
            .unwrap();
        let gravada = &ler_linhas(&caminho).unwrap()[&("a".to_string(), 0)];
        assert_eq!((gravada.estado, gravada.nota), (l.estado, l.nota));
        l
    }

    #[test]
    fn nomes_aceita_as_tres_formas() {
        assert_eq!(nomes_de(&json!(["a", "b"])).unwrap(), vec!["a", "b"]);
        assert_eq!(
            nomes_de(&json!([{"task_type": "a"}, {"task_type": "b"}])).unwrap(),
            vec!["a", "b"]
        );
        assert_eq!(
            nomes_de(&json!({"tasks": ["a", "b"]})).unwrap(),
            vec!["a", "b"]
        );
        assert!(nomes_de(&json!({"x": 1})).is_err());
    }

    #[test]
    fn objetivo_e_nota_aceitam_texto_e_objeto() {
        assert_eq!(objetivo_de(&json!("faça X")).unwrap(), "faça X");
        assert_eq!(objetivo_de(&json!({"goal": "faça X"})).unwrap(), "faça X");
        assert!(objetivo_de(&json!({"outro": 1})).is_err());
        assert_eq!(nota_de(&json!(1.0)).unwrap(), 1.0);
        assert_eq!(nota_de(&json!({"score": 0.5})).unwrap(), 0.5);
        assert!(nota_de(&json!({"x": 1})).is_err());
    }

    #[tokio::test]
    async fn ordem_das_chamadas_e_desmonte_no_fim() {
        let (app, chamadas) = falso(1.0, "");
        let l = rodar_uma(
            app,
            AgenteFalso(
                Duration::ZERO,
                Ok(Cumprido {
                    custo_usd: Some(0.25),
                    resposta: Some("42".into()),
                }),
            ),
        )
        .await;
        assert_eq!(
            (l.estado, l.custo_usd, l.erro),
            (Estado::Ok, Some(0.25), None)
        );
        assert_eq!(caminhos(&chamadas), TUDO_COM_RESPOSTA);
        let corpo = &chamadas.lock().unwrap()[3].1;
        assert_eq!(
            corpo.as_deref(),
            Some(r#"{"action_type":"answer","text":"42"}"#)
        );
    }

    #[tokio::test]
    async fn sem_resposta_nao_chama_execute_action() {
        let (app, chamadas) = falso(1.0, "");
        let l = rodar_uma(app, AgenteFalso(Duration::ZERO, Ok(Cumprido::default()))).await;
        assert_eq!((l.estado, l.custo_usd), (Estado::Ok, None));
        assert_eq!(caminhos(&chamadas), TUDO);
    }

    #[tokio::test]
    async fn falha_na_resposta_deixa_invalida_e_ainda_desmonta() {
        let (app, chamadas) = falso(1.0, "/execute_action");
        let l = rodar_uma(
            app,
            AgenteFalso(
                Duration::ZERO,
                Ok(Cumprido {
                    custo_usd: Some(0.25),
                    resposta: Some("42".into()),
                }),
            ),
        )
        .await;
        assert_eq!(
            (l.estado, l.nota, l.custo_usd),
            (Estado::Invalida, None, Some(0.25))
        );
        assert!(l.erro.unwrap().contains("/execute_action"));
        assert!(!caminhos(&chamadas).contains(&"/task/score".to_string()));
        assert_eq!(caminhos(&chamadas).last().unwrap(), "/task/tear_down");
    }

    #[tokio::test]
    async fn agente_que_quebra_fica_invalida_e_desmonta() {
        let (app, chamadas) = falso(1.0, "");
        let l = rodar_uma(app, AgenteFalso(Duration::ZERO, Err("caiu".into()))).await;
        assert_eq!((l.estado, l.nota), (Estado::Invalida, None));
        assert_eq!(l.erro.as_deref(), Some("caiu"));
        assert_eq!(caminhos(&chamadas).last().unwrap(), "/task/tear_down");
    }

    /// O prazo estourado conta como falha: senão a taxa de acerto esconderia as lentas.
    #[tokio::test]
    async fn prazo_estourado_ainda_da_nota_e_desmonta() {
        let (app, chamadas) = falso(0.0, "");
        let l = rodar_uma(
            app,
            AgenteFalso(Duration::from_secs(30), Ok(Cumprido::default())),
        )
        .await;
        assert_eq!((l.estado, l.nota), (Estado::Falhou, Some(0.0)));
        assert!(l.erro.unwrap().contains("prazo"));
        assert_eq!(caminhos(&chamadas), TUDO);
    }

    #[tokio::test]
    async fn montagem_que_falha_tambem_desmonta() {
        let (app, chamadas) = falso(1.0, "/task/initialize");
        let l = rodar_uma(app, AgenteFalso(Duration::ZERO, Ok(Cumprido::default()))).await;
        assert_eq!(l.estado, Estado::Invalida);
        assert_eq!(
            caminhos(&chamadas),
            ["/reset", "/task/initialize", "/task/tear_down"]
        );
    }

    #[test]
    fn limite_e_espera_deixam_a_nota_decidir_e_quebra_e_erro() {
        let com = |c: i64| json!({"codigo_saida": c, "gasto": {"custo_usd": 0.5}, "erro": "502", "resposta": "  42  "});
        for c in [0, 2, 3] {
            assert_eq!(
                cumprido_do_agente(&com(c).to_string()),
                Ok(Cumprido {
                    custo_usd: Some(0.5),
                    resposta: Some("42".into()),
                })
            );
        }
        assert!(cumprido_do_agente(&com(1).to_string())
            .unwrap_err()
            .contains("502"));
        assert!(cumprido_do_agente("").is_err());
    }

    #[test]
    fn resposta_vazia_ou_so_espacos_vira_none() {
        let com = |r: &str| {
            json!({"codigo_saida": 0, "gasto": {"custo_usd": 0.5}, "resposta": r}).to_string()
        };
        assert_eq!(cumprido_do_agente(&com("")).unwrap().resposta, None);
        assert_eq!(cumprido_do_agente(&com("   ")).unwrap().resposta, None);
        assert_eq!(
            cumprido_do_agente(&com(" 42 ")).unwrap().resposta,
            Some("42".into())
        );
    }

    #[test]
    fn a_ultima_linha_de_cada_tarefa_vale() {
        let dir = tempfile::tempdir().unwrap();
        let caminho = dir.path().join("r.jsonl");
        assert!(ler_linhas(&caminho).unwrap().is_empty());
        std::fs::write(
            &caminho,
            r#"{"tarefa":"a","indice":0,"nota":null,"segundos":1.0,"custo_usd":0.0,"erro":"x","estado":"invalida"}
{"tarefa":"a","indice":0,"nota":0.0,"segundos":1.0,"custo_usd":0.1,"estado":"falhou"}
"#,
        )
        .unwrap();
        let linhas = ler_linhas(&caminho).unwrap();
        assert_eq!(linhas.len(), 1);
        assert_eq!(linhas[&("a".to_string(), 0)].estado, Estado::Falhou);
    }

    #[test]
    fn resumo_separa_invalida_de_falha() {
        let linhas = vec![
            Linha {
                tarefa: "a".into(),
                indice: 0,
                nota: Some(1.0),
                segundos: 1.0,
                custo_usd: Some(0.1),
                erro: None,
                estado: Estado::Ok,
            },
            Linha {
                tarefa: "b".into(),
                indice: 0,
                nota: Some(0.0),
                segundos: 1.0,
                custo_usd: Some(0.2),
                erro: None,
                estado: Estado::Falhou,
            },
            Linha {
                tarefa: "c".into(),
                indice: 0,
                nota: None,
                segundos: 1.0,
                custo_usd: Some(0.0),
                erro: Some("x".into()),
                estado: Estado::Invalida,
            },
        ];
        let texto = resumo(&linhas);
        assert!(texto.contains("- total: 3"));
        assert!(texto.contains("- válidas: 2"));
        assert!(texto.contains("- acertos: 1 (50.0%)"));
        assert!(texto.contains("- inválidas: 1"));
        assert!(texto.contains("- custo: $0.3000"));
        assert!(texto.contains("`b` índice 0"));
        assert!(!texto.contains("`c` índice 0"));
    }

    #[test]
    fn espalhar_mantem_todas_as_tarefas() {
        let nomes: Vec<String> = (0..116).map(|n| format!("{n:03}")).collect();
        let mut fora_de_ordem = espalhar(nomes.clone());
        assert_eq!(fora_de_ordem[..3], ["000", "007", "014"]);
        fora_de_ordem.sort();
        assert_eq!(fora_de_ordem, nomes);
    }

    #[test]
    fn url_nao_loopback_e_recusada() {
        assert!(Servidor::novo("http://192.168.0.2:5000").is_err());
        assert!(Servidor::novo("http://127.0.0.1:5000").is_ok());
    }
}
