//! Planejador do que vai para a memória da placa (tarefa 5 da Fase 3, item 81.4):
//! nunca invade a folga; exato com poucos itens, regra rápida com muitos.

/// Até quantos itens válidos o planejador testa todas as combinações.
pub const LIMITE_EXATO: usize = 16;

// peça solta: planejador da placa (81.4), ainda não ligado ao servidor
/// Folga padrão deixada livre na placa (512 MiB).
pub const FOLGA_PADRAO: u64 = 512 * 1024 * 1024;

/// Item candidato ao planejamento da memória da placa de vídeo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Item {
    /// Quantidade de bytes ocupados pelo item.
    pub bytes: u64,
    /// Ganho obtido ao incluir o item no plano.
    pub ganho: f64,
}

/// Plano de seleção de itens para a memória da placa de vídeo.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Plano {
    /// Índices dos itens escolhidos, em ordem crescente.
    pub escolhidos: Vec<usize>,
    /// Soma dos bytes dos itens escolhidos.
    pub bytes: u64,
    /// Soma dos ganhos dos itens escolhidos.
    pub ganho: f64,
}

// peça solta: planejador da placa (81.4), ainda não ligado ao servidor
/// Planeja quais itens cabem na memória da placa, maximizando o ganho.
///
/// A soma de bytes não pode passar de `memoria_placa.saturating_sub(folga)`.
/// Itens com ganho não positivo, `NaN` ou `bytes == 0` nunca entram.
/// Com até [`LIMITE_EXATO`] itens válidos, testa todas as combinações (exato).
/// Com mais, usa regra gulosa por ganho/bytes e tenta uma troca de
/// melhoria ao final.
pub fn planejar(itens: &[Item], memoria_placa: u64, folga: u64) -> Plano {
    let limite = memoria_placa.saturating_sub(folga);

    // Coleta os índices dos itens válidos, preservando a ordem original.
    let mut validos: Vec<usize> = Vec::new();
    for (i, item) in itens.iter().enumerate() {
        if item.bytes > 0 && item.ganho.is_finite() && item.ganho > 0.0 {
            validos.push(i);
        }
    }

    if validos.is_empty() || limite == 0 {
        return Plano::default();
    }

    if validos.len() <= LIMITE_EXATO {
        planejar_exato(itens, &validos, limite)
    } else {
        planejar_guloso(itens, &validos, limite)
    }
}

/// Verifica se o plano cabe na memória da placa respeitando a folga.
pub fn cabe(plano: &Plano, memoria_placa: u64, folga: u64) -> bool {
    plano.bytes <= memoria_placa.saturating_sub(folga)
}

/// Busca exata por enumeração de todas as combinações de `validos`.
fn planejar_exato(itens: &[Item], validos: &[usize], limite: u64) -> Plano {
    let n = validos.len();
    let mut melhor: Plano = Plano::default();
    let mut melhor_ganho = 0.0_f64;

    // 2^n combinações; n <= LIMITE_EXATO, então cabe em u32.
    let total: u64 = 1u64 << n;
    for mascara in 0..total {
        let mut bytes: u64 = 0;
        let mut ganho: f64 = 0.0;
        let mut escolhidos: Vec<usize> = Vec::new();
        let mut estoura = false;

        for (pos, &idx) in validos.iter().enumerate() {
            if mascara & (1u64 << pos) != 0 {
                let item = &itens[idx];
                // Soma que estoura o u64 conta como estouro do limite.
                bytes = match bytes.checked_add(item.bytes) {
                    Some(soma) if soma <= limite => soma,
                    _ => {
                        estoura = true;
                        break;
                    }
                };
                if bytes > limite {
                    estoura = true;
                    break;
                }
                ganho += item.ganho;
                escolhidos.push(idx);
            }
        }

        if estoura {
            continue;
        }
        if ganho > melhor_ganho {
            melhor_ganho = ganho;
            melhor = Plano {
                escolhidos,
                bytes,
                ganho,
            };
        }
    }

    melhor
}

