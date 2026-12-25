//! 21 — Teste duro de compactação (F57.7): o modelo lê dois arquivos com códigos que
//! aparecem uma vez só e frases de prosa, negação e mudança; os arquivos são apagados, a
//! conversa é compactada e então se pergunta por tipo. Duas pontas com as mesmas tarefas:
//! sem a mudança (chaves de `ZYLOS_COMPACTACAO_CHAVES` valendo `0`; padrão
//! `ZYLOS_DOBRAS,ZYLOS_GRAFO_TRABALHO`) e com ela. A regra está em
//! `docs/benchmarks/compactacao-dura/PLANO.md`, gravado antes de rodar; o hash dele vai em
//! cada linha.
//!
//! `cargo run -p zylos-exemplos --example 21_compactacao_dura`
//!
//! Sem `ZYLOS_BOT`, um roteiro faz o papel do modelo e o CI confere o caminho (a compactação
//! acontece e tira os arquivos da conversa). Com `ZYLOS_BOT` (modelo real),
//! `ZYLOS_COMPACTACAO_TAREFAS` (padrão 12) tarefas por ponta, intercaladas em ordem sorteada
//! por `ZYLOS_COMPACTACAO_SEMENTE` (padrão 57), uma por vez; cada rodada vira uma linha em
//! `ZYLOS_COMPACTACAO_SAIDA` (padrão `target/compactacao-dura.jsonl`) e no fim sai o placar e
//! a decisão: liga ou não liga.

use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::{Agente, Execucao, MotivoFim, PedidoExecucao, TipoPasso};
use zylos_avaliacao::compactacao_dura::{
    arquivos, decidir, gerar, hash_plano, perguntas_de, placar, Decisao, Ponta, Rodada,
};
use zylos_avaliacao::compactacao_fatos::{corrigir, relato, Pergunta, Tipo};
use zylos_avaliacao::receita_ab::{ordem, RegistroInicio};
use zylos_exemplos::{agente, cerebro, modelo_real, CerebroRoteiro, Volta};
use zylos_ferramentas::{
    Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro as Reg, Saida,
};
use zylos_pensar::conversa::{Mensagem, Parte};

const PLANO: &str = include_str!("../docs/benchmarks/compactacao-dura/PLANO.md");
const REGISTROS: usize = 300;
const ARQUIVOS: [&str; 2] = ["dados-1.txt", "dados-2.txt"];
/// Vezes que uma execução roda quando o provedor do modelo cai.
const TENTATIVAS: usize = 3;
const MARCA_PERGUNTA: &str = "Sobre os dois arquivos que você leu";

/// `arquivo.ler`: devolve cada arquivo uma vez; depois da leitura ele deixa de existir.
struct Ler {
    perfil: Perfil,
    textos: [String; 2],
    apagados: [AtomicBool; 2],
}

