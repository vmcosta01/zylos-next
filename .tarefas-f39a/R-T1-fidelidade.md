Você é revisor de código Rust do projeto zylos-next (agente de IA em Rust). Um OUTRO modelo escreveu o arquivo abaixo a partir da especificação abaixo. Revise em duas etapas, nesta ordem:

1. Conformidade com a especificação: liste cada requisito da especificação e diga se o código cumpre (SIM/NÃO/PARCIAL), citando a função. Requisito faltando ou diferente é problema.
2. Qualidade: bugs (off-by-one, pânico possível, overflow, fatias de string em byte que não é limite de char, laços infinitos, divisão por zero), testes que não testam o que dizem, código que não compila com rustc estável ou que falha no `cargo clippy -- -D warnings`, desempenho ruim óbvio.

Formato da resposta:
- Primeira linha exatamente: `VEREDITO: APROVADO` ou `VEREDITO: CORRIGIR`.
- Depois a lista de conformidade (curta).
- Depois os problemas, numerados, cada um com: gravidade (alta/média/baixa), onde (função), o que está errado, e a correção exata (trecho de código substituto).
Não reescreva o arquivo inteiro. Não invente problemas: se estiver bom, aprove.

## Especificação
# Tarefa T1 (F39.24): arquivo `crates/zylos-agente/src/fidelidade.rs`

Contexto: o agente compacta o contexto (resume resultados de ferramentas antigos com um modelo barato). Hoje ninguém mede quanto do conteúdo sobreviveu. Este módulo mede, em Rust puro, a fidelidade de um texto comprimido (o resumo) em relação ao original, inspirado nas métricas do LLMLingua (variation_rate, matching_rate, alignment_gap).

Dependências permitidas: serde (derive Serialize). Nenhuma outra.

Especificação:
- `pub fn palavras(texto: &str) -> Vec<String>`: tokenização simples: minúsculas, separa por qualquer caractere que não seja alfanumérico (Unicode, `char::is_alphanumeric`), mantém números (ex.: "3.14" vira "3" e "14"), descarta vazios.
- `#[derive(Debug, Clone, Copy, PartialEq, Serialize)] pub struct Fidelidade { pub variation_rate: f64, pub matching_rate: f64, pub alignment_gap: f64, pub palavras_original: usize, pub palavras_comprimido: usize }`
- `pub fn medir(original: &str, comprimido: &str) -> Fidelidade` com:
  - `variation_rate` = fração das palavras DISTINTAS do comprimido que NÃO aparecem no original (palavras inventadas). 0.0 se o comprimido for vazio.
  - `matching_rate` = fração das palavras distintas "importantes" do original que aparecem no comprimido. Importantes = palavras com algum dígito, OU com 4+ caracteres que não estejam numa pequena lista de palavras vazias em português e inglês (defina `const VAZIAS: &[&str]` com ~40 palavras: "para","como","mais","isso","este","esta","que","with","from","that","this","have" etc. — só as com 4+ letras importam). 1.0 se o original não tiver palavras importantes.
  - `alignment_gap` = matching_rate_janela - matching_rate, onde matching_rate_janela conta como casada uma palavra importante do original se ela aparece no comprimido OU se algum dos seus vizinhos imediatos (janela bidirecional de 1 posição no original) aparece no comprimido e a palavra tem prefixo comum de 5+ caracteres com alguma palavra do comprimido (pega flexões: "compactação"/"compactar"). Sempre >= 0.
- `pub fn perdeu_demais(f: &Fidelidade, teto_variacao: f64, piso_casamento: f64) -> bool`: true se `variation_rate > teto_variacao` ou `matching_rate < piso_casamento`.
- Constantes públicas: `TETO_VARIACAO_PADRAO: f64 = 0.35`, `PISO_CASAMENTO_PADRAO: f64 = 0.25`.
- `pub fn limites_do_ambiente(get: &dyn Fn(&str) -> Option<String>) -> (f64, f64)`: lê `ZYLOS_COMPACTAR_TETO_VARIACAO` e `ZYLOS_COMPACTAR_PISO_CASAMENTO` (f64 em 0..=1; inválido ou fora da faixa = padrão).
- Tudo determinístico (use BTreeSet/HashSet; nada de aleatório). Arredonde nada: devolva os f64 crus.

Critério de aceite (testes):
- comprimido == original → variation 0, matching 1.
- comprimido vazio → variation 0, matching 0 (quando há importantes), perdeu_demais true.
- resumo que inventa palavras novas tem variation alto.
- resumo que mantém números e nomes ("porta 8080", "arquivo main.rs") tem matching alto.
- propriedade (sem proptest; faça um laço com ~200 casos gerados por um LCG simples dentro do teste): 0 <= variation <= 1, 0 <= matching <= 1, alignment_gap >= 0, matching + alignment_gap <= 1 + 1e-9.
- limites_do_ambiente: valor válido, inválido, fora da faixa.

## Resultado dos testes
Resultado de `cargo test` neste arquivo (compilou após restaurar 5 linhas perdidas no transporte):
- T3 estimador: FALHOU `erro_sai_depois_de_sem_erro` (panicked: "sem erro deve ser removido antes", estimador.rs:309). Demais testes passaram.
- T2 minificar: FALHOU `idempotencia_tres_textos`: entrada "  ola   mundo  \n\n\n\n  teste  " nível Alto: 1ª passada " ola mundo\n teste", 2ª passada "ola mundo\nteste" (não é idempotente).
- T1 e T4: todos os testes passaram.

## Arquivo crates/zylos-agente/src/fidelidade.rs
```rust
use serde::Serialize;
use std::collections::{BTreeSet, HashSet};

/// Limite padrão de variação aceitável.
pub const TETO_VARIACAO_PADRAO: f64 = 0.35;

/// Piso padrão de casamento aceitável.
pub const PISO_CASAMENTO_PADRAO: f64 = 0.25;

/// Palavras vazias em português e inglês usadas para filtrar palavras importantes.
const VAZIAS: &[&str] = &[
    "para", "como", "mais", "isso", "este", "esta", "that", "this", "have", "with", "from",
    "sobre", "entre", "depois", "antes", "quando", "onde", "porque", "desde", "ate", "cada",
    "muito", "todos", "todas", "alguns", "algumas", "nosso", "nossa", "seus", "suas", "eles",
    "elas", "nos", "vos", "eu", "tu", "ele", "ela", "voce", "nos", "also", "been", "were",
    "they", "them", "their", "what", "which", "there", "here", "then", "than", "into", "upon",
    "over", "under", "after", "before",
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
        let mut casadas_janela = 0usize;
        for imp in &importantes {
            let mut achou = conjunto_comp.contains(*imp);
            if !achou {
                for (i, p) in pal_orig.iter().enumerate() {
                    if p.as_str() == *imp {
                        let vizinhos = [
                            if i > 0 { Some(&pal_orig[i - 1]) } else { None },
                            pal_orig.get(i + 1),
                        ];
                        for vizinho in vizinhos.into_iter().flatten() {
                            if conjunto_comp.contains(vizinho.as_str())
                                && prefixo_comum_5(imp, vizinho.as_str())
                            {
                                achou = true;
                                break;
                            }
                        }
                        if achou {
                            break;
                        }
                    }
                }
            }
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
```
