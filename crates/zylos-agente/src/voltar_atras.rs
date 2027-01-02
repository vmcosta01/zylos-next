//! 104.8: o bot volta atrás quando erra o caminho (ideia do AgentRewind, arXiv 2608.14380).
//!
//! Com `[contexto] voltar_atras`, o modelo ganha `tarefa.voltar`: as últimas voltas saem da
//! conversa e, junto, os arquivos que as ferramentas de arquivo mudaram nelas voltam ao que
//! eram (pontos da 37.5). No lugar fica o que o modelo anotou da tentativa. Nunca passa da
//! última mensagem da pessoa, e o que um comando mudou ou o que saiu da máquina não se desfaz:
//! a nota diz isso ao modelo.

use std::collections::BTreeSet;
use std::path::Path;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use zylos_ferramentas::pontos::{Entrada, Volta};
use zylos_ferramentas::{pedido_humano, Registro};
use zylos_pensar::conversa::{ChamadaFerramenta, DefinicaoFerramenta, Mensagem};

use crate::estado_compacto::inicio_do_turno;
use crate::resumo::texto_de;
use crate::{recomeco, Execucao, TipoPasso};

pub const VOLTAR: &str = "tarefa.voltar";
/// Quantas vezes uma execução volta atrás: quem volta sempre não está avançando.
pub const MAX_VEZES: usize = 3;
const MAX_ANOTACAO: usize = 2_000;
const MAX_ARGUMENTOS: usize = 200;
const NOTA: &str = "[aviso do zylos] Você voltou atrás nesta tarefa.";
/// Como o laço entrega o que a pessoa diz no meio do trabalho.
const DA_PESSOA: &str = "Orientação recebida durante o trabalho:";

/// As tentativas desfeitas nesta execução, como o modelo as lê.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tentativas(Vec<String>);

impl Tentativas {
    pub fn vazia(&self) -> bool {
        self.0.is_empty()
    }
}

/// De onde a tarefa recomeça.
#[derive(Debug, PartialEq)]
pub(crate) struct Plano {
    /// A primeira mensagem que sai.
    corte: usize,
    pub voltas: usize,
    /// Início da primeira volta desfeita; `None` se nenhuma chamada chegou a rodar.
    pub desde: Option<DateTime<Utc>>,
    aprendido: String,
}

/// As voltas com chamada de ferramenta desde a última mensagem da pessoa, sem as que só pedem
/// para voltar.
fn voltas(e: &Execucao) -> Vec<usize> {
    let Some(pedido) = inicio_do_turno(&e.mensagens) else {
        return Vec::new();
    };
    let de_trabalho = |m: &Mensagem| {
        matches!(m, Mensagem::Assistente { chamadas, .. }
            if chamadas.iter().any(|c| c.nome != VOLTAR))
    };
    (pedido..e.mensagens.len())
        .filter(|i| de_trabalho(&e.mensagens[*i]))
        .collect()
}

/// A ferramenta, quando há o que desfazer.
pub(crate) fn definicao(e: &Execucao) -> Option<DefinicaoFerramenta> {
    if e.tentativas.0.len() >= MAX_VEZES || voltas(e).is_empty() {
        return None;
    }
    Some(DefinicaoFerramenta {
        nome: VOLTAR.into(),
        descricao: "Desfaz as suas últimas voltas de ferramenta quando o caminho estava errado: \
            elas saem da conversa e os arquivos que você mudou nelas com as ferramentas de \
            arquivo voltam ao que eram. Use quando consertar por cima custa mais do que \
            recomeçar dali. Não desfaz comandos, envios nem o que outros fizeram. Chame sozinha."
            .into(),
        esquema: json!({
            "type": "object",
            "properties": {
                "voltas": {"type": "integer", "minimum": 1, "description": "Quantas voltas desfazer; 1 é só a última"},
                "aprendido": {"type": "string", "minLength": 1, "maxLength": MAX_ANOTACAO, "description": "O que não deu certo, por quê, o que já se sabe e o outro caminho a tentar: é só isto que sobra"}
            },
            "required": ["voltas", "aprendido"],
            "additionalProperties": false
        }),
    })
}

