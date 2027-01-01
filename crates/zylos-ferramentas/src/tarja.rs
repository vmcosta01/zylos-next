//! `documentos.tarjar_pdf` (F94.3): apaga nomes e números de um PDF, sem deixar cópia escondida.
//!
//! O `zylos-pdf` acha onde cada termo aparece, o OCR procura nas imagens, e uma peça do PdfCraft
//! (da storytold) apaga, dentro do sandbox. Depois o arquivo pronto é aberto de novo pelo
//! `zylos-pdf`: se o termo ainda estiver em qualquer canto, nada é gravado.

use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_pdf::{Caixa, Pagina, Pdf, Trecho};

use crate::plugins_wasm::{chamar_grande, Pacote};
use crate::{arquivos, Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

static PECA: Pacote = Pacote::grande(
    "tarja",
    include_bytes!("../../zylos-sandbox/tests/plugins/craft-tarja.wasm"),
);
const MAX_ARQUIVO: u64 = 200 * 1024 * 1024;
/// Pontos por polegada da página que vai para o OCR.
const OCR: f32 = 300.0;
/// Folga em volta do que o OCR leu, em pontos: a caixa dele passa rente às letras.
const FOLGA_OCR: f32 = 1.5;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pedido {
    arquivo: String,
    #[serde(default)]
    termos: Vec<String>,
    #[serde(default)]
    areas: Vec<Area>,
    destino: Option<String>,
    #[serde(default)]
    aceitar_imagem_sem_leitura: bool,
}

/// Um lugar da página apontado por quem pede; a primeira página é a 1.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Area {
    pagina: usize,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
}

/// O que há para apagar no arquivo.
#[derive(Default)]
struct Busca {
    /// Página, a partir de 0, e lugar.
    marcas: Vec<(usize, Caixa)>,
    /// Quantas vezes cada termo apareceu.
    vezes: Vec<usize>,
    /// Páginas com imagem lidas pelo OCR.
    lidas: Vec<usize>,
    /// Páginas com imagem que ninguém leu.
    sem_leitura: Vec<usize>,
}

pub struct TarjarPdf {
    perfil: Perfil,
}

impl TarjarPdf {
    pub fn nova() -> Self {
        let numero = json!({"type": "number"});
        let esquema = json!({
            "type": "object",
            "properties": {
                "arquivo": {"type": "string", "description": "Caminho relativo do PDF"},
                "termos": {
                    "type": "array", "items": {"type": "string"}, "maxItems": 200,
                    "description": "O que apagar em todas as páginas: nome, CPF, endereço"
                },
                "areas": {
                    "type": "array", "maxItems": 500,
                    "description": "Lugares a apagar (assinatura, foto), em pontos de 1/72 de \
                        polegada desde o canto de cima à esquerda; a primeira página é a 1",
                    "items": {
                        "type": "object",
                        "properties": {
                            "pagina": {"type": "integer", "minimum": 1},
                            "x0": numero, "y0": numero, "x1": numero, "y1": numero
                        },
                        "required": ["pagina", "x0", "y0", "x1", "y1"],
                        "additionalProperties": false
                    }
                },
                "destino": {
                    "type": "string",
                    "description": "Caminho relativo da cópia; sem ele, <nome>-tarjado.pdf"
                },
                "aceitar_imagem_sem_leitura": {
                    "type": "boolean",
                    "description": "Grava mesmo com imagem que o OCR não pôde ler; só depois de a \
                        pessoa conferir as páginas"
                }
            },
            "required": ["arquivo"],
            "additionalProperties": false
        });
        let mut perfil = Perfil::novo(
            "documentos.tarjar_pdf",
            "Apaga nomes, números ou áreas de um PDF e grava uma cópia com tarja preta no lugar. \
             O texto some do arquivo inteiro (páginas, imagens, marcadores, anexos, comentários, \
             metadados, versões antigas); se sobrar em algum canto, nada é gravado. Cada termo \
             vale com ou sem acento, ponto e espaço; mande também os apelidos e as formas curtas \
             do nome. O original não muda.",
            esquema,
            Efeito::EscritaLocal,
        );
        // O OCR leva alguns segundos por página escaneada.
        perfil.tempo_limite = Duration::from_secs(900);
        TarjarPdf { perfil }
    }
}

impl Default for TarjarPdf {
    fn default() -> Self {
        Self::nova()
    }
}

