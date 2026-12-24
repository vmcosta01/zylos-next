//! Decisão de permissão num lugar só: a política, o veredito da governança, os ganchos e o
//! raio de explosão do comando dizem a mesma coisa, e `juntar` decide quem vence.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Permissao {
    /// Nenhuma regra casou: não é permissão, é ausência de regra.
    SemRegra,
    /// Uma regra casou e permite.
    Permitida { regra: String },
    /// Alguém pediu aprovação; os motivos de todos, sem repetir.
    Perguntar { motivos: Vec<String> },
    /// Alguém barrou; o motivo do primeiro que barrou.
    Negada { motivo: String },
}

impl Permissao {
    pub fn libera(&self) -> bool {
        matches!(self, Permissao::Permitida { .. })
    }

    pub fn codigo_saida(&self) -> i32 {
        match self {
            Permissao::Permitida { .. } => 0,
            Permissao::Negada { .. } => 2,
            Permissao::Perguntar { .. } => 3,
            Permissao::SemRegra => 4,
        }
    }
}

/// Negada vence (a primeira), depois Perguntar (motivos de todos, sem repetir),
/// depois Permitida (a primeira); sem partes, ou só SemRegra, é SemRegra.
pub fn juntar(partes: impl IntoIterator<Item = Permissao>) -> Permissao {
    let mut negada: Option<String> = None;
    let mut motivos: Vec<String> = Vec::new();
    let mut perguntar = false;
    let mut permitida: Option<String> = None;
    for parte in partes {
        match parte {
            Permissao::Negada { motivo } => {
                if negada.is_none() {
                    negada = Some(motivo);
                }
            }
            Permissao::Perguntar { motivos: novas } => {
                perguntar = true;
                for m in novas {
                    if !motivos.contains(&m) {
                        motivos.push(m);
                    }
                }
            }
            Permissao::Permitida { regra } => {
                if permitida.is_none() {
                    permitida = Some(regra);
                }
            }
            Permissao::SemRegra => {}
        }
    }
    if let Some(motivo) = negada {
        return Permissao::Negada { motivo };
    }
    if perguntar {
        // Pedido sem motivo continua sendo um pedido.
        if motivos.is_empty() {
            motivos.push("aprovação pedida sem motivo".to_string());
        }
        return Permissao::Perguntar { motivos };
    }
    if let Some(regra) = permitida {
        return Permissao::Permitida { regra };
    }
    Permissao::SemRegra
}

/// `None` é SemRegra: nenhuma regra casou. `Permitir` vira Permitida com o nome da
/// regra; `Negar` vira Negada; `Perguntar` vira Perguntar com o motivo da regra.
pub fn de_politica(d: Option<&zylos_pensar::politicas::Decisao>) -> Permissao {
    let Some(d) = d else {
        return Permissao::SemRegra;
    };
    use zylos_pensar::politicas::Efeito;
    let motivo = || {
        d.regra
            .motivo
            .clone()
            .unwrap_or_else(|| d.regra.ferramenta.clone())
    };
    match d.efeito {
        Efeito::Permitir => Permissao::Permitida {
            regra: d.regra.ferramenta.clone(),
        },
        Efeito::Negar => Permissao::Negada { motivo: motivo() },
        Efeito::Perguntar => Permissao::Perguntar {
            motivos: vec![motivo()],
        },
    }
}

/// Liberar é "nada contra", não permissão: vira SemRegra. Só ExigirAprovacao e
/// Bloquear dizem algo.
pub fn de_veredito(v: &crate::governanca::Veredito) -> Permissao {
    use crate::governanca::Veredito;
    match v {
        Veredito::Liberar => Permissao::SemRegra,
        Veredito::ExigirAprovacao { motivos } => Permissao::Perguntar {
            motivos: motivos.clone(),
        },
        Veredito::Bloquear { motivo } => Permissao::Negada {
            motivo: motivo.clone(),
        },
    }
}

