//! F65.17: gravação de tela vira roteiro em Markdown (transcrição + cliques, pausas e fotos).
//! A transcrição de verdade (whisper.cpp, 64.7) entra pelo trait [`Transcritor`].

use serde::{Deserialize, Serialize};

/// Pedaço de fala transcrita.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Trecho {
    pub inicio_ms: u64,
    pub fim_ms: u64,
    pub texto: String,
}

/// Evento capturado na gravação de tela.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Marca {
    Clique {
        em_ms: u64,
        x: i32,
        y: i32,
        alvo: Option<String>,
    },
    Tecla {
        em_ms: u64,
        texto: String,
    },
    Foto {
        em_ms: u64,
        arquivo: String,
    },
    Pausa {
        em_ms: u64,
        duracao_ms: u64,
    },
}

impl Marca {
    /// Momento da marca, em ms.
    pub fn em_ms(&self) -> u64 {
        match self {
            Marca::Clique { em_ms, .. }
            | Marca::Tecla { em_ms, .. }
            | Marca::Foto { em_ms, .. }
            | Marca::Pausa { em_ms, .. } => *em_ms,
        }
    }
}

/// Fonte de transcrição (ex.: whisper.cpp).
pub trait Transcritor {
    fn transcrever(&self, audio: &std::path::Path) -> Result<Vec<Trecho>, String>;
}

/// Pausas entre trechos seguidos com silêncio de pelo menos `minimo_ms`.
pub fn pausas(trechos: &[Trecho], minimo_ms: u64) -> Vec<Marca> {
    let mut ordenados = trechos.to_vec();
    ordenados.sort_by_key(|t| t.inicio_ms);
    ordenados
        .windows(2)
        .filter(|par| par[1].inicio_ms >= par[0].fim_ms.saturating_add(minimo_ms))
        .map(|par| Marca::Pausa {
            em_ms: par[0].fim_ms,
            duracao_ms: par[1].inicio_ms - par[0].fim_ms,
        })
        .collect()
}

/// Relógio "mm:ss"; os minutos podem passar de 59.
fn relogio(ms: u64) -> String {
    format!("{:02}:{:02}", ms / 60_000, (ms % 60_000) / 1000)
}

/// Linha Markdown de uma marca; `passo` é o número usado no texto da foto.
fn linha_marca(marca: &Marca, passo: usize) -> String {
    match marca {
        Marca::Clique {
            x,
            y,
            alvo: Some(alvo),
            ..
        } => format!("- Clique em ({x}, {y}) em «{alvo}»"),
        Marca::Clique { x, y, .. } => format!("- Clique em ({x}, {y})"),
        Marca::Tecla { texto, .. } => format!("- Digita `{texto}`"),
        Marca::Foto { arquivo, .. } => format!("- ![passo {passo}]({arquivo})"),
        Marca::Pausa { duracao_ms, .. } => format!("- Pausa de {} s", (duracao_ms + 500) / 1000),
    }
}

/// Roteiro em Markdown: um passo por trecho de fala, com as marcas do seu intervalo.
pub fn roteiro(titulo: &str, trechos: &[Trecho], marcas: &[Marca]) -> String {
    let mut saida = format!("# {titulo}\n\n");
    let mut passos: Vec<&Trecho> = trechos
        .iter()
        .filter(|t| !t.texto.trim().is_empty())
        .collect();
    passos.sort_by_key(|t| t.inicio_ms);
    let mut ordenadas: Vec<&Marca> = marcas.iter().collect();
    ordenadas.sort_by_key(|m| m.em_ms());
    if passos.is_empty() {
        saida.push_str("Nada foi dito na gravação.\n");
        if !ordenadas.is_empty() {
            saida.push('\n');
        }
        for marca in ordenadas {
            saida.push_str(&linha_marca(marca, 0));
            saida.push('\n');
        }
        return saida;
    }
    // A marca vai ao último passo que começou antes dela; antes do primeiro, ao primeiro.
    let mut por_passo: Vec<Vec<&Marca>> = vec![Vec::new(); passos.len()];
    for marca in ordenadas {
        let alvo = passos
            .iter()
            .rposition(|p| p.inicio_ms <= marca.em_ms())
            .unwrap_or(0);
        por_passo[alvo].push(marca);
    }
    for (i, (passo, do_passo)) in passos.iter().zip(&por_passo).enumerate() {
        let numero = i + 1;
        if i > 0 {
            saida.push('\n');
        }
        saida.push_str(&format!(
            "## Passo {numero} ({})\n\n{}\n",
            relogio(passo.inicio_ms),
            passo.texto.trim()
        ));
        if !do_passo.is_empty() {
            saida.push('\n');
        }
        for marca in do_passo {
            saida.push_str(&linha_marca(marca, numero));
            saida.push('\n');
        }
    }
    saida
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::path::Path;

    struct Falso;

    impl Transcritor for Falso {
        fn transcrever(&self, _audio: &Path) -> Result<Vec<Trecho>, String> {
            Ok(vec![
                Trecho {
                    inicio_ms: 0,
                    fim_ms: 2000,
                    texto: "Abra o painel".into(),
                },
                Trecho {
                    inicio_ms: 6000,
                    fim_ms: 8000,
                    texto: "Clique em salvar".into(),
                },
            ])
        }
    }

    fn trechos() -> Vec<Trecho> {
        Falso.transcrever(Path::new("audio.wav")).unwrap()
    }

    #[test]
    fn audio_de_teste_vira_roteiro_com_marcas() {
        let t = trechos();
        let mut marcas = pausas(&t, 3000);
        marcas.push(Marca::Clique {
            em_ms: 6500,
            x: 10,
            y: 20,
            alvo: Some("Salvar".into()),
        });
        marcas.push(Marca::Foto {
            em_ms: 7000,
            arquivo: "f1.png".into(),
        });
        let r = roteiro("Salvar relatório", &t, &marcas);
        let p2 = r.find("## Passo 2 (00:06)").unwrap();
        assert!(r.starts_with("# Salvar relatório\n\n## Passo 1 (00:00)"));
        assert!(r.find("- Pausa de 4 s").unwrap() < p2);
        assert!(r.find("- Clique em (10, 20) em «Salvar»").unwrap() > p2);
        assert!(r.find("- ![passo 2](f1.png)").unwrap() > p2);
    }

    #[test]
    fn pausas_com_minimo_alto_devolve_vazio() {
        assert!(pausas(&trechos(), 5000).is_empty());
    }

    #[test]
    fn roteiro_sem_fala_mostra_as_marcas() {
        let r = roteiro(
            "X",
            &[],
            &[Marca::Tecla {
                em_ms: 5,
                texto: "ok".into(),
            }],
        );
        assert!(r.contains("Nada foi dito na gravação."));
        assert!(r.contains("- Digita `ok`"));
    }

    #[test]
    fn marca_serializa_com_tipo() {
        let v = serde_json::to_value(Marca::Pausa {
            em_ms: 1,
            duracao_ms: 2,
        })
        .unwrap();
        assert_eq!(v["tipo"], "pausa");
    }
}
