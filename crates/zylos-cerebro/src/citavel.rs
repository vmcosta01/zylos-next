//! F89.5: a resposta da busca no formato que um bot lê e cita.
//!
//! Cada trecho leva uma marca curta (`[c-1a2b3c]`); quem confere a resposta final do bot
//! (`zylos_agente::origens`) usa as mesmas marcas, que vão nos `dados`.

use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use zylos_verification::confronto;

use crate::busca::{Achado, Resultado};

/// Letras de cada trecho na resposta da ferramenta.
const TRECHO: usize = 1200;
/// Frases postas lado a lado no fim da resposta da ferramenta.
const MAX_LADO_A_LADO: usize = 4;

/// A descrição de `cerebro.buscar`, que ensina o modelo a citar.
pub const DESCRICAO: &str = "Busca de uma vez no caderno da pessoa, nos documentos, nas suas lembranças e na memória dos projetos, e devolve os melhores trechos com a origem, a data e uma marca (`[c-1a2b3c]`) de cada um. Use antes de dizer que não sabe algo do trabalho da pessoa. Na resposta, ponha a marca no fim de cada frase que saiu do trecho; nunca invente marca. Se dois trechos se contradizem e nenhum diz que a coisa mudou, mostre os dois com as datas e as marcas e avise que não batem: a data mais recente não decide qual está certo. Se nenhum trecho responde, diga que não achou. Clientes não se misturam: informe `cliente` quando a pergunta for de um deles.";

impl Achado {
    /// A mesma para o mesmo trecho em qualquer busca.
    pub fn marca(&self) -> String {
        let mut h = Sha256::new();
        for parte in [&self.lugar, &self.id, &self.trecho] {
            h.update((parte.len() as u64).to_le_bytes());
            h.update(parte);
        }
        let h = h.finalize();
        format!("c-{:02x}{:02x}{:02x}", h[0], h[1], h[2])
    }

    fn mostrado(&self) -> String {
        self.trecho.chars().take(TRECHO).collect()
    }
}

impl Resultado {
    /// O texto que o modelo lê. As frases que respondem à `pergunta` vão lado a lado no fim, para
    /// uma contradição entre dois registros não passar despercebida.
    pub fn em_texto(&self, pergunta: &str, cliente: Option<&str>) -> String {
        let mut t = match cliente {
            Some(c) => format!("Cliente: {c}\n\n"),
            None => String::new(),
        };
        if self.achados.is_empty() {
            t.push_str("Nada encontrado.\n\n");
        }
        for a in &self.achados {
            let origem: Vec<&str> = [a.lugar.as_str(), &a.titulo]
                .into_iter()
                .filter(|p| !p.is_empty())
                .collect();
            let mut nota: Vec<&str> = a.data.iter().map(|d| d.get(..10).unwrap_or(d)).collect();
            if a.importante {
                nota.push("marcada como importante");
            }
            let nota = if nota.is_empty() {
                String::new()
            } else {
                format!(" ({})", nota.join(", "))
            };
            t.push_str(&format!(
                "[{}] {}{nota}\n{}\n\n",
                a.marca(),
                origem.join(" › "),
                a.mostrado()
            ));
        }
        t.push_str(&self.lado_a_lado(pergunta));
        t.push_str(&self.por_parte());
        if !self.sem_resposta.is_empty() {
            t.push_str(&format!(
                "Atenção: sem resposta de {}. A busca está incompleta; diga isso à pessoa.",
                self.sem_resposta.join(", ")
            ));
        }
        t.trim_end().to_string()
    }

    fn por_parte(&self) -> String {
        if self.partes.is_empty() {
            return String::new();
        }
        let mut t = String::from("A pergunta tem mais de uma parte. Responda a cada uma:\n");
        for (i, p) in self.partes.iter().enumerate() {
            let aviso = if p.achada {
                ""
            } else {
                " (nenhum trecho fala disto com estas palavras)"
            };
            t.push_str(&format!("{}. {}{aviso}\n", i + 1, p.texto));
        }
        t.push_str("Se nenhum trecho responde a uma delas, responda às outras e diga qual não foi achada.\n\n");
        t
    }

