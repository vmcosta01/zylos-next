use crate::{ArquivoDeCodigo, Mapa};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

const TAMANHO_MAXIMO: u64 = 2 * 1024 * 1024;
const PASTAS_IGNORADAS: &[&str] = &[
    ".git",
    "node_modules",
    "__pycache__",
    ".venv",
    "target",
    "vendor",
    "dist",
];
const EXTENSOES_CODIGO: &[&str] = &[
    "rs", "py", "ts", "tsx", "mts", "cts", "js", "jsx", "mjs", "cjs", "go", "java", "kt", "swift",
    "c", "h", "cc", "cpp", "hpp", "cs", "rb", "php", "scala", "lua", "ex", "exs", "zig", "dart",
    "sh", "sql", "vue", "svelte",
];
/// Pastas que só agrupam: a parte é o que está dentro delas.
const PASTAS_QUE_AGRUPAM: &[&str] = &[
    "crates", "packages", "apps", "libs", "modules", "services", "src",
];

/// Lista o código da pasta sem seguir link nem executar nada. Arquivo grande demais ou que não é
/// texto fica no mapa como não legível, para contar como não lido.
pub fn mapear(raiz: &Path) -> std::io::Result<Mapa> {
    let mut arquivos = Vec::new();
    let mut pilha = vec![raiz.to_path_buf()];
    while let Some(pasta) = pilha.pop() {
        for entrada in fs::read_dir(&pasta)? {
            let caminho = entrada?.path();
            let tipo = fs::symlink_metadata(&caminho)?;
            if tipo.is_dir() {
                let nome = caminho.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if PASTAS_IGNORADAS.contains(&nome) {
                    continue;
                }
                pilha.push(caminho);
                continue;
            }
            if !tipo.is_file() {
                continue;
            }
            let extensao = caminho
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if !EXTENSOES_CODIGO.contains(&extensao.as_str()) {
                continue;
            }
            let conteudo = fs::read(&caminho)?;
            let bytes = conteudo.len() as u64;
            let legivel = bytes <= TAMANHO_MAXIMO && std::str::from_utf8(&conteudo).is_ok();
            let relativo = caminho
                .strip_prefix(raiz)
                .unwrap_or(&caminho)
                .to_string_lossy()
                .replace('\\', "/");
            let parte = parte_de(&relativo);
            let arquivo = ArquivoDeCodigo {
                caminho: relativo,
                bytes,
                parte,
                legivel,
            };
            arquivos.push((arquivo, Sha256::digest(&conteudo)));
        }
    }
    arquivos.sort_by(|(a, _), (b, _)| a.caminho.cmp(&b.caminho));
    let mut total = Sha256::new();
    for (arquivo, sha) in &arquivos {
        total.update(arquivo.caminho.as_bytes());
        total.update([0]);
        total.update(sha);
        total.update(b"\n");
    }
    Ok(Mapa {
        sha256: hex::encode(total.finalize()),
        arquivos: arquivos.into_iter().map(|(a, _)| a).collect(),
    })
}

fn parte_de(relativo: &str) -> String {
    let partes: Vec<&str> = relativo.split('/').collect();
    if partes.len() <= 1 {
        return "(raiz)".to_string();
    }
    if PASTAS_QUE_AGRUPAM.contains(&partes[0]) && partes.len() >= 3 {
        return format!("{}/{}", partes[0], partes[1]);
    }
    partes[0].to_string()
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn raiz_com(arquivos: &[(&str, &[u8])]) -> TempDir {
        let dir = TempDir::new().unwrap();
        for (caminho, conteudo) in arquivos {
            let destino = dir.path().join(caminho);
            fs::create_dir_all(destino.parent().unwrap()).unwrap();
            fs::write(&destino, conteudo).unwrap();
        }
        dir
    }

    #[test]
    fn mapeia_so_extensoes_de_codigo_em_ordem() {
        let dir = raiz_com(&[
            ("b.py", b"print(1)"),
            ("a.rs", b"fn main() {}"),
            ("c.txt", b"nao"),
            ("d.RS", b"fn x() {}"),
        ]);
        let mapa = mapear(dir.path()).unwrap();
        let caminhos: Vec<&str> = mapa.arquivos.iter().map(|a| a.caminho.as_str()).collect();
        assert_eq!(caminhos, vec!["a.rs", "b.py", "d.RS"]);
    }

    #[cfg(unix)]
    #[test]
    fn ignora_pastas_e_links_simbolicos() {
        let dir = raiz_com(&[("src/a.rs", b"fn a() {}"), ("target/b.rs", b"fn b() {}")]);
        let fora = raiz_com(&[("segredo.rs", b"fn s() {}")]);
        std::os::unix::fs::symlink(fora.path(), dir.path().join("pasta")).unwrap();
        std::os::unix::fs::symlink(fora.path().join("segredo.rs"), dir.path().join("l.rs"))
            .unwrap();
        let mapa = mapear(dir.path()).unwrap();
        let caminhos: Vec<&str> = mapa.arquivos.iter().map(|a| a.caminho.as_str()).collect();
        assert_eq!(caminhos, vec!["src/a.rs"]);
    }

    #[test]
    fn parte_segue_as_regras_de_pastas() {
        let dir = raiz_com(&[
            ("raiz.rs", b"fn r() {}"),
            ("src/direto.rs", b"fn d() {}"),
            ("crates/alpha/src/lib.rs", b"fn l() {}"),
            ("outros/x.rs", b"fn x() {}"),
        ]);
        let mapa = mapear(dir.path()).unwrap();
        let partes: Vec<(&str, &str)> = mapa
            .arquivos
            .iter()
            .map(|a| (a.caminho.as_str(), a.parte.as_str()))
            .collect();
        assert_eq!(
            partes,
            vec![
                ("crates/alpha/src/lib.rs", "crates/alpha"),
                ("outros/x.rs", "outros"),
                ("raiz.rs", "(raiz)"),
                ("src/direto.rs", "src"),
            ]
        );
    }

    #[test]
    fn ilegivel_quando_grande_ou_nao_utf8() {
        let grande = vec![b'a'; (2 * 1024 * 1024) + 1];
        let dir = raiz_com(&[
            ("pequeno.rs", b"fn p() {}"),
            ("grande.rs", &grande),
            ("binario.rs", &[0xff, 0xfe, 0xfd]),
        ]);
        let mapa = mapear(dir.path()).unwrap();
        let por_caminho: std::collections::HashMap<&str, &ArquivoDeCodigo> = mapa
            .arquivos
            .iter()
            .map(|a| (a.caminho.as_str(), a))
            .collect();
        assert!(por_caminho["pequeno.rs"].legivel);
        assert!(!por_caminho["grande.rs"].legivel);
        assert!(!por_caminho["binario.rs"].legivel);
        assert_eq!(por_caminho["grande.rs"].bytes, (2 * 1024 * 1024 + 1) as u64);
    }

    #[test]
    fn sha256_muda_com_o_conteudo() {
        let dir1 = raiz_com(&[("a.rs", b"fn a() {}")]);
        let dir2 = raiz_com(&[("a.rs", b"fn b() {}")]);
        let mapa1 = mapear(dir1.path()).unwrap();
        let mapa2 = mapear(dir2.path()).unwrap();
        assert_ne!(mapa1.sha256, mapa2.sha256);
        assert_eq!(mapa1.sha256.len(), 64);
    }
}
