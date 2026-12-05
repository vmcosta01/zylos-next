//! Fila de merge em lotes com divisão ao meio.
//!
//! O lote inteiro é testado em cima do master. Verde: todos entram, na ordem. Vermelho: o lote
//! é dividido ao meio e cada metade é testada em cima do que já foi aprovado, até sobrar o PR
//! que quebra. Esse volta para o autor com o motivo; os outros seguem.
//!
//! O algoritmo não sabe nada de git: quem monta e testa é a [`Bancada`].

use crate::modelo::Pr;

/// Resultado de montar e testar `master + prefixo + lote`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultadoTeste {
    Verde,
    Vermelho {
        /// Motivo curto, já sem segredos.
        motivo: String,
    },
    /// Um PR do lote não junta com os anteriores e o conflito não é simples.
    Conflito {
        numero: u64,
        arquivos: Vec<String>,
    },
}

/// Quem monta o candidato e roda os testes.
pub trait Bancada {
    /// Monta o master atual, aplica `prefixo` (já aprovado nesta rodada) e depois `lote`, na
    /// ordem, e roda os testes.
    fn testar(&mut self, prefixo: &[Pr], lote: &[Pr]) -> ResultadoTeste;
}

/// O que a fila decidiu.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Saida {
    /// Prontos para merge, na ordem em que foram testados juntos.
    pub aprovados: Vec<Pr>,
    /// PRs que quebram os testes (achados pela divisão ao meio), com o motivo.
    pub culpados: Vec<(Pr, String)>,
    /// PRs com conflito de lógica, com os arquivos.
    pub conflitos: Vec<(Pr, Vec<String>)>,
    /// PRs que ficaram para a próxima rodada porque o limite de testes acabou.
    pub adiados: Vec<Pr>,
    /// Quantos testes a bancada rodou.
    pub testes: u32,
}

/// Opções da fila.
#[derive(Debug, Clone, Copy)]
pub struct Opcoes {
    /// PRs por lote (a fila manual usa 4 a 6).
    pub tamanho_lote: usize,
    /// Teto de testes por rodada (cada teste é um build completo).
    pub max_testes: u32,
}

impl Default for Opcoes {
    fn default() -> Self {
        Opcoes {
            tamanho_lote: 5,
            max_testes: 24,
        }
    }
}

/// Processa a fila: `prs` já vem filtrado (só quem pode entrar) e ordenado.
pub fn processar(prs: &[Pr], op: Opcoes, bancada: &mut dyn Bancada) -> Saida {
    let mut s = Saida::default();
    let tamanho = op.tamanho_lote.max(1);
    for lote in prs.chunks(tamanho) {
        resolver(lote.to_vec(), op, bancada, &mut s);
    }
    s
}

