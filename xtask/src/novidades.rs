//! `cargo xtask novidades [--conferir]` (F39.36): fonte única `docs/NOVIDADES.md`
//! espelhada nos destinos com marcadores `novidades:inicio` / `novidades:fim`.

use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

const INICIO: &str = "<!-- novidades:inicio (gerado de docs/NOVIDADES.md) -->";
const FIM: &str = "<!-- novidades:fim -->";
const LIMITE: usize = 10;

struct Entrada {
    data: chrono::NaiveDate,
    texto: String,
}

fn destinos(raiz: &Path) -> Vec<PathBuf> {
    vec![raiz.join("README.md"), raiz.join("docs/primeiro-agente.md")]
}

fn ler_entradas(raiz: &Path) -> Result<Vec<Entrada>> {
    let caminho = raiz.join("docs/NOVIDADES.md");
    let texto =
        std::fs::read_to_string(&caminho).with_context(|| format!("ler {}", caminho.display()))?;
    let mut entradas = Vec::new();
    for linha in texto.lines() {
        let Some(resto) = linha.trim_start().strip_prefix("- **") else {
            continue;
        };
        let Some(fim) = resto.find("**") else {
            bail!("{}: entrada sem fechamento de **", caminho.display());
        };
        let data_texto = &resto[..fim];
        let data = chrono::NaiveDate::parse_from_str(data_texto, "%Y-%m-%d")
            .with_context(|| format!("{}: data inválida: {data_texto}", caminho.display()))?;
        let texto_entrada = resto[fim + 2..].trim().to_string();
        if texto_entrada.is_empty() {
            bail!("{}: entrada vazia em {data_texto}", caminho.display());
        }
        entradas.push(Entrada {
            data,
            texto: texto_entrada,
        });
    }
    if entradas.is_empty() {
        bail!("{}: nenhuma entrada", caminho.display());
    }
    for par in entradas.windows(2) {
        if par[0].data < par[1].data {
            bail!(
                "{}: entradas fora de ordem: {} antes de {}",
                caminho.display(),
                par[0].data,
                par[1].data
            );
        }
    }
    Ok(entradas)
}

/// Os links das entradas são relativos a `docs/`; no README ganham o `docs/` na frente.
fn corrigir_link(texto: &str, destino: &Path) -> String {
    if destino.file_name().is_none_or(|n| n != "README.md") {
        return texto.to_string();
    }
    let mut partes = texto.split("](");
    let mut saida = partes.next().unwrap_or_default().to_string();
    for parte in partes {
        saida.push_str("](");
        if let Some(raiz) = parte.strip_prefix("../") {
            saida.push_str(raiz);
        } else {
            if !parte.starts_with('#') && !parte.starts_with("http") {
                saida.push_str("docs/");
            }
            saida.push_str(parte);
        }
    }
    saida
}

fn montar_bloco(entradas: &[Entrada], destino: &Path) -> String {
    let mut saida = String::new();
    for entrada in entradas.iter().take(LIMITE) {
        saida.push_str(&format!(
            "- **{}** {}\n",
            entrada.data.format("%Y-%m-%d"),
            corrigir_link(&entrada.texto, destino)
        ));
    }
    saida
}

fn fim_de_linha(texto: &str) -> &'static str {
    if texto.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    }
}

fn substituir(texto: &str, bloco: &str) -> Result<String> {
    let inicio = texto
        .find(INICIO)
        .context("marcador novidades:inicio ausente")?;
    let fim = texto.find(FIM).context("marcador novidades:fim ausente")?;
    if texto[inicio + INICIO.len()..].contains(INICIO) {
        bail!("marcador novidades:inicio repetido");
    }
    if texto[fim + FIM.len()..].contains(FIM) {
        bail!("marcador novidades:fim repetido");
    }
    if fim < inicio {
        bail!("marcador novidades:fim antes de novidades:inicio");
    }
    let eol = fim_de_linha(texto);
    let antes = &texto[..inicio + INICIO.len()];
    let depois = &texto[fim..];
    let bloco_eol = bloco.replace('\n', eol);
    Ok(format!("{antes}\n{bloco_eol}{depois}"))
}

