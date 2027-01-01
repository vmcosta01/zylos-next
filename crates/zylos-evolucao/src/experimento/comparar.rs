//! Compara duas cópias do código em rodadas sorteadas (F98.1) e confere que o resultado é o
//! mesmo (F98.2).

use std::path::Path;

use zylos_medicao::disputa::{Amostra, Disputa, Passo, Vez};
pub use zylos_medicao::disputa::{Ate, Comparacao};
use zylos_medicao::resultado::Regua;

use super::alvo::Alvo;
use super::medir::{medir, Medida};

/// As duas cópias medidas.
#[derive(Debug, Clone, Copy)]
pub struct Copias<'a> {
    /// A cópia com o original.
    pub original: &'a Path,
    /// A cópia com a mudança.
    pub mudanca: &'a Path,
}

/// Por que a mudança nem chegou a ser julgada.
#[derive(Debug, Clone, PartialEq)]
pub enum Falha {
    /// A mudança não deu nota.
    Mudanca(Medida),
    /// A mudança deu outro resultado.
    ResultadoMudou(String),
}

/// Mede em rodadas. `regua` começa vazia e aprende com os originais. O `Err` de fora é defeito do
/// próprio original ou da medição, que invalida o experimento inteiro.
pub async fn comparar(
    alvo: &Alvo,
    copias: Copias<'_>,
    regua: &mut Option<Regua>,
    semente: u64,
    ate: Ate,
) -> Result<Result<Comparacao, Falha>, String> {
    let mut disputa = Disputa::nova(alvo.regras(), alvo.direcao.into(), semente, ate);
    if alvo.confere_resultado() {
        disputa = disputa.conferindo(regua, alvo.tolerancia_resultado);
    }
    loop {
        let medida = match disputa.vez() {
            Vez::Mudanca => medir(alvo, copias.mudanca).await,
            Vez::Original => match medir(alvo, copias.original).await {
                nota @ Medida::Nota { .. } => nota,
                // Um tropeço do original não derruba a noite; dois, sim.
                _ => medir(alvo, copias.original).await,
            },
        };
        let amostra = match medida {
            Medida::Nota {
                valor,
                pico_kb,
                resultado,
                ..
            } => Amostra {
                nota: valor,
                pico_kb,
                resultado,
            },
            falha if disputa.vez() == Vez::Mudanca => return Ok(Err(Falha::Mudanca(falha))),
            falha => return Err(format!("o original parou de dar nota: {falha:?}")),
        };
        match disputa.anotar(amostra)? {
            Passo::Segue => {}
            Passo::ResultadoMudou(motivo) => return Ok(Err(Falha::ResultadoMudou(motivo))),
            Passo::Fim(c) => return Ok(Ok(c)),
        }
    }
}
