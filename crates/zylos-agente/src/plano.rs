//! `plano.escrever` e `plano.atualizar`: a lista de passos da execução (fase F6).

use serde_json::Value;

use crate::ItemPlano;

/// O plano em texto, como volta ao modelo.
pub fn texto(plano: &[ItemPlano]) -> String {
    let mut s = String::from("Plano:\n");
    for i in plano {
        let marca = match i.estado.as_str() {
            "feito" => "[x]",
            "fazendo" => "[>]",
            "cancelado" => "[-]",
            _ => "[ ]",
        };
        s.push_str(&format!("{marca} {} {}\n", i.id, i.descricao));
    }
    s
}

/// Aplica a chamada ao plano e devolve o plano em texto.
pub fn aplicar(plano: &mut Vec<ItemPlano>, nome: &str, a: &Value) -> Result<String, String> {
    if nome == zylos_ferramentas::PLANO_ESCREVER {
        let itens = a["itens"].as_array().ok_or("faltou itens")?;
        let mut novo = Vec::with_capacity(itens.len());
        for (n, it) in itens.iter().enumerate() {
            let id = it["id"]
                .as_str()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| (n + 1).to_string());
            if novo.iter().any(|x: &ItemPlano| x.id == id) {
                return Err(format!("id repetido no plano: {id}"));
            }
            novo.push(ItemPlano {
                id,
                descricao: it["descricao"]
                    .as_str()
                    .unwrap_or_default()
                    .trim()
                    .to_string(),
                estado: it["estado"].as_str().unwrap_or("pendente").to_string(),
            });
        }
        *plano = novo;
    } else {
        let id = a["id"].as_str().unwrap_or_default();
        let Some(it) = plano.iter_mut().find(|i| i.id == id) else {
            let ids: Vec<&str> = plano.iter().map(|i| i.id.as_str()).collect();
            return Err(if ids.is_empty() {
                "ainda não há plano; use plano.escrever primeiro".into()
            } else {
                format!("o plano não tem o item {id} (tem: {})", ids.join(", "))
            });
        };
        if let Some(e) = a["estado"].as_str() {
            it.estado = e.to_string();
        }
        if let Some(d) = a["descricao"].as_str() {
            it.descricao = d.trim().to_string();
        }
    }
    Ok(texto(plano))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn escreve_e_atualiza() {
        let mut p = Vec::new();
        assert!(aplicar(
            &mut p,
            "plano.atualizar",
            &json!({"id": "1", "estado": "feito"})
        )
        .is_err());
        let t = aplicar(
            &mut p,
            "plano.escrever",
            &json!({"itens": [{"descricao": "pesquisar"}, {"id": "b", "descricao": "escrever", "estado": "fazendo"}]}),
        )
        .unwrap();
        assert!(t.contains("[ ] 1 pesquisar"));
        assert!(t.contains("[>] b escrever"));
        aplicar(
            &mut p,
            "plano.atualizar",
            &json!({"id": "1", "estado": "feito"}),
        )
        .unwrap();
        assert_eq!(p[0].estado, "feito");
        let e = aplicar(
            &mut p,
            "plano.atualizar",
            &json!({"id": "z", "estado": "feito"}),
        )
        .unwrap_err();
        assert!(e.contains("1, b"));
        assert!(aplicar(
            &mut p,
            "plano.escrever",
            &json!({"itens": [{"id": "a", "descricao": "x"}, {"id": "a", "descricao": "y"}]})
        )
        .is_err());
    }
}
