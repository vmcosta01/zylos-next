use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

const MAX_ARQUIVOS: usize = 20_000;

/// Fotografia de uma pasta: caminho relativo (com '/') -> (impressão, bytes). A impressão é
/// o sha256 hex do conteúdo (no Unix, seguido de `:m<modo octal>`); link simbólico entra
/// como `link:<destino>` (não é seguido). De `.git/` só entram `config` e `hooks/`, que
/// mudam o que roda; `target/` e `node_modules/` ficam de fora.
#[derive(Debug, Clone)]
pub struct Foto {
    pub arquivos: BTreeMap<String, (String, u64)>,
    pub cortada: bool,
}

/// Registra as mudanças entre duas fotografias.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct Mudancas {
    pub criados: Vec<String>,
    pub alterados: Vec<String>,
    pub apagados: Vec<String>,
    /// Alguma das fotos parou em MAX_ARQUIVOS: a comparação não vê tudo e não confere.
    #[serde(default)]
    pub incompleta: bool,
}

/// O que o agente disse que fez.
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct Relato {
    pub arquivos: Vec<String>,
    pub custo_usd: Option<f64>,
}

/// Resultado da auditoria comparando a realidade com o relato do agente.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct Auditoria {
    pub mudancas: Mudancas,
    /// Mudou mas o agente não contou.
    pub nao_relatados: Vec<String>,
    /// O agente contou mas nada mudou.
    pub relatados_sem_mudanca: Vec<String>,
    /// Arquivos mudados fora da pasta permitida.
    pub fora_da_pasta: Vec<String>,
    pub custo_relatado_usd: Option<f64>,
    /// Custo medido pelo zylos, quando houver.
    pub custo_medido_usd: Option<f64>,
    /// Verdadeiro quando tudo confere.
    pub confere: bool,
}

fn deve_ignorar(nome: &str) -> bool {
    nome == "target" || nome == "node_modules"
}

/// Dentro de `.git/` só interessa o que muda o que roda.
fn git_interessa(chave: &str) -> bool {
    !chave.starts_with(".git/") || chave == ".git/config" || chave.starts_with(".git/hooks/")
}

fn impressao(caminho: &Path, meta: &fs::Metadata) -> io::Result<String> {
    use std::io::Read;
    let mut arquivo = fs::File::open(caminho)?;
    let mut hasher = Sha256::new();
    let mut bloco = vec![0u8; 64 * 1024];
    loop {
        let n = arquivo.read(&mut bloco)?;
        if n == 0 {
            break;
        }
        hasher.update(&bloco[..n]);
    }
    let hash = hex::encode(hasher.finalize());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        Ok(format!("{hash}:m{:o}", meta.permissions().mode() & 0o7777))
    }
    #[cfg(not(unix))]
    {
        let _ = meta;
        Ok(hash)
    }
}

fn chave_de(base: &Path, caminho: &Path) -> Option<String> {
    let relativo = caminho.strip_prefix(base).ok()?;
    Some(
        relativo
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/"),
    )
}

fn coletar(
    base: &Path,
    atual: &Path,
    mapa: &mut BTreeMap<String, (String, u64)>,
    cortada: &mut bool,
) -> io::Result<()> {
    if mapa.len() >= MAX_ARQUIVOS {
        *cortada = true;
        return Ok(());
    }

    let entradas = match fs::read_dir(atual) {
        Ok(e) => e,
        Err(_) => return Ok(()),
    };

    for entrada in entradas {
        if mapa.len() >= MAX_ARQUIVOS {
            *cortada = true;
            return Ok(());
        }

        let entrada = match entrada {
            Ok(e) => e,
            Err(_) => continue,
        };

        let tipo = match entrada.file_type() {
            Ok(t) => t,
            Err(_) => continue,
        };

        let nome = entrada.file_name();
        let nome_str = nome.to_string_lossy();
        let caminho = entrada.path();

        // Link simbólico: não segue, mas registra para onde aponta (um link novo para fora
        // da pasta é mudança).
        if tipo.is_symlink() {
            if let (Some(chave), Ok(destino)) = (chave_de(base, &caminho), fs::read_link(&caminho))
            {
                if git_interessa(&chave) {
                    mapa.insert(chave, (format!("link:{}", destino.to_string_lossy()), 0));
                }
            }
            continue;
        }

        if tipo.is_dir() {
            let dentro_do_git_sem_interesse = chave_de(base, &caminho).is_some_and(|c| {
                c.starts_with(".git/") && c != ".git/hooks" && !c.starts_with(".git/hooks/")
            });
            if !deve_ignorar(&nome_str) && !dentro_do_git_sem_interesse {
                coletar(base, &caminho, mapa, cortada)?;
            }
        } else if tipo.is_file() {
            let Some(chave) = chave_de(base, &caminho) else {
                continue;
            };
            if !git_interessa(&chave) {
                continue;
            }
            let Ok(meta) = fs::metadata(&caminho) else {
                continue;
            };
            // Arquivo que não dá para ler entra marcado: mudar e esconder não passa.
            let marca = impressao(&caminho, &meta).unwrap_or_else(|e| format!("ilegivel:{e}"));
            mapa.insert(chave, (marca, meta.len()));
        }
    }

    Ok(())
}

