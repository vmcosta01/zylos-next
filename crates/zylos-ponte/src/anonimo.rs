//! Quais colunas têm dado pessoal, e a troca por fictícios para a cópia de teste (F73.6).
//!
//! O fictício sai só da semente e do valor, nunca de pedaços do original. O mesmo valor vira
//! sempre o mesmo fictício, em qualquer tabela, para as junções continuarem funcionando.

use std::collections::BTreeMap;
use std::ops::Bound;
use std::sync::LazyLock;

use chrono::{Days, NaiveDate};
use regex::Regex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;
use zylos_bancos_locais::Valor;
use zylos_egress::pessoal::{validate_cnpj, validate_cpf, Categoria};

/// Pedaços do nome da coluna, sem acento e em minúsculas. A primeira que servir vale.
const PALAVRAS: &[(&str, Categoria)] = &[
    ("cpf", Categoria::Documento),
    ("cnpj", Categoria::Documento),
    ("rg", Categoria::Documento),
    ("cnh", Categoria::Documento),
    ("documento", Categoria::Documento),
    ("doc", Categoria::Documento),
    ("pis", Categoria::Documento),
    ("cns", Categoria::Documento),
    ("fone", Categoria::Telefone),
    ("tel", Categoria::Telefone),
    ("celular", Categoria::Telefone),
    ("whatsapp", Categoria::Telefone),
    ("email", Categoria::Email),
    ("mail", Categoria::Email),
    ("nasc", Categoria::Nascimento),
    ("nascimento", Categoria::Nascimento),
    ("endereco", Categoria::Endereco),
    ("end", Categoria::Endereco),
    ("rua", Categoria::Endereco),
    ("logradouro", Categoria::Endereco),
    ("bairro", Categoria::Endereco),
    ("cep", Categoria::Endereco),
    ("complemento", Categoria::Endereco),
    ("diagnostico", Categoria::Saude),
    ("cid", Categoria::Saude),
    ("anamnese", Categoria::Saude),
    ("prontuario", Categoria::Saude),
    ("laudo", Categoria::Saude),
    ("alergia", Categoria::Saude),
    ("nome", Categoria::Nome),
    ("nm", Categoria::Nome),
    ("razao", Categoria::Nome),
    ("fantasia", Categoria::Nome),
    ("cliente", Categoria::Nome),
    ("paciente", Categoria::Nome),
    ("mae", Categoria::Nome),
    ("pai", Categoria::Nome),
    ("responsavel", Categoria::Nome),
    ("contato", Categoria::Nome),
    ("obs", Categoria::Outro),
    ("observacao", Categoria::Outro),
    ("historico", Categoria::Outro),
];

const PRENOMES: &[&str] = &[
    "Ana", "Bruno", "Carla", "Diego", "Elisa", "Fabio", "Gisele", "Hugo", "Irene", "Joao",
    "Karina", "Lucas", "Marina", "Nilo", "Olga", "Pedro", "Quiteria", "Rafael", "Sonia", "Tiago",
    "Ursula", "Vitor", "Wanda", "Xavier", "Yara", "Zeca", "Alberto", "Beatriz", "Caio", "Daniela",
    "Eduardo", "Fernanda", "Gustavo", "Helena", "Igor", "Juliana", "Kleber", "Larissa", "Mario",
    "Natalia",
];

const SOBRENOMES: &[&str] = &[
    "Almeida",
    "Barbosa",
    "Cardoso",
    "Dias",
    "Esteves",
    "Ferreira",
    "Gomes",
    "Henrique",
    "Ibrahim",
    "Junqueira",
    "Klein",
    "Lopes",
    "Mendes",
    "Nogueira",
    "Oliveira",
    "Pinto",
    "Queiroz",
    "Ribeiro",
    "Santos",
    "Teixeira",
    "Uchoa",
    "Vasques",
    "Werneck",
    "Xavier",
    "Yunes",
    "Zanetti",
    "Abreu",
    "Bittencourt",
    "Cunha",
    "Duarte",
    "Eiras",
    "Farias",
    "Guerra",
    "Horta",
    "Iacovino",
    "Jardim",
    "Krause",
    "Lima",
    "Moraes",
    "Nascimento",
];

