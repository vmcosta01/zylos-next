//! 63.22 — Agente andando em círculo.
//!
//! A repetição dura (`LIMITE_REPETICAO`) só pega a mesma chamada várias vezes **seguidas**.
//! O agente que alterna (lê A, lê B, lê A de novo...) escapa dela e gasta até bater no limite
//! de passos. Aqui cada volta deixa uma impressão digital (o conjunto de chamadas da volta,
//! com argumentos) numa fila das últimas [`JANELA`]; se uma mesma impressão aparece
//! [`IGUAIS`] vezes na fila, o modelo recebe um aviso antes de qualquer limite duro. O aviso
//! vale uma vez por episódio: só volta a soar depois que a fila esquece o círculo.
//!
//! O círculo comprido (lê A, B, C, A, B, C...) nunca chega a [`IGUAIS`] na janela (345). Ele é
//! visto pela ordem: a mesma sequência de [`CICLO_MIN`] a [`CICLO_MAX`] voltas, inteira, duas
//! vezes seguidas. Este aviso se repete a cada volta completa do ciclo, enquanto ele durar.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zylos_pensar::conversa::ChamadaFerramenta;

/// Tamanho da fila de impressões.
pub const JANELA: usize = 8;
/// Quantas impressões iguais na fila disparam o aviso.
pub const IGUAIS: usize = 4;
/// O menor ciclo visto pela ordem; os mais curtos já caem na conta de [`IGUAIS`].
pub const CICLO_MIN: usize = 3;
/// O maior ciclo visto pela ordem.
pub const CICLO_MAX: usize = 6;
/// Quantas impressões a fila guarda: o bastante para ver o maior ciclo duas vezes.
const GUARDADAS: usize = 2 * CICLO_MAX;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Circulo {
    fila: VecDeque<String>,
    avisou: bool,
    /// Quantas vezes avisou nesta execução.
    #[serde(default)]
    pub avisos: u32,
    /// Voltas desde o último aviso (de qualquer tipo).
    #[serde(default)]
    desde_aviso: usize,
}

/// Impressão digital de uma volta: as chamadas (nome + argumentos), sem ordem. A `intencao` fica
/// de fora: ela só escolhe o que mostrar da saída, e trocar as palavras dela não muda a chamada.
pub fn impressao(chamadas: &[ChamadaFerramenta]) -> String {
    let mut partes: Vec<String> = chamadas
        .iter()
        .map(|c| {
            let mut a = c.argumentos.clone();
            if let Some(o) = a.as_object_mut() {
                o.remove("intencao");
            }
            format!("{}|{a}", c.nome)
        })
        .collect();
    partes.sort();
    hex::encode(&Sha256::digest(partes.join("\n").as_bytes())[..12])
}

impl Circulo {
    /// Registra a volta. Devolve o aviso para o modelo quando o círculo aparece.
    pub fn registrar(&mut self, impressao: String) -> Option<String> {
        if self.fila.len() == GUARDADAS {
            self.fila.pop_front();
        }
        self.fila.push_back(impressao);
        self.desde_aviso += 1;
        let aviso = self.aviso_repetidas().or_else(|| self.aviso_ciclo())?;
        self.avisos += 1;
        self.desde_aviso = 0;
        Some(aviso)
    }

    /// A mesma volta [`IGUAIS`] vezes nas últimas [`JANELA`].
    fn aviso_repetidas(&mut self) -> Option<String> {
        let janela = self
            .fila
            .range(self.fila.len().saturating_sub(JANELA)..)
            .collect::<Vec<_>>();
        let contar = |a: &String| janela.iter().filter(|b| **b == a).count();
        let vezes = janela.last().map_or(0, |ultima| contar(ultima));
        if janela.iter().all(|a| contar(a) < IGUAIS) {
            self.avisou = false;
            return None;
        }
        if self.avisou || vezes < IGUAIS {
            return None;
        }
        self.avisou = true;
        Some(format!(
            "Aviso: você repetiu as mesmas chamadas {vezes} vezes nas últimas {} voltas e o \
             resultado não muda. Pare e mude de abordagem: leia o erro com atenção, tente outro \
             caminho ou diga o que está bloqueando.",
            janela.len()
        ))
    }

    /// A mesma sequência de voltas, inteira, duas vezes seguidas.
    fn aviso_ciclo(&self) -> Option<String> {
        let tamanho = (1..=CICLO_MAX).find(|p| self.fecha_ciclo(*p))?;
        if tamanho < CICLO_MIN || (self.avisos > 0 && self.desde_aviso < tamanho) {
            return None;
        }
        Some(format!(
            "Aviso: as últimas {tamanho} voltas repetiram, na mesma ordem, as mesmas chamadas das \
             {tamanho} anteriores. Se os resultados foram os mesmos, repetir não traz nada novo: \
             responda com o que já tem, mude de abordagem ou diga o que está bloqueando."
        ))
    }

    /// As últimas `p` voltas são iguais, na ordem, às `p` anteriores?
    fn fecha_ciclo(&self, p: usize) -> bool {
        let n = self.fila.len();
        n >= 2 * p && (n - p..n).all(|i| self.fila[i] == self.fila[i - p])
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
    fn trocar_so_a_intencao_nao_esconde_o_circulo() {
        let volta = |i: &str, arq: &str| {
            impressao(&[ChamadaFerramenta {
                id: "x".into(),
                nome: "arquivos.ler".into(),
                argumentos: json!({ "caminho": arq, "intencao": i }),
            }])
        };
        assert_eq!(volta("situação", "a"), volta("situação atual", "a"));
        assert_ne!(volta("situação", "a"), volta("situação", "b"));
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
        // A/B alternando: 4 de cada em 8 voltas.
        assert_eq!(avisos, 1);
        let mut c = Circulo::default();
        // A, A, B, A, A, B, A: a 4ª vez de A é a 5ª volta, sem nunca 4 seguidas.
        let seq = [&a, &a, &b, &a, &a, &b, &a, &b, &a];
        let avisos: Vec<usize> = seq
            .iter()
            .enumerate()
            .filter_map(|(i, x)| c.registrar((*x).clone()).map(|_| i))
            .collect();
        assert_eq!(
            avisos,
            vec![4],
            "avisa na 4ª e não repete enquanto o círculo dura"
        );
        assert_eq!(c.avisos, 1);
    }

    /// Em que voltas o aviso soou, para uma sequência de letras.
    fn avisos_em(voltas: &str) -> Vec<usize> {
        let mut c = Circulo::default();
        voltas
            .chars()
            .enumerate()
            .filter_map(|(i, v)| {
                c.registrar(impressao(&volta("ler", &v.to_string())))
                    .map(|_| i + 1)
            })
            .collect()
    }

    /// 345: três programas em rodízio, com a mesma contagem de linhas, rodaram quatro vezes.
    #[test]
    fn ciclo_de_tres_ou_mais_avisa_a_cada_volta_completa() {
        assert_eq!(avisos_em("xyzABCABCABCABC"), vec![9, 12, 15]);
        assert_eq!(avisos_em("ABCDEFABCDEF"), vec![12]);
        // Sair do ciclo cala o aviso, e um ciclo novo volta a soar.
        assert_eq!(avisos_em("ABCABCdefgDHIDHI"), vec![6, 16]);
        // Sequência que não fecha, ou ciclo de dois antes das quatro vezes: nada.
        assert!(avisos_em("ABCABDEFG").is_empty());
        assert!(avisos_em("ABABAB").is_empty());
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
