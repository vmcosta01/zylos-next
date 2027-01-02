//! `GET /api/v1/eventos/painel` (F19.B2): um SSE só com o que interessa a quem não está
//! olhando o cockpit, para a bandeja e as notificações do desktop.
//!
//! Eventos (o nome do evento SSE é o campo `tipo`):
//! - `resumo`: na conexão (e em toda reconexão): todas as pendências e quantas execuções rodam;
//! - `pendencia_criada`: uma execução parou esperando aprovação ou resposta de uma pessoa;
//! - `pendencia_resolvida`: saiu da espera (decidida, respondida, cancelada);
//! - `execucao_concluida` e `execucao_falhou`;
//! - `atividade`: mudou o número de execuções rodando (`trabalhando`);
//! - `projetos`: mudou a lista de projetos com algo esperando a pessoa (`projetos`: nome,
//!   conversas que precisam dela e cartões abertos), conferida a cada 5 s.
//!
//! O estado vem da mesma tabela de execuções que `/execucoes` lê: a cada segundo uma foto
//! nova é comparada com a anterior. Reconectar devolve um `resumo` atual, então o cliente nunca
//! fica com contagem errada mesmo que perca eventos (o `Last-Event-ID` não é necessário).

use std::collections::BTreeMap;
use std::convert::Infallible;
use std::time::Duration;

use axum::extract::State;
use axum::response::sse::{Event, KeepAlive, Sse};
use futures_util::stream::Stream;
use serde::Serialize;
use serde_json::{json, Value};
use zylos_agente::EstadoExecucao;
use zylos_ferramentas::Efeito;

use crate::execucoes_api::ExecucoesState;

/// Intervalo entre fotos.
const INTERVALO: Duration = Duration::from_secs(1);
/// De quantas em quantas fotos os projetos são conferidos (eles leem arquivos).
const FOTOS_POR_PROJETOS: u64 = 5;
/// Tamanho do resumo dos argumentos mostrado na notificação.
const RESUMO_ARGS: usize = 160;

/// Uma chamada à espera de uma pessoa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Pendencia {
    pub execucao_id: String,
    pub bot: String,
    pub ferramenta: String,
    /// `aprovacao` ou `pergunta` (`humano.perguntar`).
    pub tipo: &'static str,
    /// Muda algo fora da máquina ou não dá para desfazer: a notificação não oferece "Aprovar"
    /// sem a pessoa abrir o cartão.
    pub alto_risco: bool,
    pub resumo: String,
    pub pergunta: Option<String>,
    /// Tipo do pedido (F35.3): `perguntar`, `aprovar`, `segredo`, `login_mcp`,
    /// `tomar_controle`, `gasto` ou `acesso_computador`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pedido: Option<&'static str>,
}

/// O que importa de uma execução.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub bot: String,
    pub estado: EstadoExecucao,
    pub pendencias: Vec<Pendencia>,
    pub erro: Option<String>,
    pub duracao_s: i64,
}

pub type Foto = BTreeMap<String, Item>;

fn cortar(s: &str, n: usize) -> String {
    let mut t: String = s.chars().take(n).collect();
    if s.chars().count() > n {
        t.push('…');
    }
    t
}

/// Foto atual das execuções.
/// As execuções que `quem` enxerga (F16: só as do tenant dele).
pub fn foto(st: &ExecucoesState, quem: &crate::identidade::Identidade) -> Foto {
    let ferramentas = st.ferramentas.read().ok();
    let mut f = Foto::new();
    for kv in st.execucoes.iter() {
        let Ok(e) = kv.value().execucao.lock() else {
            continue;
        };
        if !quem.pode_ver(&e.tenant) {
            continue;
        }
        let e = e.escondida();
        let pedido = e.pedido.as_ref().map(|p| (p.tipo, p.titulo.clone()));
        let pendencias = if e.estado.aguardando() {
            e.pendentes
                .iter()
                .map(|c| {
                    let efeito = ferramentas
                        .as_ref()
                        .and_then(|r| r.perfil(&c.nome).map(|p| p.efeito));
                    // Só a chamada do pedido leva o tipo; as outras da mesma volta são o que
                    // já se mostrava antes.
                    let do_pedido = pedido.as_ref().filter(|_| {
                        e.pedido
                            .as_ref()
                            .and_then(|p| p.id_chamada.as_deref())
                            .is_none_or(|i| i == c.id)
                    });
                    let pergunta = c.argumentos["pergunta"]
                        .as_str()
                        .map(str::to_string)
                        .or_else(|| {
                            do_pedido
                                .filter(|(t, _)| t.e_resposta())
                                .map(|(_, t)| t.clone())
                        })
                        .map(|p| zylos_egress::tela::marcar(&p).into_owned());
                    // Segredo, login, controle e gasto pedem o cartão aberto: a notificação
                    // não oferece "Aprovar" para eles.
                    let pede_cartao = do_pedido.is_some_and(|(t, _)| {
                        !matches!(
                            t,
                            zylos_agente::pedidos::TipoPedido::Perguntar
                                | zylos_agente::pedidos::TipoPedido::Aprovar
                        )
                    });
                    Pendencia {
                        execucao_id: e.id.clone(),
                        bot: e.bot.clone(),
                        ferramenta: c.nome.clone(),
                        tipo: if e.estado == EstadoExecucao::AguardandoResposta {
                            "pergunta"
                        } else {
                            "aprovacao"
                        },
                        // Ferramenta desconhecida conta como arriscada.
                        alto_risco: pede_cartao
                            || !matches!(
                                efeito,
                                Some(Efeito::Leitura | Efeito::Rede | Efeito::EscritaLocal)
                            ),
                        resumo: cortar(&c.argumentos.to_string(), RESUMO_ARGS),
                        pergunta,
                        pedido: do_pedido.map(|(t, _)| t.chave()),
                    }
                })
                .collect()
        } else {
            Vec::new()
        };
        f.insert(
            e.id.clone(),
            Item {
                bot: e.bot.clone(),
                estado: e.estado,
                pendencias,
                erro: e.erro.clone(),
                duracao_s: (e.atualizada_em - e.criada_em).num_seconds(),
            },
        );
    }
    f
}

