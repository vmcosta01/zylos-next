//! `zylos jurisprudencia`: busca decisões do TJES com o inteiro teor (F78.1). As consultas e a
//! leitura estão em `zylos_juridico::tjes`; aqui ficam a rede, o disco e a tela.
//!
//! Erro nunca vira "nada encontrado", certificado inválido nunca é aceito e recusa do tribunal
//! encerra a busca, sem insistir.

mod coletar;

use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result};
use chrono::NaiveDate;
use clap::Args;

use crate::Resultado;
use coletar::{Achado, Erro};
use zylos_juridico::cnj::{self, Numero};
use zylos_juridico::divisao::Janela;
use zylos_juridico::tjes::{self, Base, Decisao, Pagina};

/// Espera entre dois pedidos, para não pesar no tribunal.
const ESPERA: Duration = Duration::from_secs(1);
/// Quantas decisões aparecem na tela; todas vão para o arquivo.
const NA_TELA: usize = 10;

#[derive(Args)]
pub struct ArgsJurisprudencia {
    /// O que buscar: palavras, "expressão exata" entre aspas, AND, OR e NOT
    #[arg(required_unless_present = "numero", conflicts_with = "numero")]
    pub termos: Vec<String>,
    /// Todas as decisões de um processo (número do CNJ)
    #[arg(long)]
    pub numero: Option<String>,
    /// Bases, separadas por vírgula: pje1g, pje2g, pje2g_mono, legado, turma_recursal_legado
    /// (padrão: pje2g por palavra e todas por número)
    #[arg(long, value_delimiter = ',')]
    pub base: Vec<String>,
    /// Primeiro dia (AAAA-MM-DD): traz tudo o que houver no período
    #[arg(long, requires = "ate")]
    pub de: Option<NaiveDate>,
    /// Último dia (AAAA-MM-DD)
    #[arg(long, requires = "de")]
    pub ate: Option<NaiveDate>,
    /// Sem período: quantas decisões trazer de cada base
    #[arg(long, default_value_t = 10, value_parser = clap::value_parser!(u16).range(1..=200))]
    pub quantos: u16,
    /// Onde guardar o resultado (padrão: ~/.zylos/jurisprudencia)
    #[arg(long)]
    pub saida: Option<PathBuf>,
}

/// Busca, grava o inteiro teor e devolve o que mostrar.
pub async fn buscar(a: ArgsJurisprudencia, em_json: bool) -> Result<Resultado> {
    let numero = a.numero.as_deref().map(ler_numero).transpose()?;
    let palavras = match &numero {
        Some(_) => String::new(),
        None => tjes::por_palavras(&a.termos.join(" ")).map_err(anyhow::Error::msg)?,
    };
    let bases = bases(&a.base, numero.is_some())?;
    let janela = match a.de.zip(a.ate) {
        Some((de, ate)) => Some(Janela::nova(de, ate).context("--de precisa ser antes de --ate")?),
        None => None,
    };
    let pasta = a.saida.clone().map_or_else(pasta_padrao, Ok)?;
    std::fs::create_dir_all(&pasta).with_context(|| format!("criando {}", pasta.display()))?;
    let nome = nome_do_arquivo(
        numero.as_ref().map_or(palavras.clone(), Numero::formatado),
        janela,
    );

    let cliente = reqwest::Client::builder()
        .timeout(Duration::from_secs(60))
        .https_only(true)
        .user_agent("zylos-jurisprudencia")
        .build()?;
    let mut achados: Vec<Achado> = Vec::new();
    for base in bases {
        if achados.iter().any(|a| a.recusou) {
            let mut pulada = Achado::novo(base);
            pulada
                .falhas
                .push("não consultada: o tribunal recusou o acesso".into());
            achados.push(pulada);
            continue;
        }
        let consulta = match &numero {
            Some(n) => tjes::por_numero(base, n),
            None => palavras.clone(),
        };
        let pedir = async |consulta: &str, pagina: u32, janela: Option<Janela>| {
            let p = pagina_do_tribunal(&cliente, base, consulta, pagina, janela).await?;
            conferir_numero(p, numero.as_ref())
        };
        achados.push(match janela {
            None => coletar::primeiras(pedir, base, &consulta, a.quantos.into()).await,
            Some(j) => {
                let estado = pasta.join(format!("{nome}.{}.coleta.json", base.codigo()));
                coletar::periodo(pedir, base, &consulta, j, &estado).await?
            }
        });
    }

    let arquivo = pasta.join(format!("{nome}.md"));
    let arquivo = guardar(&achados, &arquivo)?.then_some(arquivo);
    let texto = if em_json {
        let decisoes: Vec<&Decisao> = achados.iter().flat_map(|a| &a.decisoes).collect();
        let saida = serde_json::json!({"bases": achados, "decisoes": decisoes, "arquivo": arquivo});
        format!("{saida}\n")
    } else {
        relatorio(&achados, arquivo.as_deref())
    };
    Ok(Resultado::novo(texto, codigo_de_saida(&achados)))
}

