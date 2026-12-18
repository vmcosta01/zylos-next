//! Portão de gravidade e saída NDJSON da revisão (48.3): decide o código de saída do comando e
//! escreve os achados para máquinas. 0 = passou, 2 = barrado (achado no limiar, ou não revisado
//! com limiar: não revisado nunca passa no portão, F58.13); 1 fica para erro de uso/execução.

use crate::achados::{self, Achado, Gravidade};
use serde_json::json;

/// Limiar do portão: a menor gravidade que barra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limiar {
    Detalhe,
    Grave,
    Bloqueador,
}

impl Limiar {
    /// Lê o limiar do argumento `--portao` (minúsculas, sem espaços nas pontas).
    pub fn ler(s: &str) -> Result<Limiar, String> {
        match s.trim().to_lowercase().as_str() {
            "detalhe" | "aviso" => Ok(Limiar::Detalhe),
            "grave" | "maior" => Ok(Limiar::Grave),
            "bloqueador" | "critico" | "crítico" => Ok(Limiar::Bloqueador),
            outro => Err(format!(
                "limiar desconhecido: {outro} (use detalhe, grave ou bloqueador)"
            )),
        }
    }

    fn gravidade(self) -> Gravidade {
        match self {
            Limiar::Detalhe => Gravidade::Detalhe,
            Limiar::Grave => Gravidade::Maior,
            Limiar::Bloqueador => Gravidade::Bloqueador,
        }
    }
}

/// Sem limiar → 0; algum achado com gravidade ≥ limiar → 2; senão 0.
pub fn codigo_saida(achados: &[Achado], limiar: Option<Limiar>) -> u8 {
    match limiar {
        Some(l) if achados.iter().any(|a| a.gravidade >= l.gravidade()) => 2,
        _ => 0,
    }
}

/// Não revisado nunca passa no portão: 2 quando há limiar, 0 sem portão.
pub fn codigo_saida_nao_revisado(limiar: Option<Limiar>) -> u8 {
    if limiar.is_some() {
        2
    } else {
        0
    }
}

/// Uma linha JSON por achado e uma linha final com a contagem e se houve revisão.
pub fn ndjson(achados: &[Achado], nao_revisado: Option<&str>) -> String {
    let mut linhas: Vec<String> = achados
        .iter()
        .map(|a| {
            json!({
                "tipo": "achado",
                "id": achados::id(a),
                "gravidade": a.gravidade.nome(),
                "arquivo": a.arquivo,
                "linha": a.linha,
                "texto": a.texto,
                "evidencia": a.evidencia,
                "fontes": a.fontes,
            })
            .to_string()
        })
        .collect();
    let (bloqueador, maior, detalhe) = contar(achados);
    let mut fim = json!({
        "tipo": "fim",
        "total": achados.len(),
        "bloqueador": bloqueador,
        "maior": maior,
        "detalhe": detalhe,
        "revisado": nao_revisado.is_none(),
    });
    if let Some(motivo) = nao_revisado {
        fim["motivo"] = json!(motivo);
    }
    linhas.push(fim.to_string());
    linhas.join("\n")
}

/// Texto para pessoas: uma linha por achado e a contagem.
pub fn texto(achados: &[Achado]) -> String {
    let mut linhas: Vec<String> = achados.iter().map(achados::resumo).collect();
    let (bloqueador, maior, detalhe) = contar(achados);
    linhas.push(format!(
        "{bloqueador} bloqueador(es), {maior} maior(es), {detalhe} detalhe(s)"
    ));
    linhas.join("\n")
}

