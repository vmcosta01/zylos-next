//! `cargo xtask migrar-skills`: gera o `index.json` do zylos-skills a partir de pastas com
//! `SKILL.md` (substitui `scripts/migrate_skills.py`).
//!
//! Para cada `SKILL.md`: lê o frontmatter YAML (com um leitor simples de reserva quando o
//! YAML não é válido, como o script antigo), monta um [`SkillEntry`] com o digest SHA-256 do
//! arquivo e grava um [`SkillsIndex`] ordenado por nome. No fim, carrega o índice com
//! [`SkillRegistry::load`] para conferir que o gateway consegue ler o que foi gravado.
//!
//! Diferenças do script antigo: as pastas vêm por argumento (antes eram caminhos fixos do
//! Windows), a categoria vem do frontmatter ou da pasta de cima (antes saía o nome da própria
//! skill), e o digest é preenchido.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use serde_yaml::Value;
use zylos_skills::{SkillEntry, SkillRegistry, SkillsIndex, UsageStats};

pub fn rodar(mut args: Vec<String>) -> Result<()> {
    let saida = match crate::opcao(&mut args, "--saida")? {
        Some(s) => PathBuf::from(s),
        None => crate::raiz().join("skills").join("index.json"),
    };
    if args.is_empty() {
        bail!("uso: cargo xtask migrar-skills [--saida skills/index.json] <pasta>...");
    }
    let pastas: Vec<PathBuf> = args.iter().map(PathBuf::from).collect();
    let base = saida
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    std::fs::create_dir_all(&base).with_context(|| format!("criar {}", base.display()))?;

    let (indice, varridos) = migrar(&pastas, &base)?;
    let json = serde_json::to_string_pretty(&indice)?;
    std::fs::write(&saida, json + "\n").with_context(|| format!("gravar {}", saida.display()))?;

    // Confere que o registry do gateway lê o índice gravado.
    let reg = if saida.file_name().is_some_and(|n| n == "index.json") {
        Some(SkillRegistry::load(&base).context("o zylos-skills não leu o índice gravado")?)
    } else {
        None
    };

    println!("Varridos:  {varridos} SKILL.md");
    println!("Migradas:  {} skills", indice.skills.len());
    println!("Saída:     {}", saida.display());
    println!(
        "Tamanho:   {} bytes",
        std::fs::metadata(&saida).map(|m| m.len()).unwrap_or(0)
    );
    if let Some(r) = reg {
        println!("Registry:  {} skills ativas carregadas", r.len());
    }
    let mut cats: BTreeMap<&str, usize> = BTreeMap::new();
    for s in &indice.skills {
        *cats
            .entry(s.category.as_deref().unwrap_or("general"))
            .or_default() += 1;
    }
    println!("\nCategorias:");
    for (c, n) in cats {
        println!("  {c}: {n}");
    }
    Ok(())
}

/// Varre as pastas e monta o índice. `base` é a pasta do `index.json`: os caminhos das skills
/// ficam relativos a ela, que é como o [`SkillRegistry`] os resolve.
pub fn migrar(pastas: &[PathBuf], base: &Path) -> Result<(SkillsIndex, usize)> {
    let mut entradas = Vec::new();
    let mut vistos = HashSet::new();
    let mut varridos = 0;
    for pasta in pastas {
        if !pasta.is_dir() {
            eprintln!("AVISO: {} não existe", pasta.display());
            continue;
        }
        let mut achados = Vec::new();
        achar_skill_md(pasta, &mut achados);
        achados.sort();
        for arq in achados {
            varridos += 1;
            let Some(mut e) = migrar_skill(&arq, pasta, base) else {
                continue;
            };
            if vistos.contains(&e.name) {
                let novo = format!("{}-{}", e.name, vistos.len());
                eprintln!(
                    "AVISO: nome repetido {} em {}; vira {novo}",
                    e.name,
                    arq.display()
                );
                e.name = novo;
            }
            vistos.insert(e.name.clone());
            entradas.push(e);
        }
    }
    entradas.sort_by(|a, b| a.name.cmp(&b.name));
    let agora = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    Ok((
        SkillsIndex {
            version: "1.0.0".into(),
            generated_at: Some(iso8601(agora)),
            total_skills: entradas.len(),
            skills: entradas,
        },
        varridos,
    ))
}

fn achar_skill_md(pasta: &Path, saida: &mut Vec<PathBuf>) {
    let Ok(ler) = std::fs::read_dir(pasta) else {
        return;
    };
    for e in ler.flatten() {
        let p = e.path();
        let nome = e.file_name();
        if p.is_dir() {
            if nome != "target" && nome != ".git" && nome != "node_modules" {
                achar_skill_md(&p, saida);
            }
        } else if nome == "SKILL.md" {
            saida.push(p);
        }
    }
}

