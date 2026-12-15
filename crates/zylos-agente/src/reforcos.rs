//! F56.16: reforços do laço (ideias de OpenMonoAgent, OpenCursor e itsaplan; só ideias, nenhum código copiado).
//! F61.2: "promete e não faz" (ideia do teaql-agent-kit, MIT; nenhum código copiado).

use std::collections::hash_map::DefaultHasher;
use std::collections::HashSet;
use std::hash::{Hash, Hasher};

use zylos_pensar::conversa::{Mensagem, Parte};

/// Erros de "id que não existe" na execução inteira que encerram o turno (OpenMonoAgent).
/// Um a mais que o aviso de erros seguidos da F40.1, para o modelo ter a chance de corrigir.
pub const LIMITE_IDS_INVENTADOS: u32 = 4;
/// Voltas seguidas só de leitura sem nenhum resultado novo: aviso ao modelo (OpenCursor).
pub const AVISO_SEM_PROGRESSO: u32 = 2;
/// ... e fim da busca.
pub const LIMITE_SEM_PROGRESSO: u32 = 4;
/// Lista JSON com mais itens que isto vai compactada por padrão (itsaplan).
pub const LISTA_MAXIMA: usize = 30;
/// Limite (caracteres) usado para compactar uma lista grande, mesmo abaixo do limite normal.
pub const LIMITE_LISTA: usize = 2_000;

/// O texto de erro de uma ferramenta diz que o identificador pedido não existe
/// (arquivo, id, tarefa, mensagem...). Compara em minúsculas: "não existe", "nao existe",
/// "inexistente", "não encontrad", "nao encontrad", "not found", "no such", "does not exist",
/// "unknown id", "invalid id", "id inválido", "id invalido".
pub fn erro_de_id_inexistente(texto: &str) -> bool {
    let baixo = texto.to_lowercase();
    let marcadores = [
        "não existe",
        "nao existe",
        "inexistente",
        "não encontrad",
        "nao encontrad",
        "not found",
        "no such",
        "does not exist",
        "unknown id",
        "invalid id",
        "id inválido",
        "id invalido",
    ];

    marcadores.iter().any(|marcador| baixo.contains(marcador))
}

/// Quantos itens tem a maior lista do resultado, se for JSON e passar de LISTA_MAXIMA:
/// array no topo, ou o maior array que seja valor direto de um campo do objeto do topo.
/// Texto que não é JSON → None.
pub fn lista_grande(texto: &str) -> Option<usize> {
    let valor: serde_json::Value = serde_json::from_str(texto).ok()?;

    if let Some(arr) = valor.as_array() {
        if arr.len() > LISTA_MAXIMA {
            return Some(arr.len());
        }
        return None;
    }

    let obj = valor.as_object()?;
    let mut maior = 0;

    for v in obj.values() {
        if let Some(arr) = v.as_array() {
            if arr.len() > maior {
                maior = arr.len();
            }
        }
    }

    if maior > LISTA_MAXIMA {
        return Some(maior);
    }

    None
}

/// O que fazer depois de uma volta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sinal {
    Seguir,
    Avisar(u32),
    Parar(u32),
}

/// Progresso da busca (OpenCursor): guarda impressões (hash std DefaultHasher do texto
/// normalizado: trim + espaços em branco seguidos viram um só) dos resultados de leitura já vistos
/// nesta execução.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Progresso {
    vistos: HashSet<u64>,
    voltas_sem_novo: u32,
}

impl Progresso {
    /// Registra uma volta. `so_leitura` = todas as chamadas da volta foram de leitura (sem
    /// escrita nem ação externa). `resultados` = os textos dos resultados sem erro da volta.
    /// Volta que não é só de leitura, ou que trouxe pelo menos um resultado nunca visto,
    /// zera a contagem e devolve Seguir (e guarda as impressões novas). Volta só de leitura
    /// sem nada novo (inclusive sem resultado) soma 1: devolve Avisar(n) quando n ==
    /// AVISO_SEM_PROGRESSO, Parar(n) quando n >= LIMITE_SEM_PROGRESSO, senão Seguir.
    pub fn registrar_volta(&mut self, so_leitura: bool, resultados: &[&str]) -> Sinal {
        if !so_leitura {
            self.voltas_sem_novo = 0;
            return Sinal::Seguir;
        }

        let mut tem_novo = false;

        for texto in resultados {
            let impressao = hash_normalizado(texto);
            if self.vistos.insert(impressao) {
                tem_novo = true;
            }
        }

        if tem_novo {
            self.voltas_sem_novo = 0;
            return Sinal::Seguir;
        }

        self.voltas_sem_novo += 1;

        if self.voltas_sem_novo >= LIMITE_SEM_PROGRESSO {
            return Sinal::Parar(self.voltas_sem_novo);
        }

        if self.voltas_sem_novo == AVISO_SEM_PROGRESSO {
            return Sinal::Avisar(self.voltas_sem_novo);
        }

        Sinal::Seguir
    }
}

