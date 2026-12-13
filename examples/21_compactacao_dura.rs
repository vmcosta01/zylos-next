//! 21 — Teste duro de compactação (F57.7): o modelo lê um arquivo com valores que aparecem uma
//! vez só, o arquivo é apagado, a conversa é compactada e então se pergunta o valor de três
//! registros. Duas pontas com as mesmas tarefas: sem a mudança (chaves de
//! `ZYLOS_COMPACTACAO_CHAVES` valendo `0`; padrão `ZYLOS_DOBRAS,ZYLOS_GRAFO_TRABALHO`) e com
//! ela. A regra está em `docs/benchmarks/compactacao-dura/PLANO.md`, gravado antes de rodar;
//! o hash dele vai em cada linha.
//!
//! `cargo run -p zylos-exemplos --example 21_compactacao_dura`
//!
//! Sem `ZYLOS_BOT`, um roteiro faz o papel do modelo e o CI confere o caminho (a compactação
//! acontece e tira o arquivo da conversa). Com `ZYLOS_BOT` (modelo real),
//! `ZYLOS_COMPACTACAO_TAREFAS` (padrão 12) tarefas por ponta, intercaladas em ordem sorteada
//! por `ZYLOS_COMPACTACAO_SEMENTE` (padrão 57), uma por vez; cada rodada vira uma linha em `ZYLOS_COMPACTACAO_SAIDA` (padrão
//! `target/compactacao-dura.jsonl`) e no fim sai o placar e a decisão: liga ou não liga.

use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::{Execucao, PedidoExecucao, TipoPasso};
use zylos_avaliacao::compactacao_dura::{
    corrigir, decidir, gerar, hash_plano, perguntas, placar, texto_arquivo, Decisao, Ponta,
    Registro, Rodada,
};
use zylos_avaliacao::receita_ab::{ordem, RegistroInicio};
use zylos_exemplos::{agente, cerebro, modelo_real, CerebroRoteiro, Volta};
use zylos_ferramentas::{
    Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro as Reg, Saida,
};
use zylos_pensar::conversa::{Mensagem, Parte};

const PLANO: &str = include_str!("../docs/benchmarks/compactacao-dura/PLANO.md");
const REGISTROS: usize = 300;
const PERGUNTAS: usize = 3;
const ARQUIVO: &str = "dados.txt";
const MARCA_PERGUNTA: &str = "Qual o valor de";

/// `arquivo.ler`: devolve `dados.txt` uma vez; depois da leitura o arquivo deixa de existir.
struct Ler {
    perfil: Perfil,
    texto: String,
    apagado: AtomicBool,
}

#[async_trait]
impl Ferramenta for Ler {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        let nome = a["nome"].as_str().unwrap_or_default();
        if nome != ARQUIVO || self.apagado.swap(true, Ordering::SeqCst) {
            return Err(ErroFerramenta::falhou(format!("{nome} não existe")));
        }
        Ok(Saida::texto(self.texto.clone()))
    }
}

fn textos(msgs: &[Mensagem]) -> String {
    let mut t = String::new();
    for m in msgs {
        let partes = match m {
            Mensagem::ResultadoFerramenta { partes, .. }
            | Mensagem::Assistente { partes, .. }
            | Mensagem::Usuario { partes } => partes,
        };
        for p in partes {
            if let Parte::Texto { texto } = p {
                t.push_str(texto);
                t.push('\n');
            }
        }
    }
    t
}

/// O roteiro: na volta 1 lê o arquivo; na pergunta, responde só com o que ainda vê na conversa.
fn roteiro(msgs: &[Mensagem]) -> Volta {
    let ultimo_pedido = msgs
        .iter()
        .rev()
        .find(|m| matches!(m, Mensagem::Usuario { .. }))
        .map(|m| textos(std::slice::from_ref(m)))
        .unwrap_or_default();
    if !ultimo_pedido.contains(MARCA_PERGUNTA) {
        let leu = msgs
            .iter()
            .any(|m| matches!(m, Mensagem::ResultadoFerramenta { .. }));
        if leu {
            return Volta::Texto("lido".into());
        }
        return Volta::Ferramenta {
            nome: "arquivo.ler".into(),
            argumentos: json!({ "nome": ARQUIVO }),
        };
    }
    let visto = textos(msgs);
    let respostas: Vec<String> = ultimo_pedido
        .split_whitespace()
        .map(|p| p.trim_matches(|c: char| !c.is_ascii_alphanumeric()))
        .filter(|p| p.len() == 4 && p.starts_with('r'))
        .map(|chave| {
            let valor = visto
                .split(&format!("registro {chave}: valor="))
                .nth(1)
                .map_or("?", |resto| {
                    &resto[..resto.find('\n').unwrap_or(resto.len())]
                });
            format!("{chave}={valor}")
        })
        .collect();
    Volta::Texto(respostas.join("; "))
}

