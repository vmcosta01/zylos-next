//! F95: a tela do PC no celular, sem rede nem sistema. O gateway fotografa e envia; aqui ficam
//! os pedaços que mudaram ([`quadro`]), as mensagens do stream ([`mensagem`]) e a regulagem da
//! qualidade ([`ritmo`]). Contratos em `docs/f95-pc-no-celular/CONTRATOS.md`.

pub mod mensagem;
#[cfg(windows)]
#[allow(
    unsafe_code,
    reason = "o Media Foundation só se chama por COM; cada bloco diz por que é seguro"
)]
pub mod placa;
pub mod quadro;
pub mod ritmo;
pub mod video;

pub use image::RgbaImage;
