//! Otimizador de prompt (F25.1e, o "smithtune" do zylos): dado um dataset e os critérios dele,
//! gera variações da `ALMA.md` de um bot, avalia cada uma e propõe a melhor, com a diferença
//! explicada.
//!
//! O laço (quem roda as execuções é o gateway, `otimizacoes_api.rs`):
//!
//! 1. Separa os casos em treino e validação ([`dividir`], fixo pela semente), para a nota
//!    final não ser a do mesmo conjunto que guiou as mudanças.
//! 2. Avalia a `ALMA.md` atual no treino.
//! 3. Em cada rodada, mostra ao modelo propositor a ALMA atual e os casos em que ela errou
//!    (entrada, esperado, resposta, notas) e pede N variações ([`pedido_de_variacoes`],
//!    [`ler_variacoes`]). Cada variação é avaliada no treino; a melhor vira a atual se ganhar.
//! 4. No fim, a original e a melhor rodam na validação; o ganho em pontos (0 a 100) é o da
//!    validação. [`explicar`] resume o que mudou.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::avaliacao::{Caso, Nota};

/// Uma variação proposta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Variacao {
    pub alma: String,
    /// O que mudou e por quê, nas palavras do propositor.
    #[serde(default)]
    pub mudanca: String,
}

/// O resultado de um caso numa avaliação.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResultadoCaso {
    pub caso_id: String,
    pub nota: f64,
    #[serde(default)]
    pub resposta: Option<String>,
    #[serde(default)]
    pub notas: Vec<Nota>,
    #[serde(default)]
    pub execucao_id: Option<String>,
}

/// Média em pontos (0 a 100) dos casos que têm nota (71.43).
pub fn pontos(r: &[ResultadoCaso]) -> f64 {
    let notas: Vec<f64> = r
        .iter()
        .filter(|x| !crate::avaliacao::sem_nota(&x.notas))
        .map(|x| x.nota)
        .collect();
    if notas.is_empty() {
        return 0.0;
    }
    100.0 * notas.iter().sum::<f64>() / notas.len() as f64
}

/// Separa treino e validação, embaralhando pela semente (sempre igual para a mesma semente).
/// Com menos de 4 casos, tudo vai para os dois.
pub fn dividir(casos: &[Caso], fracao_treino: f64, semente: u64) -> (Vec<Caso>, Vec<Caso>) {
    if casos.len() < 4 {
        return (casos.to_vec(), casos.to_vec());
    }
    let mut idx: Vec<usize> = (0..casos.len()).collect();
    // Fisher–Yates com um gerador linear simples (sem dependência e reprodutível).
    let mut s = semente
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    for i in (1..idx.len()).rev() {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let j = ((s >> 33) as usize) % (i + 1);
        idx.swap(i, j);
    }
    let n_treino =
        ((casos.len() as f64 * fracao_treino).round() as usize).clamp(1, casos.len() - 1);
    let treino = idx[..n_treino].iter().map(|&i| casos[i].clone()).collect();
    let validacao = idx[n_treino..].iter().map(|&i| casos[i].clone()).collect();
    (treino, validacao)
}

fn cortar(t: &str, n: usize) -> String {
    if t.chars().count() <= n {
        t.to_string()
    } else {
        let mut s: String = t.chars().take(n).collect();
        s.push('…');
        s
    }
}

