//! Teste de navegador do cockpit (F23.4).
//!
//! Sobe o gateway de verdade (pasta de dados temporária, modo local sem login), serve o
//! `dist/` do Trunk apontando para ele, abre o Chrome sem janela pelo `chromedriver` e, para
//! cada aba de [`Tab::ALL`]: clica no item da barra lateral, espera o painel carregar e confere
//! que **nenhum erro apareceu no console** e **nenhuma requisição ao gateway voltou 4xx/5xx
//! ou falhou**. Salva uma captura de tela por aba e um relatório (`relatorio.md`/`.json`).
//!
//! Com `--inventario <arquivo.md>` também escreve o inventário das abas (F23.1): as rotas que
//! cada aba chamou de verdade, com o status.
//!
//! Com `--ligar [--pasta DIR]` não testa nada: deixa o zylos isolado no ar, com um modelo de
//! mentira que segue um roteiro, para alguém usar e tentar quebrar (skill `conferir-pronto`).
//!
//! Variáveis (todas opcionais):
//! - `ZYLOS_NAV_DIST`: pasta do cockpit compilado (padrão `apps/zylos-cockpit/dist`);
//! - `ZYLOS_NAV_GATEWAY`: binário do gateway (padrão `target/debug/zylos-gateway`);
//! - `ZYLOS_NAV_SAIDA`: onde gravar capturas e relatório (padrão `target/navegador`);
//! - `ZYLOS_NAV_ABAS`: só estas abas (classes separadas por vírgula, ex.: `tab-chat,tab-skills`);
//! - `ZYLOS_NAV_DALTONISMO=0`: não grava as simulações de daltonismo (F61.12) em `daltonismo/`;
//! - `CHROMEDRIVER` e `CHROME_BIN`: caminhos do driver e do navegador.

#![forbid(unsafe_code)]

mod daltonismo;
mod ligar;
mod relatorio;
mod servidores;
mod webdriver;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use zylos_cockpit::tabs::Tab;

use relatorio::{Aba, Requisicao};
use webdriver::Sessao;

/// Quanto esperar, no máximo, um painel sair do estado de carregando.
const TEMPO_PAINEL: Duration = Duration::from_secs(20);

fn var(nome: &str, padrao: &str) -> String {
    std::env::var(nome)
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| padrao.to_string())
}

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let inventario = args
        .iter()
        .position(|a| a == "--inventario")
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from);

    let raiz = raiz_do_repo();
    let dist = raiz.join(var("ZYLOS_NAV_DIST", "apps/zylos-cockpit/dist"));
    let gateway = raiz.join(var("ZYLOS_NAV_GATEWAY", "target/debug/zylos-gateway"));
    let saida = raiz.join(var("ZYLOS_NAV_SAIDA", "target/navegador"));
    if !dist.join("index.html").exists() {
        bail!(
            "não achei {}/index.html: rode `trunk build` em apps/zylos-cockpit",
            dist.display()
        );
    }

    if args.iter().any(|a| a == "--ligar") {
        let pasta = match args.iter().position(|a| a == "--pasta") {
            Some(i) => Some(PathBuf::from(
                args.get(i + 1).context("falta a pasta depois de --pasta")?,
            )),
            None => None,
        };
        return ligar::ligar(&gateway, &dist, pasta).await;
    }

    std::fs::create_dir_all(&saida)?;
    let gw = servidores::Gateway::subir(&gateway, &saida).await?;
    let site = servidores::subir_site(&dist, &gw.url).await?;
    let driver = servidores::Chromedriver::subir(&var("CHROMEDRIVER", "chromedriver")).await?;
    let chrome = std::env::var("CHROME_BIN").ok().filter(|c| !c.is_empty());
    let s = Sessao::abrir(driver.porta, chrome.as_deref()).await?;

    let resultado = rodar(&s, &site, &gw.url, gw.dados.path(), &saida).await;
    s.fechar().await;
    let abas = resultado?;

    let md = relatorio::markdown(&abas);
    std::fs::write(saida.join("relatorio.md"), &md)?;
    std::fs::write(
        saida.join("relatorio.json"),
        serde_json::to_string_pretty(&relatorio::json(&abas))?,
    )?;
    if let Some(caminho) = inventario {
        let caminho = if caminho.is_absolute() {
            caminho
        } else {
            raiz.join(caminho)
        };
        std::fs::write(&caminho, relatorio::inventario(&abas))?;
        println!("inventário em {}", caminho.display());
    }
    println!("{md}");

    let ruins: Vec<_> = abas.iter().filter(|a| !a.ok()).map(|a| a.classe).collect();
    if !ruins.is_empty() {
        bail!(
            "{} de {} abas com erro: {}",
            ruins.len(),
            abas.len(),
            ruins.join(", ")
        );
    }
    println!("{} de {} abas sem erro", abas.len(), abas.len());
    Ok(())
}

/// A raiz do repositório (onde está o `Cargo.toml` do workspace).
fn raiz_do_repo() -> PathBuf {
    let aqui = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    aqui.ancestors()
        .find(|p| p.join("Cargo.lock").exists())
        .map(PathBuf::from)
        .unwrap_or(aqui)
}

