//! F59.3: compara as capturas da rodada com as fotos aprovadas (`--comparar PASTA`).

use std::path::Path;

use anyhow::{bail, Context, Result};
use base64::Engine;

use crate::imagem_diff;

/// Marca de início de uma captura impressa no log (`--imprimir-novas`); o fim é [`FIM`].
const INICIO: &str = "=== zylos-captura ";
const FIM: &str = "=== fim-zylos-captura";

#[derive(Debug, PartialEq)]
enum Situacao {
    Igual {
        suavizacao: u64,
        ruido: u64,
    },
    Mudou {
        diferentes: u64,
        suavizacao: u64,
        ruido: u64,
    },
    TamanhoDiferente,
    SemFotoAprovada,
    SumiuDaTela,
}

/// Compara `nomes` (capturas em `saida`) com as fotos de `base`; grava `diff-*.png` e
/// `comparacao.md` em `saida`. Com `aprovar`, a base passa a ser esta rodada. Sem a pasta
/// `base`, é a primeira rodada: nada a comparar, então passa (com `imprimir`, as capturas
/// vão para o log, de onde `--do-log` as grava como base).
pub fn conferir(
    saida: &Path,
    base: &Path,
    nomes: &[String],
    aprovar: bool,
    imprimir: bool,
) -> Result<()> {
    let primeira_rodada = !base.exists();
    let mut linhas = Vec::new();
    for nome in nomes {
        let nova = saida.join(nome);
        let aprovada = base.join(nome);
        let situacao = if !aprovada.exists() {
            Situacao::SemFotoAprovada
        } else {
            let a = abrir(&aprovada)?;
            let b = abrir(&nova)?;
            let c = imagem_diff::comparar(&a, &b);
            if c.tamanho_diferente {
                Situacao::TamanhoDiferente
            } else if c.diferentes == 0 {
                Situacao::Igual {
                    suavizacao: c.suavizacao,
                    ruido: c.ruido,
                }
            } else {
                let diff = saida.join(format!("diff-{nome}"));
                c.imagem
                    .save(&diff)
                    .with_context(|| format!("gravar {}", diff.display()))?;
                Situacao::Mudou {
                    diferentes: c.diferentes,
                    suavizacao: c.suavizacao,
                    ruido: c.ruido,
                }
            }
        };
        linhas.push((nome.clone(), situacao));
    }
    for velha in pngs(base)? {
        if !nomes.contains(&velha) {
            linhas.push((velha, Situacao::SumiuDaTela));
        }
    }

    let relatorio = relatorio(&linhas);
    std::fs::write(saida.join("comparacao.md"), &relatorio)?;
    print!("{relatorio}");
    let problemas: Vec<&String> = linhas
        .iter()
        .filter(|(_, s)| !matches!(s, Situacao::Igual { .. }))
        .map(|(n, _)| n)
        .collect();

    if aprovar {
        std::fs::create_dir_all(base)?;
        for (nome, s) in &linhas {
            match s {
                Situacao::SumiuDaTela => std::fs::remove_file(base.join(nome))?,
                Situacao::Igual { .. } => {}
                _ => {
                    std::fs::copy(saida.join(nome), base.join(nome))?;
                }
            }
        }
        println!(
            "{} foto(s) aprovada(s) gravada(s) ou removida(s) em {}",
            problemas.len(),
            base.display()
        );
        return Ok(());
    }
    if imprimir {
        for nome in &problemas {
            let arquivo = saida.join(nome);
            if arquivo.exists() {
                imprimir_no_log(nome, &std::fs::read(arquivo)?);
            }
        }
    }
    if primeira_rodada {
        println!(
            "primeira rodada: {} não existe, nada a comparar; gere a base com --aprovar ou \
             --do-log",
            base.display()
        );
        return Ok(());
    }
    if !problemas.is_empty() {
        bail!(
            "{} tela(s) diferente(s) da foto aprovada, sem foto ou com foto sobrando (veja \
             comparacao.md e diff-*.png). Se a \
             mudança é de propósito: `cargo xtask capturas --dist apps/zylos-cockpit/dist \
             --comparar {} --aprovar` e commite as fotos.",
            problemas.len(),
            base.display()
        );
    }
    Ok(())
}

fn abrir(p: &Path) -> Result<image::RgbaImage> {
    Ok(image::open(p)
        .with_context(|| format!("abrir {}", p.display()))?
        .to_rgba8())
}

fn pngs(pasta: &Path) -> Result<Vec<String>> {
    if !pasta.exists() {
        return Ok(Vec::new());
    }
    let mut v = Vec::new();
    for e in std::fs::read_dir(pasta)? {
        let nome = e?.file_name().to_string_lossy().into_owned();
        if nome.ends_with(".png") {
            v.push(nome);
        }
    }
    v.sort();
    Ok(v)
}

fn relatorio(linhas: &[(String, Situacao)]) -> String {
    let mut s = String::from(
        "# Telas comparadas com a foto aprovada\n\n| Tela | Resultado | Pixels mudados | \
         Suavização de fonte | Ruído (até 2 níveis) |\n|---|---|---|---|---|\n",
    );
    for (nome, sit) in linhas {
        let (resultado, dif, suav, ruido) = match sit {
            Situacao::Igual { suavizacao, ruido } => ("igual", 0, *suavizacao, *ruido),
            Situacao::Mudou {
                diferentes,
                suavizacao,
                ruido,
            } => ("MUDOU", *diferentes, *suavizacao, *ruido),
            Situacao::TamanhoDiferente => ("MUDOU (tamanho)", 0, 0, 0),
            Situacao::SemFotoAprovada => ("sem foto aprovada", 0, 0, 0),
            Situacao::SumiuDaTela => ("foto aprovada sem tela", 0, 0, 0),
        };
        s.push_str(&format!(
            "| {nome} | {resultado} | {dif} | {suav} | {ruido} |\n"
        ));
    }
    s
}

