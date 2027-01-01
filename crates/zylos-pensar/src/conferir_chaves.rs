//! 101.3: confere, com a lista de modelos (que não gasta nada), se cada provedor com chave
//! guardada ainda a aceita.

use std::time::Duration;

use super::{
    carregar_catalogo, chave_do_provedor, chaves, testar_com, Config, ErroPensar, TesteChave,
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
        let chave: Result<chaves::Segredo, ErroPensar> =
            chave_do_provedor(cfg, provedor, ambiente, cofre);
        resultados.push(match chave {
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
