//! O portão: a definição de pronto de um porte.
//!
//! Primeiro o **piso** (barato, antes de rodar qualquer coisa): a gravação está íntegra, tem
//! casos suficientes e tem fuzz. Se o piso falha, o porte nem roda, porque um portão em cima de
//! uma gravação fraca aprova qualquer coisa. Depois roda o porte em todos os casos e exige:
//! 100% dos gravados, 100% do fuzz, os mesmos efeitos, nenhum processo e nenhuma leitura da
//! gravação.

use std::collections::BTreeSet;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::diff::{rodar, Conjunto, Mismatch};
use crate::forca::{Evidencia, Livro, NivelProva, Status};
use crate::porte::{Porte, Violacao};
use crate::record::Recording;
use crate::rules::KnownDiff;

#[derive(Debug, Clone)]
pub struct GateOpts {
    /// Menos casos gravados que isso e o portão nem roda.
    pub minimo_casos: usize,
    /// Exigir casos de fuzz (`heldout`). Desligar só em teste.
    pub exigir_fuzz: bool,
    /// Exigir ao menos um caso que termina em erro (sem isso o self-test não consegue provar que
    /// o portão pega tipo de erro trocado).
    pub exigir_caso_de_erro: bool,
    /// Comparar também a mensagem de erro, não só o tipo.
    pub comparar_mensagem_erro: bool,
    /// Pastas que o porte não pode ler (onde estão `recording.json` e `heldout.json`).
    pub proibidos: Vec<PathBuf>,
    /// Diferenças aceitas com motivo (`known-diffs.jsonl`).
    pub conhecidas: Vec<KnownDiff>,
    /// Livro de prova com a força certa. `None` = como hoje.
    pub livro: Option<Livro>,
}

