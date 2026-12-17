//! Conversao do acervo publico ctresb/leis (Markdown com cabecalho YAML) para o
//! JSONL que o `zylos citacoes` ja le: pasta `jsonl/<categoria>/<id>.jsonl`, uma
//! linha por dispositivo {"artigo": ..., "texto": ...} + campos novos (F66.5).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Cabecalho YAML simples: so `chave: valor` numa linha; aspas duplas tiradas;
/// booleano fica como texto. Sem `---` inicial, devolve mapa vazio e o texto
/// inteiro como corpo.
pub fn cabecalho(md: &str) -> (BTreeMap<String, String>, &str) {
    let mut mapa = BTreeMap::new();
    let Some(resto) = md
        .strip_prefix("---\n")
        .or_else(|| md.strip_prefix("---\r\n"))
    else {
        return (mapa, md);
    };
    let mut fim: Option<usize> = None;
    let mut lido = 0usize;
    for linha in resto.split_inclusive('\n') {
        let conteudo = linha.trim_end();
        if conteudo == "---" {
            fim = Some(lido);
            break;
        }
        if let Some((chave, valor)) = conteudo.split_once(':') {
            let valor = valor.trim().trim_matches('"').to_string();
            mapa.insert(chave.trim().to_string(), valor);
        }
        lido += linha.len();
    }
    match fim {
        Some(i) => {
            let corpo = &resto[i + 3..];
            let corpo = corpo.strip_prefix('\r').unwrap_or(corpo);
            let corpo = corpo.strip_prefix('\n').unwrap_or(corpo);
            (mapa, corpo)
        }
        None => (mapa, resto),
    }
}

/// Um dispositivo convertido. Serializa como uma linha do JSONL.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dispositivo {
    pub artigo: String,
    pub texto: String,
    #[serde(default)]
    pub revogada: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub versao_texto: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fonte: Option<String>,
    /// Caminho do .md no ctresb/leis (referencia auditavel, F66.6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caminho: Option<String>,
    /// Linhas (1-based, inclusivas) do dispositivo no .md.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub linhas: Option<(usize, usize)>,
    /// SHA-256 (hex) do arquivo.md inteiro.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
}

/// Recortes que o usuario escolhe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recorte {
    Constituicao,
    Codigos,
    LeisFederais,
    Sumulas,
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cabecalho_tira_aspas() {
        let md = "---\ntitulo: \"Lei nº 8.078\"\nrevogada: false\n---\n# Lei\n";
        let (mapa, corpo) = cabecalho(md);
        assert_eq!(mapa.get("titulo").unwrap(), "Lei nº 8.078");
        assert_eq!(mapa.get("revogada").unwrap(), "false");
        assert!(corpo.starts_with("# Lei"));
    }

    #[test]
    fn cabecalho_ausente() {
        let md = "# Constituição\n\n**Art. 5º** texto\n";
        let (mapa, corpo) = cabecalho(md);
        assert!(mapa.is_empty());
        assert_eq!(corpo, md);
    }
}
