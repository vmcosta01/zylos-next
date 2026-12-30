//! Alarme de piora numa captura inteira (81.2): cada pergunta passa pelo [`alarme`], e a
//! velocidade e a memória se julgam no conjunto, porque a de uma pergunta só varia demais.

use serde::{Deserialize, Serialize};

use crate::alarme::{self, Execucao, Limites, Relatorio, Veredito};
use crate::captura::{Captura, Pergunta};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub tarefa: String,
    pub enchimento_tokens: usize,
    pub relatorio: Relatorio,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Laudo {
    pub itens: Vec<Item>,
    pub queda_velocidade: f64,
    pub memoria_extra_bytes: Option<i64>,
    pub sobras: Vec<String>,
    pub veredito: Veredito,
}

impl Laudo {
    pub fn aprovado(&self) -> bool {
        !matches!(self.veredito, Veredito::Reprovado(_))
    }

    pub fn em_markdown(&self) -> String {
        let mut saida = String::new();
        let veredito = match &self.veredito {
            Veredito::Passou => "Passou",
            Veredito::Aviso(_) => "Aviso",
            Veredito::Reprovado(_) => "Reprovado",
        };
        saida.push_str(&format!("# Veredito: {veredito}\n\n"));
        saida.push_str("| tarefa | contexto | maior diferença | KL do começo | KL média | palavras em comum | onde separou |\n");
        saida.push_str("| --- | ---: | ---: | ---: | ---: | ---: | ---: |\n");
        for item in &self.itens {
            let r = &item.relatorio;
            let separou = r.separou_em.map_or("-".to_string(), |s| s.to_string());
            saida.push_str(&format!(
                "| {} | {} | {:.2} | {:.4} | {:.4} | {:.2} | {} |\n",
                item.tarefa,
                item.enchimento_tokens,
                r.logit_max,
                r.kl_inicio,
                r.kl_media,
                r.comum,
                separou
            ));
        }
        saida.push_str(&format!(
            "\nvelocidade: {:+.1}%\n",
            -self.queda_velocidade * 100.0
        ));
        match self.memoria_extra_bytes {
            Some(m) => saida.push_str(&format!(
                "memória: {:+.1} MiB\n",
                m as f64 / (1024.0 * 1024.0)
            )),
            None => saida.push_str("memória: não medida\n"),
        }
        if let Veredito::Reprovado(motivos) | Veredito::Aviso(motivos) = &self.veredito {
            saida.push_str("\nMotivos:\n");
            for motivo in motivos {
                saida.push_str(&format!("- {motivo}\n"));
            }
        }
        saida
    }
}

fn execucao_de(pergunta: &Pergunta) -> Execucao {
    Execucao {
        passos: pergunta.passos.clone(),
        palavras_por_segundo: 0.0,
        memoria_pico_bytes: 0,
    }
}

/// Quantas vezes mais rápida uma pergunta ficou, pela mediana das rodadas.
pub(crate) fn razao_de_velocidade(antes: &Pergunta, depois: &Pergunta) -> Result<f64, String> {
    let velocidade = |p: &Pergunta| {
        crate::estatistica::mediana(&p.velocidades)
            .filter(|v| *v > 0.0)
            .ok_or_else(|| format!("{}: velocidade não medida", p.tarefa))
    };
    Ok(velocidade(depois)? / velocidade(antes)?)
}

