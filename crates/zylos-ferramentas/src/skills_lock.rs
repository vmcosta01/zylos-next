//! `skills.lock` (F51.4): a impressão digital de cada skill instalada, gravada numa pasta-raiz
//! de skills. Com o arquivo presente, uma skill que mudou (ou que não está nele) não carrega até
//! `zylos-cli skills travar` gravar um lock novo. Sem o arquivo, nada muda, a menos que
//! `ZYLOS_SKILLS_EXIGIR_LOCK=1`.
//!
//! A impressão cobre a pasta inteira (instruções, scripts e o `requirements.txt`/`package.json`
//! que listarem dependências). A origem fica `assinada` quando a pasta tem assinatura válida de
//! chave confiável (F35.4) e `nao_verificada` no resto.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Nome do arquivo, na pasta-raiz das skills.
pub const ARQUIVO_LOCK: &str = "skills.lock";
const VERSAO_FORMATO: u32 = 1;
const PASTA_RASCUNHOS: &str = "skills-rascunho";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origem {
    Assinada,
    NaoVerificada,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entrada {
    /// SHA-256 da pasta (ver [`crate::skills::impressao`]).
    pub impressao: String,
    pub origem: Origem,
}

/// O conteúdo do `skills.lock`. Chave: o caminho da pasta da skill relativo à raiz, com `/`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lock {
    pub versao: u32,
    pub skills: BTreeMap<String, Entrada>,
}

fn e_skill(p: &Path) -> bool {
    p.join("SKILL.md").is_file() || p.join("skill.json").is_file()
}

fn subpastas(p: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(p)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path())
        .filter(|p| p.file_name().is_some_and(|n| n != PASTA_RASCUNHOS))
        .collect();
    v.sort();
    v
}

/// As pastas de skill sob a raiz: um nível abaixo, ou dois quando o primeiro é categoria ou
/// inquilino (o mesmo desenho de [`crate::skills::descobrir`]).
pub fn pastas_de_skill(raiz: &Path) -> Vec<PathBuf> {
    subpastas(raiz)
        .into_iter()
        .flat_map(|p| {
            if e_skill(&p) {
                vec![p]
            } else {
                subpastas(&p).into_iter().filter(|q| e_skill(q)).collect()
            }
        })
        .collect()
}

fn chave(raiz: &Path, pasta: &Path) -> Option<String> {
    pasta
        .strip_prefix(raiz)
        .ok()
        .map(|r| r.to_string_lossy().replace('\\', "/"))
}

fn entrada(pasta: &Path) -> Entrada {
    let nome = pasta
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let assinada = pasta.join(zylos_assinatura::ARQUIVO).is_file()
        && crate::skills::assinatura_ok(pasta, &nome, &|k| std::env::var(k).ok());
    Entrada {
        impressao: crate::skills::impressao(pasta),
        origem: if assinada {
            Origem::Assinada
        } else {
            Origem::NaoVerificada
        },
    }
}

/// O lock das skills que estão hoje na raiz (não grava).
pub fn calcular(raiz: &Path) -> Lock {
    let skills = pastas_de_skill(raiz)
        .iter()
        .filter_map(|p| Some((chave(raiz, p)?, entrada(p))))
        .collect();
    Lock {
        versao: VERSAO_FORMATO,
        skills,
    }
}

