use serde::{Deserialize, Serialize};
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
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

/// "não é X, é Y" / "it's not X, it's Y" / "is not X but Y": negação seguida de afirmação.
fn negacao_e_afirmacao(n: &str) -> bool {
    let p: Vec<&str> = n
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|w| !w.is_empty())
        .collect();
    let neg = p.windows(2).position(|w| {
        matches!(
            w,
            ["nao", "e"] | ["isn't", _] | ["is", "not"] | ["it's", "not"] | ["not", _]
        )
    });
    let Some(i) = neg else { return false };
    p[i + 2..]
        .iter()
        .any(|w| matches!(*w, "e" | "eh" | "but" | "it's" | "mas"))
}

pub fn classificar(texto: &str) -> Classificacao {
    let n = normalizar(texto);
    if n.trim().is_empty() {
        return Classificacao {
            tipo: TipoMemoria::Fato,
            confianca: 0.5,
        };
    }

    let mut pref = contar_pistas(
        &n,
        &[
            "prefere",
            "gosta de",
            "nao gosta",
            "sempre quer",
            "prefers",
            "likes",
            "doesn't like",
            "would rather",
        ],
    );
    if n.contains("wants") && n.contains("always") {
        pref += 1;
    }
    let dec = contar_pistas(
        &n,
        &[
            "decidiu",
            "decidimos",
            "ficou decidido",
            "vamos usar",
            "escolheu",
            "decided",
            "we will use",
            "chose",
        ],
    );
    let mut cor = contar_pistas(&n, &["na verdade", "corrigiu", "actually", "correction"]);
    if negacao_e_afirmacao(&n) {
        cor += 1;
    }
    let prob = contar_pistas(
        &n,
        &[
            "erro",
            "falha",
            "bug",
            "quebra",
            "nao funciona",
            "trava",
            "error",
            "fails",
            "broken",
            "crash",
        ],
    );
    let mut desc = contar_pistas(
        &n,
        &[
            "descobriu",
            "a causa era",
            "o motivo era",
            "resolvido ao",
            "funciona quando",
            "turns out",
            "root cause",
            "fixed by",
            "the cause was",
        ],
    );
    if prob > 0
        && (n.contains("porque") || n.contains("because") || n.contains("caused by")) {
            desc += 1;
        }

    let mut contagens = [
        (TipoMemoria::Preferencia, pref),
        (TipoMemoria::Decisao, dec),
        (TipoMemoria::Correcao, cor),
        (TipoMemoria::Descoberta, desc),
        (TipoMemoria::Problema, prob),
    ];
    contagens.sort_by_key(|&(_, c)| std::cmp::Reverse(c));

    let tipos_com_pista: Vec<_> = contagens.iter().filter(|(_, c)| *c > 0).collect();

    if tipos_com_pista.is_empty() {
        return Classificacao {
            tipo: TipoMemoria::Fato,
            confianca: 0.5,
        };
    }

    let melhor_tipo = tipos_com_pista[0].0;
    let melhor_cont = tipos_com_pista[0].1;

    // Ambiguidade: qualquer pista de problema combinada com descoberta/causa vira Descoberta
    let tipo_final = if prob > 0 && desc > 0 {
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

    Classificacao {
        tipo: tipo_final,
        confianca,
    }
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
        // pt-BR preferencia (12)
        ("O usuário prefere tema escuro", TipoMemoria::Preferencia),
        ("Ela gosta de usar vim", TipoMemoria::Preferencia),
        (
            "Ele não gosta de indentação com espaços",
            TipoMemoria::Preferencia,
        ),
        (
            "O time sempre quer revisão rápida",
            TipoMemoria::Preferencia,
        ),
        (
            "A equipe prefere testes unitários",
            TipoMemoria::Preferencia,
        ),
        ("Ele sempre quer respostas curtas", TipoMemoria::Preferencia),
        ("O sistema prefere cache local", TipoMemoria::Preferencia),
        ("Ela gosta de logs detalhados", TipoMemoria::Preferencia),
        (
            "A pessoa não gosta de reuniões longas",
            TipoMemoria::Preferencia,
        ),
        (
            "O cliente prefere comunicação por e-mail",
            TipoMemoria::Preferencia,
        ),
        (
            "A usuária sempre quer relatórios diários",
            TipoMemoria::Preferencia,
        ),
        (
            "O desenvolvedor gosta de código bem documentado",
            TipoMemoria::Preferencia,
        ),
        // pt-BR decisao (12)
        ("O time decidiu migrar para Rust", TipoMemoria::Decisao),
        ("Decidimos usar Postgres", TipoMemoria::Decisao),
        (
            "Ficou decidido que o deploy será diário",
            TipoMemoria::Decisao,
        ),
        ("Vamos usar Tokio para async", TipoMemoria::Decisao),
        ("A equipe escolheu o formato JSON", TipoMemoria::Decisao),
        ("Decidimos manter a API v1", TipoMemoria::Decisao),
        ("Ficou decidido adiar o lançamento", TipoMemoria::Decisao),
        ("Vamos usar Redis no cache", TipoMemoria::Decisao),
        (
            "A liderança decidiu cancelar o projeto antigo",
            TipoMemoria::Decisao,
        ),
        ("Escolhemos adotar a nova arquitetura", TipoMemoria::Decisao),
        ("Vamos usar GraphQL na próxima versão", TipoMemoria::Decisao),
        ("O comitê decidiu aprovar a proposta", TipoMemoria::Decisao),
        // pt-BR correcao (12)
        ("Na verdade o limite é cem", TipoMemoria::Correcao),
        ("Ele corrigiu o valor da taxa", TipoMemoria::Correcao),
        ("Não é azul, é verde", TipoMemoria::Correcao),
        ("Na verdade a porta é 8080", TipoMemoria::Correcao),
        ("Ela corrigiu o caminho do arquivo", TipoMemoria::Correcao),
        ("Não é GET, é POST", TipoMemoria::Correcao),
        ("Na verdade usamos outro banco", TipoMemoria::Correcao),
        ("Ele corrigiu a fórmula de cálculo", TipoMemoria::Correcao),
        ("Na verdade o prazo é amanhã", TipoMemoria::Correcao),
        (
            "A equipe corrigiu a documentação oficial",
            TipoMemoria::Correcao,
        ),
        ("Não é erro de rede, é configuração", TipoMemoria::Correcao),
        (
            "Na verdade a versão correta é a três",
            TipoMemoria::Correcao,
        ),
        // pt-BR descoberta (8)
        (
            "Descobriu que o módulo estava faltando",
            TipoMemoria::Descoberta,
        ),
        ("A causa era um loop infinito", TipoMemoria::Descoberta),
        ("O motivo era a falta de memória", TipoMemoria::Descoberta),
        (
            "Resolvido ao atualizar a dependência",
            TipoMemoria::Descoberta,
        ),
        ("Funciona quando o cache é limpo", TipoMemoria::Descoberta),
        (
            "Descobriu uma nova forma de parsear",
            TipoMemoria::Descoberta,
        ),
        ("A causa era o encoding errado", TipoMemoria::Descoberta),
        (
            "Resolvido ao trocar a ordem dos passos",
            TipoMemoria::Descoberta,
        ),
        // pt-BR problema (3)
        ("Ocorreu um erro na compilação", TipoMemoria::Problema),
        (
            "Houve uma falha no teste de integração",
            TipoMemoria::Problema,
        ),
        (
            "Encontraram um bug no parser de dados",
            TipoMemoria::Problema,
        ),
        // pt-BR fato (5)
        ("O servidor reiniciou às três horas", TipoMemoria::Fato),
        ("A versão atual é dois ponto zero", TipoMemoria::Fato),
        ("O arquivo tem duzentas linhas de código", TipoMemoria::Fato),
        (
            "O projeto usa licença MIT desde o início",
            TipoMemoria::Fato,
        ),
        (
            "A reunião de planejamento durou uma hora",
            TipoMemoria::Fato,
        ),
        // pt-BR ambiguo problema->descoberta (10)
        (
            "O build falhava porque faltava a feature X",
            TipoMemoria::Descoberta,
        ),
        (
            "Erro na tela causado por falta de memória",
            TipoMemoria::Descoberta,
        ),
        (
            "A falha ocorria porque o índice era negativo",
            TipoMemoria::Descoberta,
        ),
        (
            "O bug acontecia porque o cache expirava cedo",
            TipoMemoria::Descoberta,
        ),
        (
            "A quebra foi resolvida ao trocar a dependência antiga",
            TipoMemoria::Descoberta,
        ),
        (
            "O serviço travava porque a conexão esgotava",
            TipoMemoria::Descoberta,
        ),
        (
            "Erro de timeout causado por configuração incorreta",
            TipoMemoria::Descoberta,
        ),
        (
            "A aplicação não funcionava porque o disco estava cheio",
            TipoMemoria::Descoberta,
        ),
        (
            "Falha no deploy resolvida ao ajustar as permissões",
            TipoMemoria::Descoberta,
        ),
        (
            "O sistema quebrava porque a chave de API expirava",
            TipoMemoria::Descoberta,
        ),
        // en preference (8)
        ("the user prefers dark mode", TipoMemoria::Preferencia),
        ("she likes using vim", TipoMemoria::Preferencia),
        (
            "he wants the output always sorted",
            TipoMemoria::Preferencia,
        ),
        ("the team prefers short meetings", TipoMemoria::Preferencia),
        ("she likes detailed logs", TipoMemoria::Preferencia),
        // en decision (8)
        ("we decided to migrate to rust", TipoMemoria::Decisao),
        ("the team chose postgres", TipoMemoria::Decisao),
        ("it was decided to delay the release", TipoMemoria::Decisao),
        ("we will use tokio for async", TipoMemoria::Decisao),
        ("they chose json as format", TipoMemoria::Decisao),
        ("we decided to keep api v1", TipoMemoria::Decisao),
        // en correction (8)
        ("actually the limit is one hundred", TipoMemoria::Correcao),
        (
            "correction applied to the rate value",
            TipoMemoria::Correcao,
        ),
        ("actually the port is 8080", TipoMemoria::Correcao),
        ("correction: the path is different", TipoMemoria::Correcao),
        ("actually we use another database", TipoMemoria::Correcao),
        (
            "correction on the calculation formula",
            TipoMemoria::Correcao,
        ),
        ("actually it should be post not get", TipoMemoria::Correcao),
        // en discovery (7)
        ("turns out the module was missing", TipoMemoria::Descoberta),
        (
            "the root cause was an infinite loop",
            TipoMemoria::Descoberta,
        ),
        ("the cause was lack of memory", TipoMemoria::Descoberta),
        ("fixed by updating the dependency", TipoMemoria::Descoberta),
        // en problem (3)
        (
            "there was an error during compilation",
            TipoMemoria::Problema,
        ),
        ("the test fails randomly", TipoMemoria::Problema),
        ("found a bug in the parser", TipoMemoria::Problema),
        // en fact (5)
        ("the server restarted at three", TipoMemoria::Fato),
        ("current version is two point zero", TipoMemoria::Fato),
        ("the file has two hundred lines", TipoMemoria::Fato),
        ("the project uses mit license", TipoMemoria::Fato),
        ("the meeting lasted one hour", TipoMemoria::Fato),
        // en ambiguous problem->discovery (5)
        ("O deploy falha toda sexta à noite", TipoMemoria::Problema),
        (
            "O botão de salvar não funciona no celular",
            TipoMemoria::Problema,
        ),
        (
            "A tela trava ao abrir relatórios grandes",
            TipoMemoria::Problema,
        ),
        (
            "The upload fails for files over 2 GB",
            TipoMemoria::Problema,
        ),
        (
            "Search is broken on the settings page",
            TipoMemoria::Problema,
        ),
        (
            "The app crashes when the network drops",
            TipoMemoria::Problema,
        ),
        ("O servidor de testes fica em Recife", TipoMemoria::Fato),
        ("The team meets on Tuesdays", TipoMemoria::Fato),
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
        assert_eq!(
            "preferência".parse::<TipoMemoria>().unwrap(),
            TipoMemoria::Preferencia
        );
        assert_eq!(
            "decisão".parse::<TipoMemoria>().unwrap(),
            TipoMemoria::Decisao
        );
        assert_eq!(
            "correção".parse::<TipoMemoria>().unwrap(),
            TipoMemoria::Correcao
        );
    }
    #[test]
    fn contagem_por_tipo() {
        assert_eq!(CASOS.len(), 100, "total de casos deve ser 100");
        let mut contagens = std::collections::HashMap::new();
        for (_, tipo) in CASOS {
            *contagens.entry(tipo).or_insert(0usize) += 1;
        }
        assert!(
            contagens
                .get(&TipoMemoria::Preferencia)
                .copied()
                .unwrap_or(0)
                >= 12,
            "preferencia < 12"
        );
        assert!(
            contagens.get(&TipoMemoria::Decisao).copied().unwrap_or(0) >= 12,
            "decisao < 12"
        );
        assert!(
            contagens.get(&TipoMemoria::Correcao).copied().unwrap_or(0) >= 12,
            "correcao < 12"
        );
        assert!(
            contagens
                .get(&TipoMemoria::Descoberta)
                .copied()
                .unwrap_or(0)
                >= 12,
            "descoberta < 12"
        );
        assert!(
            contagens.get(&TipoMemoria::Problema).copied().unwrap_or(0) >= 12,
            "problema < 12"
        );
        assert!(
            contagens.get(&TipoMemoria::Fato).copied().unwrap_or(0) >= 12,
            "fato < 12"
        );
    }
}
