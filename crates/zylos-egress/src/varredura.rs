//! Varredura dos argumentos de uma chamada de ferramenta antes de sair da máquina.
//!
//! Percorre o JSON inteiro (ou só os campos pedidos) e devolve, para cada achado, o
//! **tipo** e o **caminho JSON** onde está. Nunca devolve o texto achado: o resultado vai
//! para o rastro e para a tela, e não pode virar ele mesmo um vazamento.
//!
//! Segredos conhecidos (chaves de provedor, tokens do operador, valores do cofre) entram
//! só como hash SHA-256 com o tamanho ([`Segredos`]): o detector nunca guarda o texto puro.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::checker::{luhn_check, validate_cnpj, validate_cpf};

/// O que foi achado. Os nomes (`segredo`, `chave_api`, ...) são os do `[egress]` do bot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tipo {
    /// Um valor conhecido (chave de provedor, token do operador, valor do cofre).
    Segredo,
    /// Formato de chave de API conhecido (OpenAI, Anthropic, GitHub, AWS, Slack, Stripe, Google)
    /// ou URL com usuário e senha.
    ChaveApi,
    Cpf,
    Cnpj,
    /// Número de cartão que passa no Luhn.
    Cartao,
    Email,
    /// Telefone brasileiro.
    Telefone,
    /// IBAN com dígito verificador (mod 97).
    Iban,
    /// Senha escrita junto da palavra que a anuncia ("senha: Casa@2024", "password=...").
    Senha,
}

impl Tipo {
    pub const TODOS: [Tipo; 9] = [
        Tipo::Segredo,
        Tipo::ChaveApi,
        Tipo::Cpf,
        Tipo::Cnpj,
        Tipo::Cartao,
        Tipo::Email,
        Tipo::Telefone,
        Tipo::Iban,
        Tipo::Senha,
    ];

    pub fn nome(self) -> &'static str {
        match self {
            Tipo::Segredo => "segredo",
            Tipo::ChaveApi => "chave_api",
            Tipo::Cpf => "cpf",
            Tipo::Cnpj => "cnpj",
            Tipo::Cartao => "cartao",
            Tipo::Email => "email",
            Tipo::Telefone => "telefone",
            Tipo::Iban => "iban",
            Tipo::Senha => "senha",
        }
    }

    pub fn de_nome(n: &str) -> Option<Tipo> {
        Tipo::TODOS.into_iter().find(|t| t.nome() == n.trim())
    }

    /// Como aparece para uma pessoa ("contém CPF").
    pub fn rotulo(self) -> &'static str {
        match self {
            Tipo::Segredo => "um segredo do operador",
            Tipo::ChaveApi => "uma chave de API ou senha",
            Tipo::Cpf => "CPF",
            Tipo::Cnpj => "CNPJ",
            Tipo::Cartao => "número de cartão",
            Tipo::Email => "e-mail",
            Tipo::Telefone => "telefone",
            Tipo::Iban => "IBAN",
            Tipo::Senha => "uma senha",
        }
    }
}

/// Um achado: o tipo e onde (`$.texto`, `$.anexos[0].nome`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Achado {
    pub tipo: Tipo,
    pub caminho: String,
}

/// Valores que nunca podem sair, guardados como (tamanho, SHA-256).
#[derive(Clone, Default)]
pub struct Segredos {
    hashes: HashSet<(usize, [u8; 32])>,
    tamanhos: BTreeSet<usize>,
    /// Os 3 primeiros bytes de cada segredo, por tamanho: permite descartar posições sem
    /// calcular o hash e saber se o fim do texto pode ser o começo de um segredo.
    inicios: HashSet<(usize, [u8; 3])>,
    /// O nome de quem tem nome (a chave no cofre, a variável de ambiente), para o SOAR saber
    /// qual segredo revogar quando o egress barra um vazamento (F21.7). Nunca o valor.
    nomes: std::collections::HashMap<(usize, [u8; 32]), String>,
    /// Filtro barato por tamanho: 16 bits de um hash rolante de cada segredo. Só decide se vale
    /// pagar o SHA-256, que continua sendo a prova; 16 bits não ajudam a adivinhar o valor.
    filtro: BTreeMap<usize, HashSet<u16>>,
}

impl Segredos {
    /// Menor segredo aceito: abaixo disso daria falso positivo em texto comum.
    pub const MINIMO: usize = 8;

    pub fn novo() -> Self {
        Self::default()
    }

    /// Acrescenta um valor. Valores curtos demais são ignorados (e o retorno diz `false`).
    pub fn acrescentar(&mut self, valor: &str) -> bool {
        let v = valor.trim();
        if v.len() < Self::MINIMO {
            return false;
        }
        self.hashes.insert((v.len(), hash(v.as_bytes())));
        self.tamanhos.insert(v.len());
        self.filtro
            .entry(v.len())
            .or_default()
            .insert(resumo(rolante(v.as_bytes())));
        let mut ini = [0u8; 3];
        ini.copy_from_slice(&v.as_bytes()[..3]);
        self.inicios.insert((v.len(), ini));
        true
    }