pub fn rodar(mut args: Vec<String>) -> Result<()> {
    let antes = args.len();
    args.retain(|a| a != "--conferir");
    let conferir = args.len() != antes;
    if let Some(a) = args.first() {
        bail!("argumento desconhecido: {a}");
    }
    let raiz = crate::raiz();
    let entradas = ler_entradas(&raiz)?;
    let alvos = destinos(&raiz);
    let mut novos: Vec<(PathBuf, String)> = Vec::new();
    for destino in &alvos {
        let texto = std::fs::read_to_string(destino)
            .with_context(|| format!("ler {}", destino.display()))?;
        let bloco = montar_bloco(&entradas, destino);
        let novo = substituir(&texto, &bloco)?;
        novos.push((destino.clone(), novo));
    }
    if conferir {
        for (destino, novo) in &novos {
            let atual = std::fs::read_to_string(destino).unwrap_or_default();
            if atual != *novo {
                bail!(
                    "{} está desatualizado: rode `cargo xtask novidades`",
                    destino.display()
                );
            }
        }
        println!("novidades em dia");
    } else {
        for (destino, novo) in &novos {
            std::fs::write(destino, novo)
                .with_context(|| format!("gravar {}", destino.display()))?;
        }
        println!("novidades atualizadas");
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::fs;

    fn raiz_com(arquivos: &[(&str, &str)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for (caminho, conteudo) in arquivos {
            let destino = dir.path().join(caminho);
            fs::create_dir_all(destino.parent().unwrap()).unwrap();
            fs::write(destino, conteudo).unwrap();
        }
        dir
    }

    const NOVIDADES: &str = "- **2026-01-02** nova [guia](docs/guia.md)\n- **2026-01-01** antiga\n";

    fn destino_com_marcadores() -> &'static str {
        "<!-- novidades:inicio (gerado de docs/NOVIDADES.md) -->\n<!-- novidades:fim -->\n"
    }

    #[test]
    fn as_entradas_vao_para_os_destinos() {
        let dir = raiz_com(&[
            ("docs/NOVIDADES.md", NOVIDADES),
            ("README.md", destino_com_marcadores()),
            ("docs/primeiro-agente.md", destino_com_marcadores()),
        ]);
        let raiz = dir.path();
        let entradas = ler_entradas(raiz).unwrap();
        for destino in destinos(raiz) {
            let texto = fs::read_to_string(&destino).unwrap();
            let novo = substituir(&texto, &montar_bloco(&entradas, &destino)).unwrap();
            assert_ne!(texto, novo);
        }
    }

    #[test]
    fn as_novidades_do_repositorio_estao_em_dia() {
        rodar(vec!["--conferir".into()]).unwrap();
    }

    #[test]
    fn o_readme_ganha_o_caminho_docs() {
        let t = "[a](x.md) [b](../CHANGELOG.md) [c](https://exemplo.org) [d](#e)";
        assert_eq!(
            corrigir_link(t, Path::new("README.md")),
            "[a](docs/x.md) [b](CHANGELOG.md) [c](https://exemplo.org) [d](#e)"
        );
        assert_eq!(corrigir_link(t, Path::new("docs/primeiro-agente.md")), t);
    }

    #[test]
    fn marcador_ausente_e_erro() {
        let erro = substituir("sem marcadores\n", "").unwrap_err();
        assert!(erro.to_string().contains("ausente"));
    }

    #[test]
    fn marcador_repetido_e_erro() {
        let texto = format!("{INICIO}\n{INICIO}\n{FIM}\n");
        let erro = substituir(&texto, "").unwrap_err();
        assert!(erro.to_string().contains("repetido"));
    }

    #[test]
    fn marcador_fora_de_ordem_e_erro() {
        let texto = format!("{FIM}\n{INICIO}\n");
        let erro = substituir(&texto, "").unwrap_err();
        assert!(erro.to_string().contains("antes"));
    }

    #[test]
    fn data_invalida_e_erro() {
        let dir = raiz_com(&[("docs/NOVIDADES.md", "- **2026-13-40** x\n")]);
        assert!(ler_entradas(dir.path()).is_err());
    }

    #[test]
    fn entrada_vazia_e_erro() {
        let dir = raiz_com(&[("docs/NOVIDADES.md", "- **2026-01-01** \n")]);
        assert!(ler_entradas(dir.path()).is_err());
    }

    #[test]
    fn fora_de_ordem_e_erro() {
        let dir = raiz_com(&[(
            "docs/NOVIDADES.md",
            "- **2026-01-01** velha\n- **2026-01-02** nova\n",
        )]);
        assert!(ler_entradas(dir.path()).is_err());
    }

    #[test]
    fn nenhuma_entrada_e_erro() {
        let dir = raiz_com(&[("docs/NOVIDADES.md", "# Novidades\n")]);
        assert!(ler_entradas(dir.path()).is_err());
    }
}
