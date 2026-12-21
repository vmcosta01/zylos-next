//! Portão de decisão: compara o decisor com a regra atual, por ponto.
//!
//! Só entram exemplos com sombra registrada. O veredito decide se o
//! decisor pode assumir o ponto, se fica só como opinião ou se ainda
//! faltam dados.

use crate::registro::Exemplo;
use crate::{Distribuicao, Ponto};
use serde::Serialize;

/// Regras do portão: quantos casos, quanto de margem e quanto de piora.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Regras {
    /// Mínimo de casos com sombra para o ponto ser avaliado.
    pub minimo_casos: usize,
    /// Margem de acerto que o decisor precisa superar a regra.
    pub margem_acerto: f64,
    /// Piora máxima tolerada por opção em relação à regra.
    pub piora_max_por_opcao: f64,
}

impl Default for Regras {
    /// Padrões: 200 casos, margem de 2 pontos percentuais, sem piora.
    fn default() -> Self {
        Self {
            minimo_casos: 200,
            margem_acerto: 0.02,
            piora_max_por_opcao: 0.0,
        }
    }
}

/// Placar de um ponto: acertos, Brier e ECE da regra e do decisor.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Placar {
    /// Ponto avaliado.
    pub ponto: Ponto,
    /// Quantidade de casos com sombra.
    pub casos: usize,
    /// Fração de acertos da regra.
    pub acerto_regra: f64,
    /// Fração de acertos do decisor.
    pub acerto_decisor: f64,
    /// Brier multiclasse do decisor.
    pub brier_decisor: f64,
    /// Brier multiclasse da regra.
    pub brier_regra: f64,
    /// ECE do decisor, em 10 faixas de confiança.
    pub ece_decisor: f64,
    /// Por opção: (opção certa, acerto da regra, acerto do decisor).
    pub por_opcao: Vec<(String, f64, f64)>,
}

/// Veredito do portão para um ponto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Veredito {
    /// Ainda faltam casos para decidir.
    PoucosDados,
    /// A regra continua valendo.
    Manter,
    /// O decisor pode assumir o ponto.
    Trocar,
    /// O decisor só opina; o ponto não pode mandar.
    SoOpiniao,
}

/// Agrupa os exemplos por ponto e calcula o placar de cada um.
///
/// Só entram exemplos com `sombra` registrada. A ordem de saída segue
/// a ordem do enum [`Ponto`].
pub fn placares(exemplos: &[Exemplo]) -> Vec<Placar> {
    let mut por_ponto: Vec<(Ponto, Vec<&Exemplo>)> = Vec::new();
    for exemplo in exemplos {
        if exemplo.sombra.is_none() {
            continue;
        }
        match por_ponto
            .iter_mut()
            .find(|(ponto, _)| *ponto == exemplo.caso.ponto)
        {
            Some((_, lista)) => lista.push(exemplo),
            None => por_ponto.push((exemplo.caso.ponto, vec![exemplo])),
        }
    }
    por_ponto.sort_by_key(|(ponto, _)| *ponto);
    por_ponto
        .into_iter()
        .map(|(ponto, lista)| placar(ponto, &lista))
        .collect()
}

