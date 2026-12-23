//! De onde vem o modelo, o raciocínio e o modo rápido de cada bot (F39.39): a rota por trás de
//! `zylos config show`.

use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;
use serde_json::json;
use zylos_agente::origem_escolha::{Camada, Candidato, OrigemEscolha};
use zylos_pensar::bots::{self, Bot};

use crate::execucoes_api::{problema_simples, ExecucoesState};
use crate::identidade::Identidade;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Filtro {
    /// Só este bot.
    bot: Option<String>,
    /// Com `conversa`: o bot daquela conversa do projeto, com o que foi escolhido nela.
    projeto: Option<String>,
    conversa: Option<u64>,
}

/// `GET /api/v1/configuracao` — por bot, cada valor em vigor, a camada de onde veio e o que ele
/// trocou. Só mostra as camadas que existem hoje: conversa de projeto, `bot.toml` e o padrão.
pub(crate) async fn get_configuracao(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Query(f): Query<Filtro>,
) -> Response {
    let nao_achei =
        |m: String| problema_simples(StatusCode::NOT_FOUND, "nao-encontrado", "Não encontrado", m);
    let (bot, modelo_da_conversa) = match (f.projeto, f.conversa) {
        (Some(projeto), Some(id)) => {
            let loja = st.areas.empresas.do_tenant(&quem.tenant);
            let achado = loja.ler(&projeto).and_then(|e| {
                let t = loja.quadro(&projeto).tarefa(id).cloned()?;
                let cargo = e.cargos.into_iter().find(|c| c.id == t.cargo)?;
                Some((cargo.bot, t.modelo))
            });
            let Some((bot, modelo)) = achado else {
                return nao_achei(format!("não há a conversa #{id} no projeto {projeto}"));
            };
            let fonte = format!("conversa #{id} do projeto {projeto}");
            (Some(bot), modelo.map(|m| (m, fonte)))
        }
        (None, None) => (f.bot, None),
        _ => {
            return problema_simples(
                StatusCode::UNPROCESSABLE_ENTITY,
                "filtro-incompleto",
                "Filtro incompleto",
                "projeto e conversa vão juntos".into(),
            )
        }
    };
    let cfg = st.cfg.clone();
    let procurado = bot.clone();
    let lista = tokio::task::spawn_blocking(move || {
        let nomes = match bot {
            Some(b) => vec![b],
            None => bots::listar(&cfg.pasta_bots)
                .into_iter()
                .map(|b| b.nome)
                .collect(),
        };
        nomes
            .into_iter()
            .filter_map(|nome| match bots::carregar(&cfg.pasta_bots, &nome) {
                Ok(b) => {
                    let o = origem(&b, modelo_da_conversa.clone(), |modelo| {
                        zylos_pensar::alvo_do_bot(&cfg, &b, modelo).ok()
                    });
                    Some(json!({"nome": nome, "texto": o.explicar(), "origem": o}))
                }
                Err(bots::ErroBot::Inexistente | bots::ErroBot::NomeInvalido) => None,
                Err(bots::ErroBot::MalFeito(m)) => Some(json!({"nome": nome, "problema": m})),
            })
            .collect::<Vec<_>>()
    })
    .await
    .unwrap_or_default();
    match procurado {
        Some(b) if lista.is_empty() => nao_achei(format!("não há o bot {b}")),
        _ => Json(json!({ "bots": lista })).into_response(),
    }
}

/// As camadas de um bot. `alvo` dá o `provedor/modelo` em uso com um modelo do provedor do bot
/// (`None` = o padrão).
fn origem(
    bot: &Bot,
    conversa: Option<(String, String)>,
    alvo: impl Fn(Option<&str>) -> Option<String>,
) -> OrigemEscolha {
    let do_bot = |valor: String| Candidato {
        camada: Camada::Bot,
        fonte: format!("bot {}", bot.nome),
        valor,
    };
    let mut modelo = Vec::new();
    if let Some((m, fonte)) = conversa {
        modelo.push(Candidato {
            camada: Camada::Conversa,
            fonte,
            valor: alvo(Some(&m)).unwrap_or(m),
        });
    }
    if let Some(m) = bot.modelo.as_deref() {
        modelo.push(do_bot(alvo(Some(m)).unwrap_or_else(|| m.to_string())));
    }
    if let Some(valor) = alvo(None) {
        let fonte = if bot.provedor == zylos_pensar::provedores::PADRAO {
            "modelo padrão da instalação".into()
        } else {
            format!("ficha do provedor {}", bot.provedor)
        };
        modelo.push(Candidato {
            camada: Camada::Padrao,
            fonte,
            valor,
        });
    }
    let modelos = &bot.agente.modelos;
    let raciocinio = modelos.raciocinio.map(|n| do_bot(n.chave().to_string()));
    let rapido = modelos
        .rapido
        .map(|r| do_bot(if r { "ligado" } else { "desligado" }.to_string()));
    OrigemEscolha::de(&modelo, raciocinio.as_slice(), rapido.as_slice())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Aceite de 23/12 (F39.39): `zylos config show` só mostrava a situação do serviço.
    #[test]
    fn mostra_de_onde_veio_cada_valor() {
        let d = tempfile::tempdir().unwrap();
        let pasta = d.path().join("ana");
        std::fs::create_dir_all(&pasta).unwrap();
        std::fs::write(
            pasta.join("bot.toml"),
            "provedor = \"p\"\nmodelo = \"do-bot\"\n[modelos]\nraciocinio = \"alto\"\n",
        )
        .unwrap();
        std::fs::write(pasta.join("ALMA.md"), "Ana.").unwrap();
        let bot = bots::carregar(d.path(), "ana").unwrap();
        let alvo = |m: Option<&str>| Some(format!("p/{}", m.unwrap_or("da-ficha")));

        let o = origem(&bot, None, alvo);
        let modelo = o.modelo.clone().unwrap();
        assert_eq!(
            (modelo.valor.as_str(), modelo.camada),
            ("p/do-bot", Camada::Bot)
        );
        assert_eq!(modelo.sobrepos[0].valor, "p/da-ficha");
        assert_eq!(o.raciocinio.unwrap().valor, "alto");
        assert!(o.rapido.is_none());

        let na_conversa = Some(("outro".to_string(), "conversa #1 do projeto x".to_string()));
        let modelo = origem(&bot, na_conversa, alvo).modelo.unwrap();
        assert_eq!(
            (modelo.valor.as_str(), modelo.camada),
            ("p/outro", Camada::Conversa)
        );
        assert_eq!(modelo.sobrepos.len(), 2);
    }
}
