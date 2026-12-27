//! A conversa mostrada no painel: aplica o que chega do zylos e confere as citações.

use serde_json::{json, Value};
use zylos_extensao_nucleo::citacao;
use zylos_extensao_nucleo::pagina::Pagina;

/// Falas que vão junto da próxima pergunta, e caracteres de cada uma. O zylos recusa a pergunta
/// inteira acima de 400 mil caracteres.
const MAX_HISTORICO: usize = 20;
const MAX_FALA: usize = 20_000;

/// Quem falou.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Papel {
    Pessoa,
    Zylos,
}

/// Uma fala, com as ferramentas usadas nela e as citações que não estão na página citada.
#[derive(Clone, Debug, PartialEq)]
pub struct Fala {
    pub papel: Papel,
    pub texto: String,
    pub ferramentas: Vec<String>,
    pub nao_conferem: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Conversa {
    pub falas: Vec<Fala>,
    pub erro: Option<String>,
    /// Alguma resposta daqui pode ter vindo de página: as próximas seguem sem ferramenta.
    pub ja_leu_pagina: bool,
    /// As páginas da pergunta em andamento, na ordem em que o modelo as numera.
    paginas: Vec<Pagina>,
}

impl Conversa {
    /// Conversa trazida do zylos (`GET /threads/:id/messages`). Não dá para saber se ela leu
    /// página, então conta como se tivesse lido.
    pub fn do_zylos(mensagens: &Value) -> Self {
        let lista = mensagens["messages"].as_array();
        let falas = lista.into_iter().flatten().filter_map(|m| {
            let papel = match m["role"].as_str()? {
                "user" => Papel::Pessoa,
                "assistant" => Papel::Zylos,
                _ => return None,
            };
            Some(Fala::nova(papel, m["content"].as_str()?))
        });
        Self {
            falas: falas.collect(),
            ja_leu_pagina: true,
            ..Self::default()
        }
    }

    /// Põe a pergunta na tela e guarda as páginas dela, para conferir a resposta.
    pub fn perguntar(&mut self, pergunta: &str, paginas: Vec<Pagina>) {
        self.erro = None;
        self.ja_leu_pagina |= !paginas.is_empty();
        self.paginas = paginas;
        self.falas.push(Fala::nova(Papel::Pessoa, pergunta));
    }

    /// Aplica um evento da execução. Os que não aparecem na tela são ignorados.
    pub fn aplicar(&mut self, evento: &Value) {
        match evento["type"].as_str().unwrap_or_default() {
            "TEXT_MESSAGE_START" => self.falas.push(Fala::nova(Papel::Zylos, "")),
            "TEXT_MESSAGE_CONTENT" => {
                let pedaco = evento["delta"].as_str().unwrap_or_default();
                self.fala_do_zylos().texto.push_str(pedaco);
            }
            "TOOL_CALL_START" => {
                if let Some(nome) = evento["toolCallName"].as_str() {
                    self.fala_do_zylos().ferramentas.push(nome.to_string());
                }
            }
            "RUN_ERROR" => {
                let frase = evento["message"].as_str().unwrap_or("A resposta falhou.");
                self.erro = Some(frase.to_string());
            }
            _ => {}
        }
    }

    /// A resposta acabou: confere as citações e devolve o texto dela.
    pub fn terminar(&mut self) -> String {
        let desde = self.falas.iter().rposition(|f| f.papel == Papel::Pessoa);
        let resposta = &mut self.falas[desde.map_or(0, |i| i + 1)..];
        for fala in resposta.iter_mut() {
            fala.nao_conferem = citacoes(&fala.texto)
                .into_iter()
                .filter(|(trecho, n)| !esta_na_pagina(trecho, *n, &self.paginas))
                .map(|(trecho, _)| trecho.to_string())
                .collect();
        }
        let textos: Vec<&str> = resposta.iter().map(|f| f.texto.trim()).collect();
        textos.join("\n\n").trim().to_string()
    }

    /// As últimas falas, a partir de uma da pessoa, no formato de `POST /extensao/perguntar`.
    pub fn historico(&self) -> Vec<Value> {
        let com_texto = self.falas.iter().filter(|f| !f.texto.trim().is_empty());
        let com_texto: Vec<&Fala> = com_texto.collect();
        com_texto[com_texto.len().saturating_sub(MAX_HISTORICO)..]
            .iter()
            .skip_while(|f| f.papel == Papel::Zylos)
            .map(|f| {
                let papel = match f.papel {
                    Papel::Pessoa => "usuario",
                    Papel::Zylos => "assistente",
                };
                let texto: String = f.texto.chars().take(MAX_FALA).collect();
                json!({ "papel": papel, "texto": texto })
            })
            .collect()
    }

