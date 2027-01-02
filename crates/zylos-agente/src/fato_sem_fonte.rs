//! 68.15: em pergunta de fato, dado específico que não veio de fonte nenhuma volta ao modelo uma
//! vez, para buscar ou dizer que não sabe (arXiv 2509.06861: pensar mais não resolve, o ganho
//! vem de abster-se). Na dúvida, não reclama.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use regex::Regex;
use zylos_verification::citacao::numeros;

use crate::itens_pedido::sem_acento;

/// Começo da nota que volta ao modelo.
pub const NOTA: &str = "[fato sem fonte]";

/// O que fazer com a resposta.
pub enum Decisao {
    /// Sai, com o aviso à pessoa se houver.
    Entregar(Option<String>),
    Voltar(String),
}

const MAX_PERGUNTA: usize = 600;
const MAX_DADOS: usize = 5;

static RE_FATO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\b(?:quando|(?:em )?que (?:ano|data|dia|mes)|quem|quant[oa]s?|quais|qual)\b|\bo que diz(?:em)? (?:o|a|os|as) (?:artigo|lei|sumula)",
    )
    .expect("regex")
});
static RE_QUAL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\b(?:qual|quais)\s+(?:\S+\s+){0,4}(?:data|ano|valor|preco|numero|prazo|artigo|lei|sumula|telefone|endereco|populacao|taxa|indice|percentual|aliquota|nome|autor|relator|capital|altura|distancia|idade|salario|versao|tamanho|cnpj)s?\b",
    )
    .expect("regex")
});
static RE_OUTRA_COISA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\d\s*[-+*/x×÷%]\s*\d|\bquanto (?:e|da)\b.*\d.*\d|\b(?:voce acha|devo|deveria|vale a pena|melhor|sua opiniao|recomenda|sugere|escreva|crie|invente|imagine|suponha|exemplo|historia|traduza|quando (?:eu|for|voce)|me avise|quem sou|quem e voce)\b",
    )
    .expect("regex")
});
static RE_ADMITE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\bnao (?:sei|tenho certeza|tenho ess[ea] (?:informacao|dado)|encontrei|achei|localizei|consegui (?:confirmar|verificar|encontrar)|posso confirmar)\b|\bde (?:memoria|cabeca)\b|\bsem (?:conferir|confirmacao)\b|\bconfira\b|\brecomendo (?:conferir|verificar|confirmar)\b|\bposso estar (?:enganad[oa]|errad[oa])\b",
    )
    .expect("regex")
});
static RE_NAO_ACHOU: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\bnao (?:sei|tenho ess[ea] (?:informacao|dado)|encontrei|achei|localizei|consegui (?:encontrar|achar|localizar))\b",
    )
    .expect("regex")
});
static RE_MARCA_DE_LISTA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*\d{1,3}[.)]\s+").expect("regex"));

/// A pergunta pede um dado específico, e não conta, opinião nem criação?
pub fn pergunta_de_fato(pergunta: &str) -> bool {
    if pergunta.chars().count() > MAX_PERGUNTA {
        return false;
    }
    let p = sem_acento(pergunta);
    // "qual" sozinho é amplo demais: só vale perto de um dado (`RE_QUAL`).
    let fato = RE_FATO
        .find_iter(&p)
        .any(|m| !matches!(m.as_str(), "qual" | "quais"));
    (fato || RE_QUAL.is_match(&p)) && !RE_OUTRA_COISA.is_match(&p)
}

/// Os dados da resposta que não estão em `conhecido`, na ordem, até cinco.
pub fn sem_origem(pergunta: &str, resposta: &str, conhecido: &str) -> Vec<String> {
    let ja_ditos = numeros(conhecido);
    let mut vistos = BTreeSet::new();
    let mut achados = Vec::new();
    let mut prosa = Vec::new();
    let mut em_bloco = false;
    for linha in resposta.lines() {
        if linha.trim_start().starts_with("```") {
            em_bloco = !em_bloco;
        } else if !em_bloco {
            prosa.push(RE_MARCA_DE_LISTA.replace(linha, ""));
        }
    }
    for linha in &prosa {
        for n in numeros(linha) {
            let especifico = n.chars().filter(char::is_ascii_digit).count() >= 2;
            if especifico && !ja_ditos.contains(&n) && vistos.insert(n.clone()) {
                achados.push(n);
            }
        }
    }
    let p = sem_acento(pergunta);
    if ["quem", "autor", "relator"].iter().any(|w| p.contains(w)) {
        let conhecido = sem_acento(conhecido);
        for nome in prosa.iter().flat_map(|l| nomes_proprios(l)) {
            let ultimo = sem_acento(nome.rsplit(' ').next().unwrap_or(""));
            if !conhecido.contains(&ultimo) && vistos.insert(nome.clone()) {
                achados.push(nome);
            }
        }
    }
    achados.truncate(MAX_DADOS);
    achados
}

