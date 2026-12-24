//! Trabalho em andamento no gateway (79.8): o que está rodando ou pendente, para não
//! derrubar o motor no meio de uma execução.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Runtime};

use crate::estado::AppState;
use crate::gateway::Fase;

/// Uma execução em andamento, resumida para a pessoa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Trabalho {
    pub bot: String,
    pub tarefa: String,
}

impl Trabalho {
    fn novo(bot: String, tarefa: String) -> Self {
        // 80 caracteres por char: a frase cabe na tela e no diálogo.
        let tarefa: String = tarefa.chars().take(80).collect();
        Self { bot, tarefa }
    }
}

/// O que se sabe do andamento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Leitura {
    Livre,
    Ativos(Vec<Trabalho>),
    NaoSei(String),
}

/// Lê `{"execucoes":[{"bot","tarefa","estado",...}]}` e fica só com `rodando` ou `pendente`.
pub fn do_json(v: &serde_json::Value) -> Vec<Trabalho> {
    let mut saida = Vec::new();
    let Some(lista) = v.get("execucoes").and_then(|e| e.as_array()) else {
        return saida;
    };
    for item in lista {
        if !matches!(
            item.get("estado").and_then(|e| e.as_str()),
            Some("rodando") | Some("pendente")
        ) {
            continue;
        }
        let bot = item
            .get("bot")
            .and_then(|b| b.as_str())
            .unwrap_or("")
            .to_string();
        let tarefa = item
            .get("tarefa")
            .and_then(|t| t.as_str())
            .unwrap_or("")
            .to_string();
        saida.push(Trabalho::novo(bot, tarefa));
    }
    saida
}

/// GET com prazo de 5 s; erro de rede, HTTP ruim ou JSON ruim devolve um motivo curto.
async fn buscar(
    http: &reqwest::Client,
    base: &str,
    token: Option<&str>,
    estado: &str,
) -> Result<Vec<Trabalho>, String> {
    let mut req = http
        .get(format!(
            "{}/api/v1/execucoes?estado={estado}&limite=200",
            base.trim_end_matches('/')
        ))
        .timeout(Duration::from_secs(5));
    if let Some(t) = token {
        req = req.bearer_auth(t);
    }
    let resp = match req.send().await {
        Ok(r) => r,
        Err(_) => return Err("sem resposta do gateway".into()),
    };
    if !resp.status().is_success() {
        return Err(format!("gateway respondeu {}", resp.status().as_u16()));
    }
    match resp.json::<serde_json::Value>().await {
        Ok(v) => Ok(do_json(&v)),
        Err(_) => Err("resposta sem formato esperado".into()),
    }
}

/// Lê os dois estados e junta; se um falhar, o que se sabe vale menos que o `NaoSei`.
pub async fn ler(http: &reqwest::Client, base: &str, token: Option<&str>) -> Leitura {
    let rodando = buscar(http, base, token, "rodando").await;
    let pendente = buscar(http, base, token, "pendente").await;
    match (rodando, pendente) {
        (Ok(mut todos), Ok(b)) => {
            todos.extend(b);
            if todos.is_empty() {
                Leitura::Livre
            } else {
                Leitura::Ativos(todos)
            }
        }
        (Err(m), _) | (_, Err(m)) => Leitura::NaoSei(m),
    }
}

/// Lê o andamento pelo estado do app: gateway não embutido ou ainda não pronto é `Livre`.
pub async fn do_app(st: &AppState) -> Leitura {
    let situacao = st.gateway.situacao();
    if !situacao.embutido || situacao.fase != Fase::Pronto {
        return Leitura::Livre;
    }
    ler(&st.http, &st.gateway.url(), st.gateway.token()).await
}

/// O que a pessoa escolheu quando há trabalho em andamento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Escolha {
    #[default]
    Perguntar,
    Esperar,
    MesmoAssim,
}

/// O que fazer com a leitura.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decisao {
    Seguir,
    Perguntar(Vec<Trabalho>),
    Esperar,
}

pub fn decidir(l: &Leitura, e: Escolha) -> Decisao {
    match (l, e) {
        (Leitura::Livre, _) | (_, Escolha::MesmoAssim) => Decisao::Seguir,
        (Leitura::Ativos(t), Escolha::Perguntar) => Decisao::Perguntar(t.clone()),
        (Leitura::Ativos(_), Escolha::Esperar) => Decisao::Esperar,
        (Leitura::NaoSei(_), Escolha::Perguntar) => Decisao::Perguntar(Vec::new()),
        (Leitura::NaoSei(_), Escolha::Esperar) => Decisao::Esperar,
    }
}

/// Frase para a pessoa: no máximo 3 trabalhos, depois "e mais N".
pub fn frase(t: &[Trabalho]) -> String {
    if t.is_empty() {
        return "Não consegui conferir se há trabalho em andamento.".into();
    }
    let mut texto = if t.len() == 1 {
        "1 trabalho em andamento: ".to_string()
    } else {
        format!("{} trabalhos em andamento: ", t.len())
    };
    for (i, trabalho) in t.iter().take(3).enumerate() {
        if i > 0 {
            texto.push_str("; ");
        }
        texto.push_str(&format!("{} — {}", trabalho.bot, trabalho.tarefa));
    }
    if t.len() > 3 {
        texto.push_str(&format!("; e mais {}", t.len() - 3));
    }
    texto.push('.');
    texto
}

