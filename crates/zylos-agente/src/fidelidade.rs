//! Fidelidade da compactação (F39.24): quanto do conteúdo original sobreviveu ao resumo, com métricas no estilo do LLMLingua (variation_rate, matching_rate, alignment_gap), em Rust puro.

use serde::Serialize;
use std::collections::{BTreeSet, HashSet};

/// Limite padrão de variação aceitável. Folgado de propósito (revisão do Opus 5.5): um resumo
/// abstrativo bom usa conectivos e sinônimos que não estão no original.
pub const TETO_VARIACAO_PADRAO: f64 = 0.7;

/// Piso padrão de casamento aceitável.
pub const PISO_CASAMENTO_PADRAO: f64 = 0.1;

/// Palavras vazias em português e inglês usadas para filtrar palavras importantes.
const VAZIAS: &[&str] = &[
    "para", "como", "mais", "isso", "este", "esta", "that", "this", "have", "with", "from",
    "sobre", "entre", "depois", "antes", "quando", "onde", "porque", "desde", "ate", "cada",
    "muito", "todos", "todas", "alguns", "algumas", "nosso", "nossa", "seus", "suas", "eles",
    "elas", "nos", "vos", "eu", "tu", "ele", "ela", "voce", "nos", "also", "been", "were", "they",
    "them", "their", "what", "which", "there", "here", "then", "than", "into", "upon", "over",
    "under", "after", "before",
];

/// Tokeniza um texto em palavras minúsculas, separando por qualquer caractere não alfanumérico.
pub fn palavras(texto: &str) -> Vec<String> {
    let mut resultado = Vec::new();
    let mut atual = String::new();
    for c in texto.chars() {
        if c.is_alphanumeric() {
            for min in c.to_lowercase() {
                atual.push(min);
            }
        } else {
            if !atual.is_empty() {
                resultado.push(atual.clone());
                atual.clear();
            }
        }
    }
    if !atual.is_empty() {
        resultado.push(atual);
    }
    resultado
}

/// Métricas de fidelidade de um texto comprimido em relação ao original.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Fidelidade {
    pub variation_rate: f64,
    pub matching_rate: f64,
    pub alignment_gap: f64,
    pub palavras_original: usize,
    pub palavras_comprimido: usize,
}

fn eh_importante(palavra: &str) -> bool {
    if palavra.chars().any(|c| c.is_ascii_digit()) {
        return true;
    }
    if palavra.chars().count() >= 4 {
        for vazia in VAZIAS {
            if palavra == *vazia {
                return false;
            }
        }
        return true;
    }
    false
}

fn prefixo_comum_5(origem: &str, alvo: &str) -> bool {
    let mut iter_o = origem.chars();
    let mut iter_a = alvo.chars();
    for _ in 0..5 {
        match (iter_o.next(), iter_a.next()) {
            (Some(co), Some(ca)) => {
                if co != ca {
                    return false;
                }
            }
            _ => return false,
        }
    }
    true
}