/// Nomes de 2 a 6 palavras com inicial maiúscula, com "da", "de", "dos" no meio.
fn nomes_proprios(linha: &str) -> Vec<String> {
    let mut nomes = Vec::new();
    let mut atual: Vec<&str> = Vec::new();
    // O ponto final fecha o último nome.
    for palavra in linha.split_whitespace().chain(["."]) {
        let limpa = palavra.trim_matches(|c: char| !c.is_alphanumeric());
        let maiuscula = limpa.chars().next().is_some_and(char::is_uppercase);
        let liga = matches!(limpa, "da" | "de" | "do" | "dos" | "das" | "e") && !atual.is_empty();
        if maiuscula || liga {
            atual.push(limpa);
        }
        if !(maiuscula || liga) || palavra.ends_with(['.', ',', ';', ':', '!', '?', ')']) {
            while atual
                .last()
                .is_some_and(|p| p.chars().next().is_some_and(char::is_lowercase))
            {
                atual.pop();
            }
            if (2..=6).contains(&atual.len()) {
                nomes.push(atual.join(" "));
            }
            atual.clear();
        }
    }
    nomes
}

/// A resposta já diz que não sabe ou que não conferiu?
pub fn admite(resposta: &str) -> bool {
    RE_ADMITE.is_match(&sem_acento(resposta))
}

/// A resposta diz que não achou? Os avisos que o zylos põe no fim não contam.
pub fn nao_achou(resposta: &str) -> bool {
    let do_modelo = resposta.split("⚠️ Aviso:").next().unwrap_or_default();
    RE_NAO_ACHOU.is_match(&sem_acento(do_modelo))
}

/// Decide se entrega a resposta ou volta ao modelo uma vez.
pub fn decidir(
    pergunta: &str,
    resposta: &str,
    conhecido: &str,
    buscas: &[&str],
    ja_voltou: &mut bool,
) -> Decisao {
    if !pergunta_de_fato(pergunta) || admite(resposta) {
        return Decisao::Entregar(None);
    }
    let dados = sem_origem(pergunta, resposta, conhecido);
    if dados.is_empty() {
        return Decisao::Entregar(None);
    }
    if !*ja_voltou {
        *ja_voltou = true;
        return Decisao::Voltar(nota(&dados, buscas));
    }
    Decisao::Entregar(Some(aviso(&dados)))
}

/// Nota pedindo ao modelo que busque a fonte antes de responder.
fn nota(dados: &[String], buscas: &[&str]) -> String {
    let mut s = format!(
        "{NOTA} A resposta traz dados que não vieram de nenhuma fonte desta conversa: {}.",
        dados.join("; ")
    );
    if !buscas.is_empty() {
        let lista: Vec<String> = buscas.iter().map(|b| format!("`{b}`")).collect();
        s.push_str(&format!(
            " Procure com estas ferramentas: {}. Responda com o que achar.",
            lista.join(", ")
        ));
    }
    s.push_str(
        " Se não achar, responda que não sabe ou não conseguiu confirmar, em vez de adivinhar. Pensar mais não resolve. Devolva a resposta inteira sem comentar esta conferência.",
    );
    s
}

