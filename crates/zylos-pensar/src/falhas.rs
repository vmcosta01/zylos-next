//! Falhas do provedor com nome (F39.13): o laço do agente reage conforme o tipo (limite de
//! uso, contexto cheio, rede...) em vez de só quebrar, e os argumentos de ferramenta que um
//! modelo fraco manda cortados ou sujos são consertados quando dá.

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
}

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
    /// Tentar de novo (com espera) pode resolver.
    pub fn repetir_vale(self) -> bool {
        matches!(
            self,
            ClasseFalha::LimiteUso
                | ClasseFalha::Indisponivel
                | ClasseFalha::Rede
                | ClasseFalha::TempoEsgotado
        )
    }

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

const LIMITE_REPARO: usize = 1 << 20;

/// Conserta argumentos de ferramenta que vieram cortados ou sujos (cerca markdown, texto em
/// volta, vírgula sobrando, string ou chaves sem fechar). Só devolve um objeto JSON.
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
            .filter(Value::is_object)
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
        assert!(LimiteUso.repetir_vale() && !ContextoCheio.repetir_vale());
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
}
