//! Taxa de sucesso de cada versão de cada skill (F40.9).
//!
//! A versão de uma skill é o hash do conteúdo da pasta (`zylos_ferramentas::skills::versao`);
//! `skills.ler` e `skills.copiar` a devolvem e o laço grava em `detalhe["skill"]` do passo.
//! O [`Placar`] soma as execuções terminadas por versão e marca a skill que piorou depois de
//! uma mudança. A lista sai em ordem de uso: reparar primeiro as que absorvem mais chamadas.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Utc};
use serde_json::{json, Value};

use crate::{EstadoExecucao, Execucao, TipoPasso};

/// Execuções mínimas em cada versão para comparar.
pub const MIN_EXECUCOES: u32 = 5;
/// Queda (em pontos percentuais) que marca "piorou".
pub const QUEDA_PP: f64 = 10.0;

/// (nome, versão) das skills que a execução usou, sem repetir, em ordem de nome e versão.
/// Ignora passos que não são de ferramenta, com erro ou sem `skill.nome`/`skill.versao`.
pub fn usadas(e: &Execucao) -> Vec<(String, String)> {
    let mut v = BTreeSet::new();
    for p in &e.passos {
        if p.tipo != TipoPasso::Ferramenta || p.detalhe["erro"].as_bool() == Some(true) {
            continue;
        }
        let s = &p.detalhe["skill"];
        if let (Some(n), Some(ver)) = (s["nome"].as_str(), s["versao"].as_str()) {
            v.insert((n.to_string(), ver.to_string()));
        }
    }
    v.into_iter().collect()
}

/// Números de uma versão de uma skill.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct Versao {
    pub versao: String,
    pub execucoes: u32,
    pub concluidas: u32,
    /// Quando apareceu pela primeira vez (a execução mais antiga que a usou).
    pub primeira: Option<DateTime<Utc>>,
}

impl Versao {
    /// Concluídas sobre terminadas, em %, com 1 casa; `None` sem execuções.
    pub fn taxa_pct(&self) -> Option<f64> {
        (self.execucoes > 0).then(|| {
            (f64::from(self.concluidas) * 1000.0 / f64::from(self.execucoes)).round() / 10.0
        })
    }
}

/// Soma das execuções por skill e versão.
#[derive(Debug, Clone, Default)]
pub struct Placar {
    skills: BTreeMap<String, BTreeMap<String, Versao>>,
}

impl Placar {
    /// Soma uma execução terminada (concluída ou que falhou); os outros estados não contam.
    pub fn somar(&mut self, e: &Execucao) {
        let concluida = match e.estado {
            EstadoExecucao::Concluida => true,
            EstadoExecucao::Falhou => false,
            _ => return,
        };
        for (nome, versao) in usadas(e) {
            let v = self
                .skills
                .entry(nome)
                .or_default()
                .entry(versao.clone())
                .or_insert_with(|| Versao {
                    versao,
                    ..Default::default()
                });
            v.execucoes += 1;
            if concluida {
                v.concluidas += 1;
            }
            v.primeira = Some(v.primeira.map_or(e.criada_em, |p| p.min(e.criada_em)));
        }
    }

