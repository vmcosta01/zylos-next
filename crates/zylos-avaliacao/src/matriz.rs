//! Juízes medidos com matriz de acerto (F65.10).
//!
//! Um juiz (detector, leitor de revisão, seletor de candidatos) recebe uma entrada e devolve uma
//! classe. Com um conjunto rotulado, [`medir`] monta a matriz real × previsto, e daí saem
//! precisão e revocação por classe. Para juiz com pontuação, [`varrer`] mede cada limiar
//! candidato antes de alguém apertar ou afrouxar o limiar em vigor.
//!
//! O resultado fica registrado num arquivo ([`Registro`]) ao lado dos casos. O teste do juiz
//! compara o registro com a medida atual: mudar o limiar, os casos ou o juiz sem gravar de novo
//! o registro reprova. Assim a troca de limiar sempre chega ao PR com a varredura junto.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Variável que manda o teste gravar o registro em vez de comparar.
pub const GRAVAR: &str = "ZYLOS_GRAVAR_VARREDURA";

/// Matriz de acerto: quantos casos de cada classe real o juiz pôs em cada classe prevista.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Matriz {
    /// real → previsto → quantos.
    pub contagem: BTreeMap<String, BTreeMap<String, u32>>,
}

impl Matriz {
    pub fn anotar(&mut self, real: &str, previsto: &str) {
        *self
            .contagem
            .entry(real.to_string())
            .or_default()
            .entry(previsto.to_string())
            .or_default() += 1;
    }

    pub fn n(&self, real: &str, previsto: &str) -> u32 {
        self.contagem
            .get(real)
            .and_then(|l| l.get(previsto))
            .copied()
            .unwrap_or(0)
    }

    /// Todas as classes que aparecem, reais ou previstas, em ordem.
    pub fn classes(&self) -> Vec<String> {
        let mut c: BTreeSet<String> = self.contagem.keys().cloned().collect();
        for linha in self.contagem.values() {
            c.extend(linha.keys().cloned());
        }
        c.into_iter().collect()
    }

    pub fn total(&self) -> u32 {
        self.contagem.values().flat_map(|l| l.values()).sum()
    }

    pub fn acertos(&self) -> u32 {
        self.contagem
            .iter()
            .map(|(real, l)| l.get(real).copied().unwrap_or(0))
            .sum()
    }

    /// Dos casos que o juiz pôs em `classe`, quantos eram mesmo dela. None = nenhum previsto.
    pub fn precisao(&self, classe: &str) -> Option<f64> {
        let previstos: u32 = self.contagem.values().filter_map(|l| l.get(classe)).sum();
        (previstos > 0).then(|| f64::from(self.n(classe, classe)) / f64::from(previstos))
    }

    /// Dos casos que eram de `classe`, quantos o juiz achou. None = classe sem casos.
    pub fn revocacao(&self, classe: &str) -> Option<f64> {
        let reais: u32 = self.contagem.get(classe).map_or(0, |l| l.values().sum());
        (reais > 0).then(|| f64::from(self.n(classe, classe)) / f64::from(reais))
    }

    /// Tabela em Markdown: a matriz e, por classe, precisão e revocação.
    pub fn tabela(&self) -> String {
        let classes = self.classes();
        let mut s = String::from("| real \\ previsto |");
        for c in &classes {
            let _ = write!(s, " {c} |");
        }
        s.push_str(" revocação |\n|---|");
        for _ in &classes {
            s.push_str("---|");
        }
        s.push_str("---|\n");
        for real in &classes {
            let _ = write!(s, "| {real} |");
            for prev in &classes {
                let _ = write!(s, " {} |", self.n(real, prev));
            }
            let _ = writeln!(s, " {} |", pct(self.revocacao(real)));
        }
        s.push_str("| precisão |");
        for c in &classes {
            let _ = write!(s, " {} |", pct(self.precisao(c)));
        }
        let _ = writeln!(s, " {}/{} certos |", self.acertos(), self.total());
        s
    }
}

fn pct(v: Option<f64>) -> String {
    v.map_or_else(|| "-".into(), |v| format!("{:.0}%", v * 100.0))
}

