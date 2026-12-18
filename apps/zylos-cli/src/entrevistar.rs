//! `zylos entrevistar <nome>` (F47.1): faz as 8 perguntas da entrevista de tarefa, uma por vez,
//! e grava o SKILL.md de 7 seções como RASCUNHO numa pasta à parte. Não entra no catálogo de
//! skills: a pessoa lê, ajusta e só então publica (copiando para a pasta de skills ou pelo
//! `skills.publicar` do chat, que pede aprovação).

use anyhow::{bail, Context, Result};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use zylos_skills::entrevista::{montar, PERGUNTAS};

/// Lê as respostas: cada uma vai até uma linha vazia (assim cabe resposta de várias linhas).
fn perguntar(entrada: &mut impl BufRead, saida: &mut impl Write) -> Result<Vec<String>> {
    let mut respostas = Vec::new();
    for (i, (_, p)) in PERGUNTAS.iter().enumerate() {
        writeln!(
            saida,
            "\n{}/{} {p}\n(termine com uma linha vazia)",
            i + 1,
            PERGUNTAS.len()
        )?;
        let mut r = String::new();
        loop {
            let mut l = String::new();
            if entrada.read_line(&mut l)? == 0 || l.trim().is_empty() {
                break;
            }
            r.push_str(&l);
        }
        if r.trim().is_empty() {
            bail!("entrevista parada sem a resposta da pergunta {}", i + 1);
        }
        respostas.push(r.trim_end().to_string());
    }
    Ok(respostas)
}

/// Grava `<pasta>/<nome>/SKILL.md`; recusa sobrescrever um rascunho que já existe.
fn gravar(pasta: &Path, nome: &str, descricao: &str, md: &str) -> Result<PathBuf> {
    let ok = !nome.is_empty()
        && nome.len() <= 64
        && nome
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_');
    if !ok {
        bail!("nome da skill: minúsculas, números, - e _, até 64");
    }
    let destino = pasta.join(nome).join("SKILL.md");
    if destino.exists() {
        bail!(
            "{} já existe; apague ou escolha outro nome",
            destino.display()
        );
    }
    std::fs::create_dir_all(pasta.join(nome))?;
    let desc = descricao.replace('\n', " ");
    std::fs::write(
        &destino,
        format!("---\nname: {nome}\ndescription: {desc}\n---\n\n{md}"),
    )
    .with_context(|| format!("gravando {}", destino.display()))?;
    Ok(destino)
}

pub fn rodar(nome: &str, descricao: &str, pasta: &Path) -> Result<()> {
    let stdin = std::io::stdin();
    let respostas = perguntar(&mut stdin.lock(), &mut std::io::stdout())?;
    let md = montar(&respostas).map_err(anyhow::Error::msg)?;
    let destino = gravar(pasta, nome, descricao, &md)?;
    println!(
        "\nRascunho gravado em {}. Leia e ajuste; ele só vira skill quando você publicar.",
        destino.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entrevista_roteirizada_grava_rascunho() {
        let roteiro: String = (1..=8).map(|i| format!("resposta {i}\nmais\n\n")).collect();
        let mut saida = Vec::new();
        let r = perguntar(&mut roteiro.as_bytes(), &mut saida).unwrap();
        assert_eq!(r[7], "resposta 8\nmais");
        assert!(String::from_utf8(saida).unwrap().contains("8/8"));
        let d = tempfile::tempdir().unwrap();
        let md = montar(&r).unwrap();
        let p = gravar(d.path(), "fechar-semana", "Fecha a semana", &md).unwrap();
        let texto = std::fs::read_to_string(&p).unwrap();
        assert!(texto.starts_with("---\nname: fechar-semana\n"));
        assert!(zylos_skills::escrita::aprovada(&texto));
        assert!(gravar(d.path(), "fechar-semana", "x", &md).is_err());
        assert!(gravar(d.path(), "../fora", "x", &md).is_err());
        assert!(perguntar(&mut "so uma\n\n".as_bytes(), &mut Vec::new()).is_err());
    }
}
