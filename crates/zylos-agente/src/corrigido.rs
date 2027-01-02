//! F110.5: quais respostas usaram um texto que a pessoa depois corrigiu.
//!
//! Só se comparam palavras e números, sem modelo: a frase da resposta, o trecho que ela citou
//! (como era) e a página (como está). A resposta entra na lista quando repete algo que saiu da
//! frase citada. Quem citou a mesma página por outro motivo fica de fora.

use std::collections::BTreeSet;

use crate::decisao_forma::sem_acento;
use crate::origens::valores;

/// O que mudou na frase que a resposta usou.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mudanca {
    pub antes: String,
    /// Como a frase está agora. `None`: saiu da página.
    pub agora: Option<String>,
}

/// Palavras de ligação: trocar uma delas não muda a informação. Sem acento e em minúsculas.
const VAZIAS: &[&str] = &[
    "a", "ao", "aos", "as", "com", "como", "da", "das", "de", "do", "dos", "e", "em", "era",
    "esta", "foi", "mais", "na", "nas", "no", "nos", "o", "os", "ou", "para", "pela", "pelo",
    "por", "que", "r", "se", "sera", "ser", "sua", "seu", "um", "uma",
];

/// Os números (com `5 mil` valendo 5000) e as palavras que dizem algo.
fn partes(frase: &str) -> BTreeSet<String> {
    let dobrada = sem_acento(&frase.to_lowercase());
    let mut p = valores(frase);
    let com_mil = !p.is_empty();
    p.extend(
        dobrada
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty() && !w.contains(|c: char| c.is_ascii_digit()))
            .filter(|w| !VAZIAS.contains(w))
            .filter(|w| !(com_mil && matches!(*w, "mil" | "milhao" | "milhoes")))
            .map(str::to_string),
    );
    p
}

/// As frases do texto. O ponto de `5.000` não corta: só o que tem espaço depois.
fn frases(texto: &str) -> Vec<&str> {
    let mut f = Vec::new();
    for linha in texto.lines() {
        let mut resto = linha;
        while let Some(i) = [". ", "! ", "? ", "; "]
            .iter()
            .filter_map(|c| resto.find(c))
            .min()
        {
            f.push(&resto[..i]);
            resto = &resto[i + 2..];
        }
        f.push(resto);
    }
    f.retain(|x| x.contains(char::is_alphanumeric));
    f
}

/// Só letras e números, para achar uma frase que mudou de pontuação ou de lugar.
fn corrido(texto: &str) -> String {
    let t = sem_acento(&texto.to_lowercase());
    let palavras: Vec<&str> = t
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .collect();
    palavras.join(" ")
}

/// Se a frase `dito`, que citou `trecho`, repete algo que já não está na página (`atual`).
pub fn usou_o_antigo(dito: &str, trecho: &str, atual: &str) -> Option<Mudanca> {
    let dito = partes(dito);
    let pagina = corrido(atual);
    let agora: Vec<(&str, BTreeSet<String>)> =
        frases(atual).into_iter().map(|f| (f, partes(f))).collect();
    let (ficaram, mudaram): (Vec<&str>, Vec<&str>) = frases(trecho)
        .into_iter()
        .partition(|f| pagina.contains(&corrido(f)));
    let ficou: BTreeSet<String> = ficaram.into_iter().flat_map(partes).collect();
    mudaram.into_iter().find_map(|antes| {
        let era = partes(antes);
        let nova = agora
            .iter()
            .map(|(f, p)| (*f, p, p.intersection(&era).count()))
            // Uma palavra em comum não faz de outra frase a versão nova desta.
            .filter(|(_, p, n)| *n > 0 && 3 * n >= era.len().min(p.len()))
            .max_by_key(|(_, _, n)| *n);
        let vazio = BTreeSet::new();
        let hoje = nova.map_or(&vazio, |(_, p, _)| p);
        let saiu: BTreeSet<&String> = era.difference(hoje).filter(|p| dito.contains(*p)).collect();
        // O que saiu desta frase mas está noutra que não mudou só conta se a resposta fala desta.
        let do_assunto = era.iter().any(|p| dito.contains(p) && !saiu.contains(p));
        let usou = saiu.iter().any(|p| do_assunto || !ficou.contains(*p));
        usou.then(|| Mudanca {
            antes: antes.trim().to_string(),
            agora: nova.map(|(f, _, _)| f.trim().to_string()),
        })
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    const ANTES: &str = "O aluguel da sala é R$ 5 mil. A entrega fica para maio. O pagamento é em maio.\n- Contato: Marina";
    const AGORA: &str = "O aluguel da sala é R$ 6.200,00. A entrega fica para junho. O pagamento é em maio.\n- Contato: Marina";

    #[test]
    fn so_a_frase_que_repete_o_que_saiu() {
        let m = |dito| usou_o_antigo(dito, ANTES, AGORA);
        assert_eq!(
            m("O aluguel está em R$ 5.000,00"),
            Some(Mudanca {
                antes: "O aluguel da sala é R$ 5 mil".into(),
                agora: Some("O aluguel da sala é R$ 6.200,00".into()),
            })
        );
        assert!(m("A entrega ficou para maio").is_some());
        // Do mesmo trecho, mas do que não mudou.
        assert_eq!(m("O pagamento é em maio"), None);
        assert_eq!(m("O contato é a Marina"), None);
        // Já usava o valor novo, ou não disse o valor.
        assert_eq!(m("A entrega fica para junho"), None);
        assert_eq!(m("Há um aluguel de sala"), None);
    }

    #[test]
    fn mudar_de_lugar_ou_de_pontuacao_nao_e_corrigir() {
        let virou = "Contato: marina\n\nA entrega fica para maio; o pagamento é em maio\n\nO aluguel da sala é R$ 5 mil!";
        for dito in ["O aluguel é de 5 mil", "A entrega fica para maio"] {
            assert_eq!(usou_o_antigo(dito, ANTES, virou), None);
        }
    }

    #[test]
    fn o_que_foi_apagado_sai_sem_versao_nova() {
        let m = usou_o_antigo("O contato é a Marina", ANTES, "O pagamento é em maio.").unwrap();
        assert_eq!((m.antes.as_str(), m.agora), ("- Contato: Marina", None));
    }
}
