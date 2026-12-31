//! `POST /api/v1/ganchos/regras/aceitar` (F96.3): a pessoa aceita, pela tela, uma regra que
//! ficou mais solta e parou o bot. O aceite vale só para o conteúdo que o aviso mostrou (hash).
//! Fica sob `/ganchos` porque essa rota já é barrada para os bots.

use std::path::{Path, PathBuf};

use axum::extract::{Json, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::json;
use zylos_pensar::presenca::{self, Tipo};

use crate::bots_api::BotsState;
use crate::identidade::Identidade;

/// Os arquivos conferidos, na ordem em que o hash os cobre.
pub fn arquivos(
    casa: &Path,
    pasta_bots: &Path,
    bot: &str,
    projeto: Option<&Path>,
) -> Vec<(PathBuf, Tipo)> {
    let mut lista = vec![
        (casa.join("politicas.toml"), Tipo::Politica),
        (pasta_bots.join(bot).join("politicas.toml"), Tipo::Politica),
        (pasta_bots.join(bot).join("bot.toml"), Tipo::Bot),
    ];
    if let Some(projeto) = projeto {
        lista.insert(
            1,
            (
                projeto.join(".zylos").join("politicas.toml"),
                Tipo::Politica,
            ),
        );
    }
    lista
}

/// Um arquivo como foi lido: caminho, tipo e texto (`None` = ausente).
type Lido = (PathBuf, Tipo, Option<String>);

/// Lê cada arquivo uma vez e calcula o hash do conjunto.
fn ler(
    casa: &Path,
    pasta_bots: &Path,
    bot: &str,
    projeto: Option<&Path>,
) -> Result<(Vec<Lido>, String), String> {
    let mut lidos = Vec::new();
    for (arquivo, tipo) in arquivos(casa, pasta_bots, bot, projeto) {
        let texto = match std::fs::read_to_string(&arquivo) {
            Ok(texto) => Some(texto),
            Err(erro) if erro.kind() == std::io::ErrorKind::NotFound => None,
            Err(erro) => return Err(format!("não li {}: {erro}", arquivo.display())),
        };
        lidos.push((arquivo, tipo, texto));
    }
    // Em JSON, o fim de um texto não se confunde com o começo do outro.
    let vistos: Vec<_> = lidos
        .iter()
        .map(|(arquivo, _, texto)| (arquivo.display().to_string(), texto))
        .collect();
    let hash = zylos_ganchos::hash(&json!(vistos).to_string());
    Ok((lidos, hash))
}

/// O que a tela precisa para aceitar: frases legíveis e o hash do que foi visto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Situacao {
    pub mudancas: Vec<String>,
    pub hash: String,
}

/// O que ficou mais solto nas regras do bot desde a última vez que valeram.
pub fn situacao(
    casa: &Path,
    pasta_bots: &Path,
    bot: &str,
    projeto: Option<&Path>,
) -> Result<Situacao, String> {
    let registro = casa.join(presenca::ARQUIVO);
    let (lidos, hash) = ler(casa, pasta_bots, bot, projeto)?;
    let mut mudancas: Vec<String> = Vec::new();
    for (arquivo, tipo, texto) in &lidos {
        // A política da instalação vale para todos: aceitar aqui aceita para todos.
        let alcance = if arquivo.parent() == Some(casa) {
            " (em todos os bots)"
        } else {
            ""
        };
        let m = presenca::mudancas(&registro, texto.as_deref().unwrap_or(""), arquivo, *tipo)
            .map_err(|erro| erro.to_string())?;
        for campo in m.sumiram.iter().chain(&m.novas) {
            let frase = format!("{}{alcance}", presenca::legivel(campo));
            if !mudancas.contains(&frase) {
                mudancas.push(frase);
            }
        }
    }
    Ok(Situacao { mudancas, hash })
}

/// Pedido de aceitar as regras vistas.
#[derive(Debug, Deserialize)]
pub struct Pedido {
    pub bot: String,
    #[serde(default)]
    pub projeto: Option<PathBuf>,
    pub hash: String,
}

/// Trava de processo: aceitar é ler, conferir o hash e gravar, sem outra aceitar no meio.
fn trava_aceitar() -> &'static tokio::sync::Mutex<()> {
    static T: std::sync::OnceLock<tokio::sync::Mutex<()>> = std::sync::OnceLock::new();
    T.get_or_init(|| tokio::sync::Mutex::new(()))
}

/// Aceita o que foi visto; `Ok(false)` se os arquivos mudaram de lá para cá.
pub fn aceitar_visto(
    casa: &Path,
    pasta_bots: &Path,
    bot: &str,
    projeto: Option<&Path>,
    hash: &str,
) -> Result<bool, String> {
    let registro = casa.join(presenca::ARQUIVO);
    let (lidos, atual) = ler(casa, pasta_bots, bot, projeto)?;
    if atual != hash {
        return Ok(false);
    }
    for (arquivo, tipo, texto) in &lidos {
        presenca::aceitar_texto(&registro, arquivo, texto.as_deref(), *tipo)
            .map_err(|erro| erro.to_string())?;
    }
    Ok(true)
}

