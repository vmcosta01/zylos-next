//! F65.18: modo de resposta direto (ação primeiro, passos numerados, sem abertura nem
//! despedida), com conferência automática.

/// Instrução de sistema do modo direto.
pub const INSTRUCAO: &str = "\
Comece pela ação ou pela resposta, sem preâmbulo.
Quando houver mais de um passo, use passos numerados.
Não faça introdução nem elogio à pergunta.
Não resuma o pedido nem se despeça.
Use frases curtas e diretas.";

/// Problemas achados numa resposta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problema {
    /// Abertura na primeira linha; guarda o termo.
    Abertura(String),
    /// Despedida na última linha; guarda o termo.
    Despedida(String),
    /// Lista de passos sem numeração.
    PassosSemNumero,
}

/// Termos de abertura (minúsculas).
const ABERTURAS: [&str; 15] = [
    "claro",
    "com certeza",
    "certamente",
    "ótima pergunta",
    "boa pergunta",
    "olá",
    "oi",
    "entendi",
    "vamos lá",
    "sure",
    "of course",
    "great question",
    "certainly",
    "absolutely",
    "hello",
];

/// Termos de despedida (minúsculas).
const DESPEDIDAS: [&str; 8] = [
    "espero ter ajudado",
    "qualquer dúvida",
    "fico à disposição",
    "se precisar de mais",
    "bons estudos",
    "hope this helps",
    "let me know if",
    "feel free to",
];

/// Pontuação aceita depois de uma abertura.
const PONTUACAO: [char; 5] = ['!', ',', '.', ':', '—'];

/// Confere a resposta e devolve os problemas (linhas dentro de cerca de código não contam).
pub fn conferir(resposta: &str) -> Vec<Problema> {
    let mut problemas = Vec::new();
    if let Some((_, l)) = primeira_linha(resposta) {
        if let Some((termo, _)) = casa_abertura(l) {
            problemas.push(Problema::Abertura(termo.to_string()));
        }
    }
    if let Some(termo) = ultima_linha(resposta).and_then(|(_, l)| casa_despedida(l)) {
        problemas.push(Problema::Despedida(termo.to_string()));
    }
    if passos_sem_numero(resposta) {
        problemas.push(Problema::PassosSemNumero);
    }
    problemas
}

/// Tira a abertura (fica o resto da linha) e a despedida curta; devolve o resto aparado.
pub fn aparar(resposta: &str) -> String {
    let mut linhas: Vec<String> = resposta.lines().map(str::to_string).collect();
    if let Some((i, _)) = ultima_linha(resposta).filter(|(_, l)| casa_despedida(l).is_some()) {
        linhas.truncate(i);
    }
    if let Some((i, l)) = primeira_linha(resposta) {
        if let Some((_, depois)) = casa_abertura(l) {
            if i < linhas.len() {
                linhas[i] = l[depois..].trim().to_string();
            }
        }
    }
    linhas.join("\n").trim().to_string()
}

/// Devolve (índice da linha, linha) apenas das linhas fora de cerca de código.
/// Uma linha cujo trim_start começa com "```" alterna dentro/fora e não entra no resultado.
fn fora_de_cerca(resposta: &str) -> Vec<(usize, &str)> {
    let mut fora = Vec::new();
    let mut dentro = false;
    for (i, linha) in resposta.lines().enumerate() {
        if linha.trim_start().starts_with("```") {
            dentro = !dentro;
            continue;
        }
        if !dentro {
            fora.push((i, linha));
        }
    }
    fora
}

/// Primeira linha não vazia, só se estiver fora de cerca de código (aparada).
fn primeira_linha(resposta: &str) -> Option<(usize, &str)> {
    let (i, _) = resposta
        .lines()
        .enumerate()
        .find(|(_, l)| !l.trim().is_empty())?;
    fora_de_cerca(resposta)
        .into_iter()
        .find(|&(j, _)| j == i)
        .map(|(j, l)| (j, l.trim()))
}

/// Última linha não vazia, só se estiver fora de cerca de código (aparada).
fn ultima_linha(resposta: &str) -> Option<(usize, &str)> {
    let (i, _) = resposta
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .last()?;
    fora_de_cerca(resposta)
        .into_iter()
        .find(|&(j, _)| j == i)
        .map(|(j, l)| (j, l.trim()))
}

