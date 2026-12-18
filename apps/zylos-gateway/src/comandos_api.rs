//! Comandos com barra do usuário (F37.11): arquivos `.md` em `<casa>/comandos/` (só para o
//! tenant da instalação, que é o dono da máquina) e em `<pasta_bots>/<bot>/comandos/`. O nome
//! do arquivo é o comando (`revisar.md` → `/revisar`); o texto vira a tarefa, com
//! `$ARGUMENTS` trocado pelo que vem depois do comando (e `$1`..`$9` por palavra). Um
//! cabeçalho opcional entre `---` dá `descricao:` (ou `description:`) e `argumentos:`.
//!
//! `GET /api/v1/comandos?bot=` lista. O cockpit expande antes de mandar; o `POST .../executar`
//! expande também (`expandir`), para quem chama a API direto. Nada aqui roda código.

use std::path::Path;

use axum::extract::{Query, State};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::bots_api::BotsState;
use crate::identidade::Identidade;

/// Mais comandos lidos por pasta.
pub const MAX_COMANDOS: usize = 100;
/// Maior arquivo de comando aceito.
pub const MAX_BYTES: u64 = 16 * 1024;

/// Nomes dos comandos embutidos do chat: arquivo com esse nome é ignorado.
pub const RESERVADOS: &[&str] = &[
    "ajuda",
    "help",
    "comandos",
    "modelo",
    "model",
    "rapido",
    "fast",
    "web",
    "pesquisa",
    "conectores",
    "estilo",
    "style",
    "lado",
    "btw",
    "esforco",
    "raciocinio",
    "effort",
    "modo",
    "plano",
    "objetivo",
    "goal",
    "contexto",
    "context",
    "compactar",
    "compact",
    "revisao",
    "review",
    "simplificar",
    "simplifique",
    "simplify",
    "desembaracar",
    "desembarace",
    "untangle",
    "podar-testes",
    "podar",
    "prune-tests",
    "desfazer",
    "rewind",
    "undo",
    "enviar",
    "ship",
    "vigiar",
    "watch",
    "conselheiro",
    "advisor",
    "despedida",
    "farewell",
];

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Comando {
    pub nome: String,
    pub descricao: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub argumentos: Option<String>,
    pub corpo: String,
    /// `usuario` (casa) ou `bot`.
    pub origem: &'static str,
}

/// Nome de comando aceito: minúsculas, números, `-` e `_`, de 1 a 40, fora dos reservados.
pub fn nome_valido(n: &str) -> bool {
    !n.is_empty()
        && n.len() <= 40
        && n.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
        && !RESERVADOS.contains(&n)
        // `mcp__...` é dos prompts dos servidores MCP (F37.16).
        && !n.starts_with("mcp__")
}

/// Separa o cabeçalho `---` (se houver) do corpo e lê `descricao` e `argumentos`.
pub fn ler_texto(texto: &str) -> (Option<String>, Option<String>, String) {
    let t = texto.trim_start_matches('\u{feff}');
    let Some(resto) = t
        .strip_prefix("---\n")
        .or_else(|| t.strip_prefix("---\r\n"))
    else {
        return (None, None, t.trim().to_string());
    };
    let Some(fim) = resto.find("\n---") else {
        return (None, None, t.trim().to_string());
    };
    let (cab, corpo) = resto.split_at(fim);
    let corpo = corpo["\n---".len()..].trim().to_string();
    let mut descricao = None;
    let mut argumentos = None;
    for linha in cab.lines() {
        if let Some((k, v)) = linha.split_once(':') {
            let v = v.trim().trim_matches('"').to_string();
            match k.trim() {
                "descricao" | "descrição" | "description" => descricao = Some(v),
                "argumentos" | "argument-hint" => argumentos = Some(v),
                _ => {}
            }
        }
    }
    (descricao, argumentos, corpo)
}

