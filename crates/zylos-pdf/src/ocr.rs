//! Lê as páginas escaneadas com o `tesseract` do próprio computador (F114.1 e F114.2), e as que
//! ele leu mal com um modelo, se houver um (F114.4).

use std::fmt;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use image::GrayImage;

use crate::limpeza::{abrir, aumentar, limpar, pgm, tinta_fora, Fracao};
use crate::modelo::{Modelo, Releitura};
use crate::{Pagina, Pdf};

/// Com esta certeza média a leitura já é boa, e a imagem limpa não é tentada.
const CERTEZA_BOA: f32 = 88.0;
/// Da tinta da página, quanto pode ficar fora das palavras lidas numa leitura boa.
const TINTA_PULADA: f32 = 0.3;
/// Certeza a partir da qual uma palavra conta como lida.
const CERTEZA_DA_PALAVRA: f32 = 60.0;
/// Quanto da folha precisa ser imagem para a página contar como escaneada.
const FOLHA_DE_IMAGEM: f32 = 0.7;
/// Quanto da folha precisa ter tinta sem texto por cima.
const TINTA_MINIMA: f32 = 0.02;

/// O que o tesseract leu numa página.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Leitura {
    pub texto: String,
    /// Certeza média, de 0 a 100, em que cada palavra pesa pelo tamanho.
    pub certeza: f32,
    /// Letras e números das palavras lidas com certeza.
    pub firmes: usize,
    /// Veio da imagem limpa, e não da original.
    pub limpa: bool,
}

impl Leitura {
    /// Há texto de verdade: em desenho e em foto o OCR devolve letras soltas.
    pub fn legivel(&self) -> bool {
        self.firmes >= 12 && self.certeza >= 50.0
    }

    /// Há texto na página, mas parte dele saiu sem certeza: vale o modelo.
    pub fn incerta(&self) -> bool {
        self.firmes >= 12 && self.certeza < CERTEZA_BOA
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroOcr {
    SemPrograma,
    Falhou(String),
}

impl fmt::Display for ErroOcr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SemPrograma => f.write_str("o tesseract não está instalado"),
            Self::Falhou(e) => f.write_str(e),
        }
    }
}

impl std::error::Error for ErroOcr {}

/// Quem lê as páginas.
#[derive(Debug, Clone)]
pub struct Leitor {
    programa: String,
    limpar: bool,
    modelo: Option<Result<Modelo, String>>,
}

impl Leitor {
    pub fn novo(programa: impl Into<String>) -> Self {
        Self {
            programa: programa.into(),
            limpar: true,
            modelo: None,
        }
    }

    /// O tesseract do computador e, se `ZYLOS_OCR_MODELO` disser a pasta, o modelo para as páginas
    /// difíceis.
    pub fn do_ambiente() -> Self {
        let pasta = std::env::var("ZYLOS_OCR_MODELO").unwrap_or_default();
        let leitor = Self::novo("tesseract");
        match pasta.trim() {
            "" => leitor,
            pasta => leitor.com_modelo(Path::new(pasta)),
        }
    }

    /// Com o modelo desta pasta ([`Modelo::da_pasta`]). Pasta errada não para a leitura: o motivo
    /// sai em [`Leitor::reler`].
    #[must_use]
    pub fn com_modelo(mut self, pasta: &Path) -> Self {
        self.modelo = Some(Modelo::da_pasta(pasta));
        self
    }

    pub fn tem_modelo(&self) -> bool {
        self.modelo.is_some()
    }

