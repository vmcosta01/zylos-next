//! F89.5: frases de registros diferentes que respondem à mesma pergunta com valores diferentes.
//!
//! Aqui só se compara palavra e número, sem modelo. Por isso nada aqui diz que há contradição:
//! aponta as frases, e quem lê (o bot ou a pessoa) decide se uma substituiu a outra.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use regex::Regex;

use crate::citacao::numeros;

/// Uma frase fica se cobrir pelo menos esta parte do que a melhor frase cobre da pergunta.
const PERTO_DA_MELHOR: f64 = 0.5;
/// Cobertura mínima da pergunta para uma frase valer a comparação.
const MINIMO: f64 = 0.3;
/// Pedido mais longo que isto não é uma pergunta sobre uma coisa só.
const MAX_PALAVRAS: usize = 60;

/// Palavras de toda pergunta, que não dizem do que ela trata. Sem acento e em minúsculas.
const VAZIAS: &[&str] = &[
    "ainda",
    "algum",
    "atual",
    "atualmente",
    "como",
    "com",
    "das",
    "data",
    "dele",
    "dia",
    "dos",
    "ela",
    "ele",
    "era",
    "essa",
    "esse",
    "esta",
    "este",
    "foi",
    "hoje",
    "isso",
    "mais",
    "nao",
    "nas",
    "nos",
    "numero",
    "onde",
    "para",
    "pela",
    "pelo",
    "por",
    "qual",
    "quais",
    "quando",
    "quanta",
    "quantas",
    "quanto",
    "quantos",
    "que",
    "quem",
    "ser",
    "seu",
    "sobre",
    "sua",
    "tem",
    "uma",
    "vale",
    "valor",
];

/// Uma frase e a posição do trecho de onde ela saiu.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frase<'a> {
    pub trecho: usize,
    pub texto: &'a str,
    nota: f64,
}

fn sem_acento(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        c => c,
    }
}

/// O começo de cada palavra que diz algo, para `desligado` e `desligamento` se encontrarem.
fn palavras(t: &str) -> BTreeSet<String> {
    t.to_lowercase()
        .chars()
        .map(sem_acento)
        .collect::<String>()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| p.chars().count() > 2 && !VAZIAS.contains(p))
        .map(|p| p.chars().take(5).collect())
        .collect()
}

/// As frases do texto. O ponto de `R$ 3.218,40` e o de `art. 5` não terminam frase.
fn frases(t: &str) -> impl Iterator<Item = &str> {
    static FIM: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"\n+|[.!?]["”]?\s+(?:["“]?\p{Lu})"#).expect("regex fixa"));
    let mut cortes = vec![0];
    for m in FIM.find_iter(t) {
        // A letra (e as aspas) que abre a frase seguinte fica nela.
        let abre = m
            .as_str()
            .trim_end_matches(|c: char| c.is_uppercase() || "\"“".contains(c));
        cortes.push(m.start() + abre.len());
    }
    cortes.push(t.len());
    (1..cortes.len())
        .map(move |i| t[cortes[i - 1]..cortes[i]].trim())
        .filter(|f| f.chars().count() > 15)
}

/// As palavras da pergunta que aparecem nos trechos, com o peso de cada uma.
fn pesos(pergunta: &str, trechos: &[&str]) -> Vec<(String, f64)> {
    if pergunta.split_whitespace().count() > MAX_PALAVRAS {
        return Vec::new();
    }
    let dos_trechos: Vec<_> = trechos.iter().map(|t| palavras(t)).collect();
    // Palavra que está em todo trecho (o nome do cliente) pesa pouco.
    palavras(pergunta)
        .into_iter()
        .filter_map(|p| {
            let em = dos_trechos.iter().filter(|t| t.contains(&p)).count();
            (em > 0).then(|| (p, 1.0 - em as f64 / (trechos.len() + 1) as f64))
        })
        .collect()
}

/// As frases que falam do que foi perguntado, na ordem dos trechos.
fn candidatas<'a>(pesos: &[(String, f64)], trechos: &[&'a str]) -> Vec<Frase<'a>> {
    let total: f64 = pesos.iter().map(|(_, x)| x).sum();
    let mut achadas = Vec::new();
    for (trecho, t) in trechos.iter().copied().enumerate() {
        for texto in frases(t) {
            let da_frase = palavras(texto);
            let tem = pesos.iter().filter(|(p, _)| da_frase.contains(p));
            let nota = tem.map(|(_, x)| x).sum::<f64>() / total;
            // Sem palavra em comum o total é zero e a nota não é número.
            if nota >= MINIMO {
                achadas.push(Frase {
                    trecho,
                    texto,
                    nota,
                });
            }
        }
    }
    let melhor = achadas.iter().map(|f| f.nota).fold(0.0, f64::max);
    achadas.retain(|f| f.nota >= PERTO_DA_MELHOR * melhor);
    achadas
}

