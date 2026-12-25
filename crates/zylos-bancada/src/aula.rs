//! Item 84.1, parte 2: conferir a aula antes de ensinar.
//! Ideia de MakazhanAlpamys/Soup (Apache-2.0), item 84.1.

use std::collections::{HashMap, HashSet};

use serde_json::{Map, Value};

use crate::conversa_qwen4::{codificar, Esforco, Mensagem, Trecho};
use crate::estatistica::mcnemar_exato;

const INICIO: &str = "<|im_start|>";
const FIM: &str = "<|im_end|>";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motivo {
    SemFim,
    Cortado,
    PerguntaDaProva,
    PremiaTamanho,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Defeito {
    pub motivo: Motivo,
    pub linhas: Vec<usize>,
    pub explicacao: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Laudo {
    pub exemplos: usize,
    pub pares: usize,
    pub defeitos: Vec<Defeito>,
    pub avisos: Vec<String>,
}

impl Laudo {
    pub fn aprovado(&self) -> bool {
        self.defeitos.is_empty()
    }

    pub fn em_markdown(&self) -> String {
        let mut saida = String::new();
        saida.push_str(&format!(
            "# Laudo da aula\n\n- Exemplos: {}\n- Pares de preferência: {}\n",
            self.exemplos, self.pares
        ));
        if self.defeitos.is_empty() {
            saida.push_str("- Defeitos: nenhum\n");
        } else {
            saida.push_str(&format!("- Defeitos: {}\n", self.defeitos.len()));
            for defeito in &self.defeitos {
                saida.push_str(&format!(
                    "\n## {} ({} linha(s))\n\n{}\n",
                    nome_motivo(defeito.motivo),
                    defeito.linhas.len(),
                    defeito.explicacao
                ));
                for linha in defeito.linhas.iter().take(10) {
                    saida.push_str(&format!("- linha {linha}\n"));
                }
                if defeito.linhas.len() > 10 {
                    saida.push_str(&format!(
                        "- e mais {} linha(s)\n",
                        defeito.linhas.len() - 10
                    ));
                }
            }
        }
        if !self.avisos.is_empty() {
            saida.push_str("\n## Avisos\n\n");
            for aviso in &self.avisos {
                saida.push_str(&format!("- {aviso}\n"));
            }
        }
        saida.push_str(&format!(
            "\nConclusão: {}\n",
            if self.aprovado() {
                "aprovada"
            } else {
                "recusada"
            }
        ));
        saida
    }
}

fn nome_motivo(motivo: Motivo) -> &'static str {
    match motivo {
        Motivo::SemFim => "Resposta sem fim",
        Motivo::Cortado => "Exemplo cortado",
        Motivo::PerguntaDaProva => "Pergunta da prova",
        Motivo::PremiaTamanho => "Premia a resposta mais longa",
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aula {
    pub linha: usize,
    pub conteudo: Conteudo,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Conteudo {
    Conversa {
        mensagens: Vec<Mensagem>,
        ferramentas: Vec<serde_json::Value>,
        cortada: bool,
    },
    Texto(String),
    Preferencia {
        pergunta: Vec<Mensagem>,
        escolhida: String,
        rejeitada: String,
    },
}

/// Lê um lote em JSONL: conversas (`messages`), textos já montados (`text`) ou pares de
/// preferência (`prompt`, `chosen`, `rejected`).
pub fn ler_aulas(jsonl: &str) -> Result<Vec<Aula>, String> {
    let mut aulas = Vec::new();
    for (indice, texto) in jsonl.lines().enumerate() {
        if texto.trim().is_empty() {
            continue;
        }
        let linha = indice + 1;
        let conteudo = serde_json::from_str(texto)
            .map_err(|e| format!("JSON inválido: {e}"))
            .and_then(|objeto| interpretar(&objeto))
            .map_err(|e| format!("linha {linha}: {e}"))?;
        aulas.push(Aula { linha, conteudo });
    }
    Ok(aulas)
}

fn interpretar(objeto: &Map<String, Value>) -> Result<Conteudo, String> {
    if let Some(mensagens) = objeto.get("messages").or_else(|| objeto.get("mensagens")) {
        let ferramentas = match objeto.get("tools") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(lista)) => lista.clone(),
            Some(_) => return Err("tools deve ser uma lista".to_string()),
        };
        let motivo = objeto.get("finish_reason").and_then(Value::as_str);
        return Ok(Conteudo::Conversa {
            mensagens: ler_mensagens(mensagens)?,
            ferramentas,
            cortada: matches!(motivo, Some("length" | "max_tokens")),
        });
    }
    if let Some(texto) = objeto.get("text").and_then(Value::as_str) {
        return Ok(Conteudo::Texto(texto.to_string()));
    }
    match (
        objeto.get("prompt"),
        objeto.get("chosen"),
        objeto.get("rejected"),
    ) {
        (Some(pergunta), Some(escolhida), Some(rejeitada)) => Ok(Conteudo::Preferencia {
            pergunta: match pergunta {
                Value::String(texto) => vec![Mensagem::nova("user", texto)],
                lista => ler_mensagens(lista)?,
            },
            escolhida: ler_resposta(escolhida)?,
            rejeitada: ler_resposta(rejeitada)?,
        }),
        _ => Err("formato desconhecido (esperado messages, text ou prompt/chosen/rejected)".into()),
    }
}

fn ler_mensagens(valor: &Value) -> Result<Vec<Mensagem>, String> {
    serde_json::from_value(valor.clone()).map_err(|e| format!("mensagens inválidas: {e}"))
}

fn ler_resposta(valor: &Value) -> Result<String, String> {
    if let Value::String(texto) = valor {
        return Ok(texto.clone());
    }
    Ok(ler_mensagens(valor)?
        .into_iter()
        .filter(|m| m.role == "assistant")
        .filter_map(|m| m.content)
        .collect())
}

/// Conta os tokens de um trecho; quem chama decide o vocabulário.
pub type Contador<'a> = &'a dyn Fn(&Trecho) -> Result<usize, String>;

/// Confere o lote antes do treino. Tolerância zero para linha ruim: é só tirar ou consertar.
pub fn conferir(
    aulas: &[Aula],
    perguntas_da_prova: &[String],
    limite_tokens: usize,
    contar: Contador,
) -> Result<Laudo, String> {
    if aulas.is_empty() {
        return Err("nenhuma aula".to_string());
    }
    if perguntas_da_prova.is_empty() {
        return Err("prova vazia: sem ela não dá para saber se a aula entrega respostas".into());
    }
    if limite_tokens == 0 {
        return Err("o limite de tokens não pode ser zero".to_string());
    }

    let mut sem_fim = Vec::new();
    let mut cortadas = Vec::new();
    let mut da_prova = Vec::new();
    let mut exemplo_da_prova = None;
    let mut pares = Vec::new();
    let indice = IndiceDaProva::novo(perguntas_da_prova);

    for aula in aulas {
        let linha = aula.linha;
        let tamanho = |mensagens: &[Mensagem], ferramentas: &[Value]| {
            codificar(mensagens, ferramentas, Esforco::default())?
                .iter()
                .map(contar)
                .sum::<Result<usize, String>>()
        };
        let com_linha = |e: String| format!("linha {linha}: {e}");
        let (falta_fim, cortada, tokens, perguntas) = match &aula.conteudo {
            Conteudo::Conversa {
                mensagens,
                ferramentas,
                cortada,
            } => (
                conversa_sem_fim(mensagens),
                *cortada,
                tamanho(mensagens, ferramentas).map_err(com_linha)?,
                perguntas_das_mensagens(mensagens),
            ),
            Conteudo::Texto(texto) => {
                let trecho = Trecho {
                    texto: texto.clone(),
                    controle: true,
                    treina: true,
                };
                (
                    texto_sem_fim(texto),
                    false,
                    contar(&trecho).map_err(com_linha)?,
                    turnos(texto, "user").map(|(corpo, _)| corpo).collect(),
                )
            }
            Conteudo::Preferencia {
                pergunta,
                escolhida,
                rejeitada,
            } => {
                pares.push((linha, escolhida.chars().count(), rejeitada.chars().count()));
                let mut maior = 0;
                for resposta in [escolhida, rejeitada] {
                    let mut conversa = pergunta.clone();
                    conversa.push(Mensagem::nova("assistant", resposta));
                    maior = maior.max(tamanho(&conversa, &[]).map_err(com_linha)?);
                }
                (
                    escolhida.trim().is_empty() || rejeitada.trim().is_empty(),
                    false,
                    maior,
                    perguntas_das_mensagens(pergunta),
                )
            }
        };
        if falta_fim {
            sem_fim.push(linha);
        }
        if cortada || tokens > limite_tokens {
            cortadas.push(linha);
        }
        if let Some(numero) = perguntas.iter().find_map(|p| indice.procurar(p)) {
            da_prova.push(linha);
            exemplo_da_prova.get_or_insert((linha, numero));
        }
    }

    let mut defeitos = Vec::new();
    if !sem_fim.is_empty() {
        defeitos.push(Defeito {
            motivo: Motivo::SemFim,
            linhas: sem_fim,
            explicacao: "Falta a resposta ou a marca de onde ela termina; o modelo não aprenderia a parar de escrever.".to_string(),
        });
    }
    if !cortadas.is_empty() {
        defeitos.push(Defeito {
            motivo: Motivo::Cortado,
            linhas: cortadas,
            explicacao: format!("A resposta chegou cortada ou o exemplo passa de {limite_tokens} tokens e seria cortado no treino."),
        });
    }
    if let Some((linha, numero)) = exemplo_da_prova {
        defeitos.push(Defeito {
            motivo: Motivo::PerguntaDaProva,
            linhas: da_prova,
            explicacao: format!("O exemplo entrega uma pergunta da prova e a nota sairia inflada (linha {linha} repete a pergunta {numero})."),
        });
    }
    let mut avisos = Vec::new();
    defeitos.extend(julgar_premia_tamanho(&pares, &mut avisos));

    Ok(Laudo {
        exemplos: aulas.len(),
        pares: pares.len(),
        defeitos,
        avisos,
    })
}

fn conversa_sem_fim(mensagens: &[Mensagem]) -> bool {
    mensagens.last().is_none_or(|m| m.role != "assistant")
        || mensagens.iter().any(|m| {
            m.role == "assistant"
                && m.tool_calls.is_empty()
                && m.content.as_deref().unwrap_or("").trim().is_empty()
        })
}

/// Turnos de um papel num texto já montado: o corpo e se ele foi fechado.
fn turnos<'a>(texto: &'a str, papel: &'a str) -> impl Iterator<Item = (String, bool)> + 'a {
    texto.split(INICIO).skip(1).filter_map(move |turno| {
        let (cabeca, resto) = turno.split_once('\n').unwrap_or((turno, ""));
        if cabeca.trim() != papel {
            return None;
        }
        Some(match resto.split_once(FIM) {
            Some((corpo, _)) => (corpo.to_string(), true),
            None => (resto.to_string(), false),
        })
    })
}

fn texto_sem_fim(texto: &str) -> bool {
    let mut respostas = turnos(texto, "assistant").peekable();
    respostas.peek().is_none() || respostas.any(|(_, fechado)| !fechado)
}

pub(crate) fn perguntas_das_mensagens(mensagens: &[Mensagem]) -> Vec<String> {
    mensagens
        .iter()
        .filter(|m| m.role == "user")
        .filter_map(|m| m.content.clone())
        .collect()
}

/// Minúsculas, só letras e números.
pub(crate) fn palavras(texto: &str) -> Vec<String> {
    texto
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect()
}

/// Perguntas da prova, numeradas a partir de 1. As de 8 palavras ou mais também são achadas
/// quando 80% dos seus grupos de 3 palavras aparecem; nas curtas, mudar um número já é outra
/// pergunta, então só vale a cópia igual.
pub(crate) struct IndiceDaProva {
    iguais: HashMap<Vec<String>, usize>,
    grupos: HashMap<Vec<String>, Vec<usize>>,
    grupos_por_pergunta: HashMap<usize, usize>,
}

impl IndiceDaProva {
    pub(crate) fn novo(perguntas: &[String]) -> Self {
        let mut indice = IndiceDaProva {
            iguais: HashMap::new(),
            grupos: HashMap::new(),
            grupos_por_pergunta: HashMap::new(),
        };
        for (i, pergunta) in perguntas.iter().enumerate() {
            let numero = i + 1;
            let palavras = palavras(pergunta);
            if palavras.is_empty() {
                continue;
            }
            if palavras.len() >= 8 {
                let unicos: HashSet<&[String]> = palavras.windows(3).collect();
                indice.grupos_por_pergunta.insert(numero, unicos.len());
                for grupo in unicos {
                    indice
                        .grupos
                        .entry(grupo.to_vec())
                        .or_default()
                        .push(numero);
                }
            }
            indice.iguais.entry(palavras).or_insert(numero);
        }
        indice
    }

    pub(crate) fn procurar(&self, texto: &str) -> Option<usize> {
        let palavras = palavras(texto);
        if let Some(numero) = self.iguais.get(&palavras) {
            return Some(*numero);
        }
        let mut achados: HashMap<usize, usize> = HashMap::new();
        for grupo in palavras.windows(3).collect::<HashSet<_>>() {
            for numero in self.grupos.get(grupo).into_iter().flatten() {
                *achados.entry(*numero).or_default() += 1;
            }
        }
        achados
            .into_iter()
            .filter(|(numero, n)| {
                let total = self.grupos_por_pergunta.get(numero).copied().unwrap_or(0);
                *n as f64 >= 0.8 * total as f64
            })
            .map(|(numero, _)| numero)
            .min()
    }
}

fn julgar_premia_tamanho(
    pares: &[(usize, usize, usize)],
    avisos: &mut Vec<String>,
) -> Option<Defeito> {
    if pares.len() < 10 {
        if !pares.is_empty() {
            avisos.push(format!(
                "só {} pares de preferência: com menos de 10 não dá para medir se a resposta mais longa sempre ganha",
                pares.len()
            ));
        }
        return None;
    }
    let escolhidas: Vec<f64> = pares.iter().map(|p| p.1 as f64).collect();
    let rejeitadas: Vec<f64> = pares.iter().map(|p| p.2 as f64).collect();
    let media_escolhida = media(&escolhidas);
    let media_rejeitada = media(&rejeitadas);
    let mais_longas = pares.iter().filter(|p| p.1 > p.2).count();
    let mais_curtas = pares.iter().filter(|p| p.1 < p.2).count();
    let iguais = pares.len() - mais_longas - mais_curtas;
    let d = cohen_d(&escolhidas, &rejeitadas);
    let media_10_maior = media_escolhida >= media_rejeitada * 1.1;
    let condicao_d = d >= 0.8;
    let condicao_mcnemar = mais_longas as f64 >= 0.8 * pares.len() as f64
        && mcnemar_exato(mais_longas as u64, mais_curtas as u64) < 0.01;
    if media_10_maior && (condicao_d || condicao_mcnemar) {
        let linhas: Vec<usize> = pares.iter().filter(|p| p.1 > p.2).map(|p| p.0).collect();
        Some(Defeito {
            motivo: Motivo::PremiaTamanho,
            linhas,
            explicacao: format!(
                "escolhida em média {media_escolhida:.1} caracteres contra {media_rejeitada:.1} da \
                 rejeitada (d de Cohen {d:.2}, mais longas em {mais_longas} de {} pares, iguais em \
                 {iguais})",
                pares.len()
            ),
        })
    } else {
        None
    }
}

fn media(valores: &[f64]) -> f64 {
    if valores.is_empty() {
        return 0.0;
    }
    valores.iter().sum::<f64>() / valores.len() as f64
}

fn desvio_padrao_amostral(valores: &[f64]) -> f64 {
    if valores.len() < 2 {
        return 0.0;
    }
    let m = media(valores);
    let soma: f64 = valores.iter().map(|v| (v - m).powi(2)).sum();
    (soma / (valores.len() - 1) as f64).sqrt()
}

fn cohen_d(escolhidas: &[f64], rejeitadas: &[f64]) -> f64 {
    let n1 = escolhidas.len() as f64;
    let n2 = rejeitadas.len() as f64;
    let dp1 = desvio_padrao_amostral(escolhidas);
    let dp2 = desvio_padrao_amostral(rejeitadas);
    let denominador = ((n1 - 1.0) * dp1 * dp1 + (n2 - 1.0) * dp2 * dp2) / (n1 + n2 - 2.0);
    if denominador == 0.0 {
        if media(escolhidas) != media(rejeitadas) {
            return f64::INFINITY;
        }
        return 0.0;
    }
    (media(escolhidas) - media(rejeitadas)) / denominador.sqrt()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn contar_palavras(trecho: &Trecho) -> Result<usize, String> {
        Ok(trecho.texto.split_whitespace().count())
    }

    fn mensagem(role: &str, conteudo: &str) -> Mensagem {
        Mensagem::nova(role, conteudo)
    }

    fn conversa(mensagens: Vec<Mensagem>) -> Conteudo {
        Conteudo::Conversa {
            mensagens,
            ferramentas: Vec::new(),
            cortada: false,
        }
    }

    fn aula(linha: usize, conteudo: Conteudo) -> Aula {
        Aula { linha, conteudo }
    }

    fn prova() -> Vec<String> {
        vec![
            "Qual é a capital do Brasil?".to_string(),
            "Explique como funciona a fotossíntese em plantas verdes".to_string(),
        ]
    }

    #[test]
    fn ler_aulas_formato_mensagens_e_cortada() {
        let jsonl = r#"{"messages":[{"role":"user","content":"oi"},{"role":"assistant","content":"olá"}],"finish_reason":"length"}

{"mensagens":[{"role":"user","content":"oi"},{"role":"assistant","content":"olá"}],"finish_reason":"stop"}
"#;
        let aulas = ler_aulas(jsonl).unwrap();
        assert_eq!(aulas.len(), 2);
        assert_eq!(aulas[0].linha, 1);
        assert_eq!(aulas[1].linha, 3);
        match &aulas[0].conteudo {
            Conteudo::Conversa { cortada, .. } => assert!(*cortada),
            _ => panic!("esperava conversa"),
        }
        match &aulas[1].conteudo {
            Conteudo::Conversa { cortada, .. } => assert!(!*cortada),
            _ => panic!("esperava conversa"),
        }
    }

    #[test]
    fn ler_aulas_texto_e_preferencia() {
        let jsonl = r#"{"text":"<|im_start|>user\noi<|im_end|>\n<|im_start|>assistant\nolá<|im_end|>"}
{"prompt":"pergunta?","chosen":"resposta boa","rejected":"resposta ruim"}
{"prompt":[{"role":"user","content":"pergunta?"}],"chosen":[{"role":"assistant","content":"boa"}],"rejected":[{"role":"assistant","content":"ruim"}]}
"#;
        let aulas = ler_aulas(jsonl).unwrap();
        assert_eq!(aulas.len(), 3);
        assert!(matches!(aulas[0].conteudo, Conteudo::Texto(_)));
        match &aulas[1].conteudo {
            Conteudo::Preferencia {
                pergunta,
                escolhida,
                rejeitada,
            } => {
                assert_eq!(pergunta.len(), 1);
                assert_eq!(escolhida, "resposta boa");
                assert_eq!(rejeitada, "resposta ruim");
            }
            _ => panic!("esperava preferência"),
        }
        match &aulas[2].conteudo {
            Conteudo::Preferencia {
                escolhida,
                rejeitada,
                ..
            } => {
                assert_eq!(escolhida, "boa");
                assert_eq!(rejeitada, "ruim");
            }
            _ => panic!("esperava preferência"),
        }
    }

    #[test]
    fn ler_aulas_formato_desconhecido_tem_numero_da_linha() {
        let erro = ler_aulas("{\"foo\":1}").unwrap_err();
        assert!(erro.contains('1'), "{erro}");
    }

    #[test]
    fn sem_fim_conversa_sem_assistant() {
        let aulas = vec![aula(1, conversa(vec![mensagem("user", "oi")]))];
        let laudo = conferir(&aulas, &prova(), 100, &contar_palavras).unwrap();
        assert_eq!(laudo.defeitos.len(), 1);
        assert_eq!(laudo.defeitos[0].motivo, Motivo::SemFim);
        assert_eq!(laudo.defeitos[0].linhas, vec![1]);
        assert!(!laudo.aprovado());
    }

    #[test]
    fn sem_fim_resposta_sem_texto_nem_tool_calls() {
        let mut resposta = mensagem("assistant", "");
        resposta.content = None;
        let aulas = vec![aula(1, conversa(vec![mensagem("user", "oi"), resposta]))];
        let laudo = conferir(&aulas, &prova(), 100, &contar_palavras).unwrap();
        assert_eq!(laudo.defeitos.len(), 1);
        assert_eq!(laudo.defeitos[0].motivo, Motivo::SemFim);
    }

    #[test]
    fn sem_fim_texto_sem_im_end() {
        let aulas = vec![aula(
            1,
            Conteudo::Texto(
                "<|im_start|>user\npergunta<|im_end|>\n<|im_start|>assistant\nresposta sem fim"
                    .to_string(),
            ),
        )];
        let laudo = conferir(&aulas, &prova(), 100, &contar_palavras).unwrap();
        assert_eq!(laudo.defeitos.len(), 1);
        assert_eq!(laudo.defeitos[0].motivo, Motivo::SemFim);
    }

    #[test]
    fn sem_fim_texto_sem_assistant() {
        let aulas = vec![aula(
            1,
            Conteudo::Texto("<|im_start|>user\npergunta<|im_end|>".to_string()),
        )];
        let laudo = conferir(&aulas, &prova(), 100, &contar_palavras).unwrap();
        assert_eq!(laudo.defeitos.len(), 1);
        assert_eq!(laudo.defeitos[0].motivo, Motivo::SemFim);
    }

    #[test]
    fn sem_fim_preferencia_escolhida_vazia() {
        let aulas = vec![aula(
            1,
            Conteudo::Preferencia {
                pergunta: vec![mensagem("user", "pergunta")],
                escolhida: " ".to_string(),
                rejeitada: "resposta".to_string(),
            },
        )];
        let laudo = conferir(&aulas, &prova(), 100, &contar_palavras).unwrap();
        assert_eq!(laudo.defeitos.len(), 1);
        assert_eq!(laudo.defeitos[0].motivo, Motivo::SemFim);
    }

    #[test]
    fn cortado_por_finish_reason() {
        let aulas = vec![aula(
            1,
            Conteudo::Conversa {
                mensagens: vec![mensagem("user", "oi"), mensagem("assistant", "olá")],
                ferramentas: Vec::new(),
                cortada: true,
            },
        )];
        let laudo = conferir(&aulas, &prova(), 100, &contar_palavras).unwrap();
        assert_eq!(laudo.defeitos.len(), 1);
        assert_eq!(laudo.defeitos[0].motivo, Motivo::Cortado);
    }

    #[test]
    fn cortado_por_limite_de_tokens() {
        let aulas = vec![aula(
            1,
            Conteudo::Texto(
                "<|im_start|>user\npergunta<|im_end|>\n<|im_start|>assistant\nresposta<|im_end|>"
                    .to_string(),
            ),
        )];
        let laudo = conferir(&aulas, &prova(), 1, &contar_palavras).unwrap();
        assert_eq!(laudo.defeitos.len(), 1);
        assert_eq!(laudo.defeitos[0].motivo, Motivo::Cortado);
    }

    #[test]
    fn pergunta_da_prova_exata() {
        let aulas = vec![aula(
            1,
            conversa(vec![
                mensagem("user", "Qual é a capital do Brasil?"),
                mensagem("assistant", "Brasília."),
            ]),
        )];
        let laudo = conferir(&aulas, &prova(), 100, &contar_palavras).unwrap();
        assert_eq!(laudo.defeitos.len(), 1);
        assert_eq!(laudo.defeitos[0].motivo, Motivo::PerguntaDaProva);
        assert!(laudo.defeitos[0].explicacao.contains("linha 1"));
        assert!(laudo.defeitos[0].explicacao.contains("pergunta 1"));
    }

    #[test]
    fn pergunta_da_prova_colada_no_texto() {
        let aulas = vec![aula(
  1,
 Conteudo::Texto(
 "<|im_start|>user\nExplique como funciona a fotossíntese em plantas verdes, por favor, com calma<|im_end|>\n<|im_start|>assistant\nok<|im_end|>".to_string(),
 ),
 )];
        let laudo = conferir(&aulas, &prova(), 100, &contar_palavras).unwrap();
        assert_eq!(laudo.defeitos.len(), 1);
        assert_eq!(laudo.defeitos[0].motivo, Motivo::PerguntaDaProva);
    }

    #[test]
    fn pergunta_curta_parecida_com_numero_diferente_nao_acusada() {
        let aulas = vec![aula(
            1,
            conversa(vec![
                mensagem("user", "Qual é a capital do México?"),
                mensagem("assistant", "Cidade do México."),
            ]),
        )];
        let laudo = conferir(&aulas, &prova(), 100, &contar_palavras).unwrap();
        assert!(laudo.aprovado(), "{:?}", laudo.defeitos);
    }

    #[test]
    fn premia_tamanho_com_d_alto() {
        let mut aulas = Vec::new();
        for i in 1..=12 {
            aulas.push(aula(
                i,
                Conteudo::Preferencia {
                    pergunta: vec![mensagem("user", "pergunta")],
                    escolhida: "a".repeat(100),
                    rejeitada: "b".repeat(10),
                },
            ));
        }
        let laudo = conferir(&aulas, &prova(), 1000, &contar_palavras).unwrap();
        assert_eq!(laudo.defeitos.len(), 1);
        assert_eq!(laudo.defeitos[0].motivo, Motivo::PremiaTamanho);
        assert_eq!(laudo.defeitos[0].linhas.len(), 12);
    }

    #[test]
    fn premia_tamanho_constante_com_perguntas_de_tamanhos_diferentes() {
        let mut aulas = Vec::new();
        for i in 1..=12 {
            let base = 10 + (i * 37) % 200;
            aulas.push(aula(
                i,
                Conteudo::Preferencia {
                    pergunta: vec![mensagem("user", "pergunta")],
                    escolhida: "a".repeat(base + 20),
                    rejeitada: "b".repeat(base),
                },
            ));
        }
        let laudo = conferir(&aulas, &prova(), 1000, &contar_palavras).unwrap();
        assert_eq!(laudo.defeitos.len(), 1);
        assert_eq!(laudo.defeitos[0].motivo, Motivo::PremiaTamanho);
    }

    #[test]
    fn lote_bom_aprovado() {
        let mut aulas = Vec::new();
        aulas.push(aula(
            1,
            conversa(vec![
                mensagem("user", "como fazer pão?"),
                mensagem("assistant", "com farinha, água e fermento."),
            ]),
        ));
        aulas.push(aula(
  2,
 Conteudo::Texto(
 "<|im_start|>user\ncomo fazer pão?<|im_end|>\n<|im_start|>assistant\ncom farinha, água e fermento.<|im_end|>".to_string(),
  ),
 ));
        for i in 3..=14 {
            let escolhida = if i % 2 == 0 {
                "a".repeat(50)
            } else {
                "a".repeat(10)
            };
            let rejeitada = if i % 2 == 0 {
                "b".repeat(10)
            } else {
                "b".repeat(50)
            };
            aulas.push(aula(
                i,
                Conteudo::Preferencia {
                    pergunta: vec![mensagem("user", "pergunta")],
                    escolhida,
                    rejeitada,
                },
            ));
        }
        let laudo = conferir(&aulas, &prova(), 1000, &contar_palavras).unwrap();
        assert!(laudo.aprovado(), "{:?}", laudo.defeitos);
        assert_eq!(laudo.exemplos, 14);
        assert_eq!(laudo.pares, 12);
    }

    #[test]
    fn erros_de_entrada() {
        assert!(conferir(&[], &prova(), 100, &contar_palavras).is_err());
        let aulas = vec![aula(
            1,
            conversa(vec![mensagem("user", "oi"), mensagem("assistant", "olá")]),
        )];
        assert!(conferir(&aulas, &[], 100, &contar_palavras).is_err());
        assert!(conferir(&aulas, &prova(), 0, &contar_palavras).is_err());
    }

    #[test]
    fn markdown_tem_conclusao() {
        let aulas = vec![aula(1, conversa(vec![mensagem("user", "oi")]))];
        let laudo = conferir(&aulas, &prova(), 100, &contar_palavras).unwrap();
        let md = laudo.em_markdown();
        assert!(md.contains("recusada"), "{md}");
        assert!(md.contains("Resposta sem fim"), "{md}");
    }

    /// Um turno sem fim no meio não é salvo pelo fim do turno seguinte de outro papel.
    #[test]
    fn sem_fim_no_meio_do_texto() {
        let texto = "<|im_start|>assistant\num<|im_start|>user\noi<|im_end|>\n<|im_start|>assistant\ndois<|im_end|>";
        assert!(texto_sem_fim(texto));
    }

    /// Pergunta curta dentro de texto já montado, e a segunda longa atrás de uma curta no índice.
    #[test]
    fn pergunta_da_prova_no_texto_montado() {
        let texto = "<|im_start|>user\nQual é a capital do Brasil?<|im_end|>\n<|im_start|>assistant\nBrasília<|im_end|>";
        let laudo = conferir(
            &[aula(1, Conteudo::Texto(texto.into()))],
            &prova(),
            100,
            &contar_palavras,
        )
        .unwrap();
        assert_eq!(laudo.defeitos[0].motivo, Motivo::PerguntaDaProva);
        let indice = IndiceDaProva::novo(&prova());
        assert_eq!(
            indice.procurar("Explique como funciona a fotossíntese em plantas verdes, com calma"),
            Some(2)
        );
    }

    #[test]
    fn preferencia_conta_a_conversa_inteira() {
        let par = Conteudo::Preferencia {
            pergunta: vec![mensagem("user", "oi")],
            escolhida: "a b c".into(),
            rejeitada: "a b c d e f g h i j k l m n o p q r s t".into(),
        };
        let laudo = conferir(&[aula(1, par)], &prova(), 20, &contar_palavras).unwrap();
        assert_eq!(laudo.defeitos.len(), 1);
        assert_eq!(laudo.defeitos[0].motivo, Motivo::Cortado);
        assert_eq!(laudo.avisos.len(), 1);
    }

    /// Começo igual e assunto diferente não é a pergunta da prova.
    #[test]
    fn pergunta_longa_so_parecida_nao_acusada() {
        let indice = IndiceDaProva::novo(&prova());
        let outra = "Explique como funciona a fotossíntese artificial usada em painéis solares";
        assert_eq!(indice.procurar(outra), None);
    }
}
