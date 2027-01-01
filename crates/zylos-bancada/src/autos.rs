//! Autos inventados e longos, cheios de datas, valores e números de processo, para saber se
//! comprimir a memória da conversa (KV) faz o modelo errar (68.9, conferido pelo alarme 81.2).
//!
//! Os números de processo usam o tribunal 99, que não existe, e as partes não têm nome.

use crate::corpus::{Tarefa, Verificador};
use crate::estatistica::Sorteio;
use std::collections::HashSet;

/// Eventos copiados em cada pergunta de transcrição.
const COPIADOS: usize = 4;
/// A cada tantos eventos, um repete os dados de outro bem anterior: só a memória os acerta.
const PASSO_DA_REMISSAO: usize = 5;
const ATOS: [&str; 6] = [
    "depósito judicial",
    "pagamento de custas",
    "bloqueio de valores",
    "acordo parcial",
    "honorários periciais",
    "levantamento de alvará",
];

#[derive(Debug, Clone, PartialEq, Eq)]
struct Evento {
    ato: &'static str,
    data: String,
    processo: String,
    valor: String,
    /// Posição do evento anterior cujos dados este repete.
    remissao: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Autos {
    eventos: Vec<Evento>,
}

/// `1234567` centavos vira `12.345,67`.
fn em_reais(centavos: usize) -> String {
    let inteiro = (centavos / 100).to_string();
    let mut saida = String::new();
    for (i, digito) in inteiro.chars().enumerate() {
        if i > 0 && (inteiro.len() - i).is_multiple_of(3) {
            saida.push('.');
        }
        saida.push(digito);
    }
    format!("{saida},{:02}", centavos % 100)
}

impl Autos {
    /// A mesma semente dá sempre os mesmos autos.
    pub fn sortear(semente: u64, quantidade: usize) -> Result<Self, String> {
        if quantidade < 20 {
            return Err("os autos precisam de pelo menos 20 eventos".to_string());
        }
        let mut sorteio = Sorteio::novo(semente);
        let mut ate = |limite: usize| sorteio.indice(limite);
        let mut vistos = HashSet::new();
        let mut eventos: Vec<Evento> = Vec::with_capacity(quantidade);
        while eventos.len() < quantidade {
            let i = eventos.len();
            let ano = 2015 + ate(10);
            let evento = Evento {
                ato: ATOS[ate(ATOS.len())],
                data: format!("{:02}/{:02}/{ano}", 1 + ate(28), 1 + ate(12)),
                processo: format!(
                    "{:07}-{:02}.{ano}.8.99.{:04}",
                    ate(10_000_000),
                    ate(100),
                    1 + ate(9_999)
                ),
                valor: em_reais(100_000 + ate(99_900_000)),
                remissao: (i >= 10 && i.is_multiple_of(PASSO_DA_REMISSAO)).then(|| ate(i / 2)),
            };
            // valor ou processo repetido deixaria uma pergunta com duas respostas certas
            if vistos.insert(evento.valor.clone()) && vistos.insert(evento.processo.clone()) {
                eventos.push(evento);
            }
        }
        Ok(Self { eventos })
    }

    fn linha(&self, i: usize) -> String {
        let e = &self.eventos[i];
        let mut linha = format!(
            "Evento {}: {} em {}, processo {}, no valor de R$ {}.",
            i + 1,
            e.ato,
            e.data,
            e.processo,
            e.valor
        );
        if let Some(j) = e.remissao {
            let antigo = &self.eventos[j];
            linha.push_str(&format!(
                " Repete o evento {}: {} em {}, processo {}, no valor de R$ {}.",
                j + 1,
                antigo.ato,
                antigo.data,
                antigo.processo,
                antigo.valor
            ));
        }
        linha
    }

    pub fn texto(&self) -> String {
        (0..self.eventos.len())
            .map(|i| self.linha(i) + "\n")
            .collect()
    }