/// Escreve a captura no log em base64, em linhas curtas, entre marcas.
fn imprimir_no_log(nome: &str, png: &[u8]) {
    let b64 = base64::engine::general_purpose::STANDARD.encode(png);
    println!("{INICIO}{nome}");
    for pedaco in b64.as_bytes().chunks(76) {
        println!("{}", String::from_utf8_lossy(pedaco));
    }
    println!("{FIM}");
}

/// Lê um log do CI (cada linha pode vir com a hora na frente) e grava em `base` as capturas
/// impressas por `--imprimir-novas`.
pub fn extrair_do_log(log: &Path, base: &Path) -> Result<()> {
    let texto = std::fs::read_to_string(log).with_context(|| format!("ler {}", log.display()))?;
    let capturas = capturas_do_log(&texto)?;
    if capturas.is_empty() {
        bail!("nenhuma captura ({INICIO}...) em {}", log.display());
    }
    std::fs::create_dir_all(base)?;
    for (nome, png) in &capturas {
        std::fs::write(base.join(nome), png)?;
        println!("{nome}: {} bytes", png.len());
    }
    println!(
        "{} foto(s) gravada(s) em {}",
        capturas.len(),
        base.display()
    );
    Ok(())
}

fn capturas_do_log(texto: &str) -> Result<Vec<(String, Vec<u8>)>> {
    let mut v = Vec::new();
    let mut atual: Option<(String, String)> = None;
    for linha in texto.lines() {
        if let Some(i) = linha.find(INICIO) {
            let nome = linha[i + INICIO.len()..].trim().to_string();
            // Só um nome de arquivo simples: nada de pastas vindas do log.
            if nome.contains(['/', '\\']) || !nome.ends_with(".png") {
                bail!("nome de captura inválido no log: {nome}");
            }
            atual = Some((nome, String::new()));
        } else if linha.contains(FIM) {
            if let Some((nome, b64)) = atual.take() {
                let png = base64::engine::general_purpose::STANDARD
                    .decode(&b64)
                    .with_context(|| format!("base64 de {nome}"))?;
                v.push((nome, png));
            }
        } else if let Some((_, b64)) = atual.as_mut() {
            // O log do GitHub põe a hora antes do texto: fica só o último pedaço da linha.
            b64.push_str(linha.split_whitespace().last().unwrap_or_default());
        }
    }
    Ok(v)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn log_do_ci_volta_a_ser_imagem() {
        let png = b"\x89PNG qualquer coisa".to_vec();
        let b64 = base64::engine::general_purpose::STANDARD.encode(&png);
        let (a, b) = b64.split_at(8);
        let log = format!(
            "2026-12-15T10:00:00.1Z {INICIO}chat-claro.png\n2026-12-15T10:00:00.2Z {a}\n\
             2026-12-15T10:00:00.3Z {b}\n2026-12-15T10:00:00.4Z {FIM}\n"
        );
        let v = capturas_do_log(&log).unwrap();
        assert_eq!(v, vec![("chat-claro.png".to_string(), png)]);
    }

    #[test]
    fn nome_com_pasta_no_log_e_recusado() {
        let log = format!("{INICIO}../Cargo.png\nAAAA\n{FIM}\n");
        assert!(capturas_do_log(&log).is_err());
    }

    #[test]
    fn sem_pasta_base_e_a_primeira_rodada_e_passa() {
        let dir = std::env::temp_dir().join(format!("zylos-primeira-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let branca = image::RgbaImage::from_pixel(2, 2, image::Rgba([255, 255, 255, 255]));
        branca.save(dir.join("chat-claro.png")).unwrap();
        let nomes = vec!["chat-claro.png".to_string()];
        conferir(&dir, &dir.join("nao-existe"), &nomes, false, false).unwrap();
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn tela_mudada_falha_e_aprovar_atualiza_a_foto() {
        let dir = std::env::temp_dir().join(format!("zylos-comparacao-{}", std::process::id()));
        let (saida, base) = (dir.join("saida"), dir.join("base"));
        std::fs::create_dir_all(&saida).unwrap();
        std::fs::create_dir_all(&base).unwrap();
        let branca = image::RgbaImage::from_pixel(6, 6, image::Rgba([255, 255, 255, 255]));
        let mut mudada = branca.clone();
        mudada.put_pixel(3, 3, image::Rgba([0, 0, 0, 255]));
        branca.save(base.join("chat-claro.png")).unwrap();
        branca.save(base.join("velha-claro.png")).unwrap();
        mudada.save(saida.join("chat-claro.png")).unwrap();
        let nomes = vec!["chat-claro.png".to_string()];

        let erro = conferir(&saida, &base, &nomes, false, false).unwrap_err();
        assert!(erro.to_string().contains("2 tela(s)"), "{erro}");
        assert!(saida.join("diff-chat-claro.png").exists());

        conferir(&saida, &base, &nomes, true, false).unwrap();
        assert!(!base.join("velha-claro.png").exists());
        conferir(&saida, &base, &nomes, false, false).unwrap();
        std::fs::remove_dir_all(dir).ok();
    }
}
