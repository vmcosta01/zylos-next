//! Quanto o zylos acerta hoje, com origem, sobre o escritório fictício (F89.1).
//!
//! `cargo run -p zylos-exemplos --example segundo_cerebro`
//! Com `ZYLOS_BOT=<bot>` quem responde é o modelo real. `ZYLOS_CEREBRO_RESPOSTAS=<arquivo>`
//! guarda cada resposta assim que ela chega: rodar de novo só faz as perguntas que faltam.
//!
//! Sem número no nome de propósito: o noturno roda todos os numerados com modelo real, e as
//! 120 perguntas não cabem no tempo dele.

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::{Agente, EstadoExecucao, PedidoExecucao};
use zylos_exemplos::{
    agente, limites, modelo_real, resultados, ultimo_resultado, CerebroRoteiro, Volta,
};
use zylos_ferramentas::Registro;
use zylos_regua_cerebro::base::Base;
use zylos_regua_cerebro::hoje::{Memoria, NoIndice, BOT};
use zylos_regua_cerebro::nota::{medir_resposta, Respondedor, Resposta};

const SISTEMA: &str = "Você ajuda um escritório de advocacia. Procure a resposta em \
documentos.buscar e em memoria.buscar antes de responder, e use só o que elas trouxerem. \
Se duas fontes discordarem, mostre os dois valores e a origem de cada um. Se um valor mudou \
com o tempo, dê só o que vale hoje. Copie nomes, números e datas como estão na fonte. \
Termine com uma linha só para as fontes: `Origens: a, b`, com o nome do documento ou o id da \
lembrança. Se a resposta não estiver nas fontes, escreva só `Não achei`.";

/// As respostas já dadas, pelo texto da pergunta.
struct Respostas(HashMap<String, Resposta>);

#[async_trait]
impl Respondedor for Respostas {
    async fn responder(&self, pergunta: &str, _: &str) -> Resposta {
        self.0.get(pergunta).cloned().unwrap_or_default()
    }
}

#[tokio::main]
async fn main() -> Result<(), String> {
    let base = Base::carregar(Path::new(env!("CARGO_MANIFEST_DIR")).join("../evals/cerebro"))?;
    let fontes = base.fontes_prontas()?;
    let perguntas = base.perguntas_prontas()?;
    let embeddings = zylos_rag::do_ambiente(&|n| std::env::var(n).ok());
    println!("busca por significado: {}\n", embeddings.nome());
    let documentos = NoIndice::documentos(embeddings.clone(), &fontes).await?;
    let memoria = Memoria::nova(embeddings, &fontes).await?;
    let agente = montar(&documentos, &memoria)?;

    let arquivo = std::env::var_os("ZYLOS_CEREBRO_RESPOSTAS").map(PathBuf::from);
    let mut guardadas = match &arquivo {
        Some(a) => ler(a)?,
        None => HashMap::new(),
    };
    for (i, p) in perguntas.iter().enumerate() {
        // Sem modelo, um arquivo de respostas só se corrige: o roteiro não completa o que falta.
        if guardadas.contains_key(&p.pergunta) || (arquivo.is_some() && !modelo_real()) {
            continue;
        }
        match responder(&agente, &p.pergunta).await {
            Ok(texto) => {
                let texto = memoria.com_fontes(&texto);
                println!("{}/{} {}\n{texto}\n", i + 1, perguntas.len(), p.id);
                if let Some(a) = &arquivo {
                    guardar(a, &p.pergunta, &texto)?;
                }
                guardadas.insert(p.pergunta.clone(), texto);
            }
            Err(e) => println!("{}/{} {} FALHOU: {e}\n", i + 1, perguntas.len(), p.id),
        }
    }
    let faltam = perguntas
        .iter()
        .filter(|p| !guardadas.contains_key(&p.pergunta))
        .count();

    if !modelo_real() && arquivo.is_none() {
        assert!(guardadas.values().all(|r| r.contains("boleto")));
    }

    let respostas = Respostas(
        guardadas
            .into_iter()
            .map(|(pergunta, texto)| (pergunta, entender(&texto)))
            .collect(),
    );
    let nota = medir_resposta(&respostas, &fontes, &perguntas).await;
    println!("Sem resposta por falha da execução (contam como erro): {faltam}\n");
    println!("| tipo | texto certo | origem certa | origem inventada | conflito mostrado | \"não achei\" certo | \"não achei\" errado |");
    println!("|---|---|---|---|---|---|---|");
    for (tipo, n) in nota.tipos.iter().chain([(&"geral", &nota.geral)]) {
        println!(
            "| {tipo} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2} |",
            n.texto_certo,
            n.origem_certa,
            n.origem_inventada,
            n.conflito_mostrado,
            n.nao_achei_certo,
            n.nao_achei_errado
        );
    }
    Ok(())
}

