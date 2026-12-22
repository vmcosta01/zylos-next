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
//!
//! F59.3, `--comparar PASTA`: tira cada tela nos temas claro e escuro (`<aba>-<tema>.png`) e
//! compara com a foto aprovada de mesmo nome na PASTA (limiar zero; a suavização de fonte é
//! contada à parte, ver [`crate::imagem_diff`]). Grava `diff-<nome>.png` e `comparacao.md` na
//! saída e falha se alguma tela mudou, sumiu ou não tem foto aprovada. `--aprovar` troca as
//! fotos da PASTA pelas capturas desta rodada (é assim que se gera a base e que uma mudança
//! proposital atualiza a foto no mesmo PR). `--dist PASTA` serve o cockpit compilado direto
//! pelo Chrome, sem servidor, e só a saúde do gateway responde (telas sempre iguais).
//! `--imprimir-novas` escreve no log as capturas que mudaram, em base64, e `--do-log ARQUIVO`
//! (com `--comparar`) as tira de um log do CI e grava na PASTA.
//!
//! F62.9, procedência: cada rodada grava `procedencia.json` (commit, imagem da máquina do CI,
//! navegador, sistema). A foto aprovada só muda por promoção com o número da execução do CI
//! (`--execucao N`, obrigatório com `--aprovar` e `--do-log`); o relatório avisa quando a
//! máquina mudou em vez de culpar o código, e entre sistemas diferentes compara pela taxa de
//! pixels mudados.

mod comparacao;
mod procedencia;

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
    let mut saude_falsa = crate::chave(&mut args, "--saude-falsa");
    let comparar = crate::opcao(&mut args, "--comparar")?.map(PathBuf::from);
    let aprovar = crate::chave(&mut args, "--aprovar");
    let imprimir = crate::chave(&mut args, "--imprimir-novas");
    let do_log = crate::opcao(&mut args, "--do-log")?.map(PathBuf::from);
    let dist = crate::opcao(&mut args, "--dist")?.map(PathBuf::from);
    let execucao = crate::opcao(&mut args, "--execucao")?;
    if let Some(a) = args.first() {
        bail!("argumento desconhecido: {a}");
    }
    if let Some(log) = do_log {
        let base = comparar.context("--do-log precisa de --comparar PASTA")?;
        let execucao = execucao
            .context("--do-log precisa de --execucao N (o número da execução do CI do log)")?;
        return comparacao::extrair_do_log(&log, &base, &execucao);
    }
    if (aprovar || imprimir) && comparar.is_none() {
        bail!("--aprovar e --imprimir-novas só valem com --comparar PASTA");
    }
    if aprovar && execucao.is_none() {
        bail!("a foto aprovada só muda por promoção com o número da execução do CI: passe --execucao N");
    }
    // Com o cockpit servido do disco, o gateway não existe: só a saúde responde.
    saude_falsa |= dist.is_some();
    let servir = dist.map(|d| (url.trim_end_matches('/').to_string(), d));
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
    let versao = nav.versao().await.unwrap_or_default();
    println!("navegador: {versao}");
    let mut registro = Vec::new();
    // Sem --comparar, uma série só, no tema que o Chrome der (como sempre foi).
    let temas: &[Option<&str>] = if comparar.is_some() {
        &[Some("claro"), Some("escuro")]
    } else {
        &[None]
    };

    for &tema in temas {
        // 1) Sem gateway: todo pedido à API é recusado.
        {
            let aba = Arc::new(nav.nova_aba().await?);
            preparar(&aba, &api, Interceptar::RecusarTudo, servir.clone(), tema).await?;
            aba.navegar(&url)
                .await
                .with_context(|| format!("abrir {url}"))?;
            tokio::time::sleep(Duration::from_secs(4)).await;
            if tema.is_some() {
                estabilizar(&aba).await?;
            }
            let nome = nome_da_tela(0, "offline-gateway", tema);
            capturar(&aba, &saida, &nome).await?;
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
            preparar(&aba, &api, modo, servir.clone(), tema).await?;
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
            if tema.is_some() {
                estabilizar(&aba).await?;
            }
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
                let seletor =
                    serde_json::to_string(&format!(".sidebar-groups .sidebar-item.{cls}"))?;
                aba.avaliar(&format!("document.querySelector({seletor}).click()"))
                    .await?;
                tokio::time::sleep(Duration::from_millis(1500)).await;
                if tema.is_some() {
                    esperar_parar(&aba).await;
                }
                let nome = nome_da_tela(i + 1, cls.trim_start_matches("tab-"), tema);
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
    }

    let log = saida.join("capturas.json");
    std::fs::write(&log, serde_json::to_string_pretty(&registro)? + "\n")?;
    println!(
        "{} capturas em {} (texto em {})",
        registro.len(),
        saida.display(),
        log.display()
    );
    if let Some(base) = comparar {
        let nomes: Vec<String> = registro
            .iter()
            .filter_map(|r| r["arquivo"].as_str().map(str::to_string))
            .collect();
        let agora = procedencia::atual(&versao);
        procedencia::gravar(&saida, &agora)?;
        return comparacao::conferir(
            &saida,
            &base,
            &nomes,
            &agora,
            execucao.as_deref(),
            aprovar,
            imprimir,
        );
    }
    Ok(())
}