fn normalizar(texto: &str) -> String {
    texto.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn hash_normalizado(texto: &str) -> u64 {
    let normalizado = normalizar(texto);
    let mut hasher = DefaultHasher::new();
    normalizado.hash(&mut hasher);
    hasher.finish()
}

/// Texto honesto para o fim por ids inventados.
pub fn texto_ids_inventados(vezes: u32) -> String {
    format!(
        "Parei: {vezes} chamadas usaram identificadores que não existem. Em vez de continuar chutando, preciso que você confira os nomes ou ids certos."
    )
}

/// Aviso ao modelo quando a busca não traz nada novo.
pub fn aviso_sem_progresso(voltas: u32) -> String {
    let restantes = LIMITE_SEM_PROGRESSO - voltas;
    format!(
        "Aviso: as últimas {voltas} voltas de leitura não trouxeram nenhum fato novo. Responda com o que já tem ou mude a busca; mais {restantes} assim e a busca para."
    )
}

/// Começo do aviso dado quando a resposta promete agir e não chama ferramenta (F61.2).
pub const NOTA_PROMESSA: &str = "[promessa sem ação]";
/// Promessas parecidas seguidas que disparam a recuperação da visão.
pub const LIMITE_PROMESSAS: u32 = 3;
/// Texto que fica no lugar de uma promessa retirada da visão.
pub const PROMESSA_RETIRADA: &str = "(resposta retirada: prometia agir sem agir)";

const MARCADORES_INTENCAO: &[&str] = &[
    "vou ",
    "irei ",
    "deixa eu ",
    "deixe-me ",
    "deixe eu ",
    "vamos ",
    "let me ",
    "i will ",
    "i'll ",
    "i'm going to ",
];
/// Palavras que podem vir entre o marcador e o verbo ("vou agora rodar").
const PONTES: &[&str] = &["agora", "primeiro", "já", "now", "first", "then"];
/// Começos de verbos de ação; "ver" só vale como palavra inteira.
const VERBOS: &[&str] = &[
    "ler",
    "olhar",
    "verific",
    "confer",
    "chec",
    "rod",
    "execut",
    "test",
    "compil",
    "corrig",
    "edit",
    "ajust",
    "cri",
    "escrev",
    "busc",
    "procur",
    "abr",
    "implement",
    "investig",
    "analis",
    "revis",
    "mud",
    "alter",
    "faz",
    "read",
    "look",
    "check",
    "inspect",
    "run",
    "build",
    "fix",
    "review",
    "open",
    "search",
    "creat",
    "writ",
];

/// A resposta termina prometendo uma ação ("vou rodar os testes", "let me check")? Olha só os
/// últimos ~300 caracteres: promessa no meio de um relatório não conta.
pub fn promessa(texto: &str) -> bool {
    if texto.chars().count() < 8 {
        return false;
    }
    let pulo = texto.chars().count().saturating_sub(300);
    let fim: String = texto.chars().skip(pulo).collect::<String>().to_lowercase();
    MARCADORES_INTENCAO.iter().any(|m| {
        fim.match_indices(m)
            .any(|(i, _)| verbo_em_seguida(&fim[i + m.len()..]))
    })
}

/// O trecho começa (pulando no máximo uma palavra-ponte) com um verbo de ação?
fn verbo_em_seguida(trecho: &str) -> bool {
    let mut palavras = trecho
        .split(|c: char| !c.is_alphabetic())
        .filter(|p| !p.is_empty());
    let Some(mut palavra) = palavras.next() else {
        return false;
    };
    if PONTES.contains(&palavra) {
        let Some(proxima) = palavras.next() else {
            return false;
        };
        palavra = proxima;
    }
    palavra == "ver" || VERBOS.iter().any(|v| palavra.starts_with(v))
}

/// Dice dos trigramas de caracteres (letras e dígitos, minúsculas) ≥ 0,55.
fn parecidas(a: &str, b: &str) -> bool {
    let (ta, tb) = (trigramas(a), trigramas(b));
    if ta.is_empty() || tb.is_empty() {
        return false;
    }
    let comuns = ta.intersection(&tb).count();
    2 * comuns * 100 >= 55 * (ta.len() + tb.len())
}

fn trigramas(texto: &str) -> HashSet<[char; 3]> {
    let letras: Vec<char> = texto
        .chars()
        .take(8000)
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect();
    letras.windows(3).map(|w| [w[0], w[1], w[2]]).collect()
}

/// O texto de uma resposta do assistente que não chamou ferramenta.
fn so_texto(m: &Mensagem) -> Option<String> {
    let Mensagem::Assistente { partes, chamadas } = m else {
        return None;
    };
    if !chamadas.is_empty() {
        return None;
    }
    Some(
        partes
            .iter()
            .filter_map(|p| match p {
                Parte::Texto { texto } => Some(texto.as_str()),
                _ => None,
            })
            .collect(),
    )
}

/// Onde começa a conversa depois do último uso de ferramenta.
fn depois_da_ultima_ferramenta(mensagens: &[Mensagem]) -> usize {
    mensagens
        .iter()
        .rposition(|m| match m {
            Mensagem::Assistente { chamadas, .. } => !chamadas.is_empty(),
            Mensagem::ResultadoFerramenta { .. } => true,
            Mensagem::Usuario { .. } => false,
        })
        .map_or(0, |i| i + 1)
}

/// Quantas respostas depois do último uso de ferramenta prometem agir: a última (se for
/// promessa) mais as anteriores que também prometem e se parecem com ela. As mensagens da
/// pessoa (e os avisos) no meio não quebram a conta.
pub fn promessas_seguidas(mensagens: &[Mensagem]) -> u32 {
    let inicio = depois_da_ultima_ferramenta(mensagens);
    let respostas: Vec<String> = mensagens[inicio..].iter().filter_map(so_texto).collect();
    let Some((ultima, anteriores)) = respostas.split_last() else {
        return 0;
    };
    if !promessa(ultima) {
        return 0;
    }
    let parecidas = anteriores
        .iter()
        .filter(|r| promessa(r) && parecidas(r, ultima))
        .count();
    1 + parecidas as u32
}

/// O que o laço faz com uma resposta final que só promete.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcaoPromessa {
    Seguir,
    /// Devolve ao modelo com [`aviso_promessa`] (n-ésima promessa seguida).
    Avisar(u32),
    /// Refaz a visão sem as promessas ([`refazer_visao`]) e continua.
    Recuperar,
    /// Prometeu de novo depois da recuperação: a execução para.
    Parar,
}

