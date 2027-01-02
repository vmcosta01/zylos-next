//! Quanto o zylos acerta hoje, com origem, sobre o escritório fictício (F89.1).
//!
//! `cargo run -p zylos-exemplos --example segundo_cerebro`
//! Com `ZYLOS_BOT=<bot>` quem responde é o modelo real. `ZYLOS_CEREBRO_RESPOSTAS=<arquivo>`
//! guarda cada resposta assim que ela chega: rodar de novo só faz as perguntas que faltam.
//!
//! `ZYLOS_CEREBRO_BUSCA=unica` troca as duas buscas de antes pela única, com a conferência das
//! origens (F89.5). Use outro arquivo de respostas: as duas medições não se misturam.
//! `ZYLOS_CEREBRO_BASE=<pasta>` usa outra base com os mesmos arquivos.
//!
//! Sem número no nome de propósito: o noturno roda todos os numerados com modelo real, e as
//! 120 perguntas não cabem no tempo dele.

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::{Agente, EstadoExecucao, PedidoExecucao};
use zylos_exemplos::{
    agente, cerebro, limites, modelo_real, resultados, ultimo_resultado, CerebroRoteiro, Volta,
};
use zylos_ferramentas::Registro;
use zylos_regua_cerebro::base::Base;
use zylos_regua_cerebro::hoje::{Memoria, NoIndice, BOT};
use zylos_regua_cerebro::nota::{medir_resposta, Respondedor, Resposta};
use zylos_regua_cerebro::unica::{Ferramental, Unica};

const SISTEMA: &str = "Você ajuda um escritório de advocacia. Procure a resposta em \
documentos.buscar e em memoria.buscar antes de responder, e use só o que elas trouxerem. \
Se duas fontes discordarem, mostre os dois valores e a origem de cada um. Se um valor mudou \
com o tempo, dê só o que vale hoje. Copie nomes, números e datas como estão na fonte. \
Termine com uma linha só para as fontes: `Origens: a, b`, com o nome do documento ou o id da \
lembrança. Se a resposta não estiver nas fontes, escreva só `Não achei`.";

/// Com a busca única, a descrição da ferramenta já ensina a citar.
const SISTEMA_UNICA: &str = "Você ajuda um escritório de advocacia. Procure a resposta em \
cerebro.buscar antes de responder, e use só o que ela trouxer. Copie nomes, números e datas \
como estão na fonte. Se um valor mudou com o tempo, dê só o que vale hoje. Se a resposta não \
estiver nos trechos, escreva só `Não achei`.";

