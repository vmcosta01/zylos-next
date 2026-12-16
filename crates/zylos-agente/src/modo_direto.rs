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

/// Confere a resposta e devolve os problemas.
pub fn conferir(resposta: &str) -> Vec<Problema> {
    let mut problemas = Vec::new();
    if let Some(termo) = primeira_linha(resposta).and_then(casa_abertura) {
        problemas.push(Problema::Abertura(termo.to_string()));
    }
    if let Some(termo) = ultima_linha(resposta).and_then(casa_despedida) {
        problemas.push(Problema::Despedida(termo.to_string()));
    }
    if passos_sem_numero(resposta) {
        problemas.push(Problema::PassosSemNumero);
    }
    problemas
}

/// Tira a abertura curta e a despedida; devolve o resto aparado.
pub fn aparar(resposta: &str) -> String {
    let linhas: Vec<&str> = resposta.lines().collect();
    let mut inicio = 0;
    let mut fim = linhas.len();
    if let Some(i) = linhas.iter().position(|l| !l.trim().is_empty()) {
        let linha = linhas[i].trim();
        if linha.chars().count() < 40 && casa_abertura(linha).is_some() {
            inicio = i + 1;
        }
    }
    if let Some(i) = linhas.iter().rposition(|l| !l.trim().is_empty()) {
        if i >= inicio && casa_despedida(linhas[i].trim()).is_some() {
            fim = i;
        }
    }
    if inicio >= fim {
        return String::new();
    }
    linhas[inicio..fim].join("\n").trim().to_string()
}

fn primeira_linha(resposta: &str) -> Option<&str> {
    resposta.lines().map(str::trim).find(|l| !l.is_empty())
}

fn ultima_linha(resposta: &str) -> Option<&str> {
    resposta
        .lines()
        .map(str::trim)
        .rev()
        .find(|l| !l.is_empty())
}

/// Abertura no começo da linha, seguida de fim, espaço ou pontuação.
fn casa_abertura(linha: &str) -> Option<&'static str> {
    let baixa = linha.to_lowercase();
    ABERTURAS.iter().copied().find(|termo| {
        baixa.starts_with(termo)
            && baixa[termo.len()..]
                .chars()
                .next()
                .is_none_or(|c| c == ' ' || PONTUACAO.contains(&c))
    })
}

/// Despedida contida na linha.
fn casa_despedida(linha: &str) -> Option<&'static str> {
    let baixa = linha.to_lowercase();
    DESPEDIDAS
        .iter()
        .copied()
        .find(|termo| baixa.contains(termo))
}

/// 3 ou mais linhas seguidas com "- " ou "* " numa resposta que fala de passos.
fn passos_sem_numero(resposta: &str) -> bool {
    let baixa = resposta.to_lowercase();
    if !(baixa.contains("passo") || baixa.contains("primeiro")) {
        return false;
    }
    let mut seguidas = 0;
    for linha in resposta.lines() {
        let l = linha.trim_start();
        if l.starts_with("- ") || l.starts_with("* ") {
            seguidas += 1;
            if seguidas >= 3 {
                return true;
            }
        } else {
            seguidas = 0;
        }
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
    fn oito_passos_nao_e_abertura() {
        assert!(conferir("Oito passos").is_empty());
    }
}
