//! `/contexto` e `/compactar [foco]` no chat (F37.6). Valem para a execução em andamento: sem
//! uma, o chat explica. `/ajuda` lista os comandos com barra que o chat entende (F37.11).

use serde_json::Value;

/// Um comando de contexto lido da caixa de texto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComandoContexto {
    Contexto,
    /// Com o foco (o que o resumo deve manter), se houver.
    Compactar(Option<String>),
    Ajuda,
}

/// Lê `/contexto`, `/compactar [foco]` e `/ajuda` no começo da mensagem.
pub fn comando(texto: &str) -> Option<ComandoContexto> {
    let t = texto.trim();
    let (cabeca, resto) = t.split_once(char::is_whitespace).unwrap_or((t, ""));
    let resto = resto.trim();
    match cabeca.to_lowercase().as_str() {
        "/contexto" | "/context" if resto.is_empty() => Some(ComandoContexto::Contexto),
        "/compactar" | "/compact" => Some(ComandoContexto::Compactar(
            (!resto.is_empty()).then(|| resto.to_string()),
        )),
        "/ajuda" | "/help" | "/comandos" if resto.is_empty() => Some(ComandoContexto::Ajuda),
        _ => None,
    }
}

/// Os comandos com barra embutidos no chat, com uma linha cada.
pub const EMBUTIDOS: &[(&str, &str)] = &[
    ("/ajuda", "esta lista"),
    (
        "/modelo [nome]",
        "troca o modelo (sem nome, mostra a lista)",
    ),
    ("/esforco [nível]", "troca o nível de raciocínio"),
    ("/modo [modo]", "troca o modo de permissão"),
    ("/plano tarefa", "só planeja, sem mudar nada"),
    (
        "/objetivo condição :: tarefa",
        "trabalha até a condição ser cumprida",
    ),
    (
        "/contexto",
        "quanto da memória de trabalho a execução em andamento ocupa",
    ),
    (
        "/compactar [o que manter]",
        "compacta a execução em andamento agora",
    ),
];

/// Texto do `/ajuda`, com os comandos do usuário (nome e descrição) no fim.
pub fn texto_ajuda(do_usuario: &[(String, String)]) -> String {
    let mut s = String::from("Comandos do chat:");
    for (c, d) in EMBUTIDOS {
        s.push_str(&format!("\n- {c}: {d}"));
    }
    if !do_usuario.is_empty() {
        s.push_str("\nSeus comandos:");
        for (c, d) in do_usuario {
            s.push_str(&format!("\n- /{c}: {d}"));
        }
    }
    s
}

/// Sem execução em andamento.
pub const SEM_EXECUCAO: &str =
    "Não há execução em andamento neste chat. /contexto e /compactar valem enquanto o bot trabalha.";

async fn chamar(metodo: &str, id: &str, acao: &str, corpo: Option<Value>) -> Result<Value, String> {
    let url = crate::gateway_http::api_url(&format!(
        "/api/v1/execucoes/{}/{acao}",
        crate::auth::url_encode(id)
    ))?;
    let req = if metodo == "GET" {
        crate::auth::authed(gloo_net::http::Request::get(&url))
            .build()
            .map_err(|e| format!("request error: {e}"))?
    } else {
        crate::auth::authed(gloo_net::http::Request::post(&url))
            .header("Content-Type", "application/json")
            .body(serde_json::to_string(&corpo.unwrap_or(Value::Null)).map_err(|e| e.to_string())?)
            .map_err(|e| format!("request error: {e}"))?
    };
    let resp = req.send().await.map_err(|e| format!("fetch error: {e}"))?;
    match resp.status() {
        409 => Err("A execução já terminou.".into()),
        404 => Err("Execução não encontrada.".into()),
        s if !(200..300).contains(&s) => {
            let t = resp.text().await.unwrap_or_default();
            Err(format!("HTTP {s}: {t}"))
        }
        _ => resp.json().await.map_err(|e| format!("json parse: {e}")),
    }
}

/// Executa o comando para a execução `id` e devolve o texto para o chat.
pub async fn executar(c: ComandoContexto, id: &str) -> String {
    let r = match c {
        ComandoContexto::Contexto => chamar("GET", id, "contexto", None)
            .await
            .map(|v| v["texto"].as_str().unwrap_or("sem relatório").to_string()),
        ComandoContexto::Compactar(foco) => {
            let corpo = serde_json::json!({ "foco": foco });
            chamar("POST", id, "compactar", Some(corpo))
                .await
                .map(|_| match foco {
                    Some(f) => format!(
                        "Compactação pedida, mantendo \"{f}\". Entra antes do próximo passo."
                    ),
                    None => "Compactação pedida. Entra antes do próximo passo.".to_string(),
                })
        }
        ComandoContexto::Ajuda => Ok(texto_ajuda(&[])),
    };
    r.unwrap_or_else(|e| format!("Não deu: {e}"))
}

