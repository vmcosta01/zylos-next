//! 68.15: confere por código se a resposta tratou de todas as partes do pedido (arXiv
//! 2512.20662). Na dúvida o item conta como tratado: alarme falso custa uma volta do modelo.

use std::sync::LazyLock;

use regex::Regex;
use serde::Serialize;

/// Uma parte do pedido.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Item {
    /// `1` ou `a`; vazia em marcador e pergunta solta.
    pub marca: String,
    pub texto: String,
}

/// O que não apareceu na resposta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Falta {
    pub itens: Vec<Item>,
    /// Quantos a pessoa pediu e quantos vieram.
    pub quantidade: Option<(usize, usize)>,
}

/// Começo da nota que volta ao modelo.
pub const NOTA: &str = "[partes do pedido]";

/// Pedido maior que isto é material colado.
const MAX_PEDIDO: usize = 8_000;
const MAX_ITENS: usize = 20;

/// Verbos de pedido, sem acento, no imperativo e no infinitivo.
const VERBOS: &str = "expli(?:que|car)|list(?:e|ar)|di(?:ga|zer)|fa(?:ca|zer)|escrev(?:a|er)|cri(?:e|ar)|compar(?:e|ar)|calcul(?:e|ar)|resum(?:a|ir)|analis(?:e|ar)|verifi(?:que|car)|confir(?:a|ir)|conferir|mostr(?:e|ar)|indi(?:que|car)|apont(?:e|ar)|descrev(?:a|er)|tradu(?:za|zir)|corri(?:ja|gir)|su(?:gira|gerir)|mont(?:e|ar)|ger(?:e|ar)|inform(?:e|ar)|respond(?:a|er)|identifi(?:que|car)|avali(?:e|ar)";

static RE_NUMERO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(\d{1,3})\s*(?:[.)º]|-)\s+(\S.*)$").expect("regex"));
static RE_LETRA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*([a-z])[.)]\s+(\S.*)$").expect("regex"));
static RE_MARCADOR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*[-*•]\s+(\S.*)$").expect("regex"));
static RE_VERBO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"^(?:{VERBOS})\b")).expect("regex"));
static RE_PERGUNTA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"([^.!?\n]+)\?").expect("regex"));
/// Marca de item na resposta: `2.`, `2)`, `**2.`, `### 2`, `- a)`.
static RE_MARCA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:[-*•]\s+)?(?:#+\s*)?(?:\*\*|__)?\s*(\d{1,3}|[a-z])\s*(?:[.):º-]|\s|$)")
        .expect("regex")
});
static RE_QUANTIDADE: LazyLock<Regex> = LazyLock::new(|| {
    let verbos = "liste|cite|me de|sugira|escreva|crie|gere|aponte|enumere|indique|traga|proponha|quero|preciso de";
    Regex::new(&format!(
        r"\b(?:{verbos})\s+(?:(?:os|as|pelo menos|no minimo|uns|umas|mais)\s+){{0,3}}(\d{{1,2}}|[a-z]+)\s+([a-z%]+)"
    ))
    .expect("regex")
});
static RE_MEDIDA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:linhas?|palavras?|caractere?s?|letras?|paragrafos?|paginas?|frases?|minutos?|horas?|dias?|mes|meses|anos?|semanas?|real|reais|por|vez|vezes|colunas?|nivel|niveis|mil|milhao|milhoes|%.*)$").expect("regex")
});

/// Linhas fora de bloco de código.
fn sem_codigo(texto: &str) -> impl Iterator<Item = &str> {
    let mut em_bloco = false;
    texto.lines().filter(move |l| {
        let cerca = l.trim_start().starts_with("```");
        em_bloco ^= cerca;
        !em_bloco && !cerca
    })
}

