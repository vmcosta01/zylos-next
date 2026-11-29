//! Enxame: vários bots sobre a mesma pergunta.
//!
//! - **Votação**: N bots respondem; vence a resposta mais repetida ([`maioria`]) ou um
//!   juiz escolhe ([`pedido_juiz`] e [`ler_veredito`]).
//! - **Debate**: dois bots se contestam por algumas rodadas ([`pedido_debate`]) e um juiz
//!   conclui.

use serde_json::Value;

/// A resposta como é comparada na votação: minúsculas, sem pontuação nas pontas e com
/// espaços simples.
pub fn normalizar(r: &str) -> String {
    r.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
        .trim_matches(|c: char| !c.is_alphanumeric())
        .to_string()
}

/// A resposta mais repetida e quantos votos teve. Empate: a que apareceu primeiro.
pub fn maioria(respostas: &[String]) -> Option<(usize, usize)> {
    let norm: Vec<String> = respostas.iter().map(|r| normalizar(r)).collect();
    let mut melhor: Option<(usize, usize)> = None;
    for (i, n) in norm.iter().enumerate() {
        if n.is_empty() || norm[..i].contains(n) {
            continue;
        }
        let votos = norm.iter().filter(|x| *x == n).count();
        if melhor.is_none_or(|(_, v)| votos > v) {
            melhor = Some((i, votos));
        }
    }
    melhor
}

/// O pedido ao juiz da votação: escolher a melhor resposta pelo número.
pub fn pedido_juiz(pergunta: &str, respostas: &[(String, String)]) -> String {
    let mut s = format!("Você é o juiz. Pergunta: {pergunta}\n\nRespostas:\n");
    for (i, (quem, r)) in respostas.iter().enumerate() {
        s.push_str(&format!("\n[{}] ({quem})\n{r}\n", i + 1));
    }
    s.push_str(
        "\nEscolha a resposta mais correta e completa. Responda com um JSON \
         {\"escolha\": <número>, \"motivo\": \"...\"} e nada mais.",
    );
    s
}

/// (posição a partir de 0, motivo) do veredito do juiz.
pub fn ler_veredito(texto: &str, n: usize) -> Option<(usize, String)> {
    let ini = texto.find('{')?;
    let fim = texto.rfind('}')?;
    let v: Value = serde_json::from_str(texto.get(ini..=fim)?).ok()?;
    let e = v["escolha"].as_u64()? as usize;
    (1..=n)
        .contains(&e)
        .then(|| (e - 1, v["motivo"].as_str().unwrap_or_default().to_string()))
}

/// O pedido a um debatedor nesta rodada, com o que já foi dito.
pub fn pedido_debate(tema: &str, lado: &str, historico: &[(String, String)]) -> String {
    let mut s = format!("Debate sobre: {tema}\nVocê defende: {lado}.\n");
    if historico.is_empty() {
        s.push_str("\nAbra o debate com seus melhores argumentos, em até 3 parágrafos.");
    } else {
        s.push_str("\nO que já foi dito:\n");
        for (quem, fala) in historico {
            s.push_str(&format!("\n{quem}: {fala}\n"));
        }
        s.push_str(
            "\nResponda aos argumentos do outro lado e reforce os seus, em até 3 parágrafos. \
             Admita o que estiver certo do outro lado.",
        );
    }
    s
}

/// O pedido ao juiz do debate.
pub fn pedido_conclusao(tema: &str, historico: &[(String, String)]) -> String {
    let mut s = format!("Você é o juiz de um debate sobre: {tema}\n");
    for (quem, fala) in historico {
        s.push_str(&format!("\n{quem}: {fala}\n"));
    }
    s.push_str(
        "\nConclua: o que ficou demonstrado, o que segue em aberto e sua recomendação final.",
    );
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maioria_e_veredito() {
        let r = vec!["403.".to_string(), "  403 ".into(), "400".into()];
        assert_eq!(maioria(&r), Some((0, 2)));
        assert_eq!(maioria(&["a".into(), "b".into()]), Some((0, 1)));
        assert_eq!(maioria(&[]), None);
        let p = pedido_juiz(
            "quanto?",
            &[("a".into(), "1".into()), ("b".into(), "2".into())],
        );
        assert!(p.contains("[2] (b)"), "{p}");
        assert_eq!(
            ler_veredito("ok {\"escolha\": 2, \"motivo\": \"certo\"}", 2),
            Some((1, "certo".into()))
        );
        assert_eq!(ler_veredito("{\"escolha\": 3}", 2), None);
        assert!(pedido_debate("x", "sim", &[]).contains("Abra"));
        let h = vec![("A".to_string(), "argumento".to_string())];
        assert!(pedido_debate("x", "não", &h).contains("A: argumento"));
        assert!(pedido_conclusao("x", &h).contains("juiz"));
    }
}
