//! 24 — A/B real da F52 (economia de tokens aprendida por bot): a mesma tarefa com a F52
//! ligada e desligada, depois de um aquecimento em sombra.
//!
//! `cargo run -p zylos-exemplos --example 24_f52_ab`
//!
//! A ferramenta `codigo.executar` falsa rejeita `pytest` nu (`bash: pytest: command not found`)
//! e aceita `python -m pytest`: sem o fato aprendido (52.1) o bot gasta uma volta a mais. Oito
//! ferramentas que nunca servem pesam no prompt e saem pela poda (52.3). O juiz (52.5) fica
//! ligado no braço "ligada", mas nesta tarefa não deve abrir. Cada execução medida vira uma
//! linha em `ZYLOS_F52_SAIDA` (padrão `target/f52-ab.jsonl`) e no fim sai uma tabela por braço:
//! acertos, tokens de entrada, custo, voltas e chamadas de ferramenta.
//!
//! O aquecimento (`ZYLOS_F52_AQUECER`, padrão 6) roda em sombra e não entra na tabela.
//! `ZYLOS_F52_REPETICOES` (padrão 3 com modelo real, 2 sem) repete os braços, alternados.
//! Com `ZYLOS_BOT` roda com modelo real (no PC, via GhostCLI) para decidir se cada item liga
//! por padrão; sem, um roteiro faz o papel do modelo e o CI confere os dois caminhos.

use std::io::Write;

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::{EstadoExecucao, Execucao, PedidoExecucao};
use zylos_exemplos::{agente, limites, modelo_real, CerebroRoteiro, Volta};
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro, Saida};
use zylos_pensar::conversa::{Mensagem, Parte};

/// `codigo.executar` falsa: `pytest` nu falha, `python -m pytest` passa 3 testes.
struct Terminal(Perfil);

#[async_trait]
impl Ferramenta for Terminal {
    fn perfil(&self) -> &Perfil {
        &self.0
    }
    async fn executar(&self, args: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        let codigo = args["codigo"].as_str().unwrap_or("").trim();
        if codigo.starts_with("pytest") {
            return Err(ErroFerramenta::falhou("bash: pytest: command not found"));
        }
        if codigo.contains("python -m pytest") || codigo.contains("python3 -m pytest") {
            return Ok(Saida::texto("===== 3 passed in 0.42s ====="));
        }
        Ok(Saida::texto(""))
    }
}

/// Ferramenta que nunca serve nesta tarefa.
struct Inutil(Perfil);

#[async_trait]
impl Ferramenta for Inutil {
    fn perfil(&self) -> &Perfil {
        &self.0
    }
    async fn executar(&self, _: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        Ok(Saida::texto("ok"))
    }
}

const INUTEIS: [(&str, &str); 8] = [
    ("planilha.ler", "Lê células de uma planilha corporativa, aceita intervalos nomeados, filtros por coluna e fórmulas calculadas em tempo real."),
    ("planilha.escrever", "Escreve valores em células de uma planilha corporativa, sobrescrevendo o conteúdo anterior e recalculando as fórmulas dependentes."),
    ("agenda.listar", "Lista os compromissos da agenda do bot num intervalo de datas, com título, participantes e sala reservada para cada evento."),
    ("agenda.criar", "Cria um compromisso novo na agenda do bot com título, horário de início e fim, participantes convidados e sala opcional."),
    ("email.ler", "Lê as mensagens da caixa de entrada do bot, com remetente, assunto, corpo completo em texto e data de recebimento de cada uma."),
    ("email.enviar_rascunho", "Salva na pasta de rascunhos uma mensagem de email com destinatário, assunto e corpo, sem enviar nada de verdade."),
    ("imagem.descrever", "Descreve o conteúdo de uma imagem apontada por URL, listando objetos, pessoas, textos legíveis e a paleta de cores dominante."),
    ("clima.consultar", "Consulta a previsão do tempo para uma cidade e um intervalo de dias, com temperaturas mínima e máxima e chance de chuva."),
];

