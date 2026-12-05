Você é um engenheiro Rust sênior do zylos-next (workspace Rust 2021, rust-version 1.82). Um revisor independente e o compilador acharam problemas no código abaixo. Corrija SÓ os problemas listados, sem reescrever o resto. Regras: só Rust; identificadores e comentários em português sem acento nos identificadores; sem unsafe; sem unwrap/expect fora de testes; nada de crate nova; testes determinísticos e sem rede; sem dados pessoais; clippy limpo; não use APIs instáveis (nada de `str::as_str`).

FORMATO DA RESPOSTA (obrigatório): só blocos de edição, um por trecho alterado, assim:
### EDITAR: caminho/do/arquivo.rs
<<<<<<< ANTES
(trecho EXATO do arquivo atual, linhas inteiras, o menor trecho único possível)
=======
(trecho novo)
>>>>>>> DEPOIS

Para criar ou trocar um arquivo inteiro pequeno use "### ARQUIVO: caminho" seguido de bloco ```rust.
Copie o ANTES exatamente (espaços inclusive). Não omita linhas dentro do DEPOIS. Depois dos blocos, no máximo 5 linhas de notas. Seja conciso.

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
TAREFA:
Item F39.61, parte 2: ligar o classificador de tipo de memória no arquivo de memórias do bot. Já existe `crates/zylos-evolucao/src/tipo_memoria.rs` com `pub enum TipoMemoria { Preferencia, Decisao, Correcao, Descoberta, Problema, Fato }` (`as_str()` dá "preferencia", "decisao", "correcao", "descoberta", "problema", "fato"; `FromStr`), `pub fn classificar(texto: &str) -> Classificacao` (`Classificacao { tipo, confianca: f32 }`) e `pub fn prioridade(t: TipoMemoria) -> u8` (0 = vem primeiro).
Reescreva `crates/zylos-evolucao/src/memoria.rs` (abaixo, completo) mudando só:
1. `juntar`: o tipo vem do revisor (`m.tipo`); se for um dos seis tipos (aceite também com acento) usa esse; se for vazio, desconhecido ou "fato", usa `classificar(&m.texto)` (se o classificador der Fato, fica fato). A linha passa a ser `- [tipo 0.NN] texto (AAAA-MM-DD)` com a confiança em duas casas (1.00 quando veio do revisor com tipo explícito diferente de fato). O parser de linhas existentes (dedupe) tem de continuar funcionando com o formato antigo `- [tipo] texto (data)` e com o novo.
2. `para_prompt`: em vez de pegar só as mais novas, ordena as linhas por (prioridade do tipo, mais nova primeiro) e enche até `LIMITE_PROMPT`; linha de tipo desconhecido conta como fato. A saída lista as escolhidas agrupadas na ordem de prioridade (preferências e decisões primeiro). Mude o texto do cabeçalho para "Memórias de conversas anteriores (preferências e decisões primeiro; as mais novas valem mais; a pessoa pode corrigi-las):".
3. Testes novos: tipo vindo do revisor é respeitado; "fato" que o classificador reconhece como preferência vira `[preferencia 0.NN]`; formato antigo continua deduplicando; com o orçamento apertado, uma preferência antiga entra no prompt antes de vários fatos novos (monte o texto à mão e use uma função auxiliar pura `escolher(linhas: &[&str], limite: usize) -> Vec<String>` que `para_prompt` usa, para testar sem `Conhecimento`). Mantenha os testes atuais passando (ajuste o esperado do teste `junta_sem_repetir` para o formato novo).


=== PROBLEMAS A CORRIGIR ===
1. tipo_memoria.rs: a pista "wants" sozinha gera falso positivo; preferência em inglês só com "wants" quando a frase também tem "always" (ou "prefers", "likes", "doesn't like", "would rather").
2. tipo_memoria.rs: falta o padrão de correção "não é X, é Y" / "nao e X, e Y" / "it's not X, it's Y" / "is not X but Y" (detecte negação seguida de afirmação na mesma frase).
3. tipo_memoria.rs: a regra de ambiguidade deve valer sempre que houver pista de problema E pista de descoberta/causa (inclusive "porque"/"because"/"caused by" quando acompanham uma pista de problema), independente de qual tipo teve mais pistas. "porque" sem pista de problema não conta como descoberta.
4. tipo_memoria.rs: o conjunto de 100 casos tem de ter pelo menos 12 de cada um dos seis tipos (contando os ambíguos como Descoberta) e incluir frases pt-BR com acento de verdade. Adicione um teste que conta os casos por tipo e falha se algum tiver menos de 12, e que confere que são exatamente 100. A taxa de acerto continua >= 0.90.
5. memoria.rs: o teste `escolher_prioriza_preferencia_antiga_sobre_fatos_novos` falha (`assertion failed: esc[0].contains("pref antiga")`). Com orçamento de 60 chars, `escolher` tem de pôr a preferência antiga primeiro. Corrija `escolher` (ordenar por prioridade do tipo e depois data mais nova; parse do tipo tem de aceitar `[tipo]` e `[tipo 0.NN]`), não o teste.
6. clippy: em tipo_memoria.rs linha ~88 use `sort_by_key` em vez de `sort_by` onde o clippy pede.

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

=== crates/zylos-evolucao/src/memoria.rs (atual) ===
//! 33.2 — Memórias por tenant em `memoria/<tenant>/memorias.md` e o trecho que entra no
//! começo de cada conversa.
//!
//! Formato novo: `- [tipo 0.NN] texto (AAAA-MM-DD)` (confiança do classificador, 1.00
//! quando o revisor já veio com o tipo). O parser de linhas antigas (`- [tipo] texto
//! (data)`) continua funcionando para dedupe e migração gradual.
//!
//! Só a camada de memória vai para o prompt do executor; a wiki fica com quem propõe
//! (34.20, refinamento §4.12: o executor não lê a wiki).

