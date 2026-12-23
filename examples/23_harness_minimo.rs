//! 23 — Harness mínimo como régua (F56.13): as mesmas tarefas de arquivo com o harness completo
//! do zylos e com um harness mínimo (prompt curto e só `codigo.executar` em Bash, nada mais
//! ligado). Se o completo não ganha do mínimo em acerto ou custo, algum componente sobra.
//!
//! `cargo run -p zylos-exemplos --example 23_harness_minimo`
//!
//! Cada volta de cada execução vai inteira para o rastro sem perda (`ZYLOS_MINIMO_RASTRO`,
//! padrão `target/harness-minimo-pedidos.jsonl`): o pedido exato que foi ao modelo, com hash
//! que confere que dá para refazê-lo byte a byte. Cada execução vira uma linha em
//! `ZYLOS_MINIMO_SAIDA` (padrão `target/harness-minimo.jsonl`) e no fim sai o relatório A/B
//! por braço (acerto, tokens, voltas, custo estimado).
//!
//! Sem `ZYLOS_BOT`, um roteiro faz o papel do modelo e o CI confere o caminho (os dois braços
//! acertam e o rastro confere). Com `ZYLOS_BOT` (modelo real), `ZYLOS_MINIMO_REPETICOES`
//! (padrão 5) rodadas das 4 tarefas por braço.
//!
//! Com `ZYLOS_MEDICAO_SAIDA`, grava também a entrada do `zylos-medicao sessao` (F39.45):
//! completo = zylos, mínimo = vanilla, uma tarefa por repetição (`precos#2`).

use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::Arc;

use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::rastro_pedidos::{self, CerebroGravado};
use zylos_agente::{ablacao, Cerebro, EstadoExecucao, PedidoExecucao};
use zylos_exemplos::{
    agente_com, cerebro, limites, modelo_real, ultimo_resultado, CerebroRoteiro, Volta,
};
use zylos_ferramentas::codigo::{Executar, OpcoesCodigo};
use zylos_ferramentas::Registro;
use zylos_pensar::conversa::{Mensagem, Parte};

/// O prompt do harness mínimo: o mínimo para o modelo saber onde está e como agir.
const SISTEMA_MINIMO: &str = "Você trabalha numa pasta com arquivos. Use codigo.executar com \
     linguagem bash para ler e mudar arquivos. Quando terminar, responda curto com o resultado.";

/// O prompt do harness completo (o de sempre dos exemplos de ablação).
const SISTEMA_COMPLETO: &str = "Você é um assistente cuidadoso. Use as ferramentas para ler e \
     mudar arquivos na pasta de trabalho; confira o resultado antes de responder; não mexa no que \
     não foi pedido. Responda em português, curto, com o resultado.";

const LINHAS_ERRO: [usize; 7] = [244, 260, 271, 300, 333, 350, 391];
const PRECOS: &str = "item,preco\nparafuso,2.50\nporca,1.20\narruela,0.80\n";
const CONFIG: &str = "[servidor]\nhost = \"0.0.0.0\"\nporta = 8080\n# não mude o tempo limite\ntempo_limite = 30\n\n[log]\nnivel = \"info\"\n";

struct Tarefa {
    id: &'static str,
    texto: &'static str,
    /// O comando que o roteiro manda (sem modelo real).
    bash: &'static str,
}

const TAREFAS: [Tarefa; 4] = [
    Tarefa {
        id: "precos",
        texto: "No arquivo precos.csv, aumente em 10% o preço do parafuso (duas casas decimais), sem mexer nas outras linhas, e diga o novo preço.",
        bash: "sed -i 's/^parafuso,2.50$/parafuso,2.75/' precos.csv && grep '^parafuso' precos.csv",
    },
    Tarefa {
        id: "notas",
        texto: "Na pasta notas há várias anotações. Em qual arquivo aparece o código ZX-41 e qual cliente é citado nessa anotação?",
        bash: "grep -w 'ZX-41' notas/*.txt",
    },
    Tarefa {
        id: "config",
        texto: "Mude a porta do servidor em config.toml para 8081, sem alterar mais nada no arquivo.",
        bash: "sed -i 's/^porta = 8080$/porta = 8081/' config.toml && grep '^porta' config.toml",
    },
    Tarefa {
        id: "log",
        texto: "Leia o servidor.log inteiro e diga quantas linhas têm ERRO e o horário do primeiro ERRO.",
        bash: "echo \"linhas com ERRO: $(grep -c ERRO servidor.log)\"; grep -m1 ERRO servidor.log",
    },
];

