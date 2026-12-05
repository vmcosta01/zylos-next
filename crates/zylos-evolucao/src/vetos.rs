//! Vetos: funções puras para comparar ideias e detectar recusas repetidas.
//!
//! `LIMIAR_VETO` = 0.5. A semelhança é o maior valor entre:
//! - Jaccard dos conjuntos de radicais: |A∩B| / |A∪B|
//! - Sobreposição: |A∩B| / min(|A|,|B|)
//!
//! A sobreposição ajuda quando uma proposta é curta e outra longa (a
//! Jaccard sozinha pune demais o tamanho diferente). Nos testes os 10 pares
//! de paráfrase passam e 10 pares de ideias diferentes ficam abaixo do
//! limiar.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Limiar de semelhança para considerar uma ideia já recusada.
pub const LIMIAR_VETO: f64 = 0.5;

/// Um veto feito na conversa (fora do fluxo de propostas).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Veto {
    pub id: String,
    pub texto: String,
    pub quem: String,
    pub quando: DateTime<Utc>,
}

/// Palavras vazias descartadas na normalização.
const PALAVRAS_VAZIAS: &[&str] = &[
    // português
    "de", "da", "do", "das", "dos", "para", "por", "com", "que", "uma", "uns", "the", "and", "para",
    "que", "uma", "sem", "que", "porque", "como", "mais", "muito", "menos", "tambem", "sobre",
    "entre", "quando", "onde", "aqui", "isso", "esse", "essa", "este", "esta", "nao", "sim", "seu",
    "sua", "seus", "suas", "pelo", "pela", "pelos", "pelas", "ate", "apos", // inglês
    "the", "and", "for", "with", "that", "this", "from", "into", "are", "was", "has", "have",
];

/// Sinônimos do vocabulário das propostas da evolução: cada radical (5 primeiras letras, sem
/// acento) vira o conceito da direita. É o que deixa "remover o plugin" e "desinstalar o
/// plugin" serem a mesma ideia sem chamar modelo. Lista curta de propósito: o que não estiver
/// aqui compara pelo radical.
const SINONIMOS: &[(&str, &str)] = &[
    ("arqui", "#arquivar"),
    ("apaga", "#remover"),
    ("exclu", "#remover"),
    ("remov", "#remover"),
    ("delet", "#remover"),
    ("desin", "#remover"),
    ("elimi", "#remover"),
    ("tirar", "#remover"),
    ("insta", "#adicionar"),
    ("adici", "#adicionar"),
    ("inclu", "#adicionar"),
    ("acres", "#adicionar"),
    ("aumen", "#aumentar"),
    ("eleva", "#aumentar"),
    ("subir", "#aumentar"),
    ("ampli", "#aumentar"),
    ("reduz", "#reduzir"),
    ("dimin", "#reduzir"),
    ("baixa", "#reduzir"),
    ("mudar", "#mudar"),
    ("alter", "#mudar"),
    ("troca", "#mudar"),
    ("deixa", "#mudar"),
    ("renom", "#mudar #nome"),
    ("nome", "#nome"),
    ("criar", "#criar"),
    ("gerar", "#criar"),
    ("fazer", "#criar"),
    ("revis", "#corrigir"),
    ("conse", "#corrigir"),
    ("corri", "#corrigir"),
    ("arrum", "#corrigir"),
    ("quebr", "#quebrado"),
    ("corro", "#quebrado"),
    ("estra", "#quebrado"),
    ("teto", "#limite"),
    ("limit", "#limite"),
    ("seman", "#semana"),
    ("mensa", "#mes"),
    ("meses", "#mes"),
    ("guard", "#guardar"),
    ("salva", "#guardar"),
    ("pasta", "#pasta"),
    ("diret", "#pasta"),
    ("bot", "#bot"),
    ("assis", "#bot"),
    ("agent", "#bot"),
    ("uso", "#uso"),
    ("usa", "#uso"),
    ("usado", "#uso"),
    ("numer", "#quanto"),
    ("quant", "#quanto"),
    ("curto", "#curto"),
    ("curta", "#curto"),
    ("instr", "#alma"),
    ("alma", "#alma"),
    ("promp", "#alma"),
    ("diari", "#diario"),
    ("memor", "#memoria"),
    ("skill", "#skill"),
    ("plugi", "#plugin"),
];

/// Normaliza texto: minúsculas, tira acentos, separa por não-alfanumérico, descarta palavras
/// curtas e vazias, reduz cada uma ao radical (5 letras) e troca sinônimos pelo conceito.
pub fn normalizar(texto: &str) -> Vec<String> {
    let sem_acento: String = texto
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ã' | 'â' | 'ä' | 'Á' | 'À' | 'Ã' | 'Â' => 'a',
            'é' | 'ê' | 'ë' | 'É' | 'Ê' => 'e',
            'í' | 'ï' | 'Í' => 'i',
            'ó' | 'ô' | 'õ' | 'ö' | 'Ó' | 'Ô' | 'Õ' => 'o',
            'ú' | 'ü' | 'Ú' => 'u',
            'ç' | 'Ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        .collect();
    let mut saida = Vec::new();
    for p in sem_acento
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
    {
        if p.chars().count() < 3 || PALAVRAS_VAZIAS.contains(&p) {
            continue;
        }
        let rad: String = p.chars().take(5).collect();
        match SINONIMOS
            .iter()
            .find(|(r, _)| *r == rad || (r.len() < 5 && p == *r))
        {
            Some((_, conceitos)) => saida.extend(conceitos.split(' ').map(str::to_string)),
            None => saida.push(rad),
        }
    }
    saida
}

