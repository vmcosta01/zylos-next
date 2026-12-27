//! dBase III/IV, FoxBASE, FoxPro 2 e Visual FoxPro (F73.8), sempre lidos de uma cópia.

use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use crate::copia::{copiar, Copia};
use crate::erro::{ClasseErro, ErroBanco, Resultado};
use crate::paginas::Pagina as Codificacao;
use crate::{indices_dbf, BancoLocal, Coluna, Indice, Pagina, Tabela, Valor};

/// Texto de memo maior que isto volta como binário, com o tamanho de verdade.
const TETO_MEMO: usize = 1024 * 1024;
const COPIAR_DE_NOVO: &str = "copie de novo com o programa fechado";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TipoMemo {
    Fpt,
    Dbt3,
    Dbt4,
}

struct Memo {
    dados: Vec<u8>,
    tipo: TipoMemo,
    bloco: usize,
}

#[derive(Debug)]
struct Campo {
    nome: String,
    tipo: u8,
    inicio: usize,
    tamanho: usize,
    sistema: bool,
    binario: bool,
    /// Bits de `_NullFlags` (Visual FoxPro): "é nulo" e "tamanho no último byte".
    bit_nulo: Option<usize>,
    bit_tamanho: Option<usize>,
}

/// Um arquivo `.dbf` com o memo dele.
pub struct Dbf {
    copia: Copia,
    tabela: String,
    campos: Vec<Campo>,
    /// O que o cabeçalho diz; pode ser mais do que o arquivo tem.
    registros: u64,
    cabecalho: u64,
    tamanho: usize,
    apagados: u64,
    /// `None` = o arquivo de memo não veio junto.
    memo: Option<Memo>,
    codificacao: Codificacao,
    suposta: bool,
    vfp: bool,
    indices: Vec<Indice>,
}

fn malformado(m: impl Into<String>) -> ErroBanco {
    ErroBanco::novo(ClasseErro::Malformado, m, COPIAR_DE_NOVO)
}

fn truncado(m: impl Into<String>) -> ErroBanco {
    ErroBanco::novo(ClasseErro::Truncado, m, COPIAR_DE_NOVO)
}

/// `N` bytes a partir de `em`; fora do arquivo é erro, nunca pânico.
fn le<const N: usize>(b: &[u8], em: usize) -> Resultado<[u8; N]> {
    em.checked_add(N)
        .and_then(|fim| b.get(em..fim))
        .and_then(|b| b.try_into().ok())
        .ok_or_else(|| truncado("o arquivo acaba antes do esperado"))
}

impl Dbf {
    /// `codificacao` vale mais que a marca do arquivo (`cp850`, `windows-1252`...).
    pub fn abrir(caminho: &Path, teto: u64, codificacao: Option<&str>) -> Resultado<Self> {
        let copia = copiar(caminho, &memos_ao_lado(caminho), teto)?;
        let mut arquivo = File::open(copia.principal())?;
        let bytes = arquivo.metadata()?.len();
        let mut fixo = [0u8; 32];
        arquivo
            .read_exact(&mut fixo)
            .map_err(|_| truncado("não cabe nem o cabeçalho"))?;
        let tipo_memo = tipo_do_arquivo(fixo[0])?;
        if fixo[15] != 0 {
            return Err(ErroBanco::novo(
                ClasseErro::NaoSuportado,
                "o arquivo está cifrado",
                "a ponte não quebra cifra; use a exportação do próprio programa",
            ));
        }
        let vfp = matches!(fixo[0], 0x30..=0x32);
        let cabecalho = u64::from(u16::from_le_bytes(le(&fixo, 8)?));
        let tamanho = usize::from(u16::from_le_bytes(le(&fixo, 10)?));
        if cabecalho < 65 || tamanho < 2 || cabecalho > bytes {
            return Err(malformado("o cabeçalho tem tamanhos impossíveis"));
        }
        let mut descritores = vec![0u8; cabecalho as usize - 32];
        arquivo.read_exact(&mut descritores)?;
        let campos = ler_campos(&descritores, tamanho, vfp)?;
        let (codificacao, suposta) = escolher_codificacao(fixo[29], vfp, codificacao)?;
        let mut d = Self {
            tabela: caminho
                .file_stem()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            campos,
            registros: u64::from(u32::from_le_bytes(le(&fixo, 4)?)),
            cabecalho,
            tamanho,
            apagados: 0,
            memo: None,
            codificacao,
            suposta,
            vfp,
            indices: indices_dbf::ao_lado(caminho),
            copia,
        };
        if let Some(tipo) = tipo_memo {
            d.memo = d.abrir_memo(tipo)?;
        }
        d.apagados = d.contar_apagados()?;
        Ok(d)
    }

