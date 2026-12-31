//! O prazo de uma intimação (F82.1): o que o juiz escreveu vale mais que a regra geral, e na
//! dúvida saem as duas contas, a mais cedo primeiro. É sempre estimativa.

use crate::calendario::{Calendario, SemExpediente};
use crate::djen::{self, Datas};
use crate::ordem_teor::{
    e_final, manda_citar, ordem, pode_ser_penal, regime, responde_recurso, se_vier_recurso,
    teor_penal, PrazoLegal, Regime,
};
use crate::prazo_escrito::{
    achar, audiencias, frases, limpar, outro_comeco, relato, se_vier_resposta, tempos_de_prisao,
    Escrito, Relato, Unidade,
};
use chrono::{Duration, NaiveDate};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default)]
/// De onde veio a intimação.
pub struct Origem<'a> {
    pub texto: &'a str,
    pub tribunal: &'a str,
    pub orgao: &'a str,
    pub classe: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Um vencimento estimado e de onde ele saiu.
pub struct Conta {
    pub vencimento: NaiveDate,
    pub como: String,
    pub escrito: bool,
    /// A quem o prazo foi dado, quando não é a parte.
    pub terceiro: Option<String>,
    /// A frase inteira de onde o prazo saiu.
    pub frase: Option<String>,
    /// A data que sai se o ponto facultativo contar como dia útil.
    pub mais_cedo: Option<MaisCedo>,
    /// A publicação e o começo desta conta, quando não são os da intimação.
    pub datas_proprias: Option<Datas>,
}

/// A data que sai se o ponto facultativo contar como dia útil.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MaisCedo {
    pub vencimento: NaiveDate,
    /// Os pontos facultativos que a conta principal pulou.
    pub dias: Vec<String>,
}

/// O que une duas contas no texto da conta principal.
pub(crate) const TAMBEM: &str = " · também ";

/// A data mais cedo de uma conta, a partir das contas refeitas com o facultativo útil.
pub(crate) fn mais_cedo<'a>(
    como: &str,
    terceiro: bool,
    vencimento: NaiveDate,
    outras: impl IntoIterator<Item = (&'a str, bool, NaiveDate)>,
    dias: &[String],
) -> Option<MaisCedo> {
    let partes: Vec<&str> = como.split(TAMBEM).collect();
    outras
        .into_iter()
        .filter(|(o, t, _)| *t == terceiro && o.split(TAMBEM).any(|p| partes.contains(&p)))
        .map(|(_, _, v)| v)
        .min()
        .filter(|v| *v < vencimento)
        .map(|vencimento| MaisCedo {
            vencimento,
            dias: dias.to_vec(),
        })
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
/// As contas possíveis, as da parte antes das de terceiro e a mais cedo primeiro. Sem contas: não se sabe o prazo.
pub struct Prazo {
    pub peca: Option<&'static str>,
    pub contas: Vec<Conta>,
    pub avisos: Vec<String>,
    /// Os dias que a conta pulou, com o motivo e a fonte.
    pub sem_prazo: Vec<String>,
    /// O teor é de sentença ou acórdão.
    pub final_: bool,
}

/// Começo do aviso sobre um prazo escrito que ficou fora da conta.
pub(crate) const FORA: &str = "não contei";

const SO_DEPOIS: &str = "; só corre depois de outro ato, então a data certa pode ser mais tarde";

/// Aviso de que o prazo da citação é do citado.
pub(crate) const DO_CITADO: &str = "o teor manda citar alguém: o prazo dessa ordem é de quem vai ser citado; se você é do lado do autor, ele não corre para você";

fn aviso_regime(r: Regime, houve_corridos: bool) -> Option<String> {
    let (nome, corridos) = match r {
        Regime::Comum => return None,
        Regime::Juizado => ("juizado", false),
        Regime::Trabalhista => ("a Justiça do Trabalho", false),
        Regime::Eleitoral => ("a Justiça Eleitoral", true),
        Regime::Penal => ("processo penal ou da infância", true),
    };
    let conta = if corridos && houve_corridos {
        "; contei em dias corridos"
    } else {
        ""
    };
    Some(format!(
        "{nome} não segue os prazos do CPC: só mostro prazo que esteja escrito no teor{conta}"
    ))
}

fn texto_unidade(u: Unidade) -> &'static str {
    match u {
        Unidade::DiasUteis => "dias úteis",
        Unidade::DiasCorridos => "dias corridos",
        Unidade::Horas => "horas",
        Unidade::Ate(_) => "data",
    }
}

