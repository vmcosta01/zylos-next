//! F37.10 — resposta em formato garantido.
//! Lógica pura: extrai JSON do texto do modelo, valida contra um JSON Schema (Draft 7)
//! e produz mensagens de erro legíveis em português para devolver ao modelo.

use serde_json::Value;

pub const MAX_TENTATIVAS: u32 = 2;
pub const NOTA_FORMATO: &str = "[formato do zylos]";
pub const MAX_ESQUEMA_BYTES: usize = 64 * 1024;

/// Limite de erros reportados por `conferir`.
const MAX_ERROS: usize = 10;

pub struct Formato {
    esquema: Value,
    validador: jsonschema::JSONSchema,
}

impl Formato {
    /// Cria um validador a partir do esquema. Erro (em português) se: maior que
    /// `MAX_ESQUEMA_BYTES` serializado, não é objeto JSON, não compila, ou contém
    /// `$ref` para fora (qualquer `$ref` que não comece com `#`).
    pub fn novo(esquema: Value) -> Result<Formato, String> {
        let serializado =
            serde_json::to_vec(&esquema).map_err(|e| format!("esquema não serializável: {e}"))?;
        if serializado.len() > MAX_ESQUEMA_BYTES {
            return Err(format!(
                "esquema grande demais: {} bytes (máximo é {MAX_ESQUEMA_BYTES})",
                serializado.len()
            ));
        }
        if !esquema.is_object() {
            return Err("o esquema precisa ser um objeto JSON".to_string());
        }
        if let Some(referencia) = ref_para_fora(&esquema) {
            return Err(format!(
                "o esquema não pode ter `$ref` para fora: {referencia}"
            ));
        }
        let validador = jsonschema::JSONSchema::options()
            .with_draft(jsonschema::Draft::Draft7)
            .compile(&esquema)
            .map_err(|e| format!("esquema inválido: {e}"))?;
        Ok(Formato { esquema, validador })
    }

    /// O esquema original.
    pub fn esquema(&self) -> &Value {
        &self.esquema
    }

    /// Texto que vai junto da tarefa: responder no fim SÓ com um JSON válido para este
    /// esquema, sem texto antes nem depois, sem cerca de código.
    pub fn instrucao(&self) -> String {
        let compacto = serde_json::to_string(&self.esquema)
            .unwrap_or_else(|_| "<esquema não serializável>".to_string());
        format!(
            "No fim da sua resposta, responda SÓ com um JSON válido que obedeça a este esquema \
             JSON (sem texto antes nem depois, sem cerca de código): {compacto}"
        )
    }

    /// Extrai o primeiro JSON de topo do texto e valida contra o esquema.
    /// Ok = o valor. Err = lista de erros legíveis (no máximo 10).
    pub fn conferir(&self, texto: &str) -> Result<Value, Vec<String>> {
        let fatia = match extrair_json(texto) {
            Some(f) => f,
            None => return Err(vec!["a resposta não tem um JSON".to_string()]),
        };
        let valor: Value = match serde_json::from_str(fatia) {
            Ok(v) => v,
            Err(e) => return Err(vec![format!("JSON inválido: {e}")]),
        };
        let erros: Vec<String> = match self.validador.validate(&valor) {
            Ok(()) => Vec::new(),
            Err(erros) => erros
                .take(MAX_ERROS)
                .map(|e| {
                    let caminho = e.instance_path.to_string();
                    let caminho = caminho.trim_start_matches('/');
                    if caminho.is_empty() {
                        format!("na raiz: {e}")
                    } else {
                        format!("em `/{caminho}`: {e}")
                    }
                })
                .collect(),
        };
        if erros.is_empty() {
            Ok(valor)
        } else {
            Err(erros)
        }
    }
}

impl std::fmt::Debug for Formato {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Formato({})", self.esquema)
    }
}

impl Clone for Formato {
    fn clone(&self) -> Self {
        // O esquema já foi validado; recompilar não deve falhar.
        Formato::novo(self.esquema.clone())
            .expect("recompilar um esquema já validado não pode falhar")
    }
}

/// Tira cerca ```json ... ``` (ou ``` ... ```) se houver; depois acha o PRIMEIRO valor
/// JSON de topo (objeto `{...}` ou lista `[...]`) por varredura com contagem de
/// chaves/colchetes que respeita strings e escapes. Texto inteiro já sendo JSON também vale.
pub fn extrair_json(texto: &str) -> Option<&str> {
    let texto = tirar_cerca(texto);
    // Um trecho entre chaves que não é JSON ("{inicio}") não conta: procura o próximo.
    let mut desde = 0;
    let mut tentativas = 0;
    while let Some(rel) = texto[desde..].find(['{', '[']) {
        tentativas += 1;
        if tentativas > 200 {
            break;
        }
        let ini = desde + rel;
        if let Some(c) = primeiro_bloco(&texto[ini..]) {
            if serde_json::from_str::<serde_json::Value>(c).is_ok() {
                return Some(c);
            }
        }
        desde = ini + 1;
    }
    // Nenhum bloco válido: devolve o primeiro equilibrado (o erro do serde explica).
    texto
        .find(['{', '['])
        .and_then(|i| primeiro_bloco(&texto[i..]))
}

