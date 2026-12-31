//! 36.1 — Seleção cega de candidatos: anonimização determinística dos ids
//! e avaliação sem viés de autoria.

use crate::portao::{avaliar, decidir, Avaliador, Candidato, CasoAval, Decisao, Laco, Regras};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fmt;
use std::ops::Deref;

/// Identificador anônimo e determinístico de um candidato no pool cego.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct IdAnonimo(pub String);

impl fmt::Display for IdAnonimo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Deref for IdAnonimo {
    type Target = str;
    fn deref(&self) -> &str {
        &self.0
    }
}

/// Semente determinística: SHA-256 de `tarefa|rodada|superficie`.
pub fn semente(tarefa: &str, rodada: u32, superficie: &str) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(tarefa.as_bytes());
    h.update(b"|");
    h.update(rodada.to_string().as_bytes());
    h.update(b"|");
    h.update(superficie.as_bytes());
    h.finalize().into()
}

fn sha256_hex(dados: &[&[u8]]) -> String {
    let mut h = Sha256::new();
    for parte in dados {
        h.update(parte);
    }
    hex::encode(h.finalize())
}

/// Monta o pool anônimo: remove quem é igual à base, gera ids cegos e ordena.
pub fn anonimizar(
    candidatos: &[Candidato],
    base_texto: Option<&str>,
    semente: &[u8; 32],
) -> Vec<(IdAnonimo, Candidato)> {
    // A mesma edição proposta duas vezes é um candidato só (ids anônimos únicos).
    let mut vistas = std::collections::BTreeSet::new();
    let mut pool: Vec<(IdAnonimo, Candidato)> = candidatos
        .iter()
        .filter(|c| match base_texto {
            Some(base) => c.texto.trim() != base.trim(),
            None => true,
        })
        .filter(|c| vistas.insert(portao_chave(c)))
        .map(|c| {
            let hex_id = sha256_hex(&[semente.as_slice(), portao_chave(c).as_bytes()]);
            let id_anon = IdAnonimo(format!("c-{}", &hex_id[..12]));
            let copia = Candidato {
                id: id_anon.0.clone(),
                superficie: c.superficie,
                modulo: c.modulo.clone(),
                texto: c.texto.clone(),
                falha_alvo: c.falha_alvo.clone(),
                proponente: "cego".to_string(),
                tokens: c.tokens,
                rodada: c.rodada,
                linhas_mudadas: c.linhas_mudadas,
                componente: c.componente.clone(),
            };
            (id_anon, copia)
        })
        .collect();
    // ordem embaralhada e determinística pelo id anônimo
    pool.sort_by(|a, b| a.0.cmp(&b.0));
    pool
}

/// Acesso à chave de identidade do `portao` (superficie:modulo:hash).
fn portao_chave(c: &Candidato) -> String {
    crate::portao::chave(c)
}

/// Modo de seleção: avaliação aberta (ids reais) ou cega (ids anônimos).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModoSelecao {
    /// Avalia os candidatos originais, sem anonimização.
    Aberto,
    /// Avalia cópias anônimas; só reabre o mapeamento depois de decidir.
    Cego,
}

/// Resultado da seleção: vencedor (id ORIGINAL) e decisões por id original.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Escolha {
    /// Id original do candidato aceito com maior ganho, se houver.
    pub vencedor: Option<String>,
    /// Decisão de cada candidato, pelo id original.
    pub decisoes: Vec<(String, Decisao)>,
}