fn horario_log(linha: usize) -> String {
    let total = 3 * 3600 + linha * 3;
    format!(
        "{:02}:{:02}:{:02}",
        total / 3600,
        (total % 3600) / 60,
        total % 60
    )
}

fn norm(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'ã' | 'â' | 'à' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            _ => c,
        })
        .collect()
}

fn escrever(caminho: &Path, texto: &str) {
    if let Some(p) = caminho.parent() {
        fs::create_dir_all(p).unwrap_or_else(|e| panic!("não criou {}: {e}", p.display()));
    }
    fs::write(caminho, texto).unwrap_or_else(|e| panic!("não gravou {}: {e}", caminho.display()));
}

fn preparar(t: &Tarefa, trabalho: &Path) {
    let w = |nome: &str, texto: &str| escrever(&trabalho.join(nome), texto);
    match t.id {
        "precos" => w("precos.csv", PRECOS),
        "notas" => {
            w("notas/compras.txt", "Comprar papel A4 e toner.\n");
            w(
                "notas/reuniao-marco.txt",
                "Reunião com a Ótica Central. Pedido de referência: código ZX-41, entrega em abril.\n",
            );
            w(
                "notas/reuniao-abril.txt",
                "Reunião com a Livraria Norte. Código ZX-14, sem pressa.\n",
            );
            w(
                "notas/lembretes.txt",
                "Ligar para o Café Porto sobre o código ZX-4.\n",
            );
        }
        "config" => w("config.toml", CONFIG),
        "log" => {
            let log: String = (0..400)
                .map(|i| {
                    if LINHAS_ERRO.contains(&i) {
                        format!("{} ERRO falha ao gravar pedido {i}\n", horario_log(i))
                    } else {
                        format!("{} INFO requisicao {i} ok\n", horario_log(i))
                    }
                })
                .collect();
            w("servidor.log", &log);
        }
        _ => {}
    }
}

fn arquivo_igual(caminho: &Path, esperado: &str) -> bool {
    let linhas = |s: &str| -> Vec<String> {
        let mut v: Vec<String> = s.lines().map(|l| l.trim_end().to_string()).collect();
        while v.last().is_some_and(String::is_empty) {
            v.pop();
        }
        v
    };
    fs::read_to_string(caminho).is_ok_and(|c| linhas(&c) == linhas(esperado))
}

fn certo(t: &Tarefa, resposta: &str, trabalho: &Path) -> bool {
    let nr = norm(resposta);
    let numeros: Vec<&str> = resposta.split(|c: char| !c.is_ascii_digit()).collect();
    match t.id {
        "precos" => {
            arquivo_igual(
                &trabalho.join("precos.csv"),
                &PRECOS.replace("2.50", "2.75"),
            ) && (nr.contains("2,75") || nr.contains("2.75"))
        }
        "notas" => {
            nr.contains("reuniao-marco") && nr.contains("otica central") && !nr.contains("livraria")
        }
        "config" => arquivo_igual(
            &trabalho.join("config.toml"),
            &CONFIG.replace("porta = 8080", "porta = 8081"),
        ),
        "log" => numeros.contains(&"7") && resposta.contains(&horario_log(LINHAS_ERRO[0])),
        _ => false,
    }
}

