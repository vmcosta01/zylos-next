//! `zylos-cli clonar`: copia um site seu nesta máquina (sem gateway), abre a prévia e compara
//! com o original.

use std::io::{IsTerminal, Write};
use std::path::PathBuf;

use anyhow::{bail, Context};
use serde_json::json;
use tokio_util::sync::CancellationToken;
use zylos_ferramentas::navegador::Sessoes;
use zylos_ferramentas::web::OpcoesWeb;
use zylos_rastreador::clonar::{BaixadorWeb, Declaracao, PedidoClone, AVISO};
use zylos_rastreador::clone_cache::{
    pasta_do_ambiente, BaixadorComCache, CacheClone, FotografoComCache,
};
use zylos_rastreador::clone_fotos::FotografoNavegador;
use zylos_rastreador::clone_igual::{igualar, texto};
use zylos_rastreador::clone_pasta::{clonar_em, conferir, nome_do_site};
use zylos_rastreador::clone_previa::ServidorClone;
use zylos_rastreador::ferramenta_clonar::{resumo, MAX_RECURSOS};

#[derive(clap::Args, Debug)]
pub struct ArgsClonar {
    /// Endereço da página
    pub url: String,
    /// Declaro que o site é meu
    #[arg(long, conflicts_with = "tenho_permissao")]
    pub sou_dono: bool,
    /// Declaro que tenho permissão escrita do dono
    #[arg(long)]
    pub tenho_permissao: bool,
    /// Pasta do clone, nova ou vazia (padrão: `clone/<site>`)
    #[arg(long)]
    pub saida: Option<PathBuf>,
    /// Mantém logo, ícone e fontes (só com --sou-dono)
    #[arg(long)]
    pub manter_marcas: bool,
    /// Não compara com o original nem ajusta
    #[arg(long)]
    pub sem_comparar: bool,
    /// Carrega o site de novo, sem usar a cópia do original guardada por 2 dias
    #[arg(long)]
    pub atualizar: bool,
    /// Termina sem deixar a prévia aberta
    #[arg(long)]
    pub sem_previa: bool,
}

pub async fn executar(json: bool, a: ArgsClonar) -> anyhow::Result<()> {
    let declaracao = match (a.sou_dono, a.tenho_permissao) {
        (true, _) => Declaracao::SouDono,
        (_, true) => Declaracao::TenhoPermissao,
        _ => perguntar()?,
    };
    let destino = a
        .saida
        .unwrap_or_else(|| PathBuf::from("clone").join(nome_do_site(&a.url)));
    conferir(&destino).map_err(anyhow::Error::msg)?;
    let pedido = PedidoClone {
        url: a.url,
        declaracao: Some(declaracao),
        manter_marcas: a.manter_marcas,
        max_recursos: MAX_RECURSOS,
    };
    let ambiente = |n: &str| std::env::var(n).ok();
    let cache = CacheClone::abrir(pasta_do_ambiente(&ambiente), "cli", a.atualizar);
    let web = BaixadorWeb {
        op: OpcoesWeb::do_ambiente(&ambiente),
    };
    let baixador = BaixadorComCache {
        cache: &cache,
        dentro: &web,
    };
    let cancelar = CancellationToken::new();
    let ctrl_c = cancelar.clone();
    tokio::spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            ctrl_c.cancel();
        }
    });

    eprintln!("copiando {}", pedido.url);
    let relatorio = tokio::select! {
        _ = cancelar.cancelled() => bail!("cancelado"),
        r = clonar_em(&pedido, &destino, &baixador) => r.map_err(anyhow::Error::msg)?,
    };
    let servidor = ServidorClone::abrir(&destino)
        .await
        .context("não abri a prévia")?;
    let igualdade = if a.sem_comparar {
        None
    } else {
        let navegador = FotografoNavegador(Sessoes::do_ambiente(&ambiente));
        let fotos = FotografoComCache {
            cache: &cache,
            dentro: &navegador,
        };
        let r = igualar(
            &pedido,
            &destino,
            servidor.url(),
            &fotos,
            &baixador,
            &cancelar,
            &|t| eprintln!("{t}"),
        )
        .await;
        match r {
            Ok(i) => Some(i),
            Err(e) => {
                eprintln!("Não comparei com o original: {e}. O clone está na pasta.");
                None
            }
        }
    };
    // Ctrl+C durante a comparação encerra tudo: não sobra prévia para esperar.
    let previa = (!a.sem_previa && !cancelar.is_cancelled()).then(|| servidor.url().to_string());
    if let Some(aviso) = cache.aviso() {
        eprintln!("{aviso}");
    }
    if json {
        println!(
            "{}",
            json!({
                "pasta": destino,
                "clone": relatorio,
                "igualdade": igualdade,
                "previa": previa,
            })
        );
    } else {
        println!("Clone em {}", destino.display());
        print!("{}", resumo(&relatorio));
        if let Some(i) = &igualdade {
            print!("{}", texto(i));
        }
    }
    if let Some(url) = previa {
        eprintln!("Prévia aberta em {url} (Ctrl+C fecha)");
        let fim = servidor.parar_quando();
        tokio::select! {
            _ = fim.cancelled() => {}
            _ = cancelar.cancelled() => {}
        }
    }
    servidor.fechar();
    Ok(())
}

/// Sem a declaração nas opções, pergunta no terminal.
fn perguntar() -> anyhow::Result<Declaracao> {
    if !std::io::stdin().is_terminal() {
        bail!("{AVISO}\nUse --sou-dono ou --tenho-permissao.");
    }
    eprint!("{AVISO}\n[d] o site é meu  [p] tenho permissão do dono  [n] cancelar: ");
    std::io::stderr().flush()?;
    let mut linha = String::new();
    std::io::stdin().read_line(&mut linha)?;
    match linha.trim().to_lowercase().as_str() {
        "d" => Ok(Declaracao::SouDono),
        "p" => Ok(Declaracao::TenhoPermissao),
        _ => bail!("cancelado: nada foi copiado"),
    }
}
