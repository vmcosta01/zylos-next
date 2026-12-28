//! Fora de casa: túnel QUIC (`iroh`) que repassa os bytes da porta do celular.
//!
//! O PC só aceita túnel de chave registrada por um aparelho pareado e ativo; o token
//! usado por dentro tem de ser do mesmo aparelho. Parear pelo túnel é recusado.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::Router;
use tokio_util::sync::CancellationToken;
use zylos_celular_tunel::{Chave, Destino, ErroTunel, Fluxo, Ouvinte};

use crate::relay_api::{RelayState, RelayStore};

/// Endereço de documentação (192.0.2.1:9): nunca privado, então nada por dentro confunde
/// o túnel com a rede de casa.
pub const ORIGEM_TUNEL: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1)), 9);

/// Aparelho dono do túnel atual (extensão do pedido).
#[derive(Clone, Debug)]
pub struct PeloTunel {
    pub aparelho: String,
}

/// `ZYLOS_CELULAR_FORA=1` liga (só com `ZYLOS_CELULAR=1`).
pub fn ligada() -> bool {
    super::porta::ligada() && super::porta::chave_ligada("ZYLOS_CELULAR_FORA")
}

/// Pontes do `ZYLOS_CELULAR_PONTES`, senão as públicas. Lista escrita errada é erro:
/// quem pôs a própria ponte não quer a de outro.
pub fn pontes() -> Result<Vec<String>, ErroTunel> {
    match super::porta::ambiente("ZYLOS_CELULAR_PONTES") {
        v if !v.trim().is_empty() => zylos_celular_tunel::ler_pontes(&v),
        _ => Ok(zylos_celular_tunel::PONTES_PUBLICAS
            .iter()
            .map(|s| s.to_string())
            .collect()),
    }
}

fn caminho(pasta: &Path) -> PathBuf {
    pasta.join("fora.chave")
}

/// Lê a chave do túnel do PC; sem arquivo, ou com ele estragado, cria outra.
pub fn chave_do_pc(pasta: &Path) -> std::io::Result<Chave> {
    match std::fs::read_to_string(caminho(pasta)) {
        Ok(texto) => match Chave::de_hex(texto.trim()) {
            Ok(chave) => return Ok(chave),
            Err(_) => tracing::warn!("celular: chave do túnel ilegível; criando outra"),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    trocar_chave(pasta)
}

/// Cria uma chave nova no lugar da antiga.
pub fn trocar_chave(pasta: &Path) -> std::io::Result<Chave> {
    std::fs::create_dir_all(pasta)?;
    let chave = Chave::nova();
    super::tls::gravar_privado(&caminho(pasta), chave.para_hex().as_bytes())?;
    Ok(chave)
}

/// Liga o túnel com a chave e as pontes configuradas e anota no estado o destino, ou por que
/// não ligou. A porta de casa segue valendo nos dois casos.
pub async fn ligar(
    pasta: &Path,
    tls: Arc<rustls::ServerConfig>,
    app: Router,
    relay: &RelayState,
    parar: CancellationToken,
) {
    let pronto = async {
        let chave = chave_do_pc(pasta)?;
        let pontes = pontes()?;
        let ouvinte = Ouvinte::abrir(&chave, &pontes).await?;
        Ok::<_, ErroTunel>((ouvinte, pontes))
    }
    .await;
    match pronto {
        Ok((ouvinte, pontes)) => {
            let destino = Destino {
                id: ouvinte.id(),
                pontes,
            };
            tracing::info!(pontes = ?destino.pontes, "celular: acesso fora de casa ligado");
            *relay.fora.write().unwrap_or_else(|p| p.into_inner()) = Some(destino);
            tokio::spawn(servir(ouvinte, tls, app, relay.store.clone(), parar));
        }
        Err(e) => {
            tracing::error!(erro = %e, "celular: acesso fora de casa não ligou");
            *relay.erro_fora.write().unwrap_or_else(|p| p.into_inner()) = Some(e.to_string());
        }
    }
}

/// Serve o túnel: autoriza pela chave do aparelho e repassa cada fluxo para `porta::atender`.
pub async fn servir(
    ouvinte: Ouvinte,
    tls: Arc<rustls::ServerConfig>,
    app: Router,
    store: Arc<RelayStore>,
    parar: CancellationToken,
) {
    let autorizar = move |chave: String| {
        let store = store.clone();
        async move {
            let agora = crate::relay_api::agora();
            tokio::task::spawn_blocking(move || store.aparelho_da_chave_fora(&chave, agora))
                .await
                .ok()?
                .unwrap_or_else(|e| {
                    tracing::error!(erro = ?e, "celular: não deu para conferir a chave do túnel");
                    None
                })
        }
    };
    let atender = move |fluxo: Fluxo, aparelho: String| {
        let tls = tls.clone();
        let app = app.clone();
        tokio::spawn(async move {
            super::porta::atender(fluxo, tls, app, ORIGEM_TUNEL, Some(PeloTunel { aparelho }))
                .await;
        });
    };
    ouvinte.servir(autorizar, atender, parar).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chave_do_pc_persiste() {
        let temp = tempfile::tempdir().unwrap();
        // A pasta ainda não existe na primeira vez.
        let dir = temp.path().join("celular");
        let a = chave_do_pc(&dir).unwrap();
        let b = chave_do_pc(&dir).unwrap();
        assert_eq!(a.para_hex(), b.para_hex());
        std::fs::write(dir.join("fora.chave"), "lixo").unwrap();
        let c = chave_do_pc(&dir).unwrap();
        assert_ne!(a.para_hex(), c.para_hex());
    }
}
