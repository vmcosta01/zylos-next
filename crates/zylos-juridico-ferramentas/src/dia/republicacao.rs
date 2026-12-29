//! Republicações: liga registros de origem DJEN com o mesmo processo e o mesmo texto.

use std::collections::HashMap;

use zylos_juridico::painel_dia::{Item, Origem, Republicacao};

use super::{entrada, Registro};

pub(super) fn ligar(registros: &[Registro], itens: &mut [Item]) {
    let mut grupos: HashMap<(&str, String), Vec<usize>> = HashMap::new();
    for (i, r) in registros.iter().enumerate() {
        if !matches!(r.origem, Origem::Djen) || r.processo == "processo não informado" {
            continue;
        }
        let Some(texto) = r.texto.as_deref().filter(|t| !t.is_empty()) else {
            continue;
        };
        grupos
            .entry((r.processo.as_str(), entrada::texto_comparavel(texto)))
            .or_default()
            .push(i);
    }
    for grupo in grupos.values() {
        if grupo.len() < 2 {
            continue;
        }
        for &i in grupo {
            let r = &registros[i];
            let mut republicacoes: Vec<Republicacao> = grupo
                .iter()
                .filter(|&&j| j != i && registros[j].data != r.data)
                .map(|&j| {
                    let outro = &registros[j];
                    let vencimento = itens[j]
                        .sugestao
                        .contas
                        .iter()
                        .filter(|c| c.terceiro.is_none())
                        .map(|c| c.vencimento)
                        .min();
                    Republicacao {
                        id: outro.id.clone(),
                        data: outro.data,
                        vencimento,
                        conferido: outro.conferido.as_ref().map(|c| c.vencimento),
                        cancelada: outro.cancelada,
                    }
                })
                .collect();
            republicacoes.sort_by_key(|r| r.data);
            itens[i].republicacoes = republicacoes;
        }
    }
}