/// A melhor frase de cada trecho que fala do que foi perguntado, da mais próxima para a mais
/// distante, no máximo `max`. Menos de duas não dá para comparar, e a lista vem vazia.
pub fn lado_a_lado<'a>(pergunta: &str, trechos: &[&'a str], max: usize) -> Vec<Frase<'a>> {
    let mut todas = candidatas(&pesos(pergunta, trechos), trechos);
    todas.sort_by(|a, b| b.nota.total_cmp(&a.nota));
    let mut melhores: Vec<Frase> = Vec::new();
    for f in todas {
        // Trechos vizinhos repetem o fim um do outro.
        let repetida = |m: &Frase| m.trecho == f.trecho || m.texto.contains(f.texto);
        if melhores.len() < max && !melhores.iter().any(repetida) {
            melhores.push(f);
        }
    }
    if melhores.len() < 2 {
        melhores.clear();
    }
    melhores
}

/// Os valores do texto com o tipo de cada um: dinheiro, data, porcentagem ou a coisa contada.
fn valores(t: &str) -> BTreeSet<(String, String)> {
    static RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)R\$\s*(?<reais>\d+(?:[.,]\d+)*)|\b(?<data>\d{1,2}/\d{1,2}/\d{4})\b|(?<cento>\d+(?:[.,]\d+)?)\s*%|\b(?<n>\d+(?:[.,]\d+)*)\s+(?<coisa>\p{L}{4,})",
        )
        .expect("regex fixa")
    });
    let numero = |n: &str| numeros(n).into_iter().next().unwrap_or_default();
    RE.captures_iter(t)
        .filter_map(|c| {
            let grupo = |g| c.name(g).map(|m| m.as_str());
            if let Some(n) = grupo("reais") {
                return Some(("R$".to_string(), numero(n)));
            }
            if let Some(d) = grupo("data") {
                let partes: Vec<_> = d.split('/').map(|p| p.trim_start_matches('0')).collect();
                return Some(("data".into(), partes.join("/")));
            }
            if let Some(n) = grupo("cento") {
                return Some(("%".into(), numero(n)));
            }
            let coisa = palavras(grupo("coisa")?).into_iter().next()?;
            Some((coisa, numero(grupo("n")?)))
        })
        .collect()
}

/// A frase diz que a coisa mudou. "Valor atualizado" sozinho não diz: pode ser só a conta do mês.
fn diz_que_mudou(frase: &str) -> bool {
    static MUDOU: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"\b(?:mud(?:ou|aram)|(?:alter|atualiz|remarc|adi|reajust|corrig|substitu|revis)[ai]d[oa]s? (?:para|por)|pass(?:a|ou|am|aram) (?:a|para)|agora|nov[oa]s? (?:valor|data|prazo|horario|percentual)|daqui para a frente)\b",
        )
        .expect("regex fixa")
    });
    let frase: String = frase.to_lowercase().chars().map(sem_acento).collect();
    MUDOU.find_iter(&frase).any(|m| {
        !["nao ", "nao foi "]
            .iter()
            .any(|n| frase[..m.start()].ends_with(n))
    })
}

