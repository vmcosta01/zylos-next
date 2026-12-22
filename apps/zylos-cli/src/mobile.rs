//! `zylos-cli mobile`: roda fluxos YAML num Android pelo `adb`, sem modelo, e sai com
//! código 1 se algum falhar. Serve para a CI.
//!
//! F25.1g: vários aparelhos ao mesmo tempo (`--dispositivo` repetido ou `--todos`), vídeo de
//! cada fluxo (`--video`), relatório `relatorio.html` na pasta de saída e gravação de um fluxo
//! novo a partir dos toques na tela (`--gravar fluxo.yaml`).

use std::path::PathBuf;

use anyhow::{bail, Context};
use tokio_util::sync::CancellationToken;
use zylos_ferramentas::mobile::relatorio::{
    html, rodar_em_paralelo, Distribuicao, Execucao, Trabalho,
};
use zylos_ferramentas::mobile::{gravar::gravar, Dispositivo, Fluxo, Relatorio};

#[derive(clap::Args, Debug)]
pub struct ArgsMobile {
    /// Arquivos de fluxo (.yaml); uma pasta roda todos os .yaml dela
    #[arg(required_unless_present = "gravar")]
    pub fluxos: Vec<PathBuf>,
    /// Serial do aparelho; repita para rodar em vários ao mesmo tempo (padrão: ZYLOS_ADB_SERIAL,
    /// ou o único ligado)
    #[arg(long)]
    pub dispositivo: Vec<String>,
    /// Usa todos os aparelhos ligados
    #[arg(long)]
    pub todos: bool,
    /// Roda cada fluxo em todos os aparelhos (sem isto, os fluxos são repartidos entre eles)
    #[arg(long)]
    pub em_cada: bool,
    /// Grava o vídeo da tela de cada fluxo (vai para o relatório)
    #[arg(long)]
    pub video: bool,
    /// Regrava as imagens de referência de `parecido_com` com a tela atual
    #[arg(long)]
    pub atualizar_referencias: bool,
    /// Pasta das capturas, vídeos e do relatorio.html
    #[arg(long, default_value = "capturas")]
    pub saida: PathBuf,
    /// Grava o resultado em JUnit XML (para a CI)
    #[arg(long)]
    pub junit: Option<PathBuf>,
    /// Grava um fluxo novo a partir dos toques no aparelho, neste arquivo (Ctrl+C termina)
    #[arg(long, conflicts_with = "fluxos")]
    pub gravar: Option<PathBuf>,
    /// App (pacote) aberto no começo da gravação
    #[arg(long, requires = "gravar")]
    pub app: Option<String>,
}

fn arquivos(entradas: &[PathBuf]) -> anyhow::Result<Vec<PathBuf>> {
    let mut v = Vec::new();
    for e in entradas {
        if e.is_dir() {
            let mut d: Vec<PathBuf> = std::fs::read_dir(e)?
                .flatten()
                .map(|x| x.path())
                .filter(|p| {
                    matches!(
                        p.extension().and_then(|x| x.to_str()),
                        Some("yaml") | Some("yml")
                    )
                })
                .collect();
            d.sort();
            v.extend(d);
        } else {
            v.push(e.clone());
        }
    }
    if v.is_empty() {
        bail!("nenhum fluxo .yaml encontrado");
    }
    Ok(v)
}

fn xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// JUnit: uma suíte por fluxo (e aparelho), um caso por passo.
pub fn junit(rs: &[(String, Relatorio)]) -> String {
    let mut s = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<testsuites>\n");
    for (nome, r) in rs {
        let falhas = r.passos.iter().filter(|p| !p.ok).count();
        s.push_str(&format!(
            "  <testsuite name=\"{}\" tests=\"{}\" failures=\"{falhas}\" time=\"{:.3}\">\n",
            xml(nome),
            r.passos.len(),
            r.ms as f64 / 1000.0
        ));
        for p in &r.passos {
            s.push_str(&format!(
                "    <testcase name=\"{}. {}\" time=\"{:.3}\"",
                p.numero,
                xml(&p.passo),
                p.ms as f64 / 1000.0
            ));
            match &p.erro {
                Some(e) => s.push_str(&format!("><failure message=\"{}\"/></testcase>\n", xml(e))),
                None => s.push_str("/>\n"),
            }
        }
        s.push_str("  </testsuite>\n");
    }
    s.push_str("</testsuites>\n");
    s
}

fn ctrl_c() -> CancellationToken {
    let cancelar = CancellationToken::new();
    let c2 = cancelar.clone();
    tokio::spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            c2.cancel();
        }
    });
    cancelar
}

async fn gravar_fluxo(d: &Dispositivo, arq: &PathBuf, app: Option<String>) -> anyhow::Result<()> {
    if let Some(a) = &app {
        if Fluxo::de_yaml(&format!("app: {a}\npassos: [abrir]\n")).is_err() {
            bail!("app {a:?} não é um nome de pacote");
        }
    }
    let nome = arq.file_stem().map(|s| s.to_string_lossy().into_owned());
    eprintln!(
        "Gravando: use o aparelho normalmente. Ctrl+C termina e salva em {}.",
        arq.display()
    );
    let parar = ctrl_c();
    let f = gravar(d, nome, app, &parar, |p| eprintln!("  + {}", p.descrever())).await?;
    std::fs::write(arq, f.para_yaml()).with_context(|| format!("não gravei {}", arq.display()))?;
    eprintln!("{} passo(s) salvos em {}.", f.passos.len(), arq.display());
    Ok(())
}

