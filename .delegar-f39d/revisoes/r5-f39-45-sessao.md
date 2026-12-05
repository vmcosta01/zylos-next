Você é revisor de código Rust do zylos-next (repositório público, tudo em Rust). Revise SÓ esta tarefa, em duas partes:
1. CUMPRE O PEDIDO? Compare item por item com a especificação abaixo. Liste o que falta ou foi feito diferente.
2. QUALIDADE: bugs reais, casos de borda, segurança (SQL, segredos, determinismo), testes frágeis, clippy.
Responda em português, no formato: "VEREDITO: aprovado | aprovado com ajustes | reprovado", depois uma lista numerada de problemas, cada um com arquivo, trecho e correção sugerida (código curto). Não reescreva os arquivos inteiros. Sem elogios. No máximo 60 linhas.

=== ESPECIFICAÇÃO DA TAREFA ===
TAREFA:
Item F39.45 (inspirado no codixing): números reais de tokens e custo em sessão completa, não estimativas, comparando um agente "puro" (vanilla) com o zylos na mesma tarefa, e recall por fronteira de palavra (identificador não pontua por substring).

Crie a crate `crates/zylos-medicao` (eu registro no workspace; Cargo.toml com version/edition/rust-version/license `.workspace = true`, deps serde, serde_json, thiserror; lints.workspace = true; `[[bin]] name = "zylos-medicao" path = "src/main.rs"`). O `lib.rs` é meu e declara `pub mod sessao; pub mod recall; pub mod estatistica; pub mod portao;` — escreva SÓ `src/sessao.rs` e `src/recall.rs` (outro colega faz estatistica.rs e portao.rs; não os use).
recall.rs:
- `pub fn contem_palavra(texto: &str, termo: &str) -> bool`: casamento por fronteira de palavra, sensível a identificador: caracteres de palavra são alfanuméricos Unicode e '_' ; "log" NÃO casa "login" nem "log_in" nem "dialog", casa "log." e "(log)". Termos com '::' ou '.' (ex.: "Grafo::abrir", "mod.rs") casam como sequência literal com fronteira nas pontas.
- `pub fn recall(resposta: &str, esperados: &[String]) -> (usize, usize)` (achados, total) e `pub fn taxa`.
sessao.rs:
- Formato de entrada: JSONL, uma linha por chamada ao modelo: `{"braco":"vanilla"|"zylos","tarefa":"id","modelo":"nome","tokens_entrada":u64,"tokens_saida":u64,"tokens_cache_lidos":u64(opcional, padrão 0),"custo_usd":f64(opcional)}`, mais linhas `{"braco":..,"tarefa":..,"resposta_final":"texto","esperados":["id1",..]}`. Esses números vêm do campo `usage` que o provedor devolveu (não estimar).
- `pub struct TabelaPrecos` (modelo -> preço por milhão de tokens de entrada, saída e cache lido), carregada de JSON; custo = custo_usd quando veio do provedor, senão calculado pela tabela; modelo sem preço => custo None e o relatório diz "sem preço" (nunca inventa).
- `pub fn relatorio(linhas: &str, precos: &TabelaPrecos, limiar_recall: f64) -> Result<Relatorio, ErroSessao>`: por tarefa e no total: tokens de cada braço, redução percentual de tokens do zylos vs vanilla, custo de cada braço, recall de cada braço pela fronteira de palavra. Linha JSON inválida = erro com o número da linha. Tarefa que só tem um braço fica de fora e é listada em `incompletas`. `Relatorio.aprovado` = recall do zylos >= limiar em todas as tarefas completas. Inclua `pub fn markdown(&self) -> String` com tabela e a frase fixa "Medido em sessão completa a partir do usage devolvido pelo provedor; tarefas incompletas ficam de fora."
Escreva também `src/main.rs`: `zylos-medicao sessao --entrada ARQ.jsonl [--precos precos.json] [--limiar 0.8] [--saida DIR]` grava `DIR/sessao.json` e `DIR/sessao.md`, sai com código 1 se não aprovado; e `zylos-medicao portao ...` apenas chama `zylos_medicao::portao::principal(&args[2..])` (que devolve `i32`, código de saída) — não implemente o portão.
Testes: fronteira de palavra (os casos acima); relatório com 2 tarefas sintéticas; custo None sem preço; erro com número da linha; tarefa incompleta fica de fora.

