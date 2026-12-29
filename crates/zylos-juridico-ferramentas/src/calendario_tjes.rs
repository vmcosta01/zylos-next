//! O calendário do TJES no disco (F82.1): a consulta do DJEN o renova uma vez por dia pela
//! página de feriados do tribunal e lista os atos do ano que mexem em prazo. Sem rede ou com a
//! página mudada, vale o último que deu certo, com aviso.

use std::fs;
use std::path::Path;
use std::time::Duration;

use anyhow::{bail, Context, Result};
use chrono::{DateTime, Datelike, Local, NaiveDate, TimeDelta, Utc};
use serde::{Deserialize, Serialize};
use zylos_juridico::calendario::Calendario;
use zylos_juridico::calendario_tribunal::{atualizar, embutido, escrever, ler, Dia};
use zylos_juridico::feriados_municipais::{self, Municipal};
use zylos_juridico::feriados_tjes::{atos_de_prazo, ler_pagina, Ato};
use zylos_juridico::normas::sem_acento;

use crate::djen::gravar_atomico;

const FERIADOS: &str = "https://www.tjes.jus.br/institucional/setores/sgp/feriados-do-ano/";
const ATOS: &str = "https://www.tjes.jus.br/publicacoes/atos-normativos-tjes/atos-normativos-";
const CALENDARIO: &str = "calendario-tjes.txt";
const LISTA_ATOS: &str = "atos-tjes.txt";
const MUNICIPAIS: &str = "https://www.tjes.jus.br/consultas/feriados/feriados-municipais/";
const LISTA_MUNICIPAIS: &str = "municipais-tjes.json";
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

fn cliente() -> Result<reqwest::Client> {
    let cliente = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent("zylos-djen")
        .build()?;
    Ok(cliente)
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
        let cliente = cliente()?;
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

/// A lista municipal como ficou no disco.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ListaMunicipal {
    pub lida_em: Option<DateTime<Utc>>,
    pub erro: Option<String>,
    pub itens: Vec<Municipal>,
}

