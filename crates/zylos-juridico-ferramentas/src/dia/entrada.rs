//! O que uma consulta traz para o painel do dia. Nada aqui apaga o que a pessoa já fez: item
//! conhecido só pode mudar para cancelado.

use chrono::{DateTime, NaiveDate, Utc};

use crate::pje::Lido;
use zylos_juridico::calendario::Calendario;
use zylos_juridico::cnj;
use zylos_juridico::djen::Comunicacao;
use zylos_juridico::movimentacoes::{self, Tipo};
use zylos_juridico::painel_dia::Origem;

use super::guarda::Dados;
use super::{ProcessoGuardado, Registro};

/// O que é mais velho que isto só entra se há prazo ou audiência pela frente, ou prazo vencido há
/// no máximo estes dias: a instalação nova precisa mostrar o que pode ter se perdido.
const DIAS_RECENTES: i64 = 30;
const TEXTO_MAX: usize = 200_000;

pub(super) fn incorporar_djen(
    dados: &mut Dados,
    comunicacoes: &[Comunicacao],
    oab: Option<&str>,
    agora: DateTime<Utc>,
    hoje: NaiveDate,
    calendario: &Calendario,
) {
    let via = oab
        .map(|o| format!("OAB {o}"))
        .unwrap_or_else(|| "número do processo".to_string());
    for c in comunicacoes {
        let id = zylos_juridico::djen::chave(c);
        let data = c
            .data_disponibilizacao
            .as_deref()
            .and_then(zylos_juridico::djen::data_iso);
        let sem_data = data.is_none();
        let data = data.unwrap_or(hoje);
        let numero = c
            .numeroprocessocommascara
            .as_deref()
            .or(c.numero_processo.as_deref());
        let processo = numero.map_or_else(|| "processo não informado".to_string(), formatado);
        let tribunal = c.sigla_tribunal.clone().unwrap_or_default();
        if numero.is_some() {
            marcar_processo(dados, &processo, &tribunal, data, false);
        }
        let tipo_doc = c.tipo_documento.as_deref().unwrap_or("");
        let tipo_com = c.tipo_comunicacao.as_deref().unwrap_or("");
        let nome = if !tipo_doc.is_empty() && movimentacoes::classificar(tipo_doc) != Tipo::Outra {
            tipo_doc.to_string()
        } else if !tipo_com.is_empty() {
            tipo_com.to_string()
        } else {
            "publicação".to_string()
        };
        let partes: Vec<&str> = [tipo_com, tipo_doc]
            .into_iter()
            .filter(|p| !p.is_empty())
            .collect();
        let mut titulo = if partes.is_empty() {
            "publicação".to_string()
        } else {
            partes.join(" · ")
        };
        if sem_data {
            titulo.push_str(" (sem data no Diário)");
        }
        let texto = c
            .texto
            .as_deref()
            .map(|t| t.chars().take(TEXTO_MAX).collect::<String>());
        if let Some(registro) = dados.registros.iter_mut().find(|r| r.id == id) {
            registro.cancelada = registro.cancelada || c.cancelada();
            if let Some(oab) = oab {
                registro.oab = Some(oab.to_string());
            }
            if !registro.vias.contains(&via) {
                registro.vias.push(via.clone());
            }
        } else {
            let registro = Registro {
                id,
                origem: Origem::Djen,
                processo,
                tribunal,
                orgao: c.nome_orgao.clone().unwrap_or_default(),
                classe: c.nome_classe.clone().unwrap_or_default(),
                titulo,
                nome,
                texto,
                link: c.link.clone(),
                data,
                hash: c.hash.clone(),
                id_djen: c.id,
                cancelada: c.cancelada(),
                chegou_em: agora,
                visto: false,
                conferido: None,
                concluido_em: None,
                oab: oab.map(str::to_string),
                vias: vec![via.clone()],
            };
            if let Some(existente) = dados.registros.iter_mut().find(|r| mesmo_ato(r, &registro)) {
                if !existente.vias.contains(&via) {
                    existente.vias.push(via.clone());
                }
            } else if interessa(&registro, hoje, calendario) {
                dados.registros.push(registro);
            }
        }
    }
}

