//! Vigia o SSE `GET /api/v1/eventos/painel` e avisa o app (em segundo plano).
//! Só nome do bot e id da execução saem daqui: nunca resumo nem pergunta (SEGURANCA I2).

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use futures_util::StreamExt;
use serde_json::Value;
use tokio_util::sync::CancellationToken;

use crate::espera::{Espera, FimCanal};
use crate::pareamento::Vinculo;
use crate::ErroNucleo;

/// O que o app faz com o aviso: notificação, som, o que for.
pub trait Avisador: Send + Sync {
    /// Há um pedido esperando. `bot` já vem saneado (ver `nome_bot`).
    fn aprovacao(&self, bot: &str, id: &str);
    /// O pedido foi resolvido (ou sumiu): tira o aviso.
    fn retirar(&self, id: &str);
    /// Fora do alcance há mais de 5 min seguidos.
    fn fora_do_alcance(&self);
}

/// Limite de um evento SSE: acima disso o evento é descartado.
const MAX_EVENTO: usize = 1024 * 1024;
/// Silêncio no SSE = queda (o gateway manda keep-alive).
const SILENCIO: Duration = Duration::from_secs(60);
/// Fora do alcance por mais de isto, avisa uma vez.
const FORA_DO_ALCANCE: Duration = Duration::from_secs(5 * 60);
/// Prazo para o PC começar a responder.
const PRAZO_ABRIR: Duration = Duration::from_secs(15);
/// Nome do bot: até 60 caracteres.
const MAX_NOME_BOT: usize = 60;

/// Nome do bot seguro para mostrar: até 60 caracteres, sem controles nem bidi.
/// Caracteres de controle e de direção de texto viram espaço (não some: o nome
/// continua reconhecível, mas não pode esconder nada nem virar outro nome).
pub fn nome_bot(bruto: &str) -> String {
    bruto
        .chars()
        .map(|c| if c.is_control() || eh_bidi(c) { ' ' } else { c })
        .take(MAX_NOME_BOT)
        .collect::<String>()
        .trim()
        .to_string()
}

fn eh_bidi(c: char) -> bool {
    matches!(c as u32,
  0x202A..=0x202E | 0x2066..=0x2069 | 0x200E | 0x200F | 0x061C)
}

/// Estado do vigia, guardado entre reconexões.
#[derive(Default)]
struct Estado {
    /// Pendências avisadas e ainda não resolvidas: execução → ferramenta. Uma execução espera
    /// uma ferramenta por vez; ferramenta nova na mesma execução é aviso novo.
    avisadas: HashMap<String, String>,
}

/// Tempos injetáveis para teste: o que o vigia espera e o que conta como queda.
#[derive(Debug, Clone, Copy)]
pub struct Tempos {
    pub espera: Espera,
    pub silencio: Duration,
    pub fora_do_alcance: Duration,
}

impl Default for Tempos {
    fn default() -> Self {
        Self {
            espera: Espera::nova(),
            silencio: SILENCIO,
            fora_do_alcance: FORA_DO_ALCANCE,
        }
    }
}

/// Conecta, lê o SSE e avisa. Só termina quando o app manda parar ou o PC desconecta o
/// aparelho (401 ou `revogado`); queda reconecta sozinha.
pub async fn vigiar(v: Arc<Vinculo>, a: Arc<dyn Avisador>, parar: CancellationToken) -> FimCanal {
    vigiar_com(v, a, parar, Tempos::default()).await
}

async fn vigiar_com(
    v: Arc<Vinculo>,
    a: Arc<dyn Avisador>,
    parar: CancellationToken,
    tempos: Tempos,
) -> FimCanal {
    tokio::select! {
        _ = parar.cancelled() => FimCanal::Parado,
        fim = vigiar_sempre(&v, a.as_ref(), tempos) => fim,
    }
}

