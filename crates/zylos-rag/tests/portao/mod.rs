//! Portão da avaliação da busca (F22.6): valida fixtures, mede linhas de base
//! e confere limiares gravados em `evals/rag/limiares.json`.
//! Funções puras, dependências: std, serde, serde_json.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Uma linha de `evals/rag/perguntas.jsonl`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pergunta {
    pub id: u64,
    pub pergunta: String,
    pub documento: String,
    pub trecho: String,
}

/// Limiares gravados no conjunto: `evals/rag/limiares.json`, ex.
/// {"hash-512": {"acerto_5": 0.535, "mrr_10": 0.382, "mrr_doc": 0.57}, "linha_de_base_palavras": {"mrr_doc": 0.57}, "tolerancia": 0.01}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Limiares {
    /// Chave: nome do modelo (ex.: "hash-512"). Valor: métrica -> limiar.
    #[serde(flatten)]
    pub por_modelo: BTreeMap<String, BTreeMap<String, f64>>,
    pub tolerancia: f64,
}

/// Nome da linha de base lexical em `limiares.json`.
pub const LINHA_DE_BASE: &str = "linha_de_base_palavras";

/// Lê o conteúdo de `limiares.json`.
pub fn ler_limiares(texto_json: &str) -> Result<Limiares, String> {
    serde_json::from_str(texto_json).map_err(|e| format!("limiares.json inválido: {e}"))
}

/// Tira acento de uma letra (tabela simples, só o que aparece em português).
fn sem_acento(c: char) -> char {
    match c {
        'á' | 'à' | 'ã' | 'â' | 'ä' => 'a',
        'é' | 'ê' | 'ë' => 'e',
        'í' | 'ï' => 'i',
        'ó' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ü' => 'u',
        'ç' => 'c',
        'Á' | 'À' | 'Ã' | 'Â' | 'Ä' => 'A',
        'É' | 'Ê' | 'Ë' => 'E',
        'Í' | 'Ï' => 'I',
        'Ó' | 'Ô' | 'Õ' | 'Ö' => 'O',
        'Ú' | 'Ü' => 'U',
        'Ç' => 'C',
        outro => outro,
    }
}

/// Palavras da pergunta com 4+ letras, minúsculas, sem acento, sem pontuação.
fn palavras_pergunta(p: &Pergunta) -> Vec<String> {
    p.pergunta
        .chars()
        .map(|c| {
            let c = sem_acento(c).to_ascii_lowercase();
            if c.is_alphanumeric() {
                c
            } else {
                ' '
            }
        })
        .collect::<String>()
        .split_whitespace()
        .map(|s| s.to_string())
        .filter(|s| s.chars().count() >= 4)
        .collect()
}

/// Quebra um texto em palavras minúsculas, sem acento (uma vez por documento).
fn tokenizar(texto: &str) -> Vec<String> {
    texto
        .chars()
        .map(|c| {
            let c = sem_acento(c).to_ascii_lowercase();
            if c.is_alphanumeric() {
                c
            } else {
                ' '
            }
        })
        .collect::<String>()
        .split_whitespace()
        .map(|s| s.to_string())
        .collect()
}

/// Confere as fixtures: id repetido, documento que não existe no corpus,
/// trecho que não aparece EXATAMENTE uma vez no documento. Devolve TODOS os
/// problemas, um por linha.
pub fn validar_fixtures(perguntas: &[Pergunta], corpus: &[(String, String)]) -> Vec<String> {
    let mut problemas = Vec::new();
    let mut ids_vistos = std::collections::HashSet::new();
    for p in perguntas {
        if !ids_vistos.insert(p.id) {
            problemas.push(format!("pergunta {}: id repetido", p.id));
        }
        let doc = corpus.iter().find(|(nome, _)| *nome == p.documento);
        match doc {
            None => problemas.push(format!(
                "pergunta {}: o documento {} não existe no corpus",
                p.id, p.documento
            )),
            Some((_, texto)) => {
                let vezes = texto.matches(&p.trecho).count();
                if vezes != 1 {
                    if vezes == 0 {
                        problemas.push(format!(
                            "pergunta {}: o trecho não aparece em {}",
                            p.id, p.documento
                        ));
                    } else {
                        problemas.push(format!(
                            "pergunta {}: o trecho aparece {} vezes em {} (era para ser 1)",
                            p.id, vezes, p.documento
                        ));
                    }
                }
            }
        }
    }
    problemas
}

