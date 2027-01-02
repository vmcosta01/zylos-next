//! 101.3: confere, com a lista de modelos (que não gasta nada), se cada provedor com chave
//! guardada ainda a aceita.

use std::time::Duration;

use zylos_egress::recibo::{registrar, Consentimento, Destino, TipoDestino};

use super::chaves::Segredo;
use super::linguas::{self, ErroProvedor};
use super::provedores::Provedor;
use super::{
    carregar_catalogo, chave_do_provedor, erro_do_provedor, Config, ErroPensar, TesteChave,
};

const PRAZO: Duration = Duration::from_secs(20);

/// Um resultado por provedor com chave guardada; sem chave, o provedor não está ligado e fica
/// de fora.
pub async fn conferir_chaves(
    cfg: &Config,
    cliente: &reqwest::Client,
    ambiente: &(dyn Fn(&str) -> Option<String> + Sync),
    cofre: &(dyn Fn(&str) -> Option<String> + Sync),
) -> Result<Vec<TesteChave>, ErroPensar> {
    let catalogo = carregar_catalogo(cfg)?;
    let mut resultados = Vec::new();
    for nome in catalogo.nomes() {
        let Some(provedor) = catalogo.achar(nome).filter(|p| p.nome_chave.is_some()) else {
            continue;
        };
        resultados.push(match chave_do_provedor(cfg, provedor, ambiente, cofre) {
            Ok(chave) => testar_com(cliente, provedor, &chave, PRAZO).await,
            Err(ErroPensar::ChaveFaltando { .. }) => continue,
            Err(e) => TesteChave::NaoConferida {
                provedor: provedor.nome.clone(),
                motivo: e.to_string(),
            },
        });
    }
    Ok(resultados)
}

/// Pede a lista de modelos, que não gasta nada, com a chave dada. O recibo da saída fica
/// gravado antes do pedido, sem a chave.
pub(crate) async fn testar_com(
    cliente: &reqwest::Client,
    provedor: &Provedor,
    chave: &Segredo,
    limite: Duration,
) -> TesteChave {
    let nome = provedor.nome.clone();
    let consentimento = Consentimento::Configuracao {
        chave: format!("provedor:{nome}:conferencia"),
    };
    let destino = Destino::de_url(TipoDestino::ProvedorIa, &provedor.endereco);
    if let Err(b) = registrar(&destino, &[], consentimento) {
        return TesteChave::NaoConferida {
            provedor: nome,
            motivo: format!("saída bloqueada antes do envio: {b:?}"),
        };
    }
    match linguas::listar_modelos(cliente, provedor, chave, limite).await {
        Ok(_) => TesteChave::Aceita { provedor: nome },
        Err(ErroProvedor::Recusou { status, trecho, .. }) if matches!(status, 401 | 403) => {
            TesteChave::Recusada {
                provedor: nome,
                status,
                trecho,
            }
        }
        Err(e) => TesteChave::NaoConferida {
            provedor: nome,
            motivo: erro_do_provedor(e).to_string(),
        },
    }
}
