//! Bloco, franquia e teto das horas (F91.6). A ordem é fixa: bloco em cada lançamento, franquia
//! sobre a soma e teto por último.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use super::contas::{horas, reais, valor_das_horas, ErroHonorarios};
use super::livro::{Item, TipoItem};

/// Janela em que franquia e teto contam.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Janela {
    /// Por mês do dia da hora.
    #[default]
    Mes,
    /// No contrato inteiro.
    Contrato,
}

/// Teto de horas ou de dinheiro por janela.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Teto {
    Minutos(i64),
    Centavos(i64),
}

/// Regras de cobrança de horas do contrato.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Regras {
    pub bloco_minutos: Option<i64>,
    pub franquia_minutos: Option<i64>,
    pub teto: Option<Teto>,
    pub por: Janela,
}

impl Regras {
    pub(super) fn validar(&self, fixo: bool, hora: bool) -> Result<(), ErroHonorarios> {
        let recusa = |t: &str| Err(ErroHonorarios::Regra(t.to_string()));
        let teto = match self.teto {
            Some(Teto::Minutos(v) | Teto::Centavos(v)) => Some(v),
            None => None,
        };
        if self.bloco_minutos.is_some_and(|b| !(1..=60).contains(&b)) {
            return recusa("o bloco de tempo precisa ser de 1 a 60 minutos");
        }
        if self.franquia_minutos.is_some_and(|f| f <= 0) {
            return recusa("a franquia precisa ser maior que zero");
        }
        if teto.is_some_and(|t| t <= 0) {
            return recusa("o teto precisa ser maior que zero");
        }
        if self.franquia_minutos.is_some() && !fixo {
            return recusa("a franquia de horas é do contrato com honorário fixo: informe o fixo");
        }
        let alguma = self.bloco_minutos.or(self.franquia_minutos).or(teto);
        if alguma.is_some() && !hora {
            return recusa("bloco, franquia e teto precisam do valor da hora");
        }
        Ok(())
    }

    /// A janela em que a hora conta: "2026-10" ou "contrato".
    fn janela(&self, dia: NaiveDate) -> String {
        match self.por {
            Janela::Mes => dia.format("%Y-%m").to_string(),
            Janela::Contrato => "contrato".to_string(),
        }
    }
}

impl std::fmt::Display for Regras {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let por = match self.por {
            Janela::Mes => "por mês",
            Janela::Contrato => "no contrato",
        };
        let bloco = self.bloco_minutos.map(|b| format!("blocos de {b}min"));
        let franquia = self
            .franquia_minutos
            .map(|m| format!("franquia de {} {por}", horas(m)));
        let teto = self.teto.map(|t| format!("teto de {t} {por}"));
        let partes: Vec<String> = [bloco, franquia, teto].into_iter().flatten().collect();
        f.write_str(&partes.join("; "))
    }
}

impl std::fmt::Display for Teto {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&match self {
            Teto::Minutos(m) => horas(*m),
            Teto::Centavos(c) => reais(*c),
        })
    }
}

/// Hora ainda não cobrada.
pub(super) struct HoraNova {
    pub id: i64,
    pub dia: NaiveDate,
    pub minutos: i64,
    pub descricao: String,
    pub centavos_hora: i64,
}

/// O que as faturas vivas já gastaram numa janela.
#[derive(Default)]
pub(super) struct Gasto {
    /// Minutos que a franquia já cobriu.
    pub franquia: i64,
    /// Minutos cobrados de verdade: hora, menos franquia, menos teto.
    pub minutos: i64,
    /// Centavos de hora, já com os descontos de franquia e teto.
    pub centavos: i64,
}

/// As linhas de hora e, por janela, o desconto da franquia e o corte do teto, nesta ordem.
pub(super) fn itens(
    contrato: i64,
    regras: &Regras,
    novas: &[HoraNova],
    gasto: impl Fn(&str) -> Result<Gasto, ErroHonorarios>,
) -> Result<Vec<Item>, ErroHonorarios> {
    let mut saida = Vec::new();
    // As horas vêm em ordem de dia: cada janela é um trecho seguido.
    for horas_da_janela in novas.chunk_by(|a, b| regras.janela(a.dia) == regras.janela(b.dia)) {
        let primeira = &horas_da_janela[0];
        let (janela, centavos_hora) = (regras.janela(primeira.dia), primeira.centavos_hora);
        let (mut minutos, mut centavos) = (0i64, 0i64);
        for h in horas_da_janela {
            let item = linha(h, regras.bloco_minutos)?;
            minutos += item.minutos.unwrap_or(0);
            centavos = centavos
                .checked_add(item.centavos)
                .ok_or_else(|| ErroHonorarios::Regra("o total é grande demais".to_string()))?;
            saida.push(item);
        }
        if regras.franquia_minutos.is_none() && regras.teto.is_none() {
            continue;
        }
        let nome = match regras.por {
            Janela::Mes => format!("de {}", primeira.dia.format("%m/%Y")),
            Janela::Contrato => "do contrato".to_string(),
        };
        let gasto = gasto(&janela)?;
        let mut descontar = |tipo, prefixo: &str, tirados: i64, corte: i64, descricao| {
            saida.push(Item {
                chave: format!("{prefixo}:{contrato}:{janela}:{}", primeira.id),
                tipo,
                descricao,
                centavos: -corte,
                minutos: Some(tirados),
            });
        };
        if let Some(franquia) = regras.franquia_minutos {
            let dentro = (franquia - gasto.franquia).clamp(0, minutos);
            if dentro > 0 {
                minutos -= dentro;
                // O arredondamento de cada linha nunca pode virar acréscimo.
                let depois = valor_das_horas(minutos, centavos_hora)?.min(centavos);
                let descricao = format!(
                    "Franquia {nome}: {} de {}; horas depois da franquia: {}",
                    horas(dentro),
                    horas(franquia),
                    reais(depois)
                );
                descontar(
                    TipoItem::Franquia,
                    "franquia",
                    dentro,
                    centavos - depois,
                    descricao,
                );
                centavos = depois;
            }
        }
        if let Some(teto) = regras.teto {
            let (tirados, depois) = match teto {
                Teto::Minutos(t) => {
                    let cabem = (t - gasto.minutos).clamp(0, minutos);
                    let valor = match minutos - cabem {
                        0 => centavos,
                        _ => valor_das_horas(cabem, centavos_hora)?.min(centavos),
                    };
                    (minutos - cabem, valor)
                }
                Teto::Centavos(t) => (0, (t - gasto.centavos).clamp(0, centavos)),
            };
            if tirados > 0 || depois < centavos {
                let descricao = format!(
                    "Teto {nome}: {teto}; horas depois do teto: {}",
                    reais(depois)
                );
                descontar(
                    TipoItem::Teto,
                    "teto",
                    tirados,
                    centavos - depois,
                    descricao,
                );
            }
        }
    }
    Ok(saida)
}

fn linha(h: &HoraNova, bloco: Option<i64>) -> Result<Item, ErroHonorarios> {
    let cobrados = match bloco {
        Some(b) => (h.minutos + b - 1) / b * b,
        None => h.minutos,
    };
    let mut tempo = horas(h.minutos);
    if cobrados != h.minutos {
        tempo.push_str(&format!(" (cobrada como {})", horas(cobrados)));
    }
    Ok(Item {
        chave: format!("hora:{}", h.id),
        tipo: TipoItem::Hora,
        descricao: format!("{}, {tempo}, {}", h.dia.format("%d/%m/%Y"), h.descricao),
        centavos: valor_das_horas(cobrados, h.centavos_hora)?,
        minutos: Some(cobrados),
    })
}
