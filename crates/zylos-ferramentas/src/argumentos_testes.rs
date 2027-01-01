use super::*;
use serde_json::json;

fn esquema_editar() -> Value {
    json!({
            "type": "object",
            "properties": {
                "caminho": { "type": "string" },
                "antigo": { "type": "string" },
                "novo": { "type": "string" },
    "todas": { "type": "boolean" },
    "edicoes": {
    "type": "array",
    "items": {
    "type": "object",
    "properties": {
     "caminho": { "type": "string" },
     "antigo": { "type": "string" },
      "novo": { "type": "string" }
    }
    }
     }
     }
    })
}

#[test]
fn traduz_apelidos_no_nivel_de_cima() {
    let mut argumentos = json!({
     "file_path": "a.rs",
      "old_string": "x",
     "new_string": "y"
    });
    traduzir(&esquema_editar(), &mut argumentos);
    assert_eq!(
        argumentos,
        json!({
         "caminho": "a.rs",
        "antigo": "x",
        "novo": "y"
        })
    );
}

#[test]
fn traduz_dentro_de_edicoes_vindo_como_edits() {
    let mut argumentos = json!({
    "edits": [{ "path": "a.rs", "old_string": "x", "new_string": "y" }]
    });
    traduzir(&esquema_editar(), &mut argumentos);
    assert_eq!(
        argumentos,
        json!({
        "edicoes": [{ "caminho": "a.rs", "antigo": "x", "novo": "y" }]
        })
    );
}

#[test]
fn valores_iguais_ficam_um_so() {
    let mut argumentos = json!({
     "caminho": "a.rs",
     "path": "a.rs"
    });
    traduzir(&esquema_editar(), &mut argumentos);
    assert_eq!(argumentos, json!({ "caminho": "a.rs" }));
}

#[test]
fn valores_diferentes_ficam_e_conflito_diz_qual() {
    let mut argumentos = json!({
    "caminho": "a.rs",
    "path": "b.rs"
    });
    traduzir(&esquema_editar(), &mut argumentos);
    assert_eq!(
        argumentos,
        json!({
        "caminho": "a.rs",
        "path": "b.rs"
        })
    );
    assert_eq!(
conflito(&esquema_editar(), &argumentos),
Some("o campo `caminho` veio com valores diferentes em `caminho` e `path`; mande só `caminho`".to_string())
 );
}

#[test]
fn esquema_com_path_proprio_nao_e_tocado() {
    let esquema = json!({
    "type": "object",
    "properties": {
    "caminho": { "type": "string" },
    "path": { "type": "string" }
    }
    });
    let mut argumentos = json!({ "path": "a.rs" });
    traduzir(&esquema, &mut argumentos);
    assert_eq!(argumentos, json!({ "path": "a.rs" }));
    assert_eq!(conflito(&esquema, &argumentos), None);
}

fn mensagem(esquema: &Value, argumentos: Value) -> String {
    let Ok(compilado) = jsonschema::JSONSchema::compile(esquema) else {
        panic!("esquema inválido")
    };
    let Err(erros) = compilado.validate(&argumentos) else {
        panic!("esperava erros de validação")
    };
    explicar(esquema, erros)
}

#[test]
fn falta_campo_obrigatorio() {
    let esquema = json!({
      "type": "object",
      "properties": {
       "antigo": { "type": "string" },
       "caminho": { "type": "string" }
      },
      "required": ["caminho"]
    });
    assert_eq!(
        mensagem(&esquema, json!({ "antigo": "x" })),
        "falta o campo `caminho` (campos aceitos: `antigo`, `caminho` (obrigatório))"
    );
}

#[test]
fn campo_desconhecido() {
    let esquema = json!({
      "type": "object",
      "properties": {
       "caminho": { "type": "string" }
      },
      "additionalProperties": false
    });
    assert_eq!(
        mensagem(&esquema, json!({ "pathh": "x" })),
        "campo desconhecido: `pathh` (campos aceitos: `caminho`)"
    );
}

#[test]
fn tipo_errado() {
    let esquema = json!({
      "type": "object",
      "properties": {
       "caminho": { "type": "string" }
      }
    });
    assert_eq!(
        mensagem(&esquema, json!({ "caminho": 42 })),
        "/caminho: veio número, esperado texto"
    );
}

#[test]
fn falta_campo_dentro_de_lista() {
    let esquema = json!({
      "type": "object",
      "properties": {
       "edicoes": {
        "type": "array",
        "items": {
         "type": "object",
         "properties": {
         "novo": { "type": "string" }
         },
         "required": ["novo"]
        }
       }
      }
    });
    assert_eq!(
        mensagem(&esquema, json!({ "edicoes": [{}] })),
        "/edicoes/0: falta o campo `novo` (campos aceitos: `novo` (obrigatório))"
    );
}

#[test]
fn texto_muito_longo_nao_aparece_na_mensagem() {
    let esquema = json!({
      "type": "object",
      "properties": {
       "caminho": { "type": "string", "maxLength": 5 }
      }
    });
    let texto = "a".repeat(10_000);
    assert_eq!(
        mensagem(&esquema, json!({ "caminho": texto })),
        "/caminho: é longo demais: máximo de 5 caracteres"
    );
}

#[test]
fn nome_desconhecido_nao_e_tocado() {
    let mut argumentos = json!({
    "caminho": "a.rs",
    "outro": 1
    });
    traduzir(&esquema_editar(), &mut argumentos);
    assert_eq!(
        argumentos,
        json!({
        "caminho": "a.rs",
        "outro": 1
        })
    );
}

#[test]
fn valor_fora_da_lista_mostra_o_que_veio_e_o_que_serve() {
    let esquema = json!({
        "type": "object",
        "properties": {"modo": {"type": "string", "enum": ["claro", "escuro"]}}
    });
    assert_eq!(
        mensagem(&esquema, json!({"modo": "azul"})),
        "/modo: \"azul\" não serve; deve ser um de: claro, escuro"
    );
}

#[test]
fn lista_de_linhas_vira_texto_so_nos_campos_de_linhas() {
    let texto = json!({ "type": "string" });
    let esquema = json!({
      "type": "object",
      "properties": {
       "caminho": texto,
       "slides": {
        "type": "array",
        "items": { "type": "object", "properties": { "texto": texto, "titulo": texto } }
       }
      }
    });
    let mut argumentos = json!({
      "caminho": ["a", "b"],
      "slides": [{ "texto": ["um", "\tdois"], "titulo": ["x"] }, { "texto": ["um", 2] }]
    });
    traduzir(&esquema, &mut argumentos);
    assert_eq!(
        argumentos,
        json!({
          "caminho": ["a", "b"],
          "slides": [{ "texto": "um\n\tdois", "titulo": ["x"] }, { "texto": ["um", 2] }]
        })
    );
}