fn resolver(mut lote: Vec<Pr>, op: Opcoes, bancada: &mut dyn Bancada, s: &mut Saida) {
    loop {
        if lote.is_empty() {
            return;
        }
        if s.testes >= op.max_testes {
            s.adiados.extend(lote);
            return;
        }
        s.testes += 1;
        match bancada.testar(&s.aprovados, &lote) {
            ResultadoTeste::Verde => {
                s.aprovados.extend(lote);
                return;
            }
            ResultadoTeste::Conflito { numero, arquivos } => {
                match lote.iter().position(|p| p.numero == numero) {
                    Some(i) => {
                        let pr = lote.remove(i);
                        s.conflitos.push((pr, arquivos));
                        // Tenta de novo sem ele.
                    }
                    None => {
                        // A bancada apontou um PR de fora do lote: o conflito é com o prefixo,
                        // que já foi testado. Não dá para confiar no lote; adia.
                        s.adiados.extend(lote);
                        return;
                    }
                }
            }
            ResultadoTeste::Vermelho { motivo } => {
                if lote.len() == 1 {
                    let pr = lote.remove(0);
                    s.culpados.push((pr, motivo));
                    return;
                }
                let direita = lote.split_off(lote.len() / 2);
                resolver(lote, op, bancada, s);
                resolver(direita, op, bancada, s);
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    pub(crate) fn pr(n: u64) -> Pr {
        Pr {
            numero: n,
            titulo: format!("PR {n}"),
            ramo: format!("ramo-{n}"),
            base: "master".into(),
            sha: format!("sha{n}"),
            autor: "zylos".into(),
            rascunho: false,
            de_fork: false,
            criado_em: format!("2026-12-03T00:00:{n:02}Z"),
        }
    }

    /// Bancada falsa: vermelho se algum PR "quebrado" estiver no candidato; conflito para os
    /// marcados.
    struct Falsa {
        quebrados: HashSet<u64>,
        conflitantes: HashSet<u64>,
        chamadas: Vec<Vec<u64>>,
    }

    impl Bancada for Falsa {
        fn testar(&mut self, prefixo: &[Pr], lote: &[Pr]) -> ResultadoTeste {
            let todos: Vec<u64> = prefixo.iter().chain(lote).map(|p| p.numero).collect();
            self.chamadas.push(todos.clone());
            if let Some(p) = lote.iter().find(|p| self.conflitantes.contains(&p.numero)) {
                return ResultadoTeste::Conflito {
                    numero: p.numero,
                    arquivos: vec!["src/lib.rs".into()],
                };
            }
            if let Some(n) = todos.iter().find(|n| self.quebrados.contains(n)) {
                return ResultadoTeste::Vermelho {
                    motivo: format!("teste falhou por causa do {n}"),
                };
            }
            ResultadoTeste::Verde
        }
    }

    fn falsa(quebrados: &[u64], conflitantes: &[u64]) -> Falsa {
        Falsa {
            quebrados: quebrados.iter().copied().collect(),
            conflitantes: conflitantes.iter().copied().collect(),
            chamadas: vec![],
        }
    }

    fn numeros(v: &[Pr]) -> Vec<u64> {
        v.iter().map(|p| p.numero).collect()
    }

    #[test]
    fn lote_verde_entra_inteiro_com_um_teste() {
        let prs: Vec<Pr> = (1..=5).map(pr).collect();
        let mut b = falsa(&[], &[]);
        let s = processar(&prs, Opcoes::default(), &mut b);
        assert_eq!(numeros(&s.aprovados), vec![1, 2, 3, 4, 5]);
        assert_eq!(s.testes, 1);
    }

    #[test]
    fn divisao_ao_meio_acha_o_culpado() {
        let prs: Vec<Pr> = (1..=8).map(pr).collect();
        let mut b = falsa(&[6], &[]);
        let s = processar(
            &prs,
            Opcoes {
                tamanho_lote: 8,
                max_testes: 50,
            },
            &mut b,
        );
        assert_eq!(numeros(&s.aprovados), vec![1, 2, 3, 4, 5, 7, 8]);
        assert_eq!(s.culpados.len(), 1);
        assert_eq!(s.culpados[0].0.numero, 6);
        // 8 → [1..4] verde, [5..8] vermelho → [5,6] vermelho → [5] verde, [6] vermelho → [7,8].
        assert_eq!(s.testes, 7);
        // Cada teste depois do primeiro inclui o que já foi aprovado.
        assert_eq!(b.chamadas[3], vec![1, 2, 3, 4, 5, 6]);
        assert_eq!(b.chamadas[4], vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn conflito_sai_e_o_resto_segue() {
        let prs: Vec<Pr> = (1..=4).map(pr).collect();
        let mut b = falsa(&[], &[3]);
        let s = processar(&prs, Opcoes::default(), &mut b);
        assert_eq!(numeros(&s.aprovados), vec![1, 2, 4]);
        assert_eq!(s.conflitos[0].0.numero, 3);
        assert_eq!(s.testes, 2);
    }

    #[test]
    fn dois_culpados_no_mesmo_lote() {
        let prs: Vec<Pr> = (1..=6).map(pr).collect();
        let mut b = falsa(&[2, 5], &[]);
        let s = processar(
            &prs,
            Opcoes {
                tamanho_lote: 6,
                max_testes: 50,
            },
            &mut b,
        );
        assert_eq!(numeros(&s.aprovados), vec![1, 3, 4, 6]);
        let mut c: Vec<u64> = s.culpados.iter().map(|x| x.0.numero).collect();
        c.sort();
        assert_eq!(c, vec![2, 5]);
    }

    #[test]
    fn teto_de_testes_adia_o_resto() {
        let prs: Vec<Pr> = (1..=6).map(pr).collect();
        let mut b = falsa(&[1, 2, 3, 4, 5, 6], &[]);
        let s = processar(
            &prs,
            Opcoes {
                tamanho_lote: 6,
                max_testes: 3,
            },
            &mut b,
        );
        assert_eq!(s.testes, 3);
        assert!(s.aprovados.is_empty());
        assert_eq!(s.culpados.len() + s.adiados.len(), 6);
        assert!(!s.adiados.is_empty());
    }

    #[test]
    fn lotes_seguintes_contam_com_os_anteriores() {
        let prs: Vec<Pr> = (1..=4).map(pr).collect();
        let mut b = falsa(&[], &[]);
        let s = processar(
            &prs,
            Opcoes {
                tamanho_lote: 2,
                max_testes: 10,
            },
            &mut b,
        );
        assert_eq!(numeros(&s.aprovados), vec![1, 2, 3, 4]);
        assert_eq!(b.chamadas, vec![vec![1, 2], vec![1, 2, 3, 4]]);
    }
}
