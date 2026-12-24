//! Item 84.3: correção da prova e impressão do corpus.
//! Ideia de MakazhanAlpamys/Soup (Apache-2.0), item 84.3.

use crate::corpus::Tarefa;
use crate::medicao::Medida;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

pub type Notas = BTreeMap<String, f64>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Condicoes {
    pub precisao: String,
    pub compressao: String,
    pub pensar: String,
    pub temperatura: f64,
    pub prova: String,
}

impl Condicoes {
    /// Uma frase por campo diferente, com os dois valores.
    pub fn diferencas(&self, outra: &Condicoes) -> Vec<String> {
        let mut saida = Vec::new();
        if self.precisao != outra.precisao {
            saida.push(format!(
                "precisão: {} contra {}",
                self.precisao, outra.precisao
            ));
        }
        if self.compressao != outra.compressao {
            saida.push(format!(
                "compressão: {} contra {}",
                self.compressao, outra.compressao
            ));
        }
        if self.pensar != outra.pensar {
            saida.push(format!("pensar: {} contra {}", self.pensar, outra.pensar));
        }
        if self.temperatura.to_bits() != outra.temperatura.to_bits()
            && (self.temperatura - outra.temperatura).abs() > 1e-9
        {
            saida.push(format!(
                "temperatura: {} contra {}",
                self.temperatura, outra.temperatura
            ));
        }
        if self.prova != outra.prova {
            saida.push(format!("prova: {} contra {}", self.prova, outra.prova));
        }
        saida
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Correcao {
    pub notas: Notas,
    pub temperatura: f64,
    pub semente: u64,
}

/// Corrige as medidas: ignora aquecimento e enchimento, a última medida de
/// cada (tarefa, rodada) vence, e a nota é acertos/total por categoria do corpus.
pub fn corrigir(medidas: &[Medida], corpus: &[Tarefa]) -> Result<Correcao, String> {
    if corpus.is_empty() {
        return Err("corpus vazio".to_string());
    }

    // Última medida vence: sobrescreve a entrada da chave (tarefa, rodada).
    let mut por_chave: BTreeMap<(String, u32), &Medida> = BTreeMap::new();
    for medida in medidas {
        if medida.aquecimento || medida.enchimento_tokens != 0 {
            continue;
        }
        por_chave.insert((medida.tarefa.clone(), medida.rodada), medida);
    }

    // Erro que sobrou depois da última medida: a prova ficou incompleta.
    for medida in por_chave.values() {
        if let Some(erro) = &medida.erro {
            return Err(format!(
                "prova incompleta: tarefa {} rodada {} com erro: {erro}",
                medida.tarefa, medida.rodada
            ));
        }
    }

    // As tarefas medidas têm de ser exatamente as do corpus.
    let ids_corpus: Vec<&str> = corpus.iter().map(|t| t.id.as_str()).collect();
    let mut medidas_ids: Vec<&str> = por_chave
        .keys()
        .map(|(id, _)| id.as_str())
        .collect::<Vec<_>>();
    medidas_ids.sort_unstable();
    medidas_ids.dedup();
    let mut ids_corpus_ordenadas = ids_corpus.clone();
    ids_corpus_ordenadas.sort_unstable();
    if medidas_ids != ids_corpus_ordenadas {
        let mut faltando: Vec<&str> = ids_corpus_ordenadas
            .iter()
            .copied()
            .filter(|id| !medidas_ids.contains(id))
            .collect();
        let mut extras: Vec<&str> = medidas_ids
            .iter()
            .copied()
            .filter(|id| !ids_corpus_ordenadas.contains(id))
            .collect();
        faltando.truncate(5);
        extras.truncate(5);
        let mut partes = Vec::new();
        if !faltando.is_empty() {
            partes.push(format!("faltando: {}", faltando.join(", ")));
        }
        if !extras.is_empty() {
            partes.push(format!("extras: {}", extras.join(", ")));
        }
        return Err(format!(
            "tarefas medidas não são as do corpus ({})",
            partes.join("; ")
        ));
    }

    // Todas as tarefas têm de ter o mesmo número de rodadas.
    let mut rodadas_por_tarefa: BTreeMap<&str, usize> = BTreeMap::new();
    for (id, _) in por_chave.keys() {
        *rodadas_por_tarefa.entry(id.as_str()).or_insert(0) += 1;
    }
    let esperado = rodadas_por_tarefa.values().next().copied().unwrap_or(0);
    for (id, n) in &rodadas_por_tarefa {
        if *n != esperado {
            return Err(format!("tarefa {id} tem {n} rodadas, esperado {esperado}"));
        }
    }

    // Uma única temperatura e uma única semente no arquivo.
    let mut temperaturas: Vec<f64> = por_chave.values().map(|m| m.temperatura).collect();
    temperaturas.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    temperaturas.dedup_by(|a, b| (*a - *b).abs() <= 1e-9);
    if temperaturas.len() > 1 {
        return Err(format!(
            "mais de uma temperatura no arquivo: {}",
            temperaturas
                .iter()
                .map(|t| t.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    let mut sementes: Vec<u64> = por_chave.values().map(|m| m.semente).collect();
    sementes.sort_unstable();
    sementes.dedup();
    if sementes.len() > 1 {
        return Err(format!(
            "mais de uma semente no arquivo: {}",
            sementes
                .iter()
                .map(|s| s.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }

    // Nota por categoria do corpus: acertos sobre todas as rodadas medidas.
    let categorias: BTreeMap<&str, &str> = corpus
        .iter()
        .map(|t| (t.id.as_str(), t.categoria.as_str()))
        .collect();
    let mut contagem: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for medida in por_chave.values() {
        let categoria = categorias
            .get(medida.tarefa.as_str())
            .ok_or_else(|| format!("tarefa desconhecida: {}", medida.tarefa))?;
        let (acertos, total) = contagem.entry(categoria).or_default();
        *acertos += usize::from(medida.acertou);
        *total += 1;
    }
    let notas = contagem
        .into_iter()
        .map(|(categoria, (acertos, total))| (categoria.to_string(), acertos as f64 / total as f64))
        .collect();

    Ok(Correcao {
        notas,
        temperatura: temperaturas.first().copied().unwrap_or(0.0),
        semente: sementes.first().copied().unwrap_or(0),
    })
}

/// SHA-256 hex da serialização JSON das tarefas, ordenadas por id.
/// Não depende do texto do arquivo nem da ordem das tarefas.
pub fn impressao_do_corpus(corpus: &[Tarefa]) -> Result<String, String> {
    let mut ordenadas: Vec<&Tarefa> = corpus.iter().collect();
    ordenadas.sort_by(|a, b| a.id.cmp(&b.id));
    let json = serde_json::to_string(&ordenadas)
        .map_err(|e| format!("falha ao serializar corpus: {e}"))?;
    let mut hasher = Sha256::new();
    hasher.update(json.as_bytes());
    Ok(format!("{:x}", hasher.finalize()))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::leitura::Tempos;

    fn tarefa(id: &str, categoria: &str) -> Tarefa {
        Tarefa {
            id: id.to_string(),
            categoria: categoria.to_string(),
            sistema: None,
            pedido: format!("pedido {id}"),
            max_tokens: 16,
            verificador: crate::corpus::Verificador::Contem {
                termos: vec!["x".to_string()],
            },
        }
    }

    fn medida(tarefa: &str, rodada: u32, acertou: bool) -> Medida {
        Medida {
            tarefa: tarefa.to_string(),
            categoria: "mat".to_string(),
            rodada,
            aquecimento: false,
            enchimento_tokens: 0,
            tempos: Tempos::default(),
            acertou,
            erro: None,
            temperatura: 0.7,
            semente: 42,
        }
    }

    fn corpus() -> Vec<Tarefa> {
        vec![tarefa("t1", "mat"), tarefa("t2", "mat")]
    }

    #[test]
    fn ultima_medida_vence() {
        let mut medidas = vec![medida("t1", 0, false), medida("t2", 0, true)];
        medidas.push(medida("t1", 0, true));
        let correcao = corrigir(&medidas, &corpus()).unwrap();
        assert_eq!(correcao.notas["mat"], 1.0);
    }

    #[test]
    fn erro_que_sobra_recusa() {
        let mut m = medida("t1", 0, false);
        m.erro = Some("falhou".to_string());
        let medidas = vec![m, medida("t2", 0, true)];
        assert!(corrigir(&medidas, &corpus()).is_err());
    }

    #[test]
    fn tarefa_faltando_recusa() {
        let medidas = vec![medida("t1", 0, true)];
        assert!(corrigir(&medidas, &corpus()).is_err());
    }

    #[test]
    fn impressao_muda_quando_enunciado_muda() {
        let a = corpus();
        let mut b = corpus();
        b[0].pedido = "pedido diferente".to_string();
        assert_ne!(
            impressao_do_corpus(&a).unwrap(),
            impressao_do_corpus(&b).unwrap()
        );
    }

    #[test]
    fn impressao_nao_muda_com_a_ordem() {
        let mut a = corpus();
        let mut b = corpus();
        b.reverse();
        assert_eq!(
            impressao_do_corpus(&a).unwrap(),
            impressao_do_corpus(&b).unwrap()
        );
        a.reverse();
        assert_eq!(
            impressao_do_corpus(&a).unwrap(),
            impressao_do_corpus(&b).unwrap()
        );
    }

    #[test]
    fn nota_conta_todas_as_rodadas_e_exige_rodadas_iguais() {
        let mut medidas = vec![
            medida("t1", 1, true),
            medida("t1", 2, true),
            medida("t2", 1, true),
        ];
        assert!(corrigir(&medidas, &corpus()).is_err());
        medidas.push(medida("t2", 2, false));
        assert_eq!(corrigir(&medidas, &corpus()).unwrap().notas["mat"], 0.75);
    }
}
