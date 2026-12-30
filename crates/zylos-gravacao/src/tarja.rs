//! Cobre dados sigilosos nas fotos e nos textos. O preto é pintado no próprio PNG: não há camada
//! para tirar. `tarja.json`, ao lado da pasta `fotos`, guarda quais fotos já foram conferidas.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;

use image::imageops::resize;
use image::{DynamicImage, GenericImage, GenericImageView, Rgba};
use regex::Regex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

use zylos_egress::varredura::{trechos_no_texto, Segredos, Tipo};

use crate::midia::rodar;
use crate::Erro;

/// Retângulo em pontos da imagem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Area {
    pub x: u32,
    pub y: u32,
    pub largura: u32,
    pub altura: u32,
}

impl Area {
    fn toca(&self, outra: &Area) -> bool {
        self.x < outra.x + outra.largura
            && outra.x < self.x + self.largura
            && self.y < outra.y + outra.altura
            && outra.y < self.y + self.altura
    }
}

/// O que saiu da conferência de uma pasta.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Conferencia {
    pub fotos: usize,
    pub tarjadas: usize,
    pub areas: usize,
}

/// Uma palavra do OCR, já na escala da foto original.
#[derive(Debug, Clone, PartialEq)]
struct Palavra {
    bloco: u32,
    paragrafo: u32,
    linha: u32,
    x: u32,
    y: u32,
    largura: u32,
    altura: u32,
    texto: String,
}

/// Lê cada foto com o tesseract e cobre CPF, CNPJ, cartão, senha, chave, e-mail, telefone,
/// número de processo e os `nomes` dados.
pub fn conferir(
    tesseract: &Path,
    pasta: &Path,
    nomes: &[String],
    parar: &dyn Fn() -> bool,
) -> Result<Conferencia, Erro> {
    let mut conferencia = Conferencia::default();
    let mut hashes: BTreeMap<String, String> = BTreeMap::new();
    for nome in nomes_das_fotos(pasta)? {
        if parar() {
            return Err(Erro::Cancelado);
        }
        let foto = &pasta.join("fotos").join(&nome);
        let imagem = image::open(foto).map_err(|e| {
            Erro::Formato(format!(
                "{} não é uma foto que eu leia: {e}",
                foto.display()
            ))
        })?;
        let areas: Vec<Area> = ocr(tesseract, &imagem, parar)?
            .iter()
            .flat_map(|leitura| escolher(leitura, nomes))
            .collect();
        if !areas.is_empty() {
            let mut nova = imagem;
            for area in &areas {
                pintar(&mut nova, area);
            }
            salvar(&nova, foto)?;
            conferencia.tarjadas += 1;
        }
        conferencia.fotos += 1;
        // As duas leituras acham quase sempre os mesmos lugares: conta cada um uma vez.
        conferencia.areas += areas
            .iter()
            .enumerate()
            .filter(|(i, area)| !areas[..*i].iter().any(|outra| outra.toca(area)))
            .count();
        hashes.insert(nome, sha256_arquivo(foto)?);
    }
    gravar_hashes(pasta, &hashes)?;
    Ok(conferencia)
}

/// Cobre as áreas que a pessoa marcou à mão numa foto (`arquivo` como "foto-003.png").
pub fn cobrir(pasta: &Path, arquivo: &str, areas: &[Area]) -> Result<(), Erro> {
    let valido = arquivo.strip_suffix(".png").is_some_and(|nome| {
        !nome.is_empty()
            && nome
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    });
    if !valido {
        return Err(Erro::Formato(format!("nome de foto inválido: {arquivo}")));
    }
    let foto = pasta.join("fotos").join(arquivo);
    let imagem = image::open(&foto).map_err(|e| {
        Erro::Formato(format!(
            "{} não é uma foto que eu leia: {e}",
            foto.display()
        ))
    })?;
    let mut hashes = ler_hashes(pasta);
    // Uma foto que ninguém conferiu continua por conferir.
    let conferida = hashes.get(arquivo) == Some(&sha256_arquivo(&foto)?);
    let mut nova = imagem;
    for area in areas {
        pintar(&mut nova, area);
    }
    salvar(&nova, &foto)?;
    if conferida {
        hashes.insert(arquivo.to_string(), sha256_arquivo(&foto)?);
        gravar_hashes(pasta, &hashes)?;
    }
    Ok(())
}

