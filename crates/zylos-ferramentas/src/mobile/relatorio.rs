//! Vários aparelhos ao mesmo tempo, vídeo e relatório em HTML (F25.1g).
//!
//! - [`rodar_em_paralelo`]: os fluxos repartidos entre os aparelhos (cada um pega o próximo da
//!   fila) ou todos os fluxos em cada aparelho ([`Distribuicao::EmCada`], a matriz de aparelhos).
//! - [`Gravacao`]: o `screenrecord` do Android grava a tela durante o fluxo, em pedaços de até
//!   170 s (o limite dele é 180 s), que vêm para a pasta do fluxo como `video-N.mp4`.
//! - [`html`]: o relatório com cada fluxo, o aparelho, os passos com o tempo de cada um (o tempo
//!   é um link para o vídeo naquele ponto), os erros, as capturas e o vídeo. HTML e CSS puros.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use serde::Serialize;
use tokio::sync::Mutex;

use super::{rodar_fluxo, Dispositivo, Fluxo, Relatorio};
use crate::Cancelamento;

/// Duração de cada pedaço de vídeo (o `screenrecord` para sozinho em 180 s).
pub const PEDACO_VIDEO_S: u64 = 170;

/// Como repartir os fluxos entre os aparelhos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Distribuicao {
    /// Cada fluxo roda uma vez, no primeiro aparelho livre.
    Dividir,
    /// Cada fluxo roda em todos os aparelhos.
    EmCada,
}

/// Um fluxo para rodar, com o nome que vai no relatório.
#[derive(Debug, Clone)]
pub struct Trabalho {
    pub nome: String,
    pub fluxo: Fluxo,
}

/// O resultado de um fluxo num aparelho.
#[derive(Debug, Clone, Serialize)]
pub struct Execucao {
    pub fluxo: String,
    pub dispositivo: String,
    /// Pasta das capturas e vídeos, relativa à pasta de saída.
    pub pasta: String,
    pub relatorio: Relatorio,
    /// Vídeos, relativos a `pasta`.
    pub videos: Vec<String>,
}

/// Grava a tela do aparelho até [`Gravacao::terminar`].
pub struct Gravacao {
    parar: Cancelamento,
    tarefa: tokio::task::JoinHandle<Vec<String>>,
}

impl Gravacao {
    pub fn iniciar(d: &Dispositivo, pasta: PathBuf) -> Gravacao {
        let parar = Cancelamento::new();
        let p2 = parar.clone();
        let d = d.clone();
        let tarefa = tokio::spawn(async move { gravar_video(d, pasta, p2).await });
        Gravacao { parar, tarefa }
    }

    /// Para de gravar e traz os vídeos para a pasta. Devolve os nomes dos arquivos.
    pub async fn terminar(self) -> Vec<String> {
        self.parar.cancel();
        self.tarefa.await.unwrap_or_default()
    }
}

async fn gravar_video(d: Dispositivo, pasta: PathBuf, parar: Cancelamento) -> Vec<String> {
    let c = Cancelamento::new();
    let longo = Dispositivo {
        limite: Duration::from_secs(PEDACO_VIDEO_S + 20),
        ..d.clone()
    };
    let limite = PEDACO_VIDEO_S.to_string();
    let mut remotos = Vec::new();
    for i in 1..=40 {
        let remoto = format!("/sdcard/zylos-video-{i}.mp4");
        remotos.push(remoto.clone());
        let args = [
            "screenrecord",
            "--time-limit",
            limite.as_str(),
            remoto.as_str(),
        ];
        let gravar = longo.shell(&args, &c);
        tokio::pin!(gravar);
        tokio::select! {
            r = &mut gravar => {
                if r.is_err() {
                    break;
                }
                if parar.is_cancelled() {
                    break;
                }
            }
            _ = parar.cancelled() => {
                // SIGINT fecha o mp4 direito.
                let _ = d.shell(&["pkill", "-2", "screenrecord"], &c).await;
                let _ = tokio::time::timeout(Duration::from_secs(5), gravar).await;
                break;
            }
        }
    }
    let mut videos = Vec::new();
    if std::fs::create_dir_all(&pasta).is_err() {
        return videos;
    }
    for (i, r) in remotos.iter().enumerate() {
        let nome = format!("video-{}.mp4", i + 1);
        let local = pasta.join(&nome);
        let local_s = local.to_string_lossy().into_owned();
        if longo.rodar(&["pull", r, &local_s], &c).await.is_ok()
            && local.metadata().map(|m| m.len() > 0).unwrap_or(false)
        {
            videos.push(nome);
        }
        let _ = d.shell(&["rm", "-f", r], &c).await;
    }
    videos
}

