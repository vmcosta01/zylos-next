//! Compara duas cópias do código em rodadas sorteadas (F98.1) e confere que o resultado é o
//! mesmo (F98.2).

use std::path::Path;

use serde::{Deserialize, Serialize};
use zylos_medicao::estatistica::mediana;
use zylos_medicao::prova::{
    julgar, nota_serve, posicao_da_mudanca, resumir, Parecer, Resumo, Rodada,
};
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

/// Uma comparação que chegou ao fim.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Comparacao {
    /// As notas de cada rodada.
    pub rodadas: Vec<Rodada>,
    /// O resumo delas.
    pub resumo: Resumo,
    /// A decisão.
    pub parecer: Parecer,
    /// Nota mediana da mudança.
    pub nota: f64,
    /// Nota mediana do original.
    pub nota_original: f64,
    /// Maior pico de memória do original e da mudança, em KB.
    pub pico_kb: [Option<u64>; 2],
}

/// Por que a mudança nem chegou a ser julgada.
#[derive(Debug, Clone, PartialEq)]
pub enum Falha {
    /// A mudança não deu nota.
    Mudanca(Medida),
    /// A mudança deu outro resultado.
    ResultadoMudou(String),
}

/// Quando parar de medir.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ate {
    /// Até decidir.
    Decidir,
    /// Até decidir, mas sem desistir antes das rodadas mínimas: para saber se não piorou.
    DecidirSemDesistirCedo,
    /// As rodadas mínimas, todas: mede o ruído com o mesmo código nas duas cópias.
    Calibrar,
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
    let (regras, sentido) = (alvo.regras(), alvo.direcao.into());
    let mut rodadas = Vec::new();
    let mut pico_kb = [None, None];
    loop {
        let lugar = posicao_da_mudanca(semente, rodadas.len() as u32);
        let mut originais = Vec::with_capacity(2);
        let mut mudanca = None;
        for i in 0..3 {
            let da_mudanca = i == lugar;
            let copia = if da_mudanca {
                copias.mudanca
            } else {
                copias.original
            };
            let mut medida = medir(alvo, copia).await;
            if !da_mudanca && !matches!(medida, Medida::Nota { .. }) {
                // Um tropeço do original não derruba a noite; dois, sim.
                medida = medir(alvo, copia).await;
            }
            match medida {
                Medida::Nota {
                    valor,
                    pico_kb: pico,
                    resultado,
                    ..
                } if nota_serve(valor) => {
                    let p = &mut pico_kb[usize::from(da_mudanca)];
                    *p = (*p).max(pico);
                    if da_mudanca {
                        mudanca = Some((valor, resultado));
                    } else {
                        originais.push((valor, resultado));
                    }
                }
                Medida::Nota { valor, .. } => {
                    return Err(format!(
                        "a nota {valor} não serve para comparar: precisa ser maior que zero"
                    ))
                }
                falha if da_mudanca => return Ok(Err(Falha::Mudanca(falha))),
                falha => return Err(format!("o original parou de dar nota: {falha:?}")),
            }
        }
        let (Some((nova, resultado)), [(a, ra), (b, rb)]) = (mudanca, originais.as_slice()) else {
            return Err("rodada incompleta".into());
        };
        if alvo.confere_resultado() {
            let r = match regua {
                Some(r) => {
                    r.alargar(ra)?;
                    r.alargar(rb)?;
                    r
                }
                None => regua.insert(Regua::aprender(
                    vec![ra.clone(), rb.clone()],
                    alvo.tolerancia_resultado,
                )?),
            };
            if let Err(motivo) = r.conferir(&resultado) {
                if ate != Ate::Calibrar {
                    return Ok(Err(Falha::ResultadoMudou(motivo)));
                }
                // Na calibragem as duas cópias têm o mesmo código: é o original que varia.
                r.alargar(&resultado)?;
            }
        }
        rodadas.push(Rodada {
            originais: [*a, *b],
            mudanca: nova,
        });
        let parecer = julgar(&rodadas, sentido, &regras);
        let no_minimo = rodadas.len() as u32 >= regras.minimo;
        let parar = match ate {
            Ate::Calibrar => no_minimo,
            Ate::Decidir => parecer != Parecer::Continuar,
            Ate::DecidirSemDesistirCedo => parecer != Parecer::Continuar && no_minimo,
        };
        if parar {
            let meio = |v: Vec<f64>| mediana(&v).unwrap_or(f64::NAN);
            return Ok(Ok(Comparacao {
                resumo: resumir(&rodadas, sentido),
                parecer,
                nota: meio(rodadas.iter().map(|r| r.mudanca).collect()),
                nota_original: meio(rodadas.iter().flat_map(|r| r.originais).collect()),
                pico_kb,
                rodadas,
            }));
        }
    }
}
