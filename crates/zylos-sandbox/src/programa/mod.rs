//! Code mode (F30): o modelo escreve um programa que chama as ferramentas, e só o resultado
//! volta para o contexto.
//!
//! O programa roda no executor WASM (QuickJS-ng ou CPython 3.12 em WASI), sem rede e sem
//! chaves. Dentro dele existe o módulo `zylos`: cada `zylos.web.buscar({...})` vira uma linha
//! na saída padrão do WASM (`\x1eZYLOS {"t":"chamar","lote":[...]}`); o host lê a linha, chama a
//! [`Ponte`] (que no agente passa pelo esquema, egress, aprovação e livro de evidências) e
//! responde numa linha da entrada padrão, que o WASM lê bloqueando. No JavaScript as chamadas
//! feitas no mesmo tique (por exemplo dentro de `Promise.all`) vão num lote só e o host as
//! roda em paralelo; no Python o lote é `zylos.paralelo([...])`.
//!
//! O tempo que o host gasta com as ferramentas não conta no tempo-limite do programa; o
//! `tempo_total` corta tudo, inclusive ferramenta lenta.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use futures_util::stream::{self, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use wasmtime_wasi::cli::{AsyncStdinStream, AsyncStdoutStream};

use crate::executor::{id_curto, ErroExecucao, Linguagem};
use crate::executor_wasm::{
    garantir_runtime, modulo, rodar_modulo, Entrada, OpcoesWasm, StdioHost, PYTHON, QUICKJS,
};

/// Marca das linhas do protocolo na saída padrão do programa.
pub const MARCA: &str = "\u{1e}ZYLOS ";

const PRELUDIO_JS: &str = include_str!("preludio.js");
const PRELUDIO_PY: &str = include_str!("preludio.py");

/// Quem atende as chamadas de ferramenta feitas de dentro do programa.
#[async_trait]
pub trait Ponte: Send + Sync {
    /// Executa a ferramenta `nome` (ex.: `web.buscar`, `mcp.github.create_issue`). O erro é
    /// uma frase para o programa (vira `ErroFerramenta`).
    async fn chamar(&self, nome: &str, argumentos: Value) -> Result<Value, String>;
}

/// Limites de um programa.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LimitesPrograma {
    /// Tempo de execução do próprio programa (sem contar as ferramentas).
    pub tempo: Duration,
    /// Tempo total, com as ferramentas.
    pub tempo_total: Duration,
    pub memoria_bytes: u64,
    /// Máximo de chamadas de ferramenta por programa.
    pub max_chamadas: u32,
    /// Quantas chamadas de um lote rodam ao mesmo tempo.
    pub max_paralelo: usize,
    /// Teto da saída impressa que volta (bytes).
    pub max_saida: usize,
}

impl Default for LimitesPrograma {
    fn default() -> Self {
        LimitesPrograma {
            tempo: Duration::from_secs(30),
            tempo_total: Duration::from_secs(300),
            memoria_bytes: 256 * 1024 * 1024,
            max_chamadas: 50,
            max_paralelo: 8,
            max_saida: 16 * 1024,
        }
    }
}

/// O que rodar.
#[derive(Debug, Clone)]
pub struct PedidoPrograma {
    pub linguagem: Linguagem,
    pub codigo: String,
    /// Montada como `/work` dentro do sandbox.
    pub pasta_trabalho: PathBuf,
    pub limites: LimitesPrograma,
}

/// Uma chamada feita pelo programa.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChamadaPrograma {
    pub nome: String,
    pub ok: bool,
    pub ms: u64,
}

/// Erro que o programa levantou e não tratou.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ErroPrograma {
    pub nome: String,
    pub mensagem: String,
    pub pilha: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ResultadoPrograma {
    /// O `return` (JS) ou `resultado` (Python). `None` se o programa não terminou.
    pub valor: Option<Value>,
    /// O que o programa imprimiu (sem as linhas do protocolo), cortado em `max_saida`.
    pub saida: String,
    pub saida_cortada: bool,
    /// Saída de erro do runtime (erros de sintaxe, avisos).
    pub erros: String,
    pub erro: Option<ErroPrograma>,
    pub chamadas: Vec<ChamadaPrograma>,
    pub morto: bool,
    pub motivo_morte: Option<String>,
    pub duracao_ms: u64,
    /// Parte da duração gasta nas ferramentas.
    pub ferramentas_ms: u64,
}

impl ResultadoPrograma {
    /// Terminou sem erro e devolveu algo.
    pub fn ok(&self) -> bool {
        self.erro.is_none() && !self.morto && self.valor.is_some()
    }
}

#[derive(Deserialize)]
struct PedidoLote {
    id: u64,
    nome: String,
    #[serde(default)]
    args: Value,
}

#[derive(Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
enum Mensagem {
    Chamar {
        lote: Vec<PedidoLote>,
    },
    Fim {
        #[serde(default)]
        valor: Value,
    },
    Erro {
        #[serde(default)]
        nome: String,
        #[serde(default)]
        mensagem: String,
        #[serde(default)]
        pilha: String,
    },
}

