//! `/contexto` e `/compactar [foco]` no chat (F37.6); `/estado` mostra a recuperação (F71.2). Valem para a execução em andamento: sem
//! uma, o chat explica. `/ajuda` lista os comandos com barra que o chat entende (F37.11).

use serde_json::Value;

/// Um comando de contexto lido da caixa de texto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComandoContexto {
    Contexto,
    /// Com o foco (o que o resumo deve manter), se houver.
    Compactar(Option<String>),
    Ajuda,
    /// Desfaz as mudanças de arquivo da última execução deste chat (F37.5).
    Desfazer,
    /// Mostra o texto do envelope de recuperação que a execução recebeu no arranque (F71.2).
    Estado,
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
        "/desfazer" | "/rewind" | "/undo" if resto.is_empty() => Some(ComandoContexto::Desfazer),
        "/estado" | "/state" if resto.is_empty() => Some(ComandoContexto::Estado),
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
    (
        "/desfazer",
        "desfaz as mudanças de arquivo da última execução",
    ),
    (
        "/estado",
        "mostra o texto de recuperação que a execução recebeu no arranque",
    ),
    (
        "/rapido [sim|nao|padrao]",
        "modo rápido do provedor (Anthropic e OpenAI); custa mais por token",
    ),
    (
        "/lado pergunta (ou /btw)",
        "pergunta rápida respondida ao lado, sem entrar na conversa",
    ),
    (
        "/estilo [conciso|explicativo|padrao]",
        "estilo das respostas nesta conversa",
    ),
    (
        "/web, /pesquisa, /conectores [sim|nao|padrao]",
        "liga ou desliga nesta conversa a busca na web, a pesquisa profunda e os conectores",
    ),
    (
        "/revisao [baixo|medio|alto|maximo] [corrigir] [comentar] [alvo]",
        "revisão de código; de alto para cima, cada achado é conferido por outro verificador",
    ),
    (
        "/simplificar [sugerir] [profundo] [alvo]",
        "simplifica o código que mudou sem mudar o que ele faz; testes antes e depois, desfaz o que quebrar",
    ),
    (
        "/podar-testes [listar] [caminho]",
        "tira testes que não guardam comportamento; cada um passa por um verificador antes de sair",
    ),
    (
        "/desembaracar [listar] [comentarios] [testes] [foco]",
        "desembaraça o código (ligações escondidas, desnecessárias, sobras e casos especiais) até não sobrar nada; testes antes e depois",
    ),
    (
        "/enviar [dias] [o quê]",
        "commit, PR e fila de merge até o master; vigia o PR pelo prazo (padrão 7 dias)",
    ),
    (
        "/vigiar número [dias]",
        "só vigia um PR já aberto, sem dar o sim do merge (padrão 7 dias)",
    ),
    (
        "/conselheiro modelo tarefa",
        "faz a tarefa com esse modelo como conselheiro quando o bot travar",
    ),
    (
        "/despedida [modelo novo]",
        "antes de trocar de modelo, o atual deixa de 10 a 16 skills (rascunho) de como trabalha aqui",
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
    "Não há execução neste chat. /contexto e /compactar valem enquanto o bot trabalha; /desfazer, para a última execução depois que ela parou.";

async fn chamar(metodo: &str, id: &str, acao: &str, corpo: Option<Value>) -> Result<Value, String> {
    let mut caminho = format!("/api/v1/execucoes/{}", crate::auth::url_encode(id));
    if !acao.is_empty() {
        caminho = format!("{caminho}/{acao}");
    }
    let url = crate::gateway_http::api_url(&caminho)?;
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
        ComandoContexto::Desfazer => chamar(
            "POST",
            id,
            "voltar",
            Some(serde_json::json!({"passo": 0, "o_que": "codigo"})),
        )
        .await
        .map(|v| texto_desfazer(&v["codigo"])),
        ComandoContexto::Estado => chamar("GET", id, "", None).await.map(|v| texto_estado(&v)),
        ComandoContexto::Ajuda => Ok(texto_ajuda(&[])),
    };
    r.unwrap_or_else(|e| format!("Não deu: {e}"))
}

/// Texto do `/estado`: o envelope de recuperação que a execução recebeu no arranque.
/// Com `texto` não vazio, devolve o texto igual; vazio, o `aviso`; sem `recuperacao`,
/// a frase de que a execução começou sem recuperação.
pub fn texto_estado(v: &Value) -> String {
    let Some(rec) = v.get("recuperacao").filter(|r| !r.is_null()) else {
        return "Esta execução começou sem recuperação do trabalho anterior. Para ligar, use `[contexto] recuperacao = true` no bot.".to_string();
    };
    let texto = rec.get("texto").and_then(Value::as_str).unwrap_or("");
    if !texto.is_empty() {
        return texto.to_string();
    }
    rec.get("aviso")
        .and_then(Value::as_str)
        .filter(|a| !a.is_empty())
        .unwrap_or("Sem texto de recuperação para esta execução.")
        .to_string()
}

/// Resumo do que `/desfazer` fez.
pub fn texto_desfazer(v: &Value) -> String {
    let n = |k: &str| v[k].as_array().map_or(0, Vec::len);
    let (r, a, f) = (n("restaurados"), n("apagados"), n("nao_restauraveis"));
    if r + a + f == 0 {
        return "Nada a desfazer: a última execução não mudou arquivos pelas ferramentas do zylos."
            .into();
    }
    let mut s =
        format!("Desfeito: {r} arquivo(s) voltaram ao que eram e {a} criado(s) foram apagados.");
    if f > 0 {
        let lista: Vec<String> = v["nao_restauraveis"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|x| {
                format!(
                    "{} ({})",
                    x[0].as_str().unwrap_or("?"),
                    x[1].as_str().unwrap_or("?")
                )
            })
            .collect();
        s.push_str(&format!(" Não deu para voltar: {}.", lista.join("; ")));
    }
    s
}

