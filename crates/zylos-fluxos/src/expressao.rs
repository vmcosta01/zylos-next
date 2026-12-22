//! Linguagem de condições (F21.1): pequena, segura e validada antes de rodar.
//!
//! Usada nos gatilhos de incidente dos fluxos (`incidente.filtro`), no bloco `condicao`
//! (`config.expressao`) e nas transições dos playbooks YAML do `zylos-soar`.
//!
//! ```text
//! severidade >= "alta" && origem == "github"
//! categoria em ["vazamento", "intrusao"] || dados.tentativas > 3
//! !(titulo contem "teste") e ativos contem "api"
//! ```
//!
//! - Valores: textos (`"..."` ou `'...'`), números, `verdadeiro`/`true`, `falso`/`false`,
//!   `nulo`/`null`, listas (`[1, "a"]`) e caminhos no contexto (`dados.repo.nome`,
//!   `ativos[0]`). Caminho que não existe vale `nulo`.
//! - Comparação: `==`, `!=`, `<`, `<=`, `>`, `>=`, `contem` (`contém`, `contains`),
//!   `comeca_com` (`começa_com`, `starts_with`) e `em` (`in`). Lógica: `&&` (`e`, `and`), `||` (`ou`, `or`), `!` (`nao`, `não`, `not`),
//!   parênteses.
//! - Textos comparam sem diferença de maiúsculas. Severidades (`info` < `baixa` < `media` <
//!   `alta` < `critica`, em português ou inglês) comparam pela ordem. Números comparam como
//!   números, mesmo vindo em texto.
//! - Não há funções, atribuição nem acesso a nada fora do contexto dado: a expressão só lê
//!   o JSON que recebe. Tamanho e profundidade são limitados.
//! - Erros de escrita aparecem em [`compilar`] (na validação do fluxo ou do playbook). Na
//!   avaliação, tipos que não se comparam (lista com número, por exemplo) dão `falso`.

use serde_json::Value;

/// Tamanho máximo do texto de uma expressão.
pub const MAX_TEXTO: usize = 2_000;
/// Profundidade máxima de parênteses e operadores aninhados.
pub const MAX_PROFUNDIDADE: usize = 40;

/// Uma expressão já validada, pronta para avaliar quantas vezes for preciso.
#[derive(Debug, Clone, PartialEq)]
pub struct Expressao {
    texto: String,
    raiz: No,
}

#[derive(Debug, Clone, PartialEq)]
enum No {
    Literal(Value),
    Caminho(Vec<Passo>),
    Lista(Vec<No>),
    Nao(Box<No>),
    E(Box<No>, Box<No>),
    Ou(Box<No>, Box<No>),
    Comparar(Op, Box<No>, Box<No>),
}

#[derive(Debug, Clone, PartialEq)]
enum Passo {
    Campo(String),
    Indice(usize),
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Op {
    Igual,
    Diferente,
    Menor,
    MenorIgual,
    Maior,
    MaiorIgual,
    Contem,
    ComecaCom,
    Em,
}

#[derive(Debug, Clone, PartialEq)]
enum Ficha {
    Nome(String),
    Texto(String),
    Numero(f64),
    Op(Op),
    E,
    Ou,
    Nao,
    AbreP,
    FechaP,
    AbreC,
    FechaC,
    Virgula,
    Ponto,
}

/// Valida e prepara a expressão. O erro diz o que está errado e onde.
pub fn compilar(texto: &str) -> Result<Expressao, String> {
    if texto.trim().is_empty() {
        return Err("expressão vazia".into());
    }
    if texto.len() > MAX_TEXTO {
        return Err(format!("expressão com mais de {MAX_TEXTO} caracteres"));
    }
    let fichas = fichar(texto)?;
    let mut p = Leitor {
        fichas: &fichas,
        pos: 0,
        profundidade: 0,
    };
    let raiz = p.ou()?;
    if p.pos < fichas.len() {
        return Err(format!(
            "sobrou texto depois da expressão, perto de {}",
            descrever(&fichas[p.pos])
        ));
    }
    Ok(Expressao {
        texto: texto.to_string(),
        raiz,
    })
}

/// F60.11: uma condição que compila mas pode não dizer o que quem escreveu pensou.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Aviso {
    /// O que vai acontecer de verdade.
    pub mensagem: String,
    /// A mesma condição com parênteses explícitos. É a leitura que o zylos já faz, então
    /// trocar por ela nunca muda (e nunca inverte) o resultado.
    pub lido_como: String,
}

