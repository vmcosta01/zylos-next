//! Ditado do chat (F97): o som do microfone vira texto nesta máquina, enquanto a pessoa fala.
//!
//! `POST /api/v1/ouvir` abre uma escuta e `POST /api/v1/ouvir/:id` leva um pedaço de som e
//! volta com o que já foi entendido. É HTTP comum porque o app do celular chega ao PC por uma
//! ponte que só leva pedidos HTTP. O que a pessoa diz não vai para log.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use base64::Engine;
use serde::Deserialize;
use serde_json::json;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};
use zylos_fala::{pcm16, AoVivo, Aviso, TAXA};

use crate::execucoes_api::ExecucoesState;
use crate::identidade::Identidade;

/// Cada escuta ocupa um pedaço do processador; mais que isto deixaria todas lentas.
const MAX_ESCUTAS: usize = 4;
/// Maior som num pedido só.
const MAX_AMOSTRAS: usize = TAXA as usize * 10;
/// Sem pedido por este tempo, a tela fechou.
const ABANDONADA: Duration = Duration::from_secs(30);
const ESPERA_FIM: Duration = Duration::from_secs(10);

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/ouvir", post(abrir))
        .route("/ouvir/:id", post(continuar))
}

struct Escuta {
    tenant: String,
    dono: String,
    ao_vivo: AoVivo,
    /// Fora da trava geral, para um pedido esperar o fim sem parar os outros.
    avisos: Arc<tokio::sync::Mutex<UnboundedReceiver<Aviso>>>,
    ultimo: Instant,
}

impl Escuta {
    fn e_de(&self, quem: &Identidade) -> bool {
        self.tenant == quem.tenant && self.dono == quem.dono
    }
}

static ESCUTAS: Mutex<Option<HashMap<String, Escuta>>> = Mutex::new(None);

fn com_escutas<T>(f: impl FnOnce(&mut HashMap<String, Escuta>) -> T) -> T {
    let mut trava: MutexGuard<_> = ESCUTAS.lock().unwrap_or_else(PoisonError::into_inner);
    f(trava.get_or_insert_with(HashMap::new))
}

struct Falha(StatusCode, String);

impl IntoResponse for Falha {
    fn into_response(self) -> Response {
        (self.0, Json(json!({ "error": self.1 }))).into_response()
    }
}

fn erro(status: StatusCode, mensagem: impl Into<String>) -> Falha {
    Falha(status, mensagem.into())
}

#[derive(Deserialize, Default)]
struct Abertura {
    /// Conversa por voz (F102): avisa também quando há voz no microfone.
    #[serde(default)]
    conversa: bool,
}

async fn abrir(quem: Identidade, corpo: Option<Json<Abertura>>) -> Response {
    let motor = match crate::fala_local::motor().await {
        Ok(m) => m,
        Err(e) => return erro(StatusCode::SERVICE_UNAVAILABLE, e.to_string()).into_response(),
    };
    let conversa = corpo.is_some_and(|Json(a)| a.conversa);
    let id = uuid::Uuid::new_v4().to_string();
    let aberta = com_escutas(|escutas| {
        // A pessoa que recarregou a tela começa outra: a dela, velha, sai.
        escutas.retain(|_, e| e.ultimo.elapsed() < ABANDONADA && !e.e_de(&quem));
        if escutas.len() >= MAX_ESCUTAS {
            return Err(erro(
                StatusCode::TOO_MANY_REQUESTS,
                "já há gente demais ditando agora; tente daqui a pouco",
            ));
        }
        let (tx, rx) = unbounded_channel();
        let ao_vivo = if conversa {
            AoVivo::conversar(motor, move |a| tx.send(a).is_ok())
        } else {
            AoVivo::abrir(motor, move |a| tx.send(a).is_ok())
        }
        .map_err(|e| erro(StatusCode::SERVICE_UNAVAILABLE, e.to_string()))?;
        let escuta = Escuta {
            tenant: quem.tenant,
            dono: quem.dono,
            ao_vivo,
            avisos: Arc::new(tokio::sync::Mutex::new(rx)),
            ultimo: Instant::now(),
        };
        escutas.insert(id.clone(), escuta);
        Ok(())
    });
    if let Err(r) = aberta {
        return r.into_response();
    }
    tokio::spawn(vigiar(id.clone()));
    Json(json!({ "id": id })).into_response()
}

/// Encerra a escuta que a tela abandonou.
async fn vigiar(id: String) {
    let mut espera = ABANDONADA;
    loop {
        tokio::time::sleep(espera).await;
        let falta = com_escutas(|escutas| {
            let falta = ABANDONADA.checked_sub(escutas.get(&id)?.ultimo.elapsed());
            if falta.is_none() {
                escutas.remove(&id);
            }
            falta
        });
        match falta {
            Some(f) => espera = f.max(Duration::from_secs(1)),
            None => return,
        }
    }
}