fn conta_escrita(e: &Escrito, datas: &Datas, cal: &Calendario, corridos: bool) -> Option<Conta> {
    if e.quantidade == 0 && !matches!(e.unidade, Unidade::Ate(_)) {
        return None;
    }
    let unidade = if corridos && !e.uteis && matches!(e.unidade, Unidade::DiasUteis) {
        Unidade::DiasCorridos
    } else {
        e.unidade
    };
    let mais = |d: NaiveDate, n: u32| {
        let d = d.checked_add_signed(Duration::days(i64::from(n)))?;
        Some(cal.vence_em(d))
    };
    let vencimento = match unidade {
        Unidade::DiasUteis => cal.vencimento(datas.inicio_prazo, e.quantidade),
        Unidade::DiasCorridos => mais(datas.inicio_prazo, e.quantidade - 1)?,
        // Publicada com o prazo suspenso: o primeiro dia da contagem já é o dia 1.
        Unidade::Horas if !cal.util(datas.publicacao) => {
            mais(datas.inicio_prazo, (e.quantidade / 24).saturating_sub(1))?
        }
        // Da publicação, sem a hora: 48 horas são dois dias corridos.
        Unidade::Horas => mais(datas.publicacao, e.quantidade / 24)?,
        // Data que já passou é de outro assunto ("valores pagos até...").
        Unidade::Ate(d) if d < datas.publicacao => return None,
        Unidade::Ate(d) => d,
    };
    let mut como = match unidade {
        Unidade::Ate(_) => format!("data escrita no teor: «{}»", e.trecho),
        _ => format!(
            "{} {}, prazo escrito no teor: «{}»",
            e.quantidade,
            texto_unidade(unidade),
            e.trecho
        ),
    };
    if let Some(t) = &e.terceiro {
        como.push_str(&format!(", dado a «{t}»"));
    } else if let Some(p) = &e.parte {
        como.push_str(&format!(", para «{p}»"));
    }
    if e.relato {
        como.push_str("; a frase parece relatório: confira se a ordem é de agora");
    }
    if e.depois {
        como.push_str(SO_DEPOIS);
    }
    Some(Conta {
        vencimento,
        como,
        escrito: true,
        terceiro: e.terceiro.clone(),
        frase: None,
        mais_cedo: None,
        datas_proprias: None,
    })
}

fn conta_legal(p: &PrazoLegal, datas: &Datas, cal: &Calendario) -> Conta {
    let vencimento = cal.vencimento(datas.inicio_prazo, p.dias);
    let como = if p.residual {
        format!(
            "{} dias úteis, {}, regra geral quando o juiz não fixa prazo ({})",
            p.dias, p.peca, p.artigo
        )
    } else {
        format!(
            "{} dias úteis, {}, prazo da lei ({})",
            p.dias, p.peca, p.artigo
        )
    };
    Conta {
        vencimento,
        como,
        escrito: false,
        terceiro: None,
        frase: None,
        mais_cedo: None,
        datas_proprias: None,
    }
}

fn tem_recesso(cal: &Calendario, inicio: NaiveDate, fim: NaiveDate) -> bool {
    let mut d = inicio;
    while d <= fim {
        if matches!(cal.sem_expediente(d), Some(SemExpediente::Recesso)) {
            return true;
        }
        match d.checked_add_signed(Duration::days(1)) {
            Some(n) => d = n,
            None => return false,
        }
    }
    false
}

fn avisos_audiencias(limpo: &str, datas: &Datas) -> Vec<String> {
    audiencias(limpo)
        .into_iter()
        .filter(|a| a.data >= datas.publicacao)
        .map(|a| {
            let hora = a.hora.map(|h| format!(" às {h}")).unwrap_or_default();
            let dia = a.data.format("%d/%m/%Y");
            format!("audiência marcada para {dia}{hora}: «{}»", a.trecho)
        })
        .collect()
}