/// Um caso rotulado: a entrada do juiz e a classe certa.
#[derive(Debug, Clone)]
pub struct Caso<E> {
    pub entrada: E,
    pub rotulo: String,
}

/// Roda o juiz em cada caso e monta a matriz.
pub fn medir<E>(casos: &[Caso<E>], juiz: impl Fn(&E) -> String) -> Matriz {
    let mut m = Matriz::default();
    for c in casos {
        m.anotar(&c.rotulo, &juiz(&c.entrada));
    }
    m
}

/// Casos em que o juiz errou: (índice, real, previsto).
pub fn erros<E>(casos: &[Caso<E>], juiz: impl Fn(&E) -> String) -> Vec<(usize, String, String)> {
    casos
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            let p = juiz(&c.entrada);
            (p != c.rotulo).then(|| (i, c.rotulo.clone(), p))
        })
        .collect()
}

/// Um limiar medido numa varredura.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ponto {
    /// O limiar, em texto para não depender de igualdade de ponto flutuante.
    pub limiar: String,
    pub matriz: Matriz,
}

/// Mede um juiz de pontuação em cada limiar: pontuação ≥ limiar vira `positivo`, abaixo vira
/// `negativo`.
pub fn varrer<E>(
    casos: &[Caso<E>],
    pontuar: impl Fn(&E) -> f64,
    limiares: &[f64],
    positivo: &str,
    negativo: &str,
) -> Vec<Ponto> {
    let notas: Vec<f64> = casos.iter().map(|c| pontuar(&c.entrada)).collect();
    limiares
        .iter()
        .map(|&l| {
            let mut m = Matriz::default();
            for (c, &n) in casos.iter().zip(&notas) {
                m.anotar(&c.rotulo, if n >= l { positivo } else { negativo });
            }
            Ponto {
                limiar: format!("{l}"),
                matriz: m,
            }
        })
        .collect()
}

// peça solta: usada pelo teste `juizes_medidos`, que imprime a medição
/// Tabela curta de uma varredura: por limiar, acertos e precisão/revocação de `positivo`.
pub fn tabela_varredura(pontos: &[Ponto], positivo: &str, em_vigor: &str) -> String {
    let mut s = format!(
        "| limiar | certos | precisão {positivo} | revocação {positivo} |\n|---|---|---|---|\n"
    );
    for p in pontos {
        let marca = if p.limiar == em_vigor {
            " (em vigor)"
        } else {
            ""
        };
        let _ = writeln!(
            s,
            "| {}{marca} | {}/{} | {} | {} |",
            p.limiar,
            p.matriz.acertos(),
            p.matriz.total(),
            pct(p.matriz.precisao(positivo)),
            pct(p.matriz.revocacao(positivo)),
        );
    }
    s
}

/// O que fica gravado ao lado dos casos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Registro {
    pub juiz: String,
    /// SHA-256 do arquivo de casos.
    pub hash_casos: String,
    /// Limiar em vigor no código (vazio para juiz sem limiar).
    #[serde(default)]
    pub limiar_em_vigor: String,
    pub matriz: Matriz,
    /// Varredura de limiares (vazia para juiz sem limiar).
    #[serde(default)]
    pub varredura: Vec<Ponto>,
}

// peça solta: usada pelo teste `juizes_medidos`, que confere os casos gravados
/// SHA-256 em hex de um texto, sem `\r` (o mesmo valor no Windows e no Linux).
pub fn hash_texto(texto: &str) -> String {
    let limpo: String = texto.chars().filter(|&c| c != '\r').collect();
    let mut h = Sha256::new();
    h.update(limpo.as_bytes());
    h.finalize().iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

/// Lê casos em JSONL. Linhas vazias são puladas; o erro diz a linha.
pub fn ler_jsonl<T: DeserializeOwned>(texto: &str) -> Result<Vec<T>, String> {
    texto
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(i, l)| serde_json::from_str(l).map_err(|e| format!("linha {}: {e}", i + 1)))
        .collect()
}