/// Um comando do usuário ou do bot (F37.11), como o gateway lista.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct ComandoUsuario {
    pub nome: String,
    #[serde(default)]
    pub descricao: String,
    #[serde(default)]
    pub corpo: String,
    /// `mcp` = prompt de servidor MCP (F37.16): quem expande é o gateway.
    #[serde(default)]
    pub origem: String,
}

/// Lê `GET /api/v1/comandos?bot=` e os prompts MCP (`GET /api/v1/mcp/prompts`, F37.16).
/// Falha = nenhum comando (o chat segue funcionando).
pub async fn carregar(bot: &str) -> Vec<ComandoUsuario> {
    let mut v = ler_lista(&format!(
        "/api/v1/comandos?bot={}",
        crate::auth::url_encode(bot)
    ))
    .await;
    // Um comando do usuário com o mesmo nome fica na frente.
    for c in ler_lista("/api/v1/mcp/prompts").await {
        if !v.iter().any(|x| x.nome == c.nome) {
            v.push(c);
        }
    }
    v
}

async fn ler_lista(caminho: &str) -> Vec<ComandoUsuario> {
    let Ok(url) = crate::gateway_http::api_url(caminho) else {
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
    if c.origem == "mcp" {
        // O gateway pede o prompt ao servidor; o texto vai como foi digitado.
        return None;
    }
    let palavras: Vec<&str> = args.split_whitespace().collect();
    // Passada única sobre o corpo original, da esquerda para a direita: as marcas do corpo são
    // trocadas e o texto dos argumentos entra pronto, sem ser lido de novo (um `$1` digitado
    // nos argumentos fica como está). `$10` em diante fica literal.
    let bytes = c.corpo.as_bytes();
    let mut corpo = String::with_capacity(c.corpo.len() + args.len());
    let mut tem_marca = false;
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'$' {
            if c.corpo[i..].starts_with("$ARGUMENTS") {
                corpo.push_str(args);
                tem_marca = true;
                i += "$ARGUMENTS".len();
                continue;
            }
            let d = bytes.get(i + 1).copied().filter(u8::is_ascii_digit);
            let outro_digito = bytes.get(i + 2).is_some_and(u8::is_ascii_digit);
            if let Some(d) = d.filter(|d| *d != b'0' && !outro_digito) {
                let n = usize::from(d - b'0');
                corpo.push_str(palavras.get(n - 1).copied().unwrap_or(""));
                tem_marca = true;
                i += 2;
                continue;
            }
        }
        let Some(ch) = c.corpo[i..].chars().next() else {
            break;
        };
        corpo.push(ch);
        i += ch.len_utf8();
    }
    if !tem_marca && !args.is_empty() {
        corpo.push_str(
            "

",
        );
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
        assert_eq!(comando("/desfazer"), Some(ComandoContexto::Desfazer));
        assert_eq!(comando("/estado"), Some(ComandoContexto::Estado));
        assert_eq!(comando("/state"), Some(ComandoContexto::Estado));
        assert_eq!(comando("/estado extra"), None);
        assert_eq!(
            texto_estado(&serde_json::json!({
                "recuperacao": {
                    "situacao": "recuperado",
                    "texto": "Trabalho anterior: 3 arquivos abertos.",
                    "itens": 3,
                    "elididos": 0
                }
            })),
            "Trabalho anterior: 3 arquivos abertos."
        );
        assert_eq!(
            texto_estado(&serde_json::json!({
                "recuperacao": {
                    "situacao": "sem_dados",
                    "texto": "",
                    "itens": 0,
                    "elididos": 0,
                    "aviso": "Nada guardado do trabalho anterior."
                }
            })),
            "Nada guardado do trabalho anterior."
        );
        assert_eq!(
            texto_estado(&serde_json::json!({ "recuperacao": null })),
            "Esta execução começou sem recuperação do trabalho anterior. Para ligar, use `[contexto] recuperacao = true` no bot."
        );
        assert_eq!(
            texto_estado(&serde_json::json!({})),
            "Esta execução começou sem recuperação do trabalho anterior. Para ligar, use `[contexto] recuperacao = true` no bot."
        );
        let t = texto_desfazer(&serde_json::json!({
            "restaurados": ["/p/a"], "apagados": [], "nao_restauraveis": [["/p/g", "grande"]]
        }));
        assert!(
            t.contains("1 arquivo(s)") && t.contains("/p/g (grande)"),
            "{t}"
        );
        assert!(texto_desfazer(&serde_json::json!({})).starts_with("Nada"));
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
                origem: String::new(),
            },
            ComandoUsuario {
                nome: "mover".into(),
                descricao: String::new(),
                corpo: "Mova $1 para $2".into(),
                origem: String::new(),
            },
            ComandoUsuario {
                nome: "resumo".into(),
                descricao: String::new(),
                corpo: "Resuma o dia".into(),
                origem: String::new(),
            },
        ];
        assert_eq!(
            expandir("/revisar src/lib.rs", &cs).unwrap(),
            "Revise src/lib.rs com cuidado"
        );
        assert_eq!(expandir("/mover a b", &cs).unwrap(), "Mova a para b");
        assert_eq!(expandir("/resumo", &cs).unwrap(), "Resuma o dia");
        let mcp = vec![ComandoUsuario {
            nome: "mcp__git__resumo".into(),
            descricao: String::new(),
            corpo: String::new(),
            origem: "mcp".into(),
        }];
        assert_eq!(expandir("/mcp__git__resumo main", &mcp), None);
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