/// Lê o `skills.lock` da raiz, se houver.
pub fn ler(raiz: &Path) -> Result<Option<Lock>, String> {
    match std::fs::read_to_string(raiz.join(ARQUIVO_LOCK)) {
        Ok(t) => serde_json::from_str(&t)
            .map(Some)
            .map_err(|e| format!("{ARQUIVO_LOCK} inválido: {e}")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

/// Grava o lock das skills de hoje na raiz e devolve o que gravou.
pub fn travar(raiz: &Path) -> Result<Lock, String> {
    for pasta in pastas_de_skill(raiz) {
        atualizar_marca(&pasta)?;
    }
    let lock = calcular(raiz);
    gravar(raiz, &lock)?;
    Ok(lock)
}

/// Atualiza no lock da raiz (se houver) a entrada desta pasta, sem tocar nas outras. Para
/// quem já teve aprovação da pessoa, como `skills.publicar`.
pub fn registrar(raiz: &Path, pasta: &Path) -> Result<(), String> {
    atualizar_marca(pasta)?;
    let Some(mut lock) = ler(raiz)? else {
        return Ok(());
    };
    let k = chave(raiz, pasta).ok_or("a skill não está dentro da raiz")?;
    lock.skills.insert(k, entrada(pasta));
    gravar(raiz, &lock)
}

/// Regrava o campo `impressao` da marca de origem, se ela existe, preservando os outros
/// campos. É o "sim" da pessoa: a marca tem de ser atualizada mesmo sem lock.
fn atualizar_marca(pasta: &Path) -> Result<(), String> {
    let caminho = pasta.join(crate::skills::ARQUIVO_ORIGEM);
    let Some(mut marca) = ler_marca(pasta)? else {
        return Ok(());
    };
    let Some(obj) = marca.as_object_mut() else {
        return Err(format!(
            "{} não é um objeto JSON",
            crate::skills::ARQUIVO_ORIGEM
        ));
    };
    obj.insert(
        "impressao".into(),
        serde_json::json!(crate::skills::impressao_sem_origem(pasta)),
    );
    std::fs::write(
        &caminho,
        serde_json::to_string_pretty(&marca).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())
}

/// A marca de origem da skill importada. Marca que existe mas não dá para ler é erro: ignorar
/// deixaria passar uma skill mudada.
fn ler_marca(pasta: &Path) -> Result<Option<serde_json::Value>, String> {
    let nome = crate::skills::ARQUIVO_ORIGEM;
    match std::fs::read_to_string(pasta.join(nome)) {
        Ok(t) => serde_json::from_str(&t)
            .map(Some)
            .map_err(|e| format!("{nome} inválido: {e}")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("não consegui ler {nome}: {e}")),
    }
}

fn gravar(raiz: &Path, lock: &Lock) -> Result<(), String> {
    let mut texto = serde_json::to_string_pretty(lock).map_err(|e| e.to_string())?;
    texto.push('\n');
    std::fs::write(raiz.join(ARQUIVO_LOCK), texto).map_err(|e| e.to_string())
}

/// O que difere entre o lock gravado e as skills de hoje: skill nova, mudada ou sumida.
/// Sem `skills.lock` na raiz, não há o que conferir.
pub fn conferir(raiz: &Path) -> Result<Vec<String>, String> {
    let Some(gravado) = ler(raiz)? else {
        return Ok(Vec::new());
    };
    let hoje = calcular(raiz);
    let mut v = Vec::new();
    for (k, e) in &hoje.skills {
        match gravado.skills.get(k) {
            None => v.push(format!("{k}: não está no {ARQUIVO_LOCK}")),
            Some(g) if g.impressao != e.impressao => {
                v.push(format!("{k}: mudou desde o {ARQUIVO_LOCK}"))
            }
            Some(_) => {}
        }
    }
    v.extend(
        gravado
            .skills
            .keys()
            .filter(|k| !hoje.skills.contains_key(*k))
            .map(|k| format!("{k}: está no {ARQUIVO_LOCK} mas sumiu")),
    );
    Ok(v)
}

/// A skill desta pasta pode carregar? Procura o `skills.lock` na pasta de cima e na de dois
/// níveis acima (categoria ou inquilino). Com lock, a skill tem de estar nele com a mesma
/// impressão. Sem lock, carrega, salvo `ZYLOS_SKILLS_EXIGIR_LOCK=1`.
pub fn pode_carregar(
    pasta: &Path,
    ambiente: &dyn Fn(&str) -> Option<String>,
) -> Result<(), String> {
    // A marca de origem vale antes do lock: skill importada que mudou no disco não carrega.
    if let Some(marca) = ler_marca(pasta)? {
        if let Some(esperada) = marca.get("impressao").and_then(|v| v.as_str()) {
            if esperada != crate::skills::impressao_sem_origem(pasta) {
                let nome = pasta
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                return Err(format!(
                    "{nome} mudou depois de instalada; importe de novo ou confira e rode `zylos-cli skills travar`"
                ));
            }
        }
    }
    // Todo lock achado vale: um lock novo na pasta de categoria não esconde o da raiz.
    let mut achou = false;
    for raiz in pasta.ancestors().skip(1).take(2) {
        let Some(lock) = ler(raiz)? else {
            continue;
        };
        achou = true;
        let k = chave(raiz, pasta).unwrap_or_default();
        match lock.skills.get(&k) {
            None => {
                return Err(format!(
                    "{k} não está no {ARQUIVO_LOCK}; confira e rode `zylos-cli skills travar`"
                ))
            }
            Some(e) if e.impressao != crate::skills::impressao(pasta) => {
                return Err(format!(
                    "{k} mudou desde o {ARQUIVO_LOCK}; confira e rode `zylos-cli skills travar`"
                ))
            }
            Some(_) => {}
        }
    }
    if achou {
        return Ok(());
    }
    let exigir = ambiente("ZYLOS_SKILLS_EXIGIR_LOCK")
        .is_some_and(|v| matches!(v.trim(), "1" | "sim" | "true"));
    if exigir {
        Err(format!(
            "sem {ARQUIVO_LOCK} e ZYLOS_SKILLS_EXIGIR_LOCK ligado"
        ))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn skill(raiz: &Path, rel: &str, corpo: &str) {
        let p = raiz.join(rel);
        std::fs::create_dir_all(&p).unwrap();
        std::fs::write(p.join("SKILL.md"), format!("---\nname: x\n---\n{corpo}\n")).unwrap();
    }

    fn nenhum(_: &str) -> Option<String> {
        None
    }

    #[test]
    fn mudar_um_arquivo_barra_ate_travar_de_novo() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        skill(r, "resumo", "Resume.");
        skill(r, "dados/csv", "Lê CSV.");
        // Sem lock: carrega; exigido: não.
        assert!(pode_carregar(&r.join("resumo"), &nenhum).is_ok());
        let exigir = |k: &str| (k == "ZYLOS_SKILLS_EXIGIR_LOCK").then(|| "1".to_string());
        assert!(pode_carregar(&r.join("resumo"), &exigir).is_err());

        let lock = travar(r).unwrap();
        assert_eq!(
            lock.skills.keys().collect::<Vec<_>>(),
            ["dados/csv", "resumo"]
        );
        assert_eq!(lock.skills["resumo"].origem, Origem::NaoVerificada);
        assert!(pode_carregar(&r.join("resumo"), &exigir).is_ok());
        assert!(pode_carregar(&r.join("dados/csv"), &nenhum).is_ok());
        assert!(conferir(r).unwrap().is_empty());

        std::fs::write(r.join("dados/csv/parser.py"), "print(1)\n").unwrap();
        let e = pode_carregar(&r.join("dados/csv"), &nenhum).unwrap_err();
        assert!(e.contains("mudou"), "{e}");
        assert_eq!(
            conferir(r).unwrap(),
            ["dados/csv: mudou desde o skills.lock"]
        );

        skill(r, "nova", "Nova.");
        assert!(pode_carregar(&r.join("nova"), &nenhum).is_err());
        std::fs::remove_dir_all(r.join("resumo")).unwrap();
        let problemas = conferir(r).unwrap();
        assert_eq!(problemas.len(), 3, "{problemas:?}");

        travar(r).unwrap();
        assert!(conferir(r).unwrap().is_empty());
        assert!(pode_carregar(&r.join("dados/csv"), &nenhum).is_ok());

        // Um lock forjado na pasta de categoria não esconde o da raiz.
        std::fs::write(r.join("dados/csv/extra.py"), "print(2)\n").unwrap();
        travar(&r.join("dados")).unwrap();
        assert!(pode_carregar(&r.join("dados/csv"), &nenhum).is_err());
        std::fs::remove_file(r.join("dados").join(ARQUIVO_LOCK)).unwrap();
        travar(r).unwrap();

        // Publicação aprovada entra no lock sem regravar as outras.
        skill(r, "publicada", "Aprovada.");
        registrar(r, &r.join("publicada")).unwrap();
        assert!(pode_carregar(&r.join("publicada"), &nenhum).is_ok());
        assert!(conferir(r).unwrap().is_empty());
    }

    #[test]
    fn lock_invalido_barra() {
        let d = tempfile::tempdir().unwrap();
        skill(d.path(), "resumo", "x");
        std::fs::write(d.path().join(ARQUIVO_LOCK), "{").unwrap();
        assert!(pode_carregar(&d.path().join("resumo"), &nenhum).is_err());
    }

    #[test]
    fn importada_que_muda_nao_carrega_sem_lock_e_travar_libera() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        skill(r, "resumo", "Resume.");
        std::fs::write(
            r.join("resumo").join(crate::skills::ARQUIVO_ORIGEM),
            serde_json::json!({
                "fonte": "x",
                "verificada": false,
                "impressao": crate::skills::impressao_sem_origem(&r.join("resumo")),
            })
            .to_string(),
        )
        .unwrap();
        assert!(pode_carregar(&r.join("resumo"), &nenhum).is_ok());
        let cache = r.join("resumo/scripts/__pycache__");
        std::fs::create_dir_all(&cache).unwrap();
        std::fs::write(cache.join("a.pyc"), "x").unwrap();
        assert!(
            pode_carregar(&r.join("resumo"), &nenhum).is_ok(),
            "rodar não é mudar"
        );
        std::fs::write(r.join("resumo").join("extra.txt"), "mudou\n").unwrap();
        let e = pode_carregar(&r.join("resumo"), &nenhum).unwrap_err();
        assert!(e.contains("mudou depois de instalada"), "{e}");
        travar(r).unwrap();
        assert!(pode_carregar(&r.join("resumo"), &nenhum).is_ok());
    }

    #[test]
    fn marca_antiga_sem_impressao_carrega() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        skill(r, "resumo", "Resume.");
        std::fs::write(
            r.join("resumo").join(crate::skills::ARQUIVO_ORIGEM),
            r#"{"fonte": "x", "verificada": false}"#,
        )
        .unwrap();
        assert!(pode_carregar(&r.join("resumo"), &nenhum).is_ok());
    }

    #[test]
    fn arquivo_no_sexto_nivel_muda_a_impressao() {
        let d = tempfile::tempdir().unwrap();
        let pasta = d.path().join("skill");
        skill(d.path(), "skill", "x");
        let fundo = pasta.join("a/b/c/d/e");
        std::fs::create_dir_all(&fundo).unwrap();
        std::fs::write(fundo.join("f.txt"), "um\n").unwrap();
        let antes = crate::skills::impressao(&pasta);
        std::fs::write(fundo.join("f.txt"), "dois\n").unwrap();
        assert_ne!(antes, crate::skills::impressao(&pasta));
    }

    /// CI confere o lock das skills que vêm com o repositório (`skills/`).
    #[test]
    fn skills_do_repositorio_batem_com_o_lock() {
        let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills");
        assert!(
            raiz.join(ARQUIVO_LOCK).is_file(),
            "falta skills/{ARQUIVO_LOCK}"
        );
        let problemas = conferir(&raiz).unwrap();
        assert!(
            problemas.is_empty(),
            "skills/ mudou sem lock novo (rode `zylos-cli skills travar --pasta skills`): {problemas:?}"
        );
    }
}