/// Compara o registro gravado com a medida atual. Erro diz o que mudou e como gravar de novo.
pub fn conferir(gravado: &Registro, atual: &Registro) -> Result<(), String> {
    let mut mudou = Vec::new();
    if gravado.juiz != atual.juiz {
        mudou.push(format!("juiz {} → {}", gravado.juiz, atual.juiz));
    }
    if gravado.hash_casos != atual.hash_casos {
        mudou.push("os casos rotulados mudaram".to_string());
    }
    if gravado.limiar_em_vigor != atual.limiar_em_vigor {
        mudou.push(format!(
            "o limiar em vigor mudou de {} para {}",
            gravado.limiar_em_vigor, atual.limiar_em_vigor
        ));
    }
    if gravado.matriz != atual.matriz {
        mudou.push(format!(
            "a matriz mudou ({}/{} → {}/{} certos)",
            gravado.matriz.acertos(),
            gravado.matriz.total(),
            atual.matriz.acertos(),
            atual.matriz.total()
        ));
    }
    if gravado.varredura != atual.varredura {
        mudou.push("a varredura de limiares mudou".to_string());
    }
    if mudou.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "o juiz {} não bate com a medida registrada: {}. Confira a tabela acima e, se a \
             mudança for intencional, grave de novo com {GRAVAR}=1 e mande o registro no PR.",
            atual.juiz,
            mudou.join("; ")
        ))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn casos() -> Vec<Caso<f64>> {
        [
            (0.9, "sim"),
            (0.7, "sim"),
            (0.4, "sim"),
            (0.6, "nao"),
            (0.1, "nao"),
        ]
        .into_iter()
        .map(|(e, r)| Caso {
            entrada: e,
            rotulo: r.into(),
        })
        .collect()
    }

    fn juiz(e: &f64) -> String {
        if *e >= 0.5 { "sim" } else { "nao" }.into()
    }

    #[test]
    fn matriz_conta_precisao_e_revocacao_por_classe() {
        let m = medir(&casos(), juiz);
        assert_eq!(m.total(), 5);
        assert_eq!(m.acertos(), 3);
        assert_eq!(m.n("sim", "nao"), 1);
        assert_eq!(m.n("nao", "sim"), 1);
        assert!((m.precisao("sim").unwrap() - 2.0 / 3.0).abs() < 1e-9);
        assert!((m.revocacao("sim").unwrap() - 2.0 / 3.0).abs() < 1e-9);
        assert_eq!(m.revocacao("outra"), None);
        assert!(m.tabela().contains("3/5 certos"));
        assert_eq!(erros(&casos(), juiz).len(), 2);
    }

    #[test]
    fn varredura_mede_cada_limiar() {
        let v = varrer(&casos(), |e| *e, &[0.3, 0.5, 0.8], "sim", "nao");
        let certos: Vec<u32> = v.iter().map(|p| p.matriz.acertos()).collect();
        assert_eq!(certos, vec![4, 3, 3]);
        assert!(tabela_varredura(&v, "sim", "0.5").contains("0.5 (em vigor)"));
    }

    #[test]
    fn registro_diferente_reprova_e_diz_o_que_mudou() {
        let m = medir(&casos(), juiz);
        let r = Registro {
            juiz: "j".into(),
            hash_casos: hash_texto("a\r\nb"),
            limiar_em_vigor: "0.5".into(),
            matriz: m.clone(),
            varredura: vec![],
        };
        assert_eq!(r.hash_casos, hash_texto("a\nb"));
        assert!(conferir(&r, &r.clone()).is_ok());
        let mut outro = r.clone();
        outro.limiar_em_vigor = "0.6".into();
        let erro = conferir(&r, &outro).unwrap_err();
        assert!(
            erro.contains("limiar em vigor mudou de 0.5 para 0.6"),
            "{erro}"
        );
        assert!(erro.contains(GRAVAR));
    }

    #[test]
    fn jsonl_diz_a_linha_ruim() {
        let r: Result<Vec<serde_json::Value>, _> = ler_jsonl("{}\n\n{x");
        assert!(r.unwrap_err().starts_with("linha 3"));
    }
}