    fn lado_a_lado(&self, pergunta: &str) -> String {
        let trechos: Vec<String> = self.achados.iter().map(Achado::mostrado).collect();
        let trechos: Vec<&str> = trechos.iter().map(String::as_str).collect();
        let frases = confronto::lado_a_lado(pergunta, &trechos, MAX_LADO_A_LADO);
        if frases.is_empty() {
            return String::new();
        }
        let mut t = String::from(
            "Confira antes de responder. Estas frases parecem falar do que foi perguntado:\n",
        );
        for f in frases {
            let a = &self.achados[f.trecho];
            let data = a
                .data
                .as_deref()
                .map_or("sem data", |d| d.get(..10).unwrap_or(d));
            t.push_str(&format!("- [{}] {data}: “{}”\n", a.marca(), f.texto));
        }
        t.push_str("Se duas dão respostas diferentes, veja se alguma diz que a coisa mudou (passou a ser, foi remarcada, nova). Se diz, vale a nova. Se nenhuma diz, os registros se contradizem, e a data mais recente não decide qual está certo: dê as duas respostas, cada uma com a data e a marca, e avise que não batem.\n\n");
        t
    }

    /// O que vai para quem confere e para a tela. `marcas` avisa que a resposta tem de citar.
    pub fn dados(&self, cliente: Option<&str>) -> Value {
        let fontes: Vec<Value> = self
            .achados
            .iter()
            .map(|a| {
                json!({
                    "colecao": a.lugar,
                    "documento": if a.titulo.is_empty() { &a.lugar } else { &a.titulo },
                    "trecho": a.mostrado(),
                    "data": a.data,
                    "marca": a.marca(),
                })
            })
            .collect();
        json!({
            "cliente": cliente,
            "itens": self.achados,
            "sem_resposta": self.sem_resposta,
            "partes": self.partes,
            "fontes": fontes,
            "marcas": true,
        })
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn achado(lugar: &str, id: &str, trecho: &str) -> Achado {
        Achado {
            lugar: lugar.into(),
            id: id.into(),
            titulo: String::new(),
            trecho: trecho.into(),
            data: Some("2026-03-10T12:00:00Z".into()),
            importante: true,
            troca: None,
        }
    }

    #[test]
    fn marca_e_curta_estavel_e_muda_com_o_trecho() {
        let m = achado("caderno", "x", "texto").marca();
        assert_eq!(m, achado("caderno", "x", "texto").marca());
        assert_ne!(m, achado("caderno", "x", "outro").marca());
        assert_ne!(achado("ab", "c", "").marca(), achado("a", "bc", "").marca());
        assert!(m.starts_with("c-") && m.len() == 8, "{m}");
    }

    #[test]
    fn texto_e_dados_levam_a_mesma_marca() {
        let r = Resultado {
            achados: vec![achado("caderno", "x", "texto")],
            sem_resposta: vec!["projetos".into()],
            ..Default::default()
        };
        let marca = r.achados[0].marca();
        let texto = r.em_texto("qual o texto?", Some("Alfa"));
        assert_eq!(
            texto,
            format!("Cliente: Alfa\n\n[{marca}] caderno (2026-03-10, marcada como importante)\ntexto\n\nAtenção: sem resposta de projetos. A busca está incompleta; diga isso à pessoa.")
        );
        assert_eq!(r.dados(None)["fontes"][0]["marca"], marca);
    }

    #[test]
    fn registros_sobre_a_mesma_coisa_vao_lado_a_lado() {
        let r = Resultado {
            achados: vec![
                achado(
                    "documentos",
                    "a",
                    "Laudo. A causa do defeito foi erro de fabricação.",
                ),
                achado(
                    "caderno",
                    "b",
                    "Ligação. A causa do defeito foi a instalação elétrica.",
                ),
            ],
            ..Default::default()
        };
        let t = r.em_texto("qual foi a causa do defeito?", None);
        let fim = t.split_once("Confira antes de responder").unwrap().1;
        for (a, frase) in r
            .achados
            .iter()
            .zip(["erro de fabricação", "instalação elétrica"])
        {
            assert!(fim.contains(&a.marca()) && fim.contains(frase), "{fim}");
        }
        assert!(fim.contains("se contradizem"), "{fim}");
    }
}
