//! Compara duas versões do decisor nos mesmos casos: quantizada contra original (F77.7), a da
//! noite contra a que vale (F77.10) e especialista contra geral (F77.11).

use std::collections::BTreeMap;

use serde::Serialize;
use zylos_decisor::portao::{placares, Placar};
use zylos_decisor::registro::Exemplo;
use zylos_decisor::Ponto;

use crate::anti_sorte::{p10, RegrasAntiSorte};

/// Folga para conta de ponto flutuante: igual não é pior.
const FOLGA: f64 = 1e-9;

/// O que a versão nova pode perder e quanto precisa ganhar.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Tolerancia {
    /// Casos no ponto para um ganho contar. Piora conta com qualquer número.
    pub minimo_casos: usize,
    pub ganho_minimo: f64,
    pub queda_acerto: f64,
    pub queda_por_opcao: f64,
    pub piora_brier: f64,
    pub piora_ece: f64,
}

impl Tolerancia {
    /// Versão nova no lugar da que vale: tem de ganhar, e não perde acerto em nenhuma opção. A
    /// calibração tem folga porque o erro dela balança muito com poucos casos.
    pub const TROCA: Self = Self {
        minimo_casos: 30,
        ganho_minimo: 0.02,
        queda_acerto: 0.0,
        queda_por_opcao: 0.0,
        piora_brier: 0.0,
        piora_ece: 0.03,
    };

    /// Mesma versão, quantizada: não precisa ganhar, só não pode perder quase nada.
    pub const QUANTIZACAO: Self = Self {
        minimo_casos: 30,
        ganho_minimo: 0.0,
        queda_acerto: 0.01,
        queda_por_opcao: 0.02,
        piora_brier: 0.01,
        piora_ece: 0.03,
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Resultado {
    /// Ganhou de verdade, sem perder nada.
    Melhor,
    /// Não perdeu, mas também não provou ganho.
    Igual,
    Pior,
}

/// As duas versões num ponto.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Comparacao {
    pub ponto: Ponto,
    pub atual: Placar,
    pub nova: Placar,
    /// Percentil 10 do ganho de acerto, caso a caso: acima de zero, não é sorte.
    pub p10: f64,
    pub resultado: Resultado,
    /// O que piorou.
    pub pioras: Vec<String>,
}

/// Compara ponto a ponto, só nos casos que as duas versões responderam.
pub fn comparar(
    atual: &[Exemplo],
    nova: &[Exemplo],
    tolerancia: &Tolerancia,
    anti: &RegrasAntiSorte,
) -> Vec<Comparacao> {
    let da_nova: BTreeMap<&str, &Exemplo> = nova.iter().map(|e| (e.caso.id.as_str(), e)).collect();
    let (atual, nova): (Vec<Exemplo>, Vec<Exemplo>) = atual
        .iter()
        .filter_map(|a| Some((a.clone(), (*da_nova.get(a.caso.id.as_str())?).clone())))
        .unzip();
    // Os mesmos casos dos dois lados: os placares saem com os mesmos pontos, na mesma ordem.
    placares(&atual)
        .into_iter()
        .zip(placares(&nova))
        .map(|(placar_atual, placar_novo)| {
            let ponto = placar_atual.ponto;
            let ganhos: Vec<f64> = atual
                .iter()
                .zip(&nova)
                .filter(|(a, _)| a.caso.ponto == ponto)
                .map(|(a, n)| acerto(n) - acerto(a))
                .collect();
            let p10 = p10(&ganhos, anti.reamostras, anti.semente);
            let pioras = pioras(&placar_atual, &placar_novo, tolerancia);
            let ganho = placar_novo.acerto_decisor - placar_atual.acerto_decisor;
            let resultado = if !pioras.is_empty() {
                Resultado::Pior
            } else if placar_novo.casos >= tolerancia.minimo_casos
                && ganho + FOLGA >= tolerancia.ganho_minimo
                && p10 > 0.0
            {
                Resultado::Melhor
            } else {
                Resultado::Igual
            };
            Comparacao {
                ponto,
                atual: placar_atual,
                nova: placar_novo,
                p10,
                resultado,
                pioras,
            }
        })
        .collect()
}

/// A versão nova pode entrar? Melhora pelo menos um ponto e não piora nenhum.
pub fn pode_trocar(comparacoes: &[Comparacao]) -> bool {
    sem_piora(comparacoes) && comparacoes.iter().any(|c| c.resultado == Resultado::Melhor)
}

/// Nenhum ponto piorou. Sem ponto nenhum comparado, não há o que afirmar.
pub fn sem_piora(comparacoes: &[Comparacao]) -> bool {
    !comparacoes.is_empty() && comparacoes.iter().all(|c| c.resultado != Resultado::Pior)
}

/// Os pontos em que o especialista fica no lugar do geral.
pub fn pontos_melhores(comparacoes: &[Comparacao]) -> Vec<Ponto> {
    comparacoes
        .iter()
        .filter(|c| c.resultado == Resultado::Melhor)
        .map(|c| c.ponto)
        .collect()
}

/// Uma linha por ponto, em português.
pub fn relatorio(comparacoes: &[Comparacao]) -> String {
    comparacoes
        .iter()
        .map(|c| {
            let resultado = match c.resultado {
                Resultado::Melhor => "melhor".to_string(),
                Resultado::Igual => "sem ganho provado".to_string(),
                Resultado::Pior => format!("pior: {}", c.pioras.join("; ")),
            };
            format!(
                "{}: casos={} acerto {:.1}% -> {:.1}% brier {:.3} -> {:.3} ece {:.3} -> {:.3} p10={:.1} pontos -> {resultado}\n",
                c.ponto.rotulo(),
                c.nova.casos,
                c.atual.acerto_decisor * 100.0,
                c.nova.acerto_decisor * 100.0,
                c.atual.brier_decisor,
                c.nova.brier_decisor,
                c.atual.ece_decisor,
                c.nova.ece_decisor,
                c.p10 * 100.0,
            )
        })
        .collect()
}

fn acerto(exemplo: &Exemplo) -> f64 {
    let acertou = exemplo
        .sombra
        .as_ref()
        .is_some_and(|s| s.escolha() == exemplo.opcao_certa);
    f64::from(u8::from(acertou))
}

fn pioras(atual: &Placar, nova: &Placar, t: &Tolerancia) -> Vec<String> {
    let mut pioras = Vec::new();
    if atual.acerto_decisor - nova.acerto_decisor > t.queda_acerto + FOLGA {
        pioras.push("acerta menos".to_string());
    }
    if nova.brier_decisor - atual.brier_decisor > t.piora_brier + FOLGA {
        pioras.push("probabilidades piores (Brier)".to_string());
    }
    if nova.ece_decisor - atual.ece_decisor > t.piora_ece + FOLGA {
        pioras.push("confiança mais longe do acerto (ECE)".to_string());
    }
    // Mesmos casos, mesmas respostas certas: as opções vêm na mesma ordem.
    for ((opcao, _, antes), (_, _, depois)) in atual.por_opcao.iter().zip(&nova.por_opcao) {
        if antes - depois > t.queda_por_opcao + FOLGA {
            pioras.push(format!("acerta menos quando a resposta é {opcao}"));
        }
    }
    pioras
}

#[cfg(test)]
mod testes {
    use super::*;
    use zylos_decisor::{Caso, Distribuicao, Opcao};

