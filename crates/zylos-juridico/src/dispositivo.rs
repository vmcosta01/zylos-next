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
    /// O artigo não tem essa parte.
    NaoExiste(String),
    /// O caput não tem o inciso ou a alínea citada, mas um parágrafo tem: a parte citada e onde ela está.
    EmOutroLugar { citada: String, onde: String },
    /// A parte, ou o artigo inteiro ("texto"), foi revogada, vetada ou perdeu a vigência.
    SemVigor(String),
    /// A citação tem algo que não sabemos ler, ou o artigo fala dessa parte num lugar em que não a
    /// reconhecemos: não dá para afirmar nem negar.
    NaoLida,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Nivel {
    Caput,
    Paragrafo(String),
    Inciso(String),
    /// "§ 6º e inciso XXI": o "e" soma o inciso, que costuma ser do caput, e não desse parágrafo.
    IncisoSomado(String),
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
        r"|(?:§|(?i:\bpar[áa]grafo))\s*(?P<par>\d+)\s*[ºo°]?(?:\s*-(?P<letra>[A-Z])\b|(?P<ponto>[A-NP-Z])\b)?",
        r"|(?i:\binciso\s+(?P<minusculo>[ivxlc]+))\b",
        r"|(?:(?i:\bincisos?)\s+)?\b(?P<inciso>[IVXLC]+(?:-[A-Z])?)\b",
        r#"|(?i:\bal[íi]neas?)\s+["“'‘]?(?P<alinea>[a-zA-Z])\b["”'’]?\)?"#,
        // Maiúscula também, menos as que entre aspas podem ser inciso: "I", "V", "X" e "L".
        r#"|["“'‘](?P<aspas>[a-zA-HJKM-UWYZ])["”'’]|\b(?P<fecha>[a-z])\)|,\s*(?P<solta>[a-z])\s*(?:,|$)"#,
    ))
});
/// O que sobra sem ser lido e muda o endereço.
static SOBRA: LazyLock<Option<Regex>> = LazyLock::new(|| {
    regex(
        r"(?i)\d|§|\bart|\binciso|\bal[íi]nea|\bpar[áa]grafo|\bitem\b|\b[b-df-np-z]\b|,\s*[ivxl]{2,}\s*(?:,|$)",
    )
});
/// O começo de um parágrafo, inciso ou alínea. O acervo pode trazer o artigo inteiro numa linha.
static ROTULO: LazyLock<Option<Regex>> = LazyLock::new(|| {
    regex(concat!(
        r"(?P<unico>(?:\bPar[áa]grafo|\bPAR[ÁA]GRAFO|§)\s*(?i:[úu]nico)\b)",
        r"|§\s*(?P<par>\d+)(?:\s*[º°](?P<colada>[A-Z])\b|\s*[ºo°]?",
        r"(?:\s*-(?P<letra>[A-Z])\b|\s*[-–—]?\s*(?P<ponto>[A-Z])\.|\s*[-–—]\s*(?P<talvez>[A-Z])\b)?)",
        r"|\b(?P<inciso>[IVXLC]+(?:-[A-Z])?)\s*[-–—]\s",
        r"|\b(?P<inciso_ponto>[IVXLC]+-[A-Z])\.\s",
        r"|\b(?P<alinea>[a-z])\)\s",
        // "IX todos os julgamentos": o acervo traz incisos sem o traço. `proximo` confere o lugar.
        r"|\b(?P<inciso_nu>[IVXLC]+(?:-[A-Z])?)\s+",
    ))
});

static LINK: LazyLock<Option<Regex>> = LazyLock::new(|| regex(r"\[([^\]\n]*)\]\([^)\s]*\)"));

/// "Art. 21. A alíquota": o começo de outro artigo, com as aspas de quando é a lei alterada.
static OUTRO_ARTIGO: LazyLock<Option<Regex>> = LazyLock::new(|| {
    regex(
        r#"(?P<aspas>["“”'‘]\s*)?\bArt\.\s?(?P<numero>\d[\d.]*(?:[ºo°]?-[A-Z]\b)?)[ºo°]?\.?\s+["“(\[.]*(?:\p{Lu}|\.|§)"#,
    )
});
static ALTERA: LazyLock<Option<Regex>> =
    LazyLock::new(|| regex(r"(?i)\bpassam?\s+a\s+(?:vigorar|viger|ter\s+a\s+seguinte)\b"));
/// A nota no fim do texto: "§ 1º O prazo é de dez dias. (Revogado pela Lei nº 1)". O acervo às vezes
/// perde o rótulo da parte seguinte, e a nota dela gruda nesta: por isso ela só põe em dúvida.
static REVOGADO_NO_FIM: LazyLock<Option<Regex>> = LazyLock::new(|| {
    regex(concat!(
        r"\(\s*Revogad[oa]\b[^()]*\)[\s.;)]*(?:\(+Vig[êe]ncia\)[\s.;)]*)*$",
        r"|\(\s*Vig[êe]ncia\s+encerrada[^()]*\)[\s.;)]*(?:\(+[^()]*\)[\s.;)]*)*$",
    ))
});

/// O texto da lei sem a marcação do Markdown: o acervo traz links, negrito e "a\)".
fn sem_marcacao(texto: &str) -> String {
    // "IV-A [–](url) garantir": o link pode ser só o traço do rótulo.
    let sem_link = |c: &regex::Captures| {
        if c[1].contains(char::is_alphanumeric) {
            format!("({})", &c[1])
        } else {
            c[1].to_string()
        }
    };
    let sem_links = LINK
        .as_ref()
        .map_or(texto.into(), |r| r.replace_all(texto, sem_link));
    sem_links.replace("&gt;", " ").replace(['*', '\\'], "")
}

