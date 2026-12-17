//! Cifra por quadro de mídia no estilo SFrame (RFC 9605), suíte
//! AES_128_GCM_SHA256_128. A chave base de cada pessoa vem do grupo (época).

use std::collections::HashMap;

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes128Gcm, Nonce};
use hkdf::Hkdf;
use sha2::Sha256;

/// Suíte AES_128_GCM_SHA256_128.
const SUITE: u16 = 0x0001;
/// Tamanho da tag de autenticação.
const TAG: usize = 16;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum Erro {
    #[error("cabeçalho ausente ou curto demais")]
    CabecalhoCurto,
    #[error("bytes extras do cabeçalho truncados")]
    CabecalhoTruncado,
    #[error("chave desconhecida: {0}")]
    KidDesconhecido(u64),
    #[error("entrada curta demais para conter quadro e tag")]
    CurtoDemais,
    #[error("tag de autenticação inválida")]
    TagInvalida,
    #[error("contador de quadros estourou")]
    ContadorEstourou,
    #[error("quadro repetido ou velho demais")]
    ContadorRepetido,
}

/// Segredo de 32 bytes de uma pessoa numa época do grupo (vem de fora).
#[derive(Clone)]
pub struct ChaveBase([u8; 32]);

impl ChaveBase {
    pub fn nova(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }
}

/// Deriva a chave AES-128 e o sal do nonce para `kid` (RFC 9605, seção 4.4.2).
pub fn derivar(base: &ChaveBase, kid: u64) -> ([u8; 16], [u8; 12]) {
    let hk = Hkdf::<Sha256>::new(None, &base.0);
    let rotulo = |nome: &str| {
        let mut r = nome.as_bytes().to_vec();
        r.extend_from_slice(&kid.to_be_bytes());
        r.extend_from_slice(&SUITE.to_be_bytes());
        r
    };
    let mut chave = [0u8; 16];
    let mut sal = [0u8; 12];
    hk.expand(&rotulo("SFrame 1.0 Secret key "), &mut chave)
        .expect("16 bytes cabem no HKDF-SHA256");
    hk.expand(&rotulo("SFrame 1.0 Secret salt "), &mut sal)
        .expect("12 bytes cabem no HKDF-SHA256");
    (chave, sal)
}

/// Põe `v` no cabeçalho: até 7 vai no próprio byte de configuração; acima disso,
/// em bytes extras big-endian de tamanho mínimo (o campo guarda tamanho - 1).
fn por_campo(v: u64, desloc: u32, cfg: &mut u8, extras: &mut Vec<u8>) {
    if v < 8 {
        *cfg |= (v as u8) << desloc;
    } else {
        let n = (64 - v.leading_zeros()).div_ceil(8) as usize;
        *cfg |= (0x08 | (n as u8 - 1)) << desloc;
        extras.extend_from_slice(&v.to_be_bytes()[8 - n..]);
    }
}

/// Cabeçalho da RFC 9605, seção 4.3: `|X|K K K|Y|C C C|`, depois o kid e o
/// contador estendidos.
pub fn escrever_cabecalho(kid: u64, ctr: u64) -> Vec<u8> {
    let mut cfg = 0u8;
    let mut extras = Vec::with_capacity(16);
    por_campo(kid, 4, &mut cfg, &mut extras);
    por_campo(ctr, 0, &mut cfg, &mut extras);
    let mut saida = Vec::with_capacity(1 + extras.len());
    saida.push(cfg);
    saida.extend_from_slice(&extras);
    saida
}

fn ler_campo(meio_byte: u8, dados: &[u8], pos: &mut usize) -> Result<u64, Erro> {
    if meio_byte & 0x08 == 0 {
        return Ok(u64::from(meio_byte & 0x07));
    }
    let n = usize::from(meio_byte & 0x07) + 1;
    let pedaco = dados.get(*pos..*pos + n).ok_or(Erro::CabecalhoTruncado)?;
    *pos += n;
    Ok(pedaco.iter().fold(0u64, |v, b| (v << 8) | u64::from(*b)))
}

