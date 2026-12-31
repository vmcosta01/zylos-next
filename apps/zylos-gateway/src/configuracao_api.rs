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
use zylos_agente::origem_escolha::{pode_mudar, Camada, Candidato, OrigemEscolha, PapelPessoa};
use zylos_pensar::bots::{self, Bot};
use zylos_pensar::raciocinio::NivelRaciocinio;

use crate::execucoes_api::{problema_simples, ExecucoesState};
use crate::identidade::{Identidade, Papel};
use crate::padroes::{self, Padrao, Padroes};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Filtro {
    /// Só este bot.
    bot: Option<String>,
    /// Com `conversa`: o bot daquela conversa do projeto, com o que foi escolhido nela.
    projeto: Option<String>,
    conversa: Option<u64>,
    /// Como fica numa conversa deste canal: `telegram` ou `telegram:123`.
    canal: Option<String>,
}

/// `GET /api/v1/configuracao` — por bot, cada valor em vigor, a camada de onde veio e o que ele
/// trocou: conversa de projeto, canal, projeto, `bot.toml`, padrão global e o da instalação.
pub(crate) async fn get_configuracao(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Query(f): Query<Filtro>,
) -> Response {
    let nao_achei =
        |m: String| problema_simples(StatusCode::NOT_FOUND, "nao-encontrado", "Não encontrado", m);
    let salvos = match padroes::ler(&quem.tenant) {
        Ok(p) => p,
        Err(e) => return nao_salvou(e),
    };
    // `canal` sozinho vale como uma conversa qualquer dele.
    let canal = f
        .canal
        .map(|c| if c.contains(':') { c } else { format!("{c}:") });
    let (modelos, niveis) = salvos.candidatos(f.projeto.as_deref(), canal.as_deref());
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
        (_, None) => (f.bot, None),
        _ => {
            return problema_simples(
                StatusCode::UNPROCESSABLE_ENTITY,
                "filtro-incompleto",
                "Filtro incompleto",
                "conversa pede o projeto".into(),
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
                    let alvo =
                        |modelo: Option<&str>| zylos_pensar::alvo_do_bot(&cfg, &b, modelo).ok();
                    let conversa = modelo_da_conversa.clone();
                    let o = origem(&b, conversa, (&modelos, &niveis), alvo);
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
        _ => Json(json!({ "bots": lista, "padroes": salvos })).into_response(),
    }
}

fn nao_salvou(motivo: String) -> Response {
    problema_simples(
        StatusCode::INTERNAL_SERVER_ERROR,
        "padroes-ilegiveis",
        "Padrões ilegíveis",
        motivo,
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NovoPadrao {
    /// `canal`, `projeto` ou `padrao` (o global).
    camada: Camada,
    /// O canal (`telegram` ou `telegram:123`) ou o projeto.
    #[serde(default)]
    nome: String,
    /// `provedor/modelo`. Sem modelo e sem raciocínio, o padrão sai.
    modelo: Option<String>,
    raciocinio: Option<String>,
}

/// `PUT /api/v1/configuracao` — grava o padrão de um canal, de um projeto ou o global. Só admin
/// (F39.39). O que não daria certo é recusado aqui, com o motivo (F39.40).
pub(crate) async fn put_padrao(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Json(p): Json<NovoPadrao>,
) -> Response {
    let papel = if quem.papel_amplo() {
        PapelPessoa::Admin
    } else if quem.tem(Papel::Operador) {
        PapelPessoa::Operador
    } else if quem.tem(Papel::Aprovador) {
        PapelPessoa::Aprovador
    } else {
        PapelPessoa::Leitor
    };
    if let Err(m) = pode_mudar(p.camada, papel) {
        return problema_simples(StatusCode::FORBIDDEN, "sem-permissao", "Sem permissão", m);
    }
    let (st2, tenant) = (st.clone(), quem.tenant.clone());
    let feito = tokio::task::spawn_blocking(move || {
        let nome = p.nome.trim().to_string();
        let novo = conferir(&st2, &tenant, p).map_err(|m| (true, m))?;
        padroes::mudar(&tenant, |salvos| aplicar(salvos, nome, novo)).map_err(|m| (false, m))
    })
    .await;
    match feito {
        Ok(Ok(salvos)) => Json(json!({ "padroes": salvos })).into_response(),
        Ok(Err((true, m))) => problema_simples(
            StatusCode::UNPROCESSABLE_ENTITY,
            "conflito-de-configuracao",
            "Não dá para salvar",
            m,
        ),
        Ok(Err((false, m))) => nao_salvou(m),
        Err(_) => nao_salvou("a gravação parou no meio".into()),
    }
}

fn aplicar(salvos: &mut Padroes, nome: String, (camada, novo): (Camada, Padrao)) {
    let mapa = match camada {
        Camada::Canal => &mut salvos.canal,
        Camada::Projeto => &mut salvos.projeto,
        _ => {
            salvos.global = novo;
            return;
        }
    };
    if novo.vazio() {
        mapa.remove(&nome);
    } else {
        mapa.insert(nome, novo);
    }
}

/// O padrão pedido, se ele funciona onde vai valer; senão, o conflito.
fn conferir(st: &ExecucoesState, tenant: &str, p: NovoPadrao) -> Result<(Camada, Padrao), String> {
    let nome = p.nome.trim();
    let limpo = |v: Option<String>| v.filter(|v| !v.trim().is_empty());
    let raciocinio = limpo(p.raciocinio)
        .map(|r| {
            NivelRaciocinio::de_texto(&r).ok_or_else(|| {
                let niveis = NivelRaciocinio::TODOS
                    .map(NivelRaciocinio::chave)
                    .join(", ");
                format!("não conheço o raciocínio \"{r}\"; use {niveis}")
            })
        })
        .transpose()?;
    let modelo = limpo(p.modelo).map(|m| m.trim().to_string());
    let novo = Padrao { modelo, raciocinio };
    let empresa = match p.camada {
        Camada::Canal if nome.is_empty() => return Err("diga o canal".into()),
        // Tirar o padrão de um projeto que já não existe pode.
        Camada::Projeto if novo.vazio() => None,
        Camada::Projeto => {
            let achada = st.areas.empresas.do_tenant(tenant).ler(nome);
            Some(achada.ok_or_else(|| format!("não há o projeto \"{nome}\""))?)
        }
        Camada::Canal => None,
        Camada::Padrao if nome.is_empty() => None,
        Camada::Padrao => return Err("o padrão global não tem nome".into()),
        _ => return Err("o padrão é de um canal, de um projeto ou global".into()),
    };
    let Some(alvo) = novo.modelo.clone() else {
        return Ok((p.camada, novo));
    };
    let revisora = empresa.as_ref().and_then(|e| e.revisao.as_ref());
    if revisora.is_some_and(|r| r.modelo.trim() == padroes::so_o_modelo(&alvo)) {
        return Err(format!(
            "{alvo} é o modelo que revisa o trabalho deste projeto, e quem revisa não pode ser \
             quem escreve; troque o revisor antes ou escolha outro modelo"
        ));
    }
    // Quem vai usar: os bots do projeto; num canal ou no global, qualquer bot.
    let bots: Vec<String> = match &empresa {
        Some(e) => e.cargos.iter().map(|c| c.bot.clone()).collect(),
        None => bots::listar(&st.cfg.pasta_bots)
            .into_iter()
            .map(|b| b.nome)
            .collect(),
    };
    conferir_modelo(st, tenant, &alvo, bots, p.camada == Camada::Padrao)?;
    Ok((p.camada, novo))
}

/// O modelo existe, tem chave e os bots que vão usá-lo o aceitam.
fn conferir_modelo(
    st: &ExecucoesState,
    tenant: &str,
    alvo: &str,
    bots: Vec<String>,
    so_sem_modelo: bool,
) -> Result<(), String> {
    let cofre = st
        .seguranca
        .cofres
        .valores(tenant)
        .map_err(|e| e.to_string())?;
    let do_cofre = |k: &str| cofre.get(k).cloned();
    let ambiente = &crate::bots_api::ambiente;
    // Um bot com problema próprio não segura a configuração dos outros.
    let prontos: Vec<_> = bots
        .iter()
        .filter_map(|b| zylos_pensar::preparar_com_cofre(&st.cfg, ambiente, &do_cofre, b).ok())
        .collect();
    let Some(base) = prontos.first() else {
        return Err("nenhum bot daqui está pronto para usar um modelo; confira os bots".into());
    };
    zylos_pensar::preparar_alvo_com_cofre(&st.cfg, ambiente, &do_cofre, base, alvo)
        .map_err(|e| format!("o modelo {alvo} não pode ser usado: {e}"))?;
    if crate::identidade::eh_tenant_da_instalacao(tenant) {
        return Ok(());
    }
    let recusam: Vec<&str> = prontos
        .iter()
        .filter(|b| !(so_sem_modelo && b.bot.modelo.is_some()))
        .filter(|b| !crate::execucoes_api::modelo_permitido(b, alvo))
        .map(|b| b.bot.nome.as_str())
        .collect();
    if recusam.is_empty() {
        return Ok(());
    }
    Err(format!(
        "{alvo} não está entre os modelos que estes bots deixam escolher: {}",
        recusam.join(", ")
    ))
}

/// As camadas de um bot. `alvo` dá o `provedor/modelo` em uso com um modelo do provedor do bot
/// (`None` = o padrão). Os salvos são os padrões de canal, projeto e global; na mesma camada, o
/// primeiro ganha, então o global vem antes do padrão da instalação.
fn origem(
    bot: &Bot,
    conversa: Option<(String, String)>,
    (modelos_salvos, niveis_salvos): (&[Candidato], &[Candidato]),
    alvo: impl Fn(Option<&str>) -> Option<String>,
) -> OrigemEscolha {
    let do_bot = |valor: String| Candidato {
        camada: Camada::Bot,
        fonte: format!("bot {}", bot.nome),
        valor,
    };
    let mut modelo = modelos_salvos.to_vec();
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
    let mut raciocinio = niveis_salvos.to_vec();
    raciocinio.extend(modelos.raciocinio.map(|n| do_bot(n.chave().to_string())));
    let rapido = modelos
        .rapido
        .map(|r| do_bot(if r { "ligado" } else { "desligado" }.to_string()));
    OrigemEscolha::de(&modelo, &raciocinio, rapido.as_slice())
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

        let o = origem(&bot, None, (&[], &[]), alvo);
        let modelo = o.modelo.clone().unwrap();
        assert_eq!(
            (modelo.valor.as_str(), modelo.camada),
            ("p/do-bot", Camada::Bot)
        );
        assert_eq!(modelo.sobrepos[0].valor, "p/da-ficha");
        assert_eq!(o.raciocinio.unwrap().valor, "alto");
        assert!(o.rapido.is_none());

        let na_conversa = Some(("outro".to_string(), "conversa #1 do projeto x".to_string()));
        let modelo = origem(&bot, na_conversa, (&[], &[]), alvo).modelo.unwrap();
        assert_eq!(
            (modelo.valor.as_str(), modelo.camada),
            ("p/outro", Camada::Conversa)
        );
        assert_eq!(modelo.sobrepos.len(), 2);

        // O padrão do canal ganha do bot; o global, só do da instalação.
        let salvos = Padroes {
            global: Padrao {
                modelo: Some("p/global".into()),
                raciocinio: None,
            },
            canal: [(
                "telegram".to_string(),
                Padrao {
                    modelo: Some("p/canal".into()),
                    raciocinio: None,
                },
            )]
            .into(),
            ..Default::default()
        };
        let (modelos, niveis) = salvos.candidatos(None, Some("telegram:7"));
        let modelo = origem(&bot, None, (&modelos, &niveis), alvo)
            .modelo
            .unwrap();
        assert_eq!(
            (modelo.valor.as_str(), modelo.camada),
            ("p/canal", Camada::Canal)
        );
        let perdem: Vec<_> = modelo.sobrepos.iter().map(|c| c.valor.as_str()).collect();
        assert_eq!(perdem, ["p/do-bot", "p/global", "p/da-ficha"]);
    }
}
