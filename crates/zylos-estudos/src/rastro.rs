use crate::{CoberturaDaParte, Mapa};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Rastro {
    lidos: BTreeMap<String, Vec<(u64, u64)>>,
}

impl Rastro {
    /// Registra uma faixa de bytes `[de, ate)` entregue; o que se repete conta uma vez só.
    pub fn anotar(&mut self, arquivo: &str, de: u64, ate: u64) {
        if de >= ate {
            return;
        }
        let faixas = self.lidos.entry(arquivo.to_string()).or_default();
        faixas.push((de, ate));
        faixas.sort_unstable();
        let mut juntadas: Vec<(u64, u64)> = Vec::with_capacity(faixas.len());
        for (de, ate) in faixas.drain(..) {
            if let Some(ultima) = juntadas.last_mut() {
                if de <= ultima.1 {
                    if ate > ultima.1 {
                        ultima.1 = ate;
                    }
                    continue;
                }
            }
            juntadas.push((de, ate));
        }
        *faixas = juntadas;
    }

    pub fn bytes_lidos(&self, arquivo: &str) -> u64 {
        self.lidos
            .get(arquivo)
            .map(|faixas| faixas.iter().map(|(de, ate)| ate - de).sum())
            .unwrap_or(0)
    }

    pub fn leu(&self, arquivo: &str, de: u64, ate: u64) -> bool {
        if de >= ate {
            return false;
        }
        self.lidos
            .get(arquivo)
            .map(|faixas| {
                faixas
                    .iter()
                    .any(|(inicio, fim)| *inicio <= de && *fim >= ate)
            })
            .unwrap_or(false)
    }
}

pub fn cobertura(mapa: &Mapa, rastro: &Rastro) -> Vec<CoberturaDaParte> {
    let mut por_parte: BTreeMap<String, CoberturaDaParte> = BTreeMap::new();
    for arquivo in &mapa.arquivos {
        if arquivo.bytes == 0 {
            continue;
        }
        let entrada = por_parte
            .entry(arquivo.parte.clone())
            .or_insert_with(|| CoberturaDaParte {
                parte: arquivo.parte.clone(),
                arquivos: 0,
                arquivos_inteiros: 0,
                bytes: 0,
                bytes_lidos: 0,
            });
        entrada.arquivos += 1;
        entrada.bytes += arquivo.bytes;
        if arquivo.legivel {
            let lido = rastro.bytes_lidos(&arquivo.caminho).min(arquivo.bytes);
            entrada.bytes_lidos += lido;
            if lido == arquivo.bytes {
                entrada.arquivos_inteiros += 1;
            }
        }
    }
    por_parte.into_values().collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::{ArquivoDeCodigo, Mapa};

    fn arquivo(caminho: &str, parte: &str, bytes: u64, legivel: bool) -> ArquivoDeCodigo {
        ArquivoDeCodigo {
            caminho: caminho.to_string(),
            bytes,
            parte: parte.to_string(),
            legivel,
        }
    }

    #[test]
    fn anotar_junta_faixas_que_se_tocam() {
        let mut rastro = Rastro::default();
        rastro.anotar("a.rs", 0, 10);
        rastro.anotar("a.rs", 10, 20);
        rastro.anotar("a.rs", 15, 25);
        assert_eq!(rastro.bytes_lidos("a.rs"), 25);
        assert!(rastro.leu("a.rs", 5, 20));
        assert!(!rastro.leu("a.rs", 20, 26));
    }

    #[test]
    fn faixa_vazia_nao_anota() {
        let mut rastro = Rastro::default();
        rastro.anotar("a.rs", 5, 5);
        rastro.anotar("a.rs", 9, 3);
        assert_eq!(rastro.bytes_lidos("a.rs"), 0);
        assert!(!rastro.leu("a.rs", 5, 5));
    }

    #[test]
    fn leu_exige_a_faixa_inteira() {
        let mut rastro = Rastro::default();
        rastro.anotar("a.rs", 0, 10);
        rastro.anotar("a.rs", 20, 30);
        assert!(rastro.leu("a.rs", 2, 8));
        assert!(!rastro.leu("a.rs", 8, 22));
        assert!(!rastro.leu("a.rs", 0, 31));
    }

    #[test]
    fn cobertura_agrupa_por_parte_em_ordem() {
        let mapa = Mapa {
            arquivos: vec![
                arquivo("b.rs", "beta", 10, true),
                arquivo("a.rs", "alfa", 10, true),
                arquivo("c.rs", "alfa", 10, true),
            ],
            sha256: String::new(),
        };
        let mut rastro = Rastro::default();
        rastro.anotar("a.rs", 0, 10);
        rastro.anotar("c.rs", 0, 5);
        let cob = cobertura(&mapa, &rastro);
        assert_eq!(
            cob,
            vec![
                CoberturaDaParte {
                    parte: "alfa".to_string(),
                    arquivos: 2,
                    arquivos_inteiros: 1,
                    bytes: 20,
                    bytes_lidos: 15,
                },
                CoberturaDaParte {
                    parte: "beta".to_string(),
                    arquivos: 1,
                    arquivos_inteiros: 0,
                    bytes: 10,
                    bytes_lidos: 0,
                },
            ]
        );
    }

    #[test]
    fn cobertura_ignora_arquivo_de_zero_byte() {
        let mapa = Mapa {
            arquivos: vec![
                arquivo("vazio.rs", "alfa", 0, true),
                arquivo("a.rs", "alfa", 10, true),
            ],
            sha256: String::new(),
        };
        let mut rastro = Rastro::default();
        rastro.anotar("a.rs", 0, 10);
        let cob = cobertura(&mapa, &rastro);
        assert_eq!(
            cob,
            vec![CoberturaDaParte {
                parte: "alfa".to_string(),
                arquivos: 1,
                arquivos_inteiros: 1,
                bytes: 10,
                bytes_lidos: 10,
            }]
        );
    }

    #[test]
    fn cobertura_nao_conta_ilegivel_nem_passando_do_tamanho() {
        let mapa = Mapa {
            arquivos: vec![
                arquivo("a.rs", "alfa", 10, true),
                arquivo("b.rs", "alfa", 10, false),
            ],
            sha256: String::new(),
        };
        let mut rastro = Rastro::default();
        rastro.anotar("a.rs", 0, 99);
        rastro.anotar("b.rs", 0, 10);
        let cob = cobertura(&mapa, &rastro);
        assert_eq!(
            cob,
            vec![CoberturaDaParte {
                parte: "alfa".to_string(),
                arquivos: 2,
                arquivos_inteiros: 1,
                bytes: 20,
                bytes_lidos: 10,
            }]
        );
    }
}
