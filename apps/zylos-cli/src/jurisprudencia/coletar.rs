//! O laço de páginas de uma base do TJES. A rede entra como função, para o teste usar um
//! tribunal de mentira.

use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use zylos_juridico::divisao::{Coleta, Janela, Limites};
use zylos_juridico::tjes::{self, Base, Decisao, Pagina};

/// Acima disto o período é dividido por data. O tribunal deixa ir mais fundo (conferido até a
/// posição 12.000), mas página funda pesa mais para ele.
const TETO: u64 = 1000;
/// Falhas seguidas que encerram a base; o que faltou fica para a retomada.
const FALHAS_SEGUIDAS: u32 = 3;

pub(super) enum Erro {
    /// O tribunal recusou o acesso: não se insiste em base nenhuma.
    Recusou(String),
    Falhou(String),
}

#[derive(Debug, Serialize)]
pub(super) struct Achado {
    pub base: Base,
    /// Quantas decisões o tribunal diz ter.
    pub total: u64,
    /// Quantas vieram, contando as repetidas.
    pub recebidas: usize,
    /// Quantas das recebidas repetiam o texto de outra e foram juntadas a ela.
    pub repetidas: usize,
    pub falhas: Vec<String>,
    /// Veio tudo o que foi pedido.
    pub completo: bool,
    #[serde(skip)]
    pub decisoes: Vec<Decisao>,
    /// O tribunal recusou o acesso.
    #[serde(skip)]
    pub recusou: bool,
}

impl Achado {
    pub(super) fn novo(base: Base) -> Self {
        Achado {
            base,
            total: 0,
            recebidas: 0,
            repetidas: 0,
            falhas: Vec::new(),
            completo: false,
            decisoes: Vec::new(),
            recusou: false,
        }
    }

    fn com_decisoes(mut self, decisoes: Vec<Decisao>) -> Self {
        self.decisoes = tjes::juntar_repetidas(decisoes);
        self.repetidas = self.decisoes.iter().map(|d| d.repetidas.len()).sum();
        self.recebidas = self.decisoes.len() + self.repetidas;
        self
    }
}

/// As primeiras `quantos` decisões de texto distinto, na ordem do tribunal.
pub(super) async fn primeiras(
    mut pedir: impl AsyncFnMut(&str, u32, Option<Janela>) -> Result<Pagina, Erro>,
    base: Base,
    consulta: &str,
    quantos: usize,
) -> Achado {
    let mut achado = Achado::novo(base);
    let mut decisoes: Vec<Decisao> = Vec::new();
    let mut lidas = 0u64;
    for pagina in 1.. {
        match pedir(consulta, pagina, None).await {
            Ok(p) => {
                achado.total = p.total;
                let acabou = p.decisoes.is_empty();
                lidas += p.decisoes.len() as u64;
                decisoes.extend(p.decisoes);
                decisoes = tjes::juntar_repetidas(decisoes);
                if decisoes.len() >= quantos || lidas >= p.total {
                    achado.completo = true;
                    break;
                }
                if acabou {
                    achado
                        .falhas
                        .push("a página veio vazia antes do fim da lista".into());
                    break;
                }
            }
            Err(e) => {
                achado.anotar(e);
                break;
            }
        }
    }
    decisoes.truncate(quantos);
    achado.com_decisoes(decisoes)
}

impl Achado {
    fn anotar(&mut self, e: Erro) {
        self.recusou = matches!(e, Erro::Recusou(_));
        let (Erro::Recusou(m) | Erro::Falhou(m)) = e;
        self.falhas.push(m);
    }
}

/// O que fica no disco para retomar uma coleta por período.
#[derive(Serialize, Deserialize)]
struct Guardado {
    consulta: String,
    coleta: Coleta,
    decisoes: Vec<Decisao>,
}

