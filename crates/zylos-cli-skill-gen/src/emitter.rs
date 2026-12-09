//! Escreve o `SKILL.md` e os casos de verificação.

use std::path::Path;

use serde::{Deserialize, Serialize};
use zylos_skills::{SkillEntry, SkillRegistry};

use crate::parser::{CliTree, Opt};
use crate::verifier::TestResult;
use crate::{ErroCli, Res};

/// Um caso: rodar `binario args` e esperar ajuda que cite `deve_conter`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TestCase {
    pub nome: String,
    pub binario: String,
    pub args: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deve_conter: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedSkill {
    pub nome: String,
    pub binario: String,
    pub descricao: String,
    pub skill_md: String,
    pub tests: Vec<TestCase>,
}

/// Texto em YAML seguro: string JSON é YAML válido.
fn y(s: &str) -> String {
    serde_json::Value::String(s.to_string()).to_string()
}

fn opcao_md(o: &Opt) -> String {
    let mut nomes: Vec<&str> = Vec::new();
    if let Some(c) = &o.curto {
        nomes.push(c);
    }
    if let Some(l) = &o.longo {
        nomes.push(l);
    }
    let mut s = format!("`{}", nomes.join("`, `"));
    if let Some(v) = &o.valor {
        s.push(' ');
        s.push_str(v);
    }
    s.push('`');
    if !o.descricao.is_empty() {
        s.push_str(": ");
        s.push_str(&o.descricao);
    }
    s
}

/// Comandos que mudam estado ou falam com a rede pedem aprovação antes (regra do zylos).
const MUDAM_ESTADO: &[&str] = &[
    "rm",
    "delete",
    "remove",
    "push",
    "publish",
    "deploy",
    "reset",
    "prune",
    "kill",
    "drop",
    "uninstall",
    "unpublish",
    "merge",
    "rebase",
    "commit",
    "install",
    "update",
    "upgrade",
    "login",
    "logout",
    "stop",
    "restart",
    "clean",
];

