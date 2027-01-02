//! Cópia de segurança trancada (F110.1).
//!
//! Cada arquivo tem uma chave própria, guardada no cabeçalho, cifrada com a [`Chave`] desta
//! instalação. A chave da instalação também vai no cabeçalho, dentro da [`Fechadura`], que só o
//! código de recuperação abre: assim a cópia abre sozinha neste computador e, em outro, com o
//! código.
//!
//! Formato: cabeçalho de 147 bytes e blocos de 1 MiB em AES-256-GCM. O nonce do bloco leva o
//! número dele e se é o último, e o cabeçalho é dado associado: arquivo cortado, com blocos
//! trocados ou com outro cabeçalho não abre.

use std::io::{self, Read, Seek, SeekFrom, Write};

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use rand::{rngs::OsRng, RngCore};
use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

const MAGIA: &[u8; 10] = b"ZYLOSCOPIA";
const VERSAO: u8 = 1;
const BLOCO: usize = 1024 * 1024;
const SAL: usize = 16;
const NONCE: usize = 12;
const ETIQUETA: usize = 16;
/// Uma chave de 32 bytes cifrada: nonce, chave e etiqueta.
const CHAVE_CIFRADA: usize = NONCE + 32 + ETIQUETA;
const INICIO_SAL: usize = MAGIA.len() + 1;
const INICIO_FECHADURA: usize = INICIO_SAL + SAL;
const INICIO_CHAVE: usize = INICIO_FECHADURA + CHAVE_CIFRADA;
const CABECALHO: usize = INICIO_CHAVE + CHAVE_CIFRADA;
const BLOCO_CIFRADO: u64 = (BLOCO + ETIQUETA) as u64;
/// Sem I, L, O e U, que se confundem com 1, 0 e V.
const ALFABETO: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const LETRAS: usize = 25;

pub type Resultado<T> = std::result::Result<T, ErroCopia>;

#[derive(Debug, thiserror::Error)]
pub enum ErroCopia {
    #[error("{0}")]
    Io(#[from] io::Error),
    #[error("esta cópia foi trancada com outra chave: informe o código de recuperação")]
    PrecisaDoCodigo,
    #[error("o código de recuperação não abre esta cópia")]
    CodigoErrado,
    #[error("o código tem 25 letras e números, em 5 grupos de 5")]
    CodigoInvalido,
    #[error("a cópia está cortada ou foi alterada")]
    Estragada,
    #[error("esta cópia foi feita por um zylos mais novo")]
    FormatoNovo,
    #[error("a cifra falhou: {0}")]
    Cifra(String),
}

/// Chave que tranca as cópias de uma instalação.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
pub struct Chave([u8; 32]);

impl std::fmt::Debug for Chave {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Chave(oculta)")
    }
}

impl Chave {
    pub fn nova() -> Self {
        let mut c = Self([0; 32]);
        OsRng.fill_bytes(&mut c.0);
        c
    }

    fn dos_bytes(bytes: Vec<u8>) -> Resultado<Self> {
        let bytes = Zeroizing::new(bytes);
        <[u8; 32]>::try_from(bytes.as_slice())
            .map(Self)
            .map_err(|_| ErroCopia::Estragada)
    }

    fn aes(&self) -> Aes256Gcm {
        Aes256Gcm::new((&self.0).into())
    }

    /// Nonce aleatório na frente do texto cifrado.
    pub fn cifrar(&self, texto: &[u8]) -> Resultado<Vec<u8>> {
        let mut saida = vec![0; NONCE];
        OsRng.fill_bytes(&mut saida);
        let cifrado = self
            .aes()
            .encrypt(Nonce::from_slice(&saida), texto)
            .map_err(|e| ErroCopia::Cifra(e.to_string()))?;
        saida.extend(cifrado);
        Ok(saida)
    }

    pub fn decifrar(&self, dados: &[u8]) -> Resultado<Vec<u8>> {
        let (nonce, resto) = dados.split_at_checked(NONCE).ok_or(ErroCopia::Estragada)?;
        self.aes()
            .decrypt(Nonce::from_slice(nonce), resto)
            .map_err(|_| ErroCopia::Estragada)
    }
}

