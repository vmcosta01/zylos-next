//! F59.3: compara as capturas da rodada com as fotos aprovadas (`--comparar PASTA`).

use std::path::Path;

use anyhow::{bail, Context, Result};
use base64::Engine;

use super::procedencia::{self, Origem};
use crate::imagem_diff;

/// Como conferir (F59.3 + F62.9).
pub struct Opcoes {
    /// `--aprovar --execucao N`: a base passa a ser esta rodada, com a procedência da execução N.
    pub aprovar: Option<u64>,
    /// `--imprimir-novas`: capturas que mudaram vão para o log, com a linha de procedência.
    pub imprimir: bool,
    /// `--taxa-maxima PCT`: tela com até PCT% dos pixels mudados conta como igual (para
    /// comparar fotos de outro sistema, onde a fonte nunca sai idêntica). Sem ela, zero.
    pub taxa_maxima: f64,
    /// De onde vêm as capturas desta rodada.
    pub origem: Origem,
}

/// Marca de início de uma captura impressa no log (`--imprimir-novas`); o fim é [`FIM`].
const INICIO: &str = "=== zylos-captura ";
const FIM: &str = "=== fim-zylos-captura";

#[derive(Debug, PartialEq)]
enum Situacao {
    Igual {
        suavizacao: u64,
        ruido: u64,
        /// Pixels mudados em % da tela (zero, ou até `--taxa-maxima`).
        taxa: f64,
    },
    Mudou {
        diferentes: u64,
        suavizacao: u64,
        ruido: u64,
        taxa: f64,
    },
    TamanhoDiferente,
    SemFotoAprovada,
    SumiuDaTela,
}

