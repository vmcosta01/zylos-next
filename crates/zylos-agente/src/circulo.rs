//! 63.22 — Agente andando em círculo.
//!
//! A repetição dura (`LIMITE_REPETICAO`) só pega a mesma chamada várias vezes **seguidas**.
//! O agente que alterna (lê A, lê B, lê A de novo...) escapa dela e gasta até bater no limite
//! de passos. Aqui cada volta deixa uma impressão digital (o conjunto de chamadas da volta,
//! com argumentos) numa fila das últimas [`JANELA`]; se uma mesma impressão aparece
//! [`IGUAIS`] vezes na fila, o modelo recebe um aviso antes de qualquer limite duro. O aviso
//! vale uma vez por episódio: só volta a soar depois que a fila esquece o círculo.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zylos_pensar::conversa::ChamadaFerramenta;

/// Tamanho da fila de impressões.
pub const JANELA: usize = 8;
/// Quantas impressões iguais na fila disparam o aviso.
pub const IGUAIS: usize = 5;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Circulo {
    fila: VecDeque<String>,
    avisou: bool,
    /// Quantas vezes avisou nesta execução.
    #[serde(default)]
    pub avisos: u32,
}

/// Impressão digital de uma volta: as chamadas (nome + argumentos), sem ordem.
pub fn impressao(chamadas: &[ChamadaFerramenta]) -> String {
    let mut partes: Vec<String> = chamadas
        .iter()
        .map(|c| format!("{}|{}", c.nome, c.argumentos))
        .collect();
    partes.sort();
    hex::encode(&Sha256::digest(partes.join("\n").as_bytes())[..12])
}

impl Circulo {
    /// Registra a volta. Devolve o aviso para o modelo quando o círculo aparece.
    pub fn registrar(&mut self, impressao: String) -> Option<String> {
        if self.fila.len() == JANELA {
            self.fila.pop_front();
        }
        self.fila.push_back(impressao.clone());
        let vezes = self.fila.iter().filter(|x| **x == impressao).count();
        let maior = self
            .fila
            .iter()
            .map(|a| self.fila.iter().filter(|b| *b == a).count())
            .max()
            .unwrap_or(0);
        if maior < IGUAIS {
            self.avisou = false;
            return None;
        }
        if self.avisou || vezes < IGUAIS {
            return None;
        }
        self.avisou = true;
        self.avisos += 1;
        Some(format!(
            "Aviso: você repetiu as mesmas chamadas {vezes} vezes nas últimas {} voltas e o \
             resultado não muda. Pare e mude de abordagem: leia o erro com atenção, tente outro \
             caminho ou diga o que está bloqueando.",
            self.fila.len()
        ))
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    fn volta(nome: &str, arq: &str) -> Vec<ChamadaFerramenta> {
        vec![ChamadaFerramenta {
            id: "x".into(),
            nome: nome.into(),
            argumentos: json!({ "caminho": arq }),
        }]
    }

    #[test]
    fn alternar_entre_duas_leituras_avisa_uma_vez() {
        let mut c = Circulo::default();
        let a = impressao(&volta("ler", "a.rs"));
        let b = impressao(&volta("ler", "b.rs"));
        let mut avisos = 0;
        for i in 0..12 {
            let imp = if i % 2 == 0 { a.clone() } else { b.clone() };
            if c.registrar(imp).is_some() {
                avisos += 1;
            }
        }
        // A/B alternando: 4 de cada em 8 não chega a 5.
        assert_eq!(avisos, 0);
        let mut c = Circulo::default();
        // A, A, B, A, A, B, A: A aparece 5 vezes em 7 voltas, sem nunca 5 seguidas.
        let seq = [&a, &a, &b, &a, &a, &b, &a, &b, &a];
        let avisos: Vec<usize> = seq
            .iter()
            .enumerate()
            .filter_map(|(i, x)| c.registrar((*x).clone()).map(|_| i))
            .collect();
        assert_eq!(
            avisos,
            vec![6],
            "avisa na 5ª e não repete enquanto o círculo dura"
        );
        assert_eq!(c.avisos, 1);
    }

    #[test]
    fn ordem_das_chamadas_nao_muda_a_impressao_e_variar_libera() {
        let mut duas = volta("ler", "a.rs");
        duas.extend(volta("ler", "b.rs"));
        let mut invertidas = duas.clone();
        invertidas.reverse();
        assert_eq!(impressao(&duas), impressao(&invertidas));

        let mut c = Circulo::default();
        for i in 0..20 {
            assert!(c
                .registrar(impressao(&volta("ler", &format!("{i}.rs"))))
                .is_none());
        }
    }
}