/// O primeiro bloco equilibrado de `{}`/`[]` no começo de `texto`, respeitando strings.
fn primeiro_bloco(texto: &str) -> Option<&str> {
    let bytes = texto.as_bytes();
    let mut inicio: Option<usize> = None;
    let mut profundidade: usize = 0;
    let mut dentro_de_string = false;
    let mut escapado = false;
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if dentro_de_string {
            if escapado {
                escapado = false;
            } else if b == b'\\' {
                escapado = true;
            } else if b == b'"' {
                dentro_de_string = false;
            }
        } else {
            match b {
                b'"' => dentro_de_string = true,
                b'{' | b'[' => {
                    if inicio.is_none() {
                        inicio = Some(i);
                    }
                    profundidade += 1;
                }
                b'}' | b']' if inicio.is_some() => {
                    profundidade -= 1;
                    if profundidade == 0 {
                        return inicio.map(|ini| &texto[ini..=i]);
                    }
                }
                _ => {}
            }
        }
        i += 1;
    }
    None
}

/// O primeiro `$ref` (em qualquer nível) que não aponta para dentro do próprio esquema.
fn ref_para_fora(v: &Value) -> Option<String> {
    match v {
        Value::Object(m) => {
            if let Some(Value::String(r)) = m.get("$ref") {
                if !r.starts_with('#') {
                    return Some(r.clone());
                }
            }
            m.values().find_map(ref_para_fora)
        }
        Value::Array(a) => a.iter().find_map(ref_para_fora),
        _ => None,
    }
}

/// Remove cerca de código Markdown (` ```json `, ` ``` `) se houver.
fn tirar_cerca(texto: &str) -> &str {
    let aparado = texto.trim();
    if let Some(resto) = aparado.strip_prefix("```") {
        // pula o idioma opcional na mesma linha (ex.: "json")
        let resto = match resto.find('\n') {
            Some(pos) => &resto[pos + 1..],
            None => resto,
        };
        return resto
            .trim()
            .strip_suffix("```")
            .unwrap_or(resto.trim())
            .trim();
    }
    aparado
}

/// A nota que volta ao modelo quando a resposta saiu fora do formato.
pub fn nota_de_erro(erros: &[String], tentativa: u32) -> String {
    format!(
        "{NOTA_FORMATO} A resposta final não está no formato pedido (tentativa {tentativa} de \
         {MAX_TENTATIVAS}): {}. Responda de novo SÓ com o JSON corrigido.",
        erros.join("; ")
    )
}