async fn vigiar_sempre(v: &Vinculo, a: &dyn Avisador, tempos: Tempos) -> FimCanal {
    let mut estado = Estado::default();
    let mut espera = tempos.espera;
    // Desde quando está fora do alcance, e se já avisou desta vez.
    let mut fora_desde = Instant::now();
    let mut avisou_fora = false;
    loop {
        match conectar(v).await {
            Err(ErroNucleo::Desconectado) => return FimCanal::Desconectado,
            Err(_) => {}
            Ok(resposta) => {
                espera.reiniciar();
                avisou_fora = false;
                if ler(resposta, a, &mut estado, tempos.silencio).await {
                    return FimCanal::Desconectado;
                }
                fora_desde = Instant::now();
            }
        }
        if !avisou_fora && fora_desde.elapsed() >= tempos.fora_do_alcance {
            avisou_fora = true;
            a.fora_do_alcance();
        }
        tokio::time::sleep(espera.proxima()).await;
    }
}

/// Abre o SSE no endereço que responder.
async fn conectar(v: &Vinculo) -> Result<reqwest::Response, ErroNucleo> {
    let (cliente, base) = v.alcancar().await?;
    let pedido = cliente
        .get(format!("{base}/api/v1/eventos/painel"))
        .bearer_auth(&v.token)
        .header("Accept", "text/event-stream")
        .send();
    let resposta = tokio::time::timeout(PRAZO_ABRIR, pedido)
        .await
        .map_err(|_| ErroNucleo::ForaDoAlcance("o PC demorou demais".into()))?
        .map_err(crate::tls::traduzir)?;
    match resposta.status().as_u16() {
        200 => Ok(resposta),
        401 => Err(ErroNucleo::Desconectado),
        s => Err(ErroNucleo::Recusado(format!("o PC respondeu {s}"))),
    }
}

/// Lê até cair ou ficar em silêncio. `true` = o PC desconectou o aparelho.
async fn ler(
    resposta: reqwest::Response,
    a: &dyn Avisador,
    estado: &mut Estado,
    silencio: Duration,
) -> bool {
    let mut bytes = resposta.bytes_stream();
    let mut leitor = LeitorSse::new();
    while let Ok(Some(Ok(pedaco))) = tokio::time::timeout(silencio, bytes.next()).await {
        for evento in leitor.empurrar(&pedaco) {
            if tratar_evento(&evento, a, estado) {
                return true;
            }
        }
    }
    false
}

/// Trata um evento já montado. `true` só em `revogado`.
fn tratar_evento(evento: &Evento, a: &dyn Avisador, estado: &mut Estado) -> bool {
    if evento.tipo == "revogado" {
        return true;
    }
    let Ok(v) = serde_json::from_str::<Value>(&evento.dados) else {
        return false;
    };
    match evento.tipo.as_str() {
        "resumo" => {
            let Some(pendencias) = v["pendencias"].as_array() else {
                return false;
            };
            // O resumo é a foto de agora: o que sumiu foi resolvido.
            estado.avisadas.retain(|id, _| {
                let fica = pendencias.iter().any(|p| p["execucao_id"] == id.as_str());
                if !fica {
                    a.retirar(id);
                }
                fica
            });
            for p in pendencias {
                avisar(p, a, estado);
            }
        }
        "pendencia_criada" => avisar(&v["pendencia"], a, estado),
        "pendencia_resolvida" => {
            if let Some(id) = v["execucao_id"].as_str() {
                estado.avisadas.remove(id);
                a.retirar(id);
            }
        }
        _ => {}
    }
    false
}

/// Avisa uma vez por par execução e ferramenta.
fn avisar(p: &Value, a: &dyn Avisador, estado: &mut Estado) {
    let (Some(id), Some(ferramenta)) = (p["execucao_id"].as_str(), p["ferramenta"].as_str()) else {
        return;
    };
    let antes = estado.avisadas.insert(id.into(), ferramenta.into());
    if antes.as_deref() != Some(ferramenta) {
        a.aprovacao(&nome_bot(p["bot"].as_str().unwrap_or_default()), id);
    }
}

