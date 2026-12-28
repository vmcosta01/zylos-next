//! F89.12: a caixa de entrada do "anota isso".
//!
//! O recado é gravado antes de o zylos olhar para ele. Depois vai para a página que ele cita, ou
//! para os "Recados" do cliente que ele cita. Sem um lugar certo, fica na caixa com a dúvida: o
//! zylos não adivinha.

use std::ops::Range;

use chrono::{DateTime, Local};
use rusqlite::{params, OptionalExtension as _, Transaction};
use uuid::Uuid;

use super::{achar_id, dobrar, Arquivo, Autor, Cerebro, Nova, Pagina};
use crate::cabecalho::Tipo;
use crate::corpo::{ANOTACOES, FATOS};
use crate::esquecer::Nomes;
use crate::Erro;

/// A página de cada cliente que recebe o recado que cita só o cliente.
const RECADOS: &str = "Recados";
const MAX_CHAVE: usize = 100;
const MAX_TEXTO: usize = 20_000;
const MAX_OPCOES: usize = 6;
/// Palavra menor que isto no título não sugere página.
const MIN_PALAVRA: usize = 4;

#[derive(Debug, Clone)]
pub struct Recado {
    /// Quem manda escolhe. Mandar de novo com a mesma chave não anota duas vezes.
    pub chave: String,
    pub texto: String,
    /// Onde a pessoa mandou pôr, se disse fora do texto. Sem isto, o lugar sai do texto.
    pub onde: Option<String>,
    /// Quando a pessoa escreveu, que pode ser bem antes de chegar aqui.
    pub quando: DateTime<Local>,
    /// `chat`, `telegram`, `celular`...
    pub canal: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Duvida {
    /// Não cita cliente nem página.
    SemLugar,
    /// Cita mais de um lugar.
    Varios,
    /// "Alfa Norte", quando só existe "Alfa".
    NomeParecido,
}

/// Um lugar para o recado: uma página, ou os recados de um cliente.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Lugar {
    pub pagina: Option<String>,
    pub cliente: Option<String>,
    pub titulo: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct NaCaixa {
    pub chave: String,
    pub quando: String,
    pub canal: String,
    pub texto: String,
    pub duvida: Duvida,
    pub opcoes: Vec<Lugar>,
}

/// O que foi feito de um recado.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(tag = "estado", rename_all = "snake_case")]
pub enum Anotado {
    Guardado {
        lugar: Lugar,
    },
    NaCaixa {
        duvida: Duvida,
        opcoes: Vec<Lugar>,
    },
    /// A mesma chave já tinha chegado e sido resolvida.
    Repetido {
        pagina: Option<String>,
    },
}

/// Para onde a pessoa mandou um recado da caixa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Escolha {
    Pagina(String),
    Cliente(String),
    /// Uma nota nova, que não é de cliente nenhum.
    Nova,
    Descartar,
}

struct Linha {
    chave: String,
    quando: String,
    canal: String,
    texto: String,
    onde: Option<String>,
}

impl Linha {
    fn achar_lugar(&self, nomes: &[Nome]) -> Result<Lugar, (Duvida, Vec<Lugar>)> {
        achar_lugar(self.onde.as_deref().unwrap_or(&self.texto), nomes)
    }
}

