//! Ids de chamada de ferramenta únicos dentro da execução.
//!
//! Alguns provedores repetem o id em toda resposta (`call_0`). O livro de efeitos
//! ([`crate::efeitos::chave`]), as aprovações e os resultados reconhecem a chamada pelo id: com
//! ele repetido, uma chamada nova passaria pela antiga e devolveria o resultado velho sem rodar.
//! O id é trocado quando a resposta chega, antes de entrar na conversa. A retomada da mesma volta
//! lê o id gravado na conversa, então continua sem repetir o efeito.

use zylos_pensar::conversa::{ChamadaFerramenta, Mensagem};

use crate::Execucao;

/// O maior id que os provedores aceitam de volta tem 40 caracteres: a base cortada deixa espaço
/// para o sufixo.
const MAX_BASE: usize = 30;

/// Troca o id das chamadas que repetem um já usado na execução (ou na mesma resposta).
pub(crate) fn tornar_unicos(e: &mut Execucao, chamadas: &mut [ChamadaFerramenta]) {
    if chamadas.is_empty() {
        return;
    }
    // A conversa traz ids que não passaram por aqui: histórico do cliente e execuções gravadas
    // antes deste campo existir.
    for m in &e.mensagens {
        if let Mensagem::Assistente { chamadas, .. } = m {
            e.ids_chamadas.extend(chamadas.iter().map(|c| c.id.clone()));
        }
    }
    for c in chamadas {
        // Id vazio também é trocado: não identifica chamada nenhuma.
        if !c.id.is_empty() && e.ids_chamadas.insert(c.id.clone()) {
            continue;
        }
        let base: String = if c.id.is_empty() {
            "call".into()
        } else {
            c.id.chars().take(MAX_BASE).collect()
        };
        let mut n = 2u32;
        c.id = loop {
            let novo = format!("{base}-{n}");
            if e.ids_chamadas.insert(novo.clone()) {
                break novo;
            }
            n += 1;
        };
    }
}
