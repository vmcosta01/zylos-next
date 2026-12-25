//! As regras de um campo de formulário: obrigatório, e-mail, tamanho e as outras (seção 5.4).

use crate::tipos::Valor;
use crate::valor::{para_numero, para_texto, verdade};
use regex_lite::Regex;

/// O nome da primeira regra que o valor não cumpre. Só `required` olha o campo vazio.
pub fn primeira_falha<'r>(regras: &'r Valor, valor: &Valor) -> Option<&'r str> {
    let Valor::Objeto(regras) = regras else {
        return None;
    };
    let vazio = match valor {
        Valor::Nulo => true,
        Valor::Texto(t) => t.is_empty(),
        Valor::Lista(l) => l.is_empty(),
        Valor::Objeto(o) => o.is_empty(),
        _ => false,
    };
    let cumpre = |nome: &str, regra: &Valor| match nome {
        "required" => !vazio || !verdade(regra),
        _ if vazio => true,
        "email" => !verdade(regra) || casa(r"^[^\s@]+@[^\s@]+\.[^\s@]+$", valor),
        "url" => !verdade(regra) || casa(r"^[A-Za-z][A-Za-z0-9+.-]*://[^\s/?#]+", valor),
        // Como o `parseFloat`: basta o texto começar por um número.
        "numeric" => !verdade(regra) || casa(r"^\s*[+-]?(\d|\.\d|Infinity)", valor),
        "minLength" => tamanho(valor) >= para_numero(regra),
        "maxLength" => tamanho(valor) <= para_numero(regra),
        "min" => para_numero(valor) >= para_numero(regra),
        "max" => para_numero(valor) <= para_numero(regra),
        "pattern" => casa(&para_texto(regra), valor),
        _ => true,
    };
    regras
        .iter()
        .find(|(nome, regra)| !cumpre(nome, regra))
        .map(|(nome, _)| nome.as_str())
}

/// Padrão que não dá para ler não reprova o campo: a pessoa não tem como consertar.
fn casa(padrao: &str, valor: &Valor) -> bool {
    Regex::new(padrao).map_or(true, |r| r.is_match(&para_texto(valor)))
}

fn tamanho(v: &Valor) -> f64 {
    let n = match v {
        Valor::Lista(l) => l.len(),
        // O ECMAScript conta em unidades de 16 bits.
        v => para_texto(v).encode_utf16().count(),
    };
    n as f64
}