/// Calcula o placar de um ponto a partir de seus exemplos com sombra.
fn placar(ponto: Ponto, exemplos: &[&Exemplo]) -> Placar {
    let mut acertos_regra = 0usize;
    let mut acertos_decisor = 0usize;
    let mut soma_brier_decisor = 0.0_f64;
    let mut soma_brier_regra = 0.0_f64;
    let mut por_opcao: Vec<(String, usize, usize, usize)> = Vec::new();
    // Faixas de confiança: 10 faixas de 0.1, com contagem, soma de
    // confiança e soma de acertos.
    let mut faixas: Vec<(usize, f64, usize)> = vec![(0, 0.0, 0); 10];

    for exemplo in exemplos {
        let sombra = match &exemplo.sombra {
            Some(sombra) => sombra,
            None => continue,
        };
        let acerto_regra = exemplo.escolha_da_regra == exemplo.opcao_certa;
        let acerto_decisor = sombra.escolha() == exemplo.opcao_certa;
        if acerto_regra {
            acertos_regra += 1;
        }
        if acerto_decisor {
            acertos_decisor += 1;
        }
        soma_brier_regra += brier_regra(exemplo, &por_opcao);
        soma_brier_decisor += brier_decisor(exemplo, sombra);
        // Confiança máxima do decisor e a faixa de 0.1 correspondente.
        let confianca = sombra
            .pares()
            .iter()
            .map(|(_, prob)| *prob)
            .fold(0.0_f64, f64::max);
        let faixa = ((confianca * 10.0) as usize).min(9);
        faixas[faixa].0 += 1;
        faixas[faixa].1 += confianca;
        if acerto_decisor {
            faixas[faixa].2 += 1;
        }
        let entrada = por_opcao
            .iter_mut()
            .find(|(opcao, _, _, _)| *opcao == exemplo.opcao_certa);
        match entrada {
            Some((_, total, acertos_regra_opcao, acertos_decisor_opcao)) => {
                *total += 1;
                if acerto_regra {
                    *acertos_regra_opcao += 1;
                }
                if acerto_decisor {
                    *acertos_decisor_opcao += 1;
                }
            }
            None => {
                por_opcao.push((
                    exemplo.opcao_certa.clone(),
                    1,
                    usize::from(acerto_regra),
                    usize::from(acerto_decisor),
                ));
            }
        }
    }

    let casos = exemplos.len();
    let acerto_regra = if casos == 0 {
        0.0
    } else {
        acertos_regra as f64 / casos as f64
    };
    let acerto_decisor = if casos == 0 {
        0.0
    } else {
        acertos_decisor as f64 / casos as f64
    };
    let brier_regra = if casos == 0 {
        0.0
    } else {
        soma_brier_regra / casos as f64
    };
    let brier_decisor = if casos == 0 {
        0.0
    } else {
        soma_brier_decisor / casos as f64
    };
    let ece_decisor = if casos == 0 {
        0.0
    } else {
        faixas
            .iter()
            .filter(|(total, _, _)| *total > 0)
            .map(|(total, soma_confianca, acertos)| {
                let peso = *total as f64 / casos as f64;
                let confianca_media = soma_confianca / *total as f64;
                let acerto_faixa = *acertos as f64 / *total as f64;
                (acerto_faixa - confianca_media).abs() * peso
            })
            .sum()
    };
    let por_opcao = por_opcao
        .into_iter()
        .map(
            |(opcao, total, acertos_regra_opcao, acertos_decisor_opcao)| {
                (
                    opcao,
                    if total == 0 {
                        0.0
                    } else {
                        acertos_regra_opcao as f64 / total as f64
                    },
                    if total == 0 {
                        0.0
                    } else {
                        acertos_decisor_opcao as f64 / total as f64
                    },
                )
            },
        )
        .collect();
    Placar {
        ponto,
        casos,
        acerto_regra,
        acerto_decisor,
        brier_decisor,
        brier_regra,
        ece_decisor,
        por_opcao,
    }
}

/// Brier da regra: 1 na opção escolhida, 0 nas demais.
fn brier_regra(exemplo: &Exemplo, _por_opcao: &[(String, usize, usize, usize)]) -> f64 {
    let mut soma = 0.0_f64;
    for opcao in &exemplo.caso.opcoes {
        let p = if opcao.id == exemplo.escolha_da_regra {
            1.0
        } else {
            0.0
        };
        let y = if opcao.id == exemplo.opcao_certa {
            1.0
        } else {
            0.0
        };
        soma += (p - y) * (p - y);
    }
    soma
}

