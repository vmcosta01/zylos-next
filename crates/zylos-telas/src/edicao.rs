//! Junta um remendo ao programa atual: o agente manda só as linhas que mudam (seção 7).

use crate::avaliar::alcance;
use crate::sintaxe::{ler, linhas_do_texto};

/// O programa com o remendo. `nome = null` no remendo apaga a linha, e linha que `root` não
/// alcança mais sai junto.
pub fn juntar(atual: &str, remendo: &str) -> String {
    let mut linhas: Vec<(String, String)> = Vec::new();
    let novas = linhas_do_texto(remendo).into_iter().map(|l| (l, true));
    let antigas = linhas_do_texto(atual).into_iter().map(|l| (l, false));
    for ((nome, texto), remendo) in antigas.chain(novas) {
        let apaga = remendo
            && texto
                .split_once('=')
                .is_some_and(|(_, e)| e.trim() == "null");
        if apaga {
            linhas.retain(|(n, _)| *n != nome);
        } else if let Some(l) = linhas.iter_mut().find(|(n, _)| *n == nome) {
            l.1 = texto;
        } else {
            linhas.push((nome, texto));
        }
    }
    let escrever = |ls: &[(String, String)]| {
        let textos: Vec<&str> = ls.iter().map(|(_, t)| t.as_str()).collect();
        textos.join("\n")
    };
    let programa = ler(&escrever(&linhas), true);
    if let Some(raiz) = programa.linha("root") {
        let usadas = alcance(&programa, [raiz]);
        linhas.retain(|(n, _)| n == "root" || n.starts_with('$') || usadas.contains(n));
    }
    escrever(&linhas)
}