    /// `n` casos do ponto, metade com resposta `a` e metade `b`; erra os `erros` indicados.
    fn versao(ponto: Ponto, n: usize, confianca: f64, erros: &[usize]) -> Vec<Exemplo> {
        let opcoes = ["a", "b"].map(|id| Opcao {
            id: id.to_string(),
            descricao: String::new(),
        });
        (0..n)
            .map(|i| {
                let (certa, outra) = if i % 2 == 0 { ("a", "b") } else { ("b", "a") };
                let escolha = if erros.contains(&i) { outra } else { certa };
                let pares = [certa, outra]
                    .map(|id| {
                        let p = if id == escolha {
                            confianca
                        } else {
                            1.0 - confianca
                        };
                        (id.to_string(), p)
                    })
                    .to_vec();
                Exemplo {
                    caso: Caso {
                        id: format!("{}-{i}", ponto.rotulo()),
                        ponto,
                        estado: String::new(),
                        opcoes: opcoes.to_vec(),
                    },
                    escolha_da_regra: String::new(),
                    sombra: Some(Distribuicao::nova(pares, &opcoes).unwrap()),
                    opcao_certa: certa.to_string(),
                    fonte: "teste".to_string(),
                }
            })
            .collect()
    }

    fn compara(atual: &[Exemplo], nova: &[Exemplo], t: &Tolerancia) -> Vec<Comparacao> {
        comparar(atual, nova, t, &RegrasAntiSorte::default())
    }

    #[test]
    fn ganho_num_ponto_nao_paga_a_piora_de_outro() {
        let dez: Vec<usize> = (0..10).collect();
        let mut atual = versao(Ponto::Injecao, 40, 0.9, &dez);
        let mut nova = versao(Ponto::Injecao, 40, 0.9, &[]);
        let c = compara(&atual, &nova, &Tolerancia::TROCA);
        assert!(pode_trocar(&c), "{}", relatorio(&c));

        atual.extend(versao(Ponto::Juiz, 10, 0.9, &[]));
        nova.extend(versao(Ponto::Juiz, 10, 0.9, &[3]));
        let c = compara(&atual, &nova, &Tolerancia::TROCA);
        assert!(!pode_trocar(&c), "{}", relatorio(&c));
        assert_eq!(pontos_melhores(&c), [Ponto::Injecao]);
    }

    #[test]
    fn trocar_um_erro_por_outro_nao_passa() {
        // O acerto geral sobe, mas a opção `b` piora.
        let atual = versao(Ponto::Injecao, 40, 0.9, &[0, 2, 4, 6, 8, 10]);
        let nova = versao(Ponto::Injecao, 40, 0.9, &[1]);
        let c = compara(&atual, &nova, &Tolerancia::TROCA);
        assert_eq!(c[0].pioras, ["acerta menos quando a resposta é b"]);
    }

    #[test]
    fn ganho_com_poucos_casos_nao_conta() {
        let atual = versao(Ponto::Injecao, 20, 0.9, &[0, 1, 2, 3, 4, 5]);
        let nova = versao(Ponto::Injecao, 20, 0.9, &[]);
        let c = compara(&atual, &nova, &Tolerancia::TROCA);
        assert_eq!(c[0].resultado, Resultado::Igual);
        assert!(!pode_trocar(&c));
    }

    #[test]
    fn quantizada_passa_se_perde_quase_nada_e_cai_se_perde_a_calibracao() {
        let original = versao(Ponto::Injecao, 200, 0.95, &[0, 1]);
        let igual = versao(Ponto::Injecao, 200, 0.95, &[0, 1, 2]);
        let c = compara(&original, &igual, &Tolerancia::QUANTIZACAO);
        assert!(sem_piora(&c), "{}", relatorio(&c));

        // Acerta os mesmos casos, mas com 60% de confiança.
        let insegura = versao(Ponto::Injecao, 200, 0.6, &[0, 1]);
        let c = compara(&original, &insegura, &Tolerancia::QUANTIZACAO);
        assert!(!sem_piora(&c), "{}", relatorio(&c));
        assert!(!sem_piora(&[]));
    }
}