/// Dia `AAAA-MM-DD` do começo da data, se ela começa assim.
pub(crate) fn dia(data: &str) -> Option<&str> {
    let dia = data.get(..10)?;
    let certo = |(i, c): (usize, char)| match i {
        4 | 7 => c == '-',
        _ => c.is_ascii_digit(),
    };
    dia.char_indices().all(certo).then_some(dia)
}

/// As frases de `trechos` que dão outro valor para o que a resposta diz, e que ela não mostra.
/// `citado[i]` diz se a resposta cita o trecho `i`: só o que ela tirou de lá é comparado.
/// `datas[i]` é a data dele: o valor antigo que o registro citado diz ter mudado não é apontado.
pub fn outros_valores<'a>(
    pergunta: &str,
    resposta: &str,
    trechos: &[&'a str],
    datas: &[&str],
    citado: &[bool],
) -> Vec<Frase<'a>> {
    let ditos = valores(resposta);
    if ditos.is_empty() {
        return Vec::new();
    }
    let pesos = pesos(pergunta, trechos);
    let frases: Vec<_> = candidatas(&pesos, trechos)
        .into_iter()
        .map(|f| (f, valores(f.texto), palavras(f.texto)))
        .collect();
    let usadas: Vec<_> = frases
        .iter()
        .filter(|(f, v, _)| citado.get(f.trecho) == Some(&true) && !v.is_disjoint(&ditos))
        .collect();
    let data = |f: &Frase| datas.get(f.trecho).and_then(|d| dia(d));
    let substituiu = |nova: &Frase, velha: &Frase| {
        diz_que_mudou(nova.texto)
            && data(nova)
                .zip(data(velha))
                .is_some_and(|(nova, velha)| velha < nova)
    };
    let mut outras: Vec<Frase> = Vec::new();
    for (f, v, p) in &frases {
        let diverge = |(u, uv, up): &(Frase, BTreeSet<(String, String)>, BTreeSet<String>)| {
            // Falam da mesma coisa: duas palavras em comum, ou uma que é o assunto da pergunta.
            let assunto = |c: &String| pesos.iter().any(|(q, x)| q == c && *x >= 0.5);
            u.trecho != f.trecho
                && (up.intersection(p).count() >= 2 || up.intersection(p).any(assunto))
                && uv
                    .intersection(&ditos)
                    .any(|(tipo, _)| v.iter().any(|(t, _)| t == tipo))
        };
        if v.is_disjoint(&ditos)
            && usadas.iter().any(|u| diverge(u))
            && !usadas.iter().any(|u| diverge(u) && substituiu(&u.0, f))
            && !outras
                .iter()
                .any(|o| o.texto.contains(f.texto) || f.texto.contains(o.texto))
        {
            outras.push(*f);
        }
    }
    outras
}

/// Um valor da resposta e a frase de outro trecho que talvez diga outro valor para a mesma coisa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Suspeita<'a> {
    /// O trecho citado de onde o valor da resposta saiu.
    pub citado: usize,
    /// O trecho da frase.
    pub outro: usize,
    pub frase: &'a str,
}

/// Tudo o que é contado vale como um tipo só: "6 parcelas" e "8 prestações" se comparam.
fn tipo_largo(tipo: &str) -> &str {
    match tipo {
        "R$" | "data" | "%" => tipo,
        _ => "conta",
    }
}