/// Uma entrada a partir de um `SKILL.md`; `None` quando falta frontmatter ou descrição.
fn migrar_skill(arq: &Path, raiz: &Path, base: &Path) -> Option<SkillEntry> {
    let bytes = match std::fs::read(arq) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("AVISO: não li {}: {e}", arq.display());
            return None;
        }
    };
    let texto = String::from_utf8_lossy(&bytes);
    let Some(fm) = frontmatter(&texto) else {
        eprintln!("PULADA: sem frontmatter em {}", arq.display());
        return None;
    };
    let texto_de = |k: &str| fm.get(k).and_then(escalar).filter(|s| !s.is_empty());

    let name = texto_de("name").unwrap_or_else(|| {
        arq.parent()
            .and_then(Path::file_name)
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    });
    let Some(mut description) = texto_de("description") else {
        eprintln!("PULADA: sem descrição em {}", arq.display());
        return None;
    };
    if description.chars().count() > 200 {
        description = description.chars().take(197).collect::<String>() + "...";
    }
    let version = semver(&texto_de("version").unwrap_or_else(|| "1.0.0".into()));

    let rel = arq.strip_prefix(raiz).unwrap_or(arq);
    let category = texto_de("category").or_else(|| {
        // pasta/categoria/skill/SKILL.md: a categoria é a pasta acima da skill.
        let partes: Vec<_> = rel.components().collect();
        (partes.len() >= 3).then(|| partes[0].as_os_str().to_string_lossy().into_owned())
    });

    Some(SkillEntry {
        name,
        description,
        version,
        path: caminho_relativo(arq, raiz, base),
        category: Some(category.unwrap_or_else(|| "general".into())),
        tags: lista_de_tags(&fm),
        trigger_phrases: lista(&fm, &["trigger_phrases", "triggers"]),
        depends_on: lista(&fm, &["depends_on"]),
        active: true,
        digest: SkillRegistry::compute_digest(&bytes),
        usage: UsageStats::default(),
    })
}