    /// Acrescenta um valor com nome (a chave no cofre, por exemplo).
    pub fn acrescentar_nomeado(&mut self, nome: &str, valor: &str) -> bool {
        if !self.acrescentar(valor) {
            return false;
        }
        let v = valor.trim();
        self.nomes
            .insert((v.len(), hash(v.as_bytes())), nome.to_string());
        true
    }

    /// Junta os segredos de `outro` (o cofre, por exemplo).
    pub fn juntar(&mut self, outro: &Segredos) {
        self.hashes.extend(outro.hashes.iter().copied());
        self.tamanhos.extend(outro.tamanhos.iter().copied());
        self.inicios.extend(outro.inicios.iter().copied());
        for (k, v) in &outro.nomes {
            self.nomes.insert(*k, v.clone());
        }
        for (n, r) in &outro.filtro {
            self.filtro.entry(*n).or_default().extend(r);
        }
    }

    /// Os nomes dos segredos que aparecem em `texto` (só os que têm nome).
    pub fn nomes_em(&self, texto: &str) -> BTreeSet<String> {
        let b = texto.as_bytes();
        let mut v = BTreeSet::new();
        if self.nomes.is_empty() {
            return v;
        }
        for &n in &self.tamanhos {
            for (_, h) in self.achados(b, n) {
                if let Some(nome) = self.nomes.get(&(n, h)) {
                    v.insert(nome.clone());
                }
            }
        }
        v
    }

    /// `hex` (64 dígitos) é o SHA-256 de algum segredo conhecido? Um relatório que publica o
    /// hash de uma chave curta deixa adivinhar a chave por força bruta (F65.8).
    pub fn e_hash_de_segredo(&self, hex: &str) -> bool {
        if hex.len() != 64 {
            return false;
        }
        let mut alvo = [0u8; 32];
        for (i, par) in hex.as_bytes().chunks(2).enumerate() {
            let Ok(t) = std::str::from_utf8(par) else {
                return false;
            };
            let Ok(b) = u8::from_str_radix(t, 16) else {
                return false;
            };
            alvo[i] = b;
        }
        self.hashes.iter().any(|(_, h)| *h == alvo)
    }

    pub fn len(&self) -> usize {
        self.hashes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.hashes.is_empty()
    }

    /// Algum trecho de `texto` é um dos segredos?
    pub fn contido_em(&self, texto: &str) -> bool {
        let b = texto.as_bytes();
        self.tamanhos
            .iter()
            .any(|&n| self.achados(b, n).next().is_some())
    }

    /// Onde (e com que hash) há um segredo de `n` bytes em `b`. O hash rolante anda um byte por
    /// vez, então o SHA-256 só é calculado onde o filtro bate (defeito 70).
    fn achados<'a>(
        &'a self,
        b: &'a [u8],
        n: usize,
    ) -> impl Iterator<Item = (usize, [u8; 32])> + 'a {
        let filtro = self.filtro.get(&n).filter(|_| n <= b.len());
        let sai = BASE.wrapping_pow(n as u32);
        let mut r = filtro.map_or(0, |_| rolante(&b[..n]));
        let ate = filtro.map_or(0, |_| b.len() - n + 1);
        (0..ate).filter_map(move |i| {
            if i > 0 {
                r = r
                    .wrapping_mul(BASE)
                    .wrapping_add(u32::from(b[i + n - 1]))
                    .wrapping_sub(sai.wrapping_mul(u32::from(b[i - 1])));
            }
            if !filtro?.contains(&resumo(r)) {
                return None;
            }
            let h = hash(&b[i..i + n]);
            self.hashes.contains(&(n, h)).then_some((i, h))
        })
    }
}

impl std::fmt::Debug for Segredos {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Só a quantidade: os 3 primeiros bytes ficam na memória, mas não saem no Debug.
        f.debug_struct("Segredos")
            .field("quantidade", &self.hashes.len())
            .finish()
    }
}

impl Segredos {
    /// Primeira posição de `texto` em que pode começar um segredo que ainda não acabou
    /// (o resto viria no próximo pedaço). Só em limite de caractere.
    pub fn comeco_possivel(&self, texto: &str) -> Option<usize> {
        let b = texto.as_bytes();
        let pode_comecar = |n: usize, i: usize| {
            let resto = &b[i..];
            let k = resto.len().min(3);
            self.inicios
                .iter()
                .any(|(t, ini)| *t == n && ini[..k] == resto[..k])
        };
        self.tamanhos
            .iter()
            .filter_map(|&n| {
                // Antes disso o segredo caberia inteiro: quem acha é `trechos`.
                (b.len().saturating_sub(n.saturating_sub(1))..b.len())
                    .find(|&i| texto.is_char_boundary(i) && pode_comecar(n, i))
            })
            .min()
    }