#[async_trait]
impl Ferramenta for TarjarPdf {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let pedido: Pedido = serde_json::from_value(a)
            .map_err(|e| ErroFerramenta::ArgumentosInvalidos(e.to_string()))?;
        let raiz = arquivos::raiz(ctx)?;
        tarjar(pedido, &raiz, "tesseract", &ctx.cancelar).await
    }
}

async fn tarjar(
    mut pedido: Pedido,
    raiz: &Path,
    tesseract: &'static str,
    cancelar: &CancellationToken,
) -> Result<Saida, ErroFerramenta> {
    let invalido = |m: String| ErroFerramenta::ArgumentosInvalidos(m);
    pedido
        .termos
        .retain(|t| t.chars().any(char::is_alphanumeric));
    if pedido.termos.is_empty() && pedido.areas.is_empty() {
        return Err(invalido("diga o que apagar em termos ou em areas".into()));
    }
    let origem = arquivos::resolver(raiz, &pedido.arquivo)?;
    let nome_destino = pedido.destino.clone().unwrap_or_else(|| {
        let base = Path::new(&pedido.arquivo).with_extension("");
        format!("{}-tarjado.pdf", base.display())
    });
    let destino = arquivos::resolver(raiz, &nome_destino)?;
    // No Windows, `A.pdf` e `a.pdf` são o mesmo arquivo.
    if destino.as_os_str().eq_ignore_ascii_case(&origem) {
        return Err(invalido("o destino não pode ser o próprio original".into()));
    }
    let tamanho = std::fs::metadata(&origem).map_err(|e| falhou(&pedido.arquivo, e))?;
    if tamanho.len() > MAX_ARQUIVO {
        return Err(invalido(format!("{} passa de 200 MB", pedido.arquivo)));
    }
    let bytes = std::fs::read(&origem).map_err(|e| falhou(&pedido.arquivo, e))?;

    let pedido = Arc::new(pedido);
    let (busca, bytes) = {
        let pedido = Arc::clone(&pedido);
        em_fundo(move || Ok((procurar(&bytes, &pedido, tesseract)?, bytes))).await?
    };
    if !busca.sem_leitura.is_empty() && !pedido.aceitar_imagem_sem_leitura {
        return Err(ErroFerramenta::falhou(format!(
            "nada foi gravado: a(s) página(s) {} têm imagem que não consegui ler (instale o \
             tesseract); o que se quer apagar pode estar nela. Depois de conferir, marque o lugar \
             em areas ou chame com aceitar_imagem_sem_leitura",
            numeros(&busca.sem_leitura)
        )));
    }
    if busca.marcas.is_empty() {
        return Err(ErroFerramenta::falhou(
            "nada foi gravado: nenhum dos termos aparece nas páginas",
        ));
    }
    let entrada = json!({
        "pdf_b64": STANDARD.encode(&bytes),
        "marcas": busca.marcas.iter().map(|(pagina, c)| json!({
            "pagina": pagina, "x0": c.x0, "y0": c.y0, "x1": c.x1, "y1": c.y1,
        })).collect::<Vec<_>>(),
    });
    let saida = chamar_grande(&PECA, &entrada, cancelar).await?;
    let pronto = saida["pdf_b64"].as_str().unwrap_or_default();
    let pronto = STANDARD
        .decode(pronto)
        .map_err(|e| falhou("a peça de tarja", e))?;

    let (pronto, busca) = {
        let pedido = Arc::clone(&pedido);
        em_fundo(move || {
            conferir(&pronto, &pedido.termos, &busca.lidas, tesseract)?;
            Ok((pronto, busca))
        })
        .await?
    };
    if let Some(pai) = destino.parent() {
        std::fs::create_dir_all(pai).map_err(|e| falhou(&nome_destino, e))?;
    }
    arquivos::gravar(&destino, &pronto).map_err(|e| falhou(&nome_destino, e))?;
    Ok(relato(&pedido, &busca, &nome_destino))
}

fn falhou(o_que: &str, e: impl std::fmt::Display) -> ErroFerramenta {
    ErroFerramenta::falhou(format!("{o_que}: {e}"))
}

async fn em_fundo<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, ErroFerramenta> {
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|e| ErroFerramenta::falhou(e.to_string()))?
        .map_err(ErroFerramenta::falhou)
}

