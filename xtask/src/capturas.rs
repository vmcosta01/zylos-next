//! `cargo xtask capturas`: capturas de tela do cockpit pelo Chrome, via CDP (substitui
//! `docs/assets/screenshots/capture-cockpit-screenshots.js`, que usava Playwright em Node).
//!
//! Usa o cliente CDP do próprio zylos (`zylos_browser::cdp`). Tira duas séries:
//!
//! 1. `00-offline-gateway.png`: o cockpit com todo pedido ao gateway recusado;
//! 2. uma captura por aba da barra lateral (`NN-<aba>.png`). Com o gateway de verdade no ar
//!    em `--api`, as telas mostram dados reais. Com `--saude-falsa`, só `/api/v1/health`
//!    responde (como o script antigo fazia) e o resto é recusado.
//!
//! Grava também `capturas.json` com o texto visível de cada tela, para conferir sem abrir as
//! imagens.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{bail, Context, Result};
use base64::Engine;
use serde_json::{json, Value};
use zylos_browser::cdp::{Aba, Navegador, OpcoesNavegador};

const LARGURA: u32 = 1280;
const ALTURA: u32 = 800;

pub async fn rodar(mut args: Vec<String>) -> Result<()> {
    // F59.10: abre janela do Chrome; não briga pela tela com outro teste no mesmo PC.
    let _trava = crate::trava_tela::pegar(
        &crate::trava_tela::caminho_padrao(),
        "cargo xtask capturas",
        Duration::from_secs(3600),
    )?;
    let url = crate::opcao(&mut args, "--url")?.unwrap_or_else(|| "http://localhost:8080".into());
    let saida = crate::opcao(&mut args, "--saida")?
        .map(PathBuf::from)
        .unwrap_or_else(|| crate::raiz().join("target").join("capturas"));
    let api = crate::opcao(&mut args, "--api")?
        .unwrap_or_else(|| "http://localhost:3000".into())
        .trim_end_matches('/')
        .to_string();
    let navegador = crate::opcao(&mut args, "--navegador")?.map(PathBuf::from);
    let saude_falsa = crate::chave(&mut args, "--saude-falsa");
    if let Some(a) = args.first() {
        bail!("argumento desconhecido: {a}");
    }
    std::fs::create_dir_all(&saida).with_context(|| format!("criar {}", saida.display()))?;

    let nav = Navegador::abrir(&OpcoesNavegador {
        executavel: navegador,
        largura: LARGURA,
        altura: ALTURA,
        tempo_limite: Duration::from_secs(60),
        ..Default::default()
    })
    .await
    .context("abrir o Chrome (instale o Chrome/Chromium ou passe --navegador)")?;
    println!("navegador: {}", nav.versao().await.unwrap_or_default());
    let mut registro = Vec::new();

    // 1) Sem gateway: todo pedido à API é recusado.
    {
        let aba = Arc::new(nav.nova_aba().await?);
        preparar(&aba, &api, Interceptar::RecusarTudo).await?;
        aba.navegar(&url)
            .await
            .with_context(|| format!("abrir {url}"))?;
        tokio::time::sleep(Duration::from_secs(4)).await;
        let nome = "00-offline-gateway.png";
        capturar(&aba, &saida, nome).await?;
        let texto = texto_de(&aba, "document.body", 300).await;
        registro.push(json!({"arquivo": nome, "texto": texto}));
        aba.fechar().await.ok();
    }

    // 2) Uma captura por aba da barra lateral.
    {
        let aba = Arc::new(nav.nova_aba().await?);
        let modo = if saude_falsa {
            Interceptar::SoSaude
        } else {
            Interceptar::Nada
        };
        preparar(&aba, &api, modo).await?;
        aba.navegar(&url)
            .await
            .with_context(|| format!("abrir {url}"))?;
        esperar(
            &aba,
            "document.querySelector('.sidebar-groups .sidebar-item')",
            30,
        )
        .await?;
        tokio::time::sleep(Duration::from_secs(2)).await;
        let abas = aba
            .avaliar(
                "[...document.querySelectorAll('.sidebar-groups .sidebar-item')].map(b => ({\
                 cls: [...b.classList].find(c => c.startsWith('tab-')) || '', \
                 label: b.innerText.trim()})).filter(t => t.cls)",
            )
            .await?;
        let abas = abas.as_array().cloned().unwrap_or_default();
        if abas.is_empty() {
            bail!("nenhuma aba na barra lateral (.sidebar-groups .sidebar-item)");
        }
        for (i, t) in abas.iter().enumerate() {
            let cls = t["cls"].as_str().unwrap_or_default();
            let seletor = serde_json::to_string(&format!(".sidebar-groups .sidebar-item.{cls}"))?;
            aba.avaliar(&format!("document.querySelector({seletor}).click()"))
                .await?;
            tokio::time::sleep(Duration::from_millis(1500)).await;
            let nome = format!("{:02}-{}.png", i + 1, cls.trim_start_matches("tab-"));
            capturar(&aba, &saida, &nome).await?;
            let texto = texto_de(
                &aba,
                "(document.querySelector('.cockpit-main') || document.querySelector('main') || document.body)",
                220,
            )
            .await;
            println!("{nome}: {}", t["label"].as_str().unwrap_or_default());
            registro.push(json!({"arquivo": nome, "aba": t["label"], "texto": texto}));
        }
        aba.fechar().await.ok();
    }

    let log = saida.join("capturas.json");
    std::fs::write(&log, serde_json::to_string_pretty(&registro)? + "\n")?;
    println!(
        "{} capturas em {} (texto em {})",
        registro.len(),
        saida.display(),
        log.display()
    );
    Ok(())
}