/// Todas as decisões do período, dividido por data quando passa do teto.
pub(super) async fn periodo(
    mut pedir: impl AsyncFnMut(&str, u32, Option<Janela>) -> Result<Pagina, Erro>,
    base: Base,
    consulta: &str,
    janela: Janela,
    arquivo: &Path,
) -> Result<Achado> {
    let mut g = abrir(arquivo, &tjes::no_periodo(base, consulta, janela), janela)?;
    let mut achado = Achado::novo(base);
    let mut seguidas = 0;
    while let Some(pedido) = g.coleta.proximo() {
        let desta_janela = tjes::no_periodo(base, consulta, pedido.janela);
        match pedir(&desta_janela, pedido.pagina, Some(pedido.janela)).await {
            Ok(p) => {
                seguidas = 0;
                let ids: Vec<String> = p.decisoes.iter().map(|d| d.id.clone()).collect();
                let novas = g.coleta.receber(p.total, &ids);
                let decisoes = p.decisoes.into_iter().enumerate();
                g.decisoes
                    .extend(decisoes.filter(|(i, _)| novas.contains(i)).map(|(_, d)| d));
            }
            Err(Erro::Falhou(m)) => {
                seguidas += 1;
                g.coleta.falhar(m);
            }
            // O pedido continua na fila para a retomada.
            Err(e) => {
                achado.anotar(e);
                break;
            }
        }
        gravar(arquivo, &serde_json::to_vec(&g)?)?;
        if seguidas == FALHAS_SEGUIDAS {
            break;
        }
    }
    let resumo = g.coleta.resumo();
    achado.total = resumo.esperado;
    achado.completo = resumo.completo;
    achado.falhas.extend(g.coleta.falhas().iter().map(|f| {
        format!(
            "{} a {}, página {}: {}",
            f.pedido.janela.inicio.format("%d/%m/%Y"),
            f.pedido.janela.fim.format("%d/%m/%Y"),
            f.pedido.pagina,
            f.motivo.texto()
        )
    }));
    if resumo.pendentes > 0 {
        achado.falhas.push(format!(
            "faltaram {} pedidos; repita o comando para continuar",
            resumo.pendentes
        ));
    }
    Ok(achado.com_decisoes(g.decisoes))
}

/// Continua a coleta incompleta da mesma consulta; senão, começa outra.
fn abrir(arquivo: &Path, consulta: &str, janela: Janela) -> Result<Guardado> {
    if arquivo.exists() {
        let dados =
            std::fs::read(arquivo).with_context(|| format!("lendo {}", arquivo.display()))?;
        let mut g: Guardado = serde_json::from_slice(&dados).with_context(|| {
            format!(
                "{} está ilegível; apague-o para começar de novo",
                arquivo.display()
            )
        })?;
        if g.consulta == consulta && !g.coleta.resumo().completo {
            g.coleta.repetir_falhas();
            return Ok(g);
        }
    }
    let limites = Limites {
        teto: TETO,
        por_pagina: tjes::POR_PAGINA,
    };
    Ok(Guardado {
        consulta: consulta.into(),
        coleta: Coleta::nova(janela, limites).context("limites da coleta zerados")?,
        decisoes: Vec::new(),
    })
}