/// 0 = achou e veio tudo o que foi pedido; 3 = nada encontrado; 1 = alguma base falhou.
fn codigo_de_saida(achados: &[Achado]) -> i32 {
    if achados.iter().any(|a| !a.completo) {
        1
    } else if achados.iter().all(|a| a.recebidas == 0) {
        3
    } else {
        0
    }
}

fn ler_numero(texto: &str) -> Result<Numero> {
    cnj::ler(texto)
        .filter(Numero::valido)
        .with_context(|| format!("\"{texto}\" não é um número de processo válido"))
}

fn bases(pedidas: &[String], por_numero: bool) -> Result<Vec<Base>> {
    if pedidas.is_empty() {
        return Ok(if por_numero {
            Base::TODAS.to_vec()
        } else {
            vec![Base::Pje2g]
        });
    }
    pedidas
        .iter()
        .map(|b| {
            Base::ler(b.trim()).with_context(|| {
                let todas = Base::TODAS.map(Base::codigo).join(", ");
                format!("não conheço a base \"{b}\"; as do TJES são {todas}")
            })
        })
        .collect()
}

fn pasta_padrao() -> Result<PathBuf> {
    let casa = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .context("não sei onde fica a pasta do usuário; use --saida")?;
    Ok(Path::new(&casa).join(".zylos").join("jurisprudencia"))
}

fn nome_do_arquivo(busca: String, janela: Option<Janela>) -> String {
    let busca = busca.to_lowercase();
    let mut nome = busca
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    nome.truncate(60);
    if let Some(j) = janela {
        nome.push_str(&format!("-{}-a-{}", j.inicio, j.fim));
    }
    nome
}

async fn pagina_do_tribunal(
    cliente: &reqwest::Client,
    base: Base,
    consulta: &str,
    pagina: u32,
    janela: Option<Janela>,
) -> Result<Pagina, Erro> {
    let parametros = tjes::parametros(base, consulta, pagina);
    // Leva a busca para fora: recibo antes de enviar. A pessoa pediu esta consulta pelo
    // próprio comando.
    {
        use zylos_egress::recibo::{self, Consentimento, Destino, TipoDestino};
        let dados = serde_json::to_vec(&parametros).unwrap_or_default();
        recibo::registrar(
            &Destino::de_url(TipoDestino::Conector, tjes::URL),
            &dados,
            Consentimento::Aprovacao {
                id: "zylos jurisprudencia consulta".into(),
            },
        )
        .map_err(|b| Erro::Falhou(format!("saída bloqueada antes do envio: {b:?}")))?;
    }
    tokio::time::sleep(ESPERA).await;
    let falhou = |e: reqwest::Error| Erro::Falhou(format!("sem resposta do tribunal: {e}"));
    let r = cliente
        .get(tjes::URL)
        .query(&parametros)
        .send()
        .await
        .map_err(falhou)?;
    let status = r.status();
    if matches!(status.as_u16(), 401 | 403 | 429) {
        return Err(Erro::Recusou(format!(
            "o tribunal recusou o acesso ({status}); não vou insistir"
        )));
    }
    if !status.is_success() {
        return Err(Erro::Falhou(format!("o tribunal respondeu {status}")));
    }
    let corpo = r.text().await.map_err(falhou)?;
    tjes::ler_resposta(&corpo, base, pagina, janela).map_err(Erro::Falhou)
}

