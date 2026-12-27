//! Trailer `Execucao: <id>` nos commits que o agente faz (CÓRTEX C22): `git log` mostra de que
//! execução veio cada commit, e a trilha da execução leva ao commit.

/// Anexa um trailer `Execucao: <id_execucao>` ao final de `mensagem`.
///
/// Se `id_execucao` for vazio (ou só espaços), `mensagem` é devolvida sem alteração.
/// Se `mensagem` já tiver um trailer `Execucao:` (de qualquer execução), nada é
/// adicionado: o commit nunca fica com duas chaves `Execucao`.
///
/// Um bloco de trailers é colado sem linha em branco intermediária; caso contrário,
/// o trailer é separado do corpo por uma linha em branco.
pub fn com_trailer_execucao(mensagem: &str, id_execucao: &str) -> String {
    let id = id_execucao.trim();
    if id.is_empty() {
        return mensagem.to_string();
    }

    let trailer = format!("Execucao: {id}");
    // Já tem um `Execucao:` (desta ou de outra execução): não põe um segundo.
    if mensagem.lines().any(|linha| {
        linha
            .split_once(':')
            .is_some_and(|(chave, _)| chave.trim().eq_ignore_ascii_case("Execucao"))
    }) {
        return mensagem.to_string();
    }

    let base = mensagem.trim_end();
    if eh_bloco_trailer(base) {
        format!("{base}\n{trailer}")
    } else {
        format!("{base}\n\n{trailer}")
    }
}

/// Anexa `Modelo: <modelo>`: quem escreveu o commit, para o revisor ser outro. Só o programa
/// diz isso: uma linha `Modelo:` que já venha na mensagem sai.
pub fn com_modelo(mensagem: &str, modelo: Option<&str>) -> String {
    let limpa: Vec<&str> = mensagem
        .lines()
        .filter(|l| {
            !l.split_once(':')
                .is_some_and(|(chave, _)| chave.trim().eq_ignore_ascii_case("Modelo"))
        })
        .collect();
    let limpa = limpa.join("\n");
    match modelo.map(str::trim).filter(|m| !m.is_empty()) {
        Some(m) if eh_bloco_trailer(&limpa) => format!("{limpa}\nModelo: {m}"),
        Some(m) => format!("{limpa}\n\nModelo: {m}"),
        None => limpa,
    }
}

fn eh_linha_trailer(linha: &str) -> bool {
    let algum = linha.split_once(':');
    let Some((chave, _valor)) = algum else {
        return false;
    };
    !chave.is_empty() && chave.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

fn eh_bloco_trailer(mensagem: &str) -> bool {
    let linhas: Vec<&str> = mensagem.lines().collect();
    let vazio = linhas.iter().rposition(|linha| linha.trim().is_empty());
    let Some(indice) = vazio else {
        return false;
    };
    if indice + 1 >= linhas.len() {
        return false;
    }
    linhas[indice + 1..]
        .iter()
        .all(|linha| eh_linha_trailer(linha))
}

#[cfg(test)]
mod testes {
    use super::{com_modelo, com_trailer_execucao};

    #[test]
    fn modelo_do_programa_troca_o_que_o_bot_escreveu() {
        let mensagem = "Corpo\n\nModelo: outro\nExecucao: z9";
        assert_eq!(
            com_modelo(mensagem, Some("m/um")),
            "Corpo\n\nExecucao: z9\nModelo: m/um"
        );
        assert_eq!(com_modelo("Corpo", None), "Corpo");
    }

    #[test]
    fn id_vazio_devolve_mensagem_inalterada() {
        assert_eq!(com_trailer_execucao("Corpo", "   "), "Corpo");
    }

    #[test]
    fn mensagem_simples_ganha_linha_em_branco() {
        assert_eq!(
            com_trailer_execucao("Corpo\n\n", "abc-123"),
            "Corpo\n\nExecucao: abc-123"
        );
    }

    #[test]
    fn bloco_trailer_existente_recebe_so_quebra() {
        let base = "Corpo\n\nCo-Authored-By: Ana <ana@ex.com>";
        assert_eq!(
            com_trailer_execucao(base, "z9"),
            "Corpo\n\nCo-Authored-By: Ana <ana@ex.com>\nExecucao: z9"
        );
    }

    #[test]
    fn outro_id_nao_vira_segundo_trailer() {
        let base = "Corpo\n\nExecucao: antigo";
        assert_eq!(com_trailer_execucao(base, "novo"), base);
    }

    #[test]
    fn id_repetido_devolve_mensagem_inalterada() {
        let base = "Corpo\n\nExecucao: z9";
        assert_eq!(com_trailer_execucao(base, "z9"), base);
    }
}