/// A pessoa olhou as fotos e disse que podem sair como estão.
pub fn aceitar(pasta: &Path) -> Result<(), Erro> {
    let mut hashes: BTreeMap<String, String> = BTreeMap::new();
    for nome in nomes_das_fotos(pasta)? {
        let foto = pasta.join("fotos").join(&nome);
        hashes.insert(nome, sha256_arquivo(&foto)?);
    }
    gravar_hashes(pasta, &hashes)
}

/// Fotos que mudaram ou apareceram depois da última conferência, ou nunca passaram por ela.
pub fn sem_conferir(pasta: &Path) -> Result<Vec<String>, Erro> {
    let hashes = ler_hashes(pasta);
    let mut faltam = Vec::new();
    for nome in nomes_das_fotos(pasta)? {
        let foto = pasta.join("fotos").join(&nome);
        if hashes.get(&nome).map(String::as_str) != Some(sha256_arquivo(&foto)?.as_str()) {
            faltam.push(nome);
        }
    }
    Ok(faltam)
}

/// Os mesmos dados trocados por "\[retirado\]" num texto (roteiro ou guia). E-mail e telefone
/// ficam: um guia precisa do contato.
pub fn no_texto(texto: &str, nomes: &[String]) -> String {
    let mut saida = String::with_capacity(texto.len());
    let mut pos = 0;
    for (inicio, fim) in sigilosos(texto, nomes, true) {
        if inicio < pos {
            // Encosta no anterior: some junto com ele.
            pos = pos.max(fim);
            continue;
        }
        saida.push_str(&texto[pos..inicio]);
        saida.push_str("[retirado]");
        pos = fim;
    }
    saida.push_str(&texto[pos..]);
    saida
}

/// Amplia a foto 2x, e a lê nos dois modos do tesseract, cada leitura à parte.
fn ocr(
    tesseract: &Path,
    imagem: &DynamicImage,
    parar: &dyn Fn() -> bool,
) -> Result<Vec<Vec<Palavra>>, Erro> {
    let (largura, altura) = imagem.dimensions();
    let ampliada = resize(
        imagem,
        largura * 2,
        altura * 2,
        image::imageops::FilterType::Triangle,
    );
    let pasta = tempfile::tempdir()
        .map_err(|e| Erro::Falta(format!("não consegui criar pasta temporária: {e}")))?;
    let caminho = pasta.path().join("foto.png");
    ampliada
        .save_with_format(&caminho, image::ImageFormat::Png)
        .map_err(|e| Erro::Formato(format!("não consegui salvar a foto ampliada: {e}")))?;
    ["3", "11"]
        .iter()
        .map(|psm| ocr_um(tesseract, &caminho, psm, parar))
        .collect()
}

/// Uma passada do tesseract; se `-l por+eng` falhar, tenta sem `-l`.
fn ocr_um(
    tesseract: &Path,
    foto: &Path,
    psm: &str,
    parar: &dyn Fn() -> bool,
) -> Result<Vec<Palavra>, Erro> {
    let mut cmd = Command::new(tesseract);
    cmd.arg(foto).arg("stdout").arg("-l").arg("por+eng");
    cmd.arg("--psm").arg(psm).arg("tsv");
    match rodar(cmd, "tesseract", parar) {
        Ok((saida, _)) => Ok(ler_tsv(&String::from_utf8_lossy(&saida))),
        Err(Erro::Programa { .. }) => {
            let mut cmd = Command::new(tesseract);
            cmd.arg(foto).arg("stdout").arg("--psm").arg(psm).arg("tsv");
            let (saida, _) = rodar(cmd, "tesseract", parar)?;
            Ok(ler_tsv(&String::from_utf8_lossy(&saida)))
        }
        Err(e) => Err(e),
    }
}