/// Os formatos que se reconhecem sem saber de que coluna vieram.
static FORMATOS: LazyLock<Vec<(Categoria, Regex)>> = LazyLock::new(|| {
    [
        (
            Categoria::Email,
            r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}",
        ),
        (
            Categoria::Documento,
            r"\b\d{2}\.?\d{3}\.?\d{3}/?\d{4}-?\d{2}\b",
        ),
        // CNPJ com letras (31/07/2026), à parte para não engolir o começo de um numérico.
        (
            Categoria::Documento,
            r"(?i)\b[0-9A-Z]{2}\.?[0-9A-Z]{3}\.?[0-9A-Z]{3}/?[0-9A-Z]{4}-?[0-9]{2}\b",
        ),
        (Categoria::Documento, r"\b\d{3}\.?\d{3}\.?\d{3}-?\d{2}\b"),
        (
            Categoria::Telefone,
            r"(?:\([1-9]\d\)|\b[1-9]\d)[ -]?9?\d{4}[ -]?\d{4}\b",
        ),
    ]
    .into_iter()
    .filter_map(|(c, r)| Some((c, Regex::new(r).ok()?)))
    .collect()
});

/// O achado é mesmo o que o formato promete? Documento tem dígito para conferir.
fn confere(c: Categoria, t: &str) -> bool {
    c != Categoria::Documento || validate_cpf(t) || validate_cnpj(t)
}

fn sem_acento(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        c => c,
    }
}

/// `NomeDoCliente2` e `NOME_DO_CLIENTE` viram `nome do cliente`.
fn palavras(coluna: &str) -> Vec<String> {
    let mut texto = String::new();
    let mut minuscula = false;
    for c in coluna.chars() {
        if c.is_uppercase() && minuscula {
            texto.push(' ');
        }
        minuscula = c.is_lowercase();
        if c.is_alphabetic() {
            texto.extend(c.to_lowercase().map(sem_acento));
        } else {
            texto.push(' ');
        }
    }
    texto.split_whitespace().map(String::from).collect()
}

/// A categoria de uma coluna, pelo nome ou pela maioria da amostra. Na dúvida, marca.
pub fn categoria(coluna: &str, amostra: &[Valor]) -> Option<Categoria> {
    let palavras = palavras(coluna);
    let textos: Vec<String> = amostra
        .iter()
        .map(Valor::texto)
        .filter(|t| !t.trim().is_empty())
        .collect();
    let curto = |t: &String| t.len() <= 9 && t.bytes().all(|b| b.is_ascii_digit());
    // `cliente_id` cheio de números é ligação entre tabelas, não a pessoa.
    if palavras
        .last()
        .is_some_and(|p| ["id", "cod", "codigo"].contains(&p.as_str()))
        && !textos.is_empty()
        && textos.iter().all(curto)
    {
        return None;
    }
    let pelo_nome = PALAVRAS.iter().find(|(chave, _)| {
        palavras.iter().any(|p| {
            // Colunas antigas grudam tudo (`DTNASCIMENTO`, `CPFCLI`); chave curta demais
            // apareceria em qualquer palavra.
            p == chave
                || (chave.len() >= 4 && p.contains(chave))
                || (chave.len() == 3 && ["cpf", "cnh"].contains(chave) && p.starts_with(chave))
        })
    });
    if let Some((_, c)) = pelo_nome {
        return Some(*c);
    }
    let maioria = |serve: &dyn Fn(&str) -> bool| {
        textos.iter().filter(|t| serve(t.trim())).count() * 2 > textos.len()
    };
    for (c, formato) in FORMATOS.iter() {
        let inteiro = |t: &str| {
            formato
                .find(t)
                .is_some_and(|m| m.len() == t.len() && confere(*c, t))
        };
        if maioria(&inteiro) {
            return Some(*c);
        }
    }
    maioria(&parece_nome).then_some(Categoria::Nome)
}

/// Duas a seis palavras só de letras, com inicial maiúscula.
fn parece_nome(t: &str) -> bool {
    let palavras: Vec<&str> = t.split_whitespace().collect();
    (2..=6).contains(&palavras.len())
        && palavras.iter().all(|p| {
            ["de", "da", "do", "das", "dos", "e"].contains(p)
                || (p.starts_with(char::is_uppercase) && p.chars().all(char::is_alphabetic))
        })
}

/// A troca nos dois sentidos. Contém os valores de verdade: só mora no cofre.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pseudonimos {
    /// Valor em minúsculas → fictício.
    ida: BTreeMap<String, String>,
    /// Fictício → valor. Datas ficam de fora: a fictícia pode ser igual a uma de verdade.
    volta: BTreeMap<String, String>,
    semente: String,
}