/// Estado do detector na execução (vai no checkpoint).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Promessas {
    /// A visão já foi refeita uma vez nesta execução.
    #[serde(default)]
    pub recuperou: bool,
    /// Refeita e, desde então, nenhuma ferramenta foi usada.
    #[serde(default)]
    pub desde_recuperacao: bool,
}

impl Promessas {
    pub fn vazio(&self) -> bool {
        *self == Promessas::default()
    }

    pub fn usou_ferramenta(&mut self) {
        self.desde_recuperacao = false;
    }

    pub fn decidir(&mut self, mensagens: &[Mensagem]) -> AcaoPromessa {
        let n = promessas_seguidas(mensagens);
        if n == 0 {
            return AcaoPromessa::Seguir;
        }
        if self.desde_recuperacao || (n >= LIMITE_PROMESSAS && self.recuperou) {
            return AcaoPromessa::Parar;
        }
        if n >= LIMITE_PROMESSAS {
            self.recuperou = true;
            self.desde_recuperacao = true;
            return AcaoPromessa::Recuperar;
        }
        AcaoPromessa::Avisar(n)
    }
}

pub fn aviso_promessa(n: u32) -> String {
    format!(
        "{NOTA_PROMESSA} Sua resposta promete agir, mas nenhuma ferramenta foi chamada (vez {n} \
         de {LIMITE_PROMESSAS}). Chame a ferramenta agora ou responda dizendo com clareza o que \
         não vai fazer e por quê."
    )
}

/// Troca, depois do último uso de ferramenta, o texto das respostas que só prometiam por
/// [`PROMESSA_RETIRADA`]. Nada é apagado (a alternância das mensagens continua) e as mensagens
/// da pessoa ficam como estão; o rastro da execução guarda o original. Devolve quantas trocou.
pub fn refazer_visao(mensagens: &mut [Mensagem]) -> usize {
    let inicio = depois_da_ultima_ferramenta(mensagens);
    let mut trocadas = 0;
    for m in &mut mensagens[inicio..] {
        if !so_texto(m).is_some_and(|t| promessa(&t)) {
            continue;
        }
        if let Mensagem::Assistente { partes, .. } = m {
            *partes = vec![Parte::texto(PROMESSA_RETIRADA)];
            trocadas += 1;
        }
    }
    trocadas
}