=== RESULTADO DOS TESTES ===
Compila e os testes passam.

=== crates/zylos-medicao/src/recall.rs ===
fn eh_palavra(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

pub fn contem_palavra(texto: &str, termo: &str) -> bool {
    if termo.contains("::") || termo.contains('.') {
        for pos in texto.match_indices(termo).map(|(i, _)| i) {
            let antes_ok = pos == 0 || !eh_palavra(texto[..pos].chars().next_back().unwrap_or(' '));
            let fim = pos + termo.len();
            let depois_ok = fim >= texto.len()
                || !eh_palavra(texto[fim..].chars().next().unwrap_or(' '));
            if antes_ok && depois_ok {
                return true;
            }
        }
        return false;
    }

    for (i, _) in texto.match_indices(termo) {
        let antes_ok = i == 0 || !eh_palavra(texto[..i].chars().next_back().unwrap_or(' '));
        let fim = i + termo.len();
        let depois_ok = fim >= texto.len()
            || !eh_palavra(texto[fim..].chars().next().unwrap_or(' '));
        if antes_ok && depois_ok {
            return true;
        }
    }
    false
}

pub fn recall(resposta: &str, esperados: &[String]) -> (usize, usize) {
    let achados = esperados.iter().filter(|t| contem_palavra(resposta, t)).count();
    (achados, esperados.len())
}

pub fn taxa(achados: usize, total: usize) -> f64 {
    if total == 0 {
        return 1.0;
    }
    achados as f64 / total as f64
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn fronteira_de_palavra() {
        assert!(!contem_palavra("login", "log"));
        assert!(!contem_palavra("log_in", "log"));
        assert!(!contem_palavra("dialog", "log"));
        assert!(contem_palavra("log.", "log"));
        assert!(contem_palavra("(log)", "log"));
        assert!(contem_palavra("Grafo::abrir()", "Grafo::abrir"));
        assert!(!contem_palavra("xGrafo::abrir", "Grafo::abrir"));
        assert!(contem_palavra("veja mod.rs aqui", "mod.rs"));
    }

    #[test]
    fn calcula_recall() {
        let esp = vec!["log".to_string(), "erro".to_string()];
        assert_eq!(recall("o log falhou", &esp), (1, 2));
    }
}

=== crates/zylos-medicao/src/sessao.rs ===
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;

use crate::recall;

#[derive(Error, Debug)]
pub enum ErroSessao {
    #[error("linha {numero} invalida: {motivo}")]
    LinhaInvalida { numero: usize, motivo: String },
    #[error("json invalido: {0}")]
    Json(String),
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum LinhaRaw {
    Braco(String),
    Tarefa(String),
    Modelo(Option<String>),
    TokensEntrada(Option<u64>),
    TokensSaida(Option<u64>),
    TokensCacheLidos(Option<u64>),
    CustoUsd(Option<f64>),
    RespostaFinal(Option<String>),
    Esperados(Option<Vec<String>>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrecoModelo {
    pub entrada_por_milhao: f64,
    pub saida_por_milhao: f64,
    pub cache_lido_por_milhao: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TabelaPrecos(pub HashMap<String, PrecoModelo>);

impl TabelaPrecos {
    pub fn de_json(json: &str) -> Result<Self, ErroSessao> {
        serde_json::from_str(json).map_err(|e| ErroSessao::Json(e.to_string()))
    }
}

#[derive(Debug, Default)]
struct Acumulado {
    tokens_entrada: u64,
    tokens_saida: u64,
    tokens_cache: u64,
    custo: Option<f64>,
    resposta: Option<String>,
    esperados: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct LadoTarefa {
    pub tokens_entrada: u64,
    pub tokens_saida: u64,
    pub tokens_total: u64,
    pub custo: Option<f64>,
    pub recall: f64,
}

#[derive(Debug, Serialize)]
pub struct ResumoTarefa {
    pub tarefa: String,
    pub vanilla: LadoTarefa,
    pub zylos: LadoTarefa,
    pub reducao_tokens_pct: f64,
}

#[derive(Debug, Serialize)]
pub struct Relatorio {
    pub tarefas: Vec<ResumoTarefa>,
    pub incompletas: Vec<String>,
    pub total_vanilla_tokens: u64,
    pub total_zylos_tokens: f64,
    pub total_reducao_pct: f64,
    pub total_vanilla_custo: Option<f64>,
    pub total_zylos_custo: Option<f64>,
    pub aprovado: bool,
}

impl Relatorio {
    pub fn markdown(&self) -> String {
        let mut s = String::new();
        s.push_str("# Relatorio de Medicao\n\n");
        s.push_str("| Tarefa | Vanilla Tokens | Zylos Tokens | Reducao % | Vanilla Custo | Zylos Custo | Vanilla Recall | Zylos Recall |\n");
        s.push_str("|---|---|---|---|---|---|---|---|\n");
        for r in &self.tarefas {
            let cv = formatar_custo(r.vanilla.custo);
            let cz = formatar_custo(r.zylos.custo);
            s.push_str(&format!(
                "| {} | {} | {} | {:.2} | {} | {} | {:.4} | {:.4} |\n",
                r.tarefa,
                r.vanilla.tokens_total,
                r.zylos.tokens_total,
                r.reducao_tokens_pct,
                cv,
                cz,
                r.vanilla.recall,
                r.zylos.recall
            ));
        }
        s.push_str("\nMedido em sessao completa a partir do usage devolvido pelo provedor; tarefas incompletas ficam de fora.\n");
        s
    }
}

fn formatar_custo(c: Option<f64>) -> String {
    match c {
        Some(v) => format!("{v:.6}"),
        None => "sem preco".to_string(),
    }
}

fn somar_custo(acum: &mut Option<f64>, novo: Option<f64>) {
    match (*acum, novo) {
        (Some(a), Some(b)) => *acum = Some(a + b),
        (None, Some(b)) => *acum = Some(b),
        (Some(_), None) | (None, None) => {}
    }
}

fn construir_lado(acc: &Acumulado, precos: &TabelaPrecos, modelo: &Option<String>) -> LadoTarefa {
    let total = acc.tokens_entrada + acc.tokens_saida;
    let custo = acc.custo.or_else(|| {
        modelo.as_ref().and_then(|m| precos.0.get(m)).map(|p| {
            (acc.tokens_entrada as f64 * p.entrada_por_milhao
                + acc.tokens_saida as f64 * p.saida_por_milhao
                + acc.tokens_cache as f64 * p.cache_lido_por_milhao)
                / 1_000_000.0
        })
    });
    let (ach, tot) = recall::recall(acc.resposta.as_deref().unwrap_or(""), &acc.esperados);
    LadoTarefa {
        tokens_entrada: acc.tokens_entrada,
        tokens_saida: acc.tokens_saida,
        tokens_total: total,
        custo,
        recall: recall::taxa(ach, tot),
    }
}

pub fn relatorio(linhas: &str, precos: &TabelaPrecos, limiar_recall: f64) -> Result<Relatorio, ErroSessao> {
    let mut tarefas: HashMap<String, HashMap<String, Acumulado>> = HashMap::new();
    let mut modelos: HashMap<String, Option<String>> = HashMap::new();

    for (idx, linha) in linhas.lines().enumerate() {
        let linha = linha.trim();
        if linha.is_empty() {
            continue;
        }
        let num = idx + 1;
        let parsed: Vec<LinhaRaw> = serde_json::from_str(linha).map_err(|e| ErroSessao::LinhaInvalida {
            numero: num,
            motivo: e.to_string(),
        })?;

        let mut braco = None;
        let mut tarefa = None;
        for item in &parsed {
            match item {
                LinhaRaw::Braco(b) => braco = Some(b.clone()),
                LinhaRaw::Tarefa(t) => tarefa = Some(t.clone()),
                _ => {}
            }
        }
        let braco = braco.ok_or(ErroSessao::LinhaInvalida {
            numero: num,
            motivo: "braco ausente".into(),
        })?;
        let tarefa = tarefa.ok_or(ErroSessao::LinhaInvalida {
            numero: num,
            motivo: "tarefa ausente".into(),
        })?;

        let chave = format!("{tarefa}|{braco}");
        let acc = tarefas.entry(tarefa.clone()).or_default().entry(braco.clone()).or_default();

        for item in parsed {
            match item {
                LinhaRaw::Modelo(m) => { modelos.insert(chave.clone(), m); }
                LinhaRaw::TokensEntrada(v) => { acc.tokens_entrada += v.unwrap_or(0); }
                LinhaRaw::TokensSaida(v) => { acc.tokens_saida += v.unwrap_or(0); }
                LinhaRaw::TokensCacheLidos(v) => { acc.tokens_cache += v.unwrap_or(0); }
                LinhaRaw::CustoUsd(v) => { somar_custo(&mut acc.custo, v); }
                LinhaRaw::RespostaFinal(v) => { if let Some(r) = v { acc.resposta = Some(r); } }
                LinhaRaw::Esperados(v) => { if let Some(e) = v { acc.esperados.extend(e); } }
                _ => {}
            }
        }
    }

    let mut resumos = Vec::new();
    let mut incompletas = Vec::new();
    let mut tv_tokens = 0u64;
    let mut tz_tokens = 0u64;
    let mut tv_custo = None;
    let mut tz_custo = None;
    let mut aprovado = true;

    let mut chaves: Vec<_> = tarefas.keys().cloned().collect();
    chaves.sort();

    for t in chaves {
        let lados = &tarefas[&t];
        if !lados.contains_key("vanilla") || !lados.contains_key("zylos") {
            incompletas.push(t);
            continue;
        }
        let av = lados.get("vanilla").unwrap();
        let az = lados.get("zylos").unwrap();
        let mv = modelos.get(&format!("{t}|vanilla")).and_then(|o| o.as_ref()).cloned();
        let mz = modelos.get(&format!("{t}|zylos")).and_then(|o| o.as_ref()).cloned();

        let lv = construir_lado(av, precos, &mv);
        let lz = construir_lado(az, precos, &mz);

        if lz.recall < limiar_recall {
            aprovado = false;
        }

        let red = if lv.tokens_total > 0 {
            (lv.tokens_total as f64 - lz.tokens_total as f64) / lv.tokens_total as f64 * 100.0
        } else {
            0.0
        };

        tv_tokens += lv.tokens_total;
        tz_tokens += lz.tokens_total;
        somar_custo(&mut tv_custo, lv.custo);
        somar_custo(&mut tz_custo, lz.custo);

        resumos.push(ResumoTarefa {
            tarefa: t,
            vanilla: lv,
            zylos: lz,
            reducao_tokens_pct: red,
        });
    }

    let red_total = if tv_tokens > 0 {
        (tv_tokens as f64 - tz_tokens as f64) / tv_tokens as f64 * 100.0
    } else {
        0.0
    };

    Ok(Relatorio {
        tarefas: resumos,
        incompletas,
        total_vanilla_tokens: tv_tokens,
        total_zylos_tokens: tz_tokens as f64,
        total_reducao_pct: red_total,
        total_vanilla_custo: tv_custo,
        total_zylos_custo: tz_custo,
        aprovado,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn precos_vazio() -> TabelaPrecos {
        TabelaPrecos::default()
    }

    #[test]
    fn duas_tarefas_sinteticas() {
        let jsonl = r#"{"braco":"vanilla","tarefa":"t1","modelo":"m1","tokens_entrada":100,"tokens_saida":50}
{"braco":"zylos","tarefa":"t1","modelo":"m1","tokens_entrada":80,"tokens_saida":40}
{"braco":"vanilla","tarefa":"t1","resposta_final":"use log aqui","esperados":["log"]}
{"braco":"zylos","tarefa":"t1","resposta_final":"use log aqui","esperados":["log"]}
{"braco":"vanilla","tarefa":"t2","modelo":"m1","tokens_entrada":200,"tokens_saida":100}
{"braco":"zylos","tarefa":"t2","modelo":"m1","tokens_entrada":150,"tokens_saida":80}
{"braco":"vanilla","tarefa":"t2","resposta_final":"ok","esperados":["log"]}
{"braco":"zylos","tarefa":"t2","resposta_final":"log ok","esperados":["log"]}"#;
        let r = relatorio(jsonl, &precos_vazio(), 0.9).unwrap();
        assert_eq!(r.tarefas.len(), 2);
        assert!(r.aprovado);
    }

    #[test]
    fn custo_none_sem_preco() {
        let jsonl = r#"{"braco":"vanilla","tarefa":"t1","modelo":"desconhecido","tokens_entrada":10,"tokens_saida":5}
{"braco":"zylos","tarefa":"t1","modelo":"desconhecido","tokens_entrada":8,"tokens_saida":4}
{"braco":"vanilla","tarefa":"t1","resposta_final":"x","esperados":[]}
{"braco":"zylos","tarefa":"t1","resposta_final":"x","esperados":[]}"#;
        let r = relatorio(jsonl, &precos_vazio(), 0.5).unwrap();
        assert!(r.tarefas[0].vanilla.custo.is_none());
    }

    #[test]
    fn erro_com_numero_da_linha() {
        let jsonl = "invalido";
        let err = relatorio(jsonl, &precos_vazio(), 0.5).unwrap_err();
        match err {
            ErroSessao::LinhaInvalida { numero, .. } => assert_eq!(numero, 1),
            _ => panic!("esperado linha invalida"),
        }
    }

    #[test]
    fn tarefa_incompleta_fica_de_fora() {
        let jsonl = r#"{"braco":"vanilla","tarefa":"t1","modelo":"m","tokens_entrada":10,"tokens_saida":5}"#;
        let r = relatorio(jsonl, &precos_vazio(), 0.5).unwrap();
        assert!(r.tarefas.is_empty());
        assert_eq!(r.incompletas, vec!["t1"]);
    }
}

=== crates/zylos-medicao/src/main.rs ===
use std::env;
use std::fs;
use std::path::Path;
use std::process;

fn uso() {
    eprintln!("uso: zylos-medicao sessao --entrada ARQ.jsonl [--precos precos.json] [--limiar 0.8] [--saida DIR]");
    eprintln!("     zylos-medicao portao ...");
}

fn falha(mensagem: &str) -> ! {
    eprintln!("{}", mensagem);
    process::exit(2);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        uso();
        process::exit(2);
    }

    match args[1].as_str() {
        "portao" => {
            let codigo = zylos_medicao::portao::principal(&args[2..]);
            process::exit(codigo);
        }
        "sessao" => executar_sessao(&args[2..]),
        _ => {
            uso();
            process::exit(2);
        }
    }
}

fn executar_sessao(args: &[String]) {
    let mut entrada = None;
    let mut precos_caminho = None;
    let mut limiar = 0.8_f64;
    let mut saida = String::from("target/medicao");

    let mut iterador = args.iter();
    while let Some(arg) = iterador.next() {
        match arg.as_str() {
            "--entrada" => entrada = iterador.next().map(String::as_str),
            "--precos" => precos_caminho = iterador.next().map(String::as_str),
            "--limiar" => {
                let valor = iterador.next().unwrap_or_else(|| falha("falta valor em --limiar"));
                limiar = valor.parse().unwrap_or_else(|_| falha("--limiar invalido"));
            }
            "--saida" => saida = iterador.next().unwrap_or_else(|| falha("falta valor em --saida")).clone(),
            _ => falha(&format!("argumento desconhecido: {}", arg)),
        }
    }

    let caminho_entrada = entrada.unwrap_or_else(|| falha("--entrada obrigatorio"));
    let linhas = fs::read_to_string(caminho_entrada)
        .unwrap_or_else(|e| falha(&format!("erro ao ler entrada: {}", e)));

    let tabela = match precos_caminho {
        Some(caminho) => {
            let texto = fs::read_to_string(caminho)
                .unwrap_or_else(|e| falha(&format!("erro ao ler precos: {}", e)));
            zylos_medicao::sessao::TabelaPrecos::de_json(&texto)
                .unwrap_or_else(|e| falha(&format!("erro no parse de precos: {}", e)))
        }
        None => zylos_medicao::sessao::TabelaPrecos::default(),
    };

    let relatorio = zylos_medicao::sessao::relatorio(&linhas, &tabela, limiar)
        .unwrap_or_else(|e| falha(&format!("erro na medicao: {}", e)));

    fs::create_dir_all(&saida).unwrap_or_else(|e| falha(&format!("erro ao criar diretorio: {}", e)));

    let json = serde_json::to_string_pretty(&relatorio)
        .unwrap_or_else(|e| falha(&format!("erro ao serializar: {}", e)));
    fs::write(Path::new(&saida).join("sessao.json"), json)
        .unwrap_or_else(|e| falha(&format!("erro ao gravar json: {}", e)));

    let markdown = relatorio.markdown();
    fs::write(Path::new(&saida).join("sessao.md"), &markdown)
        .unwrap_or_else(|e| falha(&format!("erro ao gravar md: {}", e)));

    print!("{}", markdown);

    if relatorio.aprovado {
        process::exit(0);
    } else {
        process::exit(1);
    }
}