    /// Onde os segredos aparecem em `texto` (início, fim), só em limites de caractere. Os
    /// trechos podem se sobrepor: quem troca o texto precisa uni-los.
    pub fn trechos(&self, texto: &str) -> Vec<(usize, usize)> {
        let b = texto.as_bytes();
        let mut r = Vec::new();
        // Do maior para o menor: um segredo que contém outro vence.
        for &n in self.tamanhos.iter().rev() {
            // Filtro rolante do #545; toda posição conta, porque dois segredos podem se
            // sobrepor (F72, #541).
            for (i, _) in self.achados(b, n) {
                if texto.is_char_boundary(i) && texto.is_char_boundary(i + n) {
                    r.push((i, i + n));
                }
            }
        }
        r
    }
}

/// Multiplicador ímpar do hash rolante polinomial.
const BASE: u32 = 0x0100_0193;

fn rolante(b: &[u8]) -> u32 {
    b.iter()
        .fold(0, |r, &x| r.wrapping_mul(BASE).wrapping_add(u32::from(x)))
}

fn resumo(r: u32) -> u16 {
    (r >> 16) as u16
}

fn hash(b: &[u8]) -> [u8; 32] {
    Sha256::digest(b).into()
}

static CHAVES_API: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    [
        r"sk-ant-[A-Za-z0-9_\-]{20,}",                // Anthropic
        r"sk-(?:proj-|svcacct-)?[A-Za-z0-9_\-]{20,}", // OpenAI
        r"gh[pousr]_[A-Za-z0-9]{36,}",                // GitHub
        r"github_pat_[A-Za-z0-9_]{22,}",              // GitHub (fino)
        r"\b(?:AKIA|ASIA)[0-9A-Z]{16}\b",             // AWS
        r"xox[abposr]-[A-Za-z0-9\-]{10,}",            // Slack
        r"\b[rs]k_live_[A-Za-z0-9]{16,}",             // Stripe
        r"AIza[A-Za-z0-9_\-]{35}",                    // Google
        r"-----BEGIN (?:RSA |EC |OPENSSH )?PRIVATE KEY-----",
        r"\bops_eyJ[A-Za-z0-9_\-+/=]{20,}", // 1Password (conta de serviço)
        r"\bA3-[A-Z0-9]{6}-(?:[A-Z0-9]{11}|[A-Z0-9]{6}-[A-Z0-9]{5})(?:-[A-Z0-9]{5}){3}\b", // 1Password (Secret Key)
        r"(?i)otpauth://[a-z]+/\S*[?&]secret=[a-z2-7]{8,}", // semente de código de 6 dígitos
        r"(?i)otpauth-migration://offline\?data=\S{8,}",    // a mesma, exportada
    ]
    .iter()
    .map(|p| Regex::new(p).expect("padrão de chave"))
    .collect()
});
/// URL com usuário e senha (`https://ana:s3nha@host`, `postgres://u:p@db/x`): a senha sai junto
/// com a URL (rodada 2 na GhostCLI, B13). Conta como chave de API, bloqueada por padrão.
static URL_COM_SENHA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b[a-z][a-z0-9+.\-]*://[^\s/?#@:]+:[^\s/?#@]+@[^\s/?#@]+").unwrap()
});
static EMAIL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[A-Za-z0-9._%+\-]+@[A-Za-z0-9.\-]+\.[A-Za-z]{2,}").unwrap());
static CPF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b\d{3}\.?\d{3}\.?\d{3}-?\d{2}\b").unwrap());
static CNPJ: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b\d{2}\.?\d{3}\.?\d{3}/?\d{4}-?\d{2}\b").unwrap());
/// O formato de 31/07/2026, com letras. É outra busca para não engolir o começo de um CNPJ
/// numérico: em "identificado-11.222..." ela casaria até o "11".
static CNPJ_COM_LETRAS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b[0-9A-Z]{2}\.?[0-9A-Z]{3}\.?[0-9A-Z]{3}/?[0-9A-Z]{4}-?[0-9]{2}\b").unwrap()
});

fn cnpjs(texto: &str) -> impl Iterator<Item = regex::Match<'_>> {
    let com_letras = CNPJ_COM_LETRAS
        .find_iter(texto)
        .filter(|m| m.as_str().contains(|c: char| c.is_ascii_alphabetic()));
    CNPJ.find_iter(texto)
        .chain(com_letras)
        .filter(|m| validate_cnpj(m.as_str()))
}

static CARTAO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(?:\d[ \-]?){12,18}\d\b").unwrap());
static TELEFONE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:\+55[\s\-]?)?\(?\b[1-9]{2}\)?[\s\-]?9?\d{4}[\s\-]?\d{4}\b").unwrap()
});
static IBAN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b[A-Z]{2}\d{2}(?:[ ]?[A-Z0-9]{4}){3,7}(?:[ ]?[A-Z0-9]{1,4})?\b").unwrap()
});

