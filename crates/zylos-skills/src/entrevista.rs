//! Entrevista de tarefa (F47.1): 8 perguntas feitas uma por vez viram um SKILL.md de 7 seções.
//! O texto sai como rascunho; só vira skill ativa depois do aceite, pelo fluxo de rascunhos de
//! `skills.propor` (a ferramenta `skills.da_entrevista` e o `zylos entrevistar` usam este módulo).

/// Perguntas da entrevista, na ordem: (chave, pergunta).
pub const PERGUNTAS: [(&str, &str); 8] = [
    (
        "gatilho",
        "O que dispara a tarefa e quando ela deve ser feita?",
    ),
    ("apps", "Que programas, sites ou ferramentas você usa?"),
    (
        "entradas",
        "O que você recebe ou junta antes de começar (arquivos, dados, mensagens)?",
    ),
    ("passos", "Quais são os passos, na ordem?"),
    ("julgamentos", "Onde você decide algo e como decide?"),
    (
        "excecoes",
        "O que costuma dar errado ou fugir do normal, e o que fazer?",
    ),
    ("saida", "O que sai no fim e para quem vai?"),
    ("pronto", "Como você sabe que ficou pronto e certo?"),
];

/// Seções do SKILL.md gerado, na ordem. A última é a autoconferência que o lint da 44.9 exige.
pub const SECOES: [&str; 7] = [
    "Quando usar",
    "Ferramentas e entradas",
    "Passos",
    "Decisões",
    "Exceções",
    "Saída",
    "Autoconferência",
];

/// Uma linha da resposta pronta para o corpo: `#` no começo não vira título e linha com número
/// ganha a origem dele (a entrevista), como o lint pede.
fn linha(l: &str) -> String {
    let l = if l.starts_with('#') {
        format!(" {l}")
    } else {
        l.to_string()
    };
    if l.chars().any(|c| c.is_ascii_digit()) {
        format!("{l} (fonte: entrevista)")
    } else {
        l
    }
}

fn bloco(resposta: &str) -> String {
    resposta
        .trim()
        .lines()
        .map(linha)
        .collect::<Vec<_>>()
        .join("\n")
}

/// Monta o SKILL.md (sem o cabeçalho `---`) a partir das 8 respostas, na ordem de [`PERGUNTAS`].
pub fn montar(respostas: &[String]) -> Result<String, String> {
    if respostas.len() != PERGUNTAS.len() {
        return Err(format!(
            "esperava {} respostas, recebi {}",
            PERGUNTAS.len(),
            respostas.len()
        ));
    }
    if let Some(i) = respostas.iter().position(|r| r.trim().is_empty()) {
        return Err(format!(
            "falta a resposta da pergunta {}: {}",
            i + 1,
            PERGUNTAS[i].1
        ));
    }
    let conferir: Vec<String> = respostas[7]
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| format!("- {}", linha(l.trim())))
        .collect();
    let corpos = [
        bloco(&respostas[0]),
        format!(
            "Ferramentas: {}\n\nEntradas: {}",
            bloco(&respostas[1]),
            bloco(&respostas[2])
        ),
        bloco(&respostas[3]),
        bloco(&respostas[4]),
        bloco(&respostas[5]),
        bloco(&respostas[6]),
        format!("Antes de entregar, confira:\n\n{}", conferir.join("\n")),
    ];
    let md: Vec<String> = SECOES
        .iter()
        .zip(corpos)
        .map(|(s, c)| format!("## {s}\n\n{c}"))
        .collect();
    Ok(format!("{}\n", md.join("\n\n")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roteiro() -> Vec<String> {
        [
            "Toda segunda de manhã, quando chega a planilha da semana.",
            "Navegador e editor de texto.",
            "A planilha da semana.",
            "1. Abro a planilha\n2. Confiro os totais\n3. Envio o resumo",
            "Se um total diverge, confiro linha por linha antes de seguir.",
            "Se a planilha não chegou, aviso o time e uso a do mês passado.",
            "# Resumo por e-mail para o time.",
            "Os totais batem\nO e-mail foi enviado",
        ]
        .map(String::from)
        .to_vec()
    }

    #[test]
    fn gera_as_7_secoes_na_ordem_e_passa_no_lint() {
        let md = montar(&roteiro()).unwrap();
        let titulos: Vec<&str> = md.lines().filter_map(|l| l.strip_prefix("## ")).collect();
        assert_eq!(titulos, SECOES);
        assert!(md.contains("\n # Resumo por e-mail"), "{md}");
        assert!(
            md.ends_with("- Os totais batem\n- O e-mail foi enviado\n"),
            "{md}"
        );
        let achados = crate::escrita::lint(&md);
        assert!(achados.iter().all(|a| !a.bloqueia), "{achados:?}");
    }

    #[test]
    fn numero_ganha_a_origem() {
        let mut r = roteiro();
        r[3] = "Leva 30% do dia.".into();
        r[7] = "Confiro 3x".into();
        let md = montar(&r).unwrap();
        assert!(md.contains("Leva 30% do dia. (fonte: entrevista)"));
        assert!(md.contains("- Confiro 3x (fonte: entrevista)"));
        assert!(crate::escrita::lint(&md).iter().all(|a| !a.bloqueia));
    }

    #[test]
    fn resposta_que_falta_e_recusada() {
        let mut r = roteiro();
        r[4] = "   ".into();
        let erro = montar(&r).unwrap_err();
        assert!(
            erro.contains("pergunta 5") && erro.contains(PERGUNTAS[4].1),
            "{erro}"
        );
        assert!(montar(&roteiro()[..7]).is_err());
    }
}