/// Avisos de uma condição bem escrita na forma mas talvez enganosa: `!a == b`, `&&` e `||`
/// misturados sem parênteses, comparação que é sempre igual e campo solto. Expressão que
/// não compila devolve o erro de [`compilar`].
pub fn explicar(texto: &str) -> Result<Vec<Aviso>, String> {
    let e = compilar(texto)?;
    let fichas = fichar(texto)?;
    let lido_como = mostrar(&e.raiz, true);
    let mut v = Vec::new();
    let aviso = |mensagem: String| Aviso {
        mensagem,
        lido_como: lido_como.clone(),
    };
    if nao_antes_de_comparacao(&fichas) {
        v.push(aviso(
            "'!' (ou 'nao') vale para a comparação inteira que vem depois: `!a == b` é \
             verdadeiro quando a é diferente de b"
                .into(),
        ));
    }
    if e_e_ou_misturados(&fichas) {
        v.push(aviso(
            "'&&' (e) é feito antes de '||' (ou): `a || b && c` é `a || (b && c)`".into(),
        ));
    }
    let mut constantes = Vec::new();
    comparacoes_constantes(&e.raiz, &mut constantes);
    for (c, resultado) in constantes {
        v.push(aviso(format!(
            "`{c}` compara dois valores fixos e é sempre {}",
            if resultado { "verdadeiro" } else { "falso" }
        )));
    }
    if let No::Caminho(_) = &e.raiz {
        v.push(aviso(format!(
            "`{lido_como}` sozinho é verdadeiro quando existe e não é nulo, falso, 0, texto vazio, \
             \"false\" ou \"falso\", nem lista ou objeto vazio"
        )));
    }
    Ok(v)
}

/// `!` (ou `nao`) seguido de algo que não é parêntese nem outro `!`, e depois uma comparação
/// no mesmo nível antes de `&&`, `||` ou do fim.
fn nao_antes_de_comparacao(f: &[Ficha]) -> bool {
    (0..f.len()).any(|i| {
        if f[i] != Ficha::Nao || matches!(f.get(i + 1), Some(Ficha::AbreP | Ficha::Nao) | None) {
            return false;
        }
        let mut nivel = 0i32;
        for x in &f[i + 1..] {
            match x {
                Ficha::AbreP | Ficha::AbreC => nivel += 1,
                Ficha::FechaP | Ficha::FechaC if nivel == 0 => return false,
                Ficha::FechaP | Ficha::FechaC => nivel -= 1,
                Ficha::E | Ficha::Ou if nivel == 0 => return false,
                Ficha::Op(_) if nivel == 0 => return true,
                _ => {}
            }
        }
        false
    })
}

/// `&&` e `||` no mesmo nível de parênteses.
fn e_e_ou_misturados(f: &[Ficha]) -> bool {
    let mut pilha = vec![(false, false)];
    for x in f {
        match x {
            Ficha::AbreP => pilha.push((false, false)),
            Ficha::FechaP if pilha.len() > 1 => {
                pilha.pop();
            }
            Ficha::E => pilha.last_mut().expect("não vazia").0 = true,
            Ficha::Ou => pilha.last_mut().expect("não vazia").1 = true,
            _ => {}
        }
        if pilha.last().is_some_and(|&(e, o)| e && o) {
            return true;
        }
    }
    false
}

fn so_literais(n: &No) -> bool {
    match n {
        No::Literal(_) => true,
        No::Lista(l) => l.iter().all(so_literais),
        _ => false,
    }
}

