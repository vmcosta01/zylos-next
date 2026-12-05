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
=== PROBLEMAS A CORRIGIR ===
1. tipo_memoria.rs: a pista "wants" sozinha gera falso positivo; preferência em inglês só com "wants" quando a frase também tem "always" (ou "prefers", "likes", "doesn't like", "would rather").
2. tipo_memoria.rs: falta o padrão de correção "não é X, é Y" / "nao e X, e Y" / "it's not X, it's Y" / "is not X but Y" (detecte negação seguida de afirmação na mesma frase).
3. tipo_memoria.rs: a regra de ambiguidade deve valer sempre que houver pista de problema E pista de descoberta/causa (inclusive "porque"/"because"/"caused by" quando acompanham uma pista de problema), independente de qual tipo teve mais pistas. "porque" sem pista de problema não conta como descoberta.
4. tipo_memoria.rs: o conjunto de 100 casos tem de ter pelo menos 12 de cada um dos seis tipos (contando os ambíguos como Descoberta) e incluir frases pt-BR com acento de verdade. Adicione um teste que conta os casos por tipo e falha se algum tiver menos de 12, e que confere que são exatamente 100. A taxa de acerto continua >= 0.90.
6. clippy: em tipo_memoria.rs linha ~88 use `sort_by_key` em vez de `sort_by` onde o clippy pede.