impl Cerebro {
    /// Grava o recado e tenta pôr no lugar. Se a segunda parte falha, o recado já está na caixa, e
    /// a próxima abertura tenta de novo.
    pub fn anotar(&self, recado: &Recado) -> Result<Anotado, Erro> {
        let texto = recado.texto.trim();
        let chave = recado.chave.trim();
        if texto.is_empty() || texto.chars().count() > MAX_TEXTO {
            return Err(Erro::Invalido(format!(
                "o recado precisa ter de 1 a {MAX_TEXTO} letras"
            )));
        }
        if chave.is_empty() || chave.len() > MAX_CHAVE {
            return Err(Erro::Invalido(format!(
                "a chave precisa ter de 1 a {MAX_CHAVE} letras"
            )));
        }
        // Sem `operar`, que lê a pasta inteira antes: o recado não depende de ela estar boa.
        self.banco
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .execute(
                "INSERT OR IGNORE INTO caixa (chave, quando, canal, texto, onde) \
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    chave,
                    recado.quando.to_rfc3339(),
                    recado.canal,
                    texto,
                    recado.onde
                ],
            )?;
        self.operar(|tx, paginas| {
            let Some(linha) = na_caixa(tx, chave)? else {
                let pagina = tx
                    .query_row("SELECT pagina FROM caixa WHERE chave = ?1", [chave], |l| {
                        l.get(0)
                    })
                    .optional()?
                    .flatten();
                return Ok(Anotado::Repetido { pagina });
            };
            self.arrumar_recado(tx, paginas, &linha)
        })
    }

    /// Tenta de novo os recados que uma queda deixou no meio do caminho.
    pub(super) fn retomar_recados(&self) -> Result<(), Erro> {
        for linha in self.recados("novo")? {
            self.operar(|tx, paginas| match na_caixa(tx, &linha.chave)? {
                Some(linha) => self.arrumar_recado(tx, paginas, &linha).map(|_| ()),
                None => Ok(()),
            })?;
        }
        Ok(())
    }

    /// Os recados que esperam a pessoa, do mais antigo para o mais novo.
    pub fn caixa(&self) -> Result<Vec<NaCaixa>, Erro> {
        self.retomar_recados()?;
        let linhas = self.recados("duvida")?;
        self.operar(|_, paginas| {
            let nomes = nomes_dos_lugares(paginas);
            Ok(linhas
                .into_iter()
                .map(|l| {
                    // Um cliente criado depois pode ter resolvido a dúvida; quem confirma é a pessoa.
                    let (duvida, opcoes) = match l.achar_lugar(&nomes) {
                        Ok(lugar) => (Duvida::SemLugar, vec![lugar]),
                        Err(duvida) => duvida,
                    };
                    NaCaixa {
                        chave: l.chave,
                        quando: l.quando,
                        canal: l.canal,
                        texto: l.texto,
                        duvida,
                        opcoes,
                    }
                })
                .collect())
        })
    }

    /// A pessoa decidiu. Devolve a página que recebeu o recado.
    pub fn decidir_recado(&self, chave: &str, escolha: &Escolha) -> Result<Option<Pagina>, Erro> {
        self.operar(|tx, paginas| {
            let linha = na_caixa(tx, chave)?
                .ok_or_else(|| Erro::NaoExiste("recado: já saiu da caixa".into()))?;
            let pagina = match escolha {
                Escolha::Descartar => None,
                Escolha::Pagina(id) => {
                    let pagina = achar_id(paginas, id)?;
                    Some(self.por_na_pagina(tx, pagina, &linha)?)
                }
                Escolha::Cliente(cliente) => {
                    let cliente = paginas
                        .iter()
                        .filter_map(|a| a.pagina.cliente.as_deref())
                        .find(|c| dobrar(c) == dobrar(cliente))
                        .ok_or_else(|| Erro::NaoExiste(format!("cliente {cliente}")))?;
                    Some(self.por_nos_recados(tx, paginas, cliente, &linha)?)
                }
                Escolha::Nova => {
                    let titulo: String = linha
                        .texto
                        .split_whitespace()
                        .take(6)
                        .collect::<Vec<_>>()
                        .join(" ")
                        .chars()
                        .take(60)
                        .collect();
                    let nova = Nova {
                        autor: Autor::Pessoa,
                        tipo: Tipo::Nota,
                        cliente: None,
                        caderno: "",
                        titulo: &titulo,
                        corpo: &linha.texto,
                    };
                    Some(self.incluir(tx, Uuid::new_v4().to_string(), &nova)?)
                }
            };
            resolvido(tx, chave, pagina.as_ref().map(|p| p.id.as_str()))?;
            Ok(pagina)
        })
    }

    fn recados(&self, estado: &str) -> Result<Vec<Linha>, Erro> {
        let banco = self
            .banco
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut consulta = banco.prepare(
            "SELECT chave, quando, canal, texto, onde FROM caixa WHERE estado = ?1 ORDER BY quando, rowid",
        )?;
        let linhas = consulta.query_map([estado], ler_linha)?;
        Ok(linhas.collect::<Result<_, _>>()?)
    }

    fn arrumar_recado(
        &self,
        tx: &Transaction<'_>,
        paginas: &[Arquivo],
        linha: &Linha,
    ) -> Result<Anotado, Erro> {
        match linha.achar_lugar(&nomes_dos_lugares(paginas)) {
            Ok(lugar) => {
                let pagina = match &lugar.pagina {
                    Some(id) => self.por_na_pagina(tx, achar_id(paginas, id)?, linha)?,
                    None => self.por_nos_recados(
                        tx,
                        paginas,
                        lugar.cliente.as_deref().unwrap_or_default(),
                        linha,
                    )?,
                };
                resolvido(tx, &linha.chave, Some(&pagina.id))?;
                Ok(Anotado::Guardado {
                    lugar: Lugar {
                        pagina: Some(pagina.id),
                        ..lugar
                    },
                })
            }
            Err((duvida, opcoes)) => {
                tx.execute(
                    "UPDATE caixa SET estado = 'duvida' WHERE chave = ?1",
                    [&linha.chave],
                )?;
                Ok(Anotado::NaCaixa { duvida, opcoes })
            }
        }
    }

    fn por_nos_recados(
        &self,
        tx: &Transaction<'_>,
        paginas: &[Arquivo],
        cliente: &str,
        linha: &Linha,
    ) -> Result<Pagina, Erro> {
        let recados = paginas.iter().find(|a| {
            let p = &a.pagina;
            p.tipo == Tipo::Nota && p.titulo == RECADOS && p.cliente.as_deref() == Some(cliente)
        });
        if let Some(recados) = recados {
            return self.por_na_pagina(tx, recados, linha);
        }
        let nova = Nova {
            autor: Autor::Pessoa,
            tipo: Tipo::Nota,
            cliente: Some(cliente),
            caderno: "",
            titulo: RECADOS,
            corpo: &format!("{}\n", item(linha)),
        };
        self.incluir(tx, Uuid::new_v4().to_string(), &nova)
    }

    fn por_na_pagina(
        &self,
        tx: &Transaction<'_>,
        pagina: &Arquivo,
        linha: &Linha,
    ) -> Result<Pagina, Erro> {
        let (corpo, item) = (&pagina.pagina.corpo, item(linha));
        // Uma queda entre gravar o arquivo e confirmar no banco deixa o recado já escrito.
        if format!("\n{corpo}\n").contains(&format!("\n{item}\n")) {
            return Ok(pagina.pagina.clone());
        }
        self.trocar_corpo(tx, pagina, &com_item(corpo, &item), Autor::Pessoa)
    }
}