/// A saída já foi decidida (restart, `app.exit` ou o código de reinício do Tauri).
pub static SAIDA_DECIDIDA: AtomicBool = AtomicBool::new(false);

/// Uma pergunta por vez: a segunda chamada enquanto a primeira roda não abre outro diálogo.
static PERGUNTA_ABERTA: AtomicBool = AtomicBool::new(false);

/// A espera pela saída está rodando: só "Continuar no Zylos" a desliga.
static ESPERANDO_SAIDA: AtomicBool = AtomicBool::new(false);

/// Pergunta e sai, se a pessoa escolher. Roda numa tarefa assíncrona, uma por vez.
pub fn perguntar_e_sair<R: Runtime>(app: AppHandle<R>, code: i32) {
    if PERGUNTA_ABERTA.swap(true, Ordering::SeqCst) {
        return;
    }
    tauri::async_runtime::spawn(async move {
        let resultado = perguntar_e_sair_dentro(app.clone(), code).await;
        if resultado.is_err() {
            sair(app, code);
        }
        PERGUNTA_ABERTA.store(false, Ordering::SeqCst);
    });
}

fn sair<R: Runtime>(app: AppHandle<R>, code: i32) {
    SAIDA_DECIDIDA.store(true, Ordering::SeqCst);
    app.exit(code);
}

async fn perguntar_e_sair_dentro<R: Runtime>(app: AppHandle<R>, code: i32) -> Result<(), String> {
    let st = app
        .try_state::<AppState>()
        .ok_or("app ainda abrindo")?
        .inner()
        .clone();
    let leitura = do_app(&st).await;
    match decidir(&leitura, Escolha::Perguntar) {
        Decisao::Seguir => {
            sair(app, code);
            Ok(())
        }
        Decisao::Perguntar(trabalhos) => {
            let resposta = dialogo(&app, &frase(&trabalhos)).await;
            match resposta {
                Resposta::Esperar => {
                    esperar_e_sair(app, code);
                    Ok(())
                }

                Resposta::Sair => {
                    sair(app, code);
                    Ok(())
                }
                Resposta::Ficar => {
                    ESPERANDO_SAIDA.store(false, Ordering::SeqCst);
                    crate::bandeja::dica(&app, "Zylos");
                    Ok(())
                }
            }
        }
        Decisao::Esperar => {
            esperar_e_sair(app, code);
            Ok(())
        }
    }
}

/// Repete a leitura a cada 5 s, em segundo plano, e sai quando ficar `Livre`. Um pedido novo
/// de sair pergunta de novo sem parar esta espera.
fn esperar_e_sair<R: Runtime>(app: AppHandle<R>, code: i32) {
    if ESPERANDO_SAIDA.swap(true, Ordering::SeqCst) {
        return;
    }
    crate::bandeja::dica(&app, "Zylos sai quando os trabalhos terminarem");
    tauri::async_runtime::spawn(async move {
        while ESPERANDO_SAIDA.load(Ordering::SeqCst) {
            let Some(st) = app.try_state::<AppState>().map(|s| s.inner().clone()) else {
                return;
            };
            if do_app(&st).await == Leitura::Livre {
                return sair(app, code);
            }
            tokio::time::sleep(Duration::from_secs(5)).await;
        }
    });
}

enum Resposta {
    Esperar,
    Sair,
    Ficar,
}

const ESPERAR: &str = "Esperar terminar";
const SAIR: &str = "Sair assim mesmo";