/// Lê o cabeçalho: devolve (kid, contador, tamanho do cabeçalho).
pub fn ler_cabecalho(sframe: &[u8]) -> Result<(u64, u64, usize), Erro> {
    let cfg = *sframe.first().ok_or(Erro::CabecalhoCurto)?;
    let mut pos = 1;
    let kid = ler_campo(cfg >> 4, sframe, &mut pos)?;
    let ctr = ler_campo(cfg & 0x0f, sframe, &mut pos)?;
    Ok((kid, ctr, pos))
}

/// Janela anti-repetição: maior contador visto e os 127 anteriores (bit 0 = maior).
#[derive(Default)]
struct Janela {
    maior: u64,
    vistos: u128,
    vazia: bool,
}

impl Janela {
    fn nova() -> Self {
        Self {
            vazia: true,
            ..Self::default()
        }
    }

    fn aceita(&self, ctr: u64) -> bool {
        if self.vazia || ctr > self.maior {
            return true;
        }
        let idx = self.maior - ctr;
        idx < 128 && (self.vistos >> idx) & 1 == 0
    }

    fn marcar(&mut self, ctr: u64) {
        if self.vazia {
            *self = Self {
                maior: ctr,
                vistos: 1,
                vazia: false,
            };
        } else if ctr > self.maior {
            let d = ctr - self.maior;
            self.vistos = if d >= 128 { 1 } else { (self.vistos << d) | 1 };
            self.maior = ctr;
        } else {
            let idx = self.maior - ctr;
            if idx < 128 {
                self.vistos |= 1u128 << idx;
            }
        }
    }
}

/// Nonce = sal XOR contador (big-endian, alinhado à direita).
fn nonce(sal: &[u8; 12], ctr: u64) -> [u8; 12] {
    let mut n = *sal;
    for (i, b) in ctr.to_be_bytes().iter().enumerate() {
        n[4 + i] ^= b;
    }
    n
}

fn preparar(base: &ChaveBase, kid: u64) -> (Aes128Gcm, [u8; 12]) {
    let (chave, sal) = derivar(base, kid);
    let aead = Aes128Gcm::new_from_slice(&chave).expect("chave de 16 bytes");
    (aead, sal)
}

/// Cifra os quadros que esta pessoa envia.
pub struct Cifrador {
    kid: u64,
    ctr: u64,
    aead: Aes128Gcm,
    sal: [u8; 12],
}

impl Cifrador {
    pub fn novo(base: &ChaveBase, kid: u64) -> Self {
        let (aead, sal) = preparar(base, kid);
        Self {
            kid,
            ctr: 0,
            aead,
            sal,
        }
    }

    /// Devolve cabeçalho ++ cifrado ++ tag. `metadados` (p.ex. bytes que ficam em
    /// claro para o servidor) entram na autenticação.
    pub fn cifrar(&mut self, metadados: &[u8], quadro: &[u8]) -> Result<Vec<u8>, Erro> {
        if self.ctr == u64::MAX {
            return Err(Erro::ContadorEstourou);
        }
        let mut saida = escrever_cabecalho(self.kid, self.ctr);
        let mut aad = saida.clone();
        aad.extend_from_slice(metadados);
        let n = nonce(&self.sal, self.ctr);
        let cifrado = self
            .aead
            .encrypt(
                Nonce::from_slice(&n),
                Payload {
                    msg: quadro,
                    aad: &aad,
                },
            )
            .map_err(|_| Erro::TagInvalida)?;
        saida.extend_from_slice(&cifrado);
        self.ctr += 1;
        Ok(saida)
    }
}

struct Leitor {
    aead: Aes128Gcm,
    sal: [u8; 12],
    janela: Janela,
}

/// Decifra os quadros recebidos; uma chave por remetente (kid).
#[derive(Default)]
pub struct Decifrador {
    leitores: HashMap<u64, Leitor>,
}

