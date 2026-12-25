//! O calendário do TJES no disco (F82.1): a consulta do DJEN o renova uma vez por dia pela
//! página de feriados do tribunal e lista os atos do ano que mexem em prazo. Sem rede ou com a
//! página mudada, vale o último que deu certo, com aviso.

use std::fs;
use std::path::Path;
use std::time::Duration;

use anyhow::{bail, Context, Result};
use chrono::{DateTime, Datelike, Local, NaiveDate};
use zylos_juridico::calendario_tribunal::{atualizar, embutido, escrever, ler, Dia};
use zylos_juridico::feriados_tjes::{atos_de_prazo, ler_pagina, Ato};

use crate::djen::gravar_atomico;

const FERIADOS: &str = "https://www.tjes.jus.br/institucional/setores/sgp/feriados-do-ano/";
const ATOS: &str = "https://www.tjes.jus.br/publicacoes/atos-normativos-tjes/atos-normativos-";
const CALENDARIO: &str = "calendario-tjes.txt";
const LISTA_ATOS: &str = "atos-tjes.txt";
const VALIDADE: Duration = Duration::from_secs(24 * 60 * 60);
const MAX_BYTES: usize = 3 * 1024 * 1024;
const MAX_ATOS: usize = 5;

/// Os dias salvos, juntos com os que vêm no programa; só estes se não há arquivo que preste.
pub fn salvo(pasta: &Path) -> Vec<Dia> {
    let do_programa = embutido("TJES");
    match fs::read_to_string(pasta.join(CALENDARIO)).map(|t| ler(&t)) {
        // Uma versão nova do programa pode trazer suspensão que o arquivo não tem.
        Ok(Ok(dias)) if !dias.is_empty() => atualizar(&do_programa, &dias),
        _ => do_programa,
    }
}

async fn baixar(cliente: &reqwest::Client, url: &str) -> Result<String> {
    use zylos_egress::recibo::{self, Consentimento, Destino, TipoDestino};
    // Página pública: nada da pessoa vai junto, mas toda saída deixa recibo.
    recibo::registrar(
        &Destino::de_url(TipoDestino::Conector, url),
        b"GET",
        Consentimento::Aprovacao {
            id: "zylos djen calendario".into(),
        },
    )
    .map_err(|b| anyhow::anyhow!("saída bloqueada antes do envio: {b:?}"))?;
    let mut r = cliente.get(url).send().await.context("sem resposta")?;
    if !r.status().is_success() {
        bail!("o site respondeu {}", r.status());
    }
    let mut corpo = Vec::new();
    while let Some(parte) = r.chunk().await.context("a página veio cortada")? {
        corpo.extend_from_slice(&parte);
        if corpo.len() > MAX_BYTES {
            bail!("a página é grande demais");
        }
    }
    Ok(String::from_utf8_lossy(&corpo).into_owned())
}

fn aplicar_feriados(pasta: &Path, html: &str) -> Result<()> {
    let novos = ler_pagina(html).map_err(anyhow::Error::msg)?;
    let dias = atualizar(&salvo(pasta), &novos);
    gravar_atomico(&pasta.join(CALENDARIO), escrever(&dias).as_bytes())
}

fn aplicar_atos(pasta: &Path, ano: i32, atos: &[Ato]) -> Result<()> {
    let linhas: String = atos
        .iter()
        .map(|a| format!("{}/{ano}\t{}\t{}\n", a.numero, a.titulo, a.url))
        .collect();
    gravar_atomico(&pasta.join(LISTA_ATOS), linhas.as_bytes())
}