fn ler_linha(l: &rusqlite::Row<'_>) -> rusqlite::Result<Linha> {
    Ok(Linha {
        chave: l.get(0)?,
        quando: l.get(1)?,
        canal: l.get(2)?,
        texto: l.get(3)?,
        onde: l.get(4)?,
    })
}

fn na_caixa(tx: &Transaction<'_>, chave: &str) -> Result<Option<Linha>, Erro> {
    let linha = tx.query_row(
        "SELECT chave, quando, canal, texto, onde FROM caixa WHERE chave = ?1 AND estado <> 'resolvido'",
        [chave],
        ler_linha,
    );
    Ok(linha.optional()?)
}

/// A chave e o texto dos recados que esperam e citam um dos nomes.
pub(super) fn que_citam(
    tx: &Transaction<'_>,
    nomes: &Nomes,
) -> Result<Vec<(String, String)>, Erro> {
    let mut consulta =
        tx.prepare("SELECT chave, trim(texto || ' ' || coalesce(onde, '')) FROM caixa WHERE estado <> 'resolvido' ORDER BY rowid")?;
    let linhas = consulta.query_map([], |l| Ok((l.get(0)?, l.get(1)?)))?;
    let todos: Vec<(String, String)> = linhas.collect::<Result<_, _>>()?;
    Ok(todos.into_iter().filter(|(_, t)| nomes.cita(t)).collect())
}