/// Código de recuperação novo, com 125 bits de sorteio: `XXXXX-XXXXX-XXXXX-XXXXX-XXXXX`.
pub fn novo_codigo() -> String {
    let mut sorteio = [0u8; LETRAS];
    OsRng.fill_bytes(&mut sorteio);
    let mut codigo = String::with_capacity(LETRAS + 4);
    for (i, b) in sorteio.iter().enumerate() {
        if i > 0 && i % 5 == 0 {
            codigo.push('-');
        }
        codigo.push(char::from(ALFABETO[usize::from(b % 32)]));
    }
    codigo
}

/// O código sem traços nem espaços, em maiúsculas, com O lido como 0 e I e L como 1.
pub fn normalizar(codigo: &str) -> Resultado<String> {
    let limpo: String = codigo
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .map(|c| match c.to_ascii_uppercase() {
            'O' => '0',
            'I' | 'L' => '1',
            c => c,
        })
        .collect();
    if limpo.len() == LETRAS && limpo.bytes().all(|b| ALFABETO.contains(&b)) {
        Ok(limpo)
    } else {
        Err(ErroCopia::CodigoInvalido)
    }
}

/// A chave da instalação, que só o código de recuperação abre.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fechadura {
    sal: [u8; SAL],
    chave_cifrada: Vec<u8>,
}

impl Fechadura {
    pub fn nova(chave: &Chave, codigo: &str) -> Resultado<Self> {
        let mut sal = [0; SAL];
        OsRng.fill_bytes(&mut sal);
        Ok(Self {
            sal,
            chave_cifrada: do_codigo(codigo, &sal)?.cifrar(&chave.0)?,
        })
    }

    pub fn abrir(&self, codigo: &str) -> Resultado<Chave> {
        do_codigo(codigo, &self.sal)?
            .decifrar(&self.chave_cifrada)
            .and_then(Chave::dos_bytes)
            .map_err(|_| ErroCopia::CodigoErrado)
    }
}

fn do_codigo(codigo: &str, sal: &[u8]) -> Resultado<Chave> {
    let codigo = Zeroizing::new(normalizar(codigo)?);
    crate::MasterKey::derive(codigo.as_bytes(), sal)
        .map(|k| Chave(*k.as_bytes()))
        .map_err(|e| ErroCopia::Cifra(e.to_string()))
}

fn nonce_do_bloco(indice: u64, ultimo: bool) -> [u8; NONCE] {
    let mut n = [0; NONCE];
    n[3..11].copy_from_slice(&indice.to_be_bytes());
    n[11] = u8::from(ultimo);
    n
}

/// Tranca o que é escrito nele. Só vale depois de [`Escritor::terminar`].
pub struct Escritor<W: Write> {
    destino: W,
    aes: Aes256Gcm,
    cabecalho: Vec<u8>,
    bloco: Zeroizing<Vec<u8>>,
    indice: u64,
}

impl<W: Write> Escritor<W> {
    pub fn novo(mut destino: W, chave: &Chave, fechadura: &Fechadura) -> Resultado<Self> {
        let do_arquivo = Chave::nova();
        let mut cabecalho = Vec::with_capacity(CABECALHO);
        cabecalho.extend(MAGIA);
        cabecalho.push(VERSAO);
        cabecalho.extend(fechadura.sal);
        cabecalho.extend(&fechadura.chave_cifrada);
        cabecalho.extend(chave.cifrar(&do_arquivo.0)?);
        if cabecalho.len() != CABECALHO {
            return Err(ErroCopia::Cifra("fechadura de tamanho errado".into()));
        }
        destino.write_all(&cabecalho)?;
        Ok(Self {
            destino,
            aes: do_arquivo.aes(),
            cabecalho,
            bloco: Zeroizing::new(Vec::with_capacity(BLOCO)),
            indice: 0,
        })
    }

    fn fechar_bloco(&mut self, ultimo: bool) -> io::Result<()> {
        let cifrado = self
            .aes
            .encrypt(
                Nonce::from_slice(&nonce_do_bloco(self.indice, ultimo)),
                Payload {
                    msg: &self.bloco,
                    aad: &self.cabecalho,
                },
            )
            .map_err(|e| io::Error::other(e.to_string()))?;
        self.destino.write_all(&cifrado)?;
        self.bloco.clear();
        self.indice += 1;
        Ok(())
    }

