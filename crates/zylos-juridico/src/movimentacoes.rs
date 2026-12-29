//! Tipo e prazo sugerido de uma movimentação ou publicação (F85.5). O prazo escrito no teor vale
//! antes do prazo legal do tipo; o que não se encaixa sai "sem sugestão". Tudo aqui é sugestão:
//! quem confere é a pessoa, em [`crate::painel_dia`].

use crate::calendario::Calendario;
use crate::calendario_tribunal;
use crate::djen;
use crate::hashes::sha256_hex;
use crate::normas::sem_acento;
use crate::ordem_teor::{regime, Regime};
use crate::prazo_escrito;
use crate::prazo_teor::{calcular, Conta, MaisCedo, Origem, DO_CITADO, FORA, TAMBEM};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tipo {
    Sentenca,
    Acordao,
    Decisao,
    Despacho,
    Citacao,
    Intimacao,
    Audiencia,
    Transito,
    Decurso,
    Baixa,
    Outra,
}

/// O que se sabe de uma movimentação. `teor` só existe quando veio do Diário.
#[derive(Debug, Clone, Copy, Default)]
pub struct Movimentacao<'a> {
    pub nome: &'a str,
    pub teor: Option<&'a str>,
    pub tribunal: &'a str,
    pub orgao: &'a str,
    pub classe: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContaSugerida {
    pub vencimento: NaiveDate,
    pub como: String,
    pub base: String,
    pub terceiro: Option<String>,
    /// A frase inteira do teor de onde o prazo saiu, para conferir sem procurar.
    #[serde(default)]
    pub frase: Option<String>,
    /// A data que sai se o ponto facultativo contar como dia útil.
    #[serde(default)]
    pub mais_cedo: Option<MaisCedo>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudienciaMarcada {
    pub data: NaiveDate,
    pub hora: Option<String>,
}

/// Sempre sugestão: nunca prazo conferido.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sugestao {
    pub tipo: Tipo,
    pub contas: Vec<ContaSugerida>,
    pub audiencias: Vec<AudienciaMarcada>,
    pub sem_sugestao: Option<String>,
    pub calendario: String,
    pub sem_prazo: Vec<String>,
    pub avisos: Vec<String>,
}

pub fn classificar(nome: &str) -> Tipo {
    let n = sem_acento(nome);
    if n.starts_with("conclusos")
        || n.starts_with("concluso")
        || n.starts_with("juntada de peticao")
        || n.starts_with("juntada de certidao")
        || n.starts_with("recebidos os autos")
        || n.starts_with("remetidos")
        || n.starts_with("distribuido")
        || n.starts_with("expedicao de certidao")
    {
        return Tipo::Outra;
    }
    if n.contains("audiencia") {
        return Tipo::Audiencia;
    }
    if n.contains("transitad") || n.contains("transito em julgado") {
        return Tipo::Transito;
    }
    if n.contains("decorrido prazo") || n.contains("decurso de prazo") {
        return Tipo::Decurso;
    }
    if n.contains("arquivado definitivamente")
        || n.contains("baixa definitiva")
        || n.contains("arquivamento definitivo")
    {
        return Tipo::Baixa;
    }
    if n.contains("embargos de declaracao")
        && (n.contains("acolhid") || n.contains("rejeitad") || n.contains("provid"))
    {
        return Tipo::Decisao;
    }
    if tem_palavra(&n, "citacao") {
        return Tipo::Citacao;
    }
    if n.contains("acordao")
        || n.starts_with("conhecido o recurso")
        || n.starts_with("nao conhecido o recurso")
        || n.starts_with("conhecido em parte")
    {
        return Tipo::Acordao;
    }
    if n.contains("sentenca")
        || n.starts_with("julgado")
        || n.starts_with("julgada")
        || n.starts_with("extinto o processo")
        || n.starts_with("extinta a")
        || n.starts_with("homologada a transacao")
        || n.starts_with("homologado o")
    {
        return Tipo::Sentenca;
    }
    if n.contains("decisao")
        || n.contains("decisoes")
        || n.contains("concedida")
        || n.contains("concedido")
        || n.contains("deferid")
        || n.contains("indeferid")
        || n.contains("liminar")
        || n.contains("tutela")
    {
        return Tipo::Decisao;
    }
    if n.contains("despacho") {
        return Tipo::Despacho;
    }
    if n.contains("intimacao") || n.contains("publicad") || n.contains("disponibilizad") {
        return Tipo::Intimacao;
    }
    Tipo::Outra
}

