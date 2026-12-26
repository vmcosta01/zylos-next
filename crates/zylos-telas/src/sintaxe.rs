//! Do texto do programa às expressões: palavras, linhas e gramática (seções 1.3 a 1.6 e 4).

use crate::texto::preparar;
use crate::tipos::{Expr, Linha, Operador, Programa, Valor};

/// Aninhamento máximo de uma expressão: o texto vem de um modelo e não pode estourar a pilha.
const FUNDO: usize = 60;

/// Operadores e campos seguidos numa linha só, pelo mesmo motivo.
const PASSOS: usize = 1000;

/// Nomes que só chamam com `@`: `Count(x)` é a referência `Count`, e os argumentos se perdem.
const RESERVADAS: [&str; 19] = [
    "Count",
    "First",
    "Last",
    "Sum",
    "Avg",
    "Min",
    "Max",
    "Filter",
    "Sort",
    "Round",
    "Abs",
    "Floor",
    "Ceil",
    "Each",
    "Set",
    "Reset",
    "Run",
    "ToAssistant",
    "OpenUrl",
];

/// Lê o texto. Sem `terminou`, a última linha ainda pode crescer: se foi preciso fechar aspas ou
/// parênteses dela, ela não toma o lugar de uma linha pronta de mesmo nome.
pub fn ler(texto: &str, terminou: bool) -> Programa {
    let preparado = preparar(texto);
    let trechos = trechos(&preparado);
    let mut p = Programa {
        tem_texto: trechos.iter().any(|t| !t.palavras.is_empty()),
        incompleto: trechos.last().is_some_and(|t| t.fechado),
        ..Programa::default()
    };
    for t in trechos {
        let (Some(nome), fechado) = (t.nome(), t.fechado) else {
            continue;
        };
        let Some(expr) = Leitor::novo(&t.palavras[2..]).expressao() else {
            continue;
        };
        match p.linhas.iter_mut().find(|l| l.nome == nome) {
            Some(_) if fechado && !terminou => {}
            Some(l) => l.expr = expr,
            None => p.linhas.push(Linha { nome, expr }),
        }
    }
    p
}

/// O texto de cada linha do programa, com o nome dela, para juntar um remendo.
pub(crate) fn linhas_do_texto(texto: &str) -> Vec<(String, String)> {
    let preparado = preparar(texto);
    let com_nome = trechos(&preparado).into_iter().filter_map(|t| {
        let trecho = preparado[t.inicio..t.fim].trim();
        Some((t.nome()?, trecho.to_string()))
    });
    com_nome.collect()
}

