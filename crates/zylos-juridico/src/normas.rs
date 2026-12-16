//! Nomes de normas: do jeito que aparecem no texto ("Código Civil", "Lei nº 8.078/90", "CDC")
//! para o id da norma no acervo (`codigo-civil`, `cdc`), e as regras que tiram de uma norma o
//! direito de acusar artigo inexistente (edição datada, norma que substituiu outra).

/// Apelido (minúsculo, sem acento) → id da norma no acervo.
///
/// O id é o nome do arquivo `.jsonl` no acervo. Apelido que falta aqui vira ⚠️, nunca 🔴.
pub const ALIASES: &[(&str, &str)] = &[
    ("cf", "constituicao-federal"),
    ("cf/88", "constituicao-federal"),
    ("crfb", "constituicao-federal"),
    ("constituicao federal", "constituicao-federal"),
    ("constituicao da republica", "constituicao-federal"),
    ("constituicao", "constituicao-federal"),
    // Sinônimos federais por extenso: sem eles, "Constituição do Brasil" cairia no ramo dos
    // estados e viraria acusação contra uma citação correta da Carta federal.
    (
        "constituicao da republica federativa do brasil",
        "constituicao-federal",
    ),
    ("constituicao do brasil", "constituicao-federal"),
    ("constituicao brasileira", "constituicao-federal"),
    ("cc", "codigo-civil"),
    ("codigo civil", "codigo-civil"),
    ("lei 10.406", "codigo-civil"),
    ("cpc", "codigo-processo-civil"),
    ("codigo de processo civil", "codigo-processo-civil"),
    ("lei 13.105", "codigo-processo-civil"),
    ("cp", "codigo-penal"),
    ("codigo penal", "codigo-penal"),
    ("cpp", "codigo-processo-penal"),
    ("codigo de processo penal", "codigo-processo-penal"),
    ("cpm", "codigo-penal-militar"),
    ("codigo penal militar", "codigo-penal-militar"),
    ("cppm", "cppm"),
    ("codigo de processo penal militar", "cppm"),
    ("codigo processo penal militar", "cppm"),
    ("ctn", "codigo-tributario"),
    ("codigo tributario nacional", "codigo-tributario"),
    ("lei 5.172", "codigo-tributario"),
    ("clt", "clt"),
    ("consolidacao das leis do trabalho", "clt"),
    ("codigo eleitoral", "codigo-eleitoral"),
    ("codigo florestal", "codigo-florestal"),
    ("ctb", "ctb"),
    ("codigo de transito brasileiro", "ctb"),
    ("codigo de transito", "ctb"),
    ("cdc", "cdc"),
    ("codigo de defesa do consumidor", "cdc"),
    ("lei 8.078", "cdc"),
    ("lei do inquilinato", "lei-inquilinato"),
    ("lei 8.245", "lei-inquilinato"),
    ("lindb", "lindb"),
    ("lei 9.099", "lei-9099"),
    ("lei 6.024", "lei-6024"),
    ("lei 8.987", "lei-8987"),
    ("lei 7.716", "lei-7716"),
    ("resolucao antt 6.033", "antt-res-6033"),
    ("resolucao aneel 1.000", "aneel-ren-1000"),
    ("resolucao anatel 765", "anatel-res-765"),
    ("resolucao ans 465", "ans-rn-465"),
    ("resolucao ans 623", "ans-rn-623"),
    ("lei 12.153", "lei-12153"),
    ("lei 10.259", "lei-10259"),
    ("lei de drogas", "lei-drogas"),
    ("lei 11.343", "lei-drogas"),
    ("lei maria da penha", "maria-da-penha"),
    ("maria da penha", "maria-da-penha"),
    ("lei 11.340", "maria-da-penha"),
    ("lep", "lep"),
    ("lei de execucao penal", "lep"),
    ("lei 7.210", "lep"),
    ("lei 8.072", "crimes-hediondos"),
    ("lei 9.613", "lavagem-dinheiro"),
    ("lei 12.850", "organizacao-criminosa"),
    ("lei 13.869", "abuso-autoridade"),
    ("lei 9.296", "interceptacao"),
    ("lei 7.960", "prisao-temporaria"),
    ("lei 12.016", "mandado-seguranca"),
    ("lei 7.347", "acao-civil-publica"),
    ("lei 4.717", "acao-popular"),
    ("lei 8.429", "improbidade"),
    ("lei de improbidade", "improbidade"),
    ("lei 5.478", "alimentos"),
    ("lei 6.015", "registros-publicos"),
    ("lei 9.307", "arbitragem"),
    ("lei 13.140", "mediacao"),
    ("lei 11.101", "falencias"),
    ("lei 8.009", "bem-familia"),
    ("lei 6.404", "sociedades-anonimas"),
    ("lei 9.656", "planos-saude"),
    ("lei 8.212", "lei-8212"),
    ("lei 8.213", "lei-8213"),
    ("loas", "loas"),
    ("lei 8.742", "loas"),
    ("lei 8.036", "fgts"),
    ("lc 150", "trabalho-domestico"),
    ("lei 11.788", "estagio"),
    ("lei 14.133", "licitacoes"),
    ("lei de licitacoes", "licitacoes"),
    ("lc 101", "lrf"),
    ("lrf", "lrf"),
    ("lei 9.784", "processo-administrativo"),
    ("lei 6.830", "execucao-fiscal"),
    ("lef", "execucao-fiscal"),
    ("lc 87", "lc87-kandir"),
    ("lc 116", "lc116-iss"),
    ("lc 123", "simples"),
    ("eca", "eca"),
    ("lei 8.069", "eca"),
    ("estatuto da crianca e do adolescente", "eca"),
    ("estatuto do idoso", "estatuto-idoso"),
    ("estatuto da pessoa idosa", "estatuto-idoso"),
    ("lei 10.741", "estatuto-idoso"),
    ("lei 13.146", "estatuto-pcd"),
    ("estatuto da pessoa com deficiencia", "estatuto-pcd"),
    ("lei 10.257", "estatuto-cidade"),
    ("estatuto da oab", "estatuto-oab"),
    ("lei 8.906", "estatuto-oab"),
    ("lei 10.826", "estatuto-desarmamento"),
    ("lgpd", "lgpd"),
    ("lei 13.709", "lgpd"),
    ("marco civil da internet", "marco-civil"),
    ("lei 12.965", "marco-civil"),
    ("lai", "lai"),
    ("lei 12.527", "lai"),
    ("ce/es", "constituicao-es"),
    ("lei dos juizados especiais civeis", "lei-9099"),
    ("lei dos juizados especiais", "lei-9099"),
    ("lei dos juizados especiais civeis e criminais", "lei-9099"),
    ("lei da acao civil publica", "acao-civil-publica"),
    ("lei de acao civil publica", "acao-civil-publica"),
    ("lei da acao popular", "acao-popular"),
    ("lei de introducao as normas do direito brasileiro", "lindb"),
    ("lei de introducao ao codigo civil", "lindb"),
    ("lei de execucao fiscal", "execucao-fiscal"),
    ("lei das execucoes fiscais", "execucao-fiscal"),
    ("lei do mandado de seguranca", "mandado-seguranca"),
    ("lei do bem de familia", "bem-familia"),
];

