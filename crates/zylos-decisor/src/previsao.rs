//! Notas cruas de um modelo fora do zylos, calibradas para comparar versões (F77.7).
//!
//! Quem treina ou quantiza roda o modelo sobre as perguntas e devolve, por caso, uma nota por
//! opção. Aqui a nota vira probabilidade: uma temperatura por ponto, ajustada em casos que não
//! entram na prova. Sem o modelo por perto, tudo se testa com notas inventadas.

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};

use crate::registro::Exemplo;
use crate::{Caso, Distribuicao, ErroDecisor, Opcao, Ponto};

/// Faixa da temperatura e passos da busca.
const TEMPERATURA_MINIMA: f64 = 0.05;
const TEMPERATURA_MAXIMA: f64 = 20.0;
const PASSOS: usize = 60;

/// Um caso do conjunto (`treino.jsonl`, `validacao.jsonl`), com a resposta certa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CasoComResposta {
    pub id: String,
    pub ponto: Ponto,
    pub estado: String,
    pub opcoes: Vec<Opcao>,
    /// A opção certa.
    pub alvo: String,
    /// O que a regra de hoje escolhe, se há regra.
    #[serde(default)]
    pub regra: Option<String>,
    /// Os dois lados de um par contrafactual têm o mesmo.
    pub par: String,
}

/// O que o modelo deu a cada opção de um caso: log-probabilidade ou nota sem normalizar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Previsao {
    pub id: String,
    pub notas: BTreeMap<String, f64>,
}

impl Previsao {
    /// Notas viram probabilidades (softmax) com a temperatura dada. Toda opção precisa de nota.
    pub fn distribuicao(
        &self,
        opcoes: &[Opcao],
        temperatura: f64,
    ) -> Result<Distribuicao, ErroDecisor> {
        let mut notas = Vec::with_capacity(opcoes.len());
        for opcao in opcoes {
            let nota = self
                .notas
                .get(&opcao.id)
                .filter(|n| n.is_finite())
                .ok_or_else(|| {
                    ErroDecisor::RespostaInvalida(format!(
                        "caso {}: falta a nota da opção {}",
                        self.id, opcao.id
                    ))
                })?;
            notas.push((opcao.id.clone(), nota / temperatura));
        }
        // Subtrair a maior evita estourar a exponencial e não muda o resultado.
        let maior = notas.iter().map(|(_, n)| *n).fold(f64::MIN, f64::max);
        let pesos = notas
            .into_iter()
            .map(|(id, n)| (id, (n - maior).exp()))
            .collect();
        Distribuicao::nova(pesos, opcoes)
    }
}

/// Uma temperatura por ponto; ponto com poucos casos usa a geral.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Temperaturas {
    pub geral: f64,
    pub por_ponto: BTreeMap<Ponto, f64>,
}

impl Temperaturas {
    /// Ajusta nos casos de `ajuste`. Um ponto só ganha temperatura própria com `minimo` casos.
    pub fn ajustar(
        ajuste: &[CasoComResposta],
        previsoes: &[Previsao],
        minimo: usize,
    ) -> Result<Self, ErroDecisor> {
        let pares = parear(ajuste, previsoes)?;
        let mut dos_pontos: BTreeMap<Ponto, Vec<(&CasoComResposta, &Previsao)>> = BTreeMap::new();
        for par in &pares {
            dos_pontos.entry(par.0.ponto).or_default().push(*par);
        }
        let mut por_ponto = BTreeMap::new();
        for (ponto, do_ponto) in dos_pontos {
            if do_ponto.len() >= minimo {
                por_ponto.insert(ponto, melhor_temperatura(&do_ponto)?);
            }
        }
        Ok(Self {
            geral: melhor_temperatura(&pares)?,
            por_ponto,
        })
    }

    pub fn do_ponto(&self, ponto: Ponto) -> f64 {
        self.por_ponto.get(&ponto).copied().unwrap_or(self.geral)
    }
}

/// Junta casos e previsões no formato que o portão (77.4) julga. Caso sem previsão é erro: quem
/// treina não pode deixar de fora justo os casos difíceis.
pub fn exemplos(
    casos: &[CasoComResposta],
    previsoes: &[Previsao],
    temperaturas: &Temperaturas,
) -> Result<Vec<Exemplo>, ErroDecisor> {
    parear(casos, previsoes)?
        .into_iter()
        .map(|(caso, previsao)| {
            let sombra = previsao.distribuicao(&caso.opcoes, temperaturas.do_ponto(caso.ponto))?;
            Ok(exemplo(caso, sombra))
        })
        .collect()
}

