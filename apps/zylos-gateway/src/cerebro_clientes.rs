//! De qual cliente um texto fala: pelo nome dele ou por um número que já se sabe que é dele
//! (F89.15). Tudo é comparado nesta máquina.
//!
//! O processo, o CPF, o CNPJ e o e-mail vêm das páginas do cliente; as partes de um processo, do
//! que o zylos já leu no PJe. O dado que está na página do cliente mas é de outra pessoa (o réu, a
//! testemunha), ou que está na página de dois clientes, não escolhe ninguém: vira dúvida.

use std::collections::{BTreeSet, HashMap};

use zylos_cerebro::busca::Achado;
use zylos_cerebro::cabecalho::Tipo;
use zylos_cerebro::cofre::{dobrar, Pagina};
use zylos_egress::pessoal::{validate_cnpj, validate_cpf};
use zylos_juridico_ferramentas::ficha::numeros_em;

use crate::busca_conversas;

/// Quantas linhas acima se procura de quem é um CPF que está sozinho na linha.
const LINHAS_ACIMA: usize = 4;

/// O que pode estar entre o nome e o número sem mudar de quem ele é.
const ROTULOS: &[&str] = &[
    "a",
    "cadastrais",
    "cadastro",
    "cnpj",
    "contato",
    "cpf",
    "cpfmf",
    "dados",
    "do",
    "e",
    "email",
    "inscrita",
    "inscrito",
    "mail",
    "mf",
    "n",
    "no",
    "numero",
    "nº",
    "o",
    "portador",
    "portadora",
    "sob",
];
/// Depois de uma destas, o número já pode ser de outra pessoa.
const OUTRA_PESSOA: &[&str] = &[
    "advogada",
    "advogado",
    "autor",
    "autora",
    "banco",
    "companheira",
    "companheiro",
    "contra",
    "contraria",
    "contrario",
    "devedor",
    "devedora",
    "embargada",
    "embargado",
    "empregada",
    "empregado",
    "esposa",
    "ex",
    "executada",
    "executado",
    "fiador",
    "fiadora",
    "filha",
    "filho",
    "irma",
    "irmao",
    "locador",
    "locadora",
    "locataria",
    "locatario",
    "mae",
    "marido",
    "pai",
    "perita",
    "perito",
    "re",
    "reclamada",
    "reclamado",
    "representante",
    "requerida",
    "requerido",
    "reu",
    "socia",
    "socio",
    "sogra",
    "sogro",
    "testemunha",
    "vendedor",
    "vendedora",
    "vizinha",
    "vizinho",
    "vs",
    "x",
];
const TIPO_DE_EMPRESA: &[&str] = &["eireli", "epp", "limitada", "ltda", "me", "sa"];
/// O processo citado numa frase com uma destas é de outra causa.
const PRECEDENTE: &[&str] = &[
    "jurisprudencia",
    "julgado",
    "julgados",
    "paradigma",
    "precedente",
    "precedentes",
];

