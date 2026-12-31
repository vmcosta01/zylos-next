//! `medicao.rs` — primeiro contato com a rede: o alvo medido, o corpo do pedido
//! e o registro de cada medida (a função `medir` vem em seguida).
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::corpus::Tarefa;
use crate::leitura::{Leitor, Tempos};

/// Servidor de inferência: `endereco` é a base, o pedido vai em `{endereco}/chat/completions`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alvo {
    pub endereco: String,
    pub modelo: String,
    pub chave: Option<String>,
    /// 0 dá sempre a mesma resposta; para medir a margem de erro (84.3) use a de verdade.
    pub temperatura: f64,
    pub semente: u64,
}

impl Alvo {
    /// Semente de uma rodada: com sorteio ligado, cada rodada e cada repetição sorteiam
    /// respostas próprias; sem sorteio, a semente não muda nada.
    fn semente_da_rodada(&self, rodada: u32) -> u64 {
        if self.temperatura == 0.0 {
            self.semente
        } else {
            self.semente
                .wrapping_mul(1000)
                .wrapping_add(u64::from(rodada))
        }
    }
}

/// Arquivos gravados antes da F84 foram medidos com esta semente e temperatura 0.
fn semente_antiga() -> u64 {
    7
}

/// Uma rodada de medição: quanto foi enviado, quanto tempo levou e se a resposta bateu.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Medida {
    pub tarefa: String,
    pub categoria: String,
    pub rodada: u32,
    pub aquecimento: bool,
    pub enchimento_tokens: usize,
    pub tempos: Tempos,
    pub acertou: bool,
    pub erro: Option<String>,
    #[serde(default)]
    pub temperatura: f64,
    #[serde(default = "semente_antiga")]
    pub semente: u64,
}

/// Contexto falso de conversa de agente, determinístico, ~4 caracteres por token.
/// Serve para encher o prompt sem depender de rede nem de estado externo.
pub fn contexto_de_agente(tokens_aprox: usize) -> String {
    if tokens_aprox == 0 {
        return String::new();
    }
    let alvo = tokens_aprox * 4;
    let mut texto = String::from("### Conversa anterior, resumida automaticamente\n");
    let mut indice = 1usize;
    while texto.chars().count() < alvo {
        texto.push_str(&format!(
            "[{indice:02}] ferramenta `ferramenta_{indice:03}`: consulta o registro interno e devolve uma linha curta em português.\n"
        ));
        indice += 1;
    }
    texto.push_str("agente: li as mensagens antigas e mantenho o mesmo tom.\n");
    texto.push_str("usuário: continue de onde parou, sem repetir o que já foi dito.\n");
    texto.chars().take(alvo).collect()
}

/// Monta o JSON enviado a cada rodada. O enchimento vem antes do system da tarefa e
/// `cache_prompt: false` obriga o llama.cpp a reler a entrada inteira em cada rodada.
pub fn corpo_do_pedido(
    alvo: &Alvo,
    tarefa: &Tarefa,
    enchimento: &str,
    rodada: u32,
) -> serde_json::Value {
    let mut partes: Vec<&str> = Vec::new();
    if !enchimento.is_empty() {
        partes.push(enchimento);
    }
    if let Some(sistema) = tarefa
        .sistema
        .as_deref()
        .filter(|texto| !texto.trim().is_empty())
    {
        partes.push(sistema);
    }
    let mut mensagens = Vec::with_capacity(2);
    if !partes.is_empty() {
        mensagens.push(json!({ "role": "system", "content": partes.join("\n\n") }));
    }
    mensagens.push(json!({ "role": "user", "content": tarefa.pedido }));
    json!({
        "model": alvo.modelo,
        "messages": mensagens,
        "stream": true,
        "stream_options": { "include_usage": true },
        "temperature": alvo.temperatura,
        "seed": alvo.semente_da_rodada(rodada),
        "max_tokens": tarefa.max_tokens,
        "cache_prompt": false,
    })
}
/// Tempo em milissegundos desde o envio do pedido.
fn milis(desde: &std::time::Instant) -> f64 {
    desde.elapsed().as_secs_f64() * 1000.0
}

/// Corta um texto longo para caber no campo de erro da medida.
fn curta(texto: &str) -> String {
    texto.chars().take(160).collect()
}

/// Medida pronta quando a rodada nem chegou a bom termo (rede ou HTTP ruim).
fn sem_sucesso(
    alvo: &Alvo,
    tarefa: &Tarefa,
    enchimento_tokens: usize,
    rodada: u32,
    aquecimento: bool,
    motivo: &str,
) -> Medida {
    Medida {
        tarefa: tarefa.id.clone(),
        categoria: tarefa.categoria.clone(),
        rodada,
        aquecimento,
        enchimento_tokens,
        tempos: Leitor::novo().terminar(0.0),
        acertou: false,
        erro: Some(curta(motivo)),
        temperatura: alvo.temperatura,
        semente: alvo.semente,
    }
}

