//! Conversao do acervo publico ctresb/leis (Markdown com cabecalho YAML) para o
//! JSONL que o `zylos citacoes` ja le: pasta `jsonl/<categoria>/<id>.jsonl`, uma
//! linha por dispositivo {"artigo": ..., "texto": ...} + campos novos (F66.5).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use sha2::Digest;

/// Cabecalho YAML simples: so `chave: valor` numa linha; aspas duplas tiradas;
/// booleano fica como texto. Sem `---` inicial, devolve mapa vazio e o texto
/// inteiro como corpo.
pub fn cabecalho(md: &str) -> (BTreeMap<String, String>, &str) {
    let mut mapa = BTreeMap::new();
    let md = md.strip_prefix('\u{FEFF}').unwrap_or(md);
    let Some(resto) = md
        .strip_prefix("---\n")
        .or_else(|| md.strip_prefix("---\r\n"))
    else {
        return (mapa, md);
    };
    let mut fim: Option<usize> = None;
    let mut lido = 0usize;
    for linha in resto.split_inclusive('\n') {
        let conteudo = linha.trim_end();
        if conteudo == "---" {
            fim = Some(lido);
            break;
        }
        if let Some((chave, valor)) = conteudo.split_once(':') {
            let valor = valor.trim().trim_matches('"').to_string();
            mapa.insert(chave.trim().to_string(), valor);
        }
        lido += linha.len();
    }
    match fim {
        Some(i) => {
            let corpo = &resto[i + 3..];
            let corpo = corpo.strip_prefix('\r').unwrap_or(corpo);
            let corpo = corpo.strip_prefix('\n').unwrap_or(corpo);
            (mapa, corpo)
        }
        None => (mapa, resto),
    }
}

/// Um dispositivo convertido. Serializa como uma linha do JSONL.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dispositivo {
    pub artigo: String,
    pub texto: String,
    #[serde(default)]
    pub revogada: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub versao_texto: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fonte: Option<String>,
    /// Caminho do .md no ctresb/leis (referencia auditavel, F66.6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caminho: Option<String>,
    /// Linhas (1-based, inclusivas) do dispositivo no .md.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub linhas: Option<(usize, usize)>,
    /// SHA-256 (hex) do arquivo.md inteiro.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
}

/// Recortes que o usuario escolhe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recorte {
    Constituicao,
    Codigos,
    LeisFederais,
    Sumulas,
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cabecalho_tira_aspas() {
        let md = "---\ntitulo: \"Lei nº 8.078\"\nrevogada: false\n---\n# Lei\n";
        let (mapa, corpo) = cabecalho(md);
        assert_eq!(mapa.get("titulo").unwrap(), "Lei nº 8.078");
        assert_eq!(mapa.get("revogada").unwrap(), "false");
        assert!(corpo.starts_with("# Lei"));
    }

    #[test]
    fn cabecalho_ausente() {
        let md = "# Constituição\n\n**Art. 5º** texto\n";
        let (mapa, corpo) = cabecalho(md);
        assert!(mapa.is_empty());
        assert_eq!(corpo, md);
    }
}

// Tabela CODIGOS: (tipo da norma, número, id da norma no recorte Codigos).
const CODIGOS: &[(&str, &str, &str)] = &[
    ("lei", "10406", "codigo-civil"),
    ("lei", "13105", "codigo-processo-civil"),
    ("decreto-lei", "2848", "codigo-penal"),
    ("decreto-lei", "3689", "codigo-processo-penal"),
    ("decreto-lei", "1001", "codigo-penal-militar"),
    ("decreto-lei", "1002", "cppm"),
    ("lei", "5172", "codigo-tributario"),
    ("decreto-lei", "5452", "clt"),
    ("lei", "4737", "codigo-eleitoral"),
    ("lei", "12651", "codigo-florestal"),
    ("lei", "9503", "ctb"),
    ("lei", "8078", "cdc"),
    ("decreto-lei", "4657", "lindb"),
    ("lei", "8069", "eca"),
];