/// Normas que substituíram outra. O acervo guarda só a redação vigente; um artigo que falta
/// pode ter existido na antecessora (citação de precedente antigo é rotina no foro).
const ANTECESSORA: &[(&str, &str)] = &[
    ("codigo-processo-civil", "o CPC/1973 (Lei 5.869/1973)"),
    ("codigo-civil", "o Código Civil de 1916 (Lei 3.071/1916)"),
    ("licitacoes", "a Lei 8.666/1993"),
];

/// Nome do estado (sem acento) → UF, para as constituições estaduais.
const ESTADOS: &[(&str, &str)] = &[
    ("acre", "ac"),
    ("alagoas", "al"),
    ("amapa", "ap"),
    ("amazonas", "am"),
    ("bahia", "ba"),
    ("ceara", "ce"),
    ("goias", "go"),
    ("maranhao", "ma"),
    ("mato grosso do sul", "ms"),
    ("mato grosso", "mt"),
    ("minas gerais", "mg"),
    ("para", "pa"),
    ("paraiba", "pb"),
    ("parana", "pr"),
    ("pernambuco", "pe"),
    ("piaui", "pi"),
    ("rio de janeiro", "rj"),
    ("rio grande do norte", "rn"),
    ("rio grande do sul", "rs"),
    ("rondonia", "ro"),
    ("roraima", "rr"),
    ("santa catarina", "sc"),
    ("sao paulo", "sp"),
    ("sergipe", "se"),
    ("tocantins", "to"),
    ("espirito santo", "es"),
    ("distrito federal", "df"),
];

/// Qualificadores que separam normas diferentes ("Código Penal Militar" ≠ "Código Penal"):
/// a poda do nome nunca passa por cima deles.
const QUALIFICADORES: &[&str] = &[
    "militar",
    "estadual",
    "federal",
    "nacional",
    "complementar",
    "eleitoral",
];

/// Minúsculas e sem os acentos do português.
pub fn sem_acento(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            outro => outro,
        })
        .collect()
}

