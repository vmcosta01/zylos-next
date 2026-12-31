//! Saída de um programa com memória limitada (F80.1): guarda o começo e o fim.
//!
//! O erro costuma estar no fim. Até o teto a saída fica inteira; acima dele ficam 1/3 do
//! começo e 2/3 do fim, com uma linha no meio dizendo quanto saiu. Uma linha redesenhada
//! com `\r` vale só pelo último quadro, antes do limite.

use std::collections::VecDeque;
use std::io::{ErrorKind, Read};
use std::sync::Arc;

/// Quem recebe cada linha, sem a quebra, enquanto o programa roda.
pub type AoVivo = Arc<dyn Fn(&str) + Send + Sync>;

/// Bytes guardados de stdout e de stderr, cada um.
pub const MAX_GUARDADA: usize = 512 * 1024;

/// Linha maior que isto vai para o texto em pedaços.
const LINHA_MAX: usize = 8 * 1024;

/// Recebe a saída em pedaços e nunca guarda mais que o teto.
pub struct Coletor {
    max_comeco: usize,
    max_fim: usize,
    comeco: Vec<u8>,
    fim: VecDeque<u8>,
    total: usize,
    linhas: usize,
    /// A linha sendo escrita, ainda sem a quebra.
    linha: Vec<u8>,
    /// O quadro que um `\r` acabou de substituir; vale se o novo ficar em branco.
    anterior: Vec<u8>,
    /// O último byte foi `\r`: só o próximo diz se era fim de linha ou redesenho.
    retorno: bool,
}

fn contar_linhas(b: &[u8]) -> usize {
    b.iter().filter(|c| **c == b'\n').count()
}

/// O byte continua um caractere UTF-8 (não começa um).
fn continua(b: u8) -> bool {
    b & 0b1100_0000 == 0b1000_0000
}

impl Coletor {
    pub fn novo(max: usize) -> Self {
        Coletor {
            max_comeco: max / 3,
            max_fim: max - max / 3,
            comeco: Vec::new(),
            fim: VecDeque::new(),
            total: 0,
            linhas: 0,
            linha: Vec::new(),
            anterior: Vec::new(),
            retorno: false,
        }
    }

    pub fn empurrar(&mut self, mut pedaco: &[u8]) {
        while let Some(&b) = pedaco.first() {
            if b == b'\n' {
                let quebra: &[u8] = if self.retorno { b"\r\n" } else { b"\n" };
                self.despejar(quebra);
                pedaco = &pedaco[1..];
                continue;
            }
            if b == b'\r' {
                self.retorno = true;
                pedaco = &pedaco[1..];
                continue;
            }
            if self.retorno {
                self.redesenhar();
            }
            let n = pedaco
                .iter()
                .position(|c| matches!(c, b'\n' | b'\r'))
                .unwrap_or(pedaco.len());
            self.linha.extend_from_slice(&pedaco[..n]);
            pedaco = &pedaco[n..];
            if self.linha.len() >= LINHA_MAX {
                self.anterior.clear();
                let linha = std::mem::take(&mut self.linha);
                self.despejar_bruto(&linha);
            }
        }
    }

    /// Texto depois de um `\r`: começa outro quadro da mesma linha.
    fn redesenhar(&mut self) {
        self.retorno = false;
        let linha = std::mem::take(&mut self.linha);
        if !linha.trim_ascii().is_empty() {
            self.anterior = linha;
        }
    }

    fn despejar(&mut self, quebra: &[u8]) {
        self.retorno = false;
        let anterior = std::mem::take(&mut self.anterior);
        let mut linha = std::mem::take(&mut self.linha);
        if linha.trim_ascii().is_empty() && !anterior.is_empty() {
            linha = anterior;
        }
        linha.extend_from_slice(quebra);
        self.despejar_bruto(&linha);
    }