/// Lê o TSV do tesseract e devolve as palavras na escala da foto original.
fn ler_tsv(tsv: &str) -> Vec<Palavra> {
    tsv.lines()
        .filter_map(|linha| {
            let colunas: Vec<&str> = linha.split('\t').collect();
            let numero = |i: usize| colunas.get(i)?.parse::<u32>().ok();
            let texto = colunas.get(11)?.trim();
            if texto.is_empty() {
                return None;
            }
            let certeza: f32 = colunas.get(10)?.parse().ok()?;
            if certeza < 0.0 {
                return None;
            }
            Some(Palavra {
                bloco: numero(2)?,
                paragrafo: numero(3)?,
                linha: numero(4)?,
                x: numero(6)? / 2,
                y: numero(7)? / 2,
                largura: numero(8)? / 2,
                altura: numero(9)? / 2,
                texto: texto.to_string(),
            })
        })
        .collect()
}

/// Escolhe as palavras a cobrir e junta as vizinhas da mesma linha numa área só.
fn escolher(palavras: &[Palavra], nomes: &[String]) -> Vec<Area> {
    let mut grupos: BTreeMap<(u32, u32, u32), Vec<&Palavra>> = BTreeMap::new();
    for palavra in palavras {
        grupos
            .entry((palavra.bloco, palavra.paragrafo, palavra.linha))
            .or_default()
            .push(palavra);
    }
    let mut areas = Vec::new();
    for grupo in grupos.values_mut() {
        grupo.sort_by_key(|p| p.x);
        let texto = grupo
            .iter()
            .map(|p| p.texto.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        let mut inicio = 0;
        let lugares: Vec<(usize, usize)> = grupo
            .iter()
            .map(|p| {
                let fim = inicio + p.texto.len();
                let par = (inicio, fim);
                inicio = fim + 1;
                par
            })
            .collect();
        let mut cobertas: Vec<bool> = vec![false; grupo.len()];
        for (a, b) in sigilosos(&texto, nomes, false) {
            for (coberta, (inicio, fim)) in cobertas.iter_mut().zip(&lugares) {
                *coberta |= a < *fim && b > *inicio;
            }
        }
        let mut i = 0;
        while i < grupo.len() {
            if !cobertas[i] {
                i += 1;
                continue;
            }
            let mut j = i + 1;
            while j < grupo.len() && cobertas[j] {
                j += 1;
            }
            // De todas as palavras: uma letra alta no meio passaria da altura das pontas.
            let juntas = &grupo[i..j];
            let menor = |f: fn(&Palavra) -> u32| juntas.iter().map(|p| f(p)).min().unwrap_or(0);
            let maior = |f: fn(&Palavra) -> u32| juntas.iter().map(|p| f(p)).max().unwrap_or(0);
            let x = menor(|p| p.x).saturating_sub(4);
            let y = menor(|p| p.y).saturating_sub(4);
            let x1 = maior(|p| p.x.saturating_add(p.largura)).saturating_add(4);
            let y1 = maior(|p| p.y.saturating_add(p.altura)).saturating_add(4);
            areas.push(Area {
                x,
                y,
                largura: x1.saturating_sub(x),
                altura: y1.saturating_sub(y),
            });
            i = j;
        }
    }
    areas
}

/// Onde estão os dados sigilosos do texto. `contatos` verdadeiro deixa e-mail e telefone.
fn sigilosos(texto: &str, nomes: &[String], contatos: bool) -> Vec<(usize, usize)> {
    let mut trechos: Vec<(usize, usize)> = trechos_no_texto(texto, &Segredos::novo())
        .into_iter()
        .filter(|(tipo, _, _)| !contatos || !matches!(tipo, Tipo::Email | Tipo::Telefone))
        .map(|(_, inicio, fim)| (inicio, fim))
        .collect();
    trechos.extend(PROCESSO.find_iter(texto).map(|m| (m.start(), m.end())));
    trechos.extend(
        SENHA
            .captures_iter(texto)
            .filter_map(|c| c.get(1))
            .map(|m| (m.start(), m.end())),
    );
    trechos.extend(trechos_nomes(texto, nomes));
    trechos.sort_unstable();
    trechos
}

/// Número de processo no padrão do CNJ (7-2.4.1.2.4 dígitos), com os espaços que o OCR inventa.
#[expect(clippy::unwrap_used, reason = "padrão fixo, provado pelos testes")]
static PROCESSO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b\d{7}\s*-\s*\d{2}\s*\.\s*\d{4}\s*\.\s*\d\s*\.\s*\d{2}\s*\.\s*\d{4}\b").unwrap()
});

