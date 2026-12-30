//! Captura: faz as mesmas perguntas ao servidor do modelo e guarda o que o alarme (81.2), a
//! conversa limpa (81.3) e a regra do rascunho (81.5) comparam depois.

use crate::alarme::Passo;
use crate::arquivo::gravar_json;
use crate::conversa_limpa::primeira_diferenca;
use crate::corpus::Tarefa;
use crate::medicao::{contexto_de_agente, corpo_do_pedido, Alvo};
use crate::prova::impressao_do_corpus;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::Path;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

/// O llama.cpp manda -3,4e38 no lugar de infinito negativo, o que estouraria a diferença.
const PISO_LOGPROB: f32 = -100.0;

/// Rascunho rápido (MTP): palavras propostas e aceitas, somadas nas rodadas de velocidade.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rascunho {
    pub propostas: u64,
    pub aceitas: u64,
}

/// O que uma pergunta deu numa captura.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pergunta {
    pub tarefa: String,
    pub enchimento_tokens: usize,
    /// As 32 palavras mais prováveis de cada passo, da primeira resposta.
    pub passos: Vec<crate::alarme::Passo>,
    /// Resposta completa da primeira conversa (raciocínio, quebra de linha e texto).
    pub resposta: String,
    /// Uma velocidade (tokens/s) por rodada sem lista.
    pub velocidades: Vec<f64>,
    pub rascunho: Option<Rascunho>,
    /// Rodadas seguintes em que a resposta mudou; vazio = conversa limpa (81.3).
    pub sobras: Vec<Sobra>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sobra {
    /// 1 é a repetição logo em seguida; de 2 em diante houve outras conversas no meio.
    pub rodada: u32,
    /// Primeira palavra (separada por espaço) que mudou.
    pub palavra: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Captura {
    pub rotulo: String,
    /// Impressão do corpus; capturas de provas diferentes não se comparam.
    pub prova: String,
    pub max_palavras: u32,
    pub memoria_bytes: Option<u64>,
    pub perguntas: Vec<Pergunta>,
}

impl Captura {
    pub fn abrir(caminho: &Path) -> Result<Self, String> {
        let texto = std::fs::read_to_string(caminho)
            .map_err(|e| format!("não consegui ler {}: {e}", caminho.display()))?;
        serde_json::from_str(&texto)
            .map_err(|e| format!("{} não é uma captura válida: {e}", caminho.display()))
    }

    pub fn gravar(&self, caminho: &Path) -> Result<(), String> {
        gravar_json(caminho, self)
    }

    /// Junta as perguntas iguais (tarefa e enchimento) das duas capturas, na ordem de `self`.
    /// Erro se prova ou max_palavras forem diferentes, se faltar pergunta de um dos lados ou se não houver nenhuma.
    pub fn pares<'a>(
        &'a self,
        outra: &'a Captura,
    ) -> Result<Vec<(&'a Pergunta, &'a Pergunta)>, String> {
        if self.prova != outra.prova {
            return Err(format!(
                "provas diferentes: {} contra {}",
                self.prova, outra.prova
            ));
        }
        if self.max_palavras != outra.max_palavras {
            return Err(format!(
                "max_palavras diferentes: {} contra {}",
                self.max_palavras, outra.max_palavras
            ));
        }
        if self.perguntas.is_empty() {
            return Err("captura sem perguntas".to_string());
        }
        if self.perguntas.len() != outra.perguntas.len() {
            return Err(format!(
                "quantidade de perguntas diferente: {} contra {}",
                self.perguntas.len(),
                outra.perguntas.len()
            ));
        }
        self.perguntas
            .iter()
            .map(|p| {
                outra
                    .perguntas
                    .iter()
                    .find(|o| o.tarefa == p.tarefa && o.enchimento_tokens == p.enchimento_tokens)
                    .map(|o| (p, o))
                    .ok_or_else(|| {
                        format!(
                            "pergunta {} com enchimento {} falta na outra captura",
                            p.tarefa, p.enchimento_tokens
                        )
                    })
            })
            .collect()
    }
}

pub struct Pedido<'a> {
    pub alvo: &'a Alvo,
    pub tarefas: &'a [Tarefa],
    pub enchimentos: &'a [usize],
    /// Rodadas que medem a velocidade; no mínimo 2, para a pergunta voltar depois de outras.
    pub rodadas: u32,
    pub max_palavras: u32,
    pub com_cache: bool,
    /// Processo do servidor, para medir a memória.
    pub pid: Option<u32>,
}