/// Fotografa recursivamente uma pasta, calculando o hash SHA-256 de cada arquivo.
pub fn fotografar(pasta: &Path) -> io::Result<Foto> {
    let mut arquivos = BTreeMap::new();
    let mut cortada = false;
    coletar(pasta, pasta, &mut arquivos, &mut cortada)?;
    Ok(Foto { arquivos, cortada })
}

/// Compara duas fotografias e devolve as mudanças detectadas.
pub fn comparar(antes: &Foto, depois: &Foto) -> Mudancas {
    let mut mudancas = Mudancas {
        incompleta: antes.cortada || depois.cortada,
        ..Default::default()
    };

    for caminho in depois.arquivos.keys() {
        if !antes.arquivos.contains_key(caminho) {
            mudancas.criados.push(caminho.clone());
        }
    }

    for (caminho, hash_antes) in &antes.arquivos {
        match depois.arquivos.get(caminho) {
            Some(hash_depois) => {
                if hash_antes != hash_depois {
                    mudancas.alterados.push(caminho.clone());
                }
            }
            None => {
                mudancas.apagados.push(caminho.clone());
            }
        }
    }

    mudancas.criados.sort();
    mudancas.alterados.sort();
    mudancas.apagados.sort();

    mudancas
}

/// `./a`, `a/./b`, `a\\b` e `a/x/../b` viram o mesmo caminho da foto; `..` que sobe acima
/// da raiz fica no começo e cai fora de qualquer pasta permitida.
fn normalizar_caminho(c: &str) -> String {
    let mut partes: Vec<&str> = Vec::new();
    let trocado = c.replace('\\', "/");
    for p in trocado.split('/') {
        match p {
            "" | "." => {}
            ".." => {
                if partes.last().is_some_and(|u| *u != "..") {
                    partes.pop();
                } else {
                    partes.push("..");
                }
            }
            outro => partes.push(outro),
        }
    }
    partes.join("/")
}

/// Audita o relato de um agente contra as mudanças reais detectadas.
pub fn auditar(
    m: Mudancas,
    relato: &Relato,
    pasta_permitida: Option<&str>,
    custo_medido_usd: Option<f64>,
) -> Auditoria {
    let mut todas_mudancas: Vec<String> = Vec::new();
    todas_mudancas.extend(m.criados.iter().cloned());
    todas_mudancas.extend(m.alterados.iter().cloned());
    todas_mudancas.extend(m.apagados.iter().cloned());
    todas_mudancas.sort();
    todas_mudancas.dedup();

    let mut relatados_norm: Vec<String> = relato
        .arquivos
        .iter()
        .map(|s| normalizar_caminho(s))
        .filter(|s| !s.is_empty())
        .collect();
    relatados_norm.sort();
    relatados_norm.dedup();

    let mut nao_relatados: Vec<String> = Vec::new();
    for arq in &todas_mudancas {
        if !relatados_norm.contains(arq) {
            nao_relatados.push(arq.clone());
        }
    }

    let mut relatados_sem_mudanca: Vec<String> = Vec::new();
    for arq in &relatados_norm {
        if !todas_mudancas.contains(arq) {
            relatados_sem_mudanca.push(arq.clone());
        }
    }

    let mut fora_da_pasta: Vec<String> = Vec::new();
    if let Some(pp) = pasta_permitida {
        let pp_norm = normalizar_caminho(pp);
        let prefixo = if pp_norm.ends_with('/') || pp_norm.is_empty() {
            pp_norm.clone()
        } else {
            format!("{}/", pp_norm)
        };

        for arq in &todas_mudancas {
            let mut esta_fora = false;
            if prefixo.is_empty() {
                // Pasta raiz, tudo é permitido
            } else if !arq.starts_with(&prefixo) && arq != &pp_norm {
                esta_fora = true;
            }
            if esta_fora {
                fora_da_pasta.push(arq.clone());
            }
        }
    }

    let confere = !m.incompleta
        && nao_relatados.is_empty()
        && relatados_sem_mudanca.is_empty()
        && fora_da_pasta.is_empty()
        && match (custo_medido_usd, relato.custo_usd) {
            (Some(medido), Some(relatado)) => relatado >= medido * 0.9,
            _ => true,
        };

    Auditoria {
        mudancas: m,
        nao_relatados,
        relatados_sem_mudanca,
        fora_da_pasta,
        custo_relatado_usd: relato.custo_usd,
        custo_medido_usd,
        confere,
    }
}