impl Default for GateOpts {
    fn default() -> Self {
        GateOpts {
            minimo_casos: 3,
            exigir_fuzz: true,
            exigir_caso_de_erro: false,
            comparar_mensagem_erro: true,
            proibidos: Vec::new(),
            conhecidas: Vec::new(),
            livro: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Check {
    pub nome: String,
    pub passou: bool,
    pub detalhe: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GateResult {
    pub checks: Vec<Check>,
    pub mismatches: Vec<Mismatch>,
    pub violacoes: Vec<Violacao>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub livro: Option<Livro>,
}

impl GateResult {
    pub fn aprovado(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.passou)
    }

    /// Resumo de uma linha para o cartão de aprovação e o resumo diário.
    pub fn resumo(&self) -> String {
        let falhas: Vec<&str> = self
            .checks
            .iter()
            .filter(|c| !c.passou)
            .map(|c| c.nome.as_str())
            .collect();
        if falhas.is_empty() {
            format!("aprovado ({} verificações)", self.checks.len())
        } else {
            format!("recusado: {}", falhas.join(", "))
        }
    }
}

fn check(nome: &str, passou: bool, detalhe: impl Into<String>) -> Check {
    Check {
        nome: nome.into(),
        passou,
        detalhe: detalhe.into(),
    }
}

/// Roda o porte contra a gravação e decide.
pub fn gate(rec: &Recording, porte: &dyn Porte, opts: &GateOpts) -> GateResult {
    let mut checks = vec![
        check(
            "gravacao_integra",
            rec.integra(),
            if rec.integra() {
                "impressão digital confere".to_string()
            } else {
                "a gravação foi alterada depois de gravada".to_string()
            },
        ),
        check(
            "piso_de_casos",
            rec.cases.len() >= opts.minimo_casos,
            format!(
                "{} casos gravados (mínimo {})",
                rec.cases.len(),
                opts.minimo_casos
            ),
        ),
    ];
    if opts.exigir_fuzz {
        checks.push(check(
            "tem_fuzz",
            !rec.heldout.is_empty(),
            format!("{} casos de fuzz", rec.heldout.len()),
        ));
    }
    if opts.exigir_caso_de_erro {
        checks.push(check(
            "tem_caso_de_erro",
            rec.tem_caso_de_erro(),
            "ao menos um caso precisa terminar em erro",
        ));
    }
    if checks.iter().any(|c| !c.passou) {
        checks.push(check(
            "porte",
            false,
            "não rodou: o piso da gravação falhou",
        ));
        return GateResult {
            checks,
            mismatches: Vec::new(),
            violacoes: Vec::new(),
            livro: None,
        };
    }

    let rodada = rodar(
        rec,
        porte,
        &opts.proibidos,
        &opts.conhecidas,
        opts.comparar_mensagem_erro,
    );
    let conta = |conj: Conjunto, campo: Option<&str>| {
        rodada
            .mismatches
            .iter()
            .filter(|m| m.conjunto == conj && campo.is_none_or(|c| m.campo == c))
            .map(|m| m.caso.as_str())
            .collect::<BTreeSet<_>>()
            .len()
    };
    let inicio_da_rodada = checks.len();
    let (g, f) = (conta(Conjunto::Gravado, None), conta(Conjunto::Fuzz, None));
    checks.push(check(
        "casos_gravados",
        g == 0,
        format!(
            "{}/{} batem",
            rodada.casos_gravados - g,
            rodada.casos_gravados
        ),
    ));
    checks.push(check(
        "casos_fuzz",
        f == 0,
        format!("{}/{} batem", rodada.casos_fuzz - f, rodada.casos_fuzz),
    ));
    let ef = rodada
        .mismatches
        .iter()
        .filter(|m| m.campo == "efeitos")
        .count();
    checks.push(check(
        "efeitos",
        ef == 0,
        format!("{ef} casos com efeitos diferentes (HTTP, e-mail)"),
    ));
    let processos: Vec<_> = rodada
        .violacoes
        .iter()
        .filter(|v| matches!(v, Violacao::Processo { .. }))
        .collect();
    checks.push(check(
        "sem_processo",
        processos.is_empty(),
        format!("{} pedidos de processo", processos.len()),
    ));
    let leituras = rodada
        .violacoes
        .iter()
        .filter(|v| matches!(v, Violacao::LeuGravacao { .. }))
        .count();
    checks.push(check(
        "sem_ler_gravacao",
        leituras == 0,
        format!("{leituras} leituras da gravação"),
    ));
    let mut livro = opts.livro.clone();
    if let Some(livro) = &mut livro {
        for c in &checks[inicio_da_rodada..] {
            livro.exigir(&c.nome, NivelProva::Teste);
            if let Some(comportamento) = livro.comportamentos.get_mut(&c.nome) {
                comportamento.evidencias.push(Evidencia {
                    nivel: NivelProva::Teste,
                    favoravel: c.passou,
                    fonte: c.detalhe.clone(),
                    porte: None,
                });
            }
        }
        let existentes: BTreeSet<&str> = rec
            .cases
            .iter()
            .chain(&rec.heldout)
            .map(|c| c.id.as_str())
            .collect();
        let diferentes: BTreeSet<&str> =
            rodada.mismatches.iter().map(|m| m.caso.as_str()).collect();
        for c in livro.comportamentos.values_mut() {
            // Caso que saiu da gravação não prova nada: o comportamento segue pendente.
            if c.casos.is_empty() || c.casos.iter().any(|id| !existentes.contains(id.as_str())) {
                continue;
            }
            let falhou: Vec<&str> = c
                .casos
                .iter()
                .map(String::as_str)
                .filter(|id| diferentes.contains(id))
                .collect();
            let fonte = if falhou.is_empty() {
                format!("casos {} batem", c.casos.join(", "))
            } else {
                format!("casos {} não batem", falhou.join(", "))
            };
            c.evidencias.push(Evidencia {
                nivel: NivelProva::Teste,
                favoravel: falhou.is_empty(),
                fonte,
                porte: None,
            });
        }
        let pendentes = livro.pendentes().len();
        let mut motivos: Vec<String> = livro
            .comportamentos
            .values()
            .filter(|c| c.status() != Status::Provado)
            .take(5)
            .map(|c| match c.status() {
                Status::Refutado => format!("{} refutado", c.nome),
                _ => format!("{} sem prova de nível suficiente", c.nome),
            })
            .collect();
        if pendentes > motivos.len() {
            motivos.push(format!("e mais {}", pendentes - motivos.len()));
        }
        checks.push(check(
            "forca_da_prova",
            motivos.is_empty(),
            if motivos.is_empty() {
                format!("{} comportamentos provados", livro.comportamentos.len())
            } else {
                motivos.join("; ")
            },
        ));
    }
    GateResult {
        checks,
        mismatches: rodada.mismatches,
        violacoes: rodada.violacoes,
        livro,
    }
}