/// Semelhança entre dois textos livres ou assinaturas (0.0 a 1.0).
pub fn semelhanca(a: &str, b: &str) -> f64 {
    let ca: HashSet<String> = normalizar(a).into_iter().collect();
    let cb: HashSet<String> = normalizar(b).into_iter().collect();
    if ca.is_empty() || cb.is_empty() {
        return 0.0;
    }
    let inter = ca.intersection(&cb).count();
    let uniao = ca.union(&cb).count();
    let jaccard = inter as f64 / uniao as f64;
    let sobreposicao = inter as f64 / ca.len().min(cb.len()) as f64;
    jaccard.max(sobreposicao)
}

/// Verdadeiro se os textos representam a mesma ideia (>= `LIMIAR_VETO`).
pub fn parecida(a: &str, b: &str) -> bool {
    semelhanca(a, b) >= LIMIAR_VETO
}

/// Texto que representa a ideia de uma mudança: motivo + caminhos + ação.
pub fn assinatura(m: &crate::conhecimento::Mudanca) -> String {
    let mut partes = vec![m.motivo.clone()];
    partes.extend(m.escritas.iter().map(|e| e.caminho.clone()));
    partes.extend(m.acao.clone());
    partes.join(" ")
}

#[cfg(test)]
mod testes {
    use super::*;

    /// (ideia recusada, paráfrase) — mesma ideia, outras palavras.
    const PARAFRASES: &[(&str, &str)] = &[
        (
            "Arquivar skills antigas que ninguém usa",
            "Mover para o arquivo as skills sem uso há muito tempo",
        ),
        (
            "Mudar a ALMA do bot para ser mais curto e direto",
            "Deixar a ALMA do assistente com instruções mais curtas",
        ),
        (
            "Instalar plugin de planilhas para relatórios",
            "Adicionar o plugin de planilha para gerar relatórios",
        ),
        (
            "Aumentar o teto de orçamento mensal para 40 reais",
            "Elevar o limite mensal do orçamento para quarenta reais",
        ),
        (
            "Apagar memórias antigas com mais de um ano",
            "Excluir do diário as memórias com mais de doze meses",
        ),
        (
            "Criar resumo semanal do diário de bordo",
            "Gerar toda semana um resumo do diário de bordo",
        ),
        (
            "Renomear a pasta de notas soltas para rascunhos",
            "Mudar o nome da pasta notas soltas para rascunhos",
        ),
        (
            "Remover o plugin de clima que nunca é usado",
            "Desinstalar o plugin do clima por falta de uso",
        ),
        (
            "Revisar skills quebradas no diretório de skills",
            "Consertar as skills corrompidas na pasta de skills",
        ),
        (
            "Reduzir o número de memórias guardadas por conversa",
            "Diminuir quantas memórias ficam salvas de cada conversa",
        ),
    ];

    /// Pares de ideias genuinamente diferentes.
    const DIFERENTES: &[(&str, &str)] = &[
        (
            "Arquivar skills antigas que ninguém usa",
            "Instalar plugin de planilhas para relatórios",
        ),
        (
            "Mudar a ALMA do bot para ser mais curto",
            "Aumentar o teto de orçamento mensal",
        ),
        (
            "Apagar memórias antigas com mais de um ano",
            "Criar resumo semanal do diário de bordo",
        ),
        (
            "Renomear a pasta de notas soltas",
            "Remover o plugin de clima",
        ),
        ("Instalar plugin de calendário", "Apagar memórias antigas"),
        (
            "Aumentar orçamento para 40 reais",
            "Revisar skills quebradas",
        ),
        (
            "Criar backup dos arquivos de estado",
            "Mudar a ALMA para ser mais curta",
        ),
        (
            "Agendar tarefa de limpeza toda noite",
            "Renomear pasta de notas soltas",
        ),
        (
            "Desinstalar plugin de clima",
            "Reduzir memórias guardadas por conversa",
        ),
        (
            "Escrever documentação dos comandos",
            "Instalar plugin de planilhas",
        ),
    ];

    #[test]
    fn parafrases_sao_parecidas() {
        for (a, b) in PARAFRASES {
            assert!(
                parecida(a, b),
                "deveria parecer: {a:?} × {b:?} (semelhança {:.2})",
                semelhanca(a, b)
            );
        }
    }

    #[test]
    fn ideias_diferentes_nao_sao_parecidas() {
        for (a, b) in DIFERENTES {
            assert!(
                !parecida(a, b),
                "não deveria parecer: {a:?} × {b:?} (semelhança {:.2})",
                semelhanca(a, b)
            );
        }
    }

    #[test]
    fn texto_igual_eh_parecido() {
        assert!(parecida(
            "arquivar skills sem uso",
            "arquivar skills sem uso"
        ));
    }

    #[test]
    fn texto_vazio_nao_eh_parecido() {
        assert!(!parecida("", "qualquer coisa aqui"));
        assert!(!parecida("", ""));
    }

    #[test]
    fn acentos_e_tamanho_ignorados() {
        assert!(parecida("AUMENTAR o ORÇAMENTO", "aumentar o orcamento"));
    }
}
