//! Tokenizador do Qwen4 lido do próprio GGUF: BPE sobre bytes (como o GPT-2),
//! com o divisor de palavras do Qwen4 e os tokens especiais (`<|im_start|>` e
//! afins) reconhecidos no texto.
//!
//! O divisor segue a expressão do Qwen4 (`tokenizer.ggml.pre = "qwen4"`):
//!
//! ```text
//! '[sS]|'[tT]|'[rR][eE]|'[vV][eE]|'[mM]|'[lL][lL]|'[dD]
//! | [^\r\n\p{L}\p{N}]?[\p{L}\p{M}]+
//! | \p{N}
//! |  ?[^\s\p{L}\p{M}\p{N}]+[\r\n]*
//! | \s*[\r\n]+
//! | \s+(?!\S)
//! | \s+
//! ```
//!
//! escrita à mão, sem biblioteca de expressões. Como no llama.cpp para esse
//! tipo de divisor, um pedaço que já é um token inteiro do vocabulário sai
//! direto, sem passar pelas fusões.

use crate::carregador::ErroCarregar;
use crate::gguf::{Gguf, Valor};
use crate::unicode_letras::letra_ou_marca;
use std::collections::HashMap;

/// Tipo de token do GGUF para tokens de controle (`<|im_end|>`, ...).
const TIPO_CONTROLE: i32 = 3;
/// Tipo de token do GGUF para tokens definidos pelo usuário.
const TIPO_DO_USUARIO: i32 = 4;

/// Tabela byte → caractere do BPE do GPT-2: os bytes "visíveis" ficam com o
/// próprio código; os outros vão para 256 em diante, na ordem.
fn tabela_bytes() -> [char; 256] {
    let mut tabela = ['\0'; 256];
    let mut extra = 0u32;
    for b in 0..256u32 {
        let visivel =
            (0x21..=0x7E).contains(&b) || (0xA1..=0xAC).contains(&b) || (0xAE..=0xFF).contains(&b);
        let codigo = if visivel {
            b
        } else {
            extra += 1;
            255 + extra
        };
        tabela[b as usize] = char::from_u32(codigo).unwrap_or('\0');
    }
    tabela
}

/// Tokenizador BPE do Qwen4.
#[derive(Debug)]
pub struct Tokenizador {
    tokens: Vec<String>,
    tipos: Vec<i32>,
    para_id: HashMap<String, u32>,
    /// Token de um caractere só (do alfabeto de bytes) → id.
    caractere: HashMap<char, u32>,
    /// (esquerda, direita) → (posição na lista de fusões, id do resultado).
    fusoes: HashMap<(u32, u32), (u32, u32)>,
    /// Tokens especiais, do mais longo ao mais curto.
    especiais: Vec<(String, u32)>,
    /// Primeiros bytes dos tokens especiais, para pular rápido o texto comum.
    inicio_especial: [bool; 256],
    byte_para_char: [char; 256],
    char_para_byte: HashMap<char, u8>,
    eos: u32,
}

fn erro(msg: impl Into<String>) -> ErroCarregar {
    ErroCarregar::Metadado(msg.into())
}

fn lista_de_textos(g: &Gguf, chave: &str) -> Result<Vec<String>, ErroCarregar> {
    match g.metadado(chave) {
        Some(Valor::Lista(itens)) => itens
            .iter()
            .map(|v| {
                v.como_texto()
                    .map(str::to_owned)
                    .ok_or_else(|| erro(format!("{chave}: item não é texto")))
            })
            .collect(),
        _ => Err(erro(format!("{chave}: falta a lista"))),
    }
}

