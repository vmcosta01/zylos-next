//! Verificação por execução: cada caso só pede ajuda, numa pasta temporária vazia, com
//! ambiente limpo e tempo limite. Nada que mude estado roda aqui.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::emitter::GeneratedSkill;
use crate::parser::{parece_ajuda, rodar_ajuda};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TestResult {
    pub caso: String,
    pub passou: bool,
    pub detalhe: String,
}

pub fn verify_skill(skill: &GeneratedSkill) -> Vec<TestResult> {
    skill
        .tests
        .iter()
        .map(|t| {
            let (passou, detalhe) = match rodar_ajuda(&t.binario, &t.args, Duration::from_secs(10))
            {
                None => (
                    false,
                    format!("`{}` não rodou (não existe ou travou)", t.binario),
                ),
                Some((codigo, texto)) => {
                    if !parece_ajuda(codigo, &texto) {
                        (false, format!("saída {codigo} não parece ajuda"))
                    } else if let Some(p) = &t.deve_conter {
                        let ok = texto.to_lowercase().contains(&p.to_lowercase());
                        (
                            ok,
                            if ok {
                                "ok".into()
                            } else {
                                format!("a ajuda não cita `{p}`")
                            },
                        )
                    } else {
                        (true, "ok".into())
                    }
                }
            };
            TestResult {
                caso: t.nome.clone(),
                passou,
                detalhe,
            }
        })
        .collect()
}
