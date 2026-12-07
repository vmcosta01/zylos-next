//! Criação e compilação de mods gerados a pedido no chat.
//!
//! O zylos gera um projeto Rust de mod a partir de um modelo, compila para
//! wasm no PC do dono e transforma o resultado em componente WASI
//! (usando `wit-component`), gravando `mod.wasm` na pasta do mod.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Modelo descrevendo o mod a ser gerado.
pub struct Modelo {
    pub nome: String,
    pub descricao: String,
    pub comando: Option<String>,
    pub painel: bool,
}

/// WIT embutido do crate, copiado para dentro de cada mod gerado.
const WIT: &str = include_str!("../wit/mod.wit");

/// Valida o nome do mod: só `[a-z0-9-]`, de 1 a 40 caracteres.
fn validar_nome(nome: &str) -> Result<(), String> {
    if nome.is_empty() || nome.len() > 40 {
        return Err(format!(
            "nome inválido: deve ter de 1 a 40 caracteres, tem {}",
            nome.len()
        ));
    }
    if !nome
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        return Err(format!("nome inválido: \"{nome}\" (use só a-z, 0-9 e -)"));
    }
    Ok(())
}

/// Converte `meu-mod` para `MeuMod`, usado como nome do struct exportado.
fn nome_struct(nome: &str) -> String {
    nome.split('-')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let mut cs = p.chars();
            match cs.next() {
                Some(c) => c.to_ascii_uppercase().to_string() + cs.as_str(),
                None => String::new(),
            }
        })
        .collect()
}

/// Gera o conteúdo do `src/lib.rs` do mod.
fn gerar_lib_rs(m: &Modelo) -> String {
    let nome = &m.nome;
    let struct_name = nome_struct(nome);

    let mut braços = String::new();
    braços.push_str(&format!(
        "            \"status\" => {{\n                Ok(serde_json::json!({{\"texto\": format!(\"{nome} ligado\")}}).to_string())\n            }}\n"
    ));
    if let Some(c) = &m.comando {
        braços.push_str(&format!(
            "            \"comando\" => {{\n                let entrada: serde_json::Value = serde_json::from_str(&entrada).unwrap_or_default();\n                let args = entrada.get(\"args\").and_then(|v| v.as_str()).unwrap_or(\"\");\n                Ok(serde_json::json!({{\"texto\": format!(\"{c}: {{args}}\")}}).to_string())\n            }}\n"
        ));
    }
    if m.painel {
        let descricao = format!("{:?}", m.descricao);
        braços.push_str(&format!(
            "            \"tela\" => {{\n                Ok(serde_json::json!({{\n                    \"titulo\": {nome:?},\n                    \"blocos\": [{{\"tipo\": \"texto\", \"texto\": {descricao}}}]\n                }}).to_string())\n            }}\n"
        ));
    }
    braços.push_str("            _ => Err(format!(\"tipo desconhecido: {tipo}\")),\n");

    format!(
        "wit_bindgen::generate!({{ path: \"wit/mod.wit\", world: \"zylos-mod\" }});\n\nuse zylos::mods::host;\n\nstruct {struct_name};\n\nimpl Guest for {struct_name} {{\n    fn versao_api() -> u32 {{\n        1\n    }}\n\n    fn evento(tipo: String, entrada: String) -> Result<String, String> {{\n        let _ = &host::log; // mantém a importação viva mesmo sem uso direto\n        match tipo.as_str() {{\n{braços}        }}\n    }}\n}}\n\nexport!({struct_name});\n"
    )
}

/// Gera o conteúdo do `mod.toml` do mod.
fn gerar_mod_toml(m: &Modelo) -> String {
    let descricao_toml = toml::Value::String(m.descricao.clone()).to_string();

    let mut tela = vec!["status".to_string()];
    if m.painel {
        tela.push("painel".to_string());
    }
    let tela_toml = tela
        .iter()
        .map(|t| toml::Value::String(t.clone()).to_string())
        .collect::<Vec<_>>()
        .join(", ");
    let mut texto = format!(
        "api = 1\nnome = \"{}\"\nversao = 1\ndescricao = {}\n\n[permissoes]\ntela = [{}]\n",
        m.nome, descricao_toml, tela_toml
    );

    if let Some(c) = &m.comando {
        texto.push_str(&format!("comandos = [\"{c}\"]\n"));
        texto.push_str(&format!(
            "\n[[comando]]\nnome = \"{c}\"\ndescricao = \"Comando criado pelo zylos\"\n"
        ));
    }
    texto
}

/// Gera o conteúdo do `Cargo.toml` do mod (pacote `zylos-mod-<nome>`).
fn gerar_cargo_toml(nome: &str) -> String {
    format!(
        "[package]\nname = \"zylos-mod-{nome}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lib]\ncrate-type = [\"cdylib\"]\n\n[dependencies]\nwit-bindgen = \"0.57\"\nserde_json = \"1\"\n\n[profile.release]\nopt-level = \"s\"\nlto = true\nstrip = true\ncodegen-units = 1\npanic = \"abort\"\n\n[workspace]\n"
    )
}