#[derive(Debug, Clone, PartialEq)]
enum Palavra {
    Nome(String),
    /// `$nome`, com o cifrão.
    Estado(String),
    /// `@Nome`, sem a arroba.
    Arroba(String),
    Valor(Valor),
    Sinal(&'static str),
}

use Palavra::Sinal;

impl Palavra {
    /// Depois dela, um `-` é conta, e não o começo de um número.
    fn fecha_valor(&self) -> bool {
        !matches!(self, Palavra::Arroba(_) | Sinal(_)) || matches!(self, Sinal(")" | "]"))
    }
}

/// Um pedaço do programa entre duas quebras de linha que valem.
struct Trecho {
    palavras: Vec<Palavra>,
    inicio: usize,
    fim: usize,
    /// Terminou com aspas ou parênteses abertos, que foram fechados aqui.
    fechado: bool,
}

impl Trecho {
    fn nome(&self) -> Option<String> {
        match self.palavras.as_slice() {
            [Palavra::Nome(n) | Palavra::Estado(n), Sinal("="), ..] => Some(n.clone()),
            _ => None,
        }
    }
}

const SINAIS: [&str; 27] = [
    "==", "!=", ">=", "<=", "&&", "||", "=", ">", "<", "&", "|", "+", "-", "*", "/", "%", "!", "?",
    ":", ".", ",", "(", ")", "[", "]", "{", "}",
];

fn eh_nome(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Tamanho do começo de `t` em que `f` vale.
fn enquanto(t: &str, f: impl Fn(char) -> bool) -> usize {
    t.find(|c| !f(c)).unwrap_or(t.len())
}

/// Separa as linhas (seção 1.4). Caractere sem regra é pulado.
fn trechos(texto: &str) -> Vec<Trecho> {
    let mut saida = Vec::new();
    let mut atual: Vec<Palavra> = Vec::new();
    let mut abertos: Vec<&'static str> = Vec::new();
    let (mut inicio, mut i, mut aspas_abertas) = (0, 0, false);
    while let Some(c) = texto[i..].chars().next() {
        let resto = &texto[i..];
        match c {
            '\n' => {
                if abertos.is_empty() && !continua(&atual, &resto[1..]) {
                    saida.push(Trecho {
                        palavras: std::mem::take(&mut atual),
                        inicio,
                        fim: i,
                        fechado: false,
                    });
                    inicio = i + 1;
                }
                i += 1;
            }
            '#' => i += enquanto(resto, |c| c != '\n'),
            '/' if resto.starts_with("//") => i += enquanto(resto, |c| c != '\n'),
            '"' | '\'' => {
                let (t, lido, fechou) = cadeia(resto, c);
                atual.push(Palavra::Valor(Valor::Texto(t)));
                aspas_abertas = !fechou;
                i += lido;
            }
            '$' | '@' if resto[1..].starts_with(|c: char| eh_nome(c) && !c.is_ascii_digit()) => {
                let fim = 1 + enquanto(&resto[1..], eh_nome);
                atual.push(if c == '$' {
                    Palavra::Estado(resto[..fim].into())
                } else {
                    Palavra::Arroba(resto[1..fim].into())
                });
                i += fim;
            }
            _ if c.is_ascii_digit()
                || (c == '-'
                    && resto[1..].starts_with(|c: char| c.is_ascii_digit())
                    && !atual.last().is_some_and(Palavra::fecha_valor)) =>
            {
                let (n, lido) = numero(resto);
                atual.push(Palavra::Valor(n));
                i += lido;
            }
            _ if eh_nome(c) => {
                let fim = enquanto(resto, eh_nome);
                atual.push(match &resto[..fim] {
                    "true" => Palavra::Valor(Valor::Logico(true)),
                    "false" => Palavra::Valor(Valor::Logico(false)),
                    "null" => Palavra::Valor(Valor::Nulo),
                    n => Palavra::Nome(n.into()),
                });
                i += fim;
            }
            _ => match SINAIS.iter().find(|s| resto.starts_with(**s)) {
                Some(s) => {
                    i += s.len();
                    let s = match *s {
                        "&" => "&&",
                        "|" => "||",
                        s => s,
                    };
                    match s {
                        "(" => abertos.push(")"),
                        "[" => abertos.push("]"),
                        "{" => abertos.push("}"),
                        // Fecho que não casa é pulado e não mexe no que está aberto.
                        ")" | "]" | "}" if abertos.last() != Some(&s) => continue,
                        ")" | "]" | "}" => {
                            abertos.pop();
                        }
                        _ => {}
                    }
                    atual.push(Sinal(s));
                }
                None => i += c.len_utf8(),
            },
        }
    }
    let fechado = aspas_abertas || !abertos.is_empty();
    atual.extend(abertos.into_iter().rev().map(Sinal));
    if !atual.is_empty() {
        saida.push(Trecho {
            palavras: atual,
            inicio,
            fim: texto.len(),
            fechado,
        });
    }
    saida
}

/// Se a linha segue depois da quebra: escolha `? :` aberta, ou a próxima começa com `?`.
fn continua(palavras: &[Palavra], depois: &str) -> bool {
    let (mut fundo, mut escolhas, mut espera) = (0usize, 0usize, false);
    for p in palavras {
        match p {
            Sinal("(" | "[" | "{") => fundo += 1,
            Sinal(")" | "]" | "}") => fundo = fundo.saturating_sub(1),
            Sinal("?") if fundo == 0 => escolhas += 1,
            Sinal(":") if fundo == 0 && escolhas > 0 => {
                escolhas -= 1;
                espera = true;
                continue;
            }
            _ => {}
        }
        if fundo == 0 && (p.fecha_valor() || *p == Sinal("}")) {
            espera = false;
        }
    }
    escolhas > 0 || espera || (!palavras.is_empty() && depois.trim_start().starts_with('?'))
}

/// Lê aspas: o texto, quantos bytes leu e se elas fecharam.
fn cadeia(t: &str, aspas: char) -> (String, usize, bool) {
    let mut saida = String::new();
    let mut cs = t.char_indices().skip(1);
    while let Some((i, c)) = cs.next() {
        if c == aspas {
            return (saida, i + 1, true);
        }
        if c != '\\' {
            saida.push(c);
            continue;
        }
        match cs.next() {
            None => saida.push('\\'),
            Some((_, 'n')) => saida.push('\n'),
            Some((_, 't')) => saida.push('\t'),
            Some((_, 'r')) if aspas == '"' => saida.push('\r'),
            Some((_, 'b')) if aspas == '"' => saida.push('\u{8}'),
            Some((_, 'f')) if aspas == '"' => saida.push('\u{c}'),
            Some((j, 'u')) if aspas == '"' => match unicode(&t[j + 1..]) {
                Some((c, bytes)) => {
                    saida.push(c);
                    // Os dígitos são ASCII: um caractere por byte.
                    for _ in 0..bytes {
                        cs.next();
                    }
                }
                None => saida.push('u'),
            },
            Some((_, c)) => saida.push(c),
        }
    }
    (saida, t.len(), false)
}

/// Os quatro dígitos de `\uXXXX`; letra fora do plano básico vem em dois pedaços.
fn unicode(t: &str) -> Option<(char, usize)> {
    let quatro = |t: &str| u16::from_str_radix(t.get(..4)?, 16).ok();
    let a = quatro(t)?;
    if let Some(c) = char::from_u32(a.into()) {
        return Some((c, 4));
    }
    let b = quatro(t.get(4..)?.strip_prefix("\\u")?)?;
    let c = char::decode_utf16([a, b]).next()?.ok()?;
    Some((c, 10))
}

/// Lê um número. Com expoente vazio (`1e`), a palavra não vale nada.
fn numero(t: &str) -> (Valor, usize) {
    let digitos = |i: usize| i + enquanto(&t[i..], |c| c.is_ascii_digit());
    let mut fim = digitos(usize::from(t.starts_with('-')));
    if t[fim..].starts_with('.') && digitos(fim + 1) > fim + 1 {
        fim = digitos(fim + 1);
    }
    if t[fim..].starts_with(['e', 'E']) {
        let mut e = fim + 1;
        e += usize::from(t[e..].starts_with(['+', '-']));
        fim = digitos(e);
        if fim == e {
            return (Valor::Nulo, fim);
        }
    }
    let n = t[..fim].parse::<f64>().ok().filter(|n| n.is_finite());
    (n.map_or(Valor::Nulo, Valor::Numero), fim)
}

/// Operadores de duas partes, do que junta menos ao que junta mais.
const NIVEIS: [&[(&str, Operador)]; 6] = [
    &[("||", Operador::Ou)],
    &[("&&", Operador::E)],
    &[("==", Operador::Igual), ("!=", Operador::Diferente)],
    &[
        (">", Operador::Maior),
        ("<", Operador::Menor),
        (">=", Operador::MaiorIgual),
        ("<=", Operador::MenorIgual),
    ],
    &[("+", Operador::Mais), ("-", Operador::Menos)],
    &[
        ("*", Operador::Vezes),
        ("/", Operador::Dividir),
        ("%", Operador::Resto),
    ],
];

struct Leitor<'a> {
    palavras: &'a [Palavra],
    fundo: usize,
    passos: usize,
}

impl<'a> Leitor<'a> {
    fn novo(palavras: &'a [Palavra]) -> Self {
        Self {
            palavras,
            fundo: 0,
            passos: 0,
        }
    }