pub fn emit_skill(arv: &CliTree) -> GeneratedSkill {
    let bin = arv.name.clone();
    let nome = format!(
        "cli-{}",
        bin.to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect::<String>()
    );
    let descricao = if arv.descricao.is_empty() {
        format!("Usa a CLI `{bin}` pela linha de comando.")
    } else {
        format!("Usa a CLI `{bin}`: {}", arv.descricao.trim_end_matches('.'))
    };
    let descricao: String = descricao.chars().take(200).collect();
    let mut gatilhos = vec![
        format!("usar {bin}"),
        format!("rodar {bin}"),
        format!("{bin} cli"),
    ];
    gatilhos.extend(
        arv.subcommands
            .iter()
            .take(5)
            .map(|s| format!("{bin} {}", s.name)),
    );
    let tags = ["cli", "gerada", bin.as_str()];

    let mut md = String::new();
    md.push_str("---\n");
    md.push_str(&format!("name: {}\n", y(&nome)));
    md.push_str(&format!("description: {}\n", y(&descricao)));
    md.push_str("version: \"0.1.0\"\n");
    md.push_str("category: \"cli\"\n");
    md.push_str(&format!(
        "tags: [{}]\n",
        tags.iter().map(|t| y(t)).collect::<Vec<_>>().join(", ")
    ));
    md.push_str(&format!(
        "trigger_phrases: [{}]\n",
        gatilhos.iter().map(|t| y(t)).collect::<Vec<_>>().join(", ")
    ));
    md.push_str(&format!("binary: {}\n", y(&bin)));
    if let Some(j) = &arv.json {
        md.push_str(&format!("json_output: {}\n", y(j)));
    }
    md.push_str("generated_by: \"zylos-cli-skill-gen\"\n");
    md.push_str("---\n\n");

    md.push_str(&format!("# {bin}\n\n{descricao}\n\n"));
    if let Some(u) = &arv.uso {
        md.push_str(&format!(
            "## Uso\n\n```\n{bin} {}\n```\n\n",
            u.trim_start_matches(bin.as_str()).trim()
        ));
    }
    md.push_str("## Como usar\n\n");
    md.push_str(&format!(
        "- Rode `{bin}` pela ferramenta de terminal do zylos. Na dúvida sobre um subcomando, rode `{bin} <subcomando> --help` (ou `-h`) antes de usar.\n"
    ));
    md.push_str(
        "- Comandos que apagam, publicam, enviam ou mudam estado pedem aprovação antes (ex.: ",
    );
    let perigosos: Vec<String> = arv
        .subcommands
        .iter()
        .filter(|s| MUDAM_ESTADO.contains(&s.name.as_str()))
        .map(|s| format!("`{bin} {}`", s.name))
        .collect();
    if perigosos.is_empty() {
        md.push_str("qualquer subcomando que escreva arquivos ou fale com a rede).\n");
    } else {
        md.push_str(&perigosos.join(", "));
        md.push_str(").\n");
    }
    if let Some(j) = &arv.json {
        md.push_str(&format!(
            "\n## Saída JSON\n\nEsta CLI tem saída para máquina: acrescente `{j}` e leia o resultado como JSON em vez de texto.\n"
        ));
        let com_json: Vec<String> = arv
            .subcommands
            .iter()
            .filter_map(|s| s.json.as_ref().map(|jj| format!("`{bin} {} {jj}`", s.name)))
            .take(10)
            .collect();
        if !com_json.is_empty() {
            md.push_str(&format!(
                "\nSubcomandos com JSON: {}.\n",
                com_json.join(", ")
            ));
        }
    }
    if !arv.subcommands.is_empty() {
        md.push_str("\n## Subcomandos\n\n");
        for s in &arv.subcommands {
            md.push_str(&format!("### `{bin} {}`\n\n", s.name));
            if !s.descricao.is_empty() {
                md.push_str(&format!("{}\n\n", s.descricao));
            }
            if let Some(u) = &s.uso {
                md.push_str(&format!("Uso: `{}`\n\n", u));
            }
            for o in s.options.iter().take(15) {
                md.push_str(&format!("- {}\n", opcao_md(o)));
            }
            if s.options.len() > 15 {
                md.push_str(&format!(
                    "- ... mais {} opções: rode `{bin} {} --help`\n",
                    s.options.len() - 15,
                    s.name
                ));
            }
            if !s.options.is_empty() {
                md.push('\n');
            }
        }
    }
    if !arv.options.is_empty() {
        md.push_str("## Opções gerais\n\n");
        for o in arv.options.iter().take(40) {
            md.push_str(&format!("- {}\n", opcao_md(o)));
        }
        if arv.options.len() > 40 {
            md.push_str(&format!("- ... mais {} opções\n", arv.options.len() - 40));
        }
    }

    let mut tests = vec![TestCase {
        nome: "ajuda".into(),
        binario: bin.clone(),
        args: if arv.ajuda.is_empty() {
            vec!["--help".into()]
        } else {
            arv.ajuda.clone()
        },
        deve_conter: arv.subcommands.first().map(|s| s.name.clone()),
    }];
    for s in arv
        .subcommands
        .iter()
        .filter(|s| !s.ajuda.is_empty())
        .take(10)
    {
        tests.push(TestCase {
            nome: format!("ajuda de {}", s.name),
            binario: bin.clone(),
            args: s.ajuda.clone(),
            deve_conter: None,
        });
    }
    GeneratedSkill {
        nome,
        binario: bin,
        descricao,
        skill_md: md,
        tests,
    }
}

/// Grava `cli/<nome>/SKILL.md` em `base` e registra no catálogo. Recusa se a verificação
/// não passou inteira.
pub fn registrar(
    reg: &mut SkillRegistry,
    base: &Path,
    skill: &GeneratedSkill,
    verificacao: &[TestResult],
) -> Res<SkillEntry> {
    if verificacao.is_empty() || verificacao.iter().any(|r| !r.passou) {
        let falhas: Vec<&str> = verificacao
            .iter()
            .filter(|r| !r.passou)
            .map(|r| r.caso.as_str())
            .collect();
        return Err(ErroCli::Verificacao(if falhas.is_empty() {
            "nenhum caso rodou".into()
        } else {
            falhas.join(", ")
        }));
    }
    let rel = format!("cli/{}/SKILL.md", skill.nome);
    let caminho = base.join(&rel);
    if let Some(p) = caminho.parent() {
        std::fs::create_dir_all(p)?;
    }
    std::fs::write(&caminho, &skill.skill_md)?;
    let entrada = SkillEntry {
        name: skill.nome.clone(),
        description: skill.descricao.clone(),
        version: "0.1.0".into(),
        path: rel,
        category: Some("cli".into()),
        tags: vec!["cli".into(), "gerada".into(), skill.binario.clone()],
        trigger_phrases: vec![format!("usar {}", skill.binario)],
        depends_on: Vec::new(),
        active: true,
        digest: String::new(),
        usage: Default::default(),
    };
    reg.add_with_content(entrada.clone(), skill.skill_md.as_bytes());
    Ok(reg.get(&skill.nome).cloned().unwrap_or(entrada))
}
