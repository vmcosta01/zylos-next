//! Decisão reconhecida pela forma, não por palavras (F57.10).
//!
//! Uma decisão é a resposta da pessoa a uma pergunta de múltipla escolha (a ferramenta
//! `humano.perguntar` com `opcoes`, ou uma lista numerada/com letras que o agente ofereceu
//! junto de uma pergunta) quando a mensagem seguinte escolhe uma das opções: `2`, `2.`,
//! `B)`, `opção 2`, `a segunda`, ou o texto de uma opção (uma só). Palavras soltas como "decidi" não
//! contam: sem opção oferecida antes, nada vira decisão.
//!
//! O resultado guarda de onde veio a oferta (`origem`), para o estado pós-compactação (44.5)
//! e a memória apontarem a conversa.

use serde::Serialize;
use serde_json::Value;

const RESPOSTA_DE: &str = "Resposta de ";

/// O resultado de `humano.perguntar` como o modelo vê: quem respondeu e o quê.
pub(crate) fn com_quem_respondeu(quem: &str, resposta: &str) -> String {
    format!("{RESPOSTA_DE}{quem}: {resposta}")
}

/// O contrário de [`com_quem_respondeu`]: só o que a pessoa escreveu.
pub(crate) fn so_a_resposta(resultado: &str) -> &str {
    resultado
        .strip_prefix(RESPOSTA_DE)
        .and_then(|r| r.split_once(": "))
        .map_or(resultado, |(_, resposta)| resposta)
}

/// Quem respondeu por A2A é outro agente (o gateway põe `a2a:` antes do nome), não a pessoa.
pub(crate) fn de_outro_agente(resultado: &str) -> bool {
    resultado
        .strip_prefix(RESPOSTA_DE)
        .is_some_and(|r| r.starts_with("a2a:"))
}

/// Opções oferecidas à pessoa.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Oferta {
    pub pergunta: Option<String>,
    pub opcoes: Vec<String>,
    /// De onde veio: id da chamada `humano.perguntar` ou da mensagem do agente.
    pub origem: String,
}

/// Uma escolha reconhecida.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Escolha {
    /// Posição da opção, a partir de 0.
    pub indice: usize,
    pub opcao: String,
    pub pergunta: Option<String>,
    pub origem: String,
}

impl Oferta {
    /// Das `opcoes` de `humano.perguntar` (texto ou `{"rotulo": ...}`).
    pub fn de_pergunta(argumentos: &Value, origem: &str) -> Option<Oferta> {
        let opcoes: Vec<String> = argumentos
            .get("opcoes")?
            .as_array()?
            .iter()
            .filter_map(|o| {
                o.as_str()
                    .or_else(|| o.get("rotulo").and_then(Value::as_str))
                    .map(|s| s.trim().to_string())
            })
            .filter(|s| !s.is_empty())
            .collect();
        (opcoes.len() >= 2).then(|| Oferta {
            pergunta: argumentos
                .get("pergunta")
                .and_then(Value::as_str)
                .map(str::to_string),
            opcoes,
            origem: origem.to_string(),
        })
    }

    /// De um texto do agente: uma lista `1.`/`1)`/`A)`/`a.` com 2 ou mais itens seguidos e
    /// uma pergunta (`?`) no texto.
    pub fn de_texto(texto: &str, origem: &str) -> Option<Oferta> {
        if !texto.contains('?') {
            return None;
        }
        let mut melhor: Vec<String> = Vec::new();
        let mut atual: Vec<String> = Vec::new();
        for linha in texto.lines() {
            match item_de_lista(linha) {
                Some((pos, txt)) if pos == atual.len() => atual.push(txt),
                Some((0, txt)) => {
                    // Nova lista começando.
                    if atual.len() > melhor.len() {
                        melhor = std::mem::take(&mut atual);
                    }
                    atual = vec![txt];
                }
                _ => {
                    if atual.len() > melhor.len() {
                        melhor = std::mem::take(&mut atual);
                    }
                    atual.clear();
                }
            }
        }
        if atual.len() > melhor.len() {
            melhor = atual;
        }
        let pergunta = texto
            .lines()
            .rev()
            .find(|l| l.contains('?'))
            .map(|l| l.trim().to_string());
        (melhor.len() >= 2).then(|| Oferta {
            pergunta,
            opcoes: melhor,
            origem: origem.to_string(),
        })
    }

