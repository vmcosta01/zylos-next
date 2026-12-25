//! Resumo parcial de uma execução que parou no meio (B6 e B3 da rodada 2).
//!
//! Quando o tempo, os passos ou o orçamento acabam, não há tempo para pedir um resumo ao
//! modelo. O resumo é montado do que já está na conversa: o último texto que o modelo
//! escreveu, as ferramentas usadas (com quantas deram erro) e um trecho do último
//! resultado que deu certo. Assim a pessoa vê até onde a execução chegou.

use std::collections::BTreeMap;

use zylos_pensar::conversa::{Mensagem, Parte};

use crate::Execucao;

/// Tamanho máximo do trecho do último resultado.
const TRECHO: usize = 600;

/// Tamanho máximo do relatório que o modelo já tinha escrito.
const RELATORIO: usize = 6000;

pub(crate) fn texto_de(partes: &[Parte]) -> String {
    partes
        .iter()
        .filter_map(|p| match p {
            Parte::Texto { texto } => Some(texto.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn cortar(s: &str, max: usize) -> String {
    let s = s.trim();
    if s.chars().count() <= max {
        return s.to_string();
    }
    let mut t: String = s.chars().take(max).collect();
    t.push('…');
    t
}

/// O texto que vai em `Execucao::resposta` quando a execução parou sem terminar.
pub fn parcial(e: &Execucao) -> String {
    let motivo = e.erro.as_deref().unwrap_or("parou antes de terminar");
    let mut s = format!("Não terminei: {motivo}.");

    // Só o que veio depois do último pedido da pessoa (o histórico anterior não conta).
    let inicio = e
        .mensagens
        .iter()
        .rposition(|m| {
            matches!(m, Mensagem::Usuario { partes }
                if !crate::objetivo::nota_do_laco(&texto_de(partes)))
        })
        .unwrap_or(0);
    let mut nomes: BTreeMap<String, String> = BTreeMap::new();
    let mut usos: BTreeMap<String, (u32, u32)> = BTreeMap::new();
    let mut ultimo_texto: Option<String> = None;
    // O modelo já tinha escrito a resposta final e o zylos a devolveu: é o relatório da tarefa.
    let mut resposta_devolvida: Option<String> = None;
    let mut ultimo_ok: Option<(String, String)> = None;
    for m in &e.mensagens[inicio..] {
        match m {
            Mensagem::Assistente { partes, chamadas } => {
                let t = texto_de(partes);
                if !t.trim().is_empty() && t.trim() != "(sem resposta)" {
                    if chamadas.is_empty() {
                        resposta_devolvida = Some(t.clone());
                    }
                    ultimo_texto = Some(t);
                }
                for c in chamadas {
                    nomes.insert(c.id.clone(), c.nome.clone());
                }
            }
            Mensagem::ResultadoFerramenta {
                id_chamada,
                partes,
                erro,
            } => {
                let nome = nomes
                    .get(id_chamada)
                    .cloned()
                    .unwrap_or_else(|| "ferramenta".to_string());
                let u = usos.entry(nome.clone()).or_default();
                u.0 += 1;
                if *erro {
                    u.1 += 1;
                } else {
                    let t = texto_de(partes);
                    if !t.trim().is_empty() {
                        ultimo_ok = Some((nome, t));
                    }
                }
            }
            Mensagem::Usuario { .. } => {}
        }
    }

    if usos.is_empty() && ultimo_texto.is_none() {
        s.push_str(" Nenhuma ferramenta chegou a rodar e o modelo não escreveu nada.");
        return s;
    }
    s.push_str(" O que deu para fazer até aqui:");
    if let Some(t) = resposta_devolvida {
        s.push_str(&format!(
            "\n\nO que o modelo relatou (ainda sem a conferência final):\n{}",
            cortar(&t, RELATORIO)
        ));
    } else if let Some(t) = ultimo_texto {
        s.push_str(&format!(
            "\n\nÚltimo texto do modelo:\n{}",
            cortar(&t, TRECHO)
        ));
    }
    if !usos.is_empty() {
        let lista: Vec<String> = usos
            .iter()
            .map(|(n, (total, erros))| match (*total, *erros) {
                (1, 0) => format!("{n} (1 vez)"),
                (t, 0) => format!("{n} ({t} vezes)"),
                (t, er) => format!("{n} ({t}, {er} com erro)"),
            })
            .collect();
        s.push_str(&format!("\n\nFerramentas usadas: {}.", lista.join(", ")));
    }
    // 63.23: frases-chave do que o modelo escreveu, escolhidas sem modelo.
    let r = crate::resumo_extrativo::resumir(&e.mensagens[inicio..], 3);
    if r.decisoes.len() > 1 {
        s.push_str("\n\nPontos principais (resumo automático):");
        for d in &r.decisoes {
            s.push_str(&format!("\n- {}", cortar(d, 240)));
        }
    }
    if !r.proximos_passos.is_empty() {
        s.push_str("\n\nFicou para depois:");
        for p in &r.proximos_passos {
            s.push_str(&format!("\n- {}", cortar(p, 240)));
        }
    }
    if let Some((nome, t)) = ultimo_ok {
        s.push_str(&format!(
            "\n\nÚltimo resultado ({nome}):\n{}",
            cortar(&t, TRECHO)
        ));
    }
    s
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Defeito 134: a nota da catraca apagava do resumo o relatório que ela devolveu.
    #[test]
    fn relatorio_devolvido_pela_catraca_aparece_quando_o_teto_acaba() {
        let mut e = Execucao::nova(crate::PedidoExecucao {
            bot: "b".into(),
            sistema: String::new(),
            tarefa: "t".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        });
        let fala = |t: &str| Mensagem::Assistente {
            partes: vec![Parte::texto(t)],
            chamadas: vec![],
        };
        e.mensagens = vec![
            Mensagem::usuario("Pode os testes"),
            fala("| teste | ação |\n| vazio | apagado |"),
            Mensagem::usuario(format!(
                "{} Ainda não pode terminar",
                crate::catraca::NOTA_CATRACA
            )),
        ];
        e.erro = Some("gastou US$ 1.01, acima do limite de US$ 1.00".into());
        let r = parcial(&e);
        assert!(r.contains("Não terminei: gastou US$ 1.01"), "{r}");
        assert!(r.contains("| vazio | apagado |"), "{r}");
    }
}
