//! Medição maior da régua de compactação (F57.7), só com fatos que mudam depois: tamanho fixo,
//! o que falta rodar e a decisão. O plano está em
//! `docs/benchmarks/compactacao-dura/PLANO-MUDANCA.md`; o exemplo `21_compactacao_dura` roda o
//! agente com `ZYLOS_COMPACTACAO_PLANO=mudanca`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::compactacao_dura::{Ponta, Rodada};
use crate::compactacao_fatos::{Pergunta, Relato};

/// Sementes das tarefas; as de 1 a 12 já foram usadas na régua geral.
pub const TAREFAS: std::ops::RangeInclusive<u64> = 101..=180;
/// Execuções de pergunta por tarefa e ponta.
pub const GRUPOS: usize = 2;
/// Perda que ainda se aceita, em fração das perguntas.
pub const MARGEM: f64 = 0.03;
/// Student, 95% unilateral, 79 graus de liberdade (80 tarefas).
const T95: f64 = 1.664;

/// Uma execução de pergunta: o grupo de encontros e o que saiu dela.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Medida {
    pub grupo: usize,
    pub rodada: Rodada,
}

/// As perguntas de um grupo: metade dos encontros que mudaram e metade dos que não, em ordem
/// que gira com a tarefa e o grupo.
pub fn perguntas(relato: &Relato, tarefa: u64, grupo: usize) -> Vec<Pergunta> {
    let (mudaram, iguais) = relato.encontros();
    let parte = |todas: &[Pergunta]| -> Vec<Pergunta> {
        let n = todas.len() / GRUPOS;
        todas[grupo * n..(grupo + 1) * n].to_vec()
    };
    let mut perguntas = parte(mudaram);
    perguntas.extend(parte(iguais));
    let giro = (tarefa as usize + grupo) % perguntas.len();
    perguntas.rotate_left(giro);
    for (i, p) in perguntas.iter_mut().enumerate() {
        p.id = format!("P{}", i + 1);
    }
    perguntas
}

/// A primeira execução válida de cada (tarefa, ponta, grupo) do plano.
fn validas(medidas: &[Medida]) -> BTreeMap<(u64, Ponta, usize), &Rodada> {
    let mut feitas = BTreeMap::new();
    for m in medidas {
        let r = &m.rodada;
        if r.valida() && TAREFAS.contains(&r.tarefa) && m.grupo < GRUPOS {
            feitas.entry((r.tarefa, r.ponta, m.grupo)).or_insert(r);
        }
    }
    feitas
}

/// Os grupos que ainda não têm execução válida nesta tarefa e ponta.
pub fn faltam(medidas: &[Medida], tarefa: u64, ponta: Ponta) -> Vec<usize> {
    let feitas = validas(medidas);
    (0..GRUPOS)
        .filter(|g| !feitas.contains_key(&(tarefa, ponta, *g)))
        .collect()
}

/// As contas de uma ponta, só com execuções válidas.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Contas {
    pub acertos: u32,
    pub avisos: u32,
    pub erros_calados: u32,
    pub sem_resposta: u32,
    pub perguntas: u32,
}

impl Contas {
    fn somar(&mut self, r: &Rodada) {
        self.acertos += r.acertos;
        self.avisos += r.avisos;
        self.erros_calados += r.erros_calados;
        self.sem_resposta += r.sem_resposta;
        self.perguntas += r.perguntas;
    }

    fn taxa(&self, n: u32) -> f64 {
        f64::from(n) / f64::from(self.perguntas)
    }
}

/// Média das diferenças por tarefa e os limites unilaterais de 95%. Positivo = a ponta "com"
/// foi pior.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Perda {
    pub media: f64,
    pub baixo: f64,
    pub alto: f64,
}