    /// A opção que `resposta` escolhe, se ela escolhe exatamente uma.
    pub fn reconhecer(&self, resposta: &str) -> Option<Escolha> {
        let indice =
            por_marca(&self.opcoes, resposta).or_else(|| por_texto(&self.opcoes, resposta))?;
        Some(Escolha {
            indice,
            opcao: self.opcoes[indice].clone(),
            pergunta: self.pergunta.clone(),
            origem: self.origem.clone(),
        })
    }
}

/// `"1. texto"`, `"2) texto"`, `"B) texto"`, `"c. texto"` → (posição a partir de 0, texto).
fn item_de_lista(linha: &str) -> Option<(usize, String)> {
    let l = linha.trim_start().trim_start_matches(['-', '*', ' ']);
    let fim_marca = l.find(['.', ')', ':'])?;
    let (marca, resto) = l.split_at(fim_marca);
    let texto = resto[1..].trim();
    if texto.is_empty() || !resto[1..].starts_with(' ') {
        return None;
    }
    Some((posicao(marca)?, limpar_item(texto)))
}

fn limpar_item(t: &str) -> String {
    t.trim_matches(['*', '_', '`', ' ']).to_string()
}

/// `"3"` → 2; `"C"`/`"c"` → 2 (letras só de uma).
fn posicao(marca: &str) -> Option<usize> {
    let m = marca.trim();
    if let Ok(n) = m.parse::<usize>() {
        return (1..=26).contains(&n).then(|| n - 1);
    }
    let mut c = m.chars();
    match (c.next(), c.next()) {
        (Some(l), None) if l.is_ascii_alphabetic() => {
            Some((l.to_ascii_lowercase() as u8 - b'a') as usize)
        }
        _ => None,
    }
}

/// A resposta é só a marca: `2`, `2.`, `B)`, `opção 2`, `letra b`, `a segunda`, `2ª`.
fn por_marca(opcoes: &[String], resposta: &str) -> Option<usize> {
    let r = sem_acento(resposta.trim()).to_lowercase();
    let mut r = r.trim_end_matches(['.', '!', ')', ' ']);
    for p in ["quero ", "prefiro ", "escolho ", "fico com ", "pode ser "] {
        r = r.strip_prefix(p).unwrap_or(r).trim_start();
    }
    let artigo = r.strip_prefix("a ").or_else(|| r.strip_prefix("o "));
    let r = artigo.unwrap_or(r).trim();
    let nome = ["opcao", "alternativa", "letra"]
        .iter()
        .find_map(|p| r.strip_prefix(p)?.strip_prefix(' '))
        .or_else(|| r.strip_suffix(" opcao"))
        .or_else(|| r.strip_suffix(" alternativa"));
    let r = nome.unwrap_or(r).trim();
    let marca = r.trim_end_matches(['.', ')', 'ª', 'º']);
    let i = if marca.chars().count() <= 2 {
        posicao(marca)
    } else {
        // Se uma opção usa a própria palavra ("segunda-feira"), ela não é a posição.
        let citada = opcoes
            .iter()
            .any(|o| contem_palavra(&sem_acento(o).to_lowercase(), marca));
        // "segunda" sozinha pode ser o dia: só vale com o artigo ou com "opção".
        let dia = matches!(marca, "segunda" | "quarta" | "quinta" | "sexta");
        if citada || (dia && artigo.is_none() && nome.is_none()) {
            return None;
        }
        ordinal(marca, opcoes.len())
    };
    i.filter(|&i| i < opcoes.len())
}

