use crate::limites_pje::Limites;
use crate::pasta_protocolo::{Arquivo, Especie, Papel, Protocolo};
use crate::protocolo::{portao, tipo_da_peca, TipoPeca};
use chrono::NaiveDate;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Gravidade {
    Impede,
    Atencao,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Defeito {
    SemPeticao,
    NumeroDivergente,
    NumeroAusente,
    ParteAusente,
    GrauDivergente,
    PrazoVencido,
    PrazoHoje,
    PrazoNaoInformado,
    SemProcuracao,
    SemGuia,
    AnexoCitadoFalta,
    OutroCliente,
    AcimaDoLimite,
    SemTexto,
    Peca,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Achado {
    pub defeito: Defeito,
    pub gravidade: Gravidade,
    pub texto: String,
}

fn achado(defeito: Defeito, gravidade: Gravidade, texto: String) -> Achado {
    Achado {
        defeito,
        gravidade,
        texto,
    }
}

fn normalizar(texto: &str) -> String {
    let sem = crate::normas::sem_acento(texto);
    let mut saida = String::with_capacity(sem.len());
    let mut espaco = false;
    for c in sem.chars() {
        if c.is_whitespace() {
            if !espaco {
                saida.push(' ');
                espaco = true;
            }
        } else {
            saida.push(c);
            espaco = false;
        }
    }
    saida.trim().to_string()
}

fn linhas_nao_vazias(texto: &str) -> Vec<String> {
    texto
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.to_string())
        .collect()
}

fn texto_peticao(p: &Protocolo) -> String {
    match p.peticao() {
        Some(a) => a.texto.join("\n"),
        None => String::new(),
    }
}

fn primeira_pagina(a: &Arquivo) -> String {
    match a.texto.first() {
        Some(t) => t.clone(),
        None => String::new(),
    }
}

fn tem_palavra(texto_normalizado: &str, termos: &[&str]) -> bool {
    termos.iter().any(|t| {
        // Nome de parte pode acabar em ponto ("S.A."), onde `\b` não serve de borda.
        let re = Regex::new(&format!(r"(?:^|\W){}(?:\W|$)", regex::escape(t)));
        match re {
            Ok(r) => r.is_match(texto_normalizado),
            Err(_) => false,
        }
    })
}

fn anexo_fala_em(anexo: &Arquivo, termos: &[&str]) -> bool {
    let tipo = normalizar(&anexo.tipo_documento);
    let desc = normalizar(&anexo.descricao);
    let primeira = normalizar(&primeira_pagina(anexo));
    tem_palavra(&tipo, termos) || tem_palavra(&desc, termos) || tem_palavra(&primeira, termos)
}

/// O começo da petição são as 40 primeiras linhas: é onde vai o número do próprio processo.
fn conferir_numero(p: &Protocolo, texto: &str, achados: &mut Vec<Achado>) {
    let certo = &p.dados.numero;
    let linhas = linhas_nao_vazias(texto);
    let comeco = linhas[..linhas.len().min(40)].join("\n");
    let numeros: Vec<String> = crate::cnj::no_texto(&comeco)
        .iter()
        .map(|n| n.formatado())
        .collect();
    match numeros.first() {
        None => achados.push(achado(
            Defeito::NumeroAusente,
            Gravidade::Atencao,
            "o número do processo não aparece no começo da petição".to_string(),
        )),
        Some(primeiro) if primeiro == certo => {}
        Some(primeiro) if numeros.contains(certo) => achados.push(achado(
            Defeito::NumeroDivergente,
            Gravidade::Atencao,
            format!("o primeiro número da petição é {primeiro}, mas o processo é {certo}"),
        )),
        Some(primeiro) => achados.push(achado(
            Defeito::NumeroDivergente,
            Gravidade::Impede,
            format!("o número do processo é {certo}, mas a petição começa com {primeiro}"),
        )),
    }
}

fn conferir_partes(p: &Protocolo, texto: &str, achados: &mut Vec<Achado>) {
    let texto_norm = normalizar(texto);
    let representado = normalizar(&p.dados.representado);
    if !representado.is_empty() && !tem_palavra(&texto_norm, &[&representado]) {
        achados.push(achado(
            Defeito::ParteAusente,
            Gravidade::Impede,
            format!(
                "quem é representado, {}, não aparece na petição",
                p.dados.representado
            ),
        ));
    }
    for parte in &p.dados.partes {
        let parte_norm = normalizar(parte);
        if !parte_norm.is_empty() && !tem_palavra(&texto_norm, &[&parte_norm]) {
            achados.push(achado(
                Defeito::ParteAusente,
                Gravidade::Atencao,
                format!("a parte {parte} não aparece na petição"),
            ));
        }
    }
}

fn conferir_grau(p: &Protocolo, texto: &str, achados: &mut Vec<Achado>) {
    let linhas = linhas_nao_vazias(texto);
    let cabecalho: Vec<String> = linhas.iter().take(15).map(|l| normalizar(l)).collect();
    let texto_cabecalho = cabecalho.join(" ");
    let tipo = tipo_da_peca(texto);
    if p.dados.grau == 1 {
        if tipo == TipoPeca::Recurso {
            return;
        }
        if tem_palavra(&texto_cabecalho, &["desembargador", "egregio tribunal"]) {
            achados.push(achado(
                Defeito::GrauDivergente,
                Gravidade::Atencao,
                "o processo é de 1º grau, mas o começo da petição fala em desembargador ou tribunal".to_string(),
            ));
        }
    } else if p.dados.grau == 2
        && tem_palavra(&texto_cabecalho, &["juiz de direito", "vara", "juizado"])
    {
        achados.push(achado(
                Defeito::GrauDivergente,
                Gravidade::Atencao,
                "o processo é de 2º grau, mas o começo da petição fala em juiz de direito, vara ou juizado".to_string(),
            ));
    }
}

fn conferir_prazo(p: &Protocolo, hoje: NaiveDate, achados: &mut Vec<Achado>) {
    match p.dados.prazo {
        Some(prazo) => {
            if prazo < hoje {
                let dias = (hoje - prazo).num_days();
                achados.push(achado(
                    Defeito::PrazoVencido,
                    Gravidade::Impede,
                    format!("o prazo venceu há {dias} dia(s)"),
                ));
            } else if prazo == hoje {
                achados.push(achado(
                    Defeito::PrazoHoje,
                    Gravidade::Atencao,
                    "o prazo é hoje".to_string(),
                ));
            }
        }
        None => {
            if !p.dados.sem_prazo {
                achados.push(achado(
                    Defeito::PrazoNaoInformado,
                    Gravidade::Atencao,
                    "o prazo não foi informado".to_string(),
                ));
            }
        }
    }
}

fn conferir_procuracao(p: &Protocolo, achados: &mut Vec<Achado>) {
    if p.dados.procuracao_nos_autos {
        return;
    }
    let tem = p
        .anexos()
        .any(|a| anexo_fala_em(a, &["procuracao", "substabelecimento"]));
    if !tem {
        achados.push(achado(
            Defeito::SemProcuracao,
            Gravidade::Impede,
            "não há procuração ou substabelecimento entre os anexos".to_string(),
        ));
    }
}

fn conferir_guia(p: &Protocolo, texto: &str, achados: &mut Vec<Achado>) {
    let tipo = tipo_da_peca(texto);
    if tipo != TipoPeca::Inicial && tipo != TipoPeca::Recurso {
        return;
    }
    if p.dados.gratuidade {
        return;
    }
    let tem = p
        .anexos()
        .any(|a| anexo_fala_em(a, &["guia", "custas", "preparo"]));
    if tem {
        return;
    }
    let texto_norm = normalizar(texto);
    if tem_palavra(
        &texto_norm,
        &[
            "gratuidade da justica",
            "justica gratuita",
            "assistencia judiciaria",
        ],
    ) {
        achados.push(achado(
            Defeito::SemGuia,
            Gravidade::Atencao,
            "a petição pede gratuidade, mas não há guia de custas entre os anexos".to_string(),
        ));
    } else {
        achados.push(achado(
            Defeito::SemGuia,
            Gravidade::Impede,
            "não há guia de custas ou preparo entre os anexos".to_string(),
        ));
    }
}

fn numero_anexo(a: &Arquivo, posicao: usize) -> u32 {
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    let re = match R
        .get_or_init(|| Regex::new(r"(?i)\b(?:doc\.?|documento|anexo)\s*(\d{1,3})\b").ok())
    {
        Some(r) => r,
        None => return (posicao + 1) as u32,
    };
    if let Some(m) = re.captures(&a.descricao) {
        if let Some(n) = m.get(1) {
            if let Ok(v) = n.as_str().parse::<u32>() {
                return v;
            }
        }
    }
    (posicao + 1) as u32
}

/// Os números de anexo que a petição cita: "doc. 3", "docs. 2 e 4", "anexos 1, 2 e 5",
/// "docs. 1 a 3". "Anexo 3 da Lei 1.234" é anexo da lei, e número com mais de 3 algarismos não
/// é ordem de anexo.
pub fn citados(texto: &str) -> BTreeSet<u32> {
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    let re = R.get_or_init(|| {
        Regex::new(
            r"(?i)\b(?:docs?\.?|documentos?|anexos?)\s*((?:\d{1,3}\b)(?:\s*(?:,|e|a|-|–)\s*\d{1,3}\b)*)(,?\s+d[aoe]s?\s+(?:lei|decreto|portaria|resolu[cç][aã]o|nr|instru[cç][aã]o|provimento)\b)?",
        )
        .ok()
    });
    let mut saida = BTreeSet::new();
    let Some(re) = re else { return saida };
    for m in re.captures_iter(texto) {
        let (Some(lista), None) = (m.get(1), m.get(2)) else {
            continue;
        };
        let mut anterior: Option<u32> = None;
        let mut faixa = false;
        for pedaco in pedacos(lista.as_str()) {
            let Ok(n) = pedaco.parse::<u32>() else {
                faixa = matches!(pedaco.as_str(), "a" | "A" | "-" | "–");
                continue;
            };
            match anterior {
                Some(de) if faixa && de < n && n - de <= 60 => saida.extend(de..=n),
                _ => {
                    saida.insert(n);
                }
            }
            anterior = Some(n);
            faixa = false;
        }
    }
    saida
}

/// Separa "1 a 3, 5" em números e ligações.
fn pedacos(lista: &str) -> Vec<String> {
    let mut saida: Vec<String> = Vec::new();
    for c in lista.chars().filter(|c| !c.is_whitespace()) {
        match saida.last_mut() {
            Some(u) if c.is_ascii_digit() && u.ends_with(|x: char| x.is_ascii_digit()) => u.push(c),
            _ => saida.push(c.to_string()),
        }
    }
    saida
}

fn conferir_anexos_citados(p: &Protocolo, texto: &str, achados: &mut Vec<Achado>) {
    let presentes: Vec<u32> = p
        .anexos()
        .enumerate()
        .map(|(i, a)| numero_anexo(a, i))
        .collect();
    for n in citados(texto) {
        if !presentes.contains(&n) {
            achados.push(achado(
                Defeito::AnexoCitadoFalta,
                Gravidade::Impede,
                format!("a petição cita o anexo {n}, mas ele não está entre os anexos"),
            ));
        }
    }
}

fn conferir_outro_cliente(p: &Protocolo, achados: &mut Vec<Achado>) {
    let nomes: Vec<String> = std::iter::once(p.dados.representado.clone())
        .chain(p.dados.partes.iter().cloned())
        .map(|n| normalizar(&n))
        .filter(|n| !n.is_empty())
        .collect();
    for a in p.anexos() {
        let texto = a.texto.join("\n");
        let texto_norm = normalizar(&texto);
        let tem_numero_diferente = crate::cnj::no_texto(&texto)
            .iter()
            .any(|n| n.valido() && n.formatado() != p.dados.numero);
        if !tem_numero_diferente {
            continue;
        }
        let tem_nome = nomes.iter().any(|n| tem_palavra(&texto_norm, &[n]));
        if !tem_nome {
            achados.push(achado(
                Defeito::OutroCliente,
                Gravidade::Impede,
                format!(
                    "o anexo {} tem número de processo diferente e não cita nenhuma parte",
                    a.nome_original
                ),
            ));
        } else if texto.chars().count() > 200
            && !tem_palavra(&texto_norm, &["guia", "custas", "preparo"])
        {
            achados.push(achado(
                Defeito::OutroCliente,
                Gravidade::Atencao,
                format!(
                    "o anexo {} tem número de processo diferente",
                    a.nome_original
                ),
            ));
        }
    }
}

/// Tamanho em MB decimal, como o PJe conta, com vírgula e sem zero sobrando.
fn mb(bytes: u64) -> String {
    let texto = format!("{:.2}", bytes as f64 / 1_000_000.0);
    let texto = texto.trim_end_matches('0').trim_end_matches('.');
    format!("{} MB", texto.replace('.', ","))
}

fn conferir_limites(p: &Protocolo, limites: &Limites, achados: &mut Vec<Achado>) {
    for a in p.arquivos.iter() {
        if a.partes.is_empty() {
            achados.push(achado(
                Defeito::AcimaDoLimite,
                Gravidade::Impede,
                format!("o arquivo {} ainda não foi preparado", a.nome_original),
            ));
            continue;
        }
        let limite = limites.de(a.papel, a.especie);
        for parte in &a.partes {
            if parte.bytes > limite.bytes {
                achados.push(achado(
                    Defeito::AcimaDoLimite,
                    Gravidade::Impede,
                    format!(
                        "a parte {} do arquivo {} tem {}, mas o limite é {}, segundo {} de {}",
                        parte.nome,
                        a.nome_original,
                        mb(parte.bytes),
                        mb(limite.bytes),
                        limite.fonte,
                        limite.data
                    ),
                ));
            }
        }
    }
}

fn conferir_sem_texto(p: &Protocolo, achados: &mut Vec<Achado>) {
    for a in p.arquivos.iter() {
        if a.especie != Especie::Pdf {
            continue;
        }
        if a.texto.is_empty() {
            achados.push(achado(
                Defeito::SemTexto,
                Gravidade::Atencao,
                format!("não consegui ler o texto do arquivo {}", a.nome_original),
            ));
            continue;
        }
        let vazias = a.texto.iter().filter(|t| t.trim().is_empty()).count();
        if vazias > 0 {
            achados.push(achado(
                Defeito::SemTexto,
                Gravidade::Atencao,
                format!(
                    "o arquivo {} tem {vazias} página(s) sem texto",
                    a.nome_original
                ),
            ));
        }
    }
}

/// Campos do modelo que ficaram por preencher: "[NOME DO CLIENTE]", "{{valor}}", "XXXX".
/// "[...]" e "[sic]" são citação e não contam.
fn campos_por_preencher(texto: &str) -> BTreeSet<String> {
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    let re = R.get_or_init(|| {
        Regex::new(r"\[\p{Lu}[\p{Lu}\d /ºª.\-]{1,60}\]|\{\{[^{}\n]{1,60}\}\}|\b[Xx]{4,}\b").ok()
    });
    let Some(re) = re else {
        return BTreeSet::new();
    };
    re.find_iter(texto)
        .map(|m| m.as_str().to_string())
        .collect()
}

fn conferir_peca(texto: &str, achados: &mut Vec<Achado>) {
    for campo in campos_por_preencher(texto) {
        achados.push(achado(
            Defeito::Peca,
            Gravidade::Atencao,
            format!("a petição tem um campo por preencher: {campo}"),
        ));
    }
    for problema in portao(texto, None) {
        achados.push(achado(Defeito::Peca, Gravidade::Atencao, problema));
    }
}

pub fn conferir(p: &Protocolo, limites: &Limites, hoje: NaiveDate) -> Vec<Achado> {
    let peticoes: Vec<&Arquivo> = p
        .arquivos
        .iter()
        .filter(|a| a.papel == Papel::Peticao)
        .collect();
    if peticoes.len() != 1 {
        return vec![achado(
            Defeito::SemPeticao,
            Gravidade::Impede,
            if peticoes.is_empty() {
                "não há petição entre os arquivos".to_string()
            } else {
                format!("há {} petições, e deve haver só uma", peticoes.len())
            },
        )];
    }
    let texto = texto_peticao(p);
    let mut achados: Vec<Achado> = Vec::new();
    conferir_numero(p, &texto, &mut achados);
    conferir_partes(p, &texto, &mut achados);
    conferir_grau(p, &texto, &mut achados);
    conferir_prazo(p, hoje, &mut achados);
    conferir_procuracao(p, &mut achados);
    conferir_guia(p, &texto, &mut achados);
    conferir_anexos_citados(p, &texto, &mut achados);
    conferir_outro_cliente(p, &mut achados);
    conferir_limites(p, limites, &mut achados);
    conferir_sem_texto(p, &mut achados);
    conferir_peca(&texto, &mut achados);
    achados.sort_by_key(|a| match a.gravidade {
        Gravidade::Impede => 0,
        Gravidade::Atencao => 1,
    });
    achados
}

#[cfg(test)]
mod testes;
