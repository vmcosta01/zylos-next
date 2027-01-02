//! A tabela dos autos (85.3): perguntas nas colunas, documentos nas linhas, e cada resposta com a
//! página e o trecho literal. Só a lógica: quem lê o PDF e grava é a ferramenta.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use serde::{Deserialize, Serialize};

use crate::autos::pecas;
use crate::cobertura::sem_leitura;
use crate::normas::sem_acento;

pub const MAX_DOCUMENTOS: usize = 300;
pub const MAX_PERGUNTAS: usize = 20;
/// Trecho menor que isto acha qualquer coisa em qualquer página.
const MIN_TRECHO: usize = 8;

/// Uma linha da tabela: uma peça dos autos ou o PDF inteiro.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Documento {
    pub id: String,
    pub arquivo: String,
    pub titulo: String,
    pub pagina_inicio: usize,
    pub pagina_fim: usize,
    /// Páginas sem texto (imagem): ninguém as leu.
    pub sem_texto: BTreeSet<usize>,
    /// Páginas já entregues a quem preenche.
    pub lidas: BTreeSet<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "estado", rename_all = "snake_case")]
pub enum Celula {
    Pendente,
    Preenchida {
        resposta: String,
        pagina: usize,
        trecho: String,
    },
    NaoConsta,
}

/// O que quem preenche manda: ou `nao_consta`, ou resposta, página e trecho.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preenchimento {
    pub documento: String,
    /// Conta de 1.
    pub pergunta: usize,
    #[serde(default)]
    pub resposta: Option<String>,
    #[serde(default)]
    pub pagina: Option<usize>,
    #[serde(default)]
    pub trecho: Option<String>,
    #[serde(default)]
    pub nao_consta: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tabela {
    pub nome: String,
    pub perguntas: Vec<String>,
    pub documentos: Vec<Documento>,
    /// `[documento][pergunta]`.
    pub celulas: Vec<Vec<Celula>>,
    /// Arquivo e o SHA-256 dele quando a tabela foi criada.
    pub arquivos: BTreeMap<String, String>,
}

/// Os documentos de um PDF: um por peça quando os autos têm peças; senão, o PDF inteiro.
pub fn documentos(arquivo: &str, paginas: &[String]) -> Vec<Documento> {
    let documento = |titulo: String, pagina_inicio: usize, pagina_fim: usize| Documento {
        id: String::new(),
        arquivo: arquivo.to_string(),
        titulo,
        pagina_inicio,
        pagina_fim,
        sem_texto: (pagina_inicio..=pagina_fim)
            .filter(|&n| sem_leitura(texto_da_pagina(paginas, n)))
            .collect(),
        lidas: BTreeSet::new(),
    };
    let (_, lista) = pecas(paginas);
    if !lista.is_empty() {
        return lista
            .into_iter()
            .map(|p| {
                let titulo = format!("{} ({})", p.titulo.as_deref().unwrap_or(p.tipo), p.id);
                documento(titulo, p.pagina_inicio, p.pagina_fim)
            })
            .collect();
    }
    if paginas.is_empty() {
        return Vec::new();
    }
    vec![documento(arquivo.to_string(), 1, paginas.len())]
}

/// O texto da página `n`, que conta de 1. Página que não existe é vazia.
pub fn texto_da_pagina(paginas: &[String], n: usize) -> &str {
    n.checked_sub(1)
        .and_then(|i| paginas.get(i))
        .map_or("", String::as_str)
}

/// Onde o trecho está na página, em bytes do texto original. Não faz diferença de acento, de
/// caixa nem de espaços e quebras de linha. Trecho que corta um número no meio não vale: "500,00"
/// não está em "1.500,00".
pub fn posicao(pagina: &str, trecho: &str) -> Option<Range<usize>> {
    let (alvo, _) = normalizar(trecho);
    if alvo.is_empty() {
        return None;
    }
    let (texto, origem) = normalizar(pagina);
    let (inicio, _) = texto
        .match_indices(&alvo)
        .find(|(i, _)| !corta_numero(&texto, *i) && !corta_numero(&texto, i + alvo.len()))?;
    let primeiro = origem.get(inicio)?;
    let ultimo = origem.get(inicio + alvo.len() - 1)?;
    Some(primeiro.start..ultimo.end)
}