/// `"segunda"`/`"segundo"` → 1; `"ultima"` → a última de `n`. Sem acento e em minúsculas.
fn ordinal(palavra: &str, n: usize) -> Option<usize> {
    let raiz = palavra.strip_suffix(['a', 'o'])?;
    if raiz == "ultim" {
        return n.checked_sub(1);
    }
    [
        "primeir", "segund", "terceir", "quart", "quint", "sext", "setim", "oitav", "non", "decim",
    ]
    .iter()
    .position(|r| *r == raiz)
}

/// A resposta contém o texto de exatamente uma opção, ou o começo dela antes de `,`, `:`,
/// ` - ` ou `(` ("SQLite" de "SQLite, num arquivo local"); sem acento e sem caixa.
fn por_texto(opcoes: &[String], resposta: &str) -> Option<usize> {
    let r = sem_acento(resposta).to_lowercase();
    let mut achadas = opcoes.iter().enumerate().filter_map(|(i, o)| {
        let o = sem_acento(o).to_lowercase();
        let cabeca = o.split([',', ':', '(']).next().unwrap_or_default();
        let cabeca = cabeca.split(" - ").next().unwrap_or_default().trim();
        let citado = [o.as_str(), cabeca]
            .into_iter()
            .find(|t| t.chars().count() >= 3 && contem_palavra(&r, t))?;
        Some((i, recusada(&r, citado)))
    });
    match (achadas.next(), achadas.next()) {
        (Some((i, false)), None) => Some(i),
        _ => None,
    }
}

/// O trecho vem com uma negação na mesma frase: "não quero sqlite", "sqlite não".
fn recusada(texto: &str, trecho: &str) -> bool {
    let Some((antes, depois)) = texto.split_once(trecho) else {
        return false;
    };
    let pausa = [',', '.', ';', ':'];
    let antes = antes.rsplit(pausa).next().unwrap_or_default();
    let depois = depois.split(pausa).next().unwrap_or_default();
    ["nao", "nem", "menos", "exceto"]
        .iter()
        .any(|n| contem_palavra(antes, n))
        || contem_palavra(depois, "nao")
}

fn contem_palavra(texto: &str, trecho: &str) -> bool {
    texto.match_indices(trecho).any(|(i, _)| {
        let antes = texto[..i].chars().next_back();
        let depois = texto[i + trecho.len()..].chars().next();
        !antes.is_some_and(char::is_alphanumeric) && !depois.is_some_and(char::is_alphanumeric)
    })
}