fn iban_ok(s: &str) -> bool {
    let c: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    if !(15..=34).contains(&c.len()) {
        return false;
    }
    let (ini, resto) = c.split_at(4);
    let mut r: u32 = 0;
    for ch in resto.chars().chain(ini.chars()) {
        let v = match ch.to_digit(36) {
            Some(v) => v,
            None => return false,
        };
        r = if v < 10 {
            (r * 10 + v) % 97
        } else {
            (r * 100 + v) % 97
        };
    }
    r == 1
}

/// Palavra que anuncia uma senha. O valor vem depois de um separador (`:`, `=`, "é", "is").
static SENHA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?i)\b(senhas?|passwords?|passwd|pwd|passphrase|contrase(?:ñ|n)a|pin|segredo|secret|token)\b[^\n:=]{0,40}?(?:[:=]|\s(?:é|eh|is|era|será|vai ser|=)\s)\s*["'`]?([^\s"'`,;]+)"#,
    )
    .expect("padrão de senha")
});

/// Palavras que vêm depois de "senha é" ou "senha:" sem serem a senha: "a senha é forte", e as
/// de código em comentário de PR ("o token: const X"). É lista fechada de propósito: uma palavra
/// comum fora dela continua escondida, porque pode ser a senha.
const NAO_SENHA: &[&str] = &[
    "forte",
    "fraca",
    "segura",
    "secreta",
    "nova",
    "novo",
    "antiga",
    "antigo",
    "errada",
    "errado",
    "certa",
    "certo",
    "obrigatória",
    "obrigatoria",
    "necessária",
    "necessaria",
    "pessoal",
    "temporária",
    "a",
    "o",
    "um",
    "uma",
    "rápida",
    "rápido",
    "rapida",
    "rapido",
    "lenta",
    "lento",
    "curta",
    "curto",
    "longa",
    "longo",
    "válida",
    "válido",
    "valida",
    "valido",
    "inválida",
    "inválido",
    "invalida",
    "invalido",
    "vazia",
    "vazio",
    "igual",
    "diferente",
    "correta",
    "correto",
    "incorreta",
    "incorreto",
    "opcional",
    "temporário",
    "const",
    "static",
    "async",
    "await",
    "match",
    "struct",
    "enum",
    "impl",
    "self",
    "none",
    "some",
    "null",
    "true",
    "false",
    "string",
    "option",
    "result",
    "bool",
    "usize",
    "vec",
];

/// Trechos de `texto` que são senhas anunciadas. `rigoroso` só aceita valores com cara de
/// senha (dígito, símbolo ou maiúscula no meio) quando o separador é uma palavra ("é"):
/// é o modo do egress, onde um falso positivo vira um pedido de aprovação. Sem `rigoroso`
/// (a memória), qualquer valor de 4 ou mais caracteres conta: guardar a mais custa pouco,
/// guardar a senha custa muito.
pub fn senhas(texto: &str, rigoroso: bool) -> Vec<std::ops::Range<usize>> {
    SENHA
        .captures_iter(texto)
        .filter_map(|c| {
            let todo = c.get(0)?;
            let palavra = c.get(1)?.as_str().to_lowercase();
            let v = c.get(2)?;
            // "token=" e "pin=" aparecem demais em URL legítima para pedir aprovação.
            if rigoroso && matches!(palavra.as_str(), "token" | "pin") {
                return None;
            }
            let valor = v.as_str().trim_end_matches(['.', ')', ']', '!', '?']);
            if valor.chars().count() < 4 || NAO_SENHA.contains(&valor.to_lowercase().as_str()) {
                return None;
            }
            let separador_forte = texto[todo.start()..v.start()].contains([':', '=']);
            let cara_de_senha = valor
                .chars()
                .any(|ch| ch.is_ascii_digit() || ch.is_ascii_punctuation())
                || valor.chars().skip(1).any(char::is_uppercase);
            if rigoroso && !separador_forte && !cara_de_senha {
                return None;
            }
            Some(v.start()..v.start() + valor.len())
        })
        .collect()
}

/// `texto` com chaves de API, segredos conhecidos e senhas anunciadas trocados por
/// `[segredo removido]`, e os tipos que foram trocados. Para o que fica guardado na
/// máquina (memória): CPF, e-mail e afins não são trocados, porque lembrar deles é um
/// uso legítimo da memória.
pub fn mascarar(texto: &str, segredos: &Segredos) -> (String, BTreeSet<Tipo>) {
    const MARCA: &str = "[segredo removido]";
    let mut trechos: Vec<(std::ops::Range<usize>, Tipo)> = Vec::new();
    for r in CHAVES_API.iter() {
        trechos.extend(r.find_iter(texto).map(|m| (m.range(), Tipo::ChaveApi)));
    }
    trechos.extend(senhas(texto, false).into_iter().map(|r| (r, Tipo::Senha)));
    trechos.extend(
        segredos
            .trechos(texto)
            .into_iter()
            .map(|(i, f)| (i..f, Tipo::Segredo)),
    );
    if trechos.is_empty() {
        return (texto.to_string(), BTreeSet::new());
    }
    trechos.sort_by_key(|(r, _)| (r.start, std::cmp::Reverse(r.end)));
    let mut saida = String::with_capacity(texto.len());
    let mut tipos = BTreeSet::new();
    let mut fim = 0;
    for (r, t) in trechos {
        tipos.insert(t);
        if r.start < fim {
            // Sobreposto ao anterior: estende o que já foi trocado.
            fim = fim.max(r.end);
            continue;
        }
        saida.push_str(&texto[fim..r.start]);
        saida.push_str(MARCA);
        fim = r.end;
    }
    saida.push_str(&texto[fim..]);
    (saida, tipos)
}