    /// Lê com o modelo a página que ficou [`incerta`](Leitura::incerta). O pedido é o mesmo de
    /// [`ler_paginas`]. Demora um minuto ou mais por página.
    pub fn reler(
        &self,
        pdf: &Pdf,
        (i, so_imagens): (usize, bool),
        firmes: usize,
        prazo: Instant,
    ) -> Releitura {
        let modelo = match &self.modelo {
            Some(Ok(m)) => m,
            Some(Err(e)) => return Releitura::Fica(e.clone()),
            None => return Releitura::Fica("não há modelo de leitura".into()),
        };
        match desenhar(pdf, i, so_imagens, 150.0).and_then(|png| abrir(&png)) {
            Ok(pagina) => modelo.ler(&pagina, firmes, prazo),
            Err(e) => Releitura::Fica(e),
        }
    }

    /// Sem limpar a imagem: serve para medir quanto a limpeza ajuda.
    // peça solta: a prova fixa (F114.5) compara a leitura com e sem a limpeza.
    #[must_use]
    pub fn sem_limpeza(mut self) -> Self {
        self.limpar = false;
        self
    }

    /// Lê a foto de uma página, em PNG ou JPEG. Vai primeiro a imagem como veio; se a leitura sair
    /// incerta, a limpa também é lida, e fica a que tiver mais letras firmes.
    pub fn ler(&self, imagem: &[u8]) -> Result<Leitura, ErroOcr> {
        let pagina = aumentar(abrir(imagem).map_err(ErroOcr::Falhou)?);
        let (crua, palavras) = self.passar(&pagina)?;
        // Sombra faz o tesseract pular metade da página e ainda ter certeza do resto.
        let leu_tudo = || tinta_fora(&pagina, &palavras) < tinta_fora(&pagina, &[]) * TINTA_PULADA;
        if !self.limpar || (crua.certeza >= CERTEZA_BOA && leu_tudo()) {
            return Ok(crua);
        }
        let (limpa, _) = self.passar(&limpar(&pagina))?;
        let limpa = Leitura {
            limpa: true,
            ..limpa
        };
        Ok(if limpa.firmes > crua.firmes {
            limpa
        } else {
            crua
        })
    }

    /// Lê a página `i` inteira, a 300 pontos por polegada; com `so_imagens`, sem o texto que o
    /// arquivo já traz por cima.
    pub fn ler_pagina(&self, pdf: &Pdf, i: usize, so_imagens: bool) -> Result<Leitura, ErroOcr> {
        self.ler(&desenhar(pdf, i, so_imagens, 300.0).map_err(ErroOcr::Falhou)?)
    }

    /// O que o tesseract leu na imagem e onde estão as palavras lidas com certeza.
    fn passar(&self, pagina: &GrayImage) -> Result<(Leitura, Vec<Fracao>), ErroOcr> {
        let imagem = pgm(pagina);
        // Sem esses idiomas instalados, vale o padrão do programa.
        for idiomas in [&["-l", "por+eng"][..], &[]] {
            if let Some(tsv) = self.rodar(&imagem, idiomas)? {
                return Ok(montar(&tsv, pagina.dimensions()));
            }
        }
        Err(ErroOcr::Falhou("o tesseract falhou numa página".into()))
    }

