//! 101.3: os serviços de fora ainda respondem? Uma vez por dia, para o relatório: cada provedor
//! de modelo com chave guardada e cada conector (servidor MCP) ligado. Só chamadas grátis.
//!
//! O resultado nunca leva a chave, o endereço nem o texto que o serviço devolveu.

use std::time::Duration;

use zylos_ferramentas::mcp::{caminho_do_ambiente, ArquivoMcp, ClienteMcp, ConfigServidor};
use zylos_pensar::TesteChave;

use crate::execucoes_api::ExecucoesState;

const PRAZO: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Situacao {
    Ok,
    /// O que aconteceu, para quem não programa.
    Falhou(String),
    NaoConferido(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Servico {
    pub nome: String,
    pub situacao: Situacao,
}

fn de_teste(t: TesteChave) -> Option<Servico> {
    let (nome, situacao) = match t {
        TesteChave::SemProvedor => return None,
        TesteChave::Aceita { provedor } => (provedor, Situacao::Ok),
        // `status` 0: a chave é de um tipo que o zylos não usa, e nem saiu daqui.
        TesteChave::Recusada {
            provedor, status, ..
        } => (
            provedor,
            Situacao::Falhou(if status == 0 {
                "a chave guardada não serve".into()
            } else {
                format!("a chave foi recusada (HTTP {status})")
            }),
        ),
        // O motivo pode citar o endereço ou a resposta do serviço: vai só para o registro.
        TesteChave::NaoConferida { provedor, motivo } => {
            tracing::info!(%provedor, %motivo, "chave não conferida");
            (
                provedor,
                Situacao::NaoConferido("o serviço não deixou conferir agora".into()),
            )
        }
    };
    Some(Servico { nome, situacao })
}

/// Confere tudo. `Err` quando nem deu para saber que serviços existem.
pub async fn conferir(st: &ExecucoesState) -> Result<Vec<Servico>, String> {
    let (modelos, conectores) = tokio::join!(chaves(st), conectores(st));
    let mut v = modelos?;
    v.extend(conectores?);
    Ok(v)
}

async fn chaves(st: &ExecucoesState) -> Result<Vec<Servico>, String> {
    let cofres = st.seguranca.cofres.clone();
    let cofre = tokio::task::spawn_blocking(move || cofres.valores(zylos_agente::TENANT_LOCAL))
        .await
        .map_err(|e| e.to_string())??;
    let testes =
        zylos_pensar::conferir_chaves(&st.cfg, &st.cliente, &crate::bots_api::ambiente, &|n| {
            cofre.get(n).cloned()
        })
        .await
        .map_err(|e| e.to_string())?;
    Ok(testes.into_iter().filter_map(de_teste).collect())
}

async fn conectores(st: &ExecucoesState) -> Result<Vec<Servico>, String> {
    let arquivo = caminho_do_ambiente(&crate::bots_api::ambiente);
    let lidos = tokio::task::spawn_blocking(move || ArquivoMcp::ler(&arquivo))
        .await
        .map_err(|e| e.to_string())??;
    let ligados = lidos.servidores.into_iter().filter(|s| s.ligado);
    Ok(futures_util::future::join_all(ligados.map(|s| conector(st, s))).await)
}

async fn conector(st: &ExecucoesState, s: ConfigServidor) -> Servico {
    let situacao = if s.url.is_some() {
        match tokio::time::timeout(PRAZO, ClienteMcp::conectar(&s)).await {
            Ok(Ok(_)) => Situacao::Ok,
            _ => Situacao::Falhou("o conector não respondeu".into()),
        }
    } else {
        // Programa daqui: abrir outro só para conferir poderia brigar com o que já roda.
        let conectado = st
            .mcp
            .read()
            .ok()
            .and_then(|m| m.status.get(&s.nome).map(|x| x.conectado));
        match conectado {
            Some(false) => Situacao::Falhou("o conector não abriu".into()),
            _ => Situacao::NaoConferido("programa local, conferido só quando o zylos abre".into()),
        }
    };
    Servico {
        nome: s.nome,
        situacao,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_resultado_diz_o_servico_e_nunca_o_que_ele_devolveu() {
        let provedor = || "openai".to_string();
        let casos = [
            TesteChave::Aceita {
                provedor: provedor(),
            },
            TesteChave::Recusada {
                provedor: provedor(),
                status: 401,
                trecho: "chave sk-segredo errada".into(),
            },
            TesteChave::NaoConferida {
                provedor: provedor(),
                motivo: "https://api.exemplo/sk-segredo caiu".into(),
            },
        ];
        let v: Vec<Servico> = casos.into_iter().filter_map(de_teste).collect();
        assert!(v.iter().all(|s| s.nome == "openai"));
        assert!(!format!("{v:?}").contains("segredo"));
        assert_eq!(v[0].situacao, Situacao::Ok);
        assert_eq!(
            v[1].situacao,
            Situacao::Falhou("a chave foi recusada (HTTP 401)".into())
        );
        assert!(matches!(v[2].situacao, Situacao::NaoConferido(_)));
        assert_eq!(de_teste(TesteChave::SemProvedor), None);
    }
}
