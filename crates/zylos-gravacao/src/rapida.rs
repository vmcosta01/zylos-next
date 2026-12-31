//! Transcreve com o zylos-fala: rascunho rápido, sem o whisper.

use std::path::Path;

use zylos_fala::{ler_wav16, Motor, Trecho};

use crate::midia::achar_ffmpeg;
use crate::transcricao::Segmento;
use crate::Erro;

/// Transcreve `midia` com o motor rápido e devolve os trechos como segmentos.
pub fn transcrever(
    modelos: &Path,
    midia: &Path,
    parar: &dyn Fn() -> bool,
) -> Result<Vec<Segmento>, Erro> {
    // O modelo carrega antes de converter: pasta vazia falha sem rodar o ffmpeg.
    let motor = Motor::carregar(modelos)?;
    let pasta = tempfile::tempdir()
        .map_err(|e| Erro::Falta(format!("não consegui criar pasta temporária: {e}")))?;
    let destino = pasta.path().join("audio.wav");
    crate::midia::wav16(&achar_ffmpeg(), midia, &destino, parar)?;
    let iterador = ler_wav16(&destino)?;
    let trechos = motor.transcrever(iterador, parar)?;
    Ok(trechos.into_iter().map(segmento).collect())
}

impl From<zylos_fala::Erro> for Erro {
    fn from(e: zylos_fala::Erro) -> Self {
        match e {
            zylos_fala::Erro::Falta(m) => Erro::Falta(m),
            zylos_fala::Erro::Falhou(detalhe) => Erro::Programa {
                nome: "zylos-fala".to_string(),
                detalhe,
            },
            zylos_fala::Erro::Cancelado => Erro::Cancelado,
        }
    }
}

fn segmento(t: Trecho) -> Segmento {
    Segmento {
        ini_ms: t.ini_ms,
        fim_ms: t.fim_ms,
        texto: t.texto,
        confianca: t.confianca,
        duvidoso: t.duvidoso,
        sem_tempo: false,
        repeticoes: 1,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn pasta_de_modelos_vazia_da_falta_sem_ffmpeg() {
        let pasta = tempfile::tempdir().unwrap();
        let erro = transcrever(pasta.path(), Path::new("midia.mp4"), &|| false).unwrap_err();
        assert!(matches!(erro, Erro::Falta(_)));
    }
}
