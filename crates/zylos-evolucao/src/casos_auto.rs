//! Casos de teste automáticos de uma skill, tirados das falhas em que a pessoa corrigiu o bot.
//!
//! As falhas reais não têm marcas (`deve_conter`/`nao_pode_conter`); têm a correção da pessoa,
//! que vira a rubrica julgada pelo juiz do avaliador. Cerca de metade dos casos (decidido pelo
//! hash da pergunta, sempre igual) fica `separado`: entra na prova, mas nunca aparece como
//! exemplo ao proponente, para não vazar gabarito.

use std::collections::BTreeSet;

use sha2::{Digest, Sha256};

use crate::falhas::Falha;
use crate::modos::ModoLaco;
use crate::proponente::{Alvo, CasoHeldout};

/// Quantos casos automáticos no máximo saem das falhas de uma skill.
pub const MAX_CASOS: usize = 20;

/// Tamanho do corte dos textos que viram exemplo, em caracteres.
const LIMITE_EXEMPLO: usize = 300;

fn recortar(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// De que falha um caso veio, e de que lado da prova ele fica. Tudo o que nasce da mesma
/// pergunta cai do mesmo lado: uma variação nunca entrega o caso separado ao proponente.
pub fn familia(pergunta: &str) -> (String, bool) {
    let hash = Sha256::digest(pergunta.trim().to_lowercase().as_bytes());
    (hex::encode(&hash[..4]), hash[0] % 2 == 0)
}

/// Casos de prova das falhas de uma skill, das mais novas para as mais velhas, sem perguntas
/// repetidas, no máximo [`MAX_CASOS`]. Devolve também um exemplo curto por caso não separado,
/// para o proponente entender o que deu errado.
pub fn casos_das_falhas(skill: &str, falhas: &[Falha]) -> (Vec<CasoHeldout>, Vec<String>) {
    let mut ordenadas: Vec<&Falha> = falhas
        .iter()
        .filter(|f| !f.pergunta.trim().is_empty())
        .collect();
    ordenadas.sort_by_key(|f| std::cmp::Reverse(f.quando));
    let mut vistas = BTreeSet::new();
    let mut casos = Vec::new();
    let mut exemplos = Vec::new();
    for f in ordenadas {
        if casos.len() >= MAX_CASOS {
            break;
        }
        let normalizada = f.pergunta.trim().to_lowercase();
        if !vistas.insert(normalizada) {
            continue;
        }
        let (familia, separado) = familia(&f.pergunta);
        let caso = CasoHeldout {
            id: format!("{skill}-f{familia}"),
            grupo: skill.to_string(),
            separado,
            pergunta: f.pergunta.trim().to_string(),
            deve_conter: Vec::new(),
            nao_pode_conter: Vec::new(),
            rubrica: Some(f.correcao.clone()),
            ensaio: None,
        };
        // A correção também é a rubrica do caso; por isso só casos não separados viram
        // exemplo, e o corte limita o quanto do gabarito o proponente vê.
        if !separado {
            exemplos.push(format!(
                "Pergunta: {}\nO bot respondeu: {}\nA pessoa corrigiu: {}",
                recortar(&caso.pergunta, LIMITE_EXEMPLO),
                recortar(&f.resposta, LIMITE_EXEMPLO),
                recortar(&f.correcao, LIMITE_EXEMPLO)
            ));
        }
        casos.push(caso);
    }
    (casos, exemplos)
}

/// O alvo do laço quando o que se ataca são as falhas registradas da skill.
pub fn alvo_auto(skill: &str, propria: bool, exemplos: Vec<String>) -> Alvo {
    Alvo {
        skill: skill.to_string(),
        falha_alvo: skill.to_string(),
        exemplos,
        propria,
        modo: ModoLaco::Paralelo,
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use chrono::{TimeZone, Utc};

    fn falha(seg: i64, pergunta: &str, correcao: &str) -> Falha {
        Falha {
            quando: Utc
                .timestamp_opt(1_700_000_000 + seg, 0)
                .single()
                .expect("data"),
            bot: "b".into(),
            execucao: "e".into(),
            pergunta: pergunta.into(),
            resposta: "r".into(),
            correcao: correcao.into(),
        }
    }

    #[test]
    fn deduplica_e_ignora_pergunta_vazia() {
        let falhas = vec![
            falha(20, "Qual o prazo?", "cite o prazo"),
            falha(30, "  qual o PRAZO?  ", "outra"),
            falha(40, "   ", "correção"),
            falha(10, "Quem é você?", "diga seu nome"),
        ];
        let (casos, exemplos) = casos_das_falhas("ola", &falhas);
        assert_eq!(casos.len(), 2);
        // A mais nova das repetidas fica.
        assert_eq!(casos[0].pergunta, "qual o PRAZO?");
        assert_eq!(casos[0].rubrica.as_deref(), Some("outra"));
        assert_eq!(casos[1].pergunta, "Quem é você?");
        let h = Sha256::digest("qual o prazo?".as_bytes());
        assert_eq!(casos[0].id, format!("ola-f{}", hex::encode(&h[..4])));
        for c in &casos {
            assert!(c.deve_conter.is_empty() && c.nao_pode_conter.is_empty());
            assert_eq!(c.grupo, "ola");
        }
        assert_eq!(exemplos.len(), casos.iter().filter(|c| !c.separado).count());
    }

    #[test]
    fn respeita_o_maximo_de_casos() {
        let falhas: Vec<_> = (0..30)
            .map(|i| falha(i, &format!("pergunta {i}?"), "c"))
            .collect();
        let (casos, _) = casos_das_falhas("ola", &falhas);
        assert_eq!(casos.len(), MAX_CASOS);
        assert_eq!(casos[0].pergunta, "pergunta 29?");
        assert_eq!(casos[19].pergunta, "pergunta 10?");
    }

    #[test]
    fn separado_e_estavel_e_nao_vira_exemplo() {
        let falhas: Vec<_> = (0..12).map(|i| falha(i, &format!("p{i}?"), "c")).collect();
        let (a, ea) = casos_das_falhas("ola", &falhas);
        let (b, eb) = casos_das_falhas("ola", &falhas);
        assert_eq!((a.clone(), ea.clone()), (b, eb));
        assert!(a.iter().any(|c| c.separado) && a.iter().any(|c| !c.separado));
        for c in a.iter().filter(|c| c.separado) {
            let marca = format!("Pergunta: {}\n", c.pergunta);
            assert!(ea.iter().all(|e| !e.starts_with(&marca)));
        }
        let alvo = alvo_auto("ola", true, ea);
        assert_eq!(
            (alvo.skill.as_str(), alvo.falha_alvo.as_str()),
            ("ola", "ola")
        );
        assert!(alvo.propria);
        assert_eq!(alvo.modo, ModoLaco::Paralelo);
    }
}
