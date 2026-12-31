//! `GET /api/v1/ganchos`, `POST /api/v1/ganchos/aprovar` e `POST /api/v1/ganchos/remover`
//! — a tela de ganchos do cockpit (F37.3), a mesma lógica da CLI `zylos-cli ganchos`, por HTTP.
//!
//! Um arquivo `ganchos.toml` só vale depois de aprovado aqui; a aprovação guarda uma cópia do
//! conteúdo, então o que vale é a versão que a pessoa viu. A aprovação pela API é amarrada ao
//! hash do conteúdo que a tela mostrou: se o arquivo mudou de lá para cá, o pedido é recusado
//! (`conteudo-mudou`) e a pessoa precisa recarregar e conferir.
//!
//! Só o dono ou admin da instalação pode usar estas rotas. O agente é barrado de chamá-las pela
//! defesa fixa `zylos_agente::ganchos::mexe_nos_ganchos` (qualquer ferramenta que não só lê e
//! cita `/api/v1/ganchos`).

use std::path::{Path, PathBuf};

use axum::extract::{Query, State};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::json;
use zylos_ganchos::{Aprovacoes, EstadoFonte, Situacao};

use crate::bots_api::{ambiente, BotsState};
use crate::identidade::Identidade;

/// Corte máximo do conteúdo mostrado na tela (64 KiB).
const MAX_CONTEUDO: usize = 64 * 1024;

#[derive(Debug, Deserialize)]
pub struct Consulta {
    #[serde(default)]
    bot: Option<String>,
    #[serde(default)]
    projeto: Option<PathBuf>,
}

#[derive(Debug, Deserialize)]
pub struct PedidoAprovar {
    fonte: String,
    hash: String,
}

#[derive(Debug, Deserialize)]
pub struct PedidoRemover {
    fonte: String,
}

/// Erro problem+json simples.
pub(crate) fn erro(
    status: axum::http::StatusCode,
    tipo: &str,
    titulo: &str,
    detalhe: String,
) -> Response {
    (
        status,
        Json(json!({"type": tipo, "title": titulo, "detail": detalhe})),
    )
        .into_response()
}

/// `GET /api/v1/ganchos?bot=&projeto=` — situação de cada arquivo de ganchos, com explicações.
pub async fn get_ganchos(
    State(st): State<BotsState>,
    quem: Identidade,
    Query(c): Query<Consulta>,
) -> Response {
    if !quem.administra_a_instalacao() {
        return erro(
            axum::http::StatusCode::FORBIDDEN,
            "sem-permissao",
            "só o dono ou admin da instalação pode ver os ganchos",
            "Pergunte a quem administra a instalação.".into(),
        );
    }

    if let Some(b) = &c.bot {
        if !bot_valido(b) {
            return erro(
                axum::http::StatusCode::UNPROCESSABLE_ENTITY,
                "bot-invalido",
                "nome de bot inválido",
                "Use só letras, números, `-` e `_`, de 1 a 64 caracteres.".into(),
            );
        }
    }
    if let Some(p) = &c.projeto {
        if !p.is_absolute() || !p.is_dir() {
            return erro(
                axum::http::StatusCode::UNPROCESSABLE_ENTITY,
                "projeto-invalido",
                "pasta de projeto inválida",
                format!("`{}` não é uma pasta absoluta existente.", p.display()),
            );
        }
    }

    let casa = zylos_pensar::casa_zylos(&ambiente);
    let bots = st.cfg.pasta_bots.clone();
    let bot = c.bot.clone();
    let projeto = c.projeto.clone();

    // Disco sempre fora do executor assíncrono.
    let resultado = tokio::task::spawn_blocking(move || -> Result<Vec<EstadoFonte>, String> {
        let arquivo_ap = zylos_ganchos::arquivo_aprovacoes(&casa);
        let ap = Aprovacoes::abrir(&arquivo_ap)?;
        let mut fontes: Vec<PathBuf> =
            zylos_ganchos::fontes_padrao(&casa, &bots, bot.as_deref(), projeto.as_deref())
                .iter()
                .map(|p| zylos_ganchos::normalizar(p))
                .collect();
        // As já aprovadas aparecem sempre (mesmo de outros bots ou projetos).
        for f in ap.fontes() {
            let p = PathBuf::from(f);
            if !fontes.contains(&p) {
                fontes.push(p);
            }
        }
        Ok(zylos_ganchos::estado(&fontes, &ap))
    })
    .await
    .unwrap_or_else(|e| Err(format!("a leitura dos ganchos falhou: {e}")));

    let estados = match resultado {
        Ok(e) => e,
        Err(motivo) => {
            // Aprovações ilegíveis não derrubam a tela: mostra vazio e avisa.
            return (
                axum::http::StatusCode::OK,
                Json(json!({"aprovacoes_ilegiveis": motivo, "fontes": []})),
            )
                .into_response();
        }
    };

    // Para cada fonte com arquivo no disco: conteúdo atual (cortado), hash e as regras dele.
    let estados = tokio::task::spawn_blocking(move || {
        estados
            .into_iter()
            .filter(|e| e.situacao != Situacao::Ausente)
            .map(|e| {
                let atual = std::fs::read_to_string(&e.fonte).ok();
                (e, atual)
            })
            .collect::<Vec<_>>()
    })
    .await;
    let Ok(estados) = estados else {
        return erro(
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            "leitura-falhou",
            "não consegui ler os arquivos de ganchos",
            "tente de novo; se continuar, confira com `zylos-cli ganchos`".into(),
        );
    };
    let mut fontes = Vec::new();
    for (e, atual) in estados {
        let mut item = json!({
            "fonte": e.fonte,
            "situacao": e.situacao,
            "texto_situacao": texto_situacao(e.situacao),
            "erro": e.erro,
            "regras": e.ganchos.iter().map(|g| json!({
                "nome": g.nome,
                "explicacao": zylos_ganchos::explicar(g),
            })).collect::<Vec<_>>(),
        });
        if let Some(conteudo) = atual {
            item["conteudo_atual"] = json!(cortar(&conteudo, MAX_CONTEUDO));
            item["hash_atual"] = json!(zylos_ganchos::hash(&conteudo));
            match zylos_ganchos::ler_toml(&conteudo, &e.fonte) {
                Ok(gs) => {
                    item["regras_do_arquivo"] = json!(gs
                        .iter()
                        .map(|g| json!({"nome": g.nome, "explicacao": zylos_ganchos::explicar(g)}))
                        .collect::<Vec<_>>());
                }
                Err(m) => item["erro_do_arquivo"] = json!(m),
            }
        }
        fontes.push(item);
    }

    (axum::http::StatusCode::OK, Json(json!({"fontes": fontes}))).into_response()
}