/// As frases com outro valor do mesmo tipo que a resposta tirou de um trecho citado, das mais
/// parecidas com a pergunta para as menos, no máximo `max`. Ao contrário de [`outros_valores`],
/// não exige palavra em comum ("casa" e "imóvel"): quem diz se é a mesma coisa é um segundo modelo.
pub fn suspeitas<'a>(
    pergunta: &str,
    resposta: &str,
    trechos: &[&'a str],
    citado: &[bool],
    max: usize,
) -> Vec<Suspeita<'a>> {
    let ditos = valores(resposta);
    let assunto = palavras(&format!("{pergunta} {resposta}"));
    let citados: Vec<(usize, BTreeSet<(String, String)>)> = trechos
        .iter()
        .enumerate()
        .filter(|(i, _)| citado.get(*i) == Some(&true))
        .map(|(i, t)| (i, valores(t).intersection(&ditos).cloned().collect()))
        .collect();
    let mut achadas: Vec<(usize, Suspeita)> = Vec::new();
    for (outro, t) in trechos.iter().copied().enumerate() {
        for frase in frases(t) {
            let v = valores(frase);
            let de = citados.iter().find(|(i, usados)| {
                *i != outro
                    && usados.iter().any(|(usado, _)| {
                        let mut deste = v
                            .iter()
                            .filter(|(tipo, _)| tipo_largo(tipo) == tipo_largo(usado))
                            .peekable();
                        deste.peek().is_some() && deste.all(|x| !ditos.contains(x))
                    })
            });
            let Some((citado, _)) = de else { continue };
            // Trechos vizinhos repetem o fim um do outro.
            if !achadas.iter().any(|(_, s)| s.frase.contains(frase)) {
                let citado = *citado;
                achadas.push((
                    palavras(frase).intersection(&assunto).count(),
                    Suspeita {
                        citado,
                        outro,
                        frase,
                    },
                ));
            }
        }
    }
    achadas.sort_by_key(|(comuns, _)| std::cmp::Reverse(*comuns));
    achadas.into_iter().take(max).map(|(_, s)| s).collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    const PERGUNTA: &str = "Quantas horas extras por mês o motorista fazia?";
    const PETICAO: &str = "Petição inicial do caso. O autor relata que fazia, em média, 41 horas por mês além do horário normal, sem o adicional.";
    const EMPRESA: &str = "Conversa com a empresa. Ela afirmou que o motorista fazia 29 horas por mês além do horário normal.";
    const OUTRA: &str = "A audiência foi marcada para 02/10/2026. O motorista leva 3 testemunhas.";

    #[test]
    fn frase_nao_acaba_no_ponto_do_numero() {
        let f: Vec<_> = frases("Ele recebia R$ 3.218,40 por mês. \"Agora mudou\", disse ele.\nFim da conversa de hoje.").collect();
        assert_eq!(
            f,
            [
                "Ele recebia R$ 3.218,40 por mês.",
                "\"Agora mudou\", disse ele.",
                "Fim da conversa de hoje."
            ]
        );
    }

    #[test]
    fn poe_lado_a_lado_so_o_que_responde_a_pergunta() {
        let l = lado_a_lado(PERGUNTA, &[OUTRA, PETICAO, EMPRESA], 4);
        let trechos: BTreeSet<_> = l.iter().map(|f| f.trecho).collect();
        assert_eq!(trechos, BTreeSet::from([1, 2]), "{l:?}");
        assert!(l.iter().all(|f| f.texto.contains("horas por mês")), "{l:?}");
        assert!(lado_a_lado(PERGUNTA, &[OUTRA, PETICAO], 4).is_empty());
        assert!(lado_a_lado("", &[PETICAO, EMPRESA], 4).is_empty());
    }

    #[test]
    fn aponta_o_outro_valor_que_a_resposta_calou() {
        let t = [PETICAO, EMPRESA, OUTRA];
        let o = outros_valores(
            PERGUNTA,
            "Fazia 29 horas por mês.",
            &t,
            &[],
            &[false, true, false],
        );
        assert_eq!(o.len(), 1, "{o:?}");
        assert!(o[0].trecho == 0 && o[0].texto.contains("41 horas"), "{o:?}");
        // Mostrou os dois, não citou de onde tirou, ou não deu valor nenhum: nada a apontar.
        for (resposta, citado) in [
            (
                "São 41 horas na petição e 29 horas na conversa.",
                [true, true, false],
            ),
            ("Fazia 29 horas por mês.", [false, false, true]),
            ("Não achei.", [true, true, true]),
        ] {
            assert!(
                outros_valores(PERGUNTA, resposta, &t, &[], &citado).is_empty(),
                "{resposta}"
            );
        }
    }

    #[test]
    fn suspeita_nao_depende_das_mesmas_palavras() {
        let casa = "A Celina fechou a venda da casa por R$ 410.000,00 em 4 parcelas.";
        let imovel = "Assinado em 02/03/2026. O imóvel foi transferido por R$ 365.000,00. Pagamento em 6 prestações.";
        let igual = "O preço da casa foi de R$ 410.000,00, sendo R$ 50.000,00 de entrada.";
        let t = [casa, imovel, igual];
        let achar = |resposta: &str, citado: [bool; 3], max| {
            suspeitas("Por quanto vendeu a casa?", resposta, &t, &citado, max)
                .iter()
                .map(|s| (s.citado, s.outro, s.frase))
                .collect::<Vec<_>>()
        };
        let preco = (0, 1, "O imóvel foi transferido por R$ 365.000,00.");
        let vezes = (0, 1, "Pagamento em 6 prestações.");
        let so_a_casa = [true, false, false];
        assert_eq!(achar("Por R$ 410.000,00.", so_a_casa, 8), [preco]);
        let com_vezes = "Por R$ 410.000,00 em 4 parcelas.";
        assert_eq!(achar(com_vezes, so_a_casa, 8), [preco, vezes]);
        assert_eq!(achar(com_vezes, so_a_casa, 1).len(), 1);
        // Mostrou os dois, não citou, ou o valor não saiu do trecho citado.
        let dois = "R$ 410.000,00 numa e R$ 365.000,00 na outra.";
        assert!(achar(dois, so_a_casa, 8).is_empty());
        assert!(achar("Por R$ 410.000,00.", [false; 3], 8).is_empty());
        assert!(achar("Por R$ 1,00.", so_a_casa, 8).is_empty());
    }

    #[test]
    fn valor_que_o_registro_citado_diz_ter_mudado_nao_e_apontado() {
        let pergunta = "Qual é o valor atual da reforma do telhado?";
        let antes = "O orçamento da reforma do telhado foi estimado em R$ 48.000,00.";
        let mudou =
            "O valor da reforma do telhado mudou depois da cotação e agora vale R$ 72.500,00.";
        let seco = "O orçamento da reforma do telhado é de R$ 72.500,00.";
        let apontadas = |novo: &str, datas: [&str; 2], resposta: &str, citado: [bool; 2]| {
            outros_valores(pergunta, resposta, &[antes, novo], &datas, &citado).len()
        };
        let em_ordem = ["2026-03-10", "2026-04-18T09:00:00Z"];
        let nova = "Custa R$ 72.500,00.";
        assert_eq!(apontadas(mudou, em_ordem, nova, [false, true]), 0);
        // Quem deu o valor antigo ainda precisa saber que ele mudou.
        let velha = "Custa R$ 48.000,00.";
        assert_eq!(apontadas(mudou, em_ordem, velha, [true, false]), 1);
        // Ninguém disse que mudou, o outro registro é mais novo ou do mesmo dia, ou falta a data.
        assert_eq!(apontadas(seco, em_ordem, nova, [false, true]), 1);
        assert_eq!(
            apontadas(mudou, ["2026-04-18", "2026-04-18"], nova, [false, true]),
            1
        );
        assert_eq!(apontadas(mudou, ["", "2026-04-18"], nova, [false, true]), 1);
        assert!(!diz_que_mudou("O valor não mudou: são R$ 10,00."));
        assert!(!diz_que_mudou(
            "O valor atualizado da dívida é de R$ 10,00."
        ));
    }

    #[test]
    fn valor_igual_escrito_de_outro_jeito_nao_e_outro_valor() {
        assert_eq!(
            valores("R$ 1.500,00 em 05/02/2026"),
            valores("R$ 1500 em 5/2/2026")
        );
        assert_ne!(valores("5% ao mês"), valores("5 parcelas"));
    }
}
