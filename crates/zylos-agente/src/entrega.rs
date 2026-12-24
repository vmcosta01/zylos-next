//! F38.9: entrega declarada no início; a tarefa só termina quando ela existe.
//!
//! Regra sobre o `/objetivo` (F37.8). A pessoa (ou o texto da tarefa, numa linha
//! `Entrega: a.md, b/c.txt`) diz no começo quais arquivos a tarefa precisa deixar prontos.
//! Quando o modelo quer terminar, o laço confere na pasta da execução: arquivo ausente,
//! arquivo vazio ou pasta vazia contam como faltando. Faltando, o modelo recebe uma nota e
//! continua (até [`MAX_AVISOS`] vezes); depois disso a execução falha com `sem_entrega`,
//! citando o que faltou. É regra em código, não em prompt: o modelo não consegue "dizer que
//! fez" e encerrar.

use std::path::Path;

/// Avisos ao modelo antes de a execução falhar por falta da entrega.
pub const MAX_AVISOS: u32 = 2;
/// Marca no começo da nota que o laço manda ao modelo.
pub const NOTA_ENTREGA: &str = "[entrega pendente]";
/// Mais itens que isso numa entrega é engano (ou uma pasta, que já conta como um item).
const MAX_ITENS: usize = 20;

/// Os arquivos (ou pastas) que a tarefa precisa deixar, relativos à pasta da execução.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Entrega {
    pub arquivos: Vec<String>,
}

/// Valida a lista declarada. Erro = mensagem para a pessoa.
pub fn declarar(arquivos: &[String]) -> Result<Entrega, String> {
    let mut lista: Vec<String> = Vec::new();
    for bruto in arquivos {
        let a = bruto.trim();
        if a.is_empty() {
            return Err("a entrega tem um caminho vazio".into());
        }
        if a.contains('\0') {
            return Err(format!("caminho inválido na entrega: {a:?}"));
        }
        let absoluto = a.starts_with('/')
            || a.starts_with('\\')
            || (a.len() >= 2 && a.as_bytes()[1] == b':' && a.as_bytes()[0].is_ascii_alphabetic());
        if absoluto {
            return Err(format!(
                "a entrega usa caminhos relativos à pasta da tarefa, não {a}"
            ));
        }
        let mut partes = Vec::new();
        for parte in a.split(['/', '\\']) {
            match parte {
                "" | "." => {}
                ".." => return Err(format!("a entrega não pode sair da pasta da tarefa ({a})")),
                p => partes.push(p),
            }
        }
        if partes.is_empty() {
            return Err(format!(
                "a entrega precisa nomear um arquivo, não a pasta toda ({a})"
            ));
        }
        let normal = partes.join("/");
        if !lista.contains(&normal) {
            lista.push(normal);
        }
    }
    if lista.is_empty() {
        return Err("a entrega precisa de pelo menos um arquivo".into());
    }
    if lista.len() > MAX_ITENS {
        return Err(format!(
            "a entrega tem {} itens; o limite é {MAX_ITENS}",
            lista.len()
        ));
    }
    Ok(Entrega { arquivos: lista })
}