/// Brier do decisor: soma sobre as opções da distribuição.
fn brier_decisor(exemplo: &Exemplo, sombra: &Distribuicao) -> f64 {
    let mut soma = 0.0_f64;
    for opcao in &exemplo.caso.opcoes {
        let p = sombra.prob(&opcao.id);
        let y = if opcao.id == exemplo.opcao_certa {
            1.0
        } else {
            0.0
        };
        soma += (p - y) * (p - y);
    }
    soma
}

/// Decide o veredito de um placar segundo as regras do portão.
pub fn veredito(p: &Placar, r: &Regras) -> Veredito {
    if p.casos < r.minimo_casos {
        return Veredito::PoucosDados;
    }
    let acerto_ok = p.acerto_decisor >= p.acerto_regra + r.margem_acerto;
    let brier_ok = p.brier_decisor <= p.brier_regra;
    let piora_ok = p.por_opcao.iter().all(|(_, acerto_regra, acerto_decisor)| {
        *acerto_decisor >= *acerto_regra - r.piora_max_por_opcao
    });
    if acerto_ok && brier_ok && piora_ok {
        if p.ponto.pode_mandar() {
            Veredito::Trocar
        } else {
            Veredito::SoOpiniao
        }
    } else {
        Veredito::Manter
    }
}

