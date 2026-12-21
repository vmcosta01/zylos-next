//! Decisor em modo sombra: registra o que teria decidido, sem aplicar.
//!
//! Desligado por padrão. `ZYLOS_DECISOR=sombra` liga; o bot
//! `ZYLOS_DECISOR_BOT` (padrão `decisor`) fornece o cérebro.

use std::sync::Arc;

use zylos_decisor::chat::DecisorChat;
use zylos_decisor::registro::GravadorJsonl;
use zylos_decisor::sombra::{instalar, Mascarar};
use zylos_decisor::Modo;
use zylos_egress::mascara::Mascara;
use zylos_egress::varredura::{Segredos, Tipo};

/// Liga o decisor em sombra, se o ambiente pedir.
///
/// Sem `ZYLOS_DECISOR=sombra` não faz nada. Com o modo ligado,
/// busca o cérebro do bot configurado, monta o mascarador e o
/// gravador e instala a sombra.
pub async fn ligar_se_pedido(st: &crate::execucoes_api::ExecucoesState) {
    let Some(modo) = std::env::var("ZYLOS_DECISOR")
        .ok()
        .and_then(|v| Modo::de_texto(&v))
    else {
        return;
    };
    if modo != Modo::Sombra {
        return;
    }
    let bot = std::env::var("ZYLOS_DECISOR_BOT")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| "decisor".to_string());
    let cerebro = match crate::execucoes_api::cerebro_do_bot(st, "default", &bot).await {
        Ok(cerebro) => cerebro,
        Err(e) => {
            tracing::warn!(bot = %bot, erro = %e, "decisor em sombra não subiu");
            return;
        }
    };
    let nome = format!("{}/{}", cerebro.provedor(), cerebro.modelo());
    tracing::info!(modelo = %nome, "decisor em sombra ligado");
    let mascarar: Mascarar = Arc::new(|texto: &str| {
        let mut mascara = Mascara::com_tipos(
            Segredos::novo(),
            [
                Tipo::Segredo,
                Tipo::ChaveApi,
                Tipo::Cpf,
                Tipo::Cnpj,
                Tipo::Cartao,
                Tipo::Iban,
                Tipo::Email,
                Tipo::Telefone,
                Tipo::Senha,
            ],
        );
        mascara.mascarar(texto)
    });
    let gravador = GravadorJsonl::novo(crate::dados::caminho("decisor"), mascarar.clone());
    let decisor = DecisorChat::novo(zylos_agente::decisor_ponte::PerguntadorCerebro::novo(
        cerebro,
    ));
    instalar(Arc::new(decisor), Arc::new(gravador), mascarar);
}

/// Dispara [`ligar_se_pedido`] numa tarefa, sem atrasar a subida do gateway.
pub fn ligar(st: &crate::execucoes_api::ExecucoesState) {
    if tokio::runtime::Handle::try_current().is_err() {
        return;
    }
    let st = st.clone();
    tokio::spawn(async move { ligar_se_pedido(&st).await });
}