/// Monta o arquivo JS: o prelúdio, o código do modelo dentro de uma função assíncrona e o
/// fecho que manda o resultado. `__LINHAS` corrige o número da linha nas pilhas.
fn script_js(codigo: &str) -> String {
    let linhas = PRELUDIO_JS.lines().count() + 2;
    format!(
        "{PRELUDIO_JS}const __LINHAS = {linhas};\n(async () => {{\n{codigo}\n}})().then(\
         v => __terminar({{ t: \"fim\", valor: v === undefined ? null : v }}), \
         e => __terminar({{ t: \"erro\", nome: (e && e.name) || \"Error\", mensagem: String((e && e.message) || e), pilha: __pilha(e) }}));\n"
    )
}

/// Roda um programa com acesso às ferramentas pela `ponte`.
pub async fn executar_programa(
    op: &OpcoesWasm,
    pedido: PedidoPrograma,
    ponte: Arc<dyn Ponte>,
) -> Result<ResultadoPrograma, ErroExecucao> {
    let rt = match pedido.linguagem {
        Linguagem::Python => &PYTHON,
        Linguagem::Javascript => &QUICKJS,
        Linguagem::Bash => {
            return Err(ErroExecucao::LinguagemNaoSuportada {
                executor: "programa".into(),
                linguagem: "bash".into(),
                dica: "escreva o programa em JavaScript ou Python".into(),
            })
        }
    };
    let caminho = garantir_runtime(op, rt).await?;
    let pasta_zylos = pedido.pasta_trabalho.join(".zylos");
    std::fs::create_dir_all(&pasta_zylos).map_err(|e| ErroExecucao::Falha(e.to_string()))?;
    let id = id_curto();
    let (arquivo, argv) = match pedido.linguagem {
        Linguagem::Python => {
            let a = format!("programa-{id}.py");
            std::fs::write(pasta_zylos.join(&a), &pedido.codigo)
                .map_err(|e| ErroExecucao::Falha(e.to_string()))?;
            (
                a.clone(),
                vec![
                    "python".to_string(),
                    "-c".into(),
                    PRELUDIO_PY.into(),
                    format!("/work/.zylos/{a}"),
                ],
            )
        }
        _ => {
            // O nome do arquivo é `programa.js` para as pilhas; fica numa pasta própria.
            let sub = format!("p-{id}");
            std::fs::create_dir_all(pasta_zylos.join(&sub))
                .map_err(|e| ErroExecucao::Falha(e.to_string()))?;
            let a = format!("{sub}/programa.js");
            std::fs::write(pasta_zylos.join(&a), script_js(&pedido.codigo))
                .map_err(|e| ErroExecucao::Falha(e.to_string()))?;
            (
                sub,
                vec![
                    "qjs".to_string(),
                    "--std".into(),
                    format!("/work/.zylos/{a}"),
                ],
            )
        }
    };

    let lim = pedido.limites.clone();
    let tempo_host = Arc::new(AtomicU64::new(0));
    // Duas linhas de mão única: host → entrada do WASM e saída do WASM → host.
    let (mut para_wasm, entrada_wasm) = tokio::io::duplex(1 << 20);
    let (saida_wasm, do_wasm) = tokio::io::duplex(1 << 20);
    let stdio = StdioHost {
        entrada: AsyncStdinStream::new(entrada_wasm),
        saida: AsyncStdoutStream::new(64 * 1024, saida_wasm),
        tempo_host: tempo_host.clone(),
        prazo_total: lim.tempo_total,
    };
    let pasta = pedido.pasta_trabalho.clone();
    let cache = op.pasta_runtimes.join("cache");
    let sha = rt.sha256;
    let linguagem = pedido.linguagem;
    let (tempo, memoria) = (lim.tempo, lim.memoria_bytes);
    let inicio = Instant::now();
    let desistiu = tokio_util::sync::CancellationToken::new();
    let _desistir = desistiu.clone().drop_guard();
    let wasm = tokio::task::spawn_blocking(move || {
        let bytes = std::fs::read(&caminho).map_err(|e| ErroExecucao::Runtime(e.to_string()))?;
        let md = modulo(&bytes, sha, Some(&cache))?;
        let env: &[(&str, &str)] = match linguagem {
            Linguagem::Python => &[
                ("PYTHONDONTWRITEBYTECODE", "1"),
                ("PYTHONUNBUFFERED", "1"),
                ("PYTHONIOENCODING", "utf-8"),
                ("HOME", "/work"),
            ],
            _ => &[("HOME", "/work")],
        };
        rodar_modulo(
            &md,
            &Entrada::Programa { argv },
            Some(&pasta),
            env,
            tempo,
            memoria,
            Some(stdio),
            desistiu,
        )
    });

    // O host: lê as linhas do programa até a saída fechar.
    let mut saida = String::new();
    let mut saida_cortada = false;
    let mut valor = None;
    let mut erro = None;
    let mut chamadas: Vec<ChamadaPrograma> = Vec::new();
    let mut leitor = BufReader::new(do_wasm);
    let mut linha = Vec::new();
    let prazo = tokio::time::Instant::now() + lim.tempo_total;
    loop {
        linha.clear();
        let lido = match tokio::time::timeout_at(prazo, leitor.read_until(b'\n', &mut linha)).await
        {
            Ok(Ok(n)) => n,
            Ok(Err(_)) | Err(_) => break,
        };
        if lido == 0 {
            break;
        }
        let texto = String::from_utf8_lossy(&linha);
        let (antes, msg) = match texto.find(MARCA) {
            Some(i) => (&texto[..i], Some(texto[i + MARCA.len()..].trim_end())),
            None => (&texto[..], None),
        };
        if !antes.is_empty() {
            if saida.len() + antes.len() > lim.max_saida {
                let resta = lim.max_saida.saturating_sub(saida.len());
                let mut corte = resta;
                while corte > 0 && !antes.is_char_boundary(corte) {
                    corte -= 1;
                }
                saida.push_str(&antes[..corte]);
                saida_cortada = true;
            } else if !saida_cortada {
                saida.push_str(antes);
            }
        }
        let Some(msg) = msg else { continue };
        let resposta = match serde_json::from_str::<Mensagem>(msg) {
            Ok(Mensagem::Chamar { lote }) => {
                let comeco = Instant::now();
                let restantes = (lim.max_chamadas as usize).saturating_sub(chamadas.len());
                let ponte = ponte.clone();
                let resultados: Vec<(u64, String, Result<Value, String>, u64)> =
                    stream::iter(lote.into_iter().enumerate().map(|(i, c)| {
                        let ponte = ponte.clone();
                        let max = lim.max_chamadas;
                        async move {
                            let t = Instant::now();
                            let r = if i >= restantes {
                                Err(format!(
                                    "o programa passou do limite de {max} chamadas de ferramenta: peça mais em cada chamada (documentos.ler sem de nem ate traz o documento inteiro) ou divida o trabalho em mais de um programa"
                                ))
                            } else {
                                match tokio::time::timeout_at(prazo, ponte.chamar(&c.nome, c.args))
                                    .await
                                {
                                    Ok(r) => r,
                                    Err(_) => Err("o tempo total do programa acabou".into()),
                                }
                            };
                            (c.id, c.nome, r, t.elapsed().as_millis() as u64)
                        }
                    }))
                    .buffered(lim.max_paralelo.max(1))
                    .collect()
                    .await;
                let mut lote = Vec::with_capacity(resultados.len());
                for (id, nome, r, ms) in resultados {
                    chamadas.push(ChamadaPrograma {
                        nome,
                        ok: r.is_ok(),
                        ms,
                    });
                    lote.push(match r {
                        Ok(v) => json!({"id": id, "ok": true, "valor": v}),
                        Err(e) => json!({"id": id, "ok": false, "erro": e}),
                    });
                }
                tempo_host.fetch_add(comeco.elapsed().as_nanos() as u64, Ordering::Relaxed);
                json!({ "lote": lote })
            }
            Ok(Mensagem::Fim { valor: v }) => {
                valor = Some(v);
                json!({})
            }
            Ok(Mensagem::Erro {
                nome,
                mensagem,
                pilha,
            }) => {
                erro = Some(ErroPrograma {
                    nome,
                    mensagem,
                    pilha,
                });
                json!({})
            }
            Err(e) => json!({ "erro": format!("mensagem inválida do programa: {e}") }),
        };
        let mut l = serde_json::to_vec(&resposta).unwrap_or_else(|_| b"{}".to_vec());
        l.push(b'\n');
        if para_wasm.write_all(&l).await.is_err() {
            break;
        }
    }
    // Fechar os dois lados solta um programa que ainda espere resposta ou esteja escrevendo
    // (prazo total).
    drop(para_wasm);
    drop(leitor);
    let s = wasm
        .await
        .map_err(|e| ErroExecucao::Falha(e.to_string()))??;
    let _ = std::fs::remove_dir_all(pasta_zylos.join(&arquivo));
    let _ = std::fs::remove_file(pasta_zylos.join(&arquivo));
    let total = inicio.elapsed();
    let mut motivo_morte = s.motivo_morte;
    let mut morto = s.morto;
    if valor.is_none() && erro.is_none() && !morto && total >= lim.tempo_total {
        morto = true;
        motivo_morte = Some(format!(
            "passou do tempo total de {} s",
            lim.tempo_total.as_secs()
        ));
    }
    Ok(ResultadoPrograma {
        valor,
        saida,
        saida_cortada,
        erros: s.erros,
        erro,
        chamadas,
        morto,
        motivo_morte,
        duracao_ms: total.as_millis() as u64,
        ferramentas_ms: Duration::from_nanos(tempo_host.load(Ordering::Relaxed)).as_millis() as u64,
    })
}