/// Cliente HTTP e servidor medido, que andam sempre juntos.
#[derive(Debug, Clone)]
pub struct Ligacao {
    pub cliente: zylos_pensar::reqwest::Client,
    pub alvo: Alvo,
}

impl Ligacao {
    /// Anota os bytes de `corpo` no livro de recibos e os manda por POST. Se o livro
    /// recusar, nada sai. Devolve a hora do envio, sem o tempo gasto no livro.
    pub(crate) async fn enviar(
        &self,
        url: &str,
        corpo: &serde_json::Value,
    ) -> Result<(std::time::Instant, zylos_pensar::reqwest::Response), String> {
        use zylos_egress::recibo::{self, Consentimento, Destino, TipoDestino};
        let bytes = serde_json::to_vec(corpo).map_err(|e| e.to_string())?;
        recibo::registrar(
            &Destino::de_url(TipoDestino::ProvedorIa, url),
            &bytes,
            Consentimento::Configuracao {
                chave: "zylos-bancada --endereco".into(),
            },
        )
        .map_err(|b| format!("saída bloqueada antes do envio: {b:?}"))?;
        let pedido = self
            .cliente
            .post(url)
            .header("content-type", "application/json")
            .body(bytes);
        let pedido = match self.alvo.chave.as_deref() {
            Some(chave) if !chave.is_empty() => pedido.bearer_auth(chave),
            _ => pedido,
        };
        let desde = std::time::Instant::now();
        let resposta = pedido.send().await.map_err(|e| e.to_string())?;
        Ok((desde, resposta))
    }
}

/// Envia um corpo JSON já montado ao alvo e cronometra a resposta em fluxo.
/// `Err` quando a rodada nem chegou a bom termo (rede ou HTTP ruim); no `Ok`,
/// o segundo campo traz o erro que apareceu no meio do fluxo, se houve.
pub async fn enviar_corpo(
    ligacao: &Ligacao,
    corpo: &serde_json::Value,
) -> Result<(Tempos, Option<String>), String> {
    let url = format!(
        "{}/chat/completions",
        ligacao.alvo.endereco.trim_end_matches('/')
    );
    let (desde, mut resposta) = ligacao.enviar(&url, corpo).await?;
    if !resposta.status().is_success() {
        let estado = resposta.status().as_u16();
        let texto = resposta.text().await.unwrap_or_default();
        let motivo = format!("{estado}: {texto}");
        return Err(motivo);
    }
    let mut leitor = Leitor::novo();
    let mut erro: Option<String> = None;
    // bytes de uma letra (UTF-8) que chegou cortada entre dois pedaços
    let mut pendente: Vec<u8> = Vec::new();
    loop {
        match resposta.chunk().await {
            Ok(None) => break,
            Ok(Some(bytes)) => {
                pendente.extend_from_slice(&bytes);
                let valido = match std::str::from_utf8(&pendente) {
                    Ok(_) => pendente.len(),
                    Err(e) if e.error_len().is_none() => e.valid_up_to(),
                    Err(_) => pendente.len(),
                };
                let texto = String::from_utf8_lossy(&pendente[..valido]).into_owned();
                pendente.drain(..valido);
                leitor.alimentar(&texto, milis(&desde));
            }
            Err(reves) => {
                erro = Some(curta(&reves.to_string()));
                break;
            }
        }
    }
    if !pendente.is_empty() {
        leitor.alimentar(&String::from_utf8_lossy(&pendente), milis(&desde));
    }
    let tempos = leitor.terminar(milis(&desde));
    if erro.is_none() {
        if let Some(motivo) = &tempos.erro_servidor {
            erro = Some(curta(&format!("o servidor mandou erro: {motivo}")));
        }
    }
    if erro.is_none() && tempos.texto.trim().is_empty() && tempos.raciocinio.trim().is_empty() {
        erro = Some("resposta vazia: o servidor fechou sem mandar texto".to_string());
    }
    Ok((tempos, erro))
}

/// Manda o pedido ao alvo e cronometra a chegada de cada pedaço da resposta.
pub async fn medir(
    ligacao: &Ligacao,
    tarefa: &Tarefa,
    enchimento_tokens: usize,
    rodada: u32,
    aquecimento: bool,
) -> Medida {
    let alvo = &ligacao.alvo;
    let corpo = corpo_do_pedido(alvo, tarefa, &contexto_de_agente(enchimento_tokens), rodada);
    let (tempos, erro) = match enviar_corpo(ligacao, &corpo).await {
        Ok(par) => par,
        Err(motivo) => {
            return sem_sucesso(
                alvo,
                tarefa,
                enchimento_tokens,
                rodada,
                aquecimento,
                &motivo,
            );
        }
    };
    let acertou = erro.is_none() && tarefa.verificador.confere(&tempos.texto);
    Medida {
        tarefa: tarefa.id.clone(),
        categoria: tarefa.categoria.clone(),
        rodada,
        aquecimento,
        enchimento_tokens,
        tempos,
        acertou,
        erro,
        temperatura: alvo.temperatura,
        semente: alvo.semente,
    }
}
#[cfg(test)]
mod testes {
    use super::*;
    use crate::corpus::Verificador;