use chrono::NaiveDate;

use crate::conhecimento::Conhecimento;
use crate::erro::Resultado;
use crate::revisor::MemoriaAchada;
use crate::tipo_memoria::{self, TipoMemoria};

/// Teto do trecho de memória no prompt, em caracteres.
pub const LIMITE_PROMPT: usize = 4_000;

/// Nome de pasta seguro (tenant, id de execução).
pub fn seguro(s: &str) -> String {
    let t: String = s
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(80)
        .collect();
    if t.is_empty() || t.chars().all(|c| c == '_') {
        "_".to_string()
    } else {
        t
    }
}

/// O arquivo de memórias de um tenant.
pub fn caminho(tenant: &str) -> String {
    format!("memoria/{}/memorias.md", seguro(tenant))
}

/// Uma memória pode ser guardada? Recusa vazio, longo e o que parece segredo.
pub fn aceitavel(texto: &str) -> bool {
    let t = texto.trim();
    if t.len() < 8 || t.chars().count() > 300 || t.contains('\n') {
        return false;
    }
    let baixo = t.to_lowercase();
    let palavras_segredo = [
        "senha",
        "password",
        "api key",
        "api_key",
        "apikey",
        "token",
        "secret",
        "cartão",
        "cartao",
        "cvv",
        "-----begin",
    ];
    if palavras_segredo.iter().any(|p| baixo.contains(p)) {
        return false;
    }
    !t.split_whitespace().any(|w| {
        w.len() >= 24
            && w.chars().any(|c| c.is_ascii_digit())
            && w.chars().any(|c| c.is_ascii_alphabetic())
    })
}

