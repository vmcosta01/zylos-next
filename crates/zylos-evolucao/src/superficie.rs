//! Superfície editável declarada em arquivo: manifesto TOML que define
//! quais componentes do sistema podem ser editados por candidatos.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::erro::{ErroEvolucao, Resultado};
use crate::portao::Candidato;

/// Especificação de um componente editável.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComponenteSpec {
    /// Identificador único do componente no manifesto.
    pub id: String,
    /// Caminho (relativo à raiz do módulo) do arquivo editável.
    pub caminho: String,
    /// Limite de caracteres do texto editado.
    pub cap_chars: usize,
    /// Chaves obrigatórias no frontmatter YAML do arquivo.
    #[serde(default)]
    pub frontmatter: Vec<String>,
    /// Nível hierárquico do componente (opcional).
    #[serde(default)]
    pub nivel: Option<u8>,
}

/// Manifesto da superfície editável, lido de um arquivo TOML.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ManifestoSuperficie {
    /// Componentes editáveis declarados.
    #[serde(default)]
    pub componentes: Vec<ComponenteSpec>,
}

impl Default for ManifestoSuperficie {
    fn default() -> Self {
        // Superfície padrão: os cinco componentes conhecidos do sistema.
        let componentes = vec![
            ComponenteSpec {
                id: "skill".into(),
                caminho: "skills/<modulo>/SKILL.md".into(),
                cap_chars: 12000,
                frontmatter: vec!["name".into(), "description".into()],
                nivel: None,
            },
            ComponenteSpec {
                id: "contexto".into(),
                caminho: "memoria/<modulo>.md".into(),
                cap_chars: 8000,
                frontmatter: vec![],
                nivel: None,
            },
            ComponenteSpec {
                id: "instrucao".into(),
                caminho: "ALMA.md".into(),
                cap_chars: 24000,
                frontmatter: vec![],
                nivel: Some(2),
            },
            ComponenteSpec {
                id: "ferramentas".into(),
                caminho: "ferramentas/<modulo>.toml".into(),
                cap_chars: 8000,
                frontmatter: vec![],
                nivel: Some(2),
            },
            ComponenteSpec {
                id: "verificacao".into(),
                caminho: "verificacao/<modulo>.toml".into(),
                cap_chars: 4000,
                frontmatter: vec![],
                nivel: None,
            },
        ];
        Self { componentes }
    }
}

impl ManifestoSuperficie {
    /// Procura a especificação de um componente pelo id.
    pub fn spec_de(&self, id: &str) -> Option<&ComponenteSpec> {
        self.componentes.iter().find(|c| c.id == id)
    }
}

/// Lê o manifesto a partir de um texto TOML.
pub fn ler(texto: &str) -> Result<ManifestoSuperficie, String> {
    let m: ManifestoSuperficie =
        toml::from_str(texto).map_err(|e| format!("manifesto da superfície inválido: {e}"))?;
    let mut vistos = std::collections::BTreeSet::new();
    for c in &m.componentes {
        if !vistos.insert(c.id.clone()) {
            return Err(format!(
                "manifesto da superfície inválido: id `{}` repetido",
                c.id
            ));
        }
    }
    Ok(m)
}

/// Caminho padrão do manifesto: `~/.zylos/evolucao/superficie.toml`.
pub fn caminho_padrao() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/".into());
    Path::new(&home)
        .join(".zylos")
        .join("evolucao")
        .join("superficie.toml")
}

