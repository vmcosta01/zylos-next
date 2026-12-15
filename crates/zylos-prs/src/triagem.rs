//! Triagem dos PRs abertos (48.5): o que cada PR precisa agora, na ordem de prioridade, e um
//! resumo curto para o aviso diário.

use crate::ciclo::Config;
use crate::estado::Estado;
use crate::forja::Forja;
use crate::modelo::{Check, EstadoCheck, Pr};
use serde::Serialize;

/// O que o PR precisa. A ordem das variantes é a prioridade (CI vermelho primeiro).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Precisa {
    CiVermelho,
    Conflito,
    RevisaoPendente,
    EsperandoSim,
    CiRodando,
    ProntoParaFila,
    Rascunho,
}

impl Precisa {
    fn nome(self) -> &'static str {
        match self {
            Precisa::CiVermelho => "CI vermelho",
            Precisa::Conflito => "Conflito",
            Precisa::RevisaoPendente => "Revisão pendente",
            Precisa::EsperandoSim => "Esperando o sim",
            Precisa::CiRodando => "CI rodando",
            Precisa::ProntoParaFila => "Pronto para a fila",
            Precisa::Rascunho => "Rascunho",
        }
    }
}

/// O que se sabe de um PR aberto para classificá-lo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Situacao {
    pub pr: Pr,
    pub checks: Vec<Check>,
    pub conflito: bool,
    pub revisao_pendente: bool,
    pub tem_sim: bool,
}

/// Máximo de PRs listados por bloco do resumo.
const POR_BLOCO: usize = 5;

/// Classifica um PR. Check cancelado não é falha.
pub fn classificar(s: &Situacao) -> Precisa {
    let algum = |e: &[EstadoCheck]| s.checks.iter().any(|c| e.contains(&c.estado));
    if s.pr.rascunho {
        Precisa::Rascunho
    } else if algum(&[EstadoCheck::Vermelho, EstadoCheck::TempoEsgotado]) {
        Precisa::CiVermelho
    } else if s.conflito {
        Precisa::Conflito
    } else if algum(&[EstadoCheck::Rodando]) {
        Precisa::CiRodando
    } else if s.revisao_pendente {
        Precisa::RevisaoPendente
    } else if !s.tem_sim {
        Precisa::EsperandoSim
    } else {
        Precisa::ProntoParaFila
    }
}

/// Por prioridade e, dentro dela, do PR mais antigo para o mais novo.
pub fn ordenar(v: Vec<Situacao>) -> Vec<(Precisa, Situacao)> {
    let mut itens: Vec<(Precisa, Situacao)> = v.into_iter().map(|s| (classificar(&s), s)).collect();
    itens.sort_by(|(pa, a), (pb, b)| {
        pa.cmp(pb)
            .then_with(|| a.pr.criado_em.cmp(&b.pr.criado_em))
            .then(a.pr.numero.cmp(&b.pr.numero))
    });
    itens
}

/// Texto curto para o Telegram (espera `itens` vindos de [`ordenar`]): total e um bloco por tipo não vazio, até 5 PRs por bloco.
pub fn resumo(itens: &[(Precisa, Situacao)], dia: &str) -> String {
    let mut linhas = vec![format!("PRs abertos em {dia}: {}", itens.len())];
    let mut resto = itens;
    while let Some((tipo, _)) = resto.first() {
        let tipo = *tipo;
        let bloco: Vec<&Situacao> = resto
            .iter()
            .take_while(|(p, _)| *p == tipo)
            .map(|(_, s)| s)
            .collect();
        resto = &resto[bloco.len()..];
        let mut prs: Vec<String> = bloco
            .iter()
            .take(POR_BLOCO)
            .map(|s| format!("#{} {}", s.pr.numero, s.pr.titulo))
            .collect();
        if bloco.len() > POR_BLOCO {
            prs.push(format!("e mais {}", bloco.len() - POR_BLOCO));
        }
        linhas.push(format!(
            "{} ({}): {}",
            tipo.nome(),
            bloco.len(),
            prs.join(", ")
        ));
    }
    linhas.join("\n")
}

/// Junta o que a forja e o estado sabem de cada PR. PR cujo CI não deu para ler entra sem checks.
pub async fn montar(forja: &dyn Forja, prs: &[Pr], estado: &Estado, cfg: &Config) -> Vec<Situacao> {
    let mut v = Vec::with_capacity(prs.len());
    for pr in prs {
        let checks = forja.checks(&pr.sha).await.unwrap_or_default();
        let conflito = matches!(forja.conflito(pr.numero).await, Ok(Some(true)));
        let revisao = cfg.revisao_codigo.is_some();
        v.push(situacao(pr, checks, conflito, estado, revisao));
    }
    v
}

/// Situação de um PR. Revisão pendente: há revisão configurada e nenhum registro liberado para
/// o commit atual; o sim só vale para o commit atual.
fn situacao(
    pr: &Pr,
    checks: Vec<Check>,
    conflito: bool,
    estado: &Estado,
    revisao_configurada: bool,
) -> Situacao {
    let liberado = estado
        .revisoes
        .values()
        .any(|r| r.numero == pr.numero && r.sha == pr.sha && r.liberado);
    Situacao {
        checks: crate::modelo::mais_recentes(checks),
        conflito,
        revisao_pendente: revisao_configurada && !liberado,
        tem_sim: estado.sims.get(&pr.numero).is_some_and(|s| s.sha == pr.sha),
        pr: pr.clone(),
    }
}

