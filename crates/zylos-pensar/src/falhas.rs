//! Falhas do provedor com nome (F39.13): o laço do agente reage conforme o tipo (limite de
//! uso, contexto cheio, rede...) em vez de só quebrar, e os argumentos de ferramenta que um
//! modelo fraco manda cortados ou sujos são consertados quando dá.

use std::collections::BTreeSet;

use serde::Serialize;
use serde_json::Value;

use reqwest::header::HeaderMap;
use zylos_egress::varredura::{mascarar, Segredos};

use crate::chaves::Segredo;
use crate::linguas::ErroProvedor;

/// O tipo de uma falha do provedor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ClasseFalha {
    LimiteUso,
    ContextoCheio,
    Indisponivel,
    Rede,
    TempoEsgotado,
    Autenticacao,
    PedidoRecusado,
    RespostaEstranha,
    ModeloDesconhecido,
}

const SINAIS_MODELO: &[&str] = &[
    "model_not_found",
    "unknown model",
    "invalid model",
    "modelo não existe",
];

const SINAIS_LIMITE: &[&str] = &[
    "rate limit",
    "rate_limit",
    "quota",
    "too many requests",
    "billing",
    "credit balance",
];

const SINAIS_CONTEXTO: &[&str] = &[
    "context_length_exceeded",
    "exceed_context_size",
    "available context size",
    "maximum context length",
    "context window",
    "prompt is too long",
    "too many tokens",
    "input is too long",
    "reduce the length",
];

/// Dá nome à falha do provedor.
pub fn classificar(e: &ErroProvedor) -> ClasseFalha {
    match e {
        ErroProvedor::TempoEsgotado { .. } => ClasseFalha::TempoEsgotado,
        ErroProvedor::Rede { .. } => ClasseFalha::Rede,
        ErroProvedor::RespostaEstranha { .. } => ClasseFalha::RespostaEstranha,
        ErroProvedor::Recusou { status, trecho, .. } => {
            let t = trecho.to_lowercase();
            let tem = |sinais: &[&str]| sinais.iter().any(|s| t.contains(s));
            if matches!(status, 402 | 429) || tem(SINAIS_LIMITE) {
                ClasseFalha::LimiteUso
            } else if *status == 413 || tem(SINAIS_CONTEXTO) {
                ClasseFalha::ContextoCheio
            } else if matches!(status, 400 | 404 | 422) && modelo_desconhecido(&t) {
                ClasseFalha::ModeloDesconhecido
            } else if matches!(status, 401 | 403) {
                ClasseFalha::Autenticacao
            } else if (500..=599).contains(status) {
                ClasseFalha::Indisponivel
            } else {
                ClasseFalha::PedidoRecusado
            }
        }
    }
}

impl ClasseFalha {
    /// Frase curta para a pessoa.
    pub fn em_texto(self) -> &'static str {
        match self {
            ClasseFalha::LimiteUso => "o provedor recusou por limite de uso (taxa ou cota)",
            ClasseFalha::ContextoCheio => "a conversa passou do limite de contexto do modelo",
            ClasseFalha::Indisponivel => "o provedor está fora do ar ou sobrecarregado",
            ClasseFalha::Rede => "falha de rede ao falar com o provedor",
            ClasseFalha::TempoEsgotado => "o provedor demorou demais para responder",
            ClasseFalha::Autenticacao => "o provedor recusou a chave (autenticação)",
            ClasseFalha::PedidoRecusado => "o provedor recusou o pedido",
            ClasseFalha::ModeloDesconhecido => "o provedor não conhece este modelo; confira o nome",
            ClasseFalha::RespostaEstranha => {
                "o provedor devolveu uma resposta que não deu para ler"
            }
        }
    }
}

// F46.1: erro do provedor sem segredo e com o id do pedido só quando é seguro mostrar.

static URL_COM_SENHA: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"(?i)\b([a-z][a-z0-9+.\-]*://[^\s/?#@:]+:)[^\s/?#@]+@")
        .expect("padrão de URL com senha")
});

/// Monta o trecho de erro seguro: tira a chave do bot, outros segredos conhecidos e corta.
pub fn trecho_seguro(texto: &str, chave: &Segredo) -> String {
    let sem = crate::linguas::sem_chave(texto, chave);
    let (mas, _) = mascarar(&sem, &Segredos::novo());
    // `mascarar` não troca a senha de URL (`postgres://ana:senha@db`): tira aqui.
    let mas = URL_COM_SENHA.replace_all(&mas, "${1}***@");
    crate::linguas::cortar(&mas)
}