/// Os valores que parecem chave ou senha à vista numa página, sem repetir. Palavra comum depois
/// de "Senha:" ("Esqueci minha senha") não conta.
pub fn segredos_de_tela(texto: &str) -> BTreeSet<&str> {
    CHAVES_API
        .iter()
        .flat_map(|r| r.find_iter(texto))
        .chain(URL_COM_SENHA.find_iter(texto))
        .map(|m| m.as_str())
        .chain(
            senhas(texto, true)
                .into_iter()
                .map(|r| &texto[r])
                .filter(|s| {
                    s.chars()
                        .any(|c| c.is_ascii_digit() || c.is_ascii_punctuation())
                }),
        )
        .collect()
}

fn digitos(s: &str) -> String {
    s.chars().filter(char::is_ascii_digit).collect()
}

/// O que um texto contém.
pub fn tipos_no_texto(texto: &str, segredos: &Segredos) -> BTreeSet<Tipo> {
    let mut t = BTreeSet::new();
    if segredos.contido_em(texto) {
        t.insert(Tipo::Segredo);
    }
    if CHAVES_API.iter().any(|r| r.is_match(texto)) || URL_COM_SENHA.is_match(texto) {
        t.insert(Tipo::ChaveApi);
    }
    if EMAIL.is_match(texto) {
        t.insert(Tipo::Email);
    }
    if CPF.find_iter(texto).any(|m| validate_cpf(m.as_str())) {
        t.insert(Tipo::Cpf);
    }
    if cnpjs(texto).next().is_some() {
        t.insert(Tipo::Cnpj);
    }
    if CARTAO.find_iter(texto).any(|m| {
        let d = digitos(m.as_str());
        // CPF e CNPJ sem pontuação têm 11 e 14 dígitos e às vezes passam no Luhn.
        (13..=19).contains(&d.len()) && luhn_check(&d) && !(d.len() == 14 && validate_cnpj(&d))
    }) {
        t.insert(Tipo::Cartao);
    }
    if TELEFONE.find_iter(texto).any(|m| {
        let d = digitos(m.as_str());
        let d = d.strip_prefix("55").filter(|r| r.len() >= 10).unwrap_or(&d);
        (10..=11).contains(&d.len()) && !validate_cpf(d)
    }) {
        t.insert(Tipo::Telefone);
    }
    if IBAN.find_iter(texto).any(|m| iban_ok(m.as_str())) {
        t.insert(Tipo::Iban);
    }
    if !senhas(texto, true).is_empty() {
        t.insert(Tipo::Senha);
    }
    t
}

/// Onde cada achado está no texto: `(tipo, início, fim)` em bytes, sempre em limites de
/// caractere. Mesmas regras de [`tipos_no_texto`]. Usado pela máscara (35.7), que precisa
/// trocar o trecho; o resultado tem o texto puro implícito, então nunca vai para log.
pub fn trechos_no_texto(texto: &str, segredos: &Segredos) -> Vec<(Tipo, usize, usize)> {
    let mut t = Vec::new();
    for (i, f) in segredos.trechos(texto) {
        t.push((Tipo::Segredo, i, f));
    }
    for r in CHAVES_API.iter() {
        t.extend(
            r.find_iter(texto)
                .map(|m| (Tipo::ChaveApi, m.start(), m.end())),
        );
    }
    t.extend(
        EMAIL
            .find_iter(texto)
            .map(|m| (Tipo::Email, m.start(), m.end())),
    );
    t.extend(
        CPF.find_iter(texto)
            .filter(|m| validate_cpf(m.as_str()))
            .map(|m| (Tipo::Cpf, m.start(), m.end())),
    );
    t.extend(cnpjs(texto).map(|m| (Tipo::Cnpj, m.start(), m.end())));
    t.extend(
        CARTAO
            .find_iter(texto)
            .filter(|m| {
                let d = digitos(m.as_str());
                (13..=19).contains(&d.len())
                    && luhn_check(&d)
                    && !(d.len() == 14 && validate_cnpj(&d))
            })
            .map(|m| (Tipo::Cartao, m.start(), m.end())),
    );
    t.extend(
        TELEFONE
            .find_iter(texto)
            .filter(|m| {
                let d = digitos(m.as_str());
                let d = d.strip_prefix("55").filter(|r| r.len() >= 10).unwrap_or(&d);
                (10..=11).contains(&d.len()) && !validate_cpf(d)
            })
            .map(|m| (Tipo::Telefone, m.start(), m.end())),
    );
    t.extend(
        IBAN.find_iter(texto)
            .filter(|m| iban_ok(m.as_str()))
            .map(|m| (Tipo::Iban, m.start(), m.end())),
    );
    t
}

