//! Conflito de interesses (F99.5): de que lado estava quem aparece nos processos do escritório e
//! se dois nomes são o mesmo. Só aponta: quem decide se há conflito é a pessoa.

use serde::Serialize;

use crate::djen_parte::{normal, sem_forma};
use crate::mni::{Advogado, Parte};

/// De que lado a parte está, visto do escritório.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Lado {
    /// O advogado do escritório representa a parte.
    Cliente,
    /// No mesmo polo de um cliente, com outro advogado.
    Junto,
    Contrario,
    /// Não dá para saber quem o escritório representa.
    Desconhecido,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Semelhanca {
    Igual,
    /// Um nome traz todas as palavras do outro: pode ser a mesma pessoa.
    Parecido,
}

/// O que a pessoa procurada seria para o escritório.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Papel {
    /// Quem quer contratar.
    Novo,
    /// Contra quem o cliente novo vai.
    Adversario,
}

/// Vale alertar? O novo que já foi parte contrária, ou o adversário que é cliente.
pub fn alerta(papel: Papel, lado: Lado) -> bool {
    matches!(
        (papel, lado),
        (Papel::Novo, Lado::Contrario) | (Papel::Adversario, Lado::Cliente)
    )
}

/// Ligações de nome, que não distinguem ninguém.
const LIGACOES: &[&str] = &["DA", "DAS", "DE", "DO", "DOS", "E"];

/// O nome sem acento, sem forma de empresa e sem ligações.
fn palavras(nome: &str) -> Vec<String> {
    let n = normal(nome);
    // "S.A." vira "S A" na normalização.
    let n = n.strip_suffix(" S A").unwrap_or(&n);
    sem_forma(n)
        .split(' ')
        .filter(|p| !p.is_empty() && !LIGACOES.contains(p))
        .map(str::to_string)
        .collect()
}

pub fn semelhanca(procurado: &str, nome: &str) -> Option<Semelhanca> {
    let (a, b) = (palavras(procurado), palavras(nome));
    if a.is_empty() || b.is_empty() {
        return None;
    }
    if a == b {
        return Some(Semelhanca::Igual);
    }
    let (menor, maior) = if a.len() <= b.len() {
        (&a, &b)
    } else {
        (&b, &a)
    };
    // Uma palavra só ("Maria") está em nome demais.
    (menor.len() >= 2 && menor.iter().all(|p| maior.contains(p))).then_some(Semelhanca::Parecido)
}

/// `texto` traz o nome inteiro, palavra por palavra?
pub fn citado(nome: &str, texto: &str) -> bool {
    let inteiro = normal(nome);
    // "Padaria Sol Ltda" também é citada só como "Padaria Sol".
    let n = Some(sem_forma(&inteiro))
        .filter(|s| s.contains(' '))
        .unwrap_or(inteiro);
    n.contains(' ') && format!(" {} ", normal(texto)).contains(&format!(" {n} "))
}

/// O CPF ou CNPJ sem pontuação; `None` se os dígitos verificadores não conferem. Desde julho de 2026
/// o CNPJ novo pode ter letras, menos nos dois últimos.
pub fn documento(texto: &str) -> Option<String> {
    let d: String = texto
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_uppercase())
        .collect();
    let so_digitos = |t: &str| t.bytes().all(|b| b.is_ascii_digit());
    match d.len() {
        11 => so_digitos(&d) && verificadores_conferem(&d, 11),
        14 => so_digitos(&d[12..]) && verificadores_conferem(&d, 9),
        _ => false,
    }
    .then_some(d)
}

/// Módulo 11 com pesos de 2 a `maior`, da direita para a esquerda; letra vale o código ASCII
/// menos 48, a regra da Receita para o CNPJ alfanumérico.
fn verificadores_conferem(d: &str, maior: u32) -> bool {
    let valores: Vec<u32> = d.bytes().map(|b| u32::from(b - b'0')).collect();
    let n = valores.len();
    (n - 2..n).all(|i| {
        let pesos = (2..=maior).cycle();
        let soma: u32 = valores[..i]
            .iter()
            .rev()
            .zip(pesos)
            .map(|(v, p)| v * p)
            .sum();
        let resto = soma % 11;
        valores[i] == if resto < 2 { 0 } else { 11 - resto }
    })
}

/// `texto` traz este CPF ou CNPJ, com ou sem pontuação? `doc` vem de [`documento`].
pub fn tem_documento(doc: &str, texto: &str) -> bool {
    let com_letra = doc.bytes().any(|b| b.is_ascii_alphabetic());
    let dele = |c: char| c.is_ascii_digit() || com_letra && c.is_ascii_alphabetic();
    texto
        .split(|c: char| !dele(c) && !matches!(c, '.' | '-' | '/'))
        .any(|p| {
            p.chars()
                .filter(|c| dele(*c))
                .map(|c| c.to_ascii_uppercase())
                .eq(doc.chars())
        })
}