/// O texto sem marcação, sem nenhum espaço e em minúsculas: a marcação muda onde os espaços
/// caem, e a mesma publicação pode vir com espaços diferentes.
pub(super) fn texto_comparavel(texto: &str) -> String {
    crate::pje::html::texto(texto)
        .chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

/// O tribunal publica o mesmo ato uma vez por advogado: uma linha basta. A cancelada não conta,
/// para a cópia que vale não sumir com ela.
fn mesmo_ato(a: &Registro, b: &Registro) -> bool {
    let vale = |r: &Registro| !r.cancelada && r.texto.as_deref().is_some_and(|t| !t.is_empty());
    vale(a)
        && vale(b)
        && (&a.processo, a.data, &a.titulo) == (&b.processo, b.data, &b.titulo)
        && a.texto.as_deref().map(texto_comparavel) == b.texto.as_deref().map(texto_comparavel)
}

/// Recente, com prazo vencido há pouco, ou com prazo ou audiência ainda por vir: 15 dias úteis atravessam o recesso inteiro.
fn interessa(r: &Registro, hoje: NaiveDate, calendario: &Calendario) -> bool {
    if (hoje - r.data).num_days() <= DIAS_RECENTES {
        return true;
    }
    let s = r.sugestao(calendario);
    let mut prazos = s.contas.iter().filter(|c| c.terceiro.is_none());
    prazos.any(|c| (hoje - c.vencimento).num_days() <= DIAS_RECENTES)
        || s.audiencias.iter().any(|a| a.data >= hoje)
}

pub(super) fn formatado(numero: &str) -> String {
    cnj::ler(numero).map_or_else(|| numero.to_string(), |n| n.formatado())
}

/// Guarda a data mais nova do processo; movimentação depois da baixa tira a baixa.
fn marcar_processo(
    dados: &mut Dados,
    processo: &str,
    tribunal: &str,
    data: NaiveDate,
    baixado: bool,
) {
    let p = dados
        .processos
        .entry(processo.to_string())
        .or_insert_with(|| ProcessoGuardado {
            tribunal: tribunal.to_string(),
            ultima: data,
            baixado,
            ignorado: false,
            djen_ultima_boa: None,
            djen_erro: None,
        });
    if data > p.ultima {
        p.ultima = data;
        p.baixado = baixado;
    } else if data == p.ultima {
        p.baixado |= baixado;
    }
}

pub(super) fn incorporar_pje(
    dados: &mut Dados,
    lidos: &[Lido],
    agora: DateTime<Utc>,
    hoje: NaiveDate,
    calendario: &Calendario,
) {
    for lido in lidos {
        let numero = &lido.processo.numero;
        let processo = formatado(numero);
        let tribunal = cnj::ler(numero).and_then(|n| n.sigla()).unwrap_or_default();
        for movimento in &lido.processo.movimentos {
            let Some(data) = movimento.data.get(..10).and_then(|d| d.parse().ok()) else {
                continue;
            };
            let baixa = movimentacoes::classificar(&movimento.descricao) == Tipo::Baixa;
            marcar_processo(dados, &processo, &tribunal, data, baixa);
            let id = format!(
                "pje:{}",
                movimentacoes::impressao(
                    numero,
                    lido.grau,
                    &movimento.data,
                    movimento.codigo,
                    &movimento.descricao
                )
            );
            if dados.registros.iter().any(|r| r.id == id) {
                continue;
            }
            let registro = Registro {
                id,
                origem: Origem::Pje,
                processo: processo.clone(),
                tribunal: tribunal.clone(),
                orgao: lido.processo.orgao.clone().unwrap_or_default(),
                classe: String::new(),
                titulo: movimento.descricao.clone(),
                nome: movimento.descricao.clone(),
                texto: None,
                link: None,
                data,
                hash: None,
                id_djen: None,
                cancelada: false,
                chegou_em: agora,
                visto: false,
                conferido: None,
                concluido_em: None,
                oab: None,
                vias: Vec::new(),
            };
            if interessa(&registro, hoje, calendario) {
                dados.registros.push(registro);
            }
        }
    }
}
