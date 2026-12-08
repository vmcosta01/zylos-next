//! Code mode sob demanda (F30, decisão do dono em 2026-12-08).
//!
//! A descrição de `programa.executar` custa ~1.300 a 1.500 tokens em todo pedido. O benchmark
//! `11_codigo_modo` com 3 modelos mostrou que ela só se paga quando a execução mexe com dados
//! grandes ou faz muitas chamadas: com até 10 chamadas pequenas o programa gastou de 18% a 24%
//! mais tokens; com resultados de dezenas de milhares de caracteres (páginas de catálogo) ou
//! mais de 10 chamadas, gastou de 62% a 97% menos. Por isso as ferramentas `programa.*` ficam
//! fora da lista do modelo até a execução dar um destes sinais:
//!
//! - um resultado de ferramenta com [`Gatilho::min_caracteres`] ou mais (dados grandes);
//! - [`Gatilho::min_chamadas`] chamadas de ferramenta na execução (laço longo).
//!
//! A decisão é recalculada a cada volta a partir das mensagens, então vale depois de pausas
//! (aprovação, pergunta) sem estado extra. Quando liga, o modelo recebe um aviso curto.

use zylos_pensar::conversa::{Mensagem, Parte};

/// Quando o code mode aparece.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gatilho {
    /// Tamanho, em caracteres, do resultado de ferramenta que já conta como "dados grandes".
    pub min_caracteres: usize,
    /// Chamadas de ferramenta na execução a partir das quais o laço já é longo.
    pub min_chamadas: u32,
}

impl Default for Gatilho {
    /// 8.000 caracteres (~2.000 tokens): os resultados das tarefas de vários passos do
    /// benchmark ficam abaixo de 1.000; uma página do catálogo passa de 15.000. 12 chamadas:
    /// as tarefas de vários passos usaram até 10, e o programa não compensou em nenhuma.
    fn default() -> Self {
        Gatilho {
            min_caracteres: 8_000,
            min_chamadas: 12,
        }
    }
}

/// Começo do aviso que o laço manda quando o code mode liga.
pub const AVISO: &str = "[aviso do zylos] programa.executar ficou disponível";

/// A ferramenta é do code mode?
pub fn do_programa(nome: &str) -> bool {
    nome.starts_with("programa.")
}

/// A execução já pede o code mode?
pub fn ligado(g: &Gatilho, mensagens: &[Mensagem], chamadas_ferramenta: u32) -> bool {
    if chamadas_ferramenta >= g.min_chamadas {
        return true;
    }
    mensagens.iter().any(|m| match m {
        Mensagem::ResultadoFerramenta { partes, .. } => {
            partes
                .iter()
                .map(|p| match p {
                    Parte::Texto { texto } => texto.chars().count(),
                    _ => 0,
                })
                .sum::<usize>()
                >= g.min_caracteres
        }
        // Programa já chamado (ligou numa volta anterior): fica ligado.
        Mensagem::Assistente { chamadas, .. } => chamadas.iter().any(|c| do_programa(&c.nome)),
        _ => false,
    })
}

/// O aviso já foi dado nesta execução?
pub fn avisado(mensagens: &[Mensagem]) -> bool {
    mensagens.iter().any(|m| {
        matches!(m, Mensagem::Usuario { partes }
            if matches!(partes.first(), Some(Parte::Texto { texto }) if texto.starts_with(AVISO)))
    })
}

/// O texto do aviso.
pub fn aviso() -> String {
    format!(
        "{AVISO}: esta tarefa mexe com dados grandes ou com muitas chamadas. Para várias \
         chamadas, laços, filtros ou somas, escreva um programa curto que chama as ferramentas \
         e devolve só o resultado, em vez de chamar uma por uma."
    )
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;
    use zylos_pensar::conversa::ChamadaFerramenta;

    fn resultado(t: &str) -> Mensagem {
        Mensagem::ResultadoFerramenta {
            id_chamada: "c".into(),
            partes: vec![Parte::texto(t)],
            erro: false,
        }
    }

    #[test]
    fn liga_com_dados_grandes_ou_laco_longo() {
        let g = Gatilho::default();
        let pequena = vec![Mensagem::usuario("some"), resultado(&"x".repeat(900))];
        assert!(
            !ligado(&g, &pequena, 5),
            "resultado pequeno e poucas chamadas"
        );
        assert!(ligado(&g, &pequena, 12), "12 chamadas já é laço longo");
        let grande = vec![Mensagem::usuario("liste"), resultado(&"x".repeat(8_000))];
        assert!(ligado(&g, &grande, 1), "uma página grande já liga");
        let ja_usou = vec![Mensagem::Assistente {
            partes: vec![],
            chamadas: vec![ChamadaFerramenta {
                id: "p".into(),
                nome: "programa.executar".into(),
                argumentos: json!({}),
            }],
        }];
        assert!(ligado(&g, &ja_usou, 1), "depois de usado, continua ligado");
    }

    #[test]
    fn aviso_uma_vez_e_conta_como_nota_do_laco() {
        let mut m = vec![Mensagem::usuario("oi")];
        assert!(!avisado(&m));
        m.push(Mensagem::usuario(aviso()));
        assert!(avisado(&m));
        assert!(aviso().starts_with("[aviso do zylos]"));
        assert!(do_programa("programa.api") && !do_programa("arquivos.ler"));
    }
}