/// Diálogo nativo: "Esperar terminar", "Sair assim mesmo" ou "Continuar no Zylos".
async fn dialogo<R: Runtime>(app: &AppHandle<R>, texto: &str) -> Resposta {
    use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
    let texto = texto.to_string();
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let resultado = app
            .dialog()
            .message(texto)
            .title("Zylos")
            .kind(MessageDialogKind::Info)
            .buttons(MessageDialogButtons::YesNoCancelCustom(
                ESPERAR.into(),
                SAIR.into(),
                "Continuar no Zylos".into(),
            ))
            .blocking_show_with_result();
        match resultado {
            tauri_plugin_dialog::MessageDialogResult::Yes => Resposta::Esperar,
            tauri_plugin_dialog::MessageDialogResult::No => Resposta::Sair,
            tauri_plugin_dialog::MessageDialogResult::Custom(s) if s == ESPERAR => {
                Resposta::Esperar
            }
            tauri_plugin_dialog::MessageDialogResult::Custom(s) if s == SAIR => Resposta::Sair,
            _ => Resposta::Ficar,
        }
    })
    .await
    .unwrap_or(Resposta::Ficar)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn do_json_fica_so_com_rodando_e_pendente() {
        let v = json!({
        "execucoes": [
           {"bot": "a", "tarefa": "fazendo", "estado": "rodando"},
         {"bot": "b", "tarefa": "esperando pessoa", "estado": "aguardando"},
         {"bot": "c", "tarefa": "na fila", "estado": "pendente"},
        {"bot": "d", "tarefa": "acabou", "estado": "concluida"},
          {"bot": "e", "tarefa": "sem estado"}
         ]
        });
        assert_eq!(
            do_json(&v),
            vec![
                Trabalho {
                    bot: "a".into(),
                    tarefa: "fazendo".into()
                },
                Trabalho {
                    bot: "c".into(),
                    tarefa: "na fila".into()
                },
            ]
        );
    }

    #[test]
    fn do_json_sem_lista_e_vazio() {
        assert!(do_json(&json!({})).is_empty());
        assert!(do_json(&json!({"execucoes": "não"} )).is_empty());
    }

    #[test]
    fn tarefa_e_cortada_em_80_caracteres() {
        let v = json!({
         "execucoes": [{"bot": "a", "tarefa": "é".repeat(100), "estado": "rodando"}]
        });
        let t = do_json(&v);
        assert_eq!(t.len(), 1);
        assert_eq!(t[0].tarefa.chars().count(), 80);
    }

    #[test]
    fn decidir_todas_as_combinacoes() {
        let t = vec![Trabalho {
            bot: "a".into(),
            tarefa: "x".into(),
        }];
        assert_eq!(
            decidir(&Leitura::Livre, Escolha::Perguntar),
            Decisao::Seguir
        );
        assert_eq!(decidir(&Leitura::Livre, Escolha::Esperar), Decisao::Seguir);
        assert_eq!(
            decidir(&Leitura::Livre, Escolha::MesmoAssim),
            Decisao::Seguir
        );
        assert_eq!(
            decidir(&Leitura::Ativos(t.clone()), Escolha::Perguntar),
            Decisao::Perguntar(t.clone())
        );
        assert_eq!(
            decidir(&Leitura::Ativos(t.clone()), Escolha::Esperar),
            Decisao::Esperar
        );
        assert_eq!(
            decidir(&Leitura::Ativos(t.clone()), Escolha::MesmoAssim),
            Decisao::Seguir
        );
        assert_eq!(
            decidir(&Leitura::NaoSei("x".into()), Escolha::Perguntar),
            Decisao::Perguntar(Vec::new())
        );
        assert_eq!(
            decidir(&Leitura::NaoSei("x".into()), Escolha::Esperar),
            Decisao::Esperar
        );
        assert_eq!(
            decidir(&Leitura::NaoSei("x".into()), Escolha::MesmoAssim),
            Decisao::Seguir
        );
    }

    #[test]
    fn frase_lista_no_maximo_tres() {
        let t: Vec<Trabalho> = (0..5)
            .map(|i| Trabalho {
                bot: format!("bot{i}"),
                tarefa: format!("tarefa{i}"),
            })
            .collect();
        assert_eq!(
            frase(&t),
            "5 trabalhos em andamento: bot0 — tarefa0; bot1 — tarefa1; bot2 — tarefa2; e mais 2."
        );
        assert_eq!(frase(&t[..1]), "1 trabalho em andamento: bot0 — tarefa0.");
        assert_eq!(
            frase(&[]),
            "Não consegui conferir se há trabalho em andamento."
        );
    }

    #[tokio::test]
    async fn ler_junta_rodando_e_pendente() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            for _ in 0..2 {
                let (mut sock, _) = listener.accept().await.unwrap();
                let mut buf = Vec::new();
                let mut chunk = [0u8; 1024];
                loop {
                    let n = sock.read(&mut chunk).await.unwrap();
                    if n == 0 {
                        break;
                    }
                    buf.extend_from_slice(&chunk[..n]);
                    if buf.ends_with(b"\r\n\r\n") {
                        break;
                    }
                }
                let corpo = if String::from_utf8_lossy(&buf).contains("estado=rodando") {
                    r#"{"execucoes":[{"bot":"a","tarefa":"fazendo","estado":"rodando"}]}"#
                } else {
                    r#"{"execucoes":[{"bot":"b","tarefa":"na fila","estado":"pendente"}]}"#
                };
                let resp = format!(
   "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
   corpo.len(),
  corpo
 );
                sock.write_all(resp.as_bytes()).await.unwrap();
            }
        });
        let http = reqwest::Client::new();
        let base = format!("http://{addr}");
        assert_eq!(
            ler(&http, &base, None).await,
            Leitura::Ativos(vec![
                Trabalho {
                    bot: "a".into(),
                    tarefa: "fazendo".into()
                },
                Trabalho {
                    bot: "b".into(),
                    tarefa: "na fila".into()
                },
            ])
        );
    }

    #[tokio::test]
    async fn ler_sem_resposta_e_nao_sei() {
        let http = reqwest::Client::new();
        assert!(matches!(
            ler(&http, "http://127.0.0.1:1", None).await,
            Leitura::NaoSei(_)
        ));
    }
}
