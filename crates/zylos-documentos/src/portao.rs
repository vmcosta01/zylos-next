//! Portão de uma correção de documento, antes de qualquer arquivo mudar:
//!
//! 1. só muda o documento escolhido e os pares dele (nada de "aproveitar" e mexer em outro);
//! 2. `.md` e `.runbook.yaml` mudam juntos: corrigir um e deixar o par velho é deriva nova;
//! 3. o YAML passa no esquema `docs/soar/runbook-schema.yaml` e carrega no formato do SOAR
//!    (`runbook::RunbookSpec`, com os campos obrigatórios dele), com ids únicos e `on_success`/`on_failure`
//!    apontando para passos que existem;
//! 4. o `.md` continua com título;
//! 5. a correção não cria deriva nova (auditor da 33.16 no conteúdo proposto).

use std::collections::BTreeSet;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::deriva::{self, Codigo, Gravidade};
use crate::familia::Tipo;
use crate::indice::{Documento, Indice};

/// Um arquivo com conteúdo novo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Correcao {
    pub caminho: String,
    pub novo: String,
}

/// Esquema dos runbooks YAML do SOAR.
pub const ESQUEMA_RUNBOOK: &str = "docs/soar/runbook-schema.yaml";

/// Confere um runbook YAML: esquema, carga no formato do SOAR e grafo de passos.
pub fn conferir_runbook_yaml(raiz: &Path, texto: &str) -> Result<(), Vec<String>> {
    let mut erros = Vec::new();
    let valor: serde_yaml::Value = match serde_yaml::from_str(texto) {
        Ok(v) => v,
        Err(e) => return Err(vec![format!("YAML inválido: {e}")]),
    };
    if let Ok(esq_txt) = std::fs::read_to_string(raiz.join(ESQUEMA_RUNBOOK)) {
        match serde_yaml::from_str::<serde_json::Value>(&esq_txt) {
            Ok(mut esq) => {
                // O `$schema` aponta para a 2020-12; o validador decide pelo conteúdo.
                if let Some(o) = esq.as_object_mut() {
                    o.remove("$schema");
                }
                match jsonschema::JSONSchema::compile(&esq) {
                    Ok(c) => {
                        let inst = serde_json::to_value(&valor).unwrap_or_default();
                        let msgs: Vec<String> = match c.validate(&inst) {
                            Ok(()) => Vec::new(),
                            Err(es) => es
                                .map(|e| format!("esquema: {} em {}", e, e.instance_path))
                                .collect(),
                        };
                        erros.extend(msgs);
                    }
                    Err(e) => erros.push(format!("esquema não compila: {e}")),
                }
            }
            Err(e) => erros.push(format!("esquema ilegível: {e}")),
        }
    }
    match serde_yaml::from_str::<crate::runbook::RunbookSpec>(texto) {
        Err(e) => erros.push(format!("o SOAR não carrega: {e}")),
        Ok(spec) => {
            let mut ids = BTreeSet::new();
            for p in &spec.steps {
                if !ids.insert(p.id.as_str()) {
                    erros.push(format!("passo repetido: {}", p.id));
                }
            }
            for p in &spec.steps {
                for alvo in [&p.on_success, &p.on_failure].into_iter().flatten() {
                    let eh_acao = matches!(
                        alvo.as_str(),
                        "abort" | "continue" | "rollback" | "retry" | "escalate" | "warn" | "done"
                    );
                    if !eh_acao && !ids.contains(alvo.as_str()) {
                        erros.push(format!("passo {} aponta para {alvo}, que não existe", p.id));
                    }
                }
            }
        }
    }
    if erros.is_empty() {
        Ok(())
    } else {
        Err(erros)
    }
}

/// Resultado do portão.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ResultadoPortao {
    pub passou: bool,
    pub motivos: Vec<String>,
}