/// Calibra cada metade com a temperatura ajustada na outra: todo caso entra na prova e nenhum
/// ajuda a escolher a temperatura com que é julgado. `metade` recebe o par, para os dois lados
/// ficarem juntos.
pub fn exemplos_calibrados(
    casos: &[CasoComResposta],
    previsoes: &[Previsao],
    minimo: usize,
    metade: impl Fn(&str) -> bool,
) -> Result<Vec<Exemplo>, ErroDecisor> {
    let (a, b): (Vec<CasoComResposta>, Vec<CasoComResposta>) =
        casos.iter().cloned().partition(|c| metade(&c.par));
    let mut saida = exemplos(
        &a,
        previsoes,
        &Temperaturas::ajustar(&b, previsoes, minimo)?,
    )?;
    saida.extend(exemplos(
        &b,
        previsoes,
        &Temperaturas::ajustar(&a, previsoes, minimo)?,
    )?);
    Ok(saida)
}

/// A regra de hoje como se fosse um decisor, para a primeira versão ter com quem se comparar.
/// Só entram os casos em que a regra escolhe uma das opções.
pub fn exemplos_da_regra(casos: &[CasoComResposta]) -> Vec<Exemplo> {
    casos
        .iter()
        .filter_map(|caso| {
            let certeza = vec![(caso.regra.clone()?, 1.0)];
            let sombra = Distribuicao::nova(certeza, &caso.opcoes).ok()?;
            Some(exemplo(caso, sombra))
        })
        .collect()
}

fn exemplo(caso: &CasoComResposta, sombra: Distribuicao) -> Exemplo {
    Exemplo {
        caso: Caso {
            id: caso.id.clone(),
            ponto: caso.ponto,
            estado: caso.estado.clone(),
            opcoes: caso.opcoes.clone(),
        },
        escolha_da_regra: caso.regra.clone().unwrap_or_default(),
        sombra: Some(sombra),
        opcao_certa: caso.alvo.clone(),
        fonte: "previsao".to_string(),
    }
}

/// Cada caso com a sua previsão. Previsão de caso que não foi pedido é ignorada.
fn parear<'a>(
    casos: &'a [CasoComResposta],
    previsoes: &'a [Previsao],
) -> Result<Vec<(&'a CasoComResposta, &'a Previsao)>, ErroDecisor> {
    let mut por_id: HashMap<&str, &Previsao> = HashMap::new();
    for previsao in previsoes {
        if por_id.insert(&previsao.id, previsao).is_some() {
            return Err(ErroDecisor::RespostaInvalida(format!(
                "duas previsões para o caso {}",
                previsao.id
            )));
        }
    }
    casos
        .iter()
        .map(|caso| {
            por_id
                .get(caso.id.as_str())
                .map(|previsao| (caso, *previsao))
                .ok_or_else(|| {
                    ErroDecisor::RespostaInvalida(format!("falta a previsão do caso {}", caso.id))
                })
        })
        .collect()
}

/// A temperatura que menos se surpreende com as respostas certas. A perda tem um mínimo só, então
/// basta fechar o intervalo pela razão áurea (na escala do logaritmo).
fn melhor_temperatura(pares: &[(&CasoComResposta, &Previsao)]) -> Result<f64, ErroDecisor> {
    if pares.is_empty() {
        return Ok(1.0);
    }
    let razao = (5.0_f64.sqrt() - 1.0) / 2.0;
    let (mut a, mut b) = (TEMPERATURA_MINIMA.ln(), TEMPERATURA_MAXIMA.ln());
    for _ in 0..PASSOS {
        let c = b - razao * (b - a);
        let d = a + razao * (b - a);
        if perda(pares, c.exp())? <= perda(pares, d.exp())? {
            b = d;
        } else {
            a = c;
        }
    }
    Ok(((a + b) / 2.0).exp())
}