/// Aceita as regras vistas, se o hash ainda for o mesmo.
pub async fn post_aceitar(
    State(st): State<BotsState>,
    quem: Identidade,
    Json(pedido): Json<Pedido>,
) -> Response {
    if !quem.administra_a_instalacao() {
        return crate::ganchos_api::erro(
            StatusCode::FORBIDDEN,
            "sem-permissao",
            "Sem permissão",
            "só quem administra a instalação pode aceitar as regras".to_string(),
        );
    }
    if !crate::ganchos_api::bot_valido(&pedido.bot) {
        return crate::ganchos_api::erro(
            StatusCode::UNPROCESSABLE_ENTITY,
            "bot-invalido",
            "Bot inválido",
            format!("bot inválido: {}", pedido.bot),
        );
    }
    if let Some(projeto) = &pedido.projeto {
        if !projeto.is_absolute() || !projeto.is_dir() {
            return crate::ganchos_api::erro(
                StatusCode::UNPROCESSABLE_ENTITY,
                "projeto-invalido",
                "Projeto inválido",
                format!("projeto inválido: {}", projeto.display()),
            );
        }
    }
    let _trava = trava_aceitar().lock().await;
    let casa = zylos_pensar::casa_zylos(&crate::bots_api::ambiente);
    let pasta_bots = st.cfg.pasta_bots.clone();
    let bot = pedido.bot.clone();
    let projeto = pedido.projeto.clone();
    let hash = pedido.hash.clone();
    let resultado = tokio::task::spawn_blocking(move || {
        aceitar_visto(&casa, &pasta_bots, &bot, projeto.as_deref(), &hash)
    })
    .await;
    match resultado {
        Ok(Ok(true)) => {
            tracing::info!(bot = %pedido.bot, dono = %quem.dono, "regras aceitas pela tela");
            Json(json!({"aceito": true})).into_response()
        }
        Ok(Ok(false)) => crate::ganchos_api::erro(
            StatusCode::CONFLICT,
            "conteudo-mudou",
            "As regras mudaram",
            "as regras mudaram depois que você viu; envie a mensagem de novo e confira".to_string(),
        ),
        Ok(Err(erro)) => crate::ganchos_api::erro(
            StatusCode::UNPROCESSABLE_ENTITY,
            "regras",
            "Não aceitei as regras",
            erro,
        ),
        Err(erro) => crate::ganchos_api::erro(
            StatusCode::INTERNAL_SERVER_ERROR,
            "interno",
            "Erro interno",
            format!("falha ao aceitar as regras: {erro}"),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn situacao_lista_frase_e_hash_velho_recusado() {
        let raiz = tempfile::tempdir().unwrap();
        let (casa, bots) = (raiz.path().join("casa"), raiz.path().join("bots"));
        std::fs::create_dir_all(&casa).unwrap();
        let bot = "bot1";
        let pasta_bot = bots.join(bot);
        std::fs::create_dir_all(&pasta_bot).unwrap();
        std::fs::write(
            casa.join("politicas.toml"),
            "[[regra]]\nferramenta = \"x\"\nefeito = \"negar\"\n",
        )
        .unwrap();
        std::fs::write(
            pasta_bot.join("politicas.toml"),
            "[[regra]]\nferramenta = \"x\"\nefeito = \"negar\"\n",
        )
        .unwrap();
        std::fs::write(
            pasta_bot.join("bot.toml"),
            "[aprovacao]\nmodo = \"manual\"\n",
        )
        .unwrap();
        // Vê o arquivo uma vez: o registro passa a ter os campos.
        presenca::conferir(
            &casa.join(presenca::ARQUIVO),
            &casa.join("politicas.toml"),
            Tipo::Politica,
        )
        .unwrap();
        presenca::conferir(
            &casa.join(presenca::ARQUIVO),
            &pasta_bot.join("politicas.toml"),
            Tipo::Politica,
        )
        .unwrap();
        presenca::conferir(
            &casa.join(presenca::ARQUIVO),
            &pasta_bot.join("bot.toml"),
            Tipo::Bot,
        )
        .unwrap();
        // Permissão nova no bot.toml.
        std::fs::write(
            pasta_bot.join("bot.toml"),
            "[aprovacao]\nmodo = \"manual\"\nnunca = [\"x\"]\n",
        )
        .unwrap();
        let visto = situacao(&casa, &bots, bot, None).unwrap();
        assert!(visto
            .mudancas
            .contains(&"x passa a rodar sem perguntar".to_string()));
        // Outra mudança depois da vista: o hash velho é recusado.
        std::fs::write(
            pasta_bot.join("bot.toml"),
            "[aprovacao]\nmodo = \"manual\"\nnunca = [\"x\", \"y\"]\n",
        )
        .unwrap();
        assert_eq!(
            aceitar_visto(&casa, &bots, bot, None, &visto.hash),
            Ok(false)
        );
        // Hash certo aceita e `conferir` passa.
        let atual = situacao(&casa, &bots, bot, None).unwrap();
        assert_eq!(
            aceitar_visto(&casa, &bots, bot, None, &atual.hash),
            Ok(true)
        );
        presenca::conferir(
            &casa.join(presenca::ARQUIVO),
            &pasta_bot.join("bot.toml"),
            Tipo::Bot,
        )
        .unwrap();
    }
}