impl Decifrador {
    /// Inclui (ou troca) a chave de `kid`, com janela nova. Incluir de novo a mesma
    /// chave não zera a janela (senão quadros velhos voltariam a ser aceitos). Cada
    /// época do grupo precisa de chave base nova: o `Cifrador` recomeça o contador.
    pub fn incluir(&mut self, base: &ChaveBase, kid: u64) {
        let (aead, sal) = preparar(base, kid);
        if self.leitores.get(&kid).is_some_and(|l| l.sal == sal) {
            return;
        }
        self.leitores.insert(
            kid,
            Leitor {
                aead,
                sal,
                janela: Janela::nova(),
            },
        );
    }

    pub fn remover(&mut self, kid: u64) {
        self.leitores.remove(&kid);
    }

    pub fn decifrar(&mut self, metadados: &[u8], sframe: &[u8]) -> Result<Vec<u8>, Erro> {
        let (kid, ctr, tam) = ler_cabecalho(sframe)?;
        let leitor = self
            .leitores
            .get_mut(&kid)
            .ok_or(Erro::KidDesconhecido(kid))?;
        if !leitor.janela.aceita(ctr) {
            return Err(Erro::ContadorRepetido);
        }
        let cifrado = &sframe[tam..];
        if cifrado.len() < TAG {
            return Err(Erro::CurtoDemais);
        }
        let mut aad = sframe[..tam].to_vec();
        aad.extend_from_slice(metadados);
        let n = nonce(&leitor.sal, ctr);
        let claro = leitor
            .aead
            .decrypt(
                Nonce::from_slice(&n),
                Payload {
                    msg: cifrado,
                    aad: &aad,
                },
            )
            .map_err(|_| Erro::TagInvalida)?;
        leitor.janela.marcar(ctr);
        Ok(claro)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KID_A: u64 = 3;

    fn chave(seed: u8) -> ChaveBase {
        let mut bytes = [0u8; 32];
        for (i, b) in bytes.iter_mut().enumerate() {
            *b = seed.wrapping_add(i as u8);
        }
        ChaveBase::nova(bytes)
    }

    fn meta(tag: u8) -> Vec<u8> {
        vec![b'm', tag]
    }

    fn quadro(tag: u8, len: usize) -> Vec<u8> {
        vec![tag; len]
    }

    fn decifrador_com(seed: u8, kid: u64) -> Decifrador {
        let mut d = Decifrador::default();
        d.incluir(&chave(seed), kid);
        d
    }

    #[test]
    fn ida_e_volta_3_quadros() {
        let mut c = Cifrador::novo(&chave(1), KID_A);
        let mut d = decifrador_com(1, KID_A);
        for i in 0..3u8 {
            let s = c.cifrar(&meta(0), &quadro(i, 12)).unwrap();
            assert_ne!(&s[s.len() - 12 - TAG..s.len() - TAG], &quadro(i, 12)[..]);
            assert_eq!(d.decifrar(&meta(0), &s).unwrap(), quadro(i, 12));
        }
    }

    #[test]
    fn cabecalho_ida_e_volta_todos_os_pares() {
        let vals = [0u64, 7, 8, 255, 256, u64::MAX];
        for &kid in &vals {
            for &ctr in &vals {
                let bytes = escrever_cabecalho(kid, ctr);
                let (k, c, tam) = ler_cabecalho(&bytes).unwrap();
                assert_eq!((k, c, tam), (kid, ctr, bytes.len()));
            }
        }
    }

    /// Vetores de cabeçalho da RFC 9605 (implementação de referência do grupo SFrame).
    #[test]
    fn cabecalho_vetores_da_rfc() {
        let m = u64::MAX;
        let casos: [(u64, u64, &str); 10] = [
            (0, 0, "00"),
            (0, 7, "07"),
            (7, 0, "70"),
            (7, 7, "77"),
            (0, 8, "0808"),
            (8, 0, "8008"),
            (8, 8, "880808"),
            (m, 0, "f0ffffffffffffffff"),
            (0, m, "0fffffffffffffffff"),
            (m, m, "ffffffffffffffffffffffffffffffffff"),
        ];
        for (kid, ctr, esperado) in casos {
            let hex: String = escrever_cabecalho(kid, ctr)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            assert_eq!(hex, esperado, "kid {kid} ctr {ctr}");
        }
    }

    #[test]
    fn byte_alterado_tag_invalida() {
        let mut c = Cifrador::novo(&chave(1), KID_A);
        let mut d = decifrador_com(1, KID_A);
        let mut s = c.cifrar(&meta(0), &quadro(1, 16)).unwrap();
        let n = s.len();
        s[n - 1] ^= 0x01;
        assert_eq!(d.decifrar(&meta(0), &s), Err(Erro::TagInvalida));
    }

    #[test]
    fn metadados_diferentes_tag_invalida() {
        let mut c = Cifrador::novo(&chave(1), KID_A);
        let mut d = decifrador_com(1, KID_A);
        let s = c.cifrar(&meta(1), &quadro(1, 16)).unwrap();
        assert_eq!(d.decifrar(&meta(2), &s), Err(Erro::TagInvalida));
    }

    #[test]
    fn mesmo_quadro_duas_vezes_contador_repetido() {
        let mut c = Cifrador::novo(&chave(1), KID_A);
        let mut d = decifrador_com(1, KID_A);
        let s = c.cifrar(&meta(0), &quadro(1, 8)).unwrap();
        assert!(d.decifrar(&meta(0), &s).is_ok());
        assert_eq!(d.decifrar(&meta(0), &s), Err(Erro::ContadorRepetido));
        d.incluir(&chave(1), KID_A);
        assert_eq!(d.decifrar(&meta(0), &s), Err(Erro::ContadorRepetido));
    }

    #[test]
    fn kid_desconhecido_e_remover() {
        let mut c = Cifrador::novo(&chave(1), KID_A);
        let s = c.cifrar(&meta(0), &quadro(1, 8)).unwrap();
        let mut d = Decifrador::default();
        assert_eq!(d.decifrar(&meta(0), &s), Err(Erro::KidDesconhecido(KID_A)));
        d.incluir(&chave(1), KID_A);
        assert!(d.decifrar(&meta(0), &s).is_ok());
        d.remover(KID_A);
        assert_eq!(d.decifrar(&meta(0), &s), Err(Erro::KidDesconhecido(KID_A)));
    }

    #[test]
    fn fora_de_ordem_ok() {
        let mut c = Cifrador::novo(&chave(1), KID_A);
        let mut d = decifrador_com(1, KID_A);
        let s0 = c.cifrar(&meta(0), &quadro(0, 8)).unwrap();
        let s1 = c.cifrar(&meta(0), &quadro(1, 8)).unwrap();
        let s2 = c.cifrar(&meta(0), &quadro(2, 8)).unwrap();
        assert_eq!(d.decifrar(&meta(0), &s2).unwrap(), quadro(2, 8));
        assert_eq!(d.decifrar(&meta(0), &s0).unwrap(), quadro(0, 8));
        assert_eq!(d.decifrar(&meta(0), &s1).unwrap(), quadro(1, 8));
    }

    #[test]
    fn chave_base_diferente_tag_invalida() {
        let mut c = Cifrador::novo(&chave(1), KID_A);
        let mut d = decifrador_com(2, KID_A);
        let s = c.cifrar(&meta(0), &quadro(1, 8)).unwrap();
        assert_eq!(d.decifrar(&meta(0), &s), Err(Erro::TagInvalida));
    }

    #[test]
    fn erros_de_formato() {
        assert_eq!(ler_cabecalho(&[]), Err(Erro::CabecalhoCurto));
        assert_eq!(ler_cabecalho(&[0x88]), Err(Erro::CabecalhoTruncado));
        let mut d = decifrador_com(1, KID_A);
        let so_cabecalho = escrever_cabecalho(KID_A, 0);
        assert_eq!(d.decifrar(&meta(0), &so_cabecalho), Err(Erro::CurtoDemais));
    }
}