/// Chave do aviso diário no estado: um resumo por dia.
pub fn chave_do_dia(dia: &str) -> String {
    format!("triagem:{dia}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pr(numero: u64, titulo: &str, criado: &str) -> Pr {
        Pr {
            numero,
            titulo: titulo.into(),
            ramo: format!("r{numero}"),
            base: "master".into(),
            sha: format!("s{numero}"),
            autor: "zylos-bot".into(),
            rascunho: false,
            de_fork: false,
            criado_em: criado.into(),
        }
    }

    fn check(estado: EstadoCheck) -> Check {
        Check {
            id: 1,
            nome: "test".into(),
            estado,
            execucao: None,
        }
    }

    fn situacao(p: Pr) -> Situacao {
        Situacao {
            pr: p,
            checks: vec![check(EstadoCheck::Verde)],
            conflito: false,
            revisao_pendente: false,
            tem_sim: true,
        }
    }

    fn seis_prs() -> Vec<Situacao> {
        let mut rascunho = situacao(pr(1, "rascunho", "2026-12-01"));
        rascunho.pr.rascunho = true;
        let pronto = situacao(pr(2, "pronto", "2026-12-02"));
        let mut cancelado = situacao(pr(3, "cancelado", "2026-12-03"));
        cancelado.checks = vec![check(EstadoCheck::Cancelado)];
        cancelado.tem_sim = false;
        let mut rodando = situacao(pr(4, "rodando", "2026-12-04"));
        rodando.checks = vec![check(EstadoCheck::Rodando)];
        let mut conflito = situacao(pr(5, "conflito", "2026-12-05"));
        conflito.conflito = true;
        let mut vermelho = situacao(pr(6, "vermelho", "2026-12-06"));
        vermelho.checks = vec![check(EstadoCheck::Verde), check(EstadoCheck::TempoEsgotado)];
        let mut revisao = situacao(pr(7, "revisão", "2026-12-07"));
        revisao.revisao_pendente = true;
        vec![
            rascunho, pronto, cancelado, rodando, conflito, vermelho, revisao,
        ]
    }

    #[test]
    fn ordem_e_resumo_dos_prs_de_exemplo() {
        let itens = ordenar(seis_prs());
        let ordem: Vec<(Precisa, u64)> = itens.iter().map(|(p, s)| (*p, s.pr.numero)).collect();
        assert_eq!(
            ordem,
            vec![
                (Precisa::CiVermelho, 6),
                (Precisa::Conflito, 5),
                (Precisa::RevisaoPendente, 7),
                (Precisa::EsperandoSim, 3),
                (Precisa::CiRodando, 4),
                (Precisa::ProntoParaFila, 2),
                (Precisa::Rascunho, 1),
            ]
        );
        assert_eq!(
            resumo(&itens, "2026-12-14"),
            "PRs abertos em 2026-12-14: 7\n\
             CI vermelho (1): #6 vermelho\n\
             Conflito (1): #5 conflito\n\
             Revisão pendente (1): #7 revisão\n\
             Esperando o sim (1): #3 cancelado\n\
             CI rodando (1): #4 rodando\n\
             Pronto para a fila (1): #2 pronto\n\
             Rascunho (1): #1 rascunho"
        );
    }

    #[test]
    fn mesmo_tipo_vai_do_mais_antigo_ao_mais_novo_e_corta_em_cinco() {
        let v: Vec<Situacao> = (1..=8)
            .rev()
            .map(|n| situacao(pr(n, &format!("t{n}"), &format!("2026-12-0{n}"))))
            .collect();
        assert_eq!(
            resumo(&ordenar(v), "d"),
            "PRs abertos em d: 8\nPronto para a fila (8): #1 t1, #2 t2, #3 t3, #4 t4, #5 t5, e mais 3"
        );
    }

    #[test]
    fn sim_e_revisao_valem_so_para_o_commit_atual() {
        let p = pr(9, "t", "d");
        let mut e = Estado::default();
        e.sims.insert(
            9,
            crate::estado::Sim {
                numero: 9,
                sha: "commit-antigo".into(),
                canal: "cli".into(),
                quando: String::new(),
            },
        );
        let s = super::situacao(&p, vec![], false, &e, true);
        assert!(!s.tem_sim);
        assert!(s.revisao_pendente);
        assert!(!super::situacao(&p, vec![], false, &e, false).revisao_pendente);
        e.sims.get_mut(&9).expect("sim").sha = p.sha.clone();
        assert!(super::situacao(&p, vec![], false, &e, true).tem_sim);
    }

    #[test]
    fn chave_do_resumo_diario_nao_repete_no_mesmo_dia() {
        let mut e = Estado::default();
        assert!(e.avisar_uma_vez(chave_do_dia("2026-12-14")));
        assert!(!e.avisar_uma_vez(chave_do_dia("2026-12-14")));
        assert!(e.avisar_uma_vez(chave_do_dia("2026-12-15")));
    }
}
