//! O tribunal às vezes publica a mesma decisão mais de uma vez, cada uma com o seu id.

use std::collections::HashMap;

use super::{Base, Decisao, Repetida};

/// Junta as decisões de mesmo texto no mesmo processo. Fica a primeira, na ordem do tribunal, e
/// ela guarda o id e a data das outras. Sem inteiro teor não junta: ementa igual não prova que a
/// decisão é a mesma.
pub fn juntar_repetidas(decisoes: Vec<Decisao>) -> Vec<Decisao> {
    let mut lugar: HashMap<(Base, String, String, String), usize> = HashMap::new();
    let mut juntas: Vec<Decisao> = Vec::new();
    for d in decisoes {
        if d.numero.is_empty() || d.inteiro_teor.is_empty() {
            juntas.push(d);
            continue;
        }
        let chave = (
            d.base,
            d.numero.clone(),
            d.ementa.clone(),
            d.inteiro_teor.clone(),
        );
        let i = *lugar.entry(chave).or_insert(juntas.len());
        match juntas.get_mut(i) {
            Some(primeira) => {
                primeira.repetidas.push(Repetida {
                    id: d.id,
                    data: d.data,
                });
                primeira.repetidas.extend(d.repetidas);
            }
            None => juntas.push(d),
        }
    }
    juntas
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decisao(id: &str, numero: &str, texto: &str) -> Decisao {
        Decisao {
            base: Base::Legado,
            id: id.into(),
            numero: numero.into(),
            classe: String::new(),
            orgao: String::new(),
            relator: String::new(),
            data: chrono::NaiveDate::from_ymd_opt(2010, 3, 2),
            ementa: "ementa".into(),
            inteiro_teor: texto.into(),
            repetidas: Vec::new(),
        }
    }

    #[test]
    fn junta_so_o_mesmo_texto_no_mesmo_processo_e_guarda_os_ids() {
        let entrada = vec![
            decisao("a", "1", "nego"),
            decisao("b", "2", "nego"),
            decisao("c", "1", "nego"),
            decisao("d", "1", "dou"),
            decisao("e", "1", ""),
            decisao("f", "1", ""),
            decisao("g", "1", "nego"),
        ];
        let juntas = juntar_repetidas(entrada);
        let ids: Vec<&str> = juntas.iter().map(|d| d.id.as_str()).collect();
        assert_eq!(ids, ["a", "b", "d", "e", "f"]);
        let outros: Vec<&str> = juntas
            .iter()
            .flat_map(|d| &d.repetidas)
            .map(|r| r.id.as_str())
            .collect();
        assert_eq!(outros, ["c", "g"]);
        assert_eq!(juntar_repetidas(juntas.clone()), juntas);
        let texto = juntas
            .first()
            .map(|d| super::super::em_markdown(d, chrono::NaiveDate::default()));
        assert!(texto.is_some_and(
            |t| t.contains("O tribunal repete este mesmo texto no id c de 02/03/2010.")
        ));
    }
}
