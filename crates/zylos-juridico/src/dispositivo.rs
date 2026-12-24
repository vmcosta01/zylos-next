//! O parágrafo, o inciso e a alínea de uma citação, procurados no texto do artigo.
//!
//! O artigo existir não basta: a Lei 8.245/1991 tem o art. 22, mas ele não tem § 1º.

use std::sync::LazyLock;

use regex::Regex;

use crate::normas::sem_acento;

/// O que a citação aponta dentro do artigo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Parte {
    /// Só o artigo, sem parágrafo, inciso ou alínea.
    Artigo,
    /// O texto da parte citada, com o começo do artigo ou do parágrafo de que ela depende.
    Texto { citado: String, inteiro: String },
    /// O artigo não tem essa parte, ou ela foi revogada ou vetada.
    NaoExiste(String),
    /// A citação tem algo que não sabemos ler: não dá para afirmar nem negar.
    NaoLida,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Nivel {
    Caput,
    Paragrafo(String),
    Inciso(String),
    Alinea(String),
}

/// Um endereço dentro do artigo; tudo vazio é o caput.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Endereco {
    paragrafo: Option<String>,
    inciso: Option<String>,
    alinea: Option<String>,
}

fn regex(padrao: &str) -> Option<Regex> {
    Regex::new(padrao).ok()
}

static ARTIGOS: LazyLock<Option<Regex>> = LazyLock::new(|| {
    regex(
        r"(?i)\b(?:arts?\b\.?|artigos?)\s*(\d[\d.]*[ºo°]?(?:-[A-Z]\b)?(?:(?:\s*,\s*|\s+e\s+)\d[\d.]*[ºo°]?(?:-[A-Z]\b)?)*)",
    )
});
static NIVEIS: LazyLock<Option<Regex>> = LazyLock::new(|| {
    regex(concat!(
        r"(?P<caput>\b[Cc]aput\b)",
        r"|(?P<unico>(?i:par[áa]grafo\s+[úu]nico|§\s*[úu]nico))",
        r"|(?:§|(?i:\bpar[áa]grafo))\s*(?P<par>\d+)\s*[ºo°]?(?P<letra>-[A-Z]\b)?",
        r"|(?:(?i:\bincisos?)\s+)?\b(?P<inciso>[IVXL]+(?:-[A-Z])?)\b",
        r#"|(?i:\bal[íi]neas?)\s+["“'‘]?(?P<alinea>[a-z])\b["”'’]?\)?"#,
        r#"|["“'‘](?P<aspas>[a-z])["”'’]|\b(?P<fecha>[a-z])\)|,\s*(?P<solta>[a-z])\s*(?:,|$)"#,
    ))
});
/// O que sobra sem ser lido e muda o endereço.
static SOBRA: LazyLock<Option<Regex>> = LazyLock::new(|| {
    regex(r"(?i)\d|§|\bart|\binciso|\bal[íi]nea|\bpar[áa]grafo|\bitem\b|\b[b-df-np-z]\b")
});
static ROTULO: LazyLock<Option<Regex>> = LazyLock::new(|| {
    regex(concat!(
        r#"^["“]?(?:(?P<unico>Par[áa]grafo\s+[úu]nico)"#,
        r"|§\s*(?P<par>\d+)\s*[ºo°]?(?P<letra>-[A-Z]\b)?",
        r"|(?P<inciso>[IVXLC]+(?:-[A-Z])?)\s*[-–—]\s",
        r"|(?P<alinea>[a-z])\)\s)",
    ))
});