/// Sem tema: `NN-<aba>.png` (série de sempre). Com tema: `<aba>-<tema>.png`, sem o número,
/// para uma aba nova na barra lateral não mudar o nome das fotos aprovadas das outras.
fn nome_da_tela(i: usize, aba: &str, tema: Option<&str>) -> String {
    match tema {
        Some(t) => format!("{aba}-{t}.png"),
        None => format!("{i:02}-{aba}.png"),
    }
}

/// Tira o que muda de uma rodada para outra sem a tela ter mudado: animações, transições,
/// o cursor piscando no campo de texto e os avisos flutuantes (o aviso de reconexão aparece
/// ou não conforme o tempo de cada rodada) e o desfoque do fundo do cabeçalho, que muda
/// alguns níveis a cada rodada.
async fn estabilizar(aba: &Aba) -> Result<()> {
    aba.avaliar(
        "(() => { if (document.getElementById('zylos-captura-estavel')) return true; \
         const s = document.createElement('style'); s.id = 'zylos-captura-estavel'; \
         s.textContent = '*,*::before,*::after{animation:none!important;\
         transition:none!important;caret-color:transparent!important}\
         .toast-container{visibility:hidden!important}\
         *{backdrop-filter:none!important;-webkit-backdrop-filter:none!important}'; \
         document.head.appendChild(s); return true; })()",
    )
    .await?;
    Ok(())
}

/// Troca o `Date` da página: "agora" é 2026-01-15 15:00 UTC mais o tempo real desde a carga
/// (o relógio anda, para timers e esperas, mas a hora mostrada é sempre a mesma).
const RELOGIO_FIXO: &str = r#"(() => {
  const BASE = Date.UTC(2026, 0, 15, 15, 0, 0);
  const agora = () => BASE + performance.now();
  const Nativo = window.Date;
  class RelogioFixo extends Nativo {
    constructor(...a) { if (a.length === 0) { super(agora()); } else { super(...a); } }
    static now() { return agora(); }
  }
  window.Date = RelogioFixo;
})();"#;

#[derive(Clone, Copy, PartialEq)]
enum Interceptar {
    Nada,
    RecusarTudo,
    SoSaude,
}