/// Gera um relatório em texto simples, uma linha por ponto.
pub fn relatorio(placares: &[Placar], r: &Regras) -> String {
    let mut linhas: Vec<String> = Vec::new();
    for placar in placares {
        let veredito = match veredito(placar, r) {
            Veredito::PoucosDados => "poucos dados",
            Veredito::Manter => "manter a regra",
            Veredito::Trocar => "pode trocar",
            Veredito::SoOpiniao => "só opinião (segurança)",
        };
        linhas.push(format!(
 "{}: casos={} acerto regra={:.1}% decisor={:.1}% brier regra={:.3} decisor={:.3} ece decisor={:.3} -> {}",
  placar.ponto.rotulo(),
 placar.casos,
 placar.acerto_regra * 100.0,
placar.acerto_decisor * 100.0,
placar.brier_regra,
placar.brier_decisor,
 placar.ece_decisor,
 veredito,
 ));
    }
    linhas.join("\n")
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::{Caso, Opcao};

    /// Monta um exemplo com duas opções: "a" e "b".
    fn exemplo(ponto: Ponto, regra: &str, certa: &str, sombra: Option<Distribuicao>) -> Exemplo {
        Exemplo {
            caso: Caso {
                id: "caso".to_string(),
                ponto,
                estado: "estado".to_string(),
                opcoes: vec![
                    Opcao {
                        id: "a".to_string(),
                        descricao: "a".to_string(),
                    },
                    Opcao {
                        id: "b".to_string(),
                        descricao: "b".to_string(),
                    },
                ],
            },
            escolha_da_regra: regra.to_string(),
            sombra,
            opcao_certa: certa.to_string(),
            fonte: "teste".to_string(),
        }
    }

    /// Distribuição com probabilidade `p` em `escolha` e o resto em `outra`.
    fn distribuicao(escolha: &str, outra: &str, p: f64) -> Distribuicao {
        let opcoes = vec![
            Opcao {
                id: "a".to_string(),
                descricao: "a".to_string(),
            },
            Opcao {
                id: "b".to_string(),
                descricao: "b".to_string(),
            },
        ];
        let mut pares = vec![(escolha.to_string(), p), (outra.to_string(), 1.0 - p)];
        pares.sort_by(|x, y| x.0.cmp(&y.0));
        Distribuicao::nova(pares, &opcoes).unwrap()
    }

    /// Regras de teste: 2 casos bastam, margem 0, sem piora.
    fn regras_teste() -> Regras {
        Regras {
            minimo_casos: 2,
            margem_acerto: 0.0,
            piora_max_por_opcao: 0.0,
        }
    }

    #[test]
    fn decisor_ganha_troca() {
        let exemplos = vec![
            exemplo(Ponto::Roteador, "b", "a", Some(distribuicao("a", "b", 0.9))),
            exemplo(Ponto::Roteador, "b", "a", Some(distribuicao("a", "b", 0.9))),
        ];
        let placares = placares(&exemplos);
        assert_eq!(placares.len(), 1);
        assert_eq!(veredito(&placares[0], &regras_teste()), Veredito::Trocar);
    }

    #[test]
    fn empate_mantem() {
        let exemplos = vec![
            exemplo(Ponto::Roteador, "a", "a", Some(distribuicao("a", "b", 0.9))),
            exemplo(Ponto::Roteador, "a", "a", Some(distribuicao("a", "b", 0.9))),
        ];
        let placares = placares(&exemplos);
        assert_eq!(placares.len(), 1);
        assert_eq!(veredito(&placares[0], &regras_teste()), Veredito::Manter);
    }

    #[test]
    fn ponto_de_seguranca_so_opiniao() {
        let exemplos = vec![
            exemplo(Ponto::Juiz, "b", "a", Some(distribuicao("a", "b", 0.9))),
            exemplo(Ponto::Juiz, "b", "a", Some(distribuicao("a", "b", 0.9))),
        ];
        let placares = placares(&exemplos);
        assert_eq!(placares.len(), 1);
        assert_eq!(veredito(&placares[0], &regras_teste()), Veredito::SoOpiniao);
    }

    #[test]
    fn poucos_casos() {
        let exemplos = vec![exemplo(
            Ponto::Roteador,
            "b",
            "a",
            Some(distribuicao("a", "b", 0.9)),
        )];
        let placares = placares(&exemplos);
        assert_eq!(placares.len(), 1);
        assert_eq!(
            veredito(&placares[0], &regras_teste()),
            Veredito::PoucosDados
        );
    }

    #[test]
    fn piora_numa_opcao_mantem() {
        // Regra acerta "a" sempre; decisor acerta "a" mas erra "b".
        let exemplos = vec![
            exemplo(Ponto::Roteador, "a", "a", Some(distribuicao("a", "b", 0.9))),
            exemplo(Ponto::Roteador, "b", "b", Some(distribuicao("a", "b", 0.9))),
        ];
        let placares = placares(&exemplos);
        assert_eq!(placares.len(), 1);
        assert_eq!(veredito(&placares[0], &regras_teste()), Veredito::Manter);
    }

    #[test]
    fn brier_regra_perfeita_zero() {
        let exemplos = vec![
            exemplo(Ponto::Roteador, "a", "a", Some(distribuicao("a", "b", 0.9))),
            exemplo(Ponto::Roteador, "b", "b", Some(distribuicao("b", "a", 0.9))),
        ];
        let placares = placares(&exemplos);
        assert_eq!(placares.len(), 1);
        assert!((placares[0].brier_regra - 0.0).abs() < 1e-9);
    }

    #[test]
    fn ece_calibrado_quase_zero() {
        // 10 exemplos com confiança 0.5 e acerto 0.5: ECE ≈ 0.
        let mut exemplos = Vec::new();
        for i in 0..10 {
            let certa = if i % 2 == 0 { "a" } else { "b" };
            let escolha = if i % 2 == 0 { "a" } else { "b" };
            exemplos.push(exemplo(
                Ponto::Roteador,
                certa,
                certa,
                Some(distribuicao(
                    escolha,
                    if escolha == "a" { "b" } else { "a" },
                    0.5,
                )),
            ));
        }
        let placares = placares(&exemplos);
        assert_eq!(placares.len(), 1);
        assert!(placares[0].ece_decisor < 1e-9);
    }

    #[test]
    fn relatorio_tem_veredito_em_palavras() {
        let exemplos = vec![
            exemplo(Ponto::Roteador, "b", "a", Some(distribuicao("a", "b", 0.9))),
            exemplo(Ponto::Roteador, "b", "a", Some(distribuicao("a", "b", 0.9))),
        ];
        let placares = placares(&exemplos);
        let texto = relatorio(&placares, &regras_teste());
        assert!(texto.contains("pode trocar"));
    }
}