/// Acha no texto do artigo a parte que a citação aponta. A `citacao` vai inteira ("§ 1º do art. 22
/// da Lei 8.245/1991"), e `norma` é o nome da lei como está nela.
pub fn parte_citada(citacao: &str, norma: &str, artigo: &str) -> Parte {
    let (Some(artigos), Some(sobra)) = (ARTIGOS.as_ref(), SOBRA.as_ref()) else {
        return Parte::NaoLida;
    };
    let sem_norma = citacao.replacen(norma, " ", 1);
    let varios = artigos
        .captures(&sem_norma)
        .is_some_and(|c| c[1].contains(" e ") || c[1].contains(','));
    let sem_artigo = artigos.replace(&sem_norma, " ");
    let Some((niveis, resto)) = ler_niveis(&sem_artigo) else {
        return Parte::NaoLida;
    };
    if sobra.is_match(&resto) || (varios && !niveis.is_empty()) {
        return Parte::NaoLida;
    }
    if niveis.is_empty() {
        return Parte::Artigo;
    }
    let linhas = enderecar(artigo);
    let (mut citado, mut inteiro) = (Vec::new(), Vec::new());
    for alvo in enderecos(&niveis) {
        let Some(texto) = texto_de(&linhas, &alvo) else {
            return Parte::NaoExiste(alvo.nome());
        };
        inteiro.extend(contexto(&linhas, &alvo));
        inteiro.push(texto.clone());
        citado.push(texto);
    }
    Parte::Texto {
        citado: citado.join("\n"),
        inteiro: inteiro.join("\n"),
    }
}

/// Os níveis na ordem do maior para o menor, e o que não foi lido.
fn ler_niveis(texto: &str) -> Option<(Vec<Nivel>, String)> {
    let mut niveis = Vec::new();
    let mut resto = String::new();
    let mut fim = 0;
    let mut do_menor_para_o_maior = false;
    for c in NIVEIS.as_ref()?.captures_iter(texto) {
        let achado = c.get(0)?;
        let entre = &texto[fim..achado.start()];
        if !niveis.is_empty() && ["do", "da"].contains(&entre.trim_matches([' ', ','])) {
            do_menor_para_o_maior = true;
        }
        resto.push_str(entre);
        resto.push(' ');
        fim = achado.end();
        let nome = |n: &str| c.name(n).map(|m| m.as_str().to_string());
        let alinea = ["alinea", "aspas", "fecha", "solta"]
            .iter()
            .find_map(|n| nome(n));
        niveis.push(if nome("caput").is_some() {
            Nivel::Caput
        } else if let Some(inciso) = nome("inciso") {
            Nivel::Inciso(inciso)
        } else if let Some(alinea) = alinea {
            Nivel::Alinea(alinea)
        } else {
            Nivel::Paragrafo(numero_do_paragrafo(&c)?)
        });
    }
    resto.push_str(&texto[fim..]);
    if do_menor_para_o_maior {
        niveis.reverse();
    }
    Some((niveis, resto))
}

/// "único", "1" ou "1-A", na citação e no texto da lei.
fn numero_do_paragrafo(c: &regex::Captures) -> Option<String> {
    if c.name("unico").is_some() {
        return Some("único".to_string());
    }
    let letra = c.name("letra").map_or("", |m| m.as_str());
    Some(format!("{}{letra}", c.name("par")?.as_str()))
}

/// "IV, e § 1º, III" são dois endereços: o inciso IV do caput e o inciso III do § 1º.
fn enderecos(niveis: &[Nivel]) -> Vec<Endereco> {
    let mut lista: Vec<Endereco> = Vec::new();
    for nivel in niveis {
        let anterior = lista.last().cloned().unwrap_or_default();
        let novo = match nivel {
            Nivel::Caput => Endereco::default(),
            Nivel::Paragrafo(p) => Endereco {
                paragrafo: Some(p.clone()),
                ..Default::default()
            },
            Nivel::Inciso(i) => Endereco {
                paragrafo: anterior.paragrafo.clone(),
                inciso: Some(i.clone()),
                alinea: None,
            },
            Nivel::Alinea(a) => Endereco {
                alinea: Some(a.clone()),
                ..anterior.clone()
            },
        };
        // O inciso logo depois do parágrafo detalha esse parágrafo, em vez de somar outro.
        let detalha = match nivel {
            Nivel::Inciso(_) => anterior.inciso.is_none() && anterior.alinea.is_none(),
            Nivel::Alinea(_) => anterior.alinea.is_none(),
            Nivel::Caput | Nivel::Paragrafo(_) => false,
        };
        if detalha {
            lista.pop();
        }
        lista.push(novo);
    }
    lista
}

