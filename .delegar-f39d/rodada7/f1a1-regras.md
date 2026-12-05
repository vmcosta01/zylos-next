Você é um engenheiro Rust sênior do zylos-next (workspace Rust 2021, rust-version 1.82). Um revisor independente e o compilador acharam problemas no código abaixo. Corrija SÓ os problemas listados, sem reescrever o resto. Regras: só Rust; identificadores e comentários em português sem acento nos identificadores; sem unsafe; sem unwrap/expect fora de testes; nada de crate nova; testes determinísticos e sem rede; sem dados pessoais; clippy limpo; não use APIs instáveis (nada de `str::as_str`).

FORMATO DA RESPOSTA (obrigatório, o transporte perde linhas curtas, por isso cada edição vai numa linha só):
Responda SÓ com linhas JSON (JSONL), uma por edição, sem cerca de código, sem texto antes ou depois:
{"arquivo":"caminho/do/arquivo.rs","antes":"trecho EXATO do arquivo atual","depois":"trecho novo"}
- "antes": linhas inteiras copiadas exatamente (espaços inclusive), o menor trecho que seja ÚNICO no arquivo; quebras de linha como \n dentro da string JSON.
- "depois": o trecho novo completo, sem omitir linhas.
- Para criar um arquivo novo: {"arquivo":"caminho","novo":"conteúdo completo"}.
- Para acrescentar no fim de um arquivo: {"arquivo":"caminho","fim":"texto"}.
- Na última linha, opcional: {"notas":"até 3 frases"}.

=== ESPECIFICAÇÃO ORIGINAL ===
TAREFA:
Item F39.61 (inspirado no memex): toda memória gravada carrega TIPO e CONFIANÇA, e as preferências e decisões voltam primeiro no contexto.

Crie `crates/zylos-evolucao/src/tipo_memoria.rs` com:
- `pub enum TipoMemoria { Preferencia, Decisao, Correcao, Descoberta, Problema, Fato }` (serde rename_all lowercase; `as_str()`, `FromStr` aceitando também sem acento: "preferência", "decisão", "correção").
- `pub struct Classificacao { pub tipo: TipoMemoria, pub confianca: f32 }` (confiança 0.0..=1.0).
- `pub fn classificar(texto: &str) -> Classificacao`: classificador por regras, sem modelo, pt-BR e inglês. Normalize (minúsculas, sem acento). Pistas: preferência ("prefere", "gosta de", "não gosta", "sempre quer", "prefers", "likes", "wants ... always"); decisão ("decidiu", "decidimos", "ficou decidido", "vamos usar", "escolheu", "decided", "we will use", "chose"); correção ("na verdade", "corrigiu", "não é X, é Y", "actually", "correction"); problema ("erro", "falha", "bug", "quebra", "não funciona", "trava", "error", "fails", "broken", "crash"); descoberta ("descobriu", "a causa era", "o motivo era", "resolvido ao", "funciona quando", "turns out", "root cause", "fixed by", "the cause was"). Caso ambíguo problema→descoberta: frase que cita um erro E a causa/correção ("o build falhava porque faltava a feature X", "the crash was caused by Y") é Descoberta, não Problema. Sem pista: Fato com confiança 0.5. Confiança maior quando a pista é forte ou há mais de uma pista do mesmo tipo; menor quando há pistas de tipos diferentes.
- `pub fn prioridade(t: TipoMemoria) -> u8` (menor = vem antes no contexto): Preferencia 0, Decisao 1, Correcao 2, Descoberta 3, Problema 4, Fato 5.
- Testes no próprio arquivo (`#[cfg(test)] mod testes`) com um conjunto fixo de EXATAMENTE 100 frases rotuladas (`const CASOS: &[(&str, TipoMemoria)]`), metade pt-BR e metade inglês, com pelo menos 12 de cada tipo e pelo menos 10 casos ambíguos problema→descoberta. O teste `acerto_minimo` calcula a taxa de acerto e falha se < 0.90, imprimindo as frases erradas. Outros testes: confiança sempre em 0..=1; texto vazio vira Fato; FromStr de ida e volta.
Frases genéricas, sem nomes de pessoas.

=== PROBLEMAS A CORRIGIR (só as regras; NÃO mexa na lista CASOS, outro colega cuida dela) ===
1. A pista "wants" sozinha gera falso positivo; preferência em inglês só com "wants" quando a frase também tem "always" (ou com "prefers", "likes", "doesn't like", "would rather").
2. Falta o padrão de correção "não é X, é Y" / "nao e X, e Y" / "it's not X, it's Y" / "is not X but Y" (negação seguida de afirmação na mesma frase).
3. A regra de ambiguidade vale sempre que houver pista de problema E pista de descoberta/causa (inclusive "porque"/"because"/"caused by" quando há pista de problema), independente de qual tipo teve mais pistas. "porque" sem pista de problema não conta como descoberta.
4. clippy: use `sort_by_key` onde o clippy pede (linha ~88).

=== crates/zylos-evolucao/src/tipo_memoria.rs (atual) ===
use serde::{Deserialize, Serialize};
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TipoMemoria {
    Preferencia,
    Decisao,
    Correcao,
    Descoberta,
    Problema,
    Fato,
}

impl TipoMemoria {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Preferencia => "preferencia",
            Self::Decisao => "decisao",
            Self::Correcao => "correcao",
            Self::Descoberta => "descoberta",
            Self::Problema => "problema",
            Self::Fato => "fato",
        }
    }
}