pub(super) fn resolvido(
    tx: &Transaction<'_>,
    chave: &str,
    pagina: Option<&str>,
) -> Result<(), Erro> {
    tx.execute(
        "UPDATE caixa SET estado = 'resolvido', texto = '', onde = NULL, pagina = ?2 WHERE chave = ?1",
        params![chave, pagina],
    )?;
    Ok(())
}

/// `- 2026-12-26 14:03 · texto`, com as outras linhas dentro do mesmo item.
fn item(linha: &Linha) -> String {
    let quando = DateTime::parse_from_rfc3339(&linha.quando)
        .map(|q| q.format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_default();
    format!("- {quando} · {}", linha.texto.replace('\n', "\n  "))
}

/// O recado vai para o fim. Na página do zylos, nunca para dentro da lista de fatos.
fn com_item(corpo: &str, item: &str) -> String {
    let corpo = corpo.trim_end();
    let tem = |titulo: &str| corpo.lines().any(|l| l.trim_end() == titulo);
    if corpo.is_empty() {
        return format!("{item}\n");
    }
    if tem(FATOS) && !tem(ANOTACOES) {
        return format!("{corpo}\n\n{ANOTACOES}\n\n{item}\n");
    }
    let em_lista = corpo
        .lines()
        .next_back()
        .is_some_and(|l| l.starts_with("- ") || l.starts_with("  "));
    let espaco = if em_lista { "\n" } else { "\n\n" };
    format!("{corpo}{espaco}{item}\n")
}

/// Uma palavra do recado, e onde ela está.
struct Palavra {
    dobrada: String,
    maiuscula: bool,
    onde: Range<usize>,
}

fn palavras(texto: &str) -> Vec<Palavra> {
    let mut achadas = Vec::new();
    let mut inicio = None;
    let fim = std::iter::once((texto.len(), ' '));
    for (i, c) in texto.char_indices().chain(fim) {
        match (c.is_alphanumeric(), inicio) {
            (true, None) => inicio = Some(i),
            (false, Some(de)) => {
                let palavra = &texto[de..i];
                achadas.push(Palavra {
                    dobrada: dobrar(palavra),
                    maiuscula: palavra.starts_with(char::is_uppercase),
                    onde: de..i,
                });
                inicio = None;
            }
            _ => {}
        }
    }
    achadas
}

/// Um nome que o recado pode citar, e o lugar que ele indica.
struct Nome {
    palavras: Vec<String>,
    lugar: Lugar,
}

fn nomes_dos_lugares(paginas: &[Arquivo]) -> Vec<Nome> {
    let nome = |texto: &str, lugar: Lugar| Nome {
        palavras: palavras(texto).into_iter().map(|p| p.dobrada).collect(),
        lugar,
    };
    let clientes: std::collections::BTreeSet<&String> = paginas
        .iter()
        .filter_map(|a| a.pagina.cliente.as_ref())
        .collect();
    let mut nomes: Vec<Nome> = clientes
        .into_iter()
        .map(|c| {
            let lugar = Lugar {
                pagina: None,
                cliente: Some(c.clone()),
                titulo: RECADOS.into(),
            };
            nome(c, lugar)
        })
        .collect();
    for p in paginas.iter().map(|a| &a.pagina) {
        for texto in std::iter::once(&p.titulo).chain(&p.apelidos) {
            let lugar = Lugar {
                pagina: Some(p.id.clone()),
                cliente: p.cliente.clone(),
                titulo: p.titulo.clone(),
            };
            nomes.push(nome(texto, lugar));
        }
    }
    nomes.retain(|n| !n.palavras.is_empty());
    nomes
}

/// O lugar que o recado cita, se é um só.
fn achar_lugar(texto: &str, nomes: &[Nome]) -> Result<Lugar, (Duvida, Vec<Lugar>)> {
    let lidas = palavras(texto);
    let mut citados: Vec<(Range<usize>, &Lugar)> = Vec::new();
    for nome in nomes {
        let n = nome.palavras.len();
        for i in 0..(lidas.len() + 1).saturating_sub(n) {
            let trecho = &lidas[i..i + n];
            let igual = trecho.iter().map(|p| &p.dobrada).eq(&nome.palavras);
            if igual && (n > 1 || vale_sozinha(texto, &lidas, i, &nome.lugar)) {
                citados.push((i..i + n, &nome.lugar));
            }
        }
    }
    // "Alfa Norte" cita o cliente "Alfa Norte", não o "Alfa".
    let maiores: Vec<_> = citados
        .iter()
        .filter(|(a, _)| {
            !citados
                .iter()
                .any(|(b, _)| b.len() > a.len() && b.start <= a.start && a.end <= b.end)
        })
        .collect();
    let continua = maiores.iter().any(|(r, _)| {
        lidas.get(r.end).is_some_and(|depois| {
            depois.maiuscula
                && &texto[lidas[r.end - 1].onde.end..depois.onde.start] == " "
                && !maiores.iter().any(|(outro, _)| outro.start == r.end)
        })
    });
    let mut clientes: Vec<&Lugar> = Vec::new();
    for (_, lugar) in maiores.iter().filter(|(_, l)| l.pagina.is_none()) {
        if !clientes.contains(lugar) {
            clientes.push(lugar);
        }
    }
    let do_citado = |l: &Lugar| matches!(clientes.as_slice(), [um] if um.cliente == l.cliente);
    let mut paginas: Vec<&Lugar> = Vec::new();
    for (onde, lugar) in maiores.iter().filter(|(_, l)| l.pagina.is_some()) {
        // Dois clientes têm página com este título: vale a do cliente citado.
        let outra_melhor = !do_citado(lugar)
            && maiores
                .iter()
                .any(|(o, l)| o == onde && l.pagina.is_some() && do_citado(l));
        if !outra_melhor && !paginas.contains(lugar) {
            paginas.push(lugar);
        }
    }
    let opcoes = || {
        let todos = paginas.iter().chain(&clientes).map(|l| (*l).clone());
        todos.take(MAX_OPCOES).collect::<Vec<_>>()
    };
    if continua {
        return Err((Duvida::NomeParecido, opcoes()));
    }
    match (clientes.as_slice(), paginas.as_slice()) {
        ([], []) => Err((Duvida::SemLugar, parecidos(&lidas, nomes))),
        ([um], []) | ([], [um]) => Ok((*um).clone()),
        // Página geral não serve: todos os clientes a enxergam.
        ([cliente], [pagina]) if pagina.cliente == cliente.cliente => Ok((*pagina).clone()),
        _ => Err((Duvida::Varios, opcoes())),
    }
}

/// Nome de uma palavra só confunde: "Prazo" é título e também é palavra comum. Cliente vale com
/// maiúscula, ou depois de "cliente". Página vale se o recado começa com `Prazo:` ou diz "página Prazo".
fn vale_sozinha(texto: &str, lidas: &[Palavra], i: usize, lugar: &Lugar) -> bool {
    let antes = i.checked_sub(1).map(|a| lidas[a].dobrada.as_str());
    if lugar.pagina.is_none() {
        return lidas[i].maiuscula || antes == Some("cliente");
    }
    let comeca = i == 0 && texto[lidas[i].onde.end..].starts_with(':');
    comeca || matches!(antes, Some("pagina" | "nota"))
}

/// Lugares com alguma palavra do recado no nome, para a pessoa escolher.
fn parecidos(lidas: &[Palavra], nomes: &[Nome]) -> Vec<Lugar> {
    let mut achados: Vec<Lugar> = Vec::new();
    for nome in nomes {
        let parece = nome.palavras.iter().any(|p| {
            p.chars().count() >= MIN_PALAVRA && lidas.iter().any(|lida| lida.dobrada == *p)
        });
        if parece && achados.len() < MAX_OPCOES && !achados.contains(&nome.lugar) {
            achados.push(nome.lugar.clone());
        }
    }
    achados
}
