//! F59.3: compara as capturas da rodada com as fotos aprovadas (`--comparar PASTA`).

use std::path::Path;

use anyhow::{bail, Context, Result};
use base64::Engine;

use super::procedencia::{self, Procedencia};
use crate::imagem_diff;

/// Marca de início de uma captura impressa no log (`--imprimir-novas`); o fim é [`FIM`].
const INICIO: &str = "=== zylos-captura ";
const FIM: &str = "=== fim-zylos-captura";
/// Marcas da procedência da rodada no log (62.9), para `--do-log` gravá-la junto das fotos.
const PROC_INICIO: &str = "=== zylos-procedencia";
const PROC_FIM: &str = "=== fim-zylos-procedencia";
/// Entre sistemas diferentes (fotos aprovadas no Linux, rodada no Windows, por exemplo) a
/// fonte nunca sai igual pixel a pixel: até esta fração de pixels mudados a tela conta como
/// parecida (62.9).
const TAXA_ENTRE_SISTEMAS: f64 = 0.01;
/// No mesmo sistema, o Chrome sem GPU ainda pinta alguns pixels de borda (cantos arredondados,
/// sombras) diferente de uma rodada para outra: duas rodadas seguidas da mesma versão deram até
/// 4 pixels soltos numa tela de 1280×800. Até este número a tela conta como parecida.
const PIXELS_SOLTOS_MESMO_SISTEMA: u64 = 8;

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
    /// Sistema diferente do das fotos aprovadas e poucos pixels mudados: passa.
    Parecida {
        taxa: f64,
    },
    TamanhoDiferente,
    SemFotoAprovada,
    SumiuDaTela,
}

