use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

const MAX_ARQUIVOS: usize = 20_000;

/// Fotografia de uma pasta: caminho relativo (com '/') -> (sha256 hex, bytes).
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
    nome == ".git" || nome == "target" || nome == "node_modules"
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

        // Não segue links simbólicos
        if tipo.is_symlink() {
            continue;
        }

        let nome = entrada.file_name();
        let nome_str = nome.to_string_lossy();

        if tipo.is_dir() {
            if !deve_ignorar(&nome_str) {
                coletar(base, &entrada.path(), mapa, cortada)?;
            }
        } else if tipo.is_file() {
            if let Ok(relativo) = entrada.path().strip_prefix(base) {
                let chave = relativo
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy().into_owned())
                    .collect::<Vec<_>>()
                    .join("/");

                let meta = match fs::metadata(entrada.path()) {
                    Ok(m) => m,
                    Err(_) => continue,
                };
                let tamanho = meta.len();

                let conteudo = match fs::read(entrada.path()) {
                    Ok(c) => c,
                    Err(_) => continue,
                };

                let mut hasher = Sha256::new();
                hasher.update(&conteudo);
                let hash = hex::encode(hasher.finalize());

                mapa.insert(chave, (hash, tamanho));
            }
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
    let mut mudancas = Mudancas::default();

    for (caminho, _) in &depois.arquivos {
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

fn normalizar_caminho(c: &str) -> String {
    let mut s = c.replace('\\', "/");
    while s.starts_with("./") {
        s = s[2..].to_string();
    }
    if s == "." {
        return String::new();
    }
    s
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

    let confere = nao_relatados.is_empty()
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
        p.push(format!("zylos_auditoria_teste_{}_{}", nome, std::process::id()));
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
    fn test_git_ignorado() {
        let dir = pasta_teste("git_ignorado");

        fs::create_dir_all(dir.join(".git")).unwrap();
        let mut fg = fs::File::create(dir.join(".git/config")).unwrap();
        fg.write_all(b"gitconfig").unwrap();
        let mut fa = fs::File::create(dir.join("a.txt")).unwrap();
        fa.write_all(b"aaa").unwrap();

        let foto = fotografar(&dir).unwrap();

        assert!(foto.arquivos.contains_key("a.txt"));
        assert!(!foto.arquivos.contains_key(".git/config"));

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
        assert!(auditoria.relatados_sem_mudanca.contains(&"c.txt".to_string()));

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
}