fn procurar(bytes: &[u8], pedido: &Pedido, tesseract: &str) -> Result<Busca, String> {
    let pdf = Pdf::abrir(bytes.to_vec())?;
    let termos: Vec<&str> = pedido.termos.iter().map(String::as_str).collect();
    let mut b = Busca {
        vezes: vec![0; termos.len()],
        ..Default::default()
    };
    for i in 0..pdf.paginas() {
        let pagina = pdf.pagina(i)?;
        let mut anotar = |achados: Vec<zylos_pdf::Achado>, folga: f32| {
            for a in achados {
                // O OCR relê o que o texto da página, ou a leitura anterior, já apontou.
                let ja = |c: &Caixa| b.marcas.iter().any(|(p, m)| *p == i && contem(m, c));
                if folga > 0.0 && a.caixas.iter().all(ja) {
                    continue;
                }
                b.vezes[a.termo] += 1;
                b.marcas.extend(a.caixas.iter().map(|c| {
                    let maior = Caixa {
                        x0: c.x0 - folga,
                        y0: c.y0 - folga,
                        x1: c.x1 + folga,
                        y1: c.y1 + folga,
                    };
                    (i, maior)
                }));
            }
        };
        anotar(pagina.achar(&termos), 0.0);
        if termos.is_empty() || !precisa_de_ocr(&pagina) {
            continue;
        }
        match ler_imagem(&pdf, i, tesseract) {
            Ok(lidas) => {
                for lida in lidas {
                    anotar(lida.achar(&termos), FOLGA_OCR);
                }
                b.lidas.push(i);
            }
            Err(e) => {
                tracing::warn!("tarja: página {}: {e}", i + 1);
                b.sem_leitura.push(i);
            }
        }
    }
    for a in &pedido.areas {
        if a.pagina == 0 || a.pagina > pdf.paginas() {
            return Err(format!("a página {} não existe", a.pagina));
        }
        if a.x1 <= a.x0 || a.y1 <= a.y0 {
            return Err("cada área precisa de x0 < x1 e y0 < y1".to_string());
        }
        let folha = pdf.pagina(a.pagina - 1)?;
        if a.x1 <= 0.0 || a.y1 <= 0.0 || a.x0 >= folha.largura || a.y0 >= folha.altura {
            return Err(format!(
                "uma das áreas está fora da página {}, que tem {:.0} × {:.0} pontos",
                a.pagina, folha.largura, folha.altura
            ));
        }
        let lugar = Caixa {
            x0: a.x0,
            y0: a.y0,
            x1: a.x1,
            y1: a.y1,
        };
        b.marcas.push((a.pagina - 1, lugar));
    }
    Ok(b)
}

/// Com 3 pontos de folga: o OCR nunca acerta o lugar em cheio.
fn contem(fora: &Caixa, dentro: &Caixa) -> bool {
    fora.x0 - 3.0 <= dentro.x0
        && fora.y0 - 3.0 <= dentro.y0
        && fora.x1 + 3.0 >= dentro.x1
        && fora.y1 + 3.0 >= dentro.y1
}

/// Imagem, letra sem nome e página sem texto só o OCR lê.
fn precisa_de_ocr(p: &Pagina) -> bool {
    let grande = |c: &Caixa| c.x1 - c.x0 > 20.0 && c.y1 - c.y0 > 6.0;
    p.ilegiveis > 0 || p.trechos.is_empty() || p.figuras.iter().any(grande)
}

/// O que o OCR lê na página, com o lugar de cada palavra: uma vez nela inteira e outra só nas
/// imagens, porque o texto escrito por cima de uma foto esconde do OCR o que há nela.
fn ler_imagem(pdf: &Pdf, i: usize, tesseract: &str) -> Result<Vec<Pagina>, String> {
    let pagina = pdf.pagina(i)?;
    let inteira = pdf.png(i, OCR / 72.0, None)?;
    let mut lidas = vec![ler_png(&inteira, &pagina, "3", tesseract)?];
    if !pagina.figuras.is_empty() {
        let imagens = pdf.so_imagens(i, OCR / 72.0)?;
        lidas.push(ler_png(&imagens, &pagina, "11", tesseract)?);
    }
    Ok(lidas)
}