/// O pedido ao propositor: a ALMA atual, os erros e o formato da resposta.
pub fn pedido_de_variacoes(
    alma: &str,
    casos: &[Caso],
    resultados: &[ResultadoCaso],
    n: usize,
    anteriores: &[String],
) -> String {
    let mut erros = String::new();
    let mut mostrados = 0;
    for r in resultados
        .iter()
        .filter(|r| r.nota < 0.999 && !crate::avaliacao::sem_nota(&r.notas))
    {
        let Some(c) = casos.iter().find(|c| c.id == r.caso_id) else {
            continue;
        };
        mostrados += 1;
        if mostrados > 12 {
            break;
        }
        let motivos: Vec<String> = r
            .notas
            .iter()
            .filter(|n| n.nota < 0.999 && !n.indisponivel)
            .map(|n| match &n.motivo {
                Some(m) => format!("{} ({:.2}): {}", n.criterio, n.nota, cortar(m, 200)),
                None => format!("{} ({:.2})", n.criterio, n.nota),
            })
            .collect();
        let crit: Vec<String> = crate::avaliacao::criterios_do_caso(c)
            .iter()
            .map(|c| serde_json::to_string(c).unwrap_or_default())
            .collect();
        erros.push_str(&format!(
            "\n### Caso {}\nEntrada: {}\nEsperado: {}\nCritérios: {}\nResposta do bot: {}\nNotas que falharam: {}\n",
            c.id,
            cortar(&c.entrada, 600),
            c.esperado.as_deref().map(|e| cortar(e, 300)).unwrap_or_else(|| "(sem)".into()),
            crit.join("; "),
            r.resposta.as_deref().map(|e| cortar(e, 600)).unwrap_or_else(|| "(não respondeu)".into()),
            if motivos.is_empty() { "(sem detalhe)".into() } else { motivos.join("; ") },
        ));
    }
    let ja = if anteriores.is_empty() {
        String::new()
    } else {
        format!(
            "\nJá tentadas sem ganhar (não repita): {}\n",
            anteriores
                .iter()
                .map(|m| cortar(m, 160))
                .collect::<Vec<_>>()
                .join(" | ")
        )
    };
    format!(
        "Você melhora instruções de sistema (o arquivo ALMA.md) de um agente de IA.\n\n\
         ## ALMA.md atual\n```\n{alma}\n```\n\n\
         ## Casos em que ela falhou\n{erros}\n{ja}\n\
         Escreva {n} versões novas e diferentes entre si da ALMA.md que corrijam esses erros sem \
         piorar o resto. Generalize: não cite os casos nem copie as respostas esperadas; descreva \
         regras de formato, de raciocínio e de uso de ferramentas. Mantenha o que já funciona.\n\n\
         Responda só com JSON, assim:\n\
         {{\"variacoes\": [{{\"alma\": \"texto completo da nova ALMA.md\", \"mudanca\": \"o que mudou e por quê, em uma frase\"}}]}}"
    )
}

/// Lê as variações da resposta do propositor (aceita o JSON dentro de bloco de código e
/// texto em volta). Tira as vazias e as repetidas.
pub fn ler_variacoes(texto: &str) -> Result<Vec<Variacao>, String> {
    let ini = texto.find('{').ok_or("a resposta não tem JSON")?;
    let fim = texto.rfind('}').ok_or("a resposta não tem JSON")?;
    if fim < ini {
        return Err("a resposta não tem JSON".into());
    }
    let v: Value =
        serde_json::from_str(&texto[ini..=fim]).map_err(|e| format!("JSON inválido: {e}"))?;
    let lista = v["variacoes"]
        .as_array()
        .ok_or("faltou a lista `variacoes`")?;
    let mut out: Vec<Variacao> = Vec::new();
    for item in lista {
        let Ok(x) = serde_json::from_value::<Variacao>(item.clone()) else {
            continue;
        };
        if x.alma.trim().is_empty() || out.iter().any(|o| o.alma.trim() == x.alma.trim()) {
            continue;
        }
        out.push(Variacao {
            alma: x.alma.trim().to_string(),
            mudanca: x.mudanca.trim().to_string(),
        });
    }
    if out.is_empty() {
        return Err("nenhuma variação válida".into());
    }
    Ok(out)
}

