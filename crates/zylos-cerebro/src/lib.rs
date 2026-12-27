//! Páginas do segundo cérebro (F89.2): arquivos Markdown que abrem no Obsidian, com ligações
//! nos dois sentidos, versões e separação por cliente.
//!
//! O arquivo é a verdade. O banco só guarda as versões e quem é cada arquivo.

pub mod busca;
pub mod cabecalho;
mod citavel;
pub mod cofre;
pub mod corpo;
pub mod escritor;
pub mod esquecer;
pub mod ligacoes;
pub mod mapa_conversa;
pub mod paginas;
pub mod partes;
pub mod quando;

#[derive(Debug, thiserror::Error)]
pub enum Erro {
    #[error("a página mudou: você leu a versão {esperada} e a atual é a {atual}")]
    Mudou { esperada: i64, atual: i64 },
    #[error("não existe: {0}")]
    NaoExiste(String),
    #[error("{0}")]
    Invalido(String),
    #[error("banco do cérebro: {0}")]
    Banco(#[from] rusqlite::Error),
    #[error("arquivo do cérebro: {0}")]
    Arquivo(#[from] std::io::Error),
}