/// Um comando do usuário ou do bot (F37.11), como o gateway lista.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct ComandoUsuario {
    pub nome: String,
    #[serde(default)]
    pub descricao: String,
    pub corpo: String,
}

/// Lê `GET /api/v1/comandos?bot=`. Falha = nenhum comando (o chat segue funcionando).
pub async fn carregar(bot: &str) -> Vec<ComandoUsuario> {
    let Ok(url) = crate::gateway_http::api_url(&format!(
        "/api/v1/comandos?bot={}",
        crate::auth::url_encode(bot)
    )) else {
        return Vec::new();
    };
    let Ok(resp) = crate::auth::authed(gloo_net::http::Request::get(&url))
        .send()
        .await
    else {
        return Vec::new();
    };
    if !resp.ok() {
        return Vec::new();
    }
    resp.json::<Value>()
        .await
        .ok()
        .and_then(|v| serde_json::from_value(v["comandos"].clone()).ok())
        .unwrap_or_default()
}

/// `/nome argumentos` de um comando do usuário: o texto do comando com `$ARGUMENTS` trocado
/// pelos argumentos e `$1`..`$9` por palavra. Sem `$ARGUMENTS` no texto, os argumentos vão
/// no fim. `None` = não é comando do usuário.
pub fn expandir(texto: &str, comandos: &[ComandoUsuario]) -> Option<String> {
    let t = texto.trim();
    let nome = t.strip_prefix('/')?;
    let (nome, args) = nome.split_once(char::is_whitespace).unwrap_or((nome, ""));
    let args = args.trim();
    let c = comandos.iter().find(|c| c.nome == nome)?;
    let palavras: Vec<&str> = args.split_whitespace().collect();
    let mut corpo = c.corpo.replace("$ARGUMENTS", args);
    // Do maior para o menor, para `$1` não comer o começo de `$10` (que não existe aqui).
    for i in (1..=9).rev() {
        corpo = corpo.replace(&format!("${i}"), palavras.get(i - 1).copied().unwrap_or(""));
    }
    if !c.corpo.contains("$ARGUMENTS")
        && !(1..=9).any(|i| c.corpo.contains(&format!("${i}")))
        && !args.is_empty()
    {
        corpo.push_str("\n\n");
        corpo.push_str(args);
    }
    Some(corpo)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_os_comandos() {
        assert_eq!(comando("/contexto"), Some(ComandoContexto::Contexto));
        assert_eq!(comando(" /CONTEXTO "), Some(ComandoContexto::Contexto));
        assert_eq!(comando("/contexto do projeto"), None);
        assert_eq!(
            comando("/compactar"),
            Some(ComandoContexto::Compactar(None))
        );
        assert_eq!(
            comando("/compactar os números do teste"),
            Some(ComandoContexto::Compactar(Some(
                "os números do teste".into()
            )))
        );
        assert_eq!(comando("/ajuda"), Some(ComandoContexto::Ajuda));
        assert_eq!(comando("/modelo"), None);
        assert_eq!(comando("contexto"), None);
    }

    #[test]
    fn expande_comando_do_usuario() {
        let cs = vec![
            ComandoUsuario {
                nome: "revisar".into(),
                descricao: String::new(),
                corpo: "Revise $ARGUMENTS com cuidado".into(),
            },
            ComandoUsuario {
                nome: "mover".into(),
                descricao: String::new(),
                corpo: "Mova $1 para $2".into(),
            },
            ComandoUsuario {
                nome: "resumo".into(),
                descricao: String::new(),
                corpo: "Resuma o dia".into(),
            },
        ];
        assert_eq!(
            expandir("/revisar src/lib.rs", &cs).unwrap(),
            "Revise src/lib.rs com cuidado"
        );
        assert_eq!(expandir("/mover a b", &cs).unwrap(), "Mova a para b");
        assert_eq!(expandir("/resumo", &cs).unwrap(), "Resuma o dia");
        assert_eq!(
            expandir("/resumo só o projeto X", &cs).unwrap(),
            "Resuma o dia\n\nsó o projeto X"
        );
        assert_eq!(expandir("/outro", &cs), None);
        assert_eq!(expandir("revisar", &cs), None);
    }

    #[test]
    fn ajuda_lista_embutidos_e_do_usuario() {
        let t = texto_ajuda(&[("revisar".into(), "revisa o diff".into())]);
        assert!(t.contains("/compactar"));
        assert!(t.contains("/revisar: revisa o diff"));
    }
}