/// Mede a fidelidade do texto comprimido em relação ao original.
pub fn medir(original: &str, comprimido: &str) -> Fidelidade {
    let pal_orig = palavras(original);
    let pal_comp = palavras(comprimido);

    let conjunto_orig: HashSet<&str> = pal_orig.iter().map(|s| s.as_str()).collect();
    let conjunto_comp: HashSet<&str> = pal_comp.iter().map(|s| s.as_str()).collect();

    // variation_rate: fração das palavras distintas do comprimido que não estão no original
    let variation_rate = if conjunto_comp.is_empty() {
        0.0
    } else {
        let inventadas = conjunto_comp
            .iter()
            .filter(|p| !conjunto_orig.contains(**p))
            .count();
        inventadas as f64 / conjunto_comp.len() as f64
    };

    // matching_rate: fração das palavras importantes distintas do original presentes no comprimido
    let importantes: BTreeSet<&str> = pal_orig
        .iter()
        .map(|s| s.as_str())
        .filter(|p| eh_importante(p))
        .collect();

    let matching_rate = if importantes.is_empty() {
        1.0
    } else {
        let casadas = importantes
            .iter()
            .filter(|p| conjunto_comp.contains(**p))
            .count();
        casadas as f64 / importantes.len() as f64
    };

    // matching_rate_janela: conta como casada se a palavra está no comprimido ou se um vizinho
    // imediato no original está no comprimido e compartilha prefixo de 5+ caracteres
    let matching_rate_janela = if importantes.is_empty() {
        1.0
    } else {
        // Posições de cada palavra no original: a janela olha todas as ocorrências.
        let mut posicoes: std::collections::HashMap<&str, Vec<usize>> =
            std::collections::HashMap::new();
        for (i, p) in pal_orig.iter().enumerate() {
            posicoes.entry(p.as_str()).or_default().push(i);
        }
        let mut casadas_janela = 0usize;
        for imp in &importantes {
            let flexao_no_comprimido = || conjunto_comp.iter().any(|cp| prefixo_comum_5(imp, cp));
            let achou = conjunto_comp.contains(*imp)
                || posicoes.get(*imp).is_some_and(|ocorrencias| {
                    ocorrencias.iter().any(|&i| {
                        let antes = i.checked_sub(1).and_then(|j| pal_orig.get(j));
                        [antes, pal_orig.get(i + 1)]
                            .into_iter()
                            .flatten()
                            .any(|v| conjunto_comp.contains(v.as_str()))
                    })
                }) && flexao_no_comprimido();
            if achou {
                casadas_janela += 1;
            }
        }
        casadas_janela as f64 / importantes.len() as f64
    };

    let alignment_gap = (matching_rate_janela - matching_rate).max(0.0);

    Fidelidade {
        variation_rate,
        matching_rate,
        alignment_gap,
        palavras_original: pal_orig.len(),
        palavras_comprimido: pal_comp.len(),
    }
}

/// Retorna verdadeiro se a fidelidade estiver fora dos limites aceitáveis.
pub fn perdeu_demais(f: &Fidelidade, teto_variacao: f64, piso_casamento: f64) -> bool {
    f.variation_rate > teto_variacao || f.matching_rate < piso_casamento
}

