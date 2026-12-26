//! O cabeçalho YAML de cada arquivo, na forma que o Obsidian lê.

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize};
use serde_yaml::Value;

use crate::Erro;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tipo {
    Pessoa,
    Cliente,
    Processo,
    Empresa,
    Assunto,
    /// Da pessoa: o zylos nunca muda o corpo. É o que vale quando o arquivo não diz.
    #[default]
    Nota,
}

/// O cliente dono não fica aqui: quem diz é a pasta onde o arquivo está.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cabecalho {
    #[serde(deserialize_with = "texto")]
    pub id: String,
    #[serde(deserialize_with = "tipo")]
    pub tipo: Tipo,
    #[serde(deserialize_with = "texto")]
    pub titulo: String,
    #[serde(
        rename = "aliases",
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "um_ou_varios"
    )]
    pub apelidos: Vec<String>,
    #[serde(
        rename = "tags",
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "um_ou_varios"
    )]
    pub etiquetas: Vec<String>,
    /// Aparece primeiro na lista do caderno.
    #[serde(skip_serializing_if = "std::ops::Not::not", deserialize_with = "sim")]
    pub fixada: bool,
    /// Chaves que a pessoa pôs e o zylos não conhece.
    #[serde(flatten)]
    pub outras: BTreeMap<String, Value>,
}

// A pessoa também escreve cabeçalho. `titulo: 2024` ou `aliases:` vazio não podem fazer o
// arquivo inteiro parecer sem cabeçalho.

fn como_texto(valor: Value) -> String {
    match valor {
        Value::String(s) => s,
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        _ => String::new(),
    }
}

fn texto<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    Value::deserialize(d).map(como_texto)
}

pub(crate) fn tipo<'de, D: Deserializer<'de>>(d: D) -> Result<Tipo, D::Error> {
    Ok(match texto(d)?.as_str() {
        "pessoa" => Tipo::Pessoa,
        "cliente" => Tipo::Cliente,
        "processo" => Tipo::Processo,
        "empresa" => Tipo::Empresa,
        "assunto" => Tipo::Assunto,
        _ => Tipo::Nota,
    })
}

fn sim<'de, D: Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    Ok(texto(d)? == "true")
}

fn um_ou_varios<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    let mut nomes = match Value::deserialize(d)? {
        Value::Sequence(v) => v.into_iter().map(como_texto).collect(),
        um => vec![como_texto(um)],
    };
    nomes.retain(|n| !n.is_empty());
    Ok(nomes)
}

/// Separa cabeçalho e corpo, este byte a byte. `None` = o arquivo não tem cabeçalho legível, e
/// o texto inteiro é o corpo.
pub fn separar(texto: &str) -> Option<(Cabecalho, &str)> {
    let texto = texto.strip_prefix('\u{feff}').unwrap_or(texto);
    let mut linhas = texto.split_inclusive('\n');
    let primeira = linhas.next().filter(|l| l.trim_end() == "---")?;
    let inicio = primeira.len();
    let mut fim = inicio;
    for linha in linhas {
        if linha.trim_end() == "---" {
            let cabecalho = serde_yaml::from_str(&texto[inicio..fim]).ok()?;
            return Some((cabecalho, &texto[fim + linha.len()..]));
        }
        fim += linha.len();
    }
    None
}

pub fn juntar(cabecalho: &Cabecalho, corpo: &str) -> Result<String, Erro> {
    let yaml = serde_yaml::to_string(cabecalho)
        .map_err(|e| Erro::Invalido(format!("não deu para escrever o cabeçalho: {e}")))?;
    Ok(format!("---\n{yaml}---\n{corpo}"))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn juntar_e_separar_devolvem_o_mesmo() {
        let cabecalho = Cabecalho {
            id: "p1".into(),
            tipo: Tipo::Cliente,
            titulo: "Lúcia: \"a sócia\" #1".into(),
            apelidos: vec!["Lu".into(), "123".into()],
            etiquetas: vec!["vip".into()],
            fixada: true,
            outras: BTreeMap::from([("cor".into(), Value::from("azul"))]),
        };
        for corpo in ["", "sem quebra", "---\ntítulo falso\n---\n", "a\r\nb\r\n"] {
            let texto = juntar(&cabecalho, corpo).unwrap();
            assert_eq!(separar(&texto), Some((cabecalho.clone(), corpo)));
        }
    }

    #[test]
    fn cabecalho_do_obsidian_sem_as_chaves_do_zylos() {
        let (c, corpo) =
            separar("\u{feff}---\r\ntags: [obra]\r\ncor: azul\r\naliases: Lu\r\n---\r\noi\r\n")
                .unwrap();
        assert_eq!(
            (c.tipo, c.titulo.as_str(), corpo),
            (Tipo::Nota, "", "oi\r\n")
        );
        assert_eq!(c.apelidos, ["Lu"]);
        assert_eq!(c.etiquetas, ["obra"]);
        assert_eq!(c.outras["cor"], Value::from("azul"));
        let (c, _) = separar("---\naliases:\ntipo: receita\ntitulo: 2024\n---\n").unwrap();
        assert_eq!((c.tipo, c.apelidos.len()), (Tipo::Nota, 0));
        assert_eq!(c.titulo, "2024");
    }

    #[test]
    fn sem_cabecalho_legivel() {
        for texto in [
            "oi",
            "",
            "---\nsem fim",
            "---\na: [\n---\noi",
            "\n---\n---\n",
        ] {
            assert_eq!(separar(texto), None, "{texto:?}");
        }
    }
}