/// Linha de base lexical (como `rg -nw`): pontua cada documento pela soma das
/// ocorrências de palavras inteiras (4+ letras, minúsculas, sem acento) da
/// pergunta; ordena por pontuação (empate: nome) e devolve a posição do
/// documento esperado (0 = primeiro). Sem palavras úteis: `usize::MAX`.
pub fn posicao_linha_de_base(p: &Pergunta, corpus: &[(String, String)]) -> usize {
    let palavras = palavras_pergunta(p);
    if palavras.is_empty() {
        return usize::MAX;
    }
    // Pré-tokeniza cada documento uma vez por chamada (não por palavra).
    let pontuados: Vec<(f64, &String)> = corpus
        .iter()
        .map(|(nome, texto)| {
            let tokens = tokenizar(texto);
            let pontos: usize = palavras
                .iter()
                .map(|w| tokens.iter().filter(|t| *t == w).count())
                .sum();
            (pontos as f64, nome)
        })
        .collect();
    // Maior pontuação primeiro; empate: nome do arquivo em ordem crescente.
    let mut ordenados = pontuados;
    ordenados.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.1.cmp(b.1))
    });
    ordenados
        .iter()
        .position(|(_, nome)| *nome == &p.documento)
        .unwrap_or(ordenados.len())
}

/// Tira repetidos de uma lista de documentos mantendo a ordem da primeira aparição.
/// Clona cada documento no máximo uma vez (só quando entra na saída).
pub fn documentos_distintos(docs: &[String]) -> Vec<String> {
    let mut vistos = std::collections::HashSet::new();
    let mut fora = Vec::new();
    for d in docs {
        if vistos.insert(d.as_str()) {
            fora.push(d.clone());
        }
    }
    fora
}

/// MRR por documento: média de 1/(posição+1); posição ausente (None ou
/// `usize::MAX`) não pontua.
pub fn mrr_documento(posicoes: &[Option<usize>]) -> f64 {
    if posicoes.is_empty() {
        return 0.0;
    }
    let soma: f64 = posicoes
        .iter()
        .map(|p| match p {
            Some(usize::MAX) | None => 0.0,
            Some(i) => 1.0 / (*i as f64 + 1.0),
        })
        .sum();
    soma / posicoes.len() as f64
}

/// O portão: para cada métrica gravada do modelo, medido < limiar - tolerancia
/// é falha. Modelo sem limiar gravado também é falha. Medida sem limiar gravado
/// gera um aviso no stderr (não é falha). Medida NaN ou infinita é falha.
pub fn conferir(modelo: &str, medidas: &BTreeMap<String, f64>, l: &Limiares) -> Vec<String> {
    let Some(limiares_do_modelo) = l.por_modelo.get(modelo) else {
        return vec![format!(
            "sem limiar gravado para {modelo}: rode com ZYLOS_GRAVAR_LIMIARES=1"
        )];
    };
    let mut falhas = Vec::new();
    for (metrica, limiar) in limiares_do_modelo {
        match medidas.get(metrica) {
            None => falhas.push(format!("{modelo}: falta a medida {metrica}")),
            Some(&medido) => {
                if !medido.is_finite() {
                    falhas.push(format!(
                        "{modelo}: {metrica} não é um número finito ({medido}); limiar gravado {:.3}",
                        limiar
                    ));
                } else if medido < limiar - l.tolerancia {
                    falhas.push(format!(
                        "{modelo}: {metrica} caiu para {:.3} (limiar gravado {:.3})",
                        medido, limiar
                    ));
                }
            }
        }
    }
    // Aviso (não falha): medida que não tem limiar gravado.
    for metrica in medidas.keys() {
        if !limiares_do_modelo.contains_key(metrica) {
            eprintln!(
                "aviso: sem limiar gravado para {modelo}/{metrica}; rode com ZYLOS_GRAVAR_LIMIARES=1"
            );
        }
    }
    falhas
}

/// Arredonda PARA BAIXO em 3 casas.
fn arredonda_baixo(x: f64) -> f64 {
    (x * 1000.0).floor() / 1000.0
}