/// Lê o texto de um arquivo (via CLI) contendo o esquema em JSON.
pub fn ler_esquema(texto: &str) -> Result<Value, String> {
    serde_json::from_str(texto).map_err(|e| format!("JSON do esquema inválido: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn extrai_com_cerca_json() {
        let texto = "```json\n{\"a\": 1}\n```";
        assert_eq!(extrair_json(texto), Some("{\"a\": 1}"));
    }

    #[test]
    fn extrai_com_cerca_sem_idioma() {
        let texto = "```\n{\"a\": 1}\n```";
        assert_eq!(extrair_json(texto), Some("{\"a\": 1}"));
    }

    #[test]
    fn extrai_com_texto_antes_e_depois() {
        let texto = "vou responder {inicio} ok\n{\"a\": {\"b\": [1, 2]}} fim da resposta";
        assert_eq!(extrair_json(texto), Some("{\"a\": {\"b\": [1, 2]}}"));
    }

    #[test]
    fn extrai_com_chaves_dentro_de_string() {
        let texto = "texto {falso} antes {\"a\": \"b}c{\"} depois";
        assert_eq!(extrair_json(texto), Some("{\"a\": \"b}c{\"}"));
    }

    #[test]
    fn extrai_com_escapes_e_chaves_em_string() {
        let texto = "bla {\"a\": \"x\\\"}y\"}";
        assert_eq!(extrair_json(texto), Some("{\"a\": \"x\\\"}y\"}"));
    }

    #[test]
    fn extrai_lista_no_topo() {
        let texto = "resposta: [1, {\"a\": 2}] fim";
        assert_eq!(extrair_json(texto), Some("[1, {\"a\": 2}]"));
    }

    #[test]
    fn texto_inteiro_json_vale() {
        let texto = "{\"a\": 1}";
        assert_eq!(extrair_json(texto), Some("{\"a\": 1}"));
    }

    #[test]
    fn sem_json_devolve_none() {
        assert_eq!(extrair_json("apenas texto, sem chaves"), None);
        assert_eq!(extrair_json(""), None);
    }

    fn formato_simples() -> Formato {
        Formato::novo(json!({
            "type": "object",
            "properties": {
                "nome": {"type": "string"},
                "idade": {"type": "integer"}
            },
            "required": ["nome", "idade"]
        }))
        .expect("esquema simples deve compilar")
    }

    #[test]
    fn conferir_ok() {
        let f = formato_simples();
        let valor = f
            .conferir("a resposta é {\"nome\": \"ana\", \"idade\": 30}")
            .expect("deve validar");
        assert_eq!(valor, json!({"nome": "ana", "idade": 30}));
    }

    #[test]
    fn conferir_ok_com_cerca() {
        let f = formato_simples();
        let texto = "```json\n{\"nome\": \"ana\", \"idade\": 30}\n```";
        assert!(f.conferir(texto).is_ok());
    }

    #[test]
    fn conferir_campo_obrigatorio_faltando() {
        let f = formato_simples();
        let erros = f.conferir("{\"idade\": 30}").expect_err("deve falhar");
        assert!(erros.len() <= MAX_ERROS);
        assert!(erros.iter().any(|e| e.contains("nome")), "erros: {erros:?}");
    }

    #[test]
    fn conferir_tipo_errado_em_idade() {
        let f = formato_simples();
        let erros = f
            .conferir("{\"nome\": \"ana\", \"idade\": \"muita\"}")
            .expect_err("deve falhar");
        assert!(
            erros.iter().any(|e| e.contains("/idade")),
            "erros: {erros:?}"
        );
    }

    #[test]
    fn conferir_sem_json() {
        let f = formato_simples();
        let erros = f.conferir("não tem JSON aqui").expect_err("deve falhar");
        assert_eq!(erros, vec!["a resposta não tem um JSON"]);
    }

    #[test]
    fn conferir_json_quebrado() {
        let f = formato_simples();
        let erros = f.conferir("{\"nome\": \"ana\",}").expect_err("deve falhar");
        assert_eq!(erros.len(), 1);
        assert!(erros[0].starts_with("JSON inválido:"), "erros: {erros:?}");
    }

    #[test]
    fn conferir_limite_de_dez_erros() {
        let f = Formato::novo(json!({
            "type": "object",
            "properties": {
                "a": {"type": "array", "minItems": 2, "items": {"type": "object",
                    "properties": {"x": {"const": 1}}, "required": ["x"]}}
            }
        }))
        .expect("deve compilar");
        let itens: Vec<String> = (0..20).map(|i| format!("{{\"x\": {i}}}")).collect();
        let erros = f
            .conferir(&format!("{{\"a\": [{}]}}", itens.join(", ")))
            .expect_err("deve falhar");
        assert_eq!(erros.len(), MAX_ERROS);
    }

    #[test]
    fn novo_recusa_nao_objeto() {
        let err = Formato::novo(json!([1, 2])).expect_err("deve recusar");
        assert!(err.contains("objeto"), "erro: {err}");
    }

    #[test]
    fn novo_recusa_ref_externa() {
        let err = Formato::novo(json!({"$ref": "http://x"})).expect_err("deve recusar");
        assert!(err.contains("$ref"), "erro: {err}");
    }

    #[test]
    fn novo_aceita_ref_interna() {
        assert!(Formato::novo(json!({"$ref": "#/definitions/x"})).is_ok());
        let aninhado = json!({"type": "object", "properties": {"a": {"$ref": "outro.json"}}});
        assert!(Formato::novo(aninhado).unwrap_err().contains("outro.json"));
    }

    #[test]
    fn novo_recusa_esquema_grande() {
        let grande = json!({"x": "a".repeat(MAX_ESQUEMA_BYTES)});
        let err = Formato::novo(grande).expect_err("deve recusar");
        assert!(err.contains("grande demais"), "erro: {err}");
    }

    #[test]
    fn novo_recusa_esquema_que_nao_compila() {
        let err = Formato::novo(json!({"type": 12})).expect_err("deve recusar");
        assert!(err.contains("esquema inválido"), "erro: {err}");
    }

    #[test]
    fn instrucao_contem_esquema_e_json() {
        let f = formato_simples();
        let texto = f.instrucao();
        assert!(texto.contains("JSON"));
        assert!(texto.contains("\"nome\""));
    }

    #[test]
    fn nota_de_erro_contem_nota_e_tentativa() {
        let nota = nota_de_erro(&["em `/idade`: tipo errado".to_string()], 1);
        assert!(nota.contains(NOTA_FORMATO));
        assert!(nota.contains("tentativa 1 de 2"), "nota: {nota}");
        assert!(nota.contains("/idade"));
    }

    #[test]
    fn debug_mostra_so_o_esquema() {
        let f = formato_simples();
        let texto = format!("{f:?}");
        assert!(texto.contains("\"nome\""), "debug: {texto}");
    }

    #[test]
    fn clone_recompila() {
        let f = formato_simples();
        let g = f.clone();
        assert_eq!(f.esquema(), g.esquema());
        assert!(g.conferir("{\"nome\": \"ana\", \"idade\": 30}").is_ok());
    }

    #[test]
    fn ler_esquema_ok_e_erro() {
        let v = ler_esquema("{\"type\": \"object\"}").expect("deve ler");
        assert_eq!(v, json!({"type": "object"}));
        let err = ler_esquema("{quebrado").expect_err("deve falhar");
        assert!(err.contains("JSON do esquema inválido"), "erro: {err}");
    }
}
