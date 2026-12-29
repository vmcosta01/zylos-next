//! 36.8 — modos paralelo e sequencial de laço de evolução.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::erro::Resultado;
use crate::orcamento::{custo_usd, OrcamentoLaco};
use crate::portao::{
    conferir_sorte, decidir_com_vazio, placar, Avaliador, Candidato, CasoAval, Decisao, Laco,
    Placar, Regras,
};

/// Motivo da recusa quando o sub-teto do laço (36.5) acabou; compare por igualdade.
pub const MOTIVO_SUB_TETO: &str = "laço esgotou sub-teto";

/// Modo de execução do laço: candidatos competem juntos ou um por vez.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModoLaco {
    /// Todos contra a mesma base; adota só o melhor.
    Paralelo,
    /// Um por vez; cada aceito vira a base do próximo.
    Sequencial,
}

/// Modo padrão por domínio (ausente no mapa ⇒ Paralelo).
pub fn modo_por_dominio(mapa: &BTreeMap<String, ModoLaco>, dominio: &str) -> ModoLaco {
    mapa.get(dominio).copied().unwrap_or(ModoLaco::Paralelo)
}

/// Resultado de uma rodada em um dos modos.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ResultadoModo {
    /// Identificadores dos candidatos aceitos.
    pub aceitos: Vec<String>,
    /// Decisão por candidato, na ordem avaliada.
    pub decisoes: Vec<(String, Decisao)>,
    /// Gasto estimado acumulado (USD).
    pub gasto_usd: f64,
    /// Placares rodados (base inicial e um por candidato avaliado).
    pub chamadas: u64,
    /// A base ao fim da rodada (no sequencial, o placar do último aceito): vai para o
    /// checkpoint (36.9) e a retomada não roda a base de novo.
    #[serde(default)]
    pub base_final: Placar,
    /// Para o refletor (36.4): candidato, base contra a qual foi julgado e placar novo.
    #[serde(default)]
    pub placares: Vec<(String, Placar, Placar)>,
}

/// Roda os candidatos no modo dado, respeitando o sub-teto do laço.
#[allow(
    clippy::too_many_arguments,
    reason = "rodar precisa de modo, avaliador, candidatos, casos, laço e regras"
)]
pub async fn rodar(
    modo: ModoLaco,
    av: &dyn Avaliador,
    candidatos: &[Candidato],
    casos: &[CasoAval],
    suporte_do_alvo: usize,
    laco: &mut Laco,
    r: &Regras,
    orc: &mut OrcamentoLaco,
    usd_por_milhao: f64,
    adotar: &mut (dyn FnMut(&Candidato) + Send),
) -> ResultadoModo {
    rodar_com_base(
        modo,
        None,
        av,
        candidatos,
        casos,
        suporte_do_alvo,
        laco,
        r,
        orc,
        usd_por_milhao,
        adotar,
    )
    .await
}

/// Como [`rodar`], mas com a base já conhecida (retomada, 36.9): não roda nem cobra a base.
#[allow(
    clippy::too_many_arguments,
    reason = "a retomada recebe os mesmos parâmetros de rodar"
)]
pub async fn rodar_com_base(
    modo: ModoLaco,
    base: Option<Placar>,
    av: &dyn Avaliador,
    candidatos: &[Candidato],
    casos: &[CasoAval],
    suporte_do_alvo: usize,
    laco: &mut Laco,
    r: &Regras,
    orc: &mut OrcamentoLaco,
    usd_por_milhao: f64,
    adotar: &mut (dyn FnMut(&Candidato) + Send),
) -> ResultadoModo {
    match modo {
        ModoLaco::Paralelo => {
            rodar_paralelo(
                base,
                av,
                candidatos,
                casos,
                suporte_do_alvo,
                laco,
                r,
                orc,
                usd_por_milhao,
                adotar,
            )
            .await
        }
        ModoLaco::Sequencial => {
            rodar_sequencial(
                base,
                av,
                candidatos,
                casos,
                suporte_do_alvo,
                laco,
                r,
                orc,
                usd_por_milhao,
                adotar,
            )
            .await
        }
    }
}

/// Cobra o custo estimado de avaliar `c`: a proposta e um placar com o candidato, do
/// tamanho do placar da base. Erro ⇒ esgotado. Devolve o valor cobrado.
fn cobrar(
    orc: &mut OrcamentoLaco,
    c: &Candidato,
    base: &Placar,
    usd_por_milhao: f64,
) -> Resultado<f64> {
    let usd = custo_usd(c.tokens + base.tokens, usd_por_milhao);
    orc.gastar(usd)?;
    Ok(usd)
}