    /// A codificação em uso e se é só suposição (o arquivo não diz e ninguém disse).
    pub fn codificacao(&self) -> (&str, bool) {
        (self.codificacao.nome(), self.suposta)
    }

    /// Registros marcados como apagados, que o programa não mostra.
    pub fn apagados(&self) -> u64 {
        self.apagados
    }

    fn abrir_memo(&self, tipo: TipoMemo) -> Resultado<Option<Memo>> {
        let Some(caminho) = memos_ao_lado(self.copia.principal()).into_iter().next() else {
            return Ok(None);
        };
        let dados = std::fs::read(caminho)?;
        let bloco = match tipo {
            // Tamanho 0 quer dizer blocos de 1 byte.
            TipoMemo::Fpt => usize::from(u16::from_be_bytes(le(&dados, 6)?)).max(1),
            TipoMemo::Dbt3 => 512,
            TipoMemo::Dbt4 => match u16::from_le_bytes(le(&dados, 20)?) {
                0 => 512,
                n => usize::from(n),
            },
        };
        Ok(Some(Memo { dados, tipo, bloco }))
    }

    fn registros_a_partir(&self, i: u64) -> Resultado<BufReader<File>> {
        let mut f = File::open(self.copia.principal())?;
        let em = i
            .checked_mul(self.tamanho as u64)
            .and_then(|n| n.checked_add(self.cabecalho))
            .ok_or_else(|| malformado("posição impossível"))?;
        f.seek(SeekFrom::Start(em))?;
        Ok(BufReader::with_capacity(256 * 1024, f))
    }

    fn contar_apagados(&self) -> Resultado<u64> {
        let mut leitor = self.registros_a_partir(0)?;
        let mut registro = vec![0u8; self.tamanho];
        let mut n = 0;
        for _ in 0..self.registros {
            // Arquivo curto: quem reclama é a leitura, quando chegar lá.
            if leitor.read_exact(&mut registro).is_err() {
                break;
            }
            n += u64::from(registro[0] == b'*');
        }
        Ok(n)
    }

    fn visiveis(&self) -> impl Iterator<Item = &Campo> {
        self.campos.iter().filter(|c| !c.sistema)
    }

    fn valores(&self, registro: &[u8]) -> Resultado<Vec<Valor>> {
        let marcas = self
            .campos
            .iter()
            .find(|c| c.tipo == b'0')
            .map_or(&[][..], |c| &registro[c.inicio..c.inicio + c.tamanho]);
        let ligado = |bit: Option<usize>| {
            bit.is_some_and(|b| marcas.get(b / 8).is_some_and(|m| m >> (b % 8) & 1 == 1))
        };
        self.visiveis()
            .map(|c| {
                let mut bruto = &registro[c.inicio..c.inicio + c.tamanho];
                if ligado(c.bit_nulo) {
                    return Ok(Valor::Nulo);
                }
                if ligado(c.bit_tamanho) {
                    let n = bruto.last().map_or(0, |n| usize::from(*n));
                    bruto = bruto
                        .get(..n)
                        .ok_or_else(|| malformado(format!("tamanho errado no campo {}", c.nome)))?;
                }
                self.valor(c, bruto)
            })
            .collect()
    }