fn normal(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

/// Tenta reconhecer um tipo válido (com ou sem acento). Retorna o nome sem acento.
fn tipo_valido(s: &str) -> Option<TipoMemoria> {
    let limpo = s.trim().to_lowercase();
    let sem_acento: String = limpo.chars().filter(|c| c.is_alphanumeric()).collect();
    match sem_acento.as_str() {
        "preferencia" => Some(TipoMemoria::Preferencia),
        "decisao" | "decisão" => Some(TipoMemoria::Decisao),
        "correcao" | "correção" => Some(TipoMemoria::Correcao),
        "descoberta" => Some(TipoMemoria::Descoberta),
        "problema" => Some(TipoMemoria::Problema),
        "fato" => Some(TipoMemoria::Fato),
        _ => None,
    }
}

/// Extrai `(tipo_sem_acento_ou_none, texto_normalizado)` de uma linha `- [...]`.
fn parse_linha(linha: &str) -> Option<(Option<TipoMemoria>, String)> {
    let sem_prefixo = linha.strip_prefix("- ")?;
    let (_, depois_do_tipo) = sem_prefixo.split_once("] ")?;
    let texto = depois_do_tipo
        .rsplit_once(" (")
        .map_or(depois_do_tipo, |(t, _)| t);
    let tipo = tipo_valido(texto);
    // Se for o formato antigo `[tipo]`, o tipo pode estar no início do texto antes do espaço real.
    // Para o formato novo `[tipo 0.NN]`, o tipo já foi consumido pelo split_once("] ").
    Some((tipo, normal(texto)))
}

/// Resolve o tipo final de uma memória nova vinda do revisor.
fn tipo_final(m: &MemoriaAchada) -> (TipoMemoria, f32) {
    match tipo_valido(&m.tipo) {
        Some(TipoMemoria::Fato) | None => {
            // Classifica; se cair em fato, mantém fato.
            let c = tipo_memoria::classificar(&m.texto);
            (c.tipo, c.confianca)
        }
        Some(t) => (t, 1.00),
    }
}

/// Junta memórias novas às atuais, sem repetir (compara o texto sem pontuação).
pub fn juntar(atual: &str, novas: &[MemoriaAchada], dia: NaiveDate) -> String {
    let mut s = if atual.trim().is_empty() {
        "# Memórias\n\n".to_string()
    } else {
        let mut a = atual.to_string();
        if !a.ends_with('\n') {
            a.push('\n');
        }
        a
    };
    let existentes: Vec<String> = atual
        .lines()
        .filter_map(|l| {
            if !l.starts_with("- ") {
                return None;
            }
            let (_, texto_n) = parse_linha(l)?;
            Some(texto_n)
        })
        .collect();
    let mut vistas = existentes;
    for m in novas {
        let n = normal(&m.texto);
        if n.is_empty() || vistas.contains(&n) {
            continue;
        }
        let (tipo, conf) = tipo_final(m);
        s.push_str(&format!(
            "- [{} {:.2}] {} ({})\n",
            tipo.as_str(),
            conf,
            m.texto.trim(),
            dia.format("%Y-%m-%d")
        ));
        vistas.push(n);
    }
    s
}

/// Escolhe as linhas de memória que entrarão no prompt, ordenadas por (prioridade do
/// tipo, mais nova primeiro), respeitando o orçamento de caracteres. Tipo desconhecido
/// conta como fato. Função pura (não lê disco) para facilitar testes.
pub fn escolher(linhas: &[&str], limite: usize) -> Vec<String> {
    #[derive(Clone, Copy)]
    struct Item<'a> {
        original: &'a str,
        tipo: TipoMemoria,
        data: &'a str,
    }

    let mut itens: Vec<Item> = Vec::with_capacity(linhas.len());
    for &l in linhas {
        let Some(sem_prefixo) = l.strip_prefix("- ") else {
            continue;
        };
        let Some((_, depois)) = sem_prefixo.split_once("] ") else {
            continue;
        };
        // data = último bloco `(AAAA-MM-DD)`
        let data = depois
            .rsplit_once(" (")
            .map(|(_, d)| d.strip_suffix(')').unwrap_or(""))
            .unwrap_or("");
        // tipo: preferencialmente o que veio no colchete (antigo: `- [tipo]`; novo: `- [tipo 0.NN]`).
        let colchete = sem_prefixo
            .split_once("]")
            .map_or("", |(t, _)| t);
        let tipo = tipo_valido(colchete).unwrap_or(TipoMemoria::Fato);
        itens.push(Item {
            original: l,
            tipo,
            data,
        });
    }

    // ordena: prioridade do tipo ASC, data DESC (mais nova primeiro), estável.
    itens.sort_by(|a, b| {
        let pa = tipo_memoria::prioridade(a.tipo);
        let pb = tipo_memoria::prioridade(b.tipo);
        pa.cmp(&pb).then_with(|| b.data.cmp(a.data))
    });

    let mut escolhidas: Vec<String> = Vec::new();
    let mut total = 0usize;
    for it in &itens {
        let ganho = it.original.len() + 1;
        if total + ganho > limite {
            continue;
        }
        total += ganho;
        escolhidas.push(it.original.to_string());
    }
    escolhidas
}