pub(crate) fn sem_acento(t: &str) -> String {
    t.chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => 'A',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'É' | 'È' | 'Ê' | 'Ë' => 'E',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'Í' | 'Ì' | 'Î' | 'Ï' => 'I',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'O',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'Ú' | 'Ù' | 'Û' | 'Ü' => 'U',
            'ç' => 'c',
            'Ç' => 'C',
            outro => outro,
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    const AGENTE: &str = "Encontrei duas formas de guardar os dados:\n\n\
        1. Postgres, num serviço à parte\n\
        2. SQLite, num arquivo local\n\n\
        Qual você prefere?";

    #[test]
    fn decidi_solto_nao_vira_decisao() {
        // Sem oferta antes: nenhuma forma de escolha.
        assert!(Oferta::de_texto("Decidi que vamos usar SQLite. Pode seguir.", "m1").is_none());
        // Com oferta, mas a resposta não escolhe nenhuma opção.
        let o = Oferta::de_texto(AGENTE, "m1").unwrap();
        assert!(o.reconhecer("decidi que ainda não decidi").is_none());
        assert!(o.reconhecer("decidi").is_none());
    }

    #[test]
    fn escolha_por_numero_letra_ou_texto_vira_decisao_com_origem() {
        let o = Oferta::de_texto(AGENTE, "msg-7").unwrap();
        assert_eq!(o.opcoes.len(), 2);
        assert_eq!(o.pergunta.as_deref(), Some("Qual você prefere?"));
        for r in [
            "2",
            "2.",
            "2)",
            "opção 2",
            "Opcao 2!",
            "b",
            "B)",
            "letra b",
            "vamos de sqlite",
        ] {
            let e = o.reconhecer(r).unwrap_or_else(|| panic!("{r}"));
            assert_eq!(e.indice, 1, "{r}");
            assert_eq!(e.origem, "msg-7");
            assert!(e.opcao.starts_with("SQLite"));
        }
        // Opção fora da lista e resposta que cita as duas não decidem.
        assert!(o.reconhecer("3").is_none());
        assert!(o.reconhecer("entre postgres e sqlite, tanto faz").is_none());
        // Recusar uma opção não é escolhê-la.
        for r in [
            "não quero sqlite",
            "sqlite não",
            "não quero postgres, sqlite nem arquivo",
        ] {
            assert!(o.reconhecer(r).is_none(), "{r}");
        }
        assert_eq!(o.reconhecer("não, sqlite").unwrap().indice, 1);
    }

    /// Defeito 319: a pessoa responde "a segunda".
    #[test]
    fn escolha_pela_posicao_por_extenso() {
        let de = |ops: &[&str]| {
            Oferta::de_pergunta(&json!({"pergunta": "Qual?", "opcoes": ops}), "p").unwrap()
        };
        let o = de(&["Postgres", "SQLite", "Arquivo"]);
        for (r, i) in [
            ("a segunda", 1),
            ("A segunda.", 1),
            ("a segunda opção", 1),
            ("segunda opção", 1),
            ("quero a 2ª", 1),
            ("prefiro o segundo", 1),
            ("primeira", 0),
            ("a última", 2),
            ("fico com a terceira!", 2),
        ] {
            assert_eq!(o.reconhecer(r).map(|e| e.indice), Some(i), "{r}");
        }
        for r in [
            "segunda",
            "a quarta",
            "na segunda eu decido",
            "não quero a segunda",
            "a segunda ou a terceira",
            "tanto faz, me explique melhor",
        ] {
            assert!(o.reconhecer(r).is_none(), "{r}");
        }
        let nega = de(&["Não migrar", "Migrar"]);
        assert!(nega.reconhecer("migrar não").is_none());
        // Dias da semana: "a segunda" é o dia, não a posição.
        let dias = de(&["Segunda-feira", "Terça-feira"]);
        assert!(dias.reconhecer("a segunda").is_none());
        assert_eq!(dias.reconhecer("terça-feira").unwrap().indice, 1);
    }

    #[test]
    fn opcoes_da_ferramenta_perguntar() {
        let args = json!({"pergunta": "Qual?", "opcoes": [{"rotulo": "Mesclar agora"}, "Esperar o CI"], "recomendada": 1});
        let o = Oferta::de_pergunta(&args, "chamada-3").unwrap();
        let e = o.reconhecer("Esperar o CI, por favor").unwrap();
        assert_eq!((e.indice, e.origem.as_str()), (1, "chamada-3"));
        assert_eq!(o.reconhecer("A").unwrap().opcao, "Mesclar agora");
        assert!(Oferta::de_pergunta(&json!({"pergunta": "Ok?"}), "x").is_none());
    }

    #[test]
    fn lista_com_letras_e_texto_sem_pergunta() {
        let t = "Opções:\nA) Rodar tudo\nB) Rodar só o que falhou\nC) Parar\nO que faço?";
        let o = Oferta::de_texto(t, "m").unwrap();
        assert_eq!(o.opcoes, ["Rodar tudo", "Rodar só o que falhou", "Parar"]);
        assert_eq!(o.reconhecer("c").unwrap().opcao, "Parar");
        // Lista sem pergunta é relato, não oferta.
        assert!(Oferta::de_texto("Feito:\n1. li\n2. testei", "m").is_none());
    }
}