/// O agente com as duas buscas que um bot tem hoje. Sem modelo real, o roteiro usa as duas e
/// devolve o que a segunda achou.
fn montar(documentos: &NoIndice, memoria: &Memoria) -> Result<Agente, String> {
    let mut registro = Registro::novo();
    for f in documentos
        .ferramentas()
        .into_iter()
        .chain(memoria.ferramentas())
    {
        if ["documentos.buscar", "memoria.buscar"].contains(&f.perfil().nome.as_str()) {
            registro.registrar_arc(f).map_err(|e| e.to_string())?;
        }
    }
    let roteiro = CerebroRoteiro::novo(|msgs| {
        let nome = match resultados(msgs) {
            0 => "documentos.buscar",
            1 => "memoria.buscar",
            _ => return Volta::Texto(ultimo_resultado(msgs).unwrap_or_default()),
        };
        Volta::Ferramenta {
            nome: nome.into(),
            argumentos: json!({"consulta": "dia em que vence o boleto da cota"}),
        }
    });
    Ok(agente(roteiro, registro))
}

async fn responder(agente: &Agente, pergunta: &str) -> Result<String, String> {
    let e = agente
        .executar(
            PedidoExecucao {
                espaco_modo: Default::default(),
                bot: BOT.into(),
                sistema: SISTEMA.into(),
                tarefa: pergunta.into(),
                historico: vec![],
                limites: limites(),
                aprovacao: Default::default(),
                conversa_id: None,
            },
            CancellationToken::new(),
        )
        .await;
    match e.resposta {
        Some(r) if e.estado == EstadoExecucao::Concluida => Ok(r),
        _ => Err(format!("{:?}: {}", e.estado, e.erro.unwrap_or_default())),
    }
}

/// Separa o texto da linha `Origens:`.
fn entender(texto: &str) -> Resposta {
    let mut corpo = Vec::new();
    let mut origens = Vec::new();
    for linha in texto.lines() {
        let limpa = linha.replace(['*', '`'], "");
        match limpa.trim().strip_prefix("Origens:") {
            Some(ids) => origens.extend(
                ids.split(',')
                    .map(|id| id.trim().trim_matches(['.', '[', ']', ' ']))
                    .map(|id| id.strip_prefix("id ").unwrap_or(id))
                    .filter(|id| !id.is_empty())
                    .map(str::to_string),
            ),
            None => corpo.push(linha),
        }
    }
    let texto = corpo.join("\n").trim().to_string();
    // Quem diz "Não achei" costuma completar com o que faltou nas linhas seguintes.
    let primeira = texto.lines().next().unwrap_or_default();
    let nao_achei = primeira.trim_matches(['*', '`', '.', ' ']).to_lowercase() == "não achei";
    Resposta {
        texto,
        origens,
        nao_achei,
    }
}

/// Uma linha `{"pergunta", "resposta"}` por pergunta. Arquivo que ainda não existe é vazio.
fn ler(arquivo: &Path) -> Result<HashMap<String, String>, String> {
    let texto = match std::fs::read_to_string(arquivo) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(HashMap::new()),
        Err(e) => return Err(format!("{}: {e}", arquivo.display())),
    };
    texto
        .lines()
        .map(|l| {
            let v: Value = serde_json::from_str(l).map_err(|e| e.to_string())?;
            match (v["pergunta"].as_str(), v["resposta"].as_str()) {
                (Some(p), Some(r)) => Ok((p.to_string(), r.to_string())),
                _ => Err(format!("linha sem pergunta ou resposta: {l}")),
            }
        })
        .collect()
}

fn guardar(arquivo: &Path, pergunta: &str, resposta: &str) -> Result<(), String> {
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(arquivo)
        .and_then(|mut f| writeln!(f, "{}", json!({"pergunta": pergunta, "resposta": resposta})))
        .map_err(|e| format!("{}: {e}", arquivo.display()))
}