/// Compara `nomes` (capturas em `saida`) com as fotos de `base`; grava `diff-*.png` e
/// `comparacao.md` em `saida`. Com `aprovar`, a base passa a ser esta rodada. Sem a pasta
/// `base`, é a primeira rodada: nada a comparar, então passa (com `imprimir`, as capturas
/// vão para o log, de onde `--do-log` as grava como base).
pub fn conferir(saida: &Path, base: &Path, nomes: &[String], op: &Opcoes) -> Result<()> {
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
            let taxa = c.diferentes as f64 * 100.0 / (f64::from(a.width() * a.height())).max(1.0);
            if c.tamanho_diferente {
                Situacao::TamanhoDiferente
            } else if c.diferentes == 0 || taxa <= op.taxa_maxima {
                Situacao::Igual {
                    suavizacao: c.suavizacao,
                    ruido: c.ruido,
                    taxa,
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
                    taxa,
                }
            }
        };
        linhas.push((nome.clone(), situacao));
    }
    let aprovadas = pngs(base)?;
    for velha in &aprovadas {
        if !nomes.contains(velha) {
            linhas.push((velha.clone(), Situacao::SumiuDaTela));
        }
    }
    // F62.9: foto aprovada só muda por promoção, com a procedência registrada.
    let sem_procedencia = if primeira_rodada {
        Vec::new()
    } else {
        procedencia::problemas(base, &aprovadas)?
    };

    let mut relatorio = relatorio(&linhas);
    if !sem_procedencia.is_empty() {
        relatorio.push_str("\n## Procedência\n\n");
        for p in &sem_procedencia {
            relatorio.push_str(&format!("- {p}\n"));
        }
    }
    std::fs::write(saida.join("comparacao.md"), &relatorio)?;
    print!("{relatorio}");
    let problemas: Vec<&String> = linhas
        .iter()
        .filter(|(_, s)| !matches!(s, Situacao::Igual { .. }))
        .map(|(n, _)| n)
        .collect();

    if let Some(execucao) = op.aprovar {
        std::fs::create_dir_all(base)?;
        let mut promovidas = Vec::new();
        for (nome, s) in &linhas {
            match s {
                Situacao::SumiuDaTela => {
                    std::fs::remove_file(base.join(nome))?;
                    promovidas.push((nome.clone(), None));
                }
                // Igual (ou dentro da taxa) fica a foto que já estava, com a procedência dela.
                Situacao::Igual { .. } => {}
                _ => {
                    let png = std::fs::read(saida.join(nome))?;
                    std::fs::write(base.join(nome), &png)?;
                    promovidas.push((nome.clone(), Some(png)));
                }
            }
        }
        procedencia::promover(base, &promovidas, &op.origem, execucao)?;
        println!(
            "{} foto(s) aprovada(s) gravada(s) ou removida(s) em {}, procedência da execução \
             {execucao} ({})",
            promovidas.len(),
            base.display(),
            op.origem.maquina
        );
        return Ok(());
    }
    if op.imprimir {
        if !problemas.is_empty() {
            println!("{}", op.origem.para_log());
        }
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
    if !sem_procedencia.is_empty() {
        bail!(
            "{} foto(s) aprovada(s) sem procedência ou trocada(s) sem promoção (veja \
             comparacao.md). Foto aprovada só muda com `--do-log LOG --execucao N` (ou \
             `--aprovar --execucao N`).",
            sem_procedencia.len()
        );
    }
    if !problemas.is_empty() {
        bail!(
            "{} tela(s) diferente(s) da foto aprovada, sem foto ou com foto sobrando (veja \
             comparacao.md e diff-*.png). Se a \
             mudança é de propósito: `cargo xtask capturas --dist apps/zylos-cockpit/dist \
             --comparar {} --aprovar --execucao N` e commite as fotos.",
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
         Taxa (%) | Suavização de fonte | Ruído (até 2 níveis) |\n|---|---|---|---|---|---|\n",
    );
    for (nome, sit) in linhas {
        let (resultado, dif, taxa, suav, ruido) = match sit {
            Situacao::Igual {
                suavizacao,
                ruido,
                taxa,
            } => ("igual", 0, *taxa, *suavizacao, *ruido),
            Situacao::Mudou {
                diferentes,
                suavizacao,
                ruido,
                taxa,
            } => ("MUDOU", *diferentes, *taxa, *suavizacao, *ruido),
            Situacao::TamanhoDiferente => ("MUDOU (tamanho)", 0, 0.0, 0, 0),
            Situacao::SemFotoAprovada => ("sem foto aprovada", 0, 0.0, 0, 0),
            Situacao::SumiuDaTela => ("foto aprovada sem tela", 0, 0.0, 0, 0),
        };
        s.push_str(&format!(
            "| {nome} | {resultado} | {dif} | {taxa:.3} | {suav} | {ruido} |\n"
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
/// impressas por `--imprimir-novas`, com a procedência do log e o número da `execucao` de onde
/// ele veio (F62.9: é a promoção manual).
pub fn extrair_do_log(log: &Path, base: &Path, execucao: u64) -> Result<()> {
    let texto = std::fs::read_to_string(log).with_context(|| format!("ler {}", log.display()))?;
    let capturas = capturas_do_log(&texto)?;
    if capturas.is_empty() {
        bail!("nenhuma captura ({INICIO}...) em {}", log.display());
    }
    let origem = texto.lines().find_map(Origem::do_log).with_context(|| {
        format!(
            "{} não tem a linha de procedência ({}...): o log é de antes da F62.9?",
            log.display(),
            procedencia::MARCA_LOG
        )
    })?;
    std::fs::create_dir_all(base)?;
    let mut promovidas = Vec::new();
    for (nome, png) in capturas {
        std::fs::write(base.join(&nome), &png)?;
        println!("{nome}: {} bytes", png.len());
        promovidas.push((nome, Some(png)));
    }
    procedencia::promover(base, &promovidas, &origem, execucao)?;
    println!(
        "{} foto(s) gravada(s) em {}, procedência: execução {execucao}, commit {}, {}, {}",
        promovidas.len(),
        base.display(),
        origem.commit,
        origem.maquina,
        origem.navegador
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
        conferir(&dir, &dir.join("nao-existe"), &nomes, &op(None, 0.0)).unwrap();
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

        let fotos = |nomes: &[&str]| -> Vec<(String, Option<Vec<u8>>)> {
            nomes
                .iter()
                .map(|n| (n.to_string(), Some(std::fs::read(base.join(n)).unwrap())))
                .collect()
        };
        procedencia::promover(
            &base,
            &fotos(&["chat-claro.png", "velha-claro.png"]),
            &op(None, 0.0).origem,
            1,
        )
        .unwrap();

        let erro = conferir(&saida, &base, &nomes, &op(None, 0.0)).unwrap_err();
        assert!(erro.to_string().contains("2 tela(s)"), "{erro}");
        assert!(saida.join("diff-chat-claro.png").exists());
        // 1 pixel em 36 = 2,8%: com taxa máxima de 3% a tela conta como igual (outro sistema),
        // mas a foto que sumiu da tela continua reprovando.
        let erro = conferir(&saida, &base, &nomes, &op(None, 3.0)).unwrap_err();
        assert!(erro.to_string().contains("1 tela(s)"), "{erro}");

        conferir(&saida, &base, &nomes, &op(Some(42), 0.0)).unwrap();
        assert!(!base.join("velha-claro.png").exists());
        let p = procedencia::ler(&base).unwrap();
        assert_eq!(p.len(), 1);
        assert_eq!(p["chat-claro.png"].execucao, 42);
        conferir(&saida, &base, &nomes, &op(None, 0.0)).unwrap();

        // Foto aprovada trocada sem promoção reprova, mesmo igual à tela.
        mudada.save(base.join("chat-claro.png")).unwrap();
        std::fs::remove_file(base.join(procedencia::ARQUIVO)).unwrap();
        let erro = conferir(&saida, &base, &nomes, &op(None, 0.0)).unwrap_err();
        assert!(erro.to_string().contains("sem procedência"), "{erro}");
        std::fs::remove_dir_all(dir).ok();
    }

    fn op(aprovar: Option<u64>, taxa_maxima: f64) -> Opcoes {
        Opcoes {
            aprovar,
            imprimir: false,
            taxa_maxima,
            origem: Origem {
                commit: "abc".into(),
                maquina: "ubuntu24 20261129.29.1".into(),
                navegador: "Chrome/159".into(),
            },
        }
    }

    #[test]
    fn do_log_exige_a_procedencia_e_grava_a_linha() {
        let dir = std::env::temp_dir().join(format!("zylos-do-log-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let png = b"\x89PNG foto".to_vec();
        let b64 = base64::engine::general_purpose::STANDARD.encode(&png);
        let capturas = format!("{INICIO}chat-claro.png\n{b64}\n{FIM}\n");
        let log = dir.join("log.txt");
        std::fs::write(&log, &capturas).unwrap();
        let base = dir.join("base");
        let erro = extrair_do_log(&log, &base, 9).unwrap_err();
        assert!(erro.to_string().contains("procedência"), "{erro}");

        let origem = op(None, 0.0).origem;
        std::fs::write(&log, format!("{}\n{capturas}", origem.para_log())).unwrap();
        extrair_do_log(&log, &base, 9).unwrap();
        let p = procedencia::ler(&base).unwrap();
        assert_eq!(p["chat-claro.png"].execucao, 9);
        assert_eq!(p["chat-claro.png"].origem, origem);
        assert_eq!(p["chat-claro.png"].sha256, procedencia::sha256(&png));
        std::fs::remove_dir_all(dir).ok();
    }
}
