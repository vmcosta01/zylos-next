//! As páginas de um `.mdb`: cabeçalho, registros, mapas de páginas e valores longos.

use std::cell::RefCell;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use crate::copia::{copiar, Copia};
use crate::erro::{ClasseErro, ErroBanco, Resultado};
use crate::paginas::Pagina as Codificacao;

/// Memo ou OLE maior que isto volta cortado, com o tamanho de verdade.
pub(super) const TETO_LONGO: usize = 1024 * 1024;
const MAX_DESVIOS: usize = 16;
const APAGADO: u16 = 0x8000;
const DESVIO: u16 = 0x4000;
const POSICAO: u16 = 0x1FFF;

/// XOR fixo que o Jet aplica ao cabeçalho a partir do byte 24 (o Jet 3 não usa os dois últimos).
const MASCARA: [u8; 128] = [
    0xB5, 0x6F, 0x03, 0x62, 0x61, 0x08, 0xC2, 0x55, 0xEB, 0xA9, 0x67, 0x72, 0x43, 0x3F, 0x00, 0x9C,
    0x7A, 0x9F, 0x90, 0xFF, 0x80, 0x9A, 0x31, 0xC5, 0x79, 0xBA, 0xED, 0x30, 0xBC, 0xDF, 0xCC, 0x9D,
    0x63, 0xD9, 0xE4, 0xC3, 0x7B, 0x42, 0xFB, 0x8A, 0xBC, 0x4E, 0x86, 0xFB, 0xEC, 0x37, 0x5D, 0x44,
    0x9C, 0xFA, 0xC6, 0x5E, 0x28, 0xE6, 0x13, 0xB6, 0x8A, 0x60, 0x54, 0x94, 0x7B, 0x36, 0xF5, 0x72,
    0xDF, 0xB1, 0x77, 0xF4, 0x13, 0x43, 0xCF, 0xAF, 0xB1, 0x33, 0x34, 0x61, 0x79, 0x5B, 0x92, 0xB5,
    0x7C, 0x2A, 0x05, 0xF1, 0x7C, 0x99, 0x01, 0x1B, 0x98, 0xFD, 0x12, 0x4F, 0x4A, 0x94, 0x6C, 0x3E,
    0x60, 0x26, 0x5F, 0x95, 0xF8, 0xD0, 0x89, 0x24, 0x85, 0x67, 0xC6, 0x1F, 0x27, 0x44, 0xD2, 0xEE,
    0xCF, 0x65, 0xED, 0xFF, 0x07, 0xC7, 0x46, 0xA1, 0x78, 0x16, 0x0C, 0xED, 0xE9, 0x2D, 0x62, 0xD4,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Versao {
    /// Access 97.
    Jet3,
    /// Access 2000 a 2003.
    Jet4,
}

impl Versao {
    fn pagina(self) -> usize {
        self.escolher(2048, 4096)
    }

    pub(super) fn escolher<T>(self, jet3: T, jet4: T) -> T {
        match self {
            Versao::Jet3 => jet3,
            Versao::Jet4 => jet4,
        }
    }
}

/// O começo de um memo ou OLE e o tamanho de verdade.
pub(super) struct Longo {
    pub(super) comeco: Vec<u8>,
    pub(super) bytes: u64,
}

pub(super) struct Arquivo {
    copia: Copia,
    arquivo: RefCell<File>,
    /// Páginas inteiras no arquivo.
    total: u32,
    versao: Versao,
    codificacao: Codificacao,
}

pub(super) fn malformado(m: impl Into<String>) -> ErroBanco {
    ErroBanco::novo(ClasseErro::Malformado, m, super::COPIAR_DE_NOVO)
}

pub(super) fn truncado(m: impl Into<String>) -> ErroBanco {
    ErroBanco::novo(ClasseErro::Truncado, m, super::COPIAR_DE_NOVO)
}

/// `N` bytes a partir de `em`; fora do trecho é erro, nunca pânico.
pub(super) fn le<const N: usize>(b: &[u8], em: usize) -> Resultado<[u8; N]> {
    em.checked_add(N)
        .and_then(|fim| b.get(em..fim))
        .and_then(|b| b.try_into().ok())
        .ok_or_else(|| truncado("o arquivo acaba antes do esperado"))
}

pub(super) fn u8_em(b: &[u8], em: usize) -> Resultado<u8> {
    Ok(u8::from_le_bytes(le(b, em)?))
}

pub(super) fn u16_em(b: &[u8], em: usize) -> Resultado<u16> {
    Ok(u16::from_le_bytes(le(b, em)?))
}

pub(super) fn u32_em(b: &[u8], em: usize) -> Resultado<u32> {
    Ok(u32::from_le_bytes(le(b, em)?))
}

impl Arquivo {
    /// `codificacao` vale mais que a do arquivo; só o Jet 3 guarda texto em página de código.
    pub(super) fn abrir(caminho: &Path, teto: u64, codificacao: Option<&str>) -> Resultado<Self> {
        let copia = copiar(caminho, &[], teto)?;
        let mut arquivo = File::open(copia.principal())?;
        let bytes = arquivo.metadata()?.len();
        let mut inicio = Vec::new();
        arquivo.by_ref().take(256).read_to_end(&mut inicio)?;
        let versao = versao_de(&inicio)?;
        desmascarar(&mut inicio, versao);
        recusar_protegido(&inicio, versao)?;
        let total = bytes / versao.pagina() as u64;
        Ok(Self {
            codificacao: escolher_codificacao(u16_em(&inicio, 60)?, codificacao)?,
            total: u32::try_from(total).map_err(|_| malformado("páginas demais"))?,
            versao,
            arquivo: RefCell::new(arquivo),
            copia,
        })
    }

    pub(super) fn impressao(&self) -> &str {
        self.copia.impressao()
    }

    pub(super) fn versao(&self) -> Versao {
        self.versao
    }

    pub(super) fn pagina(&self, n: u32) -> Resultado<Vec<u8>> {
        if n >= self.total {
            return Err(truncado(format!(
                "falta a página {n}: o arquivo tem {}",
                self.total
            )));
        }
        let mut pagina = vec![0u8; self.versao.pagina()];
        let mut arquivo = self.arquivo.borrow_mut();
        arquivo.seek(SeekFrom::Start(u64::from(n) * pagina.len() as u64))?;
        arquivo.read_exact(&mut pagina)?;
        Ok(pagina)
    }

    /// Quantos registros uma página de dados tem, contando os apagados.
    pub(super) fn quantos_registros(&self, pagina: &[u8]) -> Resultado<u16> {
        if pagina.first() != Some(&1) {
            return Err(malformado(
                "um ponteiro leva a uma página que não é de dados",
            ));
        }
        u16_em(pagina, self.versao.escolher(8, 12))
    }

    /// O registro `i` da página; `None` = apagado.
    pub(super) fn registro(&self, pagina: &[u8], i: u16) -> Resultado<Option<Vec<u8>>> {
        let (marcas, bytes) = self.trecho(pagina, i)?;
        if marcas & APAGADO != 0 {
            return Ok(None);
        }
        self.seguir(marcas, bytes.to_vec()).map(Some)
    }

    /// Os bytes no fim de um ponteiro (página nos 24 bits altos, registro nos 8 baixos).
    pub(super) fn apontado(&self, ponteiro: u32) -> Resultado<Vec<u8>> {
        let (marcas, bytes) = self.destino(ponteiro)?;
        self.seguir(marcas, bytes)
    }

    fn destino(&self, ponteiro: u32) -> Resultado<(u16, Vec<u8>)> {
        let pagina = self.pagina(ponteiro >> 8)?;
        let (marcas, bytes) = self.trecho(&pagina, (ponteiro & 0xFF) as u16)?;
        Ok((marcas, bytes.to_vec()))
    }

    /// Registro que cresceu e mudou de página deixa no lugar um ponteiro para o novo.
    fn seguir(&self, mut marcas: u16, mut bytes: Vec<u8>) -> Resultado<Vec<u8>> {
        for _ in 0..MAX_DESVIOS {
            if marcas & DESVIO == 0 {
                return Ok(bytes);
            }
            (marcas, bytes) = self.destino(u32_em(&bytes, 0)?)?;
        }
        Err(malformado("um registro aponta para outro sem parar"))
    }

    /// As marcas e os bytes do registro `i`: os registros enchem a página do fim para o começo.
    fn trecho<'p>(&self, pagina: &'p [u8], i: u16) -> Resultado<(u16, &'p [u8])> {
        let total = self.quantos_registros(pagina)?;
        if i >= total {
            return Err(malformado(format!(
                "falta o registro {i}: a página tem {total}"
            )));
        }
        let lista = self.versao.escolher(10, 14) + usize::from(i) * 2;
        let valor = u16_em(pagina, lista)?;
        let fim = match i {
            0 => pagina.len(),
            _ => usize::from(u16_em(pagina, lista - 2)? & POSICAO),
        };
        let bytes = pagina
            .get(usize::from(valor & POSICAO)..fim)
            .ok_or_else(|| malformado("registro com posição impossível"))?;
        Ok((valor, bytes))
    }

    /// As páginas de uma tabela, pelo mapa de bits apontado.
    pub(super) fn paginas_do_mapa(&self, ponteiro: u32) -> Resultado<Vec<u32>> {
        let mapa = self.apontado(ponteiro)?;
        let mut paginas = Vec::new();
        match mapa.first() {
            Some(0) => {
                let inicio = u32_em(&mapa, 1)?;
                self.bits(mapa.get(5..).unwrap_or_default(), inicio, &mut paginas);
            }
            Some(1) => {
                let por_pagina = (self.versao.pagina() as u32 - 4) * 8;
                for (k, p) in (0u32..).zip(mapa[1..].as_chunks::<4>().0) {
                    let numero = u32::from_le_bytes(*p);
                    let inicio = k.saturating_mul(por_pagina);
                    if numero == 0 || inicio >= self.total {
                        continue;
                    }
                    let pagina = self.pagina(numero)?;
                    if pagina[0] != 5 {
                        return Err(malformado("o mapa de páginas aponta para outra coisa"));
                    }
                    self.bits(&pagina[4..], inicio, &mut paginas);
                }
            }
            _ => return Err(malformado("mapa de páginas de tipo desconhecido")),
        }
        Ok(paginas)
    }

    fn bits(&self, mapa: &[u8], inicio: u32, paginas: &mut Vec<u32>) {
        let ligados = (inicio..self.total)
            .zip(
                mapa.iter()
                    .flat_map(|b| (0..8).map(move |i| b >> i & 1 == 1)),
            )
            .filter(|(_, ligado)| *ligado);
        paginas.extend(ligados.map(|(n, _)| n));
    }

    /// Memo ou OLE: dentro do próprio registro, em outro, ou numa corrente de outros.
    pub(super) fn valor_longo(&self, campo: &[u8]) -> Resultado<Longo> {
        let cabeca = u32_em(campo, 0)?;
        let bytes = cabeca & 0x3FFF_FFFF;
        let querido = (bytes as usize).min(TETO_LONGO);
        let mut comeco = if cabeca & 0x8000_0000 != 0 {
            campo.get(12..).unwrap_or_default().to_vec()
        } else if cabeca & 0x4000_0000 != 0 {
            self.apontado(u32_em(campo, 4)?)?
        } else {
            self.corrente(u32_em(campo, 4)?, querido)?
        };
        if comeco.len() < querido {
            return Err(truncado("um valor longo acaba antes do tamanho dele"));
        }
        comeco.truncate(querido);
        Ok(Longo {
            comeco,
            bytes: u64::from(bytes),
        })
    }

    fn corrente(&self, mut ponteiro: u32, querido: usize) -> Resultado<Vec<u8>> {
        let mut junto = Vec::new();
        while junto.len() < querido && ponteiro != 0 {
            let pedaco = self.apontado(ponteiro)?;
            ponteiro = u32_em(&pedaco, 0)?;
            // Sem conteúdo, uma corrente em círculo não acabaria nunca.
            if pedaco.len() == 4 {
                return Err(malformado("pedaço vazio num valor longo"));
            }
            junto.extend_from_slice(&pedaco[4..]);
        }
        Ok(junto)
    }

    pub(super) fn texto(&self, bytes: &[u8]) -> String {
        match (self.versao, bytes) {
            (Versao::Jet3, _) => self.codificacao.decodificar(bytes),
            (Versao::Jet4, [0xFF, 0xFE, resto @ ..]) => descomprimir(resto),
            (Versao::Jet4, _) => utf16(bytes),
        }
    }
}

