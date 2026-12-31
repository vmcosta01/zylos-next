//! Acesso do celular (fase F29): porta própria com TLS fixado, pareamento e travas.
//!
//! Desenho em `docs/f29-celular/ARQUITETURA.md`; ameaças em `docs/f29-celular/SEGURANCA.md`.

pub mod acesso;
pub mod aparelhos;
pub mod arquivos;
pub mod canal;
pub mod fora;
pub mod maos;
pub mod pasta;
pub mod porta;
pub mod tela;
pub mod tls;
pub mod video;
pub mod visao;
