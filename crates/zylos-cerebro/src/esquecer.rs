//! F89.11: esquecer um nome de verdade.
//!
//! Vale o nome inteiro, sem olhar acento, maiúscula nem pontuação. Página que é sobre ele sai
//! inteira; das outras saem só as frases que o citam. Saem também as versões antigas, a lixeira e
//! os trechos guardados. No fim, [`enxugar`] tira do arquivo do banco o que foi apagado.

use std::collections::HashSet;
use std::path::Path;

use rusqlite::Connection;
use serde_json::Value;

use crate::cofre::dobrar;
use crate::corpo::ler_fato;
use crate::Erro;

const MENOR_NOME: usize = 3;
const MAX_NOMES: usize = 10;

/// Os nomes que a pessoa mandou esquecer.
#[derive(Debug, Clone)]
pub struct Nomes(Vec<Vec<String>>);

pub(crate) fn palavras(texto: &str) -> Vec<String> {
    dobrar(texto)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect()
}

impl Nomes {
    pub fn novo(nomes: &[String]) -> Result<Self, Erro> {
        let lidos: Vec<Vec<String>> = nomes
            .iter()
            .map(|n| palavras(n))
            .filter(|p| !p.is_empty())
            .collect();
        if lidos.is_empty() || lidos.len() > MAX_NOMES {
            return Err(Erro::Invalido(format!("escreva de 1 a {MAX_NOMES} nomes")));
        }
        let curto = lidos
            .iter()
            .find(|p| p.iter().map(|x| x.chars().count()).sum::<usize>() < MENOR_NOME);
        if let Some(curto) = curto {
            return Err(Erro::Invalido(format!(
                "\"{}\" é curto demais: apareceria em textos sobre outras coisas",
                curto.join(" ")
            )));
        }
        Ok(Self(lidos))
    }

    pub fn cita(&self, texto: &str) -> bool {
        let texto = palavras(texto);
        self.0.iter().any(|nome| {
            texto.windows(nome.len()).any(|t| t == nome.as_slice())
                // "padariaaurora.com.br"
                || (nome.len() > 1 && {
                    let junto = nome.concat();
                    texto.iter().any(|p| p.contains(&junto))
                })
        })
    }

    /// O texto sem as frases que citam um dos nomes, e as frases que saíram. Linha de fato,
    /// título e linha de tabela saem inteiros.
    pub fn tirar_frases(&self, texto: &str) -> (String, Vec<String>) {
        if !self.cita(texto) {
            return (texto.to_string(), Vec::new());
        }
        let mut saiu = Vec::new();
        let mut linhas: Vec<String> = Vec::new();
        for linha in texto.split_inclusive('\n') {
            if !self.cita(linha) {
                linhas.push(linha.to_string());
                continue;
            }
            match self.limpar_linha(linha) {
                Some((resta, frases)) => {
                    saiu.extend(frases);
                    linhas.push(resta);
                }
                None => saiu.push(linha.trim().to_string()),
            }
        }
        // O nome partido entre duas linhas.
        let mut i = 0;
        while i + 1 < linhas.len() {
            if self.cita(&format!("{} {}", linhas[i], linhas[i + 1])) {
                let par: Vec<String> = linhas.drain(i..i + 2).collect();
                saiu.extend(par.iter().map(|l| l.trim().to_string()));
                i = i.saturating_sub(1);
            } else {
                i += 1;
            }
        }
        let resta = linhas.concat();
        if self.cita(&resta) {
            // Espalhado por mais linhas do que dá para seguir.
            return (String::new(), vec![texto.trim().to_string()]);
        }
        (resta, saiu)
    }

    /// O mesmo de [`Self::tirar_frases`] em cada texto de `v`. `true`: mudou.
    pub fn limpar_json(&self, v: &mut Value) -> bool {
        match v {
            Value::String(s) => {
                let cita = self.cita(s);
                if cita {
                    *s = self.tirar_frases(s).0;
                }
                cita
            }
            Value::Array(itens) => {
                let mudaram = itens.iter_mut().map(|i| self.limpar_json(i));
                mudaram.fold(false, |a, b| a | b)
            }
            Value::Object(campos) => {
                let antes = campos.len();
                campos.retain(|chave, _| !self.cita(chave));
                let saiu = campos.len() < antes;
                let mudaram = campos.values_mut().map(|i| self.limpar_json(i));
                mudaram.fold(saiu, |a, b| a | b)
            }
            _ => false,
        }
    }

    /// O que sobra da linha e as frases que saíram. `None`: a linha sai inteira.
    fn limpar_linha(&self, linha: &str) -> Option<(String, Vec<String>)> {
        let sem_recuo = linha.trim_start();
        if ler_fato(linha).is_some() || sem_recuo.starts_with(['#', '|']) {
            return None;
        }
        let marca = sem_recuo.len()
            - sem_recuo
                .trim_start_matches(|c: char| " -*+>".contains(c))
                .len();
        let (comeco, texto) = linha.split_at(linha.len() - sem_recuo.len() + marca);
        let (texto, fim) = texto.split_at(texto.trim_end().len());
        let (ficam, saem): (Vec<&str>, Vec<&str>) =
            frases(texto).into_iter().partition(|f| !self.cita(f));
        let resta = ficam.concat();
        let resta = resta.trim_end();
        if resta.is_empty() || self.cita(resta) {
            return None;
        }
        let saem = saem.iter().map(|f| f.trim().to_string()).collect();
        Some((format!("{comeco}{resta}{fim}"), saem))
    }
}