/// As contas de cada prazo escrito e se alguma saiu em dias corridos por causa do ramo.
fn contas_escritas(
    escritos: &[Escrito],
    fr: &[String],
    datas: &Datas,
    cal: &Calendario,
    reg: Regime,
    misto: bool,
) -> (Vec<Conta>, bool) {
    let corridos = matches!(reg, Regime::Penal | Regime::Eleitoral);
    let mut contas = Vec::new();
    let mut mudou = false;
    for e in escritos {
        let muda = matches!(e.unidade, Unidade::DiasUteis) && !e.uteis;
        let com_frase = |mut c: Conta| {
            c.frase = fr.get(e.frase).cloned();
            c
        };
        contas.extend(conta_escrita(e, datas, cal, corridos).map(com_frase));
        if muda && misto && !corridos {
            contas.extend(conta_escrita(e, datas, cal, true));
        }
        mudou |= muda && (corridos || misto);
    }
    (contas, mudou)
}

/// No criminal, o prazo que não para até 20 de janeiro e vence antes das outras contas: réu
/// preso, Lei Maria da Penha ou urgência (CPP, art. 798-A). Ele começa mesmo dentro do recesso;
/// só o vencimento vai para o primeiro dia útil depois.
fn contas_sem_suspensao(
    escritos: &[Escrito],
    da_intimacao: &Datas,
    cal: &Calendario,
    contas: &[Conta],
) -> Vec<Conta> {
    let cal = cal.sem_suspensao();
    let mut novas: Vec<Conta> = Vec::new();
    for datas in djen::datas_sem_suspensao(da_intimacao.disponibilizacao, &cal) {
        for mut c in escritos
            .iter()
            .filter_map(|e| conta_escrita(e, &datas, &cal, true))
        {
            c.datas_proprias = (datas != *da_intimacao).then_some(datas);
            let repetida = |o: &Conta| {
                o.vencimento == c.vencimento && o.terceiro.is_some() == c.terceiro.is_some()
            };
            if !contas.iter().chain(&novas).any(repetida) {
                novas.push(c);
            }
        }
    }
    novas
        .into_iter()
        .map(|mut c| {
            c.como.push_str(
                "; vale se houver réu preso, Lei Maria da Penha ou urgência (CPP, art. 798-A)",
            );
            c
        })
        .collect()
}

fn aviso_terceiro(contas: &[Conta]) -> Option<String> {
    let t = contas.iter().find_map(|c| c.terceiro.as_deref())?;
    Some(if contas.iter().any(|c| c.terceiro.is_none()) {
        format!("o prazo dado a «{t}» aparece por último; se você defende quem recebeu essa ordem, ele é o seu")
    } else {
        format!("o prazo escrito foi dado a «{t}»; confira se há algum para a sua parte")
    })
}

/// As contas da parte antes das de terceiro e, em cada grupo, a mais cedo primeiro.
fn ordenar_e_unir(mut contas: Vec<Conta>) -> Vec<Conta> {
    // As escritas entraram antes: com o mesmo vencimento, a escrita vem primeiro no texto.
    contas.sort_by_key(|c| (c.terceiro.is_some(), c.vencimento));
    let mut unidas: Vec<Conta> = Vec::new();
    for c in contas {
        match unidas.last_mut() {
            Some(u)
                if u.vencimento == c.vencimento && u.terceiro.is_some() == c.terceiro.is_some() =>
            {
                u.como.push_str(TAMBEM);
                u.como.push_str(&c.como);
                u.escrito |= c.escrito;
            }
            _ => unidas.push(c),
        }
    }
    unidas
}