    fn alvo_de_exemplo() -> Alvo {
        Alvo {
            endereco: "http://127.0.0.1:8080/v1".to_string(),
            modelo: "zed".to_string(),
            chave: None,
            temperatura: 0.0,
            semente: 7,
        }
    }

    // Única chamada dependente do corpus: ajuste aqui se o construtor for outro.
    fn verificador_qualquer() -> Verificador {
        Verificador::Contem {
            termos: vec!["ok".into()],
        }
    }

    fn tarefa_de_exemplo(sistema: Option<&str>) -> Tarefa {
        Tarefa {
            id: "t1".to_string(),
            categoria: "codigo".to_string(),
            sistema: sistema.map(|s| s.to_string()),
            pedido: "escreva um bubble sort em rust".to_string(),
            max_tokens: 128,
            verificador: verificador_qualquer(),
        }
    }

    #[test]
    fn contexto_zero_vira_string_vazia() {
        assert_eq!(contexto_de_agente(0), String::new());
    }

    #[test]
    fn contexto_de_mil_tokens_e_deterministico_e_tem_tamanho_esperado() {
        let um = contexto_de_agente(1000);
        let outro = contexto_de_agente(1000);
        assert_eq!(um, outro);
        let caracteres = um.chars().count();
        assert!(
            (3000..=5000).contains(&caracteres),
            "caracteres demais/de menos: {}",
            caracteres
        );
    }

    #[test]
    fn corpo_liga_stream_e_desliga_cache() {
        let corpo = corpo_do_pedido(&alvo_de_exemplo(), &tarefa_de_exemplo(None), "", 1);
        assert_eq!(corpo["stream"], serde_json::json!(true));
        assert_eq!(
            corpo["stream_options"]["include_usage"],
            serde_json::json!(true)
        );
        assert_eq!(corpo["cache_prompt"], serde_json::json!(false));
        assert_eq!(corpo["temperature"], serde_json::json!(0.0));
        assert_eq!(corpo["seed"], serde_json::json!(7));
        assert_eq!(corpo["max_tokens"], serde_json::json!(128));
    }

    #[test]
    fn corpo_traz_duas_mensagens_com_enchimento_antes_do_sistema() {
        let enchimento = "linha de enchimento ".repeat(6);
        let corpo = corpo_do_pedido(
            &alvo_de_exemplo(),
            &tarefa_de_exemplo(Some("você é um agente")),
            &enchimento,
            1,
        );
        let mensagens = corpo["messages"].as_array().cloned().unwrap_or_default();
        assert_eq!(mensagens.len(), 2);
        let primeira = mensagens[0]["content"].as_str().unwrap_or("");
        assert_eq!(mensagens[0]["role"], serde_json::json!("system"));
        let onde_enchimento = primeira.find(&enchimento);
        let onde_sistema = primeira.find("você é um agente");
        assert!(onde_enchimento.is_some(), "enchimento ausente do system");
        assert!(onde_sistema.is_some(), "sistema ausente do system");
        assert!(
            onde_enchimento < onde_sistema,
            "enchimento veio depois do sistema"
        );
        assert_eq!(mensagens[1]["role"], serde_json::json!("user"));
        assert_eq!(
            mensagens[1]["content"],
            serde_json::json!("escreva um bubble sort em rust")
        );
    }

    #[test]
    fn enchimento_sozinho_vira_system_sem_duplicar() {
        let corpo = corpo_do_pedido(
            &alvo_de_exemplo(),
            &tarefa_de_exemplo(None),
            "só enchimento",
            1,
        );
        let mensagens = corpo["messages"].as_array().cloned().unwrap_or_default();
        assert_eq!(mensagens.len(), 2);
        assert_eq!(mensagens[0]["content"], serde_json::json!("só enchimento"));
    }

    #[test]
    fn sorteio_muda_por_rodada_e_por_repeticao() {
        let mut alvo = alvo_de_exemplo();
        assert_eq!(alvo.semente_da_rodada(1), alvo.semente_da_rodada(2));
        alvo.temperatura = 1.0;
        let da_sete = [alvo.semente_da_rodada(1), alvo.semente_da_rodada(2)];
        alvo.semente = 8;
        assert_ne!(da_sete[0], da_sete[1]);
        assert!(!da_sete.contains(&alvo.semente_da_rodada(1)));
    }

    #[test]
    fn medida_antiga_continua_lida() {
        let nova = sem_sucesso(
            &alvo_de_exemplo(),
            &crate::corpus::ler_corpus(include_str!("../corpus/dourado-pt.jsonl")).unwrap()[0],
            0,
            1,
            false,
            "x",
        );
        let mut valor = serde_json::to_value(nova).unwrap();
        let objeto = valor.as_object_mut().unwrap();
        objeto.remove("temperatura");
        objeto.remove("semente");
        let lida: Medida = serde_json::from_value(valor).unwrap();
        assert_eq!((lida.temperatura, lida.semente), (0.0, 7));
    }
}
