//! `zylos rotina` (F35.9): grava um fluxo feito à mão no navegador e vira skill.
//!
//! - `zylos rotina gravar <nome> <url>`: abre o navegador com janela, você faz o fluxo e
//!   aperta Enter aqui no terminal. A skill vai para `~/.zylos/skills/<nome>` (sem senhas).
//! - `zylos rotina repetir <nome> [--valor "Campo=texto"]`: repete sozinho; `--valor` digita
//!   outro texto naquele campo só desta vez. Segredos vêm de variáveis
//!   `ZYLOS_SEGREDO_<NOME>` (o nome em maiúsculas), nunca do arquivo.
//! - F56.1: na gravação, as chamadas de API que o site fez viram conectores
//!   (`conectores.json` na pasta da rotina). `zylos rotina conector <rotina> <conector>
//!   --verificar --arg nome=valor` repete a chamada sem navegador e compara com a gravação;
//!   `--aprovar QUEM` aceita a última verificação; só depois disso a chamada roda sem
//!   `--verificar`. Cookies e tokens nunca ficam no arquivo: vêm de `ZYLOS_SEGREDO_<NOME>`.
//! - F56.1 + F41: `zylos rotina mod <rotina>` empacota os conectores aprovados como mod
//!   (`<casa>/mods/site-<rotina>`); depois `zylos-cli mods assinar` e `mods aprovar`.

use std::path::PathBuf;

use anyhow::{bail, Context};
use zylos_browser::cdp::{Navegador, OpcoesNavegador};
use zylos_browser::conector::{
    aceito, aprovar, argumentos_de_texto, gerar, preencher, segredo_da_credencial, verificar,
    Conector,
};
use zylos_browser::gravador::{
    atualizar_passos, campos_da_rotina, escrever_skill, ler_passos, reproduzir_aprendendo,
    restaurar_valores, segredos_da_rotina, trocar_valor, Gravador, ESPERA_CONDICAO,
};
use zylos_browser::rede::{digitados_dos_passos, CapturaRede};

const ARQUIVO_CONECTORES: &str = "conectores.json";

#[derive(clap::Subcommand, Debug)]
pub enum RotinaAcao {
    /// Abre o navegador, grava o que você fizer e salva como skill
    Gravar {
        nome: String,
        url: String,
        /// O que a rotina faz (vai na descrição da skill)
        #[arg(long, default_value = "Rotina gravada por demonstração")]
        descricao: String,
    },
    /// Repete uma rotina gravada, sem ninguém
    Repetir {
        nome: String,
        /// Sem janela
        #[arg(long)]
        sem_janela: bool,
        /// Digita outro texto num campo, só desta vez: `Campo=texto` (repita para vários)
        #[arg(long = "valor")]
        valores: Vec<String>,
    },
    /// Chama um conector (API do site) gravado com a rotina, sem navegador
    Conector {
        rotina: String,
        conector: String,
        /// Parâmetro `nome=valor` (repita para vários)
        #[arg(long = "arg")]
        args: Vec<String>,
        /// Repete e compara com a gravação (vale também antes de aprovar)
        #[arg(long)]
        verificar: bool,
        /// Aprova a última verificação, em nome de QUEM
        #[arg(long)]
        aprovar: Option<String>,
    },
    /// Empacota os conectores aprovados da rotina como mod (uma ferramenta por conector)
    Mod { rotina: String },
}

fn pasta(nome: &str) -> anyhow::Result<PathBuf> {
    if !nome
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        || nome.is_empty()
    {
        bail!("nome inválido: use letras, números, - e _");
    }
    let amb = |k: &str| std::env::var(k).ok();
    Ok(zylos_ferramentas::skills::raizes_do_ambiente(&amb)
        .into_iter()
        .next()
        .unwrap_or_else(|| PathBuf::from("skills"))
        .join(nome))
}

fn var_segredo(nome: &str) -> String {
    format!("ZYLOS_SEGREDO_{}", nome.to_uppercase())
}