/// Decisão de outro processo quer dizer que o tribunal não entendeu o filtro.
fn conferir_numero(p: Pagina, numero: Option<&Numero>) -> Result<Pagina, Erro> {
    match numero {
        Some(n) if !p.decisoes.iter().all(|d| tjes::e_do_processo(d, n)) => Err(Erro::Falhou(
            "o tribunal devolveu decisões de outro processo".into(),
        )),
        _ => Ok(p),
    }
}

/// Grava as decisões; `false` = não havia nenhuma.
fn guardar(achados: &[Achado], arquivo: &Path) -> Result<bool> {
    let hoje = chrono::Local::now().date_naive();
    let texto: Vec<String> = achados
        .iter()
        .flat_map(|a| &a.decisoes)
        .map(|d| tjes::em_markdown(d, hoje))
        .collect();
    if texto.is_empty() {
        return Ok(false);
    }
    coletar::gravar(arquivo, texto.join("\n---\n\n").as_bytes())?;
    Ok(true)
}

fn relatorio(achados: &[Achado], arquivo: Option<&Path>) -> String {
    let mut t = String::new();
    for a in achados {
        t.push_str(&format!(
            "{}: o tribunal tem {}, vieram {}{}{}\n",
            a.base.descricao(),
            a.total,
            a.recebidas,
            match a.repetidas {
                0 => String::new(),
                n => format!(" ({n} com texto repetido, juntadas)"),
            },
            if a.completo { "" } else { " (INCOMPLETO)" }
        ));
        for f in &a.falhas {
            t.push_str(&format!("  falhou: {f}\n"));
        }
    }
    for d in achados.iter().flat_map(|a| &a.decisoes).take(NA_TELA) {
        let data = d.data.map(|x| x.format("%d/%m/%Y").to_string());
        let resumo = if d.ementa.is_empty() {
            &d.inteiro_teor
        } else {
            &d.ementa
        };
        let resumo: String = resumo.replace('\n', " ").chars().take(200).collect();
        t.push_str(&format!(
            "\n{} · {} · {}\n{resumo}\n",
            d.numero,
            data.unwrap_or_default(),
            d.orgao
        ));
    }
    match arquivo {
        Some(a) => t.push_str(&format!("\nTexto completo: {}\n", a.display())),
        None if codigo_de_saida(achados) == 3 => t.push_str("Nada encontrado.\n"),
        None => t.push_str("A consulta falhou: isto não quer dizer que não haja decisão.\n"),
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn falha_nunca_aparece_como_nada_encontrado() {
        let mut vazia = Achado::novo(Base::Pje2g);
        vazia.completo = true;
        let mut falha = Achado::novo(Base::Legado);
        falha.falhas.push("HTTP 500".into());
        let achados = [vazia, falha];
        let t = relatorio(&achados, None);
        assert_eq!(codigo_de_saida(&achados), 1);
        assert!(
            t.contains("HTTP 500") && !t.contains("Nada encontrado"),
            "{t}"
        );
        assert_eq!(codigo_de_saida(&achados[..1]), 3);
        assert!(relatorio(&achados[..1], None).contains("Nada encontrado"));
    }

    #[test]
    fn nome_do_arquivo_serve_em_qualquer_sistema() {
        let dia = |d| NaiveDate::from_ymd_opt(2024, 3, d).unwrap();
        assert_eq!(
            nome_do_arquivo(
                "\"Plano de saúde\" AND reajuste".into(),
                Janela::nova(dia(1), dia(9))
            ),
            "plano-de-sa-de-and-reajuste-2024-03-01-a-2024-03-09"
        );
    }
}