#[derive(Clone, Copy, PartialEq)]
enum Interceptar {
    Nada,
    RecusarTudo,
    SoSaude,
}

/// Tamanho fixo da tela e, se pedido, intercepta os pedidos ao gateway.
async fn preparar(aba: &Arc<Aba>, api: &str, modo: Interceptar) -> Result<()> {
    aba.comando(
        "Emulation.setDeviceMetricsOverride",
        json!({"width": LARGURA, "height": ALTURA, "deviceScaleFactor": 1, "mobile": false}),
    )
    .await?;
    if modo == Interceptar::Nada {
        return Ok(());
    }
    let mut eventos = aba.eventos();
    let sessao = aba.sessao().to_string();
    let a = aba.clone();
    tokio::spawn(async move {
        while let Ok((s, metodo, p)) = eventos.recv().await {
            if s.as_deref() != Some(sessao.as_str()) || metodo != "Fetch.requestPaused" {
                continue;
            }
            let id = p["requestId"].clone();
            let u = p["request"]["url"].as_str().unwrap_or_default();
            let r = if modo == Interceptar::SoSaude && u.ends_with("/api/v1/health") {
                let corpo = json!({"status": "ok", "active_streams": 0, "version": "captura"});
                a.comando(
                    "Fetch.fulfillRequest",
                    json!({
                        "requestId": id,
                        "responseCode": 200,
                        "responseHeaders": [
                            {"name": "content-type", "value": "application/json"},
                            {"name": "access-control-allow-origin", "value": "*"}
                        ],
                        "body": base64::engine::general_purpose::STANDARD.encode(corpo.to_string()),
                    }),
                )
                .await
            } else {
                a.comando(
                    "Fetch.failRequest",
                    json!({"requestId": id, "errorReason": "ConnectionRefused"}),
                )
                .await
            };
            if let Err(e) = r {
                eprintln!("interceptação: {e}");
            }
        }
    });
    // O domínio Fetch não pega WebSocket; o cockpit volta para o estado offline sozinho.
    aba.comando(
        "Fetch.enable",
        json!({"patterns": [{"urlPattern": format!("{api}/*")}]}),
    )
    .await?;
    Ok(())
}

async fn esperar(aba: &Aba, expressao: &str, segundos: u64) -> Result<()> {
    let fim = std::time::Instant::now() + Duration::from_secs(segundos);
    loop {
        if let Ok(Value::Bool(true)) = aba.avaliar(&format!("!!({expressao})")).await {
            return Ok(());
        }
        if std::time::Instant::now() > fim {
            bail!("{expressao} não apareceu em {segundos} s");
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
}

async fn capturar(aba: &Aba, saida: &std::path::Path, nome: &str) -> Result<()> {
    let b64 = aba.captura().await?;
    let png = base64::engine::general_purpose::STANDARD
        .decode(b64)
        .context("captura em base64 inválido")?;
    std::fs::write(saida.join(nome), png).with_context(|| format!("gravar {nome}"))?;
    Ok(())
}

async fn texto_de(aba: &Aba, elemento: &str, limite: usize) -> String {
    aba.avaliar(&format!(
        "{elemento}.innerText.replace(/\\s+/g, ' ').trim().slice(0, {limite})"
    ))
    .await
    .ok()
    .and_then(|v| v.as_str().map(str::to_string))
    .unwrap_or_default()
}