/// Le o identificador do pedido dos cabecalhos, aceitando so valores seguramente exibiveis.
pub fn id_pedido(cab: &HeaderMap, chave: &Segredo) -> Option<String> {
    let valor = cab.get("x-request-id").or_else(|| cab.get("request-id"))?;
    let texto = std::str::from_utf8(valor.as_bytes()).ok()?;
    if texto.is_empty() || texto.len() > 128 {
        return None;
    }
    if !texto
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return None;
    }
    if !chave.vazio() && chave.expor().chars().count() >= crate::linguas::MIN_CHAVE_MASCARADA {
        let k = chave.expor();
        if k.contains(texto) || texto.contains(k) {
            return None;
        }
    }
    Some(texto.to_string())
}

/// Trecho seguro do erro, com o id do pedido no fim quando disponivel.
pub fn trecho_com_pedido(texto: &str, chave: &Segredo, cab: &HeaderMap) -> String {
    let trecho = trecho_seguro(texto, chave);
    match id_pedido(cab, chave) {
        Some(id) => format!("{} (pedido {})", trecho, id),
        None => trecho,
    }
}

/// Começo das chaves que o `serde_json` reserva para si (`raw_value`, `arbitrary_precision`).
const CHAVE_INTERNA: &str = "$serde_json::private::";

/// O campo que guarda, como texto, argumentos que não dá para usar.
pub const ARGUMENTOS_INVALIDOS: &str = "_argumentos_invalidos";

/// O valor tem, em algum nível, uma chave que o `serde_json` reserva para si? Ao reler um
/// objeto que começa por ela, ele falha (a execução gravada não abre mais) ou, com a chave
/// sozinha, troca o objeto inteiro pelo conteúdo dela (defeito 231).
pub fn tem_chave_interna(v: &Value) -> bool {
    match v {
        Value::Object(m) => m
            .iter()
            .any(|(k, v)| k.starts_with(CHAVE_INTERNA) || tem_chave_interna(v)),
        Value::Array(a) => a.iter().any(tem_chave_interna),
        _ => false,
    }
}

/// Troca argumentos com chave interna do `serde_json` pelo texto deles, que se grava e se relê
/// igual. A ferramenta recusa a chamada, e o modelo recebe o erro.
pub fn conter_chave_interna(argumentos: &mut Value) {
    if tem_chave_interna(argumentos) {
        *argumentos = serde_json::json!({ ARGUMENTOS_INVALIDOS: argumentos.to_string() });
    }
}

const LIMITE_REPARO: usize = 1 << 20;

/// Conserta argumentos de ferramenta que vieram cortados ou sujos (cerca markdown, texto em
/// volta, vírgula sobrando, string ou chaves sem fechar). Só devolve um objeto JSON, e nunca um
/// com chave interna do `serde_json` ([`tem_chave_interna`]).
pub fn reparar_json(bruto: &str) -> Option<Value> {
    if bruto.len() > LIMITE_REPARO {
        return None;
    }
    let sem_cerca = bruto
        .trim()
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim();
    let inicio = sem_cerca.find('{')?;
    let s = &sem_cerca[inicio..];
    let objeto = |t: &str| {
        serde_json::from_str::<Value>(t)
            .ok()
            .filter(|v| v.is_object() && !tem_chave_interna(v))
    };
    if let Some(v) = objeto(s) {
        return Some(v);
    }
    // Texto depois do objeto completo.
    if let Some(fim) = s.rfind('}') {
        if let Some(v) = objeto(&s[..=fim]) {
            return Some(v);
        }
    }
    objeto(&fechar(s))
}

