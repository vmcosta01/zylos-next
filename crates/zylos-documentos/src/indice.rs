//! 33.14: índice de todos os documentos do manifesto em 5 famílias, com os pares `.md` ↔
//! `.runbook.yaml` e a conferência dos arquivos obrigatórios da camada 5.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Serialize;

use crate::catalogo;
use crate::familia::{self, Autonomia, Familia, Tipo, OBRIGATORIOS};

/// Um documento do repositório.
#[derive(Debug, Clone, Serialize)]
pub struct Documento {
    /// Caminho relativo à raiz, com `/`.
    pub caminho: String,
    pub titulo: String,
    pub tipo: Tipo,
    /// `None` para documentos de referência (guias, README de pacote, pesquisa, histórico).
    pub familia: Option<Familia>,
    pub autonomia: Autonomia,
    /// Seção do `docs/INDICE.md` (índice em `catalogo::SECOES`).
    pub secao: usize,
    /// Para um runbook: o `.runbook.yaml` com o mesmo nome; para o YAML, os `.md`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pares: Vec<String>,
    /// Gatilho e etiquetas do YAML (usados pela busca).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub etiquetas: Vec<String>,
}

/// Situação de um arquivo obrigatório da camada 5.
#[derive(Debug, Clone, Serialize)]
pub struct SituacaoObrigatorio {
    pub arquivo: &'static str,
    pub conceito: u8,
    /// Caminho encontrado, ou `None` se falta.
    pub encontrado: Option<String>,
}

/// O índice inteiro.
#[derive(Debug, Clone, Serialize)]
pub struct Indice {
    pub documentos: Vec<Documento>,
    pub obrigatorios: Vec<SituacaoObrigatorio>,
}

/// Contagem por família (para o topo do índice e para o cockpit).
#[derive(Debug, Clone, Serialize)]
pub struct ResumoFamilia {
    pub familia: Familia,
    pub nome: &'static str,
    pub descricao: &'static str,
    pub total: usize,
    pub por_tipo: BTreeMap<Tipo, usize>,
}

/// Nome-base de um runbook para parear `.md` e `.runbook.yaml`: sem pasta, sem extensão e
/// sem os prefixos `rb-`/`runbook-`.
pub fn nome_base(rel: &str) -> String {
    let nome = rel.rsplit('/').next().unwrap_or(rel);
    let nome = nome
        .strip_suffix(".runbook.yaml")
        .or_else(|| nome.strip_suffix(".md"))
        .unwrap_or(nome);
    let nome = nome
        .strip_prefix("rb-")
        .or_else(|| nome.strip_prefix("runbook-"))
        .unwrap_or(nome);
    nome.to_lowercase()
}

fn etiquetas_do_yaml(texto: &str) -> (Option<String>, Vec<String>) {
    let Ok(v) = serde_yaml::from_str::<serde_yaml::Value>(texto) else {
        return (None, Vec::new());
    };
    let meta = &v["metadata"];
    let nome = meta["name"].as_str().map(str::to_string);
    let mut e = Vec::new();
    if let Some(t) = meta["trigger"].as_str() {
        e.push(t.to_string());
    }
    if let Some(ts) = meta["tags"].as_sequence() {
        e.extend(ts.iter().filter_map(|t| t.as_str().map(str::to_string)));
    }
    (nome, e)
}

fn etiquetas_do_fluxo(texto: &str) -> (String, Vec<String>) {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(texto) else {
        return (String::new(), Vec::new());
    };
    let nome = v["nome"].as_str().unwrap_or_default().to_string();
    let mut e = Vec::new();
    if let Some(f) = v["incidente"]["filtro"].as_str() {
        e.push(f.to_string());
    }
    if let Some(d) = v["descricao"].as_str() {
        e.push(d.to_string());
    }
    (nome, e)
}

impl Indice {
    /// Varre a raiz do repositório.
    pub fn montar(raiz: &Path) -> Indice {
        let mut documentos = Vec::new();
        for rel in catalogo::arquivos_md(raiz) {
            if rel == "docs/INDICE.md" {
                continue;
            }
            let md = std::fs::read_to_string(raiz.join(&rel)).unwrap_or_default();
            let (tipo, familia) = familia::classificar(&rel);
            documentos.push(Documento {
                titulo: catalogo::titulo(&md, &rel),
                secao: catalogo::secao(&rel),
                autonomia: familia::autonomia(tipo),
                caminho: rel,
                tipo,
                familia,
                pares: Vec::new(),
                etiquetas: Vec::new(),
            });
        }
        for rel in catalogo::arquivos_executaveis(raiz) {
            let texto = std::fs::read_to_string(raiz.join(&rel)).unwrap_or_default();
            let (tipo, familia) = familia::classificar(&rel);
            let (titulo, etiquetas) = if tipo == Tipo::RunbookYaml {
                let (nome, e) = etiquetas_do_yaml(&texto);
                (nome.unwrap_or_else(|| nome_base(&rel)), e)
            } else {
                etiquetas_do_fluxo(&texto)
            };
            documentos.push(Documento {
                titulo,
                secao: catalogo::secao(&rel),
                autonomia: familia::autonomia(tipo),
                caminho: rel,
                tipo,
                familia,
                pares: Vec::new(),
                etiquetas,
            });
        }
        documentos.sort_by(|a, b| a.caminho.cmp(&b.caminho));
        // Pares: o YAML e os runbooks `.md` (runbooks/ ou docs/runbooks/) com o mesmo nome-base.
        let mut por_nome: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (i, d) in documentos.iter().enumerate() {
            if matches!(d.tipo, Tipo::Runbook | Tipo::RunbookYaml) {
                por_nome.entry(nome_base(&d.caminho)).or_default().push(i);
            }
        }
        for grupo in por_nome.values() {
            let yamls: Vec<usize> = grupo
                .iter()
                .copied()
                .filter(|i| documentos[*i].tipo == Tipo::RunbookYaml)
                .collect();
            if yamls.is_empty() {
                continue;
            }
            for &i in grupo {
                let pares: Vec<String> = grupo
                    .iter()
                    .filter(|j| **j != i && documentos[**j].tipo != documentos[i].tipo)
                    .map(|j| documentos[*j].caminho.clone())
                    .collect();
                documentos[i].pares = pares;
            }
        }
        let obrigatorios = OBRIGATORIOS
            .iter()
            .map(|o| SituacaoObrigatorio {
                arquivo: o.arquivo,
                conceito: o.conceito,
                encontrado: o
                    .aceitos
                    .iter()
                    .find(|c| raiz.join(c).exists())
                    .map(|c| c.to_string()),
            })
            .collect();
        Indice {
            documentos,
            obrigatorios,
        }
    }

