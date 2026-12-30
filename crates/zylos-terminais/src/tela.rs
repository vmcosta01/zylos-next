//! A tela como a pessoa a vê: a saída crua passa por um emulador, porque um programa animado
//! reescreve pedaços sem parar e a pergunta que segue na tela some dos últimos bytes.

use std::num::NonZeroU16;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::time::Instant;

/// Linhas escritas, de baixo para cima, em que uma pergunta à pessoa vale. Texto mais acima é
/// conversa antiga.
const LINHAS_DO_FIM: usize = 12;

/// Teto da tela emulada: um pedido com tamanho absurdo não pode tomar a memória toda.
const MAIOR_LADO: u16 = 1000;

/// A tela de um terminal e quando o texto dela mudou.
pub struct Tela {
    emulador: vt100::Parser,
    tamanho: (NonZeroU16, NonZeroU16),
    fim: String,
    mudou: Instant,
}

fn tamanho(linhas: u16, colunas: u16) -> (NonZeroU16, NonZeroU16) {
    let lado = |n: u16| NonZeroU16::new(n.min(MAIOR_LADO)).unwrap_or(NonZeroU16::MIN);
    (lado(linhas), lado(colunas))
}

/// As últimas linhas escritas do texto, sem as em branco.
fn fim_escrito(texto: &str) -> String {
    let mut linhas: Vec<&str> = texto
        .lines()
        .rev()
        .map(str::trim_end)
        .filter(|l| !l.is_empty())
        .take(LINHAS_DO_FIM)
        .collect();
    linhas.reverse();
    linhas.join("\n")
}

impl Tela {
    /// Tela em branco.
    pub fn nova(linhas: u16, colunas: u16) -> Self {
        let (linhas, colunas) = tamanho(linhas, colunas);
        Self {
            emulador: vt100::Parser::new(linhas, colunas, 0),
            tamanho: (linhas, colunas),
            fim: String::new(),
            mudou: Instant::now(),
        }
    }

    /// Desenha mais um pedaço da saída.
    pub fn escrever(&mut self, bytes: &[u8]) {
        self.aplicar(|e| e.process(bytes));
    }

    /// Acompanha a mudança de tamanho do terminal; o que está escrito fica.
    pub fn redimensionar(&mut self, linhas: u16, colunas: u16) {
        self.tamanho = tamanho(linhas, colunas);
        let (linhas, colunas) = self.tamanho;
        self.aplicar(|e| e.set_size(linhas, colunas));
    }

    fn aplicar(&mut self, mexer: impl FnOnce(&mut vt100::Parser)) {
        let emulador = &mut self.emulador;
        // Um defeito do emulador não pode calar o terminal: recomeça com a tela em branco.
        let texto = catch_unwind(AssertUnwindSafe(|| {
            mexer(emulador);
            emulador.screen().contents()
        }))
        .unwrap_or_else(|_| {
            *emulador = vt100::Parser::new(self.tamanho.0, self.tamanho.1, 0);
            String::new()
        });
        let fim = fim_escrito(&texto);
        if fim != self.fim {
            self.fim = fim;
            self.mudou = Instant::now();
        }
    }

    /// As últimas linhas escritas da tela.
    pub fn fim(&self) -> &str {
        &self.fim
    }

    /// Segundos sem o fim da tela mudar; animação que só troca cor ou cursor não conta.
    pub fn parado_s(&self) -> u64 {
        self.mudou.elapsed().as_secs()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Uma pergunta com opções e, embaixo, um rodapé que se redesenha sem parar.
    fn perguntando() -> Tela {
        let mut t = Tela::nova(24, 80);
        // Como o Claude Code: pula as colunas em vez de escrever os espaços.
        t.escrever(b"Do\x1b[1Cyou\x1b[1Cwant to proceed?\r\n 1. Yes\r\n 2. No\r\n");
        t
    }

    #[test]
    fn animacao_nao_apaga_a_pergunta_que_segue_na_tela() {
        let mut t = perguntando();
        for i in 0..2000 {
            t.escrever(format!("\x1b[6;1H\x1b[2Kpensando {}", i % 10).as_bytes());
        }
        assert!(t.fim().contains("Do you want to proceed?"), "{}", t.fim());
        // Respondida, o programa apaga a pergunta.
        t.escrever(b"\x1b[1;1H\x1b[Jrodando");
        assert_eq!(t.fim(), "rodando");
    }

    #[test]
    fn so_a_cor_mudando_conta_como_parado() {
        let mut t = perguntando();
        let antes = t.mudou;
        t.escrever(b"\x1b[1;1H\x1b[31mDo\x1b[0m\x1b[?25l");
        assert_eq!(t.mudou, antes);
        t.escrever(b"\x1b[1;1HNo");
        assert!(t.mudou > antes);
    }

    #[test]
    fn pergunta_antiga_la_em_cima_nao_conta() {
        let mut t = perguntando();
        for i in 0..LINHAS_DO_FIM {
            t.escrever(format!("linha {i}\r\n").as_bytes());
        }
        assert!(!t.fim().contains("Do you want"), "{}", t.fim());
    }

    #[test]
    fn mudar_o_tamanho_mantem_o_que_esta_escrito() {
        let mut t = perguntando();
        for (l, c) in [(30, 100), (24, 80), (0, 0), (u16::MAX, u16::MAX)] {
            t.redimensionar(l, c);
        }
        let mut t = perguntando();
        t.redimensionar(30, 100);
        assert!(t.fim().contains("Do you want to proceed?"), "{}", t.fim());
    }
}