impl Pseudonimos {
    pub fn novo() -> Self {
        Self {
            ida: BTreeMap::new(),
            volta: BTreeMap::new(),
            semente: format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple()),
        }
    }

    /// O fictício do valor. A categoria só decide a forma de um valor ainda não visto.
    pub fn trocar(&mut self, c: Categoria, v: &str) -> String {
        let limpo = v.trim();
        if limpo.is_empty() {
            return v.to_string();
        }
        let chave = limpo.to_lowercase();
        if let Some(f) = self.ida.get(&chave) {
            return f.clone();
        }
        let mut volta_unica = true;
        let mut tentativa = 0u32;
        let ficticio = loop {
            let mut h = Sha256::new();
            h.update(format!(
                "{}\0{}\0{tentativa}\0{chave}",
                self.semente,
                c.nome()
            ));
            let h: [u8; 32] = h.finalize().into();
            if c == Categoria::Nascimento {
                if let Some(data) = deslocar(limpo, &h) {
                    volta_unica = false;
                    break data;
                }
            }
            let f = ficticio(c, limpo, &h, tentativa);
            if !self.volta.contains_key(&f) && !self.ida.contains_key(&f.to_lowercase()) {
                break f;
            }
            tentativa += 1;
        };
        if volta_unica {
            self.volta.insert(ficticio.clone(), limpo.to_string());
        }
        self.ida.insert(chave, ficticio.clone());
        ficticio
    }

    /// Devolve os valores de verdade a um texto com fictícios.
    pub fn desfazer(&self, texto: &str) -> String {
        trocar_palavras(texto, &self.volta, |c| Some(c).into_iter(), 1)
    }

    /// Limpa um texto livre: valores já conhecidos e formatos de documento, e-mail e telefone.
    pub fn sensiveis(&mut self, texto: &str) -> String {
        // Valor curto ("sim", "12") está em qualquer texto e não identifica ninguém.
        let mut saida = trocar_palavras(texto, &self.ida, char::to_lowercase, 4);
        for (c, formato) in FORMATOS.iter() {
            let mut nova = String::with_capacity(saida.len());
            let mut fim = 0;
            for m in formato.find_iter(&saida) {
                let achado = m.as_str();
                if self.volta.contains_key(achado) || !confere(*c, achado) {
                    continue;
                }
                nova.push_str(&saida[fim..m.start()]);
                nova.push_str(&self.trocar(*c, achado));
                fim = m.end();
            }
            nova.push_str(&saida[fim..]);
            saida = nova;
        }
        saida
    }
}

impl Default for Pseudonimos {
    fn default() -> Self {
        Self::novo()
    }
}

/// Troca cada chave de `mapa` que aparece como palavra inteira, a mais comprida primeiro, numa
/// passada só: o que entrou não é trocado de novo. `dobrar` iguala o texto às chaves.
fn trocar_palavras<I: Iterator<Item = char>>(
    texto: &str,
    mapa: &BTreeMap<String, String>,
    dobrar: impl Fn(char) -> I,
    minimo: usize,
) -> String {
    let mut dobrado = String::with_capacity(texto.len());
    // De onde, no texto original, veio cada byte do dobrado.
    let mut origem = Vec::with_capacity(texto.len() + 1);
    for (i, c) in texto.char_indices() {
        for d in dobrar(c) {
            dobrado.push(d);
            origem.resize(dobrado.len(), i);
        }
    }
    origem.push(texto.len());
    let mut saida = String::with_capacity(texto.len());
    let (mut copiado, mut livre, mut em_palavra) = (0, 0, false);
    for (i, c) in dobrado.char_indices() {
        let comeco = !em_palavra || !c.is_alphanumeric();
        em_palavra = c.is_alphanumeric();
        if i < livre || !comeco {
            continue;
        }
        if let Some((chave, novo)) = maior_prefixo(&dobrado[i..], mapa, minimo) {
            livre = i + chave.len();
            saida.push_str(&texto[copiado..origem[i]]);
            saida.push_str(novo);
            copiado = origem[livre];
        }
    }
    saida.push_str(&texto[copiado..]);
    saida
}

/// A maior chave que começa `texto` e acaba num limite de palavra. No mapa ordenado, todo
/// prefixo de `texto` vem antes dele: anda para trás encurtando o que ainda pode servir.
fn maior_prefixo<'a>(
    texto: &str,
    mapa: &'a BTreeMap<String, String>,
    minimo: usize,
) -> Option<(&'a String, &'a String)> {
    let mut teto = Bound::Included(texto);
    loop {
        let (chave, novo) = mapa.range::<str, _>((Bound::Unbounded, teto)).next_back()?;
        let limite = teto_de(teto);
        let comum: usize = chave
            .chars()
            .zip(limite.chars())
            .take_while(|(a, b)| a == b)
            .map(|(a, _)| a.len_utf8())
            .sum();
        if comum == chave.len() {
            let seguinte = texto[comum..].chars().next();
            let acaba = !seguinte.is_some_and(char::is_alphanumeric)
                || !chave.ends_with(char::is_alphanumeric);
            if acaba && chave.chars().count() >= minimo {
                return Some((chave, novo));
            }
            teto = Bound::Excluded(&texto[..comum]);
        } else if comum == 0 {
            return None;
        } else {
            teto = Bound::Included(&texto[..comum]);
        }
    }
}

