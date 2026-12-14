//! F56.1 num site de verdade: busca na Wikipédia em português. O navegador (sem janela)
//! digita um termo na caixa de busca, as chamadas de sugestão viram conector, e o conector
//! repete a busca com outro termo sem navegador, compara com a gravação e só então aceita.
//!
//! Precisa de Chrome/Chromium/Edge e de internet. Rode com:
//! `cargo run -p zylos-exemplos --example 22_conector_site_real`

use std::time::Duration;

use zylos_browser::cdp::{Navegador, OpcoesNavegador};
use zylos_browser::conector::{aceito, aprovar, argumentos_de_texto, gerar, preencher, verificar};
use zylos_browser::gravador::Gravador;
use zylos_browser::rede::{digitados_dos_passos, CapturaRede};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let nav = Navegador::abrir(&OpcoesNavegador::default()).await?;
    let aba = nav.nova_aba().await?;
    aba.navegar("https://pt.wikipedia.org/wiki/Wikip%C3%A9dia:P%C3%A1gina_principal")
        .await?;
    let g = Gravador::comecar(&aba, Default::default()).await?;
    let rede = CapturaRede::comecar(&aba).await?;

    let caixa = aba
        .localizar(Some("input[name=search]"), None)
        .await
        .map_err(|e| anyhow::anyhow!("caixa de busca: {e}"))?;
    aba.digitar(&caixa, "Rio de Janeiro", true).await?;
    tokio::time::sleep(Duration::from_secs(3)).await;
    aba.tecla("Tab").await?;
    tokio::time::sleep(Duration::from_millis(500)).await;

    let passos = g.parar().await;
    let trocas = rede.parar(&aba).await;
    let digitados = digitados_dos_passos(&passos);
    println!(
        "{} passo(s), {} chamada(s) de rede, digitados: {digitados:?}",
        passos.len(),
        trocas.len()
    );
    let mut conectores = gerar(&trocas, &digitados);
    for c in &conectores {
        let ps: Vec<_> = c.parametros.iter().map(|p| p.nome.as_str()).collect();
        println!(
            "conector {}: {} {} parâmetros {ps:?}",
            c.nome, c.metodo, c.url_modelo
        );
    }
    let c = conectores
        .iter_mut()
        .find(|c| !c.parametros.is_empty())
        .ok_or_else(|| anyhow::anyhow!("nenhuma chamada de API levou o termo digitado"))?;
    let nome = c.parametros[0].nome.clone();
    let args = argumentos_de_texto(c, &[(nome, "Lisboa".into())]).map_err(anyhow::Error::msg)?;
    let (metodo, url, cabecalhos, corpo) = preencher(c, &args).map_err(anyhow::Error::msg)?;
    // A política de User-Agent da Wikimedia pede um nome com contato; sem isso, os IPs de
    // nuvem (runners do CI) levam 429 com facilidade.
    let cliente = reqwest::Client::builder()
        .user_agent("zylos-exemplo-22/1.0 (+https://github.com/vmcosta01/zylos-next)")
        .redirect(reqwest::redirect::Policy::none())
        .build()?;
    // 429 = limite de pedidos do site: espera o que ele pede (Retry-After, até 30 s) e tenta
    // de novo, no máximo 3 vezes.
    let mut tentativa = 0;
    let (status, texto) = loop {
        let mut pedido = cliente.request(reqwest::Method::from_bytes(metodo.as_bytes())?, &url);
        for (k, v) in &cabecalhos {
            pedido = pedido.header(k, v);
        }
        if let Some(corpo) = corpo.clone() {
            pedido = pedido.body(corpo);
        }
        let resp = pedido.send().await?;
        let status = resp.status().as_u16();
        let espera = resp
            .headers()
            .get(reqwest::header::RETRY_AFTER)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.trim().parse::<u64>().ok())
            .unwrap_or(5 << tentativa)
            .min(30);
        let texto = resp.text().await?;
        if status != 429 || tentativa == 3 {
            break (status, texto);
        }
        tentativa += 1;
        println!("429 do site; nova tentativa {tentativa}/3 em {espera} s");
        tokio::time::sleep(Duration::from_secs(espera)).await;
    };
    println!(
        "repetido sem navegador: {url} → {status}, {} bytes",
        texto.len()
    );
    let v = verificar(c, "agora", status, &texto).clone();
    println!("diferenças da gravação: {:?}", v.diferencas);
    anyhow::ensure!(
        texto.contains("Lisboa"),
        "a resposta não trouxe Lisboa ({status}): {}",
        texto.chars().take(300).collect::<String>()
    );
    anyhow::ensure!(v.diferencas.is_empty(), "verificação falhou");
    aprovar(c, "exemplo-22").map_err(anyhow::Error::msg)?;
    anyhow::ensure!(aceito(c));
    println!("OK: conector {} aceito.", c.nome);
    Ok(())
}
