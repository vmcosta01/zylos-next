//! Recomeço com contexto limpo na pesquisa longa (104.2, ideia do GLM-5, arXiv 2602.15763).
//!
//! Ao passar de um limite, as chamadas de ferramenta já lidas saem do que vai ao modelo, que
//! segue com o pedido, o que ele mesmo escreveu, a lista do que já procurou e a última volta
//! inteira. Nada sai da execução: as mensagens continuam guardadas, e `contexto.buscar`
//! procura nelas. Esconder sem poder procurar piora o acerto (arXiv 2611.25123).

use std::borrow::Cow;

use serde::{Deserialize, Serialize};
use zylos_pensar::conversa::{Mensagem, Parte};

use crate::{tokens_estimados, Execucao};

/// Começo da nota que fica no lugar do que saiu.
pub const NOTA: &str = "[recomeço com contexto limpo]";
/// Letras do que o modelo escreveu junto das chamadas; ficam as últimas.
const MAX_ESCRITO: usize = 4_000;
/// Chamadas listadas; ficam as últimas.
const MAX_CHAMADAS: usize = 40;
/// Letras dos argumentos de cada chamada.
const MAX_ARGUMENTOS: usize = 200;

/// `[contexto]` da pesquisa longa no `bot.toml`; zero em cada um desliga.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PesquisaLonga {
    /// Só os N últimos resultados de ferramenta ficam inteiros.
    pub resultados_inteiros: usize,
    /// Acima destes tokens, recomeça com contexto limpo.
    pub recomeco_tokens: usize,
}

/// Onde a conversa recomeçou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Recomeco {
    /// Quantas voltas com chamada de ferramenta, desde o começo, ficaram fora da vista.
    /// Conta em vez de índice: as notas internas entram e saem da lista de mensagens.
    pub voltas: usize,
    pub nota: String,
}

fn chama_ferramenta(m: &Mensagem) -> bool {
    matches!(m, Mensagem::Assistente { chamadas, .. } if !chamadas.is_empty())
}

/// Índice da volta com chamadas de número `voltas`, a primeira que continua à vista.
fn inicio(msgs: &[Mensagem], voltas: usize) -> Option<usize> {
    let com_chamadas = msgs.iter().enumerate().filter(|(_, m)| chama_ferramenta(m));
    com_chamadas.map(|(i, _)| i).nth(voltas)
}

/// Índice a partir do qual tudo continua à vista; 0 sem recomeço.
pub fn primeira_a_vista(e: &Execucao) -> usize {
    let recomeco = e.recomeco.as_ref();
    recomeco
        .and_then(|r| inicio(&e.mensagens, r.voltas))
        .unwrap_or(0)
}

/// 104.8: o bot voltou para antes do recomeço; o que sobrou volta a ficar à vista.
pub(crate) fn depois_de_voltar(e: &mut Execucao) {
    let restam = e.mensagens.iter().filter(|m| chama_ferramenta(m)).count();
    if e.recomeco.as_ref().is_some_and(|r| r.voltas >= restam) {
        e.recomeco = None;
    }
}

/// As mensagens que vão ao modelo, na ordem, sem a nota do recomeço.
pub fn a_vista(e: &Execucao) -> impl Iterator<Item = &Mensagem> {
    let desde = primeira_a_vista(e);
    e.mensagens.iter().enumerate().filter_map(move |(i, m)| {
        let saiu =
            i < desde && (chama_ferramenta(m) || matches!(m, Mensagem::ResultadoFerramenta { .. }));
        (!saiu).then_some(m)
    })
}

/// O histórico do pedido: o que está à vista, com a nota no lugar do que saiu.
pub fn historico(e: &Execucao) -> Cow<'_, [Mensagem]> {
    let desde = primeira_a_vista(e);
    let Some(r) = e.recomeco.as_ref().filter(|_| desde > 0) else {
        return Cow::Borrowed(&e.mensagens);
    };
    let mut v: Vec<Mensagem> = a_vista(e).cloned().collect();
    let depois = e.mensagens.len() - desde;
    v.insert(v.len() - depois, Mensagem::usuario(r.nota.clone()));
    Cow::Owned(v)
}

fn cortar(t: &str, max: usize) -> String {
    if t.chars().count() <= max {
        return t.to_string();
    }
    t.chars().take(max).chain(['…']).collect()
}

fn nota(saem: &[Mensagem]) -> String {
    let mut chamadas = Vec::new();
    let mut escrito = Vec::new();
    for m in saem {
        let Mensagem::Assistente {
            partes,
            chamadas: cs,
        } = m
        else {
            continue;
        };
        if cs.is_empty() {
            // Resposta sem chamada continua à vista.
            continue;
        }
        let textos = partes.iter().filter_map(|p| match p {
            Parte::Texto { texto } if !texto.trim().is_empty() => Some(texto.trim()),
            _ => None,
        });
        escrito.extend(textos);
        chamadas.extend(cs.iter().map(|c| {
            let argumentos = cortar(&c.argumentos.to_string(), MAX_ARGUMENTOS);
            format!("- {} {argumentos}", c.nome)
        }));
    }
    let mut n = format!(
        "{NOTA}\nA conversa ficou longa, e as consultas abaixo saíram da sua vista. Os \
         resultados continuam guardados: procure neles com {} antes de consultar de novo.",
        zylos_ferramentas::CONTEXTO_BUSCAR
    );
    let escrito = escrito.join("\n");
    if !escrito.is_empty() {
        let pular = escrito.chars().count().saturating_sub(MAX_ESCRITO);
        let fim: String = escrito.chars().skip(pular).collect();
        let corte = if pular > 0 { "…" } else { "" };
        n.push_str(&format!("\n\nO que você escreveu até aqui:\n{corte}{fim}"));
    }
    let fora = chamadas.len().saturating_sub(MAX_CHAMADAS);
    n.push_str("\n\nO que você já consultou:");
    if fora > 0 {
        n.push_str(&format!("\n- ({fora} consultas mais antigas)"));
    }
    for c in &chamadas[fora..] {
        n.push('\n');
        n.push_str(c);
    }
    n
}