fn palavras(texto: &str) -> Vec<String> {
    dobrar(texto)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Sinal {
    Processo(String),
    /// CPF ou CNPJ.
    Documento(String),
    Email(String),
}

/// Os números e e-mails de `texto`, e onde cada um começa. Dígito verificador errado não conta.
fn sinais(texto: &str) -> Vec<(usize, Sinal)> {
    let mut achados = Vec::new();
    let do_numero = |c: char| c.is_ascii_digit() || matches!(c, '.' | '-' | '/');
    for (i, pedaco) in pedacos(texto, do_numero) {
        let digitos: String = pedaco.chars().filter(char::is_ascii_digit).collect();
        let sinal = match digitos.len() {
            20 if !numeros_em(&digitos).is_empty() => Sinal::Processo(digitos),
            14 if validate_cnpj(&digitos) => Sinal::Documento(digitos),
            11 if validate_cpf(&digitos) => Sinal::Documento(digitos),
            _ => continue,
        };
        achados.push((i, sinal));
    }
    let do_email = |c: char| c.is_alphanumeric() || matches!(c, '.' | '-' | '_' | '+' | '%' | '@');
    for (i, pedaco) in pedacos(texto, do_email) {
        let certo = pedaco.split_once('@').is_some_and(|(nome, casa)| {
            !nome.is_empty() && casa.contains('.') && !casa.contains('@')
        });
        if certo {
            achados.push((i, Sinal::Email(pedaco.to_lowercase())));
        }
    }
    achados
}

/// Os pedaços seguidos de letras aceitas por `serve`, sem a pontuação das pontas.
fn pedacos(texto: &str, serve: impl Fn(char) -> bool) -> Vec<(usize, &str)> {
    let mut achados = Vec::new();
    let mut inicio = 0;
    for parte in texto.split_inclusive(|c| !serve(c)) {
        let sem_antes = parte.trim_start_matches(|c: char| !c.is_alphanumeric());
        let pedaco = sem_antes.trim_end_matches(|c: char| !c.is_alphanumeric());
        if !pedaco.is_empty() {
            achados.push((inicio + parte.len() - sem_antes.len(), pedaco));
        }
        inicio += parte.len();
    }
    achados
}

fn citado_como_precedente(texto: &str, onde: usize) -> bool {
    let antes = &texto[..onde];
    let frase = [". ", ".\n", "\n\n", ";"]
        .iter()
        .filter_map(|fim| antes.rfind(fim).map(|i| i + fim.len()))
        .max()
        .unwrap_or(0);
    palavras(&antes[frase..])
        .iter()
        .any(|p| PRECEDENTE.contains(&p.as_str()))
}

/// Se o CPF, o CNPJ ou o e-mail que começa em `onde` é do cliente: vem logo depois do nome dele ou
/// da palavra "cliente", sem outra pessoa no meio. Não achar não quer dizer que é de outro.
fn e_do_cliente(texto: &str, onde: usize, nome: &[String], ficha: bool) -> bool {
    let mut linhas = texto[..onde].rsplit('\n');
    let desta = linhas.next().unwrap_or_default();
    let desta = desta.rsplit(';').next().unwrap_or_default();
    let acima = linhas.filter(|l| !l.trim().is_empty()).take(LINHAS_ACIMA);
    std::iter::once(desta)
        .chain(acima)
        .find(|l| !so_rotulos(l))
        .is_some_and(|l| termina_no_cliente(l, nome, ficha))
}

fn so_rotulos(linha: &str) -> bool {
    linha
        .split_whitespace()
        .filter(|p| !p.contains('@') && !p.contains(|c: char| c.is_ascii_digit()))
        .flat_map(palavras)
        .all(|p| ROTULOS.contains(&p.as_str()))
}

/// `ficha`: na página do próprio cliente cabe texto corrido entre o nome e o número.
fn termina_no_cliente(linha: &str, nome: &[String], ficha: bool) -> bool {
    // Cada palavra, se começa com maiúscula e se vem depois de pontuação.
    let mut lidas: Vec<(String, bool, bool)> = Vec::new();
    let mut separada = true;
    for parte in linha.split_inclusive(|c: char| !c.is_alphanumeric()) {
        let palavra = parte.trim_end_matches(|c: char| !c.is_alphanumeric());
        if !palavra.is_empty() {
            let maiuscula = palavra.starts_with(char::is_uppercase);
            lidas.push((dobrar(palavra), maiuscula, separada));
            separada = false;
        }
        separada |= parte.ends_with(|c: char| !c.is_alphanumeric() && !c.is_whitespace());
    }
    let casa = |i: usize| {
        let fim = i + nome.len();
        fim <= lidas.len() && lidas[i..fim].iter().zip(nome).all(|(l, n)| l.0 == *n)
    };
    let Some((mut fim, pelo_nome)) = (0..lidas.len()).rev().find_map(|i| {
        // "Rui Silva" não é a cliente "Silva".
        let sobrenome = nome.len() == 1 && i > 0 && lidas[i - 1].1 && !lidas[i].2;
        if casa(i) && !sobrenome {
            return Some((i + nome.len(), true));
        }
        (lidas[i].0 == "cliente").then_some((i + 1, false))
    }) else {
        return false;
    };
    // O resto do nome: a pasta é "Beatriz Moura" e a página diz "Beatriz Moura da Costa".
    if pelo_nome && nome.len() > 1 {
        let liga = |p: &str| matches!(p, "da" | "das" | "de" | "do" | "dos");
        while lidas
            .get(fim)
            .is_some_and(|(p, maiuscula, separada)| !separada && (*maiuscula || liga(p)))
        {
            fim += 1;
        }
    }
    lidas[fim..].iter().all(|(p, maiuscula, _)| {
        let p = p.as_str();
        let neutra = ROTULOS.contains(&p) || TIPO_DE_EMPRESA.contains(&p);
        neutra || ficha && !*maiuscula && !OUTRA_PESSOA.contains(&p)
    })
}

/// De quem é um número, pelas páginas em que ele está.
#[derive(Default)]
struct Donos {
    certos: BTreeSet<String>,
    /// Está na página destes, mas não se sabe se é deles.
    talvez: BTreeSet<String>,
    /// Está numa nota geral que não fala de cliente, como o e-mail do escritório.
    de_todos: bool,
}

/// As partes de um processo que o zylos já leu, pelo número de 20 dígitos.
pub(crate) type PartesDoProcesso = dyn Fn(&str) -> Vec<String> + Send + Sync;

/// Os clientes do caderno, para reconhecer de quem um texto fala.
pub(crate) struct Clientes {
    nomes: Vec<(String, Vec<String>)>,
    /// Como cada um aparece num processo: o nome e os apelidos.
    partes: HashMap<String, String>,
    donos: HashMap<Sinal, Donos>,
    lidos: Option<Box<PartesDoProcesso>>,
}

#[derive(Debug, PartialEq)]
pub(crate) enum DeQuem<'a> {
    Ninguem,
    Um(&'a str),
    /// O texto cita os dois, pelo nome ou por um número deles.
    Varios(BTreeSet<&'a str>),
    /// Um número do texto está nas páginas destes, mas pode ser de outra pessoa.
    Talvez(BTreeSet<&'a str>),
}

impl Clientes {
    pub(crate) fn novo(nomes: Vec<String>) -> Self {
        let mut nomes: Vec<_> = nomes
            .into_iter()
            .map(|n| (n.clone(), palavras(&n)))
            .filter(|(_, p)| !p.is_empty())
            .collect();
        // "Silva Souza" antes de "Silva": o nome mais comprido que casa é o citado.
        nomes.sort_by_key(|(_, p)| std::cmp::Reverse(p.len()));
        Self {
            nomes,
            partes: HashMap::new(),
            donos: HashMap::new(),
            lidos: None,
        }
    }

    /// Com os números que as páginas do caderno trazem.
    pub(crate) fn das_paginas(paginas: &[Pagina], lidos: Option<Box<PartesDoProcesso>>) -> Self {
        let nomes: BTreeSet<String> = paginas.iter().filter_map(|p| p.cliente.clone()).collect();
        let mut c = Self::novo(nomes.into_iter().collect());
        c.lidos = lidos;
        for p in paginas {
            c.aprender(p);
        }
        c
    }

    fn aprender(&mut self, p: &Pagina) {
        let texto = format!("{}\n{}\n{}", p.titulo, p.apelidos.join("\n"), p.corpo);
        let Some(cliente) = &p.cliente else {
            if self.citados(&texto).is_empty() {
                for (_, s) in sinais(&texto) {
                    if !matches!(s, Sinal::Processo(_)) {
                        self.donos.entry(s).or_default().de_todos = true;
                    }
                }
            }
            return;
        };
        self.partes.insert(dobrar(cliente), cliente.clone());
        if p.tipo == Tipo::Cliente {
            for nome in p.apelidos.iter().chain([&p.titulo]) {
                self.partes.insert(dobrar(nome), cliente.clone());
            }
        }
        let nome = palavras(cliente);
        // Na ficha do cliente, o número sem nome nenhum antes é dele.
        let texto = match p.tipo {
            Tipo::Cliente => format!("{cliente}\n{}\n{}", p.apelidos.join("\n"), p.corpo),
            _ => texto,
        };
        for (onde, s) in sinais(&texto) {
            let dele = match s {
                Sinal::Processo(_) if citado_como_precedente(&texto, onde) => continue,
                Sinal::Processo(_) => true,
                _ => e_do_cliente(&texto, onde, &nome, p.tipo == Tipo::Cliente),
            };
            let donos = self.donos.entry(s).or_default();
            let lista = match dele {
                true => &mut donos.certos,
                false => &mut donos.talvez,
            };
            lista.insert(cliente.clone());
        }
    }

    /// Tudo o que aponta para `cliente`: os nomes, os apelidos e os números das páginas dele. O
    /// número que talvez seja de outra pessoa também vem.
    pub(crate) fn jeitos_de_citar(&self, cliente: &str) -> Vec<String> {
        let nomes = self.partes.iter().filter(|(_, c)| *c == cliente);
        let donos = self.donos.iter().filter(|(_, d)| {
            !d.de_todos && (d.certos.contains(cliente) || d.talvez.contains(cliente))
        });
        let numeros = donos.map(|(s, _)| match s {
            Sinal::Processo(n) | Sinal::Documento(n) | Sinal::Email(n) => n.clone(),
        });
        nomes.map(|(n, _)| n.clone()).chain(numeros).collect()
    }

    fn citados(&self, texto: &str) -> BTreeSet<&str> {
        let texto = palavras(texto);
        let mut citados = BTreeSet::new();
        let mut i = 0;
        while i < texto.len() {
            match self.nomes.iter().find(|(_, p)| texto[i..].starts_with(p)) {
                Some((nome, p)) => {
                    citados.insert(nome.as_str());
                    i += p.len();
                }
                None => i += 1,
            }
        }
        citados
    }

    pub(crate) fn de_quem(&self, texto: &str) -> DeQuem<'_> {
        let mut certos = self.citados(texto);
        let mut talvez = BTreeSet::new();
        for (onde, s) in sinais(texto) {
            let processo = matches!(s, Sinal::Processo(_));
            if processo && citado_como_precedente(texto, onde) {
                continue;
            }
            match self.donos.get(&s) {
                Some(d) if d.de_todos && d.certos.is_empty() => {}
                Some(d) => {
                    let todos: BTreeSet<&str> =
                        d.certos.union(&d.talvez).map(String::as_str).collect();
                    let um_so = todos.len() == 1 && !d.certos.is_empty() && !d.de_todos;
                    if um_so { &mut certos } else { &mut talvez }.extend(todos);
                }
                None => {
                    if let (Sinal::Processo(numero), Some(lidos)) = (&s, &self.lidos) {
                        let partes = lidos(numero);
                        let deles: BTreeSet<&str> = partes
                            .iter()
                            .filter_map(|p| self.partes.get(&dobrar(p)).map(String::as_str))
                            .collect();
                        if deles.len() == 1 {
                            &mut certos
                        } else {
                            &mut talvez
                        }
                        .extend(deles);
                    }
                }
            }
        }
        match certos.len() {
            0 if talvez.is_empty() => DeQuem::Ninguem,
            0 => DeQuem::Talvez(talvez),
            1 => certos.first().map_or(DeQuem::Ninguem, |c| DeQuem::Um(c)),
            _ => DeQuem::Varios(certos),
        }
    }

    /// Se um achado pode aparecer para `cliente`.
    pub(crate) fn cabe(&self, a: &Achado, cliente: Option<&str>) -> bool {
        self.so_fala_de(&format!("{} . {}", a.titulo, a.trecho), cliente)
    }

    fn so_fala_de(&self, texto: &str, cliente: Option<&str>) -> bool {
        match self.de_quem(texto) {
            DeQuem::Ninguem => true,
            DeQuem::Um(c) => Some(c) == cliente,
            DeQuem::Varios(_) => false,
            // De dois ou mais, como o e-mail de quem assina as petições: não diz de quem é.
            DeQuem::Talvez(c) => c.len() > 1 || c.first().copied() == cliente,
        }
    }

    /// Uma conversa fala do cliente que a troca cita, mesmo que o trecho não diga o nome: ela sai
    /// inteira. O que a pessoa disse depois já pode ser outro assunto, e aí só essa parte sai.
    pub(crate) fn conversa_cabe(
        &self,
        a: &mut busca_conversas::Achado,
        cliente: Option<&str>,
    ) -> bool {
        let troca = a.troca.get_or_insert_default();
        let em_volta = [&troca.pergunta, &troca.resposta].into_iter().flatten();
        let cabe = [&a.titulo, &a.texto]
            .into_iter()
            .chain(em_volta.map(|f| &f.texto))
            .all(|t| self.so_fala_de(t, cliente));
        if cabe {
            troca
                .seguinte
                .take_if(|f| !self.so_fala_de(&f.texto, cliente));
        }
        cabe
    }

    /// O cliente pedido, com o nome como está no caderno; sem pedido, o que a pergunta cita.
    pub(crate) fn escolher(
        &self,
        pedido: Option<&str>,
        pergunta: &str,
    ) -> Result<Option<String>, String> {
        if let Some(p) = pedido.map(str::trim).filter(|p| !p.is_empty()) {
            let conhecido = self.nomes.iter().find(|(n, _)| dobrar(n) == dobrar(p));
            return Ok(Some(conhecido.map_or(p, |(n, _)| n).to_string()));
        }
        let lista = |c: BTreeSet<&str>| c.into_iter().collect::<Vec<_>>().join(", ");
        match self.de_quem(pergunta) {
            DeQuem::Ninguem => Ok(None),
            DeQuem::Um(c) => Ok(Some(c.to_string())),
            DeQuem::Varios(c) => Err(format!(
                "a pergunta cita mais de um cliente ({}); busque um de cada vez",
                lista(c)
            )),
            DeQuem::Talvez(c) => Err(format!(
                "o número ou e-mail da pergunta está nas páginas de {}, mas pode ser de outra \
                 pessoa; diga em qual cliente buscar",
                lista(c)
            )),
        }
    }
}

#[cfg(test)]
mod testes;