pub fn conferir(antes: &Captura, depois: &Captura, lim: &Limites) -> Result<Laudo, String> {
    let pares = antes.pares(depois)?;
    let mut itens: Vec<Item> = Vec::with_capacity(pares.len());
    let mut motivos: Vec<String> = Vec::new();
    let mut avisos: Vec<String> = Vec::new();
    let mut razoes: Vec<f64> = Vec::with_capacity(pares.len());
    for (a, d) in &pares {
        razoes.push(razao_de_velocidade(a, d)?);
        let relatorio = alarme::comparar(&execucao_de(a), &execucao_de(d), lim);
        let (lista, achados) = match &relatorio.veredito {
            Veredito::Passou => (&mut avisos, &[][..]),
            Veredito::Aviso(achados) => (&mut avisos, &achados[..]),
            Veredito::Reprovado(achados) => (&mut motivos, &achados[..]),
        };
        lista.extend(
            achados
                .iter()
                .map(|achado| format!("{}: {achado}", a.tarefa)),
        );
        itens.push(Item {
            tarefa: a.tarefa.clone(),
            enchimento_tokens: a.enchimento_tokens,
            relatorio,
        });
    }
    let queda_velocidade =
        1.0 - crate::estatistica::mediana(&razoes).ok_or("velocidade não medida")?;
    let memoria_extra_bytes = match (antes.memoria_bytes, depois.memoria_bytes) {
        (Some(a), Some(d)) => Some(d as i64 - a as i64),
        _ => None,
    };
    let sobras: Vec<String> = depois
        .perguntas
        .iter()
        .flat_map(|p| {
            p.sobras.iter().map(|sobra| {
                format!(
                    "{}: sobrou algo de outra conversa, a resposta mudou na rodada {}, a partir da palavra {}",
                    p.tarefa, sobra.rodada, sobra.palavra
                )
            })
        })
        .collect();
    motivos.extend(sobras.iter().cloned());
    alarme::conferir_custo(
        queda_velocidade,
        memoria_extra_bytes.unwrap_or(0),
        lim,
        &mut motivos,
        &mut avisos,
    );
    let veredito = if !motivos.is_empty() {
        Veredito::Reprovado(motivos)
    } else if avisos.is_empty() {
        Veredito::Passou
    } else {
        Veredito::Aviso(avisos)
    };
    Ok(Laudo {
        itens,
        queda_velocidade,
        memoria_extra_bytes,
        sobras,
        veredito,
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "teste")]

    use super::*;
    use crate::alarme::Passo;
    use crate::captura::Sobra;

    fn passo(escolhido: u32) -> Passo {
        let top: Vec<(u32, f32)> = (0..32u32).map(|t| (t, 10.0 - t as f32 * 0.1)).collect();
        Passo { escolhido, top }
    }

    fn pergunta(tarefa: &str, velocidades: &[f64]) -> Pergunta {
        Pergunta {
            tarefa: tarefa.to_string(),
            enchimento_tokens: 100,
            passos: (0..12u32).map(passo).collect(),
            resposta: String::new(),
            velocidades: velocidades.to_vec(),
            rascunho: None,
            sobras: Vec::new(),
        }
    }

    fn captura(rotulo: &str, perguntas: Vec<Pergunta>, memoria: Option<u64>) -> Captura {
        Captura {
            rotulo: rotulo.to_string(),
            prova: "prova".to_string(),
            max_palavras: 32,
            memoria_bytes: memoria,
            perguntas,
        }
    }

    fn cinco() -> Vec<Pergunta> {
        (0..5)
            .map(|i| pergunta(&format!("tarefa-{i}"), &[100.0, 100.0, 100.0]))
            .collect()
    }

    #[test]
    fn capturas_iguais_passam() {
        let antes = captura("antes", cinco(), Some(1024 * 1024));
        let depois = captura("depois", cinco(), Some(1024 * 1024));
        let laudo = conferir(&antes, &depois, &Limites::default()).unwrap();
        assert!(laudo.aprovado());
        assert_eq!(laudo.veredito, Veredito::Passou);
    }

    #[test]
    fn velocidade_10_por_cento_menor_reprova() {
        let antes = captura("antes", cinco(), Some(1024 * 1024));
        let depois = captura(
            "depois",
            (0..5)
                .map(|i| pergunta(&format!("tarefa-{i}"), &[90.0, 90.0, 90.0]))
                .collect(),
            Some(1024 * 1024),
        );
        let laudo = conferir(&antes, &depois, &Limites::default()).unwrap();
        assert!(!laudo.aprovado());
        assert!(matches!(laudo.veredito, Veredito::Reprovado(_)));
    }

    #[test]
    fn uma_pergunta_lenta_nao_reprova() {
        let antes = captura("antes", cinco(), Some(1024 * 1024));
        let mut perguntas = cinco();
        perguntas[0].velocidades = vec![50.0, 50.0, 50.0];
        let depois = captura("depois", perguntas, Some(1024 * 1024));
        let laudo = conferir(&antes, &depois, &Limites::default()).unwrap();
        assert!(laudo.aprovado());
    }

    #[test]
    fn sobra_reprova() {
        let antes = captura("antes", cinco(), Some(1024 * 1024));
        let mut perguntas = cinco();
        perguntas[1].sobras.push(Sobra {
            rodada: 2,
            palavra: 5,
        });
        let depois = captura("depois", perguntas, Some(1024 * 1024));
        let laudo = conferir(&antes, &depois, &Limites::default()).unwrap();
        assert!(!laudo.aprovado());
        assert_eq!(laudo.sobras.len(), 1);
    }

    #[test]
    fn palavra_trocada_no_passo_3_reprova_citando_tarefa() {
        let antes = captura("antes", cinco(), Some(1024 * 1024));
        let mut perguntas = cinco();
        perguntas[2].passos[3].escolhido = 99;
        let depois = captura("depois", perguntas, Some(1024 * 1024));
        let laudo = conferir(&antes, &depois, &Limites::default()).unwrap();
        assert!(!laudo.aprovado());
        let texto = match &laudo.veredito {
            Veredito::Reprovado(m) => m.join("\n"),
            _ => String::new(),
        };
        assert!(texto.contains("tarefa-2"));
    }

    #[test]
    fn memoria_so_de_um_lado_nao_medida() {
        let antes = captura("antes", cinco(), Some(1024 * 1024));
        let depois = captura("depois", cinco(), None);
        let laudo = conferir(&antes, &depois, &Limites::default()).unwrap();
        assert_eq!(laudo.memoria_extra_bytes, None);
        assert!(laudo.em_markdown().contains("memória: não medida"));
    }
}