/// Recomeça se o que vai ao modelo passa de `limite` tokens (0 desliga). A última volta fica
/// inteira, porque o modelo ainda não leu os resultados dela. Devolve se recomeçou.
pub fn recomecar(e: &mut Execucao, limite: usize) -> bool {
    if limite == 0 || tokens_estimados(e) <= limite {
        return false;
    }
    let total = e.mensagens.iter().filter(|m| chama_ferramenta(m)).count();
    let ja_fora = e.recomeco.as_ref().map_or(0, |r| r.voltas);
    let voltas = total.saturating_sub(1);
    if voltas <= ja_fora {
        return false;
    }
    let Some(desde) = inicio(&e.mensagens, voltas) else {
        return false;
    };
    let nota = nota(&e.mensagens[..desde]);
    e.recomeco = Some(Recomeco { voltas, nota });
    true
}

/// O resultado da chamada saiu da vista?
pub fn saiu(e: &Execucao, id_chamada: &str) -> bool {
    let e_dela = |m: &Mensagem| matches!(m, Mensagem::ResultadoFerramenta { id_chamada: id, .. } if id == id_chamada);
    !a_vista(e).any(e_dela) && e.mensagens.iter().any(e_dela)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::dobras;
    use serde_json::json;
    use zylos_pensar::conversa::ChamadaFerramenta;

    fn volta(e: &mut Execucao, n: usize) {
        e.mensagens.push(Mensagem::Assistente {
            partes: vec![Parte::texto(format!("achei o item {n}"))],
            chamadas: vec![ChamadaFerramenta {
                id: format!("c{n}"),
                nome: "web.ler".into(),
                argumentos: json!({ "n": n }),
            }],
        });
        e.mensagens.push(Mensagem::ResultadoFerramenta {
            id_chamada: format!("c{n}"),
            partes: vec![Parte::texto(format!("página {n} {}", "x".repeat(3_000)))],
            erro: false,
        });
    }

    fn execucao(voltas: usize) -> Execucao {
        let mut e = Execucao::nova(crate::PedidoExecucao {
            bot: "t".into(),
            sistema: String::new(),
            tarefa: "pesquise".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        });
        (1..=voltas).for_each(|n| volta(&mut e, n));
        e
    }

    #[test]
    fn a_ultima_volta_fica_e_a_nota_conta_o_resto() {
        let mut e = execucao(3);
        e.mensagens.insert(1, Mensagem::usuario("nota interna"));
        assert!(!recomecar(&mut e, 100_000), "abaixo do limite");
        assert!(recomecar(&mut e, 1_000));
        // Nota interna que sai da lista não muda o que está à vista.
        e.mensagens.remove(1);
        assert!(tokens_estimados(&e) < 1_500, "só conta o que vai ao modelo");
        let v = historico(&e);
        assert_eq!(v.len(), 4, "pedido, nota, volta 3 e o resultado dela");
        let Mensagem::Usuario { partes } = &v[1] else {
            panic!("a nota vem antes da última volta");
        };
        let nota = crate::texto_de(partes);
        assert!(nota.starts_with(NOTA));
        assert!(nota.contains("achei o item 2") && nota.contains("- web.ler {\"n\":1}"));
        assert!(!nota.contains("item 3"));
        assert!(!recomecar(&mut e, 10), "nada novo para tirar da vista");
        volta(&mut e, 4);
        assert!(recomecar(&mut e, 1_000));
        assert_eq!(historico(&e).len(), 4);
    }

    #[test]
    fn dobra_que_saiu_da_vista_volta_na_resposta() {
        let mut e = execucao(3);
        dobras::encurtar_reversivel(&mut e, 1);
        recomecar(&mut e, 100);
        let r = dobras::executar(&mut e, dobras::DESDOBRAR, &json!({"chave": "d1"}));
        assert!(r.unwrap().contains(&"x".repeat(3_000)));
        // A do resultado que está à vista abre no lugar.
        let mut e = execucao(3);
        dobras::encurtar_reversivel(&mut e, 1);
        let r = dobras::executar(&mut e, dobras::DESDOBRAR, &json!({"chave": "d1"}));
        assert!(!r.unwrap().contains("xxx"));
    }

    #[test]
    fn so_os_ultimos_resultados_ficam_inteiros() {
        let inteiros = |e: &Execucao| {
            let textos = e.mensagens.iter().filter(|m| match m {
                Mensagem::ResultadoFerramenta { partes, .. } => {
                    crate::texto_de(partes).contains(&"x".repeat(3_000))
                }
                _ => false,
            });
            textos.count()
        };
        for (pedidos, ficam) in [(0, 2), (5, 5), (9, 8)] {
            let mut e = execucao(8);
            dobras::encurtar_reversivel(&mut e, pedidos);
            assert_eq!(inteiros(&e), ficam, "resultados_inteiros = {pedidos}");
        }
    }
}
