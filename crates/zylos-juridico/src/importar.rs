use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::acervo_ctresb::{converter, destino, Dispositivo, Recorte};

#[derive(Debug, thiserror::Error)]
pub enum ErroImportar {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("git: {0}")]
    Git(String),
}

#[derive(Debug, Default, serde::Serialize)]
pub struct Resumo {
    pub arquivos_lidos: usize,
    pub normas_escritas: usize,
    pub dispositivos: usize,
    pub commit: Option<String>,
    pub incremental: bool,
}

#[derive(serde::Deserialize, Default)]
struct Baseline {
    #[serde(default)]
    normas: BTreeMap<String, usize>,
}

fn eh_repo(clone: &Path) -> bool {
    Command::new("git")
        .arg("-C")
        .arg(clone)
        .args(["rev-parse", "--is-inside-work-tree"])
        .output()
        .map(|s| s.status.success())
        .unwrap_or(false)
}

fn git(clone: &Path, args: &[&str]) -> Result<String, ErroImportar> {
    let saida = Command::new("git")
        .arg("-C")
        .arg(clone)
        .args(args)
        .output()
        .map_err(|e| ErroImportar::Git(e.to_string()))?;
    if !saida.status.success() {
        return Err(ErroImportar::Git(
            String::from_utf8_lossy(&saida.stderr).trim().to_string(),
        ));
    }
    Ok(String::from_utf8_lossy(&saida.stdout).trim().to_string())
}

/// Caminho relativo ao clone, com "/" mesmo no Windows.
fn relativo(clone: &Path, caminho: &Path) -> Option<String> {
    let rest = caminho.strip_prefix(clone).ok()?;
    let partes: Vec<String> = rest
        .iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect();
    Some(partes.join("/"))
}

fn percorrer(dir: &Path, achados: &mut Vec<PathBuf>) {
    let Ok(entradas) = fs::read_dir(dir) else {
        return;
    };
    for entrada in entradas.flatten() {
        let caminho = entrada.path();
        let nome = entrada.file_name().to_string_lossy().to_string();
        if nome.starts_with('.') || nome.starts_with('_') {
            continue;
        }
        if caminho.is_dir() {
            percorrer(&caminho, achados);
        } else if nome.to_ascii_lowercase().ends_with(".md") {
            achados.push(caminho);
        }
    }
}

fn json_linha<T: serde::Serialize>(valor: &T) -> Result<String, ErroImportar> {
    serde_json::to_string(valor)
        .map_err(|e| ErroImportar::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, e)))
}

/// Escreve a norma inteira (uma linha JSON por dispositivo) de forma atômica.
fn escrever(
    acervo: &Path,
    categoria: &str,
    id: &str,
    dispositivos: &[Dispositivo],
) -> Result<usize, ErroImportar> {
    let dir = acervo.join("jsonl").join(categoria);
    fs::create_dir_all(&dir)?;
    let alvo = dir.join(format!("{id}.jsonl"));
    let tmp = dir.join(format!("{id}.jsonl.tmp"));
    let mut arquivo = fs::File::create(&tmp)?;
    for dispositivo in dispositivos {
        arquivo.write_all(json_linha(dispositivo)?.as_bytes())?;
        arquivo.write_all(b"\n")?;
    }
    arquivo.flush()?;
    drop(arquivo);
    fs::rename(&tmp, &alvo)?;
    Ok(dispositivos.len())
}

fn ler_baseline(acervo: &Path) -> Baseline {
    fs::read_to_string(acervo.join("corpus-baseline.json"))
        .ok()
        .and_then(|texto| serde_json::from_str::<Baseline>(&texto).ok())
        .unwrap_or_default()
}

fn gravar_baseline(acervo: &Path, baseline: &Baseline) -> Result<(), ErroImportar> {
    let mut normas = serde_json::Map::new();
    for (id, quantidade) in &baseline.normas {
        normas.insert(id.clone(), serde_json::Value::from(*quantidade));
    }
    let corpo = serde_json::json!({ "normas": normas });
    let texto = serde_json::to_string_pretty(&corpo)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    let alvo = acervo.join("corpus-baseline.json");
    let tmp = acervo.join("corpus-baseline.json.tmp");
    fs::write(&tmp, texto)?;
    fs::rename(&tmp, &alvo)?;
    Ok(())
}

/// Grava um texto no acervo de forma atômica (tmp + rename).
fn gravar_texto(acervo: &Path, nome: &str, texto: &str) -> Result<(), ErroImportar> {
    let tmp = acervo.join(format!("{nome}.tmp"));
    fs::write(&tmp, texto)?;
    fs::rename(&tmp, acervo.join(nome))?;
    Ok(())
}