/// Se o byte `i` cai dentro de um número, contando `.`, `,`, `/` e `-` entre dígitos.
fn corta_numero(texto: &str, i: usize) -> bool {
    let bytes = texto.as_bytes();
    let digito = |i: Option<usize>| i.and_then(|i| bytes.get(i)).is_some_and(u8::is_ascii_digit);
    let separador = |i: Option<usize>| {
        i.and_then(|i| bytes.get(i))
            .is_some_and(|b| b".,/-".contains(b))
    };
    let (antes, depois) = (i.checked_sub(1), Some(i));
    digito(antes) && (digito(depois) || separador(depois) && digito(Some(i + 1)))
        || separador(antes) && digito(i.checked_sub(2)) && digito(depois)
}

/// O texto sem acento, em minúsculas e com um espaço só entre as palavras; e, para cada byte
/// dele, o caractere do original de onde veio.
fn normalizar(texto: &str) -> (String, Vec<Range<usize>>) {
    let mut saida = String::new();
    let mut origem = Vec::new();
    let mut espaco: Option<Range<usize>> = None;
    for (i, c) in texto.char_indices() {
        let aqui = i..i + c.len_utf8();
        if c.is_whitespace() {
            espaco = Some(aqui);
            continue;
        }
        if let Some(e) = espaco.take().filter(|_| !saida.is_empty()) {
            saida.push(' ');
            origem.push(e);
        }
        saida.push_str(&sem_acento(c.encode_utf8(&mut [0; 4])));
        origem.resize(saida.len(), aqui);
    }
    (saida, origem)
}

/// Os números do texto como estão escritos: dígitos com `.`, `,`, `/` ou `-` só entre dígitos.
fn numeros(texto: &str) -> BTreeSet<&str> {
    texto
        .split(|c: char| !c.is_ascii_digit() && !matches!(c, '.' | ',' | '/' | '-'))
        .map(|n| n.trim_matches(|c: char| !c.is_ascii_digit()))
        .filter(|n| !n.is_empty())
        .collect()
}

/// O texto aparado, se sobrar algum.
fn preenchido(texto: &Option<String>) -> Option<&str> {
    texto.as_deref().map(str::trim).filter(|t| !t.is_empty())
}

impl Tabela {
    /// Numera os documentos (`d1`, `d2`...) e começa com tudo pendente.
    pub fn nova(
        nome: &str,
        perguntas: Vec<String>,
        mut documentos: Vec<Documento>,
        arquivos: BTreeMap<String, String>,
    ) -> Result<Self, String> {
        let perguntas: Vec<String> = perguntas.iter().map(|p| p.trim().to_string()).collect();
        if perguntas.is_empty() || perguntas.len() > MAX_PERGUNTAS {
            return Err(format!(
                "a tabela leva de 1 a {MAX_PERGUNTAS} perguntas; vieram {}",
                perguntas.len()
            ));
        }
        let mut vistas = BTreeSet::new();
        for p in &perguntas {
            if p.is_empty() {
                return Err("há pergunta em branco".into());
            }
            if !vistas.insert(p) {
                return Err(format!("pergunta repetida: {p}"));
            }
        }
        if documentos.is_empty() || documentos.len() > MAX_DOCUMENTOS {
            return Err(format!(
                "a tabela leva de 1 a {MAX_DOCUMENTOS} documentos; vieram {}",
                documentos.len()
            ));
        }
        for (i, d) in documentos.iter_mut().enumerate() {
            d.id = format!("d{}", i + 1);
        }
        Ok(Self {
            nome: nome.to_string(),
            celulas: vec![vec![Celula::Pendente; perguntas.len()]; documentos.len()],
            perguntas,
            documentos,
            arquivos,
        })
    }

    pub fn documento(&self, id: &str) -> Option<&Documento> {
        self.documentos.iter().find(|d| d.id == id)
    }

    /// Marca como lidas as páginas dadas que pertencem ao documento.
    pub fn marcar_lidas(&mut self, id: &str, paginas: &[usize]) {
        if let Some(d) = self.documentos.iter_mut().find(|d| d.id == id) {
            let do_documento = d.pagina_inicio..=d.pagina_fim;
            d.lidas
                .extend(paginas.iter().filter(|n| do_documento.contains(n)));
        }
    }

