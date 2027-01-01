//! Regra justa para o rascunho rápido (81.5): só diz que ele piorou quando a queda é maior que a
//! variação normal; ligar ou não se decide pela velocidade medida.
//! Regra adaptada da seção `[acceptance]` do nvguard do LiteRT (Apache-2.0).

use crate::alarme_lote::razao_de_velocidade;
use crate::captura::{Captura, Pergunta};
use crate::estatistica::{bootstrap_mediana, Intervalo};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Medida no Qwen4-35B-A3B Q4_K_M, com 3 propostas, 20 perguntas e respostas de 24 palavras. Vale
/// quando não há `rascunho variacao` do motor em teste.
pub const DESVIO_DO_QWEN4: f64 = 0.080;

/// Menor número de perguntas para uma medição valer.
pub const MINIMO: usize = 3;

/// Meta de perguntas para a medição ficar confortável.
pub const META: usize = 20;

/// Variação normal, medida no nosso modelo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Variacao {
    /// Desvio em fração: 0.045 = 4,5 pontos.
    pub desvio: f64,
    /// Quantidade de perguntas distintas usadas.
    pub perguntas: usize,
}

/// Mede a variação normal entre capturas de versões equivalentes.
pub fn medir_variacao(capturas: &[Captura]) -> Result<Variacao, String> {
    if capturas.len() < 2 {
        return Err(format!(
            "preciso de ao menos 2 capturas para medir a variação, mas vieram {}",
            capturas.len()
        ));
    }
    let mut quadrados = Vec::new();
    let mut perguntas = BTreeSet::new();
    for (i, a) in capturas.iter().enumerate() {
        for b in &capturas[i + 1..] {
            for (antes, depois) in a.pares(b)? {
                if let (Some(x), Some(y)) = (fracao(antes), fracao(depois)) {
                    quadrados.push((y - x).powi(2));
                    perguntas.insert((&antes.tarefa, antes.enchimento_tokens));
                }
            }
        }
    }
    if perguntas.len() < MINIMO {
        return Err(format!(
            "preciso de ao menos {MINIMO} perguntas com rascunho para medir a variação, mas só há {}",
            perguntas.len()
        ));
    }
    Ok(Variacao {
        desvio: (quadrados.iter().sum::<f64>() / quadrados.len() as f64).sqrt(),
        perguntas: perguntas.len(),
    })
}

/// Parte do rascunho que foi aproveitada; `None` se nada foi proposto.
fn fracao(p: &Pergunta) -> Option<f64> {
    p.rascunho
        .filter(|r| r.propostas > 0)
        .map(|r| r.aceitas as f64 / r.propostas as f64)
}

/// Veredito da conferência de aceitação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Veredito {
    Passou,
    Aviso,
    Reprovado,
    NaoMedido(String),
}

/// Resultado da conferência de aceitação entre duas capturas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Aceitacao {
    pub antes: f64,
    pub depois: f64,
    pub perguntas: usize,
    pub limite: f64,
    pub desvio: f64,
    pub desvio_medido: bool,
    pub veredito: Veredito,
}

impl Aceitacao {
    /// Passou ou Aviso contam como aprovado.
    pub fn aprovado(&self) -> bool {
        matches!(self.veredito, Veredito::Passou | Veredito::Aviso)
    }