fn teto_de(b: Bound<&str>) -> &str {
    match b {
        Bound::Included(t) | Bound::Excluded(t) => t,
        Bound::Unbounded => "",
    }
}

fn ficticio(c: Categoria, original: &str, h: &[u8; 32], tentativa: u32) -> String {
    let n = u32::from_le_bytes([h[0], h[1], h[2], h[3]]);
    match c {
        Categoria::Nome => {
            let prenome = PRENOMES[usize::from(h[4]) % PRENOMES.len()];
            let sobrenome = SOBRENOMES[usize::from(h[5]) % SOBRENOMES.len()];
            // São só 1.600 pares: depois o número separa os homônimos.
            match tentativa {
                0 => format!("{prenome} {sobrenome}"),
                _ => format!("{prenome} {sobrenome} {}", n % 1_000_000),
            }
        }
        Categoria::Documento => documento(original, h),
        // DDD 00 e domínio `.invalid` não existem: um disparo por engano não chega a ninguém.
        Categoria::Telefone => format!("(00) 9{:04}-{:04}", n / 10_000 % 10_000, n % 10_000),
        Categoria::Email => format!("pessoa{n}@exemplo.invalid"),
        Categoria::Endereco => format!("Rua Exemplo, {n}"),
        Categoria::Nascimento | Categoria::Saude | Categoria::Outro => {
            format!("[texto removido {n}]")
        }
    }
}

/// Mesma pontuação e tamanho; se por acaso der um CPF ou CNPJ que existe, estraga o dígito.
fn documento(original: &str, h: &[u8; 32]) -> String {
    let mut sorteio = h.iter().cycle();
    let mut novo: Vec<char> = original
        .chars()
        .map(|c| match sorteio.next() {
            Some(s) if c.is_ascii_digit() => char::from(b'0' + s % 10),
            // Nunca a mesma letra do original: senão o sorteio às vezes deixava pedaços do
            // CNPJ verdadeiro no texto (o teste viu "ABC" sobrar).
            Some(s) if c.is_ascii_alphabetic() => {
                let o = c.to_ascii_uppercase() as u8 - b'A';
                let k = s % 25;
                char::from(b'A' + if k >= o { k + 1 } else { k })
            }
            Some(s) if c.is_alphabetic() => char::from(b'A' + s % 26),
            _ => c,
        })
        .collect();
    let texto: String = novo.iter().collect();
    if validate_cpf(&texto) || validate_cnpj(&texto) {
        if let Some(d) = novo.iter_mut().rev().find(|c| c.is_ascii_digit()) {
            *d = if *d == '0' { '1' } else { '0' };
        }
    }
    novo.into_iter().collect()
}

