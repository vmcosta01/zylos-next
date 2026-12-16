Você escreve Rust para o crate `zylos-juridico` do projeto zylos. Item F66.9 "voz forense" em `crates/zylos-juridico/src/voz.rs` (arquivo atual inteiro abaixo). Responda SÓ com blocos de edição em JSONL, um objeto por linha: {"arquivo":"crates/zylos-juridico/src/voz.rs","antes":"<trecho exato atual, único>","depois":"<trecho novo>"}. Nada fora do JSONL. Sem novas dependências (regex, serde, std). Nomes e comentários em português do Brasil.

## O que acrescentar (tudo determinístico; texto entre aspas continua fora)
1. **Isenções forenses** (não podem disparar nenhum achado): fórmulas do registro forense numa ocorrência só — "in verbis", "data venia", "ex positis", "Termos em que pede deferimento", "Nestes termos", "requer a Vossa Excelência", "senão vejamos", "a saber", "ipsis litteris". Intervalo numérico com risca ou hífen ligando dois números ("2019–2021", "arts. 1º–5º", "fls. 12-18") também não pode disparar o achado novo de risca (item 5).
2. **Fórmula repetida** (tipo "formula-repetida"): a mesma fórmula forense da lista acima aparecendo 3 ou mais vezes (sem diferenciar caixa) vira achado — uma é normal, a repetição é cacoete.
3. **Âncora repetida** (tipo "ancora-repetida"): o mesmo valor em reais ("R$ 1.234,56"), a mesma data (dd/mm/aaaa) ou o mesmo "art. N" aparecendo 6 ou mais vezes no texto. Nova função pública `pub fn avaliar_com(texto: &str, ignorar: &[&str]) -> Voz` em que os valores de `ignorar` (ex.: o número do próprio processo) nunca contam; `avaliar(texto)` passa a chamar `avaliar_com(texto, &[])`.
4. **Perda de atribuição** (tipo "atribuicao"): nova função pública `pub fn perda_de_atribuicao(fonte: &str, peca: &str) -> Vec<Achado>`. Para cada frase da `fonte` no formato "<sujeito> alega|afirma|sustenta|aduz|narra que <conteúdo>", se a `peca` contém o `<conteúdo>` (as 6 primeiras palavras, comparação sem caixa e sem acento) SEM nenhum verbo de atribuição (alega, afirma, sustenta, aduz, narra, segundo, conforme, de acordo com) nas 60 letras antes dele, é achado: a alegação virou fato.
5. **Anti-estilo** (tipo "anti-estilo"): (a) travessão/risca "—" ou "–" usado como conector no meio da frase, fora de intervalo numérico (isenção do item 1); (b) "cumpre esclarecer que", "insta salientar", "urge ressaltar", "mister se faz"; (c) atribuição vaga: "a doutrina (majoritária )?entende", "a jurisprudência é pacífica", "matéria pacificada", "todos os tribunais"; (d) crase indevida: "à partir", "à Vossa Excelência", "à ele", "à ela". Cada ocorrência soma 1 ponto.
6. **Um teste negativo para cada padrão** (o padrão não dispara no caso parecido que é correto) e um positivo para cada um. Exemplos de negativos: "in verbis" uma vez; "fls. 12–18"; o número do processo repetido 8 vezes com `ignorar`; "a autora alega que pagou" na peça mantendo "alega"; "a partir" sem crase; "a doutrina de Fulano (2020, p. 3) entende" (tem fonte).
Mantenha o que já existe funcionando e os testes atuais passando. Atualize o comentário do topo do arquivo.

## crates/zylos-juridico/src/voz.rs (atual)
//! Voz (F64.6): marcas de texto de máquina que não cabem num ato judicial: abertura com
//! saudação, transição vazia, palavra-clichê, hedging e excesso de conectivos. Determinístico.
//! O que está entre aspas é citação de outra pessoa e fica de fora.

use std::sync::OnceLock;

use regex::Regex;
use serde::Serialize;

/// Um achado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Achado {
    /// preambulo, filler, slop, hedge ou transicao-excesso.
    pub tipo: &'static str,
    pub trecho: String,
}

/// O resultado: `pontos` 0 = limpo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Voz {
    pub pontos: u32,
    pub achados: Vec<Achado>,
}

struct Padroes {
    preambulo: Regex,
    filler: Vec<Regex>,
    slop: Regex,
    hedge: Regex,
    transicao: Regex,
    relato_em_sintese: Regex,
    aspas: Vec<Regex>,
}