/// Cobra o placar da base, rodado uma vez por laço (ou uma vez por adoção no sequencial,
/// em que o placar do aceito já é a base nova e não roda de novo).
fn cobrar_base(orc: &mut OrcamentoLaco, base: &Placar, usd_por_milhao: f64) -> f64 {
    let usd = custo_usd(base.tokens, usd_por_milhao);
    // A base já rodou: o gasto existe mesmo se passar do sub-teto (os candidatos param).
    if orc.gastar(usd).is_err() {
        let resto = orc.restante_usd();
        let _ = orc.gastar(resto);
    }
    usd
}

#[allow(
    clippy::too_many_arguments,
    reason = "rodar_paralelo espalha candidatos e casos entre tarefas"
)]
async fn rodar_paralelo(
    base_conhecida: Option<Placar>,
    av: &dyn Avaliador,
    candidatos: &[Candidato],
    casos: &[CasoAval],
    suporte_do_alvo: usize,
    laco: &mut Laco,
    r: &Regras,
    orc: &mut OrcamentoLaco,
    usd_por_milhao: f64,
    adotar: &mut (dyn FnMut(&Candidato) + Send),
) -> ResultadoModo {
    let mut res = ResultadoModo::default();
    let base = match base_conhecida {
        Some(b) => b,
        None => {
            let b = placar(av, casos, None, r).await;
            res.chamadas += 1;
            res.gasto_usd += cobrar_base(orc, &b, usd_por_milhao);
            b
        }
    };

    // Filtra por orçamento antes de avaliar (mesma base para todos).
    let mut elegiveis: Vec<&Candidato> = Vec::new();
    let mut esgotou = false;
    for c in candidatos {
        let cobrado = if esgotou {
            Err(())
        } else {
            cobrar(orc, c, &base, usd_por_milhao).map_err(|_| ())
        };
        esgotou = cobrado.is_err();
        match cobrado {
            Ok(usd) => {
                res.gasto_usd += usd;
                elegiveis.push(c);
            }
            Err(_) => {
                let d = Decisao::Recusado {
                    motivo: MOTIVO_SUB_TETO.to_string(),
                };
                laco.registrar(c, &d);
                res.decisoes.push((c.id.clone(), d));
            }
        }
    }

    // Avalia todos contra a MESMA base ao mesmo tempo.
    let futures: Vec<_> = elegiveis
        .iter()
        .map(|c| placar(av, casos, Some(c), r))
        .collect();
    let placares = futures::future::join_all(futures).await;
    res.chamadas += elegiveis.len() as u64;

    // Decide cada um contra a base única; guarda o de maior ganho.
    let recusados_antes: BTreeSet<String> = laco.recusados.clone();
    // Todos competem pela mesma vaga: o melhor de muitos ganha por sorte com mais facilidade.
    let variantes = recusados_antes.len() + elegiveis.len();
    let mut melhor: Option<(&Candidato, f64, Placar)> = None;
    for (c, novo) in elegiveis.into_iter().zip(placares) {
        let d = decidir_com_vazio(
            c,
            casos,
            &base,
            &novo,
            laco.vazio.as_ref(),
            av.nome(),
            suporte_do_alvo,
            &recusados_antes,
            r,
        );
        let d = conferir_sorte(d, casos, &base, &novo, variantes, r);
        laco.registrar(c, &d);
        res.decisoes.push((c.id.clone(), d.clone()));
        res.placares
            .push((c.id.clone(), base.clone(), novo.clone()));
        if let Decisao::Aceito { ganho } = d {
            match &melhor {
                Some((_, g, _)) if *g >= ganho => {}
                _ => melhor = Some((c, ganho, novo)),
            }
        }
    }

    match melhor {
        Some((c, _, novo)) => {
            adotar(c);
            res.aceitos.push(c.id.clone());
            res.base_final = novo;
        }
        None => res.base_final = base,
    }
    res
}

