//! O corpo das páginas que o zylos escreve: resumo, fatos com origem e anotações.

pub(crate) const FATOS: &str = "## Fatos";
pub(crate) const ANOTACOES: &str = "## Anotações";

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Fato {
    /// `AAAA-MM-DD`.
    pub data: String,
    pub texto: String,
    /// Identificador do original que prova o fato.
    pub origem: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Corpo {
    pub resumo: String,
    pub fatos: Vec<Fato>,
    /// Texto livre. Também recebe o que a pessoa mudou e já não tem a forma de um fato.
    pub anotacoes: String,
}

impl Corpo {
    /// Nada se perde: o que não é resumo nem fato bem formado vai para `anotacoes`, na ordem.
    pub fn ler(corpo: &str) -> Self {
        let mut lido = Self::default();
        let mut soltas = Vec::new();
        let mut linhas = corpo.lines();
        if let Some(resumo) = corpo.strip_prefix("> ").and_then(|_| linhas.next()) {
            lido.resumo = resumo[2..].trim().to_string();
        }
        let mut livre = "";
        let mut nos_fatos = false;
        for linha in linhas {
            match (linha.trim_end(), ler_fato(linha)) {
                (ANOTACOES, _) => {
                    livre = resto(corpo, linha);
                    break;
                }
                (FATOS, _) if !nos_fatos => nos_fatos = true,
                (_, Some(fato)) if nos_fatos => lido.fatos.push(fato),
                ("", _) if soltas.last().is_none_or(|l: &&str| l.is_empty()) => {}
                (texto, _) => soltas.push(texto),
            }
        }
        let soltas = soltas.join("\n");
        lido.anotacoes = [soltas.trim(), livre.trim()]
            .into_iter()
            .filter(|t| !t.is_empty())
            .collect::<Vec<_>>()
            .join("\n\n");
        lido
    }

    pub fn escrever(&self) -> String {
        let mut partes = Vec::new();
        if !self.resumo.trim().is_empty() {
            partes.push(format!("> {}", numa_linha(&self.resumo)));
        }
        if !self.fatos.is_empty() {
            let fatos: Vec<String> = self.fatos.iter().map(escrever_fato).collect();
            partes.push(format!("{FATOS}\n\n{}", fatos.join("\n")));
        }
        if !self.anotacoes.trim().is_empty() {
            partes.push(format!("{ANOTACOES}\n\n{}", self.anotacoes.trim()));
        }
        let mut corpo = partes.join("\n\n");
        if !corpo.is_empty() {
            corpo.push('\n');
        }
        corpo
    }
}

/// O que vem depois de `linha`, que é uma fatia de `corpo`.
fn resto<'a>(corpo: &'a str, linha: &str) -> &'a str {
    let fim = linha.as_ptr() as usize - corpo.as_ptr() as usize + linha.len();
    &corpo[fim..]
}