// Tabela OUTRAS: (tipo, número, id). Tipo "lei" = lei ordinária, "lc" = lei complementar.
const OUTRAS: &[(&str, &str, &str)] = &[
    ("lei", "8245", "lei-inquilinato"),
    ("lei", "9099", "lei-9099"),
    ("lei", "6024", "lei-6024"),
    ("lei", "8987", "lei-8987"),
    ("lei", "7716", "lei-7716"),
    ("lei", "10259", "lei-10259"),
    ("lei", "12153", "lei-12153"),
    ("lei", "8212", "lei-8212"),
    ("lei", "8213", "lei-8213"),
    ("lei", "13709", "lgpd"),
    ("lei", "12965", "marco-civil"),
    ("lei", "11340", "maria-da-penha"),
    ("lei", "12016", "mandado-seguranca"),
    ("lei", "7347", "acao-civil-publica"),
    ("lei", "9307", "arbitragem"),
    ("lei", "8429", "improbidade"),
    ("lei", "11343", "lei-drogas"),
    ("lei", "7210", "lep"),
    ("lei", "14133", "licitacoes"),
    ("lei", "9784", "processo-administrativo"),
    ("lei", "6015", "registros-publicos"),
    ("lei", "11101", "falencias"),
    ("lei", "6404", "sociedades-anonimas"),
    ("lei", "13140", "mediacao"),
    ("lei", "8906", "estatuto-oab"),
    ("lei", "10741", "estatuto-idoso"),
    ("lei", "13146", "estatuto-pcd"),
    ("lei", "10826", "estatuto-desarmamento"),
    ("lei", "10257", "estatuto-cidade"),
    ("lei", "12527", "lai"),
    ("lei", "6830", "execucao-fiscal"),
    ("lei", "8036", "fgts"),
    ("lei", "9656", "planos-saude"),
    ("lei", "8072", "crimes-hediondos"),
    ("lei", "9296", "interceptacao"),
    ("lei", "9613", "lavagem-dinheiro"),
    ("lei", "12850", "organizacao-criminosa"),
    ("lei", "7960", "prisao-temporaria"),
    ("lei", "13869", "abuso-autoridade"),
    ("lei", "4717", "acao-popular"),
    ("lei", "5478", "alimentos"),
    ("lei", "8009", "bem-familia"),
    ("lei", "11788", "estagio"),
    ("lei", "8742", "loas"),
    ("lc", "101", "lrf"),
    ("lc", "123", "simples"),
    ("lc", "116", "lc116-iss"),
    ("lc", "87", "lc87-kandir"),
    ("lc", "150", "trabalho-domestico"),
];

// Algum recorte pedido está na lista?
fn tem(recortes: &[Recorte], r: Recorte) -> bool {
    recortes.contains(&r)
}

// Tipo da norma e se é lei complementar, a partir da pasta no clone.
fn tipo_pasta(caminho: &str) -> Option<(&'static str, bool)> {
    if caminho.contains("/leis-ordinarias/") || caminho.starts_with("leis-ordinarias/") {
        Some(("lei", false))
    } else if caminho.contains("/decretos-lei/") || caminho.starts_with("decretos-lei/") {
        Some(("decreto-lei", false))
    } else if caminho.contains("/leis-complementares/")
        || caminho.starts_with("leis-complementares/")
    {
        Some(("lei", true))
    } else {
        None
    }
}

// Número da norma: só dígitos logo depois do primeiro "-" do nome do arquivo.
fn numero_arquivo(caminho: &str) -> Option<String> {
    let nome = caminho.rsplit('/').next().unwrap_or("");
    let base = nome.strip_suffix(".md").unwrap_or(nome);
    for parte in base.split('-') {
        if !parte.is_empty() && parte.chars().all(|c| c.is_ascii_digit()) {
            return Some(parte.to_string());
        }
    }
    None
}

/// Para onde vai um arquivo do ctresb: (categoria, id da norma), ou None se fica de fora.
pub fn destino(caminho: &str, recortes: &[Recorte]) -> Option<(&'static str, String)> {
    let c = caminho.replace('\\', "/");
    if c.split('/').any(|s| s.starts_with('_')) {
        return None;
    }
    if c.ends_with("constituicao.md") && tem(recortes, Recorte::Constituicao) {
        return Some(("constituicao", "constituicao-federal".to_string()));
    }
    if tem(recortes, Recorte::Sumulas) {
        if c.contains("stj/sumulas") {
            return Some(("sumulas", "stj-sumulas-anotadas".to_string()));
        }
        if c.contains("stf/sumulas-vinculantes") {
            return Some(("sumulas", "stf-sumulas-vinculantes-pdf".to_string()));
        }
        if c.contains("tst/sumulas") {
            return Some(("sumulas", "tst-livro-completo".to_string()));
        }
    }
    let (tipo, lc) = tipo_pasta(&c)?;
    let n = numero_arquivo(&c)?;
    // Código fica só no recorte Codigos, nunca em LeisFederais.
    if let Some((_, _, id)) = CODIGOS.iter().find(|(t, num, _)| *t == tipo && *num == n) {
        return tem(recortes, Recorte::Codigos).then(|| ("codigos", id.to_string()));
    }
    if tipo == "lei" && tem(recortes, Recorte::LeisFederais) {
        let chave = if lc { "lc" } else { "lei" };
        let id = OUTRAS
            .iter()
            .find(|(t, num, _)| *t == chave && *num == n)
            .map(|(_, _, id)| id.to_string())
            .unwrap_or_else(|| format!("{}-{}", chave, n));
        return Some(("federal", id));
    }
    None
}