fn utf16(bytes: &[u8]) -> String {
    let letras: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|p| u16::from_le_bytes(*p))
        .collect();
    String::from_utf16_lossy(&letras)
}

/// Cada byte zero alterna entre "um byte por letra" (o começo) e UTF-16.
fn descomprimir(bytes: &[u8]) -> String {
    bytes
        .split(|b| *b == 0)
        .enumerate()
        .map(|(i, trecho)| match i % 2 {
            0 => trecho.iter().map(|b| char::from(*b)).collect(),
            _ => utf16(trecho),
        })
        .collect()
}

fn versao_de(inicio: &[u8]) -> Resultado<Versao> {
    let nao_suportado =
        |m: &str, remedio: &str| Err(ErroBanco::novo(ClasseErro::NaoSuportado, m, remedio));
    match inicio
        .get(4..19)
        .filter(|_| inicio.starts_with(&[0, 1, 0, 0]))
    {
        Some(b"Standard Jet DB") => {}
        Some(b"Standard ACE DB") => {
            return nao_suportado(
                "o banco é do Access 2007 ou mais novo (.accdb)",
                "salve uma cópia como .mdb do Access 2000-2003 ou use a exportação do programa",
            )
        }
        Some(b"MSISAM Database") => {
            return nao_suportado(
                "o banco é do Microsoft Money",
                "use a exportação do próprio programa",
            )
        }
        _ => {
            return Err(ErroBanco::novo(
                ClasseErro::NaoReconhecido,
                "o arquivo não é um banco Access",
                "aponte o arquivo .mdb do programa",
            ))
        }
    }
    match u8_em(inicio, 20)? {
        0 => Ok(Versao::Jet3),
        1 => Ok(Versao::Jet4),
        _ => nao_suportado(
            "o banco é de uma versão do Access que a ponte não conhece",
            "salve uma cópia como .mdb do Access 2000-2003",
        ),
    }
}