async fn rodar(
    s: &Sessao,
    site: &str,
    gateway: &str,
    dados: &std::path::Path,
    saida: &std::path::Path,
) -> Result<Vec<Aba>> {
    // Primeira visita: o assistente inicial abre sozinho. Marca como feito e recarrega,
    // como quem já passou por ele.
    // F23.7: tempo até interativo, medido na própria página (`performance.now()` desde a
    // navegação). Frio = primeira visita, sem cache, até a casca montar; quente = visita
    // seguinte, até a barra lateral e o painel principal sem esqueleto.
    // Mede como numa máquina mais fraca: CPU 4x mais lenta e rede de 20 Mbit/s com 40 ms.
    s.cdp("Emulation.setCPUThrottlingRate", json!({"rate": 4}))
        .await?;
    s.cdp("Network.enable", json!({})).await?;
    s.cdp(
        "Network.emulateNetworkConditions",
        json!({"offline": false, "latency": 40,
               "downloadThroughput": 2_500_000, "uploadThroughput": 1_250_000}),
    )
    .await?;
    s.ir(site).await?;
    let frio = medir_interativo(s, "document.querySelector('.shell-layout')")
        .await
        .context("o cockpit não montou")?;
    // Com todas as áreas da lateral abertas, cada tela fica a um clique (as experimentais
    // também, com a marca "beta").
    let areas: Vec<Value> = zylos_cockpit::tabs::Area::ALL
        .iter()
        .map(|a| json!(zylos_cockpit::components::collapsible_sidebar::chave_area_aberta(*a)))
        .collect();
    s.script(
        "localStorage.setItem(arguments[0], '1'); localStorage.setItem(arguments[1], 'true');
         for (const k of arguments[2]) localStorage.setItem(k, 'true');",
        vec![
            json!(zylos_cockpit::components::assistente_inicial::CHAVE_FEITO),
            json!(zylos_cockpit::tabs::CHAVE_MODO_AVANCADO),
            json!(areas),
        ],
    )
    .await?;
    s.ir(site).await?;
    let quente = medir_interativo(
        s,
        "(() => { const m = document.querySelector('#main-content');
                  return document.querySelector('.sidebar-groups') && m && m.children.length
                    && !m.querySelector('.skeleton-card, .skeleton-grid, [aria-busy=\"true\"]'); })()",
    )
    .await
    .context("a barra lateral e o painel não apareceram")?;
    let limite_ms: u64 = std::env::var("ZYLOS_NAV_INTERATIVO_MS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3000);
    println!("tempo até interativo: frio {frio} ms, quente {quente} ms (limite {limite_ms} ms)");
    let interativo = frio.max(quente);
    s.cdp("Emulation.setCPUThrottlingRate", json!({"rate": 1}))
        .await?;
    s.cdp(
        "Network.emulateNetworkConditions",
        json!({"offline": false, "latency": 0, "downloadThroughput": -1, "uploadThroughput": -1}),
    )
    .await?;
    esperar_quieto(s).await;
    // O que aconteceu na abertura conta para a primeira aba (o Chat).
    let mut pendentes_console = s.log("browser").await?;
    let mut pendentes_rede = s.log("performance").await?;

    let filtro: Option<Vec<String>> = std::env::var("ZYLOS_NAV_ABAS")
        .ok()
        .filter(|v| !v.is_empty())
        .map(|v| v.split(',').map(|x| x.trim().to_string()).collect());

    // F23.6: axe-core (WCAG 2 A e AA) em cada aba; `ZYLOS_NAV_AXE` aponta o `axe.min.js`.
    // Sem ele o teste para, a não ser que `ZYLOS_NAV_SEM_AXE=1` diga que é de propósito.
    let axe = match std::env::var("ZYLOS_NAV_AXE")
        .ok()
        .filter(|v| !v.is_empty())
    {
        Some(p) => Some(std::fs::read_to_string(&p).with_context(|| format!("ler {p}"))?),
        None if std::env::var("ZYLOS_NAV_SEM_AXE").is_ok_and(|v| v == "1") => {
            eprintln!("aviso: sem axe-core (ZYLOS_NAV_SEM_AXE=1), acessibilidade não conferida");
            None
        }
        None => bail!(
            "ZYLOS_NAV_AXE não definida: aponte o axe.min.js (ou ZYLOS_NAV_SEM_AXE=1 para pular a acessibilidade)"
        ),
    };

    let mut abas = vec![Aba {
        classe: "abertura",
        chave: "tab.chat",
        erros_console: Vec::new(),
        requisicoes: Vec::new(),
        erros_teste: if interativo > limite_ms {
            vec![format!(
                "tempo até interativo {interativo} ms passa de {limite_ms} ms"
            )]
        } else {
            Vec::new()
        },
        tempo_ms: interativo,
        texto: String::new(),
    }];
    for tab in Tab::ALL {
        let classe = tab.css_class();
        if let Some(f) = &filtro {
            if !f.iter().any(|x| x == classe) {
                continue;
            }
        }
        let inicio = Instant::now();
        let mut erros_teste = Vec::new();
        let seletor = format!(".sidebar-item.{classe}");
        match s.esperar(&seletor, Duration::from_secs(5)).await {
            Ok(botao) => {
                if let Err(e) = botao.clicar().await {
                    // Um item fora da tela ou coberto: clica pelo DOM, como o teclado faria.
                    let _ = s
                        .script(
                            "document.querySelector(arguments[0]).click()",
                            vec![json!(seletor)],
                        )
                        .await;
                    let _ = e;
                }
            }
            Err(e) => erros_teste.push(format!("item da barra lateral não achado: {e}")),
        }
        if let Err(e) = s
            .esperar(
                &format!(".sidebar-item.{classe}.active"),
                Duration::from_secs(5),
            )
            .await
        {
            erros_teste.push(format!("a aba não ficou ativa: {e}"));
        }
        if let Err(e) = esperar_painel(s).await {
            erros_teste.push(e.to_string());
        }
        esperar_quieto(s).await;
        match nomes_na_navegacao(s, tab).await {
            Ok(v) => erros_teste.extend(v),
            Err(e) => erros_teste.push(format!("nomes da navegação: {e}")),
        }
        let tempo_ms = inicio.elapsed().as_millis() as u64;
        if let Some(axe) = &axe {
            match acessibilidade(s, axe).await {
                Ok(v) => erros_teste.extend(v),
                Err(e) => erros_teste.push(format!("acessibilidade: o axe não rodou: {e}")),
            }
        }

        let png = s.tela().await.unwrap_or_default();
        let slug = classe.trim_start_matches("tab-");
        if !png.is_empty() {
            // F61.12: a mesma tela como quem tem daltonismo a veria (meia escala).
            if var("ZYLOS_NAV_DALTONISMO", "1") != "0" {
                let pasta = saida.join("daltonismo");
                std::fs::create_dir_all(&pasta)?;
                for t in daltonismo::Tipo::TODOS {
                    match daltonismo::simular_png(&png, t) {
                        Ok(b) => std::fs::write(pasta.join(format!("{slug}-{}.png", t.nome())), b)?,
                        Err(e) => erros_teste.push(format!("daltonismo: {e:#}")),
                    }
                }
            }
            std::fs::write(saida.join(format!("{slug}.png")), png)?;
        }
        let mut console = std::mem::take(&mut pendentes_console);
        console.extend(s.log("browser").await?);
        let mut rede = std::mem::take(&mut pendentes_rede);
        rede.extend(s.log("performance").await?);

        let texto = s
            .script(
                "const m = document.querySelector('#main-content'); return m ? m.innerText.slice(0, 600) : '';",
                vec![],
            )
            .await
            .ok()
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or_default();

        abas.push(Aba {
            classe,
            chave: tab.chave(),
            erros_console: erros_de_console(&console),
            requisicoes: requisicoes(&rede, gateway),
            erros_teste,
            tempo_ms,
            texto,
        });
        let a = abas.last().unwrap();
        println!(
            "{} {classe} ({} ms, {} requisições)",
            if a.ok() { "ok " } else { "ERRO" },
            a.tempo_ms,
            a.requisicoes.len()
        );
    }
    if filtro.is_none() {
        abas.push(parado(s, gateway).await?);
        abas.push(jornadas(s, gateway, dados, axe.as_deref(), saida).await?);
    }
    Ok(abas)
}

/// O item da barra lateral mostra o nome da aba, e nenhum texto da barra ou do cabeçalho é uma
/// chave crua (`tab.chat`), que é o que o `I18n::t` devolve quando não acha a tradução.
async fn nomes_na_navegacao(s: &Sessao, tab: Tab) -> Result<Vec<String>> {
    let v = s
        .script(
            r"const item = document.querySelector(arguments[0]);
              const cruas = [];
              for (const raiz of document.querySelectorAll('nav.collapsible-sidebar, header')) {
                const textos = document.createTreeWalker(raiz, NodeFilter.SHOW_TEXT);
                while (textos.nextNode()) {
                  const t = textos.currentNode.data.trim();
                  if (/^(tab|area|nav|health|error|empty|theme|agent|app)(\.[a-z_]+)+$/.test(t)) cruas.push(t);
                }
              }
              return { nome: item ? item.textContent.trim() : null, cruas };",
            vec![json!(format!(
                ".sidebar-item.{} .item-label",
                tab.css_class()
            ))],
        )
        .await?;
    let mut erros = Vec::new();
    if v["nome"] != tab.nome() {
        erros.push(format!(
            "a barra lateral mostra {} em vez de {:?}",
            v["nome"],
            tab.nome()
        ));
    }
    if v["cruas"].as_array().is_none_or(|c| !c.is_empty()) {
        erros.push(format!("chaves sem tradução na navegação: {}", v["cruas"]));
    }
    Ok(erros)
}

/// Quanto tempo o cockpit fica parado no Chat no fim, procurando consultas que vazaram.
const TEMPO_PARADO: Duration = Duration::from_secs(12);

/// Consultas do próprio app, não de uma aba: valem em qualquer tela.
/// `GET /api/v1/bots` é a reconciliação da lista de bots a cada 30 s (`provide_chat`); cair ou
/// não dentro da janela parada depende só de quanto tempo levou a volta pelas abas.
/// `POST /api/v1/presenca` é o sinal de presença do app inteiro (F56.10, `presenca::ligar`):
/// sai quando a aba ganha ou perde o foco e a cada 30 s, em qualquer tela.
/// `GET /api/v1/hermes/desktop/relay/tela` é o aviso de que um celular está com a tela deste PC
/// (F95, `aviso_tela_celular`): a cada 3 s, em qualquer tela, para ninguém ver o PC sem aviso.
const GLOBAIS: &[&str] = &[
    "GET /api/v1/bots",
    "POST /api/v1/presenca",
    "GET /api/v1/hermes/desktop/relay/tela",
];

/// Depois de passar por todas as abas, volta ao Chat e fica parado: só podem aparecer as
/// rotas que o próprio Chat consulta. Outra rota é um painel fechado que continuou
/// consultando o gateway (laço sem limpeza, F23.5).
async fn parado(s: &Sessao, gateway: &str) -> Result<Aba> {
    let botao = s
        .esperar(".sidebar-item.tab-chat", Duration::from_secs(5))
        .await?;
    botao.clicar().await?;
    esperar_painel(s).await?;
    esperar_quieto(s).await;
    let _ = s.log("browser").await?;
    let abertura = requisicoes(&s.log("performance").await?, gateway);
    let do_chat: Vec<String> = abertura.iter().map(rota_sem_query).collect();
    tokio::time::sleep(TEMPO_PARADO).await;
    let console = s.log("browser").await?;
    let depois = requisicoes(&s.log("performance").await?, gateway);
    let mut vazadas: Vec<String> = depois
        .iter()
        .map(rota_sem_query)
        .filter(|r| {
            !r.contains("/api/v1/events") && !GLOBAIS.contains(&r.as_str()) && !do_chat.contains(r)
        })
        .collect();
    vazadas.sort();
    vazadas.dedup();
    Ok(Aba {
        classe: "parado-no-chat",
        chave: "tab.chat",
        erros_console: erros_de_console(&console),
        requisicoes: depois,
        erros_teste: vazadas
            .into_iter()
            .map(|r| format!("consulta de aba fechada continuou: {r}"))
            .collect(),
        tempo_ms: TEMPO_PARADO.as_millis() as u64,
        texto: String::new(),
    })
}