/// As frases, cada uma com o espaço que vem depois.
fn frases(texto: &str) -> Vec<&str> {
    let mut frases = Vec::new();
    let mut inicio = 0;
    let mut acabou = false;
    for (i, c) in texto.char_indices() {
        if acabou && !c.is_whitespace() && texto[..i].ends_with(char::is_whitespace) {
            frases.push(&texto[inicio..i]);
            inicio = i;
        }
        if !c.is_whitespace() {
            acabou = matches!(c, '.' | '!' | '?' | ';');
        }
    }
    frases.push(&texto[inicio..]);
    frases
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Sai {
    pub id: String,
    pub titulo: String,
    pub cliente: Option<String>,
    /// As frases que saem. Vazio: a página sai inteira.
    pub frases: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct Previa {
    pub paginas: Vec<Sai>,
    pub anexos: Vec<String>,
    /// Da caixa de entrada: a chave e o texto.
    pub recados: Vec<(String, String)>,
    /// Textos antigos e páginas da lixeira.
    pub antigos: usize,
}

/// O que saiu do cofre, para os outros bancos acompanharem.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Saiu {
    pub apagadas: HashSet<String>,
    pub mudadas: HashSet<String>,
}

/// Reescreve o banco sem o que já foi apagado: sem isto, o texto continua nos bytes do arquivo.
pub fn enxugar(banco: &Path) -> Result<(), Erro> {
    if !banco.is_file() {
        return Ok(());
    }
    let c = Connection::open(banco)?;
    c.busy_timeout(std::time::Duration::from_secs(10))?;
    let buscas: Vec<String> = {
        let mut consulta = c.prepare(
            "SELECT name FROM sqlite_master WHERE type = 'table' AND sql LIKE '%using fts5%'",
        )?;
        let nomes = consulta.query_map([], |l| l.get(0))?;
        nomes.collect::<Result<_, _>>()?
    };
    for nome in buscas {
        // O índice de palavras só larga a palavra apagada quando é refeito.
        let nome = nome.replace('"', "\"\"");
        c.execute(
            &format!("INSERT INTO \"{nome}\"(\"{nome}\") VALUES ('optimize')"),
            [],
        )?;
    }
    c.execute_batch("VACUUM")?;
    c.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))?;
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn nomes(n: &[&str]) -> Nomes {
        Nomes::novo(&n.iter().map(|n| n.to_string()).collect::<Vec<_>>()).unwrap()
    }

    #[test]
    fn acha_o_nome_escrito_de_qualquer_jeito() {
        let n = nomes(&["Padaria Aurora", "Távora"]);
        for sim in [
            "a PADARIA  aurora fechou",
            "Padaria-Aurora",
            "contato@padariaaurora.com.br",
            "Lúcia Tavora",
            "padaria\naurora",
        ] {
            assert!(n.cita(sim), "{sim}");
        }
        for nao in ["padaria do Aurora", "a aurora", "tavorana", ""] {
            assert!(!n.cita(nao), "{nao}");
        }
        assert!(Nomes::novo(&["  ".into()]).is_err());
        assert!(Nomes::novo(&["Bo".into()]).is_err());
    }

    #[test]
    fn sai_a_frase_e_fica_o_resto() {
        let n = nomes(&["Alfa"]);
        let tirar = |t: &str| n.tirar_frases(t).0;
        for (antes, depois) in [
            ("Nada aqui.\n", "Nada aqui.\n"),
            (
                "Pagar a luz. A Alfa deve 1.500. Ligar cedo.\n",
                "Pagar a luz. Ligar cedo.\n",
            ),
            ("- [ ] ver a Alfa\n- [ ] ver o gás\n", "- [ ] ver o gás\n"),
            ("  - Um. Alfa dois.\r\nfim", "  - Um.\r\nfim"),
            ("# Alfa. Hoje\ntexto\n", "texto\n"),
            ("| Alfa. | 3 |\n| Beta | 4 |\n", "| Beta | 4 |\n"),
            (
                "- 2026-01-01 · Veio. A Alfa pagou. · [fonte](origem:x)\noi",
                "oi",
            ),
            ("Só da Alfa", ""),
        ] {
            assert_eq!(tirar(antes), depois, "{antes:?}");
        }
        let n = nomes(&["Padaria Aurora"]);
        let (resta, saiu) = n.tirar_frases("um\nfalar com a Padaria\nAurora hoje\ndois\n");
        assert_eq!(resta, "um\ndois\n");
        assert_eq!(saiu.len(), 2);
    }
}
