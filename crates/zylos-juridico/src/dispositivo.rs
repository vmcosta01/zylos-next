//! O parágrafo, o inciso e a alínea de uma citação, procurados no texto do artigo.
//!
//! O artigo existir não basta: a Lei 8.245/1991 tem o art. 22, mas ele não tem § 1º.

use std::sync::LazyLock;

use regex::Regex;

/// O que a citação aponta dentro do artigo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Parte {
    /// Só o artigo, sem parágrafo, inciso ou alínea.
    Artigo,
    /// O texto da parte citada, com o começo do artigo ou do parágrafo de que ela depende.
    Texto { citado: String, inteiro: String },
    /// O artigo não tem essa parte, ou ela foi revogada ou vetada.
    NaoExiste(String),
    /// A citação tem algo que não sabemos ler, ou o artigo fala dessa parte num lugar em que não a
    /// reconhecemos: não dá para afirmar nem negar.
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
        r"|(?i:\binciso\s+(?P<minusculo>[ivxl]+))\b",
        r"|(?:(?i:\bincisos?)\s+)?\b(?P<inciso>[IVXL]+(?:-[A-Z])?)\b",
        r#"|(?i:\bal[íi]neas?)\s+["“'‘]?(?P<alinea>[a-z])\b["”'’]?\)?"#,
        r#"|["“'‘](?P<aspas>[a-z])["”'’]|\b(?P<fecha>[a-z])\)|,\s*(?P<solta>[a-z])\s*(?:,|$)"#,
    ))
});
/// O que sobra sem ser lido e muda o endereço.
static SOBRA: LazyLock<Option<Regex>> = LazyLock::new(|| {
    regex(r"(?i)\d|§|\bart|\binciso|\bal[íi]nea|\bpar[áa]grafo|\bitem\b|\b[b-df-np-z]\b")
});
/// O começo de um parágrafo, inciso ou alínea. O acervo pode trazer o artigo inteiro numa linha.
static ROTULO: LazyLock<Option<Regex>> = LazyLock::new(|| {
    regex(concat!(
        r"(?P<unico>(?:\bPar[áa]grafo|\bPAR[ÁA]GRAFO|§)\s*(?i:[úu]nico)\b)",
        r"|§\s*(?P<par>\d+)\s*[ºo°]?(?P<letra>-[A-Z]\b)?",
        r"|\b(?P<inciso>[IVXLC]+(?:-[A-Z])?)\s*[-–—]\s",
        r"|\b(?P<alinea>[a-z])\)\s",
    ))
});

static LINK: LazyLock<Option<Regex>> = LazyLock::new(|| regex(r"\[([^\]\n]*)\]\([^)\s]*\)"));