#[cfg(test)]
mod testes_destino {
    use super::*;

    #[test]
    fn destinos_basicos() {
        let cf = "federal/leis-ordinarias/2002/lei-10406-2002-01-10.md";
        assert_eq!(
            destino(cf, &[Recorte::Codigos]),
            Some(("codigos", "codigo-civil".to_string()))
        );
        assert_eq!(destino(cf, &[Recorte::LeisFederais]), None);

        let avulsa = "federal/leis-ordinarias/1999/lei-99999-1999-01-01.md";
        assert_eq!(
            destino(avulsa, &[Recorte::LeisFederais]),
            Some(("federal", "lei-99999".to_string()))
        );
        assert_eq!(destino(avulsa, &[Recorte::Codigos]), None);

        let dl = "federal/decretos-lei/1969/decreto-lei-99999-1969-12-31.md";
        assert_eq!(
            destino(dl, &[Recorte::LeisFederais, Recorte::Codigos]),
            None
        );

        assert_eq!(
            destino(
                "_fonte/federal/leis-ordinarias/2002/lei-10406-2002-01-10.md",
                &[Recorte::Codigos, Recorte::LeisFederais]
            ),
            None
        );
        assert_eq!(
            destino(
                "federal/decretos-lei/1943/decreto-lei-5452-1943-05-01.md",
                &[Recorte::Codigos]
            ),
            Some(("codigos", "clt".to_string()))
        );
        assert_eq!(
            destino(
                "federal/leis-ordinarias/2018/lei-13709-2018-08-14.md",
                &[Recorte::LeisFederais]
            ),
            Some(("federal", "lgpd".to_string()))
        );
    }

    #[test]
    fn cabecalho_ignora_bom() {
        let md = "\u{FEFF}---\ntipo: lei-complementar\nnumero: 101\n---\n\nCorpo\n";
        let (mapa, corpo) = cabecalho(md);
        assert_eq!(
            mapa.get("tipo").map(String::as_str),
            Some("lei-complementar")
        );
        assert_eq!(mapa.get("numero").map(String::as_str), Some("101"));
        assert_eq!(corpo, "\nCorpo\n");
        assert!(!corpo.contains('\u{FEFF}'));
    }
}

// Trecho a acrescentar (ETAPA 3a): chave do artigo, recorte de artigos e testes.

/// Uma linha que abre artigo devolve (rotulo, resto da linha depois do "**" fechado).
fn abre_artigo(linha: &str) -> Option<(&str, &str)> {
    let resto = linha.strip_prefix("**Art. ")?;
    match resto.find("**") {
        Some(fim) => Some((&resto[..fim], &resto[fim + 2..])),
        None => Some((resto, "")),
    }
}

/// Chave do artigo: sem "Art.", sem ordinal, sem ponto, sem separador de milhar, maiuscula.
fn chave_artigo(rotulo: &str) -> String {
    let mut s = rotulo.trim().to_string();
    if s.get(..4)
        .map(|p| p.eq_ignore_ascii_case("art."))
        .unwrap_or(false)
    {
        s = s[4..].to_string();
    }
    let s = s.trim_end_matches(|c: char| c == '.' || c.is_ascii_whitespace());
    let mut chave = String::new();
    let mut anterior = ' ';
    for c in s.chars() {
        let ordinal = matches!(c, '.' | ' ' | '\u{00BA}' | '\u{00B0}' | '\u{00AA}');
        let letra_ordinal = matches!(c, 'o' | 'O' | 'a' | 'A') && anterior.is_ascii_digit();
        if !ordinal && !letra_ordinal {
            chave.push(c.to_ascii_uppercase());
        }
        anterior = c;
    }
    chave
}

