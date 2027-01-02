//! Mede quanto um PDF vira ao ser aberto, sem guardar nada: as bibliotecas expandem os blocos
//! comprimidos sem limite, e um arquivo pequeno pode encher a memória (F69.2).

use std::io::Read;

use flate2::read::DeflateDecoder;

/// O máximo que um byte comprimido vira (Flate).
const PIOR_EXPANSAO: u64 = 1032;
/// Camadas de compressão medidas num bloco; mais que isto não é documento.
const MAX_CAMADAS: usize = 8;
/// Soma dos blocos cifrados que a biblioteca expande ao abrir, ainda comprimidos.
const TETO_CIFRADO: usize = 2 * 1024 * 1024;
pub const BOMBA: &str = "PDF com conteúdo comprimido grande demais (possível arquivo-bomba)";

pub fn achar(onde: &[u8], o_que: &[u8]) -> Option<usize> {
    onde.windows(o_que.len()).position(|j| j == o_que)
}

/// Quanto os blocos já viraram e até onde podem ir.
pub struct Medida {
    soma: u64,
    teto: u64,
}

impl Medida {
    pub fn nova(teto: u64) -> Self {
        Medida { soma: 0, teto }
    }

    fn somar(&mut self, n: u64) -> Result<(), String> {
        self.soma += n;
        if self.soma > self.teto {
            return Err(BOMBA.to_string());
        }
        Ok(())
    }

    /// Mede os blocos `stream` antes de a biblioteca abrir o arquivo: ela expande sem limite.
    pub fn conferir(&mut self, corpo: &[u8]) -> Result<(), String> {
        let cifrado = achar(&nomes_claros(corpo), b"/Encrypt").is_some();
        let mut cifrados = 0;
        let mut pos = 0;
        while let Some(achado) = achar(&corpo[pos..], b"stream") {
            let palavra = pos + achado;
            pos = palavra + b"stream".len();
            if corpo[..palavra].ends_with(b"end") {
                continue;
            }
            let dados = &corpo[pos..];
            // Espaços e uma quebra de linha só, como a biblioteca: um byte a mais desalinha a medida.
            let espacos = dados.iter().take_while(|b| matches!(b, b' ' | b'\t'));
            let dados = &dados[espacos.count()..];
            let quebras: [&[u8]; 3] = [b"\r\n", b"\n", b"\r"];
            let dados = quebras
                .iter()
                .find_map(|q| dados.strip_prefix(*q))
                .unwrap_or(dados);
            let dicionario = nomes_claros(dicionario_antes(corpo, palavra));
            if cifrado && achar(&dicionario, b"/ObjStm").is_some() {
                // Cifrado, não se deixa medir, e a biblioteca o abre junto com o arquivo.
                cifrados += tamanho_do_bloco(corpo, &dicionario, dados);
                if cifrados > TETO_CIFRADO {
                    return Err(BOMBA.into());
                }
            }
            // O tamanho declarado pode mentir, e a biblioteca pode acreditar nele: mede até onde
            // o próprio bloco comprimido acaba, não até o `endstream`.
            if !parece_imagem(&dicionario) {
                let incomum = filtro_incomum(&dicionario);
                let fim = match incomum {
                    true => tamanho_do_bloco(corpo, &dicionario, dados),
                    false => dados.len(),
                };
                self.medir(&dados[..fim], incomum)?;
            }
        }
        Ok(())
    }

    /// Soma quanto o bloco vira, camada por camada de Flate, sem guardar nada.
    pub fn medir(&mut self, dados: &[u8], incomum: bool) -> Result<(), String> {
        if incomum {
            return self.somar(dados.len() as u64 * PIOR_EXPANSAO);
        }
        for camadas in 1..=MAX_CAMADAS {
            let mut fluxo: Box<dyn Read> = Box::new(dados);
            for _ in 0..camadas {
                fluxo = Box::new(Camada::nova(fluxo));
            }
            let mut pedaco = [0u8; 32 * 1024];
            let mut saiu = false;
            while let Ok(n @ 1..) = fluxo.read(&mut pedaco) {
                saiu = true;
                self.somar(n as u64)?;
            }
            if !saiu {
                return Ok(());
            }
        }
        Err(BOMBA.into())
    }
}

/// Troca o `#XX` dos nomes pela letra: `/Obj#53tm` vale `/ObjStm`.
pub(crate) fn nomes_claros(bytes: &[u8]) -> Vec<u8> {
    let hexa = |b: Option<&u8>| b.and_then(|b| char::from(*b).to_digit(16));
    let mut claros = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match (bytes[i], hexa(bytes.get(i + 1)), hexa(bytes.get(i + 2))) {
            (b'#', Some(a), Some(b)) => {
                claros.push((a * 16 + b) as u8);
                i += 3;
            }
            (b, ..) => {
                claros.push(b);
                i += 1;
            }
        }
    }
    claros
}