#[derive(Debug)]
struct Resposta {
    texto: String,
    passos: Vec<Passo>,
    velocidade: f64,
    rascunho: Option<Rascunho>,
}

/// Memória reservada pelo processo. A residente oscila, porque o modelo é mapeado do disco.
fn memoria_do_processo(pid: u32) -> Option<u64> {
    let pid = Pid::from_u32(pid);
    let mut sistema = System::new();
    sistema.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing().with_memory(),
    );
    sistema.process(pid).map(|p| p.virtual_memory())
}

/// Lê `{id, logprob}`; o JSON manda NaN e infinito como `null`.
fn ler_palavra(valor: &Value) -> Result<(u32, f32), String> {
    let id = valor
        .get("id")
        .and_then(Value::as_u64)
        .and_then(|id| u32::try_from(id).ok())
        .ok_or("o servidor não informa o id das palavras; use o llama-server ou compatível")?;
    let logprob = valor
        .get("logprob")
        .and_then(Value::as_f64)
        .ok_or("o motor devolveu um número inválido na lista de palavras")?;
    Ok((id, (logprob as f32).max(PISO_LOGPROB)))
}

fn ler_passo(valor: &Value) -> Result<Passo, String> {
    let (escolhido, _) = ler_palavra(valor)?;
    let top = valor
        .get("top_logprobs")
        .and_then(Value::as_array)
        .filter(|top| !top.is_empty())
        .ok_or("o servidor não informa as palavras mais prováveis")?
        .iter()
        .map(ler_palavra)
        .collect::<Result<_, _>>()?;
    Ok(Passo { escolhido, top })
}

fn ler_resposta(valor: &Value, com_lista: bool) -> Result<Resposta, String> {
    let escolha = valor
        .pointer("/choices/0")
        .ok_or("o servidor respondeu sem `choices`")?;
    let trecho = |campo: &str| {
        escolha
            .pointer(&format!("/message/{campo}"))
            .and_then(Value::as_str)
            .unwrap_or("")
    };
    let texto = format!("{}\n{}", trecho("reasoning_content"), trecho("content"));
    if texto.trim().is_empty() {
        return Err("resposta vazia".to_string());
    }
    let passos = if com_lista {
        escolha
            .pointer("/logprobs/content")
            .and_then(Value::as_array)
            .filter(|lista| !lista.is_empty())
            .ok_or("o servidor não informa `logprobs`; use o llama-server ou compatível")?
            .iter()
            .map(ler_passo)
            .collect::<Result<_, _>>()?
    } else {
        Vec::new()
    };
    let tempo = |campo: &str| {
        valor
            .pointer(&format!("/timings/{campo}"))
            .and_then(Value::as_f64)
            .filter(|n| *n > 0.0)
            .ok_or_else(|| {
                format!(
                    "o servidor não informa `timings.{campo}`; use o llama-server ou compatível"
                )
            })
    };
    let velocidade = tempo("predicted_n")? / (tempo("predicted_ms")? / 1000.0);
    let contagem = |campo: &str| {
        valor
            .pointer(&format!("/timings/{campo}"))
            .and_then(Value::as_u64)
    };
    // sem as aceitas, contar zero acusaria uma piora que não houve
    let rascunho = match (contagem("draft_n"), contagem("draft_n_accepted")) {
        (Some(propostas), Some(aceitas)) => Some(Rascunho { propostas, aceitas }),
        (None, None) => None,
        _ => return Err("o servidor informa só metade da conta do rascunho rápido".to_string()),
    };
    Ok(Resposta {
        texto,
        passos,
        velocidade,
        rascunho,
    })
}

/// Onde a resposta mudou, em palavras; `None` se é a mesma.
fn onde_mudou(primeira: &str, agora: &str) -> Option<usize> {
    if primeira == agora {
        return None;
    }
    let a: Vec<&str> = primeira.split_whitespace().collect();
    let b: Vec<&str> = agora.split_whitespace().collect();
    Some(primeira_diferenca(&a, &b).unwrap_or(a.len()))
}

impl Pergunta {
    /// Junta uma rodada sem lista: velocidade, rascunho e se a resposta mudou.
    fn juntar(&mut self, rodada: u32, resposta: &Resposta) {
        self.velocidades.push(resposta.velocidade);
        if let Some(novo) = resposta.rascunho {
            let soma = self.rascunho.get_or_insert(Rascunho {
                propostas: 0,
                aceitas: 0,
            });
            soma.propostas += novo.propostas;
            soma.aceitas += novo.aceitas;
        }
        if let Some(palavra) = onde_mudou(&self.resposta, &resposta.texto) {
            self.sobras.push(Sobra { rodada, palavra });
        }
    }
}

