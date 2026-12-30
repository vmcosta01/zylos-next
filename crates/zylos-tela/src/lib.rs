//! F95: a tela do PC no celular, sem rede nem sistema. O gateway fotografa e envia; aqui ficam
//! os pedaços que mudaram ([`quadro`]), as mensagens do stream ([`mensagem`]) e a regulagem da
//! qualidade ([`ritmo`]). Contratos em `docs/f95-pc-no-celular/CONTRATOS.md`.

pub mod mensagem;
pub mod quadro;
pub mod ritmo;

pub use image::RgbaImage;