/// `modo` é o `--psm` do tesseract: 3 lê página corrida; 11, palavras soltas.
fn ler_png(png: &[u8], pagina: &Pagina, modo: &str, tesseract: &str) -> Result<Pagina, String> {
    let altura = png
        .get(20..24)
        .and_then(|b| b.try_into().ok())
        .map_or(0.0, |b| u32::from_be_bytes(b) as f32);
    let escala = altura / pagina.altura.max(1.0);
    let rodar = |idiomas: &[&str]| -> Result<std::process::Output, String> {
        let mut filho = Command::new(tesseract)
            .args(["stdin", "stdout"])
            .args(idiomas)
            .args(["--psm", modo, "tsv"])
            // Com mais de uma linha de execução, várias páginas ao mesmo tempo travam uma à outra.
            .env("OMP_THREAD_LIMIT", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("tesseract: {e}"))?;
        // O tesseract lê a imagem toda antes de escrever: não há como um esperar pelo outro.
        if let Some(mut entrada) = filho.stdin.take() {
            let _ = entrada.write_all(png);
        }
        filho.wait_with_output().map_err(|e| e.to_string())
    };
    let mut saida = rodar(&["-l", "por+eng"])?;
    if !saida.status.success() {
        saida = rodar(&[])?;
    }
    if !saida.status.success() {
        return Err("o tesseract falhou".to_string());
    }
    Ok(Pagina {
        largura: pagina.largura,
        altura: pagina.altura,
        trechos: palavras(&String::from_utf8_lossy(&saida.stdout), escala),
        figuras: Vec::new(),
        ilegiveis: 0,
        riscos: Vec::new(),
    })
}

/// As palavras da tabela do tesseract. As da mesma linha têm a mesma base, para o nome composto
/// ser achado na ordem certa.
fn palavras(tsv: &str, escala: f32) -> Vec<Trecho> {
    let mut linha = 0.0;
    tsv.lines()
        .filter_map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            let n = |i: usize| c.get(i)?.parse::<f32>().ok().map(|v| v / escala);
            let (x, y, largura, altura) = (n(6)?, n(7)?, n(8)?, n(9)?);
            if c[0] == "4" {
                linha = y + altura;
            }
            let texto = c.get(11)?.trim();
            if c[0] != "5" || texto.is_empty() {
                return None;
            }
            let letras = texto.chars().count();
            let passo = largura / letras as f32;
            Some(Trecho {
                caixa: Caixa {
                    x0: x,
                    y0: y,
                    x1: x + largura,
                    y1: y + altura,
                },
                base: linha,
                texto: texto.to_string(),
                letras: (0..letras)
                    .map(|i| (passo * i as f32, passo * (i + 1) as f32))
                    .collect(),
                tamanho: altura,
                negrito: false,
                giro: 0,
            })
        })
        .collect()
}

/// Abre o arquivo pronto e procura de novo, também nas imagens.
fn conferir(
    pronto: &[u8],
    termos: &[String],
    com_imagem: &[usize],
    tesseract: &str,
) -> Result<(), String> {
    let termos: Vec<&str> = termos.iter().map(String::as_str).collect();
    let pdf = Pdf::abrir(pronto.to_vec())?;
    let mut sobras = pdf.sobras(&termos)?;
    for i in com_imagem {
        let lidas = ler_imagem(&pdf, *i, tesseract)?;
        if lidas.iter().any(|l| !l.achar(&termos).is_empty()) {
            sobras.push(format!("imagem da página {}", i + 1));
        }
    }
    if sobras.is_empty() {
        return Ok(());
    }
    Err(format!(
        "nada foi gravado: depois da tarja, o termo ainda aparece em: {}",
        sobras.join("; ")
    ))
}

fn numeros(paginas: &[usize]) -> String {
    let n: Vec<String> = paginas.iter().map(|p| (p + 1).to_string()).collect();
    n.join(", ")
}