    fn valor(&self, c: &Campo, bruto: &[u8]) -> Resultado<Valor> {
        let texto = || self.codificacao.decodificar(bruto);
        Ok(match c.tipo {
            b'C' | b'V' if c.binario => binario(bruto),
            b'C' => Valor::Texto(texto().trim_end_matches([' ', '\0']).to_string()),
            b'V' => Valor::Texto(texto()),
            b'Q' => binario(bruto),
            b'N' | b'F' => numero(texto().trim_matches([' ', '\0'])),
            b'L' => match bruto.first() {
                Some(b'T' | b't' | b'Y' | b'y' | b'S' | b's') => Valor::Logico(true),
                Some(b'F' | b'f' | b'N' | b'n') => Valor::Logico(false),
                _ => Valor::Nulo,
            },
            b'D' => data(texto().trim_matches([' ', '\0'])),
            b'T' => data_e_hora(
                i32::from_le_bytes(le(bruto, 0)?),
                i32::from_le_bytes(le(bruto, 4)?),
                bruto,
            ),
            b'I' => Valor::Inteiro(i32::from_le_bytes(le(bruto, 0)?).to_string()),
            b'Y' => {
                let n = i64::from_le_bytes(le(bruto, 0)?);
                let (inteiro, resto) = (n.unsigned_abs() / 10_000, n.unsigned_abs() % 10_000);
                let sinal = if n < 0 { "-" } else { "" };
                Valor::Decimal(format!("{sinal}{inteiro}.{resto:04}"))
            }
            // No Visual FoxPro é um número de 8 bytes; no dBase, um memo binário.
            b'B' if self.vfp => Valor::Decimal(f64::from_le_bytes(le(bruto, 0)?).to_string()),
            b'M' | b'G' | b'P' | b'B' | b'W' => self.memo_de(c, bruto)?,
            _ => binario(bruto),
        })
    }

    fn memo_de(&self, c: &Campo, bruto: &[u8]) -> Resultado<Valor> {
        let bloco = if bruto.len() == 4 {
            u32::from_le_bytes(le(bruto, 0)?) as usize
        } else {
            match String::from_utf8_lossy(bruto).trim_matches([' ', '\0']) {
                "" => 0,
                n => n
                    .parse()
                    .map_err(|_| malformado(format!("ponteiro de memo errado em {}", c.nome)))?,
            }
        };
        if bloco == 0 {
            return Ok(Valor::Nulo);
        }
        let memo = self.memo.as_ref().ok_or_else(|| {
            ErroBanco::novo(
                ClasseErro::Truncado,
                "falta o arquivo de memo desta tabela",
                "ponha o .dbt ou o .fpt ao lado do .dbf",
            )
        })?;
        let em = bloco
            .checked_mul(memo.bloco)
            .filter(|em| *em < memo.dados.len())
            .ok_or_else(|| truncado("o memo aponta para fora do arquivo"))?;
        let (conteudo, e_texto) = match memo.tipo {
            TipoMemo::Fpt => {
                let tamanho = u32::from_be_bytes(le(&memo.dados, em + 4)?) as usize;
                let tipo = u32::from_be_bytes(le(&memo.dados, em)?);
                (pedaco(&memo.dados, em + 8, tamanho)?, tipo == 1)
            }
            TipoMemo::Dbt4 if memo.dados[em..].starts_with(&[0xFF, 0xFF, 0x08, 0x00]) => {
                // O tamanho conta os 8 bytes do cabeçalho do bloco.
                let tamanho = (u32::from_le_bytes(le(&memo.dados, em + 4)?) as usize)
                    .checked_sub(8)
                    .ok_or_else(|| malformado("bloco de memo com tamanho errado"))?;
                (pedaco(&memo.dados, em + 8, tamanho)?, true)
            }
            TipoMemo::Dbt4 => return Err(malformado("bloco de memo sem a marca do dBase IV")),
            TipoMemo::Dbt3 => {
                let resto = &memo.dados[em..];
                let fim = resto.iter().position(|b| *b == 0x1A).unwrap_or(resto.len());
                (&resto[..fim], true)
            }
        };
        if e_texto && matches!(c.tipo, b'M') && !c.binario && conteudo.len() <= TETO_MEMO {
            // 0x8D 0x0A é a quebra que o editor do dBase põe só para caber na tela.
            let limpo = self.codificacao.decodificar(&sem_quebra_mole(conteudo));
            return Ok(Valor::Texto(
                limpo.trim_end_matches([' ', '\0']).to_string(),
            ));
        }
        Ok(binario(conteudo))
    }
}