fn comparacoes_constantes(n: &No, out: &mut Vec<(String, bool)>) {
    match n {
        No::Comparar(op, a, b) if so_literais(a) && so_literais(b) => out.push((
            mostrar(n, false),
            comparar(*op, &valor(a, &Value::Null), &valor(b, &Value::Null)),
        )),
        No::Nao(a) => comparacoes_constantes(a, out),
        No::E(a, b) | No::Ou(a, b) => {
            comparacoes_constantes(a, out);
            comparacoes_constantes(b, out);
        }
        _ => {}
    }
}

/// Um texto entre aspas duplas, com os escapes que [`fichar`] entende.
fn citar(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '\\' => o.push_str("\\\\"),
            '"' => o.push_str("\\\""),
            '\n' => o.push_str("\\n"),
            '\t' => o.push_str("\\t"),
            outro => o.push(outro),
        }
    }
    o.push('"');
    o
}

/// A expressão de volta em texto, com parênteses em toda operação composta (menos na de
/// fora, se `raiz`). Compilar o resultado dá a mesma árvore.
fn mostrar(n: &No, raiz: bool) -> String {
    let embrulhar = |s: String| if raiz { s } else { format!("({s})") };
    match n {
        No::Literal(Value::String(s)) => citar(s),
        No::Literal(Value::Null) => "nulo".into(),
        No::Literal(v) => v.to_string(),
        No::Caminho(p) => {
            let mut s = String::new();
            for (i, passo) in p.iter().enumerate() {
                match passo {
                    Passo::Campo(c) if i == 0 => s.push_str(c),
                    Passo::Campo(c)
                        if c.chars().all(|x| x.is_alphanumeric() || x == '_')
                            && !c.starts_with(|x: char| x.is_ascii_digit()) =>
                    {
                        s.push('.');
                        s.push_str(c);
                    }
                    Passo::Campo(c) => s.push_str(&format!("[{}]", citar(c))),
                    Passo::Indice(k) => s.push_str(&format!("[{k}]")),
                }
            }
            s
        }
        No::Lista(l) => format!(
            "[{}]",
            l.iter()
                .map(|x| mostrar(x, true))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        No::Nao(a) => format!("!{}", mostrar(a, false)),
        No::E(a, b) => embrulhar(format!("{} && {}", mostrar(a, false), mostrar(b, false))),
        No::Ou(a, b) => embrulhar(format!("{} || {}", mostrar(a, false), mostrar(b, false))),
        No::Comparar(op, a, b) => {
            let o = match op {
                Op::Igual => "==",
                Op::Diferente => "!=",
                Op::Menor => "<",
                Op::MenorIgual => "<=",
                Op::Maior => ">",
                Op::MaiorIgual => ">=",
                Op::Contem => "contem",
                Op::ComecaCom => "comeca_com",
                Op::Em => "em",
            };
            embrulhar(format!("{} {o} {}", mostrar(a, false), mostrar(b, false)))
        }
    }
}

/// Compila e avalia de uma vez.
pub fn avaliar(texto: &str, ctx: &Value) -> Result<bool, String> {
    Ok(compilar(texto)?.avaliar(ctx))
}

impl Expressao {
    /// O texto original.
    pub fn texto(&self) -> &str {
        &self.texto
    }

    /// Verdadeiro ou falso para este contexto.
    pub fn avaliar(&self, ctx: &Value) -> bool {
        verdadeiro(&valor(&self.raiz, ctx))
    }

    /// Os nomes de primeiro nível que a expressão lê (`severidade`, `dados`...), para a
    /// validação conferir que existem.
    pub fn raizes(&self) -> Vec<String> {
        let mut v = Vec::new();
        coletar_raizes(&self.raiz, &mut v);
        v.sort();
        v.dedup();
        v
    }
}

fn coletar_raizes(n: &No, v: &mut Vec<String>) {
    match n {
        No::Literal(_) => {}
        No::Caminho(p) => {
            if let Some(Passo::Campo(c)) = p.first() {
                v.push(c.clone());
            }
        }
        No::Lista(l) => l.iter().for_each(|x| coletar_raizes(x, v)),
        No::Nao(a) => coletar_raizes(a, v),
        No::E(a, b) | No::Ou(a, b) | No::Comparar(_, a, b) => {
            coletar_raizes(a, v);
            coletar_raizes(b, v);
        }
    }
}

fn descrever(f: &Ficha) -> String {
    match f {
        Ficha::Nome(n) => format!("'{n}'"),
        Ficha::Texto(t) => format!("\"{t}\""),
        Ficha::Numero(n) => n.to_string(),
        Ficha::Op(o) => format!("o operador {o:?}"),
        Ficha::E => "'&&'".into(),
        Ficha::Ou => "'||'".into(),
        Ficha::Nao => "'!'".into(),
        Ficha::AbreP => "'('".into(),
        Ficha::FechaP => "')'".into(),
        Ficha::AbreC => "'['".into(),
        Ficha::FechaC => "']'".into(),
        Ficha::Virgula => "','".into(),
        Ficha::Ponto => "'.'".into(),
    }
}

fn palavra(n: &str) -> Option<Ficha> {
    Some(match n.to_lowercase().as_str() {
        "e" | "and" => Ficha::E,
        "ou" | "or" => Ficha::Ou,
        "nao" | "não" | "not" => Ficha::Nao,
        "contem" | "contém" | "contains" => Ficha::Op(Op::Contem),
        "comeca_com" | "começa_com" | "starts_with" => Ficha::Op(Op::ComecaCom),
        "em" | "in" => Ficha::Op(Op::Em),
        _ => return None,
    })
}

fn fichar(texto: &str) -> Result<Vec<Ficha>, String> {
    let cs: Vec<char> = texto.chars().collect();
    let mut v = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        let dois: String = cs[i..(i + 2).min(cs.len())].iter().collect();
        let op2 = match dois.as_str() {
            "==" => Some(Ficha::Op(Op::Igual)),
            "!=" => Some(Ficha::Op(Op::Diferente)),
            "<=" => Some(Ficha::Op(Op::MenorIgual)),
            ">=" => Some(Ficha::Op(Op::MaiorIgual)),
            "&&" => Some(Ficha::E),
            "||" => Some(Ficha::Ou),
            _ => None,
        };
        if let Some(f) = op2 {
            v.push(f);
            i += 2;
            continue;
        }
        let simples = match c {
            '<' => Some(Ficha::Op(Op::Menor)),
            '>' => Some(Ficha::Op(Op::Maior)),
            '!' => Some(Ficha::Nao),
            '(' => Some(Ficha::AbreP),
            ')' => Some(Ficha::FechaP),
            '[' => Some(Ficha::AbreC),
            ']' => Some(Ficha::FechaC),
            ',' => Some(Ficha::Virgula),
            '.' if matches!(
                v.last(),
                Some(Ficha::Nome(_) | Ficha::FechaC | Ficha::FechaP)
            ) || !cs.get(i + 1).is_some_and(|d| d.is_ascii_digit()) =>
            {
                Some(Ficha::Ponto)
            }
            _ => None,
        };
        if let Some(f) = simples {
            v.push(f);
            i += 1;
            continue;
        }
        if c == '"' || c == '\'' {
            let mut s = String::new();
            let mut j = i + 1;
            let mut fechou = false;
            while j < cs.len() {
                match cs[j] {
                    '\\' if j + 1 < cs.len() => {
                        s.push(match cs[j + 1] {
                            'n' => '\n',
                            't' => '\t',
                            outro => outro,
                        });
                        j += 2;
                    }
                    x if x == c => {
                        fechou = true;
                        j += 1;
                        break;
                    }
                    x => {
                        s.push(x);
                        j += 1;
                    }
                }
            }
            if !fechou {
                return Err(format!(
                    "texto sem aspas de fechamento na posição {}",
                    i + 1
                ));
            }
            v.push(Ficha::Texto(s));
            i = j;
            continue;
        }
        let comeca_numero = c.is_ascii_digit()
            || ((c == '-' || c == '.') && cs.get(i + 1).is_some_and(|d| d.is_ascii_digit()));
        if comeca_numero {
            // Depois de um ponto (`ativos.0.nome`) é índice: só dígitos.
            let indice = matches!(v.last(), Some(Ficha::Ponto));
            let mut j = i + 1;
            while j < cs.len() && (cs[j].is_ascii_digit() || (cs[j] == '.' && !indice)) {
                j += 1;
            }
            let t: String = cs[i..j].iter().collect();
            let n: f64 = t
                .parse()
                .map_err(|_| format!("número inválido '{t}' na posição {}", i + 1))?;
            v.push(Ficha::Numero(n));
            i = j;
            continue;
        }
        if c.is_alphabetic() || c == '_' {
            let mut j = i + 1;
            while j < cs.len() && (cs[j].is_alphanumeric() || cs[j] == '_') {
                j += 1;
            }
            let n: String = cs[i..j].iter().collect();
            // Depois de um ponto é sempre nome de campo (`dados.e`, `x.em`).
            let depois_de_ponto = matches!(v.last(), Some(Ficha::Ponto));
            match palavra(&n) {
                Some(f) if !depois_de_ponto => v.push(f),
                _ => v.push(Ficha::Nome(n)),
            }
            i = j;
            continue;
        }
        if c == '=' {
            return Err(format!(
                "'=' sozinho na posição {}: para comparar use '=='",
                i + 1
            ));
        }
        if c == '&' || c == '|' {
            return Err(format!("'{c}' sozinho na posição {}: use '{c}{c}'", i + 1));
        }
        return Err(format!("caractere inesperado '{c}' na posição {}", i + 1));
    }
    Ok(v)
}

