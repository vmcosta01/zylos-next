use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Confianca {
    Inferido,
    Derivado,
    Observado,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Autoridade {
    Artefato,
    RepeticaoControlada,
    ObservacaoAoVivo,
    Externo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cobertura {
    Desconhecida,
    Parcial,
    Completa,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Certeza {
    pub confianca: Confianca,
    pub autoridade: Autoridade,
    #[serde(default)]
    pub limitacoes: Vec<String>,
    pub cobertura: Cobertura,
}

/// Afirmação negativa ("não existe", "não acontece") só vale com cobertura completa
/// e confiança Observado ou Derivado: com menos que isso é desconhecido, não ausente.
pub fn negativo(c: &Certeza) -> Result<(), &'static str> {
    if c.cobertura != Cobertura::Completa {
        return Err("olhei só uma parte: isto é desconhecido, não ausente");
    }
    if c.confianca == Confianca::Inferido {
        return Err("inferido não basta para afirmar ausência: preciso de Observado ou Derivado");
    }
    Ok(())
}

/// Conclusão de vários fatos: confiança a menor (nunca acima de Derivado), cobertura a pior,
/// autoridade da parte mais fraca (menor confiança; empate, a primeira na ordem).
pub fn combinar(partes: &[Certeza]) -> Option<Certeza> {
    let primeira = partes.first()?;
    let mut confianca = primeira.confianca;
    let mut autoridade = primeira.autoridade;
    let mut cobertura = primeira.cobertura;
    let mut limitacoes: Vec<String> = Vec::new();
    for p in partes {
        if p.confianca < confianca {
            confianca = p.confianca;
            autoridade = p.autoridade;
        }
        if p.cobertura < cobertura {
            cobertura = p.cobertura;
        }
        for l in &p.limitacoes {
            if !limitacoes.contains(l) {
                limitacoes.push(l.clone());
            }
        }
    }
    // Conclusão derivada nunca sobe acima de Derivado, mesmo que todas as partes sejam Observado.
    if confianca > Confianca::Derivado {
        confianca = Confianca::Derivado;
    }
    Some(Certeza {
        confianca,
        autoridade,
        limitacoes,
        cobertura,
    })
}

/// Põe a certeza em `payload["certeza"]` se for objeto; se não for, embrulha o valor antigo.
pub fn no_payload(payload: &mut serde_json::Value, c: &Certeza) {
    let certeza = serde_json::to_value(c).unwrap_or(serde_json::Value::Null);
    if payload.is_object() {
        payload["certeza"] = certeza;
    } else {
        let antigo = std::mem::take(payload);
        *payload = serde_json::json!({ "valor": antigo, "certeza": certeza });
    }
}

/// Entrada antiga sem o campo devolve None: não supõe nada.
#[cfg(test)]
pub fn do_payload(payload: &serde_json::Value) -> Option<Certeza> {
    let campo = payload.get("certeza")?;
    serde_json::from_value(campo.clone()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(confianca: Confianca, autoridade: Autoridade, cobertura: Cobertura) -> Certeza {
        Certeza {
            confianca,
            autoridade,
            limitacoes: Vec::new(),
            cobertura,
        }
    }

    #[test]
    fn negativo_exige_completa_e_observado_ou_derivado() {
        assert!(negativo(&c(
            Confianca::Observado,
            Autoridade::ObservacaoAoVivo,
            Cobertura::Completa
        ))
        .is_ok());
        assert!(negativo(&c(
            Confianca::Derivado,
            Autoridade::Artefato,
            Cobertura::Completa
        ))
        .is_ok());
        assert!(negativo(&c(
            Confianca::Inferido,
            Autoridade::Artefato,
            Cobertura::Completa
        ))
        .is_err());
        assert!(negativo(&c(
            Confianca::Observado,
            Autoridade::ObservacaoAoVivo,
            Cobertura::Parcial
        ))
        .is_err());
        assert!(negativo(&c(
            Confianca::Observado,
            Autoridade::ObservacaoAoVivo,
            Cobertura::Desconhecida
        ))
        .is_err());
    }

    #[test]
    fn combinar_vazio_e_none() {
        assert!(combinar(&[]).is_none());
    }

    #[test]
    fn combinar_toma_a_menor_confianca_e_a_pior_cobertura() {
        let partes = vec![
            c(
                Confianca::Observado,
                Autoridade::ObservacaoAoVivo,
                Cobertura::Completa,
            ),
            c(
                Confianca::Inferido,
                Autoridade::Artefato,
                Cobertura::Parcial,
            ),
        ];
        let r = combinar(&partes).unwrap();
        assert_eq!(r.confianca, Confianca::Inferido);
        assert_eq!(r.autoridade, Autoridade::Artefato);
        assert_eq!(r.cobertura, Cobertura::Parcial);
    }

    #[test]
    fn combinar_nunca_sobe_acima_de_derivado() {
        let partes = vec![
            c(
                Confianca::Observado,
                Autoridade::ObservacaoAoVivo,
                Cobertura::Completa,
            ),
            c(
                Confianca::Observado,
                Autoridade::ObservacaoAoVivo,
                Cobertura::Completa,
            ),
        ];
        let r = combinar(&partes).unwrap();
        assert_eq!(r.confianca, Confianca::Derivado);
        assert_eq!(r.autoridade, Autoridade::ObservacaoAoVivo);
    }

    #[test]
    fn combinar_autoridade_e_da_primeira_em_empate() {
        let partes = vec![
            c(
                Confianca::Inferido,
                Autoridade::Artefato,
                Cobertura::Completa,
            ),
            c(
                Confianca::Inferido,
                Autoridade::Externo,
                Cobertura::Completa,
            ),
        ];
        let r = combinar(&partes).unwrap();
        assert_eq!(r.autoridade, Autoridade::Artefato);
    }

    #[test]
    fn combinar_unifica_limitacoes_sem_repetir() {
        let mut a = c(
            Confianca::Observado,
            Autoridade::ObservacaoAoVivo,
            Cobertura::Completa,
        );
        a.limitacoes = vec!["sem rede".to_string(), "amostra pequena".to_string()];
        let mut b = c(
            Confianca::Derivado,
            Autoridade::Artefato,
            Cobertura::Completa,
        );
        b.limitacoes = vec!["sem rede".to_string(), "so um host".to_string()];
        let r = combinar(&[a, b]).unwrap();
        assert_eq!(
            r.limitacoes,
            vec![
                "sem rede".to_string(),
                "amostra pequena".to_string(),
                "so um host".to_string()
            ]
        );
    }

    #[test]
    fn no_payload_objeto_e_nao_objeto() {
        let mut obj = serde_json::json!({ "x": 1 });
        no_payload(
            &mut obj,
            &c(
                Confianca::Observado,
                Autoridade::ObservacaoAoVivo,
                Cobertura::Completa,
            ),
        );
        assert_eq!(obj["x"], serde_json::json!(1));
        assert_eq!(obj["certeza"]["confianca"], serde_json::json!("observado"));

        let mut prim = serde_json::json!("texto");
        no_payload(
            &mut prim,
            &c(
                Confianca::Inferido,
                Autoridade::Artefato,
                Cobertura::Desconhecida,
            ),
        );
        assert_eq!(prim["valor"], serde_json::json!("texto"));
        assert_eq!(prim["certeza"]["confianca"], serde_json::json!("inferido"));
    }

    #[test]
    fn do_payload_sem_campo_e_none_e_com_campo_le() {
        assert_eq!(do_payload(&serde_json::json!({ "x": 1 })), None);
        let mut p = serde_json::json!({ "x": 1 });
        no_payload(
            &mut p,
            &c(
                Confianca::Derivado,
                Autoridade::Artefato,
                Cobertura::Parcial,
            ),
        );
        let lido = do_payload(&p).unwrap();
        assert_eq!(lido.confianca, Confianca::Derivado);
        assert_eq!(lido.autoridade, Autoridade::Artefato);
        assert_eq!(lido.cobertura, Cobertura::Parcial);
    }
}