/// Os comandos de uma pasta (não recursivo), em ordem de nome. Pasta que não existe = vazio.
pub fn ler_pasta(pasta: &Path, origem: &'static str) -> Vec<Comando> {
    // A pasta (e a do bot acima dela) não pode ser link simbólico para fora.
    let link = |p: &Path| std::fs::symlink_metadata(p).is_ok_and(|m| m.file_type().is_symlink());
    if link(pasta) || pasta.parent().is_some_and(link) {
        return Vec::new();
    }
    let Ok(ler) = std::fs::read_dir(pasta) else {
        return Vec::new();
    };
    let mut v: Vec<Comando> = ler
        .flatten()
        .filter_map(|ent| {
            let p = ent.path();
            if p.extension().and_then(|e| e.to_str()) != Some("md") {
                return None;
            }
            // Nada de links simbólicos: o comando tem de estar mesmo na pasta.
            let meta = std::fs::symlink_metadata(&p).ok()?;
            if !meta.is_file() || meta.len() > MAX_BYTES {
                return None;
            }
            let nome = p.file_stem()?.to_str()?.to_string();
            if !nome_valido(&nome) {
                return None;
            }
            let texto = std::fs::read_to_string(&p).ok()?;
            let (descricao, argumentos, corpo) = ler_texto(&texto);
            if corpo.is_empty() {
                return None;
            }
            let descricao = descricao.unwrap_or_else(|| {
                corpo
                    .lines()
                    .next()
                    .unwrap_or_default()
                    .chars()
                    .take(80)
                    .collect()
            });
            Some(Comando {
                nome,
                descricao,
                argumentos,
                corpo,
                origem,
            })
        })
        .collect();
    v.sort_by(|a, b| a.nome.cmp(&b.nome));
    v.truncate(MAX_COMANDOS);
    v
}

/// Junta os do usuário e os do bot; o do bot vence quando o nome se repete.
pub fn juntar(usuario: Vec<Comando>, bot: Vec<Comando>) -> Vec<Comando> {
    let mut v: Vec<Comando> = usuario
        .into_iter()
        .filter(|u| !bot.iter().any(|b| b.nome == u.nome))
        .collect();
    v.extend(bot);
    v.sort_by(|a, b| a.nome.cmp(&b.nome));
    v
}