/// Commit antigo válido: de 7 a 40 caracteres hexadecimais.
fn commit_valido(texto: &str) -> bool {
    let texto = texto.trim();
    (7..=40).contains(&texto.len()) && texto.chars().all(|c| c.is_ascii_hexdigit())
}

/// Na importação completa, apaga o jsonl das normas do baseline (vindas do ctresb) que não
/// foram reescritas; arquivos do acervo que não estão no baseline nunca são tocados.
fn apagar_orfaos(
    acervo: &Path,
    baseline: &mut Baseline,
    escritos: &BTreeSet<String>,
) -> Result<(), ErroImportar> {
    let raiz = acervo.join("jsonl");
    let Ok(categorias) = fs::read_dir(&raiz) else {
        return Ok(());
    };
    for categoria in categorias.flatten() {
        let dir = categoria.path();
        if !dir.is_dir() {
            continue;
        }
        let Ok(arquivos) = fs::read_dir(&dir) else {
            continue;
        };
        for arquivo in arquivos.flatten() {
            let Some(nome) = arquivo.file_name().to_str().map(str::to_string) else {
                continue;
            };
            let Some(id) = nome.strip_suffix(".jsonl") else {
                continue;
            };
            // Só normas que vieram do ctresb (estão no baseline): o resto do acervo não é nosso.
            if escritos.contains(id) || !baseline.normas.contains_key(id) {
                continue;
            }
            fs::remove_file(arquivo.path())?;
            baseline.normas.remove(id);
        }
    }
    Ok(())
}

pub fn importar(clone: &Path, acervo: &Path, recortes: &[Recorte]) -> Result<Resumo, ErroImportar> {
    let mut resumo = Resumo::default();
    fs::create_dir_all(acervo.join("jsonl"))?;
    let arquivo_commit = "ctresb-commit.txt";
    let mut alterados: Option<BTreeSet<String>> = None;
    if eh_repo(clone) {
        let head = git(clone, &["rev-parse", "HEAD"])?;
        let antigo = fs::read_to_string(acervo.join(arquivo_commit)).unwrap_or_default();
        if commit_valido(&antigo) {
            let diff = git(
                clone,
                &[
                    "-c",
                    "core.quotepath=off",
                    "diff",
                    "--name-only",
                    "-z",
                    antigo.trim(),
                    "HEAD",
                ],
            );
            if let Ok(diff) = diff {
                alterados = Some(
                    diff.split('\0')
                        .map(|l| l.trim().replace('\\', "/"))
                        .filter(|l| l.ends_with(".md"))
                        .collect(),
                );
                resumo.incremental = true;
            }
        }
        resumo.commit = Some(head);
    }

    let mut achados: Vec<PathBuf> = Vec::new();
    percorrer(clone, &mut achados);
    achados.sort();
    let mut baseline = ler_baseline(acervo);
    let mut escritos: BTreeSet<String> = BTreeSet::new();
    for caminho in &achados {
        let Some(rel) = relativo(clone, caminho) else {
            continue;
        };
        let Some((categoria, id)) = destino(&rel, recortes) else {
            continue;
        };
        let mudou = alterados.as_ref().is_none_or(|s| s.contains(&rel));
        if !mudou && jsonl_existe(acervo, categoria, &id) {
            continue;
        }
        resumo.arquivos_lidos += 1;
        let Ok(texto) = fs::read_to_string(caminho) else {
            continue;
        };
        for (id_arquivo, dispositivos) in converter(&rel, &texto) {
            if dispositivos.is_empty() {
                continue;
            }
            let quantidade = escrever(acervo, categoria, &id_arquivo, &dispositivos)?;
            baseline.normas.insert(id_arquivo.clone(), quantidade);
            escritos.insert(id_arquivo);
            resumo.normas_escritas += 1;
            resumo.dispositivos += quantidade;
        }
    }
    if !resumo.incremental {
        apagar_orfaos(acervo, &mut baseline, &escritos)?;
    }
    baseline.normas.retain(|id, _| escritos.contains(id));
    gravar_baseline(acervo, &baseline)?;
    if let Some(head) = resumo.commit.clone() {
        gravar_texto(acervo, arquivo_commit, &format!("{head}\n"))?;
    }
    Ok(resumo)
}

fn jsonl_existe(acervo: &Path, categoria: &str, id: &str) -> bool {
    acervo
        .join("jsonl")
        .join(categoria)
        .join(format!("{id}.jsonl"))
        .exists()
}

#[cfg(test)]
mod testes {
    use super::*;
    use tempfile::TempDir;

    const CONSTITUICAO: &str = "# Constituição Federal

**Art. 5º** Todos são iguais perante a lei.
";
    const CDC: &str = "---
titulo: \"Lei nº 8.078\"
revogada: false
versao_texto: \"compilada (texto vigente)\"
---
# Lei nº 8.078

**Art. 1º** O presente código estabelece normas.

**Art. 2º** Consumidor é toda pessoa.
";

