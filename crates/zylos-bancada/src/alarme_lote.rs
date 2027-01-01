//! Alarme de piora numa captura inteira (81.2). Uma pergunta só reprova por defeito claro: número
//! inválido, repetição ou diferença enorme. O resto se julga no conjunto, porque no Qwen4 de
//! verdade até ler a pergunta em blocos menores muda muito uma ou outra resposta.

use serde::{Deserialize, Serialize};

use crate::alarme::{self, Execucao, Limites, Relatorio, Veredito};
use crate::captura::{Captura, Pergunta};

/// Limites do conjunto, tirados do Qwen4-35B-A3B Q4_K_M com 20 perguntas. Mudanças que não pioram
/// (blocos de leitura menores, memória da conversa em 8 bits) ficaram em até 0,007 de KL, 0,92 em
/// comum e 2,7 de diferença; os pesos a 2 bits, em 0,038, 0,75 e 7,7.
const KL_MEDIANA: f64 = 0.02;
const COMUM_MEDIANA: f64 = 0.85;
const DIFERENCA_MEDIANA: f64 = 5.0;
/// Parte das perguntas que pode destoar muito: foram até 3 de 20 sem piora, 9 a 3 bits e 20 a 2.
const DESTOANTES: f64 = 0.25;
/// Com menos que isto, destoar ainda pode ser acaso.
const MINIMO_DESTOANTES: usize = 3;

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

/// Julga pela mediana, que uma ou outra pergunta destoante não move.
fn conferir_conjunto(
    itens: &[Item],
    lim: &Limites,
    motivos: &mut Vec<String>,
    avisos: &mut Vec<String>,
) {
    let mediana = |valor: fn(&Relatorio) -> f64| {
        let valores: Vec<f64> = itens.iter().map(|i| valor(&i.relatorio)).collect();
        crate::estatistica::mediana(&valores).unwrap_or(0.0)
    };
    let medidas = [
        ("KL média", mediana(|r| r.kl_media), KL_MEDIANA),
        (
            "palavras fora do comum",
            1.0 - mediana(|r| r.comum),
            1.0 - COMUM_MEDIANA,
        ),
        (
            "maior diferença",
            mediana(|r| f64::from(r.logit_max)),
            DIFERENCA_MEDIANA,
        ),
    ];
    for (nome, valor, limite) in medidas {
        let texto = format!("conjunto: {nome} {valor:.3}, limite {limite:.3}");
        if valor > limite {
            motivos.push(texto);
        } else if valor > limite / 2.0 {
            avisos.push(texto);
        }
    }
    // a mediana não vê uma piora forte em menos da metade das perguntas
    let destoantes = itens
        .iter()
        .map(|i| &i.relatorio)
        .filter(|r| {
            r.separou_em.is_some_and(|s| s < lim.separa_antes_de)
                || r.kl_media > lim.kl_media
                || r.comum < lim.comum_min
        })
        .count();
    if destoantes >= MINIMO_DESTOANTES && destoantes as f64 > DESTOANTES * itens.len() as f64 {
        motivos.push(format!(
            "conjunto: {destoantes} de {} perguntas destoaram muito",
            itens.len()
        ));
    }
}

pub fn conferir(antes: &Captura, depois: &Captura, lim: &Limites) -> Result<Laudo, String> {
    let pares = antes.pares(depois)?;
    let por_pergunta = Limites {
        kl_inicio: f64::INFINITY,
        kl_media: f64::INFINITY,
        comum_min: 0.0,
        separa_antes_de: 0,
        ..lim.clone()
    };
    let mut itens: Vec<Item> = Vec::with_capacity(pares.len());
    let mut motivos: Vec<String> = Vec::new();
    let mut avisos: Vec<String> = Vec::new();
    let mut razoes: Vec<f64> = Vec::with_capacity(pares.len());
    for (a, d) in &pares {
        razoes.push(razao_de_velocidade(a, d)?);
        let relatorio = alarme::comparar(&execucao_de(a), &execucao_de(d), &por_pergunta);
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
    conferir_conjunto(&itens, lim, &mut motivos, &mut avisos);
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

    fn trocadas_no_passo_3(quantas: usize) -> Laudo {
        let antes = captura("antes", cinco(), None);
        let mut perguntas = cinco();
        for p in &mut perguntas[..quantas] {
            p.passos[3].escolhido = 99;
        }
        conferir(
            &antes,
            &captura("depois", perguntas, None),
            &Limites::default(),
        )
        .unwrap()
    }

    #[test]
    fn uma_palavra_trocada_cedo_so_avisa_citando_a_tarefa() {
        match trocadas_no_passo_3(1).veredito {
            Veredito::Aviso(avisos) => assert!(avisos.join("\n").contains("tarefa-0")),
            outro => panic!("esperava Aviso, veio {outro:?}"),
        }
    }

    #[test]
    fn muitas_separadas_cedo_reprovam() {
        assert!(trocadas_no_passo_3(2).aprovado());
        assert!(!trocadas_no_passo_3(3).aprovado());
    }

    /// Achata a lista de palavras prováveis das primeiras `quantas` perguntas.
    fn achatadas(quantas: usize, fator: f32) -> Laudo {
        let antes = captura("antes", cinco(), None);
        let mut perguntas = cinco();
        for passo in perguntas[..quantas].iter_mut().flat_map(|p| &mut p.passos) {
            for (_, l) in &mut passo.top {
                *l *= fator;
            }
        }
        conferir(
            &antes,
            &captura("depois", perguntas, None),
            &Limites::default(),
        )
        .unwrap()
    }

    #[test]
    fn piora_no_conjunto_reprova_e_numa_pergunta_nao() {
        assert!(achatadas(2, 0.3).aprovado());
        assert!(!achatadas(3, 0.3).aprovado());
        let laudo = achatadas(5, 0.3);
        match laudo.veredito {
            Veredito::Reprovado(motivos) => {
                assert!(
                    motivos.iter().any(|m| m.contains("KL média")),
                    "{motivos:?}"
                )
            }
            outro => panic!("esperava Reprovado, veio {outro:?}"),
        }
    }

    #[test]
    fn piora_forte_em_menos_da_metade_reprova() {
        let sete = |fator: f32| {
            let mut perguntas: Vec<_> = (0..7)
                .map(|i| pergunta(&format!("tarefa-{i}"), &[100.0]))
                .collect();
            for passo in perguntas[..3].iter_mut().flat_map(|p| &mut p.passos) {
                passo.top.iter_mut().for_each(|(_, l)| *l *= fator);
            }
            captura("sete", perguntas, None)
        };
        let laudo = conferir(&sete(1.0), &sete(0.3), &Limites::default()).unwrap();
        match laudo.veredito {
            Veredito::Reprovado(m) => assert_eq!(m, ["conjunto: 3 de 7 perguntas destoaram muito"]),
            outro => panic!("esperava Reprovado, veio {outro:?}"),
        }
    }

    #[test]
    fn numero_invalido_numa_pergunta_reprova() {
        let antes = captura("antes", cinco(), None);
        let mut perguntas = cinco();
        perguntas[4].passos[0].top[0].1 = f32::NAN;
        let depois = captura("depois", perguntas, None);
        let laudo = conferir(&antes, &depois, &Limites::default()).unwrap();
        assert!(!laudo.aprovado());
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