/// A maior sequência que conta 1, 2, 3 (ou a, b, c), com outras linhas no meio.
fn sequencia(linhas: &[&str], re: &Regex, marca: fn(usize) -> String) -> Vec<Item> {
    let mut melhor = Vec::new();
    let mut atual = Vec::new();
    for c in linhas.iter().filter_map(|l| re.captures(l)) {
        if c[1] != marca(atual.len()) {
            if atual.len() > melhor.len() {
                melhor = std::mem::take(&mut atual);
            } else {
                atual.clear();
            }
            if c[1] != marca(0) {
                continue;
            }
        }
        atual.push(Item {
            marca: c[1].to_string(),
            texto: c[2].trim().to_string(),
        });
    }
    if atual.len() > melhor.len() {
        melhor = atual;
    }
    melhor
}

/// As partes do pedido: lista numerada, marcadores que pedem algo ou perguntas, nesta ordem.
pub fn itens(tarefa: &str) -> Vec<Item> {
    if tarefa.chars().count() > MAX_PEDIDO {
        return Vec::new();
    }
    let linhas: Vec<&str> = sem_codigo(tarefa)
        .filter(|l| !l.trim_start().starts_with('>'))
        .collect();
    let solto = |t: &str| Item {
        marca: String::new(),
        texto: t.trim().to_string(),
    };
    let numeros = sequencia(&linhas, &RE_NUMERO, |i| (i + 1).to_string());
    let letras = sequencia(&linhas, &RE_LETRA, |i| {
        char::from(b'a' + i.min(25) as u8).to_string()
    });
    let mut r = if letras.len() > numeros.len() {
        letras
    } else {
        numeros
    };
    if r.len() < 2 {
        r = linhas
            .iter()
            .filter_map(|l| RE_MARCADOR.captures(l))
            .map(|c| solto(&c[1]))
            .collect();
        if !r
            .iter()
            .all(|i| i.texto.ends_with('?') || RE_VERBO.is_match(&sem_acento(&i.texto)))
        {
            r.clear();
        }
    }
    if r.len() < 2 {
        r = linhas
            .iter()
            .flat_map(|l| RE_PERGUNTA.captures_iter(l))
            .filter(|c| c[1].split_whitespace().count() >= 3)
            .map(|c| solto(&c[0]))
            .collect();
    }
    if (2..=MAX_ITENS).contains(&r.len()) {
        r
    } else {
        Vec::new()
    }
}

const NUMEROS: &[(&str, usize)] = &[
    ("dois", 2),
    ("duas", 2),
    ("tres", 3),
    ("quatro", 4),
    ("cinco", 5),
    ("seis", 6),
    ("sete", 7),
    ("oito", 8),
    ("nove", 9),
    ("dez", 10),
    ("onze", 11),
    ("doze", 12),
    ("treze", 13),
    ("catorze", 14),
    ("quinze", 15),
    ("dezesseis", 16),
    ("dezessete", 17),
    ("dezoito", 18),
    ("dezenove", 19),
    ("vinte", 20),
];

/// Quantos itens a pessoa pediu ("liste 10 riscos"), se só houver uma quantidade no pedido.
pub fn quantidade(tarefa: &str) -> Option<usize> {
    // "dê" sem acento vira a preposição "de": marca o verbo antes.
    let t = tarefa
        .to_lowercase()
        .replace("dê-me ", "me de ")
        .replace("dê ", "me de ");
    let t = sem_acento(&t).replace("me me de", "me de");
    let mut achadas = RE_QUANTIDADE.captures_iter(&t).filter_map(|c| {
        let n = c[1].parse().ok().or_else(|| {
            NUMEROS
                .iter()
                .find(|(nome, _)| *nome == &c[1])
                .map(|(_, n)| *n)
        })?;
        ((2..=50).contains(&n) && !RE_MEDIDA.is_match(&c[2])).then_some(n)
    });
    let n = achadas.next()?;
    achadas.next().is_none().then_some(n)
}

/// Quantas linhas casam no menor recuo que tenha duas ou mais.
fn no_menor_recuo(linhas: &[&str], re: &Regex) -> usize {
    let mut por_recuo = std::collections::BTreeMap::new();
    for l in linhas.iter().filter(|l| re.is_match(l)) {
        *por_recuo.entry(l.len() - l.trim_start().len()).or_insert(0) += 1;
    }
    por_recuo.into_values().find(|n| *n >= 2).unwrap_or(0)
}