impl FromStr for TipoMemoria {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match normalizar(s).as_str() {
            "preferencia" => Ok(Self::Preferencia),
            "decisao" => Ok(Self::Decisao),
            "correcao" => Ok(Self::Correcao),
            "descoberta" => Ok(Self::Descoberta),
            "problema" => Ok(Self::Problema),
            "fato" => Ok(Self::Fato),
            _ => Err(format!("tipo desconhecido: {s}")),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Classificacao {
    pub tipo: TipoMemoria,
    pub confianca: f32,
}

fn normalizar(texto: &str) -> String {
    texto
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ã' | 'â' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' | 'ü' => 'u',
            'ç' => 'c',
            _ => c,
        })
        .collect()
}

fn contar_pistas(texto: &str, pistas: &[&str]) -> u32 {
    pistas.iter().filter(|p| texto.contains(**p)).count() as u32
}

pub fn classificar(texto: &str) -> Classificacao {
    let n = normalizar(texto);
    if n.trim().is_empty() {
        return Classificacao { tipo: TipoMemoria::Fato, confianca: 0.5 };
    }

    let pref = contar_pistas(&n, &["prefere", "gosta de", "nao gosta", "sempre quer", "prefers", "likes", "wants"]);
    let dec = contar_pistas(&n, &["decidiu", "decidimos", "ficou decidido", "vamos usar", "escolheu", "decided", "we will use", "chose"]);
    let cor = contar_pistas(&n, &["na verdade", "corrigiu", "nao e", "actually", "correction"]);
    let prob = contar_pistas(&n, &["erro", "falha", "bug", "quebra", "nao funciona", "trava", "error", "fails", "broken", "crash"]);
    let desc = contar_pistas(&n, &["descobriu", "a causa era", "o motivo era", "resolvido ao", "funciona quando", "turns out", "root cause", "fixed by", "the cause was", "porque", "caused by"]);

    let mut contagens = [
        (TipoMemoria::Preferencia, pref),
        (TipoMemoria::Decisao, dec),
        (TipoMemoria::Correcao, cor),
        (TipoMemoria::Descoberta, desc),
        (TipoMemoria::Problema, prob),
    ];
    contagens.sort_by(|a, b| b.1.cmp(&a.1));

    let tipos_com_pista: Vec<_> = contagens.iter().filter(|(_, c)| *c > 0).collect();

    if tipos_com_pista.is_empty() {
        return Classificacao { tipo: TipoMemoria::Fato, confianca: 0.5 };
    }

    let melhor_tipo = tipos_com_pista[0].0;
    let melhor_cont = tipos_com_pista[0].1;

    // Ambiguidade problema + descoberta vira descoberta
    let tipo_final = if melhor_tipo == TipoMemoria::Problema && desc > 0 {
        TipoMemoria::Descoberta
    } else {
        melhor_tipo
    };

    let total_pistas: u32 = tipos_com_pista.iter().map(|(_, c)| c).sum();
    let tipos_distintos = tipos_com_pista.len() as u32;

    let confianca = if tipos_distintos <= 1 {
        (0.7 + (melhor_cont as f32 - 1.0) * 0.1).clamp(0.5, 1.0)
    } else {
        let base = 0.5 + (melhor_cont as f32 / total_pistas as f32) * 0.4;
        base.clamp(0.3, 0.9)
    };

    Classificacao { tipo: tipo_final, confianca }
}

pub fn prioridade(t: TipoMemoria) -> u8 {
    match t {
        TipoMemoria::Preferencia => 0,
        TipoMemoria::Decisao => 1,
        TipoMemoria::Correcao => 2,
        TipoMemoria::Descoberta => 3,
        TipoMemoria::Problema => 4,
        TipoMemoria::Fato => 5,
    }
}

#[cfg(test)]
mod testes {
    use super::*;


    #[test]
    fn acerto_minimo() {
        let mut erros = 0;
        let mut falhas = Vec::new();
        for &(frase, esperado) in CASOS {
            let res = classificar(frase);
            if res.tipo != esperado {
                erros += 1;
                falhas.push((frase, esperado, res.tipo));
            }
        }
        let total = CASOS.len() as f32;
        let taxa = (total - erros as f32) / total;
        if taxa < 0.90 {
            for (f, esp, obt) in &falhas {
                eprintln!("ERRO: '{f}' esperado={esp:?} obtido={obt:?}");
            }
            panic!("taxa de acerto {taxa:.2} abaixo de 0.90 ({erros} erros)");
        }
    }

    #[test]
    fn confianca_no_intervalo() {
        for &(frase, _) in CASOS {
            let c = classificar(frase);
            assert!(
                (0.0..=1.0).contains(&c.confianca),
                "confianca fora do intervalo para: {frase}"
            );
        }
    }

    #[test]
    fn texto_vazio_e_fato() {
        let c = classificar("");
        assert_eq!(c.tipo, TipoMemoria::Fato);
        assert!((c.confianca - 0.5).abs() < f32::EPSILON);
        let c2 = classificar("   ");
        assert_eq!(c2.tipo, TipoMemoria::Fato);
    }

    #[test]
    fn from_str_ida_e_volta() {
        let tipos = [
            TipoMemoria::Preferencia,
            TipoMemoria::Decisao,
            TipoMemoria::Correcao,
            TipoMemoria::Descoberta,
            TipoMemoria::Problema,
            TipoMemoria::Fato,
        ];
        for t in tipos {
            let s = t.as_str();
            let parsed: TipoMemoria = s.parse().unwrap_or_else(|_| panic!("falha ao parsear {s}"));
            assert_eq!(parsed, t);
        }
        // Com acento
        assert_eq!("preferência".parse::<TipoMemoria>().unwrap(), TipoMemoria::Preferencia);
        assert_eq!("decisão".parse::<TipoMemoria>().unwrap(), TipoMemoria::Decisao);
        assert_eq!("correção".parse::<TipoMemoria>().unwrap(), TipoMemoria::Correcao);
    }
}