/// O que vem depois de "senha:". O OCR troca os sinais ("Casa@2024" vira "CasaQ2024"), então aqui
/// não se exige cara de senha.
#[expect(clippy::unwrap_used, reason = "padrão fixo, provado pelos testes")]
static SENHA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b(?:senha|password|token|pin)\s*[:=]\s*(\S+)").unwrap());

/// Os trechos que são um dos `nomes`, ou um pedaço dele com 4 letras ou mais ("Silva"), por
/// palavras inteiras, sem ligar para acento nem maiúscula.
fn trechos_nomes(texto: &str, nomes: &[String]) -> Vec<(usize, usize)> {
    let palavras = palavras_norm(texto);
    let mut achados = Vec::new();
    for nome in nomes {
        let partes: Vec<String> = palavras_norm(nome).into_iter().map(|p| p.0).collect();
        if partes.iter().map(|p| p.chars().count()).sum::<usize>() < 3 {
            continue;
        }
        for janela in palavras.windows(partes.len()) {
            if janela.iter().zip(&partes).all(|(p, q)| p.0 == *q) {
                achados.push((janela[0].1, janela[janela.len() - 1].2));
            }
        }
        achados.extend(
            palavras
                .iter()
                .filter(|(p, _, _)| p.chars().count() >= 4 && partes.contains(p))
                .map(|(_, inicio, fim)| (*inicio, *fim)),
        );
    }
    achados
}

/// As palavras do texto, normalizadas, com os bytes de cada uma no original.
fn palavras_norm(texto: &str) -> Vec<(String, usize, usize)> {
    let mut palavras = Vec::new();
    let mut inicio: Option<usize> = None;
    for (i, c) in texto.char_indices() {
        if c.is_alphanumeric() {
            if inicio.is_none() {
                inicio = Some(i);
            }
        } else if let Some(a) = inicio.take() {
            palavras.push((normalizar(&texto[a..i]), a, i));
        }
    }
    if let Some(a) = inicio {
        palavras.push((normalizar(&texto[a..]), a, texto.len()));
    }
    palavras
}

/// Sem acento, sem maiúsculas e só com letras e números.
fn normalizar(texto: &str) -> String {
    texto
        .nfd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(|c| c.to_lowercase())
        .filter(|c| c.is_alphanumeric())
        .collect()
}

/// Pinta o retângulo de preto.
fn pintar(imagem: &mut DynamicImage, area: &Area) {
    let (largura, altura) = imagem.dimensions();
    let x1 = area.x.saturating_add(area.largura).min(largura);
    let y1 = area.y.saturating_add(area.altura).min(altura);
    for y in area.y..y1 {
        for x in area.x..x1 {
            imagem.put_pixel(x, y, Rgba([0, 0, 0, 255]));
        }
    }
}

