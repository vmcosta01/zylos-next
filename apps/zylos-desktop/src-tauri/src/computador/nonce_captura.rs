//! Nonce de frescor em captura (CÓRTEX C20), usado como prova de corrida.
//!
//! Cada print que o controle do computador guarda leva, num bloco tEXt do PNG
//! com a chave "zylos-nonce", o nonce da corrida (variável ZYLOS_NONCE_CAPTURA,
//! ou um gerado na subida do app). Quem usa o print como prova (o E2E) só
//! aceita print com o nonce da corrida dele: captura de outra corrida é recusada.
//! Só biblioteca padrão, sem crates: o módulo entra por `#[path]` em dois binários.
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;
use std::time::{SystemTime, UNIX_EPOCH};
pub const CHAVE: &str = "zylos-nonce";
pub const VARIAVEL: &str = "ZYLOS_NONCE_CAPTURA";
const ASSINATURA: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];
// CRC-32 IEEE, polinômio refletido 0xEDB88320, início 0xFFFFFFFF, xor final.
fn crc32(dados: &[u8]) -> u32 {
    let mut crc = 0xFFFFFFFFu32;
    for byte in dados {
        crc ^= *byte as u32;
        for _ in 0..8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xEDB88320;
            } else {
                crc >>= 1;
            }
        }
    }
    !crc
}
// Nonce serve se for ASCII visível de 1 a 64 bytes.
fn visivel(texto: &str) -> bool {
    let bytes = texto.as_bytes();
    !bytes.is_empty() && bytes.len() <= 64 && bytes.iter().all(|b| (0x20..=0x7E).contains(b))
}
fn assinatura_ok(png: &[u8]) -> bool {
    png.len() >= ASSINATURA.len() && png[..ASSINATURA.len()] == ASSINATURA
}
// inteiro big-endian de 4 bytes.
fn ler_u32(bytes: &[u8]) -> u32 {
    ((bytes[0] as u32) << 24)
        | ((bytes[1] as u32) << 16)
        | ((bytes[2] as u32) << 8)
        | bytes[3] as u32
}
// Insere o bloco tEXt logo depois do IHDR e devolve o PNG novo.
pub fn inserir(png: &[u8], nonce: &str) -> Option<Vec<u8>> {
    if !assinatura_ok(png) || !visivel(nonce) || png.len() < 16 {
        return None;
    }
    let tam_ihdr = ler_u32(&png[8..12]) as usize;
    if &png[12..16] != b"IHDR" {
        return None;
    }
    if tam_ihdr != 13 || ler(png).is_some() {
        // IHDR fora do padrão, ou o print já tem nonce: não grava um segundo.
        return None;
    }
    let fim_ihdr = 16usize.checked_add(tam_ihdr)?.checked_add(4)?;
    if png.len() < fim_ihdr {
        return None;
    }
    let chave = CHAVE.as_bytes();
    let valor = nonce.as_bytes();
    let mut dados = Vec::with_capacity(chave.len() + 1 + valor.len());
    dados.extend_from_slice(chave);
    dados.push(0);
    dados.extend_from_slice(valor);
    let mut tipo_e_dados = b"tEXt".to_vec();
    tipo_e_dados.extend_from_slice(&dados);
    let crc = crc32(&tipo_e_dados);
    let mut novo = Vec::with_capacity(png.len() + 12 + dados.len());
    novo.extend_from_slice(&png[..fim_ihdr]);
    novo.extend_from_slice(&(dados.len() as u32).to_be_bytes());
    novo.extend_from_slice(b"tEXt");
    novo.extend_from_slice(&dados);
    novo.extend_from_slice(&crc.to_be_bytes());
    novo.extend_from_slice(&png[fim_ihdr..]);
    Some(novo)
}
// Percorre os blocos até IEND e devolve o texto do primeiro tEXt da chave.
pub fn ler(png: &[u8]) -> Option<String> {
    if !assinatura_ok(png) {
        return None;
    }
    let mut pos = 8usize;
    while pos + 12 <= png.len() {
        let tam = ler_u32(&png[pos..pos + 4]) as usize;
        let tipo = png[pos + 4..pos + 8].to_vec();
        let fim_dados = pos.checked_add(8)?.checked_add(tam)?;
        if fim_dados.checked_add(4)? > png.len() {
            return None;
        }
        let dados = &png[pos + 8..fim_dados];
        if tipo == b"tEXt".to_vec() {
            if let Some(zero) = dados.iter().position(|b| *b == 0) {
                if &dados[..zero] == CHAVE.as_bytes() {
                    return String::from_utf8(dados[zero + 1..].to_vec()).ok();
                }
            }
        }
        if tipo == b"IEND".to_vec() {
            return None;
        }
        pos = fim_dados + 4;
    }
    None
}
// Prova: só vale o print do nonce da corrida.
pub fn da_corrida(png: &[u8], nonce: &str) -> bool {
    ler(png) == Some(nonce.to_string())
}
// Nonce da corrida: variável de ambiente ou 16 dígitos hex de um hash.
pub fn gerar() -> String {
    if let Ok(valor) = std::env::var(VARIAVEL) {
        if visivel(&valor) {
            return valor;
        }
    }
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|tempo| tempo.as_nanos())
        .unwrap_or(0);
    let semente = (nanos, std::process::id());
    let hash = RandomState::new().hash_one(semente);
    format!("{hash:016x}")
}
#[cfg(test)]
mod testes {
    use super::*;
    fn crc_de(tipo: &[u8], dados: &[u8]) -> u32 {
        let mut tudo = tipo.to_vec();
        tudo.extend_from_slice(dados);
        crc32(&tudo)
    }
    // Assinatura + IHDR (13 bytes) + IEND, com CRC certos.
    fn png_minimo() -> Vec<u8> {
        let ihdr = [0u8, 0, 0, 1, 0, 0, 0, 1, 8, 2, 0, 0, 0];
        let mut png = ASSINATURA.to_vec();
        png.extend_from_slice(&(ihdr.len() as u32).to_be_bytes());
        png.extend_from_slice(b"IHDR");
        png.extend_from_slice(&ihdr);
        png.extend_from_slice(&crc_de(b"IHDR", &ihdr).to_be_bytes());
        png.extend_from_slice(&0u32.to_be_bytes());
        png.extend_from_slice(b"IEND");
        png.extend_from_slice(&crc_de(b"IEND", b"").to_be_bytes());
        png
    }
    #[test]
    fn crc_conhecido() {
        assert_eq!(crc32(b"123456789"), 0xCBF43926);
    }
    #[test]
    fn ida_e_volta() {
        let novo = inserir(&png_minimo(), "corrida-7").expect("inserir");
        assert_eq!(ler(&novo).as_deref(), Some("corrida-7"));
    }
    #[test]
    fn outra_corrida_recusada() {
        let novo = inserir(&png_minimo(), "corrida-7").expect("inserir");
        assert!(da_corrida(&novo, "corrida-7"));
        assert!(!da_corrida(&novo, "corrida-outra"));
    }
    #[test]
    fn sem_bloco_da_none() {
        assert_eq!(ler(&png_minimo()), None);
    }
    #[test]
    fn truncado_nao_quebra() {
        let novo = inserir(&png_minimo(), "abc").expect("inserir");
        let meio = novo.len() / 2;
        for corte in [0usize, 1, 8, 12, 20, 33, meio, novo.len()] {
            let _ = ler(&novo[..corte]);
        }
    }
    #[test]
    fn nonce_vazio_dá_none() {
        assert!(inserir(&png_minimo(), "").is_none());
        assert!(inserir(&png_minimo(), &"x".repeat(65)).is_none());
        assert!(inserir(&png_minimo(), "com\taba").is_none());
    }
}