/// Carrega o manifesto do disco; arquivo ausente devolve o padrão.
pub fn carregar(caminho: &Path) -> Resultado<ManifestoSuperficie> {
    match std::fs::read_to_string(caminho) {
        Ok(texto) => {
            ler(&texto).map_err(|_| ErroEvolucao::Manifesto(format!("em {}", caminho.display())))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(ManifestoSuperficie::default()),
        Err(e) => Err(ErroEvolucao::io(caminho, e)),
    }
}

/// Nome snake_case de uma variante da enum `Superficie`, via serde_json (sem aspas).
fn nome_superficie(s: &crate::portao::Superficie) -> String {
    let v = serde_json::to_value(s).expect("serialização de enum não falha");
    match v {
        serde_json::Value::String(s) => s,
        _ => String::new(),
    }
}

/// Id do componente alvo de um candidato: campo explícito ou nome da superfície.
pub fn componente_de(c: &Candidato) -> String {
    match &c.componente {
        Some(id) => id.clone(),
        None => nome_superficie(&c.superficie),
    }
}

/// Verifica se o texto tem frontmatter YAML com todas as chaves obrigatórias.
fn tem_frontmatter(texto: &str, chaves: &[String]) -> Result<(), String> {
    for chave in chaves {
        let falta = || format!("frontmatter sem `{chave}:`");
        let linhas: Vec<&str> = texto.lines().collect();
        // O texto deve abrir com `---\n`.
        if !texto.starts_with("---\n") {
            return Err(falta());
        }
        // Fechamento do bloco: `\n---`.
        let fim = match texto.find("\n---") {
            Some(i) => i + 1,
            None => return Err(falta()),
        };
        // Linhas dentro do bloco (entre a primeira `---` e a de fechamento).
        let mut fechou = false;
        for linha in &linhas[1..] {
            if *linha == "---" {
                fechou = true;
                break;
            }
        }
        if !fechou {
            return Err(falta());
        }
        // A chave precisa aparecer com valor não vazio dentro do bloco.
        let dentro = &texto[4..texto.find("\n---").expect("checado acima")];
        let prefixo = format!("{chave}:");
        let ok = dentro.lines().any(|l| {
            let l = l.trim_start();
            l.starts_with(&prefixo) && !l[prefixo.len()..].trim().is_empty()
        });
        if !ok {
            return Err(falta());
        }
        let _ = fim; // uso apenas para clareza
    }
    Ok(())
}

/// Valida um candidato contra a superfície declarada.
pub fn validar(m: &ManifestoSuperficie, c: &Candidato) -> Result<(), String> {
    let id = componente_de(c);
    let spec = m
        .spec_de(&id)
        .ok_or_else(|| format!("componente `{id}` não é editável"))?;
    if c.texto.chars().count() > spec.cap_chars {
        return Err(format!(
            "texto tem {} chars, acima do cap de {} do componente `{id}`",
            c.texto.chars().count(),
            spec.cap_chars
        ));
    }
    tem_frontmatter(&c.texto, &spec.frontmatter)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::portao::Superficie;

    fn candidato(superficie: Superficie, texto: &str) -> Candidato {
        Candidato {
            id: "t".into(),
            superficie,
            modulo: "bot".into(),
            texto: texto.into(),
            falha_alvo: "f".into(),
            proponente: "p".into(),
            tokens: 0,
            rodada: 0,
            linhas_mudadas: 0,
            componente: None,
        }
    }

    #[test]
    fn recusa_acima_do_cap() {
        let m = ManifestoSuperficie::default();
        let texto = "x".repeat(5001);
        let c = candidato(Superficie::Verificacao, &texto);
        assert!(validar(&m, &c).is_err());
    }

    #[test]
    fn recusa_skill_sem_name() {
        let m = ManifestoSuperficie::default();
        let c = candidato(Superficie::Skill, "---\ndescription: algo\n---\ncorpo");
        assert!(validar(&m, &c).is_err());
    }

    #[test]
    fn aceita_skill_com_frontmatter() {
        let m = ManifestoSuperficie::default();
        let c = candidato(
            Superficie::Skill,
            "---\nname: bot\ndescription: faz coisas\n---\ncorpo",
        );
        assert!(validar(&m, &c).is_ok());
    }

    #[test]
    fn toml_com_componente_novo_sem_recompilar() {
        let texto = r#"
[[componentes]]
id = "gatilhos"
caminho = "gatilhos/<modulo>.toml"
cap_chars = 1000
"#;
        let m = ler(texto).expect("toml válido");
        let mut c = candidato(Superficie::Skill, "gatilho: x");
        c.componente = Some("gatilhos".into());
        assert!(validar(&m, &c).is_ok());
    }

    #[test]
    fn id_repetido_e_erro() {
        let texto = r#"
[[componentes]]
id = "a"
caminho = "a.md"
cap_chars = 10

[[componentes]]
id = "a"
caminho = "b.md"
cap_chars = 10
"#;
        assert!(ler(texto).is_err());
    }
}
