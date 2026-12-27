use sha2::{Digest, Sha256};
use std::ffi::OsStr;
use std::fs::File;
use std::io::Read;
use std::path::Path;

/// Um fato que uma resposta ou recibo pode citar (saída de ferramenta, trecho de arquivo, resultado de teste).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Fato {
    pub tipo: String,
    pub conteudo: serde_json::Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub certeza: Option<crate::certeza::Certeza>,
}

/// "fato:" + sha256 hex do JCS de {"tipo":..,"conteudo":..}. Mesmo fato em outra ordem de chaves = mesmo digest.
pub fn digest(f: &Fato) -> String {
    let mut valor = serde_json::json!({
        "tipo": f.tipo,
        "conteudo": f.conteudo,
    });
    // Só entra quando existe: digests antigos (sem certeza) não mudam.
    if let Some(c) = &f.certeza {
        valor["certeza"] = serde_json::to_value(c).unwrap_or(serde_json::Value::Null);
    }

    use sha2::{Digest, Sha256};
    let canonico = crate::canonico::jcs(&valor);
    format!("fato:{}", hex::encode(Sha256::digest(canonico.as_bytes())))
}

/// Acha as citações `[fato:<64 hex>]` num texto, na ordem, sem repetir.
pub fn citacoes(texto: &str) -> Vec<String> {
    let mut resultado = Vec::new();
    let mut resto = texto;
    while let Some(inicio) = resto.find("[fato:") {
        let depois = &resto[inicio + 6..];
        if depois.len() >= 65 && depois.as_bytes()[64] == b']' {
            let hex_str = &depois[..64];
            if hex_str.chars().all(|c| c.is_ascii_hexdigit()) {
                let completa = format!("[fato:{}]", hex_str);
                if !resultado.contains(&completa) {
                    resultado.push(completa);
                }
            }
        }
        resto = &resto[inicio + 6..];
    }
    resultado
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProblemaCitacao {
    Desconhecida(String),
    SemCitacao,
}

/// Confere um texto contra os fatos conhecidos: cada citação precisa existir; texto sem
/// nenhuma citação dá SemCitacao só se `exigir` for true.
pub fn conferir(texto: &str, fatos: &[Fato], exigir: bool) -> Vec<ProblemaCitacao> {
    let citas = citacoes(texto);
    if citas.is_empty() {
        if exigir {
            return vec![ProblemaCitacao::SemCitacao];
        } else {
            return Vec::new();
        }
    }

    let digests_validos: Vec<String> = fatos.iter().map(digest).collect();
    let mut problemas = Vec::new();

    for c in citas {
        let d = c.trim_start_matches('[').trim_end_matches(']').to_string();
        if !digests_validos.contains(&d) {
            problemas.push(ProblemaCitacao::Desconhecida(c));
        }
    }

    problemas
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Binario {
    pub programa: String,
    pub caminho: String,
    pub sha256: String,
    pub bytes: u64,
}

/// Resolve `programa` como o shell faria: com '/' usa o caminho (relativo a `pasta`);
/// sem '/', procura em cada pasta de `path` (texto no formato de PATH, separador ':' no
/// Unix e ';' no Windows; use std::env::split_paths) o primeiro arquivo que existe. Segue
/// links simbólicos (std::fs::canonicalize) e calcula o sha256 lendo em blocos de 64 KiB.
pub fn identificar(programa: &str, path: &OsStr, pasta: &Path) -> std::io::Result<Binario> {
    let nao_achou = || std::io::Error::new(std::io::ErrorKind::NotFound, "programa nao encontrado");
    let caminho_resolvido = if programa.contains('/') || programa.contains('\\') {
        executavel(&pasta.join(programa)).ok_or_else(nao_achou)?
    } else {
        std::env::split_paths(path)
            // PATH vazio ou com entrada vazia não quer dizer "pasta atual" aqui.
            .filter(|d| !d.as_os_str().is_empty())
            .find_map(|d| executavel(&d.join(programa)))
            .ok_or_else(nao_achou)?
    };

    // Abre uma vez e tira tamanho e conteúdo do mesmo descritor (revisão Opus: sem trocar o
    // arquivo entre o metadata e a leitura).
    let canonico = std::fs::canonicalize(&caminho_resolvido)?;
    let mut arquivo = File::open(&canonico)?;
    let bytes = arquivo.metadata()?.len();
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 65536];
    loop {
        let lidos = arquivo.read(&mut buffer)?;
        if lidos == 0 {
            break;
        }
        hasher.update(&buffer[..lidos]);
    }
    let hash_hex = hex::encode(hasher.finalize());

    Ok(Binario {
        programa: programa.to_string(),
        caminho: canonico.to_string_lossy().into_owned(),
        sha256: hash_hex,
        bytes,
    })
}

/// O candidato, se for arquivo executável (como o shell exige). No Windows tenta também as
/// extensões de programa quando o nome não tem nenhuma.
fn executavel(p: &Path) -> Option<std::path::PathBuf> {
    fn e_programa(p: &Path) -> bool {
        let Ok(m) = std::fs::metadata(p) else {
            return false;
        };
        if !m.is_file() {
            return false;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            m.permissions().mode() & 0o111 != 0
        }
        #[cfg(not(unix))]
        {
            true
        }
    }
    if e_programa(p) {
        return Some(p.to_path_buf());
    }
    #[cfg(windows)]
    if p.extension().is_none() {
        for ext in ["exe", "com", "cmd", "bat"] {
            let c = p.with_extension(ext);
            if e_programa(&c) {
                return Some(c);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn test_digest_estavel_e_diferente() {
        let f1 = Fato {
            tipo: "saida".to_string(),
            conteudo: serde_json::json!({"b": 2, "a": 1}),
            certeza: None,
        };
        let f2 = Fato {
            tipo: "saida".to_string(),
            conteudo: serde_json::json!({"a": 1, "b": 2}),
            certeza: None,
        };

        assert_eq!(digest(&f1), digest(&f2));

        let f3 = Fato {
            tipo: "saida".to_string(),
            conteudo: serde_json::json!({"a": 999}),
            certeza: None,
        };

        assert_ne!(digest(&f1), digest(&f3));
    }

    #[test]
    fn test_citacoes_acha_validas_ignora_malformada() {
        let texto = "veja [fato:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa] e tambem [fato:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb] mas ignore [fato:xyz]";
        let res = citacoes(texto);
        assert_eq!(res.len(), 2);
        assert_eq!(
            res[0],
            "[fato:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa]"
        );
        assert_eq!(
            res[1],
            "[fato:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb]"
        );
    }

    #[test]
    fn test_conferir_desconhecida() {
        let f = Fato {
            tipo: "teste".to_string(),
            conteudo: serde_json::json!(1),
            certeza: None,
        };

        let d = digest(&f);
        let texto_correto = format!("erro [fato:{}]", d.trim_start_matches("fato:"));
        let problemas = conferir(&texto_correto, &[], false);
        assert_eq!(problemas.len(), 1);
        assert!(matches!(problemas[0], ProblemaCitacao::Desconhecida(_)));
    }

    #[test]
    fn test_identificar_por_path() {
        let nome_unico = format!("zylos_teste_bin_{}.txt", std::process::id());
        let tmp = std::env::temp_dir();
        let arquivo_tmp = tmp.join(&nome_unico);

        {
            let mut f = File::create(&arquivo_tmp).unwrap();
            f.write_all(b"conteudo de teste").unwrap();
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            // Sem o bit de execução o shell não roda; o identificar também recusa.
            let p = std::env::join_paths(vec![&tmp]).unwrap();
            assert!(identificar(&nome_unico, &p, &tmp).is_err());
            std::fs::set_permissions(&arquivo_tmp, std::fs::Permissions::from_mode(0o755)).unwrap();
        }

        let path_env = std::env::join_paths(vec![&tmp]).unwrap();
        let bin = identificar(&nome_unico, &path_env, &tmp).unwrap();

        let mut hasher = Sha256::new();
        hasher.update(b"conteudo de teste");
        let esperado = hex::encode(hasher.finalize());

        assert_eq!(bin.sha256, esperado);
        assert_eq!(bin.bytes, 17);

        std::fs::remove_file(&arquivo_tmp).unwrap();
    }

    #[test]
    fn diretorio_com_o_nome_nao_conta() {
        let tmp = std::env::temp_dir().join(format!("zylos_dir_{}", std::process::id()));
        std::fs::create_dir_all(tmp.join("prog")).unwrap();
        let p = std::env::join_paths(vec![&tmp]).unwrap();
        assert!(identificar("prog", &p, &tmp).is_err());
        std::fs::remove_dir_all(&tmp).unwrap();
    }

    #[test]
    fn digest_sem_certeza_e_igual_ao_calculo_antigo() {
        let f = Fato {
            tipo: "saida".to_string(),
            conteudo: serde_json::json!({"a": 1}),
            certeza: None,
        };
        let valor = serde_json::json!({
            "tipo": f.tipo,
            "conteudo": f.conteudo,
        });
        let esperado = format!(
            "fato:{}",
            hex::encode(Sha256::digest(crate::canonico::jcs(&valor).as_bytes()))
        );
        assert_eq!(digest(&f), esperado);
    }

    #[test]
    fn digest_com_certeza_muda_e_diferencia() {
        let base = Fato {
            tipo: "saida".to_string(),
            conteudo: serde_json::json!({"a": 1}),
            certeza: None,
        };
        let com = Fato {
            certeza: Some(crate::certeza::Certeza {
                confianca: crate::certeza::Confianca::Observado,
                autoridade: crate::certeza::Autoridade::ObservacaoAoVivo,
                limitacoes: vec![],
                cobertura: crate::certeza::Cobertura::Completa,
            }),
            ..base.clone()
        };
        assert_ne!(digest(&base), digest(&com));
    }

    #[test]
    fn test_identificar_inexistente_not_found() {
        let tmp = std::env::temp_dir();
        let path_env = OsStr::new("");
        let err = identificar("programa_que_nao_existe_xyz", path_env, &tmp).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::NotFound);
    }
}