struct Sessao<'a> {
    cliente: &'a zylos_pensar::reqwest::Client,
    pedido: &'a Pedido<'a>,
    feitas: usize,
    memoria: Option<u64>,
}

impl Sessao<'_> {
    async fn perguntar(
        &mut self,
        tarefa: &Tarefa,
        enchimento: usize,
        com_lista: bool,
    ) -> Result<Resposta, String> {
        let pedido = self.pedido;
        let resposta = self
            .enviar(tarefa, enchimento, com_lista)
            .await
            .map_err(|e| {
                let motivo: String = e.chars().take(160).collect();
                format!("{}: {motivo}", tarefa.id)
            })?;
        self.feitas += 1;
        let total = pedido.tarefas.len() * pedido.enchimentos.len() * (pedido.rodadas as usize + 1);
        eprintln!("[{}/{total}] {}", self.feitas, tarefa.id);
        self.memoria = self.memoria.max(pedido.pid.and_then(memoria_do_processo));
        Ok(resposta)
    }

    async fn enviar(
        &self,
        tarefa: &Tarefa,
        enchimento: usize,
        com_lista: bool,
    ) -> Result<Resposta, String> {
        let alvo = self.pedido.alvo;
        let mut corpo = corpo_do_pedido(alvo, tarefa, &contexto_de_agente(enchimento), 1);
        corpo["stream"] = json!(false);
        if let Some(campos) = corpo.as_object_mut() {
            campos.remove("stream_options");
        }
        corpo["max_tokens"] = json!(self.pedido.max_palavras);
        corpo["temperature"] = json!(0);
        corpo["cache_prompt"] = json!(self.pedido.com_cache);
        if com_lista {
            corpo["logprobs"] = json!(true);
            corpo["top_logprobs"] = json!(32);
        }
        let url = format!("{}/chat/completions", alvo.endereco.trim_end_matches('/'));
        let mut requisicao = self.cliente.post(url).json(&corpo);
        if let Some(chave) = alvo.chave.as_deref().filter(|chave| !chave.is_empty()) {
            requisicao = requisicao.bearer_auth(chave);
        }
        let resposta = requisicao.send().await.map_err(|e| e.to_string())?;
        let status = resposta.status();
        let texto = resposta.text().await.map_err(|e| e.to_string())?;
        if !status.is_success() {
            return Err(format!("{status}: {texto}"));
        }
        let valor: Value =
            serde_json::from_str(&texto).map_err(|e| format!("a resposta não é JSON: {e}"))?;
        if let Some(erro) = valor.get("error").filter(|erro| !erro.is_null()) {
            return Err(format!("o servidor mandou erro: {erro}"));
        }
        ler_resposta(&valor, com_lista)
    }
}

/// Pergunta tudo ao servidor, uma conversa por vez.
///
/// Cada pergunta é feita com a lista de palavras prováveis e repetida logo em seguida, sem ela
/// (a lista atrasa o servidor e estragaria a velocidade). As outras rodadas passam por todas as
/// perguntas em ordem: assim cada repetição vem depois de conversas diferentes.
pub async fn capturar(
    cliente: &zylos_pensar::reqwest::Client,
    rotulo: &str,
    pedido: &Pedido<'_>,
) -> Result<Captura, String> {
    if pedido.tarefas.is_empty() || pedido.enchimentos.is_empty() {
        return Err("sem perguntas para fazer".to_string());
    }
    let distintos: BTreeSet<_> = pedido.enchimentos.iter().collect();
    if distintos.len() != pedido.enchimentos.len() {
        return Err("há enchimento repetido na lista".to_string());
    }
    if pedido.rodadas < 2 {
        return Err("são precisas ao menos 2 rodadas".to_string());
    }
    if let Some(pid) = pedido.pid {
        memoria_do_processo(pid).ok_or_else(|| format!("não achei o processo {pid}"))?;
    }
    let casos: Vec<(usize, &Tarefa)> = pedido
        .enchimentos
        .iter()
        .flat_map(|&enchimento| pedido.tarefas.iter().map(move |t| (enchimento, t)))
        .collect();
    let mut sessao = Sessao {
        cliente,
        pedido,
        feitas: 0,
        memoria: None,
    };
    let mut perguntas = Vec::with_capacity(casos.len());
    for &(enchimento, tarefa) in &casos {
        let primeira = sessao.perguntar(tarefa, enchimento, true).await?;
        let mut pergunta = Pergunta {
            tarefa: tarefa.id.clone(),
            enchimento_tokens: enchimento,
            passos: primeira.passos,
            resposta: primeira.texto,
            velocidades: Vec::new(),
            rascunho: None,
            sobras: Vec::new(),
        };
        pergunta.juntar(1, &sessao.perguntar(tarefa, enchimento, false).await?);
        perguntas.push(pergunta);
    }
    for rodada in 2..=pedido.rodadas {
        for (&(enchimento, tarefa), pergunta) in casos.iter().zip(&mut perguntas) {
            pergunta.juntar(rodada, &sessao.perguntar(tarefa, enchimento, false).await?);
        }
    }
    Ok(Captura {
        rotulo: rotulo.to_string(),
        prova: impressao_do_corpus(pedido.tarefas)?,
        max_palavras: pedido.max_palavras,
        memoria_bytes: sessao.memoria,
        perguntas,
    })
}

