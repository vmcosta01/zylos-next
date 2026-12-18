use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

/// Um bloco de troca: trecho `antes` vira trecho `depois` num arquivo.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Bloco {
    /// Caminho relativo do arquivo dentro da raiz.
    pub arquivo: String,
    /// Trecho a procurar; vazio significa arquivo novo.
    pub antes: String,
    /// Trecho que substitui o `antes`.
    pub depois: String,
}

/// Lê blocos de um texto JSONL; linhas vazias e cercas ``` são ignoradas.
/// O erro indica o número da linha problemática.
pub fn ler_jsonl(texto: &str) -> Result<Vec<Bloco>, String> {
    let mut blocos = Vec::new();
    for (i, linha) in texto.lines().enumerate() {
        let n = i + 1;
        let linha = linha.trim();
        if linha.is_empty() || linha.starts_with("```") {
            continue;
        }
        let bloco: Bloco =
            serde_json::from_str(linha).map_err(|e| format!("linha {n}: bloco inválido ({e})"))?;
        blocos.push(bloco);
    }
    Ok(blocos)
}

/// Devolve os arquivos tocados, únicos e em ordem.
pub fn tocados(blocos: &[Bloco]) -> Vec<String> {
    blocos
        .iter()
        .map(|b| b.arquivo.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// Recusa caminhos que fogem da raiz ou usam separador do Windows.
fn caminho_valido(arquivo: &str) -> Result<(), String> {
    if arquivo.is_empty() {
        return Err("caminho vazio não permitido".to_string());
    }
    if arquivo.split('/').any(|p| p.is_empty()) {
        return Err(format!(
            "caminho com componente vazio não permitido: {arquivo}"
        ));
    }
    if arquivo.starts_with('/') || Path::new(arquivo).is_absolute() {
        return Err(format!("caminho absoluto não permitido: {arquivo}"));
    }
    if arquivo.contains('\\') {
        return Err(format!(
            "caminho com barra invertida não permitido: {arquivo}"
        ));
    }
    if arquivo.split('/').any(|p| p == "..") {
        return Err(format!("caminho com '..' não permitido: {arquivo}"));
    }
    Ok(())
}

/// Prepara o novo conteúdo em memória a partir do estado atual conhecido.
/// `atual` `None` significa que o arquivo não existe; nesse caso `antes`
/// tem de ser vazio. `antes` não vazio tem de aparecer exatamente uma vez.
/// Se o arquivo usa LF, normaliza `antes`/`depois` para LF; se usa CRLF,
/// converte as quebras para `\r\n`.
fn conteudo_pos_bloco(arquivo: &str, atual: Option<&str>, bloco: &Bloco) -> Result<String, String> {
    let Some(atual) = atual else {
        if bloco.antes.is_empty() {
            return Ok(bloco.depois.clone());
        }
        return Err(format!("{arquivo}: o arquivo não existe"));
    };
    if bloco.antes.is_empty() {
        return Err(format!("{arquivo}: arquivo novo já existe"));
    }
    let (antes, depois) = if atual.contains("\r\n") {
        (
            bloco.antes.replace("\r\n", "\n").replace('\n', "\r\n"),
            bloco.depois.replace("\r\n", "\n").replace('\n', "\r\n"),
        )
    } else {
        (
            bloco.antes.replace("\r\n", "\n"),
            bloco.depois.replace("\r\n", "\n"),
        )
    };
    let n = atual.matches(&antes).count();
    if n == 1 {
        return Ok(atual.replacen(&antes, &depois, 1));
    }
    if n == 0 {
        return Err(format!(
            "{}: o trecho 'antes' não aparece no arquivo",
            bloco.arquivo
        ));
    }
    Err(format!(
        "{}: o trecho 'antes' aparece {} vezes (esperava exatamente uma)",
        bloco.arquivo, n
    ))
}

/// Aplica todos os blocos na raiz; ou grava tudo, ou nada.
pub fn aplicar(raiz: &Path, blocos: &[Bloco]) -> Result<(), String> {
    for bloco in blocos {
        caminho_valido(&bloco.arquivo)?;
    }
    let mut estado: HashMap<PathBuf, Option<String>> = HashMap::new();
    for bloco in blocos {
        let caminho = raiz.join(&bloco.arquivo);
        let atual = if let Some(v) = estado.get(&caminho) {
            v.clone()
        } else if caminho.exists() {
            // Existe mas não dá para ler como texto: erro, para não sobrescrever às cegas.
            Some(
                std::fs::read_to_string(&caminho)
                    .map_err(|e| format!("{}: não deu para ler ({e})", bloco.arquivo))?,
            )
        } else {
            None
        };
        let conteudo = conteudo_pos_bloco(&bloco.arquivo, atual.as_deref(), bloco)?;
        estado.insert(caminho, Some(conteudo));
    }
    for (caminho, conteudo) in estado {
        let Some(conteudo) = conteudo else {
            continue;
        };
        if let Some(pai) = caminho.parent() {
            std::fs::create_dir_all(pai).map_err(|e| {
                format!("não deu para criar as pastas de {}: {e}", caminho.display())
            })?;
        }
        std::fs::write(&caminho, conteudo)
            .map_err(|e| format!("não deu para gravar {}: {e}", caminho.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn le_jsonl_ignora_vazias_e_cercas() {
        let texto = "```\n{\"arquivo\":\"a.rs\",\"antes\":\"x\",\"depois\":\"y\"}\n\n```\n";
        let blocos = ler_jsonl(texto).unwrap();
        assert_eq!(blocos.len(), 1);
        assert_eq!(blocos[0].arquivo, "a.rs");
    }

    #[test]
    fn le_jsonl_erro_diz_linha() {
        let erro = ler_jsonl("não é json").unwrap_err();
        assert!(erro.contains("linha 1"), "erro inesperado: {erro}");
    }

    #[test]
    fn tocados_e_unico_ordenado() {
        let b = |a: &str| Bloco {
            arquivo: a.into(),
            antes: "x".into(),
            depois: "y".into(),
        };
        assert_eq!(
            tocados(&[b("b"), b("a"), b("b")]),
            vec!["a".to_string(), "b".to_string()]
        );
    }

    #[test]
    fn aplica_arquivo_novo_e_troca() {
        let raiz = tempdir().unwrap();
        std::fs::write(raiz.path().join("v.txt"), "um\ndois\n").unwrap();
        let blocos = vec![
            Bloco {
                arquivo: "novo/p.txt".into(),
                antes: String::new(),
                depois: "olá\n".into(),
            },
            Bloco {
                arquivo: "v.txt".into(),
                antes: "dois".into(),
                depois: "três".into(),
            },
        ];
        aplicar(raiz.path(), &blocos).unwrap();
        assert_eq!(
            std::fs::read_to_string(raiz.path().join("v.txt")).unwrap(),
            "um\ntrês\n"
        );
        assert_eq!(
            std::fs::read_to_string(raiz.path().join("novo/p.txt")).unwrap(),
            "olá\n"
        );
    }

    #[test]
    fn recusa_zero_ocorrencias() {
        let raiz = tempdir().unwrap();
        std::fs::write(raiz.path().join("v.txt"), "um\n").unwrap();
        let blocos = vec![Bloco {
            arquivo: "v.txt".into(),
            antes: "nada".into(),
            depois: "x".into(),
        }];
        let erro = aplicar(raiz.path(), &blocos).unwrap_err();
        assert!(erro.contains("não aparece"), "erro inesperado: {erro}");
    }

    #[test]
    fn recusa_duas_ocorrencias() {
        let raiz = tempdir().unwrap();
        std::fs::write(raiz.path().join("v.txt"), "x\nx\n").unwrap();
        let blocos = vec![Bloco {
            arquivo: "v.txt".into(),
            antes: "x".into(),
            depois: "y".into(),
        }];
        let erro = aplicar(raiz.path(), &blocos).unwrap_err();
        assert!(erro.contains("2 vezes"), "erro inesperado: {erro}");
    }

    #[test]
    fn tudo_ou_nada() {
        let raiz = tempdir().unwrap();
        std::fs::write(raiz.path().join("v.txt"), "um\n").unwrap();
        let blocos = vec![
            Bloco {
                arquivo: "v.txt".into(),
                antes: "um".into(),
                depois: "dois".into(),
            },
            Bloco {
                arquivo: "v.txt".into(),
                antes: "nada".into(),
                depois: "x".into(),
            },
        ];
        assert!(aplicar(raiz.path(), &blocos).is_err());
        assert_eq!(
            std::fs::read_to_string(raiz.path().join("v.txt")).unwrap(),
            "um\n"
        );
    }

    #[test]
    fn preserva_crlf() {
        let raiz = tempdir().unwrap();
        std::fs::write(raiz.path().join("v.txt"), "um\r\ndois\r\n").unwrap();
        let blocos = vec![Bloco {
            arquivo: "v.txt".into(),
            antes: "dois".into(),
            depois: "três".into(),
        }];
        aplicar(raiz.path(), &blocos).unwrap();
        assert_eq!(
            std::fs::read_to_string(raiz.path().join("v.txt")).unwrap(),
            "um\r\ntrês\r\n"
        );
    }

    #[test]
    fn aplica_blocos_sequenciais_no_mesmo_arquivo() {
        let raiz = tempdir().unwrap();
        std::fs::write(raiz.path().join("v.txt"), "um\n").unwrap();
        let blocos = vec![
            Bloco {
                arquivo: "v.txt".into(),
                antes: "um".into(),
                depois: "dois".into(),
            },
            Bloco {
                arquivo: "v.txt".into(),
                antes: "dois".into(),
                depois: "três".into(),
            },
        ];
        aplicar(raiz.path(), &blocos).unwrap();
        assert_eq!(
            std::fs::read_to_string(raiz.path().join("v.txt")).unwrap(),
            "três\n"
        );
    }

    #[test]
    fn tudo_ou_nada_com_arquivo_novo() {
        let raiz = tempdir().unwrap();
        let blocos = vec![
            Bloco {
                arquivo: "novo/p.txt".into(),
                antes: String::new(),
                depois: "um\n".into(),
            },
            Bloco {
                arquivo: "v.txt".into(),
                antes: "nada".into(),
                depois: "x".into(),
            },
        ];
        assert!(aplicar(raiz.path(), &blocos).is_err());
        assert!(!raiz.path().join("novo").exists());
    }

    #[test]
    fn recusa_caminhos_ruins() {
        let raiz = tempdir().unwrap();
        let casos = [
            "/tmp/x.txt".to_string(),
            "../fora.txt".to_string(),
            "pasta\\arquivo.txt".to_string(),
            String::new(),
            "a//b.txt".to_string(),
            "a/".to_string(),
        ];
        for arquivo in casos {
            let blocos = vec![Bloco {
                arquivo,
                antes: String::new(),
                depois: "x".into(),
            }];
            assert!(aplicar(raiz.path(), &blocos).is_err());
        }
    }
}