/// Regra gulosa por ganho/bytes, com uma tentativa de troca de melhoria.
fn planejar_guloso(itens: &[Item], validos: &[usize], limite: u64) -> Plano {
    // Ordena por ganho/bytes decrescente; empates pelo índice menor.
    let mut ordem: Vec<usize> = validos.to_vec();
    ordem.sort_by(|&a, &b| {
        let ra = itens[a].ganho / itens[a].bytes as f64;
        let rb = itens[b].ganho / itens[b].bytes as f64;
        rb.partial_cmp(&ra)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.cmp(&b))
    });

    let mut escolhidos: Vec<usize> = Vec::new();
    let mut bytes: u64 = 0;
    let mut ganho: f64 = 0.0;

    for &idx in &ordem {
        let item = &itens[idx];
        let Some(novo_bytes) = bytes.checked_add(item.bytes) else {
            continue;
        };
        if novo_bytes <= limite {
            escolhidos.push(idx);
            bytes = novo_bytes;
            ganho += item.ganho;
        }
    }

    // Tenta trocar o pior escolhido pelo melhor item que sobrou.
    if !escolhidos.is_empty() {
        let mut pior: Option<usize> = None;
        let mut pior_razao = f64::INFINITY;
        for &idx in &escolhidos {
            let razao = itens[idx].ganho / itens[idx].bytes as f64;
            if razao < pior_razao {
                pior_razao = razao;
                pior = Some(idx);
            }
        }

        if let Some(pior_idx) = pior {
            let mut melhor_sobra: Option<usize> = None;
            let mut melhor_razao = f64::NEG_INFINITY;
            for &idx in &ordem {
                if !escolhidos.contains(&idx) {
                    let razao = itens[idx].ganho / itens[idx].bytes as f64;
                    if razao > melhor_razao {
                        melhor_razao = razao;
                        melhor_sobra = Some(idx);
                    }
                }
            }

            if let Some(sobra_idx) = melhor_sobra {
                let sem_pior = bytes.saturating_sub(itens[pior_idx].bytes);
                let novo_bytes = sem_pior.saturating_add(itens[sobra_idx].bytes);
                let novo_ganho = ganho - itens[pior_idx].ganho + itens[sobra_idx].ganho;
                if novo_bytes <= limite && novo_ganho > ganho {
                    escolhidos.retain(|&idx| idx != pior_idx);
                    escolhidos.push(sobra_idx);
                    escolhidos.sort_unstable();
                }
            }
        }
    }

    // Ordem crescente e somas refeitas nessa ordem, como prometido em `Plano`.
    escolhidos.sort_unstable();
    let bytes = escolhidos
        .iter()
        .fold(0u64, |soma, &idx| soma.saturating_add(itens[idx].bytes));
    let ganho = escolhidos.iter().map(|&idx| itens[idx].ganho).sum();
    Plano {
        escolhidos,
        bytes,
        ganho,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Gerador pseudoaleatório xorshift64.
    struct Xorshift(u64);

    impl Xorshift {
        /// Próximo valor do gerador.
        fn proximo(&mut self) -> u64 {
            let mut x = self.0;
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            self.0 = x;
            x
        }

        /// Valor em `0..limite` (limite > 0).
        fn abaixo(&mut self, limite: u64) -> u64 {
            self.proximo() % limite
        }
    }

    #[test]
    fn lista_vazia() {
        let plano = planejar(&[], 1024, 0);
        assert!(plano.escolhidos.is_empty());
        assert_eq!(plano.bytes, 0);
        assert_eq!(plano.ganho, 0.0);
    }

    #[test]
    fn folga_maior_que_memoria() {
        let itens = vec![
            Item {
                bytes: 1,
                ganho: 10.0,
            },
            Item {
                bytes: 2,
                ganho: 20.0,
            },
        ];
        let plano = planejar(&itens, 100, 200);
        assert!(plano.escolhidos.is_empty());
        assert_eq!(plano.bytes, 0);
        assert_eq!(plano.ganho, 0.0);
        assert!(cabe(&plano, 100, 200));
    }

    #[test]
    fn exato_acha_otimo_quando_guloso_erra() {
        // Memória 10: guloso pega (6, 6.5) e trava; ótimo é (5,5)+(5,5).
        let itens = vec![
            Item {
                bytes: 6,
                ganho: 6.5,
            },
            Item {
                bytes: 5,
                ganho: 5.0,
            },
            Item {
                bytes: 5,
                ganho: 5.0,
            },
        ];
        let plano = planejar(&itens, 10, 0);
        assert_eq!(plano.escolhidos, vec![1, 2]);
        assert_eq!(plano.bytes, 10);
        assert_eq!(plano.ganho, 10.0);
    }

    #[test]
    fn ignora_nan_e_negativo() {
        let itens = vec![
            Item {
                bytes: 1,
                ganho: f64::NAN,
            },
            Item {
                bytes: 1,
                ganho: -5.0,
            },
            Item {
                bytes: 1,
                ganho: 0.0,
            },
            Item {
                bytes: 0,
                ganho: 100.0,
            },
            Item {
                bytes: 1,
                ganho: 3.0,
            },
        ];
        let plano = planejar(&itens, 10, 0);
        assert_eq!(plano.escolhidos, vec![4]);
        assert_eq!(plano.bytes, 1);
        assert_eq!(plano.ganho, 3.0);
    }

    #[test]
    fn cabe_respeita_folga() {
        let plano = Plano {
            escolhidos: vec![0],
            bytes: 90,
            ganho: 1.0,
        };
        assert!(cabe(&plano, 100, 10));
        assert!(!cabe(&plano, 100, 11));
        assert!(!cabe(&plano, 50, 0));
    }

    #[test]
    fn aleatorio_nunca_invade_folga() {
        let mut rng = Xorshift(0x9E37_79B9_7F4A_7C15);
        for _ in 0..2000 {
            let n = 1 + rng.abaixo(40) as usize;
            let mut itens = Vec::with_capacity(n);
            for _ in 0..n {
                let bytes = 1 + rng.abaixo(2000);
                let ganho = rng.abaixo(1000) as f64 / 10.0;
                itens.push(Item { bytes, ganho });
            }
            let memoria = rng.abaixo(20001);
            let folga = rng.abaixo(3001);

            let plano = planejar(&itens, memoria, folga);

            assert!(cabe(&plano, memoria, folga));
            assert!(
                plano.bytes <= memoria.saturating_sub(folga),
                "bytes {} > limite {} (memoria {}, folga {})",
                plano.bytes,
                memoria.saturating_sub(folga),
                memoria,
                folga
            );

            // Ordenado e sem repetição.
            assert!(
                plano.escolhidos.windows(2).all(|w| w[0] < w[1]),
                "escolhidos fora de ordem ou repetidos: {:?}",
                plano.escolhidos
            );

            // bytes/ganho batem com a soma dos itens escolhidos.
            let mut soma_bytes: u64 = 0;
            let mut soma_ganho: f64 = 0.0;
            for &idx in &plano.escolhidos {
                soma_bytes = soma_bytes.saturating_add(itens[idx].bytes);
                soma_ganho += itens[idx].ganho;
            }
            assert_eq!(plano.bytes, soma_bytes);
            assert_eq!(plano.ganho, soma_ganho);
        }
    }
}