/// Os vencimentos estimados de uma intimação.
pub fn calcular(o: &Origem<'_>, datas: &Datas, cal: &Calendario) -> Prazo {
    let limpo = limpar(o.texto);
    if limpo.trim().is_empty() {
        return Prazo::default();
    }
    let mut fr = frases(&limpo);
    let mut esc = achar(&limpo);
    // Relatório, lei explicada e, na sentença, resposta a recurso que talvez venha: nada disso
    // manda alguém fazer algo agora. A frase fica vazia para não mudar o índice das outras, e
    // sai um aviso sempre que ela traria prazo.
    let final_ = e_final(&fr);
    let mut fora = Vec::new();
    for (i, f) in fr.iter_mut().enumerate() {
        let resposta = final_ && responde_recurso(f);
        let narra = match relato(f) {
            Relato::Nao => false,
            Relato::Talvez => !esc.iter().any(|e| e.frase == i),
            Relato::Certo => true,
        };
        if narra || (resposta && se_vier_recurso(f)) {
            let trazia_prazo = esc.iter().any(|e| e.frase == i)
                || ordem(std::slice::from_ref(f), o.classe).peca.is_some();
            if trazia_prazo {
                let comeco: String = f.chars().take(200).collect();
                fora.push(format!("{FORA} o prazo de «{comeco}»: parece relatório, lei citada ou resposta a recurso que ainda não há; confira no texto"));
            }
            f.clear();
        } else if resposta {
            // "Interposto recurso, intime-se o recorrido", já dentro da sentença.
            esc.iter_mut()
                .filter(|e| e.frase == i)
                .for_each(|e| e.depois = true);
        }
    }
    fora.extend(tempos_de_prisao(&limpo).iter().map(|f| {
        let comeco: String = f.chars().take(200).collect();
        format!("{FORA} o tempo de prisão de «{comeco}»; confira no texto")
    }));
    esc.retain(|e| fr.get(e.frase).is_some_and(|f| !f.is_empty()));
    let ord = ordem(&fr, o.classe);
    let reg = regime(o.tribunal, o.orgao, o.classe);
    let pelo_orgao = pode_ser_penal(o.orgao, o.classe) && reg != Regime::Penal;
    let pelo_teor = matches!(reg, Regime::Comum | Regime::Juizado) && teor_penal(&limpo, o.classe);
    let misto = pelo_orgao || pelo_teor;
    let (mut contas, corridos) = contas_escritas(&esc, &fr, datas, cal, reg, misto);
    if reg == Regime::Comum {
        let na_hipotese = ord
            .frase
            .and_then(|i| fr.get(i))
            .is_some_and(|f| se_vier_resposta(f));
        let tem_escrito_na_frase = esc.iter().any(|e| Some(e.frase) == ord.frase);
        for p in &ord.legais {
            if p.residual && tem_escrito_na_frase {
                continue;
            }
            let mut conta = conta_legal(p, datas, cal);
            if na_hipotese && Some(p.peca) == ord.peca {
                conta.como.push_str(SO_DEPOIS);
            }
            contas.push(conta);
        }
    }
    let penal = misto || reg == Regime::Penal;
    if penal {
        let outras = contas_sem_suspensao(&esc, datas, cal, &contas);
        contas.extend(outras);
    }
    let unidas = ordenar_e_unir(contas);
    let mut avisos = avisos_audiencias(&limpo, datas);
    let n_parte = unidas.iter().filter(|c| c.terceiro.is_none()).count();
    if n_parte > 1 {
        avisos.push("há mais de um prazo possível; o de cima é o mais cedo. Resolve lendo o inteiro teor: qual ato é seu e qual prazo o juiz fixou".to_string());
    }
    avisos.extend(aviso_terceiro(&unidas));
    avisos.extend(fora);
    if !unidas.is_empty() && fr.iter().any(|f| manda_citar(f)) {
        avisos.push(DO_CITADO.to_string());
    }
    if let Some(n) = ord.nota {
        avisos.push(n.to_string());
    }
    if let Some(t) = outro_comeco(&limpo) {
        avisos.push(format!(
            "o teor diz outro começo de prazo («{}»); as datas acima contam da publicação",
            t
        ));
    }
    if misto {
        let motivo = if pelo_teor {
            "o teor fala em processo criminal"
        } else {
            "o órgão também julga processo criminal"
        };
        avisos.push(format!("{motivo} e a classe não diz qual é o caso; no criminal, o prazo corre em dias corridos"));
    }
    avisos.extend(aviso_regime(reg, corridos));
    if unidas
        .iter()
        .any(|c| tem_recesso(cal, datas.disponibilizacao, c.vencimento))
    {
        avisos.push(if penal {
            "a conta passa pelo recesso (20/12 a 20/01): com réu preso, Lei Maria da Penha ou urgência, o prazo começa e corre mesmo nele e, se vencer até 06/01, vai para o primeiro dia útil seguinte; nos outros processos criminais ele fica parado e pode vencer depois da data acima (CPP, art. 798-A)"
        } else {
            "a conta pulou o recesso (20/12 a 20/01); em caso urgente o prazo pode correr nele (arts. 214 e 215 do CPC)"
        }.to_string());
    }
    let fim = unidas.iter().map(|c| c.vencimento).max();
    let sem_prazo = fim.map(|fim| cal.sem_prazo(datas.disponibilizacao, fim));
    avisos.extend(fim.and_then(|fim| cal.aviso(datas.disponibilizacao, fim)));
    Prazo {
        peca: ord.peca,
        contas: unidas,
        avisos,
        sem_prazo: sem_prazo.unwrap_or_default(),
        final_,
    }
}