impl Endereco {
    fn nome(&self) -> String {
        let paragrafo = self.paragrafo.as_ref().map(|p| match p.as_str() {
            "único" => "parágrafo único".to_string(),
            p if p.len() == 1 => format!("§ {p}º"),
            p => format!("§ {p}"),
        });
        let inciso = self.inciso.as_ref().map(|i| format!("inciso {i}"));
        let alinea = self.alinea.as_ref().map(|a| format!("alínea {a}"));
        let partes: Vec<String> = [paragrafo, inciso, alinea].into_iter().flatten().collect();
        if partes.is_empty() {
            "caput".to_string()
        } else {
            partes.join(", ")
        }
    }

    /// Se `outro` é este endereço ou fica dentro dele.
    fn contem(&self, outro: &Endereco) -> bool {
        let igual_ou_livre =
            |meu: &Option<String>, dele: &Option<String>| meu.is_none() || meu == dele;
        self.paragrafo == outro.paragrafo
            && igual_ou_livre(&self.inciso, &outro.inciso)
            && igual_ou_livre(&self.alinea, &outro.alinea)
    }
}

/// Cada linha do artigo com o seu endereço.
fn enderecar(artigo: &str) -> Vec<(Endereco, String)> {
    let mut atual = Endereco::default();
    let mut linhas = Vec::new();
    for linha in artigo.lines() {
        let linha = linha.replace('*', "").trim().to_string();
        if linha.is_empty() {
            continue;
        }
        if let Some(c) = ROTULO.as_ref().and_then(|r| r.captures(&linha)) {
            if let Some(inciso) = c.name("inciso") {
                atual.inciso = Some(inciso.as_str().to_string());
                atual.alinea = None;
            } else if let Some(alinea) = c.name("alinea") {
                atual.alinea = Some(alinea.as_str().to_string());
            } else {
                atual = Endereco {
                    paragrafo: numero_do_paragrafo(&c),
                    ..Default::default()
                };
            }
        }
        linhas.push((atual.clone(), linha));
    }
    linhas
}

/// O texto da parte e do que está dentro dela; vazio se não existe, foi revogada ou vetada.
fn texto_de(linhas: &[(Endereco, String)], alvo: &Endereco) -> Option<String> {
    let (_, primeira) = linhas.iter().find(|(e, _)| e == alvo)?;
    let miolo = ROTULO
        .as_ref()
        .map_or(primeira.as_str().into(), |r| r.replace(primeira, ""));
    let miolo = sem_acento(miolo.trim_matches(|c: char| !c.is_alphabetic())).to_lowercase();
    if miolo.starts_with("revogad") || miolo.starts_with("vetad") {
        return None;
    }
    let dentro = linhas.iter().filter(|(e, _)| alvo.contem(e));
    Some(juntar(dentro.map(|(_, texto)| texto)))
}

/// O começo do artigo ou do parágrafo de que a parte depende ("São nulas as cláusulas que:").
fn contexto(linhas: &[(Endereco, String)], alvo: &Endereco) -> Vec<String> {
    let acima = [
        Endereco::default(),
        Endereco {
            paragrafo: alvo.paragrafo.clone(),
            ..Default::default()
        },
        Endereco {
            alinea: None,
            ..alvo.clone()
        },
    ];
    linhas
        .iter()
        .filter(|(e, _)| e != alvo && acima.contains(e))
        .map(|(_, texto)| texto.clone())
        .collect()
}

