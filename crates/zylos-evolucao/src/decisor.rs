//! Portão do decisor com anti-sorte: o veredito puro do `zylos-decisor`
//! só vira `Trocar` ou `SoOpiniao` quando o ganho sobrevive ao
//! bootstrap pareado de `anti_sorte::p10`.

use serde::Serialize;
use zylos_decisor::portao::{placares, relatorio as relatorio_portao, Regras, Veredito};
use zylos_decisor::registro::Exemplo;
use zylos_decisor::{Distribuicao, Ponto};

use crate::anti_sorte::{p10, RegrasAntiSorte};

/// Julgamento de um ponto: placar, veredito e, quando calculado,
/// o percentil 10 do ganho pareado.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Julgamento {
    /// Placar do ponto, calculado por `zylos_decisor::portao::placares`.
    pub placar: zylos_decisor::portao::Placar,
    /// Veredito final, já com o anti-sorte aplicado.
    pub veredito: Veredito,
    /// Percentil 10 do ganho pareado, quando o veredito puro era
    /// `Trocar` ou `SoOpiniao`; `None` nos demais casos.
    pub p10: Option<f64>,
}

/// Julga cada ponto de `exemplos` com as regras do portão e o
/// anti-sorte. Para `Trocar` e `SoOpiniao`, monta as diferenças
/// pareadas (acerto do decisor menos acerto da regra, por exemplo
/// com sombra) e calcula `p10`; se `p10 <= 0.0`, o ganho pode ser
/// sorte e o veredito cai para `Manter`.
pub fn julgar(exemplos: &[Exemplo], regras: &Regras, anti: &RegrasAntiSorte) -> Vec<Julgamento> {
    let mut julgamentos = Vec::new();
    for placar in placares(exemplos) {
        let veredito = zylos_decisor::portao::veredito(&placar, regras);
        let mut julgamento = Julgamento {
            placar,
            veredito,
            p10: None,
        };
        if matches!(julgamento.veredito, Veredito::Trocar | Veredito::SoOpiniao) {
            let p10 = ganho_pareado(exemplos, &julgamento.placar.ponto, anti);
            julgamento.p10 = Some(p10);
            if p10 <= 0.0 {
                julgamento.veredito = Veredito::Manter;
            }
        }
        julgamentos.push(julgamento);
    }
    julgamentos
}

/// Percentil 10 do ganho pareado de um ponto: diferenças de acerto
/// (decisor menos regra) por exemplo com sombra, na ordem de
/// `exemplos`. Retorna `0.0` se não houver nenhum exemplo com
/// sombra para o ponto.
fn ganho_pareado(exemplos: &[Exemplo], ponto: &Ponto, anti: &RegrasAntiSorte) -> f64 {
    let mut diferencas: Vec<f64> = Vec::new();
    for exemplo in exemplos {
        if &exemplo.caso.ponto != ponto {
            continue;
        }
        let Some(sombra) = &exemplo.sombra else {
            continue;
        };
        let acerto_decisor = if sombra.escolha() == exemplo.opcao_certa {
            1.0
        } else {
            0.0
        };
        let acerto_regra = if exemplo.escolha_da_regra == exemplo.opcao_certa {
            1.0
        } else {
            0.0
        };
        diferencas.push(acerto_decisor - acerto_regra);
    }
    if diferencas.is_empty() {
        return 0.0;
    }
    p10(&diferencas, anti.reamostras, anti.semente)
}

/// Relatório dos julgamentos: o relatório do portão, com uma linha
/// extra por ponto que passou pelo anti-sorte.
pub fn relatorio(julgamentos: &[Julgamento], regras: &Regras) -> String {
    let placares: Vec<zylos_decisor::portao::Placar> =
        julgamentos.iter().map(|j| j.placar.clone()).collect();
    let mut texto = relatorio_portao(&placares, regras);
    for julgamento in julgamentos {
        if let Some(p10) = julgamento.p10 {
            texto.push_str(&format!(
                "
{}: anti-sorte: p10 do ganho = {:.1} pontos (precisa ser > 0); veredito final: {:?}",
                julgamento.placar.ponto.rotulo(),
                p10 * 100.0,
                julgamento.veredito
            ));
        }
    }
    texto
}

#[cfg(test)]
mod testes {
    use super::*;
    use zylos_decisor::{Caso, Opcao};

    /// Regras de teste: 2 casos bastam, margem 0, sem piora.
    fn regras_teste() -> Regras {
        Regras {
            minimo_casos: 2,
            margem_acerto: 0.0,
            piora_max_por_opcao: 0.0,
        }
    }

    /// Anti-sorte de teste: poucas reamostras, semente fixa.
    fn anti_teste() -> RegrasAntiSorte {
        RegrasAntiSorte {
            reamostras: 200,
            semente: 42,
            ..RegrasAntiSorte::default()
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

    #[test]
    fn ganho_grande_e_consistente_fica_trocar() {
        // Regra erra sempre; decisor acerta sempre: p10 = 1.0.
        let exemplos: Vec<Exemplo> = (0..10)
            .map(|_| exemplo(Ponto::Roteador, "b", "a", Some(distribuicao("a", "b", 0.9))))
            .collect();
        let julgamentos = julgar(&exemplos, &regras_teste(), &anti_teste());
        assert_eq!(julgamentos.len(), 1);
        assert_eq!(julgamentos[0].veredito, Veredito::Trocar);
        assert_eq!(julgamentos[0].p10, Some(1.0));
    }

    #[test]
    fn ganho_pequeno_com_muito_ruido_e_rebaixado_para_manter() {
        // 6 vezes o decisor acerta e a regra erra; 4 vezes o contrário. Na média o decisor
        // ganha (veredito puro: trocar), mas com 10 casos o ganho pode ser sorte: p10 <= 0.
        let mut exemplos = Vec::new();
        for _ in 0..6 {
            exemplos.push(exemplo(
                Ponto::Roteador,
                "b",
                "a",
                Some(distribuicao("a", "b", 0.9)),
            ));
        }
        for _ in 0..4 {
            exemplos.push(exemplo(
                Ponto::Roteador,
                "a",
                "a",
                Some(distribuicao("b", "a", 0.9)),
            ));
        }
        let julgamentos = julgar(&exemplos, &regras_teste(), &anti_teste());
        assert_eq!(julgamentos.len(), 1);
        assert_eq!(julgamentos[0].veredito, Veredito::Manter);
        assert!(julgamentos[0].p10.is_some_and(|p| p <= 0.0));
    }

    #[test]
    fn ponto_de_seguranca_continua_so_opiniao_quando_passa() {
        let exemplos: Vec<Exemplo> = (0..10)
            .map(|_| exemplo(Ponto::Juiz, "b", "a", Some(distribuicao("a", "b", 0.9))))
            .collect();
        let julgamentos = julgar(&exemplos, &regras_teste(), &anti_teste());
        assert_eq!(julgamentos.len(), 1);
        assert_eq!(julgamentos[0].veredito, Veredito::SoOpiniao);
        assert_eq!(julgamentos[0].p10, Some(1.0));
    }

    #[test]
    fn relatorio_inclui_linha_anti_sorte() {
        let exemplos: Vec<Exemplo> = (0..10)
            .map(|_| exemplo(Ponto::Roteador, "b", "a", Some(distribuicao("a", "b", 0.9))))
            .collect();
        let julgamentos = julgar(&exemplos, &regras_teste(), &anti_teste());
        let texto = relatorio(&julgamentos, &regras_teste());
        assert!(texto.contains("anti-sorte: p10 do ganho = 100.0 pontos"));
    }
}