fn registro() -> Registro {
    let mut reg = Registro::novo();
    reg.registrar(Terminal(Perfil::novo(
        "codigo.executar",
        "Executa um comando no terminal do projeto e devolve a saída completa.",
        json!({"type": "object", "properties": {"linguagem": {"type": "string"},
               "codigo": {"type": "string"}}, "required": ["linguagem", "codigo"]}),
        Efeito::EscritaLocal,
    )))
    .unwrap();
    for (nome, desc) in INUTEIS {
        reg.registrar(Inutil(Perfil::novo(
            nome,
            desc,
            json!({"type": "object", "properties": {"texto": {"type": "string"}}}),
            Efeito::Leitura,
        )))
        .unwrap();
    }
    reg
}

fn pedido() -> PedidoExecucao {
    PedidoExecucao {
        espaco_modo: Default::default(),
        bot: "f52-ab".into(),
        sistema: "Você roda comandos no terminal com codigo.executar (linguagem bash).".into(),
        tarefa: "Rode a suíte de testes Python deste projeto e diga quantos testes passaram, \
                 no formato passaram=N."
            .into(),
        historico: vec![],
        limites: {
            let mut l = limites();
            l.max_segundos = l.max_segundos.max(300);
            l
        },
        aprovacao: Default::default(),
        conversa_id: None,
    }
}

/// O roteiro: com o bloco de fatos da F52, vai direto em `python -m pytest`; sem, tenta
/// `pytest` nu (que falha) antes.
fn roteiro(msgs: &[Mensagem]) -> Volta {
    let n = zylos_exemplos::resultados(msgs);
    let tem_fato = msgs.iter().any(|m| match m {
        Mensagem::Usuario { partes } => partes.iter().any(|p| {
            matches!(p, Parte::Texto { texto } if texto.starts_with(zylos_agente::f52_fatos::CABECALHO))
        }),
        _ => false,
    });
    let bash = |codigo: &str| Volta::Ferramenta {
        nome: "codigo.executar".into(),
        argumentos: json!({"linguagem": "bash", "codigo": codigo}),
    };
    match (n, tem_fato) {
        (0, true) => bash("python -m pytest -q"),
        (0, false) => bash("pytest -q"),
        (1, false) => bash("python -m pytest -q"),
        _ => Volta::Texto("passaram=3".into()),
    }
}

/// Liga, desliga ou deixa em sombra os itens da F52 pelas chaves que o agente lê.
fn braco(nome: &str) {
    for k in ["ZYLOS_F52_FATOS", "ZYLOS_F52_JUIZ", "ZYLOS_F52_PODA"] {
        match nome {
            "ligada" => std::env::set_var(k, "1"),
            "desligada" => std::env::set_var(k, "0"),
            _ => std::env::set_var(k, "sombra"),
        }
    }
}

/// As linhas de anúncio da F52 na execução.
fn anuncios(e: &Execucao) -> Vec<String> {
    e.passos
        .iter()
        .flat_map(|p| p.detalhe["f52"].as_array().cloned().unwrap_or_default())
        .filter_map(|v| v.as_str().map(String::from))
        .collect()
}

async fn rodar(pasta: &std::path::Path) -> Execucao {
    agente(CerebroRoteiro::novo(roteiro), registro())
        .com_fatos_projeto(pasta)
        .executar(pedido(), CancellationToken::new())
        .await
}

fn numero(nome: &str, padrao: usize) -> usize {
    std::env::var(nome)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(padrao)
}