    fn proxima(&mut self) -> Option<&'a Palavra> {
        let (p, resto) = self.palavras.split_first()?;
        self.palavras = resto;
        Some(p)
    }

    /// Consome o sinal, se ele for o próximo.
    fn sinal(&mut self, s: &str) -> bool {
        let e = matches!(self.palavras.first(), Some(Sinal(p)) if *p == s);
        if e {
            self.palavras = &self.palavras[1..];
        }
        e
    }

    fn passo(&mut self) -> Option<()> {
        self.passos += 1;
        (self.passos <= PASSOS).then_some(())
    }

    fn expressao(&mut self) -> Option<Expr> {
        if self.fundo >= FUNDO {
            return None;
        }
        self.fundo += 1;
        let e = self.escolha();
        self.fundo -= 1;
        e
    }

    fn escolha(&mut self) -> Option<Expr> {
        let condicao = self.binario(0)?;
        if !self.sinal("?") {
            return Some(condicao);
        }
        let sim = self.expressao()?;
        if !self.sinal(":") {
            return None;
        }
        let nao = self.expressao()?;
        Some(Expr::Escolha(condicao.into(), sim.into(), nao.into()))
    }

    fn binario(&mut self, nivel: usize) -> Option<Expr> {
        let Some(ops) = NIVEIS.get(nivel) else {
            return self.unario();
        };
        let mut esq = self.binario(nivel + 1)?;
        while let Some((_, op)) = ops.iter().find(|(s, _)| self.sinal(s)) {
            self.passo()?;
            let dir = self.binario(nivel + 1)?;
            esq = Expr::Binario(*op, esq.into(), dir.into());
        }
        Some(esq)
    }

    fn unario(&mut self) -> Option<Expr> {
        let mut sinais = Vec::new();
        loop {
            if self.sinal("!") {
                sinais.push('!');
            } else if self.sinal("-") {
                sinais.push('-');
            } else {
                break;
            }
            self.passo()?;
        }
        let mut e = self.posfixo()?;
        for s in sinais.into_iter().rev() {
            e = if s == '!' {
                Expr::Nao(e.into())
            } else {
                Expr::Menos(e.into())
            };
        }
        Some(e)
    }