fn contar(achados: &[Achado]) -> (usize, usize, usize) {
    let de = |g: Gravidade| achados.iter().filter(|a| a.gravidade == g).count();
    (
        de(Gravidade::Bloqueador),
        de(Gravidade::Maior),
        de(Gravidade::Detalhe),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn achado(g: Gravidade, texto: &str) -> Achado {
        Achado {
            gravidade: g,
            arquivo: Some("src/a.rs".into()),
            linha: Some(12),
            evidencia: "let x = y.unwrap();".into(),
            texto: texto.into(),
            fontes: vec!["m1".into()],
            rebaixado: false,
            recusa: None,
        }
    }

    #[test]
    fn ler_aceita_os_sinonimos() {
        assert_eq!(Limiar::ler(" aviso "), Ok(Limiar::Detalhe));
        assert_eq!(Limiar::ler("GRAVE"), Ok(Limiar::Grave));
        assert_eq!(Limiar::ler("maior"), Ok(Limiar::Grave));
        assert_eq!(Limiar::ler("crítico"), Ok(Limiar::Bloqueador));
        assert!(Limiar::ler("xyz").is_err());
    }

    #[test]
    fn maior_com_portao_grave_barra() {
        let v = [achado(Gravidade::Maior, "erro")];
        assert_eq!(codigo_saida(&v, Some(Limiar::Grave)), 2);
    }

    #[test]
    fn so_detalhe_com_portao_grave_passa() {
        let v = [achado(Gravidade::Detalhe, "nome")];
        assert_eq!(codigo_saida(&v, Some(Limiar::Grave)), 0);
    }

    #[test]
    fn portao_detalhe_barra_ate_detalhe() {
        let v = [achado(Gravidade::Detalhe, "nome")];
        assert_eq!(codigo_saida(&v, Some(Limiar::Detalhe)), 2);
    }

    #[test]
    fn bloqueador_com_portao_bloqueador_barra_e_maior_passa() {
        let b = [achado(Gravidade::Bloqueador, "quebra")];
        let m = [achado(Gravidade::Maior, "erro")];
        assert_eq!(codigo_saida(&b, Some(Limiar::Bloqueador)), 2);
        assert_eq!(codigo_saida(&m, Some(Limiar::Bloqueador)), 0);
    }

    #[test]
    fn sem_portao_sempre_passa() {
        let b = [achado(Gravidade::Bloqueador, "quebra")];
        assert_eq!(codigo_saida(&b, None), 0);
    }

    #[test]
    fn nao_revisado_com_limiar_barra() {
        assert_eq!(codigo_saida_nao_revisado(Some(Limiar::Bloqueador)), 2);
        assert_eq!(codigo_saida_nao_revisado(None), 0);
    }

    #[test]
    fn ndjson_tem_uma_linha_por_achado_e_o_fim() {
        let v = [
            achado(Gravidade::Maior, "erro de leitura"),
            achado(Gravidade::Detalhe, "nome ruim"),
        ];
        let saida = ndjson(&v, None);
        let linhas: Vec<Value> = saida
            .lines()
            .map(|l| serde_json::from_str(l).expect("linha JSON"))
            .collect();
        assert_eq!(linhas.len(), 3);
        assert_eq!(linhas[0]["tipo"], "achado");
        assert_eq!(linhas[0]["id"], achados::id(&v[0]));
        assert_eq!(linhas[0]["gravidade"], "maior");
        assert_eq!(linhas[0]["arquivo"], "src/a.rs");
        assert_eq!(linhas[0]["linha"], 12);
        assert_eq!(linhas[0]["texto"], "erro de leitura");
        assert_eq!(linhas[0]["evidencia"], "let x = y.unwrap();");
        assert_eq!(linhas[0]["fontes"][0], "m1");
        assert_eq!(
            linhas[2],
            json!({"tipo":"fim","total":2,"bloqueador":0,"maior":1,"detalhe":1,"revisado":true})
        );
    }

    #[test]
    fn ndjson_nao_revisado_marca_o_fim_com_o_motivo() {
        let fim: Value = serde_json::from_str(&ndjson(&[], Some("sem diff"))).expect("JSON");
        assert_eq!(fim["revisado"], false);
        assert_eq!(fim["motivo"], "sem diff");
    }

    #[test]
    fn texto_lista_achados_e_contagem() {
        let v = [achado(Gravidade::Maior, "erro")];
        assert_eq!(
            texto(&v),
            format!(
                "{}\n0 bloqueador(es), 1 maior(es), 0 detalhe(s)",
                achados::resumo(&v[0])
            )
        );
    }
}