    /// Tabela curta em markdown com os números e os avisos.
    pub fn em_markdown(&self) -> String {
        let queda = (self.antes - self.depois) * 100.0;
        let mut texto = match &self.veredito {
            Veredito::Passou => "# Veredito: passou\n\n".to_string(),
            Veredito::Aviso => "# Veredito: aviso, caiu mais que o esperado\n\n".to_string(),
            Veredito::Reprovado => "# Veredito: o rascunho piorou\n\n".to_string(),
            Veredito::NaoMedido(motivo) => format!("# Veredito: não medido\n\n{motivo}\n\n"),
        };
        texto.push_str(
            "| Aceitação antes | Aceitação depois | Queda | Limite | Perguntas |\n\
            | --- | --- | --- | --- | --- |\n",
        );
        texto.push_str(&format!(
            "| {:.1}% | {:.1}% | {:.1} pontos | {:.1} pontos | {} |\n",
            self.antes * 100.0,
            self.depois * 100.0,
            queda,
            self.limite * 100.0,
            self.perguntas,
        ));
        if self.perguntas < META {
            texto.push_str(&format!(
                "\nApenas {} perguntas (meta: {META}); a medição é frágil.\n",
                self.perguntas
            ));
        }
        if !self.desvio_medido {
            texto.push_str(
                "\nUsei a variação normal do Qwen4 no llama.cpp; para outro motor, meça com `rascunho variacao`.\n",
            );
        }
        texto.push_str(
            "\nIsto diz se o rascunho piorou. Ligar ou não se decide pela velocidade (`rascunho ligar`).\n",
        );
        texto
    }
}

/// Confere se a aceitação do rascunho piorou entre duas capturas.
pub fn conferir_aceitacao(
    antes: &Captura,
    depois: &Captura,
    variacao: Option<&Variacao>,
) -> Result<Aceitacao, String> {
    let pares = antes.pares(depois)?;
    let mut soma_antes = 0.0;
    let mut soma_depois = 0.0;
    let mut n = 0usize;
    let mut sumiram = 0usize;
    for (a, b) in pares {
        match (fracao(a), fracao(b)) {
            (Some(x), Some(y)) => {
                soma_antes += x;
                soma_depois += y;
                n += 1;
            }
            (Some(_), None) => sumiram += 1,
            _ => {}
        }
    }
    let (desvio, desvio_medido) = match variacao {
        Some(v) => (v.desvio, true),
        None => (DESVIO_DO_QWEN4, false),
    };
    // com n = 0 o resultado é "não medido", e o divisor só evita NaN na tabela
    let divisor = n.max(1) as f64;
    let (media_antes, media_depois) = (soma_antes / divisor, soma_depois / divisor);
    let erro_padrao = desvio / divisor.sqrt();
    let limite_reprovacao = 0.05f64.max(3.0 * erro_padrao);
    let limite_aviso = 0.02f64.max(2.0 * erro_padrao);
    let queda = media_antes - media_depois;
    let veredito = if sumiram > 0 {
        Veredito::NaoMedido(format!(
            "o rascunho sumiu em {sumiram} pergunta(s); não dá para comparar frações"
        ))
    } else if n < MINIMO {
        Veredito::NaoMedido(format!(
            "apenas {n} pergunta(s) com rascunho nos dois lados; preciso de ao menos {MINIMO}"
        ))
    } else if limite_reprovacao > 0.10 {
        Veredito::NaoMedido(format!(
            "limite de reprovação de {:.1} pontos: a variação é grande demais, uma piora de 10 pontos não seria vista; peça mais perguntas",
            limite_reprovacao * 100.0
        ))
    } else if queda > limite_reprovacao + 1e-9 {
        Veredito::Reprovado
    } else if queda > limite_aviso + 1e-9 {
        Veredito::Aviso
    } else {
        Veredito::Passou
    };
    Ok(Aceitacao {
        antes: media_antes,
        depois: media_depois,
        perguntas: n,
        limite: limite_reprovacao,
        desvio,
        desvio_medido,
        veredito,
    })
}

/// Escolha de ligar ou desligar o rascunho.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Escolha {
    Ligar,
    Desligar,
    Empate,
}

/// Decisão de ligar ou desligar o rascunho para um tamanho de contexto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Decisao {
    pub enchimento_tokens: usize,
    pub perguntas: usize,
    pub ganho: Intervalo,
    pub respostas_diferentes: usize,
    pub escolha: Escolha,
}

