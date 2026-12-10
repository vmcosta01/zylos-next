//! Catálogo assinado de mods: um índice JSON assinado que lista mods
//! disponíveis para instalar ou atualizar. Instalar NUNCA aprova
//! permissões: o dono continua aprovando depois, no fluxo existente.

use crate::pacote::{ler_pasta, Pacote, Permissoes};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use zylos_assinatura::{verificar_arquivo, Confianca, Vistos};

/// Nome esperado do assunto dentro da assinatura do catálogo.
pub const NOME_ASSINATURA: &str = "catalogo-mods";
/// Número máximo de arquivos por entrada do catálogo.
pub const MAX_ARQUIVOS: usize = 200;
/// Número máximo de mods num catálogo.
pub const MAX_MODS: usize = 1000;
/// Tamanho máximo de um arquivo baixado, em bytes.
pub const MAX_BYTES_ARQUIVO: usize = 16 * 1024 * 1024;

/// Índice completo do catálogo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Indice {
    pub versao: u64,
    pub mods: Vec<EntradaCatalogo>,
}

/// Uma entrada do catálogo: um mod disponível para instalar/atualizar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntradaCatalogo {
    pub nome: String,
    pub versao: u64,
    #[serde(default)]
    pub descricao: String,
    #[serde(default)]
    pub autor: String,
    pub permissoes: Permissoes,
    pub arquivos: Vec<ArquivoCatalogo>,
}

/// Um arquivo do mod, com o endereço para baixar e o hash esperado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArquivoCatalogo {
    pub caminho: String,
    pub url: String,
    pub sha256: String,
}

/// Comparação entre o catálogo e o que já está instalado.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "situacao", rename_all = "snake_case")]
pub enum Situacao {
    NaoInstalado,
    Atualizado,
    Atualizacao {
        de: u64,
        para: u64,
        permissoes_novas: Vec<String>,
    },
}