fn sem_quebra_mole(b: &[u8]) -> Vec<u8> {
    let mut saida = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i..].starts_with(&[0x8D, 0x0A]) {
            i += 2;
        } else {
            saida.push(b[i]);
            i += 1;
        }
    }
    saida
}

fn pedaco(b: &[u8], em: usize, tamanho: usize) -> Resultado<&[u8]> {
    em.checked_add(tamanho)
        .and_then(|fim| b.get(em..fim))
        .ok_or_else(|| truncado("o memo acaba antes do esperado"))
}

fn binario(b: &[u8]) -> Valor {
    Valor::Binario {
        hex: hex::encode(&b[..b.len().min(32)]),
        bytes: b.len() as u64,
    }
}

/// Vazio é nulo; `****` (não coube) e lixo ficam como texto, à vista.
fn numero(t: &str) -> Valor {
    let sem_mais = t.strip_prefix('+').unwrap_or(t).trim_start();
    let digitos = sem_mais.strip_prefix('-').unwrap_or(sem_mais);
    let so_digitos = |t: &str| t.bytes().all(|b| b.is_ascii_digit());
    match digitos.split_once('.') {
        _ if t.is_empty() => Valor::Nulo,
        Some((i, f)) if so_digitos(i) && so_digitos(f) && !(i.is_empty() && f.is_empty()) => {
            let sinal = if digitos.len() < sem_mais.len() {
                "-"
            } else {
                ""
            };
            let i = if i.is_empty() { "0" } else { i };
            if f.is_empty() {
                Valor::Inteiro(format!("{sinal}{i}"))
            } else {
                Valor::Decimal(format!("{sinal}{i}.{f}"))
            }
        }
        None if !digitos.is_empty() && so_digitos(digitos) => Valor::Inteiro(sem_mais.to_string()),
        _ => Valor::Texto(t.to_string()),
    }
}

fn data(t: &str) -> Valor {
    if t.is_empty() || t == "00000000" {
        return Valor::Nulo;
    }
    match chrono::NaiveDate::parse_from_str(t, "%Y%m%d") {
        Ok(d) if t.len() == 8 => Valor::Data(d.format("%Y-%m-%d").to_string()),
        _ => Valor::Texto(t.to_string()),
    }
}

/// Dia juliano e milissegundos do dia. O FoxPro erra o milissegundo: arredonda para o segundo.
fn data_e_hora(dia: i32, ms: i32, bruto: &[u8]) -> Valor {
    const DIA_1970: i64 = 2_440_588;
    if bruto.iter().all(|b| matches!(b, 0 | b' ')) {
        return Valor::Nulo;
    }
    let segundos = (i64::from(dia) - DIA_1970) * 86_400 + (i64::from(ms) + 500).div_euclid(1000);
    match chrono::DateTime::from_timestamp(segundos, 0) {
        Some(d) if dia > 0 && (0..=86_400_000).contains(&ms) => {
            Valor::Data(d.format("%Y-%m-%dT%H:%M:%S").to_string())
        }
        _ => binario(bruto),
    }
}

/// `Some` = este tipo de arquivo tem memo.
fn tipo_do_arquivo(versao: u8) -> Resultado<Option<TipoMemo>> {
    let motivo = match versao {
        0x03 => return Ok(None),
        0x83 | 0xFB => return Ok(Some(TipoMemo::Dbt3)),
        0x8B => return Ok(Some(TipoMemo::Dbt4)),
        0x30..=0x32 | 0xF5 => return Ok(Some(TipoMemo::Fpt)),
        0x04 | 0x8C => "dBase 7",
        0x02 => "FoxBASE 1",
        0x43 | 0x63 | 0xCB => "tabela SQL do dBase IV",
        0xE5 => "Clipper com memo SMT",
        _ => {
            return Err(ErroBanco::novo(
                ClasseErro::NaoReconhecido,
                format!("não parece um arquivo dBase (primeiro byte 0x{versao:02X})"),
                "confira se este é mesmo o arquivo de dados",
            ))
        }
    };
    Err(ErroBanco::novo(
        ClasseErro::NaoSuportado,
        format!("{motivo} ainda não é lido"),
        "use a exportação do próprio programa",
    ))
}