/// `POST /api/v1/ganchos/aprovar` — aprova a versão exata que a pessoa viu (amarrada ao hash).
pub async fn post_aprovar(
    State(st): State<BotsState>,
    quem: Identidade,
    Json(pedido): Json<PedidoAprovar>,
) -> Response {
    if !quem.administra_a_instalacao() {
        return erro(
            axum::http::StatusCode::FORBIDDEN,
            "sem-permissao",
            "só o dono ou admin da instalação pode aprovar ganchos",
            "Pergunte a quem administra a instalação.".into(),
        );
    }

    let casa = zylos_pensar::casa_zylos(&ambiente);
    let bots = st.cfg.pasta_bots.clone();

    let caminho = PathBuf::from(&pedido.fonte);
    let fonte_norm = zylos_ganchos::normalizar(&caminho);
    if !fonte_permitida(&fonte_norm, &casa, &bots) {
        return erro(
            axum::http::StatusCode::UNPROCESSABLE_ENTITY,
            "fonte-nao-permitida",
            "fonte não permitida",
            format!(
                "Só se aprova `{}` na casa, de bot ou em `/.zylos/` de projeto; recusado: {}.",
                fonte_norm
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(""),
                fonte_norm.display()
            ),
        );
    }

    let hash_pedido = pedido.hash.clone();
    // Aprovar e remover não correm juntos: abrir, mudar e gravar é uma coisa só.
    let _vez = trava_aprovacoes().lock().await;
    let resultado = tokio::task::spawn_blocking(move || -> Result<(String, usize), (axum::http::StatusCode, &'static str, &'static str, String)> {
        let fonte = fonte_norm.display().to_string();
        let conteudo = std::fs::read_to_string(&fonte_norm).map_err(|e| {
            let st = if e.kind() == std::io::ErrorKind::NotFound {
                axum::http::StatusCode::NOT_FOUND
            } else {
                axum::http::StatusCode::UNPROCESSABLE_ENTITY
            };
            (st, "nao-foi-possivel-ler", "não consegui ler o arquivo", format!("{fonte}: {e}"))
        })?;
        if conteudo.len() > MAX_CONTEUDO {
            // A tela mostra só os primeiros 64 KiB: não se aprova o que não foi visto.
            return Err((
                axum::http::StatusCode::UNPROCESSABLE_ENTITY,
                "arquivo-grande-demais",
                "arquivo grande demais para aprovar pela tela",
                format!("o arquivo passa de {} KiB; confira e aprove com `zylos-cli ganchos aprovar`", MAX_CONTEUDO / 1024),
            ));
        }
        let hash_atual = zylos_ganchos::hash(&conteudo);
        if hash_atual != hash_pedido {
            return Err((
                axum::http::StatusCode::CONFLICT,
                "conteudo-mudou",
                "o conteúdo mudou",
                "o arquivo mudou depois que você abriu a tela; recarregue e confira".into(),
            ));
        }
        let ganchos = zylos_ganchos::ler_toml(&conteudo, &fonte).map_err(|m| {
            (axum::http::StatusCode::UNPROCESSABLE_ENTITY, "toml-invalido", "arquivo de ganchos inválido", m)
        })?;
        let n = ganchos.len();
        let arquivo_ap = zylos_ganchos::arquivo_aprovacoes(&casa);
        let mut ap = Aprovacoes::abrir(&arquivo_ap)
            .map_err(|m| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "aprovacoes-ilegiveis", "arquivo de aprovações ilegível", m))?;
        ap.aprovar(&fonte, &conteudo);
        ap.salvar().map_err(|m| {
            (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "falha-ao-salvar", "não consegui salvar as aprovações", m)
        })?;
        Ok((fonte, n))
    })
    .await
    .unwrap_or_else(|e| {
        Err((
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            "aprovar-falhou",
            "a aprovação falhou",
            e.to_string(),
        ))
    });

    match resultado {
        Ok((fonte, n)) => {
            tracing::info!(
                "ganchos: aprovado {fonte} (hash {}…) por {}",
                pedido.hash.chars().take(12).collect::<String>(),
                quem.dono
            );
            (
                axum::http::StatusCode::OK,
                Json(json!({"fonte": fonte, "hash": pedido.hash, "regras": n})),
            )
                .into_response()
        }
        Err((status, tipo, titulo, detalhe)) => erro(status, tipo, titulo, detalhe),
    }
}