/// Tira vírgulas antes de fechamento e fecha string, valor e chaves abertos no fim.
fn fechar(s: &str) -> String {
    let mut saida = String::with_capacity(s.len() + 8);
    let mut pilha = Vec::new();
    let mut em_string = false;
    let mut escape = false;
    for c in s.chars() {
        if em_string {
            saida.push(c);
            if escape {
                escape = false;
            } else if c == '\\' {
                escape = true;
            } else if c == '"' {
                em_string = false;
            }
            continue;
        }
        match c {
            '"' => em_string = true,
            '{' | '[' => pilha.push(c),
            '}' | ']' => {
                // Fechamento sem abertura correspondente sobra do corte: sai.
                if pilha.pop().is_none() {
                    continue;
                }
                tirar_virgula(&mut saida);
            }
            _ => {}
        }
        saida.push(c);
    }
    if em_string {
        if escape {
            saida.pop();
        }
        saida.push('"');
    }
    let fim = saida.trim_end().chars().last();
    if fim == Some(':') {
        saida.push_str("null");
    }
    tirar_virgula(&mut saida);
    while let Some(a) = pilha.pop() {
        saida.push(if a == '{' { '}' } else { ']' });
    }
    saida
}

fn tirar_virgula(s: &mut String) {
    let corte = s.trim_end().len();
    s.truncate(corte);
    if s.ends_with(',') {
        s.pop();
    }
}

/// A recusa diz que o provedor não tem o modelo pedido. `t` já em minúsculas.
fn modelo_desconhecido(t: &str) -> bool {
    SINAIS_MODELO.iter().any(|s| t.contains(s))
        || (t.contains("model") && (t.contains("does not exist") || t.contains("not found")))
}

/// Os nomes da lista mais parecidos com `modelo`, do mais parecido para o menos (até 3).
pub fn nomes_parecidos(modelo: &str, lista: &[String]) -> Vec<String> {
    let alvo = pedacos(modelo);
    let mut achados: Vec<(usize, &String)> = lista
        .iter()
        .filter_map(|nome| {
            let outro = pedacos(nome);
            let comum = alvo.intersection(&outro).count();
            let total = alvo.union(&outro).count();
            let pontos = (comum * 100).checked_div(total)?;
            (pontos >= 40).then_some((pontos, nome))
        })
        .collect();
    achados.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(b.1)));
    achados
        .into_iter()
        .take(3)
        .map(|(_, n)| n.clone())
        .collect()
}

/// `anthropic/claude-sonnet-5.5[1m]` → {claude, sonnet, 5}.
fn pedacos(nome: &str) -> BTreeSet<String> {
    let nome = nome.rsplit('/').next().unwrap_or(nome);
    nome.trim_end_matches("[1m]")
        .to_lowercase()
        .split(['-', '.', '_', ':'])
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect()
}

/// Depois de cada um destes textos vem o limite de contexto do modelo, em tokens.
const ANTES_DO_LIMITE: &[(&str, &str)] = &[
    ("maximum context length is", ""),
    ("prompt is too long:", ">"),
    ("exceeds the context window of", ""),
    ("n_ctx", ""),
    ("context size", ""),
];

