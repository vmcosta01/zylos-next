//! As funções que toda tela tem: contar, somar, filtrar, ordenar e arredondar (seção 3.4).

use crate::tipos::{Operador, Valor};
use crate::valor::{binario, campo_de, para_numero, para_texto, texto_numerico, verdade};
use std::cmp::Ordering;

/// Calcula uma função nativa. `None` quando o nome não é de uma.
pub fn nativa(nome: &str, args: &[Valor]) -> Option<Valor> {
    let arg = |i: usize| args.get(i).unwrap_or(&Valor::Nulo);
    let lista = match arg(0) {
        Valor::Lista(l) => l.as_slice(),
        _ => &[],
    };
    let campo = para_texto(arg(1));
    let numeros = || lista.iter().map(para_numero);
    Some(match nome {
        "Count" => Valor::Numero(lista.len() as f64),
        "First" => lista.first().cloned().unwrap_or(Valor::Nulo),
        "Last" => lista.last().cloned().unwrap_or(Valor::Nulo),
        "Sum" => Valor::Numero(numeros().sum()),
        "Avg" => Valor::Numero(numeros().sum::<f64>() / lista.len().max(1) as f64),
        "Min" => Valor::Numero(numeros().reduce(f64::min).unwrap_or(0.0)),
        "Max" => Valor::Numero(numeros().reduce(f64::max).unwrap_or(0.0)),
        "Filter" => {
            let passa = |v: &&Valor| filtro(&caminho(v, &campo), arg(2), arg(3));
            Valor::Lista(lista.iter().filter(passa).cloned().collect())
        }
        "Sort" => {
            if !matches!(arg(0), Valor::Lista(_)) {
                return Some(arg(0).clone());
            }
            let desce = *arg(2) == Valor::texto("desc");
            let mut com_chave: Vec<(Valor, &Valor)> =
                lista.iter().map(|v| (caminho(v, &campo), v)).collect();
            com_chave.sort_by(|(a, _), (b, _)| {
                let o = comparar(a, b);
                if desce {
                    o.reverse()
                } else {
                    o
                }
            });
            Valor::Lista(com_chave.into_iter().map(|(_, v)| v.clone()).collect())
        }
        "Round" => {
            let fator = 10f64.powi(para_numero(arg(1)).clamp(-15.0, 15.0) as i32);
            // Meio sobe, como o `Math.round`: -2,5 vira -2.
            em_cada(arg(0), &|n| (n * fator + 0.5).floor() / fator)
        }
        "Abs" => em_cada(arg(0), &f64::abs),
        "Floor" => em_cada(arg(0), &f64::floor),
        "Ceil" => em_cada(arg(0), &f64::ceil),
        _ => return None,
    })
}

/// Um número, ou cada número de uma lista (e das listas dentro dela).
fn em_cada(v: &Valor, f: &dyn Fn(f64) -> f64) -> Valor {
    match v {
        Valor::Lista(l) => Valor::Lista(l.iter().map(|v| em_cada(v, f)).collect()),
        v => Valor::Numero(f(para_numero(v))),
    }
}

/// `cliente.nome`; vazio é o próprio valor.
fn caminho(v: &Valor, campo: &str) -> Valor {
    if campo.is_empty() {
        return v.clone();
    }
    campo.split('.').fold(v.clone(), |v, c| campo_de(&v, c))
}

fn filtro(v: &Valor, op: &Valor, com: &Valor) -> bool {
    let op = match para_texto(op).as_str() {
        "" | "==" => Operador::Igual,
        "!=" => Operador::Diferente,
        ">" => Operador::Maior,
        "<" => Operador::Menor,
        ">=" => Operador::MaiorIgual,
        "<=" => Operador::MenorIgual,
        "contains" => return para_texto(v).contains(&para_texto(com)),
        _ => return false,
    };
    verdade(&binario(op, v, com))
}

fn comparar(a: &Valor, b: &Valor) -> Ordering {
    let numero = |v: &Valor| match v {
        Valor::Numero(n) => Some(*n),
        Valor::Texto(t) if !t.trim().is_empty() => texto_numerico(t),
        _ => None,
    };
    match (numero(a), numero(b)) {
        (Some(x), Some(y)) => x.total_cmp(&y),
        _ => comparar_textos(&para_texto(a), &para_texto(b)),
    }
}

/// A ordem do dicionário, como o `localeCompare`: primeiro as letras, e só no empate os acentos
/// e depois as maiúsculas.
fn comparar_textos(a: &str, b: &str) -> Ordering {
    let letras = |t: &str| {
        t.chars()
            .flat_map(char::to_lowercase)
            .map(sem_acento)
            .collect::<Vec<_>>()
    };
    let acentos = |t: &str| t.to_lowercase();
    let maiusculas = |t: &str| t.chars().map(char::is_uppercase).collect::<Vec<_>>();
    letras(a)
        .cmp(&letras(b))
        .then_with(|| acentos(a).cmp(&acentos(b)))
        .then_with(|| maiusculas(a).cmp(&maiusculas(b)))
}

fn sem_acento(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        c => c,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn n(v: f64) -> Valor {
        Valor::Numero(v)
    }

    #[test]
    fn arredonda_meio_para_cima_e_lista_dentro_de_lista() {
        let l = Valor::Lista(vec![
            n(2.5),
            n(-2.5),
            Valor::Lista(vec![n(1.005), Valor::Nulo]),
        ]);
        let certo = Valor::Lista(vec![n(3.0), n(-2.0), Valor::Lista(vec![n(1.0), n(0.0)])]);
        assert_eq!(nativa("Round", &[l]), Some(certo));
        assert_eq!(nativa("Round", &[n(7.891), n(2.0)]), Some(n(7.89)));
    }

    #[test]
    fn sem_lista_nao_ha_erro() {
        for f in ["Count", "Sum", "Avg", "Min", "Max"] {
            assert_eq!(nativa(f, &[]), Some(n(0.0)), "{f}");
        }
        assert_eq!(nativa("Last", &[n(1.0)]), Some(Valor::Nulo));
        assert_eq!(nativa("Inventada", &[]), None);
    }

    #[test]
    fn filtra_por_campo_com_pontos() {
        let linha = |t: &str| Valor::de_json(&serde_json::json!({"cliente": {"nome": t}}));
        let l = Valor::Lista(vec![linha("Ana"), linha("Bia")]);
        let t = |t: &str| Valor::texto(t);
        let args = [l, t("cliente.nome"), t("contains"), t("i")];
        assert_eq!(
            nativa("Filter", &args),
            Some(Valor::Lista(vec![linha("Bia")]))
        );
    }
}