/// Compara `nomes` (capturas em `saida`) com as fotos de `base`; grava `diff-*.png` e
/// `comparacao.md` em `saida`. Com `aprovar`, a base passa a ser esta rodada. Sem a pasta
/// `base`, é a primeira rodada: nada a comparar, então passa (com `imprimir`, as capturas
/// vão para o log, de onde `--do-log` as grava como base). `agora` é a procedência desta
/// rodada; `execucao` (obrigatória com `aprovar`) é o número da execução do CI que vira foto
/// aprovada.
pub fn conferir(
    saida: &Path,
    base: &Path,
    nomes: &[String],
    agora: &Procedencia,
    execucao: Option<&str>,
    aprovar: bool,
    imprimir: bool,
) -> Result<()> {
    if aprovar && execucao.is_none() {
        bail!(
            "a foto aprovada só muda por promoção com o número da execução do CI: passe \
             --execucao N"
        );
    }
    let primeira_rodada = !base.exists();
    let aprovadas = procedencia::ler(base);
    let entre_sistemas = aprovadas
        .as_ref()
        .is_some_and(|p| p.sistema != agora.sistema);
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
            } else if (!entre_sistemas && c.diferentes <= PIXELS_SOLTOS_MESMO_SISTEMA)
                || (entre_sistemas
                    && (c.diferentes as f64 / f64::from((a.width() * a.height()).max(1)))
                        <= TAXA_ENTRE_SISTEMAS)
            {
                Situacao::Parecida {
                    taxa: c.diferentes as f64 / f64::from((a.width() * a.height()).max(1)),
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

    let mut cabecalho = format!(
        "Fotos aprovadas: {}\n\nEsta rodada: {}\n",
        aprovadas
            .as_ref()
            .map_or("sem procedência".to_string(), procedencia::resumo),
        procedencia::resumo(agora)
    );
    let mudou = aprovadas
        .as_ref()
        .map(|p| procedencia::maquina_mudou(p, agora))
        .unwrap_or_default();
    if !mudou.is_empty() {
        let aviso = format!(
            "⚠️ A máquina do CI mudou ({}): as diferenças podem vir da máquina, não do código.",
            mudou.join("; ")
        );
        cabecalho.push_str(&format!("\n{aviso}\n"));
        eprintln!("{aviso}");
    }
    let relatorio = relatorio(&cabecalho, &linhas);
    std::fs::write(saida.join("comparacao.md"), &relatorio)?;
    print!("{relatorio}");
    let problemas: Vec<&String> = linhas
        .iter()
        .filter(|(_, s)| !matches!(s, Situacao::Igual { .. } | Situacao::Parecida { .. }))
        .map(|(n, _)| n)
        .collect();

    if aprovar {
        std::fs::create_dir_all(base)?;
        for (nome, s) in &linhas {
            match s {
                Situacao::SumiuDaTela => std::fs::remove_file(base.join(nome))?,
                Situacao::Igual { .. } => {}
                // Parecida também vira foto aprovada: a procedência gravada abaixo passa a ser
                // a deste sistema, e a foto do sistema antigo falharia na próxima rodada.
                _ => {
                    std::fs::copy(saida.join(nome), base.join(nome))?;
                }
            }
        }
        procedencia::gravar(
            base,
            &Procedencia {
                execucao: execucao.map(str::to_string),
                ..agora.clone()
            },
        )?;
        println!(
            "{} foto(s) aprovada(s) gravada(s) ou removida(s) em {}",
            problemas.len(),
            base.display()
        );
        return Ok(());
    }
    if imprimir {
        println!("{PROC_INICIO}");
        println!("{}", serde_json::to_string(agora)?);
        println!("{PROC_FIM}");
        // As parecidas também vão: promovidas pelo `--do-log`, a base fica toda do novo sistema.
        let parecidas = linhas
            .iter()
            .filter(|(_, s)| matches!(s, Situacao::Parecida { .. }))
            .map(|(n, _)| n);
        for nome in problemas.iter().copied().chain(parecidas) {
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

fn relatorio(cabecalho: &str, linhas: &[(String, Situacao)]) -> String {
    let mut s = format!("# Telas comparadas com a foto aprovada\n\n{cabecalho}\n");
    s.push_str(
        "| Tela | Resultado | Pixels mudados | \
         Suavização de fonte | Ruído (até 2 níveis) |\n|---|---|---|---|---|\n",
    );
    for (nome, sit) in linhas {
        let parecida;
        let (resultado, dif, suav, ruido) = match sit {
            Situacao::Igual { suavizacao, ruido } => ("igual", 0, *suavizacao, *ruido),
            Situacao::Mudou {
                diferentes,
                suavizacao,
                ruido,
            } => ("MUDOU", *diferentes, *suavizacao, *ruido),
            Situacao::Parecida { taxa } => {
                parecida = format!("parecida ({:.2}%)", taxa * 100.0).replace('.', ",");
                (parecida.as_str(), 0, 0, 0)
            }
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
/// impressas por `--imprimir-novas`, com a procedência da rodada marcada com a `execucao`
/// de onde vieram (a promoção manual do 62.9).
pub fn extrair_do_log(log: &Path, base: &Path, execucao: &str) -> Result<()> {
    let texto = std::fs::read_to_string(log).with_context(|| format!("ler {}", log.display()))?;
    let capturas = capturas_do_log(&texto)?;
    if capturas.is_empty() {
        bail!("nenhuma captura ({INICIO}...) em {}", log.display());
    }
    let origem = procedencia_do_log(&texto)
        .with_context(|| format!("sem procedência ({PROC_INICIO}) em {}", log.display()))?;
    std::fs::create_dir_all(base)?;
    procedencia::gravar(
        base,
        &Procedencia {
            execucao: Some(execucao.to_string()),
            ..origem
        },
    )?;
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

fn procedencia_do_log(texto: &str) -> Option<Procedencia> {
    let mut linhas = texto
        .lines()
        .skip_while(|l| !l.contains(PROC_INICIO))
        .skip(1);
    let linha = linhas.next()?;
    // Como nas capturas, o log do GitHub põe a hora antes: o JSON começa no primeiro `{`.
    serde_json::from_str(&linha[linha.find('{')?..]).ok()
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

    fn rodada(sistema: &str) -> Procedencia {
        Procedencia {
            commit: "abc1234".into(),
            imagem: "ubuntu24/1".into(),
            sistema: sistema.into(),
            navegador: "Chrome/159".into(),
            execucao: None,
        }
    }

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
        conferir(
            &dir,
            &dir.join("nao-existe"),
            &nomes,
            &rodada("linux"),
            None,
            false,
            false,
        )
        .unwrap();
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn tela_mudada_falha_e_aprovar_atualiza_a_foto() {
        let dir = std::env::temp_dir().join(format!("zylos-comparacao-{}", std::process::id()));
        let (saida, base) = (dir.join("saida"), dir.join("base"));
        std::fs::create_dir_all(&saida).unwrap();
        std::fs::create_dir_all(&base).unwrap();
        let branca = image::RgbaImage::from_pixel(6, 6, image::Rgba([255, 255, 255, 255]));
        // 9 pixels mudados: passa dos pixels soltos tolerados no mesmo sistema.
        let mut mudada = branca.clone();
        for x in 2..5 {
            for y in 2..5 {
                mudada.put_pixel(x, y, image::Rgba([0, 0, 0, 255]));
            }
        }
        branca.save(base.join("chat-claro.png")).unwrap();
        branca.save(base.join("velha-claro.png")).unwrap();
        mudada.save(saida.join("chat-claro.png")).unwrap();
        let nomes = vec!["chat-claro.png".to_string()];

        let agora = rodada("linux");
        let erro = conferir(&saida, &base, &nomes, &agora, None, false, false).unwrap_err();
        assert!(erro.to_string().contains("2 tela(s)"), "{erro}");
        assert!(saida.join("diff-chat-claro.png").exists());

        // Aprovar sem o número da execução é recusado.
        assert!(conferir(&saida, &base, &nomes, &agora, None, true, false).is_err());
        conferir(&saida, &base, &nomes, &agora, Some("42"), true, false).unwrap();
        assert!(!base.join("velha-claro.png").exists());
        assert_eq!(
            procedencia::ler(&base).unwrap().execucao.as_deref(),
            Some("42")
        );
        conferir(&saida, &base, &nomes, &agora, None, false, false).unwrap();

        // Em outro sistema, 1 pixel de 36 (2,8%) passa do limite; numa tela maior, não.
        let mut outro = rodada("windows");
        outro.navegador = "Chrome/160".into();
        mudada.put_pixel(1, 1, image::Rgba([0, 0, 0, 255]));
        mudada.save(saida.join("chat-claro.png")).unwrap();
        assert!(conferir(&saida, &base, &nomes, &outro, None, false, false).is_err());
        let relatorio = std::fs::read_to_string(saida.join("comparacao.md")).unwrap();
        assert!(
            relatorio.contains("navegador: Chrome/159 → Chrome/160"),
            "{relatorio}"
        );
        let grande = image::RgbaImage::from_pixel(20, 20, image::Rgba([255, 255, 255, 255]));
        let mut quase = grande.clone();
        quase.put_pixel(3, 3, image::Rgba([0, 0, 0, 255]));
        grande.save(base.join("chat-claro.png")).unwrap();
        quase.save(saida.join("chat-claro.png")).unwrap();
        conferir(&saida, &base, &nomes, &outro, None, false, false).unwrap();
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn no_mesmo_sistema_poucos_pixels_soltos_passam() {
        let dir = std::env::temp_dir().join(format!("zylos-soltos-{}", std::process::id()));
        let (saida, base) = (dir.join("saida"), dir.join("base"));
        std::fs::create_dir_all(&saida).unwrap();
        std::fs::create_dir_all(&base).unwrap();
        let agora = rodada("linux");
        procedencia::gravar(&base, &agora).unwrap();
        let tela = image::RgbaImage::from_pixel(40, 40, image::Rgba([255, 255, 255, 255]));
        tela.save(base.join("chat-claro.png")).unwrap();
        let nomes = vec!["chat-claro.png".to_string()];
        let mut soltos = tela.clone();
        for i in 0..PIXELS_SOLTOS_MESMO_SISTEMA as u32 {
            soltos.put_pixel(i * 4, 7, image::Rgba([0, 0, 0, 255]));
        }
        soltos.save(saida.join("chat-claro.png")).unwrap();
        conferir(&saida, &base, &nomes, &agora, None, false, false).unwrap();
        soltos.put_pixel(39, 39, image::Rgba([0, 0, 0, 255]));
        soltos.save(saida.join("chat-claro.png")).unwrap();
        assert!(conferir(&saida, &base, &nomes, &agora, None, false, false).is_err());
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn do_log_grava_a_procedencia_com_a_execucao() {
        let dir = tempfile::tempdir().unwrap();
        let png = b"\x89PNG".to_vec();
        let b64 = base64::engine::general_purpose::STANDARD.encode(&png);
        let json = serde_json::to_string(&rodada("linux")).unwrap();
        let log = format!(
            "T1 {PROC_INICIO}\nT2 {json}\nT3 {PROC_FIM}\nT4 {INICIO}chat-claro.png\nT5 {b64}\n\
             T6 {FIM}\n"
        );
        let arquivo = dir.path().join("log.txt");
        std::fs::write(&arquivo, log).unwrap();
        let base = dir.path().join("base");
        extrair_do_log(&arquivo, &base, "777").unwrap();
        let p = procedencia::ler(&base).unwrap();
        assert_eq!(p.execucao.as_deref(), Some("777"));
        assert_eq!(p.sistema, "linux");
        assert_eq!(std::fs::read(base.join("chat-claro.png")).unwrap(), png);
    }

    /// As fotos aprovadas do repositório só entram com a execução do CI que as gerou.
    #[test]
    fn fotos_aprovadas_tem_procedencia() {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/capturas-base");
        if base.exists() {
            let p = procedencia::ler(&base).expect("docs/capturas-base sem procedencia.json");
            assert!(p.execucao.is_some(), "foto aprovada sem número de execução");
        }
    }
}
