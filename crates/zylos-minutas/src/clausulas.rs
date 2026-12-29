//! A cobertura da revisão (F83.4): toda cláusula do contrato precisa de um parecer, e a que ficou
//! sem aparece no relatório.

use serde::{Deserialize, Serialize};
use zylos_word::vista::Linha;

use crate::mecanica::numero_da_linha;

/// O que a cláusula faz com o lado defendido.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Efeito {
    Favorece,
    Contra,
    #[default]
    #[serde(other)]
    Neutra,
}

impl Efeito {
    /// O nome para uma pessoa ler.
    pub fn nome(self) -> &'static str {
        match self {
            Efeito::Favorece => "favorece",
            Efeito::Contra => "pesa contra",
            Efeito::Neutra => "neutra",
        }
    }
}

/// O parecer de uma cláusula.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Parecer {
    pub clausula: String,
    pub efeito: Efeito,
    pub nota: String,
}

/// O corpo do contrato: o primeiro anexo recomeça a numeração.
fn corpo(linhas: &[Linha]) -> impl Iterator<Item = &Linha> {
    linhas
        .iter()
        .take_while(|l| !l.texto.trim_start().starts_with("ANEXO"))
}

/// Todos os números de cláusula do corpo do contrato.
pub fn todos(linhas: &[Linha]) -> Vec<String> {
    let mut numeros = Vec::new();
    for numero in corpo(linhas).filter_map(numero_da_linha) {
        if !numeros.contains(&numero) {
            numeros.push(numero);
        }
    }
    numeros
}

/// As cláusulas que precisam de parecer: a 3 sai quando existe a 3.1 e ela só traz o título.
pub fn com_conteudo(linhas: &[Linha]) -> Vec<String> {
    let mut numeros = todos(linhas);
    let com_texto: Vec<String> = corpo(linhas)
        .filter(|l| !parece_titulo(&l.texto))
        .filter_map(numero_da_linha)
        .collect();
    let todos = numeros.clone();
    numeros.retain(|n| com_texto.contains(n) || !tem_filha(&todos, n));
    numeros
}

fn tem_filha(todos: &[String], numero: &str) -> bool {
    let comeco = format!("{numero}.");
    todos.iter().any(|outro| outro.starts_with(&comeco))
}

/// Título é curto ou todo em maiúsculas.
fn parece_titulo(texto: &str) -> bool {
    texto.split_whitespace().count() < 8 || !texto.chars().any(char::is_lowercase)
}

/// "Cláusula 3.1", "3.1." e "3.1 e 3.2": só os números.
fn numeros_do_campo(campo: &str) -> impl Iterator<Item = &str> {
    campo
        .split(|c: char| !c.is_ascii_digit() && c != '.')
        .map(|n| n.trim_matches('.'))
        .filter(|n| !n.is_empty())
}

/// As cláusulas que não estão em nenhum dos campos: os dos pareceres e os dos pontos.
pub fn sem_parecer<'a>(
    clausulas: Vec<String>,
    campos: impl Iterator<Item = &'a str>,
) -> Vec<String> {
    let citadas: Vec<&str> = campos.flat_map(numeros_do_campo).collect();
    clausulas
        .into_iter()
        .filter(|n| !citadas.contains(&n.as_str()))
        .collect()
}

/// Os números que os pareceres citam e o contrato não tem.
pub fn inventadas(todos: &[String], pareceres: &[Parecer]) -> Vec<String> {
    let mut saida: Vec<String> = Vec::new();
    for numero in pareceres.iter().flat_map(|p| numeros_do_campo(&p.clausula)) {
        let conhecida = todos.iter().chain(&saida).any(|n| n == numero) || tem_filha(todos, numero);
        if !conhecida {
            saida.push(numero.to_string());
        }
    }
    saida
}

#[cfg(test)]
mod testes {
    use super::*;

    fn linha(numero: Option<&str>, texto: &str) -> Linha {
        Linha {
            numero: numero.map(str::to_string),
            texto: texto.to_string(),
        }
    }

    fn parecer(clausula: &str) -> Parecer {
        Parecer {
            clausula: clausula.into(),
            ..Parecer::default()
        }
    }

    #[test]
    fn so_a_clausula_sem_filhas_precisa_de_parecer() {
        let linhas = [
            linha(None, "CONTRATO"),
            linha(None, "1. DO OBJETO"),
            linha(Some("1.1"), "O serviço."),
            linha(Some("Cláusula 2ª"), "O preço."),
            linha(None, "ANEXO I"),
            linha(None, "1. ITENS"),
            linha(None, "7. OUTROS"),
        ];
        let todos = todos(&linhas);
        assert_eq!(todos, ["1", "1.1", "2"]);
        assert_eq!(com_conteudo(&linhas), ["1.1", "2"]);
        assert_eq!(super::todos(&linhas[..1]), [] as [&str; 0]);
    }

    #[test]
    fn a_mae_com_texto_proprio_tambem_precisa() {
        let linhas = [
            linha(
                Some("3"),
                "A Contratada pode mudar o preço a qualquer tempo:",
            ),
            linha(Some("3.1"), "por carta;"),
            linha(None, "4. DO PRAZO, DA ENTREGA E DAS CONDIÇÕES DE PAGAMENTO"),
            linha(Some("4.1"), "Trinta dias."),
        ];
        assert_eq!(com_conteudo(&linhas), ["3", "3.1", "4.1"]);
    }

    #[test]
    fn a_mae_nao_cobre_as_filhas() {
        let clausulas = || ["3.1", "3.2", "4"].map(String::from).to_vec();
        let falta = |campos: &[&str]| sem_parecer(clausulas(), campos.iter().copied());
        assert_eq!(falta(&["3", "Cláusula 4ª"]), ["3.1", "3.2"]);
        assert_eq!(falta(&["3.1. e 3.2", "4."]), [] as [&str; 0]);
    }

    #[test]
    fn numero_que_o_contrato_nao_tem() {
        let todos = ["3.1".to_string()];
        let pareceres = [parecer("3.1"), parecer("9.9"), parecer("9.9 e 3")];
        assert_eq!(inventadas(&todos, &pareceres), ["9.9"]);
    }

    #[test]
    fn efeito_desconhecido_e_neutro() {
        let lido: Parecer = serde_json::from_str(r#"{"clausula":"1","efeito":"talvez"}"#).unwrap();
        assert_eq!(lido, parecer("1"));
    }
}