/// Acha uma linha `Entrega:` (ou `Entregas:`) no texto da tarefa ou do objetivo. `None` =
/// não há linha assim, ou ela não fala de arquivos ("Entrega: em até 30 dias", numa proposta
/// colada na conversa); `Some(Err)` = há, mas a lista foi recusada (mensagem para a pessoa).
pub fn do_texto(texto: &str) -> Option<Result<Entrega, String>> {
    texto.lines().find_map(|linha| {
        let l = linha.trim_start();
        let minuscula = l.to_lowercase();
        let resto = ["entregas:", "entrega:"]
            .iter()
            .find_map(|p| minuscula.starts_with(p).then(|| &l[p.len()..]))?;
        let itens: Vec<String> = resto
            .split([',', ';'])
            .map(|s| s.trim().trim_matches('`').trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        (itens.is_empty() || itens.iter().all(|i| parece_arquivo(i))).then(|| declarar(&itens))
    })
}

/// Uma palavra só (arquivo ou pasta), ou um nome com espaço que termina numa extensão.
fn parece_arquivo(item: &str) -> bool {
    let palavra = !item.contains(' ') && item.chars().any(char::is_alphabetic);
    let extensao = item.rsplit_once('.').is_some_and(|(nome, fim)| {
        !nome.is_empty()
            && (1..=8).contains(&fim.len())
            && fim.starts_with(|c: char| c.is_ascii_alphabetic())
            && fim.chars().all(|c| c.is_ascii_alphanumeric())
    });
    palavra || extensao
}

/// O que ainda falta na pasta: ausente, arquivo vazio ou pasta sem nada dentro.
pub fn faltando(e: &Entrega, pasta: &Path) -> Vec<String> {
    e.arquivos
        .iter()
        .filter(|a| {
            let p = pasta.join(a);
            // Link simbólico não conta: apontaria para fora da pasta (ou para qualquer coisa).
            match std::fs::symlink_metadata(&p) {
                Ok(m) if m.file_type().is_symlink() => true,
                Ok(m) if m.is_dir() => std::fs::read_dir(&p)
                    .map(|mut d| d.next().is_none())
                    .unwrap_or(true),
                Ok(m) => m.len() == 0,
                Err(_) => true,
            }
        })
        .cloned()
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decisao {
    Encerrar,
    Continuar(String),
    Falhar(String),
}

/// Chamada quando o modelo quer terminar; `avisos` conta os avisos já dados na execução.
pub fn decidir(e: &Entrega, pasta: &Path, avisos: &mut u32) -> Decisao {
    let falta = faltando(e, pasta);
    if falta.is_empty() {
        return Decisao::Encerrar;
    }
    let lista = falta
        .iter()
        .map(|a| format!("`{a}`"))
        .collect::<Vec<_>>()
        .join(", ");
    if *avisos < MAX_AVISOS {
        *avisos += 1;
        return Decisao::Continuar(format!(
            "{NOTA_ENTREGA} A tarefa declarou uma entrega que ainda não existe (ou está vazia): \
             {lista}. Crie o que falta antes de terminar ou responda dizendo com clareza que \
             não conseguiu e por quê."
        ));
    }
    Decisao::Falhar(format!("entrega ausente: {}", falta.join(", ")))
}

/// Texto curto para a mensagem de sistema no início da tarefa.
pub fn instrucao(e: &Entrega) -> String {
    let lista = e
        .arquivos
        .iter()
        .map(|a| format!("`{a}`"))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "Entrega declarada: {lista}. A tarefa só termina quando esses arquivos existirem, com \
         conteúdo, na pasta da tarefa."
    )
}

#[cfg(test)]
mod testes {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn declarar_recusa_caminhos_ruins_e_tira_repetidos() {
        assert!(declarar(&[]).is_err());
        assert!(declarar(&s(&["  "])).is_err());
        assert!(declarar(&s(&["../fora.md"])).is_err());
        assert!(declarar(&s(&["a/../../b"])).is_err());
        assert!(declarar(&s(&["/etc/passwd"])).is_err());
        assert!(declarar(&s(&["C:\\x.txt"])).is_err());
        let muitos: Vec<String> = (0..21).map(|i| format!("f{i}.md")).collect();
        assert!(declarar(&muitos).is_err());
        assert!(declarar(&s(&["."])).is_err());
        assert!(declarar(&s(&["./"])).is_err());
        let e = declarar(&s(&[" a.md ", "./a.md", "a.md/", "b\\c.txt"])).unwrap();
        assert_eq!(e.arquivos, s(&["a.md", "b/c.txt"]));
    }

    #[test]
    fn do_texto_acha_a_linha_de_entrega() {
        let e = do_texto("Faça o relatório.\nEntrega: `a.md`, b/c.txt\n")
            .unwrap()
            .unwrap();
        assert_eq!(e.arquivos, s(&["a.md", "b/c.txt"]));
        let e = do_texto("  ENTREGAS: x; y").unwrap().unwrap();
        assert_eq!(e.arquivos, s(&["x", "y"]));
        assert!(do_texto("sem declaração; a entrega é amanhã").is_none());
        for proposta in [
            "Entrega: relatório com diagnóstico e achados, em até 30 dias após o início.",
            "Entrega: 30/12/2026",
        ] {
            assert!(do_texto(proposta).is_none(), "{proposta}");
        }
        assert!(do_texto("Entrega: ../fora").unwrap().is_err());
    }

    #[test]
    fn faltando_conta_ausente_vazio_e_pasta_vazia() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("cheio.md"), "x").unwrap();
        std::fs::write(d.path().join("vazio.md"), "").unwrap();
        std::fs::create_dir(d.path().join("pasta_vazia")).unwrap();
        std::fs::create_dir(d.path().join("pasta")).unwrap();
        std::fs::write(d.path().join("pasta/item"), "x").unwrap();
        let e = declarar(&s(&[
            "cheio.md",
            "vazio.md",
            "ausente.md",
            "pasta_vazia",
            "pasta",
        ]))
        .unwrap();
        assert_eq!(
            faltando(&e, d.path()),
            s(&["vazio.md", "ausente.md", "pasta_vazia"])
        );
    }

    #[test]
    fn vinte_tarefas_sem_entrega_terminam_todas_como_nao_concluidas() {
        let d = tempfile::tempdir().unwrap();
        for i in 0..20 {
            let nome = format!("saida-{i}.md");
            let e = declarar(std::slice::from_ref(&nome)).unwrap();
            let mut avisos = 0;
            let mut fim = None;
            for _ in 0..10 {
                match decidir(&e, d.path(), &mut avisos) {
                    Decisao::Continuar(n) => {
                        assert!(n.starts_with(NOTA_ENTREGA) && n.contains(&nome))
                    }
                    outra => {
                        fim = Some(outra);
                        break;
                    }
                }
            }
            assert_eq!(avisos, MAX_AVISOS);
            assert_eq!(
                fim,
                Some(Decisao::Falhar(format!("entrega ausente: {nome}")))
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn link_simbolico_nao_conta_como_entrega() {
        let d = tempfile::tempdir().unwrap();
        let fora = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(fora.path(), "conteúdo de fora").unwrap();
        std::os::unix::fs::symlink(fora.path(), d.path().join("r.md")).unwrap();
        let e = declarar(&s(&["r.md"])).unwrap();
        assert_eq!(faltando(&e, d.path()), s(&["r.md"]));
    }

    #[test]
    fn com_tudo_presente_encerra_sem_aviso() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("r.md"), "pronto").unwrap();
        let e = declarar(&s(&["r.md"])).unwrap();
        let mut avisos = 0;
        assert_eq!(decidir(&e, d.path(), &mut avisos), Decisao::Encerrar);
        assert_eq!(avisos, 0);
        assert!(instrucao(&e).contains("`r.md`"));
    }
}