/// Verifica se o nome do mod é válido: só [a-z0-9-], de 1 a 64 caracteres.
fn nome_valido(nome: &str) -> bool {
    !nome.is_empty()
        && nome.len() <= 64
        && nome
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Verifica se o caminho é relativo e seguro (sem `\`, sem absoluto,
/// sem segmentos vazios, `.` ou `..`).
fn caminho_valido(caminho: &str) -> bool {
    if caminho.is_empty() || caminho.contains('\\') || caminho.starts_with('/') {
        return false;
    }
    caminho
        .split('/')
        .all(|seg| !seg.is_empty() && seg != "." && seg != "..")
}

/// Verifica se a string é um sha256 em hex minúsculo (64 caracteres).
fn sha256_valido(hex_str: &str) -> bool {
    hex_str.len() == 64
        && hex_str
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
}

/// Valida uma entrada do catálogo, devolvendo Err com a explicação.
fn validar_entrada(entrada: &EntradaCatalogo) -> Result<(), String> {
    if !nome_valido(&entrada.nome) {
        return Err(format!(
            "nome de mod invalido: {:?} (use [a-z0-9-], 1 a 64 caracteres)",
            entrada.nome
        ));
    }
    if entrada.arquivos.is_empty() || entrada.arquivos.len() > MAX_ARQUIVOS {
        return Err(format!(
            "entrada {:?} deve ter de 1 a {} arquivos",
            entrada.nome, MAX_ARQUIVOS
        ));
    }
    if !entrada.arquivos.iter().any(|a| a.caminho == "mod.toml") {
        return Err(format!(
            "entrada {:?} precisa listar o arquivo mod.toml",
            entrada.nome
        ));
    }
    let mut caminhos_vistos: std::collections::HashSet<&str> = std::collections::HashSet::new();
    for arq in &entrada.arquivos {
        if !caminho_valido(&arq.caminho) {
            return Err(format!(
                "entrada {:?}: caminho invalido: {:?}",
                entrada.nome, arq.caminho
            ));
        }
        if !caminhos_vistos.insert(arq.caminho.as_str()) {
            return Err(format!(
                "entrada {:?}: caminho repetido: {:?}",
                entrada.nome, arq.caminho
            ));
        }
        if !arq.url.starts_with("https://") {
            return Err(format!(
                "entrada {:?}: url deve comecar com https://: {:?}",
                entrada.nome, arq.url
            ));
        }
        if !sha256_valido(&arq.sha256) {
            return Err(format!(
                "entrada {:?}: sha256 deve ter 64 hex minusculos: {:?}",
                entrada.nome, arq.sha256
            ));
        }
    }
    Ok(())
}

/// Lê e valida os bytes de um índice de catálogo.
pub fn ler_indice(bytes: &[u8]) -> Result<Indice, String> {
    let indice: Indice =
        serde_json::from_slice(bytes).map_err(|e| format!("catalogo invalido: {}", e))?;
    if indice.mods.len() > MAX_MODS {
        return Err(format!("catalogo com mais de {} mods", MAX_MODS));
    }
    let mut nomes: std::collections::HashSet<&str> = std::collections::HashSet::new();
    for entrada in &indice.mods {
        if !nomes.insert(entrada.nome.as_str()) {
            return Err(format!("mod repetido no catalogo: {:?}", entrada.nome));
        }
        validar_entrada(entrada)?;
    }
    Ok(indice)
}

/// Verifica a assinatura do arquivo do catálogo e depois lê/valida o índice.
pub fn verificar_indice(
    arquivo: &Path,
    confianca: &Confianca,
    vistos: &mut Vistos,
) -> Result<Indice, String> {
    let bytes = verificar_arquivo(arquivo, NOME_ASSINATURA, confianca, vistos)
        .map_err(|e| format!("assinatura do catalogo invalida: {}", e))?;
    ler_indice(&bytes)
}

/// Frases de `nova.resumo()` que não estão presentes em `antiga.resumo()`.
pub fn permissoes_novas(antiga: &Permissoes, nova: &Permissoes) -> Vec<String> {
    let antigas = antiga.resumo();
    nova.resumo()
        .into_iter()
        .filter(|frase| !antigas.iter().any(|a| a == frase))
        .collect()
}

/// Compara uma entrada do catálogo com a versão instalada, se houver.
/// Versão instalada >= versão do catálogo é considerada `Atualizado`.
pub fn situacao(entrada: &EntradaCatalogo, instalado: Option<(u64, &Permissoes)>) -> Situacao {
    match instalado {
        None => Situacao::NaoInstalado,
        Some((versao, permissoes)) => {
            if versao >= entrada.versao {
                Situacao::Atualizado
            } else {
                Situacao::Atualizacao {
                    de: versao,
                    para: entrada.versao,
                    permissoes_novas: permissoes_novas(permissoes, &entrada.permissoes),
                }
            }
        }
    }
}

/// Calcula o sha256 dos bytes em hex minúsculo.
fn calcular_sha256(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

/// Remove uma pasta recursivamente, ignorando se ela não existe.
fn apagar_pasta(pasta: &Path) {
    if pasta.exists() {
        let _ = fs::remove_dir_all(pasta);
    }
}

/// Baixa um arquivo do catálogo, checando tamanho e hash.
fn baixar_arquivo(
    nome_mod: &str,
    arq: &ArquivoCatalogo,
    baixar: &dyn Fn(&str) -> Result<Vec<u8>, String>,
) -> Result<Vec<u8>, String> {
    let bytes = baixar(&arq.url)?;
    if bytes.len() > MAX_BYTES_ARQUIVO {
        return Err(format!(
            "mod {:?}: arquivo {:?} passa de {} bytes",
            nome_mod, arq.caminho, MAX_BYTES_ARQUIVO
        ));
    }
    if calcular_sha256(&bytes) != arq.sha256 {
        return Err(format!(
            "o arquivo {} não confere com o catálogo",
            arq.caminho
        ));
    }
    Ok(bytes)
}

/// Instala um mod do catálogo em `<casa>/mods/<nome>`.
/// Não aprova permissões: isso continua sendo feito pelo dono depois.
pub fn instalar(
    entrada: &EntradaCatalogo,
    casa: &Path,
    baixar: &dyn Fn(&str) -> Result<Vec<u8>, String>,
) -> Result<PathBuf, String> {
    let mods_dir = casa.join("mods");
    let novo = mods_dir.join(format!(".{}.novo", entrada.nome));
    let antigo = mods_dir.join(format!(".{}.antigo", entrada.nome));
    let final_dest = mods_dir.join(&entrada.nome);

    // Uma troca anterior parou no meio (a pasta final sumiu e só sobrou a antiga): restaura.
    if !final_dest.exists() && antigo.is_dir() {
        fs::rename(&antigo, &final_dest).map_err(|e| {
            format!(
                "mod {:?}: uma troca anterior parou no meio e não deu para restaurar {}: {}",
                entrada.nome,
                antigo.display(),
                e
            )
        })?;
    }
    apagar_pasta(&novo);
    fs::create_dir_all(&novo).map_err(|e| {
        format!(
            "mod {:?}: nao foi possivel criar a pasta temporaria: {}",
            entrada.nome, e
        )
    })?;

    // Baixa e grava cada arquivo; qualquer falha apaga a pasta temporária.
    let resultado_gravacao = (|| -> Result<(), String> {
        for arq in &entrada.arquivos {
            let bytes = baixar_arquivo(&entrada.nome, arq, baixar)?;
            let destino = novo.join(&arq.caminho);
            if let Some(pai) = destino.parent() {
                fs::create_dir_all(pai).map_err(|e| {
                    format!("mod {:?}: falha ao criar subpasta: {}", entrada.nome, e)
                })?;
            }
            fs::write(&destino, &bytes).map_err(|e| {
                format!(
                    "mod {:?}: falha ao gravar {:?}: {}",
                    entrada.nome, arq.caminho, e
                )
            })?;
        }
        Ok(())
    })();

    if let Err(e) = resultado_gravacao {
        apagar_pasta(&novo);
        return Err(e);
    }

    // Confere que a pasta baixada é de fato o mod do catálogo.
    let conferir = (|| -> Result<(), String> {
        let pacote: Pacote = ler_pasta(&novo)
            .map_err(|e| format!("mod {:?}: pasta baixada invalida: {}", entrada.nome, e))?;
        if pacote.nome != entrada.nome
            || pacote.versao != entrada.versao
            || pacote.permissoes != entrada.permissoes
        {
            return Err(format!(
                "mod {:?}: o conteudo baixado nao confere com o catalogo",
                entrada.nome
            ));
        }
        Ok(())
    })();

    if let Err(e) = conferir {
        apagar_pasta(&novo);
        return Err(e);
    }

    // Troca: guarda o antigo (se existir), entra o novo, apaga o antigo.
    let mut antigo_renomeado = false;
    if final_dest.exists() {
        apagar_pasta(&antigo);
        match fs::rename(&final_dest, &antigo) {
            Ok(()) => antigo_renomeado = true,
            Err(e) => {
                apagar_pasta(&novo);
                return Err(format!(
                    "mod {:?}: falha ao guardar versao antiga: {}",
                    entrada.nome, e
                ));
            }
        }
    }
    match fs::rename(&novo, &final_dest) {
        Ok(()) => {
            if antigo_renomeado {
                apagar_pasta(&antigo);
            }
            Ok(final_dest)
        }
        Err(e) => {
            apagar_pasta(&novo);
            if antigo_renomeado {
                // Tenta devolver a versão antiga ao lugar.
                if fs::rename(&antigo, &final_dest).is_err() {
                    return Err(format!(
                        "mod {:?}: falha na troca e nao foi possivel restaurar a versao antiga: {}",
                        entrada.nome, e
                    ));
                }
            }
            Err(format!(
                "mod {:?}: falha na troca da pasta: {}",
                entrada.nome, e
            ))
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static CONTADOR: AtomicUsize = AtomicUsize::new(0);

    /// Pasta temporária única para cada teste.
    fn pasta_temporaria(nome_teste: &str) -> PathBuf {
        let id = CONTADOR.fetch_add(1, Ordering::SeqCst);
        let pasta = std::env::temp_dir().join(format!(
            "zylos-catalogo-{}-{}-{}",
            nome_teste,
            std::process::id(),
            id
        ));
        let _ = fs::remove_dir_all(&pasta);
        fs::create_dir_all(&pasta).expect("criar pasta temporaria");
        pasta
    }

    /// Índice de teste válido, com um mod mínimo.
    fn indice_json() -> serde_json::Value {
        let permissoes = Permissoes::default();
        json!({
            "versao": 1,
            "mods": [{
                "nome": "exemplo",
                "versao": 1,
                "descricao": "mod de teste",
                "autor": "zylos",
                "permissoes": permissoes,
                "arquivos": [{
                    "caminho": "mod.toml",
                    "url": "https://exemplo.test/mod.toml",
                    "sha256": calcular_sha256(b"ola")
                }]
            }]
        })
    }

    fn sha64() -> String {
        "a".repeat(64)
    }

    #[test]
    fn indice_valido_minimo() {
        let bytes = serde_json::to_vec(&indice_json()).expect("serializar");
        let indice = ler_indice(&bytes).expect("indice valido");
        assert_eq!(indice.versao, 1);
        assert_eq!(indice.mods.len(), 1);
        assert_eq!(indice.mods[0].nome, "exemplo");
        assert_eq!(indice.mods[0].arquivos.len(), 1);
    }

    #[test]
    fn url_http_recusada() {
        let mut valor = indice_json();
        valor["mods"][0]["arquivos"][0]["url"] = json!("http://exemplo.test/mod.toml");
        let bytes = serde_json::to_vec(&valor).expect("serializar");
        let erro = ler_indice(&bytes).expect_err("url http deve ser recusada");
        assert!(erro.contains("https://"));
    }

    #[test]
    fn caminho_escapando_recusado() {
        let mut valor = indice_json();
        let arquivos = valor["mods"][0]["arquivos"].as_array_mut().expect("lista");
        let mut extra = arquivos[0].clone();
        extra["caminho"] = json!("../x");
        arquivos.push(extra);
        let bytes = serde_json::to_vec(&valor).expect("serializar");
        let erro = ler_indice(&bytes).expect_err("caminho ../ deve ser recusado");
        assert!(erro.contains("caminho invalido"));
    }

    #[test]
    fn sha_errado_no_instalar() {
        let mut valor = indice_json();
        valor["mods"][0]["arquivos"][0]["sha256"] = json!(sha64());
        let entrada: EntradaCatalogo =
            serde_json::from_value(valor["mods"][0].clone()).expect("entrada");
        let casa = pasta_temporaria("sha-errado");
        let baixar = |_: &str| -> Result<Vec<u8>, String> { Ok(b"ola".to_vec()) };
        let erro = instalar(&entrada, &casa, &baixar).expect_err("sha deve falhar");
        assert!(erro.contains("não confere com o catálogo"));
        // A pasta temporária deve ter sido apagada.
        assert!(!casa.join("mods").join(".exemplo.novo").exists());
        let _ = fs::remove_dir_all(&casa);
    }

    #[test]
    fn permissoes_novas_encontra_frase() {
        let antiga = Permissoes::default();
        assert!(permissoes_novas(&antiga, &antiga.clone()).is_empty());
        let nova = Permissoes {
            estado: true,
            comandos: vec!["oi".to_string()],
            ..Permissoes::default()
        };
        let novas = permissoes_novas(&antiga, &nova);
        assert_eq!(novas.len(), nova.resumo().len());
        assert!(!novas.is_empty());
        // Nada some quando a nova é igual à antiga.
        assert!(permissoes_novas(&nova, &nova).is_empty());
    }

    #[test]
    fn situacao_tres_casos() {
        let entrada_json = indice_json();
        let entrada: EntradaCatalogo =
            serde_json::from_value(entrada_json["mods"][0].clone()).expect("entrada");
        let permissoes = Permissoes::default();

        let s0 = situacao(&entrada, None);
        assert_eq!(s0, Situacao::NaoInstalado);

        let s1 = situacao(&entrada, Some((1, &permissoes)));
        assert_eq!(s1, Situacao::Atualizado);

        let s2 = situacao(&entrada, Some((2, &permissoes)));
        assert_eq!(s2, Situacao::Atualizado);

        let s3 = situacao(&entrada, Some((0, &permissoes)));
        match s3 {
            Situacao::Atualizacao { de, para, .. } => {
                assert_eq!(de, 0);
                assert_eq!(para, 1);
            }
            outro => panic!("situacao errada: {:?}", outro),
        }
    }
}