/// `POST /api/v1/ganchos/remover` — tira a aprovação de uma fonte.
pub async fn post_remover(
    State(_): State<BotsState>,
    quem: Identidade,
    Json(pedido): Json<PedidoRemover>,
) -> Response {
    if !quem.administra_a_instalacao() {
        return erro(
            axum::http::StatusCode::FORBIDDEN,
            "sem-permissao",
            "só o dono ou admin da instalação pode remover aprovações",
            "Pergunte a quem administra a instalação.".into(),
        );
    }

    let casa = zylos_pensar::casa_zylos(&ambiente);
    let fonte = pedido.fonte.clone();
    let _vez = trava_aprovacoes().lock().await;
    let resultado = tokio::task::spawn_blocking(move || -> Result<(String, bool), String> {
        let fonte = zylos_ganchos::normalizar(Path::new(&fonte))
            .display()
            .to_string();
        let arquivo_ap = zylos_ganchos::arquivo_aprovacoes(&casa);
        let mut ap = Aprovacoes::abrir(&arquivo_ap)?;
        let removido = ap.remover(&fonte);
        if removido {
            ap.salvar()?;
        }
        Ok((fonte, removido))
    })
    .await
    .unwrap_or_else(|e| Err(format!("a remoção falhou: {e}")));

    match resultado {
        Ok((fonte, removido)) => {
            if removido {
                tracing::info!("ganchos: aprovação removida de {fonte} por {}", quem.dono);
            }
            (
                axum::http::StatusCode::OK,
                Json(json!({"removido": removido})),
            )
                .into_response()
        }
        Err(m) => erro(
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            "falha-ao-remover",
            "não consegui remover a aprovação",
            m,
        ),
    }
}

/// Nome de bot aceito: letras, números, `-` e `_`, de 1 a 64.
/// Uma vez por vez no `ganchos-aprovados.json` dentro do gateway (a CLI é outro processo;
/// o arquivo é gravado inteiro de uma vez, então o pior caso é perder a mudança mais antiga).
fn trava_aprovacoes() -> &'static tokio::sync::Mutex<()> {
    static T: std::sync::OnceLock<tokio::sync::Mutex<()>> = std::sync::OnceLock::new();
    T.get_or_init(|| tokio::sync::Mutex::new(()))
}

