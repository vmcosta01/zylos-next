//! Testes do 34.8 com a ajuda real de 11 CLIs (gravada em `tests/ajuda/`) e, quando o binário
//! existe na máquina, rodando de verdade.

use zylos_cli_skill_gen::{emit_skill, parse_help, parse_help_text, registrar, verify_skill};

fn ajuda(nome: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/tests/ajuda/{nome}.txt",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

/// O binário roda, sai com sucesso e diz algo: o atalho `python3` da Microsoft Store existe,
/// mas não conta.
fn existe(bin: &str) -> bool {
    std::process::Command::new(bin)
        .arg("--version")
        .output()
        .is_ok_and(|s| s.status.success() && !(s.stdout.is_empty() && s.stderr.is_empty()))
}

/// Frontmatter válido: abre e fecha com `---` e tem `name`, `description` e `binary`.
fn frontmatter_valido(md: &str) -> bool {
    let Some(resto) = md.strip_prefix("---\n") else {
        return false;
    };
    let Some((fm, corpo)) = resto.split_once("\n---\n") else {
        return false;
    };
    let tem = |k: &str| fm.lines().any(|l| l.starts_with(&format!("{k}: \"")));
    tem("name") && tem("description") && tem("binary") && corpo.contains("# ")
}

#[test]
fn test_parse_help_git() {
    let t = parse_help_text("git", &ajuda("git"));
    let nomes: Vec<&str> = t.subcommands.iter().map(|s| s.name.as_str()).collect();
    for c in ["clone", "init", "add", "commit", "push", "status", "log"] {
        assert!(nomes.contains(&c), "faltou {c}: {nomes:?}");
    }
    assert!(t.uso.as_deref().unwrap_or("").contains("--version"));
    let clone = t.subcommands.iter().find(|s| s.name == "clone").unwrap();
    assert_eq!(clone.descricao, "Clone a repository into a new directory");
}

#[test]
fn test_parse_help_ffmpeg_subcomandos() {
    // O ffmpeg não tem subcomandos: as "seções" dele são opções sem recuo.
    let t = parse_help_text("ffmpeg", &ajuda("ffmpeg"));
    assert!(t.subcommands.is_empty(), "{:?}", t.subcommands);
    let nomes: Vec<&str> = t.options.iter().map(|o| o.nome()).collect();
    for o in ["-formats", "-codecs", "-version", "-y"] {
        assert!(nomes.contains(&o), "faltou {o}: {nomes:?}");
    }
}

#[test]
fn formatos_diferentes_de_ajuda() {
    let gh = parse_help_text("gh", &ajuda("gh"));
    assert!(gh
        .subcommands
        .iter()
        .any(|s| s.name == "pr" && s.descricao == "Manage pull requests"));
    assert!(
        parse_help_text("x", "Options:\n  - Issues\n  --- \n  -v  verboso\n")
            .options
            .len()
            == 1,
        "item de lista não é opção"
    );
    let docker = parse_help_text("docker", &ajuda("docker"));
    assert!(docker.subcommands.iter().any(|s| s.name == "buildx"));
    assert!(docker.subcommands.iter().any(|s| s.name == "run"));
    let npm = parse_help_text("npm", &ajuda("npm"));
    assert!(npm.subcommands.len() > 50, "{}", npm.subcommands.len());
    let cargo = parse_help_text("cargo", &ajuda("cargo"));
    assert!(cargo.subcommands.iter().any(|s| s.name == "build"));
    assert!(cargo
        .options
        .iter()
        .any(|o| o.longo.as_deref() == Some("--offline")));
    let tar = parse_help_text("tar", &ajuda("tar"));
    assert!(
        tar.subcommands.is_empty(),
        "tar não tem subcomandos: {:?}",
        tar.subcommands.iter().map(|s| &s.name).collect::<Vec<_>>()
    );
    let x = tar
        .options
        .iter()
        .find(|o| o.curto.as_deref() == Some("-x"))
        .unwrap();
    assert_eq!(x.longo.as_deref(), Some("--extract"));
}

#[test]
fn test_emit_skill_tem_frontmatter() {
    let s = emit_skill(&parse_help_text("git", &ajuda("git")));
    assert_eq!(s.nome, "cli-git");
    assert!(frontmatter_valido(&s.skill_md), "{}", s.skill_md);
    assert!(s.skill_md.contains("### `git clone`"));
    assert!(s.skill_md.contains("`git push`"), "push pede aprovação");
}

#[test]
fn test_saida_json_dual() {
    let com = parse_help_text(
        "ferramenta",
        "Usage: ferramenta [OPTIONS]\n\nOptions:\n  --json        Output JSON\n  -q, --quiet   Quiet\n",
    );
    assert_eq!(com.json.as_deref(), Some("--json"));
    let s = emit_skill(&com);
    assert!(s.skill_md.contains("json_output: \"--json\""));
    assert!(s.skill_md.contains("## Saída JSON"));

    let fmt = parse_help_text(
        "outra",
        "Usage: outra\n\nOptions:\n  -o, --output <FORMAT>  Output format: text, json, yaml\n",
    );
    assert_eq!(fmt.json.as_deref(), Some("--output json"));

    let sem = emit_skill(&parse_help_text("tar", &ajuda("tar")));
    assert!(!sem.skill_md.contains("json_output"));
}

#[test]
fn test_verifier_recusa_cli_inexistente() {
    let mut s = emit_skill(&parse_help_text("git", &ajuda("git")));
    for t in &mut s.tests {
        t.binario = "zylos-cli-que-nao-existe-123".into();
    }
    let r = verify_skill(&s);
    assert!(!r.is_empty());
    assert!(r.iter().all(|x| !x.passou));
    assert!(parse_help("zylos-cli-que-nao-existe-123").is_err());
    assert!(
        parse_help("rm -rf /").is_err(),
        "nome com espaço é recusado"
    );
    let dir = tempfile::tempdir().unwrap();
    let mut reg = zylos_skills::SkillRegistry::empty(dir.path());
    assert!(registrar(&mut reg, dir.path(), &s, &r).is_err());
}

#[test]
fn test_10_clis_geram_skills_validas() {
    let clis = [
        "git", "gh", "docker", "cargo", "npm", "curl", "tar", "python3", "ffmpeg", "jq", "rustup",
    ];
    let mut validas = 0;
    for c in clis {
        let arv = parse_help_text(c, &ajuda(c));
        let s = emit_skill(&arv);
        let rica = arv.subcommands.len() + arv.options.len() >= 5;
        if frontmatter_valido(&s.skill_md) && rica {
            validas += 1;
        } else {
            eprintln!(
                "{c}: {} subcomandos, {} opções",
                arv.subcommands.len(),
                arv.options.len()
            );
        }
    }
    assert!(
        validas >= 10,
        "só {validas} de {} geraram skill válida",
        clis.len()
    );
}

#[test]
fn ao_vivo_gera_verifica_e_registra_as_clis_da_maquina() {
    let dir = tempfile::tempdir().unwrap();
    let mut reg = zylos_skills::SkillRegistry::empty(dir.path());
    let mut feitas = Vec::new();
    // O Python tem nomes diferentes por sistema: vale o primeiro que funciona.
    let python = ["python3", "python"].into_iter().find(|c| existe(c));
    for c in [
        "git", "cargo", "tar", "curl", "jq", "docker", "gh", "npm", "ffmpeg",
    ]
    .into_iter()
    .chain(python)
    {
        if !existe(c) {
            continue;
        }
        let arv = match parse_help(c) {
            Ok(a) => a,
            Err(e) => {
                eprintln!("CLI ausente ou quebrada, pulada: {c}: {e}");
                continue;
            }
        };
        let s = emit_skill(&arv);
        let r = verify_skill(&s);
        assert!(r.iter().all(|x| x.passou), "{c}: {r:?}");
        registrar(&mut reg, dir.path(), &s, &r).unwrap();
        assert!(dir.path().join(format!("cli/{}/SKILL.md", s.nome)).exists());
        feitas.push(c);
    }
    eprintln!("CLIs verificadas ao vivo: {feitas:?}");
    if existe("git") {
        assert!(feitas.contains(&"git"), "git existe e não foi verificada");
        let git = reg.get("cli-git").unwrap();
        assert_eq!(git.digest.len(), 64);
    }
}