/// A OAB do advogado é a do escritório? Os tribunais escrevem "ES12345", "12345/ES", "ES012345N".
fn mesma_oab(a: &Advogado, uf: &str, numero: &str) -> bool {
    let Some(oab) = &a.oab else { return false };
    let digitos: String = oab.chars().filter(char::is_ascii_digit).collect();
    let letras: String = oab
        .chars()
        .filter(char::is_ascii_alphabetic)
        .map(|c| c.to_ascii_uppercase())
        .collect();
    !digitos.is_empty()
        && digitos.trim_start_matches('0') == numero.trim_start_matches('0')
        && (letras.starts_with(uf) || letras.ends_with(uf))
}

/// De que lado `parte` está. `oab`: a UF e o número do advogado do escritório.
pub fn lado(partes: &[Parte], parte: &Parte, oab: Option<(&str, &str)>) -> Lado {
    let Some((uf, numero)) = oab else {
        return Lado::Desconhecido;
    };
    let nossa = |p: &Parte| p.advogados.iter().any(|a| mesma_oab(a, uf, numero));
    if nossa(parte) {
        return Lado::Cliente;
    }
    let mut polos: Vec<&str> = partes
        .iter()
        .filter(|p| nossa(p))
        .map(|p| p.polo.as_str())
        .collect();
    polos.sort_unstable();
    polos.dedup();
    match polos[..] {
        [nosso] if nosso == parte.polo => Lado::Junto,
        // Terceiro, perito e Ministério Público não são a parte contrária.
        ["AT"] if parte.polo == "PA" => Lado::Contrario,
        ["PA"] if parte.polo == "AT" => Lado::Contrario,
        _ => Lado::Desconhecido,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn parte(polo: &str, nome: &str, oab: Option<&str>) -> Parte {
        Parte {
            polo: polo.into(),
            nome: nome.into(),
            advogados: oab
                .map(|o| Advogado {
                    nome: "Advogada Exemplo".into(),
                    oab: Some(o.into()),
                })
                .into_iter()
                .collect(),
        }
    }

    #[test]
    fn nomes_iguais_parecidos_e_diferentes() {
        let s = semelhanca;
        assert_eq!(s("joão da silva", "JOAO SILVA"), Some(Semelhanca::Igual));
        assert_eq!(
            s("Padaria Exemplo", "PADARIA EXEMPLO LTDA"),
            Some(Semelhanca::Igual)
        );
        assert_eq!(s("Exemplo", "EXEMPLO S.A."), Some(Semelhanca::Igual));
        assert_eq!(
            s("João Silva", "João Pedro da Silva"),
            Some(Semelhanca::Parecido)
        );
        assert_eq!(s("Maria", "Maria de Souza"), None);
        assert_eq!(s("João Silva", "João Souza"), None);
        assert_eq!(s("", "João"), None);
    }

    #[test]
    fn documento_com_ou_sem_pontos() {
        let d = documento("529.982.247-25").unwrap();
        assert!(tem_documento(
            &d,
            "inscrito no CPF sob o nº 529.982.247-25."
        ));
        assert!(tem_documento(&d, "CPF:52998224725, casado"));
        assert!(!tem_documento(&d, "processo 15299822472599"));
        assert_eq!(documento("123"), None);
        assert_eq!(documento("529.982.247-52"), None, "dígitos trocados");
        assert!(documento("11.222.333/0001-81").is_some());
        let novo = documento("12.abc.345/01de-35").unwrap();
        assert!(tem_documento(&novo, "CNPJ 12.ABC.345/01DE-35, com sede"));
        assert_eq!(documento("12.ABC.345/01DE-3X"), None);
    }

    #[test]
    fn nome_citado_so_inteiro() {
        assert!(citado("João da Silva", "Intime-se JOÃO DA SILVA, réu."));
        assert!(!citado("João da Silva", "Intime-se João da Silvana."));
        assert!(!citado("João", "Intime-se João."));
        assert!(citado("Padaria Sol Ltda.", "Intime-se a Padaria Sol."));
    }

    #[test]
    fn lado_sai_do_advogado_do_escritorio() {
        let ps = [
            parte("AT", "Cliente", Some("ES012345N")),
            parte("AT", "Irmão", Some("ES777")),
            parte("PA", "Réu", Some("RJ12345")),
            parte("TC", "Perito", None),
        ];
        let oab = Some(("ES", "12345"));
        let lados: Vec<Lado> = ps.iter().map(|p| lado(&ps, p, oab)).collect();
        assert_eq!(
            lados,
            [
                Lado::Cliente,
                Lado::Junto,
                Lado::Contrario,
                Lado::Desconhecido
            ]
        );
        assert_eq!(lado(&ps, &ps[2], None), Lado::Desconhecido);
        assert_eq!(lado(&ps, &ps[2], Some(("ES", "9"))), Lado::Desconhecido);
        assert!(alerta(Papel::Novo, Lado::Contrario));
        assert!(alerta(Papel::Adversario, Lado::Cliente));
        assert!(!alerta(Papel::Novo, Lado::Cliente));
    }
}
