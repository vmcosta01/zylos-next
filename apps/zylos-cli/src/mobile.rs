//! `zylos-cli mobile`: roda fluxos YAML num Android pelo `adb`, sem modelo, e sai com
//! código 1 se algum falhar. Serve para a CI.

use std::path::PathBuf;

use anyhow::{bail, Context};
use tokio_util::sync::CancellationToken;
use zylos_ferramentas::mobile::{rodar_fluxo, Dispositivo, Fluxo, Relatorio};

#[derive(clap::Args, Debug)]
pub struct ArgsMobile {
    /// Arquivos de fluxo (.yaml); uma pasta roda todos os .yaml dela
    #[arg(required = true)]
    pub fluxos: Vec<PathBuf>,
    /// Serial do aparelho (padrão: ZYLOS_ADB_SERIAL, ou o único ligado)
    #[arg(long)]
    pub dispositivo: Option<String>,
    /// Pasta das capturas
    #[arg(long, default_value = "capturas")]
    pub saida: PathBuf,
    /// Grava o resultado em JUnit XML (para a CI)
    #[arg(long)]
    pub junit: Option<PathBuf>,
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

/// JUnit: uma suíte por fluxo, um caso por passo.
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

pub async fn mobile(json: bool, a: ArgsMobile) -> anyhow::Result<()> {
    let ambiente = |n: &str| std::env::var(n).ok();
    let mut d = Dispositivo::do_ambiente(&ambiente);
    if a.dispositivo.is_some() {
        d = d.com_serial(a.dispositivo.clone());
    }
    let cancelar = CancellationToken::new();
    let c2 = cancelar.clone();
    tokio::spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            c2.cancel();
        }
    });
    let mut resultados = Vec::new();
    for arq in arquivos(&a.fluxos)? {
        let texto =
            std::fs::read_to_string(&arq).with_context(|| format!("não li {}", arq.display()))?;
        let fluxo =
            Fluxo::de_yaml(&texto).map_err(|e| anyhow::anyhow!("{}: {e}", arq.display()))?;
        let nome = fluxo.nome.clone().unwrap_or_else(|| {
            arq.file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default()
        });
        let saida = a.saida.join(&nome);
        let r = rodar_fluxo(&d, &fluxo, Some(&saida), &cancelar).await;
        if !json {
            print!("{}", r.texto());
        }
        resultados.push((nome, r));
        if cancelar.is_cancelled() {
            break;
        }
    }
    if let Some(j) = &a.junit {
        std::fs::write(j, junit(&resultados))?;
    }
    let falharam = resultados.iter().filter(|(_, r)| !r.ok).count();
    if json {
        let v: Vec<_> = resultados
            .iter()
            .map(|(n, r)| serde_json::json!({"fluxo": n, "relatorio": r}))
            .collect();
        println!("{}", serde_json::to_string_pretty(&v)?);
    } else {
        println!(
            "{} de {} fluxo(s) passaram.",
            resultados.len() - falharam,
            resultados.len()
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
                    erro: None,
                },
                ResultadoPasso {
                    numero: 2,
                    passo: "ver \"Oi\"".into(),
                    ok: false,
                    ms: 5000,
                    erro: Some("\"Oi\" não apareceu & <nada>".into()),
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