fn numa_linha(texto: &str) -> String {
    texto.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(crate) fn escrever_fato(f: &Fato) -> String {
    format!(
        "- {} · {} · [fonte](origem:{})",
        f.data,
        numa_linha(&f.texto),
        f.origem
    )
}

pub(crate) fn ler_fato(linha: &str) -> Option<Fato> {
    let (data, resto) = linha.trim_end().strip_prefix("- ")?.split_once(" · ")?;
    chrono::NaiveDate::parse_from_str(data, "%Y-%m-%d").ok()?;
    let (texto, origem) = resto.rsplit_once(" · [fonte](origem:")?;
    Some(Fato {
        data: data.to_string(),
        texto: texto.to_string(),
        origem: origem.strip_suffix(')')?.to_string(),
    })
}

/// O corpo sem os fatos das posições `quais`, contadas como em [`Corpo::ler`].
pub(crate) fn tirar(corpo: &str, quais: &[usize]) -> String {
    let (mut nos_fatos, mut livre, mut n) = (false, false, 0);
    corpo
        .split_inclusive('\n')
        .filter(|linha| {
            let linha = linha.trim_end();
            livre |= linha == ANOTACOES;
            nos_fatos |= linha == FATOS;
            if livre || !nos_fatos || ler_fato(linha).is_none() {
                return true;
            }
            n += 1;
            !quais.contains(&(n - 1))
        })
        .collect()
}

/// Põe a linha do fato em `## Fatos`, na ordem das datas, sem tocar no resto do texto.
pub(crate) fn inserir(corpo: &mut String, fato: &Fato) {
    let linha = escrever_fato(fato);
    let mut depois_de = None;
    let mut anotacoes = None;
    let mut nos_fatos = false;
    let mut i = 0;
    for l in corpo.split_inclusive('\n') {
        let fim = i + l.len();
        match l.trim_end() {
            ANOTACOES => {
                anotacoes = Some(i);
                break;
            }
            FATOS if !nos_fatos => {
                nos_fatos = true;
                depois_de = Some((fim, true));
            }
            t if nos_fatos && ler_fato(t).is_some_and(|f| f.data <= fato.data) => {
                depois_de = Some((fim, false));
            }
            _ => {}
        }
        i = fim;
    }
    let (onde, texto) = match depois_de {
        Some((onde, true)) => (onde, format!("\n{linha}\n")),
        Some((onde, false)) => (onde, format!("{linha}\n")),
        None => (
            anotacoes.unwrap_or(corpo.len()),
            format!(
                "{FATOS}\n\n{linha}\n{}",
                if anotacoes.is_some() { "\n" } else { "" }
            ),
        ),
    };
    let antes = &corpo[..onde];
    let quebra = match depois_de {
        _ if antes.is_empty() || antes.ends_with("\n\n") => "",
        Some(_) if antes.ends_with('\n') => "",
        None if antes.ends_with('\n') => "\n",
        Some(_) => "\n",
        None => "\n\n",
    };
    corpo.insert_str(onde, &format!("{quebra}{texto}"));
}

#[cfg(test)]
mod testes {
    use super::*;

    fn fato(texto: &str) -> Fato {
        Fato {
            data: "2026-04-28".into(),
            texto: texto.into(),
            origem: "doc-7".into(),
        }
    }

    #[test]
    fn escrever_e_ler_devolvem_a_mesma_pagina() {
        let pagina = Corpo {
            resumo: "Sócia da padaria.".into(),
            fatos: vec![
                fato("Tem 22% · antes, 35%, em [[Padaria Aurora]]"),
                fato("b"),
            ],
            anotacoes: "Ligar cedo.\n\n## Fatos\n\n- não é fato".into(),
        };
        assert_eq!(Corpo::ler(&pagina.escrever()), pagina);
        assert_eq!(Corpo::default().escrever(), "");
        assert_eq!(Corpo::ler(""), Corpo::default());
    }

    #[test]
    fn a_forma_no_arquivo() {
        let pagina = Corpo {
            resumo: "Uma\nlinha".into(),
            fatos: vec![fato("a\nb")],
            anotacoes: String::new(),
        };
        assert_eq!(
            pagina.escrever(),
            "> Uma linha\n\n## Fatos\n\n- 2026-04-28 · a b · [fonte](origem:doc-7)\n"
        );
    }

    #[test]
    fn o_que_a_pessoa_mudou_vai_para_as_anotacoes() {
        let pagina = Corpo::ler(
            "> R\n\nTexto dela.\n\n## Fatos\n\n- 2026-04-28 · a · [fonte](origem:doc-7)\n\
             - 2026-04-28 · sem fonte\n- 2026-13-40 · b · [fonte](origem:x)\n\n## Anotações\n\nfim\n",
        );
        assert_eq!(pagina.fatos, [fato("a")]);
        assert_eq!(
            pagina.anotacoes,
            "Texto dela.\n\n- 2026-04-28 · sem fonte\n- 2026-13-40 · b · [fonte](origem:x)\n\nfim"
        );
    }
}