/// Lê os limites de variação e casamento das variáveis de ambiente, usando padrões se inválidos.
pub fn limites_do_ambiente(get: &dyn Fn(&str) -> Option<String>) -> (f64, f64) {
    let teto = get("ZYLOS_COMPACTAR_TETO_VARIACAO")
        .and_then(|v| v.parse::<f64>().ok())
        .filter(|v| (0.0..=1.0).contains(v))
        .unwrap_or(TETO_VARIACAO_PADRAO);

    let piso = get("ZYLOS_COMPACTAR_PISO_CASAMENTO")
        .and_then(|v| v.parse::<f64>().ok())
        .filter(|v| (0.0..=1.0).contains(v))
        .unwrap_or(PISO_CASAMENTO_PADRAO);

    (teto, piso)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn resumo_que_inventa_e_recusado_com_limites_padrao() {
        let original = "sistema distribuido com arquitetura baseada em eventos utiliza mensageria assincrona para processamento de dados em tempo real garantindo alta disponibilidade tolerancia falhas escalabilidade horizontal cluster nodos replicacao particionamento consistencia eventual";
        let (teto, piso) = limites_do_ambiente(&|_| None);
        // Resumo com 20 palavras inventadas: recusado.
        let resumo_ruim = "gato cachorro passarinho arvore rio montanha sol lua estrela nuvem chuva vento fogo terra mar oceano peixe flor pedra areia";
        assert!(perdeu_demais(&medir(original, resumo_ruim), teto, piso));
        // Resumo que copia 15 palavras importantes do original: aceito.
        let resumo_bom = "sistema distribuido arquitetura eventos mensageria assincrona processamento dados tempo real disponibilidade tolerancia falhas escalabilidade cluster";
        assert!(!perdeu_demais(&medir(original, resumo_bom), teto, piso));
    }

    #[test]
    fn comprimido_igual_original() {
        let texto = "compactação de contexto rápido";
        let f = medir(texto, texto);
        assert_eq!(f.variation_rate, 0.0);
        assert_eq!(f.matching_rate, 1.0);
        assert_eq!(f.alignment_gap, 0.0);
    }

    #[test]
    fn comprimido_vazio() {
        let f = medir("texto com palavras importantes aqui", "");
        assert_eq!(f.variation_rate, 0.0);
        assert_eq!(f.matching_rate, 0.0);
        assert!(perdeu_demais(
            &f,
            TETO_VARIACAO_PADRAO,
            PISO_CASAMENTO_PADRAO
        ));
    }

    #[test]
    fn resumo_inventa_palavras() {
        let original = "servidor rodando porta";
        let comprimido = "servidor rodando porta magico dragao";
        let f = medir(original, comprimido);
        assert!(f.variation_rate > 0.3);
    }

    #[test]
    fn resumo_mantem_numeros_e_nomes() {
        let original = "porta 8080 arquivo main.rs ativo";
        let comprimido = "porta 8080 arquivo main.rs";
        let f = medir(original, comprimido);
        assert!(f.matching_rate > 0.7);
        assert_eq!(f.variation_rate, 0.0);
    }

    #[test]
    fn propriedade_limites_fidelidade() {
        let mut estado: u64 = 123456789;
        for _ in 0..200 {
            estado = estado
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let tam_orig = ((estado >> 32) % 20) as usize + 1;
            estado = estado
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let tam_comp = ((estado >> 32) % 20) as usize;

            let base = ["alpha", "beta", "gama", "delta", "123", "teste", "xyz"];
            let mut orig = String::new();
            for i in 0..tam_orig {
                if i > 0 {
                    orig.push(' ');
                }
                estado = estado
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                orig.push_str(base[((estado >> 32) as usize) % base.len()]);
            }

            let mut comp = String::new();
            for i in 0..tam_comp {
                if i > 0 {
                    comp.push(' ');
                }
                estado = estado
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                comp.push_str(base[((estado >> 32) as usize) % base.len()]);
            }

            let f = medir(&orig, &comp);
            assert!(
                (0.0..=1.0).contains(&f.variation_rate),
                "variation_rate fora do intervalo"
            );
            assert!(
                (0.0..=1.0).contains(&f.matching_rate),
                "matching_rate fora do intervalo"
            );
            assert!(f.alignment_gap >= 0.0, "alignment_gap negativo");
            assert!(
                f.matching_rate + f.alignment_gap <= 1.0 + 1e-9,
                "matching + gap excede 1"
            );
        }
    }

    #[test]
    fn limites_ambiente_validos() {
        let get = |chave: &str| -> Option<String> {
            match chave {
                "ZYLOS_COMPACTAR_TETO_VARIACAO" => Some("0.5".to_string()),
                "ZYLOS_COMPACTAR_PISO_CASAMENTO" => Some("0.1".to_string()),
                _ => None,
            }
        };
        let (teto, piso) = limites_do_ambiente(&get);
        assert_eq!(teto, 0.5);
        assert_eq!(piso, 0.1);
    }

    #[test]
    fn limites_ambiente_invalidos() {
        let get = |chave: &str| -> Option<String> {
            match chave {
                "ZYLOS_COMPACTAR_TETO_VARIACAO" => Some("abc".to_string()),
                "ZYLOS_COMPACTAR_PISO_CASAMENTO" => Some("xyz".to_string()),
                _ => None,
            }
        };
        let (teto, piso) = limites_do_ambiente(&get);
        assert_eq!(teto, TETO_VARIACAO_PADRAO);
        assert_eq!(piso, PISO_CASAMENTO_PADRAO);
    }

    #[test]
    fn limites_ambiente_fora_da_faixa() {
        let get = |chave: &str| -> Option<String> {
            match chave {
                "ZYLOS_COMPACTAR_TETO_VARIACAO" => Some("1.5".to_string()),
                "ZYLOS_COMPACTAR_PISO_CASAMENTO" => Some("-0.1".to_string()),
                _ => None,
            }
        };
        let (teto, piso) = limites_do_ambiente(&get);
        assert_eq!(teto, TETO_VARIACAO_PADRAO);
        assert_eq!(piso, PISO_CASAMENTO_PADRAO);
    }
}