    /// Confere e grava uma célula. `paginas` é o texto do PDF inteiro. Recusada, a célula fica
    /// como estava.
    pub fn preencher(&mut self, p: &Preenchimento, paginas: &[String]) -> Result<(), String> {
        let linha = self
            .documentos
            .iter()
            .position(|d| d.id == p.documento)
            .ok_or_else(|| format!("não há documento {}", p.documento))?;
        let coluna = p
            .pergunta
            .checked_sub(1)
            .filter(|c| *c < self.perguntas.len())
            .ok_or_else(|| {
                format!(
                    "não há pergunta {}; elas vão de 1 a {}",
                    p.pergunta,
                    self.perguntas.len()
                )
            })?;
        let documento = &self.documentos[linha];
        self.celulas[linha][coluna] = if p.nao_consta {
            conferir_nao_consta(documento, p)?
        } else {
            conferir_resposta(documento, p, paginas)?
        };
        Ok(())
    }

    /// Confere de novo todas as células. O arquivo da tabela fica na pasta do bot, que pode
    /// escrever nele sem passar por [`Self::preencher`].
    pub fn conferir(&self, paginas: &BTreeMap<String, Vec<String>>) -> Result<(), String> {
        let inteira = self.celulas.len() == self.documentos.len()
            && self
                .celulas
                .iter()
                .all(|linha| linha.len() == self.perguntas.len());
        if !inteira {
            return Err("o arquivo da tabela está com células a mais ou a menos".into());
        }
        for (d, linha) in self.documentos.iter().zip(&self.celulas) {
            let do_arquivo = paginas.get(&d.arquivo).map_or(&[][..], Vec::as_slice);
            for (coluna, c) in linha.iter().enumerate() {
                let conferida = match c {
                    Celula::Pendente => continue,
                    Celula::NaoConsta => conferir_leitura(d),
                    Celula::Preenchida {
                        resposta,
                        pagina,
                        trecho,
                    } => conferir_trecho(d, resposta, *pagina, trecho, do_arquivo).map(drop),
                };
                conferida.map_err(|e| format!("{}, pergunta {}: {e}", d.id, coluna + 1))?;
            }
        }
        Ok(())
    }

    pub fn pendentes(&self) -> usize {
        self.celulas
            .iter()
            .flatten()
            .filter(|c| **c == Celula::Pendente)
            .count()
    }
}

/// "Não consta" só vale depois que todo o texto do documento foi entregue a quem preenche.
fn conferir_nao_consta(d: &Documento, p: &Preenchimento) -> Result<Celula, String> {
    if preenchido(&p.resposta).is_some() || p.pagina.is_some() || preenchido(&p.trecho).is_some() {
        return Err("\"não consta\" não leva resposta, página nem trecho".into());
    }
    conferir_leitura(d)?;
    Ok(Celula::NaoConsta)
}

fn conferir_leitura(d: &Documento) -> Result<(), String> {
    let com_texto: Vec<usize> = (d.pagina_inicio..=d.pagina_fim)
        .filter(|n| !d.sem_texto.contains(n))
        .collect();
    if com_texto.is_empty() {
        return Err("documento sem texto: não dá para dizer que não consta".into());
    }
    let faltam: Vec<String> = com_texto
        .iter()
        .filter(|n| !d.lidas.contains(n))
        .take(10)
        .map(usize::to_string)
        .collect();
    if !faltam.is_empty() {
        return Err(format!(
            "antes de dizer que não consta, falta ler as páginas {}",
            faltam.join(", ")
        ));
    }
    Ok(())
}

fn conferir_resposta(
    d: &Documento,
    p: &Preenchimento,
    paginas: &[String],
) -> Result<Celula, String> {
    let (Some(resposta), Some(pagina), Some(trecho)) =
        (preenchido(&p.resposta), p.pagina, preenchido(&p.trecho))
    else {
        return Err("mande resposta, página e trecho, ou nao_consta: true".into());
    };
    let trecho = conferir_trecho(d, resposta, pagina, trecho, paginas)?;
    Ok(Celula::Preenchida {
        resposta: resposta.to_string(),
        pagina,
        trecho,
    })
}