/// Um evento SSE montado: tipo (padrão `message`) e dados juntados com `\n`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evento {
    pub tipo: String,
    pub dados: String,
}

/// Leitor SSE próprio: aceita pedaços partidos em qualquer byte, `\r\n`,
/// comentários (`:`) e descarta evento acima de 1 MB.
pub struct LeitorSse {
    tipo: Option<String>,
    dados: Vec<String>,
    tamanho: usize,
    /// Linha parcial ainda sem `\n`.
    resto: Vec<u8>,
    /// O evento atual passou do limite: ignora até a linha em branco.
    grande: bool,
}

impl LeitorSse {
    pub fn new() -> Self {
        Self {
            tipo: None,
            dados: Vec::new(),
            tamanho: 0,
            resto: Vec::new(),
            grande: false,
        }
    }

    /// Empurra um pedaço e devolve os eventos completos que ele fechou.
    pub fn empurrar(&mut self, pedaco: &[u8]) -> Vec<Evento> {
        let mut eventos = Vec::new();
        self.resto.extend_from_slice(pedaco);
        while let Some(pos) = self.resto.iter().position(|&b| b == b'\n') {
            let mut linha = self.resto.drain(..=pos).collect::<Vec<u8>>();
            linha.pop(); // o `\n`
            if linha.last() == Some(&b'\r') {
                linha.pop();
            }
            if let Some(e) = self.linha(&linha) {
                eventos.push(e);
            }
        }
        // Linha sem fim: não guarda mais que o limite.
        if self.resto.len() > MAX_EVENTO {
            self.resto.clear();
            self.descartar();
        }
        eventos
    }

    fn descartar(&mut self) {
        self.tipo = None;
        self.dados.clear();
        self.tamanho = 0;
        self.grande = true;
    }

    fn linha(&mut self, linha: &[u8]) -> Option<Evento> {
        if linha.is_empty() {
            return self.fechar();
        }
        if self.grande || linha.first() == Some(&b':') {
            return None; // descartado, comentário ou keep-alive
        }
        let texto = String::from_utf8_lossy(linha);
        let (campo, valor) = match texto.split_once(':') {
            Some((c, v)) => (c, v.strip_prefix(' ').unwrap_or(v)),
            None => (texto.as_ref(), ""),
        };
        match campo {
            "event" => self.tipo = Some(valor.to_string()),
            "data" => {
                self.tamanho += valor.len();
                if self.tamanho > MAX_EVENTO {
                    self.descartar();
                } else {
                    self.dados.push(valor.to_string());
                }
            }
            _ => {}
        }
        None
    }

    fn fechar(&mut self) -> Option<Evento> {
        self.grande = false;
        if self.dados.is_empty() && self.tipo.is_none() {
            return None;
        }
        let evento = Evento {
            tipo: self.tipo.take().unwrap_or_else(|| "message".to_string()),
            dados: self.dados.join("\n"),
        };
        self.dados.clear();
        self.tamanho = 0;
        Some(evento)
    }
}

impl Default for LeitorSse {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::Mutex as StdMutex;

    #[derive(Default)]
    struct AvisadorFalso {
        aprovacoes: StdMutex<Vec<(String, String)>>,
        retiradas: StdMutex<Vec<String>>,
        fora: StdMutex<u32>,
    }

    impl Avisador for AvisadorFalso {
        fn aprovacao(&self, bot: &str, id: &str) {
            self.aprovacoes
                .lock()
                .unwrap()
                .push((bot.to_string(), id.to_string()));
        }
        fn retirar(&self, id: &str) {
            self.retiradas.lock().unwrap().push(id.to_string());
        }
        fn fora_do_alcance(&self) {
            *self.fora.lock().unwrap() += 1;
        }
    }