pub async fn rotina(acao: RotinaAcao) -> anyhow::Result<()> {
    match acao {
        RotinaAcao::Gravar {
            nome,
            url,
            descricao,
        } => {
            let destino = pasta(&nome)?;
            let op = OpcoesNavegador {
                sem_janela: false,
                ..Default::default()
            };
            let nav = Navegador::abrir(&op).await.context("abrindo o navegador")?;
            let aba = nav.nova_aba().await?;
            aba.navegar(&url).await?;
            let g = Gravador::comecar(&aba, Default::default()).await?;
            let rede = CapturaRede::comecar(&aba).await?;
            println!("Gravando. Faça o fluxo no navegador e aperte Enter aqui quando terminar.");
            tokio::task::spawn_blocking(|| {
                let mut s = String::new();
                let _ = std::io::stdin().read_line(&mut s);
            })
            .await?;
            let passos = g.parar().await;
            let trocas = rede.parar(&aba).await;
            escrever_skill(&destino, &nome, &descricao, &passos)?;
            println!(
                "{} passo(s) gravados em {}.",
                passos.len(),
                destino.display()
            );
            let conectores = gerar(&trocas, &digitados_dos_passos(&passos));
            if !conectores.is_empty() {
                salvar_conectores(&destino, &conectores)?;
                println!(
                    "{} conector(es) de API achados; verifique antes de usar:",
                    conectores.len()
                );
                for c in &conectores {
                    let params: Vec<&str> = c.parametros.iter().map(|p| p.nome.as_str()).collect();
                    println!(
                        "  {}  {}  parâmetros: {}",
                        c.nome,
                        c.descricao,
                        params.join(", ")
                    );
                }
            }
            let campos = campos_da_rotina(&passos);
            if !campos.is_empty() {
                println!(
                    "Campos que aceitam outro texto ao repetir (--valor \"Campo=texto\"): {}",
                    campos.join(", ")
                );
            }
            let segs = segredos_da_rotina(&passos);
            if !segs.is_empty() {
                println!("Segredos que a rotina vai pedir (não foram gravados):");
                for s in segs {
                    println!("  {s}  (defina {} para repetir)", var_segredo(&s));
                }
            }
        }
        RotinaAcao::Repetir {
            nome,
            sem_janela,
            valores,
        } => {
            let origem = pasta(&nome)?;
            let mut passos =
                ler_passos(&origem).with_context(|| format!("lendo {}", origem.display()))?;
            let antes = passos.clone();
            for (campo, texto) in pares(&valores)? {
                trocar_valor(&mut passos, &campo, &texto).map_err(anyhow::Error::msg)?;
            }
            let op = OpcoesNavegador {
                sem_janela,
                ..Default::default()
            };
            let nav = Navegador::abrir(&op).await.context("abrindo o navegador")?;
            let aba = nav.nova_aba().await?;
            // F65.13: seletor alternativo que funcionou fica gravado para a próxima vez.
            reproduzir_aprendendo(
                &aba,
                &mut passos,
                &|s| std::env::var(var_segredo(s)).ok(),
                ESPERA_CONDICAO,
            )
            .await?;
            restaurar_valores(&mut passos, &antes);
            if passos != antes {
                atualizar_passos(&origem, &passos)
                    .with_context(|| format!("gravando {}", origem.display()))?;
                println!("A página mudou; guardei os seletores que funcionaram.");
            }
            println!(
                "Rotina {nome} repetida ({} passos). Página final: {}",
                passos.len(),
                aba.titulo().await.unwrap_or_default()
            );
        }
        RotinaAcao::Conector {
            rotina,
            conector,
            args,
            verificar: so_verificar,
            aprovar: quem,
        } => {
            let origem = pasta(&rotina)?;
            let mut todos = ler_conectores(&origem)?;
            let c = todos
                .iter_mut()
                .find(|c| c.nome == conector)
                .with_context(|| format!("a rotina {rotina} não tem o conector {conector}"))?;
            if let Some(quem) = quem {
                aprovar(c, &quem).map_err(anyhow::Error::msg)?;
                println!("Conector {conector} aprovado por {quem}.");
                salvar_conectores(&origem, &todos)?;
                return Ok(());
            }
            if !so_verificar && !aceito(c) {
                bail!(
                    "o conector {conector} ainda não foi verificado e aprovado: rode com --verificar e depois --aprovar"
                );
            }
            let valores = argumentos_de_texto(c, &pares(&args)?).map_err(anyhow::Error::msg)?;
            let (status, corpo) = chamar(c, &valores).await?;
            if so_verificar {
                let quando = chrono::Utc::now().to_rfc3339();
                let v = verificar(c, &quando, status, &corpo);
                if v.diferencas.is_empty() {
                    println!(
                        "Verificação ok (status {status}, mesma forma da gravação). Para aceitar: --aprovar SEU_NOME"
                    );
                } else {
                    println!("Verificação falhou:");
                    for d in &v.diferencas {
                        println!("  - {d}");
                    }
                }
                salvar_conectores(&origem, &todos)?;
            } else {
                println!("{corpo}");
                if status >= 400 {
                    bail!("o site respondeu {status}");
                }
            }
        }
        RotinaAcao::Mod { rotina } => {
            let conectores = ler_conectores(&pasta(&rotina)?)?;
            let pasta_mods = crate::mods::casa().join("mods");
            let (destino, avisos) =
                crate::rotina_mod::empacotar(&rotina, &conectores, &pasta_mods)?;
            for a in &avisos {
                println!("  {a}");
            }
            let nome = destino
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            println!(
                "Mod {nome} escrito em {}. Para usar: zylos-cli mods assinar {nome} e zylos-cli mods aprovar {nome}.",
                destino.display()
            );
        }
    }
    Ok(())
}

