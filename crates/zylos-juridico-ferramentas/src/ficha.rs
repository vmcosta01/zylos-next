//! A ficha de um processo (F89.10): partes, fase, prazos, peças e o que falta, montada na hora do
//! que o zylos já leu do PJe, do painel do dia e dos casos. Não guarda nada nem consulta o
//! tribunal, e o que mostra é igual à base de onde saiu.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use anyhow::Result;
use chrono::{DateTime, FixedOffset, NaiveDate, Utc};
use serde::Serialize;

use crate::dia::{Config, Dia};
use crate::pje::estado::Estado;
use crate::pje::{self, Guardado};
use zylos_juridico::caso::ligacoes;
use zylos_juridico::caso::resumo::{self, Resumo};
use zylos_juridico::cnj::{self, Numero};
use zylos_juridico::mapa_autos::{montar, Mapa};
use zylos_juridico::mni::{self, Movimento, Parte};
use zylos_juridico::movimentacoes::{classificar, Tipo};
use zylos_juridico::normas::sem_acento;
use zylos_juridico::painel_dia::{Linha, Painel, ProcessoVisto};

/// Quantas pastas de trabalho são olhadas à procura de casos, das mais novas para as mais antigas.
const PASTAS_DE_CASO: usize = 500;
/// Com mais que isto o desenho não se lê.
const PONTOS_NO_MAPA: usize = 300;