fn tem_palavra(texto: &str, palavra: &str) -> bool {
    texto
        .split(|c: char| !c.is_alphanumeric())
        .any(|p| p == palavra)
}

fn data_no_texto(texto: &str) -> Option<NaiveDate> {
    for trecho in texto.split(|c: char| !c.is_ascii_digit() && c != '/') {
        if let Some(data) = data_dd_mm_aaaa(trecho) {
            return Some(data);
        }
    }
    None
}

fn data_dd_mm_aaaa(trecho: &str) -> Option<NaiveDate> {
    let partes: Vec<&str> = trecho.split('/').collect();
    if partes.len() != 3 {
        return None;
    }
    let dia: u32 = partes[0].parse().ok()?;
    let mes: u32 = partes[1].parse().ok()?;
    let ano: i32 = partes[2].parse().ok()?;
    NaiveDate::from_ymd_opt(ano, mes, dia)
}

fn hora_no_texto(texto: &str) -> Option<String> {
    for trecho in texto.split(|c: char| !c.is_ascii_digit() && c != ':') {
        let Some((hora, minuto)) = trecho.trim_matches(':').split_once(':') else {
            continue;
        };
        let (Ok(hora), Ok(minuto)) = (hora.parse::<u32>(), minuto.parse::<u32>()) else {
            continue;
        };
        if hora <= 23 && minuto <= 59 {
            return Some(format!("{hora:02}:{minuto:02}"));
        }
    }
    None
}

fn datas_da_intimacao(m: &Movimentacao<'_>, data: NaiveDate, cal: &Calendario) -> djen::Datas {
    let nome = sem_acento(m.nome);
    if let Some(d) = data_no_texto(&nome) {
        if nome.contains("publicad") {
            return djen::Datas {
                disponibilizacao: d,
                publicacao: d,
                inicio_prazo: cal.proximo_util(d),
            };
        }
        if nome.contains("disponibilizad") {
            return djen::datas(d, cal);
        }
    }
    if nome.contains("disponibilizad") {
        return djen::datas(data, cal);
    }
    djen::Datas {
        disponibilizacao: data,
        publicacao: data,
        inicio_prazo: cal.proximo_util(data),
    }
}

fn base_da_conta(escrito: bool, como: &str, regime: Regime) -> String {
    if !escrito {
        return ultimo_parenteses(como).unwrap_or_default();
    }
    match regime {
        Regime::Comum | Regime::Juizado => {
            "prazo fixado pelo juiz (art. 218, § 1º, do CPC)".to_string()
        }
        Regime::Trabalhista => "prazo fixado pelo juiz (art. 775 da CLT)".to_string(),
        Regime::Penal => "prazo escrito no teor (art. 798 do CPP)".to_string(),
        Regime::Eleitoral => {
            "prazo escrito no teor (art. 7º da Resolução TSE 23.478/2016)".to_string()
        }
    }
}

fn ultimo_parenteses(texto: &str) -> Option<String> {
    let inicio = texto.rfind('(')?;
    let fim = texto[inicio..].find(')')?;
    let conteudo = texto[inicio + 1..inicio + fim].trim();
    if conteudo.is_empty() {
        return None;
    }
    Some(conteudo.to_string())
}

fn conta_de(conta: &Conta, regime: Regime) -> ContaSugerida {
    ContaSugerida {
        vencimento: conta.vencimento,
        como: conta.como.clone(),
        base: base_da_conta(conta.escrito, &conta.como, regime),
        terceiro: conta.terceiro.clone(),
        frase: conta.frase.clone(),
        mais_cedo: conta.mais_cedo.clone(),
    }
}