    /// A fala do zylos em andamento; abre uma se a última é da pessoa.
    fn fala_do_zylos(&mut self) -> &mut Fala {
        if self.falas.last().map(|f| f.papel) != Some(Papel::Zylos) {
            self.falas.push(Fala::nova(Papel::Zylos, ""));
        }
        let ultima = self.falas.len() - 1;
        &mut self.falas[ultima]
    }
}

impl Fala {
    fn nova(papel: Papel, texto: &str) -> Self {
        Self {
            papel,
            texto: texto.to_string(),
            ferramentas: Vec::new(),
            nao_conferem: Vec::new(),
        }
    }
}

fn esta_na_pagina(trecho: &str, numero: usize, paginas: &[Pagina]) -> bool {
    let pagina = numero.checked_sub(1).and_then(|i| paginas.get(i));
    pagina.is_some_and(|p| {
        [&p.texto, &p.titulo]
            .iter()
            .any(|t| citacao::conferir(trecho, t))
    })
}

/// Os trechos entre aspas seguidos de `[pagina-N]`, com o número da página.
fn citacoes(texto: &str) -> Vec<(&str, usize)> {
    const MARCA: &str = "[pagina-";
    let marcas = texto.match_indices(MARCA).filter_map(|(inicio, _)| {
        let (numero, _) = texto[inicio + MARCA.len()..].split_once(']')?;
        Some((entre_aspas(&texto[..inicio])?, numero.parse().ok()?))
    });
    marcas.collect()
}

/// O trecho entre aspas com que `texto` termina.
fn entre_aspas(texto: &str) -> Option<&str> {
    // O modelo às vezes põe o trecho em negrito ou como código.
    let texto = texto.trim_end_matches(|c: char| c.is_whitespace() || matches!(c, '*' | '`'));
    [('"', '"'), ('“', '”'), ('«', '»')]
        .into_iter()
        .find_map(|(abre, fecha)| {
            let dentro = texto.strip_suffix(fecha)?;
            let inicio = dentro.rfind(abre)?;
            Some(&dentro[inicio + abre.len_utf8()..])
        })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn pagina(texto: &str) -> Pagina {
        Pagina {
            url: "https://liberado.test/".into(),
            titulo: String::new(),
            texto: texto.into(),
            retirados: 0,
            ocultos: 0,
            cortada: false,
            pdf: None,
        }
    }

    fn responder(conversa: &mut Conversa, pedacos: &[&str]) {
        conversa.aplicar(&json!({ "type": "TEXT_MESSAGE_START" }));
        for pedaco in pedacos {
            conversa.aplicar(&json!({ "type": "TEXT_MESSAGE_CONTENT", "delta": pedaco }));
        }
        conversa.aplicar(&json!({ "type": "TEXT_MESSAGE_END" }));
    }

    #[test]
    fn a_resposta_chega_aos_pedacos_e_volta_inteira_no_fim() {
        let mut conversa = Conversa::default();
        conversa.perguntar("oi", vec![]);
        conversa.aplicar(&json!({ "type": "TOOL_CALL_START", "toolCallName": "web.buscar" }));
        responder(&mut conversa, &["Olá, ", "mundo."]);
        responder(&mut conversa, &["Fim."]);
        assert_eq!(conversa.terminar(), "Olá, mundo.\n\nFim.");
        assert_eq!(conversa.falas[0].texto, "oi");
        assert_eq!(conversa.falas[1].ferramentas, ["web.buscar"]);
    }

    #[test]
    fn so_a_citacao_que_nao_esta_na_pagina_citada_e_apontada() {
        let mut conversa = Conversa::default();
        conversa.perguntar("?", vec![pagina("o prazo é de dez dias"), pagina("nada")]);
        let resposta = "Diz \"prazo é de dez dias\" [pagina-1], “prazo é de dez dias” [pagina-2], \
                        **\"o prazo é de cem dias\"** [pagina-1], \"nada\" [pagina-9] e \"sem marca\".";
        responder(&mut conversa, &[resposta]);
        conversa.terminar();
        assert_eq!(
            conversa.falas[1].nao_conferem,
            ["prazo é de dez dias", "o prazo é de cem dias", "nada"]
        );
    }

    #[test]
    fn conversa_que_leu_pagina_nao_deixa_de_ter_lido() {
        let mut conversa = Conversa::default();
        conversa.perguntar("sem página", vec![]);
        assert!(!conversa.ja_leu_pagina);
        conversa.perguntar("com página", vec![pagina("x")]);
        conversa.perguntar("sem página de novo", vec![]);
        assert!(conversa.ja_leu_pagina);
        assert!(Conversa::do_zylos(&json!({ "messages": [] })).ja_leu_pagina);
    }

    #[test]
    fn o_historico_leva_as_ultimas_vinte_falas_e_comeca_pela_pessoa() {
        let mensagens: Vec<Value> = (0..25)
            .map(|i| json!({ "role": if i % 2 == 0 { "user" } else { "assistant" }, "content": format!("fala {i}") }))
            .collect();
        let mut conversa = Conversa::do_zylos(&json!({ "messages": mensagens }));
        conversa.aplicar(&json!({ "type": "TEXT_MESSAGE_START" }));
        let historico = conversa.historico();
        assert_eq!(historico.len(), 19);
        assert_eq!(
            historico[0],
            json!({ "papel": "usuario", "texto": "fala 6" })
        );
        assert_eq!(
            historico[18],
            json!({ "papel": "usuario", "texto": "fala 24" })
        );
    }

    #[test]
    fn erro_da_execucao_vira_frase_e_some_na_pergunta_seguinte() {
        let mut conversa = Conversa::default();
        conversa.aplicar(&json!({ "type": "RUN_ERROR", "message": "sem saldo" }));
        assert_eq!(conversa.erro.as_deref(), Some("sem saldo"));
        conversa.perguntar("de novo", vec![]);
        assert_eq!(conversa.erro, None);
    }
}