    /// Grava o último bloco. Sem isto, a cópia não abre.
    pub fn terminar(mut self) -> Resultado<W> {
        self.fechar_bloco(true)?;
        self.destino.flush()?;
        Ok(self.destino)
    }
}

impl<W: Write> Write for Escritor<W> {
    fn write(&mut self, dados: &[u8]) -> io::Result<usize> {
        if dados.is_empty() {
            return Ok(0);
        }
        // O bloco cheio só fecha quando chega mais um byte: até ali, ele pode ser o último.
        if self.bloco.len() == BLOCO {
            self.fechar_bloco(false)?;
        }
        let n = dados.len().min(BLOCO - self.bloco.len());
        self.bloco.extend_from_slice(&dados[..n]);
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.destino.flush()
    }
}

/// Se o arquivo é uma cópia trancada. Volta ao começo dele.
pub fn trancada<R: Read + Seek>(r: &mut R) -> io::Result<bool> {
    let mut inicio = Vec::new();
    r.seek(SeekFrom::Start(0))?;
    r.by_ref()
        .take(MAGIA.len() as u64)
        .read_to_end(&mut inicio)?;
    r.seek(SeekFrom::Start(0))?;
    Ok(inicio == MAGIA)
}

/// O conteúdo de uma cópia trancada, lido de qualquer ponto sem pôr o texto claro no disco.
pub struct Leitor<R: Read + Seek> {
    origem: R,
    aes: Aes256Gcm,
    cabecalho: Vec<u8>,
    blocos: u64,
    tamanho: u64,
    posicao: u64,
    /// O bloco decifrado de agora e o número dele.
    atual: u64,
    bloco: Zeroizing<Vec<u8>>,
}

impl<R: Read + Seek> Leitor<R> {
    /// Abre com a `chave` da instalação ou, se ela não serve, com o `codigo`. Devolve também a
    /// chave que abriu e a fechadura da cópia.
    pub fn abrir(
        mut origem: R,
        chave: Option<&Chave>,
        codigo: Option<&str>,
    ) -> Resultado<(Self, Chave, Fechadura)> {
        let total = origem.seek(SeekFrom::End(0))?;
        origem.seek(SeekFrom::Start(0))?;
        let mut cabecalho = vec![0; CABECALHO];
        origem
            .read_exact(&mut cabecalho)
            .map_err(|e| match e.kind() {
                io::ErrorKind::UnexpectedEof => ErroCopia::Estragada,
                _ => e.into(),
            })?;
        if !cabecalho.starts_with(MAGIA) {
            return Err(ErroCopia::Estragada);
        }
        if cabecalho[MAGIA.len()] != VERSAO {
            return Err(ErroCopia::FormatoNovo);
        }
        let mut sal = [0; SAL];
        sal.copy_from_slice(&cabecalho[INICIO_SAL..INICIO_FECHADURA]);
        let fechadura = Fechadura {
            sal,
            chave_cifrada: cabecalho[INICIO_FECHADURA..INICIO_CHAVE].to_vec(),
        };
        let com = |c: &Chave| {
            c.decifrar(&cabecalho[INICIO_CHAVE..])
                .and_then(Chave::dos_bytes)
        };
        let desta = chave.and_then(|c| com(c).ok().map(|a| (c.clone(), a)));
        let (chave, do_arquivo) = match (desta, codigo) {
            (Some(abriu), _) => abriu,
            (None, None) => return Err(ErroCopia::PrecisaDoCodigo),
            (None, Some(codigo)) => {
                let c = fechadura.abrir(codigo)?;
                let a = com(&c)?;
                (c, a)
            }
        };
        let cifrado = total.saturating_sub(CABECALHO as u64);
        let blocos = cifrado.div_ceil(BLOCO_CIFRADO);
        let etiquetas = blocos * ETIQUETA as u64;
        let sobra = cifrado % BLOCO_CIFRADO;
        if blocos == 0 || (sobra != 0 && sobra < ETIQUETA as u64) {
            return Err(ErroCopia::Estragada);
        }
        let mut leitor = Self {
            origem,
            aes: do_arquivo.aes(),
            cabecalho,
            blocos,
            tamanho: cifrado - etiquetas,
            posicao: 0,
            atual: u64::MAX,
            bloco: Zeroizing::default(),
        };
        // Arquivo cortado aparece já aqui: o último bloco tem marca própria.
        leitor.carregar(blocos - 1)?;
        Ok((leitor, chave, fechadura))
    }

