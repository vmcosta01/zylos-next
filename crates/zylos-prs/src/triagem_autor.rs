//! Triagem do autor sobre achados de revisao (item F50.3).
//!
//! O autor pode consertar, contestar, escalar ou recusar cada achado aberto.
//! O autor nunca pode rebaixar a gravidade informada pelo revisor. Contestação aceita
//! (o revisor não repete o achado na rodada seguinte) não volta e vira lição (48.2).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::achados::{Achado, Gravidade};
use crate::estado::Estado;

/// Decisao do autor sobre um achado de revisao.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "decisao")]
pub enum Decisao {
    Consertar,
    Contestar { motivo: String },
    Escalar { motivo: String },
    Recusar { motivo: String },
}

/// Triagem de um achado pelo autor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Triagem {
    pub id: String,
    pub decisao: Decisao,
    /// Gravidade segundo o autor; nunca pode ser menor que a do revisor.
    #[serde(default)]
    pub gravidade: Option<Gravidade>,
}

/// Resultado da aplicacao de uma triagem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resultado {
    Consertar,
    Contestado,
    Escalado { motivo: String },
    Recusado { motivo: String },
}

/// Valida uma triagem contra os achados abertos.
pub fn validar(abertos: &BTreeMap<String, Achado>, t: &Triagem) -> Result<(), String> {
    let achado = abertos
        .get(&t.id)
        .ok_or_else(|| format!("achado não está aberto: {}", t.id))?;
    if let Some(g) = t.gravidade {
        if g < achado.gravidade {
            return Err("o autor não rebaixa a gravidade".to_string());
        }
    }
    match &t.decisao {
        Decisao::Consertar => {}
        Decisao::Contestar { motivo }
        | Decisao::Escalar { motivo }
        | Decisao::Recusar { motivo } => {
            if motivo.trim().is_empty() {
                return Err("motivo vazio".to_string());
            }
        }
    }
    if matches!(t.decisao, Decisao::Recusar { .. }) && achado.gravidade == Gravidade::Bloqueador {
        return Err("bloqueador não se recusa: conserte, conteste ou escale".to_string());
    }
    Ok(())
}

/// Aplica todas as triagens: valida todas e só então sobe a gravidade dos achados que o
/// autor disse serem mais graves.
pub fn aplicar(
    abertos: &mut BTreeMap<String, Achado>,
    triagens: &[Triagem],
) -> Result<Vec<(String, Resultado)>, String> {
    let mut vistos = BTreeSet::new();
    for t in triagens {
        if !vistos.insert(t.id.as_str()) {
            return Err(format!("triagem repetida para o achado: {}", t.id));
        }
        validar(&*abertos, t)?;
    }
    let sem_triagem: Vec<&str> = abertos
        .iter()
        .filter(|(id, a)| a.gravidade >= Gravidade::Maior && !vistos.contains(id.as_str()))
        .map(|(id, _)| id.as_str())
        .collect();
    if !sem_triagem.is_empty() {
        return Err(format!(
            "achados maior/bloqueador sem triagem: {}",
            sem_triagem.join(", ")
        ));
    }
    for t in triagens {
        if let (Some(g), Some(a)) = (t.gravidade, abertos.get_mut(&t.id)) {
            a.gravidade = a.gravidade.max(g);
        }
    }
    Ok(triagens
        .iter()
        .map(|t| {
            let r = match &t.decisao {
                Decisao::Consertar => Resultado::Consertar,
                Decisao::Contestar { .. } => Resultado::Contestado,
                Decisao::Escalar { motivo } => Resultado::Escalado {
                    motivo: motivo.clone(),
                },
                Decisao::Recusar { motivo } => Resultado::Recusado {
                    motivo: motivo.clone(),
                },
            };
            (t.id.clone(), r)
        })
        .collect())
}

/// Decide se uma contestação do autor foi aceita pelo revisor na rodada seguinte.
pub fn contestacao_aceita(
    estado: &mut Estado,
    numero: u64,
    id: &str,
    motivo: &str,
    ainda_apontado: bool,
    quando: &str,
) -> Result<Option<crate::licoes::LicaoRevisao>, String> {
    if ainda_apontado {
        return Ok(None);
    }
    crate::licoes::rejeitar(
        estado,
        numero,
        id,
        &format!("contestação aceita: {motivo}"),
        quando,
    )
    .map(Some)
}