/// Decide ligar ou desligar o rascunho por tamanho de contexto.
pub fn decidir(sem: &Captura, com: &Captura) -> Result<Vec<Decisao>, String> {
    if sem.perguntas.iter().any(|p| fracao(p).is_some()) {
        return Err("a captura sem rascunho tem perguntas com rascunho".to_string());
    }
    if com.perguntas.iter().all(|p| fracao(p).is_none()) {
        return Err("a captura com rascunho não tem nenhuma pergunta com rascunho".to_string());
    }
    let mut grupos: BTreeMap<usize, Vec<(&Pergunta, &Pergunta)>> = BTreeMap::new();
    for (a, b) in sem.pares(com)? {
        grupos.entry(a.enchimento_tokens).or_default().push((a, b));
    }
    let mut decisoes = Vec::new();
    for (enchimento, lista) in grupos {
        if lista.len() < MINIMO {
            return Err(format!(
                "apenas {} pergunta(s) com enchimento de {enchimento} tokens; preciso de ao menos {MINIMO}",
                lista.len()
            ));
        }
        let razoes = lista
            .iter()
            .map(|(a, b)| razao_de_velocidade(a, b))
            .collect::<Result<Vec<_>, _>>()?;
        let ganho = bootstrap_mediana(&razoes, 2000, 7).ok_or_else(|| {
            format!("não consegui medir o ganho para enchimento de {enchimento} tokens")
        })?;
        let escolha = if ganho.baixo > 1.0 {
            Escolha::Ligar
        } else if ganho.alto < 1.0 {
            Escolha::Desligar
        } else {
            Escolha::Empate
        };
        let respostas_diferentes = lista
            .iter()
            .filter(|(a, b)| a.resposta != b.resposta)
            .count();
        decisoes.push(Decisao {
            enchimento_tokens: enchimento,
            perguntas: lista.len(),
            ganho,
            respostas_diferentes,
            escolha,
        });
    }
    Ok(decisoes)
}

/// Tabela curta em markdown com as decisões por tamanho de contexto.
pub fn decisoes_em_markdown(decisoes: &[Decisao]) -> String {
    let mut texto = String::from(
        "| Enchimento (tokens) | Perguntas | Ganho (mediana) | Respostas diferentes | Escolha |\n\
        | --- | --- | --- | --- | --- |\n",
    );
    for d in decisoes {
        let escolha = match d.escolha {
            Escolha::Ligar => "ligar",
            Escolha::Desligar => "desligar",
            Escolha::Empate => "tanto faz: deixe desligado, porque ele ocupa memória da placa",
        };
        texto.push_str(&format!(
            "| {} | {} | {:.3} [{:.3}, {:.3}] | {} | {} |\n",
            d.enchimento_tokens,
            d.perguntas,
            d.ganho.mediana,
            d.ganho.baixo,
            d.ganho.alto,
            d.respostas_diferentes,
            escolha,
        ));
    }
    if decisoes.iter().any(|d| d.respostas_diferentes > 0) {
        texto
            .push_str("\nO rascunho não deveria mudar a resposta; vale conferir com o `alarme`.\n");
    }
    texto
}

#[cfg(test)]
mod testes {
    #![allow(clippy::unwrap_used, reason = "teste")]

    use super::*;
    use crate::captura::Rascunho;

    /// Uma pergunta por item: (contexto, palavras aceitas de 100 propostas, velocidade).
    fn captura(itens: &[(usize, Option<u64>, f64)]) -> Captura {
        Captura {
            rotulo: "teste".to_string(),
            prova: "prova".to_string(),
            max_palavras: 100,
            memoria_bytes: None,
            perguntas: itens
                .iter()
                .enumerate()
                .map(|(i, &(enchimento_tokens, aceitas, velocidade))| Pergunta {
                    tarefa: format!("t{i}"),
                    enchimento_tokens,
                    passos: Vec::new(),
                    resposta: "resposta".to_string(),
                    velocidades: vec![velocidade],
                    rascunho: aceitas.map(|aceitas| Rascunho {
                        propostas: 100,
                        aceitas,
                    }),
                    sobras: Vec::new(),
                })
                .collect(),
        }
    }

    fn iguais(perguntas: usize, aceitas: u64) -> Captura {
        captura(&vec![(0, Some(aceitas), 10.0); perguntas])
    }