fn conta_pelo_tipo(
    inicio: NaiveDate,
    cal: &Calendario,
    dias: u32,
    como: &str,
    base: &str,
) -> ContaSugerida {
    ContaSugerida {
        vencimento: cal.vencimento(inicio, dias),
        como: como.to_string(),
        base: base.to_string(),
        terceiro: None,
        frase: None,
        mais_cedo: None,
    }
}

/// Citação feita pelo sistema. Mandado, carta e aviso de recebimento seguem a
/// juntada, mesmo quando o papel é digital.
fn citacao_eletronica(nome: &str) -> bool {
    nome.contains("eletronic")
        && !["mandado", "aviso de recebimento", "carta"]
            .iter()
            .any(|meio| nome.contains(meio))
}

/// `depois` é o primeiro dia útil depois da confirmação. O dia do começo é o quinto (art. 231, IX,
/// do CPC); os 15 dias da contestação contam do dia útil seguinte a ele.
fn conta_da_citacao_eletronica(depois: NaiveDate, cal: &Calendario) -> ContaSugerida {
    let comeco = cal.vencimento(depois, 5);
    conta_pelo_tipo(
        cal.proximo_util(comeco),
        cal,
        15,
        "contestação, pela citação eletrônica",
        "arts. 231, IX, e 335 do CPC",
    )
}

fn citacao_eletronica_por_data(
    nome: &str,
    inicio: NaiveDate,
    cal: &Calendario,
) -> (Vec<ContaSugerida>, Option<String>, Vec<String>) {
    if !nome.contains("confirmad") || tem_palavra(nome, "nao") {
        return (
            Vec::new(),
            Some(
                "citação eletrônica: o prazo começa no quinto dia útil depois da confirmação do recebimento (art. 231, IX, do CPC)"
                    .to_string(),
            ),
            Vec::new(),
        );
    }
    (
        vec![conta_da_citacao_eletronica(inicio, cal)],
        None,
        vec![
            "confira se a data é a da confirmação do recebimento".to_string(),
            "se há audiência de conciliação, o prazo conta dela".to_string(),
        ],
    )
}

