//! O texto da página: corrido, na ordem de leitura, ou com as colunas no lugar.

use crate::{Pagina, Trecho};

impl Pagina {
    /// O texto na ordem em que o arquivo o escreve, uma linha da página por linha.
    pub fn corrido(&self) -> String {
        let mut out = String::new();
        let mut antes: Option<&Trecho> = None;
        for t in &self.trechos {
            if let Some(a) = antes {
                let corpo = a.tamanho.max(t.tamanho);
                let desce = t.base - a.base;
                if a.giro == t.giro && desce.abs() < corpo * 0.4 && t.caixa.x0 >= a.caixa.x0 {
                    out.push(' ');
                } else if a.giro != t.giro || !(0.0..corpo * 1.8).contains(&desce) {
                    out.push_str("\n\n");
                } else if hifen_de_quebra(&out, &t.texto) {
                    out.pop();
                } else {
                    out.push('\n');
                }
            }
            out.push_str(&t.texto);
            antes = Some(t);
        }
        out
    }

    /// O texto com cada trecho na coluna em que aparece, para ler tabelas e formulários.
    pub fn com_colunas(&self) -> String {
        let mut retos: Vec<&Trecho> = self.trechos.iter().filter(|t| t.giro == 0).collect();
        retos.sort_by(|a, b| a.base.total_cmp(&b.base));
        let letra = largura_da_letra(&retos);
        let esquerda = retos.iter().map(|t| t.caixa.x0).fold(f32::MAX, f32::min);
        let mut out = String::new();
        let mut anterior: Option<(f32, f32)> = None;
        let mesma = |a: &&Trecho, b: &&Trecho| b.base - a.base < a.tamanho.min(b.tamanho) * 0.4;
        for fileira in retos.chunk_by_mut(mesma) {
            fileira.sort_by(|a, b| a.caixa.x0.total_cmp(&b.caixa.x0));
            let base = fileira[0].base;
            let corpo = fileira.iter().map(|t| t.tamanho).fold(0.0, f32::max);
            if let Some((b, c)) = anterior {
                // Um vão de mais de uma linha e meia aparece como linha vazia.
                out.push_str(if base - b > c.max(corpo) * 1.9 {
                    "\n\n"
                } else {
                    "\n"
                });
            }
            anterior = Some((base, corpo));
            let mut coluna = 0;
            for t in fileira.iter() {
                let quer = ((t.caixa.x0 - esquerda) / letra).round() as usize;
                let vao = quer.saturating_sub(coluna).max(usize::from(coluna > 0));
                out.extend(std::iter::repeat_n(' ', vao));
                out.push_str(&t.texto);
                coluna += vao + t.texto.chars().count();
            }
        }
        for t in self.trechos.iter().filter(|t| t.giro != 0) {
            out.push('\n');
            out.push_str(&t.texto);
        }
        out
    }
}

/// A linha acabou no meio de uma palavra? O hífen de "disse-lhe" não é de quebra.
fn hifen_de_quebra(antes: &str, depois: &str) -> bool {
    const PRONOMES: [&str; 16] = [
        "se", "me", "te", "lhe", "lhes", "nos", "vos", "o", "a", "os", "as", "lo", "la", "los",
        "las", "no",
    ];
    let palavra = depois.split(|c: char| !c.is_alphabetic()).next();
    let cortada = antes.strip_suffix('-');
    cortada.is_some_and(|a| a.ends_with(char::is_alphabetic))
        && depois.starts_with(char::is_lowercase)
        && !palavra.is_some_and(|p| PRONOMES.contains(&p))
}

/// A largura média de uma letra na página.
fn largura_da_letra(trechos: &[&Trecho]) -> f32 {
    let (largura, letras) = trechos.iter().fold((0.0, 0), |(l, n), t| {
        (l + t.caixa.x1 - t.caixa.x0, n + t.texto.chars().count())
    });
    if letras == 0 || largura <= 0.0 {
        return 5.0;
    }
    largura / letras as f32
}