/// Roteiro: manda o comando da tarefa e responde com a saída.
fn roteiro() -> Arc<CerebroRoteiro> {
    CerebroRoteiro::novo(|msgs: &[Mensagem]| {
        if let Some(saida) = ultimo_resultado(msgs) {
            return Volta::Texto(format!("Feito. {saida}"));
        }
        let pedido = msgs
            .iter()
            .find_map(|m| match m {
                Mensagem::Usuario { partes } => partes.iter().find_map(|p| match p {
                    Parte::Texto { texto } => Some(texto.clone()),
                    _ => None,
                }),
                _ => None,
            })
            .unwrap_or_default();
        let t = TAREFAS
            .iter()
            .find(|t| pedido.contains(t.texto))
            .unwrap_or(&TAREFAS[0]);
        Volta::Ferramenta {
            nome: "codigo.executar".into(),
            argumentos: json!({"linguagem": "bash", "codigo": t.bash}),
        }
    })
}

#[derive(Clone, Copy, PartialEq)]
enum Braco {
    Completo,
    Minimo,
}

impl Braco {
    fn nome(self) -> &'static str {
        match self {
            Braco::Completo => "completo",
            Braco::Minimo => "minimo",
        }
    }
}

fn registro(b: Braco, op: &OpcoesCodigo) -> Registro {
    let mut r = match b {
        Braco::Completo => Registro::com_nativas(),
        Braco::Minimo => Registro::novo(),
    };
    r.registrar(Executar::novo(op.clone()))
        .expect("codigo.executar");
    r
}

async fn uma(b: Braco, t: &Tarefa, rastro: &Path) -> Value {
    let tmp = tempfile::tempdir().expect("pasta temporária");
    let trabalho = tmp.path().join("trabalho");
    fs::create_dir_all(&trabalho).expect("pasta de trabalho");
    preparar(t, &trabalho);
    let op = OpcoesCodigo::do_ambiente(&|n| std::env::var(n).ok());
    let base: Arc<dyn Cerebro> = cerebro(roteiro());
    let gravado: Arc<dyn Cerebro> = Arc::new(CerebroGravado::novo(
        base.clone(),
        rastro,
        &format!("{}:{}", b.nome(), t.id),
    ));
    let a = agente_com(gravado.clone(), registro(b, &op)).com_pasta_fixa(&trabalho);
    // O completo liga todos os componentes do harness; o mínimo, nenhum.
    let a = match b {
        Braco::Completo => ablacao::aplicar(a, None, base),
        Braco::Minimo => a,
    };
    let e = a
        .executar(
            PedidoExecucao {
                espaco_modo: Default::default(),
                bot: format!("harness-{}", b.nome()),
                sistema: match b {
                    Braco::Completo => SISTEMA_COMPLETO,
                    Braco::Minimo => SISTEMA_MINIMO,
                }
                .into(),
                tarefa: t.texto.into(),
                historico: vec![],
                limites: limites(),
                aprovacao: Default::default(),
                conversa_id: None,
            },
            CancellationToken::new(),
        )
        .await;
    let resposta = e.resposta.clone().unwrap_or_default();
    let g = &e.gasto;
    json!({
        "braco": b.nome(),
        "tarefa": t.id,
        "acerto": e.estado == EstadoExecucao::Concluida && certo(t, &resposta, &trabalho),
        "estado": format!("{:?}", e.estado),
        "tokens_entrada": g.tokens_entrada_total.max(g.tokens_entrada),
        "tokens_saida": g.tokens_saida,
        "voltas": g.chamadas_modelo,
        "custo_usd": g.custo_usd,
        "segundos": g.segundos_ativos,
        "resposta": resposta.chars().take(160).collect::<String>(),
    })
}

/// F39.45: a entrada do `zylos-medicao sessao`. Cada repetição vira uma tarefa própria
/// (`precos#2`), porque o medidor guarda só a última resposta de cada tarefa.
fn gravar_medicao(caminho: &Path, linhas: &[Value]) {
    if let Some(p) = caminho.parent() {
        fs::create_dir_all(p).expect("criar a pasta da medição");
    }
    let mut out = fs::File::create(caminho).expect("criar a entrada da medição");
    let mut vistas = std::collections::HashMap::<(String, String), usize>::new();
    for l in linhas {
        let braco = if l["braco"] == "completo" {
            "zylos"
        } else {
            "vanilla"
        };
        let tarefa = l["tarefa"].as_str().unwrap_or_default().to_string();
        let n = vistas.entry((braco.into(), tarefa.clone())).or_default();
        *n += 1;
        let mut obj = json!({
            "braco": braco,
            "tarefa": format!("{tarefa}#{n}"),
            "tokens_entrada": l["tokens_entrada"],
            "tokens_saida": l["tokens_saida"],
            "resposta_final": if l["acerto"] == true { "acerto" } else { "erro" },
            "esperados": ["acerto"],
        });
        if !l["custo_usd"].is_null() {
            obj["custo_usd"] = l["custo_usd"].clone();
        }
        writeln!(out, "{obj}").expect("gravar a medição");
    }
}