/// Grava inteiro ou não grava.
pub(super) fn gravar(destino: &Path, dados: &[u8]) -> Result<()> {
    let mut parcial = destino.as_os_str().to_owned();
    parcial.push(".parcial");
    std::fs::write(&parcial, dados)
        .and_then(|()| std::fs::rename(&parcial, destino))
        .with_context(|| format!("gravando {}", destino.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    const POR_DIA: usize = 400;

    fn marco(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2024, 3, d).unwrap()
    }

    /// 400 decisões por dia, de 1 a 4 de março.
    fn tribunal(pagina: u32, janela: Janela) -> Pagina {
        let todas: Vec<Decisao> = (1..=4)
            .map(marco)
            .filter(|d| *d >= janela.inicio && *d <= janela.fim)
            .flat_map(|d| (0..POR_DIA).map(move |i| (d, i)))
            .map(|(d, i)| Decisao {
                base: Base::Pje1g,
                id: format!("{d}-{i}"),
                numero: String::new(),
                classe: String::new(),
                orgao: String::new(),
                relator: String::new(),
                data: Some(d),
                ementa: String::new(),
                inteiro_teor: String::new(),
                repetidas: Vec::new(),
            })
            .collect();
        let n = tjes::POR_PAGINA as usize;
        Pagina {
            total: todas.len() as u64,
            decisoes: todas
                .into_iter()
                .skip((pagina as usize - 1) * n)
                .take(n)
                .collect(),
        }
    }

    #[tokio::test]
    async fn periodo_grande_cai_no_meio_e_a_retomada_traz_tudo_sem_repetir() {
        let pasta = tempfile::tempdir().unwrap();
        let arquivo = pasta.path().join("a.coleta.json");
        let janela = Janela::nova(marco(1), marco(4)).unwrap();
        let mut pedidos = 0;
        let cai = async |_: &str, pagina: u32, j: Option<Janela>| {
            pedidos += 1;
            if pedidos > 10 {
                return Err(Erro::Falhou("sem rede".into()));
            }
            Ok(tribunal(pagina, j.unwrap()))
        };
        let a = periodo(cai, Base::Pje1g, "x", janela, &arquivo)
            .await
            .unwrap();
        assert!(!a.completo && !a.falhas.is_empty() && a.recebidas < 1600);

        let bom = async |_: &str, pagina: u32, j: Option<Janela>| Ok(tribunal(pagina, j.unwrap()));
        let b = periodo(bom, Base::Pje1g, "x", janela, &arquivo)
            .await
            .unwrap();
        assert!(b.completo, "{:?}", b.falhas);
        assert_eq!((b.total, b.recebidas), (1600, 1600));
        let ids: std::collections::BTreeSet<_> = b.decisoes.iter().map(|d| &d.id).collect();
        assert_eq!(ids.len(), 1600);
    }

    #[tokio::test]
    async fn recusa_do_tribunal_para_na_hora_e_o_pedido_fica_para_depois() {
        let pasta = tempfile::tempdir().unwrap();
        let arquivo = pasta.path().join("a.coleta.json");
        let janela = Janela::nova(marco(1), marco(4)).unwrap();
        let mut pedidos = 0;
        let recusa = async |_: &str, _: u32, _: Option<Janela>| {
            pedidos += 1;
            Err(Erro::Recusou("recusado".into()))
        };
        let a = periodo(recusa, Base::Pje1g, "x", janela, &arquivo)
            .await
            .unwrap();
        assert!(a.recusou && !a.completo);
        assert_eq!(pedidos, 1);
    }

    #[tokio::test]
    async fn primeiras_para_no_pedido_e_nao_chama_falha_de_vazio() {
        let janela = Janela::nova(marco(1), marco(1)).unwrap();
        let bom = async |_: &str, pagina: u32, _: Option<Janela>| Ok(tribunal(pagina, janela));
        let a = primeiras(bom, Base::Pje1g, "x", 30).await;
        assert_eq!((a.total, a.recebidas, a.completo), (400, 30, true));
        // Cada decisão publicada duas vezes: vêm 30 distintas, e todas quando se pede demais.
        let em_dobro = async |_: &str, pagina: u32, _: Option<Janela>| {
            let mut p = tribunal(pagina, janela);
            for (i, d) in p.decisoes.iter_mut().enumerate() {
                d.numero = format!("{pagina}-{}", i / 2);
                d.inteiro_teor = "nego provimento".into();
            }
            Ok(p)
        };
        let d = primeiras(em_dobro, Base::Pje1g, "x", 30).await;
        assert_eq!((d.decisoes.len(), d.repetidas, d.recebidas), (30, 30, 60));
        let t = primeiras(em_dobro, Base::Pje1g, "x", 1000).await;
        assert_eq!(
            (t.decisoes.len(), t.recebidas, t.completo),
            (200, 400, true)
        );
        let ruim = async |_: &str, _: u32, _: Option<Janela>| Err(Erro::Falhou("HTTP 500".into()));
        let b = primeiras(ruim, Base::Pje1g, "x", 30).await;
        assert!(!b.completo);
        assert_eq!(b.falhas, ["HTTP 500"]);
    }
}