    fn carregar(&mut self, indice: u64) -> Resultado<()> {
        if indice == self.atual {
            return Ok(());
        }
        self.origem
            .seek(SeekFrom::Start(CABECALHO as u64 + indice * BLOCO_CIFRADO))?;
        let mut cifrado = Vec::with_capacity(BLOCO + ETIQUETA);
        self.origem
            .by_ref()
            .take(BLOCO_CIFRADO)
            .read_to_end(&mut cifrado)?;
        let claro = self
            .aes
            .decrypt(
                Nonce::from_slice(&nonce_do_bloco(indice, indice + 1 == self.blocos)),
                Payload {
                    msg: &cifrado,
                    aad: &self.cabecalho,
                },
            )
            .map_err(|_| ErroCopia::Estragada)?;
        self.bloco = Zeroizing::new(claro);
        self.atual = indice;
        Ok(())
    }
}

impl<R: Read + Seek> Read for Leitor<R> {
    fn read(&mut self, saida: &mut [u8]) -> io::Result<usize> {
        if saida.is_empty() || self.posicao >= self.tamanho {
            return Ok(0);
        }
        self.carregar(self.posicao / BLOCO as u64)
            .map_err(|e| match e {
                ErroCopia::Io(e) => e,
                e => io::Error::new(io::ErrorKind::InvalidData, e.to_string()),
            })?;
        let inicio = (self.posicao % BLOCO as u64) as usize;
        let resto = self.bloco.get(inicio..).unwrap_or_default();
        let n = resto.len().min(saida.len());
        saida[..n].copy_from_slice(&resto[..n]);
        self.posicao += n as u64;
        Ok(n)
    }
}