impl Tokenizador {
    /// Lê o tokenizador dos metadados do GGUF. Só aceita o BPE do GPT-2 com
    /// o divisor do Qwen4 (`qwen4` ou `qwen35`).
    pub fn do_gguf(g: &Gguf) -> Result<Self, ErroCarregar> {
        let modelo = g
            .metadado("tokenizer.ggml.model")
            .and_then(Valor::como_texto);
        if modelo != Some("gpt2") {
            return Err(erro(format!("tokenizer.ggml.model {modelo:?}: só gpt2")));
        }
        let pre = g.metadado("tokenizer.ggml.pre").and_then(Valor::como_texto);
        if !matches!(pre, Some("qwen4" | "qwen35")) {
            return Err(erro(format!("tokenizer.ggml.pre {pre:?}: só qwen4")));
        }
        let tokens = lista_de_textos(g, "tokenizer.ggml.tokens")?;
        if tokens.is_empty() || u32::try_from(tokens.len()).is_err() {
            return Err(erro("tokenizer.ggml.tokens: tamanho"));
        }
        let tipos: Vec<i32> = match g.metadado("tokenizer.ggml.token_type") {
            Some(Valor::Lista(itens)) => itens
                .iter()
                .map(|v| match v {
                    Valor::I32(t) => Ok(*t),
                    outro => outro
                        .como_u64()
                        .and_then(|t| i32::try_from(t).ok())
                        .ok_or_else(|| erro("token_type: item não é inteiro")),
                })
                .collect::<Result<_, _>>()?,
            None => vec![1; tokens.len()],
            Some(_) => return Err(erro("token_type: não é lista")),
        };
        if tipos.len() != tokens.len() {
            return Err(erro("token_type: tamanho diferente de tokens"));
        }
        let fusoes_texto = lista_de_textos(g, "tokenizer.ggml.merges")?;
        let eos = g
            .metadado("tokenizer.ggml.eos_token_id")
            .and_then(Valor::como_u64)
            .and_then(|v| u32::try_from(v).ok())
            .filter(|&v| (v as usize) < tokens.len())
            .ok_or_else(|| erro("tokenizer.ggml.eos_token_id"))?;

        let mut para_id = HashMap::with_capacity(tokens.len());
        let mut caractere = HashMap::new();
        let mut especiais = Vec::new();
        for (i, (tok, &tipo)) in tokens.iter().zip(&tipos).enumerate() {
            let id = i as u32;
            // O primeiro id de um texto repetido vale (como no llama.cpp).
            para_id.entry(tok.clone()).or_insert(id);
            if tipo == TIPO_CONTROLE || tipo == TIPO_DO_USUARIO {
                if !tok.is_empty() {
                    especiais.push((tok.clone(), id));
                }
            } else {
                let mut cs = tok.chars();
                if let (Some(c), None) = (cs.next(), cs.next()) {
                    caractere.entry(c).or_insert(id);
                }
            }
        }
        especiais.sort_by(|a, b| b.0.len().cmp(&a.0.len()).then(a.1.cmp(&b.1)));
        let mut inicio_especial = [false; 256];
        for (tok, _) in &especiais {
            inicio_especial[tok.as_bytes()[0] as usize] = true;
        }

        let mut fusoes = HashMap::with_capacity(fusoes_texto.len());
        for (posicao, f) in fusoes_texto.iter().enumerate() {
            let Some((esq, dir)) = f.split_once(' ') else {
                continue;
            };
            let (Some(&e), Some(&d)) = (para_id.get(esq), para_id.get(dir)) else {
                continue;
            };
            let junto = format!("{esq}{dir}");
            if let Some(&r) = para_id.get(&junto) {
                fusoes.entry((e, d)).or_insert((posicao as u32, r));
            }
        }

        let byte_para_char = tabela_bytes();
        let char_para_byte = byte_para_char
            .iter()
            .enumerate()
            .map(|(b, &c)| (c, b as u8))
            .collect();
        Ok(Self {
            tokens,
            tipos,
            para_id,
            caractere,
            fusoes,
            especiais,
            inicio_especial,
            byte_para_char,
            char_para_byte,
            eos,
        })
    }

    /// Tamanho do vocabulário.
    pub fn vocabulario(&self) -> usize {
        self.tokens.len()
    }

    /// Id do fim de texto.
    pub fn eos(&self) -> u32 {
        self.eos
    }

    /// Id de um token pelo texto exato (por exemplo, `<|im_end|>`).
    pub fn id(&self, texto: &str) -> Option<u32> {
        self.para_id.get(texto).copied()
    }

    /// Se o id é de um token especial (controle ou do usuário).
    pub fn especial(&self, id: u32) -> bool {
        matches!(self.tipos.get(id as usize), Some(&t) if t == TIPO_CONTROLE || t == TIPO_DO_USUARIO)
    }

    /// Codifica o texto. Com `especiais`, os tokens especiais escritos no
    /// texto viram o próprio id (o mais longo que começa em cada ponto);
    /// sem, são tratados como texto comum. Erro se algum byte não tiver
    /// token no vocabulário.
    pub fn codificar(&self, texto: &str, especiais: bool) -> Result<Vec<u32>, ErroCarregar> {
        let mut saida = Vec::new();
        if !especiais || self.especiais.is_empty() {
            self.codificar_trecho(texto, &mut saida)?;
            return Ok(saida);
        }
        let mut inicio = 0usize;
        let mut i = 0usize;
        while i < texto.len() {
            let resto = &texto[i..];
            let talvez = self.inicio_especial[resto.as_bytes()[0] as usize];
            let achado = if talvez {
                self.especiais
                    .iter()
                    .find(|(t, _)| resto.starts_with(t.as_str()))
            } else {
                None
            };
            if let Some((tok, id)) = achado {
                self.codificar_trecho(&texto[inicio..i], &mut saida)?;
                saida.push(*id);
                i += tok.len();
                inicio = i;
            } else {
                i += resto.chars().next().map_or(1, char::len_utf8);
            }
        }
        self.codificar_trecho(&texto[inicio..], &mut saida)?;
        Ok(saida)
    }