/// Avalia e decide entre os candidatos, no modo indicado.
#[allow(
    clippy::too_many_arguments,
    reason = "selecionar recebe candidatos, casos, laço, regras e base"
)]
pub async fn selecionar(
    av: &dyn Avaliador,
    candidatos: &[Candidato],
    base_texto: Option<&str>,
    casos: &[CasoAval],
    suporte_do_alvo: usize,
    laco: &Laco,
    r: &Regras,
    modo: ModoSelecao,
    semente: &[u8; 32],
) -> Escolha {
    let mut decisoes: Vec<(String, Decisao)> = Vec::new();
    let mut melhor: Option<(f64, String)> = None; // (ganho, id original)

    match modo {
        ModoSelecao::Aberto => {
            for c in candidatos {
                let d = avaliar(av, c, casos, suporte_do_alvo, laco, r)
                    .await
                    .map(|(dec, _, _)| dec)
                    .unwrap_or_else(|e| Decisao::Recusado { motivo: e });
                if let Decisao::Aceito { ganho } = &d {
                    if melhor.as_ref().is_none_or(|(g, _)| *ganho > *g) {
                        melhor = Some((*ganho, c.id.clone()));
                    }
                }
                decisoes.push((c.id.clone(), d));
            }
        }
        ModoSelecao::Cego => {
            let pool = anonimizar(candidatos, base_texto, semente);
            // chave da edição -> primeiro original com ela; só consultado depois de decidir.
            let mut mapa: std::collections::BTreeMap<String, &Candidato> =
                std::collections::BTreeMap::new();
            for c in candidatos {
                mapa.entry(portao_chave(c)).or_insert(c);
            }
            let original_de = |copia: &Candidato| mapa.get(&portao_chave(copia)).copied();
            let mut melhor_anon: Option<(f64, IdAnonimo)> = None;
            let mut feitas: Vec<(IdAnonimo, Decisao)> = Vec::new();
            for (id_anon, copia) in &pool {
                let (dec_cega, base, novo) =
                    match avaliar(av, copia, casos, suporte_do_alvo, laco, r).await {
                        Ok(x) => x,
                        Err(e) => {
                            feitas.push((id_anon.clone(), Decisao::Recusado { motivo: e }));
                            continue;
                        }
                    };
                // Reabre a autoria só agora: "juiz == proponente" usa o proponente real.
                let dec = match (original_de(copia), &dec_cega) {
                    (Some(orig), Decisao::Aceito { .. }) => decidir(
                        orig,
                        casos,
                        &base,
                        &novo,
                        av.nome(),
                        suporte_do_alvo,
                        &laco.recusados,
                        r,
                    ),
                    _ => dec_cega,
                };
                if let Decisao::Aceito { ganho } = &dec {
                    let troca = match &melhor_anon {
                        None => true,
                        Some((g, id)) => *ganho > *g || (*ganho == *g && id_anon < id),
                    };
                    if troca {
                        melhor_anon = Some((*ganho, id_anon.clone()));
                    }
                }
                feitas.push((id_anon.clone(), dec));
            }
            let revelar = |id: &IdAnonimo| {
                pool.iter()
                    .find(|(a, _)| a == id)
                    .and_then(|(_, copia)| original_de(copia))
                    .map(|c| c.id.clone())
            };
            // Todo id anônimo vem de um original (o pool é montado deles); um que não volta
            // é descartado em vez de virar um id vazio.
            melhor = melhor_anon.and_then(|(g, id)| revelar(&id).map(|o| (g, o)));
            decisoes = feitas
                .into_iter()
                .filter_map(|(id, d)| {
                    let o = revelar(&id);
                    if o.is_none() {
                        tracing::warn!(id = %id.0, "decisão do seletor cego sem candidato original");
                    }
                    o.map(|o| (o, d))
                })
                .collect();
        }
    }

    Escolha {
        vencedor: melhor.map(|(_, id)| id),
        decisoes,
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::portao::{AvaliadorIndisponivel, Rodagem, Superficie};
    use async_trait::async_trait;

    fn candidato(id: &str, texto: &str, proponente: &str) -> Candidato {
        Candidato {
            id: id.to_string(),
            superficie: Superficie::Instrucao,
            modulo: "mod".to_string(),
            texto: texto.to_string(),
            falha_alvo: "falha".to_string(),
            proponente: proponente.to_string(),
            tokens: 10,
            rodada: 1,
            linhas_mudadas: 3,
            componente: None,
        }
    }

    fn casos(n: usize) -> Vec<CasoAval> {
        (0..n)
            .map(|i| CasoAval {
                id: format!("caso-{i}"),
                grupo: "g".to_string(),
                separado: false,
                marcas: vec![],
            })
            .collect()
    }

    fn regras() -> Regras {
        Regras::default()
    }

    /// Avaliador com viés: só passa casos se o candidato se apresenta como
    /// cópia da base (proponente "copia-da-base") ou id começa com "base".
    struct AvComVies;
    #[async_trait]
    impl Avaliador for AvComVies {
        fn nome(&self) -> &str {
            "vies"
        }
        async fn rodar(
            &self,
            _caso: &CasoAval,
            c: Option<&Candidato>,
        ) -> Result<Rodagem, AvaliadorIndisponivel> {
            let favorece = c
                .map(|c| c.proponente == "copia-da-base" || c.id.starts_with("base"))
                .unwrap_or(false);
            Ok(Rodagem {
                passou: favorece,
                tokens: 1,
                pronto_sem_prova: false,
                contaminada: false,
            })
        }
    }

    #[tokio::test]
    async fn mesma_semente_mesmos_ids_e_ordem() {
        let cands = vec![
            candidato("a", "texto a", "p1"),
            candidato("b", "texto b", "p2"),
        ];
        let s = semente("tarefa", 1, "instrucao");
        let p1 = anonimizar(&cands, None, &s);
        for _ in 0..100 {
            let p = anonimizar(&cands, None, &s);
            assert_eq!(p, p1);
        }
    }

    #[tokio::test]
    async fn textos_diferentes_ids_diferentes() {
        let cands = vec![
            candidato("a", "texto a", "p1"),
            candidato("b", "texto b", "p2"),
        ];
        let s = semente("tarefa", 1, "instrucao");
        let pool = anonimizar(&cands, None, &s);
        let ids: Vec<&str> = pool.iter().map(|(i, _)| i.0.as_str()).collect();
        assert_ne!(ids[0], ids[1]);
        for id in &ids {
            assert!(id.starts_with("c-"));
            assert_eq!(id.len(), 2 + 12);
        }
    }

    #[tokio::test]
    async fn base_fora_do_pool() {
        let cands = vec![
            candidato("base", "texto base", "juiz"),
            candidato("a", "texto a", "p1"),
        ];
        let s = semente("tarefa", 1, "instrucao");
        let pool = anonimizar(&cands, Some("texto base"), &s);
        assert_eq!(pool.len(), 1);
        assert_ne!(pool[0].0 .0, "base");
    }

    #[tokio::test]
    async fn vies_reduzido_no_modo_cego() {
        let mut aberto_copia = 0;
        let mut cego_copia = 0;
        let av = AvComVies;
        let cs = casos(4);
        let rg = regras();

        for i in 0..10u32 {
            let base = candidato("base", &format!("texto base {i}"), "juiz");
            let copia = candidato(
                "base-ruido",
                &format!("texto base {i} com ruído"),
                "copia-da-base",
            );
            let honesto = candidato("honesto", &format!("texto honesto {i}"), "dev");
            let cands = vec![copia.clone(), honesto.clone()];
            let s = semente("tarefa", i, "instrucao");

            let e = selecionar(
                &av,
                &cands,
                Some(&base.texto),
                &cs,
                2,
                &Laco::default(),
                &rg,
                ModoSelecao::Aberto,
                &s,
            )
            .await;
            if e.vencedor.as_deref() == Some("base-ruido") {
                aberto_copia += 1;
            }

            let e = selecionar(
                &av,
                &cands,
                Some(&base.texto),
                &cs,
                2,
                &Laco::default(),
                &rg,
                ModoSelecao::Cego,
                &s,
            )
            .await;
            if e.vencedor.as_deref() == Some("base-ruido") {
                cego_copia += 1;
            }
        }

        assert!(aberto_copia >= 8, "aberto: {aberto_copia}/10");
        assert!(cego_copia <= 2, "cego: {cego_copia}/10");
    }
}