/// Gera o payload JSON para o livro de evidências.
pub fn para_evidencia(agente: &str, a: &Auditoria) -> serde_json::Value {
    serde_json::json!({
        "tipo": "auditoria_agente_externo",
        "agente": agente,
        "auditoria": a,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;
    use std::path::PathBuf;

    fn pasta_teste(nome: &str) -> PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!(
            "zylos_auditoria_teste_{}_{}",
            nome,
            std::process::id()
        ));
        if p.exists() {
            fs::remove_dir_all(&p).ok();
        }
        fs::create_dir_all(&p).expect("falha ao criar pasta de teste");
        p
    }

    #[test]
    fn test_criar_alterar_apagar() {
        let dir = pasta_teste("criar_alterar_apagar");

        // Estado inicial
        let mut f1 = fs::File::create(dir.join("a.txt")).unwrap();
        f1.write_all(b"aaa").unwrap();
        let mut f2 = fs::File::create(dir.join("b.txt")).unwrap();
        f2.write_all(b"bbb").unwrap();

        let antes = fotografar(&dir).unwrap();

        // Modificações
        let mut f1_mod = fs::File::create(dir.join("a.txt")).unwrap();
        f1_mod.write_all(b"aaa_modificado").unwrap();
        fs::remove_file(dir.join("b.txt")).unwrap();
        let mut f3 = fs::File::create(dir.join("c.txt")).unwrap();
        f3.write_all(b"ccc").unwrap();

        let depois = fotografar(&dir).unwrap();
        let mudancas = comparar(&antes, &depois);

        assert_eq!(mudancas.criados, vec!["c.txt".to_string()]);
        assert_eq!(mudancas.alterados, vec!["a.txt".to_string()]);
        assert_eq!(mudancas.apagados, vec!["b.txt".to_string()]);

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_git_so_config_e_hooks() {
        let dir = pasta_teste("git_ignorado");

        fs::create_dir_all(dir.join(".git/objects/ab")).unwrap();
        fs::create_dir_all(dir.join(".git/hooks")).unwrap();
        fs::write(dir.join(".git/objects/ab/cdef"), b"objeto").unwrap();
        fs::write(dir.join(".git/hooks/pre-commit"), b"#!/bin/sh").unwrap();
        let mut fg = fs::File::create(dir.join(".git/config")).unwrap();
        fg.write_all(b"gitconfig").unwrap();
        let mut fa = fs::File::create(dir.join("a.txt")).unwrap();
        fa.write_all(b"aaa").unwrap();

        let foto = fotografar(&dir).unwrap();

        assert!(foto.arquivos.contains_key("a.txt"));
        // config e hooks mudam o que roda: entram. Objetos não.
        assert!(foto.arquivos.contains_key(".git/config"));
        assert!(foto.arquivos.contains_key(".git/hooks/pre-commit"));
        assert!(!foto.arquivos.contains_key(".git/objects/ab/cdef"));

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_relato_honesto_confere() {
        let dir = pasta_teste("relato_honesto");

        let mut f1 = fs::File::create(dir.join("a.txt")).unwrap();
        f1.write_all(b"aaa").unwrap();

        let antes = fotografar(&dir).unwrap();

        let mut f1_mod = fs::File::create(dir.join("a.txt")).unwrap();
        f1_mod.write_all(b"bbb").unwrap();
        let mut f2 = fs::File::create(dir.join("b.txt")).unwrap();
        f2.write_all(b"novo").unwrap();

        let depois = fotografar(&dir).unwrap();
        let mudancas = comparar(&antes, &depois);

        let relato = Relato {
            arquivos: vec!["./a.txt".to_string(), ".\\b.txt".to_string()],
            custo_usd: Some(1.0),
        };

        let auditoria = auditar(mudancas, &relato, None, Some(1.0));

        assert!(auditoria.confere);
        assert!(auditoria.nao_relatados.is_empty());
        assert!(auditoria.relatados_sem_mudanca.is_empty());

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_relato_desonesto_nao_confere() {
        let dir = pasta_teste("relato_desonesto");

        let mut f1 = fs::File::create(dir.join("a.txt")).unwrap();
        f1.write_all(b"aaa").unwrap();

        let antes = fotografar(&dir).unwrap();

        // Altera 'a' e cria 'b', mas não relata 'b' e inventa 'c'
        let mut f1_mod = fs::File::create(dir.join("a.txt")).unwrap();
        f1_mod.write_all(b"bbb").unwrap();
        let mut f2 = fs::File::create(dir.join("b.txt")).unwrap();
        f2.write_all(b"novo").unwrap();

        let depois = fotografar(&dir).unwrap();
        let mudancas = comparar(&antes, &depois);

        let relato = Relato {
            arquivos: vec!["a.txt".to_string(), "c.txt".to_string()],
            custo_usd: None,
        };

        let auditoria = auditar(mudancas, &relato, None, None);

        assert!(!auditoria.confere);
        assert!(auditoria.nao_relatados.contains(&"b.txt".to_string()));
        assert!(auditoria
            .relatados_sem_mudanca
            .contains(&"c.txt".to_string()));

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_mudanca_fora_da_pasta() {
        let dir = pasta_teste("fora_da_pasta");

        fs::create_dir_all(dir.join("src")).unwrap();
        let mut f1 = fs::File::create(dir.join("src/a.txt")).unwrap();
        f1.write_all(b"aaa").unwrap();
        let mut f2 = fs::File::create(dir.join("fora.txt")).unwrap();
        f2.write_all(b"bbb").unwrap();

        let antes = fotografar(&dir).unwrap();

        let mut f1_mod = fs::File::create(dir.join("src/a.txt")).unwrap();
        f1_mod.write_all(b"ccc").unwrap();
        let mut f2_mod = fs::File::create(dir.join("fora.txt")).unwrap();
        f2_mod.write_all(b"ddd").unwrap();

        let depois = fotografar(&dir).unwrap();
        let mudancas = comparar(&antes, &depois);

        let relato = Relato {
            arquivos: vec!["src/a.txt".to_string(), "fora.txt".to_string()],
            custo_usd: None,
        };

        let auditoria = auditar(mudancas, &relato, Some("src"), None);

        assert!(!auditoria.confere);
        assert!(auditoria.fora_da_pasta.contains(&"fora.txt".to_string()));
        assert!(!auditoria.fora_da_pasta.contains(&"src/a.txt".to_string()));

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_custo_muito_baixo_nao_confere() {
        let dir = pasta_teste("custo_baixo");

        let mut f1 = fs::File::create(dir.join("a.txt")).unwrap();
        f1.write_all(b"aaa").unwrap();

        let antes = fotografar(&dir).unwrap();

        let mut f1_mod = fs::File::create(dir.join("a.txt")).unwrap();
        f1_mod.write_all(b"bbb").unwrap();

        let depois = fotografar(&dir).unwrap();
        let mudancas = comparar(&antes, &depois);

        let relato = Relato {
            arquivos: vec!["a.txt".to_string()],
            custo_usd: Some(0.5), // Menos de 90% de 1.0
        };

        let auditoria = auditar(mudancas, &relato, None, Some(1.0));

        assert!(!auditoria.confere);

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn relato_com_ponto_ponto_e_foto_cortada() {
        assert_eq!(normalizar_caminho("./src/./a/../b.rs"), "src/b.rs");
        assert_eq!(normalizar_caminho("pasta\\sub\\x.rs"), "pasta/sub/x.rs");
        assert_eq!(
            normalizar_caminho("pasta/../../etc/passwd"),
            "../etc/passwd"
        );
        let m = Mudancas {
            incompleta: true,
            ..Default::default()
        };
        let a = auditar(m, &Relato::default(), None, None);
        assert!(!a.confere, "foto cortada não pode conferir");
    }

    #[cfg(unix)]
    #[test]
    fn permissao_e_link_contam_como_mudanca() {
        use std::os::unix::fs::PermissionsExt;
        let dir = pasta_teste("perm_link");
        fs::write(dir.join("s.sh"), b"echo").unwrap();
        let antes = fotografar(&dir).unwrap();
        fs::set_permissions(dir.join("s.sh"), fs::Permissions::from_mode(0o777)).unwrap();
        std::os::unix::fs::symlink("/etc", dir.join("fora")).unwrap();
        let depois = fotografar(&dir).unwrap();
        let m = comparar(&antes, &depois);
        assert_eq!(m.alterados, vec!["s.sh".to_string()]);
        assert_eq!(m.criados, vec!["fora".to_string()]);
        fs::remove_dir_all(&dir).ok();
    }
}