fn juntar<'a>(linhas: impl Iterator<Item = &'a String>) -> String {
    linhas.map(String::as_str).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod testes {
    use super::*;

    const ART_22: &str = "O locador é obrigado a:\n\nI - entregar o imóvel;\n\nX - pagar as despesas extraordinárias.\n\n**Parágrafo único.** Despesas extraordinárias são:\n\na) obras de reforma;\n\nb) pintura das fachadas.";
    const ART_51: &str = "São nulas as cláusulas que:\n\nI - isentem o fornecedor;\n\nIV - sejam iníquas;\n\nV - (Vetado);\n\n**§ 1º** Presume-se exagerada a vantagem que:\n\nI - ofende os princípios;\n\nIII - se mostra onerosa.\n\n**§ 3º** *(VETADO)*\n\n**§ 4º-A** É facultado ao consumidor.";

    fn citado(citacao: &str, norma: &str, artigo: &str) -> String {
        match parte_citada(citacao, norma, artigo) {
            Parte::Texto { citado, .. } => citado,
            outra => format!("{outra:?}"),
        }
    }

    #[test]
    fn paragrafo_que_o_artigo_nao_tem() {
        let lei = "Lei 8.245/1991";
        for citacao in [
            "Lei 8.245/1991, art. 22, § 1º",
            "§ 1º do art. 22 da Lei 8.245/1991",
        ] {
            assert_eq!(
                parte_citada(citacao, lei, ART_22),
                Parte::NaoExiste("§ 1º".into())
            );
        }
        let certo = "Lei 8.245/1991, art. 22, parágrafo único, alínea \"b\"";
        assert_eq!(citado(certo, lei, ART_22), "b) pintura das fachadas.");
        assert_eq!(
            parte_citada("Lei 8.245/1991, art. 22", lei, ART_22),
            Parte::Artigo
        );
    }

    #[test]
    fn acha_a_parte_em_qualquer_ordem() {
        for (citacao, esperado) in [
            ("CDC, art. 51, IV", "IV - sejam iníquas;"),
            (
                "art. 51, incisos I e IV, do CDC",
                "I - isentem o fornecedor;\nIV - sejam iníquas;",
            ),
            ("CDC, art. 51, § 1º, III", "III - se mostra onerosa."),
            (
                "inciso III do § 1º do art. 51 do CDC",
                "III - se mostra onerosa.",
            ),
            (
                "CDC, art. 51, IV, e § 1º, I",
                "IV - sejam iníquas;\nI - ofende os princípios;",
            ),
            ("CDC, art. 51, caput", "São nulas as cláusulas que:\nI - isentem o fornecedor;\nIV - sejam iníquas;\nV - (Vetado);"),
            ("CDC, art. 51, § 4º-A", "§ 4º-A É facultado ao consumidor."),
        ] {
            assert_eq!(citado(citacao, "CDC", ART_51), esperado, "{citacao}");
        }
    }

    #[test]
    fn revogado_vetado_ou_ilegivel_nao_passa() {
        for (citacao, parte) in [
            ("CDC, art. 51, V", "inciso V"),
            ("CDC, art. 51, § 3º", "§ 3º"),
            ("CDC, art. 51, § 1º, IV", "§ 1º, inciso IV"),
        ] {
            let esperado = Parte::NaoExiste(parte.into());
            assert_eq!(parte_citada(citacao, "CDC", ART_51), esperado, "{citacao}");
        }
        for citacao in [
            "CDC, arts. 39 e 51, IV",
            "CDC, art. 51, parágrafo primeiro",
            "CDC, art. 51, §§ 1º e 2º",
            "CDC, art. 51, IV, e 39, V",
        ] {
            assert_eq!(
                parte_citada(citacao, "CDC", ART_51),
                Parte::NaoLida,
                "{citacao}"
            );
        }
    }

    #[test]
    fn a_parte_vem_com_o_comeco_do_artigo() {
        let Parte::Texto { inteiro, .. } = parte_citada("CDC, art. 51, § 1º, I", "CDC", ART_51)
        else {
            panic!("não achou")
        };
        assert_eq!(
            inteiro,
            "São nulas as cláusulas que:\n§ 1º Presume-se exagerada a vantagem que:\nI - ofende os princípios;"
        );
    }
}