    fn despejar_bruto(&mut self, bytes: &[u8]) {
        self.total += bytes.len();
        self.linhas += contar_linhas(bytes);
        let cabe = (self.max_comeco - self.comeco.len()).min(bytes.len());
        self.comeco.extend_from_slice(&bytes[..cabe]);
        let resto = &bytes[cabe..];
        let resto = &resto[resto.len().saturating_sub(self.max_fim)..];
        let sobra = (self.fim.len() + resto.len()).saturating_sub(self.max_fim);
        self.fim.drain(..sobra);
        self.fim.extend(resto);
    }

    pub fn texto(mut self) -> String {
        self.despejar(b"");
        let fim: &[u8] = self.fim.make_contiguous();
        if self.comeco.len() + fim.len() == self.total {
            self.comeco.extend_from_slice(fim);
            return String::from_utf8_lossy(&self.comeco).into_owned();
        }
        let comeco = &self.comeco[..fim_do_comeco(&self.comeco)];
        let fim = &fim[inicio_do_fim(fim)..];
        let linhas = self.linhas - contar_linhas(comeco) - contar_linhas(fim);
        let bytes = self.total - comeco.len() - fim.len();
        let quebra = if comeco.is_empty() || comeco.ends_with(b"\n") {
            ""
        } else {
            "\n"
        };
        format!(
            "{}{quebra}[… {linhas} linhas ({bytes} bytes) omitidas do meio; total {} bytes …]\n{}",
            String::from_utf8_lossy(comeco),
            self.total,
            String::from_utf8_lossy(fim)
        )
    }
}

/// Onde o começo acaba: depois da última linha inteira; se a linha for comprida demais, no
/// último caractere inteiro.
fn fim_do_comeco(b: &[u8]) -> usize {
    if let Some(i) = b.iter().rposition(|c| *c == b'\n') {
        if i >= b.len() / 2 {
            return i + 1;
        }
    }
    // O último caractere pode ter ficado pela metade: sai o que não fecha.
    let inicio = b.iter().rposition(|c| !continua(*c)).unwrap_or(0);
    match std::str::from_utf8(&b[inicio..]) {
        Err(e) if e.error_len().is_none() => inicio,
        _ => b.len(),
    }
}

/// Onde o fim começa: na primeira linha inteira; se a linha for comprida demais, no primeiro
/// caractere inteiro.
fn inicio_do_fim(b: &[u8]) -> usize {
    match b.iter().position(|c| *c == b'\n') {
        Some(i) if i < b.len() / 2 => i + 1,
        // Um caractere tem no máximo 3 bytes de continuação.
        _ => b.iter().take(3).take_while(|c| continua(**c)).count(),
    }
}

/// O texto de `bytes` com no máximo `max` bytes de conteúdo.
pub fn limitar(bytes: &[u8], max: usize) -> String {
    let mut c = Coletor::novo(max);
    c.empurrar(bytes);
    c.texto()
}

/// Lê até o fim guardando no máximo `max` bytes. Erro no meio da leitura não perde o que já
/// veio.
pub fn ler_ate_o_fim<R: Read>(r: R, max: usize) -> String {
    ler_ate_o_fim_com(r, max, None)
}