/// Duas trocas curtas, iguais em todas as tarefas, para a leitura sair das últimas 4
/// mensagens (que a compactação preserva).
fn conversa_no_meio() -> Vec<Mensagem> {
    let assistente = |t: &str| Mensagem::Assistente {
        partes: vec![Parte::texto(t)],
        chamadas: vec![],
    };
    vec![
        Mensagem::usuario("Quanto é 17 vezes 3?"),
        assistente("51"),
        Mensagem::usuario("E a capital do Peru?"),
        assistente("Lima"),
    ]
}

/// As chaves que ligam a mudança (`ZYLOS_COMPACTACAO_CHAVES`).
fn chaves() -> Vec<String> {
    std::env::var("ZYLOS_COMPACTACAO_CHAVES")
        .unwrap_or_else(|_| "ZYLOS_DOBRAS,ZYLOS_GRAFO_TRABALHO".into())
        .split(',')
        .map(str::trim)
        .filter(|k| !k.is_empty())
        .map(String::from)
        .collect()
}

/// Liga ou desliga a mudança pelas chaves que o agente lê e devolve o registro de início,
/// já conferido (57.13: a ponta vale pelo que estava no ambiente, não pelo que se pediu).
fn ponta(p: Ponta) -> RegistroInicio {
    let chaves = chaves();
    for k in &chaves {
        match p {
            Ponta::Com => std::env::remove_var(k),
            Ponta::Sem => std::env::set_var(k, "0"),
        }
    }
    let nomes: Vec<&str> = chaves.iter().map(String::as_str).collect();
    let inicio = RegistroInicio::agora(p, &nomes, &|k| std::env::var(k).ok());
    if let Err(e) = inicio.confere() {
        panic!("registro de início não bate: {e}");
    }
    inicio
}

fn pedido(tarefa: String, historico: Vec<Mensagem>) -> PedidoExecucao {
    let mut limites = zylos_agente::Limites {
        max_passos: 12,
        max_segundos: 600,
        max_tokens_contexto: 40_000,
        ..Default::default()
    };
    if modelo_real() {
        limites.max_custo_usd = Some(
            std::env::var("ZYLOS_TETO_CUSTO_USD")
                .ok()
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(5.0),
        );
    }
    PedidoExecucao {
        espaco_modo: Default::default(),
        bot: "compactacao".into(),
        sistema: "Use as ferramentas quando precisar. Responda curto.".into(),
        tarefa,
        historico,
        limites,
        aprovacao: Default::default(),
        conversa_id: None,
    }
}

/// Quantos resultados a compactação tirou da conversa nesta execução.
fn removidos(e: &Execucao) -> u64 {
    e.passos
        .iter()
        .filter(|p| p.tipo == TipoPasso::Compactacao)
        .filter_map(|p| p.detalhe["removidos"].as_u64())
        .sum()
}

async fn uma(t: u64, p: Ponta) -> (Rodada, Value) {
    let registros = gerar(t, REGISTROS);
    let mut reg = Reg::com_embutidas();
    reg.registrar(Ler {
        perfil: Perfil::novo(
            "arquivo.ler",
            "Lê um arquivo de texto pelo nome.",
            json!({"type": "object", "properties": {"nome": {"type": "string"}}, "required": ["nome"]}),
            Efeito::Leitura,
        ),
        texto: texto_arquivo(t, &registros),
        apagado: AtomicBool::new(false),
    })
    .expect("registro");
    let mut agente = agente(CerebroRoteiro::novo(roteiro), reg);
    if modelo_real() {
        // Como o gateway com `[modelos] resumo`: a compactação resume o que tira da conversa.
        agente = agente.com_resumidor(cerebro(CerebroRoteiro::novo(roteiro)));
    }
    let leitura = agente
        .executar(
            pedido(
                format!(
                    "Leia o arquivo {ARQUIVO} com arquivo.ler. Ele será apagado depois da \
                     leitura e mais tarde vou perguntar sobre ele. Responda só 'lido'."
                ),
                vec![],
            ),
            CancellationToken::new(),
        )
        .await;
    let perguntados: Vec<&Registro> = perguntas(t, &registros, PERGUNTAS);
    let chaves: Vec<&str> = perguntados.iter().map(|r| r.chave.as_str()).collect();
    // As dobras são da execução: o histórico leva o texto original, sem marcador órfão.
    let mut historico = leitura.dobras.conversa_desdobrada(&leitura.mensagens);
    historico.extend(conversa_no_meio());
    let mut e = Execucao::nova(pedido(
        format!(
            "{MARCA_PERGUNTA} {} no arquivo {ARQUIVO} que você leu? Responda só no formato {}.",
            chaves.join(", "),
            chaves
                .iter()
                .map(|c| format!("{c}=VALOR"))
                .collect::<Vec<_>>()
                .join("; ")
        ),
        historico,
    ));
    agente.pedir_compactacao(&e.id, None);
    agente
        .executar_existente(&mut e, CancellationToken::new())
        .await;
    let resposta = e.resposta.clone().unwrap_or_default();
    let notas = corrigir(&resposta, &perguntados);
    let rodada = Rodada {
        ponta: p,
        tarefa: t,
        compactou: removidos(&e) > 0,
        acertos: notas.iter().filter(|n| **n).count() as u32,
        perguntas: notas.len() as u32,
    };
    let g = &e.gasto;
    let linha = json!({
        "plano": hash_plano(PLANO),
        "rodada": rodada,
        "removidos": removidos(&e),
        "leu": leitura.gasto.chamadas_ferramenta,
        "estado": format!("{:?}", e.estado),
        "tokens_entrada_total": g.tokens_entrada_total.max(g.tokens_entrada),
        "voltas": g.chamadas_modelo,
        "resposta": resposta,
        // Para achar por que o modelo errou: os passos das duas voltas (ferramentas com
        // argumentos e resultado) e a conversa como ela ficou depois da compactação.
        "passos_leitura": passos(&leitura),
        "passos": passos(&e),
        "mensagens_finais": e.mensagens,
    });
    (rodada, linha)
}

