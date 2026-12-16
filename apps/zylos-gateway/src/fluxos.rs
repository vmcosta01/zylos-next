//! Comandos de fluxo no chat (F50.11): `/ideia`, `/rascunho`, `/revisar` e `/executar`.
//!
//! O gateway troca o comando pelo roteiro do fluxo antes de dar a tarefa ao bot, como faz com
//! `/revisao`. Vale do chat, de `zylos -p` e dos canais. Só o comando na primeira palavra da
//! mensagem do próprio pedido conta (`zylos_agente::rota_fluxo::comando`): o texto de um
//! documento ou de um prompt de servidor MCP nunca escolhe o fluxo, porque esta troca roda
//! antes de qualquer outra expansão. Sem comando, a tarefa segue como está.

use zylos_agente::rota_fluxo::{self, Fluxo};

/// Roteiro de cada fluxo, posto antes do pedido.
fn roteiro(fluxo: Fluxo) -> &'static str {
    match fluxo {
        Fluxo::Ideia => {
            "Fluxo: ideia. Explore o problema, as opções e as perguntas que faltam responder. \
             Não altere arquivos nem rode comandos que mudam alguma coisa."
        }
        Fluxo::Rascunho => {
            "Fluxo: rascunho. Escreva um rascunho para ser revisado antes de valer. Não aplique \
             nada fora do rascunho."
        }
        Fluxo::Revisao => {
            "Fluxo: revisão. Revise o que foi pedido e aponte os problemas, do mais grave ao \
             menos grave, cada um com a evidência copiada. Sem elogio. Não altere arquivos."
        }
        Fluxo::Execucao => {
            "Fluxo: execução. Faça o que foi pedido, seguindo as aprovações de sempre, e \
             confira o resultado antes de dizer que terminou."
        }
    }
}

/// Troca `/ideia ...`, `/rascunho ...`, `/revisar ...` ou `/executar ...` pelo roteiro do
/// fluxo seguido do pedido. Outra tarefa volta igual.
pub fn expandir(tarefa: String) -> String {
    let Some(fluxo) = rota_fluxo::comando(&tarefa) else {
        return tarefa;
    };
    let resto = tarefa
        .trim_start()
        .split_once(char::is_whitespace)
        .map_or("", |(_, r)| r.trim());
    let pedido = if resto.is_empty() {
        "(sem texto além do comando: pergunte o que fazer)"
    } else {
        resto
    };
    format!("{}\n\nPedido: {pedido}", roteiro(fluxo))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn comando_vira_roteiro_e_o_resto_vira_pedido() {
        let t = expandir("/revisar  o plano de login".into());
        assert!(t.starts_with("Fluxo: revisão."), "{t}");
        assert!(t.ends_with("Pedido: o plano de login"), "{t}");
        let t = expandir("/Executar.".into());
        assert!(t.starts_with("Fluxo: execução."), "{t}");
        assert!(t.contains("pergunte o que fazer"));
        // O resultado não começa com `/`: nenhuma outra expansão pega carona.
        assert!(!expandir("/ideia /executar".into()).starts_with('/'));
    }

    #[test]
    fn sem_comando_na_primeira_palavra_nada_muda() {
        for t in [
            "veja /executar",
            "pode executar agora",
            "/revisao alto",
            "/executarja",
        ] {
            assert_eq!(expandir(t.to_string()), t);
        }
    }
}