/// Igual a [`ler_ate_o_fim`], entregando cada linha a `ao_vivo` assim que ela chega (F80.5).
pub fn ler_ate_o_fim_com<R: Read>(mut r: R, max: usize, ao_vivo: Option<AoVivo>) -> String {
    let mut c = Coletor::novo(max);
    let mut buf = [0u8; 8192];
    let mut linha: Vec<u8> = Vec::new();
    loop {
        match r.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                c.empurrar(&buf[..n]);
                let Some(avisar) = &ao_vivo else { continue };
                for &b in &buf[..n] {
                    if b != b'\n' {
                        linha.push(b);
                    }
                    if b == b'\n' || linha.len() >= LINHA_MAX {
                        avisar(&String::from_utf8_lossy(&linha));
                        linha.clear();
                    }
                }
            }
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(_) => break,
        }
    }
    if let Some(avisar) = ao_vivo.filter(|_| !linha.is_empty()) {
        avisar(&String::from_utf8_lossy(&linha));
    }
    c.texto()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registro() -> String {
        let mut t = String::new();
        let mut i = 0;
        while t.len() < 65_000 {
            i += 1;
            t.push_str(&format!("linha {i}: ok\n"));
        }
        t + "FALHA: esperado 5, veio 4\n"
    }

    #[test]
    fn ate_o_teto_fica_inteira() {
        assert_eq!(limitar(b"", 10), "");
        assert_eq!(limitar(b"0123456789", 10), "0123456789");
        assert_ne!(limitar(b"0123456789a", 10), "0123456789a");
    }

    #[test]
    fn a_falha_da_ultima_linha_aparece_e_a_conta_fecha() {
        let t = registro();
        let s = limitar(t.as_bytes(), 20_000);
        assert!(s.starts_with("linha 1: ok\n"));
        assert!(s.ends_with("FALHA: esperado 5, veio 4\n"));
        assert!(s
            .lines()
            .all(|l| t.lines().any(|x| x == l) || l.starts_with("[… ")));
        let nota = s.lines().find(|l| l.starts_with("[… ")).unwrap();
        let fora: usize = nota.split(' ').nth(1).unwrap().parse().unwrap();
        assert_eq!(s.lines().count() - 1 + fora, t.lines().count());
    }

    #[test]
    fn em_pedacos_da_o_mesmo_que_de_uma_vez() {
        let t = registro();
        let mut c = Coletor::novo(20_000);
        for p in t.as_bytes().chunks(7) {
            c.empurrar(p);
        }
        assert_eq!(c.texto(), limitar(t.as_bytes(), 20_000));
        assert_eq!(
            ler_ate_o_fim(t.as_bytes(), 20_000),
            limitar(t.as_bytes(), 20_000)
        );
    }

    #[test]
    fn barra_de_progresso_fica_so_o_ultimo_quadro() {
        assert_eq!(limitar(b"10%\r20%\r100%\n", 100), "100%\n");
        assert_eq!(limitar(b"100%\r \rpronto\n", 100), "pronto\n");
        assert_eq!(limitar(b"100%\r \n", 100), "100%\n");
        assert_eq!(limitar(b"10%\r20%", 100), "20%");
        assert_eq!(limitar(b"a\r\nb\n", 100), "a\r\nb\n");
        assert_eq!(limitar(b"a\rb\n", 100), "b\n");
    }

    #[test]
    fn barra_de_progresso_em_pedacos_de_um_byte() {
        let t = b"10%\r20%\r100%\n";
        let mut c = Coletor::novo(100);
        for b in t.iter().copied() {
            c.empurrar(&[b]);
        }
        assert_eq!(c.texto(), "100%\n");
        let mut c = Coletor::novo(100);
        for b in b"100%\r  \rpronto\n".iter().copied() {
            c.empurrar(&[b]);
        }
        assert_eq!(c.texto(), "pronto\n");
        let mut c = Coletor::novo(100);
        for b in b"a\r\nb\n".iter().copied() {
            c.empurrar(&[b]);
        }
        assert_eq!(c.texto(), "a\r\nb\n");
    }

    #[test]
    fn cem_mil_quadros_cabem_no_limite() {
        let mut t = Vec::new();
        for _ in 0..100_000 {
            t.extend_from_slice(b"50%|#####     |\r");
        }
        t.extend_from_slice(b"FALHA\n");
        assert_eq!(limitar(&t, 100), "FALHA\n");
    }

    #[test]
    fn linha_gigante_nao_parte_caractere() {
        for prefixo in ["", "a", "ab", "abc"] {
            let t = format!("{prefixo}{}", "ç€😀".repeat(5_000));
            for max in 100..110 {
                let s = limitar(t.as_bytes(), max);
                assert!(!s.contains('\u{fffd}'), "{prefixo:?} {max}");
                assert!(s.contains("[… 0 linhas"), "{s}");
            }
        }
    }
}
