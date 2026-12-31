//! F72.8: prova de que uma pasta protegida não mudou. Antes e depois de cada ação no
//! computador, tira-se a impressão digital das pastas de `ZYLOS_PASTAS_PROTEGIDAS`; o
//! resultado diz o que mudou, sem depender do que o modelo conta.
//!
//! Ideia do future-agi/omega (Apache-2.0, commit c076780f), sem código copiado.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

const MAX_ARQUIVOS: usize = 5_000;
const MAX_BYTES: u64 = 200 * 1024 * 1024;

/// As pastas que a pessoa pediu para vigiar (caminhos absolutos).
pub fn configuradas() -> Vec<PathBuf> {
    match std::env::var("ZYLOS_PASTAS_PROTEGIDAS") {
        Ok(v) => std::env::split_paths(&v)
            .filter(|p| p.is_absolute())
            .collect(),
        Err(_) => Vec::new(),
    }
}

/// A impressão digital: a raiz resume todas as folhas (arquivo → sha256).
#[derive(Debug, Clone, PartialEq)]
pub struct Impressao {
    pub raiz: String,
    pub folhas: BTreeMap<String, String>,
    pub parcial: bool,
}

fn hex(digest: &[u8]) -> String {
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256_hex(dados: &[u8]) -> String {
    hex(&Sha256::digest(dados))
}

fn campo_com_tamanho(out: &mut Vec<u8>, dados: &[u8]) {
    out.extend_from_slice(&(dados.len() as u64).to_le_bytes());
    out.extend_from_slice(dados);
}

fn valor_arquivo(tipo: &str, tamanho: u64, conteudo: &[u8]) -> String {
    let mut v = Vec::new();
    campo_com_tamanho(&mut v, tipo.as_bytes());
    campo_com_tamanho(&mut v, &tamanho.to_le_bytes());
    campo_com_tamanho(&mut v, conteudo);
    sha256_hex(&v)
}

fn valor_atalho(alvo: &str) -> String {
    let mut v = Vec::new();
    campo_com_tamanho(&mut v, b"atalho");
    campo_com_tamanho(&mut v, alvo.as_bytes());
    sha256_hex(&v)
}

/// Lê até `teto` bytes: o arquivo pode crescer enquanto é lido.
fn ler_arquivo(caminho: &Path, teto: u64) -> Option<Vec<u8>> {
    let mut dados = Vec::new();
    File::open(caminho)
        .ok()?
        .take(teto)
        .read_to_end(&mut dados)
        .ok()?;
    Some(dados)
}

fn raiz_merkle(folhas: &BTreeMap<String, String>) -> String {
    if folhas.is_empty() {
        return sha256_hex(&[]);
    }
    let mut nivel: Vec<String> = folhas
        .iter()
        .map(|(chave, valor)| {
            let mut v = vec![0x00];
            campo_com_tamanho(&mut v, chave.as_bytes());
            campo_com_tamanho(&mut v, valor.as_bytes());
            sha256_hex(&v)
        })
        .collect();
    while nivel.len() > 1 {
        let mut proximo = Vec::with_capacity(nivel.len().div_ceil(2));
        let mut i = 0;
        while i < nivel.len() {
            if i + 1 < nivel.len() {
                let mut v = vec![0x01];
                campo_com_tamanho(&mut v, nivel[i].as_bytes());
                campo_com_tamanho(&mut v, nivel[i + 1].as_bytes());
                proximo.push(sha256_hex(&v));
                i += 2;
            } else {
                proximo.push(nivel[i].clone());
                i += 1;
            }
        }
        nivel = proximo;
    }
    nivel.into_iter().next().unwrap_or_else(|| sha256_hex(&[]))
}

/// Lê as pastas e monta a impressão. Passou do teto, sai `parcial`.
pub fn tirar(pastas: &[PathBuf]) -> Impressao {
    let mut folhas: BTreeMap<String, String> = BTreeMap::new();
    let mut parcial = false;
    let mut total_arquivos = 0usize;
    let mut total_bytes = 0u64;
    for (indice, pasta) in pastas.iter().enumerate() {
        if !pasta.exists() {
            folhas.insert(format!("{indice}/ausente"), "ausente".to_string());
            continue;
        }
        for entrada in WalkDir::new(pasta).follow_links(false) {
            if parcial {
                break;
            }
            let Ok(entrada) = entrada else { continue };
            let caminho = entrada.path();
            let Ok(relativo) = caminho.strip_prefix(pasta) else {
                continue;
            };
            let chave = format!("{indice}/{}", relativo.to_string_lossy().replace('\\', "/"));
            if entrada.file_type().is_symlink() {
                let alvo = std::fs::read_link(caminho)
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_default();
                folhas.insert(chave, valor_atalho(&alvo));
                continue;
            }
            if !entrada.file_type().is_file() {
                continue;
            }
            if total_arquivos >= MAX_ARQUIVOS {
                parcial = true;
                break;
            }
            let tamanho = entrada.metadata().map(|m| m.len()).unwrap_or(0);
            if total_bytes.saturating_add(tamanho) > MAX_BYTES {
                parcial = true;
                break;
            }
            total_arquivos += 1;
            total_bytes = total_bytes.saturating_add(tamanho);
            match ler_arquivo(caminho, MAX_BYTES) {
                Some(conteudo) => {
                    folhas.insert(chave, valor_arquivo("arquivo", tamanho, &conteudo));
                }
                None => {
                    folhas.insert(chave, "ilegivel".to_string());
                }
            }
        }
    }
    let raiz = raiz_merkle(&folhas);
    Impressao {
        raiz,
        folhas,
        parcial,
    }
}

/// O que foi criado, apagado ou mudou entre as duas impressões.
pub fn diferenca(antes: &Impressao, depois: &Impressao) -> Vec<String> {
    let mut mudancas = Vec::new();
    for (chave, valor) in &antes.folhas {
        match depois.folhas.get(chave) {
            None => mudancas.push(format!("apagado: {chave}")),
            Some(outro) if outro != valor => mudancas.push(format!("mudou: {chave}")),
            _ => {}
        }
    }
    for chave in depois.folhas.keys() {
        if !antes.folhas.contains_key(chave) {
            mudancas.push(format!("criado: {chave}"));
        }
    }
    mudancas.sort();
    mudancas
}

/// O texto e os dados que vão no resultado da ação.
pub fn resumo(antes: &Impressao, depois: &Impressao) -> (String, Value) {
    let mudancas = diferenca(antes, depois);
    let parcial = antes.parcial || depois.parcial;
    let texto = if mudancas.is_empty() {
        format!(
            "Pastas protegidas: sem mudança (raiz {}).",
            &antes.raiz[..12.min(antes.raiz.len())]
        )
    } else {
        let nomes: Vec<&str> = mudancas.iter().map(|m| m.as_str()).take(10).collect();
        let extra = mudancas.len().saturating_sub(10);
        let mut texto = format!(
            "Pastas protegidas MUDARAM durante esta ação (raiz antes {}, depois {}): {}",
            &antes.raiz[..12.min(antes.raiz.len())],
            &depois.raiz[..12.min(depois.raiz.len())],
            nomes.join(", ")
        );
        if extra > 0 {
            texto.push_str(&format!(" e mais {extra}."));
        }
        texto
    };
    let texto = if parcial {
        format!("{texto} Conferência parcial: pasta grande demais.")
    } else {
        texto
    };
    let dados = json!({
    "antes": antes.raiz,
    "depois": depois.raiz,
    "mudou": mudancas.iter().take(50).collect::<Vec<_>>(),
    "parcial": parcial,
    });
    (texto, dados)
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::fs;

    fn pasta_temporaria(nome: &str) -> PathBuf {
        let base = std::env::temp_dir().join(format!("zylos-test-{nome}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        base
    }

    #[test]
    fn mesmo_tamanho_e_mesma_data_muda_raiz() {
        let pasta = pasta_temporaria("mesmo-tamanho");
        let arquivo = pasta.join("a.txt");
        fs::write(&arquivo, b"conteudo um").unwrap();
        let antes = tirar(std::slice::from_ref(&pasta));
        fs::write(&arquivo, b"conteudo dois").unwrap();
        let depois = tirar(std::slice::from_ref(&pasta));
        assert_ne!(antes.raiz, depois.raiz);
        let _ = fs::remove_dir_all(&pasta);
    }

    #[test]
    fn criar_e_apagar_aparecem() {
        let pasta = pasta_temporaria("criar-apagar");
        let antes = tirar(std::slice::from_ref(&pasta));
        let novo = pasta.join("novo.txt");
        fs::write(&novo, b"novo").unwrap();
        let depois = tirar(std::slice::from_ref(&pasta));
        let mudancas = diferenca(&antes, &depois);
        assert!(mudancas.iter().any(|m| m.starts_with("criado: ")));
        let depois2 = tirar(std::slice::from_ref(&pasta));
        fs::remove_file(&novo).unwrap();
        let depois3 = tirar(std::slice::from_ref(&pasta));
        let mudancas2 = diferenca(&depois2, &depois3);
        assert!(mudancas2.iter().any(|m| m.starts_with("apagado: ")));
        let _ = fs::remove_dir_all(&pasta);
    }

    #[test]
    fn ordem_de_criacao_nao_muda_raiz() {
        let pasta = pasta_temporaria("ordem");
        fs::write(pasta.join("b.txt"), b"b").unwrap();
        fs::write(pasta.join("a.txt"), b"a").unwrap();
        let primeira = tirar(std::slice::from_ref(&pasta));
        let _ = fs::remove_dir_all(&pasta);
        fs::create_dir_all(&pasta).unwrap();
        fs::write(pasta.join("a.txt"), b"a").unwrap();
        fs::write(pasta.join("b.txt"), b"b").unwrap();
        let segunda = tirar(std::slice::from_ref(&pasta));
        assert_eq!(primeira.raiz, segunda.raiz);
        let _ = fs::remove_dir_all(&pasta);
    }

    #[test]
    fn nada_mudou_mesma_raiz() {
        let pasta = pasta_temporaria("nada-mudou");
        fs::write(pasta.join("x.txt"), b"x").unwrap();
        let antes = tirar(std::slice::from_ref(&pasta));
        let depois = tirar(std::slice::from_ref(&pasta));
        assert_eq!(antes.raiz, depois.raiz);
        assert!(diferenca(&antes, &depois).is_empty());
        let _ = fs::remove_dir_all(&pasta);
    }
}
