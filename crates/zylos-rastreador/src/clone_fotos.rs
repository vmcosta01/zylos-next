//! As fotos do original e do clone, e os estilos de cada elemento, para a comparação (F39.102).

use std::sync::Arc;

use async_trait::async_trait;
use zylos_ferramentas::navegador::Sessoes;
use zylos_visual_qa::{NoEstilo, SCRIPT_CAPTURA};

/// Uma página fotografada.
#[derive(Debug, Clone, Default)]
pub struct Foto {
    pub png: Vec<u8>,
    /// A página era mais alta que a foto?
    pub cortada: bool,
    /// A página ainda mudava sozinha quando foi fotografada?
    pub mudando: bool,
    pub nos: Vec<NoEstilo>,
    /// Caminhos dos elementos trocados por marcador (`data-zylos-marca`).
    pub marcas: Vec<String>,
    /// O HTML já desenhado pelo JavaScript da página.
    pub html: String,
    pub url: String,
}

/// Quem fotografa: o navegador, ou um de mentira nos testes.
#[async_trait]
pub trait Fotografo: Send + Sync {
    /// `local` é a única origem do próprio computador aceita (a prévia do clone).
    async fn fotografar(
        &self,
        url: &str,
        local: Option<&str>,
        largura: u32,
    ) -> Result<Foto, String>;
}

/// Fotografa com o navegador do computador.
pub struct FotografoNavegador(pub Arc<Sessoes>);

/// Para o que se mexe, senão duas fotos da mesma página saem diferentes.
const PREPARAR: &str = "(() => { const e = document.createElement('style'); \
    e.textContent = '*,*::before,*::after{animation:none!important;transition:none!important;\
caret-color:transparent!important}'; \
    (document.head || document.documentElement).appendChild(e); \
    document.querySelectorAll('video,audio').forEach((v) => { v.autoplay = false; v.pause(); }); })()";

#[derive(serde::Deserialize)]
struct Colhido {
    nos: Vec<NoEstilo>,
    marcas: Vec<String>,
}

#[async_trait]
impl Fotografo for FotografoNavegador {
    async fn fotografar(
        &self,
        url: &str,
        local: Option<&str>,
        largura: u32,
    ) -> Result<Foto, String> {
        let f = self
            .0
            .foto_da_pagina(url, local, largura, PREPARAR, SCRIPT_CAPTURA)
            .await
            .map_err(|e| e.to_string())?;
        let c: Colhido = serde_json::from_value(f.dados)
            .map_err(|e| format!("não consegui ler os estilos de {url}: {e}"))?;
        Ok(Foto {
            png: f.png,
            cortada: f.cortada,
            mudando: f.mudando,
            nos: c.nos,
            marcas: c.marcas,
            html: f.html,
            url: f.url,
        })
    }
}