fn trabalhando(f: &Foto) -> usize {
    f.values()
        .filter(|i| matches!(i.estado, EstadoExecucao::Rodando | EstadoExecucao::Pendente))
        .count()
}

/// `resumo`: todas as pendências e quantas execuções estão rodando.
pub fn resumo(f: &Foto) -> Value {
    let pendencias: Vec<&Pendencia> = f.values().flat_map(|i| i.pendencias.iter()).collect();
    let trabalhando = trabalhando(f);
    json!({ "tipo": "resumo", "pendencias": pendencias, "trabalhando": trabalhando })
}

/// O que mudou entre duas fotos, na ordem em que deve ser contado.
pub fn diferencas(antes: &Foto, depois: &Foto) -> Vec<Value> {
    let mut ev = Vec::new();
    for (id, novo) in depois {
        let velho = antes.get(id);
        let pend_antes = velho.map(|v| v.pendencias.as_slice()).unwrap_or(&[]);
        if pend_antes.is_empty() && !novo.pendencias.is_empty() {
            for p in &novo.pendencias {
                ev.push(json!({ "tipo": "pendencia_criada", "pendencia": p }));
            }
        } else if !pend_antes.is_empty() && novo.pendencias.is_empty() {
            ev.push(json!({ "tipo": "pendencia_resolvida", "execucao_id": id, "bot": novo.bot }));
        }
        let terminou_agora = velho.is_none_or(|v| v.estado != novo.estado);
        if terminou_agora {
            match novo.estado {
                EstadoExecucao::Concluida => ev.push(json!({
                    "tipo": "execucao_concluida", "execucao_id": id, "bot": novo.bot,
                    "duracao_s": novo.duracao_s,
                })),
                EstadoExecucao::Falhou => ev.push(json!({
                    "tipo": "execucao_falhou", "execucao_id": id, "bot": novo.bot,
                    "erro": novo.erro,
                })),
                _ => {}
            }
        }
    }
    // Execução apagada (limpeza de antigas) com pendência: deixa de contar.
    for (id, velho) in antes {
        if !depois.contains_key(id) && !velho.pendencias.is_empty() {
            ev.push(json!({ "tipo": "pendencia_resolvida", "execucao_id": id, "bot": velho.bot }));
        }
    }
    let (t0, t1) = (trabalhando(antes), trabalhando(depois));
    if t0 != t1 {
        ev.push(json!({ "tipo": "atividade", "trabalhando": t1 }));
    }
    ev
}

fn evento(seq: u64, v: &Value) -> Event {
    Event::default()
        .id(seq.to_string())
        .event(v["tipo"].as_str().unwrap_or("mensagem"))
        .data(v.to_string())
}