fn contas_por_tipo(
    tipo: Tipo,
    m: &Movimentacao<'_>,
    datas: &djen::Datas,
    cal: &Calendario,
    regime: Regime,
) -> (Vec<ContaSugerida>, Option<String>, Vec<String>) {
    let inicio = datas.inicio_prazo;
    match tipo {
        Tipo::Sentenca => match regime {
            Regime::Comum => (
                vec![
                    conta_pelo_tipo(
                        inicio,
                        cal,
                        5,
                        "embargos de declaração",
                        "art. 1.023 do CPC",
                    ),
                    conta_pelo_tipo(inicio, cal, 15, "apelação", "art. 1.003, § 5º, do CPC"),
                ],
                None,
                Vec::new(),
            ),
            Regime::Juizado => (
                vec![
                    conta_pelo_tipo(
                        inicio,
                        cal,
                        5,
                        "embargos de declaração",
                        "art. 49 da Lei 9.099/1995",
                    ),
                    conta_pelo_tipo(
                        inicio,
                        cal,
                        10,
                        "recurso inominado",
                        "art. 42 da Lei 9.099/1995",
                    ),
                ],
                None,
                Vec::new(),
            ),
            Regime::Trabalhista => (
                vec![
                    conta_pelo_tipo(
                        inicio,
                        cal,
                        5,
                        "embargos de declaração",
                        "art. 897-A da CLT",
                    ),
                    conta_pelo_tipo(inicio, cal, 8, "recurso ordinário", "art. 895 da CLT"),
                ],
                None,
                Vec::new(),
            ),
            Regime::Penal | Regime::Eleitoral => (
                Vec::new(),
                Some(format!(
                    "o regime {} não segue os prazos do CPC: leia o ato",
                    nome_regime(regime)
                )),
                Vec::new(),
            ),
        },
        Tipo::Acordao => match regime {
            Regime::Comum => (
                vec![
                    conta_pelo_tipo(
                        inicio,
                        cal,
                        5,
                        "embargos de declaração",
                        "art. 1.023 do CPC",
                    ),
                    conta_pelo_tipo(
                        inicio,
                        cal,
                        15,
                        "recurso especial ou extraordinário",
                        "art. 1.003, § 5º, do CPC",
                    ),
                ],
                None,
                Vec::new(),
            ),
            Regime::Juizado => (
                vec![
                    conta_pelo_tipo(
                        inicio,
                        cal,
                        5,
                        "embargos de declaração",
                        "art. 49 da Lei 9.099/1995",
                    ),
                    conta_pelo_tipo(
                        inicio,
                        cal,
                        15,
                        "recurso extraordinário",
                        "art. 1.003, § 5º, do CPC",
                    ),
                ],
                None,
                Vec::new(),
            ),
            Regime::Trabalhista => (
                vec![
                    conta_pelo_tipo(
                        inicio,
                        cal,
                        5,
                        "embargos de declaração",
                        "art. 897-A da CLT",
                    ),
                    conta_pelo_tipo(
                        inicio,
                        cal,
                        8,
                        "recurso de revista",
                        "art. 6º da Lei 5.584/1970",
                    ),
                ],
                None,
                Vec::new(),
            ),
            Regime::Penal | Regime::Eleitoral => (
                Vec::new(),
                Some(format!(
                    "o regime {} não segue os prazos do CPC: leia o ato",
                    nome_regime(regime)
                )),
                Vec::new(),
            ),
        },
        Tipo::Decisao => {
            if embargos_declaracao_julgados(m.nome) || m.teor.is_some_and(julga_embargos_declaracao)
            {
                match regime {
                    Regime::Comum => (
                        vec![
                            conta_pelo_tipo(
                                inicio,
                                cal,
                                5,
                                "embargos de declaração",
                                "art. 1.023 do CPC",
                            ),
                            conta_pelo_tipo(
                                inicio,
                                cal,
                                15,
                                "recurso contra a decisão embargada",
                                "arts. 1.026 e 1.003, § 5º, do CPC",
                            ),
                        ],
                        None,
                        Vec::new(),
                    ),
                    _ => (
                        Vec::new(),
                        Some(
                            "embargos de declaração julgados fora do regime comum: leia o ato"
                                .to_string(),
                        ),
                        Vec::new(),
                    ),
                }
            } else {
                match regime {
                    Regime::Comum => (
                        vec![
                            conta_pelo_tipo(
                                inicio,
                                cal,
                                5,
                                "embargos de declaração",
                                "art. 1.023 do CPC",
                            ),
                            conta_pelo_tipo(
                                inicio,
                                cal,
                                15,
                                "agravo de instrumento",
                                "arts. 1.015 e 1.003, § 5º, do CPC",
                            ),
                        ],
                        None,
                        vec!["o agravo só cabe nos casos do art. 1.015 do CPC".to_string()],
                    ),
                    Regime::Juizado => (
                        Vec::new(),
                        Some(
                            "em regra não há recurso imediato de decisão no juizado: leia o ato"
                                .to_string(),
                        ),
                        Vec::new(),
                    ),
                    Regime::Trabalhista => (
                        Vec::new(),
                        Some(
                            "decisão no trabalho: leia o ato (art. 893, § 1º, da CLT)".to_string(),
                        ),
                        Vec::new(),
                    ),
                    Regime::Penal | Regime::Eleitoral => (
                        Vec::new(),
                        Some(format!(
                            "o regime {} não segue os prazos do CPC: leia o ato",
                            nome_regime(regime)
                        )),
                        Vec::new(),
                    ),
                }
            }
        }
        Tipo::Citacao => {
            if regime != Regime::Comum {
                return (
                    Vec::new(),
                    Some(format!(
                        "citação no regime {} não segue os prazos do CPC: leia o ato",
                        nome_regime(regime)
                    )),
                    Vec::new(),
                );
            }
            let nome = sem_acento(m.nome);
            if citacao_eletronica(&nome) {
                return citacao_eletronica_por_data(&nome, inicio, cal);
            }
            let feita = (nome.contains("juntada") || nome.contains("cumprid"))
                && !nome.contains("nao cumprid")
                && !nome.contains("negativ");
            if !feita {
                return (
                    Vec::new(),
                    Some(
                        "citação ainda não cumprida: o prazo começa quando ela for cumprida"
                            .to_string(),
                    ),
                    Vec::new(),
                );
            }
            (
                vec![conta_pelo_tipo(
                    inicio,
                    cal,
                    15,
                    "contestação",
                    "arts. 231 e 335 do CPC",
                )],
                None,
                vec!["se há audiência de conciliação, o prazo conta dela".to_string()],
            )
        }
        Tipo::Despacho | Tipo::Intimacao => (
            Vec::new(),
            Some("o prazo, se houver, está no teor: leia o ato".to_string()),
            Vec::new(),
        ),
        Tipo::Audiencia => (
            Vec::new(),
            Some("audiência marcada: o prazo, se houver, está no teor: leia o ato".to_string()),
            Vec::new(),
        ),
        Tipo::Transito => (
            Vec::new(),
            Some("trânsito em julgado: não há prazo a contar".to_string()),
            Vec::new(),
        ),
        Tipo::Decurso => (
            Vec::new(),
            Some("decurso de prazo: não há prazo a contar".to_string()),
            Vec::new(),
        ),
        Tipo::Baixa => (
            Vec::new(),
            Some("baixa definitiva: não há prazo a contar".to_string()),
            Vec::new(),
        ),
        Tipo::Outra => (
            Vec::new(),
            Some("movimentação sem prazo conhecido: leia o ato".to_string()),
            Vec::new(),
        ),
    }
}