/// O trecho como está na página, com um espaço só entre as palavras.
fn conferir_trecho(
    d: &Documento,
    resposta: &str,
    pagina: usize,
    trecho: &str,
    paginas: &[String],
) -> Result<String, String> {
    let do_documento = d.pagina_inicio..=d.pagina_fim;
    if !do_documento.contains(&pagina) {
        return Err(format!(
            "a página {pagina} está fora do documento, que vai da {} à {}",
            d.pagina_inicio, d.pagina_fim
        ));
    }
    if normalizar(trecho).0.chars().count() < MIN_TRECHO {
        return Err(format!(
            "trecho curto demais: copie ao menos {MIN_TRECHO} caracteres"
        ));
    }
    let texto = texto_da_pagina(paginas, pagina);
    let Some(onde) = posicao(texto, trecho) else {
        let outra = do_documento
            .into_iter()
            .find(|&n| posicao(texto_da_pagina(paginas, n), trecho).is_some());
        return Err(match outra {
            Some(n) => format!("o trecho não está na página {pagina}, e sim na página {n}"),
            None => format!("o trecho não está na página {pagina}; copie palavra por palavra"),
        });
    };
    // Guarda o que está na página, não o que veio.
    let trecho = texto[onde].split_whitespace().collect::<Vec<_>>().join(" ");
    if let Some(n) = numeros(resposta).difference(&numeros(&trecho)).next() {
        return Err(format!(
            "o número {n} da resposta não está no trecho; escreva o valor como está no documento"
        ));
    }
    Ok(trecho)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn paginas() -> Vec<String> {
        vec![
            "O valor da causa é de\n   1.500,00 reais.".into(),
            "A audiência foi marcada para 10/02/2026.".into(),
        ]
    }

    /// Uma tabela com um documento só, das páginas dadas.
    fn tabela(paginas: &[String]) -> Tabela {
        let perguntas = vec!["Valor".into(), "Data".into()];
        Tabela::nova(
            "t",
            perguntas,
            documentos("autos.pdf", paginas),
            BTreeMap::new(),
        )
        .unwrap()
    }

    fn resposta(pergunta: usize, resposta: &str, pagina: usize, trecho: &str) -> Preenchimento {
        Preenchimento {
            documento: "d1".into(),
            pergunta,
            resposta: Some(resposta.into()),
            pagina: Some(pagina),
            trecho: Some(trecho.into()),
            nao_consta: false,
        }
    }

    fn nao_consta() -> Preenchimento {
        Preenchimento {
            documento: "d1".into(),
            pergunta: 1,
            resposta: Some(String::new()),
            pagina: None,
            trecho: None,
            nao_consta: true,
        }
    }

    #[test]
    fn posicao_ignora_acento_caixa_e_quebra_de_linha() {
        let pagina = "É certo: a CAUSA É de\n\n  1.500,00 reais";
        let onde = posicao(pagina, " causa e de 1.500,00 ").unwrap();
        assert_eq!(&pagina[onde], "CAUSA É de\n\n  1.500,00");
        assert_eq!(posicao(pagina, " \n"), None);
    }

    #[test]
    fn posicao_nao_corta_numero_no_meio() {
        let pagina = "Custas de 1.500,00 reais e depois 500,00 reais, em 10/02/2026.";
        for cortado in [
            "Custas de 1.500",
            "Custas de 1",
            "depois 50",
            "02/2026",
            "em 10",
        ] {
            assert_eq!(posicao(pagina, cortado), None, "{cortado}");
        }
        // A primeira aparição está dentro de 1.500,00; a que vale é a segunda.
        let onde = posicao(pagina, "500,00 reais").unwrap();
        assert!(pagina[..onde.start].ends_with("depois "));
        assert!(posicao(pagina, "reais, em 10/02/2026").is_some());
    }

    #[test]
    fn celula_escrita_direto_no_arquivo_da_tabela_e_conferida_de_novo() {
        let mut t = tabela(&paginas());
        let por_arquivo = BTreeMap::from([("autos.pdf".to_string(), paginas())]);
        t.preencher(
            &resposta(1, "1.500,00", 1, "causa é de 1.500,00"),
            &paginas(),
        )
        .unwrap();
        t.conferir(&por_arquivo).unwrap();

        let mut inventada = t.clone();
        inventada.celulas[0][1] = Celula::Preenchida {
            resposta: "sim".into(),
            pagina: 2,
            trecho: "a audiência foi cancelada".into(),
        };
        let e = inventada.conferir(&por_arquivo).unwrap_err();
        assert!(e.starts_with("d1, pergunta 2: o trecho não está"), "{e}");

        let mut sem_ler = t.clone();
        sem_ler.celulas[0][1] = Celula::NaoConsta;
        assert!(sem_ler
            .conferir(&por_arquivo)
            .unwrap_err()
            .contains("falta ler"));

        t.celulas[0].pop();
        assert!(t.conferir(&por_arquivo).unwrap_err().contains("a menos"));
    }

    #[test]
    fn um_documento_por_peca_ou_o_pdf_inteiro() {
        let pagina = |id: u32, n: u32| format!("texto\nNum. {id} - Pág. {n}");
        let resumo = |paginas: &[String]| -> Vec<_> {
            documentos("autos.pdf", paginas)
                .into_iter()
                .map(|d| (d.titulo, d.pagina_inicio, d.pagina_fim))
                .collect()
        };
        let pje = [
            pagina(11111111, 1),
            pagina(11111111, 2),
            pagina(22222222, 1),
        ];
        assert_eq!(
            resumo(&pje),
            [
                ("outro (id-11111111)".to_string(), 1, 2),
                ("outro (id-22222222)".to_string(), 3, 3)
            ]
        );
        assert_eq!(resumo(&paginas()), [("autos.pdf".to_string(), 1, 2)]);
        assert_eq!(resumo(&[]), []);
    }

    #[test]
    fn a_celula_guarda_o_texto_da_pagina_e_nao_o_que_veio() {
        let mut t = tabela(&paginas());
        t.preencher(
            &resposta(1, "1.500,00", 1, "VALOR da causa e de 1.500,00"),
            &paginas(),
        )
        .unwrap();
        assert_eq!(
            t.celulas[0][0],
            Celula::Preenchida {
                resposta: "1.500,00".into(),
                pagina: 1,
                trecho: "valor da causa é de 1.500,00".into(),
            }
        );
        assert_eq!(t.pendentes(), 1);
    }

    #[test]
    fn resposta_sem_prova_e_recusada_e_a_celula_fica_como_estava() {
        let paginas = vec![
            "O prazo é de 150 dias.".to_string(),
            "A audiência foi marcada para 10/02/2026.".to_string(),
        ];
        let casos = [
            (
                resposta(1, "sim", 1, "audiência foi marcada"),
                "na página 2",
            ),
            (
                resposta(1, "sim", 1, "prazo é de trinta dias"),
                "palavra por palavra",
            ),
            (
                resposta(1, "15 dias", 1, "prazo é de 150 dias"),
                "número 15 ",
            ),
            (
                resposta(1, "sim", 3, "prazo é de 150 dias"),
                "fora do documento",
            ),
            (resposta(1, "sim", 1, "prazo"), "curto demais"),
            (resposta(1, "sim", 1, "é          de"), "curto demais"),
            (resposta(1, " ", 1, "prazo é de 150 dias"), "mande resposta"),
            (
                resposta(3, "sim", 1, "prazo é de 150 dias"),
                "não há pergunta 3",
            ),
            (
                resposta(0, "sim", 1, "prazo é de 150 dias"),
                "não há pergunta 0",
            ),
        ];
        let mut t = tabela(&paginas);
        for (p, motivo) in casos {
            let e = t.preencher(&p, &paginas).unwrap_err();
            assert!(e.contains(motivo), "esperava {motivo:?}: {e}");
        }
        assert_eq!(t.pendentes(), 2);
    }

    #[test]
    fn nao_consta_so_depois_de_ler_todo_o_texto() {
        let mut paginas = paginas();
        paginas.push("  \n".into());
        let mut t = tabela(&paginas);
        t.marcar_lidas("d1", &[1]);
        let e = t.preencher(&nao_consta(), &paginas).unwrap_err();
        assert!(e.ends_with("falta ler as páginas 2"), "{e}");
        // A página 3 é imagem: não há o que ler nela.
        t.marcar_lidas("d1", &[2, 99]);
        t.preencher(&nao_consta(), &paginas).unwrap();
        assert_eq!(t.celulas[0][0], Celula::NaoConsta);

        let imagem = [String::new()];
        let e = tabela(&imagem).preencher(&nao_consta(), &imagem);
        assert!(e.unwrap_err().contains("sem texto"));
    }

    #[test]
    fn perguntas_repetidas_ou_em_branco_sao_recusadas() {
        let nova = |perguntas: &[&str]| {
            let perguntas = perguntas.iter().map(|p| p.to_string()).collect();
            Tabela::nova(
                "t",
                perguntas,
                documentos("a.pdf", &paginas()),
                BTreeMap::new(),
            )
            .unwrap_err()
        };
        assert!(nova(&["Valor", " Valor "]).contains("repetida"));
        assert!(nova(&["Valor", " "]).contains("em branco"));
        assert!(nova(&[]).contains("vieram 0"));
    }
}