/// As buscas que o agente da prova usa.
enum Buscas {
    /// Documentos e lembranças, como antes da F89.
    Separadas(NoIndice, Memoria),
    Unica(Arc<Unica>),
}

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
    let pasta = std::env::var_os("ZYLOS_CEREBRO_BASE").map_or_else(
        || Path::new(env!("CARGO_MANIFEST_DIR")).join("../evals/cerebro"),
        PathBuf::from,
    );
    let base = Base::carregar(pasta)?;
    let fontes = base.fontes_prontas()?;
    let perguntas = base.perguntas_prontas()?;
    let embeddings = zylos_rag::do_ambiente(&|n| std::env::var(n).ok());
    println!("busca por significado: {}\n", embeddings.nome());
    let so_a_unica = std::env::var("ZYLOS_CEREBRO_BUSCA").is_ok_and(|v| v == "unica");
    // Preparar uma busca por significado leva dezenas de minutos: só a que vai ser usada.
    let buscas = if so_a_unica {
        Buscas::Unica(Arc::new(Unica::nova(embeddings, &fontes).await?))
    } else {
        Buscas::Separadas(
            NoIndice::documentos(embeddings.clone(), &fontes).await?,
            Memoria::nova(embeddings, &fontes).await?,
        )
    };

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
        let (agente, sistema) = match &buscas {
            Buscas::Unica(unica) => (montar_unica(unica, &p.cliente)?, SISTEMA_UNICA),
            Buscas::Separadas(documentos, memoria) => (montar(documentos, memoria)?, SISTEMA),
        };
        match responder(&agente, sistema, &p.pergunta).await {
            Ok(dada) => {
                let texto = match &buscas {
                    Buscas::Unica(_) => dada.texto.clone(),
                    Buscas::Separadas(_, memoria) => memoria.com_fontes(&dada.texto),
                };
                println!("{}/{} {}\n{texto}\n", i + 1, perguntas.len(), p.id);
                if let Some(a) = &arquivo {
                    guardar(a, &p.pergunta, &texto, &dada)?;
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

    if !modelo_real() && arquivo.is_none() && !so_a_unica {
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
    let a = agente(roteiro.clone(), registro);
    Ok(com_conferencia(a, roteiro))
}

/// Com modelo real, a resposta passa por ele de novo, num pedido à parte (F89.13), como no
/// gateway quando o bot não tem `juiz`.
fn com_conferencia(a: Agente, roteiro: Arc<CerebroRoteiro>) -> Agente {
    if modelo_real() {
        a.com_conferente(cerebro(roteiro))
    } else {
        a
    }
}

/// O agente só com `cerebro.buscar`. O roteiro busca e copia o primeiro trecho com a marca.
fn montar_unica(unica: &Arc<Unica>, cliente: &str) -> Result<Agente, String> {
    let mut registro = Registro::novo();
    registro
        .registrar(Ferramental::novo(unica.clone(), cliente))
        .map_err(|e| e.to_string())?;
    let roteiro = CerebroRoteiro::novo(|msgs| {
        if resultados(msgs) == 0 {
            return Volta::Ferramenta {
                nome: "cerebro.buscar".into(),
                argumentos: json!({"pergunta": "dia em que vence o boleto da cota", "limite": 1}),
            };
        }
        let achado = ultimo_resultado(msgs).unwrap_or_default();
        let marca = achado.split_whitespace().next().unwrap_or_default();
        let trecho = achado.split_once('\n').map_or("Não achei", |(_, t)| t);
        Volta::Texto(format!("{trecho} {marca}"))
    });
    let a = agente(roteiro.clone(), registro);
    Ok(com_conferencia(a, roteiro))
}

struct Dada {
    texto: String,
    /// O que cada busca devolveu ao modelo.
    buscas: Vec<String>,
    /// O que cada conferência da resposta deu: quantos perguntados, quantos reprovados, o erro.
    conferencias: Vec<Value>,
}

async fn responder(agente: &Agente, sistema: &str, pergunta: &str) -> Result<Dada, String> {
    let e = agente
        .executar(
            PedidoExecucao {
                espaco_modo: Default::default(),
                bot: BOT.into(),
                sistema: sistema.into(),
                tarefa: pergunta.into(),
                historico: vec![],
                limites: limites(),
                aprovacao: Default::default(),
                conversa_id: None,
            },
            CancellationToken::new(),
        )
        .await;
    let buscas = e
        .mensagens
        .iter()
        .filter_map(|m| ultimo_resultado(std::slice::from_ref(m)))
        .collect();
    let conferencias = e
        .passos
        .iter()
        .map(|p| &p.detalhe)
        .filter(|d| d["sentido"].is_object() || d["valores"].is_object())
        .cloned()
        .collect();
    match e.resposta {
        Some(texto) if e.estado == EstadoExecucao::Concluida => Ok(Dada {
            texto,
            buscas,
            conferencias,
        }),
        _ => Err(format!("{:?}: {}", e.estado, e.erro.unwrap_or_default())),
    }
}

/// Separa o texto da linha `Origens:` ou da lista que a conferência das origens escreve.
fn entender(texto: &str) -> Resposta {
    let (texto, lista) = texto
        .split_once(zylos_agente::origens::TITULO)
        .unwrap_or((texto, ""));
    let mut corpo = Vec::new();
    // `- [1] fonte · tipo · data: “trecho”`: na base da prova o título é o id da fonte.
    let mut origens: Vec<String> = lista
        .lines()
        .filter_map(|l| l.strip_prefix("- [")?.split_once("] ")?.1.split_once(" · "))
        // O documento vem com a seção; a lembrança não diz qual é, e o modelo a cita pelo id.
        .map(|(fonte, _)| fonte.split(" › ").next().unwrap_or(fonte).to_string())
        .filter(|fonte| fonte != "lembrança do bot")
        .collect();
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
            // O aviso é da conferência, não do modelo: a nota é só do que o modelo respondeu.
            None if linha.starts_with(zylos_agente::origens::AVISO_OUTRO) => {}
            None => corpo.push(linha),
        }
    }
    let texto = corpo.join("\n").trim().to_string();
    // Quem diz "Não achei" costuma completar com o que faltou nas linhas seguintes.
    let primeira = texto.lines().next().unwrap_or_default();
    let primeira = primeira.trim_matches(['*', '`', '.', ' ']).to_lowercase();
    // A segunda é a da conferência, quando os registros não trazem a resposta.
    let nao_achei = primeira == "não achei" || primeira.starts_with("não achei a resposta nos");
    Resposta {
        texto,
        origens,
        nao_achei,
    }
}

/// Uma linha `{"pergunta", "resposta", "buscas", "conferencias"}` por pergunta; as duas últimas
/// são só para conferir. Arquivo que ainda não existe é vazio.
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

fn guardar(arquivo: &Path, pergunta: &str, resposta: &str, dada: &Dada) -> Result<(), String> {
    let linha = json!({
        "pergunta": pergunta, "resposta": resposta,
        "buscas": dada.buscas, "conferencias": dada.conferencias,
    });
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(arquivo)
        .and_then(|mut f| writeln!(f, "{linha}"))
        .map_err(|e| format!("{}: {e}", arquivo.display()))
}
