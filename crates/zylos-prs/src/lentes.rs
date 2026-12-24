//! Lentes de revisão (F50.5): trechos que dizem ao revisor de código onde olhar, guardados como
//! texto puro em `lentes/*.md`. Ideias adaptadas do google/elephant-goldfish-model (Apache-2.0).

use crate::achados::{Achado, Gravidade};

/// As lentes disponíveis, na ordem fixa: nome curto e texto do arquivo.
pub const LENTES: &[(&str, &str)] = &[
    ("zoom_out", include_str!("../lentes/zoom_out.md")),
    ("compreensao", include_str!("../lentes/compreensao.md")),
    ("critico", include_str!("../lentes/critico.md")),
    ("prontidao", include_str!("../lentes/prontidao.md")),
    ("codigo", include_str!("../lentes/codigo.md")),
    ("estrutura", include_str!("../lentes/estrutura.md")),
    ("estilo", include_str!("../lentes/estilo.md")),
    ("triz", include_str!("../lentes/triz.md")),
];

/// Texto da lente com o nome exato, sem espaços nas bordas.
pub fn texto(nome: &str) -> Option<&'static str> {
    LENTES
        .iter()
        .find(|(n, _)| *n == nome)
        .map(|(_, t)| t.trim())
}

/// Confere se o nome é uma lente conhecida; o erro lista os nomes válidos.
pub fn conferir(nome: &str) -> Result<(), String> {
    if texto(nome).is_some() {
        return Ok(());
    }
    let nomes: Vec<&str> = LENTES.iter().map(|(n, _)| *n).collect();
    Err(format!(
        "lente desconhecida: {nome} (use: {})",
        nomes.join(", ")
    ))
}

/// Gravidade máxima que a lente pode dar: estilo só aponta detalhe; TRIZ nunca bloqueia.
pub fn teto(nome: &str) -> Option<Gravidade> {
    match nome {
        "estilo" => Some(Gravidade::Detalhe),
        "triz" => Some(Gravidade::Maior),
        _ => None,
    }
}

/// Rebaixa ao teto da lente todo achado acima dele. Sem lente ou sem teto, nada muda. Devolve,
/// como o revisor escreveu, os que deixaram de impedir o PR.
pub fn aplicar_teto(nome: Option<&str>, achados: &mut [Achado]) -> Vec<Achado> {
    let Some(teto) = nome.and_then(teto) else {
        return Vec::new();
    };
    let mut soltos = Vec::new();
    for a in achados.iter_mut().filter(|a| a.gravidade > teto) {
        if teto < Gravidade::Maior {
            soltos.push(a.clone());
        }
        a.gravidade = teto;
    }
    soltos
}

#[cfg(test)]
mod testes {
    use super::*;

    fn achado(gravidade: Gravidade) -> Achado {
        Achado {
            gravidade,
            arquivo: Some("a.rs".into()),
            linha: Some(1),
            evidencia: "x".into(),
            texto: "t".into(),
            fontes: vec![],
            rebaixado: false,
            recusa: None,
        }
    }

    #[test]
    fn as_oito_lentes_tem_texto_e_nao_falam_do_formato() {
        assert_eq!(LENTES.len(), 8);
        for (nome, t) in LENTES {
            assert!(!t.trim().is_empty(), "lente {nome} vazia");
            assert!(!t.to_lowercase().contains("json"), "{nome} fala do formato");
        }
    }

    #[test]
    fn conferir_recusa_desconhecida_e_lista_os_nomes() {
        let e = conferir("xyz").unwrap_err();
        assert!(
            e.contains("lente desconhecida: xyz") && e.contains("triz"),
            "{e}"
        );
        assert!(LENTES.iter().all(|(n, _)| conferir(n).is_ok()));
    }

    #[test]
    fn teto_da_triz_baixa_bloqueador_e_mantem_detalhe() {
        let mut achados = vec![achado(Gravidade::Bloqueador), achado(Gravidade::Detalhe)];
        aplicar_teto(Some("triz"), &mut achados);
        assert_eq!(achados[0].gravidade, Gravidade::Maior);
        assert_eq!(achados[1].gravidade, Gravidade::Detalhe);
    }

    #[test]
    fn sem_lente_ou_lente_sem_teto_nada_muda() {
        let mut achados = vec![achado(Gravidade::Bloqueador)];
        aplicar_teto(None, &mut achados);
        aplicar_teto(Some("critico"), &mut achados);
        assert_eq!(achados[0].gravidade, Gravidade::Bloqueador);
        aplicar_teto(Some("estilo"), &mut achados);
        assert_eq!(achados[0].gravidade, Gravidade::Detalhe);
    }
}