/// Salva o PNG num temporário na mesma pasta e troca o original pelo `rename`.
fn salvar(imagem: &DynamicImage, destino: &Path) -> Result<(), Erro> {
    let pasta = destino.parent().unwrap_or_else(|| Path::new("."));
    let mut nome = destino
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("foto.png")
        .to_string();
    nome.push_str(".tmp");
    let temporario = pasta.join(nome);
    imagem
        .save_with_format(&temporario, image::ImageFormat::Png)
        .map_err(|e| Erro::Formato(format!("não consegui salvar {}: {e}", destino.display())))?;
    std::fs::rename(&temporario, destino).map_err(Erro::arquivo(destino))?;
    Ok(())
}

/// Os nomes dos PNG de `pasta/fotos`, em ordem.
pub fn nomes_das_fotos(pasta: &Path) -> Result<Vec<String>, Erro> {
    let pasta = pasta.join("fotos");
    let mut nomes = Vec::new();
    let itens = match std::fs::read_dir(&pasta) {
        // Gravação só de áudio não tem fotos.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(nomes),
        itens => itens.map_err(Erro::arquivo(&pasta))?,
    };
    for item in itens {
        let nome = item.map_err(Erro::arquivo(&pasta))?.file_name();
        nomes.extend(nome.into_string().ok().filter(|n| n.ends_with(".png")));
    }
    nomes.sort();
    Ok(nomes)
}

/// O sha256 em hexadecimal do arquivo.
fn sha256_arquivo(caminho: &Path) -> Result<String, Erro> {
    let bytes = std::fs::read(caminho).map_err(Erro::arquivo(caminho))?;
    let mut hash = Sha256::new();
    hash.update(&bytes);
    Ok(format!("{:x}", hash.finalize()))
}

/// Lê o `tarja.json`; ilegível vale como vazio.
fn ler_hashes(pasta: &Path) -> BTreeMap<String, String> {
    std::fs::read_to_string(pasta.join("tarja.json"))
        .ok()
        .and_then(|texto| serde_json::from_str(&texto).ok())
        .unwrap_or_default()
}

