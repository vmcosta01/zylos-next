//! Minerador de skills (F25.1e): acha nos rastros reais sequências de ferramentas que se
//! repetem em execuções diferentes e sugere cada uma como skill, com um `SKILL.md` pronto
//! para revisar.
//!
//! Uma execução vira a lista dos nomes das ferramentas que ela chamou, em ordem (sem as de
//! controle: `plano.*`, `humano.perguntar`, `ferramentas.abrir`). Toda subsequência contínua
//! de 2 a [`MAX_PASSOS`] ferramentas é contada uma vez por execução; as que aparecem em pelo
//! menos `minimo` execuções viram candidatas. Uma candidata contida numa maior com o mesmo
//! apoio sai (fica a maior). A ordem é por apoio vezes tamanho.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

pub const MAX_PASSOS: usize = 6;

const CONTROLE: &[&str] = &[
    "plano.escrever",
    "plano.atualizar",
    "humano.perguntar",
    "ferramentas.abrir",
];

/// O que o minerador precisa de cada execução.
#[derive(Debug, Clone)]
pub struct Trilha {
    pub execucao_id: String,
    pub bot: String,
    pub tarefa: String,
    pub ferramentas: Vec<String>,
    pub concluida: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Sugestao {
    pub nome: String,
    pub passos: Vec<String>,
    /// Em quantas execuções a sequência apareceu.
    pub apoio: usize,
    pub bots: Vec<String>,
    /// Até 5 tarefas de exemplo (as execuções que concluíram primeiro).
    pub exemplos: Vec<String>,
    pub execucoes: Vec<String>,
    pub skill_md: String,
}

fn nome_da(passos: &[String]) -> String {
    let partes: Vec<String> = passos.iter().map(|p| p.replace('.', "-")).collect();
    let mut n = format!("rotina-{}", partes.join("-"));
    n.truncate(64);
    n.trim_end_matches('-').to_string()
}

fn skill_md(nome: &str, passos: &[String], exemplos: &[String], apoio: usize) -> String {
    let lista: Vec<String> = passos
        .iter()
        .enumerate()
        .map(|(i, p)| format!("{}. Chame `{p}`.", i + 1))
        .collect();
    let ex: Vec<String> = exemplos.iter().map(|e| format!("- {e}")).collect();
    format!(
        "---\nname: {nome}\ndescription: Sequência de {} ferramentas que se repetiu em {apoio} execuções ({}).\n---\n\n\
         # {nome}\n\nSugerida pelo minerador de skills a partir dos rastros. Revise antes de instalar: \
         escreva quando usar e ajuste os argumentos de cada passo.\n\n## Passos\n\n{}\n\n## Tarefas em que apareceu\n\n{}\n",
        passos.len(),
        passos.join(" → "),
        lista.join("\n"),
        ex.join("\n"),
    )
}

/// As sugestões, das mais fortes para as mais fracas, até `limite`.
pub fn minerar(trilhas: &[Trilha], minimo: usize, limite: usize) -> Vec<Sugestao> {
    let minimo = minimo.max(2);
    // sequência → execuções (índices) em que aparece
    let mut contagem: BTreeMap<Vec<String>, BTreeSet<usize>> = BTreeMap::new();
    for (i, t) in trilhas.iter().enumerate() {
        let fs: Vec<String> = t
            .ferramentas
            .iter()
            .filter(|f| !CONTROLE.contains(&f.as_str()))
            .cloned()
            .collect();
        // A mesma ferramenta repetida seguida conta como um passo.
        let mut seq: Vec<String> = Vec::new();
        for f in fs {
            if seq.last() != Some(&f) {
                seq.push(f);
            }
        }
        for tam in 2..=MAX_PASSOS.min(seq.len()) {
            for janela in seq.windows(tam) {
                contagem.entry(janela.to_vec()).or_default().insert(i);
            }
        }
    }
    let fortes: Vec<(Vec<String>, BTreeSet<usize>)> = contagem
        .into_iter()
        .filter(|(_, ex)| ex.len() >= minimo)
        .collect();
    // Tira a contida numa maior com o mesmo apoio.
    let contida =
        |a: &[String], b: &[String]| b.len() > a.len() && b.windows(a.len()).any(|w| w == a);
    let mut escolhidas: Vec<&(Vec<String>, BTreeSet<usize>)> = fortes
        .iter()
        .filter(|(s, ex)| {
            !fortes
                .iter()
                .any(|(o, oex)| oex.len() == ex.len() && contida(s, o))
        })
        .collect();
    escolhidas.sort_by(|a, b| {
        (b.1.len() * b.0.len(), b.1.len())
            .cmp(&(a.1.len() * a.0.len(), a.1.len()))
            .then_with(|| a.0.cmp(&b.0))
    });
    escolhidas
        .into_iter()
        .take(limite)
        .map(|(passos, ex)| {
            let mut idx: Vec<usize> = ex.iter().copied().collect();
            idx.sort_by_key(|&i| !trilhas[i].concluida);
            let exemplos: Vec<String> = idx
                .iter()
                .take(5)
                .map(|&i| trilhas[i].tarefa.chars().take(160).collect())
                .collect();
            let bots: BTreeSet<String> = ex.iter().map(|&i| trilhas[i].bot.clone()).collect();
            let nome = nome_da(passos);
            Sugestao {
                skill_md: skill_md(&nome, passos, &exemplos, ex.len()),
                nome,
                passos: passos.clone(),
                apoio: ex.len(),
                bots: bots.into_iter().collect(),
                exemplos,
                execucoes: ex.iter().map(|&i| trilhas[i].execucao_id.clone()).collect(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(id: &str, fs: &[&str]) -> Trilha {
        Trilha {
            execucao_id: id.into(),
            bot: "pesquisador".into(),
            tarefa: format!("tarefa {id}"),
            ferramentas: fs.iter().map(|s| s.to_string()).collect(),
            concluida: true,
        }
    }

    #[test]
    fn acha_a_rotina_repetida_e_ignora_o_resto() {
        let trilhas = vec![
            t(
                "1",
                &[
                    "web.buscar",
                    "web.ler",
                    "plano.atualizar",
                    "arquivos.escrever",
                ],
            ),
            t(
                "2",
                &[
                    "relogio.agora",
                    "web.buscar",
                    "web.ler",
                    "web.ler",
                    "arquivos.escrever",
                ],
            ),
            t(
                "3",
                &[
                    "web.buscar",
                    "web.ler",
                    "arquivos.escrever",
                    "matematica.calcular",
                ],
            ),
            t("4", &["matematica.calcular", "relogio.agora"]),
        ];
        let s = minerar(&trilhas, 3, 5);
        assert_eq!(s.len(), 1, "{s:#?}");
        assert_eq!(
            s[0].passos,
            vec!["web.buscar", "web.ler", "arquivos.escrever"]
        );
        assert_eq!(s[0].apoio, 3);
        assert_eq!(s[0].nome, "rotina-web-buscar-web-ler-arquivos-escrever");
        assert!(s[0].skill_md.starts_with("---\nname: rotina-web-buscar"));
        assert!(s[0].skill_md.contains("1. Chame `web.buscar`."));
        assert_eq!(s[0].execucoes, vec!["1", "2", "3"]);
    }

    #[test]
    fn sem_repeticao_suficiente_nao_sugere() {
        let trilhas = vec![t("1", &["a.x", "b.y"]), t("2", &["a.x", "b.y"])];
        assert!(minerar(&trilhas, 3, 5).is_empty());
        assert_eq!(minerar(&trilhas, 2, 5).len(), 1);
    }
}