fn embargos_declaracao_julgados(nome: &str) -> bool {
    let n = sem_acento(nome);
    n.contains("embargos de declaracao")
        && (n.contains("acolhid") || n.contains("rejeitad") || n.contains("provid"))
}

/// O teor que julga embargos de declaração, sem confundir com os à execução ou de terceiro.
fn julga_embargos_declaracao(teor: &str) -> bool {
    const JULGA: &[&str] = &[
        "conheco",
        "rejeitados",
        "acolhidos",
        "desprovidos",
        "providos",
        "acolho",
        "rejeito",
        "nego",
        "dou",
        "desacolho",
        "desprovejo",
    ];
    let n = sem_acento(teor);
    n.split(['.', ';']).any(|frase| {
        ["embargos de declaracao", "embargos declaratorios"]
            .iter()
            .any(|p| frase.contains(p))
            && JULGA.iter().any(|v| tem_palavra(frase, v))
    })
}

/// O dia em que o teor diz que a citação eletrônica foi confirmada, quando ele fala em contestar.
fn citacao_confirmada_em(teor: &str) -> Option<NaiveDate> {
    let n = sem_acento(teor);
    if !n.contains("contest") {
        return None;
    }
    n.split(". ").find_map(|frase| {
        let eletronica = frase.contains("eletronic")
            && frase
                .split(|c: char| !c.is_alphanumeric())
                .any(|p| matches!(p, "citacao" | "citado" | "citada"));
        let depois = &frase[frase.find("confirma")?..];
        if !eletronica || tem_palavra(frase, "nao") {
            return None;
        }
        data_no_texto(depois)
    })
}

/// Os 15 dias da contestação pela confirmação escrita no teor. Só entra se vencer depois do que
/// já há: confirmação antiga é história do processo, não prazo aberto.
fn conta_da_confirmacao(
    teor: &str,
    datas: &djen::Datas,
    cal: &Calendario,
) -> Option<(ContaSugerida, String)> {
    let confirmada = citacao_confirmada_em(teor).filter(|d| *d <= datas.publicacao)?;
    let conta = conta_da_citacao_eletronica(cal.proximo_util(confirmada), cal);
    (conta.vencimento > cal.vencimento(datas.inicio_prazo, 15)).then(|| {
        let aviso = format!(
            "o teor fala em citação eletrônica confirmada em {}: para contestar, conta-se do quinto dia útil depois dela (art. 231, IX, do CPC)",
            confirmada.format("%d/%m/%Y")
        );
        (conta, aviso)
    })
}

fn nome_regime(regime: Regime) -> &'static str {
    match regime {
        Regime::Comum => "comum",
        Regime::Juizado => "juizado",
        Regime::Trabalhista => "trabalhista",
        Regime::Penal => "penal",
        Regime::Eleitoral => "eleitoral",
    }
}

