//! As regras do painel do dia (F85.6): em que bloco cada item cai, a urgência, o motivo da posição
//! e quando se pode dizer "nada a fazer". Prazo sugerido e prazo conferido nunca se misturam.

use chrono::{DateTime, FixedOffset, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use crate::movimentacoes::Sugestao;

const DIAS_CONCLUIDO_RECENTE: i64 = 7;
const HORAS_LEITURA_CRITICA: i64 = 24;
const HORAS_LEITURA_DIAS: i64 = 48;
const DIAS_VENCE_MEDIA: i64 = 3;
/// O que já chegou vencido há mais que isto vai para um grupo próprio, abaixo dos prazos abertos.
const DIAS_CHEGOU_VENCIDO: i64 = 7;
const DIAS_PARADO: i64 = 30;
const DIAS_PARADO_MEDIA: i64 = 90;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origem {
    Djen,
    Pje,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conferido {
    pub vencimento: NaiveDate,
    pub por: String,
    pub em: DateTime<Utc>,
}

/// Rascunho de aviso ao cliente, já conferido com os fatos. A pessoa revisa e copia: o zylos não envia.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Aviso {
    /// Do andamento que ele conta: outro item do mesmo ato mostra este mesmo rascunho.
    pub data: NaiveDate,
    pub texto: String,
    pub por: String,
    pub em: DateTime<Utc>,
}

/// Um processo acompanhado que ainda não foi consultado pelo número.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NaoConsultado {
    pub processo: String,
    pub motivo: String,
    pub ultima_boa: Option<DateTime<Utc>>,
}