#[cfg(test)]
mod testes;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Leitura {
    NaoLido,
    /// Em segredo de justiça, sem a liberação da pessoa: nada do PJe é mostrado.
    Sigiloso,
    Lido,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NomeDaFase {
    EmAndamento,
    Sentenciado,
    JulgadoNoTribunal,
    TransitadoEmJulgado,
    Cumprimento,
    Baixado,
}

/// A fase e o movimento de onde ela saiu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Fase {
    pub nome: NomeDaFase,
    pub movimento: String,
    pub data: String,
    /// A sentença ou o acórdão guardado, quando a fase veio dele.
    pub peca: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Situacao {
    Guardada,
    /// Guardada, mas com página de imagem, que não foi lida.
    SemTexto,
    /// Pode ser uma intimação: abrir pelo zylos faria o prazo correr.
    SoNoPje,
    FaltaBaixar,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Peca {
    pub id: String,
    pub descricao: Option<String>,
    pub data: Option<String>,
    pub situacao: Situacao,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Grau {
    pub grau: u8,
    pub orgao: Option<String>,
    pub ajuizamento: Option<String>,
    pub lido_em: DateTime<Utc>,
    pub partes: Vec<Parte>,
    pub fase: Option<Fase>,
    /// Da mais nova para a mais antiga.
    pub pecas: Vec<Peca>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "que", rename_all = "snake_case")]
pub enum Falta {
    LerNoPje,
    LiberarSigilo,
    /// Há movimentação mais nova que a última leitura do PJe.
    LerDeNovo {
        lido_em: DateTime<Utc>,
        novidade: NaiveDate,
    },
    ConferirPrazos {
        n: usize,
    },
    LerPublicacoes {
        n: usize,
    },
    Pecas {
        situacao: Situacao,
        n: usize,
    },
    Contradicoes {
        n: usize,
    },
    Refazer {
        n: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ficha {
    pub processo: String,
    pub tribunal: Option<String>,
    pub leitura: Leitura,
    pub graus: Vec<Grau>,
    /// Prazos que a pessoa conferiu.
    pub conferidos: Vec<Linha>,
    /// Prazos que o zylos sugere, ainda sem conferência.
    pub sugeridos: Vec<Linha>,
    /// Publicações sem leitura e sem prazo sugerido.
    pub chegou: Vec<Linha>,
    /// Há quanto tempo não se conhece movimentação, quando é muito.
    pub parado: Option<String>,
    pub ignorado: bool,
    pub casos: Vec<Resumo>,
    /// Bancos de caso que não abriram: sem eles, a lista de contradições pode estar incompleta.
    pub casos_com_erro: usize,
    pub falta: Vec<Falta>,
}

/// Um processo que o zylos já viu, no PJe ou no Diário.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Conhecido {
    pub processo: String,
    pub tribunal: Option<String>,
    /// Vazia quando só se conhece pelo Diário ou quando está em segredo de justiça.
    pub partes: Vec<String>,
    pub baixado: bool,
}

/// Os números de processo citados em `texto`, sem repetir, na ordem em que aparecem.
pub fn numeros_em(texto: &str) -> Vec<Numero> {
    let mut achados: Vec<Numero> = Vec::new();
    for pedaco in texto.split(|c: char| !c.is_ascii_digit() && c != '.' && c != '-') {
        if let Some(n) = cnj::ler(pedaco.trim_matches(['.', '-'])).filter(Numero::valido) {
            if !achados.contains(&n) {
                achados.push(n);
            }
        }
    }
    achados
}

/// As partes de um processo já lido no PJe; vazio se não foi lido ou se está em segredo de justiça.
pub fn partes_do_processo(casa: &Path, tenant: &str, numero: &Numero) -> Result<Vec<String>> {
    let lidos = pje::guardados(casa, tenant, numero)?;
    let mut partes: Vec<String> = lidos
        .iter()
        .flatten()
        .flat_map(|g| &g.processo.partes)
        .map(|p| p.nome.clone())
        .collect();
    partes.sort();
    partes.dedup();
    Ok(partes)
}

/// Os dados de um tenant num instante, para montar uma ou várias fichas.
pub struct Fichas {
    casa: PathBuf,
    tenant: String,
    painel: Painel,
    vistos: Vec<ProcessoVisto>,
    casos: Vec<PathBuf>,
}

impl Fichas {
    /// Os casos ficam nas pastas de trabalho dos bots do tenant: as de `espacos` e as `fixas`, que
    /// são as dos bots com pasta própria.
    pub fn novo(
        casa: &Path,
        tenant: &str,
        agora: DateTime<FixedOffset>,
        config: Option<&Config>,
        espacos: &Path,
        fixas: &[PathBuf],
    ) -> Result<Self> {
        let dia = Dia::novo(casa, tenant);
        Ok(Self {
            casa: casa.to_path_buf(),
            tenant: tenant.to_string(),
            painel: dia.painel(agora, config)?,
            vistos: dia.processos()?,
            casos: bancos_de_caso(espacos, fixas),
        })
    }

    /// Todos os processos que o zylos conhece, em ordem de número.
    pub fn conhecidos(&self) -> Result<Vec<Conhecido>> {
        let estado = Estado::novo(&self.casa, &self.tenant);
        let mut numeros: Vec<Numero> = estado
            .processos()?
            .iter()
            .chain(self.vistos.iter().map(|v| &v.processo))
            .filter_map(|n| cnj::ler(n))
            .collect();
        numeros.sort_by_key(Numero::formatado);
        numeros.dedup_by_key(|n| n.formatado());
        numeros
            .into_iter()
            .map(|n| {
                let processo = n.formatado();
                Ok(Conhecido {
                    baixado: self
                        .vistos
                        .iter()
                        .any(|v| v.processo == processo && v.baixado),
                    tribunal: n.sigla(),
                    partes: partes_do_processo(&self.casa, &self.tenant, &n)?,
                    processo,
                })
            })
            .collect()
    }

    /// Peças, pessoas e fatos do processo (F92.6). `None`: sem nada lido do PJe, ou em segredo de
    /// justiça sem a liberação. O segundo valor conta os casos que não abriram.
    pub fn mapa(&self, numero: &Numero) -> Result<Option<(Mapa, usize)>> {
        let Some(pecas) = pje::pecas_da_pessoa(&self.casa, &self.tenant, numero)? else {
            return Ok(None);
        };
        let mut casos = Vec::new();
        let mut com_erro = 0;
        for banco in &self.casos {
            match ligacoes::do_processo(banco, numero) {
                Ok(caso) => casos.extend(caso),
                Err(_) => com_erro += 1,
            }
        }
        Ok(Some((montar(&pecas, &casos, PONTOS_NO_MAPA), com_erro)))
    }

    pub fn do_processo(&self, numero: &Numero) -> Result<Ficha> {
        let processo = numero.formatado();
        let deste = |linhas: &[Linha]| -> Vec<Linha> {
            linhas
                .iter()
                .filter(|l| l.item.processo == processo)
                .cloned()
                .collect()
        };
        let lidos = pje::guardados(&self.casa, &self.tenant, numero)?;
        let leitura = match &lidos {
            None => Leitura::Sigiloso,
            Some(g) if g.is_empty() => Leitura::NaoLido,
            Some(_) => Leitura::Lido,
        };
        let visto = self.vistos.iter().find(|v| v.processo == processo);
        let mut casos = Vec::new();
        let mut casos_com_erro = 0;
        for banco in &self.casos {
            match resumo::do_processo(banco, numero) {
                Ok(Some(r)) if !casos.contains(&r) => casos.push(r),
                Ok(_) => {}
                Err(_) => casos_com_erro += 1,
            }
        }
        let mut ficha = Ficha {
            tribunal: numero.sigla(),
            leitura,
            graus: lidos.iter().flatten().map(grau).collect(),
            conferidos: deste(&self.painel.conferidos),
            sugeridos: deste(&self.painel.sugeridos),
            chegou: deste(&self.painel.chegou),
            parado: self
                .painel
                .parados
                .iter()
                .find(|p| p.processo.processo == processo)
                .map(|p| p.motivo.clone()),
            ignorado: visto.is_some_and(|v| v.ignorado),
            casos,
            casos_com_erro,
            falta: Vec::new(),
            processo,
        };
        ficha.falta = o_que_falta(&ficha, visto.map(|v| v.ultima));
        Ok(ficha)
    }
}

fn o_que_falta(f: &Ficha, ultima: Option<NaiveDate>) -> Vec<Falta> {
    let mut falta = Vec::new();
    match f.leitura {
        Leitura::NaoLido => falta.push(Falta::LerNoPje),
        Leitura::Sigiloso => falta.push(Falta::LiberarSigilo),
        Leitura::Lido => {}
    }
    let lido_em = f.graus.iter().map(|g| g.lido_em).max();
    if let (Some(lido_em), Some(novidade)) = (lido_em, ultima) {
        if novidade > lido_em.with_timezone(&chrono::Local).date_naive() {
            falta.push(Falta::LerDeNovo { lido_em, novidade });
        }
    }
    let mut contar = |n: usize, nova: &dyn Fn(usize) -> Falta| {
        if n > 0 {
            falta.push(nova(n));
        }
    };
    contar(f.sugeridos.len(), &|n| Falta::ConferirPrazos { n });
    contar(f.chegou.len(), &|n| Falta::LerPublicacoes { n });
    let pecas = |s: Situacao| {
        let todas = f.graus.iter().flat_map(|g| &g.pecas);
        todas.filter(|p| p.situacao == s).count()
    };
    for situacao in [Situacao::SoNoPje, Situacao::FaltaBaixar, Situacao::SemTexto] {
        contar(pecas(situacao), &|n| Falta::Pecas { situacao, n });
    }
    let dos_casos = |quantos: fn(&Resumo) -> usize| f.casos.iter().map(quantos).sum();
    contar(dos_casos(|c| c.contradicoes.len()), &|n| {
        Falta::Contradicoes { n }
    });
    contar(dos_casos(|c| c.a_refazer.len()), &|n| Falta::Refazer { n });
    falta
}

fn grau(g: &Guardado) -> Grau {
    let mut pecas: Vec<Peca> = g
        .processo
        .documentos
        .iter()
        .map(|d| {
            let guardada = g.entrada(&d.id);
            Peca {
                id: d.id.clone(),
                descricao: d.descricao.clone(),
                data: d.data.clone(),
                situacao: match guardada {
                    Some(e) if e.paginas == 0 || e.sem_texto > 0 => Situacao::SemTexto,
                    Some(_) => Situacao::Guardada,
                    None if mni::pode_ser_intimacao(d) => Situacao::SoNoPje,
                    None => Situacao::FaltaBaixar,
                },
            }
        })
        .collect();
    pecas.sort_by(|a, b| b.data.cmp(&a.data));
    Grau {
        grau: g.grau,
        orgao: g.processo.orgao.clone(),
        ajuizamento: g.processo.ajuizamento.clone(),
        lido_em: g.lido_em,
        partes: g.processo.partes.clone(),
        fase: fase(&g.processo.movimentos, &pecas),
        pecas,
    }
}

/// A fase que o movimento, sozinho, prova. `None`: ele não muda a fase.
fn fase_do_movimento(descricao: &str) -> Option<NomeDaFase> {
    let n = sem_acento(descricao);
    if n.starts_with("juntada") || n.starts_with("conclus") {
        return None;
    }
    if n.contains("desarquiva")
        || n.contains("reativa")
        || (n.contains("sentenca") && (n.contains("anulad") || n.contains("cassad")))
    {
        return Some(NomeDaFase::EmAndamento);
    }
    if n.contains("cumprimento de sentenca") {
        return Some(NomeDaFase::Cumprimento);
    }
    match classificar(descricao) {
        Tipo::Baixa => Some(NomeDaFase::Baixado),
        Tipo::Transito => Some(NomeDaFase::TransitadoEmJulgado),
        Tipo::Acordao => Some(NomeDaFase::JulgadoNoTribunal),
        Tipo::Sentenca => Some(NomeDaFase::Sentenciado),
        _ => None,
    }
}

/// O movimento mais novo que prova uma fase; sem nenhum, em andamento pelo último movimento.
fn fase(movimentos: &[Movimento], pecas: &[Peca]) -> Option<Fase> {
    let mut novos: Vec<&Movimento> = movimentos.iter().collect();
    novos.sort_by(|a, b| b.data.cmp(&a.data));
    let provada = novos
        .iter()
        .find_map(|m| Some((*m, fase_do_movimento(&m.descricao)?)));
    let (m, nome) = provada.or_else(|| Some((*novos.first()?, NomeDaFase::EmAndamento)))?;
    let palavra = match nome {
        NomeDaFase::Sentenciado => Some("sentenca"),
        NomeDaFase::JulgadoNoTribunal => Some("acordao"),
        _ => None,
    };
    let dia = |d: &str| d.get(..10).unwrap_or(d).to_string();
    // A lista vem da mais nova para a mais antiga; peça de depois do movimento é outra.
    let peca = palavra.and_then(|p| {
        pecas.iter().find(|x| {
            matches!(x.situacao, Situacao::Guardada | Situacao::SemTexto)
                && x.descricao
                    .as_deref()
                    .is_some_and(|d| sem_acento(d).contains(p))
                && x.data.as_deref().is_some_and(|d| dia(d) <= dia(&m.data))
        })
    });
    Some(Fase {
        nome,
        movimento: m.descricao.clone(),
        data: m.data.clone(),
        peca: peca.map(|p| p.id.clone()),
    })
}

/// Os `.db` das pastas de trabalho, direto nelas ou uma pasta abaixo.
fn bancos_de_caso(espacos: &Path, fixas: &[PathBuf]) -> Vec<PathBuf> {
    let filhos = |pasta: &Path| -> Vec<PathBuf> {
        let Ok(entradas) = std::fs::read_dir(pasta) else {
            return Vec::new();
        };
        entradas
            .flatten()
            .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
            .map(|e| e.path())
            .collect()
    };
    let e_banco = |p: &PathBuf| p.extension().is_some_and(|x| x == "db") && p.is_file();
    let mut pastas: Vec<PathBuf> = filhos(espacos).into_iter().filter(|p| p.is_dir()).collect();
    pastas.sort_by_cached_key(|p| {
        std::cmp::Reverse(std::fs::metadata(p).and_then(|m| m.modified()).ok())
    });
    pastas.truncate(PASTAS_DE_CASO);
    pastas.extend_from_slice(fixas);
    // Uma pasta fixa pode estar dentro de `espacos`: o mesmo banco não conta duas vezes.
    let mut vistos = HashSet::new();
    pastas
        .iter()
        .flat_map(|p| {
            let dentro = filhos(p);
            let abaixo = dentro
                .iter()
                .filter(|d| d.is_dir())
                .take(PASTAS_DE_CASO)
                .flat_map(|d| filhos(d));
            dentro
                .iter()
                .cloned()
                .chain(abaixo)
                .filter(e_banco)
                .collect::<Vec<_>>()
        })
        .filter(|b| vistos.insert(b.canonicalize().unwrap_or_else(|_| b.clone())))
        .collect()
}