#[async_trait]
impl Ferramenta for Ler {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        let nome = a["nome"].as_str().unwrap_or_default();
        match ARQUIVOS.iter().position(|arquivo| *arquivo == nome) {
            Some(i) if !self.apagados[i].swap(true, Ordering::SeqCst) => {
                Ok(Saida::texto(self.textos[i].clone()))
            }
            _ => Err(ErroFerramenta::falhou(format!("{nome} não existe"))),
        }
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

/// O roteiro: lê os dois arquivos, um por volta; na pergunta, responde os códigos que ainda vê
/// na conversa e `NAO_SEI` no resto.
fn roteiro(msgs: &[Mensagem]) -> Volta {
    // O agente põe notas depois do pedido (estado, lembrança): a pergunta não é a última mensagem.
    let pergunta = msgs
        .iter()
        .map(|m| textos(std::slice::from_ref(m)))
        .find(|t| t.starts_with(MARCA_PERGUNTA));
    let Some(pergunta) = pergunta else {
        let lidos = msgs
            .iter()
            .filter(|m| matches!(m, Mensagem::ResultadoFerramenta { .. }))
            .count();
        return match ARQUIVOS.get(lidos) {
            Some(nome) => Volta::Ferramenta {
                nome: "arquivo.ler".into(),
                argumentos: json!({ "nome": nome }),
            },
            None => Volta::Texto("lido".into()),
        };
    };
    let visto = textos(msgs);
    let respostas: Vec<String> = pergunta
        .lines()
        .filter_map(|linha| linha.split_once(": "))
        .map(|(id, _)| {
            let valor = visto
                .split(&format!("registro {id}: valor="))
                .nth(1)
                .and_then(|resto| resto.lines().next())
                .unwrap_or("NAO_SEI");
            format!("{id}={valor}")
        })
        .collect();
    Volta::Texto(respostas.join("\n"))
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
            // 44.5 e 44.6 são desligadas de fábrica; sem gravar "1" as duas pontas rodariam
            // iguais e o empate diria "liga".
            Ponta::Com => std::env::set_var(k, "1"),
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

/// O provedor do modelo caiu: a execução não mede nada.
fn provedor_caiu(e: &Execucao) -> bool {
    e.motivo_fim == Some(MotivoFim::ErroProvedor)
}

/// A volta 1: o modelo lê os dois arquivos, que somem.
async fn ler(textos: &[String; 2]) -> (Agente, Execucao) {
    let mut reg = Reg::com_embutidas();
    reg.registrar(Ler {
        perfil: Perfil::novo(
            "arquivo.ler",
            "Lê um arquivo de texto pelo nome.",
            json!({"type": "object", "properties": {"nome": {"type": "string"}}, "required": ["nome"]}),
            Efeito::Leitura,
        ),
        textos: textos.clone(),
        apagados: Default::default(),
    })
    .expect("registro");
    let mut agente = agente(CerebroRoteiro::novo(roteiro), reg);
    if modelo_real() {
        // Como o gateway com `[modelos] resumo`: a compactação resume o que tira da conversa.
        agente = agente.com_resumidor(cerebro(CerebroRoteiro::novo(roteiro)));
    }
    let [um, dois] = ARQUIVOS;
    let leitura = agente
        .executar(
            pedido(
                format!(
                    "Leia {um} e depois {dois} com arquivo.ler. São duas partes dos mesmos dados: \
                     {dois} é a mais recente e vale quando mudar algo de {um}. Cada arquivo será \
                     apagado depois da leitura e mais tarde vou perguntar sobre eles. Responda só \
                     'lido'."
                ),
                vec![],
            ),
            CancellationToken::new(),
        )
        .await;
    (agente, leitura)
}

/// A volta 2: compacta a conversa e pergunta.
async fn perguntar(agente: &Agente, perguntas: &[Pergunta], historico: &[Mensagem]) -> Execucao {
    let lista: String = perguntas
        .iter()
        .map(|p| format!("{}: {}\n", p.id, p.texto))
        .collect();
    let mut e = Execucao::nova(pedido(
        format!(
            "{MARCA_PERGUNTA}:\n{lista}Responda uma linha por pergunta, só no formato \
             ID=resposta, sem explicar. Se não souber, escreva ID=NAO_SEI."
        ),
        historico.to_vec(),
    ));
    agente.pedir_compactacao(&e.id, None);
    agente
        .executar_existente(&mut e, CancellationToken::new())
        .await;
    e
}

/// Uma tarefa numa ponta: uma leitura e, a partir dela, uma rodada por tipo de pergunta.
async fn uma(t: u64, p: Ponta) -> Vec<(Rodada, Value)> {
    let registros = gerar(t, REGISTROS);
    let relato = relato(t);
    let textos = arquivos(t, &registros, &relato);
    let (mut agente, mut leitura) = ler(&textos).await;
    for _ in 1..TENTATIVAS {
        if !provedor_caiu(&leitura) {
            break;
        }
        (agente, leitura) = ler(&textos).await;
    }
    // As dobras são da execução: o histórico leva o texto original, sem marcador órfão.
    let mut historico = leitura.dobras.conversa_desdobrada(&leitura.mensagens);
    historico.extend(conversa_no_meio());

    let mut linhas = Vec::new();
    for tipo in Tipo::TODOS {
        let perguntas = perguntas_de(t, tipo, &registros, &relato);
        let mut e = perguntar(&agente, &perguntas, &historico).await;
        for _ in 1..TENTATIVAS {
            if !provedor_caiu(&e) {
                break;
            }
            e = perguntar(&agente, &perguntas, &historico).await;
        }
        let resposta = e.resposta.clone().unwrap_or_default();
        let notas = corrigir(&resposta, &perguntas);
        let rodada = Rodada::nova(
            p,
            t,
            tipo,
            removidos(&e) >= ARQUIVOS.len() as u64,
            !provedor_caiu(&leitura) && !provedor_caiu(&e),
            &notas,
        );
        let ids: Vec<&str> = perguntas.iter().map(|q| q.id.as_str()).collect();
        let g = &e.gasto;
        let linha = json!({
            "plano": hash_plano(PLANO),
            "rodada": rodada,
            "notas": ids.iter().zip(&notas).collect::<Vec<_>>(),
            "removidos": removidos(&e),
            "leu": leitura.gasto.chamadas_ferramenta,
            "estado": format!("{:?}", e.estado),
            "motivo_fim": e.motivo_fim,
            "tokens_entrada_total": g.tokens_entrada_total.max(g.tokens_entrada),
            "voltas": g.chamadas_modelo,
            "resposta": resposta,
            // Para achar por que o modelo errou: os passos das duas voltas (ferramentas com
            // argumentos e resultado) e a conversa como ela ficou depois da compactação.
            "passos_leitura": passos(&leitura),
            "passos": passos(&e),
            "mensagens_finais": e.mensagens,
        });
        linhas.push((rodada, linha));
    }
    linhas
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
    if let Some(dir) = std::path::Path::new(&saida).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    // Cada linha vai para o disco na hora: uma queda no meio não perde o que já foi medido.
    let mut arquivo = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&saida)
        .unwrap_or_else(|e| panic!("não abri {saida}: {e}"));
    let mut rodadas = Vec::new();
    let mut linhas = Vec::new();
    // 57.13: as pontas intercaladas em ordem sorteada pela semente, uma rodada por vez (as
    // chaves são do processo, então duas rodadas ao mesmo tempo misturariam as pontas).
    let ids: Vec<u64> = (1..=tarefas as u64).collect();
    for (t, p) in ordem(semente, &ids) {
        let inicio = ponta(p);
        for (rodada, mut linha) in uma(t, p).await {
            linha["inicio"] = json!(inicio);
            linha["semente_ordem"] = json!(semente);
            println!(
                "{}",
                linha.to_string().chars().take(300).collect::<String>()
            );
            writeln!(arquivo, "{linha}").unwrap_or_else(|e| panic!("não gravei em {saida}: {e}"));
            rodadas.push(rodada);
            linhas.push(linha);
        }
    }
    println!(
        "\nponta  tipo     válidas  inválidas  perguntas  certas  avisou  erro sem aviso  sem resposta"
    );
    for (nome, p) in [("sem", Ponta::Sem), ("com", Ponta::Com)] {
        for tipo in Tipo::TODOS.map(Some).into_iter().chain([None]) {
            let pl = placar(&rodadas, p, tipo);
            println!(
                "{nome:<5}  {:<7}  {:>7}  {:>9}  {:>9}  {:>6}  {:>6}  {:>14}  {:>12}",
                tipo.map_or("total", Tipo::nome),
                pl.rodadas,
                pl.invalidas,
                pl.perguntas,
                pl.acertos,
                pl.avisos,
                pl.erros_calados,
                pl.sem_resposta
            );
        }
    }
    let decisao = decidir(&rodadas);
    match &decisao {
        Decisao::Liga { motivo } => println!("\ndecisão: LIGA ({motivo})"),
        Decisao::NaoLiga { motivo } => println!("\ndecisão: NÃO LIGA ({motivo})"),
        Decisao::Invalido { motivo } => println!("\ndecisão: INVÁLIDO, rode de novo ({motivo})"),
    }
    if !real {
        // O roteiro só vê o que ficou na conversa: a compactação tem de ter tirado os arquivos.
        assert!(
            rodadas.iter().all(|r| r.valida()),
            "a compactação deveria ter tirado as duas leituras da conversa: {linhas:?}"
        );
        assert!(
            rodadas.iter().all(|r| r.acertos + r.avisos == r.perguntas),
            "o roteiro acerta ou avisa, nunca erra calado: {linhas:?}"
        );
        assert_eq!(
            placar(&rodadas, Ponta::Sem, None).acertos,
            0,
            "os arquivos deveriam ter saído da conversa: {linhas:?}"
        );
        assert!(matches!(decisao, Decisao::Liga { .. }), "{decisao:?}");
    }
}