fn ordenar(contas: &mut [ContaSugerida]) {
    contas.sort_by(|a, b| {
        a.terceiro
            .is_some()
            .cmp(&b.terceiro.is_some())
            .then_with(|| a.vencimento.cmp(&b.vencimento))
    });
}

fn sem_repetir(avisos: &mut Vec<String>, aviso: &str) {
    if !avisos.iter().any(|a| a == aviso) {
        avisos.push(aviso.to_string());
    }
}

fn audiencias_do_nome(m: &Movimentacao<'_>, data: NaiveDate) -> Vec<AudienciaMarcada> {
    let nome = sem_acento(m.nome);
    if !nome.contains("designad") && !nome.contains("redesignad") {
        return Vec::new();
    }
    if nome.contains("cancelad") || nome.contains("realizad") || nome.contains("nao realizad") {
        return Vec::new();
    }
    let Some(data_audiencia) = data_no_texto(&nome) else {
        return Vec::new();
    };
    if data_audiencia < data {
        return Vec::new();
    }
    vec![AudienciaMarcada {
        data: data_audiencia,
        hora: hora_no_texto(&nome),
    }]
}

fn audiencias_do_teor(teor: &str, data: NaiveDate) -> Vec<AudienciaMarcada> {
    let limpo = prazo_escrito::limpar(teor);
    prazo_escrito::audiencias(&limpo)
        .into_iter()
        .filter(|a| a.data >= data)
        .map(|a| AudienciaMarcada {
            data: a.data,
            hora: a.hora,
        })
        .collect()
}

pub fn sugerir(m: &Movimentacao<'_>, data: NaiveDate, cal: &Calendario) -> Sugestao {
    let mut sugestao = sugerir_com(m, data, cal);
    let cal = cal.do_tribunal(m.tribunal, m.orgao);
    let maior = sugestao.contas.iter().map(|c| c.vencimento).max();
    if let Some(maior) = maior {
        if !cal.facultativos(data, maior).is_empty() {
            let cal_util = cal.com_facultativo_util();
            let outra = sugerir_com(m, data, &cal_util);
            let outras: Vec<(&str, bool, NaiveDate)> = outra
                .contas
                .iter()
                .map(|c| (c.como.as_str(), c.terceiro.is_some(), c.vencimento))
                .collect();
            for conta in &mut sugestao.contas {
                let dias = cal.facultativos(data, conta.vencimento);
                conta.mais_cedo = crate::prazo_teor::mais_cedo(
                    &conta.como,
                    conta.terceiro.is_some(),
                    conta.vencimento,
                    outras.iter().copied(),
                    &dias,
                );
            }
        }
    }
    sugestao
}