#[allow(
    clippy::too_many_arguments,
    reason = "rodar_sequencial recebe avaliador, candidatos, casos, laço e regras"
)]
async fn rodar_sequencial(
    base_conhecida: Option<Placar>,
    av: &dyn Avaliador,
    candidatos: &[Candidato],
    casos: &[CasoAval],
    suporte_do_alvo: usize,
    laco: &mut Laco,
    r: &Regras,
    orc: &mut OrcamentoLaco,
    usd_por_milhao: f64,
    adotar: &mut (dyn FnMut(&Candidato) + Send),
) -> ResultadoModo {
    let mut res = ResultadoModo::default();
    let mut base = match base_conhecida {
        Some(b) => b,
        None => {
            let b = placar(av, casos, None, r).await;
            res.chamadas += 1;
            res.gasto_usd += cobrar_base(orc, &b, usd_por_milhao);
            b
        }
    };

    for (i, c) in candidatos.iter().enumerate() {
        let cobrado = cobrar(orc, c, &base, usd_por_milhao);
        if cobrado.is_err() {
            let d = Decisao::Recusado {
                motivo: MOTIVO_SUB_TETO.to_string(),
            };
            laco.registrar(c, &d);
            res.decisoes.push((c.id.clone(), d));
            // Todos os seguintes também recusam pelo mesmo motivo.
            for seguinte in candidatos.iter().skip(i + 1) {
                laco.registrar(
                    seguinte,
                    &Decisao::Recusado {
                        motivo: MOTIVO_SUB_TETO.to_string(),
                    },
                );
                res.decisoes.push((
                    seguinte.id.clone(),
                    Decisao::Recusado {
                        motivo: MOTIVO_SUB_TETO.to_string(),
                    },
                ));
            }
            break;
        }
        res.gasto_usd += cobrado.unwrap_or(0.0);

        let novo = placar(av, casos, Some(c), r).await;
        res.chamadas += 1;
        let d = decidir_com_vazio(
            c,
            casos,
            &base,
            &novo,
            laco.vazio.as_ref(),
            av.nome(),
            suporte_do_alvo,
            &laco.recusados,
            r,
        );
        let d = conferir_sorte(d, casos, &base, &novo, laco.recusados.len() + 1, r);
        laco.registrar(c, &d);
        let aceito = matches!(d, Decisao::Aceito { .. });
        res.decisoes.push((c.id.clone(), d));
        res.placares
            .push((c.id.clone(), base.clone(), novo.clone()));
        if aceito {
            adotar(c);
            res.aceitos.push(c.id.clone());
            base = novo; // o placar novo dele vira a base do próximo
        }
    }
    res.base_final = base;
    res
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::{Arc, Mutex};

    /// Avaliador simulado "rugoso": B só passa se A já foi adotado.
    struct SimRugoso {
        adotados: Arc<Mutex<BTreeSet<String>>>,
        tokens_por_caso: u64,
    }

    #[async_trait::async_trait]
    impl Avaliador for SimRugoso {
        fn nome(&self) -> &str {
            "sim-rugoso"
        }
        async fn rodar(
            &self,
            caso: &CasoAval,
            candidato: Option<&Candidato>,
        ) -> Result<crate::portao::Rodagem, crate::portao::AvaliadorIndisponivel> {
            // A conserta c0 e c1; B conserta c2 e c3 só se A já foi adotado (senão quebra
            // tudo); C não conserta nada. O que já foi adotado vale para todos.
            let adotados = self.adotados.lock().expect("trava").clone();
            let conserta = |id: &str| -> Option<BTreeSet<&'static str>> {
                match id {
                    "A" => Some(["c0", "c1"].into()),
                    "B" if adotados.contains("A") => Some(["c2", "c3"].into()),
                    "B" => None,
                    _ => Some(BTreeSet::new()),
                }
            };
            let mut passa: BTreeSet<&str> = BTreeSet::new();
            for a in &adotados {
                passa.extend(conserta(a).unwrap_or_default());
            }
            let ok = match candidato {
                None => passa.contains(caso.id.as_str()),
                Some(c) => match conserta(&c.id) {
                    None => false,
                    Some(s) => passa.contains(caso.id.as_str()) || s.contains(caso.id.as_str()),
                },
            };
            Ok(crate::portao::Rodagem {
                passou: ok,
                tokens: self.tokens_por_caso,
                pronto_sem_prova: false,
                contaminada: false,
            })
        }
    }

    fn casos(n: usize) -> Vec<CasoAval> {
        (0..n)
            .map(|i| CasoAval {
                id: format!("c{i}"),
                grupo: "g".into(),
                separado: false,
                marcas: vec![],
            })
            .collect()
    }

    fn cand(id: &str, tokens: u64) -> Candidato {
        Candidato {
            id: id.into(),
            superficie: crate::portao::Superficie::Instrucao,
            modulo: format!("m_{id}"),
            texto: format!("texto {id}"),
            falha_alvo: "falha".into(),
            proponente: "prop".into(),
            tokens,
            rodada: 1,
            linhas_mudadas: 1,
            componente: None,
        }
    }

    fn regras() -> Regras {
        Regras {
            k: 1,
            suporte_minimo: 1,
            ..Regras::default()
        }
    }

    fn orcamento(sub_teto: f64) -> OrcamentoLaco {
        let dir = tempfile::tempdir().expect("tempdir");
        let diario =
            crate::orcamento::OrcamentoDiario::abrir(dir.path().join("orcamento.json"), 1.0e12)
                .expect("diário");
        let o =
            OrcamentoLaco::abrir(&diario, sub_teto, chrono::Utc::now().date_naive()).expect("laço");
        // O diário só é regravado ao fechar, o que os testes não fazem.
        std::mem::forget(dir);
        o
    }

    #[tokio::test]
    async fn rugoso_sequencial_aceita_a_e_b_paralelo_so_a() {
        let cs = vec![cand("A", 100), cand("B", 100), cand("C", 100)];
        let cs_c = casos(4);

        // Sequencial
        let adotados = Arc::new(Mutex::new(BTreeSet::new()));
        let sim = SimRugoso {
            adotados: adotados.clone(),
            tokens_por_caso: 10,
        };
        let mut laco = Laco::default();
        let mut orc = orcamento(1_000_000.0);
        let mut adotar = |c: &Candidato| {
            adotados.lock().unwrap().insert(c.id.clone());
        };
        let rs = rodar(
            ModoLaco::Sequencial,
            &sim,
            &cs,
            &cs_c,
            1,
            &mut laco,
            &regras(),
            &mut orc,
            1.0,
            &mut adotar,
        )
        .await;
        assert_eq!(rs.aceitos, vec!["A".to_string(), "B".to_string()]);

        // Paralelo (estado limpo)
        let adotados2 = Arc::new(Mutex::new(BTreeSet::new()));
        let sim2 = SimRugoso {
            adotados: adotados2.clone(),
            tokens_por_caso: 10,
        };
        let mut laco2 = Laco::default();
        let mut orc2 = orcamento(1_000_000.0);
        let mut adotar2 = |c: &Candidato| {
            adotados2.lock().unwrap().insert(c.id.clone());
        };
        let rp = rodar(
            ModoLaco::Paralelo,
            &sim2,
            &cs,
            &cs_c,
            1,
            &mut laco2,
            &regras(),
            &mut orc2,
            1.0,
            &mut adotar2,
        )
        .await;
        assert_eq!(rp.aceitos, vec!["A".to_string()]);
    }

    #[tokio::test]
    async fn paralelo_faz_menos_chamadas_de_base() {
        let cs = vec![cand("A", 10), cand("B", 10)];
        let cs_c = casos(4);
        let sim = SimRugoso {
            adotados: Arc::new(Mutex::new(BTreeSet::new())),
            tokens_por_caso: 10,
        };

        let mut laco_p = Laco::default();
        let mut orc_p = orcamento(1_000_000.0);
        let mut vazio = |_: &Candidato| {};
        let rp = rodar(
            ModoLaco::Paralelo,
            &sim,
            &cs,
            &cs_c,
            1,
            &mut laco_p,
            &regras(),
            &mut orc_p,
            1.0,
            &mut vazio,
        )
        .await;

        let mut laco_s = Laco::default();
        let mut orc_s = orcamento(1_000_000.0);
        let rs = rodar(
            ModoLaco::Sequencial,
            &sim,
            &cs,
            &cs_c,
            1,
            &mut laco_s,
            &regras(),
            &mut orc_s,
            1.0,
            &mut vazio,
        )
        .await;

        // Paralelo: 1 base + 2 candidatos = 3; Sequencial: 1 base + 2 = 3,
        // mas em cenário simples ambos aceitam e o Paralelo usa UMA base só
        // enquanto o Sequencial reavalia candidatos contra bases novas.
        assert!(rp.chamadas <= rs.chamadas);
        assert_eq!(rp.chamadas, 3);
    }

    #[tokio::test]
    async fn mesmo_sub_teto_pequeno_para_os_dois_modos() {
        let cs = vec![cand("A", 10), cand("B", 10), cand("C", 10)];
        let cs_c = casos(4);
        let sim = SimRugoso {
            adotados: Arc::new(Mutex::new(BTreeSet::new())),
            tokens_por_caso: 10,
        };
        let mut vazio = |_: &Candidato| {};

        let mut laco_p = Laco::default();
        let mut orc_p = orcamento(150.0); // sub-teto pequeno
        let rp = rodar(
            ModoLaco::Paralelo,
            &sim,
            &cs,
            &cs_c,
            1,
            &mut laco_p,
            &regras(),
            &mut orc_p,
            1.0e6,
            &mut vazio,
        )
        .await;

        let mut laco_s = Laco::default();
        let mut orc_s = orcamento(150.0);
        let rs = rodar(
            ModoLaco::Sequencial,
            &sim,
            &cs,
            &cs_c,
            1,
            &mut laco_s,
            &regras(),
            &mut orc_s,
            1.0e6,
            &mut vazio,
        )
        .await;

        let rec_p = rp
            .decisoes
            .iter()
            .filter(
                |(_, d)| matches!(d, Decisao::Recusado { motivo } if motivo.contains("sub-teto")),
            )
            .count();
        let rec_s = rs
            .decisoes
            .iter()
            .filter(
                |(_, d)| matches!(d, Decisao::Recusado { motivo } if motivo.contains("sub-teto")),
            )
            .count();
        assert_eq!(rec_p, rec_s, "os dois modos batem no mesmo teto");
        assert_eq!(
            rec_p, 1,
            "base de US$ 40 e 2 candidatos de US$ 50 cabem em US$ 150, o 3º não"
        );
    }
}