pub(crate) fn bot_valido(b: &str) -> bool {
    !b.is_empty()
        && b.len() <= 64
        && b.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// Só se aprova `ganchos.toml` em: (a) `casa/ganchos.toml`; (b) `pasta_bots/<bot>/ganchos.toml`
/// com bot válido; (c) `/.zylos/ganchos.toml` dentro de uma pasta absoluta.
fn fonte_permitida(fonte: &Path, casa: &Path, bots: &Path) -> bool {
    if !fonte.is_absolute() || fonte.file_name().and_then(|n| n.to_str()) != Some("ganchos.toml") {
        return false;
    }
    let normal = |p: &Path| zylos_ganchos::normalizar(p);
    if fonte == normal(&casa.join("ganchos.toml")) {
        return true;
    }
    // `<bots>/<bot>/ganchos.toml` com nome de bot válido.
    if let Some(nome) = fonte
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
    {
        if bot_valido(nome) && fonte == normal(&bots.join(nome).join("ganchos.toml")) {
            return true;
        }
    }
    // `<pasta absoluta>/.zylos/ganchos.toml`.
    fonte.parent().is_some_and(|p| {
        p.is_absolute() && p.file_name().and_then(|n| n.to_str()) == Some(".zylos")
    })
}

/// Os mesmos textos da CLI, trocando a menção a `zylos-cli` por "aprove aqui".
fn texto_situacao(s: Situacao) -> &'static str {
    match s {
        Situacao::Aprovada => "aprovado, valendo",
        Situacao::Pendente => "NÃO aprovado (não vale; aprove aqui)",
        Situacao::Mudou => "mudou desde a aprovação (vale a versão aprovada; aprove de novo)",
        Situacao::Apagada => "apagado (a versão aprovada continua valendo; use remover)",
        Situacao::Ausente => "sem arquivo e sem aprovação",
    }
}

/// Corta em `max` bytes sem partir um caractere no meio.
fn cortar(texto: &str, max: usize) -> &str {
    if texto.len() <= max {
        return texto;
    }
    let mut fim = max;
    while !texto.is_char_boundary(fim) {
        fim -= 1;
    }
    &texto[..fim]
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nomes_de_bot() {
        assert!(bot_valido("joana"));
        assert!(bot_valido("Bot_2-a"));
        assert!(!bot_valido(""));
        assert!(!bot_valido("tem espaço"));
        assert!(!bot_valido("../fuga"));
        assert!(!bot_valido(&"a".repeat(65)));
        assert!(bot_valido(&"a".repeat(64)));
    }

    #[test]
    fn fontes_que_podem_ser_aprovadas() {
        let d = tempfile::tempdir().unwrap();
        let casa = d.path().join("casa");
        let bots = d.path().join("bots");
        let projeto = d.path().join("proj");
        std::fs::create_dir_all(bots.join("ze")).unwrap();
        std::fs::create_dir_all(&casa).unwrap();
        std::fs::create_dir_all(projeto.join(".zylos")).unwrap();

        assert!(fonte_permitida(
            &zylos_ganchos::normalizar(&casa.join("ganchos.toml")),
            &casa,
            &bots
        ));
        assert!(fonte_permitida(
            &zylos_ganchos::normalizar(&bots.join("ze").join("ganchos.toml")),
            &casa,
            &bots
        ));
        assert!(fonte_permitida(
            &zylos_ganchos::normalizar(&projeto.join(".zylos").join("ganchos.toml")),
            &casa,
            &bots
        ));

        // Bot inválido ou inexistente na pasta de bots.
        assert!(!fonte_permitida(
            &zylos_ganchos::normalizar(&bots.join("../fuga").join("ganchos.toml")),
            &casa,
            &bots
        ));
        assert!(!fonte_permitida(
            &zylos_ganchos::normalizar(&bots.join("x").join("outro.toml")),
            &casa,
            &bots
        ));
        // Fora dos lugares permitidos.
        assert!(!fonte_permitida(
            &zylos_ganchos::normalizar(&casa.join("sub").join("ganchos.toml")),
            &casa,
            &bots
        ));
        assert!(!fonte_permitida(
            &zylos_ganchos::normalizar(&projeto.join("ganchos.toml")),
            &casa,
            &bots
        ));
    }

    #[test]
    fn cortar_nao_parte_caractere() {
        let t = "áéíóú";
        assert_eq!(cortar(t, 100), t);
        assert_eq!(cortar(t, 2), "á");
        assert_eq!(cortar(t, 0), "");
        assert_eq!(cortar("abc", 2), "ab");
    }

    #[test]
    fn textos_de_situacao() {
        assert_eq!(texto_situacao(Situacao::Aprovada), "aprovado, valendo");
        assert_eq!(
            texto_situacao(Situacao::Pendente),
            "NÃO aprovado (não vale; aprove aqui)"
        );
        assert_eq!(
            texto_situacao(Situacao::Mudou),
            "mudou desde a aprovação (vale a versão aprovada; aprove de novo)"
        );
        assert_eq!(
            texto_situacao(Situacao::Apagada),
            "apagado (a versão aprovada continua valendo; use remover)"
        );
    }
}
