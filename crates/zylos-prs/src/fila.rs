//! Fila de merge em lotes com divisão ao meio.
//!
//! O lote inteiro é testado em cima do master. Verde: todos entram, na ordem. Vermelho: o lote
//! é dividido ao meio e cada metade é testada em cima do que já foi aprovado, até sobrar o PR
//! que quebra. Esse volta para o autor com o motivo; os outros seguem.
//!
//! Trem vermelho com os nomes dos testes que falharam (54.12): primeiro, exatamente uma nova
//! tentativa só com esses testes. Passou: eram instáveis (vão para o registro) e o lote entra.
//! Falhou de novo: os mesmos testes rodam em cada prefixo (1º, 1º+2º, ...) e o primeiro prefixo
//! vermelho aponta o culpado; os anteriores entram e o resto segue sem ele.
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
    /// Vermelho, sabendo quais testes falharam (nomes completos, como o runner mostra).
    Falharam {
        motivo: String,
        testes: Vec<String>,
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

    /// Igual a [`Bancada::testar`], mas roda só os `testes` dados. Sem suporte, roda tudo.
    fn testar_so(&mut self, prefixo: &[Pr], lote: &[Pr], testes: &[String]) -> ResultadoTeste {
        let _ = testes;
        self.testar(prefixo, lote)
    }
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
    /// Testes que falharam e passaram na única nova tentativa (instáveis), sem repetição.
    pub instaveis: Vec<String>,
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
            ResultadoTeste::Falharam { testes, .. } => {
                trem_vermelho(lote, testes, op, bancada, s);
                return;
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

/// Conta um teste no orçamento; `false` quando ele já acabou.
fn gastar(op: Opcoes, s: &mut Saida) -> bool {
    if s.testes >= op.max_testes {
        return false;
    }
    s.testes += 1;
    true
}

/// 54.12: o lote ficou vermelho e a bancada disse quais testes falharam.
fn trem_vermelho(
    mut lote: Vec<Pr>,
    falhos: Vec<String>,
    op: Opcoes,
    bancada: &mut dyn Bancada,
    s: &mut Saida,
) {
    // Exatamente uma nova tentativa, só com os testes que falharam.
    if !gastar(op, s) {
        s.adiados.extend(lote);
        return;
    }
    let motivo = match bancada.testar_so(&s.aprovados, &lote, &falhos) {
        ResultadoTeste::Verde => {
            for t in falhos {
                if !s.instaveis.contains(&t) {
                    s.instaveis.push(t);
                }
            }
            s.aprovados.extend(lote);
            return;
        }
        ResultadoTeste::Falharam { motivo, .. } => motivo,
        // Um PR só (defeito 80): não há o que dividir.
        ResultadoTeste::Vermelho { motivo } if lote.len() == 1 => motivo,
        ResultadoTeste::Conflito { arquivos, .. } if lote.len() == 1 => {
            s.conflitos.extend(lote.pop().map(|pr| (pr, arquivos)));
            return;
        }
        // Sem os nomes (ou montagem diferente da primeira vez): volta para a divisão ao meio.
        ResultadoTeste::Vermelho { .. } | ResultadoTeste::Conflito { .. } => {
            let direita = lote.split_off(lote.len() / 2);
            resolver(lote, op, bancada, s);
            resolver(direita, op, bancada, s);
            return;
        }
    };
    // Falhou duas vezes: procura o primeiro prefixo vermelho.
    for k in 1..lote.len() {
        if !gastar(op, s) {
            // O orçamento acabou: o maior prefixo que já passou entra; o resto fica adiado.
            let resto = lote.split_off(k - 1);
            s.aprovados.extend(lote);
            s.adiados.extend(resto);
            return;
        }
        match bancada.testar_so(&s.aprovados, &lote[..k], &falhos) {
            ResultadoTeste::Verde => {}
            ResultadoTeste::Falharam { motivo: m, .. } | ResultadoTeste::Vermelho { motivo: m } => {
                let resto = lote.split_off(k);
                let culpado = lote.pop().expect("k >= 1");
                s.aprovados.extend(lote);
                s.culpados.push((culpado, m));
                resolver(resto, op, bancada, s);
                return;
            }
            // O prefixo já juntou no lote inteiro: conflito aqui é estranho; não arrisca.
            ResultadoTeste::Conflito { .. } => {
                s.adiados.extend(lote);
                return;
            }
        }
    }
    // Todos os prefixos sem o último passaram: o último é o culpado.
    let culpado = lote.pop().expect("lote com mais de um PR");
    s.aprovados.extend(lote);
    s.culpados.push((culpado, motivo));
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
        /// PR → teste que ele quebra (a bancada devolve os nomes).
        quebra_teste: Vec<(u64, &'static str)>,
        /// Teste instável: falha só no primeiro `testar`.
        instavel: Option<&'static str>,
        /// Chamadas de `testar_so`: (PRs no candidato, testes pedidos).
        so: Vec<(Vec<u64>, Vec<String>)>,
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
            let mut falhos: Vec<String> = self
                .quebra_teste
                .iter()
                .filter(|(n, _)| todos.contains(n))
                .map(|(_, t)| t.to_string())
                .collect();
            if let Some(t) = self.instavel.take() {
                falhos.push(t.into());
            }
            if falhos.is_empty() {
                ResultadoTeste::Verde
            } else {
                ResultadoTeste::Falharam {
                    motivo: format!("falharam: {}", falhos.join(", ")),
                    testes: falhos,
                }
            }
        }

        fn testar_so(&mut self, prefixo: &[Pr], lote: &[Pr], testes: &[String]) -> ResultadoTeste {
            let todos: Vec<u64> = prefixo.iter().chain(lote).map(|p| p.numero).collect();
            self.so.push((todos.clone(), testes.to_vec()));
            let falhos: Vec<String> = self
                .quebra_teste
                .iter()
                .filter(|(n, t)| todos.contains(n) && testes.iter().any(|x| x == t))
                .map(|(_, t)| t.to_string())
                .collect();
            if falhos.is_empty() {
                ResultadoTeste::Verde
            } else {
                ResultadoTeste::Falharam {
                    motivo: format!("falharam de novo: {}", falhos.join(", ")),
                    testes: falhos,
                }
            }
        }
    }

    fn falsa(quebrados: &[u64], conflitantes: &[u64]) -> Falsa {
        Falsa {
            quebrados: quebrados.iter().copied().collect(),
            conflitantes: conflitantes.iter().copied().collect(),
            chamadas: vec![],
            quebra_teste: vec![],
            instavel: None,
            so: vec![],
        }
    }

    fn numeros(v: &[Pr]) -> Vec<u64> {
        v.iter().map(|p| p.numero).collect()
    }

    /// F62.1: filas aleatórias (tamanho, lote, culpados e conflitos sorteados pela semente).
    /// Com teto folgado, todo PR sai em exatamente um lugar: culpados e conflitos são os
    /// sorteados e o resto entra na ordem. Falhou? Repita com o `ZYLOS_SEED` impresso.
    #[test]
    fn fila_sorteada_bate_com_a_semente() {
        zylos_relogio::semente::para_cada(200, |_, g| {
            let n = 1 + g.ate(12);
            let prs: Vec<Pr> = (1..=n).map(pr).collect();
            let (mut quebrados, mut conflitantes) = (vec![], vec![]);
            for p in &prs {
                match g.ate(10) {
                    0 => quebrados.push(p.numero),
                    1 => conflitantes.push(p.numero),
                    _ => {}
                }
            }
            let op = Opcoes {
                tamanho_lote: 1 + g.ate(6) as usize,
                max_testes: 10_000,
            };
            let s = processar(&prs, op, &mut falsa(&quebrados, &conflitantes));

            let mut culpados: Vec<u64> = s.culpados.iter().map(|(p, _)| p.numero).collect();
            let mut conflitos: Vec<u64> = s.conflitos.iter().map(|(p, _)| p.numero).collect();
            culpados.sort_unstable();
            conflitos.sort_unstable();
            assert_eq!(culpados, quebrados);
            assert_eq!(conflitos, conflitantes);
            assert!(s.adiados.is_empty());
            let esperado: Vec<u64> = (1..=n)
                .filter(|x| !quebrados.contains(x) && !conflitantes.contains(x))
                .collect();
            assert_eq!(numeros(&s.aprovados), esperado);
        });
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

    fn trem() -> Opcoes {
        Opcoes {
            tamanho_lote: 5,
            max_testes: 24,
        }
    }

    #[test]
    fn trem_vermelho_aponta_o_terceiro_e_os_outros_seguem() {
        let prs: Vec<Pr> = (1..=5).map(pr).collect();
        let mut b = falsa(&[], &[]);
        b.quebra_teste = vec![(3, "t_a")];
        let s = processar(&prs, trem(), &mut b);
        assert_eq!(s.culpados.len(), 1);
        assert_eq!(s.culpados[0].0.numero, 3);
        assert_eq!(numeros(&s.aprovados), vec![1, 2, 4, 5]);
        assert!(s.instaveis.is_empty());
        // Lote, nova tentativa, prefixos [1], [1,2], [1,2,3] e o resto [4,5] em cima de [1,2].
        assert_eq!(s.testes, 6);
        assert!(b.so.iter().all(|(_, t)| t == &vec!["t_a".to_string()]));
        assert_eq!(b.so[1].0, vec![1]);
        assert_eq!(b.so[3].0, vec![1, 2, 3]);
        assert_eq!(b.chamadas.last().unwrap(), &vec![1, 2, 4, 5]);
    }

    #[test]
    fn instavel_ganha_uma_nova_tentativa_e_vai_para_o_registro() {
        let prs: Vec<Pr> = (1..=3).map(pr).collect();
        let mut b = falsa(&[], &[]);
        b.instavel = Some("t_x");
        let s = processar(&prs, trem(), &mut b);
        assert_eq!(numeros(&s.aprovados), vec![1, 2, 3]);
        assert!(s.culpados.is_empty());
        assert_eq!(s.instaveis, vec!["t_x".to_string()]);
        assert_eq!(s.testes, 2);
        assert_eq!(b.so.len(), 1);
    }

    /// Defeito 80: com um PR só na fila, o teste instável também ganha a nova tentativa.
    #[test]
    fn um_pr_sozinho_tambem_ganha_a_nova_tentativa() {
        let mut b = falsa(&[], &[]);
        b.instavel = Some("t_x");
        let s = processar(&[pr(1)], trem(), &mut b);
        assert_eq!(numeros(&s.aprovados), vec![1]);
        assert_eq!(s.instaveis, vec!["t_x".to_string()]);
        let mut b = falsa(&[], &[]);
        b.quebra_teste = vec![(1, "t_z")];
        let s = processar(&[pr(1)], trem(), &mut b);
        assert!(s.aprovados.is_empty());
        assert_eq!((s.culpados[0].0.numero, s.testes), (1, 2));
    }

    #[test]
    fn culpado_e_o_ultimo_sem_testar_o_lote_de_novo() {
        let prs: Vec<Pr> = (1..=4).map(pr).collect();
        let mut b = falsa(&[], &[]);
        b.quebra_teste = vec![(4, "t_z")];
        let s = processar(&prs, trem(), &mut b);
        assert_eq!(numeros(&s.aprovados), vec![1, 2, 3]);
        assert_eq!(s.culpados[0].0.numero, 4);
        // Lote, nova tentativa e os prefixos [1], [1,2], [1,2,3].
        assert_eq!(s.testes, 5);
    }

    #[test]
    fn dois_culpados_no_trem() {
        let prs: Vec<Pr> = (1..=5).map(pr).collect();
        let mut b = falsa(&[], &[]);
        b.quebra_teste = vec![(2, "t_a"), (4, "t_b")];
        let s = processar(&prs, trem(), &mut b);
        assert_eq!(numeros(&s.aprovados), vec![1, 3, 5]);
        let c: Vec<u64> = s.culpados.iter().map(|x| x.0.numero).collect();
        assert_eq!(c, vec![2, 4]);
    }

    #[test]
    fn trem_vermelho_respeita_o_teto() {
        let prs: Vec<Pr> = (1..=5).map(pr).collect();
        let mut b = falsa(&[], &[]);
        b.quebra_teste = vec![(5, "t_a")];
        let s = processar(
            &prs,
            Opcoes {
                tamanho_lote: 5,
                max_testes: 4,
            },
            &mut b,
        );
        // Lote, nova tentativa, [1] e [1,2] verdes; o orçamento acaba antes de [1,2,3].
        assert_eq!(s.testes, 4);
        assert_eq!(numeros(&s.aprovados), vec![1, 2]);
        assert_eq!(numeros(&s.adiados), vec![3, 4, 5]);
    }
}