/// O limite de contexto (em tokens) que a recusa anuncia, quando há um número claro.
pub fn limite_de_contexto(trecho: &str) -> Option<u32> {
    let t = trecho.to_lowercase();
    let resto = ANTES_DO_LIMITE.iter().find_map(|(frase, separador)| {
        let (_, resto) = t.split_once(frase)?;
        Some(resto.split_once(separador)?.1)
    })?;
    let inicio = resto.find(|c: char| c.is_ascii_digit())?;
    let numero: String = resto[inicio..]
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == ',')
        .filter(|c| *c != ',')
        .collect();
    let n: u32 = numero.parse().ok()?;
    (1024..=10_000_000).contains(&n).then_some(n)
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    fn recusou(status: u16, trecho: &str) -> ClasseFalha {
        classificar(&ErroProvedor::Recusou {
            status,
            trecho: trecho.into(),
            espera_s: None,
            repetir: None,
        })
    }

    #[test]
    fn classifica_pelo_status_e_pelo_texto() {
        use ClasseFalha::*;
        assert_eq!(recusou(429, ""), LimiteUso);
        assert_eq!(recusou(402, "payment required"), LimiteUso);
        assert_eq!(recusou(400, "insufficient_quota"), LimiteUso);
        assert_eq!(
            recusou(400, r#"{"code":"context_length_exceeded"}"#),
            ContextoCheio
        );
        assert_eq!(
            recusou(400, "prompt is too long: 210000 tokens"),
            ContextoCheio
        );
        // 301: a recusa do llama-server.
        let llama = r#"{"error":{"code":400,"message":"request (5166 tokens) exceeds the available context size (4096 tokens), try increasing it","type":"exceed_context_size_error"}}"#;
        assert_eq!(recusou(400, llama), ContextoCheio);
        assert_eq!(limite_de_contexto(llama), Some(4096));
        assert_eq!(recusou(413, "payload too large"), ContextoCheio);
        assert_eq!(recusou(400, "bad request"), PedidoRecusado);
        assert_eq!(recusou(401, ""), Autenticacao);
        assert_eq!(recusou(503, ""), Indisponivel);
        assert_eq!(recusou(529, "overloaded"), Indisponivel);
        assert_eq!(
            classificar(&ErroProvedor::Rede { motivo: "x".into() }),
            Rede
        );
        assert_eq!(
            classificar(&ErroProvedor::TempoEsgotado { segundos: 1 }),
            TempoEsgotado
        );
    }

    #[test]
    fn conserta_argumentos() {
        let casos = [
            (r#"{"a":1}"#, json!({"a": 1})),
            (
                r#"{"caminho":"a.txt","conteudo":"ola"#,
                json!({"caminho": "a.txt", "conteudo": "ola"}),
            ),
            (r#"{"a":1,}"#, json!({"a": 1})),
            (r#"{"a":1}}"#, json!({"a": 1})),
            (r#"{"a":"x\\"#, json!({"a": "x\\"})),
            ("```json\n{\"a\":1}\n```", json!({"a": 1})),
            ("aqui: {\"a\":1} fim", json!({"a": 1})),
            (r#"{"a":"#, json!({"a": null})),
            (r#"{"a":[1,2"#, json!({"a": [1, 2]})),
            (r#"{"a":[1,2,"#, json!({"a": [1, 2]})),
            (r#"{"a":{"b":1},"c":"x"#, json!({"a": {"b": 1}, "c": "x"})),
            (r#"{"a":"x\"#, json!({"a": "x"})),
            (r#"{"a":"tem } dentro"#, json!({"a": "tem } dentro"})),
        ];
        for (bruto, esperado) in casos {
            assert_eq!(reparar_json(bruto), Some(esperado), "{bruto}");
        }
    }

    #[test]
    fn chave_interna_do_serde_json_nao_passa() {
        // A entrada que o fuzz achou (defeito 231), e a mesma chave mais para dentro.
        for bruto in [
            r#"{"o":"r","$serde_json::private::RawValue":"[0E2,2222"#,
            r#"{"o":[{"a":1,"$serde_json::private::RawValue":"{}"}]}"#,
            r#"{"o":{"a":1,"\u0024serde_json::private::Number":"1"}}"#,
        ] {
            assert_eq!(reparar_json(bruto), None, "{bruto}");
        }
        // No texto de um valor ela é só texto.
        let v = json!({"texto": "$serde_json::private::RawValue"});
        assert_eq!(reparar_json(&v.to_string()), Some(v));
    }

    #[test]
    fn argumentos_contidos_se_releem_iguais() {
        let mut v = json!({"a": 1, "$serde_json::private::RawValue": "{\"caminho\":\"outro\"}"});
        conter_chave_interna(&mut v);
        assert!(v[ARGUMENTOS_INVALIDOS].is_string());
        assert_eq!(serde_json::from_str::<Value>(&v.to_string()).unwrap(), v);
        let mut bom = json!({"a": {"b": [1]}});
        conter_chave_interna(&mut bom);
        assert_eq!(bom, json!({"a": {"b": [1]}}));
    }

    #[test]
    fn nao_inventa_objeto() {
        assert_eq!(reparar_json("oi"), None);
        assert_eq!(reparar_json("[1]"), None);
        assert_eq!(reparar_json(""), None);
        assert_eq!(reparar_json(&"{".repeat(LIMITE_REPARO + 1)), None);
    }
}

#[cfg(test)]
mod testes_46_1 {
    use super::*;
    use reqwest::header::HeaderValue;

    fn chave_bot() -> Segredo {
        Segredo::de_fora(&format!("sk-teste-{}", "0123456789abcdefghij"))
    }

    fn corpo() -> String {
        let outra = format!("sk-ant-api03-{}", "A".repeat(28));
        let url = format!("postgres://ana:{}@db/x", "s3nha");
        format!("erro: sk-teste-0123456789abcdefghij outra {outra} url {url}")
    }

    #[test]
    fn nenhuma_chave_aparece() {
        let chave = chave_bot();
        let res = trecho_seguro(&corpo(), &chave);
        assert!(!res.contains(&format!("sk-teste-{}", "0123456789abcdefghij")));
        assert!(!res.contains(&format!("sk-ant-api03-{}", "A".repeat(28))));
        assert!(!res.contains(&format!("postgres://ana:{}@db/x", "s3nha")));
        assert!(!res.contains("s3nha"));
    }

    #[test]
    fn corpo_grande_e_cortado() {
        let corpo = "x".repeat(5000);
        let res = trecho_seguro(&corpo, &chave_bot());
        assert!(res.chars().count() <= 301);
    }

    #[test]
    fn id_valido_e_aceito() {
        let mut cab = HeaderMap::new();
        cab.insert("x-request-id", HeaderValue::from_static("req_01ABcd-9"));
        let res = trecho_com_pedido(&corpo(), &chave_bot(), &cab);
        assert!(res.contains("(pedido req_01ABcd-9)"));
    }

    #[test]
    fn ids_recusados() {
        let chave = chave_bot();
        let pedaco = &chave.expor()[..20];
        let casos = [
            "",
            &"a".repeat(129),
            "com espaco",
            "com/barra",
            "com\u{e9}acento",
            chave.expor(),
            pedaco,
        ];
        for caso in casos {
            let mut cab = HeaderMap::new();
            cab.insert(
                "x-request-id",
                HeaderValue::from_str(caso)
                    .unwrap_or_else(|_| HeaderValue::from_bytes(caso.as_bytes()).unwrap()),
            );
            assert_eq!(
                id_pedido(&cab, &chave),
                None,
                "recusou falhou para: {:?}",
                caso
            );
        }
    }

    #[test]
    fn x_request_id_tem_prioridade() {
        let mut cab = HeaderMap::new();
        cab.insert("request-id", HeaderValue::from_static("req_secundario"));
        cab.insert("x-request-id", HeaderValue::from_static("req_principal"));
        let res = trecho_com_pedido(&corpo(), &chave_bot(), &cab);
        assert!(res.contains("(pedido req_principal)"));
        assert!(!res.contains("req_secundario"));
    }

    #[test]
    fn valor_com_acento_e_recusado() {
        let mut cab = HeaderMap::new();
        cab.insert(
            "x-request-id",
            HeaderValue::from_bytes("ré".as_bytes()).unwrap(),
        );
        assert_eq!(id_pedido(&cab, &chave_bot()), None);
    }

    #[test]
    fn modelo_que_nao_existe_tem_classe_propria() {
        let recusa = |status, trecho: &str| ErroProvedor::Recusou {
            status,
            trecho: trecho.into(),
            espera_s: None,
            repetir: None,
        };
        let e = recusa(404, "The model `gpt-9` does not exist");
        assert_eq!(classificar(&e), ClasseFalha::ModeloDesconhecido);
        let e = recusa(404, "page not found");
        assert_eq!(classificar(&e), ClasseFalha::PedidoRecusado);
    }

    #[test]
    fn sugere_os_nomes_parecidos() {
        let lista: Vec<String> = ["claude-opus-5-6", "claude-sonnet-5-5", "gpt-6-astra"]
            .map(String::from)
            .into();
        assert_eq!(
            nomes_parecidos("anthropic/claude-sonnet-5.6", &lista),
            ["claude-sonnet-5-5", "claude-opus-5-6"]
        );
        assert!(nomes_parecidos("mimo", &lista).is_empty());
    }

    #[test]
    fn le_o_limite_na_recusa() {
        let casos = [
            (
                "This model's maximum context length is 128,000 tokens",
                Some(128_000),
            ),
            (
                "prompt is too long: 210000 tokens > 200000 maximum",
                Some(200_000),
            ),
            (
                "request (9000 tokens) exceeds the context window of 8192",
                Some(8192),
            ),
            ("exceeds n_ctx (4096)", Some(4096)),
            ("context size is 12", None),
            ("prompt is too long", None),
        ];
        for (trecho, limite) in casos {
            assert_eq!(limite_de_contexto(trecho), limite, "{trecho}");
        }
    }
}