/// Média do logaritmo negativo da probabilidade dada à resposta certa.
fn perda(pares: &[(&CasoComResposta, &Previsao)], temperatura: f64) -> Result<f64, ErroDecisor> {
    let mut soma = 0.0;
    for (caso, previsao) in pares {
        let p = previsao
            .distribuicao(&caso.opcoes, temperatura)?
            .prob(&caso.alvo);
        soma -= p.max(1e-300).ln();
    }
    Ok(soma / pares.len() as f64)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn caso(id: &str, ponto: Ponto, alvo: &str, regra: Option<&str>) -> CasoComResposta {
        CasoComResposta {
            id: id.to_string(),
            ponto,
            estado: String::new(),
            opcoes: ["a", "b"]
                .map(|id| Opcao {
                    id: id.to_string(),
                    descricao: String::new(),
                })
                .to_vec(),
            alvo: alvo.to_string(),
            regra: regra.map(str::to_string),
            par: id.to_string(),
        }
    }

    fn previsao(id: &str, a: f64, b: f64) -> Previsao {
        Previsao {
            id: id.to_string(),
            notas: BTreeMap::from([("a".to_string(), a), ("b".to_string(), b)]),
        }
    }

    /// Dez casos em que o modelo prefere `a` por `folga` e acerta 8.
    fn oito_em_dez(ponto: Ponto, folga: f64) -> (Vec<CasoComResposta>, Vec<Previsao>) {
        (0..10)
            .map(|i| {
                let id = format!("{}-{i}", ponto.rotulo());
                let alvo = if i < 8 { "a" } else { "b" };
                (caso(&id, ponto, alvo, None), previsao(&id, folga, 0.0))
            })
            .unzip()
    }

    #[test]
    fn temperatura_faz_a_confianca_bater_com_o_acerto() {
        // Folga 10 é quase certeza, mas ele acerta 80%: a confiança tem de cair para 0,8, ou
        // seja, 10 / T = ln(0,8 / 0,2).
        let (casos, previsoes) = oito_em_dez(Ponto::Injecao, 10.0);
        let t = Temperaturas::ajustar(&casos, &previsoes, 1).unwrap();
        assert!((t.geral - 7.2135).abs() < 1e-3, "{}", t.geral);
        let calibrados = exemplos(&casos, &previsoes, &t).unwrap();
        let p = calibrados[0].sombra.as_ref().unwrap().prob("a");
        assert!((p - 0.8).abs() < 1e-4, "{p}");
    }

    #[test]
    fn cada_metade_usa_a_temperatura_da_outra() {
        let (mut casos, mut previsoes) = oito_em_dez(Ponto::Injecao, 10.0);
        let (outros, dos_outros) = oito_em_dez(Ponto::Juiz, 1.0);
        casos.extend(outros);
        previsoes.extend(dos_outros);
        let todos =
            exemplos_calibrados(&casos, &previsoes, 100, |par| par.starts_with("injecao")).unwrap();
        assert_eq!(todos.len(), 20);
        // A metade da injeção (folga 10) recebe a temperatura do juiz: 1 / ln 4.
        let p = todos[0].sombra.as_ref().unwrap().prob("a");
        assert!(p > 0.999_99, "{p}");
    }

    #[test]
    fn ponto_com_poucos_casos_usa_a_temperatura_geral() {
        let (mut casos, mut previsoes) = oito_em_dez(Ponto::Injecao, 10.0);
        casos.push(caso("so", Ponto::Juiz, "a", None));
        previsoes.push(previsao("so", 1.0, 0.0));
        let t = Temperaturas::ajustar(&casos, &previsoes, 10).unwrap();
        assert_eq!(
            t.por_ponto.keys().copied().collect::<Vec<_>>(),
            [Ponto::Injecao]
        );
        assert_eq!(t.do_ponto(Ponto::Juiz), t.geral);
    }

    #[test]
    fn previsao_que_falta_repete_ou_pula_opcao_e_erro() {
        let casos = [caso("1", Ponto::Juiz, "a", None)];
        let t = Temperaturas {
            geral: 1.0,
            por_ponto: BTreeMap::new(),
        };
        let mut sem_b = previsao("1", 1.0, 0.0);
        sem_b.notas.remove("b");
        for previsoes in [
            vec![],
            vec![previsao("1", 1.0, 0.0), previsao("1", 0.0, 1.0)],
            vec![sem_b],
            vec![previsao("1", f64::NAN, 0.0)],
        ] {
            assert!(exemplos(&casos, &previsoes, &t).is_err(), "{previsoes:?}");
        }
    }

    #[test]
    fn regra_entra_como_certeza_so_onde_escolhe_uma_opcao() {
        let casos = [
            caso("1", Ponto::Injecao, "a", Some("b")),
            caso("2", Ponto::Juiz, "a", None),
            caso("3", Ponto::Injecao, "a", Some("fora")),
        ];
        let da_regra = exemplos_da_regra(&casos);
        assert_eq!(da_regra.len(), 1);
        assert_eq!(da_regra[0].sombra.as_ref().unwrap().prob("b"), 1.0);
    }
}