/// A mesma publicação que saiu em outro dia: o prazo pode ter reaberto, e quem decide é a pessoa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Republicacao {
    pub id: String,
    pub data: NaiveDate,
    /// O vencimento mais cedo que a conta dela sugere para a parte.
    pub vencimento: Option<NaiveDate>,
    /// O prazo que a pessoa conferiu nela.
    pub conferido: Option<NaiveDate>,
    pub cancelada: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub id: String,
    pub origem: Origem,
    pub processo: String,
    pub tribunal: String,
    pub orgao: String,
    pub titulo: String,
    pub link: Option<String>,
    pub data: NaiveDate,
    pub chegou_em: DateTime<Utc>,
    pub visto: bool,
    pub cancelada: bool,
    pub sugestao: Sugestao,
    pub conferido: Option<Conferido>,
    pub concluido_em: Option<DateTime<Utc>>,
    pub tem_certidao: bool,
    pub pode_certidao: bool,
    /// A inscrição da consulta que trouxe a publicação; `None` no PJe.
    #[serde(default)]
    pub oab: Option<String>,
    /// O começo do texto publicado, para a pessoa ler antes de conferir.
    #[serde(default)]
    pub teor: Option<String>,
    /// As publicações com o mesmo texto que saíram em outros dias, da mais antiga para a mais nova.
    #[serde(default)]
    pub republicacoes: Vec<Republicacao>,
    /// Por quais consultas a publicação veio: "OAB ES 12345", "número do processo".
    #[serde(default)]
    pub vias: Vec<String>,
    #[serde(default)]
    pub aviso: Option<Aviso>,
    #[serde(default)]
    pub pode_aviso: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProcessoVisto {
    pub processo: String,
    pub tribunal: String,
    pub ultima: NaiveDate,
    pub baixado: bool,
    pub ignorado: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fonte {
    pub nome: String,
    pub configurada: bool,
    pub ultima_boa: Option<DateTime<Utc>>,
    pub erro: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Urgencia {
    Critica,
    Alta,
    Media,
    Baixa,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Linha {
    pub urgencia: Urgencia,
    pub motivo: String,
    pub data: Option<NaiveDate>,
    pub item: Item,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Parado {
    pub urgencia: Urgencia,
    pub motivo: String,
    pub processo: ProcessoVisto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FonteVista {
    pub nome: String,
    pub respondeu: bool,
    pub situacao: String,
    pub ultima_boa: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Painel {
    pub hoje: NaiveDate,
    pub conferidos: Vec<Linha>,
    pub sugeridos: Vec<Linha>,
    /// Sugestões que já chegaram vencidas, a mais recente primeiro.
    #[serde(default)]
    pub vencidos: Vec<Linha>,
    pub chegou: Vec<Linha>,
    pub parados: Vec<Parado>,
    pub concluidos: Vec<Linha>,
    pub fontes: Vec<FonteVista>,
    /// Processos acompanhados ainda não consultados pelo número; vazio não quer dizer
    /// "sem novidade": quer dizer que todos foram consultados.
    #[serde(default)]
    pub nao_consultados: Vec<NaoConsultado>,
    /// Contratos assinados com renovação, aviso prévio ou obrigação perto (F99.6).
    #[serde(default)]
    pub contratos: Vec<crate::contrato_assinado::Aviso>,
    pub nada_a_fazer: bool,
    /// Até quantos dias um andamento é recente para virar aviso.
    pub aviso_dias: i64,
}

fn formatar_data(data: NaiveDate) -> String {
    data.format("%d/%m").to_string()
}

fn dias_para(data: NaiveDate, hoje: NaiveDate) -> i64 {
    (data - hoje).num_days()
}

fn motivo_por_dias(dias: i64, data: NaiveDate, proximo_util: NaiveDate, verbo: &str) -> String {
    if dias < 0 {
        let n = -dias;
        if n == 1 {
            return format!("{verbo} há 1 dia");
        }
        return format!("{verbo} há {n} dias");
    }
    if dias == 0 {
        return format!("{verbo} hoje");
    }
    if dias == 1 {
        return format!("{verbo} amanhã");
    }
    if data == proximo_util {
        return format!("{verbo} no próximo dia útil ({})", formatar_data(data));
    }
    let antes = if data < proximo_util {
        ", antes do próximo dia útil"
    } else {
        ""
    };
    format!("{verbo} em {dias} dias ({}){antes}", formatar_data(data))
}

fn urgencia_e_motivo(
    data: NaiveDate,
    hoje: NaiveDate,
    proximo_util: NaiveDate,
    verbo: &str,
) -> (Urgencia, String) {
    let dias = dias_para(data, hoje);
    let urgencia = if dias <= 0 {
        Urgencia::Critica
    } else if dias == 1 || data <= proximo_util {
        Urgencia::Alta
    } else if dias <= DIAS_VENCE_MEDIA {
        Urgencia::Media
    } else {
        Urgencia::Baixa
    };
    let motivo = motivo_por_dias(dias, data, proximo_util, verbo);
    (urgencia, motivo)
}

fn nome_tipo(tipo: &crate::movimentacoes::Tipo) -> &'static str {
    use crate::movimentacoes::Tipo;
    match tipo {
        Tipo::Sentenca => "sentença",
        Tipo::Acordao => "acórdão",
        Tipo::Decisao => "decisão",
        Tipo::Despacho => "despacho",
        Tipo::Citacao => "citação",
        Tipo::Intimacao => "intimação",
        Tipo::Audiencia => "audiência",
        Tipo::Transito => "trânsito",
        Tipo::Decurso => "decurso",
        Tipo::Baixa => "baixa",
        Tipo::Outra => "outra movimentação",
    }
}

fn genero_tipo(tipo: &crate::movimentacoes::Tipo) -> &'static str {
    use crate::movimentacoes::Tipo;
    match tipo {
        Tipo::Acordao | Tipo::Despacho | Tipo::Transito | Tipo::Decurso => "novo",
        _ => "nova",
    }
}

fn motivo_chegou(tipo: &crate::movimentacoes::Tipo, horas: i64) -> String {
    if horas >= HORAS_LEITURA_DIAS {
        let dias = horas / 24;
        if dias == 1 {
            return format!("{} sem leitura há 1 dia", nome_tipo(tipo));
        }
        return format!("{} sem leitura há {dias} dias", nome_tipo(tipo));
    }
    format!("{} sem leitura há {horas} h", nome_tipo(tipo))
}

fn motivo_novo(tipo: &crate::movimentacoes::Tipo) -> String {
    format!("{} {}", nome_tipo(tipo), genero_tipo(tipo))
}

fn ordenar_linhas(linhas: &mut [Linha]) {
    linhas.sort_by(|a, b| {
        a.urgencia
            .cmp(&b.urgencia)
            .then_with(|| a.data.cmp(&b.data))
            .then_with(|| a.item.processo.cmp(&b.item.processo))
            .then_with(|| a.item.id.cmp(&b.item.id))
    });
}

fn ordenar_chegou(linhas: &mut [Linha]) {
    linhas.sort_by(|a, b| {
        a.urgencia
            .cmp(&b.urgencia)
            .then_with(|| a.item.chegou_em.cmp(&b.item.chegou_em))
            .then_with(|| a.data.cmp(&b.data))
            .then_with(|| a.item.processo.cmp(&b.item.processo))
            .then_with(|| a.item.id.cmp(&b.item.id))
    });
}

fn ordenar_concluidos(linhas: &mut [Linha]) {
    linhas.sort_by(|a, b| {
        b.item
            .concluido_em
            .cmp(&a.item.concluido_em)
            .then_with(|| a.item.processo.cmp(&b.item.processo))
            .then_with(|| a.item.id.cmp(&b.item.id))
    });
}

fn ordenar_parados(parados: &mut [Parado]) {
    parados.sort_by(|a, b| {
        a.urgencia
            .cmp(&b.urgencia)
            .then_with(|| a.processo.ultima.cmp(&b.processo.ultima))
            .then_with(|| a.processo.processo.cmp(&b.processo.processo))
            .then_with(|| a.processo.tribunal.cmp(&b.processo.tribunal))
    });
}

fn data_sugerida(item: &Item, hoje: NaiveDate) -> Option<(NaiveDate, bool, Option<String>)> {
    let mut datas: Vec<(NaiveDate, bool, Option<String>)> = Vec::new();
    for conta in &item.sugestao.contas {
        if conta.terceiro.is_some() {
            continue;
        }
        datas.push((conta.vencimento, false, None));
    }
    for audiencia in &item.sugestao.audiencias {
        if audiencia.data >= hoje {
            datas.push((audiencia.data, true, audiencia.hora.clone()));
        }
    }
    datas.sort_by_key(|d| d.0);
    datas.iter().find(|d| d.0 >= hoje).or(datas.last()).cloned()
}

fn linha_sugerida(item: Item, hoje: NaiveDate, proximo_util: NaiveDate) -> Option<Linha> {
    let (data, eh_audiencia, hora) = data_sugerida(&item, hoje)?;
    let verbo = if eh_audiencia {
        "audiência"
    } else {
        "pode vencer"
    };
    let (mut urgencia, mut motivo) = urgencia_e_motivo(data, hoje, proximo_util, verbo);
    if let Some(hora) = hora {
        motivo.push_str(&format!(" às {hora}"));
    }
    let primeira = item
        .sugestao
        .contas
        .iter()
        .filter(|c| c.terceiro.is_none())
        .map(|c| c.vencimento)
        .min()
        .filter(|p| *p < hoje);
    if data < hoje {
        let dias = -dias_para(data, hoje);
        let s = if dias == 1 { "" } else { "s" };
        motivo =
            format!("a data sugerida passou há {dias} dia{s}: confira se o ato já foi cumprido");
    } else if let Some(primeira) = primeira {
        // Uma data já perdida não combina com o selo mais calmo.
        urgencia = urgencia.min(Urgencia::Media);
        motivo.push_str(&format!(
            "; a primeira data sugerida ({}) já passou",
            formatar_data(primeira)
        ));
    }
    Some(Linha {
        urgencia,
        motivo,
        data: Some(data),
        item,
    })
}

/// A sugestão já estava vencida quando entrou no painel, e não é de poucos dias.
fn chegou_vencida(linha: &Linha, agora: DateTime<FixedOffset>) -> bool {
    let chegou = linha.item.chegou_em.with_timezone(agora.offset());
    linha.data.is_some_and(|data| {
        data < chegou.date_naive() && (agora.date_naive() - data).num_days() > DIAS_CHEGOU_VENCIDO
    })
}

fn linha_conferida(
    item: Item,
    vencimento: NaiveDate,
    hoje: NaiveDate,
    proximo_util: NaiveDate,
) -> Linha {
    let (urgencia, mut motivo) = if vencimento < hoje {
        (
            Urgencia::Critica,
            motivo_por_dias(
                dias_para(vencimento, hoje),
                vencimento,
                proximo_util,
                "venceu",
            ),
        )
    } else {
        urgencia_e_motivo(vencimento, hoje, proximo_util, "vence")
    };
    if item.cancelada {
        motivo.push_str("; a publicação foi cancelada");
    }
    Linha {
        urgencia,
        motivo,
        data: Some(vencimento),
        item,
    }
}

fn linha_chegou(item: Item, agora: DateTime<FixedOffset>) -> Linha {
    let horas = agora.signed_duration_since(item.chegou_em).num_hours();
    let tipo = item.sugestao.tipo;
    let (urgencia, motivo) = if horas > HORAS_LEITURA_CRITICA {
        (Urgencia::Critica, motivo_chegou(&tipo, horas))
    } else {
        use crate::movimentacoes::Tipo;
        let urgencia = match tipo {
            Tipo::Outra | Tipo::Transito | Tipo::Decurso | Tipo::Baixa => Urgencia::Media,
            _ => Urgencia::Alta,
        };
        (urgencia, motivo_novo(&tipo))
    };
    Linha {
        urgencia,
        motivo,
        data: Some(item.data),
        item,
    }
}

fn linha_concluida(item: Item, dia: NaiveDate) -> Linha {
    let motivo = format!("concluído em {}", formatar_data(dia));
    Linha {
        urgencia: Urgencia::Baixa,
        motivo,
        data: None,
        item,
    }
}

fn montar_fontes(fontes: Vec<Fonte>, agora: DateTime<FixedOffset>) -> Vec<FonteVista> {
    let mut vistas = Vec::new();
    for fonte in fontes {
        let respondeu = fonte.configurada
            && fonte.erro.is_none()
            && fonte.ultima_boa.is_some_and(|u| {
                u.with_timezone(agora.offset()).date_naive() == agora.date_naive()
            });
        let situacao = if !fonte.configurada {
            "não configurada".to_string()
        } else if let Some(erro) = &fonte.erro {
            format!("não consultada: {erro}")
        } else if respondeu {
            "consultada".to_string()
        } else {
            "não consultada hoje".to_string()
        };
        vistas.push(FonteVista {
            nome: fonte.nome,
            respondeu,
            situacao,
            ultima_boa: fonte.ultima_boa,
        });
    }
    vistas
}

pub fn montar(
    agora: DateTime<FixedOffset>,
    proximo_util: NaiveDate,
    itens: Vec<Item>,
    processos: Vec<ProcessoVisto>,
    fontes: Vec<Fonte>,
) -> Painel {
    let hoje = agora.date_naive();
    let mut conferidos: Vec<Linha> = Vec::new();
    let mut sugeridos: Vec<Linha> = Vec::new();
    let mut vencidos: Vec<Linha> = Vec::new();
    let mut chegou: Vec<Linha> = Vec::new();
    let mut concluidos: Vec<Linha> = Vec::new();
    let mut processos_abertos: Vec<String> = Vec::new();

    for item in itens {
        if let Some(concluido_em) = item.concluido_em {
            let dia = concluido_em.with_timezone(agora.offset()).date_naive();
            if (hoje - dia).num_days() <= DIAS_CONCLUIDO_RECENTE {
                concluidos.push(linha_concluida(item, dia));
            }
            continue;
        }
        if item.cancelada && !item.visto && item.conferido.is_none() {
            chegou.push(Linha {
                urgencia: Urgencia::Alta,
                motivo: "o tribunal cancelou esta publicação".to_string(),
                data: Some(item.data),
                item,
            });
            continue;
        }
        if let Some(vencimento) = item.conferido.as_ref().map(|c| c.vencimento) {
            conferidos.push(linha_conferida(item, vencimento, hoje, proximo_util));
            continue;
        }
        if item.cancelada && item.visto {
            continue;
        }
        if let Some(linha) = linha_sugerida(item.clone(), hoje, proximo_util) {
            if chegou_vencida(&linha, agora) {
                vencidos.push(Linha {
                    urgencia: Urgencia::Media,
                    ..linha
                });
            } else {
                sugeridos.push(linha);
            }
            continue;
        }
        if !item.visto {
            chegou.push(linha_chegou(item, agora));
            continue;
        }
    }

    for linha in &conferidos {
        processos_abertos.push(linha.item.processo.clone());
    }
    for linha in &sugeridos {
        processos_abertos.push(linha.item.processo.clone());
    }
    for linha in vencidos.iter().chain(&chegou) {
        processos_abertos.push(linha.item.processo.clone());
    }

    ordenar_linhas(&mut conferidos);
    ordenar_linhas(&mut sugeridos);
    ordenar_linhas(&mut vencidos);
    vencidos.reverse();
    ordenar_chegou(&mut chegou);
    ordenar_concluidos(&mut concluidos);

    let mut parados: Vec<Parado> = Vec::new();
    for processo in processos {
        if processo.baixado || processo.ignorado {
            continue;
        }
        if processos_abertos.contains(&processo.processo) {
            continue;
        }
        let dias = (hoje - processo.ultima).num_days();
        if dias < DIAS_PARADO {
            continue;
        }
        let urgencia = if dias >= DIAS_PARADO_MEDIA {
            Urgencia::Media
        } else {
            Urgencia::Baixa
        };
        parados.push(Parado {
            urgencia,
            motivo: format!("sem movimentação conhecida há {dias} dias"),
            processo,
        });
    }
    ordenar_parados(&mut parados);

    let fontes_vistas = montar_fontes(fontes, agora);
    let nada_a_fazer = !fontes_vistas.is_empty()
        && fontes_vistas.iter().all(|fonte| fonte.respondeu)
        && conferidos.is_empty()
        && sugeridos.is_empty()
        && vencidos.is_empty()
        && chegou.is_empty()
        && parados.is_empty();

    Painel {
        hoje,
        conferidos,
        sugeridos,
        vencidos,
        chegou,
        parados,
        concluidos,
        fontes: fontes_vistas,
        nada_a_fazer,
        nao_consultados: Vec::new(),
        contratos: Vec::new(),
        aviso_dias: crate::aviso_cliente::RECENTE_DIAS,
    }
}
