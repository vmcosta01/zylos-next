//! Edição do `gatilhos.toml` pela tela (F34.12): muda só o gatilho pedido e mantém os
//! comentários, a ordem e os campos que a pessoa escreveu à mão no resto do arquivo.

use toml_edit::{value, ArrayOfTables, DocumentMut, Item, Table};

use crate::gatilhos::{ler, Gatilho};

/// Troca o gatilho `antigo` por `g`, ou acrescenta `g` quando `antigo` é `None`.
pub fn salvar(texto: &str, antigo: Option<&str>, g: &Gatilho) -> Result<String, Vec<String>> {
    let mut doc = analisar(texto)?;
    let tabelas = tabelas(&mut doc)?;
    match antigo {
        Some(id) => {
            let t = tabelas
                .iter_mut()
                .find(|t| tem_id(t, id))
                .ok_or_else(|| nao_existe(id))?;
            preencher(t, g)?;
        }
        None => {
            let mut t = Table::new();
            preencher(&mut t, g)?;
            tabelas.push(t);
        }
    }
    conferir(doc)
}

/// Tira o gatilho `id` do arquivo.
pub fn apagar(texto: &str, id: &str) -> Result<String, Vec<String>> {
    let mut doc = analisar(texto)?;
    let tabelas = tabelas(&mut doc)?;
    let i = tabelas
        .iter()
        .position(|t| tem_id(t, id))
        .ok_or_else(|| nao_existe(id))?;
    tabelas.remove(i);
    conferir(doc)
}

/// O arquivo editado passa pela mesma leitura do gateway: o que ela recusa não é gravado.
fn conferir(doc: DocumentMut) -> Result<String, Vec<String>> {
    let saida = doc.to_string();
    ler(&saida)?;
    Ok(saida)
}

fn nao_existe(id: &str) -> Vec<String> {
    vec![format!("o gatilho '{id}' não existe mais")]
}

fn analisar(texto: &str) -> Result<DocumentMut, Vec<String>> {
    texto
        .parse()
        .map_err(|e| vec![format!("o arquivo não é um TOML válido: {e}")])
}

fn tabelas(doc: &mut DocumentMut) -> Result<&mut ArrayOfTables, Vec<String>> {
    doc.entry("gatilho")
        .or_insert(Item::ArrayOfTables(ArrayOfTables::new()))
        .as_array_of_tables_mut()
        .ok_or_else(|| {
            vec!["escreva cada gatilho num bloco [[gatilho]] para editar pela tela".into()]
        })
}

fn tem_id(t: &Table, id: &str) -> bool {
    t.get("id").and_then(Item::as_str) == Some(id)
}

/// Grava os campos do gatilho na tabela; o que está no valor padrão fica fora do arquivo.
fn preencher(t: &mut Table, g: &Gatilho) -> Result<(), Vec<String>> {
    let quando = toml::Value::try_from(&g.quando)
        .map_err(|e| vec![e.to_string()])?
        .to_string()
        .parse::<toml_edit::Value>()
        .map_err(|e| vec![e.to_string()])?;
    trocar(t, "id", value(&g.id));
    trocar(t, "quando", value(quando));
    trocar(t, "bot", value(&g.bot));
    trocar(t, "prompt", value(&g.prompt));
    if g.ligado {
        t.remove("ligado");
    } else {
        trocar(t, "ligado", value(false));
    }
    match &g.fuso {
        Some(f) => trocar(t, "fuso", value(f)),
        None => {
            t.remove("fuso");
        }
    }
    Ok(())
}