/// Resumo legível da diferença: o que o propositor disse, linhas novas e tiradas, e os
/// casos que viraram (de errado para certo e o contrário).
pub fn explicar(
    original: &str,
    melhor: &str,
    mudancas: &[String],
    antes: &[ResultadoCaso],
    depois: &[ResultadoCaso],
) -> String {
    let a: std::collections::BTreeSet<&str> = original
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let b: std::collections::BTreeSet<&str> = melhor
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let novas: Vec<&&str> = b.difference(&a).collect();
    let tiradas: Vec<&&str> = a.difference(&b).collect();
    let mut ganhou = Vec::new();
    let mut perdeu = Vec::new();
    for d in depois {
        if let Some(x) = antes.iter().find(|x| x.caso_id == d.caso_id) {
            if d.nota > x.nota + 1e-9 {
                ganhou.push(d.caso_id.clone());
            } else if d.nota + 1e-9 < x.nota {
                perdeu.push(d.caso_id.clone());
            }
        }
    }
    let mut t = String::new();
    if !mudancas.is_empty() {
        t.push_str(&format!("Mudanças: {}.\n", mudancas.join(" Depois: ")));
    }
    t.push_str(&format!(
        "{} linha(s) nova(s), {} tirada(s).\n",
        novas.len(),
        tiradas.len()
    ));
    for l in novas.iter().take(8) {
        t.push_str(&format!("+ {}\n", cortar(l, 160)));
    }
    for l in tiradas.iter().take(8) {
        t.push_str(&format!("- {}\n", cortar(l, 160)));
    }
    t.push_str(&format!(
        "Casos que melhoraram: {}. Pioraram: {}.\n",
        if ganhou.is_empty() {
            "nenhum".into()
        } else {
            ganhou.join(", ")
        },
        if perdeu.is_empty() {
            "nenhum".into()
        } else {
            perdeu.join(", ")
        },
    ));
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    fn caso(i: usize) -> Caso {
        Caso {
            id: format!("c{i}"),
            entrada: format!("pergunta {i}"),
            esperado: Some(format!("R{i}")),
            criterios: vec![],
            execucao_id: None,
        }
    }

    fn r(id: &str, nota: f64) -> ResultadoCaso {
        ResultadoCaso {
            caso_id: id.into(),
            nota,
            resposta: Some("x".into()),
            notas: vec![],
            execucao_id: None,
        }
    }

    #[test]
    fn dividir_e_reprodutivel_e_sem_sobreposicao() {
        let casos: Vec<Caso> = (0..50).map(caso).collect();
        let (t1, v1) = dividir(&casos, 0.6, 7);
        let (t2, v2) = dividir(&casos, 0.6, 7);
        assert_eq!(t1, t2);
        assert_eq!(v1, v2);
        assert_eq!((t1.len(), v1.len()), (30, 20));
        assert!(t1.iter().all(|c| !v1.contains(c)));
        let (t3, _) = dividir(&casos, 0.6, 8);
        assert_ne!(t1, t3, "outra semente, outra divisão");
        let poucos: Vec<Caso> = (0..3).map(caso).collect();
        assert_eq!(dividir(&poucos, 0.6, 1), (poucos.clone(), poucos));
    }

    #[test]
    fn pedido_mostra_so_os_erros() {
        let casos: Vec<Caso> = (0..3).map(caso).collect();
        let p = pedido_de_variacoes(
            "Seja breve.",
            &casos,
            &[r("c0", 1.0), r("c1", 0.0), r("c2", 0.5)],
            3,
            &["tentei X".into()],
        );
        assert!(p.contains("Seja breve."));
        assert!(!p.contains("### Caso c0"));
        assert!(p.contains("### Caso c1") && p.contains("### Caso c2"));
        assert!(p.contains("Escreva 3 versões"));
        assert!(p.contains("tentei X"));
    }

    #[test]
    fn le_variacoes_com_texto_em_volta_e_tira_repetidas() {
        let t = "Aqui:\n```json\n{\"variacoes\": [{\"alma\": \"A\", \"mudanca\": \"m1\"}, {\"alma\": \" A \"}, {\"alma\": \"\"}, {\"alma\": \"B\"}]}\n```";
        let v = ler_variacoes(t).unwrap();
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].mudanca, "m1");
        assert_eq!(v[1].alma, "B");
        assert!(ler_variacoes("sem json").is_err());
        assert!(ler_variacoes("{\"outra\": 1}").is_err());
    }

    #[test]
    fn explica_linhas_e_casos() {
        let e = explicar(
            "Seja breve.\nUse ferramentas.",
            "Seja breve.\nResponda só o número.",
            &["formato".into()],
            &[r("c1", 0.0), r("c2", 1.0)],
            &[r("c1", 1.0), r("c2", 0.0)],
        );
        assert!(e.contains("+ Responda só o número."));
        assert!(e.contains("- Use ferramentas."));
        assert!(e.contains("melhoraram: c1") && e.contains("Pioraram: c2"));
        assert_eq!(pontos(&[r("a", 1.0), r("b", 0.5)]), 75.0);
    }
}