fn relato(pedido: &Pedido, b: &Busca, destino: &str) -> Saida {
    let mut paginas: Vec<usize> = b.marcas.iter().map(|m| m.0).collect();
    paginas.sort_unstable();
    paginas.dedup();
    let mut texto = format!(
        "Gravado em {destino}, com tarja na(s) página(s) {}.",
        numeros(&paginas)
    );
    if !pedido.termos.is_empty() {
        texto.push_str(
            " Reabri a cópia e nenhum dos termos sobrou no texto nem nos dados do arquivo.",
        );
    }
    for (termo, vezes) in pedido.termos.iter().zip(&b.vezes) {
        match vezes {
            0 => texto.push_str(&format!("\n- {termo:?}: não apareceu nas páginas")),
            1 => texto.push_str(&format!("\n- {termo:?}: 1 vez")),
            n => texto.push_str(&format!("\n- {termo:?}: {n} vezes")),
        }
    }
    if !b.lidas.is_empty() {
        texto.push_str(&format!(
            "\nOlhe a(s) página(s) {}: têm imagem, e o OCR pode errar ou não ver letra de mão.",
            numeros(&b.lidas)
        ));
    }
    if !b.sem_leitura.is_empty() {
        texto.push_str(&format!(
            "\nAVISE A PESSOA na resposta: NÃO conferi a imagem da(s) página(s) {}, porque não \
             consegui lê-la; o que se quer apagar pode continuar à vista nela.",
            numeros(&b.sem_leitura)
        ));
    }
    let mut de_imagem = [&b.lidas[..], &b.sem_leitura].concat();
    de_imagem.sort_unstable();
    Saida::texto(texto).com_dados(json!({
        "arquivo": destino,
        "tarjas": b.marcas.len(),
        "paginas": paginas.iter().map(|p| p + 1).collect::<Vec<_>>(),
        "conferir_imagem": de_imagem.iter().map(|p| p + 1).collect::<Vec<_>>(),
    }))
}

#[cfg(test)]
mod testes {
    use super::*;

    const NOME: &str = "Joana Quimera";

    /// O PDF de exemplo, com o nome no texto, no carimbo, na foto e em todo canto escondido.
    const EXEMPLO: &[u8] = include_bytes!("../tests/dados/tarja.pdf");

    fn pedido(v: Value) -> Pedido {
        serde_json::from_value(v).unwrap()
    }

    async fn tarja(d: &tempfile::TempDir, p: Value, ocr: &'static str) -> Result<Saida, String> {
        std::fs::write(d.path().join("a.pdf"), EXEMPLO).unwrap();
        tarjar(
            pedido(p),
            &d.path().canonicalize().unwrap(),
            ocr,
            &CancellationToken::new(),
        )
        .await
        .map_err(|e| e.to_string())
    }

    #[tokio::test]
    async fn sem_ocr_so_grava_quando_a_pessoa_aceita_a_imagem() {
        let d = tempfile::tempdir().unwrap();
        let p = json!({"arquivo": "a.pdf", "termos": [NOME, "123.456.789-09"]});
        let e = tarja(&d, p, "tesseract-que-nao-existe").await.unwrap_err();
        assert!(e.contains("página(s) 1 têm imagem"), "{e}");
        assert!(!d.path().join("a-tarjado.pdf").exists());

        // A foto do exemplo está na área marcada.
        let p = json!({
            "arquivo": "a.pdf",
            "termos": [NOME, "12345678909", "Fulano"],
            "areas": [{"pagina": 1, "x0": 72, "y0": 300, "x1": 372, "y1": 360}],
            "aceitar_imagem_sem_leitura": true
        });
        let s = tarja(&d, p, "tesseract-que-nao-existe").await.unwrap();
        let texto = format!("{:?}", s.partes);
        assert!(
            texto.contains("Fulano") && texto.contains("não apareceu"),
            "{texto}"
        );
        assert!(texto.contains("NÃO conferi a imagem"), "{texto}");
        let pronto = std::fs::read(d.path().join("a-tarjado.pdf")).unwrap();
        let pdf = Pdf::abrir(pronto).unwrap();
        assert_eq!(pdf.sobras(&[NOME, "123.456.789-09"]).unwrap(), [""; 0]);
        let pagina = pdf.pagina(0).unwrap().corrido();
        assert!(pagina.contains("Este parágrafo deve continuar inteiro: ação, petição, prazo."));
        assert_eq!(std::fs::read(d.path().join("a.pdf")).unwrap(), EXEMPLO);
    }