    /// Skills em ordem de uso (empate por nome), no máximo `limite`, cada uma com as versões
    /// em ordem de aparição e `piorou`: a versão mais recente e a anterior têm pelo menos
    /// [`MIN_EXECUCOES`] e a taxa caiu mais de [`QUEDA_PP`] pontos.
    pub fn json(&self, limite: usize) -> Value {
        let mut lista: Vec<(u32, &String, Vec<&Versao>)> = self
            .skills
            .iter()
            .map(|(nome, vs)| {
                let mut vs: Vec<&Versao> = vs.values().collect();
                vs.sort_by(|a, b| a.primeira.cmp(&b.primeira).then(a.versao.cmp(&b.versao)));
                (vs.iter().map(|v| v.execucoes).sum(), nome, vs)
            })
            .collect();
        // O BTreeMap já deu a ordem por nome; a ordenação é estável.
        lista.sort_by_key(|x| std::cmp::Reverse(x.0));
        lista.truncate(limite);
        Value::Array(
            lista
                .into_iter()
                .map(|(total, nome, vs)| {
                    let piorou = match vs.as_slice() {
                        [.., a, b] if a.execucoes >= MIN_EXECUCOES && b.execucoes >= MIN_EXECUCOES => {
                            matches!((a.taxa_pct(), b.taxa_pct()), (Some(ta), Some(tb)) if tb < ta - QUEDA_PP)
                        }
                        _ => false,
                    };
                    json!({
                        "nome": nome,
                        "execucoes": total,
                        "versoes": vs.iter().map(|v| json!({
                            "versao": v.versao,
                            "execucoes": v.execucoes,
                            "concluidas": v.concluidas,
                            "taxa_pct": v.taxa_pct(),
                            "primeira": v.primeira,
                        })).collect::<Vec<_>>(),
                        "piorou": piorou,
                    })
                })
                .collect(),
        )
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::PedidoExecucao;
    use chrono::Duration;

    fn exec(usos: &[(&str, &str, bool)], estado: EstadoExecucao, dia: i64) -> Execucao {
        let mut e = Execucao::nova(PedidoExecucao {
            bot: "b".into(),
            sistema: String::new(),
            tarefa: "t".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        });
        for (n, v, erro) in usos {
            let i = e.novo_passo(
                TipoPasso::Ferramenta,
                json!({"nome": "skills.ler", "erro": erro, "skill": {"nome": n, "versao": v}}),
            );
            e.fechar_passo(i);
        }
        e.estado = estado;
        e.criada_em = DateTime::<Utc>::UNIX_EPOCH + Duration::days(dia);
        e
    }

    /// `n` execuções de `sk@v`, as `ok` primeiras concluídas.
    fn somar(p: &mut Placar, v: &str, n: u32, ok: u32, dia: i64) {
        for i in 0..n {
            let s = if i < ok {
                EstadoExecucao::Concluida
            } else {
                EstadoExecucao::Falhou
            };
            p.somar(&exec(&[("sk", v, false)], s, dia));
        }
    }

    #[test]
    fn usadas_ignora_erro_sem_versao_outros_tipos_e_nao_repete() {
        let mut e = exec(
            &[("a", "1", false), ("a", "1", false), ("b", "2", true)],
            EstadoExecucao::Concluida,
            0,
        );
        for d in [
            json!({"skill": {"nome": "c"}}),
            json!({"skill": {"nome": 1, "versao": "1"}}),
            json!({"nome": "x.ler"}),
        ] {
            let i = e.novo_passo(TipoPasso::Ferramenta, d);
            e.fechar_passo(i);
        }
        let i = e.novo_passo(
            TipoPasso::Pensamento,
            json!({"skill": {"nome": "d", "versao": "1"}}),
        );
        e.fechar_passo(i);
        assert_eq!(usadas(&e), vec![("a".to_string(), "1".to_string())]);
    }

    #[test]
    fn so_terminadas_e_taxa() {
        let mut p = Placar::default();
        p.somar(&exec(&[("sk", "1", false)], EstadoExecucao::Rodando, 0));
        p.somar(&exec(&[("sk", "1", false)], EstadoExecucao::Cancelada, 0));
        somar(&mut p, "1", 3, 1, 0);
        let j = p.json(10);
        assert_eq!(j[0]["execucoes"], 3);
        assert_eq!(j[0]["versoes"][0]["taxa_pct"], 33.3);
        assert_eq!(Versao::default().taxa_pct(), None);
        let mut p = Placar::default();
        somar(&mut p, "1", 2, 0, 0);
        assert_eq!(p.json(1)[0]["versoes"][0]["taxa_pct"], 0.0);
    }

    #[test]
    fn ordem_por_uso_e_limite() {
        let mut p = Placar::default();
        for (n, k) in [("b", 3), ("a", 5), ("c", 5)] {
            for _ in 0..k {
                p.somar(&exec(&[(n, "1", false)], EstadoExecucao::Concluida, 0));
            }
        }
        let j = p.json(10);
        let nomes: Vec<&str> = j
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["nome"].as_str().unwrap())
            .collect();
        assert_eq!(nomes, ["a", "c", "b"]);
        assert_eq!(p.json(2).as_array().unwrap().len(), 2);
    }

    #[test]
    fn piorou_so_com_queda_e_amostra() {
        let mut p = Placar::default();
        somar(&mut p, "v1", 10, 8, 0);
        somar(&mut p, "v2", 6, 3, 1);
        assert_eq!(p.json(1)[0]["piorou"], true);

        let mut p = Placar::default();
        somar(&mut p, "v1", 10, 8, 0);
        somar(&mut p, "v2", 4, 0, 1);
        assert_eq!(p.json(1)[0]["piorou"], false, "v2 com pouca amostra");

        let mut p = Placar::default();
        somar(&mut p, "v1", 10, 8, 0);
        somar(&mut p, "v2", 6, 5, 1);
        assert_eq!(p.json(1)[0]["piorou"], false, "melhorou");
    }

    #[test]
    fn versoes_em_ordem_de_aparicao() {
        let mut p = Placar::default();
        somar(&mut p, "zz-nova", 1, 1, 60);
        somar(&mut p, "aa-antiga", 1, 1, 1);
        let j = p.json(1);
        assert_eq!(j[0]["versoes"][0]["versao"], "aa-antiga");
        assert_eq!(j[0]["versoes"][1]["versao"], "zz-nova");
    }
}