/// O maior entre o `/Length` declarado e o primeiro `endstream`, que pode estar no meio dos dados.
/// Com o `/Length` noutro objeto que não acho em `corpo`, o resto do arquivo.
fn tamanho_do_bloco(corpo: &[u8], dicionario: &[u8], dados: &[u8]) -> usize {
    let ate_o_fim = achar(dados, b"endstream").unwrap_or(dados.len());
    let texto = String::from_utf8_lossy(dicionario);
    let declarado = texto.split("/Length").skip(1).filter_map(|resto| {
        let partes = resto.split(|c: char| !c.is_ascii_alphanumeric());
        let mut partes = partes.filter(|p| !p.is_empty());
        let n = partes.next()?.parse::<usize>().ok()?;
        let geracao = partes.next().unwrap_or_default();
        if partes.next() != Some("R") {
            return Some(n);
        }
        Some(numero_do_objeto(corpo, n, geracao).unwrap_or(dados.len()))
    });
    declarado.max().unwrap_or(0).max(ate_o_fim).min(dados.len())
}

/// O número guardado no objeto `n`; com mais de uma versão dele, o maior.
fn numero_do_objeto(corpo: &[u8], n: usize, geracao: &str) -> Option<usize> {
    let comeco = format!("{n} {geracao} obj");
    let versoes = memchr::memmem::find_iter(corpo, &comeco).filter_map(|i| {
        let resto = &corpo[i + comeco.len()..];
        let resto = String::from_utf8_lossy(&resto[..resto.len().min(40)]);
        resto.split_whitespace().next()?.parse().ok()
    });
    versoes.max()
}

/// O dicionário logo antes do bloco, até 600 bytes.
fn dicionario_antes(corpo: &[u8], palavra: usize) -> &[u8] {
    let antes = &corpo[palavra.saturating_sub(600)..palavra];
    match antes.windows(4).rposition(|j| j == b" obj") {
        Some(i) => &antes[i..],
        None => antes,
    }
}

/// Imagem não conta: uma figura grande e lisa cabe em pouco e vira muito, e a leitura de texto
/// não a abre. O que a biblioteca expande ao abrir (`ObjStm`, `XRef`) conta sempre; com texto
/// ou comentário no dicionário, que podem esconder outro começo de objeto, também.
fn parece_imagem(dicionario: &[u8]) -> bool {
    let tem = |nome: &[u8]| achar(dicionario, nome).is_some();
    tem(b" obj")
        && tem(b"/Image")
        && tem(b"/Width")
        && !tem(b"/ObjStm")
        && !tem(b"/XRef")
        && !tem(b"(")
        && !tem(b")")
        && !tem(b"%")
}

/// Um filtro que não sei medir?
fn filtro_incomum(dicionario: &[u8]) -> bool {
    let filtros: [&[u8]; 7] = [
        b"/ASCII85",
        b"/A85",
        b"/ASCIIHex",
        b"/AHx",
        b"/LZW",
        b"/RunLength",
        b"/RL",
    ];
    filtros
        .into_iter()
        .any(|nome| achar(dicionario, nome).is_some())
}

/// Uma camada de Flate do jeito da biblioteca: ela não exige o cabeçalho zlib (dois bytes) e
/// aproveita o que saiu antes de um defeito.
struct Camada<'a>(DeflateDecoder<Box<dyn Read + 'a>>);

impl<'a> Camada<'a> {
    fn nova(mut dentro: Box<dyn Read + 'a>) -> Self {
        let _ = dentro.read_exact(&mut [0u8; 2]);
        Camada(DeflateDecoder::new(dentro))
    }
}

impl Read for Camada<'_> {
    fn read(&mut self, saida: &mut [u8]) -> std::io::Result<usize> {
        Ok(self.0.read(saida).unwrap_or(0))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn bloco_cifrado_que_abre_junto_tem_limite() {
        let cifrado = |dicionario: &str, tamanho: usize| {
            let mut p = format!("%PDF-1.5\n1 0 obj\n<<{dicionario}>>\nstream\n").into_bytes();
            p.extend(vec![b'x'; tamanho]);
            p.extend_from_slice(b"\nendstream\nendobj\n");
            p.extend_from_slice(b"trailer << /Encryp#74 9 0 R >>");
            Medida::nova(1 << 20).conferir(&p)
        };
        assert!(cifrado("/Type /ObjStm /Length 1000", 1000).is_ok());
        assert!(cifrado("/Type /ObjStm /Length 5", TETO_CIFRADO + 1).is_err());
        assert!(cifrado("/Length 5", TETO_CIFRADO + 1).is_ok());

        let corpo = b"7 0 obj 12 endobj";
        let conta = |d: &str| tamanho_do_bloco(corpo, d.as_bytes(), b"abendstreamcdefghij");
        assert_eq!(conta("<</Length 9>>"), 9);
        assert_eq!(conta("<</Length 1>>"), 2);
        assert_eq!(conta("<</Length 7 0 R>>"), 12);
        assert_eq!(conta("<</Length 8 0 R>>"), 19);
    }

    #[test]
    fn filtro_que_nao_sei_medir_conta_o_bloco_inteiro() {
        for filtro in ["/LZWDecode", "/RunLengthDecode", "[/RL /Fl]"] {
            let mut p = format!("1 0 obj <</Filter {filtro} /Length 4000>> stream\nendstream");
            p.push_str(&"x".repeat(4000));
            let medir = |teto| Medida::nova(teto).conferir(p.as_bytes());
            assert!(medir(1 << 20).is_err(), "{filtro}");
            assert!(medir(1 << 23).is_ok(), "{filtro}");
        }
    }
}