(Corrija só tipo_memoria.rs; o item 5 é de outro colega.)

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

    const CASOS: &[(&str, TipoMemoria)] = &[
        // pt-BR preferencia (8)
        ("o usuario prefere tema escuro", TipoMemoria::Preferencia),
        ("ela gosta de usar vim", TipoMemoria::Preferencia),
        ("ele nao gosta de indentacao com espacos", TipoMemoria::Preferencia),
        ("o time sempre quer revisao rapida", TipoMemoria::Preferencia),
        ("a equipe prefere testes unitarios", TipoMemoria::Preferencia),
        ("ele sempre quer respostas curtas", TipoMemoria::Preferencia),
        ("o sistema prefere cache local", TipoMemoria::Preferencia),
        ("ela gosta de logs detalhados", TipoMemoria::Preferencia),
        // pt-BR decisao (8)
        ("o time decidiu migrar para rust", TipoMemoria::Decisao),
        ("decidimos usar postgres", TipoMemoria::Decisao),
        ("ficou decidido que o deploy sera diario", TipoMemoria::Decisao),
        ("vamos usar tokio para async", TipoMemoria::Decisao),
        ("a equipe escolheu o formato json", TipoMemoria::Decisao),
        ("decidimos manter a api v1", TipoMemoria::Decisao),
        ("ficou decidido adiar o lancamento", TipoMemoria::Decisao),
        ("vamos usar redis no cache", TipoMemoria::Decisao),
        // pt-BR correcao (8)
        ("na verdade o limite e cem", TipoMemoria::Correcao),
        ("ele corrigiu o valor da taxa", TipoMemoria::Correcao),
        ("nao e azul, e verde", TipoMemoria::Correcao),
        ("na verdade a porta e 8080", TipoMemoria::Correcao),
        ("ela corrigiu o caminho do arquivo", TipoMemoria::Correcao),
        ("nao e get, e post", TipoMemoria::Correcao),
        ("na verdade usamos outro banco", TipoMemoria::Correcao),
        ("ele corrigiu a formula de calculo", TipoMemoria::Correcao),
        // pt-BR descoberta (8)
        ("descobriu que o modulo estava faltando", TipoMemoria::Descoberta),
        ("a causa era um loop infinito", TipoMemoria::Descoberta),
        ("o motivo era a falta de memoria", TipoMemoria::Descoberta),
        ("resolvido ao atualizar a dependencia", TipoMemoria::Descoberta),
        ("funciona quando o cache e limpo", TipoMemoria::Descoberta),
        ("descobriu uma nova forma de parsear", TipoMemoria::Descoberta),
        ("a causa era o encoding errado", TipoMemoria::Descoberta),
        ("resolvido ao trocar a ordem dos passos", TipoMemoria::Descoberta),
        // pt-BR problema (8)
        ("ocorreu um erro na compilacao", TipoMemoria::Problema),
        ("houve uma falha no teste", TipoMemoria::Problema),
        ("encontraram um bug no parser", TipoMemoria::Problema),
        ("a aplicacao quebra ao iniciar", TipoMemoria::Problema),
        ("o servico nao funciona em producao", TipoMemoria::Problema),
        ("a tela trava ao rolar", TipoMemoria::Problema),
        ("erro de permissao no diretorio", TipoMemoria::Problema),
        ("falha na conexao com o banco", TipoMemoria::Problema),
        // pt-BR fato (5)
        ("o servidor reiniciou as tres horas", TipoMemoria::Fato),
        ("a versao atual e dois ponto zero", TipoMemoria::Fato),
        ("o arquivo tem duzentas linhas", TipoMemoria::Fato),
        ("o projeto usa licenca mit", TipoMemoria::Fato),
        ("a reuniao durou uma hora", TipoMemoria::Fato),
        // pt-BR ambiguo problema->descoberta (5)
        ("o build falhava porque faltava a feature x", TipoMemoria::Descoberta),
        ("erro na tela causado por falta de memoria", TipoMemoria::Descoberta),
        ("a falha ocorria porque o indice era negativo", TipoMemoria::Descoberta),
        ("o bug acontecia porque o cache expirava", TipoMemoria::Descoberta),
        ("a quebra foi resolvida ao trocar a dependencia", TipoMemoria::Descoberta),
        // en preference (8)
        ("the user prefers dark mode", TipoMemoria::Preferencia),
        ("she likes using vim", TipoMemoria::Preferencia),
        ("he wants the output always sorted", TipoMemoria::Preferencia),
        ("the team prefers short meetings", TipoMemoria::Preferencia),
        ("she likes detailed logs", TipoMemoria::Preferencia),
        ("he always wants fast responses", TipoMemoria::Preferencia),
        ("the system prefers local cache", TipoMemoria::Preferencia),
        ("they prefer unit tests over integration", TipoMemoria::Preferencia),
        // en decision (8)
        ("we decided to migrate to rust", TipoMemoria::Decisao),
        ("the team chose postgres", TipoMemoria::Decisao),
        ("it was decided to delay the release", TipoMemoria::Decisao),
        ("we will use tokio for async", TipoMemoria::Decisao),
        ("they chose json as format", TipoMemoria::Decisao),
        ("we decided to keep api v1", TipoMemoria::Decisao),
        ("she chose the new layout", TipoMemoria::Decisao),
        ("we will use redis for caching", TipoMemoria::Decisao),
        // en correction (8)
        ("actually the limit is one hundred", TipoMemoria::Correcao),
        ("correction applied to the rate value", TipoMemoria::Correcao),
        ("actually the port is 8080", TipoMemoria::Correcao),
        ("correction: the path is different", TipoMemoria::Correcao),
        ("actually we use another database", TipoMemoria::Correcao),
        ("correction on the calculation formula", TipoMemoria::Correcao),
        ("actually it should be post not get", TipoMemoria::Correcao),
        ("correction made to the config file", TipoMemoria::Correcao),
        // en discovery (8)
        ("turns out the module was missing", TipoMemoria::Descoberta),
        ("the root cause was an infinite loop", TipoMemoria::Descoberta),
        ("the cause was lack of memory", TipoMemoria::Descoberta),
        ("fixed by updating the dependency", TipoMemoria::Descoberta),
        ("it works when the cache is cleared", TipoMemoria::Descoberta),
        ("turns out there is a better way", TipoMemoria::Descoberta),
        ("the root cause was wrong encoding", TipoMemoria::Descoberta),
        ("fixed by changing the step order", TipoMemoria::Descoberta),
        // en problem (8)
        ("there was an error during compilation", TipoMemoria::Problema),
        ("the test fails randomly", TipoMemoria::Problema),
        ("found a bug in the parser", TipoMemoria::Problema),
        ("the app crash on startup", TipoMemoria::Problema),
        ("the service is broken in production", TipoMemoria::Problema),
        ("the screen fails to render", TipoMemoria::Problema),
        ("permission error on directory", TipoMemoria::Problema),
        ("connection error with the database", TipoMemoria::Problema),
        // en fact (5)
        ("the server restarted at three", TipoMemoria::Fato),
        ("current version is two point zero", TipoMemoria::Fato),
        ("the file has two hundred lines", TipoMemoria::Fato),
        ("the project uses mit license", TipoMemoria::Fato),
        ("the meeting lasted one hour", TipoMemoria::Fato),
        // en ambiguous problem->discovery (5)
        ("the crash was caused by a null pointer", TipoMemoria::Descoberta),
        ("error fixed by adding the missing import", TipoMemoria::Descoberta),
        ("the failure happened because index was negative", TipoMemoria::Descoberta),
        ("the bug occurred because cache expired", TipoMemoria::Descoberta),
        ("the broken build was resolved by updating deps", TipoMemoria::Descoberta),
    ];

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