/// Cria `<destino>/<nome>/` com todos os arquivos prontos para compilar.
/// Devolve o caminho da pasta do mod.
pub fn novo(destino: &Path, m: &Modelo) -> Result<PathBuf, String> {
    validar_nome(&m.nome)?;
    if let Some(c) = &m.comando {
        validar_nome(c).map_err(|e| format!("comando: {e}"))?;
    }
    let pasta = destino.join(&m.nome);
    if pasta.exists() {
        return Err("a pasta já existe".to_string());
    }
    let src = pasta.join("src");
    let wit = pasta.join("wit");
    fs::create_dir_all(&src).map_err(|e| format!("falha ao criar {}: {e}", src.display()))?;
    fs::create_dir_all(&wit).map_err(|e| format!("falha ao criar {}: {e}", wit.display()))?;

    fs::write(pasta.join("Cargo.toml"), gerar_cargo_toml(&m.nome))
        .map_err(|e| format!("falha ao gravar Cargo.toml: {e}"))?;
    fs::write(wit.join("mod.wit"), WIT).map_err(|e| format!("falha ao gravar wit/mod.wit: {e}"))?;
    fs::write(src.join("lib.rs"), gerar_lib_rs(m))
        .map_err(|e| format!("falha ao gravar src/lib.rs: {e}"))?;
    fs::write(pasta.join("mod.toml"), gerar_mod_toml(m))
        .map_err(|e| format!("falha ao gravar mod.toml: {e}"))?;

    Ok(pasta)
}

/// Mantém só as últimas 40 linhas do texto.
fn ultimas_linhas(texto: &str, n: usize) -> String {
    let linhas: Vec<&str> = texto.lines().collect();
    let inicio = linhas.len().saturating_sub(n);
    linhas[inicio..].join("\n")
}

/// Compila a pasta do mod e grava `<pasta>/mod.wasm` (componente).
/// Em erro de compilação, devolve as últimas 40 linhas do stderr.
pub fn compilar(pasta: &Path) -> Result<PathBuf, String> {
    let manifesto = pasta.join("Cargo.toml");
    if !manifesto.exists() {
        return Err(format!("não achei {} em {}", "Cargo.toml", pasta.display()));
    }
    let alvo_dir = pasta.join("target");

    let saida = Command::new("cargo")
        .args(["build", "--release", "--target", "wasm32-unknown-unknown"])
        .arg("--manifest-path")
        .arg(&manifesto)
        .env("CARGO_TARGET_DIR", &alvo_dir)
        .output()
        .map_err(|e| format!("falha ao executar cargo: {e}"))?;

    if !saida.status.success() {
        let stderr = String::from_utf8_lossy(&saida.stderr);
        return Err(ultimas_linhas(&stderr, 40));
    }

    // O crate chama-se `zylos-mod-<nome>`; o artefato usa `_` no lugar do `-`.
    let nome = pasta
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| "nome de pasta inválido".to_string())?;
    let artefato = alvo_dir
        .join("wasm32-unknown-unknown")
        .join("release")
        .join(format!("zylos_mod_{}.wasm", nome.replace('-', "_")));

    let bytes =
        fs::read(&artefato).map_err(|e| format!("falha ao ler {}: {e}", artefato.display()))?;

    let componente = wit_component::ComponentEncoder::default()
        .module(&bytes)
        .and_then(|e| e.validate(true).encode())
        .map_err(|e| format!("falha ao converter em componente: {e}"))?;

    let saida_wasm = pasta.join("mod.wasm");
    fs::write(&saida_wasm, &componente)
        .map_err(|e| format!("falha ao gravar {}: {e}", saida_wasm.display()))?;
    Ok(saida_wasm)
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::env;

    fn pasta_temp() -> PathBuf {
        // Uma pasta por teste: os testes rodam em paralelo e alguns apagam a pasta no fim.
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let base = env::temp_dir().join(format!("zylos-teste-criar-{}-{n}", std::process::id()));
        fs::create_dir_all(&base).expect("criar temp");
        base
    }

    #[test]
    fn cria_os_cinco_arquivos_e_mod_toml_valido() {
        let base = pasta_temp();
        let m = Modelo {
            nome: "guarda".to_string(),
            descricao: "Mod de exemplo".to_string(),
            comando: Some("ola".to_string()),
            painel: true,
        };
        let pasta = novo(&base, &m).expect("criar mod");
        assert!(pasta.join("Cargo.toml").exists());
        assert!(pasta.join("wit/mod.wit").exists());
        assert!(pasta.join("src/lib.rs").exists());
        assert!(pasta.join("mod.toml").exists());
        assert!(pasta.join("src").is_dir() && pasta.join("wit").is_dir());

        let mod_toml = fs::read_to_string(pasta.join("mod.toml")).expect("ler mod.toml");
        assert!(crate::pacote::ler_pacote(&mod_toml).is_ok());

        let lib = fs::read_to_string(pasta.join("src/lib.rs")).expect("ler lib.rs");
        assert!(lib.contains("\"status\""));
        assert!(lib.contains("\"comando\""));
        assert!(lib.contains("\"tela\""));
        fs::remove_dir_all(&base).ok();
    }

    #[test]
    fn rejeita_nome_invalido() {
        let base = pasta_temp();
        let m = Modelo {
            nome: "Mod Ruim!".to_string(),
            descricao: "x".to_string(),
            comando: None,
            painel: false,
        };
        let erro = novo(&base, &m).expect_err("deveria falhar");
        assert!(erro.contains("nome inválido"));
        let vazio = Modelo {
            nome: String::new(),
            ..m
        };
        assert!(novo(&base, &vazio).is_err());
        fs::remove_dir_all(&base).ok();
    }

    #[test]
    fn rejeita_pasta_existente() {
        let base = pasta_temp();
        let m = Modelo {
            nome: "repetido".to_string(),
            descricao: "x".to_string(),
            comando: None,
            painel: false,
        };
        novo(&base, &m).expect("primeira criação");
        let erro = novo(&base, &m).expect_err("deveria falhar");
        assert_eq!(erro, "a pasta já existe");
        fs::remove_dir_all(&base).ok();
    }
}