/// Grava o `tarja.json` num temporário na pasta e troca pelo `rename`.
fn gravar_hashes(pasta: &Path, hashes: &BTreeMap<String, String>) -> Result<(), Erro> {
    let destino = pasta.join("tarja.json");
    let temporario = pasta.join("tarja.json.tmp");
    let texto = serde_json::to_string(hashes)
        .map_err(|e| Erro::Formato(format!("não consegui montar o tarja.json: {e}")))?;
    std::fs::write(&temporario, texto).map_err(Erro::arquivo(&temporario))?;
    std::fs::rename(&temporario, &destino).map_err(Erro::arquivo(&destino))?;
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use image::{ImageBuffer, Rgb};

    fn palavra(x: u32, texto: &str) -> Palavra {
        Palavra {
            bloco: 1,
            paragrafo: 1,
            linha: 1,
            x,
            y: 10,
            largura: 40,
            altura: 12,
            texto: texto.to_string(),
        }
    }

    #[test]
    fn linha_com_cpf_cobre_a_palavra() {
        let palavras = vec![palavra(10, "CPF"), palavra(60, "529.982.247-25")];
        let areas = escolher(&palavras, &[]);
        assert_eq!(areas.len(), 1);
        assert_eq!(areas[0].x, 56);
        assert_eq!(areas[0].y, 6);
        assert_eq!(areas[0].largura, 48);
        assert_eq!(areas[0].altura, 20);
    }

    #[test]
    fn palavra_mais_alta_do_meio_fica_toda_coberta() {
        let mut alta = palavra(60, "Bártolo");
        (alta.y, alta.altura) = (2, 30);
        let palavras = [palavra(10, "ana"), alta, palavra(110, "souza")];
        let areas = escolher(&palavras, &["Ana Bártolo Souza".to_string()]);
        assert_eq!(areas.len(), 1);
        assert_eq!((areas[0].y, areas[0].altura), (0, 36));
    }

    #[test]
    fn senha_lida_errado_pelo_ocr_tambem_some() {
        let tsv = "level\tpage_num\tblock_num\tpar_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext\n\
                   4\t1\t1\t1\t1\t0\t120\t660\t400\t40\t-1\t\n\
                   5\t1\t1\t1\t1\t1\t120\t660\t120\t40\t96.06\tSenha:\n\
                   5\t1\t1\t1\t1\t2\t260\t660\t200\t40\t41.5\tCasaQ2024\n";
        let palavras = ler_tsv(tsv);
        assert_eq!(palavras.len(), 2);
        assert_eq!(
            escolher(&palavras, &[]),
            [Area {
                x: 126,
                y: 326,
                largura: 108,
                altura: 28
            }]
        );
    }

    #[test]
    fn processo_partido_pelo_ocr_monta() {
        let numero = format!(
            "{} - {} . {} . {} . {} . {}",
            "1234567", "12", "2026", "8", "08", "0001"
        );
        let palavras = vec![palavra(10, &numero)];
        let areas = escolher(&palavras, &[]);
        assert_eq!(areas.len(), 1);
    }

    #[test]
    fn nome_com_acento_e_so_o_sobrenome() {
        let palavras = vec![
            palavra(10, "JOSE"),
            palavra(60, "DA"),
            palavra(100, "SILVA,"),
        ];
        let areas = escolher(&palavras, &["José da Silva".to_string()]);
        assert_eq!(areas.len(), 1);
        let palavras = vec![palavra(10, "Silva")];
        let areas = escolher(&palavras, &["José da Silva".to_string()]);
        assert_eq!(areas.len(), 1);
    }

    #[test]
    fn linha_limpa_nao_cobre_nada() {
        let palavras = vec![palavra(10, "Olá"), palavra(60, "mundo")];
        let areas = escolher(&palavras, &[]);
        assert!(areas.is_empty());
    }

    #[test]
    fn cobrir_deixa_preto_dentro_e_igual_fora() {
        let pasta = tempfile::tempdir().unwrap();
        std::fs::create_dir(pasta.path().join("fotos")).unwrap();
        let foto = pasta.path().join("fotos/foto-001.png");
        let imagem = ImageBuffer::from_fn(20, 20, |_, _| Rgb([200u8, 200, 200]));
        imagem
            .save_with_format(&foto, image::ImageFormat::Png)
            .unwrap();
        cobrir(
            pasta.path(),
            "foto-001.png",
            &[Area {
                x: 5,
                y: 5,
                largura: 4,
                altura: 4,
            }],
        )
        .unwrap();
        let depois = image::open(&foto).unwrap().to_rgb8();
        assert_eq!(depois.get_pixel(6, 6), &Rgb([0, 0, 0]));
        assert_eq!(depois.get_pixel(0, 0), &Rgb([200u8, 200, 200]));
    }

    #[test]
    fn sem_conferir_acusa_foto_trocada_depois() {
        let pasta = tempfile::tempdir().unwrap();
        std::fs::create_dir(pasta.path().join("fotos")).unwrap();
        let foto = pasta.path().join("fotos/foto-001.png");
        let imagem = ImageBuffer::from_fn(10, 10, |_, _| Rgb([200u8, 200, 200]));
        imagem
            .save_with_format(&foto, image::ImageFormat::Png)
            .unwrap();
        aceitar(pasta.path()).unwrap();
        assert!(sem_conferir(pasta.path()).unwrap().is_empty());
        let outra = ImageBuffer::from_fn(10, 10, |_, _| Rgb([10u8, 10, 10]));
        outra
            .save_with_format(&foto, image::ImageFormat::Png)
            .unwrap();
        assert_eq!(
            sem_conferir(pasta.path()).unwrap(),
            vec!["foto-001.png".to_string()]
        );
    }

    #[test]
    fn no_texto_tira_cpf_e_nome_e_mantem_email() {
        let texto = "CPF 529.982.247-25 de José da Silva, contato ana@exemplo.com";
        let saida = no_texto(texto, &["José da Silva".to_string()]);
        assert!(!saida.contains("529.982.247-25"));
        assert!(!saida.contains("José"));
        assert!(saida.contains("ana@exemplo.com"));
    }
}