/// Renova o calendário se ele tem mais de um dia. Nunca falha: devolve o aviso.
pub async fn renovar(pasta: &Path, hoje: NaiveDate) -> Option<String> {
    let quando = fs::metadata(pasta.join(CALENDARIO)).and_then(|m| m.modified());
    let idade = quando.as_ref().ok().and_then(|t| t.elapsed().ok());
    if idade.is_some_and(|i| i < VALIDADE) {
        return None;
    }
    let tentar = async {
        let cliente = reqwest::Client::builder()
            .timeout(Duration::from_secs(20))
            .user_agent("zylos-djen")
            .build()?;
        let ano = hoje.year();
        // Os atos primeiro: o calendário gravado é o que marca o dia como renovado.
        let atos = atos_de_prazo(&baixar(&cliente, &format!("{ATOS}{ano}/")).await?);
        aplicar_atos(pasta, ano, &atos)?;
        aplicar_feriados(pasta, &baixar(&cliente, FERIADOS).await?)
    };
    let erro = tentar.await.err()?;
    let usado = quando.map_or("os que vêm no programa".to_string(), |t| {
        format!("os de {}", DateTime::<Local>::from(t).format("%d/%m/%Y"))
    });
    Some(format!(
        "não consegui atualizar o calendário do TJES ({erro:#}); usei {usado}"
    ))
}

/// Os atos do ano que mexem em prazo e não estão no calendário, do mais novo ao mais velho.
/// Podem valer só para uma comarca ou um tipo de processo: quem lê decide.
pub fn atos_a_conferir(pasta: &Path) -> Vec<String> {
    let lista = fs::read_to_string(pasta.join(LISTA_ATOS)).unwrap_or_default();
    let dias = salvo(pasta);
    let mut atos: Vec<(u32, String)> = lista
        .lines()
        .filter_map(|l| {
            let mut campos = l.split('\t');
            let (ato, titulo, url) = (campos.next()?, campos.next()?, campos.next()?);
            let fim = format!(" {ato}");
            let numero = ato.split('/').next()?.parse().ok()?;
            (!dias.iter().any(|d| d.fonte.ends_with(&fim)))
                .then(|| (numero, format!("[{titulo}]({url})")))
        })
        .collect();
    atos.sort_by_key(|(n, _)| std::cmp::Reverse(*n));
    atos.into_iter().take(MAX_ATOS).map(|(_, a)| a).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sem_arquivo_ou_com_lixo_vale_o_do_programa() -> Result<()> {
        let dir = tempfile::tempdir()?;
        assert_eq!(salvo(dir.path()), embutido("TJES"));
        fs::write(dir.path().join(CALENDARIO), "lixo")?;
        assert_eq!(salvo(dir.path()), embutido("TJES"));
        // Página estranha é erro e não mexe no que estava salvo.
        assert!(aplicar_feriados(dir.path(), "<p>em manutenção</p>").is_err());
        assert_eq!(fs::read_to_string(dir.path().join(CALENDARIO))?, "lixo");
        Ok(())
    }

    #[test]
    fn suspensao_do_programa_nao_some_com_arquivo_velho() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let velho = "2026-10-28 | feriado | todos | Servidor | Ato Normativo TJES 319/2025\n";
        fs::write(dir.path().join(CALENDARIO), velho)?;
        let dias = salvo(dir.path());
        assert!(dias.iter().any(|d| d.data.to_string() == "2026-11-12"));
        assert!(dias.iter().any(|d| d.data.to_string() == "2026-10-28"));
        Ok(())
    }

    #[test]
    fn so_mostra_ato_fora_do_calendario() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let ato = |numero| Ato {
            numero,
            titulo: format!("{numero} – Suspende prazos"),
            url: format!("https://www.tjes.jus.br/{numero}/"),
        };
        aplicar_atos(dir.path(), 2026, &[ato(10), ato(210), ato(216)])?;
        assert_eq!(
            atos_a_conferir(dir.path()),
            [
                "[216 – Suspende prazos](https://www.tjes.jus.br/216/)",
                "[10 – Suspende prazos](https://www.tjes.jus.br/10/)"
            ]
        );
        Ok(())
    }

    #[tokio::test]
    async fn calendario_de_hoje_nao_vai_a_rede() -> Result<()> {
        let dir = tempfile::tempdir()?;
        fs::write(dir.path().join(CALENDARIO), escrever(&embutido("TJES")))?;
        assert_eq!(renovar(dir.path(), Local::now().date_naive()).await, None);
        Ok(())
    }
}