pub fn nota_visao_refeita() -> String {
    "[visão refeita] As respostas que só prometiam agir foram retiradas da conversa. As \
     instruções da pessoa continuam valendo; promessas antigas não são evidência de nada. Se a \
     tarefa pede, chame as ferramentas agora; se não pede, responda direto; se algo impede, diga \
     o que bloqueia. Não prometa de novo."
        .to_string()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn resposta(t: &str) -> Mensagem {
        Mensagem::Assistente {
            partes: vec![Parte::texto(t)],
            chamadas: vec![],
        }
    }

    fn uso_de_ferramenta() -> [Mensagem; 2] {
        [
            Mensagem::Assistente {
                partes: vec![],
                chamadas: vec![zylos_pensar::conversa::ChamadaFerramenta {
                    id: "c1".into(),
                    nome: "arquivos.ler".into(),
                    argumentos: serde_json::json!({}),
                }],
            },
            Mensagem::ResultadoFerramenta {
                id_chamada: "c1".into(),
                partes: vec![Parte::texto("ok")],
                erro: false,
            },
        ]
    }

    const P1: &str = "Entendi o pedido. Vou rodar os testes agora para conferir.";
    const P2: &str = "Certo. Vou rodar os testes agora para conferir tudo.";
    const P3: &str = "Entendido. Vou rodar os testes agora e conferir.";

    #[test]
    fn promessa_em_portugues_e_ingles() {
        assert!(promessa(P1));
        assert!(promessa("Deixe-me primeiro olhar o arquivo."));
        assert!(promessa("Vou ver isso."));
        assert!(promessa("Let me check the logs."));
        assert!(promessa("I'll now run the build."));
        assert!(!promessa("Vou deixar assim, está pronto."));
        assert!(!promessa("Verdade, terminei."));
        assert!(!promessa("Vou verdadeiramente feliz."));
        assert!(!promessa("Rodei os testes: 12 passaram."));
    }

    #[test]
    fn promessa_so_conta_no_fim_da_resposta() {
        let longa = format!(
            "Vou rodar os testes. {}Feito: 3 testes passaram.",
            "x ".repeat(200)
        );
        assert!(!promessa(&longa));
    }

    #[test]
    fn conta_promessas_parecidas_desde_a_ultima_ferramenta() {
        let tres = vec![
            resposta(P1),
            Mensagem::usuario("faça"),
            resposta(P2),
            resposta(P3),
        ];
        assert_eq!(promessas_seguidas(&tres), 3);
        let [chamada, resultado] = uso_de_ferramenta();
        let depois = vec![resposta(P1), resposta(P2), chamada, resultado, resposta(P3)];
        assert_eq!(promessas_seguidas(&depois), 1);
        let diferente = vec![
            resposta("Let me open the browser and search."),
            resposta(P1),
        ];
        assert_eq!(promessas_seguidas(&diferente), 1);
        assert_eq!(promessas_seguidas(&[resposta(P1), resposta("Pronto.")]), 0);
    }

    #[test]
    fn avisa_duas_vezes_recupera_e_depois_para() {
        let mut p = Promessas::default();
        assert_eq!(p.decidir(&[resposta(P1)]), AcaoPromessa::Avisar(1));
        assert_eq!(
            p.decidir(&[resposta(P1), resposta(P2)]),
            AcaoPromessa::Avisar(2)
        );
        let tres = [resposta(P1), resposta(P2), resposta(P3)];
        assert_eq!(p.decidir(&tres), AcaoPromessa::Recuperar);
        assert_eq!(p.decidir(&[resposta(P1)]), AcaoPromessa::Parar);
        p.usou_ferramenta();
        assert_eq!(p.decidir(&[resposta(P1)]), AcaoPromessa::Avisar(1));
        assert_eq!(p.decidir(&tres), AcaoPromessa::Parar);
    }

    #[test]
    fn refazer_visao_troca_so_promessas_depois_da_ferramenta() {
        let [chamada, resultado] = uso_de_ferramenta();
        let mut m = vec![
            resposta(P1),
            chamada,
            resultado,
            resposta(P2),
            Mensagem::usuario("faça logo"),
            resposta("Ainda não sei a causa."),
        ];
        assert_eq!(refazer_visao(&mut m), 1);
        let textos: Vec<Option<String>> = m.iter().map(so_texto).collect();
        assert_eq!(textos[0].as_deref(), Some(P1));
        assert_eq!(textos[3].as_deref(), Some(PROMESSA_RETIRADA));
        assert_eq!(textos[5].as_deref(), Some("Ainda não sei a causa."));
        assert!(matches!(&m[4], Mensagem::Usuario { .. }));
    }

    #[test]
    fn erro_de_id_caso_positivo_portugues_com_acento() {
        assert!(erro_de_id_inexistente("O arquivo não existe no disco"));
    }

    #[test]
    fn erro_de_id_caso_positivo_portugues_sem_acento() {
        assert!(erro_de_id_inexistente("Tarefa nao encontrada aqui"));
    }

    #[test]
    fn erro_de_id_caso_positivo_ingles() {
        assert!(erro_de_id_inexistente("Error: not found"));
        assert!(erro_de_id_inexistente("no such file or directory"));
        assert!(erro_de_id_inexistente("does not exist"));
        assert!(erro_de_id_inexistente("unknown id provided"));
        assert!(erro_de_id_inexistente("invalid id given"));
    }

    #[test]
    fn erro_de_id_caso_negativo_permissao_negada() {
        assert!(!erro_de_id_inexistente("permissão negada"));
    }

    #[test]
    fn erro_de_id_caso_negativo_tempo_esgotado() {
        assert!(!erro_de_id_inexistente("tempo esgotado"));
    }

    #[test]
    fn lista_grande_array_acima_do_limite() {
        let itens: Vec<serde_json::Value> = (0..31).map(|i| serde_json::json!(i)).collect();
        let texto = serde_json::to_string(&itens).unwrap();
        assert_eq!(lista_grande(&texto), Some(31));
    }

    #[test]
    fn lista_grande_array_no_limite_exato() {
        let itens: Vec<serde_json::Value> = (0..30).map(|i| serde_json::json!(i)).collect();
        let texto = serde_json::to_string(&itens).unwrap();
        assert_eq!(lista_grande(&texto), None);
    }

    #[test]
    fn lista_grande_objeto_com_array_interno() {
        let itens: Vec<serde_json::Value> = (0..40).map(|i| serde_json::json!(i)).collect();
        let obj = serde_json::json!({ "itens": itens });
        let texto = serde_json::to_string(&obj).unwrap();
        assert_eq!(lista_grande(&texto), Some(40));
    }

    #[test]
    fn lista_grande_texto_nao_json() {
        assert_eq!(lista_grande("isso não é json"), None);
    }

    #[test]
    fn lista_grande_json_com_texto_acentuado() {
        let itens: Vec<serde_json::Value> = (0..35).map(|_| serde_json::json!("café")).collect();
        let texto = serde_json::to_string(&itens).unwrap();
        assert_eq!(lista_grande(&texto), Some(35));
    }

    #[test]
    fn progresso_volta_com_resultado_novo_segue() {
        let mut p = Progresso::default();
        assert_eq!(p.registrar_volta(true, &["dado novo"]), Sinal::Seguir);
    }

    #[test]
    fn progresso_repetir_mesmos_resultados_duas_voltas_avisa() {
        let mut p = Progresso::default();
        // A primeira volta traz o dado novo; as seguintes não trazem nada.
        p.registrar_volta(true, &["mesmo dado"]);
        assert_eq!(p.registrar_volta(true, &["mesmo dado"]), Sinal::Seguir);
        assert_eq!(p.registrar_volta(true, &["mesmo dado"]), Sinal::Avisar(2));
    }

    #[test]
    fn progresso_repetir_mesmos_resultados_quatro_voltas_para() {
        let mut p = Progresso::default();
        for _ in 0..4 {
            p.registrar_volta(true, &["mesmo dado"]);
        }
        assert_eq!(p.registrar_volta(true, &["mesmo dado"]), Sinal::Parar(4));
    }

    #[test]
    fn progresso_volta_com_escrita_no_meio_zera() {
        let mut p = Progresso::default();
        p.registrar_volta(true, &["mesmo dado"]);
        p.registrar_volta(true, &["mesmo dado"]);
        assert_eq!(p.registrar_volta(false, &[]), Sinal::Seguir);
        assert_eq!(p.registrar_volta(true, &["mesmo dado"]), Sinal::Seguir);
        assert_eq!(p.registrar_volta(true, &["mesmo dado"]), Sinal::Avisar(2));
    }

    #[test]
    fn progresso_diferenca_so_de_espacos_conta_como_igual() {
        let mut p = Progresso::default();
        p.registrar_volta(true, &["um   texto   aqui"]);
        assert_eq!(p.registrar_volta(true, &["um texto aqui"]), Sinal::Seguir);
        assert_eq!(
            p.registrar_volta(true, &[" um texto aqui "]),
            Sinal::Avisar(2)
        );
    }
}