impl<R: Read + Seek> Seek for Leitor<R> {
    fn seek(&mut self, para: SeekFrom) -> io::Result<u64> {
        let nova = match para {
            SeekFrom::Start(p) => Some(p),
            SeekFrom::End(d) => self.tamanho.checked_add_signed(d),
            SeekFrom::Current(d) => self.posicao.checked_add_signed(d),
        };
        self.posicao = nova.ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "posição antes do começo")
        })?;
        Ok(self.posicao)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Cursor;

    const CODIGO: &str = "AAAAA-BBBBB-CCCCC-DDDDD-EEEEE";

    fn conteudo(n: usize) -> Vec<u8> {
        (0..n).map(|i| (i * 7 + i / 251) as u8).collect()
    }

    fn trancar(dados: &[u8]) -> (Chave, Vec<u8>) {
        let chave = Chave::nova();
        let f = Fechadura::nova(&chave, CODIGO).unwrap();
        let mut e = Escritor::novo(Vec::new(), &chave, &f).unwrap();
        for pedaco in dados.chunks(300_007) {
            e.write_all(pedaco).unwrap();
        }
        (chave, e.terminar().unwrap())
    }

    fn ler(dados: Vec<u8>, chave: Option<&Chave>, codigo: Option<&str>) -> Resultado<Vec<u8>> {
        let (mut l, _, _) = Leitor::abrir(Cursor::new(dados), chave, codigo)?;
        let mut v = Vec::new();
        l.read_to_end(&mut v)?;
        Ok(v)
    }

    #[test]
    fn ida_e_volta_em_volta_do_tamanho_do_bloco() {
        for n in [0, 1, BLOCO - 1, BLOCO, BLOCO + 1, 2 * BLOCO, 2 * BLOCO + 7] {
            let dados = conteudo(n);
            let (chave, t) = trancar(&dados);
            assert!(trancada(&mut Cursor::new(&t)).unwrap());
            assert!(ler(t, Some(&chave), None).unwrap() == dados, "{n}");
        }
        assert!(!trancada(&mut Cursor::new(b"PK")).unwrap());
    }

    #[test]
    fn le_de_qualquer_ponto() {
        let dados = conteudo(2 * BLOCO + 7);
        let (chave, t) = trancar(&dados);
        let (mut l, _, _) = Leitor::abrir(Cursor::new(t), Some(&chave), None).unwrap();
        for de in [BLOCO - 3, 5, 2 * BLOCO - 1] {
            let mut b = [0; 8];
            l.seek(SeekFrom::Start(de as u64)).unwrap();
            l.read_exact(&mut b).unwrap();
            assert_eq!(b, dados[de..de + 8]);
        }
        assert_eq!(l.seek(SeekFrom::End(-1)).unwrap(), dados.len() as u64 - 1);
        assert!(l.seek(SeekFrom::Current(-(4 * BLOCO as i64))).is_err());
        l.seek(SeekFrom::End(10)).unwrap();
        assert_eq!(l.read(&mut [0; 4]).unwrap(), 0);
    }

    #[test]
    fn noutro_computador_so_abre_com_o_codigo() {
        let (chave, t) = trancar(b"processo do cliente");
        let outra = Chave::nova();
        for c in [None, Some(&outra)] {
            let e = ler(t.clone(), c, None).unwrap_err();
            assert!(matches!(e, ErroCopia::PrecisaDoCodigo), "{e}");
            let errado = Some("FFFFF-FFFFF-FFFFF-FFFFF-FFFFF");
            let e = ler(t.clone(), c, errado).unwrap_err();
            assert!(matches!(e, ErroCopia::CodigoErrado), "{e}");
            let certo = Some("aaaaa bbbbb ccccc ddddd eeeee");
            assert_eq!(ler(t.clone(), c, certo).unwrap(), b"processo do cliente");
        }
        let (_, abriu, f) = Leitor::abrir(Cursor::new(&t), None, Some(CODIGO)).unwrap();
        assert_eq!(abriu, chave);
        assert_eq!(f.abrir(CODIGO).unwrap(), chave);
    }

    #[test]
    fn nem_o_texto_nem_a_chave_aparecem_no_arquivo() {
        let (chave, t) = trancar(b"processo do cliente");
        assert!(!t.windows(19).any(|j| j == b"processo do cliente"));
        assert!(!t.windows(32).any(|j| j == chave.0));
        assert_eq!(format!("{chave:?}"), "Chave(oculta)");
    }

    #[test]
    fn cortada_ou_alterada_nao_abre() {
        let (chave, t) = trancar(&conteudo(2 * BLOCO + 5));
        let bloco = BLOCO_CIFRADO as usize;
        let cortes = [
            0,
            20,
            CABECALHO,
            CABECALHO + 3,
            CABECALHO + bloco,
            t.len() - 1,
        ];
        for corte in cortes {
            assert!(ler(t[..corte].to_vec(), Some(&chave), None).is_err());
        }
        for mudado in [
            INICIO_SAL,
            INICIO_FECHADURA,
            INICIO_CHAVE,
            CABECALHO,
            CABECALHO + bloco,
            t.len() - 1,
        ] {
            let mut t = t.clone();
            t[mudado] ^= 1;
            assert!(ler(t, Some(&chave), None).is_err(), "{mudado}");
        }
        let mut trocados = t[..CABECALHO].to_vec();
        trocados.extend(&t[CABECALHO + bloco..CABECALHO + 2 * bloco]);
        trocados.extend(&t[CABECALHO..CABECALHO + bloco]);
        trocados.extend(&t[CABECALHO + 2 * bloco..]);
        assert!(ler(trocados, Some(&chave), None).is_err());
        let mut nova = t;
        nova[MAGIA.len()] = 2;
        let e = ler(nova, Some(&chave), None).unwrap_err();
        assert!(matches!(e, ErroCopia::FormatoNovo));
    }

    #[test]
    fn codigo_sai_valido_e_diferente_e_perdoa_a_letra_parecida() {
        let codigos: std::collections::HashSet<_> = (0..1000).map(|_| novo_codigo()).collect();
        assert_eq!(codigos.len(), 1000);
        assert!(codigos
            .iter()
            .all(|c| c.len() == 29 && normalizar(c).is_ok()));
        assert_eq!(
            normalizar("ooooo-iiiii-lllll-aaaaa-22222").unwrap(),
            "000001111111111AAAAA22222"
        );
        for ruim in ["", "AAAAA", "UUUUU-UUUUU-UUUUU-UUUUU-UUUUU", "ááááá-ááááá"] {
            assert!(normalizar(ruim).is_err(), "{ruim}");
        }
    }
}
