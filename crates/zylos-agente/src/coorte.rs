//! Item 70.1: coorte com identidade. A seleção depende só da semente e dos
//! conteúdos, nunca da ordem de entrada, e o id é o sha256 de tudo isso.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

/// Erro ao declarar uma coorte.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ErroCoorte {
    /// A coorte não tem nenhuma tarefa.
    #[error("coorte vazia")]
    Vazia,
    /// O mesmo id apareceu com conteúdos diferentes.
    #[error("id repetido com conteúdo diferente: {0}")]
    IdRepetido(String),
}

/// Uma tarefa da coorte, já com o conteúdo reduzido a sha256 hex.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tarefa {
    /// Identificador da tarefa.
    pub id: String,
    /// Sha256 hex do conteúdo cru: mudar o enunciado muda a coorte.
    pub conteudo: String,
}

/// Um conjunto de tarefas com identidade própria, derivado da semente.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Coorte {
    /// Sha256 hex da semente e das tarefas, na ordem da coorte.
    pub id: String,
    /// Semente que ordena as tarefas.
    pub semente: u64,
    /// Tarefas na ordem da coorte.
    pub tarefas: Vec<Tarefa>,
}

/// Como uma coorte foi coberta por rodadas medidas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cobertura {
    /// Id da coorte coberta.
    pub coorte: String,
    /// Quantas tarefas a coorte declara.
    pub declaradas: usize,
    /// Quantas tarefas distintas da coorte foram medidas.
    pub medidas: usize,
    /// Quantas rodadas foram passadas, repetidas ou não.
    pub rodadas: usize,
    /// Ids declarados que não apareceram, ordenados.
    pub faltaram: Vec<String>,
    /// Ids fora da coorte, distintos e ordenados.
    pub intrusas: Vec<String>,
}

impl Coorte {
    /// Declara uma coorte a partir de (id, conteúdo cru), ordenando por
    /// sha256(semente, id) e aplicando o limite aos primeiros.
    pub fn declarar(
        tarefas: impl IntoIterator<Item = (String, String)>,
        semente: u64,
        limite: Option<usize>,
    ) -> Result<Self, ErroCoorte> {
        let mut vistos: Vec<(String, String)> = Vec::new();
        for (id, conteudo) in tarefas {
            if let Some((_, anterior)) = vistos.iter().find(|(id_visto, _)| *id_visto == id) {
                if *anterior != conteudo {
                    return Err(ErroCoorte::IdRepetido(id));
                }
                continue;
            }
            vistos.push((id, conteudo));
        }
        if vistos.is_empty() {
            return Err(ErroCoorte::Vazia);
        }
        let mut ordenadas: Vec<Tarefa> = vistos
            .into_iter()
            .map(|(id, conteudo)| Tarefa {
                conteudo: sha256_hex(conteudo.as_bytes()),
                id,
            })
            .collect();
        ordenadas.sort_by(|a, b| {
            chave_ordem(semente, &a.id)
                .cmp(&chave_ordem(semente, &b.id))
                .then_with(|| a.id.cmp(&b.id))
        });
        if let Some(limite) = limite {
            ordenadas.truncate(limite);
        }
        if ordenadas.is_empty() {
            return Err(ErroCoorte::Vazia);
        }
        let id = id_coorte(semente, &ordenadas);
        Ok(Coorte {
            id,
            semente,
            tarefas: ordenadas,
        })
    }

    /// Mede a cobertura da coorte pelas rodadas passadas.
    pub fn cobertura<'a>(&self, rodadas: impl IntoIterator<Item = &'a str>) -> Cobertura {
        let declaradas = self.tarefas.len();
        let ids: BTreeSet<&str> = self.tarefas.iter().map(|t| t.id.as_str()).collect();
        let mut medidas: BTreeSet<&str> = BTreeSet::new();
        let mut intrusas: BTreeSet<String> = BTreeSet::new();
        let mut total = 0usize;
        for rodada in rodadas {
            total += 1;
            if ids.contains(rodada) {
                medidas.insert(rodada);
            } else {
                intrusas.insert(rodada.to_string());
            }
        }
        let faltaram: Vec<String> = self
            .tarefas
            .iter()
            .filter(|t| !medidas.contains(t.id.as_str()))
            .map(|t| t.id.clone())
            .collect();
        Cobertura {
            coorte: self.id.clone(),
            declaradas,
            medidas: medidas.len(),
            rodadas: total,
            faltaram,
            intrusas: intrusas.into_iter().collect(),
        }
    }
}

impl Cobertura {
    /// Verdadeiro quando toda tarefa declarada foi medida e não houve intrusa.
    pub fn inteira(&self) -> bool {
        self.faltaram.is_empty() && self.intrusas.is_empty()
    }

    /// Resumo em frase, por exemplo "mediu 8 de 10 tarefas declaradas (12 rodadas)".
    pub fn frase(&self) -> String {
        format!(
            "mediu {} de {} tarefas declaradas ({} rodadas)",
            self.medidas, self.declaradas, self.rodadas
        )
    }
}

