//! Conector declarativo a partir de um documento OpenAPI 3 (F33.13, trilha B do assimilador).
//!
//! Em vez de portar o código de um conector de fora (um SDK, um servidor MCP que só embrulha
//! uma API REST), o assimilador lê o contrato da API e gera um [`IntegrationSpec`] em YAML, igual
//! aos de `specs/`. Nada de código novo roda: as ações são pedidos HTTP descritos.
//!
//! Regras: cada operação vira uma ação (`operationId` em snake_case, ou `metodo_caminho`); o
//! esquema junta parâmetros de caminho e consulta com o corpo JSON; tudo que não é `GET` pede
//! aprovação; OAuth2 `authorizationCode` vira `auth_url`, `token_url` e `scopes`; as credenciais
//! ficam como `${SLUG_CLIENT_ID}` para o cofre preencher.

use serde_json::{json, Map, Value};

use crate::error::{IntegrationError, Result};
use crate::manifest::{ActionSpec, IntegrationSpec, TipoAcao};

const METODOS: [&str; 5] = ["get", "post", "put", "patch", "delete"];

fn snake(s: &str) -> String {
    let mut out = String::new();
    let mut anterior_minuscula = false;
    for c in s.chars() {
        if c.is_ascii_uppercase() {
            if anterior_minuscula {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
            anterior_minuscula = false;
        } else if c.is_ascii_alphanumeric() {
            out.push(c);
            anterior_minuscula = c.is_ascii_lowercase() || c.is_ascii_digit();
        } else {
            if !out.ends_with('_') && !out.is_empty() {
                out.push('_');
            }
            anterior_minuscula = false;
        }
    }
    out.trim_matches('_').to_string()
}

/// Resolve `{"$ref": "#/components/schemas/X"}` (um nível, sem ciclos).
fn resolver<'a>(doc: &'a Value, v: &'a Value) -> &'a Value {
    let Some(r) = v.get("$ref").and_then(Value::as_str) else {
        return v;
    };
    let mut atual = doc;
    for parte in r.trim_start_matches("#/").split('/') {
        atual = match atual.get(parte) {
            Some(x) => x,
            None => return v,
        };
    }
    atual
}

fn esquema_da_operacao(doc: &Value, item: &Value, op: &Value) -> Option<Value> {
    let mut props = Map::new();
    let mut obrigatorios: Vec<Value> = Vec::new();
    let params = item
        .get("parameters")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .chain(
            op.get("parameters")
                .and_then(Value::as_array)
                .into_iter()
                .flatten(),
        );
    for p in params {
        let p = resolver(doc, p);
        let local = p.get("in").and_then(Value::as_str).unwrap_or("");
        if local != "path" && local != "query" {
            continue;
        }
        let Some(nome) = p.get("name").and_then(Value::as_str) else {
            continue;
        };
        let mut s = resolver(doc, p.get("schema").unwrap_or(&json!({}))).clone();
        if let (Some(d), Some(o)) = (p.get("description"), s.as_object_mut()) {
            o.insert("description".into(), d.clone());
        }
        props.insert(nome.into(), s);
        if local == "path" || p.get("required") == Some(&Value::Bool(true)) {
            obrigatorios.push(Value::String(nome.into()));
        }
    }
    if let Some(corpo) = op
        .pointer("/requestBody/content/application~1json/schema")
        .map(|s| resolver(doc, s))
    {
        match corpo.get("properties").and_then(Value::as_object) {
            Some(ps) => {
                for (k, v) in ps {
                    props.insert(k.clone(), resolver(doc, v).clone());
                }
                if let Some(r) = corpo.get("required").and_then(Value::as_array) {
                    obrigatorios.extend(r.iter().cloned());
                }
            }
            None => {
                props.insert("body".into(), corpo.clone());
                obrigatorios.push(Value::String("body".into()));
            }
        }
    }
    if props.is_empty() {
        return None;
    }
    let mut s = json!({ "type": "object", "properties": props });
    if !obrigatorios.is_empty() {
        s["required"] = Value::Array(obrigatorios);
    }
    Some(s)
}

/// Converte um documento OpenAPI 3 (já lido como JSON ou YAML) num conector declarativo.
pub fn de_openapi(doc: &Value, slug: &str) -> Result<IntegrationSpec> {
    let slug = snake(slug);
    if slug.is_empty() {
        return Err(IntegrationError::InvalidSpec("slug vazio".into()));
    }
    if !doc
        .get("openapi")
        .and_then(Value::as_str)
        .is_some_and(|v| v.starts_with('3'))
    {
        return Err(IntegrationError::InvalidSpec(
            "só OpenAPI 3 (campo `openapi: 3.x`)".into(),
        ));
    }
    let base = doc
        .pointer("/servers/0/url")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim_end_matches('/')
        .to_string();
    if !base.starts_with("https://") && !base.starts_with("http://") {
        return Err(IntegrationError::InvalidSpec(
            "o documento precisa de `servers[0].url` absoluto".into(),
        ));
    }
    let mut acoes: Vec<ActionSpec> = Vec::new();
    let caminhos = doc
        .get("paths")
        .and_then(Value::as_object)
        .ok_or_else(|| IntegrationError::InvalidSpec("sem `paths`".into()))?;
    for (caminho, item) in caminhos {
        for m in METODOS {
            let Some(op) = item.get(m) else {
                continue;
            };
            let mut id = op
                .get("operationId")
                .and_then(Value::as_str)
                .map(snake)
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| snake(&format!("{m} {caminho}")));
            if acoes.iter().any(|a| a.id == id) {
                id = format!("{id}_{m}");
            }
            let descricao = op
                .get("summary")
                .or_else(|| op.get("description"))
                .and_then(Value::as_str)
                .map(|s| s.lines().next().unwrap_or("").trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| format!("{} {caminho}", m.to_uppercase()));
            acoes.push(ActionSpec {
                id,
                description: descricao,
                tipo: match m {
                    "get" => TipoAcao::Le,
                    "delete" => TipoAcao::Apaga,
                    _ => TipoAcao::Escreve,
                },
                method: m.to_uppercase(),
                url_template: format!("{base}{caminho}"),
                body_schema: esquema_da_operacao(doc, item, op),
                requires_approval: m != "get",
            });
        }
    }
    if acoes.is_empty() {
        return Err(IntegrationError::InvalidSpec(
            "nenhuma operação em `paths`".into(),
        ));
    }
    let oauth = doc
        .pointer("/components/securitySchemes")
        .and_then(Value::as_object)
        .and_then(|m| {
            m.values()
                .find_map(|s| s.pointer("/flows/authorizationCode").cloned())
        });
    let texto = |v: Option<&Value>| v.and_then(Value::as_str).unwrap_or("").to_string();
    let env = slug.to_uppercase();
    Ok(IntegrationSpec {
        display_name: doc
            .pointer("/info/title")
            .and_then(Value::as_str)
            .unwrap_or(&slug)
            .to_string(),
        auth_url: texto(oauth.as_ref().and_then(|o| o.get("authorizationUrl"))),
        token_url: texto(oauth.as_ref().and_then(|o| o.get("tokenUrl"))),
        client_id: format!("${{{env}_CLIENT_ID}}"),
        client_secret: format!("${{{env}_CLIENT_SECRET}}"),
        redirect_uri: format!("http://localhost:9090/callback/{slug}"),
        scopes: oauth
            .as_ref()
            .and_then(|o| o.get("scopes"))
            .and_then(Value::as_object)
            .map(|m| m.keys().cloned().collect())
            .unwrap_or_default(),
        actions: acoes,
        requires_approval: false,
        rate_limit_rpm: 0,
        slug,
    })
}