    /// Um documento pelo caminho.
    pub fn documento(&self, caminho: &str) -> Option<&Documento> {
        self.documentos.iter().find(|d| d.caminho == caminho)
    }

    /// Contagem por família, na ordem do manifesto.
    pub fn resumo(&self) -> Vec<ResumoFamilia> {
        Familia::TODAS
            .iter()
            .map(|f| {
                let mut por_tipo = BTreeMap::new();
                for d in self.documentos.iter().filter(|d| d.familia == Some(*f)) {
                    *por_tipo.entry(d.tipo).or_insert(0) += 1;
                }
                ResumoFamilia {
                    familia: *f,
                    nome: f.nome(),
                    descricao: f.descricao(),
                    total: por_tipo.values().sum(),
                    por_tipo,
                }
            })
            .collect()
    }

    /// Documentos de referência, fora das 5 famílias.
    pub fn fora_das_familias(&self) -> usize {
        self.documentos
            .iter()
            .filter(|d| d.familia.is_none())
            .count()
    }

    /// Obrigatórios da camada 5 que faltam.
    pub fn obrigatorios_faltando(&self) -> Vec<&'static str> {
        self.obrigatorios
            .iter()
            .filter(|o| o.encontrado.is_none())
            .map(|o| o.arquivo)
            .collect()
    }
}

/// Nome curto do tipo para tabelas.
pub fn nome_do_tipo(t: Tipo) -> &'static str {
    use Tipo::*;
    match t {
        Runbook => "runbook",
        RunbookYaml => "runbook YAML",
        Playbook => "playbook",
        PlaybookSoar => "playbook SOAR (fluxo)",
        Sop => "SOP",
        Pop => "POP",
        Pot => "POT",
        Soar => "SOAR",
        Tarefas => "tarefas",
        Decisoes => "decisões (ADR)",
        Memoria => "memória",
        Changelog => "changelog",
        Handoff => "handoff",
        Prd => "PRD",
        Arquitetura => "arquitetura",
        DesignSystem => "design system",
        Jornada => "jornada (APP_FLOW)",
        Seguranca => "segurança",
        Spec => "spec",
        Estrutura => "estrutura",
        Plano => "plano",
        Trackrecord => "trackrecord",
        Testes => "testes",
        Avaliacao => "avaliação",
        Benchmark => "benchmark",
        Auditoria => "auditoria",
        Manifesto => "manifesto",
        RegrasDoAgente => "regras do agente",
        Skill => "skill",
        Guia => "guia",
        Pacote => "pacote",
        Pesquisa => "pesquisa",
        Historico => "histórico",
        Outro => "outro",
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn escrever(raiz: &Path, rel: &str, conteudo: &str) {
        let p = raiz.join(rel);
        std::fs::create_dir_all(p.parent().expect("pai")).expect("pasta");
        std::fs::write(p, conteudo).expect("gravar");
    }

    #[test]
    fn pareia_md_e_yaml_e_confere_obrigatorios() {
        let d = tempfile::tempdir().expect("tmp");
        let r = d.path();
        escrever(r, "PRD.md", "# PRD\n");
        escrever(r, "runbooks/rb-zylos-cli.md", "# CLI\n");
        escrever(
            r,
            "docs/soar/runbooks/zylos-cli.runbook.yaml",
            "metadata:\n  name: zylos-cli\n  version: \"1.0\"\n  trigger: cli_falhou\n  tags: [cli]\n",
        );
        escrever(r, "playbooks/pop-x.md", "# POP X\n");
        let i = Indice::montar(r);
        let yaml = i
            .documento("docs/soar/runbooks/zylos-cli.runbook.yaml")
            .expect("yaml");
        assert_eq!(yaml.pares, vec!["runbooks/rb-zylos-cli.md"]);
        assert_eq!(yaml.etiquetas, vec!["cli_falhou", "cli"]);
        let md = i.documento("runbooks/rb-zylos-cli.md").expect("md");
        assert_eq!(md.pares, vec!["docs/soar/runbooks/zylos-cli.runbook.yaml"]);
        let ops = &i.resumo()[0];
        assert_eq!(ops.familia, Familia::Operacionais);
        assert_eq!(ops.total, 3);
        let falta = i.obrigatorios_faltando();
        assert!(!falta.contains(&"PRD.md"));
        assert!(falta.contains(&"MEMORY.md"));
    }
}