/// Varre os argumentos. `campos` limita aos campos de primeiro nível com esses nomes
/// (vazio = tudo). As chaves dos objetos também são varridas.
pub fn varrer(argumentos: &Value, campos: &[String], segredos: &Segredos) -> Vec<Achado> {
    let mut achados = BTreeSet::new();
    match argumentos {
        Value::Object(m) if !campos.is_empty() => {
            for (k, v) in m.iter().filter(|(k, _)| campos.iter().any(|c| c == *k)) {
                andar(v, &format!("$.{k}"), segredos, &mut achados);
            }
        }
        v => andar(v, "$", segredos, &mut achados),
    }
    achados.into_iter().collect()
}

fn andar(v: &Value, caminho: &str, segredos: &Segredos, saida: &mut BTreeSet<Achado>) {
    match v {
        Value::String(s) => {
            for tipo in tipos_no_texto(s, segredos) {
                saida.insert(Achado {
                    tipo,
                    caminho: caminho.to_string(),
                });
            }
        }
        Value::Number(n) => {
            // Cartão ou CPF mandado como número.
            for tipo in tipos_no_texto(&n.to_string(), segredos) {
                saida.insert(Achado {
                    tipo,
                    caminho: caminho.to_string(),
                });
            }
        }
        Value::Array(l) => {
            for (i, x) in l.iter().enumerate() {
                andar(x, &format!("{caminho}[{i}]"), segredos, saida);
            }
        }
        Value::Object(m) => {
            for (k, x) in m {
                let c = format!("{caminho}.{k}");
                for tipo in tipos_no_texto(k, segredos) {
                    saida.insert(Achado {
                        tipo,
                        caminho: c.clone(),
                    });
                }
                andar(x, &c, segredos, saida);
            }
        }
        _ => {}
    }
}