/// Quantos itens a resposta lista: números, marcadores, linhas de tabela ou títulos.
pub fn contar(resposta: &str) -> usize {
    let linhas: Vec<&str> = sem_codigo(resposta).collect();
    let comeca = |c: char| {
        linhas
            .iter()
            .filter(|l| l.trim_start().starts_with(c))
            .count()
    };
    [
        no_menor_recuo(&linhas, &RE_NUMERO),
        no_menor_recuo(&linhas, &RE_MARCADOR),
        // Menos o cabeçalho e o separador.
        comeca('|').saturating_sub(2),
        comeca('#'),
    ]
    .into_iter()
    .max()
    .unwrap_or(0)
}

const VAZIAS: &[&str] = &[
    "para", "como", "qual", "quais", "quando", "onde", "quem", "sobre", "este", "esta", "esse",
    "essa", "isso", "pela", "pelo", "mais", "cada", "todos", "todas", "tambem", "voce", "seus",
    "suas", "porque", "deve", "pode", "entre", "ainda", "depois", "antes",
];

/// Minúsculas sem acento.
pub(crate) fn sem_acento(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            _ => c,
        })
        .collect()
}

fn tratado(item: &Item, resposta: &str) -> bool {
    if !item.marca.is_empty()
        && resposta
            .lines()
            .filter_map(|l| RE_MARCA.captures(l))
            .any(|c| c[1] == item.marca)
    {
        return true;
    }
    let texto = sem_acento(&item.texto);
    let raizes: Vec<String> = texto
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| p.chars().count() >= 4 && !VAZIAS.contains(p) && !RE_VERBO.is_match(p))
        .map(|p| p.chars().take(5).collect())
        .collect();
    let achadas = raizes.iter().filter(|r| resposta.contains(*r)).count();
    achadas * 3 >= raizes.len()
}

/// O que falta na resposta; `None` quando ela tratou de tudo.
pub fn conferir(tarefa: &str, resposta: &str) -> Option<Falta> {
    if resposta.trim().is_empty() {
        return None;
    }
    let normal = sem_acento(resposta);
    let itens: Vec<Item> = itens(tarefa)
        .into_iter()
        .filter(|i| !tratado(i, &normal))
        .collect();
    let quantidade = quantidade(tarefa)
        .map(|pedida| (pedida, contar(resposta)))
        .filter(|(pedida, veio)| *veio >= 2 && veio < pedida);
    (!itens.is_empty() || quantidade.is_some()).then_some(Falta { itens, quantidade })
}

