//! Marcas de dono e renomeações que voltam atrás.
//!
//! A marca de dono fica ao lado da pasta, não dentro dela, porque a pasta
//! é entregue a um agente que poderia trocá-la. Renomeações feitas com
//! [`troca::Troca`] voltam atrás se a operação não concluir.

pub mod dono;
pub mod troca;