/// (chave, texto, (linha inicial, linha final) 1-based no .md). Primeira chave vence.
fn artigos(corpo: &str, primeira_linha: usize) -> Vec<(String, String, (usize, usize))> {
    let base = primeira_linha.saturating_sub(1);
    let linhas: Vec<&str> = corpo.split('\n').collect();
    let mut saida: Vec<(String, String, (usize, usize))> = Vec::new();
    let mut vistas: Vec<String> = Vec::new();
    let mut i = 0usize;
    while i < linhas.len() {
        let Some((rotulo, resto)) = abre_artigo(linhas[i].trim_start()) else {
            i += 1;
            continue;
        };
        let chave = chave_artigo(rotulo);
        let inicio = i;
        let mut partes: Vec<String> = Vec::new();
        if !resto.trim().is_empty() {
            partes.push(resto.trim().to_string());
        }
        let mut fim = i;
        let mut j = i + 1;
        while j < linhas.len() {
            let t = linhas[j].trim_start();
            if abre_artigo(t).is_some() || t.starts_with('#') {
                break;
            }
            partes.push(linhas[j].trim_end().to_string());
            if !t.trim().is_empty() {
                fim = j;
            }
            j += 1;
        }
        while partes.first().map(|p| p.trim().is_empty()).unwrap_or(false) {
            partes.remove(0);
        }
        while partes.last().map(|p| p.trim().is_empty()).unwrap_or(false) {
            partes.pop();
        }
        if !vistas.contains(&chave) {
            vistas.push(chave.clone());
            saida.push((
                chave,
                partes.join("\n"),
                (base + inicio + 1, base + fim + 1),
            ));
        }
        i = j;
    }
    saida
}

#[cfg(test)]
mod testes_artigos {
    use super::*;

    fn corpo() -> String {
        [
            "### TÍTULO I — DOS DIREITOS DO CONSUMIDOR",
            "**Art. 5º** Do consumidor.",
            "**Parágrafo único.** Equipara-se a consumidor.",
            "",
            "### CAPÍTULO II — DOS PRINCÍPIOS",
            "**Art. 1.001.** Texto do mil e um.",
            "**Art. 4º-A.** Texto do artigo seguido de letra.",
            "**Art. 5º** Duplicado, deve perder.",
        ]
        .join("\n")
    }

    #[test]
    fn chaves_simplificadas_e_primeira_vence() {
        let d = artigos(&corpo(), 1);
        let chaves: Vec<&str> = d.iter().map(|(k, _, _)| k.as_str()).collect();
        assert_eq!(chaves, vec!["5", "1001", "4-A"]);
    }

    #[test]
    fn texto_pega_paragrafo_e_ignora_cabecalho() {
        let d = artigos(&corpo(), 1);
        let art5 = d.iter().find(|(k, _, _)| k == "5").unwrap();
        assert!(art5.1.contains("Parágrafo único"), "texto: {}", art5.1);
        assert!(!art5.1.contains("CAPÍTULO"), "texto: {}", art5.1);
        assert!(!art5.1.contains("Duplicado"), "texto: {}", art5.1);
        assert_eq!(art5.2, (2, 3));
        let d2 = artigos(&corpo(), 11);
        assert_eq!(d2[0].2, (12, 13));
    }
}