fn ler_campos(b: &[u8], tamanho: usize, vfp: bool) -> Resultado<Vec<Campo>> {
    let mut campos = Vec::new();
    let mut inicio = 1usize;
    let mut bit = 0usize;
    for d in b.chunks(32) {
        if d[0] == 0x0D {
            break;
        }
        if d.len() < 32 {
            return Err(malformado("a lista de campos não termina"));
        }
        let nome = d[..11].split(|b| *b == 0).next().unwrap_or_default();
        let nome = String::from_utf8_lossy(nome).trim().to_string();
        if nome.is_empty() {
            return Err(malformado("há um campo sem nome"));
        }
        let tipo = d[11].to_ascii_uppercase();
        let marcas = if vfp { d[18] } else { 0 };
        // Texto com mais de 255 letras guarda o resto do tamanho no byte dos decimais.
        let largura = usize::from(d[16])
            + if tipo == b'C' {
                usize::from(d[17]) * 256
            } else {
                0
            };
        let mut proximo_bit = |usa: bool| {
            usa.then(|| {
                bit += 1;
                bit - 1
            })
        };
        let bit_tamanho = proximo_bit(vfp && matches!(tipo, b'V' | b'Q'));
        let bit_nulo = proximo_bit(marcas & 2 != 0);
        campos.push(Campo {
            nome,
            tipo,
            inicio,
            tamanho: largura,
            sistema: marcas & 1 != 0 || tipo == b'0',
            binario: marcas & 4 != 0,
            bit_nulo,
            bit_tamanho,
        });
        inicio += largura;
    }
    if campos.is_empty() || inicio != tamanho {
        return Err(malformado(format!(
            "os campos somam {inicio} bytes e o registro diz ter {tamanho}"
        )));
    }
    Ok(campos)
}

fn escolher_codificacao(
    marca: u8,
    vfp: bool,
    pedida: Option<&str>,
) -> Resultado<(Codificacao, bool)> {
    let (nome, suposta) = match (pedida, marca) {
        (Some(p), _) => (p, false),
        (None, 0x01 | 0x09 | 0x0B | 0x0D | 0x0F | 0x11 | 0x15 | 0x18 | 0x19 | 0x1B) => {
            ("cp437", false)
        }
        (None, 0x02 | 0x0A | 0x0E | 0x10 | 0x12 | 0x14 | 0x16 | 0x1A | 0x1D | 0x25 | 0x37) => {
            ("cp850", false)
        }
        (None, 0x03 | 0x57 | 0x58 | 0x59) => ("windows-1252", false),
        (None, 0x26 | 0x65) => ("ibm866", false),
        (None, 0xC8) => ("windows-1250", false),
        (None, 0xC9) => ("windows-1251", false),
        // Sem marca: programa de DOS gravava em 850; o Visual FoxPro, em 1252.
        (None, 0) => (if vfp { "windows-1252" } else { "cp850" }, true),
        (None, outra) => {
            return Err(ErroBanco::novo(
                ClasseErro::NaoSuportado,
                format!("o arquivo usa uma tabela de letras que não conheço (0x{outra:02X})"),
                "diga a codificação, como cp850 ou windows-1252",
            ))
        }
    };
    let c = Codificacao::por_nome(nome).ok_or_else(|| {
        ErroBanco::novo(
            ClasseErro::Selecao,
            format!("codificação desconhecida: {nome}"),
            "use cp437, cp850, windows-1252 ou utf-8",
        )
    })?;
    Ok((c, suposta))
}

/// O `.fpt` ou `.dbt` de mesmo nome, em qualquer caixa.
fn memos_ao_lado(dbf: &Path) -> Vec<PathBuf> {
    let (Some(pasta), Some(base)) = (dbf.parent(), dbf.file_stem()) else {
        return Vec::new();
    };
    let mut achados: Vec<PathBuf> = std::fs::read_dir(pasta)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_stem().is_some_and(|b| b.eq_ignore_ascii_case(base))
                && p.extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("fpt") || e.eq_ignore_ascii_case("dbt"))
        })
        .collect();
    achados.sort();
    achados
}