struct Leitor<'a> {
    fichas: &'a [Ficha],
    pos: usize,
    profundidade: usize,
}

impl Leitor<'_> {
    fn olhar(&self) -> Option<&Ficha> {
        self.fichas.get(self.pos)
    }

    fn entrar(&mut self) -> Result<(), String> {
        self.profundidade += 1;
        if self.profundidade > MAX_PROFUNDIDADE {
            return Err(format!(
                "expressão aninhada demais (mais de {MAX_PROFUNDIDADE} níveis)"
            ));
        }
        Ok(())
    }

    fn ou(&mut self) -> Result<No, String> {
        self.entrar()?;
        let mut a = self.e()?;
        while self.olhar() == Some(&Ficha::Ou) {
            self.pos += 1;
            let b = self.e()?;
            a = No::Ou(Box::new(a), Box::new(b));
        }
        self.profundidade -= 1;
        Ok(a)
    }

    fn e(&mut self) -> Result<No, String> {
        let mut a = self.nao()?;
        while self.olhar() == Some(&Ficha::E) {
            self.pos += 1;
            let b = self.nao()?;
            a = No::E(Box::new(a), Box::new(b));
        }
        Ok(a)
    }

    fn nao(&mut self) -> Result<No, String> {
        if self.olhar() == Some(&Ficha::Nao) {
            self.pos += 1;
            self.entrar()?;
            let a = self.nao()?;
            self.profundidade -= 1;
            return Ok(No::Nao(Box::new(a)));
        }
        self.comparacao()
    }

    fn comparacao(&mut self) -> Result<No, String> {
        let a = self.primario()?;
        if let Some(Ficha::Op(op)) = self.olhar().cloned() {
            self.pos += 1;
            let b = self.primario()?;
            if let Some(Ficha::Op(_)) = self.olhar() {
                return Err(
                    "duas comparações seguidas: use '&&' ou parênteses (a < b && b < c)".into(),
                );
            }
            return Ok(No::Comparar(op, Box::new(a), Box::new(b)));
        }
        Ok(a)
    }

    fn primario(&mut self) -> Result<No, String> {
        let Some(f) = self.olhar().cloned() else {
            return Err("a expressão terminou no meio: falta um valor".into());
        };
        self.pos += 1;
        match f {
            Ficha::Texto(s) => Ok(No::Literal(Value::String(s))),
            Ficha::Numero(n) => Ok(No::Literal(numero(n))),
            Ficha::AbreP => {
                let a = self.ou()?;
                if self.olhar() != Some(&Ficha::FechaP) {
                    return Err("faltou fechar o parêntese ')'".into());
                }
                self.pos += 1;
                Ok(a)
            }
            Ficha::AbreC => {
                self.entrar()?;
                let mut itens = Vec::new();
                if self.olhar() == Some(&Ficha::FechaC) {
                    self.pos += 1;
                } else {
                    loop {
                        itens.push(self.primario()?);
                        match self.olhar() {
                            Some(Ficha::Virgula) => self.pos += 1,
                            Some(Ficha::FechaC) => {
                                self.pos += 1;
                                break;
                            }
                            _ => return Err("lista sem ']' ou ',' entre os itens".into()),
                        }
                    }
                }
                self.profundidade -= 1;
                Ok(No::Lista(itens))
            }
            Ficha::Nome(n) => {
                match n.to_lowercase().as_str() {
                    "verdadeiro" | "true" => return Ok(No::Literal(Value::Bool(true))),
                    "falso" | "false" => return Ok(No::Literal(Value::Bool(false))),
                    "nulo" | "null" => return Ok(No::Literal(Value::Null)),
                    _ => {}
                }
                let mut passos = vec![Passo::Campo(n)];
                loop {
                    match self.olhar() {
                        Some(Ficha::Ponto) => {
                            self.pos += 1;
                            match self.olhar().cloned() {
                                Some(Ficha::Nome(c)) => {
                                    self.pos += 1;
                                    passos.push(Passo::Campo(c));
                                }
                                Some(Ficha::Numero(x)) if x >= 0.0 && x.fract() == 0.0 => {
                                    self.pos += 1;
                                    passos.push(Passo::Indice(x as usize));
                                }
                                _ => return Err("depois de '.' vem o nome de um campo".into()),
                            }
                        }
                        Some(Ficha::AbreC) => {
                            self.pos += 1;
                            let i = match self.olhar().cloned() {
                                Some(Ficha::Numero(x)) if x >= 0.0 && x.fract() == 0.0 => {
                                    Passo::Indice(x as usize)
                                }
                                Some(Ficha::Texto(t)) => Passo::Campo(t),
                                _ => {
                                    return Err(
                                        "entre '[' e ']' vai um índice (0, 1...) ou um texto"
                                            .into(),
                                    )
                                }
                            };
                            self.pos += 1;
                            if self.olhar() != Some(&Ficha::FechaC) {
                                return Err("faltou ']'".into());
                            }
                            self.pos += 1;
                            passos.push(i);
                        }
                        _ => break,
                    }
                }
                Ok(No::Caminho(passos))
            }
            outra => Err(format!("esperava um valor, achei {}", descrever(&outra))),
        }
    }
}