/// Roda o portão para as correções propostas para `doc`.
pub fn conferir(
    raiz: &Path,
    indice: &Indice,
    doc: &Documento,
    correcoes: &[Correcao],
) -> ResultadoPortao {
    let mut motivos = Vec::new();
    if correcoes.is_empty() {
        motivos.push("nenhum arquivo proposto".to_string());
    }
    let permitidos: BTreeSet<&str> = std::iter::once(doc.caminho.as_str())
        .chain(doc.pares.iter().map(String::as_str))
        .collect();
    let tocados: BTreeSet<&str> = correcoes.iter().map(|c| c.caminho.as_str()).collect();
    for c in &tocados {
        if !permitidos.contains(c) {
            motivos.push(format!("{c} não é o documento escolhido nem par dele"));
        }
    }
    // .md e .yaml juntos.
    let tem_yaml = tocados.iter().any(|c| c.ends_with(".runbook.yaml"));
    let tem_md = tocados.iter().any(|c| c.ends_with(".md"));
    let pares_yaml = permitidos.iter().any(|c| c.ends_with(".runbook.yaml"));
    let pares_md = permitidos.iter().any(|c| c.ends_with(".md"));
    if pares_yaml && pares_md && tem_yaml != tem_md {
        motivos.push(
            "o .md e o .runbook.yaml são par: a correção tem de mudar os dois juntos".to_string(),
        );
    }
    let codigo = Codigo::ler(raiz);
    for c in correcoes {
        let alvo = indice
            .documento(&c.caminho)
            .cloned()
            .unwrap_or_else(|| doc.clone());
        if alvo.tipo == Tipo::RunbookYaml {
            if let Err(es) = conferir_runbook_yaml(raiz, &c.novo) {
                motivos.extend(es.into_iter().map(|e| format!("{}: {e}", c.caminho)));
            }
        } else if c.caminho.ends_with(".md") && !c.novo.lines().any(|l| l.starts_with("# ")) {
            motivos.push(format!("{}: o documento perdeu o título", c.caminho));
        }
        let antes: BTreeSet<String> = std::fs::read_to_string(raiz.join(&c.caminho))
            .map(|t| {
                deriva::auditar_conteudo(raiz, &codigo, &alvo, &t)
                    .into_iter()
                    .filter(|a| a.gravidade == Gravidade::Erro)
                    .map(|a| a.digital())
                    .collect()
            })
            .unwrap_or_default();
        for a in deriva::auditar_conteudo(raiz, &codigo, &alvo, &c.novo) {
            if a.gravidade == Gravidade::Erro && !antes.contains(&a.digital()) {
                motivos.push(format!(
                    "{}: deriva nova na linha {} ({} `{}`: {})",
                    c.caminho,
                    a.linha,
                    a.tipo.nome(),
                    a.referencia,
                    a.detalhe
                ));
            }
        }
    }
    ResultadoPortao {
        passou: motivos.is_empty(),
        motivos,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const BOM: &str = r#"metadata:
  name: x
  version: "1.0"
  trigger: x_falhou
  audience: ["sre"]
  estimated_duration_minutes: 5
preconditions: []
steps:
  - id: a
    action: execute
    command: "echo a"
    on_success: b
  - id: b
    action: validate
    command: "echo b"
validation: []
rollback: []
"#;

    fn raiz_com_esquema() -> tempfile::TempDir {
        let d = tempfile::tempdir().expect("tmp");
        let esq = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .join(ESQUEMA_RUNBOOK),
        )
        .expect("esquema do repositório");
        let p = d.path().join(ESQUEMA_RUNBOOK);
        std::fs::create_dir_all(p.parent().expect("pai")).expect("pasta");
        std::fs::write(p, esq).expect("gravar");
        d
    }

    #[test]
    fn yaml_bom_passa_e_ruim_nao() {
        let d = raiz_com_esquema();
        assert_eq!(conferir_runbook_yaml(d.path(), BOM), Ok(()));
        let sem_passos = BOM.replace("on_success: b", "on_success: sumiu");
        let e = conferir_runbook_yaml(d.path(), &sem_passos).expect_err("aponta para nada");
        assert!(e.iter().any(|x| x.contains("sumiu")), "{e:?}");
        let versao = BOM.replace("version: \"1.0\"", "version: \"um\"");
        let e = conferir_runbook_yaml(d.path(), &versao).expect_err("versão fora do padrão");
        assert!(e.iter().any(|x| x.starts_with("esquema")), "{e:?}");
        assert!(conferir_runbook_yaml(d.path(), "metadata: [").is_err());
    }
}