fn nome_pasta(n: &str) -> String {
    let s: String = n
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
                c
            } else {
                '-'
            }
        })
        .take(80)
        .collect();
    let s = s.trim_matches(|c| c == '-' || c == '.').to_string();
    if s.is_empty() {
        "fluxo".into()
    } else {
        s
    }
}

async fn rodar_um(
    d: &Dispositivo,
    serial: &str,
    t: &Trabalho,
    saida: &Path,
    pasta_rel: String,
    video: bool,
    c: &Cancelamento,
) -> Execucao {
    let pasta = saida.join(&pasta_rel);
    let gravacao = video.then(|| Gravacao::iniciar(d, pasta.clone()));
    let relatorio = rodar_fluxo(d, &t.fluxo, Some(&pasta), c).await;
    let videos = match gravacao {
        Some(g) => g.terminar().await,
        None => Vec::new(),
    };
    Execucao {
        fluxo: t.nome.clone(),
        dispositivo: serial.to_string(),
        pasta: pasta_rel,
        relatorio,
        videos,
    }
}

/// Roda os fluxos nos aparelhos ao mesmo tempo. Com um aparelho só, a pasta de cada fluxo é
/// `saida/<fluxo>`; com vários, `saida/<aparelho>/<fluxo>`. O resultado vem na ordem dos
/// trabalhos e, dentro de cada um, dos aparelhos.
pub async fn rodar_em_paralelo(
    base: &Dispositivo,
    seriais: &[String],
    trabalhos: Vec<Trabalho>,
    modo: Distribuicao,
    saida: &Path,
    video: bool,
    c: &Cancelamento,
) -> Vec<Execucao> {
    let ordem: Vec<String> = trabalhos.iter().map(|t| t.nome.clone()).collect();
    let varios = seriais.len() > 1;
    let fila: Arc<Mutex<VecDeque<Trabalho>>> = Arc::new(Mutex::new(trabalhos.into()));
    let mut tarefas = Vec::new();
    for serial in seriais {
        let d = base.clone().com_serial(Some(serial.clone()));
        let serial = serial.clone();
        let saida = saida.to_path_buf();
        let c = c.clone();
        let fila = fila.clone();
        let todos: Vec<Trabalho> = if modo == Distribuicao::EmCada {
            fila.lock().await.iter().cloned().collect()
        } else {
            Vec::new()
        };
        tarefas.push(tokio::spawn(async move {
            let mut feitos = Vec::new();
            let mut proprios = todos.into_iter();
            loop {
                if c.is_cancelled() {
                    break;
                }
                let t = match modo {
                    Distribuicao::EmCada => proprios.next(),
                    Distribuicao::Dividir => fila.lock().await.pop_front(),
                };
                let Some(t) = t else { break };
                let rel = if varios {
                    format!("{}/{}", nome_pasta(&serial), nome_pasta(&t.nome))
                } else {
                    nome_pasta(&t.nome)
                };
                feitos.push(rodar_um(&d, &serial, &t, &saida, rel, video, &c).await);
            }
            feitos
        }));
    }
    let mut tudo = Vec::new();
    for t in tarefas {
        tudo.extend(t.await.unwrap_or_default());
    }
    let pos = |n: &str| ordem.iter().position(|o| o == n).unwrap_or(usize::MAX);
    let pos_s = |s: &str| seriais.iter().position(|o| o == s).unwrap_or(usize::MAX);
    tudo.sort_by_key(|e| (pos(&e.fluxo), pos_s(&e.dispositivo)));
    tudo
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Caminho relativo para usar no HTML (cada pedaço escapado para URL).
fn url(partes: &[&str]) -> String {
    partes
        .iter()
        .flat_map(|p| p.split('/'))
        .filter(|p| !p.is_empty())
        .map(|p| {
            p.bytes()
                .map(|b| {
                    if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                        (b as char).to_string()
                    } else {
                        format!("%{b:02X}")
                    }
                })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("/")
}

fn tempo(ms: u64) -> String {
    let s = ms / 1000;
    format!("{}:{:02}.{}", s / 60, s % 60, (ms % 1000) / 100)
}

/// O relatório em HTML, com caminhos relativos à pasta de saída.
pub fn html(titulo: &str, execucoes: &[Execucao]) -> String {
    let passaram = execucoes.iter().filter(|e| e.relatorio.ok).count();
    let aparelhos = {
        let mut v: Vec<&str> = execucoes.iter().map(|e| e.dispositivo.as_str()).collect();
        v.sort();
        v.dedup();
        v.len()
    };
    let mut s = String::new();
    s.push_str("<!doctype html>\n<html lang=\"pt-BR\"><head><meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    s.push_str(&format!("<title>{}</title>\n", esc(titulo)));
    s.push_str(r#"<style>
:root{--fundo:#fafafa;--texto:#1d1d1f;--fraco:#6b6b70;--borda:#e2e2e6;--ok:#1a7f37;--erro:#c62828;--cartao:#fff}
@media (prefers-color-scheme: dark){:root{--fundo:#141416;--texto:#ececf0;--fraco:#9a9aa2;--borda:#2c2c31;--ok:#4cc26b;--erro:#ff6b6b;--cartao:#1c1c1f}}
body{margin:0;padding:24px 16px;background:var(--fundo);color:var(--texto);font:15px/1.5 system-ui,sans-serif}
main{max-width:1100px;margin:0 auto}
h1{font-size:22px;margin:0 0 4px}
.resumo{color:var(--fraco);margin:0 0 24px}
section{background:var(--cartao);border:1px solid var(--borda);border-radius:10px;padding:16px;margin:0 0 20px}
h2{font-size:17px;margin:0 0 4px;display:flex;gap:8px;align-items:center;flex-wrap:wrap}
.selo{font-size:12px;font-weight:600;padding:2px 8px;border-radius:99px;color:#fff}
.passou{background:var(--ok)}.falhou{background:var(--erro)}
.meta{color:var(--fraco);font-size:13px;margin:0 0 12px}
.corpo{display:grid;grid-template-columns:minmax(0,1fr) 280px;gap:16px}
@media (max-width:760px){.corpo{grid-template-columns:1fr}}
table{width:100%;border-collapse:collapse;font-size:14px}
td,th{text-align:left;padding:6px 8px;border-bottom:1px solid var(--borda);vertical-align:top}
th{color:var(--fraco);font-weight:500}
td.n,td.t{white-space:nowrap;color:var(--fraco);font-variant-numeric:tabular-nums}
tr.erro td{color:var(--erro)}
.nota{color:var(--fraco);font-size:13px}
video{width:100%;border-radius:8px;background:#000}
.capturas{display:flex;flex-wrap:wrap;gap:8px;margin-top:12px}
.capturas a{display:block;width:120px;font-size:12px;color:var(--fraco);text-decoration:none}
.capturas img{width:120px;border-radius:6px;border:1px solid var(--borda)}
a{color:inherit}
</style></head><body><main>
"#);
    s.push_str(&format!("<h1>{}</h1>\n", esc(titulo)));
    s.push_str(&format!(
        "<p class=\"resumo\">{passaram} de {} execução(ões) passaram, em {aparelhos} aparelho(s).</p>\n",
        execucoes.len()
    ));
    for e in execucoes {
        let r = &e.relatorio;
        s.push_str("<section>\n");
        s.push_str(&format!(
            "<h2>{} <span class=\"selo {}\">{}</span></h2>\n",
            esc(&e.fluxo),
            if r.ok { "passou" } else { "falhou" },
            if r.ok { "PASSOU" } else { "FALHOU" }
        ));
        s.push_str(&format!(
            "<p class=\"meta\">Aparelho {} · {:.1} s · {} passo(s)</p>\n",
            esc(&e.dispositivo),
            r.ms as f64 / 1000.0,
            r.passos.len()
        ));
        s.push_str("<div class=\"corpo\"><div>\n<table><thead><tr><th>#</th><th>Passo</th><th>Início</th><th>Duração</th></tr></thead><tbody>\n");
        for p in &r.passos {
            // O tempo vira link para o vídeo naquele ponto (o pedaço certo).
            let inicio = match e.videos.get((p.inicio_ms / 1000 / PEDACO_VIDEO_S) as usize) {
                Some(v) => format!(
                    "<a href=\"{}#t={:.1}\">{}</a>",
                    url(&[&e.pasta, v]),
                    (p.inicio_ms as f64 / 1000.0) % PEDACO_VIDEO_S as f64,
                    tempo(p.inicio_ms)
                ),
                None => tempo(p.inicio_ms),
            };
            let extra = match (&p.erro, &p.nota) {
                (Some(er), _) => format!("<br>{}", esc(er)),
                (None, Some(n)) => format!("<br><span class=\"nota\">{}</span>", esc(n)),
                _ => String::new(),
            };
            s.push_str(&format!(
                "<tr{}><td class=\"n\">{}{}</td><td>{}{extra}</td><td class=\"t\">{inicio}</td><td class=\"t\">{:.1} s</td></tr>\n",
                if p.ok { "" } else { " class=\"erro\"" },
                if p.ok { "✓ " } else { "✗ " },
                p.numero,
                esc(&p.passo),
                p.ms as f64 / 1000.0
            ));
        }
        s.push_str("</tbody></table>\n");
        if !r.capturas.is_empty() {
            s.push_str("<div class=\"capturas\">\n");
            for c in &r.capturas {
                let u = url(&[&e.pasta, c]);
                s.push_str(&format!(
                    "<a href=\"{u}\"><img src=\"{u}\" alt=\"{}\" loading=\"lazy\">{}</a>\n",
                    esc(c),
                    esc(c)
                ));
            }
            s.push_str("</div>\n");
        }
        s.push_str("</div><div>\n");
        if e.videos.is_empty() {
            s.push_str("<p class=\"nota\">Sem vídeo (rode com --video).</p>\n");
        }
        for v in &e.videos {
            s.push_str(&format!(
                "<video controls preload=\"metadata\" src=\"{}\"></video>\n",
                url(&[&e.pasta, v])
            ));
        }
        s.push_str("</div></div>\n</section>\n");
    }
    s.push_str("</main></body></html>\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobile::ResultadoPasso;

    #[test]
    fn html_tem_passos_erros_capturas_e_video_com_tempo() {
        let passo = |n: usize, inicio_ms: u64, erro: Option<&str>| ResultadoPasso {
            numero: n,
            passo: format!("tocar \"<Entrar {n}>\""),
            ok: erro.is_none(),
            ms: 1200,
            inicio_ms,
            erro: erro.map(String::from),
            nota: None,
        };
        let e = Execucao {
            fluxo: "login & saída".into(),
            dispositivo: "emulator-5554".into(),
            pasta: "emulator-5554/login".into(),
            relatorio: Relatorio {
                nome: None,
                ok: false,
                ms: 200_000,
                passos: vec![
                    passo(1, 0, None),
                    passo(2, 175_500, Some("não achou <Sair>")),
                ],
                capturas: vec!["falha-2.png".into()],
            },
            videos: vec!["video-1.mp4".into(), "video-2.mp4".into()],
        };
        let h = html("Fluxos", &[e]);
        assert!(
            h.contains("0 de 1 execução(ões) passaram, em 1 aparelho(s)"),
            "{h}"
        );
        assert!(h.contains("login &amp; saída"));
        assert!(h.contains("tocar &quot;&lt;Entrar 1&gt;&quot;"));
        assert!(h.contains("não achou &lt;Sair&gt;"));
        // O passo 2 começa aos 175,5 s: segundo pedaço do vídeo, 5,5 s dentro dele.
        assert!(
            h.contains("<a href=\"emulator-5554/login/video-2.mp4#t=5.5\">2:55.5</a>"),
            "{h}"
        );
        assert!(h.contains("<a href=\"emulator-5554/login/video-1.mp4#t=0.0\">0:00.0</a>"));
        assert!(h.contains("<img src=\"emulator-5554/login/falha-2.png\""));
        assert!(h.contains(
            "<video controls preload=\"metadata\" src=\"emulator-5554/login/video-1.mp4\">"
        ));
        assert!(!h.contains("<script"), "relatório sem JavaScript");
        assert_eq!(url(&["a b", "c/ç.png"]), "a%20b/c/%C3%A7.png");
        assert_eq!(nome_pasta("../x y"), "x-y");
    }
}