/// Registra a triagem do autor para um achado aberto do PR `numero` e diz o que acontece.
/// Escalar e recusar não liberam nada: o achado continua aberto até o Victor decidir.
pub fn registrar(estado: &mut Estado, numero: u64, t: Triagem) -> Result<String, String> {
    let abertos = estado
        .achados_abertos
        .get_mut(&numero)
        .ok_or_else(|| format!("o PR #{numero} não tem achados abertos"))?;
    validar(abertos, &t)?;
    if let (Some(g), Some(a)) = (t.gravidade, abertos.get_mut(&t.id)) {
        a.gravidade = a.gravidade.max(g);
    }
    let id = &t.id;
    let (palavra, motivo) = match &t.decisao {
        Decisao::Consertar => {
            return Ok(format!(
                "Achado {id} do #{numero}: o próximo commit deve consertar; a revisão confere."
            ))
        }
        Decisao::Contestar { motivo } => {
            estado
                .contestacoes
                .entry(numero)
                .or_default()
                .insert(id.clone(), motivo.clone());
            return Ok(format!(
                "Contestação do achado {id} registrada; se a próxima rodada não repetir o \
                 achado, ele sai e vira lição."
            ));
        }
        Decisao::Escalar { motivo } => ("escalado", motivo),
        Decisao::Recusar { motivo } => ("recusado", motivo),
    };
    Ok(format!(
        "Achado {id} do #{numero} continua aberto e bloqueando: {palavra} ({motivo}); só o \
         Victor libera, com `zylos prs rejeitar` ou `zylos prs sim`."
    ))
}