/// Milissegundos desde a navegação até `condicao` (expressão JS) ficar verdadeira.
async fn medir_interativo(s: &Sessao, condicao: &str) -> Result<u64> {
    let js = format!(
        "const fim = arguments[arguments.length - 1];
         (function olhar() {{
           if ({condicao}) {{ fim(Math.round(performance.now())); }}
           else {{ setTimeout(olhar, 10); }}
         }})();"
    );
    s.script_async(&js, vec![])
        .await?
        .as_u64()
        .context("a medida não voltou um número")
}

/// Abre a aba pela barra lateral e espera o painel.
async fn abrir_aba(s: &Sessao, classe: &str) -> Result<()> {
    s.esperar(&format!(".sidebar-item.{classe}"), Duration::from_secs(5))
        .await?
        .clicar()
        .await?;
    s.esperar(
        &format!(".sidebar-item.{classe}.active"),
        Duration::from_secs(5),
    )
    .await?;
    esperar_painel(s).await
}

/// Espera um texto aparecer no conteúdo principal.
async fn esperar_texto(s: &Sessao, texto: &str, tempo: Duration) -> Result<()> {
    let fim = Instant::now() + tempo;
    loop {
        let achou = s
            .script(
                "const m = document.querySelector('#main-content'); return !!m && m.innerText.includes(arguments[0]);",
                vec![json!(texto)],
            )
            .await
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if achou {
            return Ok(());
        }
        if Instant::now() >= fim {
            let tela = s
                .script(
                    "return document.querySelector('#main-content')?.innerText.slice(-400);",
                    vec![],
                )
                .await
                .unwrap_or_default();
            bail!("não apareceu \"{texto}\" em {tempo:?}; fim da tela: {tela}");
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

/// Usos de ponta a ponta pela interface (F23.5): o que a pessoa cria aparece de volta,
/// vindo do gateway. Cada passo que falha vira um erro do item `jornadas`.
async fn jornadas(
    s: &Sessao,
    gateway: &str,
    dados: &std::path::Path,
    axe: Option<&str>,
    saida: &std::path::Path,
) -> Result<Aba> {
    let mut erros = Vec::new();
    let _ = s.log("browser").await?;
    let _ = s.log("performance").await?;

    // Metas: criar uma meta e um resultado-chave.
    let metas = async {
        abrir_aba(s, "tab-goals").await?;
        s.achar("input[aria-label='Título da meta']")
            .await?
            .escrever("Meta do teste de navegador")
            .await?;
        clicar_botao(s, "Criar meta").await?;
        esperar_texto(s, "Meta do teste de navegador", Duration::from_secs(10)).await?;
        anyhow::Ok(())
    };
    if let Err(e) = metas.await {
        erros.push(format!("metas: {e}"));
    }

    // Personalidades: criar e achar na lista.
    let pers = async {
        abrir_aba(s, "tab-personalities").await?;
        s.achar("input[aria-label='Identificador']")
            .await?
            .escrever("teste-navegador")
            .await?;
        s.achar("input[aria-label='Nome']")
            .await?
            .escrever("Personalidade do teste")
            .await?;
        clicar_botao(s, "Criar").await?;
        esperar_texto(s, "Personalidade do teste", Duration::from_secs(10)).await?;
        anyhow::Ok(())
    };
    if let Err(e) = pers.await {
        erros.push(format!("personalidades: {e}"));
    }

    // Caderno (F89.3): escrever uma nota ligada a outra só pelo teclado; o texto chega ao
    // gateway e a ligação aparece nos dois lados.
    let caderno = async {
        let http = reqwest::Client::new();
        let base = format!("{gateway}/api/v1/cerebro/paginas");
        http.post(&base)
            .json(&json!({"titulo": "Reforma do teste"}))
            .send()
            .await?
            .error_for_status()?;
        abrir_aba(s, "tab-caderno").await?;
        let botao = "[data-teste='caderno-nova']";
        s.esperar(botao, Duration::from_secs(10))
            .await?
            .clicar()
            .await?;
        let texto = "[data-teste='caderno-texto']";
        s.esperar(texto, Duration::from_secs(10))
            .await?
            .escrever("ver [[refor")
            .await?;
        s.esperar("[data-teste='caderno-sugestoes']", Duration::from_secs(5))
            .await?;
        s.tecla("\u{E007}").await?;
        s.tecla("!").await?;
        esperar_texto(s, "Cita: Reforma do teste", Duration::from_secs(10)).await?;
        let v: Value = http
            .get(format!("{base}?q=reforma"))
            .send()
            .await?
            .json()
            .await?;
        if !v.to_string().contains("ver [[Reforma do teste]]!") {
            bail!("a nota não chegou ao gateway: {v}");
        }
        // F89.8: o mapa mostra as duas ligadas, a busca acha a nota, e as vistas abrem.
        s.esperar("[data-teste='vista-mapa']", Duration::from_secs(5))
            .await?
            .clicar()
            .await?;
        s.esperar(
            "[data-teste='cerebro-mapa'] circle",
            Duration::from_secs(10),
        )
        .await?;
        s.esperar("[data-teste='vista-busca']", Duration::from_secs(5))
            .await?
            .clicar()
            .await?;
        s.esperar("[data-teste='cerebro-pergunta']", Duration::from_secs(5))
            .await?
            .escrever("reforma do teste\u{E007}")
            .await?;
        s.esperar(
            "[data-teste='cerebro-achados'] details",
            Duration::from_secs(20),
        )
        .await?;
        s.esperar("[data-teste='vista-mudancas']", Duration::from_secs(5))
            .await?
            .clicar()
            .await?;
        s.esperar("[data-teste='cerebro-escrita']", Duration::from_secs(5))
            .await?;
        s.esperar("[data-teste='vista-notas']", Duration::from_secs(5))
            .await?
            .clicar()
            .await?;
        s.esperar("[data-teste='caderno-item']", Duration::from_secs(5))
            .await?;
        anyhow::Ok(())
    };
    if let Err(e) = caderno.await {
        erros.push(format!("caderno: {e}"));
    }

    // Página publicada (42.14): abrir o projeto mostra a lista, com o link.
    let publicada = async {
        let r = reqwest::Client::new()
            .post(format!("{gateway}/api/v1/empresas"))
            .json(&json!({
                "nome": "projeto-navegador", "missao": "Teste",
                "cargos": [{"id": "coord", "titulo": "Coordenador", "bot": servidores::BOT_DO_TESTE}],
            }))
            .send()
            .await?;
        if !r.status().is_success() {
            bail!("criar o projeto: {}", r.text().await?);
        }
        // Só um bot publica: aqui a página vai direto para a pasta do projeto.
        let pasta = dados.join("empresas/projeto-navegador/artefatos");
        std::fs::create_dir_all(&pasta)?;
        std::fs::write(pasta.join("pagina.html"), "<p>oi</p>")?;
        let ficha = json!({
            "slug": "pagina", "titulo": "Página do teste", "versao": 1,
            "publicado_em": "2026-01-01T00:00:00Z",
        });
        std::fs::write(pasta.join("pagina.json"), ficha.to_string())?;
        abrir_aba(s, "tab-empresas").await?;
        esperar_texto(s, "projeto-navegador", Duration::from_secs(10)).await?;
        s.script(
            "[...document.querySelectorAll('.projetos-panel .run-item')]
                .find(b => b.innerText.includes('projeto-navegador')).click();",
            vec![],
        )
        .await?;
        s.esperar(
            ".projeto-artefatos a[href*='/artefatos/pagina']",
            Duration::from_secs(10),
        )
        .await?;
        anyhow::Ok(())
    };
    if let Err(e) = publicada.await {
        erros.push(format!("página publicada: {e}"));
    }

    // Janelas nativas (F85.12): abrir, percorrer e fechar só pelo teclado.
    for (nome, atalho, janela) in [
        ("paleta", "\u{E009}k", "dialog.cmd-palette-overlay"),
        ("atalhos", "\u{E009}/", "dialog.atalhos-painel"),
    ] {
        if let Err(e) = janela_pelo_teclado(s, atalho, janela).await {
            erros.push(format!("janela {nome} pelo teclado: {e}"));
        }
    }

    // Anexo com a rede caindo no meio (34.17): continua do pedaço que faltou.
    let anexo = async {
        abrir_aba(s, "tab-chat").await?;
        s.esperar("[data-teste=anexar]", Duration::from_secs(10))
            .await?;
        s.script(
            "const original = window.fetch;
             window.__pedacos = [];
             window.fetch = (p, o) => {
                 if (p.method !== 'PATCH') return original(p, o);
                 window.__pedacos.push(p.headers.get('Upload-Offset'));
                 return window.__pedacos.length === 2
                     ? Promise.reject(new TypeError('rede caiu')) : original(p, o);
             };
             const d = new DataTransfer();
             d.items.add(new File([new Uint8Array(2621440).fill(97)], 'queda.txt'));
             const c = document.querySelector('[data-teste=anexar]');
             c.files = d.files;
             c.dispatchEvent(new Event('change', { bubbles: true }));",
            vec![],
        )
        .await?;
        s.esperar("[data-teste=anexo]", Duration::from_secs(30))
            .await?;
        let pedacos = s.script("return window.__pedacos;", vec![]).await?;
        if pedacos != json!(["0", "1048576", "1048576", "2097152"]) {
            bail!("não continuou de onde parou: {pedacos}");
        }
        let v: Value = reqwest::get(format!("{gateway}/api/v1/files"))
            .await?
            .json()
            .await?;
        let inteiro = v["files"].as_array().is_some_and(|l| {
            l.iter().any(|a| {
                a["name"].as_str().is_some_and(|n| n.contains("queda"))
                    && a["size_bytes"] == 2621440
            })
        });
        if !inteiro {
            bail!("o arquivo não chegou inteiro: {v}");
        }
        anyhow::Ok(())
    };
    if let Err(e) = anexo.await {
        erros.push(format!("anexo com queda: {e}"));
    }

    // Sair da conversa antes de o quadro pedido por ela rodar, e rolar a página depois: a
    // conversa já fechada não pode dar pânico (os erros do console são cobrados no fim).
    let saida_rapida = async {
        abrir_aba(s, "tab-goals").await?;
        s.script(
            "window.__original = window.requestAnimationFrame;
             window.__quadros = [];
             window.requestAnimationFrame = f => window.__quadros.push(f);",
            vec![],
        )
        .await?;
        let aberta = async {
            abrir_aba(s, "tab-chat").await?;
            s.esperar("[data-teste=anexar]", Duration::from_secs(10))
                .await?;
            abrir_aba(s, "tab-goals").await
        }
        .await;
        let quadros = s
            .script(
                "window.requestAnimationFrame = window.__original;
                 const quadros = window.__quadros;
                 quadros.forEach(f => window.requestAnimationFrame(f));
                 window.dispatchEvent(new Event('scroll'));
                 return quadros.length;",
                vec![],
            )
            .await?;
        aberta?;
        if quadros == json!(0) {
            bail!("a conversa não pediu quadro nenhum: o teste não prova nada");
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
        anyhow::Ok(())
    };
    if let Err(e) = saida_rapida.await {
        erros.push(format!("sair da conversa: {e}"));
    }

    // Aprovação só pelo teclado (F23.6): Tab até "Permitir uma vez" e Enter.
    let teclado = async {
        let r = reqwest::Client::new()
            .post(format!("{gateway}/api/v1/approvals"))
            .json(&json!({
                "bot_id": "teste-navegador", "tool_name": "arquivos.escrever",
                "action_category": "low_risk", "summary": "Pedido do teste de teclado",
            }))
            .send()
            .await?;
        if !r.status().is_success() {
            bail!("criar o pedido de aprovação: {}", r.status());
        }
        abrir_aba(s, "tab-hitl").await?;
        esperar_texto(s, "Pedido do teste de teclado", Duration::from_secs(10)).await?;
        s.script(
            "document.activeElement && document.activeElement.blur(); document.body.focus();",
            vec![],
        )
        .await?;
        let mut achou = false;
        for _ in 0..120 {
            s.tecla("\u{E004}").await?;
            let no_botao = s
                .script(
                    "return !!document.activeElement && document.activeElement.matches('.approval-btn-approve');",
                    vec![],
                )
                .await?
                .as_bool()
                .unwrap_or(false);
            if no_botao {
                achou = true;
                break;
            }
        }
        if !achou {
            bail!("\"Permitir uma vez\" não recebe foco pelo Tab");
        }
        s.tecla("\u{E007}").await?;
        let fim = Instant::now() + Duration::from_secs(10);
        loop {
            let v: serde_json::Value = reqwest::Client::new()
                .get(format!("{gateway}/api/v1/aprovacoes?estado=pendente"))
                .send()
                .await?
                .json()
                .await?;
            let pendentes = v["aprovacoes"].as_array().map(|a| a.len()).unwrap_or(0);
            if pendentes == 0 {
                break;
            }
            if Instant::now() >= fim {
                bail!("o Enter no botão não decidiu o pedido ({pendentes} pendente)");
            }
            tokio::time::sleep(Duration::from_millis(300)).await;
        }
        anyhow::Ok(())
    };
    if let Err(e) = teclado.await {
        erros.push(format!("aprovação pelo teclado: {e}"));
    }

    // F56.17: abas principais pelo teclado (padrão de `tablist`): só uma no Tab, → e End
    // trocam de aba e levam o foco junto. Na tela larga a casca esconde as abas do cabeçalho
    // (a navegação fica na lateral), então a jornada usa a barra de baixo, em largura de
    // celular.
    s.cdp(
        "Emulation.setDeviceMetricsOverride",
        json!({"width": 400, "height": 800, "deviceScaleFactor": 1, "mobile": false}),
    )
    .await?;
    let abas = async {
        let estado = r#"
            const abas = [...document.querySelectorAll('.bottom-tabs-list [role=tab]')];
            const a = document.activeElement;
            return {
              n: abas.length,
              no_tab: abas.filter(b => b.tabIndex === 0).length,
              foco: abas.indexOf(a),
              selecionada: abas.findIndex(b => b.getAttribute('aria-selected') === 'true'),
            };"#;
        // Clicar a aba Chat monta a conversa, que leva o foco para a caixa de texto: o foco
        // volta para a aba depois, como faria quem chega nela pelo Tab.
        s.script(
            "document.querySelector('.bottom-tabs-list [role=tab]').click();",
            vec![],
        )
        .await?;
        tokio::time::sleep(Duration::from_millis(800)).await;
        s.script(
            "document.querySelector('.bottom-tabs-list [role=tab][aria-selected=true]').focus();",
            vec![],
        )
        .await?;
        tokio::time::sleep(Duration::from_millis(300)).await;
        let v = s.script(estado, vec![]).await?;
        if v["n"].as_u64().unwrap_or(0) < 2 || v["no_tab"] != 1 || v["foco"] != 0 {
            bail!("antes das setas: {v}");
        }
        s.tecla("\u{E014}").await?; // →
        tokio::time::sleep(Duration::from_millis(300)).await;
        let v = s.script(estado, vec![]).await?;
        if v["foco"] != 1 || v["selecionada"] != 1 || v["no_tab"] != 1 {
            bail!("→ não levou à segunda aba: {v}");
        }
        s.tecla("\u{E010}").await?; // End
        tokio::time::sleep(Duration::from_millis(300)).await;
        let v = s.script(estado, vec![]).await?;
        let ultima = v["n"].as_u64().unwrap_or(0).saturating_sub(1);
        if v["foco"].as_u64() != Some(ultima) || v["selecionada"].as_u64() != Some(ultima) {
            bail!("End não levou à última aba: {v}");
        }
        s.tecla("\u{E014}").await?; // → na última volta à primeira
        tokio::time::sleep(Duration::from_millis(300)).await;
        let v = s.script(estado, vec![]).await?;
        if v["foco"] != 0 || v["selecionada"] != 0 {
            bail!("→ na última não voltou à primeira: {v}");
        }
        anyhow::Ok(())
    };
    let resultado = abas.await;
    s.cdp("Emulation.clearDeviceMetricsOverride", json!({}))
        .await?;
    if let Err(e) = resultado {
        erros.push(format!("abas pelo teclado: {e}"));
    }

    // F23.9: rastro em cascata, bifurcar daqui e comparar duas execuções, numa execução de
    // verdade (bot com modelo falso: pensa, chama a calculadora, responde).
    let rastro = async {
        let http = reqwest::Client::new();
        let r: Value = http
            .post(format!(
                "{gateway}/api/v1/bots/{}/executar",
                servidores::BOT_DO_TESTE
            ))
            .json(&json!({"tarefa": "Quanto é 17 vezes 23?"}))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        let id = r["execucao_id"]
            .as_str()
            .or_else(|| r["id"].as_str())
            .context("a execução não voltou o id")?
            .to_string();
        let fim = Instant::now() + Duration::from_secs(20);
        loop {
            let e: Value = http
                .get(format!("{gateway}/api/v1/execucoes/{id}"))
                .send()
                .await?
                .json()
                .await?;
            match e["estado"].as_str() {
                Some("concluida") => break,
                Some("falhou") => bail!("a execução falhou: {}", e["erro"]),
                _ if Instant::now() >= fim => bail!("a execução não terminou: {}", e["estado"]),
                _ => tokio::time::sleep(Duration::from_millis(200)).await,
            }
        }
        abrir_aba(s, "tab-execucoes").await?;
        s.esperar(".runs-list .run-item", Duration::from_secs(10))
            .await?
            .clicar()
            .await?;
        // Raiz + 3 passos (pensou, calculadora, respondeu).
        let fim = Instant::now() + Duration::from_secs(10);
        loop {
            let n = s
                .script(
                    "return document.querySelectorAll('.rastro-cascata li').length",
                    vec![],
                )
                .await?
                .as_u64()
                .unwrap_or(0);
            if n >= 4 {
                break;
            }
            if Instant::now() >= fim {
                bail!("a cascata mostrou {n} spans (esperava 4)");
            }
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
        esperar_texto(
            s,
            "execute_tool matematica.calcular",
            Duration::from_secs(5),
        )
        .await?;
        // Abre o passo 2 (a ferramenta) e bifurca dali.
        s.achar(".rastro-cascata li:nth-child(3) .rastro-linha")
            .await?
            .clicar()
            .await?;
        clicar_botao(s, "Bifurcar daqui (passo 2)").await?;
        esperar_texto(s, "Bifurcada de", Duration::from_secs(15)).await?;
        // Compara a bifurcada com a original.
        let ok = s
            .script(
                "const sel = document.querySelector('select[aria-label=\"Comparar com outra execução\"]');
                 if (!sel || sel.options.length < 2) return false;
                 sel.value = sel.options[1].value;
                 sel.dispatchEvent(new Event('change', {bubbles: true}));
                 return true;",
                vec![],
            )
            .await?;
        if ok != json!(true) {
            bail!("não achei outra execução para comparar");
        }
        s.esperar(".tabela-comparacao", Duration::from_secs(10))
            .await?;
        esperar_texto(s, "Tokens de entrada", Duration::from_secs(5)).await?;
        let _ = std::fs::write(saida.join("rastro.png"), s.tela().await.unwrap_or_default());
        // A tela com execução aberta, cascata e comparação também passa no axe.
        if let Some(axe) = axe {
            let v = acessibilidade(s, axe).await?;
            if !v.is_empty() {
                bail!("{}", v.join("; "));
            }
        }
        Ok::<(), anyhow::Error>(())
    };
    if let Err(e) = rastro.await {
        erros.push(format!("rastro: {e}"));
    }

    // F14.8: o livro de evidências com dados de verdade. A execução do `rastro` chamou a
    // calculadora, e cada chamada de ferramenta vira uma entrada assinada. A tela mostra a
    // entrada, "Verificar cadeia" diz que está íntegra e "Exportar JSONL" oferece o download.
    let livro = async {
        abrir_aba(s, "tab-evidence-ledger").await?;
        s.esperar(
            ".evidence-ledger-panel .timeline-step",
            Duration::from_secs(15),
        )
        .await?;
        esperar_texto(s, "matematica", Duration::from_secs(5)).await?;
        clicar_botao(s, "Verificar cadeia").await?;
        s.esperar(
            ".evidence-ledger-panel .success-banner",
            Duration::from_secs(10),
        )
        .await?;
        esperar_texto(s, "Cadeia íntegra", Duration::from_secs(5)).await?;
        clicar_botao(s, "Exportar JSONL").await?;
        s.esperar(
            ".evidence-ledger-panel a[download='evidencias.jsonl']",
            Duration::from_secs(10),
        )
        .await?;
        let _ = std::fs::write(saida.join("livro.png"), s.tela().await.unwrap_or_default());
        if let Some(axe) = axe {
            let v = acessibilidade(s, axe).await?;
            if !v.is_empty() {
                bail!("{}", v.join("; "));
            }
        }
        Ok::<(), anyhow::Error>(())
    };
    if let Err(e) = livro.await {
        erros.push(format!("livro: {e}"));
    }

    // 90.5: Preferências mostra o que vem desligado; ligar vale na reabertura e dá para voltar.
    let recursos = async {
        abrir_aba(s, "tab-preferencias").await?;
        esperar_texto(s, "O que vem desligado", Duration::from_secs(10)).await?;
        let clicar_e_conferir = |ligado: bool| async move {
            s.esperar(
                "[data-teste='recurso-lembranca-botao']:not([disabled])",
                Duration::from_secs(10),
            )
            .await?;
            s.script(
                "document.querySelector(\"[data-teste='recurso-lembranca-botao']\").click();",
                vec![],
            )
            .await?;
            let fim = std::time::Instant::now() + Duration::from_secs(10);
            loop {
                let aviso = s
                    .script(
                        "return !!document.querySelector(\"[data-teste='recurso-lembranca-reabrir']\");",
                        vec![],
                    )
                    .await?;
                if aviso == json!(ligado) {
                    break;
                }
                if std::time::Instant::now() >= fim {
                    bail!("o aviso de reabrir não acompanhou o botão (ligado: {ligado})");
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            let lista: Value = reqwest::Client::new()
                .get(format!("{gateway}/api/v1/recursos"))
                .send()
                .await?
                .error_for_status()?
                .json()
                .await?;
            let guardado = lista["recursos"]
                .as_array()
                .and_then(|r| r.iter().find(|r| r["id"] == "lembranca"))
                .map(|r| r["ligado_depois"].clone());
            if guardado != Some(json!(ligado)) {
                bail!("o servidor guardou {guardado:?}, e não {ligado}");
            }
            Ok::<(), anyhow::Error>(())
        };
        clicar_e_conferir(true).await?;
        clicar_e_conferir(false).await
    };
    if let Err(e) = recursos.await {
        erros.push(format!("recursos: {e}"));
    }

    // F23.8: trocar para inglês em Preferências recarrega a tela em inglês (módulo principal
    // e o `extras`), e voltar deixa tudo em português de novo.
    let idioma = async {
        let trocar = |codigo: &'static str| async move {
            abrir_aba(s, "tab-preferencias").await?;
            let ok = s
                .script(
                    "const sel = [...document.querySelectorAll('select')].find(x => x.querySelector('option[value=\"en-US\"]'));
                     if (!sel) return false;
                     window.__zylosAntesDaTroca = true;
                     sel.value = arguments[0];
                     sel.dispatchEvent(new Event('change', {bubbles: true}));
                     return true;",
                    vec![json!(codigo)],
                )
                .await?;
            if ok != json!(true) {
                bail!("não achei a escolha de idioma");
            }
            // A troca recarrega a página: a marca some quando a página nova carrega, sem espera fixa.
            let fim = std::time::Instant::now() + Duration::from_secs(30);
            loop {
                let pronto = s
                    .script(
                        "return !window.__zylosAntesDaTroca && !!document.querySelector('.sidebar-groups');",
                        vec![],
                    )
                    .await
                    .unwrap_or(json!(false));
                if pronto == json!(true) {
                    break;
                }
                if std::time::Instant::now() >= fim {
                    bail!("a página não recarregou depois da troca de idioma");
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            Ok::<(), anyhow::Error>(())
        };
        trocar("en-US").await?;
        abrir_aba(s, "tab-preferencias").await?;
        esperar_texto(s, "Language", Duration::from_secs(10)).await?;
        esperar_texto(s, "Why it is off", Duration::from_secs(10)).await?;
        abrir_aba(s, "tab-goals").await?;
        esperar_texto(s, "Create goal", Duration::from_secs(10)).await?;
        abrir_aba(s, "tab-caderno").await?;
        s.esperar("[data-teste='vista-mudancas']", Duration::from_secs(10))
            .await?
            .clicar()
            .await?;
        esperar_texto(s, "What changed this week", Duration::from_secs(10)).await?;
        trocar("pt-BR").await?;
        abrir_aba(s, "tab-goals").await?;
        esperar_texto(s, "Criar meta", Duration::from_secs(10)).await?;
        Ok::<(), anyhow::Error>(())
    };
    if let Err(e) = idioma.await {
        erros.push(format!("idioma: {e}"));
    }

    // F34.12 e F34.13: criar um gatilho e medir a velocidade, em Preferências.
    let gatilhos = async {
        // Escreve num campo como a pessoa: o valor e o aviso que a tela escuta.
        let preencher = |teste: &'static str, valor: &'static str| async move {
            let css = format!("[data-teste='{teste}']");
            s.esperar(&css, Duration::from_secs(10)).await?;
            s.script(
                "const c = document.querySelector(arguments[0]); c.value = arguments[1];
                 c.dispatchEvent(new Event(c.tagName === 'SELECT' ? 'change' : 'input', {bubbles: true}));",
                vec![json!(css), json!(valor)],
            )
            .await
        };
        let clicar = |teste: &'static str| async move {
            let css = format!("[data-teste='{teste}']");
            s.esperar(&css, Duration::from_secs(10)).await?;
            s.script(
                "document.querySelector(arguments[0]).click();",
                vec![json!(css)],
            )
            .await
        };
        abrir_aba(s, "tab-preferencias").await?;
        clicar("gatilho-novo").await?;
        preencher("gatilho-id", "ronda").await?;
        preencher("gatilho-tipo", "horario").await?;
        preencher("gatilho-dias", "*").await?;
        preencher("gatilho-hora", "08:30").await?;
        // A lista de bots chega depois do formulário.
        let opcao = format!(
            "[data-teste='gatilho-bot'] option[value='{}']",
            servidores::BOT_DO_TESTE
        );
        s.esperar(&opcao, Duration::from_secs(10)).await?;
        preencher("gatilho-bot", servidores::BOT_DO_TESTE).await?;
        preencher("gatilho-prompt", "Resuma o que mudou").await?;
        let rolar = "document.querySelector('[data-teste=\"config-gatilhos\"]').scrollIntoView();";
        s.script(rolar, vec![]).await?;
        let _ = std::fs::write(
            saida.join("gatilho-novo.png"),
            s.tela().await.unwrap_or_default(),
        );
        clicar("gatilho-salvar").await?;
        s.esperar("[data-teste='gatilho-cartao']", Duration::from_secs(10))
            .await?;
        esperar_texto(s, "todo dia às 08:30", Duration::from_secs(5)).await?;
        esperar_texto(s, "Próxima vez:", Duration::from_secs(5)).await?;
        let _ = std::fs::write(
            saida.join("gatilhos.png"),
            s.tela().await.unwrap_or_default(),
        );
        clicar("desempenho-medir").await?;
        s.esperar("[data-teste='desempenho-tecla']", Duration::from_secs(20))
            .await?;
        let rolar = "const d = document.querySelector('[data-teste=\"config-desempenho\"]'); d.scrollIntoView();
                     return d.innerText;";
        println!("{}", s.script(rolar, vec![]).await?.as_str().unwrap_or(""));
        let _ = std::fs::write(
            saida.join("desempenho.png"),
            s.tela().await.unwrap_or_default(),
        );
        Ok::<(), anyhow::Error>(())
    };
    if let Err(e) = gatilhos.await {
        erros.push(format!("gatilhos: {e}"));
    }

    // F62.6: conversa longa. Com centenas de mensagens o chat desenha só a janela visível
    // (mais uma folga), segura a posição de quem rolou para cima e segue o fim de quem está
    // no fim.
    let longa = async {
        const TOTAL: usize = 300;
        let http = reqwest::Client::new();
        let thread = conversa_do_teste(&http, gateway).await?;
        for i in 0..TOTAL {
            let (papel, linhas) = if i % 2 == 0 {
                ("user", 1)
            } else {
                ("assistant", 1 + i % 7)
            };
            let texto = (0..linhas)
                .map(|l| format!("Linha {l} da mensagem longa {i}."))
                .collect::<Vec<_>>()
                .join("\n\n");
            // O gateway limita pedidos por segundo: espera e tenta de novo no 429.
            loop {
                let r = http
                    .post(format!("{gateway}/api/v1/threads/{thread}/messages"))
                    .json(&json!({"role": papel, "content": texto}))
                    .send()
                    .await?;
                if r.status() != reqwest::StatusCode::TOO_MANY_REQUESTS {
                    r.error_for_status()?;
                    break;
                }
                tokio::time::sleep(Duration::from_millis(500)).await;
            }
        }
        // Recarrega para o chat ler a conversa inteira do gateway.
        s.script("location.reload();", vec![]).await?;
        esperar_painel(s).await?;
        abrir_aba(s, "tab-chat").await?;
        let ultima = format!("mensagem longa {}.", TOTAL - 1);
        esperar_texto(s, &ultima, Duration::from_secs(15)).await?;
        // Quem rola a conversa: a lista, se ela tem a própria barra, senão a página.
        const ROLADOR: &str = "const c = document.querySelector('.chat2-coluna');
            let e = c && c.parentElement;
            while (e && e !== document.body) {
              const o = getComputedStyle(e).overflowY;
              if ((o === 'auto' || o === 'scroll') && e.scrollHeight > e.clientHeight) break;
              e = e.parentElement;
            }
            const r = (!e || e === document.body) ? document.scrollingElement : e;";
        let desenhadas = || async {
            let v = s
                .script(
                    "const is = [...document.querySelectorAll('.chat2-item[data-i]')].map(e => +e.dataset.i);
                     return [is.length, Math.min(...is), Math.max(...is)];",
                    vec![],
                )
                .await?;
            let n = |k: usize| v[k].as_i64().unwrap_or(-1);
            anyhow::Ok((n(0), n(1), n(2)))
        };
        let (n, _, max) = desenhadas().await?;
        if n <= 0 || n as usize >= TOTAL / 2 {
            bail!("desenhou {n} de {TOTAL} mensagens (esperava só a janela)");
        }
        if max as usize != TOTAL - 1 {
            bail!("abriu sem a última mensagem (a maior desenhada é {max})");
        }
        // Rola até o começo: a janela anda e a primeira mensagem aparece.
        s.script(&format!("{ROLADOR} r.scrollTop = 0;"), vec![])
            .await?;
        let fim = Instant::now() + Duration::from_secs(5);
        loop {
            let (_, min, _) = desenhadas().await?;
            if min == 0 {
                break;
            }
            if Instant::now() >= fim {
                bail!("rolar ao começo não trouxe a primeira mensagem (menor = {min})");
            }
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
        // No meio, a posição fica onde a pessoa deixou (não pula para o fim).
        s.script(
            &format!("{ROLADOR} r.scrollTop = Math.floor((r.scrollHeight - r.clientHeight) / 2);"),
            vec![],
        )
        .await?;
        tokio::time::sleep(Duration::from_millis(800)).await;
        let posicao = || async {
            anyhow::Ok(
                s.script(
                    &format!("{ROLADOR} return [r.scrollTop, r.scrollHeight - r.clientHeight];"),
                    vec![],
                )
                .await?,
            )
        };
        let antes = posicao().await?;
        tokio::time::sleep(Duration::from_millis(800)).await;
        let depois = posicao().await?;
        let topo = |v: &Value| v[0].as_f64().unwrap_or(0.0);
        let maximo = |v: &Value| v[1].as_f64().unwrap_or(0.0);
        if (topo(&antes) - topo(&depois)).abs() > 4.0 || maximo(&depois) - topo(&depois) < 200.0 {
            bail!("no meio a rolagem não ficou parada: {antes} → {depois}");
        }
        // De volta ao fim: a última mensagem está desenhada de novo.
        s.script(&format!("{ROLADOR} r.scrollTop = r.scrollHeight;"), vec![])
            .await?;
        let fim = Instant::now() + Duration::from_secs(5);
        loop {
            let (_, _, max) = desenhadas().await?;
            if max as usize == TOTAL - 1 {
                break;
            }
            if Instant::now() >= fim {
                bail!("voltar ao fim não trouxe a última mensagem (maior = {max})");
            }
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
        // Rola e troca de aba no mesmo instante: o navegador só avisa da rolagem no quadro
        // seguinte, com o Chat já desmontado. Um erro aqui aparece no console, no fim.
        s.script(
            &format!(
                "{ROLADOR} r.scrollTop = 0; document.querySelector('.sidebar-item.tab-goals').click();"
            ),
            vec![],
        )
        .await?;
        s.esperar(".sidebar-item.tab-goals.active", Duration::from_secs(5))
            .await?;
        esperar_painel(s).await?;
        abrir_aba(s, "tab-chat").await?;
        esperar_texto(s, &ultima, Duration::from_secs(15)).await?;
        // Clicar num agente da barra com o Chat já aberto não remonta o painel: remontado, ele
        // perdia a conversa e a tela congelava.
        s.script(
            "document.querySelector('.chat2-coluna').dataset.teste = 'mesma';",
            vec![],
        )
        .await?;
        s.esperar(".rail-item", Duration::from_secs(10))
            .await?
            .clicar()
            .await?;
        tokio::time::sleep(Duration::from_secs(1)).await;
        let mesma = s
            .script(
                "return document.querySelector('.chat2-coluna')?.dataset.teste === 'mesma';",
                vec![],
            )
            .await?;
        if mesma != json!(true) {
            bail!("clicar num agente da barra remontou o chat");
        }
        esperar_texto(s, &ultima, Duration::from_secs(15)).await?;
        anyhow::Ok(())
    };
    if let Err(e) = longa.await {
        erros.push(format!("conversa longa: {e}"));
    }

    s.cdp(
        "Emulation.setDeviceMetricsOverride",
        json!({"width": 390, "height": 800, "deviceScaleFactor": 1, "mobile": true}),
    )
    .await?;
    let menu = menu_do_celular(s).await;
    s.cdp("Emulation.clearDeviceMetricsOverride", json!({}))
        .await?;
    if let Err(e) = menu {
        erros.push(format!("menu do celular: {e}"));
    }

    if let Err(e) = tela_viva(s, gateway, saida).await {
        erros.push(format!("tela viva: {e}"));
    }
    if let Err(e) = conversa_continuada(s, gateway, saida).await {
        erros.push(format!("conversa continuada: {e}"));
    }

    // Projeto novo pelo formulário (31.13) e as abas dele (31.10, 31.11). Fica no fim porque
    // instala bots, e as jornadas do chat contam com um bot só.
    let projeto_novo = async {
        abrir_aba(s, "tab-empresas").await?;
        clicar_botao(s, "Novo projeto").await?;
        s.esperar(".projeto-novo [name='titulo']", Duration::from_secs(10))
            .await?
            .escrever("Projeto do formulário")
            .await?;
        s.achar(".projeto-novo [name='objetivo']")
            .await?
            .escrever("Teste")
            .await?;
        clicar_botao(s, "Criar projeto").await?;
        s.esperar(".projeto-abas", Duration::from_secs(20)).await?;
        clicar_botao(s, "Biblioteca").await?;
        esperar_texto(s, "Nenhum arquivo ainda", Duration::from_secs(10)).await?;
        clicar_botao(s, "Agendadas").await?;
        esperar_texto(s, "Nada agendado", Duration::from_secs(10)).await?;
        anyhow::Ok(())
    };
    if let Err(e) = projeto_novo.await {
        erros.push(format!("projeto novo: {e}"));
    }

    let console = s.log("browser").await?;
    let rede = requisicoes(&s.log("performance").await?, gateway);
    Ok(Aba {
        classe: "jornadas",
        chave: "tab.goals",
        erros_console: erros_de_console(&console),
        requisicoes: rede,
        erros_teste: erros,
        tempo_ms: 0,
        texto: String::new(),
    })
}

/// A conversa que o chat abre com o bot do teste, criada se ainda não existe.
async fn conversa_do_teste(http: &reqwest::Client, gateway: &str) -> Result<String> {
    let bot = servidores::BOT_DO_TESTE;
    let lista: Value = http
        .get(format!("{gateway}/api/v1/threads?space=geral"))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    // A tela abre a thread mais antiga do (Space, bot): usa essa, se já existe.
    let existente = lista["threads"].as_array().and_then(|ts| {
        ts.iter()
            .filter(|t| t["space_id"] == "geral" && t["bot_id"] == bot)
            .min_by_key(|t| t["position"].as_i64().unwrap_or(i64::MAX))
            .and_then(|t| t["id"].as_str().map(str::to_string))
    });
    Ok(match existente {
        Some(id) => id,
        None => http
            .post(format!("{gateway}/api/v1/threads"))
            .json(&json!({"name": "Conversa longa", "bot_id": bot, "space_id": "geral"}))
            .send()
            .await?
            .error_for_status()?
            .json::<Value>()
            .await?["id"]
            .as_str()
            .context("a thread nova não voltou o id")?
            .to_string(),
    })
}

/// A conversa nova herda o resumo da anterior: `/continuar` troca de conversa e o bot
/// recebe o resumo com a primeira mensagem (C10); "Nova conversa" troca sem herdar.
async fn conversa_continuada(s: &Sessao, gateway: &str, saida: &std::path::Path) -> Result<()> {
    let http = reqwest::Client::new();
    let antiga = conversa_do_teste(&http, gateway).await?;
    abrir_aba(s, "tab-chat").await?;
    esperar_texto(s, "Explique esta conta", Duration::from_secs(10)).await?;
    // Enquanto o bot responde à jornada anterior, o campo fica desativado.
    s.esperar(
        "#main-content textarea.chat2-texto:not(:disabled)",
        Duration::from_secs(30),
    )
    .await?
    .escrever("/continuar\u{E007}")
    .await?;
    esperar_texto(
        s,
        "vai receber o resumo da anterior",
        Duration::from_secs(10),
    )
    .await?;
    std::fs::write(saida.join("conversa-continuada.png"), s.tela().await?)?;
    let fim = Instant::now() + Duration::from_secs(10);
    loop {
        let sumiu = s
            .script(
                "const m = document.querySelector('#main-content'); return !!m && !m.innerText.includes(arguments[0]);",
                vec![json!("Explique esta conta")],
            )
            .await
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if sumiu {
            break;
        }
        if Instant::now() >= fim {
            bail!("a conversa antiga ainda está na tela");
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    let nova = loop {
        let id = conversa_do_teste(&http, gateway).await?;
        if id != antiga {
            break id;
        }
        if Instant::now() >= fim {
            bail!("a conversa não mudou de id: ainda é {antiga}");
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    };
    // Enquanto o bot responde à jornada anterior, o campo fica desativado.
    s.esperar(
        "#main-content textarea.chat2-texto:not(:disabled)",
        Duration::from_secs(30),
    )
    .await?
    .escrever("e o dobro disso?\u{E007}")
    .await?;
    let fim = Instant::now() + Duration::from_secs(20);
    let execucao = loop {
        let lista: Value = http
            .get(format!("{gateway}/api/v1/execucoes"))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        let achada = lista["execucoes"].as_array().and_then(|es| {
            es.iter()
                .find(|e| e["tarefa"] == "e o dobro disso?")
                .and_then(|e| e["id"].as_str().map(str::to_string))
        });
        if let Some(id) = achada {
            break id;
        }
        if Instant::now() >= fim {
            bail!("a primeira mensagem da conversa nova não virou execução: {lista}");
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    };
    let detalhe = loop {
        let detalhe: Value = http
            .get(format!("{gateway}/api/v1/execucoes/{execucao}"))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        if detalhe["estado"] == "concluida" {
            break detalhe;
        }
        if Instant::now() >= fim {
            bail!("a execução {execucao} não concluiu: {detalhe}");
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    };
    let recuperacao = &detalhe["recuperacao"];
    let herdou = recuperacao["texto"]
        .as_str()
        .is_some_and(|t| t.contains("Explique esta conta"));
    if recuperacao["situacao"] != "recuperado" || !herdou {
        bail!("a conversa nova não recebeu o resumo: {recuperacao}");
    }
    let fim = Instant::now() + Duration::from_secs(15);
    loop {
        s.script("document.querySelector('.lat-nova')?.click();", vec![])
            .await?;
        let id = conversa_do_teste(&http, gateway).await?;
        if id != nova {
            return Ok(());
        }
        if Instant::now() >= fim {
            bail!("o botão Nova conversa não trocou de conversa: ainda é {nova}");
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}

/// F85.8: a resposta do bot traz uma tela. Ela pergunta à ferramenta do bot, refaz a pergunta
/// quando a pessoa digita, sem tirar o foco do campo, e o botão fala com o bot pela pessoa.
async fn tela_viva(s: &Sessao, gateway: &str, saida: &std::path::Path) -> Result<()> {
    const TELA: &str = r#"Aqui está a conta.

```openui
root = Tela([Campo("a", "Primeiro número", "numero", $a), Numero("Vezes três", conta.dados.valor), Tabela([Coluna("Errada", conta.linhas.nome)]), Botao("Explicar", @ToAssistant("Explique esta conta"))], "Conta viva")
$a = 4
conta = Query("matematica.calcular", {expressao: "3*" + $a})
linha estragada = = (
```"#;
    let http = reqwest::Client::new();
    let thread = conversa_do_teste(&http, gateway).await?;
    http.post(format!("{gateway}/api/v1/threads/{thread}/messages"))
        .json(&json!({"role": "assistant", "content": TELA}))
        .send()
        .await?
        .error_for_status()?;
    s.script("location.reload();", vec![]).await?;
    esperar_painel(s).await?;
    abrir_aba(s, "tab-chat").await?;
    let numero = |certo: &'static str| async move {
        let fim = Instant::now() + Duration::from_secs(10);
        loop {
            let v = s
                .script(
                    "return document.querySelector('.tela-viva .tela-numero strong')?.innerText;",
                    vec![],
                )
                .await?;
            if v == json!(certo) {
                return anyhow::Ok(());
            }
            if Instant::now() >= fim {
                bail!("a conta mostrou {v}, e o certo é {certo}");
            }
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
    };
    numero("12").await?;
    s.script(
        "window.__campo = document.querySelector('.tela-viva input');
         window.__campo.focus(); window.__campo.select();",
        vec![],
    )
    .await?;
    for t in ["1", "5"] {
        s.tecla(t).await?;
    }
    numero("45").await?;
    let campo = s
        .script(
            "const c = document.activeElement; return [c === window.__campo, c.value];",
            vec![],
        )
        .await?;
    if campo != json!([true, "15"]) {
        bail!("digitar trocou o campo ou tirou o foco dele: {campo}");
    }
    // Defeito 244: a coluna lê um campo que a conta não devolve, e a tela diz isso.
    esperar_texto(s, "não trouxe o campo `linhas`", Duration::from_secs(5)).await?;
    std::fs::write(saida.join("tela-viva.png"), s.tela().await?)?;
    clicar_botao(s, "Explicar").await?;
    esperar_texto(s, "Explique esta conta", Duration::from_secs(10)).await?;
    // A mensagem nova redesenha a conversa: a tela é a mesma, com o que a pessoa preencheu.
    let campo = s
        .script(
            "return [window.__campo.isConnected, window.__campo.value];",
            vec![],
        )
        .await?;
    if campo != json!([true, "15"]) {
        bail!("a mensagem nova trocou a tela ou apagou o campo: {campo}");
    }
    // Enquanto o bot responde à mensagem de cima, a conversa não aceita outra.
    let fim = Instant::now() + Duration::from_secs(30);
    loop {
        clicar_botao(s, "Pedir ao bot para corrigir").await?;
        match esperar_texto(s, "`linhas` (conta)", Duration::from_secs(2)).await {
            Err(_) if Instant::now() < fim => {}
            r => break r?,
        }
    }
    Ok(())
}

/// F85.12: na tela estreita o menu abre pelo teclado, e o Esc fecha e devolve o foco ao botão.
async fn menu_do_celular(s: &Sessao) -> Result<()> {
    tokio::time::sleep(Duration::from_millis(500)).await;
    s.script(
        "document.querySelector('[popovertarget=lateral]').focus();",
        vec![],
    )
    .await?;
    let aberto = "return document.querySelector('#lateral').matches(':popover-open');";
    s.tecla("\u{E007}").await?;
    if s.script(aberto, vec![]).await? != json!(true) {
        bail!("o Enter no botão não abriu o menu");
    }
    s.tecla("\u{E004}").await?;
    let dentro = "return document.querySelector('#lateral').contains(document.activeElement);";
    if s.script(dentro, vec![]).await? != json!(true) {
        bail!("o Tab não entrou no menu");
    }
    s.tecla("\u{E00C}").await?;
    let voltou = "return !document.querySelector('#lateral').matches(':popover-open')
        && document.activeElement.matches('[popovertarget=lateral]');";
    if s.script(voltou, vec![]).await? != json!(true) {
        bail!("o Esc não fechou o menu ou o foco não voltou ao botão");
    }
    Ok(())
}

/// Abre a janela pelo atalho com o foco num botão, anda com Tab, fecha com Esc e confere que o
/// foco nunca foi para a página de trás e voltou ao botão de origem.
async fn janela_pelo_teclado(s: &Sessao, atalho: &str, janela: &str) -> Result<()> {
    s.script(
        "document.querySelector('.collapsible-sidebar button').focus();
         window.__origem = document.activeElement;",
        vec![],
    )
    .await?;
    s.tecla(atalho).await?;
    s.esperar(&format!("{janela}[open]"), Duration::from_secs(5))
        .await?;
    for passo in 0..12 {
        // Passado o último botão, o foco sai para o navegador (`body`) e volta para a janela.
        let preso = s
            .script(
                "const f = document.activeElement;
                 return (arguments[1] > 0 && f === document.body)
                    || document.querySelector(arguments[0]).contains(f);",
                vec![json!(janela), json!(passo)],
            )
            .await?;
        if preso != json!(true) {
            bail!("com {passo} Tab o foco foi para fora da janela");
        }
        s.tecla("\u{E004}").await?;
    }
    s.tecla("\u{E00C}").await?;
    let fechou = s
        .script(
            "return !document.querySelector(arguments[0]).open
                && document.activeElement === window.__origem;",
            vec![json!(janela)],
        )
        .await?;
    if fechou != json!(true) {
        bail!("o Esc não fechou a janela ou o foco não voltou ao botão de origem");
    }
    Ok(())
}

/// Clica no botão com este texto exato dentro do conteúdo principal.
async fn clicar_botao(s: &Sessao, texto: &str) -> Result<()> {
    let ok = s
        .script(
            "const b = [...document.querySelectorAll('#main-content button')].find(b => b.innerText.trim() === arguments[0]);
             if (!b) return false; b.click(); return true;",
            vec![json!(texto)],
        )
        .await?
        .as_bool()
        .unwrap_or(false);
    if !ok {
        bail!("botão \"{texto}\" não achado");
    }
    Ok(())
}

fn rota_sem_query(r: &Requisicao) -> String {
    format!("{} {}", r.metodo, r.caminho.split('?').next().unwrap_or(""))
}

/// Espera o painel sair do esqueleto de carregamento (até [`TEMPO_PAINEL`]).
async fn esperar_painel(s: &Sessao) -> Result<()> {
    let fim = Instant::now() + TEMPO_PAINEL;
    loop {
        let carregando = s
            .script(
                "const m = document.querySelector('#main-content');
                 if (!m) return true;
                 return !!m.querySelector('.skeleton-card, .skeleton-grid, [aria-busy=\"true\"]');",
                vec![],
            )
            .await
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        if !carregando {
            return Ok(());
        }
        if Instant::now() >= fim {
            bail!("o painel ficou carregando por mais de {TEMPO_PAINEL:?}");
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

/// Violações WCAG 2 A/AA do axe-core no conteúdo principal e na barra lateral. Inclui as da
/// WCAG 2.2 AA (F61.12): alvo de toque menor que 24×24 px (`target-size`), além dos botões e
/// links sem nome (`button-name`, `link-name`) que já vinham da 2.0.
async fn acessibilidade(s: &Sessao, axe: &str) -> Result<Vec<String>> {
    let tem = s
        .script("return typeof window.axe !== 'undefined';", vec![])
        .await?
        .as_bool()
        .unwrap_or(false);
    if !tem {
        s.script(axe, vec![]).await?;
    }
    let js = "const cb = arguments[arguments.length - 1];
              axe.run(document.querySelector('.shell-body') || document,
                { runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'] },
                  resultTypes: ['violations'] })
                .then(r => cb(r.violations.map(v => ({ id: v.id, impacto: v.impact, ajuda: v.help,
                    n: v.nodes.length, alvo: (v.nodes[0] && v.nodes[0].target || []).join(' ') }))))
                .catch(e => cb([{ id: 'erro-do-axe', ajuda: String(e), n: 0, alvo: '' }]));";
    let v = s.script_async(js, vec![]).await?;
    Ok(v.as_array()
        .into_iter()
        .flatten()
        .map(|x| {
            format!(
                "acessibilidade: {} ({}, {} elemento(s), ex.: `{}`): {}",
                x["id"].as_str().unwrap_or(""),
                x["impacto"].as_str().unwrap_or("?"),
                x["n"],
                x["alvo"].as_str().unwrap_or(""),
                x["ajuda"].as_str().unwrap_or("")
            )
        })
        .collect())
}

/// Dá tempo às requisições que o painel dispara depois de montar.
async fn esperar_quieto(s: &Sessao) {
    // Espera até não haver fetch em andamento por 600 ms (limite de 8 s).
    let js = "const cb = arguments[arguments.length - 1];
              let quieto = 0; const ini = performance.now();
              let visto = performance.getEntriesByType('resource').length;
              const t = setInterval(() => {
                const n = performance.getEntriesByType('resource').length;
                if (n === visto) { quieto += 100; } else { quieto = 0; visto = n; }
                if (quieto >= 600 || performance.now() - ini > 8000) { clearInterval(t); cb(true); }
              }, 100);";
    let _ = s.script_async(js, vec![]).await;
}

/// Erros do console (nível SEVERE), sem repetição.
fn erros_de_console(log: &[Value]) -> Vec<String> {
    let mut v: Vec<String> = log
        .iter()
        .filter(|e| e["level"].as_str() == Some("SEVERE"))
        .filter_map(|e| e["message"].as_str().map(str::to_string))
        .collect();
    v.dedup();
    v
}

/// As requisições ao gateway vistas no log de rede, com o status (ou o erro).
fn requisicoes(log: &[Value], gateway: &str) -> Vec<Requisicao> {
    let mut por_id: BTreeMap<String, Requisicao> = BTreeMap::new();
    let mut ordem: Vec<String> = Vec::new();
    for e in log {
        let Some(m) = e["message"]
            .as_str()
            .and_then(|m| serde_json::from_str::<Value>(m).ok())
        else {
            continue;
        };
        let m = &m["message"];
        let p = &m["params"];
        let id = p["requestId"].as_str().unwrap_or("").to_string();
        match m["method"].as_str().unwrap_or("") {
            "Network.requestWillBeSent" => {
                let url = p["request"]["url"].as_str().unwrap_or("");
                if !url.starts_with(gateway) {
                    continue;
                }
                let metodo = p["request"]["method"].as_str().unwrap_or("GET").to_string();
                if metodo == "OPTIONS" {
                    continue;
                }
                if !por_id.contains_key(&id) {
                    ordem.push(id.clone());
                }
                por_id.insert(
                    id,
                    Requisicao {
                        metodo,
                        caminho: url[gateway.len()..].to_string(),
                        status: None,
                        falha: None,
                    },
                );
            }
            "Network.responseReceived" => {
                if let Some(r) = por_id.get_mut(&id) {
                    r.status = p["response"]["status"].as_u64().map(|s| s as u16);
                }
            }
            "Network.loadingFailed" => {
                if let Some(r) = por_id.get_mut(&id) {
                    // Cancelada pela própria página (troca de aba fecha o SSE): não é falha.
                    if p["canceled"].as_bool() != Some(true) {
                        r.falha = Some(p["errorText"].as_str().unwrap_or("falhou").to_string());
                    }
                }
            }
            _ => {}
        }
    }
    ordem
        .into_iter()
        .filter_map(|id| por_id.remove(&id))
        .collect()
}