/// Troca o valor sem perder o comentário que estava no fim da linha.
fn trocar(t: &mut Table, chave: &str, mut novo: Item) {
    let enfeite = t
        .get(chave)
        .and_then(Item::as_value)
        .map(|v| v.decor().clone());
    if let (Some(d), Some(v)) = (enfeite, novo.as_value_mut()) {
        *v.decor_mut() = d;
    }
    t[chave] = novo;
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::gatilhos::Quando;

    fn gatilho(id: &str, quando: Quando) -> Gatilho {
        Gatilho {
            id: id.to_string(),
            quando,
            bot: "bot1".to_string(),
            prompt: "olá".to_string(),
            ligado: true,
            fuso: None,
        }
    }

    #[test]
    fn troca_preserva_comentario_e_vizinho() {
        let texto = "# cabeçalho\n[[gatilho]]\n# acima do primeiro\nid = \"a\"\nquando = { arquivo = \"x\" }\nbot = \"b1\"\nprompt = \"p1\"\n\n[[gatilho]]\nid = \"b\"\nquando = { arquivo = \"y\" }\nbot = \"b2\"\nprompt = \"p2\"\n";
        let novo = gatilho("a", Quando::Arquivo("src/**/*.rs".to_string()));
        let saida = salvar(texto, Some("a"), &novo).unwrap();
        assert!(saida.contains("# cabeçalho"));
        assert!(saida.contains("# acima do primeiro"));
        assert!(saida.contains("id = \"b\""));
        assert!(saida.contains("quando = { arquivo = \"src/**/*.rs\" }"));
        let arq = ler(&saida).unwrap();
        assert_eq!(arq.gatilhos.len(), 2);
        assert_eq!(arq.gatilhos[0].id, "a");
        assert_eq!(arq.gatilhos[1].id, "b");
    }

    #[test]
    fn novo_em_arquivo_vazio_le_igual() {
        let g = gatilho("novo", Quando::Github("push".to_string()));
        let saida = salvar("", None, &g).unwrap();
        let arq = ler(&saida).unwrap();
        assert_eq!(arq.gatilhos.len(), 1);
        assert_eq!(arq.gatilhos[0].id, "novo");
        assert_eq!(arq.gatilhos[0].quando, Quando::Github("push".to_string()));
    }

    #[test]
    fn id_repetido_e_erro() {
        let texto =
            "[[gatilho]]\nid = \"a\"\nquando = { arquivo = \"x\" }\nbot = \"b\"\nprompt = \"p\"\n";
        let g = gatilho("a", Quando::Arquivo("y".to_string()));
        assert!(salvar(texto, None, &g).is_err());
    }

    #[test]
    fn apagar_o_ultimo_deixa_zero() {
        let texto =
            "[[gatilho]]\nid = \"a\"\nquando = { arquivo = \"x\" }\nbot = \"b\"\nprompt = \"p\"\n";
        let saida = apagar(texto, "a").unwrap();
        let arq = ler(&saida).unwrap();
        assert_eq!(arq.gatilhos.len(), 0);
    }

    #[test]
    fn ida_e_volta_de_todos_os_tipos() {
        let casos: Vec<Quando> = vec![
            Quando::Arquivo("src/**/*.rs".to_string()),
            Quando::Github("push".to_string()),
            Quando::Horario("0 9 * * *".to_string()),
            Quando::Webhook(true),
            Quando::BotTerminou("bot2".to_string()),
            Quando::Batimento(30),
            Quando::ProcessoTerminou("cargo test".to_string()),
            Quando::ProcessoEscreveu {
                comando: "cargo test".to_string(),
                texto: "ok".to_string(),
            },
            Quando::Mcp {
                servidor: "srv".to_string(),
                evento: "mudou".to_string(),
                contem: Some("x".to_string()),
                max_por_minuto: 5,
            },
            Quando::Mcp {
                servidor: "srv".to_string(),
                evento: "mudou".to_string(),
                contem: None,
                max_por_minuto: 2,
            },
        ];
        for (i, quando) in casos.into_iter().enumerate() {
            let g = gatilho(&format!("g{i}"), quando.clone());
            let saida = salvar("", None, &g).unwrap();
            let arq = ler(&saida).unwrap();
            assert_eq!(arq.gatilhos.len(), 1);
            assert_eq!(arq.gatilhos[0].quando, quando);
        }
    }

    #[test]
    fn antigo_que_nao_existe_e_erro() {
        let g = gatilho("x", Quando::Arquivo("y".to_string()));
        assert!(salvar("", Some("x"), &g).is_err());
    }

    #[test]
    fn toml_quebrado_e_erro() {
        let g = gatilho("x", Quando::Arquivo("y".to_string()));
        assert!(salvar("[[gatilho]\n", None, &g).is_err());
        assert!(apagar("[[gatilho]\n", "x").is_err());
    }
}