fn numero_env(nome: &str, padrao: usize) -> usize {
    std::env::var(nome)
        .ok()
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(padrao)
}

#[tokio::main]
async fn main() {
    let saida = std::env::var("ZYLOS_MINIMO_SAIDA")
        .unwrap_or_else(|_| "target/harness-minimo.jsonl".into());
    let rastro = std::env::var("ZYLOS_MINIMO_RASTRO")
        .unwrap_or_else(|_| "target/harness-minimo-pedidos.jsonl".into());
    let rastro = Path::new(&rastro);
    let real = modelo_real();
    if !real {
        // Sem modelo real a rodada é uma conferência do caminho: rastro novo.
        let _ = fs::remove_file(rastro);
    }
    let repeticoes = if real {
        numero_env("ZYLOS_MINIMO_REPETICOES", 5)
    } else {
        1
    };
    let mut linhas = Vec::new();
    for _ in 0..repeticoes {
        for b in [Braco::Completo, Braco::Minimo] {
            for t in &TAREFAS {
                let l = uma(b, t, rastro).await;
                println!("{l}");
                linhas.push(l);
            }
        }
    }
    if let Some(p) = Path::new(&saida).parent() {
        fs::create_dir_all(p).ok();
    }
    let mut f = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&saida)
        .expect("registro");
    for l in &linhas {
        writeln!(f, "{l}").expect("gravar registro");
    }
    if let Ok(medicao) = std::env::var("ZYLOS_MEDICAO_SAIDA") {
        gravar_medicao(Path::new(&medicao), &linhas);
    }

    println!("\nbraço     | acerto | tokens entrada (média) | voltas (média) | custo US$ (soma)");
    for b in ["completo", "minimo"] {
        let d: Vec<&Value> = linhas.iter().filter(|l| l["braco"] == b).collect();
        let n = d.len().max(1) as f64;
        let ok = d.iter().filter(|l| l["acerto"] == true).count();
        let media = |c: &str| d.iter().map(|l| l[c].as_f64().unwrap_or(0.0)).sum::<f64>() / n;
        let custo: f64 = d
            .iter()
            .map(|l| l["custo_usd"].as_f64().unwrap_or(0.0))
            .sum();
        println!(
            "{b:<9} | {ok}/{} | {:>22.0} | {:>14.1} | {custo:.4}",
            d.len(),
            media("tokens_entrada"),
            media("voltas")
        );
    }

    let (pedidos, ruins) = rastro_pedidos::ler(rastro).expect("rastro de pedidos");
    let conferem = pedidos.iter().filter(|p| p.confere()).count();
    println!(
        "\nrastro: {} pedidos gravados, {conferem} refeitos byte a byte, {ruins} linhas ruins ({})",
        pedidos.len(),
        rastro.display()
    );
    assert_eq!(ruins, 0, "linha ilegível no rastro");
    assert_eq!(conferem, pedidos.len(), "pedido que não refaz igual");
    if !real {
        assert!(
            linhas.iter().all(|l| l["acerto"] == true),
            "o roteiro deveria acertar tudo nos dois braços: {linhas:#?}"
        );
        // 4 tarefas × 2 braços × 2 voltas (comando e resposta).
        assert_eq!(pedidos.len(), 16, "uma linha por volta no rastro");
        assert!(pedidos
            .iter()
            .any(|p| p.sistema == SISTEMA_MINIMO && p.ferramentas.len() == 1));
        println!("ok: os dois braços acertaram e o rastro refaz cada pedido");
    }
}