fn padroes() -> Option<&'static Padroes> {
    static P: OnceLock<Option<Padroes>> = OnceLock::new();
    P.get_or_init(|| {
        let r = |s: &str| Regex::new(s).ok();
        Some(Padroes {
            preambulo: r(r"(?i)^\s*(?:ótima?\s+pergunta|excelente\s+pergunta|claro!?|com\s+certeza|certamente|vou\s+(?:te\s+)?(?:ajudar|explicar|mostrar)|aqui\s+está|deixa?\s+eu|great\s+question|certainly|sure[,!]|of\s+course|let\s+me|i'?ll\s+help|i'?d\s+be\s+happy)")?,
            filler: [
                r"(?i)\bimportante\s+(?:notar|ressaltar|destacar|mencionar|lembrar)\b",
                r"(?i)\bvale\s+(?:a\s+pena\s+)?(?:notar|ressaltar|destacar|mencionar|lembrar)\b",
                r"(?i)\bcabe\s+(?:notar|ressaltar|destacar|mencionar)\b",
                r"(?i)\bem\s+(?:conclus[ãa]o|resumo|s[íi]ntese)\b",
                r"(?i)(?:^|[.;:,]|\n)\s*(?:de\s+modo\s+geral|no\s+geral|em\s+geral|de\s+maneira\s+geral)\b",
                r"(?i)\bit'?s\s+(?:important|worth)\s+(?:to\s+note|noting|mentioning)\b",
                r"(?i)\bin\s+(?:conclusion|summary)\b",
                r"(?i)\b(?:overall|needless\s+to\s+say|at\s+the\s+end\s+of\s+the\s+day)\b",
            ]
            .iter()
            .map(|s| r(s))
            .collect::<Option<_>>()?,
            slop: r(r"(?i)\b(?:delve|tapestry|seamless(?:ly)?|effortless(?:ly)?|underscore[sd]?|a\s+testament\s+to|navigate\s+the\s+complexit|in\s+the\s+realm\s+of|it'?s\s+worth\s+noting|multifacet|pivotal|robust\s+solution|unleash|blazing|lightning[-\s]?fast|turnkey|holistic|best-in-class|cutting-edge|next-gen(?:eration)?|world-class|myriad|plethora|leverage|utilize|empower)\b")?,
            hedge: r(r"(?i)\b(?:pode\s+ser\s+que|talvez|de\s+certa\s+forma|de\s+alguma\s+forma|de\s+algum\s+modo|arguably|somewhat|it\s+could\s+be\s+argued|generally\s+speaking|kind\s+of|sort\s+of|it(?:'?s|\s+is)\s+important\s+to\s+note|you\s+m(?:ay|ight)\s+want\s+to)\b")?,
            transicao: r(r"(?i)\b(?:furthermore|moreover|additionally|além\s+disso|ademais|outrossim)\b")?,
            // "Sustenta, em síntese, que..." é relato da peça, não transição vazia.
            relato_em_sintese: r(r"(?i)\b(?:sustent\w+|alegand\w+|aduzind\w+|afirmand\w+|argu\w+|narrand\w+|requerend\w+|defendend\w+)[^.]{0,40}\bem\s+s[íi]ntese\b")?,
            aspas: [r#""[^"]{0,2000}""#, r"«[^»]{0,2000}»", r"“[^”]{0,2000}”"]
                .iter()
                .map(|s| r(s))
                .collect::<Option<_>>()?,
        })
    })
    .as_ref()
}

/// Avalia o texto. Pesos: preâmbulo 3, clichê 2, excesso de conectivos 2, transição vazia e
/// hedging 1 cada.
pub fn avaliar(texto: &str) -> Voz {
    let Some(p) = padroes() else {
        // Sem os padrões não dá para dizer que está limpo.
        return Voz {
            pontos: 1,
            achados: vec![Achado {
                tipo: "indisponivel",
                trecho: String::new(),
            }],
        };
    };
    let mut s = texto.to_string();
    for re in &p.aspas {
        s = re
            .replace_all(&s, |c: &regex::Captures| " ".repeat(c[0].len()))
            .into_owned();
    }
    let mut achados = Vec::new();
    let mut achado = |tipo, m: regex::Match| {
        achados.push(Achado {
            tipo,
            trecho: m.as_str().trim().to_string(),
        })
    };
    if let Some(m) = p.preambulo.find(&s) {
        achado("preambulo", m);
    }
    for re in &p.filler {
        // Isento só o "em síntese" que está dentro de um relato ("sustenta, em síntese,
        // que..."); outro relato no texto não isenta este. O primeiro não isento conta.
        let isento = |m: &regex::Match| {
            m.as_str().to_lowercase().contains("em s")
                && p.relato_em_sintese
                    .find_iter(&s)
                    .any(|r| r.start() <= m.start() && m.end() <= r.end())
        };
        if let Some(m) = re.find_iter(&s).find(|m| !isento(m)) {
            achado("filler", m);
        }
    }
    if let Some(m) = p.slop.find(&s) {
        achado("slop", m);
    }
    if let Some(m) = p.hedge.find(&s) {
        achado("hedge", m);
    }
    let conectivos = p.transicao.find_iter(&s).count();
    if conectivos >= 3 {
        achados.push(Achado {
            tipo: "transicao-excesso",
            trecho: format!("{conectivos}×"),
        });
    }
    let pontos = achados
        .iter()
        .map(|a| match a.tipo {
            "preambulo" => 3,
            "slop" | "transicao-excesso" => 2,
            _ => 1,
        })
        .sum();
    Voz { pontos, achados }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tipos(t: &str) -> Vec<&'static str> {
        avaliar(t).achados.into_iter().map(|a| a.tipo).collect()
    }

    #[test]
    fn texto_limpo() {
        let v = avaliar("Julgo procedente o pedido. Condeno a ré ao pagamento de R$ 1.000,00.");
        assert_eq!(v.pontos, 0);
    }

    #[test]
    fn acha_as_marcas() {
        assert_eq!(tipos("Claro! Vou explicar o caso."), ["preambulo"]);
        assert_eq!(
            tipos("É importante ressaltar que o prazo venceu."),
            ["filler"]
        );
        assert_eq!(tipos("Talvez o autor tenha razão."), ["hedge"]);
        assert_eq!(
            tipos("Além disso, a prova. Ademais, o laudo. Outrossim, a perícia."),
            ["transicao-excesso"]
        );
        assert_eq!(avaliar("Claro! Talvez.").pontos, 4);
    }

    #[test]
    fn citacao_e_relato_ficam_de_fora() {
        assert!(tipos("A testemunha disse: \"talvez eu tenha visto\".").is_empty());
        assert!(tipos("O autor sustenta, em síntese, que não houve entrega.").is_empty());
        assert_eq!(tipos("Em síntese, o pedido procede."), ["filler"]);
        assert_eq!(
            tipos("O autor sustenta, em síntese, que X.\nEm síntese, o pedido procede."),
            ["filler"]
        );
    }
}