/// "constituicao do estado de mato grosso do sul" → `constituicao-ms`.
fn resolver_estado(s: &str) -> Option<String> {
    let resto = s.strip_prefix("lei organica do ").or_else(|| {
        let r = s.strip_prefix("constituicao ")?;
        let r = r.strip_prefix("do estado ").unwrap_or(r);
        ["do ", "da ", "de ", "dos ", "das ", "des "]
            .iter()
            .find_map(|p| r.strip_prefix(p))
    })?;
    let mut estados: Vec<&(&str, &str)> = ESTADOS.iter().collect();
    // Nome mais longo primeiro: "mato grosso do sul" antes de "mato grosso".
    estados.sort_by_key(|(nome, _)| std::cmp::Reverse(nome.len()));
    estados
        .into_iter()
        .find(|(nome, _)| resto.starts_with(nome))
        .map(|(_, uf)| format!("constituicao-{uf}"))
}

/// Tira o "nº" (e variações: n., no, n°, º) da frente de um número.
fn sem_numero_ordinal(s: &str) -> &str {
    for p in ["n.º", "n.°", "nº", "n°", "n.", "no", "n", "º", "°", "."] {
        if let Some(r) = s.strip_prefix(p) {
            let r = r.trim_start();
            if r.starts_with(|c: char| c.is_ascii_digit()) {
                return r;
            }
        }
    }
    s
}

/// "lei federal complementar nº 123" → "lc 123"; "lei nº 8.078" → "lei 8.078".
fn normalizar_lei(s: &str) -> String {
    let Some(pos) = s.find("lei ") else {
        return s.to_string();
    };
    let (antes, depois) = s.split_at(pos);
    let mut r = &depois["lei ".len()..];
    r = r.strip_prefix("federal ").unwrap_or(r);
    let complementar = r.starts_with("complementar ");
    if complementar {
        r = &r["complementar ".len()..];
    }
    let r = sem_numero_ordinal(r);
    let lei = if complementar { "lc " } else { "lei " };
    format!("{antes}{lei}{r}")
}

/// "resolucao normativa ans nº 465" → "resolucao ans 465".
fn normalizar_resolucao(s: &str) -> String {
    let Some(r) = s.strip_prefix("resolucao ") else {
        return s.to_string();
    };
    let r = r.strip_prefix("normativa ").unwrap_or(r);
    let Some((agencia, num)) = r.split_once(' ') else {
        return s.to_string();
    };
    if agencia.is_empty() || !agencia.chars().all(|c| c.is_ascii_lowercase()) {
        return s.to_string();
    }
    format!(
        "resolucao {agencia} {}",
        sem_numero_ordinal(num.trim_start())
    )
}

/// "8.078" e "8078" são o mesmo número de lei.
fn sem_ponto_de_milhar(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    c.iter()
        .enumerate()
        .filter(|&(i, ch)| {
            !(*ch == '.'
                && i > 0
                && c[i - 1].is_ascii_digit()
                && c.get(i + 1).is_some_and(char::is_ascii_digit))
        })
        .map(|(_, ch)| *ch)
        .collect()
}

fn busca_alias(cand: &str) -> Option<&'static str> {
    if let Some((_, id)) = ALIASES.iter().find(|(k, _)| *k == cand) {
        return Some(id);
    }
    let liso = sem_ponto_de_milhar(cand);
    ALIASES
        .iter()
        .find(|(k, _)| sem_ponto_de_milhar(k) == liso)
        .map(|(_, id)| *id)
}

/// O id da norma no acervo para o nome como ele aparece no texto, ou `None` (⚠️).
///
/// Poda a cauda do nome palavra a palavra ("Código Civil impede..." → "codigo civil"), até 4
/// vezes, sem nunca passar por cima de um qualificador.
pub fn resolver_alias(bruto: &str) -> Option<String> {
    let mut s = sem_acento(bruto)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    for p in ["da ", "do ", "de ", "na ", "no "] {
        if let Some(r) = s.strip_prefix(p) {
            s = r.to_string();
            break;
        }
    }
    s = normalizar_resolucao(&normalizar_lei(&s));
    // Ano no fim: "/90", "/2021".
    if let Some((cabeca, ano)) = s.rsplit_once('/') {
        if (2..=4).contains(&ano.len()) && ano.chars().all(|c| c.is_ascii_digit()) {
            s = cabeca.to_string();
        }
    }
    if let Some(est) = resolver_estado(&s) {
        return Some(est);
    }
    let mut cand = s.as_str();
    for _ in 0..4 {
        if let Some(id) = busca_alias(cand) {
            return Some(id.to_string());
        }
        let (cabeca, ultima) = cand.rsplit_once(' ')?;
        if QUALIFICADORES.contains(&ultima) {
            return None;
        }
        cand = cabeca;
    }
    None
}