fn desmascarar(inicio: &mut [u8], versao: Versao) {
    let mascarados = inicio.iter_mut().skip(24);
    for (b, m) in mascarados.zip(&MASCARA[..versao.escolher(126, 128)]) {
        *b ^= m;
    }
}

/// A ponte não quebra cifra nem passa por cima da senha.
fn recusar_protegido(inicio: &[u8], versao: Versao) -> Resultado<()> {
    if u32_em(inicio, 62)? != 0 {
        return Err(ErroBanco::novo(
            ClasseErro::NaoSuportado,
            "o banco está cifrado",
            "a ponte não quebra cifra; use a exportação do próprio programa",
        ));
    }
    // No Jet 4 a senha leva outro XOR, com o dia em que o banco foi criado.
    let dia = match versao {
        Versao::Jet3 => [0; 4],
        Versao::Jet4 => (f64::from_le_bytes(le(inicio, 114)?) as i32).to_le_bytes(),
    };
    let senha = inicio
        .get(66..66 + versao.escolher(20, 40))
        .ok_or_else(|| truncado("não cabe nem o cabeçalho"))?;
    if senha.iter().zip(dia.iter().cycle()).any(|(b, d)| b != d) {
        return Err(ErroBanco::novo(
            ClasseErro::Acesso,
            "o banco tem senha",
            "peça ao dono do programa uma cópia do banco sem senha",
        ));
    }
    Ok(())
}

fn escolher_codificacao(do_arquivo: u16, pedida: Option<&str>) -> Resultado<Codificacao> {
    if let Some(nome) = pedida {
        return Codificacao::por_nome(nome).ok_or_else(|| {
            ErroBanco::novo(
                ClasseErro::Selecao,
                format!("não conheço a codificação {nome}"),
                "use cp437, cp850, windows-1252 ou utf-8",
            )
        });
    }
    let nome = match do_arquivo {
        437 | 850 => format!("cp{do_arquivo}"),
        932 => "shift_jis".into(),
        936 => "gbk".into(),
        949 => "euc-kr".into(),
        950 => "big5".into(),
        n => format!("windows-{n}"),
    };
    Codificacao::por_nome(&nome)
        .or_else(|| Codificacao::por_nome("windows-1252"))
        .ok_or_else(|| malformado("página de código desconhecida"))
}