    /// A tabela de palavras do tesseract; `None` se ele recusou o pedido.
    fn rodar(&self, imagem: &[u8], idiomas: &[&str]) -> Result<Option<String>, ErroOcr> {
        let falhou = |e: std::io::Error| match e.kind() {
            std::io::ErrorKind::NotFound => ErroOcr::SemPrograma,
            _ => ErroOcr::Falhou(format!("o tesseract não abriu: {e}")),
        };
        let mut processo = Command::new(&self.programa)
            .args(["stdin", "stdout"])
            .args(idiomas)
            .args(["--dpi", "300", "--psm", "3", "tsv"])
            // Com várias linhas de execução, duas leituras ao mesmo tempo travam uma à outra.
            .env("OMP_THREAD_LIMIT", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(falhou)?;
        let entrada = processo.stdin.take();
        let saida = std::thread::scope(|s| {
            s.spawn(move || {
                // Programa que recusa o pedido fecha a entrada antes da hora; o erro dele basta.
                let _ = entrada.map(|mut e| e.write_all(imagem));
            });
            processo.wait_with_output()
        })
        .map_err(falhou)?;
        let texto = || String::from_utf8_lossy(&saida.stdout).into_owned();
        Ok(saida.status.success().then(texto))
    }
}

/// A folha `i` em PNG, com `pontos` por polegada.
fn desenhar(pdf: &Pdf, i: usize, so_imagens: bool, pontos: f32) -> Result<Vec<u8>, String> {
    let escala = pontos / 72.0;
    if so_imagens {
        pdf.so_imagens(i, escala)
    } else {
        pdf.png(i, escala, None)
    }
}

/// Junta as palavras do TSV em linhas e parágrafos. Colunas: nível, página, bloco, parágrafo,
/// linha, palavra, esquerda, topo, largura, altura, certeza e texto.
fn montar(tsv: &str, (largura, altura): (u32, u32)) -> (Leitura, Vec<Fracao>) {
    /// Em volta da palavra, em frações da folha: o vão entre as linhas também foi lido.
    const FOLGA: f32 = 0.01;
    let mut palavras = Vec::new();
    let mut lida = Leitura::default();
    let (mut letras, mut soma) = (0, 0.0);
    let mut antes: Option<[&str; 3]> = None;
    for linha in tsv.lines() {
        let c: Vec<&str> = linha.split('\t').collect();
        let &["5", _, bloco, paragrafo, linha, _, x, y, l, a, certeza, texto] = &c[..] else {
            continue;
        };
        let (texto, Ok(certeza)) = (texto.trim(), certeza.parse::<f32>()) else {
            continue;
        };
        if texto.is_empty() {
            continue;
        }
        let aqui = [bloco, paragrafo, linha];
        lida.texto.push_str(match antes {
            None => "",
            Some(a) if a == aqui => " ",
            Some(a) if a[..2] == aqui[..2] => "\n",
            Some(_) => "\n\n",
        });
        antes = Some(aqui);
        lida.texto.push_str(texto);
        let n = texto.chars().filter(|c| c.is_alphanumeric()).count();
        letras += n;
        soma += certeza * n as f32;
        if certeza >= CERTEZA_DA_PALAVRA {
            lida.firmes += n;
            if let [Ok(x), Ok(y), Ok(l), Ok(a)] = [x, y, l, a].map(|v| v.parse::<f32>()) {
                let (w, h) = (largura as f32, altura as f32);
                palavras.push([
                    x / w - FOLGA,
                    y / h - FOLGA,
                    (x + l) / w + FOLGA,
                    (y + a) / h + FOLGA,
                ]);
            }
        }
    }
    lida.certeza = soma / letras.max(1) as f32;
    (lida, palavras)
}

/// A página é uma digitalização: imagem na maior parte da folha, com tinta que o texto do arquivo
/// não cobre. O carimbo do tribunal por cima não muda isso, seja de que tamanho for; PDF
/// pesquisável, que já traz o texto sobre a imagem, fica de fora.
pub fn escaneada(pdf: &Pdf, i: usize, pagina: &Pagina) -> bool {
    let (l, a) = (pagina.largura, pagina.altura);
    let na_folha = |de: f32, ate: f32, lado: f32| (ate.min(lado) - de.max(0.0)).max(0.0);
    let figuras = pagina.figuras.iter();
    let imagem: f32 = figuras
        .map(|f| na_folha(f.x0, f.x1, l) * na_folha(f.y0, f.y1, a))
        .sum();
    if l <= 0.0 || a <= 0.0 || imagem < l * a * FOLHA_DE_IMAGEM {
        return false;
    }
    /// Entre as linhas do texto sobra um vão que também é dele.
    const FOLGA: f32 = 3.0;
    let escritos = pagina.trechos.iter().filter(|t| !t.texto.trim().is_empty());
    let caixas: Vec<Fracao> = escritos
        .map(|t| {
            let c = &t.caixa;
            [
                (c.x0 - FOLGA) / l,
                (c.y0 - FOLGA) / a,
                (c.x1 + FOLGA) / l,
                (c.y1 + FOLGA) / a,
            ]
        })
        .collect();
    // Na dúvida, tenta ler: pior é a página sumir.
    let Ok(folha) = pdf.so_imagens(i, 600.0 / l) else {
        return true;
    };
    abrir(&folha).map_or(true, |f| tinta_fora(&f, &caixas) >= TINTA_MINIMA)
}

/// Lê várias páginas ao mesmo tempo, com até metade dos núcleos. Cada pedido é a página e o
/// `so_imagens` de [`Leitor::ler_pagina`]. Volta na mesma ordem, com `None` na que não chegou a
/// ser lida: passou de `prazo`, ou o programa não está instalado.
pub fn ler_paginas(
    leitor: &Leitor,
    pdf: &Pdf,
    pedidos: &[(usize, bool)],
    prazo: Option<Instant>,
) -> Vec<Option<Result<Leitura, ErroOcr>>> {
    let nucleos = std::thread::available_parallelism().map_or(1, usize::from);
    let juntos = (nucleos / 2).clamp(1, 4).min(pedidos.len());
    let (proximo, parar) = (AtomicUsize::new(0), AtomicBool::new(false));
    let lidas = Mutex::new(vec![None; pedidos.len()]);
    let trabalhar = || {
        while !parar.load(Ordering::Relaxed) && prazo.is_none_or(|p| Instant::now() < p) {
            let n = proximo.fetch_add(1, Ordering::Relaxed);
            let Some(&(i, so_imagens)) = pedidos.get(n) else {
                break;
            };
            let lida = leitor.ler_pagina(pdf, i, so_imagens);
            if lida == Err(ErroOcr::SemPrograma) {
                parar.store(true, Ordering::Relaxed);
            }
            lidas.lock().unwrap_or_else(|e| e.into_inner())[n] = Some(lida);
        }
    };
    std::thread::scope(|s| {
        for _ in 0..juntos {
            s.spawn(trabalhar);
        }
    });
    lidas.into_inner().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn as_palavras_viram_linhas_e_paragrafos() {
        let tsv = "level\tpage_num\tblock_num\tpar_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext\n\
            4\t1\t1\t1\t1\t0\t0\t0\t9\t9\t-1\t\n\
            5\t1\t1\t1\t1\t1\t0\t0\t9\t9\t90\tValor\n\
            5\t1\t1\t1\t1\t2\t9\t0\t9\t9\t30\t18,90\n\
            5\t1\t1\t1\t2\t1\t0\t9\t9\t9\t96\tpago\n\
            5\t1\t2\t1\t1\t1\t0\t30\t9\t9\t96\tFim\n";
        let (l, palavras) = montar(tsv, (100, 100));
        assert_eq!(palavras.len(), 3);
        assert_eq!(l.texto, "Valor 18,90\npago\n\nFim");
        assert_eq!(l.firmes, 12);
        assert!((l.certeza - (90.0 * 5.0 + 30.0 * 4.0 + 96.0 * 7.0) / 16.0).abs() < 0.01);
        assert!(l.legivel());
        assert!(!montar("", (1, 1)).0.legivel());
    }

    #[cfg_attr(
        miri,
        ignore = "o Miri não abre processos; no CI normal este teste roda"
    )]
    #[test]
    fn sem_o_programa_o_erro_diz_isso() {
        let mut png = std::io::Cursor::new(Vec::new());
        let branca = GrayImage::new(9, 9);
        branca.write_to(&mut png, image::ImageFormat::Png).unwrap();
        let erro = Leitor::novo("/nao/existe/tesseract").ler(png.get_ref());
        assert_eq!(erro, Err(ErroOcr::SemPrograma));
    }
}