    fn montar_clone(raiz: &Path) -> PathBuf {
        let clone = raiz.join("clone");
        fs::create_dir_all(clone.join("federal/leis-ordinarias/1990")).expect("cria pastas");
        fs::write(clone.join("constituicao.md"), CONSTITUICAO).expect("escreve constituição");
        fs::write(
            clone.join("federal/leis-ordinarias/1990/lei-8078-1990-09-11.md"),
            CDC,
        )
        .expect("escreve cdc");
        clone
    }

    fn jsonls(dir: &Path, saida: &mut Vec<(String, usize)>) {
        if let Ok(entradas) = fs::read_dir(dir) {
            for entrada in entradas.flatten() {
                let caminho = entrada.path();
                if caminho.is_dir() {
                    jsonls(&caminho, saida);
                } else if caminho.extension().map(|e| e == "jsonl").unwrap_or(false) {
                    let linhas = fs::read_to_string(&caminho)
                        .expect("lê jsonl")
                        .lines()
                        .filter(|l| !l.trim().is_empty())
                        .count();
                    saida.push((
                        caminho
                            .file_name()
                            .expect("nome")
                            .to_string_lossy()
                            .to_string(),
                        linhas,
                    ));
                }
            }
        }
    }

    #[test]
    fn importa_clone_falso() {
        let raiz = TempDir::new().expect("tmp");
        let acervo = raiz.path().join("acervo");
        let resumo = importar(
            &montar_clone(raiz.path()),
            &acervo,
            &[Recorte::Constituicao, Recorte::Codigos],
        )
        .expect("importa");
        assert_eq!(resumo.arquivos_lidos, 2);
        assert!(resumo.dispositivos >= 2, "artigos extraídos");
        let mut arquivos = Vec::new();
        jsonls(&acervo.join("jsonl"), &mut arquivos);
        assert_eq!(arquivos.len(), 2, "um jsonl por norma");
        assert_eq!(
            arquivos.iter().map(|(_, n)| n).sum::<usize>(),
            resumo.dispositivos
        );
        assert!(
            !acervo
                .join("jsonl")
                .join("constituicao")
                .join("x.jsonl.tmp")
                .exists(),
            "sem.tmp órfão"
        );
        let baseline: Baseline = serde_json::from_str(
            &fs::read_to_string(acervo.join("corpus-baseline.json")).expect("baseline"),
        )
        .expect("lê baseline");
        assert_eq!(baseline.normas.len(), 2);
        assert_eq!(baseline.normas.values().sum::<usize>(), resumo.dispositivos);
    }

    #[test]
    fn orfaos_so_do_ctresb() {
        let raiz = TempDir::new().expect("tmp");
        let acervo = raiz.path().join("acervo");
        let sumulas = acervo.join("jsonl/sumulas/stj-sumulas-anotadas.jsonl");
        let velha = acervo.join("jsonl/federal/lei-velha.jsonl");
        fs::create_dir_all(sumulas.parent().unwrap()).expect("cria sumulas");
        fs::create_dir_all(velha.parent().unwrap()).expect("cria federal");
        fs::write(&sumulas, "{\"id\":\"anotada\"}\n").expect("órfão alheio");
        fs::write(&velha, "{\"id\":\"velha\"}\n").expect("órfão do ctresb");
        fs::write(
            acervo.join("corpus-baseline.json"),
            "{\"normas\":{\"lei-velha\":3}}",
        )
        .expect("baseline");
        importar(
            &montar_clone(raiz.path()),
            &acervo,
            &[Recorte::Constituicao, Recorte::Codigos],
        )
        .expect("importa");
        assert!(sumulas.exists(), "órfão fora do recorte sobrevive");
        assert!(!velha.exists(), "órfão do recorte é apagado");
        let texto = fs::read_to_string(acervo.join("corpus-baseline.json")).expect("baseline");
        let baseline: Baseline = serde_json::from_str(&texto).expect("lê baseline");
        assert!(
            !baseline.normas.contains_key("lei-velha"),
            "baseline sem o órfão apagado"
        );
    }

    #[test]
    fn sem_git_e_importacao_completa() {
        let raiz = TempDir::new().expect("tmp");
        let acervo = raiz.path().join("acervo");
        let resumo = importar(
            &montar_clone(raiz.path()),
            &acervo,
            &[Recorte::Constituicao, Recorte::Codigos],
        )
        .expect("importa");
        assert!(!resumo.incremental, "clone sem git não é incremental");
        assert_eq!(resumo.commit, None);
        assert_eq!(resumo.normas_escritas, 2);
        assert!(
            !acervo.join("ctresb-commit.txt").exists(),
            "sem commit não grava ponteiro"
        );
    }
}