fn numero(n: f64) -> Value {
    if n.fract() == 0.0 && n.abs() < 9.0e15 {
        Value::from(n as i64)
    } else {
        serde_json::Number::from_f64(n)
            .map(Value::Number)
            .unwrap_or(Value::Null)
    }
}

fn valor(n: &No, ctx: &Value) -> Value {
    match n {
        No::Literal(v) => v.clone(),
        No::Caminho(p) => {
            let mut atual = ctx;
            for passo in p {
                let prox = match (passo, atual) {
                    (Passo::Campo(c), Value::Object(o)) => o.get(c),
                    (Passo::Indice(i), Value::Array(a)) => a.get(*i),
                    (Passo::Campo(c), Value::Array(a)) => {
                        c.parse::<usize>().ok().and_then(|i| a.get(i))
                    }
                    _ => None,
                };
                match prox {
                    Some(v) => atual = v,
                    None => return Value::Null,
                }
            }
            atual.clone()
        }
        No::Lista(l) => Value::Array(l.iter().map(|x| valor(x, ctx)).collect()),
        No::Nao(a) => Value::Bool(!verdadeiro(&valor(a, ctx))),
        No::E(a, b) => Value::Bool(verdadeiro(&valor(a, ctx)) && verdadeiro(&valor(b, ctx))),
        No::Ou(a, b) => Value::Bool(verdadeiro(&valor(a, ctx)) || verdadeiro(&valor(b, ctx))),
        No::Comparar(op, a, b) => Value::Bool(comparar(*op, &valor(a, ctx), &valor(b, ctx))),
    }
}