/// A nota que devolve a resposta ao modelo.
pub fn nota(f: &Falta) -> String {
    let mut s = format!("{NOTA} O pedido tem partes que não apareceram na resposta:\n");
    for i in &f.itens {
        let texto: String = i.texto.chars().take(200).collect();
        let marca = if i.marca.is_empty() {
            String::new()
        } else {
            format!("{}) ", i.marca)
        };
        s.push_str(&format!("- {marca}{texto}\n"));
    }
    if let Some((pedida, veio)) = f.quantidade {
        s.push_str(&format!("- quantidade: pediu {pedida}, vieram {veio}\n"));
    }
    s.push_str(
        "Mande a resposta inteira de novo com todas as partes, ou diga com clareza qual não deu \
         para fazer e por quê. Se a parte já foi respondida com outras palavras, repita a \
         resposta igual. Não comente esta conferência.",
    );
    s
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn lista_numerada_parte_esquecida() {
        let tarefa = "1. Explique o que é um índice.\n2. Liste os tipos de índice.\n3. Diga quando usar chave estrangeira.";
        let resposta = "1. Um índice é uma estrutura de busca.\n2. Tipos: B-tree, hash e bitmap.";
        let f = conferir(tarefa, resposta).expect("deveria faltar");
        assert_eq!(f.itens.len(), 1);
        assert_eq!(f.itens[0].marca, "3");
    }

    #[test]
    fn marca_ou_outras_palavras_nao_reclamam() {
        let tarefa = "1. Explique o que é um índice.\n2. Liste os tipos de índice.";
        let resposta = "### 1 Índice\nUm índice é uma estrutura de busca.\n### 2 Tipos\nB-tree, hash e bitmap.";
        assert!(conferir(tarefa, resposta).is_none());
    }

    #[test]
    fn perguntas_soltas() {
        let tarefa = "O que é um índice? Como ele funciona na prática? Qual é a diferença entre índice e chave primária?";
        let resposta = "Um índice é uma estrutura de busca. Ele funciona como um catálogo. A diferença é que a chave primária é única.";
        assert!(conferir(tarefa, resposta).is_none());
    }

    #[test]
    fn liste_dez_com_sete_e_com_dez() {
        let tarefa = "Liste 10 riscos de segurança.";
        let sete = "1. Risco um.\n2. Risco dois.\n3. Risco três.\n4. Risco quatro.\n5. Risco cinco.\n6. Risco seis.\n7. Risco sete.";
        let f = conferir(tarefa, sete).expect("deveria faltar");
        assert_eq!(f.quantidade, Some((10, 7)));
        let dez = "1. Risco um.\n2. Risco dois.\n3. Risco três.\n4. Risco quatro.\n5. Risco cinco.\n6. Risco seis.\n7. Risco sete.\n8. Risco oito.\n9. Risco nove.\n10. Risco dez.";
        assert!(conferir(tarefa, dez).is_none());
    }

    #[test]
    fn medidas_nao_sao_quantidade() {
        assert_eq!(quantidade("Resuma em 3 parágrafos."), None);
        assert_eq!(quantidade("Liste os riscos dos últimos 5 dias."), None);
    }

    #[test]
    fn bloco_de_codigo_e_citacao_nao_viram_item() {
        let tarefa = "```\n1. dentro do bloco\n2. dentro do bloco\n```\n> 1. citação\n> 2. citação\n1. Explique o índice.\n2. Liste os tipos.";
        let v = itens(tarefa);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].texto, "Explique o índice.");
    }

    #[test]
    fn material_colado_grande_da_vazio() {
        let tarefa = "a".repeat(8001);
        assert!(itens(&tarefa).is_empty());
    }

    #[test]
    fn pergunta_simples_da_none() {
        assert!(conferir("O que é um índice?", "Um índice é uma estrutura de busca.").is_none());
    }

    #[test]
    fn terceira_pergunta_sem_resposta_e_apontada() {
        let f = conferir(
            "Bom dia. O que é penhora online? Quanto custa registrar imóvel? Obrigado.",
            "Penhora online é o bloqueio de dinheiro em conta.",
        )
        .expect("falta a do registro");
        assert_eq!(f.itens.len(), 1);
        assert!(f.itens[0].texto.starts_with("Quanto custa"), "{f:?}");
    }

    #[test]
    fn numero_solto_no_texto_nao_vale_como_marca() {
        let f = conferir(
            "1. Explique penhora.\n2. Compare arresto e sequestro.",
            "A penhora de R$ 12. foi feita em 2012.",
        );
        assert_eq!(f.expect("falta a 2").itens[0].marca, "2");
    }

    #[test]
    fn preposicao_e_valor_nao_viram_quantidade() {
        assert_eq!(quantidade("Resuma o acordo de 5 pessoas"), None);
        assert_eq!(quantidade("Me dê três exemplos"), Some(3));
        assert_eq!(quantidade("Dê-me 10 exemplos"), Some(10));
        assert_eq!(quantidade("Preciso de pelo menos 5 nomes"), Some(5));
        assert!(itens("1.500 reais\n2.000 reais").is_empty());
    }

    #[test]
    fn tabela_e_sublista_contam_so_os_itens() {
        assert_eq!(contar("| a | b |\n|---|---|\n| 1 | 2 |\n| 3 | 4 |"), 2);
        assert_eq!(contar("- um\n  - x\n  - y\n- dois"), 2);
    }
}