/// Novo conteúdo de limiares.json com as medidas atuais deste modelo
/// (arredondadas para baixo em 3 casas), mantendo os outros modelos.
pub fn gravar(modelo: &str, medidas: &BTreeMap<String, f64>, l: &Limiares) -> String {
    let mut novo = l.clone();
    let do_modelo: BTreeMap<String, f64> = medidas
        .iter()
        .map(|(k, v)| (k.clone(), arredonda_baixo(*v)))
        .collect();
    novo.por_modelo.insert(modelo.to_string(), do_modelo);
    serde_json::to_string_pretty(&novo).unwrap_or_else(|e| {
        // Não deve acontecer: só números e strings. Se acontecer, devolve algo visível.
        format!("{{\"erro\": \"{e}\"}}")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pergunta(id: u64, pergunta: &str, documento: &str, trecho: &str) -> Pergunta {
        Pergunta {
            id,
            pergunta: pergunta.to_string(),
            documento: documento.to_string(),
            trecho: trecho.to_string(),
        }
    }

    #[test]
    fn validar_fixtures_acha_tres_problemas_de_uma_vez() {
        let corpus = vec![("a.md".to_string(), "o gato dorme muito hoje".to_string())];
        let perguntas = vec![
            pergunta(1, "quem dorme?", "a.md", "o gato dorme"), // ok
            pergunta(1, "repetida", "a.md", "o gato dorme"),    // id repetido
            pergunta(2, "qual?", "nao-existe.md", "x"),         // documento inexistente
            pergunta(3, "onde?", "a.md", "o cachorro late"),    // trecho ausente
        ];
        let problemas = validar_fixtures(&perguntas, &corpus);
        assert_eq!(problemas.len(), 3, "problemas: {problemas:?}");
        assert!(problemas.iter().any(|s| s.contains("id repetido")));
        assert!(problemas.iter().any(|s| s.contains("não existe no corpus")));
        assert!(problemas
            .iter()
            .any(|s| s.contains("o trecho não aparece em a.md")));
    }

    #[test]
    fn conferir_falha_abaixo_e_passa_na_tolerancia() {
        let mut por_modelo = BTreeMap::new();
        por_modelo.insert("mrr_10".to_string(), 0.370);
        let l = Limiares {
            por_modelo: {
                let mut m = BTreeMap::new();
                m.insert("hash-512".to_string(), por_modelo);
                m
            },
            tolerancia: 0.01,
        };

        let mut bom = BTreeMap::new();
        bom.insert("mrr_10".to_string(), 0.361); // dentro da tolerância
        assert!(conferir("hash-512", &bom, &l).is_empty());

        let mut ruim = BTreeMap::new();
        ruim.insert("mrr_10".to_string(), 0.351); // abaixo de 0.370 - 0.01
        let falhas = conferir("hash-512", &ruim, &l);
        assert_eq!(
            falhas,
            vec!["hash-512: mrr_10 caiu para 0.351 (limiar gravado 0.370)".to_string()]
        );

        let desconhecido = BTreeMap::new();
        let falhas = conferir("novo-modelo", &desconhecido, &l);
        assert!(falhas[0].contains("sem limiar gravado para novo-modelo"));
    }

    #[test]
    fn gravar_arredonda_para_baixo_e_preserva_outro_modelo() {
        let mut hash = BTreeMap::new();
        hash.insert("mrr_10".to_string(), 0.4);
        let mut outro = BTreeMap::new();
        outro.insert("mrr_doc".to_string(), 0.9);
        let mut por_modelo = BTreeMap::new();
        por_modelo.insert("outro-modelo".to_string(), outro);
        let l = Limiares {
            por_modelo,
            tolerancia: 0.01,
        };

        let mut medidas = BTreeMap::new();
        medidas.insert("mrr_10".to_string(), 0.123456); // vira 0.123
        let json = gravar("hash-512", &medidas, &l);
        assert!(json.contains("\"mrr_10\": 0.123"), "json: {json}");
        assert!(json.contains("outro-modelo"), "json: {json}");
        let de_volta = ler_limiares(&json).unwrap();
        assert_eq!(de_volta.por_modelo["hash-512"]["mrr_10"], 0.123);
        assert_eq!(de_volta.por_modelo["outro-modelo"]["mrr_doc"], 0.9);
    }

    #[test]
    fn linha_de_base_acha_o_documento_certo() {
        let corpus = vec![
            (
                "culinaria.md".to_string(),
                "receita de bolo: misture farinha, ovos e açúcar. o forno deve estar quente."
                    .to_string(),
            ),
            (
                "jardinagem.md".to_string(),
                "para plantar tomate, cave bem a terra e regue o canteiro todos os dias."
                    .to_string(),
            ),
            (
                "astronomia.md".to_string(),
                "jupiter é o maior planeta do sistema solar e tem muitas luas orbitando."
                    .to_string(),
            ),
        ];
        let p = pergunta(
            1,
            "como plantar tomate no canteiro?",
            "jardinagem.md",
            "cave bem a terra",
        );
        assert_eq!(posicao_linha_de_base(&p, &corpus), 0);

        let p_errada = pergunta(2, "como plantar tomate no canteiro?", "culinaria.md", "x");
        assert_ne!(posicao_linha_de_base(&p_errada, &corpus), 0);
    }

    #[test]
    fn mrr_documento_media_correta() {
        let pos = vec![Some(0), Some(1), None];
        let esperado = (1.0 / 1.0 + 1.0 / 2.0) / 3.0;
        assert!((mrr_documento(&pos) - esperado).abs() < 1e-12);
        assert_eq!(mrr_documento(&[]), 0.0);
    }

    #[test]
    fn documentos_distintos_mantem_primeira_aparicao() {
        let docs = vec!["a.md".to_string(), "b.md".to_string(), "a.md".to_string()];
        assert_eq!(
            documentos_distintos(&docs),
            vec!["a.md".to_string(), "b.md".to_string()]
        );
    }

    // Testes novos, um por achado corrigido.

    #[test]
    fn achado_1_pergunta_sem_palavras_uteis_nao_encontra_e_mrr_zera() {
        let corpus = vec![
            ("a.md".to_string(), "texto de exemplo aqui".to_string()),
            ("b.md".to_string(), "outro texto de exemplo".to_string()),
        ];
        let p = pergunta(1, "o que?", "b.md", "x");
        assert_eq!(posicao_linha_de_base(&p, &corpus), usize::MAX);
        // `usize::MAX` não pontua no MRR por documento.
        let mrr = mrr_documento(&[Some(usize::MAX), Some(0)]);
        assert!((mrr - 0.5).abs() < 1e-12);
    }

    #[test]
    fn achado_2_corpus_pre_tokenizado_uma_vez_por_chamada() {
        // Resultado idêntico ao comportamento antigo: contagem de palavras
        // inteiras por documento, com pontuação e acento tratados igual.
        let corpus = vec![
            (
                "a.md".to_string(),
                "tomate, tomate e TOMATES; regue o tomate!".to_string(),
            ),
            ("b.md".to_string(), "batata frita".to_string()),
        ];
        let p = pergunta(1, "como plantar tomate?", "a.md", "x");
        assert_eq!(posicao_linha_de_base(&p, &corpus), 0);
        let p_errada = pergunta(2, "como plantar tomate?", "b.md", "x");
        assert_eq!(posicao_linha_de_base(&p_errada, &corpus), 1);
    }

    #[test]
    fn achado_3_medida_nao_finita_falha() {
        let mut por_modelo = BTreeMap::new();
        por_modelo.insert("mrr_10".to_string(), 0.370);
        let l = Limiares {
            por_modelo: {
                let mut m = BTreeMap::new();
                m.insert("hash-512".to_string(), por_modelo);
                m
            },
            tolerancia: 0.01,
        };
        let mut nan = BTreeMap::new();
        nan.insert("mrr_10".to_string(), f64::NAN);
        let falhas = conferir("hash-512", &nan, &l);
        assert_eq!(falhas.len(), 1);
        assert!(falhas[0].contains("não é um número finito"));

        let mut inf = BTreeMap::new();
        inf.insert("mrr_10".to_string(), f64::INFINITY);
        let falhas = conferir("hash-512", &inf, &l);
        assert_eq!(falhas.len(), 1);
        assert!(falhas[0].contains("não é um número finito"));
    }

    #[test]
    fn achado_4_medida_sem_limiar_gravado_so_avisa_nao_falha() {
        let mut por_modelo = BTreeMap::new();
        por_modelo.insert("mrr_10".to_string(), 0.370);
        let l = Limiares {
            por_modelo: {
                let mut m = BTreeMap::new();
                m.insert("hash-512".to_string(), por_modelo);
                m
            },
            tolerancia: 0.01,
        };
        let mut medidas = BTreeMap::new();
        medidas.insert("mrr_10".to_string(), 0.400); // ok
        medidas.insert("acerto_5".to_string(), 0.100); // sem limiar gravado: só aviso
        let falhas = conferir("hash-512", &medidas, &l);
        assert!(falhas.is_empty(), "falhas: {falhas:?}");
    }

    #[test]
    fn achado_5_documentos_distintos_nao_clona_repetidos() {
        // Igual comportamento, mas cada documento é clonado só quando entra na saída.
        let docs = vec![
            "x.md".to_string(),
            "y.md".to_string(),
            "x.md".to_string(),
            "x.md".to_string(),
            "z.md".to_string(),
        ];
        let fora = documentos_distintos(&docs);
        assert_eq!(
            fora,
            vec!["x.md".to_string(), "y.md".to_string(), "z.md".to_string()]
        );
        assert_eq!(fora.len(), 3);
    }

    #[test]
    fn achado_6_exemplo_do_comentario_e_coerente_com_gravar() {
        // O exemplo do doc de `Limiares` tem de ser um JSON válido e os valores
        // citados (0.535 / 0.382 / 0.57) batem ao gravar e reler.
        let json = r#"{"hash-512": {"acerto_5": 0.535, "mrr_10": 0.382, "mrr_doc": 0.57}, "linha_de_base_palavras": {"mrr_doc": 0.57}, "tolerancia": 0.01}"#;
        let l = ler_limiares(json).unwrap();
        assert_eq!(l.por_modelo["hash-512"]["acerto_5"], 0.535);
        assert_eq!(l.por_modelo["hash-512"]["mrr_10"], 0.382);
        assert_eq!(l.por_modelo["hash-512"]["mrr_doc"], 0.57);
        assert_eq!(l.por_modelo[LINHA_DE_BASE]["mrr_doc"], 0.57);
    }
}