/// A data de 1 a 700 dias depois, no mesmo formato e com a mesma hora.
fn deslocar(t: &str, h: &[u8; 32]) -> Option<String> {
    let dias = 1 + u64::from(u16::from_le_bytes([h[0], h[1]])) % 700;
    ["%Y-%m-%d", "%d/%m/%Y", "%Y%m%d"].iter().find_map(|f| {
        let (data, resto) = NaiveDate::parse_and_remainder(t, f).ok()?;
        let resto_e_hora = resto.is_empty() || resto.starts_with(['T', ' ']);
        let nova = data.checked_add_days(Days::new(dias))?;
        resto_e_hora.then(|| format!("{}{resto}", nova.format(f)))
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn textos(t: &[&str]) -> Vec<Valor> {
        t.iter().map(|t| Valor::Texto(t.to_string())).collect()
    }

    #[test]
    fn categoria_pelo_nome_ou_pela_amostra() {
        for (coluna, amostra, esperada) in [
            ("NomeCliente", &[][..], Some(Categoria::Nome)),
            ("DTNASCIMENTO", &[], Some(Categoria::Nascimento)),
            ("CPFCLI", &[], Some(Categoria::Documento)),
            ("Endereço", &[], Some(Categoria::Endereco)),
            ("TELEFONE2", &[], Some(Categoria::Telefone)),
            ("cliente_id", &["1", "22"], None),
            ("cliente_id", &["Ana Souza"], Some(Categoria::Nome)),
            ("vendas", &["10", "20"], None),
            (
                "x",
                &["MARIA DA SILVA", "João de Souza", ""],
                Some(Categoria::Nome),
            ),
            ("x", &["a@b.com.br", "c@d.com"], Some(Categoria::Email)),
            (
                "x",
                &["52998224725", "529.982.247-25"],
                Some(Categoria::Documento),
            ),
            (
                "x",
                &["11987654321", "2733334444"],
                Some(Categoria::Telefone),
            ),
            ("x", &["(27) 99888-7766"], Some(Categoria::Telefone)),
            ("situacao", &["ABERTO", "FECHADO"], None),
        ] {
            assert_eq!(
                categoria(coluna, &textos(amostra)),
                esperada,
                "{coluna} {amostra:?}"
            );
        }
    }

    #[test]
    fn troca_estavel_unica_e_sem_pedaco_do_original() {
        let mut p = Pseudonimos::novo();
        let ana = p.trocar(Categoria::Nome, "Zelinda Quixote");
        assert_eq!(ana, p.trocar(Categoria::Nome, " ZELINDA QUIXOTE "));
        assert!(!ana.contains("Zelinda") && !ana.contains("Quixote"));
        let nomes: std::collections::BTreeSet<_> = (0..3000)
            .map(|i| p.trocar(Categoria::Nome, &format!("Pessoa {i}")))
            .collect();
        assert_eq!(nomes.len(), 3000);
        for cpf in ["529.982.247-25", "52998224725"] {
            let f = p.trocar(Categoria::Documento, cpf);
            assert!(!validate_cpf(&f) && f.len() == cpf.len(), "{f}");
        }
        assert_eq!(p.trocar(Categoria::Nome, ""), "");
        for (data, formato) in [
            ("1990-05-10T08:00:00", 19),
            ("10/05/1990", 10),
            ("19900510", 8),
        ] {
            let f = p.trocar(Categoria::Nascimento, data);
            assert!(f != data && f.len() == formato, "{f}");
        }
        assert!(p
            .trocar(Categoria::Nascimento, "maio de 90")
            .starts_with("[texto"));
        // O mapa vai e volta do cofre.
        let json = serde_json::to_string(&p).unwrap();
        let mut outro: Pseudonimos = serde_json::from_str(&json).unwrap();
        assert_eq!(outro.trocar(Categoria::Nome, "zelinda quixote"), ana);
    }

    #[test]
    fn texto_livre_perde_o_que_identifica_e_volta() {
        let mut p = Pseudonimos::novo();
        let ana = p.trocar(Categoria::Nome, "Ana");
        let souza = p.trocar(Categoria::Nome, "Ana Souza");
        let inteiro = p.trocar(Categoria::Nome, "Ana Souza Lima");
        let livre = "ANA SOUZA LIMA e Ana Souza. Mariana e Ana Souzas; CPF 529.982.247-25, fone (27) 99888-7766, x@y.com";
        let limpo = p.sensiveis(livre);
        assert!(
            limpo.starts_with(&format!("{inteiro} e {souza}. Mariana e ")),
            "{limpo}"
        );
        assert!(!limpo.contains(&ana), "três letras não bastam: {limpo}");
        // O valor inteiro: um pedaço curto pode sair por acaso no número fictício.
        for resto in ["529.982.247-25", "99888-7766", "x@y.com"] {
            assert!(!limpo.contains(resto), "{limpo}");
        }
        assert_eq!(
            p.sensiveis(&limpo),
            limpo,
            "o fictício não é trocado de novo"
        );
        assert_eq!(p.desfazer(&limpo).to_lowercase(), livre.to_lowercase());
    }

    #[test]
    fn cnpj_com_letras_no_texto_livre_e_trocado() {
        let mut p = Pseudonimos::novo();
        let livre = "ré CNPJ 12.ABC.345/01DE-35";
        let limpo = p.sensiveis(livre);
        assert!(!limpo.contains("ABC"), "{limpo}");
        assert_eq!(p.desfazer(&limpo), livre);
        assert_eq!(p.sensiveis("lote 12ABC34501DE36"), "lote 12ABC34501DE36");
    }

    #[test]
    fn letra_que_muda_de_tamanho_em_minuscula_nao_desloca() {
        let mut p = Pseudonimos::novo();
        let f = p.trocar(Categoria::Nome, "João Água");
        assert_eq!(p.sensiveis("İİ joÃO ÁGUA!"), format!("İİ {f}!"));
    }
}