#[derive(Deserialize)]
struct Pedaco {
    /// PCM de 16 bits, 16 kHz, mono, em base64.
    audio: String,
    #[serde(default)]
    fim: bool,
}

async fn continuar(quem: Identidade, Path(id): Path<String>, Json(p): Json<Pedaco>) -> Response {
    let pcm = match amostras(&p.audio) {
        Ok(a) => a,
        Err(e) => return erro(StatusCode::BAD_REQUEST, e).into_response(),
    };
    let avisos = com_escutas(|escutas| {
        let escuta = escutas
            .get_mut(&id)
            .filter(|e| e.e_de(&quem))
            .ok_or_else(|| erro(StatusCode::NOT_FOUND, "este ditado já terminou"))?;
        escuta.ultimo = Instant::now();
        if !pcm.is_empty() && !escuta.ao_vivo.empurrar(pcm) {
            return Err(erro(
                StatusCode::SERVICE_UNAVAILABLE,
                "o computador não está dando conta de transcrever agora",
            ));
        }
        let avisos = escuta.avisos.clone();
        if p.fim {
            // Soltar a escuta faz o motor mandar os finais e o `Fim`.
            escutas.remove(&id);
        }
        Ok(avisos)
    });
    let avisos = match avisos {
        Ok(a) => a,
        Err(r) => return r.into_response(),
    };
    let mut fila = avisos.lock().await;
    let mut prontos = Vec::new();
    if p.fim {
        let ate_o_fim = async {
            while let Some(a) = fila.recv().await {
                prontos.push(a);
            }
        };
        if tokio::time::timeout(ESPERA_FIM, ate_o_fim).await.is_err() {
            prontos.push(Aviso::Erro {
                mensagem: "o final do ditado demorou demais e pode estar faltando".into(),
            });
        }
    } else {
        while let Ok(a) = fila.try_recv() {
            prontos.push(a);
        }
    }
    Json(json!({ "avisos": enxugar(prontos), "fim": p.fim })).into_response()
}

fn amostras(audio: &str) -> Result<Vec<i16>, &'static str> {
    // Recusa antes de decodificar: 4 letras de base64 levam 3 bytes.
    if audio.len() / 4 * 3 > MAX_AMOSTRAS * 2 + 3 {
        return Err("mande no máximo 10 segundos de som por vez");
    }
    base64::engine::general_purpose::STANDARD
        .decode(audio)
        .map(|b| pcm16(&b))
        .map_err(|_| "o som não veio em base64")
}

/// Só o último provisório ainda vale: os anteriores já foram trocados por ele ou por um final.
/// O aviso de voz não troca texto nenhum.
fn enxugar(mut avisos: Vec<Aviso>) -> Vec<Aviso> {
    let ultimo = avisos
        .iter()
        .rposition(|a| !matches!(a, Aviso::Voz { .. }))
        .unwrap_or(0);
    let mut i = 0;
    avisos.retain(|a| {
        i += 1;
        i > ultimo || !matches!(a, Aviso::Provisorio { .. })
    });
    avisos
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provisorio_vencido_nao_volta() {
        let p = |t: &str| Aviso::Provisorio { texto: t.into() };
        let f = |t: &str| Aviso::Final {
            texto: t.into(),
            duvidoso: false,
        };
        let v = |falando: bool| Aviso::Voz { falando };
        assert_eq!(
            enxugar(vec![
                p("bom"),
                p("bom di"),
                f("Bom dia."),
                p("tu"),
                p("tudo")
            ]),
            vec![f("Bom dia."), p("tudo")]
        );
        assert_eq!(enxugar(vec![p("a"), f("A.")]), vec![f("A.")]);
        assert!(enxugar(Vec::new()).is_empty());
        assert_eq!(
            enxugar(vec![p("bom"), v(true), p("bom di"), v(false), p("tudo")]),
            vec![v(true), v(false), p("tudo")]
        );
        assert_eq!(
            enxugar(vec![p("bom"), v(true), f("Bom.")]),
            vec![v(true), f("Bom.")]
        );
    }

    #[test]
    fn som_grande_ou_estragado_e_recusado() {
        let b64 = |n: usize| base64::engine::general_purpose::STANDARD.encode(vec![0u8; n]);
        assert_eq!(amostras(&b64(4)).map(|a| a.len()), Ok(2));
        assert_eq!(
            amostras(&b64(MAX_AMOSTRAS * 2)).map(|a| a.len()),
            Ok(MAX_AMOSTRAS)
        );
        assert!(amostras(&b64(MAX_AMOSTRAS * 2 + 60)).is_err());
        assert!(amostras("não é base64").is_err());
    }
}