/// Gancho nunca dá Permitida: só aperta. Bloqueio vira Negada com o prefixo
/// `gancho:`; pedidos de aprovação viram Perguntar.
pub fn de_ganchos(r: &zylos_ganchos::Resultado) -> Permissao {
    if let Some(m) = &r.bloquear {
        return Permissao::Negada {
            motivo: format!("{} {m}", crate::ganchos::PREFIXO_BLOQUEIO),
        };
    }
    if r.pedir_aprovacao.is_empty() {
        return Permissao::SemRegra;
    }
    Permissao::Perguntar {
        motivos: r.pedir_aprovacao.clone(),
    }
}

/// Seguro e Baixo são SemRegra: nada contra. Confirmar pede aprovação com os
/// motivos dos achados de confirmar; Catastrofico nega.
pub fn de_risco(a: &zylos_risco_comando::Avaliacao) -> Permissao {
    use zylos_risco_comando::RaioDeExplosao as R;
    match a.nivel {
        R::Seguro | R::Baixo => Permissao::SemRegra,
        R::Confirmar => Permissao::Perguntar {
            motivos: a
                .achados
                .iter()
                .filter(|x| x.nivel == R::Confirmar)
                .map(|x| match &x.alvo {
                    Some(alvo) => format!("comando de risco: {} ({alvo})", x.motivo),
                    None => format!("comando de risco: {}", x.motivo),
                })
                .collect(),
        },
        R::Catastrofico => Permissao::Negada {
            motivo: a.explicacao().trim_end().to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::governanca::Veredito;

    fn permitida(regra: &str) -> Permissao {
        Permissao::Permitida {
            regra: regra.to_string(),
        }
    }

    fn negada(motivo: &str) -> Permissao {
        Permissao::Negada {
            motivo: motivo.to_string(),
        }
    }

    fn perguntar(motivos: &[&str]) -> Permissao {
        Permissao::Perguntar {
            motivos: motivos.iter().map(|m| m.to_string()).collect(),
        }
    }

    #[test]
    fn juntar_sem_partes_e_sem_regra() {
        assert_eq!(juntar([]), Permissao::SemRegra);
        assert_eq!(
            juntar([Permissao::SemRegra, Permissao::SemRegra]),
            Permissao::SemRegra
        );
    }

    #[test]
    fn juntar_tabela_de_duas_partes() {
        // Ordem: Negada > Perguntar > Permitida > SemRegra. A primeira Negada e a
        // primeira Permitida vencem; Perguntar junta os motivos sem repetir.
        let casos: Vec<(Permissao, Permissao, Permissao)> = vec![
            (negada("a"), negada("b"), negada("a")),
            (negada("a"), perguntar(&["x"]), negada("a")),
            (negada("a"), permitida("r"), negada("a")),
            (negada("a"), Permissao::SemRegra, negada("a")),
            (perguntar(&["x"]), negada("b"), negada("b")),
            (
                perguntar(&["x"]),
                perguntar(&["y", "x"]),
                perguntar(&["x", "y"]),
            ),
            (perguntar(&["x"]), permitida("r"), perguntar(&["x"])),
            (perguntar(&["x"]), Permissao::SemRegra, perguntar(&["x"])),
            (permitida("r"), negada("b"), negada("b")),
            (permitida("r"), perguntar(&["x"]), perguntar(&["x"])),
            (permitida("r"), permitida("s"), permitida("r")),
            (permitida("r"), Permissao::SemRegra, permitida("r")),
            (Permissao::SemRegra, negada("b"), negada("b")),
            (Permissao::SemRegra, perguntar(&["x"]), perguntar(&["x"])),
            (Permissao::SemRegra, permitida("r"), permitida("r")),
            (
                Permissao::SemRegra,
                Permissao::SemRegra,
                Permissao::SemRegra,
            ),
        ];
        for (a, b, esperado) in casos {
            assert_eq!(juntar([a, b]), esperado);
        }
    }

    #[test]
    fn libera_so_permitida_e_codigo_saida() {
        let casos = [
            (permitida("r"), true, 0),
            (negada("m"), false, 2),
            (perguntar(&["m"]), false, 3),
            (Permissao::SemRegra, false, 4),
        ];
        for (p, libera, codigo) in casos {
            assert_eq!(p.libera(), libera);
            assert_eq!(p.codigo_saida(), codigo);
        }
    }

    #[test]
    fn de_veredito_liberar_nao_e_permissao() {
        assert_eq!(de_veredito(&Veredito::Liberar), Permissao::SemRegra);
        assert_eq!(
            de_veredito(&Veredito::ExigirAprovacao {
                motivos: vec!["m".to_string()],
            }),
            perguntar(&["m"])
        );
        assert_eq!(
            de_veredito(&Veredito::Bloquear {
                motivo: "m".to_string(),
            }),
            negada("m")
        );
    }

    #[test]
    fn de_ganchos_nunca_permitida() {
        let mut r = zylos_ganchos::Resultado::default();
        assert_eq!(de_ganchos(&r), Permissao::SemRegra);
        r.pedir_aprovacao.push("m".to_string());
        assert_eq!(de_ganchos(&r), perguntar(&["m"]));
        r.bloquear = Some("barrou".to_string());
        assert_eq!(de_ganchos(&r), negada("gancho: barrou"));
    }
}

#[cfg(test)]
mod tests_combinar {
    use crate::governanca::{Decisao, Veredito};
    use zylos_ganchos::Resultado;

    fn decisao(v: Veredito) -> Decisao {
        Decisao {
            veredito: v,
            achados: Vec::new(),
            risco: None,
        }
    }

    #[test]
    fn combinar_veredito_por_resultado() {
        // Esperados escritos à mão: bloqueio da governança vence; gancho só aperta.
        let casos: Vec<(Decisao, Resultado, Decisao)> = vec![
            (
                decisao(Veredito::Liberar),
                Resultado::default(),
                decisao(Veredito::Liberar),
            ),
            (
                decisao(Veredito::Liberar),
                Resultado {
                    bloquear: Some("barrou".to_string()),
                    ..Resultado::default()
                },
                decisao(Veredito::Bloquear {
                    motivo: "gancho: barrou".to_string(),
                }),
            ),
            (
                decisao(Veredito::Liberar),
                Resultado {
                    pedir_aprovacao: vec!["m".to_string()],
                    ..Resultado::default()
                },
                decisao(Veredito::ExigirAprovacao {
                    motivos: vec!["m".to_string()],
                }),
            ),
            (
                decisao(Veredito::ExigirAprovacao {
                    motivos: vec!["a".to_string()],
                }),
                Resultado {
                    pedir_aprovacao: vec!["b".to_string()],
                    ..Resultado::default()
                },
                decisao(Veredito::ExigirAprovacao {
                    motivos: vec!["a".to_string(), "b".to_string()],
                }),
            ),
            (
                decisao(Veredito::ExigirAprovacao {
                    motivos: vec!["a".to_string()],
                }),
                Resultado {
                    bloquear: Some("barrou".to_string()),
                    ..Resultado::default()
                },
                decisao(Veredito::Bloquear {
                    motivo: "gancho: barrou".to_string(),
                }),
            ),
            (
                decisao(Veredito::Bloquear {
                    motivo: "da governanca".to_string(),
                }),
                Resultado {
                    bloquear: Some("barrou".to_string()),
                    pedir_aprovacao: vec!["b".to_string()],
                    ..Resultado::default()
                },
                decisao(Veredito::Bloquear {
                    motivo: "da governanca".to_string(),
                }),
            ),
        ];
        for (d, r, esperado) in casos {
            assert_eq!(crate::ganchos::combinar(d, &r).veredito, esperado.veredito);
        }
    }
}