impl BancoLocal for Dbf {
    fn tabelas(&self) -> Resultado<Vec<Tabela>> {
        Ok(vec![Tabela {
            nome: self.tabela.clone(),
            colunas: self
                .visiveis()
                .map(|c| Coluna {
                    nome: c.nome.clone(),
                    tipo: char::from(c.tipo).to_string(),
                    anulavel: c.bit_nulo.is_some(),
                    // Só o índice que o FoxPro garante, sem filtro e de uma coluna.
                    chave: self
                        .indices
                        .iter()
                        .find(|i| i.garantido && i.filtro.is_none())
                        .filter(|i| i.expressao.eq_ignore_ascii_case(&c.nome))
                        .map(|_| 1),
                })
                .collect(),
            linhas: self.registros.checked_sub(self.apagados),
            ilegivel: None,
        }])
    }

    fn indices(&self, _tabela: &str) -> Resultado<Vec<Indice>> {
        Ok(self.indices.clone())
    }

    fn ler(&self, tabela: &str, depois: Option<&str>, max: usize) -> Resultado<Pagina> {
        if !tabela.eq_ignore_ascii_case(&self.tabela) {
            return Err(ErroBanco::novo(
                ClasseErro::Selecao,
                format!("não há tabela {tabela}"),
                format!("use {}", self.tabela),
            ));
        }
        let inicio = match depois {
            None => 0,
            Some(d) => {
                let ruim = || {
                    ErroBanco::novo(
                        ClasseErro::Selecao,
                        "continuação malformada",
                        "recomece sem `depois`",
                    )
                };
                let (impressao, i) = d.split_once(':').ok_or_else(ruim)?;
                if impressao != self.impressao() {
                    return Err(ErroBanco::novo(
                        ClasseErro::Mudou,
                        "o arquivo mudou desde a página anterior",
                        "recomece sem `depois`",
                    ));
                }
                i.parse::<u64>().map_err(|_| ruim())?
            }
        };
        let max = max.clamp(1, 1000);
        let mut leitor = self.registros_a_partir(inicio)?;
        let mut registro = vec![0u8; self.tamanho];
        let mut linhas = Vec::new();
        let mut continuacao = None;
        for i in inicio..self.registros {
            if let Err(e) = leitor.read_exact(&mut registro) {
                if e.kind() != std::io::ErrorKind::UnexpectedEof {
                    return Err(e.into());
                }
                if linhas.is_empty() {
                    return Err(truncado(format!(
                        "o arquivo diz ter {} registros e acaba no {i}",
                        self.registros
                    )));
                }
                // Entrega o que leu; a próxima página é que dá o erro.
                continuacao = Some(i);
                break;
            }
            if registro[0] == b'*' {
                continue;
            }
            if linhas.len() == max {
                continuacao = Some(i);
                break;
            }
            linhas.push(self.valores(&registro)?);
        }
        Ok(Pagina {
            colunas: self.visiveis().map(|c| c.nome.clone()).collect(),
            linhas,
            continuacao: continuacao.map(|i| format!("{}:{i}", self.impressao())),
        })
    }

    fn impressao(&self) -> &str {
        self.copia.impressao()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// nome, tipo, tamanho, decimais, marcas do Visual FoxPro
    type Desc<'a> = (&'a str, u8, u8, u8, u8);

    fn montar(versao: u8, marca: u8, campos: &[Desc], registros: &[Vec<u8>]) -> Vec<u8> {
        let mut b = vec![0u8; 32];
        b[0] = versao;
        b[4..8].copy_from_slice(&(registros.len() as u32).to_le_bytes());
        b[29] = marca;
        for (nome, tipo, tamanho, decimais, marcas) in campos {
            let mut d = [0u8; 32];
            d[..nome.len()].copy_from_slice(nome.as_bytes());
            (d[11], d[16], d[17], d[18]) = (*tipo, *tamanho, *decimais, *marcas);
            b.extend(d);
        }
        b.push(0x0D);
        if (0x30..=0x32).contains(&versao) {
            b.extend([0u8; 263]);
        }
        let cabecalho = b.len() as u16;
        b[8..10].copy_from_slice(&cabecalho.to_le_bytes());
        let tamanho = 1 + campos.iter().map(|c| u16::from(c.2)).sum::<u16>();
        b[10..12].copy_from_slice(&tamanho.to_le_bytes());
        for r in registros {
            assert_eq!(r.len(), usize::from(tamanho));
            b.extend(r);
        }
        b.push(0x1A);
        b
    }

