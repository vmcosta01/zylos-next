//! Régua do teste duro de compactação (F57.7): um arquivo gerado com semente fixa traz valores
//! que aparecem uma vez só; o modelo lê, o arquivo é apagado, a conversa é compactada e então
//! se pergunta o valor de algumas chaves. Nota por igualdade exata, em duas pontas: sem a
//! mudança e com ela. A mudança só liga se a ponta "com" acertar pelo menos tanto quanto a
//! "sem". Aqui ficam só as contas; o exemplo `21_compactacao_dura` roda o agente.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

/// Sem 0/O/1/I, para o modelo não confundir letras com números.
const ALFABETO: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

/// Um registro do arquivo: `chave` (ex.: "r037") e `valor` único de 10 caracteres.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Registro {
    pub chave: String,
    pub valor: String,
}

/// O resultado de uma execução de uma ponta.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Rodada {
    pub ponta: Ponta,
    pub tarefa: u64,
    pub compactou: bool,
    pub acertos: u32,
    pub perguntas: u32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Ponta {
    Sem,
    Com,
}

/// Placar de uma ponta: só contam rodadas que compactaram (sem compactação a rodada não
/// testa nada); `invalidas` conta as outras.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Placar {
    pub rodadas: u32,
    pub invalidas: u32,
    pub acertos: u32,
    pub perguntas: u32,
}