/// `nome=valor` de cada argumento.
fn pares(args: &[String]) -> anyhow::Result<Vec<(String, String)>> {
    args.iter()
        .map(|a| {
            a.split_once('=')
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .with_context(|| format!("argumento sem '=': {a}"))
        })
        .collect()
}

fn ler_conectores(pasta: &std::path::Path) -> anyhow::Result<Vec<Conector>> {
    let caminho = pasta.join(ARQUIVO_CONECTORES);
    let texto = std::fs::read_to_string(&caminho)
        .with_context(|| format!("lendo {}", caminho.display()))?;
    Ok(serde_json::from_str(&texto)?)
}

fn salvar_conectores(pasta: &std::path::Path, conectores: &[Conector]) -> anyhow::Result<()> {
    std::fs::create_dir_all(pasta)?;
    std::fs::write(
        pasta.join(ARQUIVO_CONECTORES),
        serde_json::to_string_pretty(conectores)?,
    )?;
    Ok(())
}

/// Faz a chamada HTTP do conector. Credenciais vêm de `ZYLOS_SEGREDO_<NOME>`; sem
/// redirecionamento para outro endereço (o conector só fala com o site gravado).
async fn chamar(
    c: &Conector,
    valores: &serde_json::Map<String, serde_json::Value>,
) -> anyhow::Result<(u16, String)> {
    let (metodo, url, cabecalhos, corpo) = preencher(c, valores).map_err(anyhow::Error::msg)?;
    // Leva dados para fora (valores preenchidos e credenciais): recibo antes de enviar. A
    // pessoa pediu esta chamada pelo próprio comando (`--verificar` ou `--aprovar`).
    {
        use zylos_egress::recibo::{self, Consentimento, Destino, TipoDestino};
        let mut dados = url.clone().into_bytes();
        if let Some(c) = &corpo {
            dados.push(b'\n');
            dados.extend_from_slice(c.as_bytes());
        }
        recibo::registrar(
            &Destino::de_url(TipoDestino::Conector, &url),
            &dados,
            Consentimento::Aprovacao {
                id: format!("zylos rotina conector {}", c.nome),
            },
        )
        .map_err(|b| anyhow::anyhow!("saída bloqueada antes do envio: {b:?}"))?;
    }
    let cliente = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(30))
        .user_agent("zylos-conector/1.0")
        .build()?;
    let metodo = reqwest::Method::from_bytes(metodo.as_bytes())?;
    let mut pedido = cliente.request(metodo, &url);
    for (k, v) in &cabecalhos {
        pedido = pedido.header(k, v);
    }
    for cred in &c.credenciais {
        let seg = segredo_da_credencial(cred);
        match std::env::var(var_segredo(&seg)) {
            Ok(v) => pedido = pedido.header(cred.as_str(), v),
            Err(_) => eprintln!(
                "aviso: sem {} (credencial {cred}); chamando sem ela",
                var_segredo(&seg)
            ),
        }
    }
    if let Some(corpo) = corpo {
        pedido = pedido.body(corpo);
    }
    let resposta = pedido.send().await.context("chamando o site")?;
    let status = resposta.status().as_u16();
    Ok((status, resposta.text().await.unwrap_or_default()))
}