    /// `perguntas` de cada tipo (valor, data, processo e transcrição), espalhadas pelos autos.
    pub fn corpus(&self, perguntas: usize) -> Result<Vec<Tarefa>, String> {
        let autos = self.texto();
        // dado que aparece em outro lugar (até como pedaço: 1.234,56 dentro de 11.234,56)
        // aprovaria quem confundiu os eventos, e o evento que repete outro tem dois de cada
        let livres: Vec<usize> = (0..self.eventos.len())
            .filter(|i| {
                let e = &self.eventos[*i];
                e.remissao.is_none()
                    && [&e.valor, &e.data, &e.processo]
                        .iter()
                        .all(|dado| autos.matches(dado.as_str()).count() == 1)
            })
            .collect();
        let total = perguntas * 3;
        if perguntas == 0 || total > livres.len() {
            return Err(format!(
                "com {} eventos cabem de 1 a {} perguntas de cada tipo",
                self.eventos.len(),
                livres.len() / 3
            ));
        }
        let tarefa = |id: String, categoria: &str, pedido: String, termos, max_tokens| Tarefa {
            id,
            categoria: categoria.to_string(),
            sistema: Some(format!("Autos de um caso inventado:\n\n{autos}")),
            pedido,
            max_tokens,
            verificador: Verificador::Contem { termos },
        };
        let mut tarefas = Vec::with_capacity(perguntas * 4);
        for k in 0..total {
            let i = livres[k * livres.len() / total];
            let (n, e) = (i + 1, &self.eventos[i]);
            let (tipo, pergunta, certa) = match k % 3 {
                0 => ("valor", "Qual é o valor", &e.valor),
                1 => ("data", "Qual é a data", &e.data),
                _ => ("processo", "Qual é o número do processo", &e.processo),
            };
            tarefas.push(tarefa(
                format!("autos-{tipo}-{:02}", k / 3 + 1),
                &format!("autos_{tipo}"),
                format!("{pergunta} do evento {n}? Responda só com o que foi perguntado."),
                vec![certa.clone()],
                1024,
            ));
        }
        for k in 0..perguntas {
            let de = k * (self.eventos.len() - COPIADOS) / perguntas;
            tarefas.push(tarefa(
                format!("autos-copia-{:02}", k + 1),
                "autos_copia",
                format!(
                    "Transcreva, sem mudar nada, as linhas dos eventos {} a {}.",
                    de + 1,
                    de + COPIADOS
                ),
                (de..de + COPIADOS).map(|i| self.linha(i)).collect(),
                2048,
            ));
        }
        Ok(tarefas)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "teste")]

    use super::*;

    #[test]
    fn reais_com_ponto_e_virgula() {
        assert_eq!(em_reais(5), "0,05");
        assert_eq!(em_reais(100_000), "1.000,00");
        assert_eq!(em_reais(123_456_789), "1.234.567,89");
    }

    #[test]
    fn mesma_semente_mesmos_autos() {
        let autos = Autos::sortear(7, 60).unwrap();
        assert_eq!(autos, Autos::sortear(7, 60).unwrap());
        assert_ne!(autos, Autos::sortear(8, 60).unwrap());
        assert!(autos.texto().contains("Repete o evento"));
        assert!(Autos::sortear(7, 19).is_err());
    }

    #[test]
    fn resposta_certa_aparece_uma_vez_so_nos_autos() {
        let autos = Autos::sortear(3, 220).unwrap();
        let texto = autos.texto();
        for tarefa in autos.corpus(10).unwrap() {
            let Verificador::Contem { termos } = &tarefa.verificador else {
                panic!("verificador inesperado");
            };
            for termo in termos {
                assert_eq!(texto.matches(termo.as_str()).count(), 1, "{termo}");
            }
            assert!(tarefa.verificador.confere(&termos.join("\n")));
        }
    }

    #[test]
    fn um_digito_trocado_reprova() {
        let autos = Autos::sortear(3, 60).unwrap();
        for tarefa in autos.corpus(2).unwrap() {
            let Verificador::Contem { termos } = &tarefa.verificador else {
                panic!("verificador inesperado");
            };
            let mut trocada = termos.clone();
            let ultimo = trocada[0].rfind(|c: char| c.is_ascii_digit()).unwrap();
            let novo = if trocada[0].as_bytes()[ultimo] == b'9' {
                "0"
            } else {
                "9"
            };
            trocada[0].replace_range(ultimo..=ultimo, novo);
            assert!(
                !tarefa.verificador.confere(&trocada.join("\n")),
                "{}",
                tarefa.id
            );
        }
    }

    #[test]
    fn perguntas_demais_e_erro() {
        let autos = Autos::sortear(3, 20).unwrap();
        assert!(autos.corpus(0).is_err());
        assert!(autos.corpus(20).is_err());
        assert_eq!(autos.corpus(2).unwrap().len(), 8);
    }
}