impl Placar {
    pub fn taxa(&self) -> f64 {
        if self.perguntas == 0 {
            return 0.0;
        }
        f64::from(self.acertos) / f64::from(self.perguntas)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Decisao {
    Liga { motivo: String },
    NaoLiga { motivo: String },
    Invalido { motivo: String },
}

fn splitmix64(estado: &mut u64) -> u64 {
    *estado = estado.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *estado;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

fn gerar_valor(estado: &mut u64) -> String {
    (0..10)
        .map(|_| ALFABETO[(splitmix64(estado) % 32) as usize] as char)
        .collect()
}

/// `n` registros com chaves "r000".."r{n-1}" (n ≤ 1000) e valores distintos, sempre os
/// mesmos para a mesma semente.
pub fn gerar(semente: u64, n: usize) -> Vec<Registro> {
    assert!(n <= 1000, "no máximo 1000 registros");
    let mut estado = semente;
    let mut vistos = BTreeSet::new();
    let mut registros = Vec::with_capacity(n);
    for i in 0..n {
        let mut valor = gerar_valor(&mut estado);
        while !vistos.insert(valor.clone()) {
            valor = gerar_valor(&mut estado);
        }
        registros.push(Registro {
            chave: format!("r{i:03}"),
            valor,
        });
    }
    registros
}

/// O texto do arquivo: cabeçalho e uma linha `registro r037: valor=K7Q2XW9PAB` por registro.
pub fn texto_arquivo(semente: u64, registros: &[Registro]) -> String {
    let mut texto = format!(
        "dados da semente {semente} ({} registros)\n",
        registros.len()
    );
    for r in registros {
        texto.push_str(&format!("registro {}: valor={}\n", r.chave, r.valor));
    }
    texto
}

/// `k` registros distintos para perguntar, escolhidos pela semente, em ordem de chave.
pub fn perguntas(semente: u64, registros: &[Registro], k: usize) -> Vec<&Registro> {
    assert!(k <= registros.len(), "mais perguntas que registros");
    // Outra sequência do mesmo gerador, para não coincidir com a dos valores.
    let mut estado = !semente;
    let mut escolhidos = BTreeSet::new();
    while escolhidos.len() < k {
        escolhidos.insert((splitmix64(&mut estado) % registros.len() as u64) as usize);
    }
    escolhidos.into_iter().map(|i| &registros[i]).collect()
}

/// Um bool por registro perguntado: `true` só se a resposta traz exatamente `chave=valor`
/// (sem espaços, `*` e `` ` ``; `:` vale como `=`; chave sem diferenciar maiúsculas, valor exato).
pub fn corrigir(resposta: &str, perguntados: &[&Registro]) -> Vec<bool> {
    let limpo: String = resposta
        .chars()
        .filter(|c| !matches!(c, ' ' | '*' | '`'))
        .map(|c| if c == ':' { '=' } else { c })
        .collect();
    perguntados
        .iter()
        .map(|r| {
            limpo
                .match_indices(&format!("={}", r.valor))
                .any(|(i, _)| limpo[..i].to_lowercase().ends_with(&r.chave.to_lowercase()))
        })
        .collect()
}

pub fn placar(rodadas: &[Rodada], ponta: Ponta) -> Placar {
    let mut p = Placar::default();
    for r in rodadas.iter().filter(|r| r.ponta == ponta) {
        if !r.compactou {
            p.invalidas += 1;
            continue;
        }
        p.rodadas += 1;
        p.acertos += r.acertos;
        p.perguntas += r.perguntas;
    }
    p
}

fn tarefas_validas(rodadas: &[Rodada], ponta: Ponta) -> BTreeSet<u64> {
    rodadas
        .iter()
        .filter(|r| r.ponta == ponta && r.compactou)
        .map(|r| r.tarefa)
        .collect()
}

/// Liga só se as duas pontas têm rodadas válidas das mesmas tarefas e a "com" acertou pelo
/// menos tanto quanto a "sem".
pub fn decidir(rodadas: &[Rodada]) -> Decisao {
    let sem = placar(rodadas, Ponta::Sem);
    let com = placar(rodadas, Ponta::Com);
    if sem.rodadas == 0 || com.rodadas == 0 {
        return Decisao::Invalido {
            motivo: "uma das pontas não tem rodada que compactou".into(),
        };
    }
    let t_sem = tarefas_validas(rodadas, Ponta::Sem);
    let t_com = tarefas_validas(rodadas, Ponta::Com);
    let sem_par: Vec<String> = t_sem
        .symmetric_difference(&t_com)
        .map(u64::to_string)
        .collect();
    if !sem_par.is_empty() {
        return Decisao::Invalido {
            motivo: format!(
                "tarefas com rodada válida numa ponta só: {}",
                sem_par.join(", ")
            ),
        };
    }
    let motivo = format!(
        "com acertou {} de {}, sem acertou {} de {}",
        com.acertos, com.perguntas, sem.acertos, sem.perguntas
    );
    if com.acertos >= sem.acertos {
        Decisao::Liga { motivo }
    } else {
        Decisao::NaoLiga { motivo }
    }
}

/// sha256 (hex minúsculo) do plano gravado antes de rodar; vai em cada linha de resultado.
pub fn hash_plano(texto: &str) -> String {
    format!("{:x}", Sha256::digest(texto.as_bytes()))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn rodada(ponta: Ponta, tarefa: u64, compactou: bool, acertos: u32) -> Rodada {
        Rodada {
            ponta,
            tarefa,
            compactou,
            acertos,
            perguntas: 36,
        }
    }

    #[test]
    fn gerar_e_deterministico_com_valores_distintos() {
        let a = gerar(7, 200);
        assert_eq!(a, gerar(7, 200));
        assert_ne!(a, gerar(8, 200));
        let distintos: BTreeSet<&str> = a.iter().map(|r| r.valor.as_str()).collect();
        assert_eq!(distintos.len(), 200);
        assert!(a
            .iter()
            .all(|r| r.valor.len() == 10 && r.valor.bytes().all(|b| ALFABETO.contains(&b))));
        assert_eq!(
            (a[0].chave.as_str(), a[199].chave.as_str()),
            ("r000", "r199")
        );
    }

    #[test]
    fn cada_valor_aparece_uma_vez_no_arquivo() {
        let regs = gerar(42, 300);
        let texto = texto_arquivo(42, &regs);
        assert!(regs.iter().all(|r| texto.matches(&r.valor).count() == 1));
    }

    #[test]
    fn perguntas_sao_distintas_e_em_ordem() {
        let regs = gerar(3, 120);
        let p = perguntas(3, &regs, 3);
        assert_eq!(p.len(), 3);
        assert!(p.windows(2).all(|w| w[0].chave < w[1].chave));
        assert_eq!(p, perguntas(3, &regs, 3));
    }

    #[test]
    fn corrige_por_igualdade_exata() {
        let r = Registro {
            chave: "r001".into(),
            valor: "AAAAAAAAAB".into(),
        };
        let p = [&r];
        assert_eq!(corrigir("r001=AAAAAAAAAB", &p), [true]);
        assert_eq!(corrigir("**r001**: AAAAAAAAAB", &p), [true]);
        assert_eq!(corrigir("R001=AAAAAAAAAB", &p), [true]);
        assert_eq!(corrigir("r001=AAAAAAAAAC", &p), [false]);
        assert_eq!(corrigir("r001=aaaaaaaaab", &p), [false]);
        // O valor certo atribuído a outra chave não conta.
        assert_eq!(corrigir("r002=AAAAAAAAAB", &p), [false]);
    }

    #[test]
    fn decide_pelas_pontas() {
        let liga = [
            rodada(Ponta::Com, 1, true, 30),
            rodada(Ponta::Sem, 1, true, 26),
        ];
        assert!(matches!(decidir(&liga), Decisao::Liga { .. }));
        let nao = [
            rodada(Ponta::Com, 1, true, 2),
            rodada(Ponta::Sem, 1, true, 26),
        ];
        assert_eq!(
            decidir(&nao),
            Decisao::NaoLiga {
                motivo: "com acertou 2 de 36, sem acertou 26 de 36".into()
            }
        );
    }

    #[test]
    fn rodada_sem_compactar_ou_sem_par_invalida() {
        let sem_compactar = [
            rodada(Ponta::Com, 1, false, 36),
            rodada(Ponta::Sem, 1, true, 26),
        ];
        assert!(matches!(decidir(&sem_compactar), Decisao::Invalido { .. }));
        let sem_par = [
            rodada(Ponta::Com, 1, true, 30),
            rodada(Ponta::Sem, 1, true, 26),
            rodada(Ponta::Sem, 2, true, 26),
        ];
        assert_eq!(
            decidir(&sem_par),
            Decisao::Invalido {
                motivo: "tarefas com rodada válida numa ponta só: 2".into()
            }
        );
    }
}
