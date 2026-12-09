//! Lições da construção do zylos levadas para a fila de PRs (F42 42.17).
//!
//! Vieram da fila de merge manual de dezembro de 2026: lotes de 4 a 6 PRs testados juntos
//! (já em [`crate::fila`]), check cancelado não é falha (já em [`crate::ci`]), quem escreve
//! e quem revisa são modelos diferentes (já em [`crate::revisao`]). Aqui ficam as que faltavam:
//! o registro de progresso compartilhado é editado só pela fila, que junta os fragmentos de
//! cada PR por lote; as demais viram texto para avisos e para quem trabalha nos PRs.

use crate::modelo::ArquivoMudado;

/// O registro de progresso que todos os PRs tocariam ao mesmo tempo (conflito garantido).
pub const REGISTRO_COMPARTILHADO: &str = "docs/TRACKRECORD.md";
/// Onde cada PR deixa a sua entrada; a fila junta no registro a cada lote.
pub const PASTA_DE_FRAGMENTOS: &str = "docs/trackrecord.d";

/// As lições, em frases curtas, para avisos e para o pedido do revisor.
pub const LICOES: &[&str] = &[
    "Um push por lote de mudanças, não a cada passo: cada push gasta uma rodada de CI.",
    "Não junte o ramo principal no ramo do PR enquanto ele espera a fila: a fila testa os lotes em cima do principal e só devolve conflito de verdade ao dono.",
    "A entrada de progresso vai em docs/trackrecord.d/<número do PR>.md; o registro inteiro só a fila edita.",
    "Check cancelado é cancelamento da fila de CI, não falha.",
    "Quem escreveu o código não revisa: a revisão é de outro modelo.",
    "Erro 502 ou 524 numa conversa longa com um modelo: abra uma conversa nova com o pedido menor.",
    "Peça a subagentes blocos de edição (antes e depois), não arquivos inteiros.",
];

/// O que o PR faz contra as lições, olhando o diff. Vazio quando está tudo certo.
pub fn conferir(numero: u64, arquivos: &[ArquivoMudado]) -> Vec<String> {
    let mut v = Vec::new();
    if arquivos.iter().any(|a| a.caminho == REGISTRO_COMPARTILHADO) {
        v.push(format!(
            "o PR #{numero} edita {REGISTRO_COMPARTILHADO} direto; a entrada vai em \
             {PASTA_DE_FRAGMENTOS}/{numero}.md e a fila junta no lote"
        ));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modelo::StatusArquivo;

    fn arq(c: &str) -> ArquivoMudado {
        ArquivoMudado {
            caminho: c.into(),
            adicionadas: 1,
            removidas: 0,
            status: StatusArquivo::Modificado,
        }
    }

    #[test]
    fn registro_compartilhado_editado_direto_vira_aviso() {
        let v = conferir(207, &[arq("docs/TRACKRECORD.md"), arq("src/a.rs")]);
        assert_eq!(v.len(), 1);
        assert!(v[0].contains("docs/trackrecord.d/207.md"), "{}", v[0]);
        assert!(conferir(207, &[arq("docs/trackrecord.d/207.md")]).is_empty());
    }

    #[test]
    fn licoes_sao_frases_curtas() {
        assert!(LICOES.len() >= 5);
        assert!(LICOES.iter().all(|l| l.len() < 220 && l.ends_with('.')));
    }
}