/// Achados escalados (id e motivo), na ordem recebida, para o Victor decidir.
pub fn precisa_do_victor(resultados: &[(String, Resultado)]) -> Vec<(String, String)> {
    resultados
        .iter()
        .filter_map(|(id, r)| match r {
            Resultado::Escalado { motivo } => Some((id.clone(), motivo.clone())),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn achado(gravidade: Gravidade) -> Achado {
        Achado {
            gravidade,
            arquivo: None,
            linha: None,
            evidencia: "evidencia".to_string(),
            texto: "texto".to_string(),
            fontes: vec![],
            rebaixado: false,
            recusa: None,
        }
    }

    fn abertos_com(id: &str, gravidade: Gravidade) -> BTreeMap<String, Achado> {
        BTreeMap::from([(id.to_string(), achado(gravidade))])
    }

    fn triagem(id: &str, decisao: Decisao, gravidade: Option<Gravidade>) -> Triagem {
        Triagem {
            id: id.to_string(),
            decisao,
            gravidade,
        }
    }

    fn estado_com_maior() -> Estado {
        let mut estado = Estado::default();
        estado
            .achados_abertos
            .entry(1)
            .or_default()
            .insert("a1".to_string(), achado(Gravidade::Maior));
        estado
    }

    fn aberto(estado: &Estado) -> bool {
        estado
            .achados_abertos
            .get(&1)
            .is_some_and(|m| m.contains_key("a1"))
    }

    #[test]
    fn rebaixar_e_recusado() {
        let abertos = abertos_com("a1", Gravidade::Bloqueador);
        let t = triagem("a1", Decisao::Consertar, Some(Gravidade::Detalhe));
        assert_eq!(
            validar(&abertos, &t),
            Err("o autor não rebaixa a gravidade".to_string())
        );
    }

    #[test]
    fn subir_gravidade_e_aceito_e_aplicado() {
        let mut abertos = abertos_com("a1", Gravidade::Maior);
        let t = triagem("a1", Decisao::Consertar, Some(Gravidade::Bloqueador));
        assert_eq!(validar(&abertos, &t), Ok(()));
        aplicar(&mut abertos, &[t]).unwrap();
        assert_eq!(abertos["a1"].gravidade, Gravidade::Bloqueador);
    }

    #[test]
    fn recusar_bloqueador_e_recusado() {
        let abertos = abertos_com("a1", Gravidade::Bloqueador);
        let t = triagem(
            "a1",
            Decisao::Recusar {
                motivo: "não se aplica".to_string(),
            },
            None,
        );
        assert!(validar(&abertos, &t).is_err());
    }

    #[test]
    fn motivo_vazio_e_recusado() {
        let abertos = abertos_com("a1", Gravidade::Detalhe);
        let t = triagem(
            "a1",
            Decisao::Contestar {
                motivo: "  ".to_string(),
            },
            None,
        );
        assert_eq!(validar(&abertos, &t), Err("motivo vazio".to_string()));
    }

    #[test]
    fn id_que_nao_esta_aberto_e_recusado() {
        let abertos = abertos_com("a1", Gravidade::Maior);
        let t = triagem("outro", Decisao::Consertar, None);
        assert!(validar(&abertos, &t).is_err());
    }

    #[test]
    fn maior_sem_triagem_e_erro_e_detalhe_passa() {
        let mut abertos = abertos_com("m1", Gravidade::Maior);
        abertos.insert("d1".to_string(), achado(Gravidade::Detalhe));
        let erro = aplicar(&mut abertos, &[]).unwrap_err();
        assert!(erro.contains("m1") && !erro.contains("d1"), "{erro}");

        let res = aplicar(&mut abertos, &[triagem("m1", Decisao::Consertar, None)]).unwrap();
        assert_eq!(res, vec![("m1".to_string(), Resultado::Consertar)]);
    }

    #[test]
    fn id_repetido_e_erro() {
        let mut abertos = abertos_com("a1", Gravidade::Detalhe);
        let t = triagem("a1", Decisao::Consertar, None);
        assert!(aplicar(&mut abertos, &[t.clone(), t]).is_err());
    }

    #[test]
    fn contestacao_aceita_grava_licao_e_tira_dos_abertos() {
        let mut estado = estado_com_maior();
        let licao = contestacao_aceita(&mut estado, 1, "a1", "falso positivo", false, "hoje")
            .unwrap()
            .expect("lição esperada");
        assert!(licao.motivo.contains("contestação aceita"));
        assert!(!aberto(&estado));
        assert_eq!(estado.licoes_revisao.len(), 1);
    }

    #[test]
    fn contestacao_repetida_mantem_aberto() {
        let mut estado = estado_com_maior();
        let res = contestacao_aceita(&mut estado, 1, "a1", "falso positivo", true, "hoje").unwrap();
        assert!(res.is_none());
        assert!(aberto(&estado));
        assert!(estado.licoes_revisao.is_empty());
    }

    #[test]
    fn escalado_aparece_em_precisa_do_victor() {
        let mut abertos = abertos_com("a1", Gravidade::Detalhe);
        let t = triagem(
            "a1",
            Decisao::Escalar {
                motivo: "discordo".to_string(),
            },
            None,
        );
        let res = aplicar(&mut abertos, &[t]).unwrap();
        assert_eq!(
            precisa_do_victor(&res),
            vec![("a1".to_string(), "discordo".to_string())]
        );
    }

    #[test]
    fn contestar_grava_em_contestacoes() {
        let mut estado = estado_com_maior();
        let t = triagem(
            "a1",
            Decisao::Contestar {
                motivo: "falso positivo".to_string(),
            },
            None,
        );
        let msg = registrar(&mut estado, 1, t).unwrap();
        assert!(msg.contains("Contestação"));
        assert_eq!(estado.contestacoes[&1]["a1"], "falso positivo");
        assert!(aberto(&estado));
    }

    #[test]
    fn subir_gravidade_muda_o_achado_no_estado() {
        let mut estado = estado_com_maior();
        let t = triagem("a1", Decisao::Consertar, Some(Gravidade::Bloqueador));
        registrar(&mut estado, 1, t).unwrap();
        assert_eq!(
            estado.achados_abertos[&1]["a1"].gravidade,
            Gravidade::Bloqueador
        );
    }

    #[test]
    fn pr_sem_abertos_e_erro() {
        let mut estado = Estado::default();
        assert_eq!(
            registrar(&mut estado, 1, triagem("a1", Decisao::Consertar, None)),
            Err("o PR #1 não tem achados abertos".to_string())
        );
    }

    #[test]
    fn escalar_e_recusar_deixam_o_achado_aberto() {
        let mut estado = estado_com_maior();
        let t = triagem(
            "a1",
            Decisao::Recusar {
                motivo: "fora do escopo".to_string(),
            },
            None,
        );
        let msg = registrar(&mut estado, 1, t).unwrap();
        assert!(msg.contains("recusado (fora do escopo)"), "{msg}");
        assert!(aberto(&estado));
        assert!(estado.contestacoes.is_empty());
    }
}