pub async fn mobile(json: bool, a: ArgsMobile) -> anyhow::Result<()> {
    let ambiente = |n: &str| std::env::var(n).ok();
    let d = Dispositivo::do_ambiente(&ambiente);
    if let Some(arq) = &a.gravar {
        let d = match a.dispositivo.first() {
            Some(s) => d.com_serial(Some(s.clone())),
            None => d,
        };
        return gravar_fluxo(&d, arq, a.app.clone()).await;
    }
    let mut seriais = a.dispositivo.clone();
    if a.todos {
        let c = CancellationToken::new();
        seriais = d
            .dispositivos(&c)
            .await?
            .into_iter()
            .filter(|(_, e)| e == "device")
            .map(|(s, _)| s)
            .collect();
        if seriais.is_empty() {
            bail!("nenhum aparelho ligado (adb devices)");
        }
    }
    if seriais.is_empty() {
        // O de ZYLOS_ADB_SERIAL; sem ele, o único ligado (o adb escolhe).
        seriais.extend(d.serial.clone());
    }
    let mut trabalhos = Vec::new();
    for arq in arquivos(&a.fluxos)? {
        let mut fluxo = Fluxo::de_arquivo(&arq).map_err(|e| anyhow::anyhow!("{e}"))?;
        fluxo.atualizar_referencias = a.atualizar_referencias;
        let nome = fluxo.nome.clone().unwrap_or_else(|| {
            arq.file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default()
        });
        trabalhos.push(Trabalho { nome, fluxo });
    }
    let modo = if a.em_cada {
        Distribuicao::EmCada
    } else {
        Distribuicao::Dividir
    };
    let cancelar = ctrl_c();
    let ex: Vec<Execucao> = if seriais.is_empty() {
        // Sem serial: deixa o adb escolher o aparelho.
        let mut v = Vec::new();
        for t in trabalhos {
            let pasta = a.saida.join(&t.nome);
            let g = a.video.then(|| {
                zylos_ferramentas::mobile::relatorio::Gravacao::iniciar(&d, pasta.clone())
            });
            let r =
                zylos_ferramentas::mobile::rodar_fluxo(&d, &t.fluxo, Some(&pasta), &cancelar).await;
            let videos = match g {
                Some(g) => g.terminar().await,
                None => Vec::new(),
            };
            v.push(Execucao {
                fluxo: t.nome.clone(),
                dispositivo: "padrão".into(),
                pasta: t.nome,
                relatorio: r,
                videos,
            });
            if cancelar.is_cancelled() {
                break;
            }
        }
        v
    } else {
        rodar_em_paralelo(&d, &seriais, trabalhos, modo, &a.saida, a.video, &cancelar).await
    };
    let varios = seriais.len() > 1;
    if !json {
        for e in &ex {
            if varios {
                print!("[{}] ", e.dispositivo);
            }
            print!("{}", e.relatorio.texto());
        }
    }
    std::fs::create_dir_all(&a.saida)?;
    let pagina = a.saida.join("relatorio.html");
    std::fs::write(&pagina, html("Fluxos mobile", &ex))?;
    if let Some(j) = &a.junit {
        let rs: Vec<(String, Relatorio)> = ex
            .iter()
            .map(|e| {
                let n = if varios {
                    format!("{} ({})", e.fluxo, e.dispositivo)
                } else {
                    e.fluxo.clone()
                };
                (n, e.relatorio.clone())
            })
            .collect();
        std::fs::write(j, junit(&rs))?;
    }
    let falharam = ex.iter().filter(|e| !e.relatorio.ok).count();
    if json {
        println!("{}", serde_json::to_string_pretty(&ex)?);
    } else {
        println!(
            "{} de {} fluxo(s) passaram. Relatório: {}",
            ex.len() - falharam,
            ex.len(),
            pagina.display()
        );
    }
    if falharam > 0 {
        std::process::exit(1);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use zylos_ferramentas::mobile::ResultadoPasso;

    #[test]
    fn junit_marca_o_passo_que_falhou() {
        let r = Relatorio {
            nome: None,
            ok: false,
            ms: 1500,
            passos: vec![
                ResultadoPasso {
                    numero: 1,
                    passo: "abrir o app".into(),
                    ok: true,
                    ms: 10,
                    inicio_ms: 0,
                    erro: None,
                    nota: None,
                },
                ResultadoPasso {
                    numero: 2,
                    passo: "ver \"Oi\"".into(),
                    ok: false,
                    ms: 5000,
                    inicio_ms: 10,
                    erro: Some("\"Oi\" não apareceu & <nada>".into()),
                    nota: None,
                },
            ],
            capturas: vec![],
        };
        let x = junit(&[("login".into(), r)]);
        assert!(
            x.contains("<testsuite name=\"login\" tests=\"2\" failures=\"1\" time=\"1.500\">"),
            "{x}"
        );
        assert!(x.contains("<testcase name=\"2. ver &quot;Oi&quot;\" time=\"5.000\"><failure message=\"&quot;Oi&quot; não apareceu &amp; &lt;nada&gt;\"/></testcase>"), "{x}");
    }
}