/// Caminho que o registry junta com a pasta do índice. Se o `SKILL.md` está fora dela, usa
/// `<nome da pasta varrida>/<caminho dentro dela>`, como o script antigo.
fn caminho_relativo(arq: &Path, raiz: &Path, base: &Path) -> String {
    let abs = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let rel = match abs(arq).strip_prefix(abs(base)) {
        Ok(r) => r.to_path_buf(),
        Err(_) => {
            let dentro = arq.strip_prefix(raiz).unwrap_or(arq);
            match abs(raiz).file_name() {
                Some(n) => Path::new(n).join(dentro),
                None => dentro.to_path_buf(),
            }
        }
    };
    rel.components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

type Frontmatter = BTreeMap<String, Value>;

/// Lê o bloco entre `---` no começo do arquivo.
fn frontmatter(texto: &str) -> Option<Frontmatter> {
    let texto = texto.strip_prefix('\u{feff}').unwrap_or(texto);
    let resto = texto
        .strip_prefix("---\r\n")
        .or_else(|| texto.strip_prefix("---\n"))?;
    let fim = resto.find("\n---")?;
    let yaml = &resto[..fim];
    let mapa = match serde_yaml::from_str::<Value>(yaml) {
        Ok(Value::Mapping(m)) => m
            .into_iter()
            .filter_map(|(k, v)| Some((k.as_str()?.to_string(), v)))
            .collect(),
        _ => yaml_simples(yaml),
    };
    (!mapa.is_empty()).then_some(mapa)
}

/// Leitor de reserva para frontmatter que não é YAML válido (por exemplo, `description: a: b`).
/// Entende `chave: valor`, `chave: [a, b]` e listas com `- item`.
fn yaml_simples(yaml: &str) -> Frontmatter {
    let mut m = Frontmatter::new();
    let mut lista_atual: Option<String> = None;
    let limpa = |s: &str| s.trim().trim_matches('"').trim_matches('\'').to_string();
    for linha in yaml.lines() {
        let l = linha.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        if let (Some(item), Some(chave)) = (l.strip_prefix("- "), lista_atual.as_ref()) {
            if let Some(Value::Sequence(s)) = m.get_mut(chave) {
                s.push(Value::String(limpa(item)));
            }
            continue;
        }
        let Some((k, v)) = l.split_once(':') else {
            continue;
        };
        let (k, v) = (k.trim().to_string(), v.trim());
        if v.is_empty() {
            m.insert(k.clone(), Value::Sequence(vec![]));
            lista_atual = Some(k);
        } else if let Some(dentro) = v.strip_prefix('[').and_then(|v| v.strip_suffix(']')) {
            let itens = dentro
                .split(',')
                .map(limpa)
                .filter(|s| !s.is_empty())
                .map(Value::String)
                .collect();
            m.insert(k, Value::Sequence(itens));
            lista_atual = None;
        } else {
            m.insert(k, Value::String(limpa(v)));
            lista_atual = None;
        }
    }
    m
}

fn escalar(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.trim().to_string()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

fn como_lista(v: &Value) -> Option<Vec<String>> {
    match v {
        Value::Sequence(s) => Some(s.iter().filter_map(escalar).collect()),
        Value::String(s) if !s.trim().is_empty() => Some(
            s.split(',')
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty())
                .collect(),
        ),
        _ => None,
    }
}

fn lista(fm: &Frontmatter, chaves: &[&str]) -> Vec<String> {
    chaves
        .iter()
        .find_map(|k| fm.get(*k).and_then(como_lista))
        .unwrap_or_default()
}

/// Tags: `tags` no topo, `metadata.<qualquer>.tags` (formato do Hermes) ou outra chave do topo
/// com "tag" no nome. No máximo 10, como pede o esquema.
fn lista_de_tags(fm: &Frontmatter) -> Vec<String> {
    let mut tags = fm.get("tags").and_then(como_lista);
    if tags.is_none() {
        if let Some(Value::Mapping(meta)) = fm.get("metadata") {
            tags = meta.values().find_map(|v| match v {
                Value::Mapping(m) => m.get("tags").and_then(como_lista),
                _ => None,
            });
        }
    }
    if tags.is_none() {
        tags = fm
            .iter()
            .filter(|(k, _)| k.to_lowercase().contains("tag"))
            .find_map(|(_, v)| match v {
                Value::Sequence(_) => como_lista(v),
                _ => None,
            });
    }
    let mut t = tags.unwrap_or_default();
    t.truncate(10);
    t
}

/// `2` vira `2.0.0`, `1.2` vira `1.2.0`; o que já começa com `x.y.z` fica.
fn semver(v: &str) -> String {
    let v = v.trim().trim_start_matches('v');
    let mut resto = v;
    let mut numeros = 0;
    while numeros < 3 {
        let n = resto.chars().take_while(char::is_ascii_digit).count();
        if n == 0 {
            break;
        }
        numeros += 1;
        resto = &resto[n..];
        match resto.strip_prefix('.') {
            Some(r) if numeros < 3 => resto = r,
            _ => break,
        }
    }
    if numeros >= 3 {
        return v.to_string();
    }
    if v.contains('.') {
        format!("{v}.0")
    } else {
        format!("{v}.0.0")
    }
}

/// Segundos desde 1970 em `AAAA-MM-DDTHH:MM:SSZ` (UTC).
fn iso8601(seg: i64) -> String {
    let dias = seg.div_euclid(86_400);
    let resto = seg.rem_euclid(86_400);
    // Algoritmo de Howard Hinnant (dias desde a época para data civil).
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let a = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{a:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        resto / 3600,
        resto % 3600 / 60,
        resto % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn escrever(p: &Path, s: &str) {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, s).unwrap();
    }

    #[test]
    fn data_iso() {
        assert_eq!(iso8601(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso8601(1_796_400_000), "2026-12-04T16:00:00Z");
    }

    #[test]
    fn versoes() {
        assert_eq!(semver("2"), "2.0.0");
        assert_eq!(semver("1.2"), "1.2.0");
        assert_eq!(semver("1.0.4"), "1.0.4");
        assert_eq!(semver("1.0.0-beta"), "1.0.0-beta");
    }

    #[test]
    fn migra_pasta_e_o_registry_le() {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().join("skills");
        let fora = tmp.path().join("hermes");
        escrever(
            &base.join("finance/csv/SKILL.md"),
            "---\nname: csv\ndescription: Lê CSV\nversion: 1.2\ntags: [dados, csv]\n---\ncorpo\n",
        );
        escrever(
            &fora.join("web/SKILL.md"),
            "---\nname: web\ndescription: \"Busca: na web\"\nmetadata:\n  hermes:\n    tags:\n      - busca\n---\n",
        );
        // YAML inválido (dois pontos sem aspas): cai no leitor simples.
        escrever(
            &fora.join("solta/SKILL.md"),
            "---\nname: solta\ndescription: a: b\n---\n",
        );
        escrever(&fora.join("sem/SKILL.md"), "sem frontmatter\n");
        let (idx, n) = migrar(&[base.clone(), fora], &base).unwrap();
        assert_eq!(n, 4);
        let nomes: Vec<_> = idx.skills.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(nomes, ["csv", "solta", "web"]);
        let csv = &idx.skills[0];
        assert_eq!(csv.path, "finance/csv/SKILL.md");
        assert_eq!(csv.category.as_deref(), Some("finance"));
        assert_eq!(csv.version, "1.2.0");
        assert_eq!(csv.tags, ["dados", "csv"]);
        assert_eq!(csv.digest.len(), 64);
        assert_eq!(idx.skills[1].description, "a: b");
        assert_eq!(idx.skills[2].path, "hermes/web/SKILL.md");
        assert_eq!(idx.skills[2].tags, ["busca"]);
        assert_eq!(idx.skills[2].category.as_deref(), Some("general"));

        std::fs::write(
            base.join("index.json"),
            serde_json::to_string(&idx).unwrap(),
        )
        .unwrap();
        let reg = SkillRegistry::load(&base).unwrap();
        assert_eq!(reg.len(), 3);
        assert!(reg.verify_integrity().is_empty());
    }
}