    fn evento_resumo(pendencias: &str) -> Evento {
        Evento {
            tipo: "resumo".to_string(),
            dados: format!(r#"{{"tipo":"resumo","pendencias":{pendencias},"trabalhando":0}}"#),
        }
    }

    fn evento_criada(execucao: &str, ferramenta: &str, bot: &str) -> Evento {
        Evento {
            tipo: "pendencia_criada".to_string(),
            dados: format!(
                r#"{{"tipo":"pendencia_criada","pendencia":{{"execucao_id":"{execucao}","bot":"{bot}","ferramenta":"{ferramenta}","tipo":"aprovacao","alto_risco":false,"resumo":"segredo","pergunta":null,"pedido":null}}}}"#
            ),
        }
    }

    #[test]
    fn leitor_partido_byte_a_byte() {
        let texto = "event: pendencia_criada\r\ndata: {\"tipo\":\"pendencia_criada\"}\r\n\r\n";
        let mut l = LeitorSse::new();
        let mut achados = Vec::new();
        for b in texto.bytes() {
            achados.extend(l.empurrar(&[b]));
        }
        assert_eq!(achados.len(), 1);
        assert_eq!(achados[0].tipo, "pendencia_criada");
        assert_eq!(achados[0].dados, r#"{"tipo":"pendencia_criada"}"#);
    }

    #[test]
    fn leitor_comentario_e_sem_tipo() {
        let mut l = LeitorSse::new();
        let ev = l.empurrar(b": keep-alive\ndata: oi\n\n");
        assert_eq!(ev.len(), 1);
        assert_eq!(ev[0].tipo, "message");
        assert_eq!(ev[0].dados, "oi");
    }

    #[test]
    fn leitor_descarta_acima_de_1mb() {
        let mut l = LeitorSse::new();
        let grande = "x".repeat(MAX_EVENTO + 1);
        let ev = l.empurrar(format!("data: {grande}\n\n").as_bytes());
        assert!(ev.is_empty());
    }

    #[test]
    fn nome_bot_corta_e_limpa() {
        assert_eq!(nome_bot("bot\u{202E}mal\u{1}"), "bot mal");
        assert_eq!(nome_bot(&"a".repeat(70)).len(), 60);
        assert_eq!(nome_bot(" bot "), "bot");
    }

    #[test]
    fn mesma_pendencia_no_resumo_e_na_criada_avisa_uma_vez() {
        let a = AvisadorFalso::default();
        let mut estado = Estado::default();
        let resumo = evento_resumo(
            r#"[{"execucao_id":"e1","bot":"bot","ferramenta":"ler","tipo":"aprovacao","alto_risco":false,"resumo":"x","pergunta":null,"pedido":null}]"#,
        );
        tratar_evento(&resumo, &a, &mut estado);
        tratar_evento(&evento_criada("e1", "ler", "bot"), &a, &mut estado);
        assert_eq!(a.aprovacoes.lock().unwrap().len(), 1);
    }

    #[test]
    fn resolvida_retira() {
        let a = AvisadorFalso::default();
        let mut estado = Estado::default();
        tratar_evento(&evento_criada("e1", "ler", "bot"), &a, &mut estado);
        let resolvida = Evento {
            tipo: "pendencia_resolvida".to_string(),
            dados: r#"{"tipo":"pendencia_resolvida","execucao_id":"e1","bot":"bot"}"#.to_string(),
        };
        tratar_evento(&resolvida, &a, &mut estado);
        assert_eq!(*a.retiradas.lock().unwrap(), vec!["e1".to_string()]);
    }

    #[test]
    fn reconexao_com_pendencia_nova_avisa() {
        let a = AvisadorFalso::default();
        let mut estado = Estado::default();
        tratar_evento(&evento_criada("e1", "ler", "bot"), &a, &mut estado);
        tratar_evento(&evento_criada("e2", "escrever", "bot"), &a, &mut estado);
        assert_eq!(a.aprovacoes.lock().unwrap().len(), 2);
    }

    #[test]
    fn revogado_encerra() {
        let a = AvisadorFalso::default();
        let mut estado = Estado::default();
        let fim = tratar_evento(
            &Evento {
                tipo: "revogado".to_string(),
                dados: "{}".to_string(),
            },
            &a,
            &mut estado,
        );
        assert!(fim);
    }

    #[test]
    fn resumo_sem_pendencia_retira_o_que_sumiu() {
        let a = AvisadorFalso::default();
        let mut estado = Estado::default();
        tratar_evento(&evento_criada("e1", "ler", "bot"), &a, &mut estado);
        tratar_evento(&evento_resumo("[]"), &a, &mut estado);
        assert_eq!(*a.retiradas.lock().unwrap(), vec!["e1".to_string()]);
    }

    #[test]
    fn leitor_volta_depois_do_evento_grande() {
        let mut l = LeitorSse::new();
        // Sem quebra de linha nenhuma: a memória não cresce sem fim.
        for _ in 0..3 {
            assert!(l.empurrar(&vec![b'x'; MAX_EVENTO]).is_empty());
        }
        assert!(l.resto.len() <= MAX_EVENTO);
        assert!(l.empurrar(b"\ndata: resto\n\n").is_empty());
        assert_eq!(l.empurrar(b"data: novo\n\n")[0].dados, "novo");
    }

    fn tempos_curtos() -> Tempos {
        Tempos {
            espera: Espera::de(Duration::from_millis(10)),
            silencio: Duration::from_millis(300),
            fora_do_alcance: Duration::from_millis(50),
        }
    }

    /// PC que atende `/celular/eu` e manda `corpo` no SSE.
    async fn pc(corpo: &'static str) -> Arc<Vinculo> {
        use axum::{routing::get, Router};
        let app = Router::new()
            .route("/api/v1/celular/eu", get(|| async { "{}" }))
            .route("/api/v1/eventos/painel", get(move || async move { corpo }));
        let (addr, impressao) = crate::teste::pc_tls(app).await;
        Arc::new(Vinculo::de_teste(addr, impressao))
    }

    #[tokio::test]
    async fn le_pela_rede_e_termina_no_revogado() {
        let v = pc("event: pendencia_criada\ndata: {\"pendencia\":{\"execucao_id\":\"e1\",\"bot\":\"b\",\"ferramenta\":\"f\"}}\n\nevent: revogado\ndata: {}\n\n").await;
        let a = Arc::new(AvisadorFalso::default());
        let fim = vigiar_com(v, a.clone(), CancellationToken::new(), tempos_curtos()).await;
        assert_eq!(fim, FimCanal::Desconectado);
        assert_eq!(a.aprovacoes.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn queda_reconecta_sem_avisar_de_novo_e_parar_encerra() {
        let v = pc("event: pendencia_criada\ndata: {\"pendencia\":{\"execucao_id\":\"e1\",\"bot\":\"b\",\"ferramenta\":\"f\"}}\n\n").await;
        let a = Arc::new(AvisadorFalso::default());
        let parar = CancellationToken::new();
        let tarefa = tokio::spawn(vigiar_com(v, a.clone(), parar.clone(), tempos_curtos()));
        tokio::time::sleep(Duration::from_millis(400)).await;
        parar.cancel();
        assert_eq!(tarefa.await.unwrap(), FimCanal::Parado);
        assert_eq!(a.aprovacoes.lock().unwrap().len(), 1);
        assert_eq!(*a.fora.lock().unwrap(), 0);
    }

    #[tokio::test]
    async fn fora_do_alcance_avisa_uma_vez() {
        let v = Arc::new(Vinculo::de_teste(
            "127.0.0.1:9".parse().unwrap(),
            "a".repeat(64),
        ));
        let a = Arc::new(AvisadorFalso::default());
        let parar = CancellationToken::new();
        let tarefa = tokio::spawn(vigiar_com(v, a.clone(), parar.clone(), tempos_curtos()));
        tokio::time::sleep(Duration::from_millis(700)).await;
        parar.cancel();
        tarefa.await.unwrap();
        assert_eq!(*a.fora.lock().unwrap(), 1);
    }
}