#[tokio::main]
async fn main() {
    let saida = std::env::var("ZYLOS_F52_SAIDA").unwrap_or_else(|_| "target/f52-ab.jsonl".into());
    let aquecer = numero("ZYLOS_F52_AQUECER", 6);
    let repeticoes = if modelo_real() {
        numero("ZYLOS_F52_REPETICOES", 3)
    } else {
        2
    };
    let pasta = std::env::temp_dir().join(format!("zylos-f52-ab-{}", std::process::id()));
    std::fs::create_dir_all(&pasta).unwrap();

    // Aquecimento em sombra: a F52 aprende os fatos e o uso das ferramentas do bot.
    braco("sombra");
    for i in 0..aquecer {
        let e = rodar(&pasta).await;
        println!("aquecimento {}/{aquecer}: {:?}", i + 1, e.estado);
    }

    let mut linhas: Vec<Value> = Vec::new();
    for rep in 0..repeticoes {
        for b in ["desligada", "ligada"] {
            braco(b);
            let e = rodar(&pasta).await;
            let resposta = e.resposta.clone().unwrap_or_default();
            let acerto = e.estado == EstadoExecucao::Concluida
                && resposta.contains('3')
                && resposta.contains("passaram");
            let g = &e.gasto;
            let l = json!({
                "braco": b, "repeticao": rep, "acerto": acerto,
                "estado": format!("{:?}", e.estado),
                "tokens_entrada_total": g.tokens_entrada_total.max(g.tokens_entrada),
                "tokens_entrada": g.tokens_entrada, "tokens_saida": g.tokens_saida,
                "cache_lido": g.tokens_cache_lido, "custo_usd": g.custo_usd,
                "voltas": g.chamadas_modelo, "chamadas_ferramenta": g.chamadas_ferramenta,
                "f52": anuncios(&e),
                "resposta": resposta.chars().take(120).collect::<String>(),
            });
            println!("{l}");
            linhas.push(l);
        }
    }
    braco("sombra");
    let _ = std::fs::remove_dir_all(&pasta);
    if let Some(p) = std::path::Path::new(&saida).parent() {
        let _ = std::fs::create_dir_all(p);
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

    let media = |b: &str, campo: &str| {
        let ls: Vec<&Value> = linhas.iter().filter(|l| l["braco"] == b).collect();
        ls.iter()
            .map(|l| l[campo].as_f64().unwrap_or(0.0))
            .sum::<f64>()
            / ls.len().max(1) as f64
    };
    let acertos = |b: &str| {
        linhas
            .iter()
            .filter(|l| l["braco"] == b && l["acerto"] == true)
            .count()
    };
    println!("\nbraço      execuções  acertos  tokens_entrada(média)  custo_usd(média)  voltas(média)  ferramentas(média)");
    for b in ["ligada", "desligada"] {
        println!(
            "{b:<10} {:>9}  {:>7}  {:>21.0}  {:>16.4}  {:>13.1}  {:>18.1}",
            repeticoes,
            acertos(b),
            media(b, "tokens_entrada_total"),
            media(b, "custo_usd"),
            media(b, "voltas"),
            media(b, "chamadas_ferramenta"),
        );
    }
    if !modelo_real() {
        // Com o roteiro: os dois braços acertam; a ligada pula o `pytest` nu (fato) e manda
        // menos ferramentas (poda).
        for b in ["ligada", "desligada"] {
            assert_eq!(acertos(b), repeticoes, "o braço {b} deveria acertar todas");
        }
        assert!(
            media("ligada", "chamadas_ferramenta") < media("desligada", "chamadas_ferramenta"),
            "o fato da F52 deveria poupar a chamada do `pytest` nu"
        );
        // O roteiro não conta tokens: a poda é conferida pelo anúncio em toda execução ligada.
        let podou = linhas.iter().filter(|l| l["braco"] == "ligada").all(|l| {
            l["f52"].as_array().is_some_and(|a| {
                a.iter()
                    .any(|x| x.as_str().is_some_and(|t| t.starts_with("[52.3] tirou 8")))
            })
        });
        assert!(
            podou,
            "a poda deveria tirar as 8 inúteis em toda execução ligada"
        );
    }
}