    fn posfixo(&mut self) -> Option<Expr> {
        let mut e = self.primario()?;
        loop {
            if self.sinal(".") {
                e = Expr::Campo(e.into(), chave(self.proxima()?));
            } else if self.sinal("[") {
                let i = self.expressao()?;
                if !self.sinal("]") {
                    return None;
                }
                e = Expr::Indice(e.into(), i.into());
            } else {
                return Some(e);
            }
            self.passo()?;
        }
    }

    fn primario(&mut self) -> Option<Expr> {
        Some(match self.proxima()? {
            Palavra::Valor(v) => Expr::Valor(v.clone()),
            Palavra::Estado(n) if self.sinal("=") => {
                Expr::Atribuir(n.clone(), self.expressao()?.into())
            }
            Palavra::Estado(n) => Expr::Estado(n.clone()),
            Palavra::Arroba(n) => {
                if !self.sinal("(") {
                    return None;
                }
                Expr::Funcao(n.clone(), self.itens(")")?)
            }
            Palavra::Nome(n) => {
                if !n.starts_with(|c: char| c.is_ascii_uppercase()) || !self.sinal("(") {
                    return Some(Expr::Ref(n.clone()));
                }
                let args = self.itens(")")?;
                match n.as_str() {
                    "Action" => Expr::Funcao(n.clone(), args),
                    n if RESERVADAS.contains(&n) => Expr::Ref(n.into()),
                    _ => Expr::Componente(n.clone(), args),
                }
            }
            Sinal("(") => {
                let e = self.expressao()?;
                if !self.sinal(")") {
                    return None;
                }
                e
            }
            Sinal("[") => Expr::Lista(self.itens("]")?),
            Sinal("{") => {
                let mut campos: Vec<(String, Expr)> = Vec::new();
                while !self.sinal("}") {
                    if self.sinal(",") {
                        continue;
                    }
                    let nome = chave(self.proxima()?);
                    if !self.sinal(":") {
                        return None;
                    }
                    let valor = self.expressao()?;
                    campos.retain(|(n, _)| *n != nome);
                    campos.push((nome, valor));
                }
                Expr::Objeto(campos)
            }
            Sinal(_) => return None,
        })
    }

    /// Itens até o fecho; a vírgula entre eles é opcional.
    fn itens(&mut self, fecho: &str) -> Option<Vec<Expr>> {
        let mut itens = Vec::new();
        while !self.sinal(fecho) {
            if !self.sinal(",") {
                itens.push(self.expressao()?);
            }
        }
        Some(itens)
    }
}

/// O nome de um campo: qualquer nome, texto ou número.
fn chave(p: &Palavra) -> String {
    match p {
        Palavra::Nome(n) => n.clone(),
        Palavra::Estado(n) => n.trim_start_matches('$').to_string(),
        Palavra::Valor(Valor::Nulo) => "null".into(),
        Palavra::Valor(v) => crate::valor::para_texto(v),
        _ => "?".into(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn nomes(p: &Programa) -> Vec<&str> {
        p.linhas.iter().map(|l| l.nome.as_str()).collect()
    }

    #[test]
    fn linha_estragada_some_sozinha() {
        let p = ler(
            "a = Text(\"x\")\nb = = )\nc = {x 1}\nprosa solta\nd = 1",
            true,
        );
        assert_eq!(nomes(&p), ["a", "d"]);
        assert!(!p.incompleto);
    }

    #[test]
    fn aninhar_demais_perde_a_linha_e_nao_a_pilha() {
        let fundo = format!("a = {}1{}\nb = 2", "[".repeat(9000), "]".repeat(9000));
        assert_eq!(nomes(&ler(&fundo, true)), ["b"]);
        assert!(ler(&format!("a = {}1", "-!".repeat(9000)), true)
            .linhas
            .is_empty());
        assert!(ler(&format!("a = 1{}", "+1".repeat(9000)), true)
            .linhas
            .is_empty());
    }

    #[test]
    fn a_linha_pela_metade_nao_apaga_a_pronta() {
        let t = "a = Text(\"pronta\")\na = Text(\"pela me";
        let texto = |p: &Programa| format!("{:?}", p.linha("a"));
        assert!(texto(&ler(t, false)).contains("pronta"));
        assert!(texto(&ler(t, true)).contains("pela me"));
    }

    #[test]
    fn so_o_ponto_seguido_de_digito_entra_no_numero() {
        assert_eq!(numero("1.5e3)"), (Valor::Numero(1500.0), 5));
        assert_eq!(numero("1.x"), (Valor::Numero(1.0), 1));
        assert_eq!(numero("1e"), (Valor::Nulo, 2));
    }
}