/// Aviso à pessoa quando a resposta sai de memória.
fn aviso(dados: &[String]) -> String {
    format!(
        "⚠️ Aviso: respondi de memória, sem conferir em nenhuma fonte: {}. Confira antes de usar.",
        dados.join("; ")
    )
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nao_achou_nao_conta_o_aviso_do_zylos_nem_pedido_de_conferir() {
        assert!(nao_achou("Não encontrei esse telefone."));
        assert!(nao_achou("Não consegui achar."));
        assert!(nao_achou(
            "Não achei a resposta.\n\n⚠️ Aviso: o modelo respondeu isto."
        ));
        assert!(!nao_achou("É R$ 5 mil. Confira com a dona."));
        assert!(!nao_achou(
            "É R$ 5 mil.\n\n⚠️ Aviso: não achei a fonte; confira."
        ));
    }

    #[test]
    fn ano_sem_origem_volta_e_depois_avisa() {
        let pergunta = "Em que ano saiu a lei X?";
        let resposta = "A lei X saiu em 1987.";
        let mut ja_voltou = false;
        match decidir(
            pergunta,
            resposta,
            "pergunta sobre a lei X",
            &["web"],
            &mut ja_voltou,
        ) {
            Decisao::Voltar(n) => {
                assert!(n.starts_with(NOTA));
                assert!(n.contains("1987"));
            }
            Decisao::Entregar(_) => panic!("esperava voltar"),
        }
        match decidir(
            pergunta,
            resposta,
            "pergunta sobre a lei X",
            &["web"],
            &mut ja_voltou,
        ) {
            Decisao::Entregar(Some(a)) => {
                assert!(a.contains("1987"));
                assert!(a.contains("Confira antes de usar."));
            }
            _ => panic!("esperava aviso"),
        }
    }

    #[test]
    fn numero_na_conversa_nao_reclama() {
        let mut ja_voltou = false;
        match decidir(
            "Em que ano saiu a lei X?",
            "A lei X saiu em 1987.",
            "a lei X saiu em 1987",
            &[],
            &mut ja_voltou,
        ) {
            Decisao::Entregar(None) => {}
            _ => panic!("esperava entregar sem aviso"),
        }
    }

    #[test]
    fn resposta_que_admite_nao_reclama() {
        let mut ja_voltou = false;
        match decidir(
            "Em que ano saiu a lei X?",
            "Não sei, não consegui confirmar o ano.",
            "",
            &[],
            &mut ja_voltou,
        ) {
            Decisao::Entregar(None) => {}
            _ => panic!("esperava entregar sem aviso"),
        }
    }

    #[test]
    fn conta_opiniao_criacao_e_condicional_nao_sao_fato() {
        assert!(!pergunta_de_fato("Quanto é 2 + 2?"));
        assert!(!pergunta_de_fato("Você acha que devo mudar de emprego?"));
        assert!(!pergunta_de_fato("Escreva uma história sobre um gato."));
        assert!(!pergunta_de_fato("Me avise quando eu chegar."));
    }

    #[test]
    fn nome_inventado_e_pego_e_presente_nao() {
        let pergunta = "Quem foi o relator do projeto?";
        let mut ja_voltou = false;
        match decidir(
            pergunta,
            "O relator foi João da Silva.",
            "pergunta sobre o relator",
            &[],
            &mut ja_voltou,
        ) {
            Decisao::Voltar(n) => assert!(n.contains("João da Silva")),
            _ => panic!("esperava voltar"),
        }
        let mut ja_voltou = false;
        match decidir(
            pergunta,
            "O relator foi João da Silva.",
            "o relator João da Silva",
            &[],
            &mut ja_voltou,
        ) {
            Decisao::Entregar(None) => {}
            _ => panic!("esperava entregar sem aviso"),
        }
    }

    #[test]
    fn resposta_sem_dado_especifico_nao_reclama() {
        let mut ja_voltou = false;
        match decidir(
            "Qual é a capital do Brasil?",
            "Brasília.",
            "pergunta sobre a capital",
            &[],
            &mut ja_voltou,
        ) {
            Decisao::Entregar(None) => {}
            _ => panic!("esperava entregar sem aviso"),
        }
    }

    #[test]
    fn lista_numerada_nao_conta_como_numero() {
        let mut ja_voltou = false;
        match decidir(
            "Em que ano saiu a lei X?",
            "1. Primeiro item.\n2. Segundo item.",
            "",
            &[],
            &mut ja_voltou,
        ) {
            Decisao::Entregar(None) => {}
            _ => panic!("esperava entregar sem aviso"),
        }
    }

    #[test]
    fn o_que_e_e_o_que_nao_e_pergunta_de_fato() {
        for p in [
            "Quem é o relator do caso?",
            "Qual é o prazo?",
            "Qual o valor atual do teto do INSS?",
            "O que diz o artigo 5 da Constituição?",
        ] {
            assert!(pergunta_de_fato(p), "{p}");
        }
        for p in [
            "Quem é você?",
            "Qual sua cor preferida?",
            "Quanto dá 15 x 30?",
            "Explique a penhora.",
            "Qual a melhor data para viajar?",
        ] {
            assert!(!pergunta_de_fato(p), "{p}");
        }
    }

    #[test]
    fn nome_nao_junta_duas_frases_e_dado_de_dez_itens_e_ignorado() {
        let r = "Foi o ministro Pedro Souza. Ele votou.\n12. Outro item";
        assert_eq!(sem_origem("Quem foi o relator?", r, ""), ["Pedro Souza"]);
    }
}