/// A verdade de um valor solto: `nulo`, `falso`, `0`, texto vazio ou `"false"`, lista ou
/// objeto vazio são falsos.
pub fn verdadeiro(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
        Value::String(s) => {
            let t = s.trim();
            !t.is_empty() && !t.eq_ignore_ascii_case("false") && t != "falso"
        }
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

/// A posição de uma severidade (português ou inglês), de `info` (0) a `critica` (4).
pub fn nivel_severidade(s: &str) -> Option<u8> {
    Some(match s.trim().to_lowercase().as_str() {
        "info" | "informativa" | "informativo" | "informational" => 0,
        "baixa" | "low" => 1,
        "media" | "média" | "medium" | "moderada" => 2,
        "alta" | "high" => 3,
        "critica" | "crítica" | "critical" => 4,
        _ => return None,
    })
}

fn como_numero(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

fn iguais(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::String(x), Value::String(y)) => {
            x.to_lowercase() == y.to_lowercase()
                || matches!((nivel_severidade(x), nivel_severidade(y)), (Some(i), Some(j)) if i == j)
        }
        (Value::Number(_), _) | (_, Value::Number(_)) => {
            matches!((como_numero(a), como_numero(b)), (Some(x), Some(y)) if x == y)
        }
        _ => a == b,
    }
}

