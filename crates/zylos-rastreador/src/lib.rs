//! Rastreador de sites do zylos (fase F7 do `docs/PLANO.md`).
//!
//! - [`extrair`]: Markdown limpo, links, imagens, tabelas, OpenGraph, JSON-LD e extração
//!   por seletores CSS.
//! - [`ajuste`]: BM25 para o Markdown "ajustado" à consulta e para o modo melhor primeiro.
//! - [`rastrear`]: a fila, os filtros, `robots.txt`, `sitemap.xml`, o limite por domínio, o
//!   cache condicional e o checkpoint que permite retomar.
//! - [`adaptativo`]: seletores que se reencontram quando o site muda.
//! - [`ferramenta`]: `web.rastrear` para o agente.
//! - [`trechos_web`]: a busca e a leitura que trazem só o trecho da pergunta (104.9).
//! - [`clonar`]: cópia estática de um site da própria pessoa; [`clone_pasta`] grava sem estragar
//!   a pasta, [`clone_previa`] serve no próprio computador, [`clone_fotos`] e [`clone_igual`]
//!   comparam com o original e ajustam, e [`ferramenta_clonar`] é o `web.clonar` do agente.

#![forbid(unsafe_code)]

pub mod adaptativo;
pub mod ajuste;
pub mod ancoragem;
pub mod aprender;
pub mod catalogo;
pub mod clonar;
pub mod clone_cache;
pub mod clone_fotos;
pub mod clone_igual;
pub mod clone_pasta;
pub mod clone_previa;
pub mod extrair;
pub mod ferramenta;
pub mod ferramenta_aprender;
pub mod ferramenta_clonar;
pub mod operacoes;
pub mod rastrear;
pub mod trechos_web;

pub use catalogo::{escolher, ler, ErroCatalogo, Escolhido, Extrator};
pub use extrair::{analisar, Documento, EsquemaSeletores};
pub use ferramenta::{dono_de, ExtrairSite, Rastrear};
pub use ferramenta_clonar::Clonar;
pub use rastrear::{
    Credenciais, Embutidor, Estado, Extracao, ExtratorLlm, FiltroRelevancia, Modo, Orcamento,
    Pedido, Rastreador, Renderizador, ResultadoPagina, Sessao, SessaoPronta, Situacao,
};