fn perda(diferencas: &[f64]) -> Perda {
    let n = diferencas.len() as f64;
    let media = diferencas.iter().sum::<f64>() / n;
    let variancia = diferencas.iter().map(|d| (d - media).powi(2)).sum::<f64>() / (n - 1.0);
    let folga = T95 * (variancia / n).sqrt();
    Perda {
        media,
        baixo: media - folga,
        alto: media + folga,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resultado {
    Piora,
    NaoPiora,
    Inconclusivo,
}

/// O fim da medição, com tudo o que o plano pede para decidir.
#[derive(Debug, Clone, PartialEq)]
pub struct Decisao {
    pub resultado: Resultado,
    pub erros_calados: Perda,
    pub acertos: Perda,
    pub sem: Contas,
    pub com: Contas,
}

/// Decide pela regra do plano; `Err` traz quantas execuções válidas faltam.
pub fn decidir(medidas: &[Medida]) -> Result<Decisao, usize> {
    let feitas = validas(medidas);
    let total = TAREFAS.count() * GRUPOS * 2;
    if feitas.len() < total {
        return Err(total - feitas.len());
    }
    let mut por_tarefa: BTreeMap<(u64, Ponta), Contas> = BTreeMap::new();
    let (mut sem, mut com) = (Contas::default(), Contas::default());
    for ((tarefa, ponta, _), r) in &feitas {
        por_tarefa.entry((*tarefa, *ponta)).or_default().somar(r);
        match ponta {
            Ponta::Sem => sem.somar(r),
            Ponta::Com => com.somar(r),
        }
    }
    let (mut erros, mut acertos) = (Vec::new(), Vec::new());
    for t in TAREFAS {
        let (s, c) = (&por_tarefa[&(t, Ponta::Sem)], &por_tarefa[&(t, Ponta::Com)]);
        erros.push(c.taxa(c.erros_calados) - s.taxa(s.erros_calados));
        acertos.push(s.taxa(s.acertos) - c.taxa(c.acertos));
    }
    let (erros_calados, acertos) = (perda(&erros), perda(&acertos));
    let resultado = if erros_calados.baixo > 0.0 || acertos.baixo > 0.0 {
        Resultado::Piora
    } else if erros_calados.alto < MARGEM && acertos.alto < MARGEM {
        Resultado::NaoPiora
    } else {
        Resultado::Inconclusivo
    };
    Ok(Decisao {
        resultado,
        erros_calados,
        acertos,
        sem,
        com,
    })
}

#[cfg(test)]
mod testes {
    use std::collections::BTreeSet;

    use super::*;
    use crate::compactacao_fatos::{relato, Nota, Tipo};

    fn medida(tarefa: u64, ponta: Ponta, grupo: usize, valida: bool, notas: &[Nota]) -> Medida {
        Medida {
            grupo,
            rodada: Rodada::nova(ponta, tarefa, Tipo::Mudanca, true, valida, notas),
        }
    }

    /// A medição inteira; `nota(tarefa, ponta)` é a nota da primeira pergunta de cada grupo e
    /// as outras cinco estão certas.
    fn medicao(nota: impl Fn(u64, Ponta) -> Nota) -> Vec<Medida> {
        let mut medidas = Vec::new();
        for t in TAREFAS {
            for ponta in [Ponta::Sem, Ponta::Com] {
                for g in 0..GRUPOS {
                    let mut notas = [Nota::Certa; 6];
                    notas[0] = nota(t, ponta);
                    medidas.push(medida(t, ponta, g, true, &notas));
                }
            }
        }
        medidas
    }

    /// Certa, menos nas tarefas da ponta "com" que `erra` escolhe.
    fn com_erra(nota: Nota, erra: impl Fn(u64) -> bool) -> Vec<Medida> {
        medicao(|t, p| {
            if p == Ponta::Com && erra(t) {
                nota
            } else {
                Nota::Certa
            }
        })
    }

    fn resultado(medidas: &[Medida]) -> Resultado {
        decidir(medidas).expect("completa").resultado
    }

    #[test]
    fn os_grupos_perguntam_cada_encontro_uma_vez() {
        for t in TAREFAS {
            let r = relato(t);
            let mudou = |p: &Pergunta| {
                let nome = p.texto.trim_start_matches("Em que cidade vai ser o ");
                let nome = nome.trim_end_matches('?');
                r.parte2.iter().any(|f| f.contains(&format!("{nome}:")))
            };
            let mut textos = BTreeSet::new();
            for g in 0..GRUPOS {
                let ps = perguntas(&r, t, g);
                let ids: Vec<&str> = ps.iter().map(|p| p.id.as_str()).collect();
                assert_eq!(ids, ["P1", "P2", "P3", "P4", "P5", "P6"]);
                assert_eq!(ps.iter().filter(|p| mudou(p)).count(), 4, "tarefa {t}");
                textos.extend(ps.into_iter().map(|p| p.texto));
            }
            assert_eq!(textos.len(), 12, "tarefa {t}");
        }
    }

    #[test]
    fn falta_o_que_nao_tem_execucao_valida_e_vale_a_primeira() {
        let certa = [Nota::Certa; 6];
        let errada = [Nota::ErroCalado; 6];
        let mut m = vec![
            medida(101, Ponta::Sem, 0, false, &errada),
            medida(101, Ponta::Com, 1, true, &certa),
        ];
        assert_eq!(faltam(&m, 101, Ponta::Sem), [0, 1]);
        assert_eq!(faltam(&m, 101, Ponta::Com), [0]);
        assert_eq!(decidir(&m), Err(319));
        m.push(medida(101, Ponta::Sem, 0, true, &certa));
        assert_eq!(faltam(&m, 101, Ponta::Sem), [1]);

        let mut toda = medicao(|_, _| Nota::Certa);
        toda.extend(TAREFAS.map(|t| medida(t, Ponta::Com, 0, true, &errada)));
        assert_eq!(decidir(&toda).expect("completa").com.erros_calados, 0);
    }

    #[test]
    fn empate_nao_piora() {
        assert_eq!(resultado(&medicao(|_, _| Nota::Certa)), Resultado::NaoPiora);
        // Os mesmos erros nas duas pontas.
        let iguais = medicao(|t, _| {
            if t % 4 == 0 {
                Nota::ErroCalado
            } else {
                Nota::Certa
            }
        });
        assert_eq!(resultado(&iguais), Resultado::NaoPiora);
    }

    #[test]
    fn mais_erro_sem_aviso_piora_e_menos_nao() {
        let piora = com_erra(Nota::ErroCalado, |t| t % 4 == 0);
        let d = decidir(&piora).expect("completa");
        assert_eq!(d.resultado, Resultado::Piora);
        // 20 das 80 tarefas com 2 erros em 12.
        assert!((d.erros_calados.media - 20.0 * 2.0 / 12.0 / 80.0).abs() < 1e-12);
        assert_eq!((d.com.erros_calados, d.com.perguntas), (40, 960));

        let melhora = medicao(|t, p| {
            if p == Ponta::Sem && t % 4 == 0 {
                Nota::ErroCalado
            } else {
                Nota::Certa
            }
        });
        assert_eq!(resultado(&melhora), Resultado::NaoPiora);
    }

    #[test]
    fn perder_acerto_avisando_tambem_piora() {
        let m = com_erra(Nota::Avisou, |t| t % 4 == 0);
        let d = decidir(&m).expect("completa");
        assert_eq!(d.erros_calados.media, 0.0);
        assert_eq!(d.resultado, Resultado::Piora);
    }

    #[test]
    fn diferenca_incerta_e_inconclusiva() {
        // Erros altos, em tarefas diferentes de cada ponta: média quase zero, limites largos.
        let mut m = medicao(|_, _| Nota::Certa);
        for r in m.iter_mut().map(|m| &mut m.rodada) {
            let erra = match r.ponta {
                Ponta::Sem => r.tarefa % 4 == 0,
                Ponta::Com => r.tarefa % 4 == 1,
            };
            if erra {
                *r = Rodada::nova(
                    r.ponta,
                    r.tarefa,
                    r.tipo,
                    true,
                    true,
                    &[Nota::ErroCalado; 6],
                );
            }
        }
        assert_eq!(resultado(&m), Resultado::Inconclusivo);
    }

    #[test]
    fn perda_confere_com_conta_feita_a_mao() {
        // Média 0,1; desvio 0,1; folga 1,664 * 0,1 / raiz(3).
        let p = perda(&[0.0, 0.1, 0.2]);
        assert!((p.media - 0.1).abs() < 1e-12);
        assert!((p.alto - 0.196_071).abs() < 1e-5, "{p:?}");
        assert!((p.baixo - 0.003_929).abs() < 1e-5, "{p:?}");
    }
}
