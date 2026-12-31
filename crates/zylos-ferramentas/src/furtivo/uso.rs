//! O modo furtivo no caminho da leitura: se o domínio foi ligado pela pessoa, os cabeçalhos,
//! o rodízio de proxies e o registro do uso.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::Instant;

use chrono::Utc;
use url::Url;

use super::{arquivo_na, ler_proxy, proibido, registrar, Dominio, Lista, Rodizio};

/// Um rodízio por conjunto de proxies, para o castigo valer entre uma leitura e outra.
static RODIZIOS: LazyLock<Mutex<HashMap<Vec<String>, Arc<Rodizio>>>> =
    LazyLock::new(Mutex::default);

/// O modo furtivo valendo para um domínio que a pessoa ligou.
pub struct Uso {
    casa: PathBuf,
    dominio: Dominio,
    pub rodizio: Arc<Rodizio>,
}

impl Uso {
    /// `None` = domínio não ligado. A lista é relida a cada vez: desligar vale na hora.
    /// Proxy pedido e não configurado é erro, para a leitura não sair pelo IP da casa.
    pub fn para(casa: Option<&Path>, url: &Url) -> Result<Option<Self>, String> {
        let Some(casa) = casa else {
            return Ok(None);
        };
        let lista = match Lista::abrir(&arquivo_na(casa)) {
            Ok(l) => l,
            Err(e) => {
                tracing::warn!("lista do modo furtivo ilegível, modo desligado: {e}");
                return Ok(None);
            }
        };
        let Some(dominio) = lista.para(url, Utc::now()).cloned() else {
            return Ok(None);
        };
        Ok(Some(Uso {
            casa: casa.to_path_buf(),
            rodizio: rodizio(&dominio.proxies)?,
            dominio,
        }))
    }

    /// Todo uso fica registrado com o domínio e o motivo.
    pub fn registrar(&self, url: &Url, como: &str) {
        registrar(&self.casa, &self.dominio, url, como);
    }

    pub fn escolher_proxy(&self) -> Option<super::ProxyFora> {
        self.rodizio.escolher(Instant::now()).cloned()
    }
}

fn rodizio(nomes: &[String]) -> Result<Arc<Rodizio>, String> {
    let mut todos = RODIZIOS.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(r) = todos.get(nomes) {
        return Ok(r.clone());
    }
    let proxies = nomes
        .iter()
        .map(|nome| {
            let url = std::env::var(nome)
                .map_err(|_| format!("a variável {nome}, do proxy deste domínio, não existe"))?;
            ler_proxy(nome, &url)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let novo = Arc::new(Rodizio::novo(proxies));
    todos.insert(nomes.to_vec(), novo.clone());
    Ok(novo)
}

/// O que dizer depois de um desafio anti-robô num domínio que não está ligado.
pub fn dica(url: &Url) -> String {
    let host = url.host_str().unwrap_or_default();
    if proibido(host) {
        return String::new();
    }
    format!(
        ". O modo furtivo está desligado para {host}; só a pessoa liga, na tela Rastreamentos \
         ou com `zylos-cli furtivo ligar {host} --motivo \"...\"`"
    )
}
