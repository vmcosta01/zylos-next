//! A tarefa que o laço está fazendo: o que o plano aprovou e o que o PR pede.

/// O que o laço sabe da tarefa e as ferramentas de publicar conferem.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tarefa {
    /// Conversa (ou execução, sem conversa): cada uma faz uma tarefa só.
    pub id: String,
    /// É um subagente: não abre pull request.
    pub subagente: bool,
    /// Arquivos do plano aprovado, relativos à pasta de trabalho; `pasta/` vale para tudo dentro. `None` = sem plano.
    pub arquivos_do_plano: Option<Vec<String>>,
    pub simplificacao: Simplificacao,
    /// Motivos que o PR leva para a pessoa dar o sim.
    pub pede_sim: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Simplificacao {
    #[default]
    Falta,
    Feita,
    /// O bot não tem como pedir: o motivo.
    SemComo(String),
}

/// O caminho está no plano? (normaliza `\` e `./`; o registro em `docs/trackrecord.d/` sempre pode)
pub fn no_plano(caminho: &str, plano: &[String]) -> bool {
    let caminho = normalizar(caminho);
    if caminho.split('/').any(|parte| parte == "..") {
        return false;
    }
    if caminho.starts_with("docs/trackrecord.d/") {
        return true;
    }
    plano.iter().any(|entrada| {
        let entrada = normalizar(entrada);
        if entrada.ends_with('/') {
            caminho.starts_with(&entrada)
        } else {
            caminho == entrada
        }
    })
}

fn normalizar(caminho: &str) -> String {
    let mut partes: Vec<&str> = Vec::new();
    let caminho = caminho.replace('\\', "/");
    for parte in caminho.split('/') {
        match parte {
            "" | "." => {}
            _ => partes.push(parte),
        }
    }
    let mut normalizado = partes.join("/");
    if caminho.ends_with('/') && !normalizado.is_empty() {
        normalizado.push('/');
    }
    normalizado
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn no_plano_exato_e_pasta() {
        let plano = vec!["src/a.rs".to_string(), "docs/".to_string()];
        assert!(no_plano("src/a.rs", &plano));
        assert!(no_plano("./src\\a.rs", &plano));
        assert!(no_plano("docs/x.md", &plano));
        assert!(!no_plano("src/b.rs", &plano));
        assert!(!no_plano("docsx/a.md", &plano));
    }

    #[test]
    fn registro_sempre_pode() {
        assert!(no_plano("docs/trackrecord.d/x.md", &[]));
        assert!(!no_plano("docs/trackrecord.d/../../src/a.rs", &[]));
    }
}