    fn conferir(perguntas: usize, depois: u64, desvio: f64) -> Veredito {
        let variacao = Variacao {
            desvio,
            perguntas: 20,
        };
        let (antes, depois) = (iguais(perguntas, 80), iguais(perguntas, depois));
        conferir_aceitacao(&antes, &depois, Some(&variacao))
            .unwrap()
            .veredito
    }

    #[test]
    fn mesma_versao_passa_e_queda_de_10_pontos_reprova() {
        assert_eq!(conferir(20, 80, 0.045), Veredito::Passou);
        assert_eq!(conferir(20, 70, 0.045), Veredito::Reprovado);
        // o maior desvio que ainda deixa ver 10 pontos com 20 perguntas
        assert_eq!(conferir(20, 69, 0.149), Veredito::Reprovado);
    }

    #[test]
    fn queda_pequena_avisa_e_o_limite_e_5_pontos() {
        assert_eq!(conferir(20, 77, 0.0), Veredito::Aviso);
        assert_eq!(conferir(20, 75, 0.0), Veredito::Aviso);
        assert_eq!(conferir(20, 74, 0.0), Veredito::Reprovado);
    }

    #[test]
    fn queda_dentro_da_variacao_normal_nao_reprova() {
        assert_ne!(conferir(20, 74, 0.10), Veredito::Reprovado);
    }

    #[test]
    fn sem_dados_bastantes_nao_aprova() {
        assert!(matches!(conferir(2, 80, 0.0), Veredito::NaoMedido(_)));
        assert!(matches!(conferir(20, 80, 0.5), Veredito::NaoMedido(_)));
        let mut depois = iguais(20, 80);
        depois.perguntas[4].rascunho = None;
        let r = conferir_aceitacao(&iguais(20, 80), &depois, None).unwrap();
        assert!(!r.aprovado());
        assert!(r.em_markdown().contains("sumiu em 1 pergunta"));
        assert!(r.em_markdown().contains("variação normal do Qwen4"));
    }

    #[test]
    fn variacao_e_a_raiz_da_media_dos_quadrados() {
        // diferenças: 0,10, 0 e 0,20 → raiz(0,05 / 3)
        let depois = captura(&[(0, Some(70), 1.0), (0, Some(80), 1.0), (0, Some(100), 1.0)]);
        let v = medir_variacao(&[iguais(3, 80), depois.clone()]).unwrap();
        assert!((v.desvio - (0.05_f64 / 3.0).sqrt()).abs() < 1e-9);
        assert_eq!(v.perguntas, 3);
        // repetir a captura não aumenta o número de perguntas
        let duas = iguais(2, 80);
        assert!(medir_variacao(&[duas.clone(), duas.clone(), duas]).is_err());
        assert!(medir_variacao(&[depois]).is_err());
    }

    #[test]
    fn decide_pela_velocidade_em_cada_contexto() {
        let sem: Vec<_> = [0, 0, 0, 16_000, 16_000, 16_000, 2_000, 2_000, 2_000]
            .map(|contexto| (contexto, None, 10.0))
            .to_vec();
        let velocidades = [12.0, 13.0, 14.0, 8.0, 9.0, 8.5, 9.0, 10.0, 11.0];
        let com: Vec<_> = sem
            .iter()
            .zip(velocidades)
            .map(|(&(contexto, _, _), v)| (contexto, Some(86), v))
            .collect();
        let (sem, com) = (captura(&sem), captura(&com));
        let decisoes = decidir(&sem, &com).unwrap();
        let resumo: Vec<_> = decisoes
            .iter()
            .map(|d| (d.enchimento_tokens, d.escolha.clone()))
            .collect();
        assert_eq!(
            resumo,
            [
                (0, Escolha::Ligar),
                (2_000, Escolha::Empate),
                (16_000, Escolha::Desligar)
            ]
        );
        assert!(decidir(&com, &com).is_err());
        assert!(decidir(&sem, &sem).is_err());
    }
}
