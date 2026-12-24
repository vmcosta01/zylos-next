//! Item 84.3: margem de erro da prova e julgamento de ganho.
//! Ideia de MakazhanAlpamys/Soup (Apache-2.0), item 84.3.

use crate::prova::{Condicoes, Correcao, Notas};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Margem {
    NaoMedida { motivo: String },
    Medida(MargemMedida),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MargemMedida {
    pub condicoes: Condicoes,
    pub repeticoes: usize,
    pub base: Notas,
    pub variacao: Notas,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Ganho {
    NaoMedido { motivo: String },
    Medido(BTreeMap<String, Eixo>),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Eixo {
    pub base: f64,
    pub nota: f64,
    pub variacao: f64,
    pub resultado: Resultado,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Resultado {
    Melhorou,
    DentroDaMargem,
    Piorou,
}

/// Mede a margem a partir das repetições: base é a média por matéria e
/// variação é o maior menos o menor. Menos de duas repetições, temperatura
/// zero ou sementes repetidas não medem nada de útil.
pub fn medir_margem(repeticoes: &[Correcao], condicoes: &Condicoes) -> Result<Margem, String> {
    if repeticoes.len() < 2 {
        return Ok(Margem::NaoMedida {
            motivo: "menos de duas repetições".to_string(),
        });
    }
    if condicoes.temperatura == 0.0 {
        return Ok(Margem::NaoMedida {
            motivo: "temperatura 0: repetir dá a mesma resposta".to_string(),
        });
    }
    let mut sementes: Vec<u64> = repeticoes.iter().map(|c| c.semente).collect();
    sementes.sort_unstable();
    sementes.dedup();
    if sementes.len() != repeticoes.len() {
        return Ok(Margem::NaoMedida {
            motivo: "sementes repetidas: é a mesma prova copiada".to_string(),
        });
    }
    for correcao in repeticoes {
        if (correcao.temperatura - condicoes.temperatura).abs() > 1e-9 {
            return Err(format!(
                "temperatura {} da repetição difere de {} das condições",
                correcao.temperatura, condicoes.temperatura
            ));
        }
        for (materia, nota) in &correcao.notas {
            if !nota.is_finite() || !(0.0..=1.0).contains(nota) {
                return Err(format!("nota fora de 0..=1 em {materia}: {nota}"));
            }
        }
    }
    let materias: Vec<&str> = repeticoes[0].notas.keys().map(String::as_str).collect();
    for correcao in &repeticoes[1..] {
        let chaves: Vec<&str> = correcao.notas.keys().map(String::as_str).collect();
        if chaves != materias {
            return Err("matérias diferentes entre repetições".to_string());
        }
    }
    let mut base = Notas::new();
    let mut variacao = Notas::new();
    for materia in &materias {
        let mut soma = 0.0;
        let mut menor = f64::INFINITY;
        let mut maior = f64::NEG_INFINITY;
        for correcao in repeticoes {
            let nota = correcao.notas[*materia];
            soma += nota;
            menor = menor.min(nota);
            maior = maior.max(nota);
        }
        base.insert(materia.to_string(), soma / repeticoes.len() as f64);
        variacao.insert(materia.to_string(), maior - menor);
    }
    Ok(Margem::Medida(MargemMedida {
        condicoes: condicoes.clone(),
        repeticoes: repeticoes.len(),
        base,
        variacao,
    }))
}

/// Compara as notas com a base: ganho só conta acima da variação.
pub fn julgar_ganho(
    margem: &Margem,
    notas: &Notas,
    condicoes: &Condicoes,
) -> Result<Ganho, String> {
    let medida = match margem {
        Margem::NaoMedida { motivo } => {
            return Ok(Ganho::NaoMedido {
                motivo: motivo.clone(),
            });
        }
        Margem::Medida(m) => m,
    };
    let diferencas = medida.condicoes.diferencas(condicoes);
    if !diferencas.is_empty() {
        return Err(format!("condições diferentes: {}", diferencas.join("; ")));
    }
    let chaves_base: Vec<&str> = medida.base.keys().map(String::as_str).collect();
    let chaves_notas: Vec<&str> = notas.keys().map(String::as_str).collect();
    if chaves_base != chaves_notas {
        return Err("matérias diferentes das da base".to_string());
    }
    let mut eixos = BTreeMap::new();
    for (materia, nota) in notas {
        let base = medida.base[materia];
        let variacao = medida.variacao[materia];
        let diferenca = nota - base;
        let resultado = if diferenca > variacao + 1e-9 {
            Resultado::Melhorou
        } else if diferenca < -(variacao + 1e-9) {
            Resultado::Piorou
        } else {
            Resultado::DentroDaMargem
        };
        eixos.insert(
            materia.clone(),
            Eixo {
                base,
                nota: *nota,
                variacao,
                resultado,
            },
        );
    }
    Ok(Ganho::Medido(eixos))
}

impl Margem {
    /// Base e variação de cada matéria, em pontos percentuais.
    pub fn em_markdown(&self) -> String {
        match self {
            Margem::NaoMedida { motivo } => format!("não medido: {motivo}"),
            Margem::Medida(m) => {
                let mut saida = format!(
                    "Margem de erro em {} repetições\n\n| matéria | base | margem |\n|---|---|---|",
                    m.repeticoes
                );
                for (materia, base) in &m.base {
                    let variacao = m.variacao.get(materia).copied().unwrap_or(0.0);
                    saida.push_str(&format!(
                        "\n| {materia} | {:.1} | {:.1} |",
                        base * 100.0,
                        variacao * 100.0
                    ));
                }
                saida
            }
        }
    }
}

impl Ganho {
    /// Aceito: pelo menos uma matéria melhorou e nenhuma piorou.
    pub fn aceito(&self) -> bool {
        match self {
            Ganho::NaoMedido { .. } => false,
            Ganho::Medido(eixos) => {
                eixos.values().any(|e| e.resultado == Resultado::Melhorou)
                    && !eixos.values().any(|e| e.resultado == Resultado::Piorou)
            }
        }
    }

    /// Tabela em markdown: matéria, base, nota, margem em pontos
    /// percentuais com uma casa e resultado, mais a conclusão.
    pub fn em_markdown(&self) -> String {
        match self {
            Ganho::NaoMedido { motivo } => format!("não medido: {motivo}"),
            Ganho::Medido(eixos) => {
                let mut saida = String::from(
                    "| matéria | base | nota | margem | resultado |\n|---|---|---|---|---|",
                );
                for (materia, eixo) in eixos {
                    saida.push_str(&format!(
                        "\n| {materia} | {:.1} | {:.1} | {:.1} | {} |",
                        eixo.base * 100.0,
                        eixo.nota * 100.0,
                        eixo.variacao * 100.0,
                        match eixo.resultado {
                            Resultado::Melhorou => "melhorou",
                            Resultado::DentroDaMargem => "dentro da margem",
                            Resultado::Piorou => "piorou",
                        }
                    ));
                }
                saida.push_str(&format!(
                    "\n\nconclusão: {}",
                    if self.aceito() { "aceito" } else { "recusado" }
                ));
                saida
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn condicoes() -> Condicoes {
        Condicoes {
            precisao: "bf16".to_string(),
            compressao: "nenhuma".to_string(),
            pensar: "alto".to_string(),
            temperatura: 0.7,
            prova: "v1".to_string(),
        }
    }

    fn correcao(semente: u64, notas: &[(&str, f64)]) -> Correcao {
        Correcao {
            notas: notas.iter().map(|(m, n)| (m.to_string(), *n)).collect(),
            temperatura: 0.7,
            semente,
        }
    }

    fn margem_base() -> Margem {
        medir_margem(
            &[
                correcao(1, &[("mat", 0.5), ("fis", 0.5)]),
                correcao(2, &[("mat", 0.6), ("fis", 0.6)]),
            ],
            &condicoes(),
        )
        .unwrap()
    }

    #[test]
    fn ganho_igual_a_variacao_recusado() {
        let notas: Notas = [("mat".to_string(), 0.65), ("fis".to_string(), 0.55)]
            .into_iter()
            .collect();
        let ganho = julgar_ganho(&margem_base(), &notas, &condicoes()).unwrap();
        assert!(!ganho.aceito());
    }

    #[test]
    fn ganho_menor_que_variacao_recusado() {
        let notas: Notas = [("mat".to_string(), 0.60), ("fis".to_string(), 0.55)]
            .into_iter()
            .collect();
        let ganho = julgar_ganho(&margem_base(), &notas, &condicoes()).unwrap();
        assert!(!ganho.aceito());
    }

    #[test]
    fn ganho_maior_que_variacao_aceito() {
        let notas: Notas = [("mat".to_string(), 0.70), ("fis".to_string(), 0.55)]
            .into_iter()
            .collect();
        let ganho = julgar_ganho(&margem_base(), &notas, &condicoes()).unwrap();
        assert!(ganho.aceito());
    }

    #[test]
    fn uma_repeticao_nao_medido() {
        let margem = medir_margem(&[correcao(1, &[("mat", 0.5)])], &condicoes()).unwrap();
        assert!(matches!(margem, Margem::NaoMedida { .. }));
    }

    #[test]
    fn temperatura_zero_nao_medida() {
        let mut c = condicoes();
        c.temperatura = 0.0;
        let margem = medir_margem(
            &[correcao(1, &[("mat", 0.5)]), correcao(2, &[("mat", 0.6)])],
            &c,
        )
        .unwrap();
        assert!(matches!(margem, Margem::NaoMedida { .. }));
    }

    #[test]
    fn semente_repetida_nao_medida() {
        let margem = medir_margem(
            &[correcao(1, &[("mat", 0.5)]), correcao(1, &[("mat", 0.6)])],
            &condicoes(),
        )
        .unwrap();
        assert!(matches!(margem, Margem::NaoMedida { .. }));
    }

    #[test]
    fn uma_melhora_e_outra_piora_recusado() {
        let notas: Notas = [("mat".to_string(), 0.70), ("fis".to_string(), 0.40)]
            .into_iter()
            .collect();
        let ganho = julgar_ganho(&margem_base(), &notas, &condicoes()).unwrap();
        assert!(!ganho.aceito());
    }

    #[test]
    fn condicao_diferente_erro() {
        let mut c = condicoes();
        c.precisao = "q4".to_string();
        let notas: Notas = [("mat".to_string(), 0.7), ("fis".to_string(), 0.55)]
            .into_iter()
            .collect();
        assert!(julgar_ganho(&margem_base(), &notas, &c).is_err());
    }
}