    #[tokio::test]
    async fn o_nome_da_foto_e_achado_pelo_ocr() {
        if Command::new("tesseract").arg("--version").output().is_err() {
            return;
        }
        // Por cima da foto há outro texto, que esconde do OCR da página o que ela diz.
        let so_nome = pedido(json!({"arquivo": "a.pdf", "termos": [NOME]}));
        let na_foto = |(pagina, c): &(usize, Caixa)| {
            *pagina == 0 && c.x0 > 100.0 && c.y0 < 322.0 && c.y1 > 330.0
        };
        let achadas = procurar(EXEMPLO, &so_nome, "tesseract").unwrap().marcas;
        assert!(achadas.iter().any(na_foto), "{achadas:?}");

        let d = tempfile::tempdir().unwrap();
        let p = json!({"arquivo": "a.pdf", "termos": [NOME, "123.456.789-09"]});
        tarja(&d, p, "tesseract").await.unwrap();
        let pronto = std::fs::read(d.path().join("a-tarjado.pdf")).unwrap();
        let lidas = ler_imagem(&Pdf::abrir(pronto).unwrap(), 0, "tesseract").unwrap();
        assert!(lidas.iter().all(|l| l.achar(&["Quimera"]).is_empty()));
    }

    #[tokio::test]
    async fn pagina_virada_e_cortada_e_tarjada_no_lugar_certo() {
        let desenho = "BT /F1 12 Tf 100 400 Td (Joana Quimera) Tj 0 -60 Td (Texto que fica) Tj ET";
        for giro in [0, 90, 180, 270] {
            let corpo = format!(
                "%PDF-1.4\n1 0 obj <</Type /Catalog /Pages 2 0 R>> endobj\n\
                 2 0 obj <</Type /Pages /Kids [3 0 R] /Count 1>> endobj\n\
                 3 0 obj <</Type /Page /Parent 2 0 R /MediaBox [0 0 600 800] /Rotate {giro} \
                 /CropBox [40 70 560 730] /Contents 4 0 R \
                 /Resources <</Font <</F1 5 0 R>>>>>> endobj\n\
                 4 0 obj <</Length {}>> stream\n{desenho}\nendstream endobj\n\
                 5 0 obj <</Type /Font /Subtype /Type1 /BaseFont /Helvetica>> endobj\n\
                 trailer <</Root 1 0 R>>",
                desenho.len()
            );
            let d = tempfile::tempdir().unwrap();
            std::fs::write(d.path().join("v.pdf"), corpo).unwrap();
            let p = pedido(json!({"arquivo": "v.pdf", "termos": [NOME]}));
            tarjar(
                p,
                &d.path().canonicalize().unwrap(),
                "",
                &CancellationToken::new(),
            )
            .await
            .unwrap();
            let pronto = std::fs::read(d.path().join("v-tarjado.pdf")).unwrap();
            let pagina = Pdf::abrir(pronto).unwrap().pagina(0).unwrap();
            assert!(pagina.achar(&[NOME]).is_empty(), "{giro}");
            assert!(!pagina.achar(&["Texto que fica"]).is_empty(), "{giro}");
        }
    }

    #[tokio::test]
    async fn pedido_errado_diz_o_motivo_e_nao_grava() {
        let d = tempfile::tempdir().unwrap();
        for (p, motivo) in [
            (
                json!({"arquivo": "a.pdf", "termos": [" - "]}),
                "diga o que apagar",
            ),
            (
                json!({"arquivo": "a.pdf", "termos": [NOME], "destino": "a.pdf"}),
                "próprio original",
            ),
            (
                json!({"arquivo": "a.pdf", "termos": [NOME], "destino": "./A.PDF"}),
                "próprio original",
            ),
            (
                json!({"arquivo": "a.pdf", "areas": [{"pagina": 9, "x0": 0, "y0": 0, "x1": 9, "y1": 9}]}),
                "página 9 não existe",
            ),
            (
                json!({"arquivo": "a.pdf", "areas": [{"pagina": 1, "x0": 5000, "y0": 0, "x1": 5100, "y1": 9}]}),
                "fora da página 1",
            ),
            (
                json!({"arquivo": "a.pdf", "termos": ["Fulano"], "aceitar_imagem_sem_leitura": true}),
                "nenhum dos termos",
            ),
        ] {
            let e = tarja(&d, p, "tesseract-que-nao-existe").await.unwrap_err();
            assert!(e.contains(motivo), "{e}");
        }
        assert_eq!(std::fs::read_dir(d.path()).unwrap().count(), 1);
    }

    #[test]
    fn conferencia_aponta_cada_canto_que_ainda_tem_o_nome() {
        let e = conferir(EXEMPLO, &[NOME.to_string()], &[], "").unwrap_err();
        for canto in [
            "texto da página 2",
            "/PageLabels/Nums/P",
            "/Contents",
            "/Title",
        ] {
            assert!(e.contains(canto), "{canto}: {e}");
        }
    }
}