    fn codificar_trecho(&self, trecho: &str, saida: &mut Vec<u32>) -> Result<(), ErroCarregar> {
        let mut falha = None;
        dividir(trecho, |pedaco| {
            if falha.is_none() {
                if let Err(e) = self.codificar_pedaco(pedaco, saida) {
                    falha = Some(e);
                }
            }
        });
        falha.map_or(Ok(()), Err)
    }

    fn codificar_pedaco(&self, pedaco: &str, saida: &mut Vec<u32>) -> Result<(), ErroCarregar> {
        let palavra: String = pedaco
            .bytes()
            .map(|b| self.byte_para_char[b as usize])
            .collect();
        if let Some(&id) = self.para_id.get(&palavra) {
            saida.push(id);
            return Ok(());
        }
        let mut simbolos: Vec<u32> = palavra
            .chars()
            .map(|c| {
                self.caractere
                    .get(&c)
                    .copied()
                    .ok_or_else(|| erro(format!("sem token para o caractere {c:?}")))
            })
            .collect::<Result<_, _>>()?;
        // Funde sempre o par de menor posição na lista de fusões; empate
        // fica com o mais à esquerda.
        while simbolos.len() > 1 {
            let mut melhor: Option<(usize, u32, u32)> = None;
            for j in 0..simbolos.len() - 1 {
                if let Some(&(posicao, resultado)) =
                    self.fusoes.get(&(simbolos[j], simbolos[j + 1]))
                {
                    if melhor.is_none_or(|(_, p, _)| posicao < p) {
                        melhor = Some((j, posicao, resultado));
                    }
                }
            }
            let Some((j, _, resultado)) = melhor else {
                break;
            };
            simbolos[j] = resultado;
            simbolos.remove(j + 1);
        }
        saida.extend_from_slice(&simbolos);
        Ok(())
    }

    /// Bytes de um token. Tokens especiais saem como o próprio texto, ou
    /// vazios com `pular_especiais`. Id fora do vocabulário sai vazio.
    pub fn bytes_do_token(&self, id: u32, pular_especiais: bool) -> Vec<u8> {
        let Some(tok) = self.tokens.get(id as usize) else {
            return Vec::new();
        };
        if self.especial(id) {
            return if pular_especiais {
                Vec::new()
            } else {
                tok.as_bytes().to_vec()
            };
        }
        let mut bytes = Vec::with_capacity(tok.len());
        for c in tok.chars() {
            match self.char_para_byte.get(&c) {
                Some(&b) => bytes.push(b),
                None => {
                    let mut buf = [0u8; 4];
                    bytes.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
                }
            }
        }
        bytes
    }