/// "§§ 1º e 2º" vira "§ 1º e § 2º".
fn abrir_paragrafos(citacao: &str) -> String {
    static LISTA: LazyLock<Option<Regex>> = LazyLock::new(|| {
        regex(
            r"§§\s*\d+\s*[ºo°]?(?:\s*-[A-Z]\b|[A-NP-Z]\b)?(?:(?:\s*,\s*|\s+e\s+)\d+\s*[ºo°]?(?:\s*-[A-Z]\b|[A-NP-Z]\b)?)*",
        )
    });
    static NUMERO: LazyLock<Option<Regex>> = LazyLock::new(|| regex(r"\d+"));
    let (Some(lista), Some(numero)) = (LISTA.as_ref(), NUMERO.as_ref()) else {
        return citacao.to_string();
    };
    let abrir = |c: &regex::Captures| {
        let numeros = c[0].trim_start_matches('§');
        numero.replace_all(numeros, "§ $0").into_owned()
    };
    lista.replace_all(citacao, abrir).into_owned()
}

/// Acha no texto do artigo a parte que a citação aponta. A `citacao` vai inteira ("§ 1º do art. 22
/// da Lei 8.245/1991"), e `norma` é o nome da lei como está nela.
pub fn parte_citada(citacao: &str, norma: &str, artigo: &str) -> Parte {
    let (Some(artigos), Some(sobra)) = (ARTIGOS.as_ref(), SOBRA.as_ref()) else {
        return Parte::NaoLida;
    };
    let sem_norma = abrir_paragrafos(&citacao.replacen(norma, " ", 1));
    let varios = artigos
        .captures(&sem_norma)
        .is_some_and(|c| c[1].to_lowercase().contains(" e ") || c[1].contains(','));
    let sem_artigo = artigos.replace(&sem_norma, " ");
    let Some((niveis, resto)) = ler_niveis(&sem_artigo) else {
        return Parte::NaoLida;
    };
    if sobra.is_match(&resto) || (varios && !niveis.is_empty()) {
        return Parte::NaoLida;
    }
    let artigo = &sem_marcacao(artigo);
    // Depois do começo de outro artigo, o parágrafo já não é deste.
    let proprio = &artigo[..outro_artigo(artigo).map_or(artigo.len(), |(inicio, _)| inicio)];
    let linhas = enderecar(proprio);
    // "[REVOGADO]" no começo vale para o artigo inteiro; "(Vetado)", só se ele não tem mais nada.
    let so_o_caput = linhas.len() == 1 && sem_vigor(sem_numero(proprio));
    if so_o_caput || artigo.trim_start().starts_with("[REVOGADO]") {
        return Parte::SemVigor("texto".to_string());
    }
    if niveis.is_empty() {
        return Parte::Artigo;
    }
    if altera_outra_lei(proprio) {
        return Parte::NaoLida;
    }
    let (mut citado, mut inteiro) = (Vec::new(), Vec::new());
    for alvo in enderecos(&niveis) {
        let texto = match texto_de(&linhas, &alvo) {
            Achado::Vale(texto) => texto,
            Achado::SemVigor => return Parte::SemVigor(alvo.nome()),
            Achado::Duvida => return Parte::NaoLida,
            Achado::Falta if alvo.aparece_solta(artigo, &linhas) => return Parte::NaoLida,
            // Sem ler o § 1º, os incisos dele parecem ser do caput: não dá para negá-los.
            Achado::Falta if alvo.dentro_de_parte_nao_lida(artigo, &linhas) => {
                return Parte::NaoLida
            }
            // Com outro artigo colado ou duas redações, a parte pode ter ficado do lado errado.
            Achado::Falta if tem_mais_de_um_artigo(artigo) => return Parte::NaoLida,
            // O inciso somado a um parágrafo pode ser dele, e não do caput.
            Achado::Falta if niveis.iter().any(|n| matches!(n, Nivel::IncisoSomado(_))) => {
                return Parte::NaoLida
            }
            Achado::Falta => {
                return match alvo.num_paragrafo(&linhas) {
                    Some(onde) => Parte::EmOutroLugar {
                        citada: alvo.nome(),
                        onde: onde.nome(),
                    },
                    None => Parte::NaoExiste(alvo.nome()),
                }
            }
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

/// O artigo como vale hoje: sem o vizinho que o acervo juntou e só com a última versão de cada
/// parágrafo, inciso e alínea. A lei que altera outra fica inteira.
pub fn texto_vigente(artigo: &str) -> String {
    let artigo = sem_marcacao(artigo);
    match outro_artigo(&artigo) {
        _ if altera_outra_lei(&artigo) => artigo,
        Some((_, true)) => artigo,
        Some((inicio, false)) => juntar(enderecar(&artigo[..inicio]).iter().map(|(_, t)| t)),
        None => juntar(enderecar(&artigo).iter().map(|(_, t)| t)),
    }
}

/// O maior número de parágrafo que aparece no texto.
pub(crate) fn maior_paragrafo(texto: &str) -> Option<u32> {
    static NUMERO: LazyLock<Option<Regex>> =
        LazyLock::new(|| regex(r"(?i)(?:§|\bpar[áa]grafo)\s*(\d+)"));
    let numeros = NUMERO.as_ref()?.captures_iter(texto);
    numeros.filter_map(|c| c[1].parse().ok()).max()
}

/// Onde começa outro artigo no mesmo texto, e se ele está entre aspas (a lei que altera outra).
fn outro_artigo(artigo: &str) -> Option<(usize, bool)> {
    let mut proprio = None;
    for c in OUTRO_ARTIGO.as_ref()?.captures_iter(artigo) {
        let antes = &artigo[..c.get(0)?.start()];
        let numero = c.name("numero")?.as_str();
        let entre_aspas = c.name("aspas").is_some();
        if !antes.contains(char::is_alphanumeric) {
            proprio = Some(numero);
        } else if entre_aspas || (Some(numero) != proprio && !remete(antes)) {
            return Some((antes.len(), entre_aspas));
        }
    }
    None
}

/// Se o registro traz outro artigo junto, ou o mesmo artigo mais de uma vez.
fn tem_mais_de_um_artigo(artigo: &str) -> bool {
    let comecos = OUTRO_ARTIGO.iter().flat_map(|r| r.captures_iter(artigo));
    let comecos = comecos.filter(|c| c.get(0).is_some_and(|m| !remete(&artigo[..m.start()])));
    outro_artigo(artigo).is_some() || comecos.count() > 1
}

/// Os outros artigos que o registro traz junto do seu: o número e o texto a partir dele. A lei que
/// altera outra cita artigos dela, que não contam.
pub(crate) fn artigos_colados(texto: &str) -> Vec<(String, String)> {
    if texto.matches("Art.").count() < 2 {
        return Vec::new();
    }
    let texto = sem_marcacao(texto);
    if altera_outra_lei(&texto) {
        return Vec::new();
    }
    let proprio = rotulo_do_artigo(&texto);
    let comecos = OUTRO_ARTIGO.iter().flat_map(|r| r.captures_iter(&texto));
    let comecos: Vec<(String, usize)> = comecos
        .filter(|c| c.name("aspas").is_none())
        .filter_map(|c| {
            let inicio = c.get(0)?.start();
            let numero = c.name("numero")?.as_str().replace(['.', 'º', 'o', '°'], "");
            (!remete(&texto[..inicio])).then_some((numero, inicio))
        })
        .collect();
    let fins = comecos.iter().skip(1).map(|(_, inicio)| *inicio);
    comecos
        .iter()
        .zip(fins.chain([texto.len()]))
        .filter(|((numero, inicio), _)| {
            texto[..*inicio].contains(char::is_alphanumeric) && Some(numero) != proprio.as_ref()
        })
        .map(|((numero, inicio), fim)| (numero.clone(), texto[*inicio..fim].to_string()))
        .collect()
}

/// Se os dois textos do artigo são o mesmo. Num deles pode sobrar um título, como "CAPÍTULO III -
/// DAS ÁREAS"; um parágrafo a mais já é outra redação.
pub(crate) fn mesmo_texto(proprio: &str, colado: &str) -> bool {
    static TITULO: LazyLock<Option<Regex>> = LazyLock::new(|| {
        regex(r"^\W*(?i:cap[íi]tulo|t[íi]tulo|livro|(?:sub)?se[çc][ãa]o)\s[^§]*$")
    });
    let limpo = |t: &str| {
        let t = sem_marcacao(t);
        t.split_whitespace().collect::<Vec<_>>().join(" ")
    };
    let (proprio, colado) = (limpo(proprio), limpo(colado));
    let sobra = colado
        .strip_prefix(&proprio)
        .or_else(|| proprio.strip_prefix(&colado));
    sobra.is_some_and(|sobra| {
        TITULO.as_ref().is_some_and(|r| r.is_match(sobra))
            || ROTULO.as_ref().is_some_and(|r| {
                // O "I" de um título não é começo de inciso.
                let mut rotulos = r.captures_iter(sobra);
                rotulos.all(|c| c.name("inciso_nu").is_some())
            })
    })
}

/// O ano da última lei que mexeu no artigo, pelas notas: "(Redação dada pela Lei nº 1, de 2026)".
pub(crate) fn ano_da_redacao(texto: &str) -> Option<u32> {
    static NOTA: LazyLock<Option<Regex>> = LazyLock::new(|| {
        regex(r"(?i)\((?:reda[çc][ãa]o dada|inclu[íi]d[oa]|acrescid[oa])[^()]*\b(\d{4})\)")
    });
    let texto = sem_marcacao(texto);
    let notas = NOTA.as_ref()?.captures_iter(&texto);
    notas.filter_map(|c| c[1].parse().ok()).max()
}

/// O número no rótulo do começo do texto: "Art. 17-O. As pessoas" é o "17-O". Roda em cada
/// registro ao abrir o acervo; à mão, porque com expressão regular a abertura demorava o dobro.
pub(crate) fn rotulo_do_artigo(texto: &str) -> Option<String> {
    let comeco: String = texto
        .chars()
        .take(80)
        .filter(|c| !matches!(c, '*' | '\\'))
        .collect();
    let comeco = comeco.replace("&gt;", " ");
    let rotulo = comeco.trim_start_matches(|c: char| !c.is_alphabetic());
    let depois = rotulo
        .get(..3)
        .filter(|p| p.eq_ignore_ascii_case("art"))
        .and_then(|_| rotulo.get(3..))?;
    let numero = depois.strip_prefix('.').unwrap_or(depois).trim_start();
    let fim = numero
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(numero.len());
    let (numero, resto) = numero.split_at(fim);
    if !numero.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let resto = resto.trim_start();
    let resto = resto.strip_prefix(['º', 'o', '°']).unwrap_or(resto);
    let resto = resto.strip_prefix('.').unwrap_or(resto);
    let letras = resto.strip_prefix('-').map_or("", |r| {
        let fim = r.find(|c: char| !c.is_alphanumeric()).unwrap_or(r.len());
        &r[..fim]
    });
    let numero = numero.replace('.', "");
    let com_letra = matches!(letras.len(), 1 | 2) && letras.chars().all(|c| c.is_ascii_uppercase());
    Some(if com_letra {
        format!("{numero}-{letras}")
    } else {
        numero
    })
}

fn altera_outra_lei(artigo: &str) -> bool {
    ALTERA.as_ref().is_some_and(|r| r.is_match(artigo))
}

/// Se o texto antes do rótulo o torna menção, como em "na forma do Art. 94".
fn remete(antes: &str) -> bool {
    let antes = antes.trim_end();
    let palavra = antes.rsplit(char::is_whitespace).next().unwrap_or_default();
    antes.ends_with(',') || REMETEM.contains(&palavra.to_lowercase().as_str())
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
            let inciso = inciso.to_uppercase();
            let somado = entre.trim_matches([' ', ',']).eq_ignore_ascii_case("e");
            if somado && matches!(niveis.last(), Some(Nivel::Paragrafo(_))) {
                Nivel::IncisoSomado(inciso)
            } else {
                Nivel::Inciso(inciso)
            }
        } else if let Some(alinea) = alinea {
            Nivel::Alinea(alinea.to_lowercase())
        } else {
            Nivel::Paragrafo(numero_do_paragrafo(&c)?)
        });
    }
    resto.push_str(&texto[fim..]);
    if do_menor_para_o_maior {
        niveis.reverse();
        // Ao contrário, o "e" já não diz a que o inciso se soma.
        for nivel in &mut niveis {
            if let Nivel::IncisoSomado(i) = nivel {
                *nivel = Nivel::Inciso(std::mem::take(i));
            }
        }
    }
    Some((niveis, resto))
}