/// Converte um .md do acervo ctresb/leis para o par (id da norma, dispositivos).
/// A Constituição devolve duas normas (`constituicao-federal` e `adct`).
pub fn converter(caminho: &str, md: &str) -> Vec<(String, Vec<Dispositivo>)> {
    let sha = hex::encode(sha2::Sha256::digest(md.as_bytes()));
    let ultimo = caminho.rsplit('/').next().unwrap_or(caminho);
    // A divisão em duas normas (preâmbulo + ADCT) fica em converter_constituicao.
    if ultimo == "constituicao.md" {
        return converter_constituicao(caminho, md);
    }
    let (cab, corpo) = cabecalho(md);
    // Linha 1-based do corpo no.md inteiro.
    let primeira_linha = md[..md.len() - corpo.len()].matches('\n').count() + 1;
    let revogada = cab.get("revogada").map(|v| v == "true").unwrap_or(false);
    let versao = cab.get("versao_texto").cloned();
    let fonte = cab.get("fonte").cloned();

    // Súmulas: um arquivo vira um único dispositivo.
    if caminho.contains("stj/sumulas")
        || caminho.contains("stf/sumulas-vinculantes")
        || caminho.contains("tst/sumulas")
    {
        // Sem numero valido (ausente, vazio ou nao numerico) a sumula fica de fora.
        let numero = match cab.get("numero").map(|v| v.trim()) {
            Some(v) if !v.is_empty() && v.chars().all(|c| c.is_ascii_digit()) => v.to_string(),
            _ => return Vec::new(),
        };
        let (id, prefixo) = if caminho.contains("stj/sumulas") {
            ("stj-sumulas-anotadas", "SUM")
        } else if caminho.contains("stf/sumulas-vinculantes") {
            ("stf-sumulas-vinculantes-pdf", "SV")
        } else {
            ("tst-livro-completo", "SUM")
        };
        // Corpo sem o título "#" e com linhas vazias compactadas.
        let texto = corpo
            .lines()
            .filter(|l| !l.starts_with('#'))
            .filter(|l| !l.trim().is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        let artigo = format!("{}-{}", prefixo, numero);
        let ds = vec![Dispositivo {
            artigo,
            texto,
            revogada,
            versao_texto: versao.clone(),
            fonte: fonte.clone(),
            caminho: Some(caminho.to_string()),
            linhas: Some((
                primeira_linha,
                primeira_linha + corpo.lines().count().saturating_sub(1),
            )),
            sha256: Some(sha),
        }];
        return vec![(id.to_string(), ds)];
    }

    // Leis e demais: só entra se o recorte pedido inclui o destino.
    let recortes = [
        Recorte::Constituicao,
        Recorte::Codigos,
        Recorte::LeisFederais,
        Recorte::Sumulas,
    ];
    let Some((_categoria, id)) = destino(caminho, &recortes) else {
        return Vec::new();
    };
    let ds = artigos(corpo, primeira_linha)
        .into_iter()
        .map(|(artigo, texto, linhas)| Dispositivo {
            artigo,
            texto,
            revogada,
            versao_texto: versao.clone(),
            fonte: fonte.clone(),
            caminho: Some(caminho.to_string()),
            linhas: Some(linhas),
            sha256: Some(sha.clone()),
        })
        .collect();
    vec![(id, ds)]
}

#[cfg(test)]
mod testes_converter {
    use super::*;

    #[test]
    fn sumula_stj_vira_sum_1() {
        let md = "---\nnumero: \"1\"\nrevogada: false\nversao_texto: \"compilada\"\nfonte: \"https://x/1\"\n---\n# Súmula 1 do STJ\n\nTexto curto da súmula.\n";
        let saida = converter("jurisprudencia/stj/sumulas/sumula-1.md", md);
        assert_eq!(saida.len(), 1);
        assert_eq!(saida[0].0, "stj-sumulas-anotadas");
        assert_eq!(saida[0].1.len(), 1);
        assert_eq!(saida[0].1[0].artigo, "SUM-1");
        assert!(saida[0].1[0].texto.contains("Texto curto"));
    }

    #[test]
    fn linhas_e_sha256_preenchidos() {
        let md = "---\nnumero: \"8078\"\ntipo: \"Lei Ordinária\"\n---\n# Lei\n\n**Art. 1º** Primeiro artigo.\n\n**Art. 2º** Segundo artigo.\n";
        let saida = converter("federal/leis-ordinarias/1990/lei-8078-1990-09-11.md", md);
        assert_eq!(saida[0].0, "cdc");
        let a = &saida[0].1[0];
        let b = &saida[0].1[1];
        let (i1, f1) = a.linhas.unwrap();
        let (i2, _) = b.linhas.unwrap();
        assert!(i1 >= 5 && f1 >= i1);
        assert!(i2 > f1);
        assert_eq!(
            a.caminho.as_deref(),
            Some("federal/leis-ordinarias/1990/lei-8078-1990-09-11.md")
        );
        assert_eq!(
            a.sha256.as_deref(),
            Some(hex::encode(sha2::Sha256::digest(md.as_bytes())).as_str())
        );
    }

    #[test]
    fn revogada_true_vira_bool() {
        let md =
            "---\nnumero: \"9999\"\nrevogada: true\n---\n# Lei revogada\n\n**Art. 1º** Texto.\n";
        let saida = converter("federal/leis-ordinarias/1999/lei-9999-1999-01-01.md", md);
        assert_eq!(saida[0].0, "lei-9999");
        assert!(saida[0].1[0].revogada);
        assert_eq!(saida[0].1[0].texto, "Texto.");
    }
}

/// Converte o `constituicao.md` (sem cabeçalho YAML) nas duas normas:
/// `constituicao-federal` (antes do ADCT) e `adct` (a partir do cabeçalho do ADCT).
fn converter_constituicao(caminho: &str, md: &str) -> Vec<(String, Vec<Dispositivo>)> {
    let sha256 = hex::encode(sha2::Sha256::digest(md.as_bytes()));
    let linhas_md: Vec<&str> = md.lines().collect();
    // Normalização mínima para comparar o título do ADCT sem acento e em maiúsculas.
    let sem_acento = |texto: &str| -> String {
        texto
            .chars()
            .map(|c| match c {
                'Á' | 'À' | 'Â' | 'Ã' => 'A',
                'É' | 'Ê' => 'E',
                'Í' => 'I',
                'Ó' | 'Ô' | 'Õ' => 'O',
                'Ú' => 'U',
                'Ç' => 'C',
                outro => outro,
            })
            .collect()
    };
    let alvos = "ATO DAS DISPOSICOES CONSTITUCIONAIS TRANSITORIAS";
    // Primeira linha que é cabeçalho de nível 1 com o título do ADCT.
    let corte = linhas_md
        .iter()
        .position(|linha| {
            let limpa = sem_acento(&linha.to_uppercase());
            limpa.starts_with('#') && limpa.contains(alvos)
        })
        .unwrap_or(linhas_md.len());
    let corpo_cf = linhas_md[..corte].join("\n");
    let corpo_adct = linhas_md[corte..].join("\n");
    let monta = |id: &str, corpo: &str, primeira_linha: usize| -> (String, Vec<Dispositivo>) {
        let dispositivos = artigos(corpo, primeira_linha)
            .into_iter()
            .map(|(artigo, texto, linhas)| Dispositivo {
                artigo,
                texto,
                revogada: false,
                versao_texto: Some("compilada (texto vigente)".to_string()),
                fonte: Some("planalto".to_string()),
                caminho: Some(caminho.to_string()),
                linhas: Some(linhas),
                sha256: Some(sha256.clone()),
            })
            .collect();
        (id.to_string(), dispositivos)
    };
    let mut saida = vec![monta("constituicao-federal", &corpo_cf, 1)];
    // O ADCT so entra se houver dispositivos de fato no arquivo.
    let adct = monta("adct", &corpo_adct, corte + 1);
    if !adct.1.is_empty() {
        saida.push(adct);
    }
    saida
}
#[cfg(test)]
#[cfg(test)]
mod testes_constituicao {
    use super::*;
    const MD: &str = concat!(
        "# Constituicao Federal\n",
        "\n",
        "### TITULO I - DOS DIREITOS\n",
        "\n",
        "**Art. 5º** texto do art 5 da constituição\n",
        "\n",
        "**Art. 6º** artigo seguinte da constituição\n",
        "\n",
        "# ATO DAS DISPOSICOES CONSTITUCIONAIS TRANSITORIAS\n",
        "\n",
        "**Art. 5º** texto do art 5 do adct\n",
    );
    fn artigo<'a>(norma: &'a (String, Vec<Dispositivo>), chave: &str) -> &'a Dispositivo {
        norma
            .1
            .iter()
            .find(|d| d.artigo == chave)
            .expect("artigo presente")
    }
    #[test]
    fn constituinte_e_adct_sao_normas_distintas() {
        let saida = converter("constituicao.md", MD);
        assert_eq!(saida.len(), 2, "duas normas: CF e ADCT");
        assert_eq!(saida[0].0, "constituicao-federal");
        assert_eq!(saida[1].0, "adct");
        let cf = artigo(&saida[0], "5");
        let adct = artigo(&saida[1], "5");
        assert!(
            cf.texto.contains("art 5 da constituição"),
            "art. 5 da CF mantém o próprio texto: {}",
            cf.texto
        );
        assert!(adct.texto.contains("art 5 do adct"));
        assert_ne!(cf.texto, adct.texto, "o ADCT não sobrescreve a CF");
        assert!(artigo(&saida[0], "6").texto.contains("artigo seguinte"));
        let esperado_sha = hex::encode(sha2::Sha256::digest(MD.as_bytes()));
        assert_eq!(cf.sha256.as_deref(), Some(esperado_sha.as_str()));
        assert_eq!(cf.linhas, Some((5, 5)), "número de linha no .md inteiro");
        assert_eq!(adct.linhas, Some((11, 11)));
        assert!(!cf.revogada);
        assert_eq!(cf.fonte.as_deref(), Some("planalto"));
    }
}