/// Confere o pedido de `tarefa.voltar`, que é a última mensagem da conversa.
pub(crate) fn planejar(e: &Execucao, chamadas: &[ChamadaFerramenta]) -> Result<Plano, String> {
    let [c] = chamadas else {
        return Err(format!(
            "Nada rodou nesta volta: chame {VOLTAR} sozinha, sem outra ferramenta junto."
        ));
    };
    if e.tentativas.0.len() >= MAX_VEZES {
        return Err(format!(
            "Esta tarefa já voltou atrás {MAX_VEZES} vezes. Siga daqui."
        ));
    }
    let aprendido = c.argumentos["aprendido"].as_str().unwrap_or_default();
    if aprendido.trim().is_empty() {
        return Err("Diga em `aprendido` o que não deu certo e o outro caminho.".into());
    }
    let inicios = voltas(e);
    if inicios.is_empty() {
        return Err("Ainda não há volta de ferramenta para desfazer.".into());
    }
    let n = c.argumentos["voltas"].as_u64().unwrap_or(0) as usize;
    if n == 0 || n > inicios.len() {
        return Err(format!(
            "`voltas` vai de 1 a {}: não se desfaz nada de antes da última mensagem da pessoa.",
            inicios.len()
        ));
    }
    let corte = inicios[inicios.len() - n];
    Ok(Plano {
        corte,
        voltas: n,
        desde: desfeitas(e, corte).filter_map(|c| comecou(e, &c.id)).min(),
        aprendido: aprendido.trim().chars().take(MAX_ANOTACAO).collect(),
    })
}

fn desfeitas(e: &Execucao, corte: usize) -> impl Iterator<Item = &ChamadaFerramenta> {
    fn chamadas(m: &Mensagem) -> &[ChamadaFerramenta] {
        match m {
            Mensagem::Assistente { chamadas, .. } => chamadas,
            _ => &[],
        }
    }
    e.mensagens[corte..].iter().flat_map(chamadas)
}

/// Onde está o passo mais novo com este id de chamada.
fn passo_de(e: &Execucao, id: &str) -> Option<usize> {
    e.passos
        .iter()
        .rposition(|p| p.ferramenta().is_some_and(|d| d.id_chamada == id))
}

/// Quando o modelo começou a volta que fez esta chamada: antes disso, nada dela rodou.
fn comecou(e: &Execucao, id: &str) -> Option<DateTime<Utc>> {
    let antes = &e.passos[..passo_de(e, id)?];
    let volta = antes.iter().rfind(|p| p.tipo == TipoPasso::Pensamento)?;
    Some(volta.inicio)
}

/// Quando cada passo foi aberto. O de ferramenta só abre depois que ela rodou.
pub(crate) fn inicios(e: &Execucao) -> Vec<DateTime<Utc>> {
    e.passos.iter().map(|p| p.inicio).collect()
}

/// O arquivo mudou depois do passo da última escrita do bot? Aí a mudança é de outra pessoa ou
/// de um comando, e voltar apagaria o trabalho dela.
pub(crate) fn mudou_depois(inicios: &[DateTime<Utc>], ultima: &Entrada, caminho: &Path) -> bool {
    let Ok(mudou) = std::fs::metadata(caminho).and_then(|m| m.modified()) else {
        return false;
    };
    let escreveu = inicios.iter().filter(|i| **i >= ultima.em).min();
    escreveu.is_some_and(|i| DateTime::<Utc>::from(mudou) > *i)
}