/// "único", "1" ou "1-A", na citação e no texto da lei.
fn numero_do_paragrafo(c: &regex::Captures) -> Option<String> {
    if c.name("unico").is_some() {
        return Some("único".to_string());
    }
    let numero = c.name("par")?.as_str();
    let letra = c.name("letra").or(c.name("ponto"));
    let letra = letra.map_or(String::new(), |m| {
        format!("-{}", m.as_str().trim_start_matches('-'))
    });
    Some(format!("{numero}{letra}"))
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
            Nivel::IncisoSomado(i) => Endereco {
                inciso: Some(i.clone()),
                ..Default::default()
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
            Nivel::Caput | Nivel::Paragrafo(_) | Nivel::IncisoSomado(_) => false,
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

    /// O mesmo inciso ou alínea dentro de um parágrafo, quando a citação não disse o parágrafo: o
    /// inciso VI do art. 2º da Lei 9.784 é do parágrafo único.
    fn num_paragrafo<'a>(&self, linhas: &'a [(Endereco, String)]) -> Option<&'a Endereco> {
        if self.paragrafo.is_some() || *self == Endereco::default() {
            return None;
        }
        linhas
            .iter()
            .map(|(e, _)| e)
            .find(|e| e.paragrafo.is_some() && e.inciso == self.inciso && e.alinea == self.alinea)
    }

    /// Se o artigo traz o rótulo desta parte num lugar que não soubemos separar.
    fn aparece_solta(&self, artigo: &str, linhas: &[(Endereco, String)]) -> bool {
        let rotulo = match (&self.alinea, &self.inciso, &self.paragrafo) {
            (Some(alinea), ..) => format!(r"\b{alinea}\s*[-–—.)]"),
            (_, Some(inciso), _) => format!(r"(?m)\b{inciso}\s*[-–—.)]|^\s*{inciso}\s"),
            (_, _, Some(p)) if p == "único" => r"(?i)par[áa]grafo\s+[úu]nico".to_string(),
            (_, _, Some(p)) => match p.split_once('-') {
                Some((numero, letra)) => {
                    format!(r"§\s*{numero}\s*[ºo°]?\s*[-–—]?\s*{letra}\b")
                }
                None => format!(r"§\s*{p}(?:\D|$)"),
            },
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

    /// Se o parágrafo ou o inciso em que esta parte fica está no artigo, mas não foi separado.
    fn dentro_de_parte_nao_lida(&self, artigo: &str, linhas: &[(Endereco, String)]) -> bool {
        let paragrafo = Endereco {
            paragrafo: self.paragrafo.clone(),
            ..Default::default()
        };
        let inciso = Endereco {
            alinea: None,
            ..self.clone()
        };
        [paragrafo, inciso].iter().any(|acima| {
            acima != self
                && linhas.iter().all(|(e, _)| e != acima)
                && acima.aparece_solta(artigo, linhas)
        })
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
    let mut linhas: Vec<(Endereco, String)> = Vec::new();
    let guardar = |linhas: &mut Vec<_>, endereco: &Endereco, texto: &str| {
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
        guardar(&mut linhas, &atual, &artigo[inicio..rotulo.start()]);
        // O acervo traz a redação antiga antes da nova: vale a última.
        linhas.retain(|(e, _)| !novo.contem(e));
        inicio = rotulo.start();
        atual = novo;
    }
    guardar(&mut linhas, &atual, &artigo[inicio..]);
    // O parágrafo único que virou § 1º saiu.
    let primeiro = Endereco {
        paragrafo: Some("1".to_string()),
        ..Default::default()
    };
    if matches!(
        texto_de(&linhas, &primeiro),
        Achado::Vale(_) | Achado::Duvida
    ) {
        linhas.retain(|(e, _)| e.paragrafo.as_deref() != Some("único"));
    }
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
    // Entre aspas é o parágrafo da lei alterada, que não é outra versão deste.
    let entre_aspas = linha.trim_end().ends_with(['"', '“']);
    let linha = linha.trim_end_matches([' ', '"', '“', '\t']);
    let linha = [" e", " ou"]
        .iter()
        .find_map(|fim| linha.strip_suffix(fim))
        .unwrap_or(linha)
        .trim_end();
    let abre = linha.is_empty() || linha.ends_with(['.', ';', ':', ')', '”', '"']);
    // Depois de vírgula só vem inciso ou alínea: "art. 212, § 2º" é remissão.
    let abre_item = abre || linha.ends_with(',');
    if let Some(inciso) = c.name("inciso").or_else(|| c.name("inciso_ponto")) {
        let cresce = ordem_do_inciso(inciso.as_str())
            > atual.inciso.as_deref().map_or((0, ""), ordem_do_inciso);
        let repete = atual.inciso.as_deref() == Some(inciso.as_str()) && abre && !entre_aspas;
        return (abre_item && cresce || repete).then(|| Endereco {
            paragrafo: atual.paragrafo.clone(),
            inciso: Some(inciso.as_str().to_string()),
            alinea: None,
        });
    }
    if let Some(inciso) = c.name("inciso_nu") {
        // Sem o traço, só vale o inciso seguinte ao último, depois de ponto e vírgula, ponto ou
        // dois-pontos: "nos incisos I e II do caput" e "Título I" não abrem nada.
        let ordem = ordem_do_inciso(inciso.as_str());
        let ultima = atual.inciso.as_deref().map_or((0, ""), ordem_do_inciso);
        let seguinte = ordem.0 == ultima.0 + 1 || ordem.0 == ultima.0 && ordem.1 > ultima.1;
        // "I e II do caput" e "I a IV do art. 2º" falam de incisos; "I a soberania" é um.
        let mut palavras = depois.split_whitespace();
        let fala_de_incisos = match palavras.next() {
            Some("e" | "ou" | "do" | "deste") => true,
            Some("a" | "ao") => palavras
                .next()
                .is_some_and(|p| p.chars().all(|c| "IVXLC".contains(c))),
            _ => false,
        };
        let frase = depois.starts_with(|c: char| c == '(' || c.is_lowercase()) && !fala_de_incisos;
        return (abre && seguinte && frase).then(|| Endereco {
            paragrafo: atual.paragrafo.clone(),
            inciso: Some(inciso.as_str().to_string()),
            alinea: None,
        });
    }
    if let Some(alinea) = c.name("alinea") {
        let cresce = atual.alinea.as_deref().unwrap_or_default() < alinea.as_str();
        // Só com a nota da lei no fim: "1) a), b); 2) a), b)" repete a letra sem ser outra redação.
        let repete = atual.alinea.as_deref() == Some(alinea.as_str()) && linha.ends_with(')');
        return (abre_item && cresce || repete).then(|| Endereco {
            alinea: Some(alinea.as_str().to_string()),
            ..atual.clone()
        });
    }
    // "§ 2º do art. 5º" continua em minúscula; o parágrafo começa por maiúscula ou parêntese.
    let comeco = depois.trim_start_matches([' ', '.', '-', '–', '—', ':', '"', '“', '\n']);
    let mut frase =
        comeco.starts_with(|c: char| c == '(' || c.is_uppercase() || c.is_ascii_digit());
    let mut paragrafo = numero_do_paragrafo(c)?;
    let ultimo = atual.paragrafo.as_deref().unwrap_or_default();
    if let Some(talvez) = c.name("talvez") {
        // "§ 1º - A União decide" abre o § 1º; depois dele, "§ 1º - A O prazo" é o § 1º-A.
        if frase && ultimo.split('-').next() == Some(paragrafo.as_str()) {
            paragrafo = format!("{paragrafo}-{}", talvez.as_str());
        }
        frase = true;
    } else if let Some(colada) = c.name("colada") {
        // Colada no "º", como em "§ 6ºB (Vetado)", a letra é do número. Em "§ 1ºA lei", não.
        if frase {
            paragrafo = format!("{paragrafo}-{}", colada.as_str());
        }
        frase = true;
    }
    let ordem = ordem_do_paragrafo(&paragrafo);
    let ultima = atual
        .paragrafo
        .as_deref()
        .map_or((0, ""), ordem_do_paragrafo);
    // Um título sem ponto pode vir antes do parágrafo ("Concurso de pessoas § 3º Nas mesmas").
    let palavra = linha.rsplit(' ').next().unwrap_or_default();
    let seguinte = ordem.0 == ultima.0 + 1 && !REMETEM.contains(&palavra);
    let cresce = ordem > ultima && (abre || seguinte);
    let repete = ordem <= ultima && abre && !entre_aspas && ultima.0 > 0;
    (frase && (cresce || repete)).then(|| Endereco {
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
    /// Revogada, vetada ou com a vigência encerrada.
    SemVigor,
    /// Só a nota no fim diz que foi revogada, e ela pode ser da parte seguinte.
    Duvida,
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
    let comecos = [
        "revogad",
        "vetad",
        "vigência encerrada",
        "vigencia encerrada",
    ];
    comecos.iter().any(|c| texto.starts_with(c))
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
    if REVOGADO_NO_FIM.as_ref().is_some_and(|r| r.is_match(miolo)) {
        return Achado::Duvida;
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
            (
                "CDC, art. 51, §§ 1º e 4º-A",
                "§ 1º Presume-se exagerada a vantagem que:\nI - ofende os princípios;\nIII - se mostra onerosa.\n§ 4º-A É facultado ao consumidor.",
            ),
            ("CDC, art. 51, § 4ºA", "§ 4º-A É facultado ao consumidor."),
            ("CDC, art. 51, § 4º-A", "§ 4º-A É facultado ao consumidor."),
        ] {
            assert_eq!(citado(citacao, "CDC", ART_51), esperado, "{citacao}");
        }
    }

    /// 282: no texto atual do acervo, dezenas de incisos da Constituição vêm sem o traço.
    /// 295: o inciso VI do art. 2º da Lei 9.784 é do parágrafo único; a alínea pode vir maiúscula.
    #[test]
    fn inciso_do_paragrafo_e_alinea_maiuscula() {
        let art_2 = "Art. 2º A Administração obedecerá aos princípios da legalidade.\n\nParágrafo único. Serão observados os critérios de:\n\nI - atuação conforme a lei;\n\nII - atendimento a fins gerais;";
        assert_eq!(
            parte_citada("art. 2°, inciso II", "", art_2),
            Parte::EmOutroLugar {
                citada: "inciso II".into(),
                onde: "parágrafo único, inciso II".into()
            }
        );
        let falta = |c: &str| matches!(parte_citada(c, "", art_2), Parte::NaoExiste(_));
        assert!(falta("art. 2º, inciso IX"));
        assert!(falta("art. 2º, § 3º, II"));
        let art_564 = "Art. 564. A nulidade ocorrerá:\n\nIII - por falta de:\n\na) a denúncia;\n\nb) o exame;\n\nc) a nomeação de defensor;";
        for citacao in [
            "art. 564, III, \"C\"",
            "art. 564, III, alínea C",
            "art. 564, III, c",
        ] {
            assert_eq!(
                citado(citacao, "", art_564),
                "c) a nomeação de defensor;",
                "{citacao}"
            );
        }
    }

    #[test]
    fn inciso_sem_traco() {
        let art_93 = "**Art. 93.** Lei complementar disporá sobre o Estatuto da Magistratura, observados os seguintes princípios:\n\nI - ingresso na carreira, mediante concurso, obedecendo-se ao inciso II e às normas;\n\nII promoção de entrância para entrância, atendidas as seguintes normas:\n\na) é obrigatória a promoção do juiz;\n\nb) a promoção pressupõe dois anos;\n\nIII o acesso aos tribunais;\n\nIV (Revogado);";
        for (citacao, esperado) in [
            ("art. 93, I", "I - ingresso na carreira, mediante concurso, obedecendo-se ao inciso II e às normas;"),
            ("art. 93, II, b", "b) a promoção pressupõe dois anos;"),
            ("art. 93, III", "III o acesso aos tribunais;"),
            ("art. 93, IV", "SemVigor(\"inciso IV\")"),
            ("art. 93, V", "NaoExiste(\"inciso V\")"),
        ] {
            assert_eq!(citado(citacao, "", art_93), esperado, "{citacao}");
            // Também com o artigo inteiro numa linha.
            let linha = art_93.replace("\n\n", " ");
            assert_eq!(citado(citacao, "", &linha), esperado, "numa linha: {citacao}");
        }
        // Falar de incisos não abre nenhum.
        let fala = "Art. 2º O prazo corre. I e II do art. 1º não se aplicam. I a IV também não.";
        assert!(matches!(
            parte_citada("art. 2º, II", "", fala),
            Parte::NaoExiste(_)
        ));
        // Fora da ordem, não dá para ter certeza: duvida, em vez de negar.
        let salto = "Art. 3º São bens:\n\nI - os lagos;\n\nIX os terrenos;";
        assert_eq!(parte_citada("art. 3º, IX", "", salto), Parte::NaoLida);
    }

    /// 284: o "e" soma o inciso do caput, e não do parágrafo.
    #[test]
    fn inciso_somado_a_um_paragrafo() {
        let art_37 = "Art. 37. A administração obedecerá ao seguinte:\n\nI - os cargos são acessíveis;\n\nXXI - as obras serão licitadas;\n\n§ 1º A publicidade é educativa:\n\nII - sem nomes;\n\n§ 6º As pessoas jurídicas responderão.";
        assert_eq!(
            citado("art. 37, § 6° e inciso XXI", "", art_37),
            "§ 6º As pessoas jurídicas responderão.\nXXI - as obras serão licitadas;"
        );
        assert_eq!(citado("art. 37, § 1º, II", "", art_37), "II - sem nomes;");
        // O inciso II só existe no § 1º: pode ser dele.
        assert_eq!(
            parte_citada("art. 37, § 1º e inciso II", "", art_37),
            Parte::NaoLida
        );
    }

    /// Artigos como o acervo do PC os guarda: cada um numa linha só, com links no meio.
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
            let falta = matches!(parte, Parte::NaoExiste(_) | Parte::SemVigor(_));
            assert!(falta, "{citacao}: {parte:?}");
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
        let inteiro = Parte::SemVigor("texto".into());
        assert_eq!(parte_citada("art. 9º", "", "Art. 9º (Vetado)."), inteiro);
        let so_o_caput = "Art. 9º (Vetado). § 1º O juiz decide.";
        assert_eq!(parte_citada("art. 9º", "", so_o_caput), Parte::Artigo);
    }

    #[test]
    fn vale_a_ultima_versao_da_parte() {
        let racismo = numa_linha("lei-7716", "20");
        for (citacao, novo, antigo) in [
            (
                "art. 20, § 2º",
                "neste artigo for cometido",
                "previstos no caput",
            ),
            (
                "art. 20, § 3º",
                "No caso do § 2º deste artigo",
                "parágrafo anterior",
            ),
            (
                "art. 20, § 3º, II",
                "eletrônicas ou da publicação",
                "ou televisivas",
            ),
        ] {
            let texto = citado(citacao, "", &racismo);
            assert!(
                texto.contains(novo) && !texto.contains(antigo),
                "{citacao}: {texto}"
            );
            assert!(!texto_vigente(&racismo).contains(antigo), "{citacao}");
        }
        let lc_214 = "Art. 11. O local é o da entrega. § 8º Na hipótese do inciso X, vale o destino.  § 8º [(Revogado).](Lcp227.htm#art181) [(Redação dada pela Lei Complementar nº 227, de 2026)](Lcp227.htm#art174) § 9º Nas aquisições de energia, vale a entrega.";
        let revogado = Parte::SemVigor("§ 8º".into());
        assert_eq!(parte_citada("art. 11, § 8º", "", lc_214), revogado);
        assert!(citado("art. 11, § 9º", "", lc_214).starts_with("§ 9º Nas aquisições"));
    }

    #[test]
    fn rotulo_com_defeito_no_acervo_nao_vira_inexistente() {
        // Lei 9.394/1996: o traço do inciso está dentro de um link.
        let ldb = "Art. 9º A União incumbir-se-á de: IV - estabelecer competências; IV-A [-](Lei13234.htm#art1) estabelecer diretrizes; V - coletar informações;";
        assert_eq!(
            citado("art. 9º, IV-A", "", ldb),
            "IV-A - estabelecer diretrizes;"
        );
        // Lei 4.591/1964: "lncorrem", com L minúsculo, esconde o começo do § 1º.
        let incorporacao = "Art. 65. É crime contra a economia popular. § 1º lncorrem na mesma pena: I - o incorporador; II - o corretor. § 2º O julgamento é do júri.";
        for parte in ["§ 1º", "§ 1º, I", "§ 1º, II", "§ 1º, III"] {
            let lida = parte_citada(&format!("art. 65, {parte}"), "", incorporacao);
            assert_eq!(lida, Parte::NaoLida, "{parte}");
        }
        // Lei 6.880/1980: "II-A." com ponto.
        let militares = "Art. 106. A reforma será aplicada ao militar que: I - atingir a idade; II - for julgado incapaz; II-A. se temporário: a) for julgado inválido; b) for julgado incapaz; III - estiver agregado.";
        assert!(citado("art. 106, II-A, b", "", militares).starts_with("b) for julgado incapaz"));
        for (parte, nome) in [("§ 2º, I", "§ 2º, inciso I"), ("§ 3º, I", "§ 3º, inciso I")]
        {
            let lida = parte_citada(&format!("art. 65, {parte}"), "", incorporacao);
            assert_eq!(lida, Parte::NaoExiste(nome.into()), "{parte}");
        }
    }

    #[test]
    fn nota_de_revogacao_no_fim_do_texto() {
        let artigo = "Art. 9º O prazo é de dez dias. § 1º Conta-se em dobro. (Revogado pela Lei nº 1, de 2020) § 2º O juiz decide. (Redação dada pela Lei nº 1, de 2020)";
        // A nota pode ser do parágrafo seguinte, que perdeu o rótulo: não dá para afirmar.
        assert_eq!(parte_citada("art. 9º, § 1º", "", artigo), Parte::NaoLida);
        assert!(citado("art. 9º, § 2º", "", artigo).starts_with("§ 2º O juiz decide."));
    }

    #[test]
    fn paragrafo_do_artigo_vizinho_nao_serve() {
        let engolido = "Art. 20. A contribuição do empregado é esta. § 1º Os valores serão reajustados. Seção II Da Contribuição Art. 21. A alíquota é de vinte por cento. § 1º (Revogado). § 5º O segurado complementa.";
        assert!(citado("art. 20, § 1º", "", engolido).starts_with("§ 1º Os valores"));
        assert_eq!(parte_citada("art. 20, § 5º", "", engolido), Parte::NaoLida);
        assert!(!texto_vigente(engolido).contains("alíquota"));
        // Na lei que altera outra, o parágrafo entre aspas não é dela.
        let altera = "Art. 1º A Lei nº 1 passa a vigorar assim: “Art. 2º A empresa responde. § 2º O grupo também responde.” (NR) “Art. 4º Conta-se o tempo. § 2º Não se conta a pausa.” (NR)";
        assert_eq!(parte_citada("art. 1º, § 2º", "", altera), Parte::NaoLida);
        assert_eq!(texto_vigente(altera), altera);
    }

    #[test]
    fn registro_com_mais_de_um_artigo_nao_nega() {
        let colado = "Art. 42-A. O plano diretor conterá: I - parâmetros; II - mapeamento. Art. 42-B. Os Municípios deverão: I - demarcar.";
        assert_eq!(parte_citada("art. 42-A, VII", "", colado), Parte::NaoLida);
        assert!(citado("art. 42-A, II", "", colado).starts_with("II - mapeamento"));
        let duas = "Art. 365. O fornecedor recolherá: I - o imposto. Art. 365. O fornecedor e a plataforma recolherão: I - o imposto.";
        assert_eq!(parte_citada("art. 365, II", "", duas), Parte::NaoLida);
        // A remissão a outro artigo não é outro artigo.
        let remissao = "Art. 99. A substituição se dá na forma do Art. 94. § 1º O partido decide.";
        assert_eq!(
            parte_citada("art. 99, § 2º", "", remissao),
            Parte::NaoExiste("§ 2º".into())
        );
    }

    #[test]
    fn outros_artigos_no_mesmo_registro() {
        let numeros =
            |t: &str| -> Vec<String> { artigos_colados(t).into_iter().map(|(n, _)| n).collect() };
        assert_eq!(
            numeros("Art. 52. (Revogado pela EC nº 7.) * Art. 53. À Defensoria cabe orientar. Art. 6º-A. A União paga."),
            ["53", "6-A"]
        );
        for sozinho in [
            "Art. 99. A substituição se dá na forma do Art. 94. Parágrafo único. É livre.",
            "Art. 1º A Lei nº 1 passa a vigorar assim: Art. 2º A empresa responde.",
            "Art. 1º O juiz lerá: “Art. 2º A empresa responde.”",
            "Art. 7º O prazo é de dez dias. Art. 7º O prazo é de vinte dias.",
        ] {
            assert!(numeros(sozinho).is_empty(), "{sozinho}");
        }
    }

    #[test]
    fn colado_igual_ao_proprio() {
        let proprio = "**Art. 21.** A alíquota é de vinte por cento.";
        for (colado, igual) in [
            (
                "Art. 21.  A alíquota é de vinte por cento. Seção II Da Empresa",
                true,
            ),
            (
                "Art. 21. A alíquota é de vinte por cento. § 1º É de onze.",
                false,
            ),
            (
                "Art. 21. A alíquota é de vinte por cento. CAPÍTULO III - DA EMPRESA",
                true,
            ),
            ("Art. 21. A alíquota é de dez por cento.", false),
        ] {
            assert_eq!(mesmo_texto(proprio, colado), igual, "{colado}");
        }
    }

    #[test]
    fn ano_da_ultima_redacao() {
        let texto = "Art. 365. As alíquotas: [(Redação dada pela Lei Complementar nº 227, de 2026)](Lcp227.htm#art174) I - a média. (Incluído pela Lei nº 1, de 2011)";
        assert_eq!(ano_da_redacao(texto), Some(2026));
        assert_eq!(ano_da_redacao("Art. 1º A Lei nº 1, de 2011, vale."), None);
    }

    #[test]
    fn vigencia_encerrada_nao_e_confirmada() {
        // Lei 8.213/1991, art. 60: a medida provisória não virou lei.
        let artigo = "Art. 60. O auxílio será devido. § 1º O prazo é de um mês. (Redação dada pela Medida Provisória nº 1, de 2017) (Vigência encerrada) § 1º O prazo é de dois meses. (Redação dada pela Lei nº 2, de 2017) § 11-C. (Vigência encerrada). § 11-D. O segurado será convocado. (Incluído pela Medida Provisória nº 1, de 2017) [(Vigência encerrada)](Mpv1.htm) (Vide Lei nº 3, de 2018) § 12. O recurso é livre.";
        assert!(citado("art. 60, § 1º", "", artigo).starts_with("§ 1º O prazo é de dois"));
        assert_eq!(
            parte_citada("art. 60, § 11-C", "", artigo),
            Parte::SemVigor("§ 11-C".into())
        );
        assert_eq!(parte_citada("art. 60, § 11-D", "", artigo), Parte::NaoLida);
        assert!(citado("art. 60, § 12", "", artigo).starts_with("§ 12. O recurso"));
    }

    #[test]
    fn rotulo_do_comeco_do_texto() {
        for (texto, rotulo) in [
            ("**Art. 17-O.** Os proprietários", Some("17-O")),
            ("Art. 6º-A. A União", Some("6-A")),
            ("Art. 1.358-O. O condomínio", Some("1358-O")),
            ("&gt; Art. 1o A lei", Some("1")),
            ("Art. 5º - A União", Some("5")),
            ("[Art. 22-B](L1.htm#art22b) As contribuições", Some("22-B")),
            ("ART. 10-A.", Some("10-A")),
            ("Art. 5º-União", Some("5")),
            ("Seção II Art. 5º Todos", None),
            ("Artigo sem número", None),
            ("Art", None),
            ("Todos são iguais", None),
        ] {
            assert_eq!(rotulo_do_artigo(texto).as_deref(), rotulo, "{texto}");
        }
    }

    #[test]
    fn o_que_vigora_nao_e_negado() {
        for (citacao, artigo, comeca) in [
            // O § 1º que veio depois do parágrafo único não vale.
            ("art. 170, parágrafo único", "Art. 170. A ordem econômica observa: Parágrafo único. É livre a atividade. § 1º (Vetado).", "Parágrafo único. É livre"),
            // O próprio número do artigo depois de sobra da página.
            ("art. 853-A, § 1º", "&gt; > Art. 853-A. Qualquer garantia pode ser gerida. § 1º O agente responde.", "§ 1º O agente"),
            ("art. 99, § 2º", "Art. 99. A substituição se dá na forma do Art. 94. Parágrafo único. § 2º O partido decide.", "§ 2º O partido"),
            ("art. 46, § 2º", "Art. 46. O estágio é este. § 2 o A guarda não dispensa o estágio. § 2 o -A. O prazo pode ser prorrogado.", "§ 2 o A guarda"),
            ("art. 46, § 1º", "Art. 46. O estágio é este. § 1º O prazo é um. § 1º - A O prazo é outro. § 1º B. O prazo é o último.", "§ 1º O prazo é um."),
            ("art. 46, § 1º-A", "Art. 46. O estágio é este. § 1º O prazo é um. § 1º - A O prazo é outro. § 1º B. O prazo é o último.", "§ 1º - A O prazo é outro."),
            ("art. 46, § 1º-B", "Art. 46. O estágio é este. § 1º O prazo é um. § 1º - A O prazo é outro. § 1º B. O prazo é o último.", "§ 1º B. O prazo"),
            ("art. 46, § 1º", "Art. 46. O estágio é este. § 1º - A autoridade decide. § 2º - A União paga.", "§ 1º - A autoridade"),
            ("art. 46, § 2º", "Art. 46. O estágio é este. § 1º - A autoridade decide. § 2º - A União paga.", "§ 2º - A União"),
        ] {
            let texto = citado(citacao, "", artigo);
            assert!(texto.starts_with(comeca), "{citacao}: {texto}");
        }
        let eleitoral = "Art. 135. Funcionarão as mesas. § 6º Os tribunais farão ampla divulgação. § 6ºB (VETADO) § 7º A mesa decide.";
        assert!(citado("art. 135, § 6º", "", eleitoral).starts_with("§ 6º Os tribunais"));
        // Sem o "º", a letra solta é o começo da frase.
        let transito = "Art. 100. Nenhum veículo excederá o peso. § 1 O peso é medido. § 2 O Contran regulamentará: I - o eixo. §14 O Prefeito será ouvido.";
        for (parte, comeca) in [
            ("§ 2º", "§ 2 O Contran"),
            ("§ 2º, I", "I - o eixo."),
            ("§ 14", "§14 O Prefeito"),
        ] {
            let texto = citado(&format!("art. 100, {parte}"), "", transito);
            assert!(texto.starts_with(comeca), "{parte}: {texto}");
        }
        let vetado = Parte::SemVigor("§ 6-B".into());
        assert_eq!(parte_citada("art. 135, § 6º-B", "", eleitoral), vetado);
        let altera = "Art. 1º O art. 10 da Lei nº 1 passa a vigorar com esta redação: § 3º A empresa responde.";
        assert_eq!(parte_citada("art. 1º, § 3º", "", altera), Parte::NaoLida);
    }

    #[test]
    fn revogado_vetado_ou_ilegivel_nao_passa() {
        for (citacao, esperado) in [
            ("CDC, art. 51, V", Parte::SemVigor("inciso V".into())),
            ("CDC, art. 51, § 3º", Parte::SemVigor("§ 3º".into())),
            (
                "CDC, art. 51, § 1º, IV",
                Parte::NaoExiste("§ 1º, inciso IV".into()),
            ),
        ] {
            assert_eq!(parte_citada(citacao, "CDC", ART_51), esperado, "{citacao}");
        }
        for citacao in [
            "CDC, art. 51, iv",
            "CDC, arts. 39 e 51, IV",
            "CDC, art. 51, parágrafo primeiro",
            "CDC, art. 51, §§ 1º a 3º",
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