/// Tamanho fixo da tela, tema pedido e, se pedido, intercepta os pedidos ao gateway e serve
/// o cockpit compilado (`servir` = URL base e pasta `dist/`).
async fn preparar(
    aba: &Arc<Aba>,
    api: &str,
    modo: Interceptar,
    servir: Option<(String, PathBuf)>,
    tema: Option<&str>,
) -> Result<()> {
    aba.comando(
        "Emulation.setDeviceMetricsOverride",
        json!({"width": LARGURA, "height": ALTURA, "deviceScaleFactor": 1, "mobile": false}),
    )
    .await?;
    // Relógio fixo: a saudação do chat ("Bom dia"/"Boa noite") e as datas dependem da hora,
    // e a foto aprovada não pode mudar com a hora em que o CI roda.
    aba.comando(
        "Emulation.setTimezoneOverride",
        json!({"timezoneId": "UTC"}),
    )
    .await?;
    aba.comando(
        "Page.addScriptToEvaluateOnNewDocument",
        json!({"source": RELOGIO_FIXO, "runImmediately": true}),
    )
    .await?;
    if let Some(t) = tema {
        // O cockpit segue `prefers-color-scheme` quando a pessoa não escolheu tema.
        let valor = if t == "escuro" { "dark" } else { "light" };
        aba.comando(
            "Emulation.setEmulatedMedia",
            json!({"features": [{"name": "prefers-color-scheme", "value": valor}]}),
        )
        .await?;
    }
    // Com `servir`, o modo nunca é `Nada` (o cockpit do disco só tem a saúde falsa).
    if modo == Interceptar::Nada {
        return Ok(());
    }
    let mut eventos = aba.eventos();
    let sessao = aba.sessao().to_string();
    let a = aba.clone();
    let servir_t = servir.clone();
    tokio::spawn(async move {
        let servir = servir_t;
        while let Ok((s, metodo, p)) = eventos.recv().await {
            if s.as_deref() != Some(sessao.as_str()) || metodo != "Fetch.requestPaused" {
                continue;
            }
            let id = p["requestId"].clone();
            let u = p["request"]["url"].as_str().unwrap_or_default();
            let arquivo = servir
                .as_ref()
                .and_then(|(base, pasta)| u.strip_prefix(base.as_str()).map(|c| (pasta, c)));
            let r = if let Some((pasta, caminho)) = arquivo {
                let (codigo, tipo, corpo) = arquivo_do_dist(pasta, caminho);
                a.comando(
                    "Fetch.fulfillRequest",
                    json!({
                        "requestId": id,
                        "responseCode": codigo,
                        "responseHeaders": [{"name": "content-type", "value": tipo}],
                        "body": base64::engine::general_purpose::STANDARD.encode(corpo),
                    }),
                )
                .await
            } else if modo == Interceptar::SoSaude && u.ends_with("/api/v1/health") {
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
    let mut padroes = vec![json!({"urlPattern": format!("{api}/*")})];
    if let Some((base, _)) = &servir {
        padroes.push(json!({"urlPattern": format!("{base}/*")}));
    }
    aba.comando("Fetch.enable", json!({ "patterns": padroes }))
        .await?;
    Ok(())
}

/// Lê um arquivo do `dist/` para o pedido `caminho` (o que vem depois da URL base).
/// Só serve arquivos de dentro da pasta; o resto é 404.
fn arquivo_do_dist(pasta: &std::path::Path, caminho: &str) -> (u16, &'static str, Vec<u8>) {
    let caminho = caminho.split(['?', '#']).next().unwrap_or_default();
    let relativo = caminho.trim_start_matches('/');
    let relativo = if relativo.is_empty() {
        "index.html"
    } else {
        relativo
    };
    let seguro = std::path::Path::new(relativo)
        .components()
        .all(|c| matches!(c, std::path::Component::Normal(_)));
    let conteudo = seguro
        .then(|| std::fs::read(pasta.join(relativo)).ok())
        .flatten();
    let Some(corpo) = conteudo else {
        return (404, "text/plain", b"nao encontrado".to_vec());
    };
    let tipo = match relativo.rsplit('.').next().unwrap_or_default() {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript",
        "wasm" => "application/wasm",
        "css" => "text/css",
        "json" | "webmanifest" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "woff2" => "font/woff2",
        "ico" => "image/x-icon",
        _ => "application/octet-stream",
    };
    (200, tipo, corpo)
}

/// Espera o texto da tela parar de mudar (o painel terminou de carregar ou de falhar):
/// três leituras iguais seguidas, a 400 ms uma da outra, por até 15 s.
async fn esperar_parar(aba: &Aba) {
    let fim = std::time::Instant::now() + Duration::from_secs(15);
    let (mut anterior, mut iguais) = (String::new(), 0);
    while iguais < 3 && std::time::Instant::now() < fim {
        tokio::time::sleep(Duration::from_millis(400)).await;
        let agora = texto_de(aba, "document.body", 100_000).await;
        iguais = if agora == anterior { iguais + 1 } else { 0 };
        anterior = agora;
    }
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