/// Tira as voltas da conversa e deixa a nota no lugar.
pub(crate) fn aplicar(e: &mut Execucao, plano: &Plano, arquivos: &Volta, ferramentas: &Registro) {
    let nome = |p: &Path| {
        let n = p.file_name().unwrap_or(p.as_os_str());
        n.to_string_lossy().into_owned()
    };
    let mut nota = format!(
        "Tentativa desfeita ({} volta(s)). O que você anotou dela: {}",
        plano.voltas, plano.aprendido
    );
    let voltaram: Vec<String> = arquivos.restaurados.iter().map(|p| nome(p)).collect();
    let sairam: Vec<String> = arquivos.apagados.iter().map(|p| nome(p)).collect();
    for (titulo, lista) in [
        ("Voltaram ao que eram", voltaram),
        ("Foram apagados, porque a tentativa os criou", sairam),
    ] {
        if !lista.is_empty() {
            nota.push_str(&format!("\n{titulo}: {}.", lista.join(", ")));
        }
    }
    for (p, motivo) in &arquivos.nao_restauraveis {
        nota.push_str(&format!("\nFicou como está: {} ({motivo}).", nome(p)));
    }
    let ficaram: BTreeSet<String> = desfeitas(e, plano.corte)
        .filter(|c| nao_se_desfaz(ferramentas, &c.nome) && passo_de(e, &c.id).is_some())
        .map(|c| {
            let args: String = c.argumentos.to_string();
            let curto: String = args.chars().take(MAX_ARGUMENTOS).collect();
            format!("- {} {curto}", c.nome)
        })
        .collect();
    if !ficaram.is_empty() {
        let lista: Vec<String> = ficaram.into_iter().collect();
        nota.push_str(&format!(
            "\nJá rodaram e NÃO foram desfeitas; não repita sem precisar:\n{}",
            lista.join("\n")
        ));
    }
    for dito in da_pessoa(e, plano.corte) {
        nota.push_str(&format!("\n{dito}"));
    }

    e.mensagens.truncate(plano.corte);
    e.mensagens.retain(
        |m| !matches!(m, Mensagem::Usuario { partes } if texto_de(partes).starts_with(NOTA)),
    );
    e.tentativas.0.push(nota);
    e.mensagens.push(Mensagem::usuario(format!(
        "{NOTA} Estas tentativas saíram da conversa. Siga por outro caminho e leia de novo o \
         arquivo antes de mudá-lo.\n\n{}",
        e.tentativas.0.join("\n\n")
    )));

    // O que o modelo já não vê não conta mais como visto.
    e.buscas = Default::default();
    e.regras_lidas.clear();
    e.erros_seguidos = 0;
    recomeco::depois_de_voltar(e);
}

/// Muda algo que os pontos não guardam: comando, envio, ajudante.
fn nao_se_desfaz(ferramentas: &Registro, nome: &str) -> bool {
    !nome.starts_with("arquivos.")
        && ferramentas
            .perfil(nome)
            .is_some_and(|p| !p.efeito.so_le() && !pedido_humano(nome))
}

/// O que a pessoa disse nas voltas desfeitas: orientações e respostas.
fn da_pessoa(e: &Execucao, corte: usize) -> Vec<String> {
    let perguntas: BTreeSet<&str> = desfeitas(e, corte)
        .filter(|c| pedido_humano(&c.nome))
        .map(|c| c.id.as_str())
        .collect();
    let pergunta = |id: &str| -> Value {
        desfeitas(e, corte)
            .find(|c| c.id == id)
            .map(|c| c.argumentos["pergunta"].clone())
            .unwrap_or_default()
    };
    let mut ditos = Vec::new();
    for m in &e.mensagens[corte..] {
        match m {
            Mensagem::Usuario { partes } => ditos.extend(
                partes
                    .iter()
                    .map(|p| texto_de(std::slice::from_ref(p)))
                    .filter(|t| t.starts_with(DA_PESSOA)),
            ),
            Mensagem::ResultadoFerramenta {
                id_chamada, partes, ..
            } if perguntas.contains(id_chamada.as_str()) => ditos.push(format!(
                "A pessoa já respondeu à pergunta {}: {}",
                pergunta(id_chamada),
                texto_de(partes)
            )),
            _ => {}
        }
    }
    ditos
}