/// O texto da lei sem a marcação do Markdown: o acervo traz links, negrito e "a\)".
fn sem_marcacao(texto: &str) -> String {
    let sem_links = LINK
        .as_ref()
        .map_or(texto.into(), |r| r.replace_all(texto, "($1)"));
    sem_links.replace(['*', '\\'], "")
}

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
    let artigo = &sem_marcacao(artigo);
    let linhas = enderecar(artigo);
    // "[REVOGADO]" no começo vale para o artigo inteiro; "(Vetado)", só se ele não tem mais nada.
    let so_o_caput = linhas.len() == 1 && sem_vigor(sem_numero(artigo));
    if so_o_caput || artigo.trim_start().starts_with("[REVOGADO]") {
        return Parte::NaoExiste("texto".to_string());
    }
    if niveis.is_empty() {
        return Parte::Artigo;
    }
    let (mut citado, mut inteiro) = (Vec::new(), Vec::new());
    for alvo in enderecos(&niveis) {
        let texto = match texto_de(&linhas, &alvo) {
            Achado::Vale(texto) => texto,
            Achado::SemVigor => return Parte::NaoExiste(alvo.nome()),
            Achado::Falta if alvo.aparece_solta(artigo, &linhas) => return Parte::NaoLida,
            Achado::Falta => return Parte::NaoExiste(alvo.nome()),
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
        } else if let Some(inciso) = nome("inciso").or_else(|| nome("minusculo")) {
            Nivel::Inciso(inciso.to_uppercase())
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

    /// Se o artigo traz o rótulo desta parte num lugar que não soubemos separar.
    fn aparece_solta(&self, artigo: &str, linhas: &[(Endereco, String)]) -> bool {
        let rotulo = match (&self.alinea, &self.inciso, &self.paragrafo) {
            (Some(alinea), ..) => format!(r"\b{alinea}\)"),
            (_, Some(inciso), _) => format!(r"\b{inciso}\s*[-–—.)]"),
            (_, _, Some(p)) if p == "único" => r"(?i)par[áa]grafo\s+[úu]nico".to_string(),
            (_, _, Some(p)) => format!(r"§\s*{p}(?:\D|$)"),
            _ => return false,
        };
        let separadas = linhas
            .iter()
            .filter(|(e, _)| match (&self.alinea, &self.inciso) {
                (Some(_), _) => e.alinea == self.alinea,
                (_, Some(_)) => e.inciso == self.inciso && e.alinea.is_none(),
                _ => e.paragrafo == self.paragrafo && e.inciso.is_none() && e.alinea.is_none(),
            });
        regex(&rotulo).is_none_or(|r| r.find_iter(artigo).count() > separadas.count())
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

/// O artigo cortado em caput, parágrafos, incisos e alíneas, cada um com o seu endereço.
fn enderecar(artigo: &str) -> Vec<(Endereco, String)> {
    let mut atual = Endereco::default();
    let mut inicio = 0;
    let mut linhas = Vec::new();
    let mut guardar = |endereco: &Endereco, texto: &str| {
        let texto = texto.split_whitespace().collect::<Vec<_>>().join(" ");
        if !texto.is_empty() {
            linhas.push((endereco.clone(), texto));
        }
    };
    for c in ROTULO.iter().flat_map(|r| r.captures_iter(artigo)) {
        let Some(rotulo) = c.get(0) else { continue };
        let (antes, depois) = (&artigo[..rotulo.start()], &artigo[rotulo.end()..]);
        let Some(novo) = proximo(&atual, &c, antes, depois) else {
            continue;
        };
        guardar(&atual, &artigo[inicio..rotulo.start()]);
        inicio = rotulo.start();
        atual = novo;
    }
    guardar(&atual, &artigo[inicio..]);
    linhas
}

/// As palavras que, antes de "§ 2º", remetem a ele em vez de abri-lo.
const REMETEM: [&str; 17] = [
    "o", "do", "no", "ao", "pelo", "os", "dos", "nos", "aos", "pelos", "deste", "neste", "este",
    "seu", "e", "ou", "com",
];

/// O endereço que o rótulo abre, ou nada se ele é só uma remissão, como em "nos termos do § 2º".
fn proximo(atual: &Endereco, c: &regex::Captures, antes: &str, depois: &str) -> Option<Endereco> {
    let linha = antes.rsplit('\n').next().unwrap_or_default();
    let linha = linha.trim_end_matches([' ', '"', '“', '\t']);
    let linha = [" e", " ou"]
        .iter()
        .find_map(|fim| linha.strip_suffix(fim))
        .unwrap_or(linha)
        .trim_end();
    let abre = linha.is_empty() || linha.ends_with(['.', ';', ':', ')', '”', '"']);
    // Depois de vírgula só vem inciso ou alínea: "art. 212, § 2º" é remissão.
    let abre_item = abre || linha.ends_with(',');
    if let Some(inciso) = c.name("inciso") {
        let cresce = ordem_do_inciso(inciso.as_str())
            > atual.inciso.as_deref().map_or((0, ""), ordem_do_inciso);
        return (abre_item && cresce).then(|| Endereco {
            paragrafo: atual.paragrafo.clone(),
            inciso: Some(inciso.as_str().to_string()),
            alinea: None,
        });
    }
    if let Some(alinea) = c.name("alinea") {
        let cresce = atual.alinea.as_deref().unwrap_or_default() < alinea.as_str();
        return (abre_item && cresce).then(|| Endereco {
            alinea: Some(alinea.as_str().to_string()),
            ..atual.clone()
        });
    }
    // "§ 2º do art. 5º" continua em minúscula; o parágrafo começa por maiúscula ou parêntese.
    let comeco = depois.trim_start_matches([' ', '.', '-', '–', '—', ':', '"', '“', '\n']);
    let frase = comeco.starts_with(|c: char| c == '(' || c.is_uppercase() || c.is_ascii_digit());
    let paragrafo = numero_do_paragrafo(c)?;
    let ordem = ordem_do_paragrafo(&paragrafo);
    let ultima = atual
        .paragrafo
        .as_deref()
        .map_or((0, ""), ordem_do_paragrafo);
    // Um título sem ponto pode vir antes do parágrafo ("Concurso de pessoas § 3º Nas mesmas").
    let palavra = linha.rsplit(' ').next().unwrap_or_default();
    let seguinte = ordem.0 == ultima.0 + 1 && !REMETEM.contains(&palavra);
    let cresce = ordem > ultima && (abre || seguinte);
    (frase && cresce).then(|| Endereco {
        paragrafo: Some(paragrafo),
        ..Default::default()
    })
}

/// "1-A" vem depois do 1 e antes do 2; o parágrafo único é o primeiro.
fn ordem_do_paragrafo(paragrafo: &str) -> (u32, &str) {
    let (numero, letra) = paragrafo.split_once('-').unwrap_or((paragrafo, ""));
    (numero.parse().unwrap_or(1), letra)
}

fn ordem_do_inciso(inciso: &str) -> (u32, &str) {
    let (romano, letra) = inciso.split_once('-').unwrap_or((inciso, ""));
    let valor = |c: char| match c {
        'I' => 1,
        'V' => 5,
        'X' => 10,
        'L' => 50,
        _ => 100,
    };
    let valores: Vec<u32> = romano.chars().map(valor).collect();
    let numero = valores.iter().enumerate().fold(0, |soma, (i, v)| {
        if valores.get(i + 1).is_some_and(|seguinte| seguinte > v) {
            soma - *v as i32
        } else {
            soma + *v as i32
        }
    });
    (numero.unsigned_abs(), letra)
}

enum Achado {
    Vale(String),
    /// Revogada ou vetada.
    SemVigor,
    Falta,
}

/// "Art. 25. (Revogado)" vira "(Revogado)".
fn sem_numero(artigo: &str) -> &str {
    let artigo = artigo.trim_start();
    let numero = artigo.strip_prefix("Art. ");
    numero
        .and_then(|a| a.split_once(' '))
        .map_or(artigo, |(_, resto)| resto)
}

fn sem_vigor(texto: &str) -> bool {
    let texto = texto
        .trim_start_matches(|c: char| !c.is_alphabetic())
        .to_lowercase();
    texto.starts_with("revogad") || texto.starts_with("vetad")
}

/// O texto da parte e do que está dentro dela.
fn texto_de(linhas: &[(Endereco, String)], alvo: &Endereco) -> Achado {
    let Some((_, primeira)) = linhas.iter().find(|(e, _)| e == alvo) else {
        return Achado::Falta;
    };
    let rotulo = ROTULO
        .as_ref()
        .and_then(|r| r.find(primeira))
        .filter(|m| m.start() == 0);
    let miolo = &primeira[rotulo.map_or(0, |m| m.end())..];
    if sem_vigor(miolo) {
        return Achado::SemVigor;
    }
    let dentro = linhas.iter().filter(|(e, _)| alvo.contem(e));
    Achado::Vale(juntar(dentro.map(|(_, texto)| texto)))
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

    /// Cinco artigos como o acervo do PC os guarda: cada um numa linha só, com links no meio.
    fn numa_linha(norma: &str, artigo: &str) -> String {
        include_str!("../tests/dados/artigos-numa-linha.jsonl")
            .lines()
            .map(|linha| serde_json::from_str::<serde_json::Value>(linha).unwrap())
            .find(|j| j["norma"] == norma && j["artigo"] == artigo)
            .map(|j| j["texto"].as_str().unwrap().to_string())
            .unwrap()
    }

    #[test]
    fn le_o_artigo_guardado_numa_linha_so() {
        for (citacao, id, artigo, comeca) in [
            (
                "art. 22, X",
                "lei-inquilinato",
                "22",
                "X - pagar as despesas extra",
            ),
            (
                "art. 22, parágrafo único, a",
                "lei-inquilinato",
                "22",
                "a) obras de reformas",
            ),
            (
                "art. 4º, § 2º",
                "arbitragem",
                "4",
                "§ 2º Nos contratos de adesão",
            ),
            ("art. 51, III", "cdc", "51", "III - transfiram"),
            ("art. 51, § 1º, III", "cdc", "51", "III - se mostra"),
            ("art. 7º, § 3º", "lgpd", "7", "§ 3º O tratamento"),
            ("art. 7º, X", "lgpd", "7", "X - para a proteção do crédito"),
        ] {
            let texto = citado(citacao, "", &numa_linha(id, artigo));
            assert!(texto.starts_with(comeca), "{citacao}: {texto}");
        }
        for (citacao, id, artigo) in [
            ("art. 22, § 1º", "lei-inquilinato", "22"),
            ("art. 4º, § 3º", "arbitragem", "4"),
            ("art. 25", "arbitragem", "25"),
            ("art. 51, V", "cdc", "51"),
            ("art. 7º, § 1º", "lgpd", "7"),
        ] {
            let parte = parte_citada(citacao, "", &numa_linha(id, artigo));
            assert!(matches!(parte, Parte::NaoExiste(_)), "{citacao}: {parte:?}");
        }
    }

    #[test]
    fn remissao_no_texto_nao_abre_paragrafo() {
        let artigo = "Art. 9º O prazo corre nos termos do § 2º do art. 5º e do art. 212, § 2º; e, na forma do § 3º, dobra. § 1º O juiz decide.";
        assert_eq!(citado("art. 9º, § 1º", "", artigo), "§ 1º O juiz decide.");
        // O rótulo aparece solto no texto: não dá para jurar que o parágrafo não existe.
        assert_eq!(parte_citada("art. 9º, § 2º", "", artigo), Parte::NaoLida);
        let falta = Parte::NaoExiste("§ 4º".into());
        assert_eq!(parte_citada("art. 9º, § 4º", "", artigo), falta);
    }

    #[test]
    fn artigo_vetado_inteiro_nao_vale_como_base() {
        let inteiro = Parte::NaoExiste("texto".into());
        assert_eq!(parte_citada("art. 9º", "", "Art. 9º (Vetado)."), inteiro);
        let so_o_caput = "Art. 9º (Vetado). § 1º O juiz decide.";
        assert_eq!(parte_citada("art. 9º", "", so_o_caput), Parte::Artigo);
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