/// Tenta casar uma das `ABERTURAS` no começo de `linha` (comparação em minúsculas),
/// exigindo fim de linha, espaço ou `PONTUACAO` em seguida; devolve o termo e o
/// índice em bytes na linha original depois do termo e da pontuação e espaços seguintes.
fn casa_abertura(linha: &str) -> Option<(&'static str, usize)> {
    for &termo in ABERTURAS.iter() {
        let n = termo.chars().count();
        let fim_termo = match linha.char_indices().nth(n) {
            Some((i, _)) => i,
            None => linha.len(),
        };
        if linha[..fim_termo].to_lowercase() != termo {
            continue;
        }
        match linha[fim_termo..].chars().next() {
            None | Some(' ') => {}
            Some(c) if PONTUACAO.contains(&c) => {}
            _ => continue,
        }
        let mut idx = fim_termo;
        for (i, c) in linha[fim_termo..].char_indices() {
            if PONTUACAO.contains(&c) || c == ' ' {
                idx = fim_termo + i + c.len_utf8();
            } else {
                break;
            }
        }
        return Some((termo, idx));
    }
    None
}

/// Despedida contida numa linha curta (linha longa é conteúdo, não despedida).
fn casa_despedida(linha: &str) -> Option<&'static str> {
    if linha.chars().count() >= 60 {
        return None;
    }
    let baixa = linha.to_lowercase();
    DESPEDIDAS
        .iter()
        .copied()
        .find(|termo| baixa.contains(termo))
}

/// 3 ou mais linhas seguidas com "- " ou "* " (fora de cerca) numa resposta que fala de passos.
fn passos_sem_numero(resposta: &str) -> bool {
    let baixa = resposta.to_lowercase();
    if !(baixa.contains("passo") || baixa.contains("primeiro")) {
        return false;
    }
    let mut seguidas = 0;
    let mut anterior: Option<usize> = None;
    for (i, linha) in fora_de_cerca(resposta) {
        let l = linha.trim_start();
        let item = l.starts_with("- ") || l.starts_with("* ");
        seguidas = if item && anterior.is_some_and(|a| a + 1 == i) {
            seguidas + 1
        } else if item {
            1
        } else {
            0
        };
        if seguidas >= 3 {
            return true;
        }
        anterior = Some(i);
    }
    false
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cinco_respostas_diretas_passam() {
        for r in [
            "1. Abra o terminal.\n2. Rode `cargo test`.",
            "Use `git stash`.",
            "O arquivo fica em `docs/`.",
            "Reinicie o serviço com `systemctl restart x`.",
            "Não: a função é pura.",
        ] {
            assert!(conferir(r).is_empty(), "{r}");
        }
    }

    #[test]
    fn acha_abertura() {
        assert_eq!(
            conferir("Claro! Veja:\n1. Faça X."),
            vec![Problema::Abertura("claro".into())]
        );
    }

    #[test]
    fn acha_despedida() {
        assert_eq!(
            conferir("Rode X.\nEspero ter ajudado!"),
            vec![Problema::Despedida("espero ter ajudado".into())]
        );
    }

    #[test]
    fn acha_passos_sem_numero() {
        let p = conferir("Primeiro passo:\n- a\n- b\n- c");
        assert!(p.contains(&Problema::PassosSemNumero));
    }

    #[test]
    fn aparar_tira_abertura_e_despedida() {
        assert_eq!(
            aparar("Claro!\nRode X.\nQualquer dúvida, chame."),
            "Rode X."
        );
    }

    #[test]
    fn aparar_mantem_o_resto_da_linha_de_abertura() {
        assert_eq!(
            aparar("Claro! O erro está no parser."),
            "O erro está no parser."
        );
    }

    #[test]
    fn linha_longa_e_codigo_nao_sao_despedida() {
        let longa = "Rode X.\nSe precisar de mais memória, aumente o limite no arquivo de config.";
        assert!(conferir(longa).is_empty());
        assert_eq!(aparar(longa), longa);
        let codigo = "Use isto:\n```\n// feel free to adjust\n```";
        assert!(conferir(codigo).is_empty());
        assert_eq!(aparar(codigo), codigo);
    }

    #[test]
    fn oito_passos_nao_e_abertura() {
        assert!(conferir("Oito passos").is_empty());
    }
}