/// `/nome argumentos` de um comando do usuário vira o texto do comando, com `$ARGUMENTS`
/// trocado pelos argumentos e `$1`..`$9` por palavra (sem nenhum deles, os argumentos vão no
/// fim). `None` = não é comando do usuário. É a mesma regra do cockpit, aqui para quem chama a
/// API direto (`zylos -p "/revisar x"`, Telegram, ACP), que antes mandava o `/nome` cru ao modelo.
pub fn expandir(texto: &str, comandos: &[Comando]) -> Option<String> {
    let t = texto.trim();
    let nome = t.strip_prefix('/')?;
    let (nome, args) = nome.split_once(char::is_whitespace).unwrap_or((nome, ""));
    let args = args.trim();
    let c = comandos.iter().find(|c| c.nome == nome)?;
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

/// Os comandos que valem para este tenant e este bot (os da casa só para o dono da instalação).
pub fn do_bot(pasta_bots: &Path, bot: &str, tenant: &str) -> Vec<Comando> {
    let usuario = crate::identidade::eh_tenant_da_instalacao(tenant)
        .then(|| zylos_pensar::casa_zylos(&crate::bots_api::ambiente))
        .map(|c| ler_pasta(&c.join("comandos"), "usuario"))
        .unwrap_or_default();
    let do_bot = if bot_valido(bot) {
        ler_pasta(&pasta_bots.join(bot).join("comandos"), "bot")
    } else {
        Vec::new()
    };
    juntar(usuario, do_bot)
}

#[derive(Debug, Deserialize)]
pub struct Consulta {
    #[serde(default)]
    bot: Option<String>,
}

fn bot_valido(b: &str) -> bool {
    !b.is_empty()
        && b.len() <= 64
        && b.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// `GET /api/v1/comandos?bot=`.
pub async fn get_comandos(
    State(st): State<BotsState>,
    quem: Identidade,
    Query(c): Query<Consulta>,
) -> Response {
    let bot = c.bot.filter(|b| !b.is_empty());
    if bot.as_deref().is_some_and(|b| !bot_valido(b)) {
        return (
            axum::http::StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({"type": "bot-invalido", "title": "nome de bot inválido"})),
        )
            .into_response();
    }
    let casa = crate::identidade::eh_tenant_da_instalacao(&quem.tenant)
        .then(|| zylos_pensar::casa_zylos(&crate::bots_api::ambiente));
    let pasta_bots = st.cfg.pasta_bots.clone();
    let r = tokio::task::spawn_blocking(move || {
        let usuario = casa
            .map(|c| ler_pasta(&c.join("comandos"), "usuario"))
            .unwrap_or_default();
        let do_bot = bot
            .map(|b| ler_pasta(&pasta_bots.join(b).join("comandos"), "bot"))
            .unwrap_or_default();
        juntar(usuario, do_bot)
    })
    .await
    .unwrap_or_default();
    Json(json!({ "comandos": r })).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expande_como_o_cockpit() {
        let cs = vec![
            Comando {
                nome: "sauda".into(),
                descricao: String::new(),
                argumentos: None,
                corpo: "Diga oi para $1".into(),
                origem: "bot",
            },
            Comando {
                nome: "resumir".into(),
                descricao: String::new(),
                argumentos: None,
                corpo: "Resuma o texto.".into(),
                origem: "usuario",
            },
        ];
        assert_eq!(
            expandir("/sauda Ana", &cs).as_deref(),
            Some("Diga oi para Ana")
        );
        assert_eq!(
            expandir("/resumir isto aqui", &cs).as_deref(),
            Some("Resuma o texto.\n\nisto aqui")
        );
        // Argumento com `$1` não é lido de novo; `$10` no corpo fica literal.
        let mais = vec![
            Comando {
                nome: "traduza".into(),
                descricao: String::new(),
                argumentos: None,
                corpo: "Traduza: $ARGUMENTS".into(),
                origem: "bot",
            },
            Comando {
                nome: "preco".into(),
                descricao: String::new(),
                argumentos: None,
                corpo: "Custa $10 para $1".into(),
                origem: "bot",
            },
        ];
        assert_eq!(
            expandir("/traduza o valor de $1 hoje", &mais).as_deref(),
            Some("Traduza: o valor de $1 hoje")
        );
        assert_eq!(
            expandir("/preco Ana", &mais).as_deref(),
            Some("Custa $10 para Ana")
        );
        assert_eq!(expandir("/desconhecido x", &cs), None);
        assert_eq!(expandir("sauda Ana", &cs), None);
    }

    #[test]
    fn nomes() {
        assert!(nome_valido("revisar"));
        assert!(nome_valido("rel-semanal_2"));
        assert!(!nome_valido("Revisar"));
        assert!(!nome_valido("../x"));
        assert!(!nome_valido("modelo"));
        assert!(!nome_valido("mcp__git__resumo"));
        assert!(!nome_valido(""));
    }

    #[test]
    fn cabecalho() {
        let (d, a, c) = ler_texto(
            "---\ndescricao: \"Revisa o diff\"\nargumentos: [arquivo]\n---\nRevise $ARGUMENTS\n",
        );
        assert_eq!(d.as_deref(), Some("Revisa o diff"));
        assert_eq!(a.as_deref(), Some("[arquivo]"));
        assert_eq!(c, "Revise $ARGUMENTS");
        let (d, _, c) = ler_texto("Só o corpo");
        assert_eq!(d, None);
        assert_eq!(c, "Só o corpo");
    }

    #[test]
    fn pasta_e_juntar() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("revisar.md"), "Revise $ARGUMENTS").unwrap();
        std::fs::write(d.path().join("modelo.md"), "reservado").unwrap();
        std::fs::write(d.path().join("vazio.md"), "  ").unwrap();
        std::fs::write(d.path().join("nota.txt"), "não é md").unwrap();
        std::fs::write(d.path().join("grande.md"), "x".repeat(20_000)).unwrap();
        let v = ler_pasta(d.path(), "usuario");
        assert_eq!(v.len(), 1, "{v:?}");
        assert_eq!(v[0].nome, "revisar");
        assert_eq!(v[0].descricao, "Revise $ARGUMENTS");

        let b = vec![Comando {
            nome: "revisar".into(),
            descricao: "do bot".into(),
            argumentos: None,
            corpo: "x".into(),
            origem: "bot",
        }];
        let j = juntar(v, b);
        assert_eq!(j.len(), 1);
        assert_eq!(j[0].origem, "bot");
        assert!(ler_pasta(&d.path().join("nao-existe"), "bot").is_empty());
        #[cfg(unix)]
        {
            let fora = tempfile::tempdir().unwrap();
            std::fs::write(fora.path().join("segredo.md"), "não leia").unwrap();
            std::os::unix::fs::symlink(fora.path(), d.path().join("comandos")).unwrap();
            assert!(ler_pasta(&d.path().join("comandos"), "bot").is_empty());
        }
    }
}
