//! F60.14: nada trava sem tela.
//!
//! Toda pergunta "sim/não" do CLI passa por aqui. Sem terminal na entrada (script, CI, outro
//! programa) ou com `ZYLOS_SEM_TELA=1`, a pergunta não espera: o comando para na hora e diz qual
//! opção responde na linha de comando. Com terminal, fim da entrada (Ctrl+D) conta como "não".
//!
//! Respostas padrão sem tela:
//! - `ganchos aprovar` e `mods aprovar`: param com erro e apontam `--sim`;
//! - `run` com fluxo inválido: não executa a parte válida (o padrão da pergunta é "não");
//! - `bot executar` à espera de aprovação: sai com código 2 e aponta `bot decidir`.

use std::io::{BufRead, IsTerminal, Write};

use anyhow::{bail, Result};

/// Variável que liga o modo sem tela mesmo com terminal.
pub const SEM_TELA: &str = "ZYLOS_SEM_TELA";

/// Verdadeiro quando dá para perguntar a uma pessoa no terminal.
pub fn ha_tela() -> bool {
    let forcado = std::env::var(SEM_TELA).is_ok_and(|v| !v.is_empty() && v != "0");
    !forcado && std::io::stdin().is_terminal()
}

/// Só "s"/"sim" (ou "y"/"yes") confirmam; o padrão é não.
pub fn resposta_e_sim(linha: &str) -> bool {
    matches!(
        linha.trim().to_lowercase().as_str(),
        "s" | "sim" | "y" | "yes"
    )
}

/// Pergunta sim/não. Sem tela, falha na hora dizendo `como_responder` (ex.: "use --sim").
pub fn confirmar(pergunta: &str, como_responder: &str) -> Result<bool> {
    if !ha_tela() {
        bail!(
            "sem tela para perguntar \"{}\": {como_responder}",
            pergunta.trim()
        );
    }
    print!("{pergunta}");
    std::io::stdout().flush()?;
    let mut linha = String::new();
    std::io::stdin().lock().read_line(&mut linha)?;
    Ok(resposta_e_sim(&linha))
}