/// O artigo como chave do acervo: maiúsculo, sem espaços e sem o ordinal ("5º", "5o" → "5").
/// O "o" só sai logo depois de um dígito, para não comer a letra de um artigo como "42-O".
pub fn normalizar_artigo(a: &str) -> String {
    let mut out = String::with_capacity(a.len());
    let mut anterior_digito = false;
    for c in a.chars().filter(|c| !c.is_whitespace()) {
        let ordinal = matches!(c, 'º' | '°') || (matches!(c, 'o' | 'O') && anterior_digito);
        if !ordinal {
            out.extend(c.to_uppercase());
        }
        anterior_digito = c.is_ascii_digit();
    }
    out
}

/// As formas do mesmo artigo a procurar no acervo: "1001" ≡ "1.001".
pub fn variantes_milhar(chave: &str) -> Vec<String> {
    let mut v = vec![chave.to_string()];
    let sem_ponto = chave.replace('.', "");
    if sem_ponto != chave {
        v.push(sem_ponto);
    }
    let digitos = chave.chars().take_while(char::is_ascii_digit).count();
    if !chave.contains('.') && digitos >= 4 {
        let (mil, resto) = chave.split_at(digitos - 3);
        v.push(format!("{mil}.{resto}"));
    }
    v
}

/// Constituições estaduais e leis orgânicas são edições datadas: artigo que falta nelas pode
/// ser emenda recente, então nunca vira 🔴.
pub fn eh_edicao_datada(norma: &str) -> bool {
    (norma.starts_with("constituicao-") && norma != "constituicao-federal")
        || norma.starts_with("lom-")
}

/// A norma que esta substituiu, se houver.
pub fn antecessora(norma: &str) -> Option<&'static str> {
    ANTECESSORA
        .iter()
        .find(|(id, _)| *id == norma)
        .map(|(_, a)| *a)
}

/// O número inicial da chave, com ou sem ponto de milhar ("1220-A" → 1220, "3.000" → 3000).
pub fn numero_do_artigo(chave: &str) -> Option<u64> {
    let d: String = chave
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .filter(char::is_ascii_digit)
        .collect();
    d.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(s: &str) -> Option<String> {
        resolver_alias(s)
    }

    #[test]
    fn resolve_siglas_e_nomes() {
        assert_eq!(id("Código Civil").as_deref(), Some("codigo-civil"));
        assert_eq!(id("CDC").as_deref(), Some("cdc"));
        assert_eq!(id("Lei nº 8.078/90").as_deref(), Some("cdc"));
        assert_eq!(id("Lei 8078").as_deref(), Some("cdc"));
        assert_eq!(id("lei complementar 123").as_deref(), Some("simples"));
        assert_eq!(id("Lei Complementar nº 101").as_deref(), Some("lrf"));
        assert_eq!(id("Lei de Drogas").as_deref(), Some("lei-drogas"));
        assert_eq!(
            id("Resolução Normativa ANS nº 465").as_deref(),
            Some("ans-rn-465")
        );
    }

    #[test]
    fn poda_a_cauda_mas_nao_o_qualificador() {
        assert_eq!(id("Código Civil impede").as_deref(), Some("codigo-civil"));
        assert_eq!(
            id("Código Penal Militar").as_deref(),
            Some("codigo-penal-militar")
        );
        // Sem apelido com o qualificador: fora do corpus, nunca o "primo" sem ele.
        assert_eq!(id("Código Penal Eleitoral"), None);
    }

    #[test]
    fn constituicoes_estaduais() {
        assert_eq!(
            id("Constituição do Estado de Mato Grosso do Sul").as_deref(),
            Some("constituicao-ms")
        );
        assert_eq!(
            id("Constituição de Mato Grosso").as_deref(),
            Some("constituicao-mt")
        );
        assert_eq!(
            id("Constituição do Brasil").as_deref(),
            Some("constituicao-federal")
        );
        assert_eq!(
            id("Lei Orgânica do Distrito Federal").as_deref(),
            Some("constituicao-df")
        );
    }

    #[test]
    fn artigo_vira_chave() {
        assert_eq!(normalizar_artigo("5º"), "5");
        assert_eq!(normalizar_artigo("475-j"), "475-J");
        assert_eq!(normalizar_artigo("5o"), "5");
        assert_eq!(normalizar_artigo("42-O"), "42-O");
        assert_eq!(variantes_milhar("1001"), vec!["1001", "1.001"]);
        assert_eq!(variantes_milhar("1.001"), vec!["1.001", "1001"]);
        assert_eq!(numero_do_artigo("1220-A"), Some(1220));
        assert_eq!(numero_do_artigo("3.000"), Some(3000));
    }

    #[test]
    fn edicao_datada_e_antecessora() {
        assert!(eh_edicao_datada("constituicao-es"));
        assert!(eh_edicao_datada("lom-qualquer"));
        assert!(!eh_edicao_datada("constituicao-federal"));
        assert!(antecessora("codigo-processo-civil").is_some());
        assert!(antecessora("cdc").is_none());
    }
}