fn ordem(a: &Value, b: &Value) -> Option<std::cmp::Ordering> {
    if let (Value::String(x), Value::String(y)) = (a, b) {
        if let (Some(i), Some(j)) = (nivel_severidade(x), nivel_severidade(y)) {
            return Some(i.cmp(&j));
        }
    }
    if let (Some(x), Some(y)) = (como_numero(a), como_numero(b)) {
        return x.partial_cmp(&y);
    }
    match (a, b) {
        (Value::String(x), Value::String(y)) => Some(x.to_lowercase().cmp(&y.to_lowercase())),
        _ => None,
    }
}

fn contem(a: &Value, b: &Value) -> bool {
    match a {
        Value::String(s) => match b {
            Value::Null => false,
            Value::String(t) => s.to_lowercase().contains(&t.to_lowercase()),
            outro => s.contains(&outro.to_string()),
        },
        Value::Array(l) => l.iter().any(|x| iguais(x, b)),
        Value::Object(o) => b.as_str().is_some_and(|k| o.contains_key(k)),
        _ => false,
    }
}

fn comparar(op: Op, a: &Value, b: &Value) -> bool {
    use std::cmp::Ordering::*;
    match op {
        Op::Igual => iguais(a, b),
        Op::Diferente => !iguais(a, b),
        Op::Menor => ordem(a, b) == Some(Less),
        Op::MenorIgual => matches!(ordem(a, b), Some(Less | Equal)),
        Op::Maior => ordem(a, b) == Some(Greater),
        Op::MaiorIgual => matches!(ordem(a, b), Some(Greater | Equal)),
        Op::Contem => contem(a, b),
        Op::ComecaCom => match (a, b) {
            (Value::String(x), Value::String(y)) => {
                x.trim_start().to_lowercase().starts_with(&y.to_lowercase())
            }
            _ => false,
        },
        Op::Em => contem(b, a),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn inc() -> Value {
        json!({
            "origem": "github", "severidade": "alta", "categoria": "falha_ci",
            "titulo": "Build quebrou no master", "ativos": ["api", "web"],
            "dados": {"tentativas": 4, "repo": {"nome": "zylos"}, "e": 1},
        })
    }

    #[test]
    fn exemplo_do_plano() {
        let e = compilar(r#"severidade >= "alta" && origem == "github""#).unwrap();
        assert!(e.avaliar(&inc()));
        let mut outro = inc();
        outro["severidade"] = json!("media");
        assert!(!e.avaliar(&outro), "média < alta");
        outro["severidade"] = json!("critical");
        assert!(e.avaliar(&outro), "critical (inglês) >= alta");
        outro["origem"] = json!("gitlab");
        assert!(!e.avaliar(&outro));
    }

    #[test]
    fn operadores_e_palavras() {
        let c = inc();
        for (t, esperado) in [
            ("dados.tentativas > 3", true),
            ("dados.tentativas <= 3", false),
            ("dados.repo.nome == 'ZYLOS'", true),
            ("ativos contem \"api\"", true),
            ("titulo comeca_com \"build\"", true),
            ("titulo começa_com \"master\"", false),
            ("ativos starts_with \"api\"", false),
            ("ativos contém 'banco'", false),
            ("titulo contains 'quebrou'", true),
            ("origem em ['github', 'gitlab']", true),
            ("origem in []", false),
            ("!(origem == 'github') ou severidade == 'alta'", true),
            ("não verdadeiro", false),
            ("nao dados.inexistente", true),
            ("dados.inexistente == nulo", true),
            ("ativos[1] == 'web' and ativos.0 == 'api'", true),
            ("dados.e == 1", true),
            ("dados['repo'].nome != 'x'", true),
            ("-1 < 0.5", true),
            ("'10' > 9", true),
            ("ativos > 3", false),
        ] {
            assert_eq!(avaliar(t, &c).unwrap(), esperado, "{t}");
        }
        assert_eq!(compilar("a.b && c").unwrap().raizes(), ["a", "c"]);
    }

    #[test]
    fn explicar_avisa_sem_inverter() {
        let casos = [
            ("!severidade == \"alta\"", "a comparação inteira"),
            ("a || b && c", "antes de '||'"),
            ("1 > 2 || x", "sempre falso"),
            ("revisor.resposta", "sozinho"),
        ];
        let contextos = [
            json!({}),
            json!({"severidade": "alta", "a": true}),
            json!({"severidade": "baixa", "b": 1, "c": "sim", "x": true}),
            json!({"revisor": {"resposta": "ok"}, "a": false, "b": true, "c": false}),
        ];
        for (texto, trecho) in casos {
            let avisos = explicar(texto).unwrap();
            assert!(
                avisos.iter().any(|a| a.mensagem.contains(trecho)),
                "{texto}: {avisos:?}"
            );
            for a in &avisos {
                // A leitura sugerida dá sempre o mesmo resultado do texto original.
                let original = compilar(texto).unwrap();
                let lido = compilar(&a.lido_como).unwrap();
                assert_eq!(original.raiz, lido.raiz, "{texto} vs {}", a.lido_como);
                for c in &contextos {
                    assert_eq!(original.avaliar(c), lido.avaliar(c));
                }
            }
        }
        assert!(explicar("!(a == b) && (c || d)").unwrap().is_empty());
        assert!(explicar("dados[\"x y\"].z == 1").unwrap().is_empty());
        assert!(explicar("a ==").is_err());
    }

    #[test]
    fn mostrar_volta_na_mesma_arvore() {
        for t in [
            "!(a == b) || c.d[0] em [1, \"x\", nulo, verdadeiro]",
            "a && !b && (c || d >= -2.5)",
            "dados[\"com espaco\"] contem 'oi'",
            r#"x == "a\"b\\c\nd\te" || y["q\"r"] == 'z'"#,
        ] {
            let e = compilar(t).unwrap();
            assert_eq!(
                compilar(&mostrar(&e.raiz, true)).unwrap().raiz,
                e.raiz,
                "{t}"
            );
        }
    }

    #[test]
    fn erros_aparecem_na_compilacao() {
        for t in [
            "",
            "severidade = 'alta'",
            "a & b",
            "(a == 1",
            "a == 'sem fim",
            "a == ",
            "a < b < c",
            "a == 1 b",
            "[1, 2",
            "a.",
            "a[x]",
            "chamar(1)",
            "a $ b",
        ] {
            assert!(compilar(t).is_err(), "devia recusar: {t:?}");
        }
        let fundo = format!("{}a{}", "(".repeat(60), ")".repeat(60));
        assert!(compilar(&fundo).unwrap_err().contains("aninhada"));
        assert!(compilar(&"a".repeat(MAX_TEXTO + 1)).is_err());
    }

    #[test]
    fn so_le_o_contexto() {
        // Nada de funções nem ambiente: um nome desconhecido é só um caminho que vale nulo.
        assert!(!avaliar("env.HOME", &json!({})).unwrap());
        assert!(!avaliar("std.process", &json!({})).unwrap());
    }
}