    fn abrir(nome: &str, dbf: &[u8], memo: Option<(&str, &[u8])>) -> Resultado<Dbf> {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join(nome), dbf).unwrap();
        if let Some((nome, dados)) = memo {
            std::fs::write(d.path().join(nome), dados).unwrap();
        }
        // A pasta some no fim daqui: o leitor só depende da cópia dele.
        Dbf::abrir(&d.path().join(nome), 1 << 20, None)
    }

    const PESSOAS: &[Desc] = &[
        ("NOME", b'C', 6, 0, 0),
        ("SALDO", b'N', 7, 2, 0),
        ("ATIVO", b'L', 1, 0, 0),
        ("NASC", b'D', 8, 0, 0),
    ];

    #[test]
    fn dbase_iii_com_apagado_e_acento_do_dos() {
        let b = montar(
            0x03,
            0x02,
            PESSOAS,
            &[
                b" Jo\xC6o    12.50T19800229".to_vec(),
                b"*Rui      1.00F19850505".to_vec(),
                b" Ana     *****?        ".to_vec(),
            ],
        );
        let d = abrir("CLI.DBF", &b, None).unwrap();
        assert_eq!((d.apagados(), d.codificacao()), (1, ("cp850", false)));
        assert_eq!(d.tabelas().unwrap()[0].linhas, Some(2));
        let p = d.ler("cli", None, 1).unwrap();
        assert_eq!(
            p.linhas,
            [[
                Valor::Texto("João".into()),
                Valor::Decimal("12.50".into()),
                Valor::Logico(true),
                Valor::Data("1980-02-29".into())
            ]]
        );
        let p = d.ler("CLI", p.continuacao.as_deref(), 1).unwrap();
        assert_eq!(
            p.linhas[0][1..],
            [Valor::Texto("*****".into()), Valor::Nulo, Valor::Nulo]
        );
        assert_eq!(p.continuacao, None);
    }

    #[test]
    fn visual_foxpro_tipos_nulos_e_tamanho_variavel() {
        let campos: &[Desc] = &[
            ("ID", b'I', 4, 0, 4),
            ("NOME", b'V', 5, 0, 2),
            ("QUANDO", b'T', 8, 0, 2),
            ("VALOR", b'Y', 8, 0, 4),
            ("PESO", b'B', 8, 2, 4),
            ("_NullFlags", b'0', 1, 0, 5),
        ];
        let mut r = vec![b' '];
        r.extend((-42i32).to_le_bytes());
        r.extend(b"Eva\0\x03");
        r.extend(2_440_589i32.to_le_bytes());
        r.extend(3_599_999i32.to_le_bytes());
        r.extend((-123_456i64).to_le_bytes());
        r.extend(1.5f64.to_le_bytes());
        let mut nulos = r.clone();
        r.push(0b001); // o tamanho de NOME está no último byte
        nulos.push(0b110); // NOME e QUANDO nulos
        let d = abrir("v.dbf", &montar(0x32, 0x03, campos, &[r, nulos]), None).unwrap();
        let p = d.ler("v", None, 10).unwrap();
        assert_eq!(p.colunas, ["ID", "NOME", "QUANDO", "VALOR", "PESO"]);
        assert_eq!(
            p.linhas[0],
            [
                Valor::Inteiro("-42".into()),
                Valor::Texto("Eva".into()),
                Valor::Data("1970-01-02T01:00:00".into()),
                Valor::Decimal("-12.3456".into()),
                Valor::Decimal("1.5".into())
            ]
        );
        assert_eq!(p.linhas[1][1..3], [Valor::Nulo, Valor::Nulo]);
    }

    #[test]
    fn memos_dos_tres_formatos() {
        let mut fpt = vec![0u8; 512];
        fpt[6..8].copy_from_slice(&64u16.to_be_bytes());
        fpt.extend([0, 0, 0, 1, 0, 0, 0, 3]);
        fpt.extend(b"ola");
        let mut dbt3 = vec![0u8; 512];
        dbt3.extend(b"um\x8D\x0A dois\x1A\x1A");
        let mut dbt4 = vec![0u8; 1024];
        dbt4[20..22].copy_from_slice(&1024u16.to_le_bytes());
        dbt4.extend([0xFF, 0xFF, 8, 0, 11, 0, 0, 0]);
        dbt4.extend(b"sim");
        for (versao, arquivo, dados, bloco, esperado) in [
            (0xF5, "M.FPT", &fpt, "8", "ola"),
            (0x83, "m.dbt", &dbt3, "1", "um dois"),
            (0x8B, "m.dbt", &dbt4, "1", "sim"),
        ] {
            let registros = [format!(" {bloco:>10}").into_bytes(), vec![b' '; 11]];
            let b = montar(versao, 1, &[("OBS", b'M', 10, 0, 0)], &registros);
            let d = abrir("m.dbf", &b, Some((arquivo, dados))).unwrap();
            let p = d.ler("m", None, 10).unwrap();
            assert_eq!(p.linhas, [[Valor::Texto(esperado.into())], [Valor::Nulo]]);
            // Sem o arquivo de memo é erro, não vazio.
            let d = abrir("m.dbf", &b, None).unwrap();
            let e = d.ler("m", None, 10).unwrap_err();
            assert_eq!(e.classe, ClasseErro::Truncado);
        }
    }

    #[test]
    fn arquivo_cortado_entrega_o_que_tem_e_depois_avisa() {
        let r = b" Ana      1.00T19900101".to_vec();
        let mut b = montar(0x03, 1, PESSOAS, &[r.clone(), r.clone(), r]);
        b.truncate(b.len() - 10);
        let d = abrir("c.dbf", &b, None).unwrap();
        let p = d.ler("c", None, 10).unwrap();
        assert_eq!(p.linhas.len(), 2);
        let e = d.ler("c", p.continuacao.as_deref(), 10).unwrap_err();
        assert_eq!(e.classe, ClasseErro::Truncado);
    }

    #[test]
    fn cabecalho_hostil_da_erro_e_nao_panico() {
        let bom = montar(0x03, 1, PESSOAS, &[]);
        for (onde, valor, classe) in [
            (0, 0x04, ClasseErro::NaoSuportado),
            (0, 0x77, ClasseErro::NaoReconhecido),
            (15, 1, ClasseErro::NaoSuportado),
            (9, 0xFF, ClasseErro::Malformado),
            (10, 99, ClasseErro::Malformado),
            (29, 0xEE, ClasseErro::NaoSuportado),
        ] {
            let mut b = bom.clone();
            b[onde] = valor;
            assert_eq!(
                abrir("h.dbf", &b, None).err().unwrap().classe,
                classe,
                "{onde}"
            );
        }
        for n in 0..bom.len() {
            let _ = abrir("h.dbf", &bom[..n], None);
        }
    }

    #[test]
    fn indice_garantido_vira_chave() {
        let d = tempfile::tempdir().unwrap();
        let campos: &[Desc] = &[("CODIGO", b'C', 2, 0, 0), ("NOME", b'C', 2, 0, 0)];
        std::fs::write(d.path().join("t.dbf"), montar(0x03, 1, campos, &[])).unwrap();
        std::fs::write(d.path().join("T.CDX"), indices_dbf::testes::montar_cdx()).unwrap();
        let b = Dbf::abrir(&d.path().join("t.dbf"), 1 << 20, None).unwrap();
        assert_eq!(b.tabelas().unwrap()[0].chave(), ["CODIGO"]);
        assert_eq!(b.indices("t").unwrap().len(), 2);
    }

    #[test]
    fn numeros() {
        for (t, v) in [
            ("-.5", Valor::Decimal("-0.5".into())),
            ("+7", Valor::Inteiro("7".into())),
            ("3.", Valor::Inteiro("3".into())),
            ("1,5", Valor::Texto("1,5".into())),
            ("", Valor::Nulo),
        ] {
            assert_eq!(numero(t), v, "{t}");
        }
    }
}
