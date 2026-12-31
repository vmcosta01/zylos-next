//! O emulador visto de fora, pelo `adb`: o que a pessoa faria com o dedo.

use std::process::Stdio;
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use tokio::process::Command;
use zylos_ferramentas::mobile::{achar, ler_tela, Alvo, Elemento};

const PRAZO: Duration = Duration::from_secs(60);
const PAUSA: Duration = Duration::from_millis(700);

pub async fn rodar(args: &[&str]) -> Result<Vec<u8>> {
    let mut comando = Command::new("adb");
    comando
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    // Instalar o APK de depuração é bem mais lento que o resto.
    let prazo = if args.first() == Some(&"install") {
        PRAZO * 5
    } else {
        PRAZO
    };
    let s = tokio::time::timeout(prazo, comando.output())
        .await
        .with_context(|| format!("adb {} não terminou", args.join(" ")))??;
    if !s.status.success() {
        let erro = String::from_utf8_lossy(&s.stderr);
        bail!("adb {}: {}", args.join(" "), erro.trim());
    }
    Ok(s.stdout)
}

/// Uma linha para o shell do aparelho.
pub async fn shell(linha: &str) -> Result<String> {
    let s = rodar(&["shell", linha]).await?;
    Ok(String::from_utf8_lossy(&s).trim().to_string())
}

/// Pelo `uiautomator`. O Android desliga os serviços de acessibilidade enquanto ele lê: com o
/// controle ligado, leia pelo próprio app.
pub async fn tela() -> Result<Vec<Elemento>> {
    let xml = shell("uiautomator dump /sdcard/e2e.xml >/dev/null && cat /sdcard/e2e.xml").await?;
    Ok(ler_tela(&xml))
}

pub async fn tocar_em((x, y): (i32, i32)) -> Result<()> {
    shell(&format!("input tap {x} {y}")).await.map(drop)
}

/// Quantos pontos da tela estão magenta (`screencap` sem formato: cabeçalho e RGBA).
pub async fn pontos_magenta() -> Result<usize> {
    let foto = rodar(&["exec-out", "screencap"]).await?;
    let magenta = |p: &&[u8; 4]| p[0] > 200 && p[1] < 60 && p[2] > 200;
    // O cabeçalho tem 12 ou 16 bytes, múltiplo de 4 nos dois casos.
    Ok(foto.as_chunks::<4>().0.iter().filter(magenta).count())
}

/// Relê a tela até `procurar` achar (a WebView demora a publicar a árvore).
pub async fn esperar<T>(
    o_que: &str,
    prazo: Duration,
    procurar: impl Fn(&[Elemento]) -> Option<T>,
) -> Result<T> {
    let fim = Instant::now() + prazo;
    loop {
        let visto = match tela().await {
            Ok(t) => match procurar(&t) {
                Some(v) => return Ok(v),
                None => textos(&t),
            },
            Err(e) => format!("{e:#}"),
        };
        if Instant::now() > fim {
            bail!("não apareceu {o_que}; na tela: {visto}");
        }
        tokio::time::sleep(PAUSA).await;
    }
}

/// Como `esperar`, para um ponto que se vai tocar: só vale com duas leituras iguais seguidas.
/// Com o teclado fechando, a árvore da WebView ainda traz o lugar antigo, e o toque caía nos
/// botões do Android.
pub async fn esperar_parado(
    o_que: &str,
    prazo: Duration,
    procurar: impl Fn(&[Elemento]) -> Option<(i32, i32)>,
) -> Result<(i32, i32)> {
    let antes = std::cell::Cell::new(None);
    esperar(o_que, prazo, |t| {
        let agora = procurar(t);
        agora.filter(|_| antes.replace(agora) == agora)
    })
    .await
}

pub fn textos(t: &[Elemento]) -> String {
    let t: Vec<_> = t
        .iter()
        .flat_map(|e| [e.texto.as_str(), e.descricao.as_str()])
        .filter(|s| !s.is_empty())
        .collect();
    t.join(" | ")
}

pub async fn esperar_texto(texto: &str, prazo: Duration) -> Result<()> {
    esperar(texto, prazo, |t| {
        achar(t, &Alvo::Texto(texto.into())).map(drop)
    })
    .await
}

pub async fn tocar(texto: &str) -> Result<()> {
    let onde = esperar_parado(texto, PRAZO, |t| {
        achar(t, &Alvo::Texto(texto.into())).map(Elemento::centro)
    })
    .await?;
    tocar_em(onde).await
}

/// Escreve no campo de número `n` da tela, a partir de zero.
pub async fn escrever(n: usize, texto: &str) -> Result<()> {
    let onde = esperar(&format!("o campo {}", n + 1), PRAZO, |t| {
        let mut campos = t.iter().filter(|e| e.editavel() && e.visivel());
        campos.nth(n).map(Elemento::centro)
    })
    .await?;
    tocar_em(onde).await?;
    tokio::time::sleep(PAUSA).await;
    shell(&format!("input text '{texto}'")).await.map(drop)
}
