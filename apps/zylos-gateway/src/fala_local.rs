//! Fala para texto nesta máquina (F97): um motor só para a sala de reunião e o ditado.
//!
//! Nada do que é dito aqui sai do computador.

use std::sync::Arc;

use zylos_fala::{Erro, Motor};
use zylos_gravacao::transcricao::REVISAR;

use crate::sala_escuta::Transcritor;

static MOTOR: tokio::sync::OnceCell<Arc<Motor>> = tokio::sync::OnceCell::const_new();

fn pasta() -> std::path::PathBuf {
    zylos_rag::fala::pasta(&crate::bots_api::ambiente)
}

/// O motor, carregado no primeiro uso. A falha não fica guardada: quem baixar o modelo depois
/// não precisa reiniciar o zylos.
pub async fn motor() -> Result<Arc<Motor>, Erro> {
    MOTOR
        .get_or_try_init(|| async {
            tokio::task::spawn_blocking(|| Motor::carregar(&pasta()).map(Arc::new))
                .await
                .map_err(|e| Erro::Falhou(e.to_string()))?
        })
        .await
        .cloned()
}

/// Quem transcreve a sala quando não há serviço configurado; `None` sem o modelo baixado.
pub fn transcritor() -> Option<Arc<dyn Transcritor>> {
    zylos_rag::fala::presente(&pasta()).then(|| Arc::new(TranscritorLocal) as Arc<dyn Transcritor>)
}

/// Tamanho do cabeçalho que [`crate::sala_escuta::wav`] escreve.
const CABECALHO_WAV: usize = 44;

struct TranscritorLocal;

#[async_trait::async_trait]
impl Transcritor for TranscritorLocal {
    async fn transcrever(&self, wav: Vec<u8>) -> Result<String, String> {
        let motor = motor().await.map_err(|e| e.to_string())?;
        let trechos = tokio::task::spawn_blocking(move || {
            let pcm = zylos_fala::pcm16(wav.get(CABECALHO_WAV..).unwrap_or_default());
            motor.transcrever(std::iter::once(Ok(zylos_fala::para_f32(&pcm))), &|| false)
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
        Ok(trechos
            .into_iter()
            .map(|t| com_marca(t.texto, t.duvidoso))
            .collect::<Vec<_>>()
            .join(" "))
    }
}

fn com_marca(texto: String, duvidoso: bool) -> String {
    if duvidoso {
        format!("{texto} {REVISAR}")
    } else {
        texto
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn o_som_da_sala_chega_inteiro_ao_motor() {
        let som = [0i16, 1, -1, i16::MAX, i16::MIN];
        let wav = crate::sala_escuta::wav(&som);
        assert_eq!(zylos_fala::pcm16(&wav[CABECALHO_WAV..]), som);
    }

    #[test]
    fn trecho_duvidoso_da_sala_sai_marcado() {
        assert_eq!(
            com_marca("R$ 5,00".into(), true),
            format!("R$ 5,00 {REVISAR}")
        );
        assert_eq!(com_marca("bom dia".into(), false), "bom dia");
    }
}