    // peça solta: os testes comparam com o gabarito; o servidor escreve palavra por palavra
    /// Texto dos ids, com bytes inválidos trocados por `�`.
    pub fn decodificar(&self, ids: &[u32], pular_especiais: bool) -> String {
        let mut bytes = Vec::new();
        for &id in ids {
            bytes.extend(self.bytes_do_token(id, pular_especiais));
        }
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

/// Se `c` entra no grupo `[^\s\p{L}\p{M}\p{N}]`.
fn outro(c: char) -> bool {
    !c.is_whitespace() && !letra_ou_marca(c) && !c.is_numeric()
}

/// Tamanho da contração inglesa no começo de `b` (`'s`, `'re`, ...).
fn contracao(b: &[u8]) -> Option<usize> {
    if b.len() < 2 || b[0] != b'\'' {
        return None;
    }
    let segunda = b.get(2).map(u8::to_ascii_lowercase);
    match b[1].to_ascii_lowercase() {
        b's' | b't' | b'm' | b'd' => Some(2),
        b'r' | b'v' if segunda == Some(b'e') => Some(3),
        b'l' if segunda == Some(b'l') => Some(3),
        _ => None,
    }
}

/// Fim da sequência de caracteres que cumprem `cond` a partir de `i`.
fn correr(s: &str, mut i: usize, cond: impl Fn(char) -> bool) -> usize {
    for c in s[i..].chars() {
        if !cond(c) {
            break;
        }
        i += c.len_utf8();
    }
    i
}

/// Divide o texto nos pedaços do divisor do Qwen4, da esquerda para a
/// direita, chamando `f` com cada um. Os pedaços juntos dão o texto inteiro.
pub fn dividir<'a>(s: &'a str, mut f: impl FnMut(&'a str)) {
    let b = s.as_bytes();
    let mut i = 0usize;
    while i < s.len() {
        if let Some(n) = contracao(&b[i..]) {
            f(&s[i..i + n]);
            i += n;
            continue;
        }
        let Some(c) = s[i..].chars().next() else {
            break;
        };
        let fim_c = i + c.len_utf8();
        let seguinte = s[fim_c..].chars().next();
        // [^\r\n\p{L}\p{N}]?[\p{L}\p{M}]+
        if letra_ou_marca(c) {
            let j = correr(s, fim_c, letra_ou_marca);
            f(&s[i..j]);
            i = j;
            continue;
        }
        if c != '\r' && c != '\n' && !c.is_numeric() && seguinte.is_some_and(letra_ou_marca) {
            let j = correr(s, fim_c, letra_ou_marca);
            f(&s[i..j]);
            i = j;
            continue;
        }
        // \p{N}, um de cada vez.
        if c.is_numeric() {
            f(&s[i..fim_c]);
            i = fim_c;
            continue;
        }
        //  ?[^\s\p{L}\p{M}\p{N}]+[\r\n]*
        let comeco_outro = if outro(c) {
            Some(fim_c)
        } else if c == ' ' && seguinte.is_some_and(outro) {
            Some(fim_c + seguinte.map_or(0, char::len_utf8))
        } else {
            None
        };
        if let Some(k) = comeco_outro {
            let j = correr(s, k, outro);
            let j = correr(s, j, |c| c == '\r' || c == '\n');
            f(&s[i..j]);
            i = j;
            continue;
        }
        // Espaços: \s*[\r\n]+ | \s+(?!\S) | \s+
        let fim = correr(s, i, char::is_whitespace);
        let ultima_quebra = s[i..fim]
            .char_indices()
            .rev()
            .find(|&(_, c)| c == '\r' || c == '\n')
            .map(|(k, c)| i + k + c.len_utf8());
        let j = if let Some(q) = ultima_quebra {
            q
        } else if fim == s.len() {
            fim
        } else {
            // Deixa o último espaço para o pedaço seguinte, se sobrar algum.
            let ultimo = s[i..fim].chars().last().map_or(0, char::len_utf8);
            if fim - i > ultimo {
                fim - ultimo
            } else {
                fim
            }
        };
        f(&s[i..j]);
        i = j;
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn pedacos(s: &str) -> Vec<&str> {
        let mut v = Vec::new();
        dividir(s, |p| v.push(p));
        v
    }

    #[test]
    fn divisor_segue_a_expressao_do_qwen4() {
        assert_eq!(pedacos("Olá, mundo!"), ["Olá", ",", " mundo", "!"]);
        assert_eq!(pedacos("it's 2026"), ["it", "'s", " ", "2", "0", "2", "6"]);
        assert_eq!(pedacos("a  b"), ["a", " ", " b"]);
        assert_eq!(pedacos("fim   "), ["fim", "   "]);
        assert_eq!(pedacos("x\n\n  y"), ["x", "\n\n", " ", " y"]);
        assert_eq!(pedacos("(ação) ->\n"), ["(ação", ")", " ->\n"]);
        assert_eq!(pedacos("\tfn"), ["\tfn"]);
        assert_eq!(pedacos("a\rb\nc"), ["a", "\r", "b", "\n", "c"]);
        // \s* engole também as quebras do meio: o pedaço vai até a última.
        assert_eq!(pedacos("a \n \nb"), ["a", " \n \n", "b"]);
        assert_eq!(pedacos("don'T"), ["don", "'T"]);
        assert_eq!(pedacos("e\u{301}"), ["e\u{301}"]);
        assert_eq!(pedacos(""), Vec::<&str>::new());
        let texto = "Art. 5º, §2º — O juiz (TJES) decidiu: 'll ok?\r\n\tfim  ";
        assert_eq!(pedacos(texto).concat(), texto);
    }

    #[test]
    fn tabela_de_bytes_e_uma_troca_de_ida_e_volta() {
        let t = tabela_bytes();
        let mut vistos = std::collections::HashSet::new();
        for &c in &t {
            assert!(vistos.insert(c));
        }
        assert_eq!(t[b'A' as usize], 'A');
        assert_eq!(t[b' ' as usize], 'Ġ');
        assert_eq!(t[b'\n' as usize], 'Ċ');
    }
}