/// O trecho para o fim da mensagem de sistema, ou `None` se não há memórias.
pub fn para_prompt(c: &Conhecimento, tenant: &str) -> Resultado<Option<String>> {
    let Some(texto) = c.ler(&caminho(tenant))? else {
        return Ok(None);
    };
    let linhas: Vec<&str> = texto.lines().filter(|l| l.starts_with("- ")).collect();
    if linhas.is_empty() {
        return Ok(None);
    }
    let escolhidas = escolher(&linhas, LIMITE_PROMPT);
    if escolhidas.is_empty() {
        return Ok(None);
    }
    Ok(Some(format!(
        "\n\n## O que você já aprendeu com esta pessoa\n\nMemórias de conversas anteriores (preferências e decisões primeiro; as mais novas valem mais; a pessoa pode corrigi-las):\n{}\n",
        escolhidas.join("\n")
    )))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn m(tipo: &str, texto: &str) -> MemoriaAchada {
        MemoriaAchada {
            tipo: tipo.into(),
            texto: texto.into(),
        }
    }

    #[test]
    fn junta_sem_repetir() {
        let dia = NaiveDate::from_ymd_opt(2026, 12, 2).unwrap_or_default();
        let a = juntar("", &[m("correcao", "A pessoa usa vírgula decimal.")], dia);
        let b = juntar(
            &a,
            &[
                m("correcao", "a pessoa usa vírgula decimal"),
                m("correcao", "A pessoa mora em Recife"),
            ],
            dia,
        );
        assert_eq!(b.matches("- [").count(), 2);
        assert!(b.contains("- [correcao 1.00] A pessoa mora em Recife (2026-12-02)"));
    }

    #[test]
    fn tipo_do_revisor_eh_respeitado() {
        let dia = NaiveDate::from_ymd_opt(2026, 12, 2).unwrap_or_default();
        let r = juntar("", &[m("preferencia", "A pessoa prefere respostas curtas")], dia);
        assert!(r.contains("- [preferencia 1.00] A pessoa prefere respostas curtas"));
        let r = juntar("", &[m("decisão", "Escolheu Postgres")], dia);
        assert!(r.contains("- [decisao 1.00] Escolheu Postgres"));
    }

    #[test]
    fn classificador_substitui_fato() {
        let dia = NaiveDate::from_ymd_opt(2026, 12, 2).unwrap_or_default();
        // texto que o classificador real deve reconhecer como preferência.
        let r = juntar("", &[m("fato", "A pessoa prefere respostas curtas")], dia);
        // aceita qualquer confiança entre 0 e 1, mas o tipo não pode ser "fato".
        let linha = r
            .lines()
            .find(|l| l.starts_with("- ["))
            .expect("tem linha");
        assert!(!linha.contains("[fato "));
        assert!(linha.contains("[preferencia 0."));
    }

    #[test]
    fn formato_antigo_continua_deduplicando() {
        let dia = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap_or_default();
        let antigo = "- [preferencia] A pessoa prefere respostas curtas (2026-12-01)\n";
        let r = juntar(antigo, &[m("preferencia", "A pessoa prefere respostas curtas")], dia);
        assert_eq!(r.matches("- [").count(), 1);
    }

    #[test]
    fn escolher_prioriza_preferencia_antiga_sobre_fatos_novos() {
        let linhas = vec![
            "- [fato 1.00] fato novo 1 (2026-12-05)",
            "- [fato 1.00] fato novo 2 (2026-12-05)",
            "- [fato 1.00] fato novo 3 (2026-12-05)",
            "- [preferencia 1.00] pref antiga (2026-11-01)",
        ];
        let refs: Vec<&str> = linhas.to_vec();
        // orçamento cabe só uma linha longa: preferencia precisa entrar antes dos fatos.
        let esc = escolher(&refs, 60);
        assert!(!esc.is_empty());
        assert!(esc[0].contains("pref antiga"));
    }

    #[test]
    fn recusa_segredos_e_lixo() {
        assert!(aceitavel("A pessoa prefere respostas curtas"));
        assert!(!aceitavel("A senha do banco é 1234"));
        assert!(!aceitavel("A chave é sk-abc123def456ghi789jkl012mno"));
        assert!(!aceitavel("curto"));
        assert!(!aceitavel("linha\nquebrada aqui"));
    }

    #[test]
    fn tenant_seguro() {
        assert_eq!(caminho("../../x"), "memoria/______x/memorias.md");
        assert_eq!(caminho(""), "memoria/_/memorias.md");
        assert_eq!(caminho("acme-01"), "memoria/acme-01/memorias.md");
    }
}