/// Chave de ordenação: sha256 de semente e id.
fn chave_ordem(semente: u64, id: &str) -> String {
    let mut entrada = semente.to_le_bytes().to_vec();
    acrescentar(&mut entrada, id);
    sha256_hex(&entrada)
}

/// Id da coorte: sha256 de semente e, na ordem, de cada (id, conteudo).
fn id_coorte(semente: u64, tarefas: &[Tarefa]) -> String {
    let mut entrada = semente.to_le_bytes().to_vec();
    for tarefa in tarefas {
        acrescentar(&mut entrada, &tarefa.id);
        acrescentar(&mut entrada, &tarefa.conteudo);
    }
    sha256_hex(&entrada)
}

/// Põe a parte com o tamanho antes, para "ab"+"c" não valer o mesmo que "a"+"bc".
fn acrescentar(entrada: &mut Vec<u8>, parte: &str) {
    entrada.extend_from_slice(&(parte.len() as u64).to_le_bytes());
    entrada.extend_from_slice(parte.as_bytes());
}

/// Sha256 hex dos bytes dados.
fn sha256_hex(dados: &[u8]) -> String {
    let mut hash = Sha256::new();
    hash.update(dados);
    hex::encode(hash.finalize())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn entrada() -> Vec<(String, String)> {
        vec![
            ("a".into(), "tarefa a".into()),
            ("b".into(), "tarefa b".into()),
            ("c".into(), "tarefa c".into()),
            ("d".into(), "tarefa d".into()),
        ]
    }

    #[test]
    fn mesma_selecao_em_ordem_diferente_da_mesmo_id_e_ordem() {
        let mut invertida = entrada();
        invertida.reverse();
        let primeira = Coorte::declarar(entrada(), 42, None).unwrap();
        let segunda = Coorte::declarar(invertida, 42, None).unwrap();
        assert_eq!(primeira.id, segunda.id);
        assert_eq!(primeira.tarefas, segunda.tarefas);
    }

    #[test]
    fn mudar_semente_ou_texto_muda_o_id() {
        let base = Coorte::declarar(entrada(), 42, None).unwrap();
        let outra_semente = Coorte::declarar(entrada(), 43, None).unwrap();
        assert_ne!(base.id, outra_semente.id);
        let mut mudada = entrada();
        mudada[1].1 = "tarefa b alterada".into();
        let outra_tarefa = Coorte::declarar(mudada, 42, None).unwrap();
        assert_ne!(base.id, outra_tarefa.id);
    }

    #[test]
    fn repeticao_nao_aumenta_medidas() {
        let coorte = Coorte::declarar(entrada(), 42, None).unwrap();
        let cobertura = coorte.cobertura(["a", "a", "a"]);
        assert_eq!(cobertura.medidas, 1);
        assert_eq!(cobertura.rodadas, 3);
        assert_eq!(cobertura.declaradas, 4);
    }

    #[test]
    fn falta_e_intrusa_aparecem_pelo_nome() {
        let coorte = Coorte::declarar(entrada(), 42, None).unwrap();
        let cobertura = coorte.cobertura(["a", "b", "z"]);
        assert_eq!(cobertura.faltaram, vec!["c".to_string(), "d".to_string()]);
        assert_eq!(cobertura.intrusas, vec!["z".to_string()]);
        assert!(!cobertura.inteira());
        assert_eq!(
            cobertura.frase(),
            "mediu 2 de 4 tarefas declaradas (3 rodadas)"
        );
    }

    #[test]
    fn id_repetido_com_conteudo_diferente_e_erro() {
        let entrada = vec![("a".into(), "um".into()), ("a".into(), "dois".into())];
        assert_eq!(
            Coorte::declarar(entrada, 1, None),
            Err(ErroCoorte::IdRepetido("a".into()))
        );
    }

    #[test]
    fn id_repetido_com_mesmo_conteudo_conta_uma_vez() {
        let entrada = vec![
            ("a".into(), "um".into()),
            ("a".into(), "um".into()),
            ("b".into(), "dois".into()),
        ];
        let coorte = Coorte::declarar(entrada, 1, None).unwrap();
        assert_eq!(coorte.tarefas.len(), 2);
    }

    #[test]
    fn vazia_e_erro() {
        assert_eq!(
            Coorte::declarar(Vec::<(String, String)>::new(), 1, None),
            Err(ErroCoorte::Vazia)
        );
    }

    #[test]
    fn limite_pega_os_primeiros() {
        let coorte = Coorte::declarar(entrada(), 42, Some(2)).unwrap();
        assert_eq!(coorte.tarefas.len(), 2);
        let completa = Coorte::declarar(entrada(), 42, None).unwrap();
        assert_eq!(coorte.tarefas, completa.tarefas[..2].to_vec());
    }

    #[test]
    fn cobertura_inteira_quando_todas_medidas() {
        let coorte = Coorte::declarar(entrada(), 42, None).unwrap();
        let ids: Vec<&str> = coorte.tarefas.iter().map(|t| t.id.as_str()).collect();
        let cobertura = coorte.cobertura(ids);
        assert!(cobertura.inteira());
        assert_eq!(cobertura.medidas, 4);
        assert_eq!(cobertura.rodadas, 4);
    }
}