/// Hosts das URLs que aparecem nos argumentos (para `permitir_dominios`).
pub fn hosts(argumentos: &Value) -> Vec<String> {
    static URL: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\bhttps?://([A-Za-z0-9.\-]+)").unwrap());
    let mut v = Vec::new();
    fn juntar(x: &Value, v: &mut Vec<String>) {
        match x {
            Value::String(s) => {
                for c in URL.captures_iter(s) {
                    v.push(c[1].to_ascii_lowercase());
                }
            }
            Value::Array(l) => l.iter().for_each(|y| juntar(y, v)),
            Value::Object(m) => m.values().for_each(|y| juntar(y, v)),
            _ => {}
        }
    }
    juntar(argumentos, &mut v);
    v.sort();
    v.dedup();
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn tipos(s: &str) -> Vec<&'static str> {
        tipos_no_texto(s, &Segredos::novo())
            .into_iter()
            .map(Tipo::nome)
            .collect()
    }

    /// Defeito 70: o hash rolante só poupa SHA-256; o que é achado, e onde, não muda.
    #[test]
    fn chaves_do_1password_e_sementes_de_codigo() {
        let casos = [
            (format!("ops_{}{}", "eyJ", "a1B2".repeat(8)), true),
            (
                ["A3", "ASWWYB", "798JRYLJVD4", "23DC2", "86TVM", "H43EB"].join("-"),
                true,
            ),
            (
                ["A3", "ASWWYB", "798JRY", "LJVD4", "23DC2", "86TVM", "H43EB"].join("-"),
                true,
            ),
            (
                format!(
                    "otpauth://totp/Banco:ana?{}=JBSWY3DPEHPK3PXP&issuer=Banco",
                    "secret"
                ),
                true,
            ),
            (
                format!("otpauth-migration://offline?{}=CjEKCkhlbGxv", "data"),
                true,
            ),
            ("papel A3-297X420 e folha A3-PAISAGEM".into(), false),
            ("prefixo ops_ sozinho".into(), false),
            ("otpauth://totp/Banco:ana?issuer=Banco".into(), false),
        ];
        for (texto, eh) in casos {
            let tipos = tipos_no_texto(&texto, &Segredos::novo());
            assert_eq!(tipos.contains(&Tipo::ChaveApi), eh, "{texto}");
        }
    }

    #[test]
    fn o_filtro_acha_o_mesmo_que_a_comparacao_direta() {
        let segredos = ["segredo-um", "segredo-dois", "çedilha-ção", "aaaaaaaa"];
        let mut s = Segredos::novo();
        s.acrescentar_nomeado("UM", segredos[0]);
        let mut outro = Segredos::novo();
        segredos[1..].iter().for_each(|v| {
            outro.acrescentar(v);
        });
        s.juntar(&outro);
        for texto in [
            "segredo-um no começo e no fim segredo-dois",
            "aaaaaaaaaaaaaaaaa",
            "xçedilha-çãox segredo-u segredo-tres",
            "curto",
            "",
        ] {
            let mut esperado = Vec::new();
            let mut tamanhos: Vec<_> = segredos.iter().map(|v| v.len()).collect();
            tamanhos.sort_unstable_by(|a, b| b.cmp(a));
            tamanhos.dedup();
            for n in tamanhos {
                let mut i = 0;
                while i + n <= texto.len() {
                    let igual = texto.get(i..i + n).is_some_and(|t| segredos.contains(&t));
                    if igual {
                        esperado.push((i, i + n));
                    }
                    // Toda posição: dois segredos podem se sobrepor (F72, #541).
                    i += 1;
                }
            }
            assert_eq!(s.trechos(texto), esperado, "{texto}");
            assert_eq!(s.contido_em(texto), !esperado.is_empty(), "{texto}");
            assert_eq!(
                s.nomes_em(texto).contains("UM"),
                texto.contains("segredo-um")
            );
        }
    }

    #[test]
    fn url_com_usuario_e_senha_e_credencial() {
        for u in [
            "veja http://user:senha@exemplo.com/",
            "https://ana:s3nh4!@api.exemplo.com.br/v1?x=1",
            "postgres://app:segredo@db.interno:5432/prod",
            "git clone https://x-access-token:abc123@github.com/o/r.git",
        ] {
            assert!(tipos(u).contains(&"chave_api"), "{u}");
        }
        for u in [
            "https://exemplo.com/a:b@c",
            "https://ana@exemplo.com/",
            "mailto:ana@exemplo.com",
            "git@github.com:o/r.git",
            "https://exemplo.com/?q=a:b",
        ] {
            assert!(!tipos(u).contains(&"chave_api"), "{u}");
        }
    }

    #[test]
    fn cpf_valido_e_invalido() {
        assert_eq!(tipos("cpf 529.982.247-25"), ["cpf"]);
        assert_eq!(tipos("cpf 52998224725"), ["cpf"]);
        assert!(tipos("cpf 529.982.247-26").is_empty());
        assert!(tipos("111.111.111-11").is_empty());
    }

    #[test]
    fn cnpj_valido_e_invalido() {
        assert_eq!(tipos("11.222.333/0001-81"), ["cnpj"]);
        assert!(tipos("11.222.333/0001-82").is_empty());
        // CNPJ com letras nas 12 primeiras posições, com e sem pontuação.
        assert_eq!(tipos("12.ABC.345/01DE-35"), ["cnpj"]);
        assert_eq!(tipos("12.abc.345/01de-35"), ["cnpj"]);
        assert_eq!(tipos("12ABC34501DE35"), ["cnpj"]);
        assert_eq!(tipos("12abc34501de35"), ["cnpj"]);
        // Dígito verificador errado.
        assert!(tipos("12.ABC.345/01DE-36").is_empty());
        assert!(tipos("código 12ABC34501DE36").is_empty());
        // O numérico colado numa palavra continua achado.
        assert_eq!(tipos("identificado-11.222.333/0001-81"), ["cnpj"]);
    }

    #[test]
    fn cartao_com_luhn() {
        assert_eq!(tipos("cartão 4111 1111 1111 1111"), ["cartao"]);
        assert_eq!(tipos("4111-1111-1111-1111"), ["cartao"]);
        assert!(tipos("pedido 4111 1111 1111 1112").is_empty());
    }

    #[test]
    fn chaves_de_api_por_formato() {
        assert_eq!(
            tipos("use sk-ant-api03-abcdefghijklmnopqrstuvwxyz012345"),
            ["chave_api"]
        );
        assert_eq!(
            tipos("OPENAI=sk-proj-abcdefghijklmnopqrstuvwx"),
            ["chave_api"]
        );
        assert_eq!(
            tipos("ghp_abcdefghijklmnopqrstuvwxyz0123456789"),
            ["chave_api"]
        );
        assert_eq!(tipos("AKIAIOSFODNN7EXAMPLE"), ["chave_api"]);
        assert_eq!(tipos("xoxb-123456789012-abcdefghij"), ["chave_api"]);
        assert_eq!(tipos("sk_live_abcdefghijklmnop1234"), ["chave_api"]);
        // Parecido, mas não é chave.
        assert!(tipos("a tarefa sk-1 está pronta").is_empty());
        assert!(tipos("ghp_curto").is_empty());
    }

    #[test]
    fn email_telefone_iban() {
        assert_eq!(tipos("fale com ana@exemplo.com.br"), ["email"]);
        assert_eq!(tipos("ligue (11) 98765-4321"), ["telefone"]);
        assert_eq!(tipos("+55 21 3456-7890"), ["telefone"]);
        assert_eq!(tipos("IBAN GB82 WEST 1234 5698 7654 32"), ["iban"]);
        assert!(tipos("IBAN GB82 WEST 1234 5698 7654 33").is_empty());
        assert!(tipos("são 12 maçãs e 3 peras").is_empty());
    }

    #[test]
    fn senha_anunciada() {
        assert_eq!(tipos("a senha do wifi é Casa@2024"), ["senha"]);
        assert_eq!(tipos("login: ana, password=hunter2x"), ["senha"]);
        assert_eq!(tipos("Senha: girassol"), ["senha"]);
        // Sem cara de senha e sem dois-pontos: no egress não conta.
        assert!(tipos("minha senha do banco é girassol").is_empty());
        assert!(tipos("a senha é forte").is_empty());
        assert!(tipos("troque a senha amanhã").is_empty());
        assert!(tipos("https://x.com/a?token=abc123def").is_empty());
    }

    #[test]
    fn mascarar_tira_senha_chave_e_segredo() {
        let mut s = Segredos::novo();
        s.acrescentar("valor-do-cofre-77");
        let (t, ti) = mascarar(
            "senha do wifi: Casa@2024. Banco: minha senha é girassol. \
             chave sk-ant-api03-abcdefghijklmnopqrstuvwxyz e valor-do-cofre-77; CPF 529.982.247-25",
            &s,
        );
        assert!(!t.contains("Casa@2024"), "{t}");
        assert!(!t.contains("girassol"), "{t}");
        assert!(!t.contains("sk-ant"), "{t}");
        assert!(!t.contains("valor-do-cofre"), "{t}");
        assert!(t.contains("senha do wifi: [segredo removido]"), "{t}");
        assert!(t.contains("529.982.247-25"), "{t}");
        assert_eq!(
            ti.into_iter().collect::<Vec<_>>(),
            [Tipo::Segredo, Tipo::ChaveApi, Tipo::Senha]
        );
        let (t, ti) = mascarar("a senha é forte e o pin é novo", &s);
        assert_eq!(t, "a senha é forte e o pin é novo");
        assert!(ti.is_empty());
        // Comentário de PR: adjetivo e palavra de código não são senha; o resto continua sendo.
        let codigo = "o teste de senha é rápido; no token: const LIMITE, senha: String.";
        assert_eq!(mascarar(codigo, &s).0, codigo);
        assert!(!mascarar("senha: girassol", &s).0.contains("girassol"));
    }

    #[test]
    fn segredo_conhecido_so_por_hash() {
        let mut s = Segredos::novo();
        assert!(!s.acrescentar("curto"));
        assert!(s.acrescentar("minha-chave-secreta-123"));
        let v = json!({"texto": "olá, a chave é minha-chave-secreta-123, guarde", "n": 1});
        let a = varrer(&v, &[], &s);
        assert_eq!(
            a,
            [Achado {
                tipo: Tipo::Segredo,
                caminho: "$.texto".into()
            }]
        );
        assert!(varrer(&json!({"texto": "minha-chave-secreta-12"}), &[], &s).is_empty());
    }

    #[test]
    fn caminhos_e_campos() {
        let v = json!({
            "destino": "#geral",
            "texto": "cpf 529.982.247-25",
            "anexos": [{"nome": "ok"}, {"nome": "4111111111111111"}],
        });
        let todos = varrer(&v, &[], &Segredos::novo());
        let c: Vec<_> = todos
            .iter()
            .map(|a| (a.tipo.nome(), a.caminho.as_str()))
            .collect();
        assert_eq!(c, [("cpf", "$.texto"), ("cartao", "$.anexos[1].nome")]);
        let so_texto = varrer(&v, &["texto".into()], &Segredos::novo());
        assert_eq!(so_texto.len(), 1);
    }

    #[test]
    fn hosts_das_urls() {
        let v = json!({"url": "https://API.exemplo.com/x", "l": ["http://a.b/c"]});
        assert_eq!(hosts(&v), ["a.b", "api.exemplo.com"]);
    }

    #[test]
    fn achado_nao_carrega_o_texto() {
        let v = json!({"t": "sk-ant-api03-abcdefghijklmnopqrstuvwxyz012345"});
        let j = serde_json::to_string(&varrer(&v, &[], &Segredos::novo())).unwrap();
        assert!(!j.contains("abcdefghij"), "{j}");
    }

    #[test]
    fn nomes_dos_segredos_achados() {
        let mut s = Segredos::novo();
        s.acrescentar_nomeado("GITHUB_TOKEN", "ghp_valor_bem_comprido_123");
        s.acrescentar("sem-nome-mas-longo");
        let mut t = Segredos::novo();
        t.juntar(&s);
        assert_eq!(
            t.nomes_em("mandei ghp_valor_bem_comprido_123 e sem-nome-mas-longo")
                .into_iter()
                .collect::<Vec<_>>(),
            ["GITHUB_TOKEN"]
        );
        assert!(t.nomes_em("nada aqui").is_empty());
        assert!(!s.acrescentar_nomeado("CURTO", "abc"));
    }
}