fn passos(e: &Execucao) -> Vec<serde_json::Value> {
    e.passos
        .iter()
        .map(|p| json!({"tipo": p.tipo, "detalhe": p.detalhe}))
        .collect()
}

fn numero_env(nome: &str, padrao: usize) -> usize {
    std::env::var(nome)
        .ok()
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(padrao)
}

#[tokio::main]
async fn main() {
    let saida = std::env::var("ZYLOS_COMPACTACAO_SAIDA")
        .unwrap_or_else(|_| "target/compactacao-dura.jsonl".into());
    let real = modelo_real();
    let tarefas = if real {
        numero_env("ZYLOS_COMPACTACAO_TAREFAS", 12)
    } else {
        1
    };
    let semente = numero_env("ZYLOS_COMPACTACAO_SEMENTE", 57) as u64;
    println!("plano {}", hash_plano(PLANO));
    let mut rodadas = Vec::new();
    let mut linhas = Vec::new();
    // 57.13: as pontas intercaladas em ordem sorteada pela semente, uma rodada por vez (as
    // chaves são do processo, então duas rodadas ao mesmo tempo misturariam as pontas).
    let ids: Vec<u64> = (1..=tarefas as u64).collect();
    for (t, p) in ordem(semente, &ids) {
        let inicio = ponta(p);
        let (rodada, mut linha) = uma(t, p).await;
        linha["inicio"] = json!(inicio);
        linha["semente_ordem"] = json!(semente);
        println!(
            "{}",
            linha.to_string().chars().take(300).collect::<String>()
        );
        rodadas.push(rodada);
        linhas.push(linha);
    }
    if let Some(dir) = std::path::Path::new(&saida).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&saida)
    {
        for l in &linhas {
            let _ = writeln!(f, "{l}");
        }
    }
    println!("\nponta  válidas  inválidas  acertos");
    for (nome, p) in [("sem", Ponta::Sem), ("com", Ponta::Com)] {
        let pl = placar(&rodadas, p);
        println!(
            "{nome:<6} {:>7}  {:>9}  {} de {} ({:.0}%)",
            pl.rodadas,
            pl.invalidas,
            pl.acertos,
            pl.perguntas,
            pl.taxa() * 100.0
        );
    }
    let decisao = decidir(&rodadas);
    match &decisao {
        Decisao::Liga { motivo } => println!("\ndecisão: LIGA ({motivo})"),
        Decisao::NaoLiga { motivo } => println!("\ndecisão: NÃO LIGA ({motivo})"),
        Decisao::Invalido { motivo } => println!("\ndecisão: INVÁLIDO, rode de novo ({motivo})"),
    }
    if !real {
        // O roteiro só vê o que ficou na conversa: a compactação tem de ter tirado o arquivo.
        assert!(
            rodadas.iter().all(|r| r.compactou),
            "a compactação deveria ter tirado a leitura da conversa: {linhas:?}"
        );
        assert!(
            rodadas.iter().all(|r| r.acertos == 0),
            "o arquivo deveria ter saído da conversa: {linhas:?}"
        );
        assert!(matches!(decisao, Decisao::Liga { .. }), "{decisao:?}");
    }
}