#[cfg(test)]
mod testes {
    #![allow(clippy::unwrap_used, reason = "teste")]

    use super::*;
    use crate::corpus::ler_corpus;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    /// Resposta no formato do llama-server (b13494).
    fn resposta_do_servidor(texto: &str) -> Value {
        json!({
            "choices": [{
                "message": {"reasoning_content": "pensando", "content": texto},
                "logprobs": {"content": [{
                    "id": 7, "logprob": -0.1,
                    "top_logprobs": [
                        {"id": 7, "logprob": -0.1},
                        {"id": 9, "logprob": f64::from(f32::MIN)}
                    ]
                }]}
            }],
            "timings": {"predicted_n": 10, "predicted_ms": 100.0, "draft_n": 4, "draft_n_accepted": 3}
        })
    }

    #[test]
    fn le_a_resposta_do_llama_server() {
        let r = ler_resposta(&resposta_do_servidor("fim"), true).unwrap();
        assert_eq!(r.texto, "pensando\nfim");
        assert_eq!(
            r.passos,
            [Passo {
                escolhido: 7,
                top: vec![(7, -0.1), (9, PISO_LOGPROB)]
            }]
        );
        assert!((r.velocidade - 100.0).abs() < 1e-9);
        assert_eq!(
            r.rascunho,
            Some(Rascunho {
                propostas: 4,
                aceitas: 3
            })
        );
    }

    #[test]
    fn numero_invalido_do_motor_e_erro() {
        let mut v = resposta_do_servidor("fim");
        v["choices"][0]["logprobs"]["content"][0]["top_logprobs"][1]["logprob"] = Value::Null;
        assert!(ler_resposta(&v, true).unwrap_err().contains("inválido"));
    }

    #[test]
    fn servidor_sem_tempos_e_erro() {
        let mut v = resposta_do_servidor("fim");
        v["timings"] = Value::Null;
        assert!(ler_resposta(&v, false).unwrap_err().contains("timings"));
    }

    #[test]
    fn rascunho_pela_metade_e_erro() {
        let mut v = resposta_do_servidor("fim");
        v["timings"]["draft_n_accepted"] = Value::Null;
        assert!(ler_resposta(&v, false).unwrap_err().contains("rascunho"));
        v["timings"]["draft_n"] = Value::Null;
        assert_eq!(ler_resposta(&v, false).unwrap().rascunho, None);
    }

    #[test]
    fn so_o_espaco_mudar_tambem_conta() {
        assert_eq!(onde_mudou("a b", "a b"), None);
        assert_eq!(onde_mudou("a b", "a c"), Some(1));
        assert_eq!(onde_mudou("a b", "a  b"), Some(2));
    }

    #[test]
    fn pares_recusa_capturas_que_nao_se_comparam() {
        let captura = |prova: &str, tarefas: &[&str]| Captura {
            rotulo: "teste".to_string(),
            prova: prova.to_string(),
            max_palavras: 10,
            memoria_bytes: None,
            perguntas: tarefas
                .iter()
                .map(|t| Pergunta {
                    tarefa: (*t).to_string(),
                    enchimento_tokens: 0,
                    passos: Vec::new(),
                    resposta: String::new(),
                    velocidades: Vec::new(),
                    rascunho: None,
                    sobras: Vec::new(),
                })
                .collect(),
        };
        let base = captura("p", &["a", "b"]);
        assert_eq!(base.pares(&captura("p", &["b", "a"])).unwrap().len(), 2);
        assert!(base.pares(&captura("outra", &["a", "b"])).is_err());
        assert!(base.pares(&captura("p", &["a", "c"])).is_err());
        assert!(base.pares(&captura("p", &["a"])).is_err());
        assert!(base.pares(&captura("p", &["a", "b", "c"])).is_err());
    }