/// O conector em YAML, no mesmo formato dos arquivos de `specs/`.
pub fn para_yaml(spec: &IntegrationSpec) -> Result<String> {
    serde_yaml::to_string(spec).map_err(|e| IntegrationError::InvalidSpec(e.to_string()))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn doc() -> Value {
        serde_yaml::from_str(
            r##"
openapi: 3.0.3
info: { title: Loja de Pets, version: "1" }
servers: [{ url: "https://api.pets.example/v1/" }]
components:
  securitySchemes:
    oauth:
      type: oauth2
      flows:
        authorizationCode:
          authorizationUrl: https://pets.example/oauth/authorize
          tokenUrl: https://pets.example/oauth/token
          scopes: { "pets:read": ler, "pets:write": escrever }
  schemas:
    NovoPet:
      type: object
      required: [nome]
      properties:
        nome: { type: string }
        idade: { type: integer }
paths:
  /pets:
    get:
      operationId: listPets
      summary: Lista os pets
      parameters:
        - { name: limite, in: query, schema: { type: integer } }
    post:
      operationId: createPet
      requestBody:
        content:
          application/json:
            schema: { $ref: "#/components/schemas/NovoPet" }
  /pets/{petId}:
    parameters:
      - { name: petId, in: path, required: true, schema: { type: string } }
    delete:
      description: |
        Apaga o pet.
        Não tem volta.
"##,
        )
        .unwrap()
    }

    #[test]
    fn openapi_vira_conector_que_carrega_de_volta() {
        let s = de_openapi(&doc(), "Pets").unwrap();
        assert_eq!(s.slug, "pets");
        assert_eq!(s.display_name, "Loja de Pets");
        assert_eq!(s.token_url, "https://pets.example/oauth/token");
        assert_eq!(s.client_id, "${PETS_CLIENT_ID}");
        assert_eq!(s.scopes.len(), 2);
        let ids: Vec<&str> = s.actions.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, ["list_pets", "create_pet", "delete_pets_pet_id"]);
        let lista = &s.actions[0];
        assert!(!lista.requires_approval);
        assert_eq!(lista.url_template, "https://api.pets.example/v1/pets");
        let tipos: Vec<TipoAcao> = s.actions.iter().map(|a| a.tipo).collect();
        assert_eq!(tipos, [TipoAcao::Le, TipoAcao::Escreve, TipoAcao::Apaga]);
        let criar = &s.actions[1];
        assert!(criar.requires_approval);
        let esquema = criar.body_schema.as_ref().unwrap();
        assert_eq!(esquema["required"], json!(["nome"]));
        assert_eq!(esquema["properties"]["idade"]["type"], "integer");
        let apagar = &s.actions[2];
        assert_eq!(apagar.description, "Apaga o pet.");
        assert_eq!(
            apagar.body_schema.as_ref().unwrap()["required"],
            json!(["petId"])
        );

        // O YAML gerado é aceito pelo mesmo carregador dos specs.
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("pets.yaml"), para_yaml(&s).unwrap()).unwrap();
        let reg = crate::manifest::SpecRegistry::load_dir(dir.path()).unwrap();
        assert_eq!(reg.get("pets").unwrap().actions.len(), 3);
    }

    #[test]
    fn recusa_swagger_2_e_servidor_relativo() {
        assert!(de_openapi(&json!({"swagger": "2.0"}), "x").is_err());
        let mut d = doc();
        d["servers"] = json!([{ "url": "/v1" }]);
        assert!(de_openapi(&d, "x").is_err());
    }
}