pub async fn get_painel(
    State(st): State<ExecucoesState>,
    quem: crate::identidade::Identidade,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let fluxo = async_stream::stream! {
        let mut seq = 0u64;
        let mut anterior = foto(&st, &quem);
        let mut projetos = projetos_fora_do_laco(&st, &quem).await;
        seq += 1;
        let mut r = resumo(&anterior);
        r["projetos"] = json!(projetos);
        yield Ok(evento(seq, &r));
        let mut volta = 0u64;
        loop {
            tokio::time::sleep(INTERVALO).await;
            let atual = foto(&st, &quem);
            for v in diferencas(&anterior, &atual) {
                seq += 1;
                yield Ok(evento(seq, &v));
            }
            anterior = atual;
            volta += 1;
            if volta.is_multiple_of(FOTOS_POR_PROJETOS) {
                let agora = projetos_fora_do_laco(&st, &quem).await;
                if agora != projetos {
                    projetos = agora;
                    seq += 1;
                    yield Ok(evento(seq, &json!({"tipo": "projetos", "projetos": projetos})));
                }
            }
        }
    };
    Sse::new(fluxo).keep_alive(KeepAlive::default())
}

/// `projetos_esperando` lê os quadros no disco: roda fora do laço do runtime para não segurar
/// as outras tarefas a cada painel aberto.
async fn projetos_fora_do_laco(
    st: &ExecucoesState,
    quem: &crate::identidade::Identidade,
) -> Vec<Value> {
    let (st, quem) = (st.clone(), quem.clone());
    tokio::task::spawn_blocking(move || crate::coordenador::projetos_esperando(&st, &quem))
        .await
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pend(id: &str) -> Pendencia {
        Pendencia {
            execucao_id: id.into(),
            bot: "b".into(),
            ferramenta: "integracoes.slack.enviar".into(),
            tipo: "aprovacao",
            alto_risco: true,
            resumo: "{}".into(),
            pergunta: None,
            pedido: None,
        }
    }

    fn item(estado: EstadoExecucao, pendencias: Vec<Pendencia>) -> Item {
        Item {
            bot: "b".into(),
            estado,
            pendencias,
            erro: None,
            duracao_s: 3,
        }
    }

    #[test]
    fn pendencia_criada_e_resolvida() {
        let mut a = Foto::new();
        a.insert("1".into(), item(EstadoExecucao::Rodando, vec![]));
        let mut b = Foto::new();
        b.insert(
            "1".into(),
            item(EstadoExecucao::AguardandoAprovacao, vec![pend("1")]),
        );
        let ev = diferencas(&a, &b);
        assert_eq!(ev.len(), 2);
        assert_eq!(ev[0]["tipo"], "pendencia_criada");
        assert_eq!(ev[0]["pendencia"]["alto_risco"], true);
        // Nada muda: nenhum evento repetido.
        assert!(diferencas(&b, &b).is_empty());

        let mut c = Foto::new();
        c.insert("1".into(), item(EstadoExecucao::Concluida, vec![]));
        let ev = diferencas(&b, &c);
        let tipos: Vec<&str> = ev.iter().map(|e| e["tipo"].as_str().unwrap()).collect();
        assert_eq!(tipos, vec!["pendencia_resolvida", "execucao_concluida"]);
        assert_eq!(ev[1]["duracao_s"], 3);
        // Rodando -> esperando: deixou de trabalhar.
        let ev = diferencas(&a, &b);
        assert_eq!(ev.last().unwrap()["tipo"], "atividade");
        assert_eq!(ev.last().unwrap()["trabalhando"], 0);
    }

    #[test]
    fn falha_e_execucao_sumida() {
        let mut a = Foto::new();
        a.insert(
            "x".into(),
            item(EstadoExecucao::AguardandoAprovacao, vec![pend("x")]),
        );
        a.insert("y".into(), item(EstadoExecucao::Rodando, vec![]));
        let mut b = Foto::new();
        let mut f = item(EstadoExecucao::Falhou, vec![]);
        f.erro = Some("chave inválida".into());
        b.insert("y".into(), f);
        let ev = diferencas(&a, &b);
        assert!(ev
            .iter()
            .any(|e| e["tipo"] == "execucao_falhou" && e["erro"] == "chave inválida"));
        assert!(ev
            .iter()
            .any(|e| e["tipo"] == "pendencia_resolvida" && e["execucao_id"] == "x"));
    }

    #[test]
    fn execucao_nova_ja_terminada_conta_e_resumo_soma() {
        let a = Foto::new();
        let mut b = Foto::new();
        b.insert("n".into(), item(EstadoExecucao::Concluida, vec![]));
        b.insert(
            "p".into(),
            item(EstadoExecucao::AguardandoAprovacao, vec![pend("p")]),
        );
        b.insert("r".into(), item(EstadoExecucao::Rodando, vec![]));
        // concluída + pendência criada + atividade (0 -> 1 rodando)
        assert_eq!(diferencas(&a, &b).len(), 3);
        let r = resumo(&b);
        assert_eq!(r["tipo"], "resumo");
        assert_eq!(r["pendencias"].as_array().unwrap().len(), 1);
        assert_eq!(r["trabalhando"], 1);
    }
}