    /// Servidor de mentira: `responder` recebe a pergunta anterior e a atual.
    async fn servidor(responder: fn(&str, &str) -> String) -> String {
        let porta = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endereco = format!("http://{}/v1/", porta.local_addr().unwrap());
        tokio::spawn(async move {
            let mut anterior = String::new();
            loop {
                let (mut fluxo, _) = porta.accept().await.unwrap();
                let mut lido = Vec::new();
                let corpo: Value = loop {
                    lido.push(fluxo.read_u8().await.unwrap());
                    if lido.ends_with(b"\r\n\r\n") {
                        let cabecalho = String::from_utf8_lossy(&lido).to_lowercase();
                        let tamanho = cabecalho
                            .lines()
                            .find_map(|l| l.strip_prefix("content-length:"))
                            .and_then(|n| n.trim().parse().ok())
                            .unwrap();
                        let mut corpo = vec![0; tamanho];
                        fluxo.read_exact(&mut corpo).await.unwrap();
                        break serde_json::from_slice(&corpo).unwrap();
                    }
                };
                assert_eq!(corpo["cache_prompt"], json!(false));
                let atual = corpo["messages"][0]["content"]
                    .as_str()
                    .unwrap()
                    .to_string();
                let mut resposta = resposta_do_servidor(&responder(&anterior, &atual));
                if corpo.get("logprobs").is_none() {
                    resposta["choices"][0]["logprobs"] = Value::Null;
                }
                let json = resposta.to_string();
                let http = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{json}",
                    json.len()
                );
                fluxo.write_all(http.as_bytes()).await.unwrap();
                anterior = atual;
            }
        });
        endereco
    }

    async fn capturar_com(
        responder: fn(&str, &str) -> String,
        enchimentos: &[usize],
    ) -> Result<Captura, String> {
        let alvo = Alvo {
            endereco: servidor(responder).await,
            modelo: "local".to_string(),
            chave: None,
            temperatura: 0.0,
            semente: 7,
        };
        let tarefas = ler_corpus(
            r#"{"id": "um", "categoria": "x", "sistema": null, "pedido": "1?", "verificador": {"tipo": "escolha", "certa": "A"}}
{"id": "dois", "categoria": "x", "sistema": null, "pedido": "2?", "verificador": {"tipo": "escolha", "certa": "A"}}"#,
        )
        .unwrap();
        let pedido = Pedido {
            alvo: &alvo,
            tarefas: &tarefas,
            enchimentos,
            rodadas: 2,
            max_palavras: 10,
            com_cache: false,
            pid: Some(std::process::id()),
        };
        capturar(&zylos_pensar::reqwest::Client::new(), "teste", &pedido).await
    }

    async fn capturar_de(responder: fn(&str, &str) -> String) -> Captura {
        capturar_com(responder, &[0]).await.unwrap()
    }

    #[tokio::test]
    async fn enchimento_repetido_e_erro() {
        let erro = capturar_com(|_, _| "certa".to_string(), &[0, 0]).await;
        assert!(erro.unwrap_err().contains("repetido"));
    }

    #[tokio::test]
    async fn conversa_limpa_nao_deixa_sobra() {
        let captura = capturar_de(|_, atual| format!("resposta a {atual}")).await;
        assert!(captura.memoria_bytes.is_some());
        assert_eq!(captura.perguntas.len(), 2);
        for p in &captura.perguntas {
            assert_eq!(p.sobras, []);
            assert_eq!((p.passos.len(), p.velocidades.len()), (1, 2));
            // só as 2 rodadas sem lista contam
            assert_eq!(p.rascunho.unwrap().propostas, 8);
        }
    }

    #[tokio::test]
    async fn sobra_de_outra_conversa_aparece_na_rodada_2() {
        // vaza a pergunta 2 na resposta da 1; a repetição logo em seguida não percebe
        let captura = capturar_de(|anterior, atual| match (anterior, atual) {
            ("2?", "1?") => "resposta vazada".to_string(),
            _ => "resposta certa".to_string(),
        })
        .await;
        assert_eq!(
            captura.perguntas[0].sobras,
            [Sobra {
                rodada: 2,
                palavra: 2
            }]
        );
        assert_eq!(captura.perguntas[1].sobras, []);
    }
}
