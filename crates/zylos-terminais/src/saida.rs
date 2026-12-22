//! Buffer da saída de um terminal: guarda só os bytes mais recentes e conta posições
//! absolutas, que não reiniciam quando o começo sai.

use std::collections::VecDeque;

/// Menor limite de bytes aceito pelo buffer.
const LIMITE_MIN: usize = 1024;

/// Guarda a saída de um terminal: no máximo `limite` bytes (os mais antigos saem),
/// posições contadas desde o início (não reiniciam quando o começo sai).
pub struct Saida {
    dados: VecDeque<u8>,
    /// Posição absoluta do primeiro byte guardado.
    inicio: u64,
    limite: usize,
}

impl Saida {
    /// Buffer novo com no mínimo 1024 bytes.
    pub fn nova(limite: usize) -> Self {
        Self {
            dados: VecDeque::new(),
            inicio: 0,
            limite: limite.max(LIMITE_MIN),
        }
    }

    /// Junta bytes no fim; o excesso sai pelo começo.
    pub fn escrever(&mut self, bytes: &[u8]) {
        self.dados.extend(bytes.iter().copied());
        let sobra = self.dados.len().saturating_sub(self.limite);
        if sobra > 0 {
            self.dados.drain(..sobra);
            self.inicio += sobra as u64;
        }
    }

    /// Posição absoluta do fim (total de bytes já escritos).
    pub fn fim(&self) -> u64 {
        self.inicio + self.dados.len() as u64
    }

    /// Bytes a partir de `desde` (posição absoluta). Se `desde` já saiu do buffer, começa no
    /// primeiro byte guardado e devolve `perdeu = true`. `desde >= fim` → vazio.
    /// Devolve (bytes, posição real de início, perdeu).
    pub fn ler(&self, desde: u64, max: usize) -> (Vec<u8>, u64, bool) {
        let fim = self.fim();
        if desde >= fim {
            return (Vec::new(), fim, false);
        }
        let (inicio, perdeu) = if desde < self.inicio {
            (self.inicio, true)
        } else {
            (desde, false)
        };
        let quant = ((fim - inicio) as usize).min(max);
        let salto = (inicio - self.inicio) as usize;
        let bytes = self.dados.iter().skip(salto).take(quant).copied().collect();
        (bytes, inicio, perdeu)
    }

    /// Os últimos `n` bytes como texto (UTF-8 com perdas), sem cortar caractere no começo:
    /// pula os bytes de continuação (0b10xxxxxx) iniciais.
    pub fn cauda_texto(&self, n: usize) -> String {
        let (bytes, _, _) = self.ler(self.fim().saturating_sub(n as u64), n);
        let i = bytes
            .iter()
            .position(|b| b & 0xC0 != 0x80)
            .unwrap_or(bytes.len());
        String::from_utf8_lossy(&bytes[i..]).into_owned()
    }
}