fn sugerir_com(m: &Movimentacao<'_>, data: NaiveDate, cal: &Calendario) -> Sugestao {
    let tipo = classificar(m.nome);
    let cal = cal.do_tribunal(m.tribunal, m.orgao);
    let regime = regime(m.tribunal, m.orgao, m.classe);
    let tem_teor = m.teor.map(|t| !t.trim().is_empty()).unwrap_or(false);
    let datas = if tem_teor {
        djen::datas(data, &cal)
    } else {
        datas_da_intimacao(m, data, &cal)
    };
    let mut avisos: Vec<String> = Vec::new();
    let mut sem_prazo: Vec<String> = Vec::new();
    let mut contas: Vec<ContaSugerida> = Vec::new();
    let mut sem_sugestao: Option<String> = None;
    let mut audiencias = audiencias_do_nome(m, data);
    if tem_teor {
        let teor = m.teor.unwrap_or("");
        let origem = Origem {
            texto: teor,
            tribunal: m.tribunal,
            orgao: m.orgao,
            classe: m.classe,
        };
        for a in audiencias_do_teor(teor, data) {
            if !audiencias.contains(&a) {
                audiencias.push(a);
            }
        }
        let prazo = calcular(&origem, &datas, &cal);
        // O calculador só lê prazo escrito no juizado: os recursos da sentença vêm do tipo.
        let recursos = regime == Regime::Juizado && (tipo == Tipo::Sentenca || prazo.final_);
        if recursos {
            let (por_tipo, ..) = contas_por_tipo(Tipo::Sentenca, m, &datas, &cal, regime);
            contas.extend(por_tipo);
        }
        if recursos || !prazo.contas.is_empty() {
            for conta in &prazo.contas {
                let conta = conta_de(conta, regime);
                let igual = |c: &&mut ContaSugerida| {
                    recursos && c.vencimento == conta.vencimento && conta.terceiro.is_none()
                };
                match contas.iter_mut().find(igual) {
                    Some(c) => {
                        c.como.push_str(&format!("{TAMBEM}{}", conta.como));
                        c.frase = c.frase.take().or(conta.frase);
                    }
                    None => contas.push(conta),
                }
            }
            avisos.extend(prazo.avisos.iter().cloned());
            sem_prazo.extend(prazo.sem_prazo.iter().cloned());
        } else {
            let (por_tipo, motivo, avisos_tipo) = contas_por_tipo(tipo, m, &datas, &cal, regime);
            // O aviso do regime diz que só mostro prazo escrito: não vale quando a conta é a do tipo.
            let sem_conta = por_tipo.is_empty();
            let mostra = |a: &&String| sem_conta || a.starts_with(FORA);
            avisos.extend(prazo.avisos.iter().filter(mostra).cloned());
            contas = por_tipo;
            sem_sugestao = motivo;
            avisos.extend(avisos_tipo);
            sem_prazo.extend(prazo.sem_prazo.iter().cloned());
        }
        if regime == Regime::Comum {
            if let Some((conta, aviso)) = conta_da_confirmacao(teor, &datas, &cal) {
                // Os dias pulados mudam com o prazo maior: são refeitos lá embaixo.
                sem_prazo.clear();
                contas.push(conta);
                avisos.push(aviso);
            }
        }
    } else {
        let (por_tipo, motivo, avisos_tipo) = contas_por_tipo(tipo, m, &datas, &cal, regime);
        contas = por_tipo;
        sem_sugestao = motivo;
        avisos.extend(avisos_tipo);
    }
    ordenar(&mut contas);
    if !contas.is_empty() {
        if tem_teor && tipo == Tipo::Citacao {
            sem_repetir(&mut avisos, DO_CITADO);
        }
        sem_sugestao = None;
        let primeiro = "é sugestão, não prazo conferido: leia o ato e confira a data no PJe";
        if avisos.first().map(|a| a.as_str()) != Some(primeiro) {
            avisos.insert(0, primeiro.to_string());
        }
        if !tem_teor && data_no_texto(m.nome).is_none() {
            sem_repetir(
                &mut avisos,
                "conta como se a intimação fosse no dia da movimentação; se ela veio depois, o prazo vence depois",
            );
        }
    }
    if !contas.is_empty() {
        let maior = contas
            .iter()
            .map(|c| c.vencimento)
            .max()
            .unwrap_or(datas.disponibilizacao);
        if sem_prazo.is_empty() {
            sem_prazo = cal.sem_prazo(datas.disponibilizacao, maior);
        }
        if let Some(aviso) = cal.aviso(datas.disponibilizacao, maior) {
            sem_repetir(&mut avisos, &aviso);
        }
    }
    let calendario = if !calendario_tribunal::embutido(m.tribunal).is_empty() {
        format!(
            "calendário do {}, mais os feriados nacionais e o recesso",
            m.tribunal
        )
    } else {
        "só os feriados nacionais e o recesso".to_string()
    };
    Sugestao {
        tipo,
        contas,
        audiencias,
        sem_sugestao,
        calendario,
        sem_prazo,
        avisos,
    }
}

/// Identidade estável: a mesma movimentação lida duas vezes dá a mesma impressão.
pub fn impressao(processo: &str, grau: u8, data: &str, codigo: Option<u32>, nome: &str) -> String {
    let nome_normalizado = sem_acento(nome);
    let nome_normalizado = nome_normalizado
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let codigo_texto = match codigo {
        Some(c) => c.to_string(),
        None => String::new(),
    };
    let texto = format!(
        "{}|{}|{}|{}|{}",
        processo.trim(),
        grau,
        data.trim(),
        codigo_texto,
        nome_normalizado
    );
    sha256_hex(texto.as_bytes())
}