/// Lê o arquivo de feriados municipais; sem arquivo ou ilegível, a lista vazia.
pub fn municipais(pasta: &Path) -> ListaMunicipal {
    fs::read_to_string(pasta.join(LISTA_MUNICIPAIS))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

/// Renova a lista municipal se ela tem mais de um dia. Fora do ar, a antiga fica, com o erro.
pub async fn renovar_municipais(pasta: &Path) -> Result<()> {
    let idade = municipais(pasta).lida_em.map(|t| Utc::now() - t);
    if idade.is_some_and(|i| i < TimeDelta::days(1)) {
        return Ok(());
    }
    renovar_municipais_em(pasta, MUNICIPAIS).await
}

async fn renovar_municipais_em(pasta: &Path, url: &str) -> Result<()> {
    let ler = async {
        let html = baixar(&cliente()?, url).await?;
        feriados_municipais::ler_pagina(&html).map_err(anyhow::Error::msg)
    };
    let lista = match ler.await {
        Ok(itens) => ListaMunicipal {
            lida_em: Some(Utc::now()),
            erro: None,
            itens,
        },
        Err(e) => ListaMunicipal {
            erro: Some(format!("{e:#}")),
            ..municipais(pasta)
        },
    };
    gravar_atomico(&pasta.join(LISTA_MUNICIPAIS), &serde_json::to_vec(&lista)?)
}

/// Os avisos da lista municipal para o órgão, entre as datas.
pub fn avisos_municipais(
    lista: &ListaMunicipal,
    orgao: &str,
    inicio: NaiveDate,
    fim: NaiveDate,
    cal: &Calendario,
) -> Vec<String> {
    let mut avisos = Vec::new();
    match lista.lida_em {
        None => avisos.push(format!(
            "feriados municipais: lista do TJES não consultada ({})",
            lista.erro.as_deref().unwrap_or("ainda não consultada")
        )),
        Some(lida_em) if lista.erro.is_some() => avisos.push(format!(
            "feriados municipais: lista do TJES não consultada hoje ({}); usei a de {}",
            lista.erro.as_deref().unwrap_or("erro desconhecido"),
            lida_em.format("%d/%m/%Y")
        )),
        _ => {}
    }
    for m in feriados_municipais::no_periodo(&lista.itens, orgao, inicio, fim, cal) {
        let periodo = if m.inicio == m.fim {
            m.inicio.format("%d/%m/%Y").to_string()
        } else {
            format!(
                "{} a {}",
                m.inicio.format("%d/%m/%Y"),
                m.fim.format("%d/%m/%Y")
            )
        };
        let aviso = format!(
            "a lista de feriados municipais do TJES traz, para {}, {}: {}. Pode ser feriado, bloqueio de pauta ou férias: não entrou na conta, confira ({})",
            m.comarca.to_uppercase(),
            periodo,
            m.motivo,
            MUNICIPAIS
        );
        avisos.push(if sem_acento(&m.motivo).contains("suspensao") {
            format!("ATENÇÃO, possível suspensão de prazo: {aviso}")
        } else {
            aviso
        });
    }
    avisos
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
    fn sem_arquivo() {
        let pasta = tempfile::tempdir().unwrap();
        let lista = municipais(pasta.path());
        assert!(lista.itens.is_empty());
        assert_eq!(lista.lida_em, None);
        assert_eq!(lista.erro, None);
    }

    #[tokio::test]
    async fn servidor_200_e_depois_500() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let pasta = tempfile::tempdir().unwrap();
        let ouvinte = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/feriados", ouvinte.local_addr().unwrap());
        let html = r#"<table>
<tr><td>Vila Velha</td><td>24/06/2026</td><td>Aniversário</td><td>Lei 1</td></tr>
<tr><td>Vitória</td><td>20/12/2026 - 06/01/2027</td><td>Recesso</td><td>Lei 2</td></tr>
<tr><td>Serra</td><td>10/09/2026</td><td>Feriado</td><td>Lei 3</td></tr>
<tr><td>Aracruz</td><td>15/08/2026</td><td>Festa</td><td>Lei 4</td></tr>
<tr><td>Cachoeiro</td><td>11/09/2026</td><td>Feriado</td><td>Lei 5</td></tr>
</table>"#;
        tokio::spawn(async move {
            let mut n = 0;
            while let Ok((mut fluxo, _)) = ouvinte.accept().await {
                let mut pedido = Vec::new();
                while !pedido.ends_with(b"\r\n\r\n") {
                    match fluxo.read_u8().await {
                        Ok(b) => pedido.push(b),
                        Err(_) => break,
                    }
                }
                n += 1;
                let (status, corpo) = if n == 1 {
                    (200, html.to_string())
                } else {
                    (500, String::new())
                };
                let texto = format!(
                    "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
                    corpo.len()
                );
                fluxo.write_all(texto.as_bytes()).await.unwrap();
            }
        });
        renovar_municipais_em(pasta.path(), &url).await.unwrap();
        let lista = municipais(pasta.path());
        assert_eq!(lista.itens.len(), 5);
        assert_eq!(lista.erro, None);
        let lida_em = lista.lida_em.unwrap();
        renovar_municipais_em(pasta.path(), &url).await.unwrap();
        let lista = municipais(pasta.path());
        assert_eq!(lista.itens.len(), 5);
        assert_eq!(lista.lida_em, Some(lida_em));
        assert!(lista.erro.is_some());
        let avisos = avisos_municipais(
            &lista,
            "1ª Vara Cível de Vila Velha",
            NaiveDate::from_ymd_opt(2026, 6, 24).unwrap(),
            NaiveDate::from_ymd_opt(2026, 6, 24).unwrap(),
            &Calendario::default(),
        );
        assert!(avisos.iter().any(|a| a.contains("não consultada hoje")));
    }

    #[tokio::test]
    async fn servidor_403_na_primeira_vez() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let pasta = tempfile::tempdir().unwrap();
        let ouvinte = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/feriados", ouvinte.local_addr().unwrap());
        tokio::spawn(async move {
            while let Ok((mut fluxo, _)) = ouvinte.accept().await {
                let mut pedido = Vec::new();
                while !pedido.ends_with(b"\r\n\r\n") {
                    match fluxo.read_u8().await {
                        Ok(b) => pedido.push(b),
                        Err(_) => break,
                    }
                }
                fluxo
                    .write_all(b"HTTP/1.1 403 X\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                    .await
                    .unwrap();
            }
        });
        renovar_municipais_em(pasta.path(), &url).await.unwrap();
        let lista = municipais(pasta.path());
        assert_eq!(lista.lida_em, None);
        let avisos = avisos_municipais(
            &lista,
            "1ª Vara Cível de Vila Velha",
            NaiveDate::from_ymd_opt(2026, 6, 24).unwrap(),
            NaiveDate::from_ymd_opt(2026, 6, 24).unwrap(),
            &Calendario::default(),
        );
        assert_eq!(avisos.len(), 1);
        assert!(avisos[0].contains("não consultada"));
    }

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
