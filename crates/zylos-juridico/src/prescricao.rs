//! Calculadora de prescrição e decadência do Código Civil (F78.3).
//!
//! Quem faz a conta é o programa, nunca um modelo. Há três respostas possíveis: o prazo
//! calculado com cada passo e o artigo, "falta prova" (e o que falta), ou "depende do juiz" com
//! os cenários que dá para contar. É estimativa para o advogado conferir.

use crate::calendario::{Calendario, SemExpediente};
use crate::prescricao_regras::{regra, Comeco, Especie, Prazo, Regra};
use chrono::{Datelike, Duration, Months, NaiveDate};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CausaSuspensao {
    Conjuges,
    PoderFamiliar,
    TutelaCuratela,
    AbsolutamenteIncapaz,
    AusenteEmServicoPublico,
    ForcasArmadasEmGuerra,
    CondicaoSuspensiva,
    PrazoNaoVencido,
    AcaoDeEviccao,
    ApuracaoCriminal,
    /// Pedido de pagamento (lei antiga) ou de reconsideração da recusa (lei nova).
    PedidoASeguradora,
    Mediacao,
    RecuperacaoJudicialOuFalencia,
}

impl CausaSuspensao {
    pub fn artigo(&self) -> &'static str {
        match self {
            Self::Conjuges => "art. 197, I",
            Self::PoderFamiliar => "art. 197, II",
            Self::TutelaCuratela => "art. 197, III",
            Self::AbsolutamenteIncapaz => "art. 198, I",
            Self::AusenteEmServicoPublico => "art. 198, II",
            Self::ForcasArmadasEmGuerra => "art. 198, III",
            Self::CondicaoSuspensiva => "art. 199, I",
            Self::PrazoNaoVencido => "art. 199, II",
            Self::AcaoDeEviccao => "art. 199, III",
            Self::ApuracaoCriminal => "art. 200",
            Self::PedidoASeguradora => "Lei 15.040/2024, art. 127; antes dela, Súmula 229 do STJ",
            Self::Mediacao => "Lei 13.140/2015, art. 17, parágrafo único",
            Self::RecuperacaoJudicialOuFalencia => "Lei 11.101/2005, art. 6º, I",
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CausaInterrupcao {
    DespachoCitacao,
    Protesto,
    ProtestoCambial,
    TituloEmInventarioOuConcurso,
    AtoJudicialMora,
    ReconhecimentoPeloDevedor,
    InstituicaoArbitragem,
}

impl CausaInterrupcao {
    pub fn artigo(&self) -> &'static str {
        match self {
            Self::DespachoCitacao => "art. 202, I",
            Self::Protesto => "art. 202, II",
            Self::ProtestoCambial => "art. 202, III",
            Self::TituloEmInventarioOuConcurso => "art. 202, IV",
            Self::AtoJudicialMora => "art. 202, V",
            Self::ReconhecimentoPeloDevedor => "art. 202, VI",
            Self::InstituicaoArbitragem => "Lei 9.307/1996, art. 19, § 2º",
        }
    }

    /// A regra que faz a interrupção voltar à data do pedido. O protesto judicial segue o
    /// despacho ("nas condições do inciso antecedente").
    fn volta_ao_pedido(&self) -> Option<&'static str> {
        match self {
            Self::DespachoCitacao | Self::Protesto => Some("CPC, art. 240, § 1º"),
            Self::InstituicaoArbitragem => Some("Lei 9.307/1996, art. 19, § 2º"),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct Suspensao {
    pub causa: CausaSuspensao,
    pub inicio: NaiveDate,
    pub fim: Option<NaiveDate>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct Interrupcao {
    pub causa: CausaInterrupcao,
    pub data: NaiveDate,
    pub ultimo_ato: Option<NaiveDate>,
    /// Quando a ação (ou o pedido de arbitragem) foi proposta: a interrupção volta a esse dia.
    #[serde(default)]
    pub propositura: Option<NaiveDate>,
}

impl Interrupcao {
    /// O dia que decide se a interrupção chegou a tempo.
    fn vale_de(&self) -> NaiveDate {
        self.propositura
            .filter(|_| self.causa.volta_ao_pedido().is_some())
            .unwrap_or(self.data)
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct Fatos {
    pub regra: String,
    #[serde(default)]
    pub inicio: Option<NaiveDate>,
    #[serde(default)]
    pub ciencia: Option<NaiveDate>,
    #[serde(default)]
    pub suspensoes: Vec<Suspensao>,
    #[serde(default)]
    pub interrupcoes: Vec<Interrupcao>,
    #[serde(default)]
    pub ajuizamento: Option<NaiveDate>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case", tag = "resposta")]
pub enum Resposta {
    Calculado(Conta),
    FaltaProva {
        falta: Vec<String>,
    },
    DependeDoJuiz {
        motivos: Vec<String>,
        cenarios: Vec<Conta>,
    },
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub struct Conta {
    pub regra: String,
    pub artigo: String,
    pub conta_desde: NaiveDate,
    pub ultimo_dia: NaiveDate,
    pub prorrogado: Option<NaiveDate>,
    pub dias_suspensos: u32,
    pub interrompido: bool,
    pub em_tempo: Option<bool>,
    pub passos: Vec<String>,
}

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum ErroPrescricao {
    #[error("regra desconhecida: {0}")]
    RegraDesconhecida(String),
    #[error("período invertido")]
    PeriodoInvertido,
    #[error("data fora do alcance")]
    DataForaDoAlcance,
}

fn data_br(d: NaiveDate) -> String {
    format!("{:02}/{:02}/{:04}", d.day(), d.month(), d.year())
}

/// 11/01/2003, quando o Código Civil de 2002 entrou em vigor (art. 2.028: regra de transição).
const VIGENCIA_CC: (i32, u32, u32) = (2003, 1, 11);
/// Lei 14.010/2020, art. 3º: prescrição e decadência pararam entre estas duas datas.
const PANDEMIA: ((i32, u32, u32), (i32, u32, u32)) = ((2020, 6, 12), (2020, 10, 30));

fn data((a, m, d): (i32, u32, u32)) -> Result<NaiveDate, ErroPrescricao> {
    NaiveDate::from_ymd_opt(a, m, d).ok_or(ErroPrescricao::DataForaDoAlcance)
}

fn somar_dias(d: NaiveDate, dias: i64) -> Result<NaiveDate, ErroPrescricao> {
    Duration::try_days(dias)
        .and_then(|x| d.checked_add_signed(x))
        .ok_or(ErroPrescricao::DataForaDoAlcance)
}

/// Art. 132: o dia do começo não conta; o prazo em meses e anos vence no dia de igual número, ou no
/// seguinte quando ele não existe (29/02 vira 01/03).
fn somar_prazo(inicio: NaiveDate, prazo: Prazo) -> Result<NaiveDate, ErroPrescricao> {
    match prazo {
        Prazo::Dias(n) => somar_dias(inicio, i64::from(n)),
        Prazo::Anos(n) => {
            let meses = n.checked_mul(12).ok_or(ErroPrescricao::DataForaDoAlcance)?;
            somar_prazo(inicio, Prazo::Meses(meses))
        }
        Prazo::Meses(n) => {
            let fim = inicio
                .checked_add_months(Months::new(n))
                .ok_or(ErroPrescricao::DataForaDoAlcance)?;
            // O chrono recua para 28/02; a lei manda ir para o dia imediato.
            if fim.day() == inicio.day() {
                Ok(fim)
            } else {
                somar_dias(fim, 1)
            }
        }
    }
}

/// Por que a suspensão informada não vale para a regra; `None` quando vale.
fn suspensao_nao_vale(regra: &Regra, s: &Suspensao) -> Option<&'static str> {
    if regra.especie == Especie::Decadencia && s.causa != CausaSuspensao::AbsolutamenteIncapaz {
        // Na decadência só a incapacidade absoluta para o prazo (arts. 207 e 208).
        Some("não se aplica à decadência (art. 207)")
    } else if s.causa == CausaSuspensao::PedidoASeguradora
        && !matches!(
            regra.id,
            "segurado-antigo"
                | "segurado-contra-seguradora"
                | "beneficiario-ou-terceiro-contra-seguradora"
        )
    {
        Some("só vale para quem cobra da seguradora")
    } else {
        None
    }
}

/// As suspensões informadas que valem. O pedido à seguradora só conta uma vez na lei nova.
fn suspensoes_validas<'a>(regra: &Regra, f: &'a Fatos) -> Vec<&'a Suspensao> {
    let mut v: Vec<&Suspensao> = f
        .suspensoes
        .iter()
        .filter(|s| suspensao_nao_vale(regra, s).is_none())
        .collect();
    v.sort_by_key(|s| s.inicio);
    let mut ja_pediu = false;
    v.retain(|s| {
        let repetido = s.causa == CausaSuspensao::PedidoASeguradora
            && regra.id != "segurado-antigo"
            && ja_pediu;
        ja_pediu |= s.causa == CausaSuspensao::PedidoASeguradora;
        !repetido
    });
    v
}

/// O recomeço é do último ato do processo (art. 202, parágrafo único).
fn precisa_do_ultimo_ato(c: CausaInterrupcao) -> bool {
    matches!(
        c,
        CausaInterrupcao::DespachoCitacao
            | CausaInterrupcao::Protesto
            | CausaInterrupcao::AtoJudicialMora
            | CausaInterrupcao::InstituicaoArbitragem
    )
}

/// Um período parado: do primeiro ao último dia, com o artigo.
struct Parada {
    inicio: NaiveDate,
    fim: NaiveDate,
    artigo: &'static str,
}

/// As paradas que valem para a regra, em ordem de início.
fn paradas(regra: &Regra, f: &Fatos) -> Result<Vec<Parada>, ErroPrescricao> {
    let mut v = vec![Parada {
        inicio: data(PANDEMIA.0)?,
        fim: data(PANDEMIA.1)?,
        artigo: "Lei 14.010/2020, art. 3º",
    }];
    for s in suspensoes_validas(regra, f) {
        if let Some(fim) = s.fim {
            v.push(Parada {
                inicio: s.inicio,
                fim,
                artigo: s.causa.artigo(),
            });
        }
    }
    v.sort_by_key(|p| p.inicio);
    Ok(v)
}

/// Os dias parados depois de `inicio` e até `ultimo`, sem contar duas vezes o mesmo dia.
fn dias_parados(paradas: &[Parada], inicio: NaiveDate, ultimo: NaiveDate) -> i64 {
    let mut contado = inicio;
    let mut dias = 0;
    for p in paradas {
        let de = p.inicio.max(contado.succ_opt().unwrap_or(contado));
        let ate = p.fim.min(ultimo);
        if de <= ate {
            dias += (ate - de).num_days() + 1;
            contado = ate;
        }
    }
    dias
}

struct Trecho {
    desde: NaiveDate,
    ultimo: NaiveDate,
    dias: i64,
}

/// Conta o prazo inteiro a partir de `inicio`, já somando as paradas.
fn trecho(
    regra: &Regra,
    paradas: &[Parada],
    inicio: NaiveDate,
    passos: &mut Vec<String>,
) -> Result<Trecho, ErroPrescricao> {
    let mut desde = inicio;
    // Em ordem de início, uma passada basta: cada parada só pode empurrar para a frente.
    for p in paradas {
        if p.inicio <= desde && desde < p.fim {
            desde = p.fim;
            passos.push(format!(
                "O prazo estava parado no começo ({}) e só corre a partir de {}.",
                p.artigo,
                data_br(desde)
            ));
        }
    }
    let base = somar_prazo(desde, regra.prazo)?;
    let mut ultimo = base;
    // Esticar o prazo pode alcançar outra parada; repete até não mudar mais.
    let dias = loop {
        let dias = dias_parados(paradas, desde, ultimo);
        let novo = somar_dias(base, dias)?;
        if novo == ultimo {
            break dias;
        }
        ultimo = novo;
    };
    for p in paradas
        .iter()
        .filter(|p| p.fim > desde && p.inicio <= ultimo)
    {
        passos.push(format!(
            "Parado de {} a {} ({}).",
            data_br(p.inicio),
            data_br(p.fim),
            p.artigo
        ));
    }
    Ok(Trecho {
        desde,
        ultimo,
        dias,
    })
}

/// O dia útil seguinte quando o último dia não tem expediente (art. 132, § 1º). O fórum fecha de
/// 20/12 a 06/01; de 07 a 20/01 só os prazos do processo param (CPC, art. 220), e a
/// prescrição corre.
fn prorrogar(ultimo: NaiveDate) -> Option<NaiveDate> {
    let calendario = Calendario::default();
    let fechado = |d: &NaiveDate| match calendario.sem_expediente(*d) {
        Some(SemExpediente::Recesso) => d.month() == 12 || d.day() <= 6,
        outro => outro.is_some(),
    };
    fechado(&ultimo)
        .then(|| ultimo.iter_days().find(|d| !fechado(d)))
        .flatten()
}

/// O último dia em que ainda dá tempo, já com o dia útil seguinte.
fn limite(ultimo: NaiveDate) -> NaiveDate {
    prorrogar(ultimo).unwrap_or(ultimo)
}

fn contar(regra: &Regra, inicio: NaiveDate, f: &Fatos) -> Result<Conta, ErroPrescricao> {
    let prazo = match regra.prazo {
        Prazo::Anos(1) => "1 ano".to_string(),
        Prazo::Anos(n) => format!("{n} anos"),
        Prazo::Meses(n) => format!("{n} meses"),
        Prazo::Dias(n) => format!("{n} dias"),
    };
    let mut passos = vec![format!(
        "Prazo de {prazo} ({}), contado de {}.",
        regra.artigo,
        data_br(inicio)
    )];
    if f.ciencia.is_some() && regra.comeco() == Comeco::Fixo {
        passos.push(format!(
            "A lei fixa o começo deste prazo ({}); a data da ciência não muda a conta.",
            regra.conta_de
        ));
    }
    let validas = suspensoes_validas(regra, f);
    for s in &f.suspensoes {
        if let Some(motivo) = suspensao_nao_vale(regra, s) {
            passos.push(format!(
                "A suspensão informada ({}) {motivo}.",
                s.causa.artigo()
            ));
        } else if !validas.iter().any(|v| std::ptr::eq(*v, s)) {
            passos.push(format!(
                "O pedido à seguradora de {} não conta: a suspensão é uma só (Lei 15.040/2024, \
                 art. 127).",
                data_br(s.inicio)
            ));
        }
    }
    if validas
        .iter()
        .any(|s| s.causa == CausaSuspensao::ApuracaoCriminal)
    {
        passos.push(
            "O art. 200 só para o prazo se o fato depende de apuração criminal, com inquérito ou \
             ação penal: confira."
                .to_string(),
        );
    }
    let paradas = paradas(regra, f)?;
    let mut t = trecho(regra, &paradas, inicio, &mut passos)?;

    let mut interrupcoes: Vec<&Interrupcao> = f.interrupcoes.iter().collect();
    interrupcoes.sort_by_key(|i| i.vale_de());
    let mut ja_interrompeu = false;
    for i in interrupcoes {
        let (quando, artigo) = (data_br(i.data), i.causa.artigo());
        if regra.especie == Especie::Decadencia {
            passos.push(format!(
                "A interrupção de {quando} ({artigo}) não se aplica à decadência (art. 207)."
            ));
        } else if ja_interrompeu {
            passos.push(format!(
                "A interrupção de {quando} ({artigo}) não conta: só há uma (art. 202, caput)."
            ));
        } else if i.vale_de() < inicio || i.vale_de() > limite(t.ultimo) {
            passos.push(format!(
                "A interrupção de {quando} ({artigo}) está fora do prazo e não conta."
            ));
        } else {
            ja_interrompeu = true;
            if let (Some(pedido), Some(lei)) = (i.propositura, i.causa.volta_ao_pedido()) {
                passos.push(format!(
                    "A interrupção de {quando} volta ao dia do pedido, {} ({lei}), se o autor \
                     cuidou da citação no prazo.",
                    data_br(pedido)
                ));
            }
            let recomeco = i.ultimo_ato.unwrap_or(i.data);
            passos.push(format!(
                "Interrompido em {quando} ({artigo}); recomeça inteiro de {} (art. 202, \
                 parágrafo único).",
                data_br(recomeco)
            ));
            t = trecho(regra, &paradas, recomeco, &mut passos)?;
        }
    }

    let prorrogado = prorrogar(t.ultimo);
    passos.push(format!("Último dia: {}.", data_br(t.ultimo)));
    if let Some(p) = prorrogado {
        passos.push(format!(
            "O último dia não é útil; iria para {} (art. 132, § 1º). O seguro é não contar com isso.",
            data_br(p)
        ));
    }
    Ok(Conta {
        regra: regra.nome.to_string(),
        artigo: regra.artigo.to_string(),
        conta_desde: t.desde,
        ultimo_dia: t.ultimo,
        prorrogado,
        dias_suspensos: u32::try_from(t.dias).unwrap_or(u32::MAX),
        interrompido: ja_interrompeu,
        em_tempo: f.ajuizamento.map(|a| a <= limite(t.ultimo)),
        passos,
    })
}

/// O dia de que a lei manda contar, entre os que foram informados.
fn comeco(regra: &Regra, f: &Fatos) -> Option<NaiveDate> {
    match regra.comeco() {
        Comeco::Ciencia => f.ciencia.or(f.inicio),
        Comeco::Violacao | Comeco::Fixo => f.inicio,
    }
}

/// Até quando o vício oculto podia aparecer, contado da entrega (art. 445, § 1º).
fn prazo_para_aparecer(regra: &Regra) -> Option<Prazo> {
    match regra.id {
        "vicio-oculto-movel" => Some(Prazo::Dias(180)),
        "vicio-oculto-imovel" => Some(Prazo::Anos(1)),
        _ => None,
    }
}

/// O que falta informar para a conta poder ser feita.
fn faltas(regra: &Regra, f: &Fatos) -> Vec<String> {
    let mut falta = Vec::new();
    if prazo_para_aparecer(regra).is_some() {
        if f.inicio.is_none() || f.ciencia.is_none() {
            falta
                .push("as datas da entrega (início) e de quando o vício apareceu (ciência)".into());
        }
    } else if comeco(regra, f).is_none() {
        falta.push(format!("a data de início: conta-se {}", regra.conta_de));
    }
    for s in suspensoes_validas(regra, f) {
        if s.fim.is_none() {
            falta.push(format!(
                "o fim da suspensão de {} ({}): a causa ainda dura ou falta a data em que acabou",
                data_br(s.inicio),
                s.causa.artigo()
            ));
        }
    }
    for i in &f.interrupcoes {
        if regra.especie == Especie::Prescricao
            && i.ultimo_ato.is_none()
            && precisa_do_ultimo_ato(i.causa)
        {
            falta.push(format!(
                "a data do último ato do processo que interrompeu em {} ({})",
                data_br(i.data),
                i.causa.artigo()
            ));
        }
    }
    falta
}

pub fn calcular(f: &Fatos) -> Result<Resposta, ErroPrescricao> {
    let regra =
        regra(&f.regra).ok_or_else(|| ErroPrescricao::RegraDesconhecida(f.regra.clone()))?;
    let suspensao_invertida = f
        .suspensoes
        .iter()
        .any(|s| s.fim.is_some_and(|x| x < s.inicio));
    let interrupcao_invertida = f
        .interrupcoes
        .iter()
        .any(|i| i.vale_de() > i.data || i.ultimo_ato.is_some_and(|x| x < i.data));
    if suspensao_invertida || interrupcao_invertida {
        return Err(ErroPrescricao::PeriodoInvertido);
    }
    let falta = faltas(regra, f);
    let Some(inicio) = comeco(regra, f).filter(|_| falta.is_empty()) else {
        return Ok(Resposta::FaltaProva { falta });
    };

    let mut motivos = Vec::new();
    if inicio < data(VIGENCIA_CC)? {
        motivos.push(
            "o fato é anterior a 11/01/2003: vale a regra de transição do art. 2.028 do Código Civil"
                .to_string(),
        );
    }
    let antes = regra
        .desde
        .map(data)
        .transpose()?
        .is_some_and(|d| inicio < d);
    let depois = regra.ate.map(data).transpose()?.is_some_and(|d| inicio > d);
    if antes || depois {
        motivos.push(format!(
            "a regra \"{}\" ({}) não valia em {}",
            regra.nome,
            regra.artigo,
            data_br(inicio)
        ));
    }
    if let (Some(prazo), Some(entrega)) = (prazo_para_aparecer(regra), f.inicio) {
        let ate = somar_prazo(entrega, prazo)?;
        if inicio > ate {
            motivos.push(format!(
                "o vício apareceu depois de {}, o fim do prazo para aparecer (CC, art. 445, § 1º)",
                data_br(ate)
            ));
        }
    }
    if !motivos.is_empty() {
        return Ok(Resposta::DependeDoJuiz {
            motivos,
            cenarios: Vec::new(),
        });
    }

    let conta = contar(regra, inicio, f)?;
    // Só importa quando nenhuma interrupção valeu: a que valeu é a única (art. 202, caput).
    let pode_faltar = regra.especie == Especie::Prescricao && !conta.interrompido;
    let falta: Vec<String> = f
        .interrupcoes
        .iter()
        .filter(|i| pode_faltar && i.propositura.is_none() && i.data > limite(conta.ultimo_dia))
        .filter_map(|i| {
            i.causa.volta_ao_pedido().map(|lei| {
                format!(
                    "a data em que a ação foi proposta: a interrupção de {} ({}) veio depois do \
                     último dia, mas volta ao dia do pedido ({lei})",
                    data_br(i.data),
                    i.causa.artigo()
                )
            })
        })
        .collect();
    if !falta.is_empty() {
        return Ok(Resposta::FaltaProva { falta });
    }
    let mut cenarios = Vec::new();
    if let Some(ciencia) = f
        .ciencia
        .filter(|c| *c > inicio && regra.comeco() == Comeco::Violacao)
    {
        motivos.push(
            "o prazo corre da violação ou de quando a pessoa soube dela? Quem decide é o juiz"
                .to_string(),
        );
        cenarios.push(contar(regra, ciencia, f)?);
    }
    let renuncia = f.interrupcoes.iter().find(|i| {
        regra.especie == Especie::Prescricao
            && i.causa == CausaInterrupcao::ReconhecimentoPeloDevedor
            && i.data > limite(conta.ultimo_dia)
    });
    if let Some(i) = renuncia {
        motivos.push(format!(
            "o devedor reconheceu a dívida em {}, depois do último dia: pode ser renúncia à \
             prescrição (art. 191)",
            data_br(i.data)
        ));
    }
    if motivos.is_empty() {
        return Ok(Resposta::Calculado(conta));
    }
    cenarios.insert(0, conta);
    Ok(Resposta::DependeDoJuiz { motivos, cenarios })
}

fn relatar_conta(c: &Conta, linhas: &mut Vec<String>) {
    linhas.push(format!("**{}** ({})", c.regra, c.artigo));
    linhas.push(format!("- Último dia: **{}**", data_br(c.ultimo_dia)));
    match c.em_tempo {
        Some(true) if c.prorrogado.is_some() => linhas.push(
            "- Ajuizamento: em tempo, considerando a prorrogação para o dia útil seguinte".into(),
        ),
        Some(true) => linhas.push("- Ajuizamento: em tempo".into()),
        Some(false) => linhas.push("- Ajuizamento: fora do prazo".into()),
        None => {}
    }
    linhas.extend(c.passos.iter().map(|p| format!("- {p}")));
}

pub fn relatorio(r: &Resposta) -> String {
    let mut linhas = Vec::new();
    match r {
        Resposta::Calculado(c) => {
            linhas.push("# Prazo calculado".to_string());
            relatar_conta(c, &mut linhas);
        }
        Resposta::FaltaProva { falta } => {
            linhas.push("# Falta prova".to_string());
            linhas.extend(falta.iter().map(|x| format!("- {x}")));
        }
        Resposta::DependeDoJuiz { motivos, cenarios } => {
            linhas.push("# Depende de decisão do juiz".to_string());
            linhas.extend(motivos.iter().map(|x| format!("- {x}")));
            for (n, c) in cenarios.iter().enumerate() {
                linhas.push(format!("\n## Cenário {}", n + 1));
                relatar_conta(c, &mut linhas);
            }
        }
    }
    linhas.push(
        "\nEstimativa: confira os fatos, a lei especial aplicável e a jurisprudência antes de usar."
            .to_string(),
    );
    linhas.join("\n")
}

#[cfg(test)]
mod testes {
    use super::*;

    type R = Result<(), Box<dyn std::error::Error>>;

    fn fatos(json: serde_json::Value) -> Result<Fatos, serde_json::Error> {
        serde_json::from_value(json)
    }

    fn conta(json: serde_json::Value) -> Result<Conta, Box<dyn std::error::Error>> {
        match calcular(&fatos(json)?)? {
            Resposta::Calculado(c) => Ok(c),
            outra => Err(format!("esperava conta, veio {outra:?}").into()),
        }
    }

    fn dia(s: &str) -> Result<NaiveDate, chrono::ParseError> {
        s.parse()
    }

    #[test]
    fn aluguel_simples_vence_no_mesmo_dia_tres_anos_depois() -> R {
        let c = conta(serde_json::json!({
            "regra": "alugueis", "inicio": "2021-03-10", "ajuizamento": "2024-03-11"
        }))?;
        // 10/03/2024 é domingo: só a prorrogação salva a segunda-feira.
        assert_eq!(c.ultimo_dia, dia("2024-03-10")?);
        assert_eq!(c.prorrogado, Some(dia("2024-03-11")?));
        assert_eq!(c.em_tempo, Some(true));
        Ok(())
    }

    #[test]
    fn recesso_do_forum_prorroga_mas_a_suspensao_do_cpc_nao() -> R {
        assert_eq!(prorrogar(dia("2022-12-20")?), Some(dia("2023-01-09")?));
        assert_eq!(prorrogar(dia("2023-01-10")?), None);
        Ok(())
    }

    #[test]
    fn vinte_e_nove_de_fevereiro_vai_para_primeiro_de_marco() -> R {
        let c = conta(serde_json::json!({"regra": "alugueis", "inicio": "2024-02-29"}))?;
        assert_eq!(c.ultimo_dia, dia("2027-03-01")?);
        Ok(())
    }

    #[test]
    fn pandemia_soma_141_dias_sozinha() -> R {
        let c = conta(serde_json::json!({"regra": "alugueis", "inicio": "2019-01-15"}))?;
        assert_eq!(c.dias_suspensos, 141);
        // 15/01/2022 + 141 dias.
        assert_eq!(c.ultimo_dia, dia("2022-06-05")?);
        Ok(())
    }

    #[test]
    fn suspensao_sobreposta_nao_conta_duas_vezes() -> R {
        let c = conta(serde_json::json!({
            "regra": "alugueis", "inicio": "2019-01-15",
            "suspensoes": [
                {"causa": "conjuges", "inicio": "2020-06-12", "fim": "2020-11-09"},
                {"causa": "conjuges", "inicio": "2020-07-01", "fim": "2020-07-31"}
            ]
        }))?;
        assert_eq!(c.dias_suspensos, 151);
        Ok(())
    }

    #[test]
    fn suspensao_alcancada_so_depois_de_esticar() -> R {
        let c = conta(serde_json::json!({
            "regra": "alugueis", "inicio": "2021-01-10",
            "suspensoes": [
                {"causa": "conjuges", "inicio": "2023-01-01", "fim": "2023-01-20"},
                {"causa": "conjuges", "inicio": "2024-01-15", "fim": "2024-01-24"}
            ]
        }))?;
        // 10/01/2024 + 20 dias alcança a segunda parada, que soma mais 10.
        assert_eq!(c.dias_suspensos, 30);
        assert_eq!(c.ultimo_dia, dia("2024-02-09")?);
        Ok(())
    }

    #[test]
    fn menor_absolutamente_incapaz_so_comeca_aos_dezesseis() -> R {
        let c = conta(serde_json::json!({
            "regra": "reparacao-civil-extracontratual", "inicio": "2021-05-01",
            "suspensoes": [{"causa": "absolutamente_incapaz", "inicio": "2008-08-20", "fim": "2022-08-20"}]
        }))?;
        assert_eq!(c.conta_desde, dia("2022-08-20")?);
        assert_eq!(c.ultimo_dia, dia("2025-08-20")?);
        assert_eq!(c.dias_suspensos, 0);
        Ok(())
    }

    #[test]
    fn interrompe_uma_vez_so_e_recomeca_do_ultimo_ato() -> R {
        let c = conta(serde_json::json!({
            "regra": "divida-liquida-instrumento", "inicio": "2021-02-01",
            "interrupcoes": [
                {"causa": "reconhecimento_pelo_devedor", "data": "2025-04-02"},
                {"causa": "despacho_citacao", "data": "2023-03-01", "ultimo_ato": "2024-05-06"}
            ]
        }))?;
        assert_eq!(c.conta_desde, dia("2024-05-06")?);
        assert_eq!(c.ultimo_dia, dia("2029-05-06")?);
        assert!(c.passos.iter().any(|p| p.contains("só há uma")));
        Ok(())
    }

    #[test]
    fn decadencia_ignora_interrupcao_e_casamento() -> R {
        let c = conta(serde_json::json!({
            "regra": "anulacao-coacao", "inicio": "2021-03-10",
            "suspensoes": [{"causa": "conjuges", "inicio": "2021-04-01"}],
            "interrupcoes": [{"causa": "protesto", "data": "2022-01-01"}]
        }))?;
        assert_eq!(c.ultimo_dia, dia("2025-03-10")?);
        assert_eq!(
            c.passos.iter().filter(|p| p.contains("art. 207")).count(),
            2
        );
        Ok(())
    }

    #[test]
    fn falta_prova_diz_tudo_o_que_falta() -> R {
        let f = fatos(serde_json::json!({
            "regra": "alugueis",
            "suspensoes": [{"causa": "conjuges", "inicio": "2021-04-01"}],
            "interrupcoes": [{"causa": "despacho_citacao", "data": "2022-01-01"}]
        }))?;
        let Resposta::FaltaProva { falta } = calcular(&f)? else {
            return Err("devia faltar prova".into());
        };
        assert_eq!(falta.len(), 3);
        Ok(())
    }

    fn juiz(
        json: serde_json::Value,
    ) -> Result<(Vec<String>, Vec<Conta>), Box<dyn std::error::Error>> {
        match calcular(&fatos(json)?)? {
            Resposta::DependeDoJuiz { motivos, cenarios } => Ok((motivos, cenarios)),
            outra => Err(format!("esperava depender do juiz, veio {outra:?}").into()),
        }
    }

    #[test]
    fn ciencia_posterior_da_dois_cenarios() -> R {
        let (_, c) = juiz(serde_json::json!({
            "regra": "reparacao-civil-extracontratual",
            "inicio": "2021-03-10", "ciencia": "2022-03-10", "ajuizamento": "2024-09-02"
        }))?;
        let em_tempo: Vec<_> = c.iter().map(|x| x.em_tempo).collect();
        assert_eq!(em_tempo, [Some(false), Some(true)]);
        Ok(())
    }

    #[test]
    fn transicao_e_regra_fora_da_vigencia_ficam_sem_conta() -> R {
        for (regra, inicio) in [
            ("geral", "2002-12-30"),
            ("segurado-antigo", "2026-01-05"),
            ("segurado-contra-seguradora", "2024-01-05"),
        ] {
            let (motivos, cenarios) = juiz(serde_json::json!({"regra": regra, "inicio": inicio}))?;
            assert_eq!((motivos.len(), cenarios.len()), (1, 0), "{regra}");
        }
        Ok(())
    }

    #[test]
    fn reconhecer_divida_prescrita_pode_ser_renuncia() -> R {
        let (motivos, c) = juiz(serde_json::json!({
            "regra": "alugueis", "inicio": "2021-03-10",
            "interrupcoes": [{"causa": "reconhecimento_pelo_devedor", "data": "2024-06-03"}]
        }))?;
        assert!(motivos.iter().any(|m| m.contains("renúncia")));
        assert_eq!(c.len(), 1);
        Ok(())
    }

    #[test]
    fn erros_de_entrada() -> R {
        let f = fatos(serde_json::json!({"regra": "nada"}))?;
        assert!(matches!(
            calcular(&f),
            Err(ErroPrescricao::RegraDesconhecida(_))
        ));
        let f = fatos(serde_json::json!({
            "regra": "alugueis", "inicio": "2021-03-10",
            "suspensoes": [{"causa": "conjuges", "inicio": "2021-04-01", "fim": "2021-03-01"}]
        }))?;
        assert_eq!(calcular(&f), Err(ErroPrescricao::PeriodoInvertido));
        assert!(fatos(serde_json::json!({"regra": "alugueis", "comeco": "2021-03-10"})).is_err());
        Ok(())
    }

    /// Casos fictícios, conta feita à mão pelo artigo citado (F78.3, 24/12/2026).
    #[test]
    fn casos_conferidos_na_lei() -> R {
        let casos = [
            // Já interrompido pelo protesto: a confissão não interrompe de novo (202, caput).
            (
                r#"{"regra":"divida-liquida-instrumento","inicio":"2021-02-01","interrupcoes":[{"causa":"protesto_cambial","data":"2023-06-05"},{"causa":"reconhecimento_pelo_devedor","data":"2025-04-02"}]}"#,
                "2028-06-05",
            ),
            // Despacho depois do último dia, ação proposta antes (CPC, 240, § 1º).
            (
                r#"{"regra":"divida-liquida-instrumento","inicio":"2021-02-10","interrupcoes":[{"causa":"despacho_citacao","data":"2026-03-20","propositura":"2026-02-05","ultimo_ato":"2026-09-15"}]}"#,
                "2031-09-15",
            ),
            // O último dia caiu num domingo: o ato da segunda-feira ainda interrompe (132, § 1º).
            (
                r#"{"regra":"alugueis","inicio":"2021-03-10","interrupcoes":[{"causa":"protesto_cambial","data":"2024-03-11"}]}"#,
                "2027-03-11",
            ),
            // Dolo: conta do negócio, não da descoberta (178, II).
            (
                r#"{"regra":"anulacao-erro-dolo-fraude-lesao","inicio":"2021-03-10","ciencia":"2023-03-10"}"#,
                "2025-03-10",
            ),
            // Imóvel, comprador já na posse: metade de um ano são seis meses (445, parte final).
            (
                r#"{"regra":"vicio-redibitorio-imovel-ja-na-posse","inicio":"2025-08-31"}"#,
                "2026-03-01",
            ),
            // Vício oculto: 30 dias da descoberta (445, § 1º).
            (
                r#"{"regra":"vicio-oculto-movel","inicio":"2025-02-01","ciencia":"2025-05-10"}"#,
                "2025-06-09",
            ),
            // Reconsideração da recusa: 31 dias parados, e só o primeiro pedido (Lei 15.040, 127).
            (
                r#"{"regra":"segurado-contra-seguradora","ciencia":"2026-01-10","suspensoes":[{"causa":"pedido_a_seguradora","inicio":"2026-03-01","fim":"2026-03-31"},{"causa":"pedido_a_seguradora","inicio":"2026-05-01","fim":"2026-05-31"}]}"#,
                "2027-02-10",
            ),
            // Venceu durante a parada da pandemia (Lei 14.010, 3º).
            (
                r#"{"regra":"alimentos","inicio":"2020-07-05"}"#,
                "2022-10-30",
            ),
            // Casados até 20/06/2022 (197, I).
            (
                r#"{"regra":"divida-liquida-instrumento","inicio":"2019-01-10","suspensoes":[{"causa":"conjuges","inicio":"2015-05-09","fim":"2022-06-20"}]}"#,
                "2027-06-20",
            ),
            // Ação penal até a sentença definitiva (200).
            (
                r#"{"regra":"reparacao-civil-extracontratual","inicio":"2021-04-10","suspensoes":[{"causa":"apuracao_criminal","inicio":"2021-04-10","fim":"2023-09-18"}]}"#,
                "2026-09-18",
            ),
            // Mediação: 91 dias (Lei 13.140, 17).
            (
                r#"{"regra":"divida-liquida-instrumento","inicio":"2021-04-10","suspensoes":[{"causa":"mediacao","inicio":"2023-02-01","fim":"2023-05-02"}]}"#,
                "2026-07-10",
            ),
            // Mediação não para decadência (207).
            (
                r#"{"regra":"preferencia-condomino","ciencia":"2025-04-10","suspensoes":[{"causa":"mediacao","inicio":"2025-05-01"}]}"#,
                "2025-10-07",
            ),
            // Vítima fez 18 anos já na lei nova (206, § 6º).
            (
                r#"{"regra":"abuso-sexual-crianca-adolescente","inicio":"2026-12-15"}"#,
                "2046-12-15",
            ),
        ];
        for (json, esperado) in casos {
            let c = conta(serde_json::from_str(json)?).map_err(|e| format!("{json}: {e}"))?;
            assert_eq!(c.ultimo_dia, dia(esperado)?, "{json}");
        }
        Ok(())
    }

    #[test]
    fn despacho_tardio_sem_a_data_da_acao_falta_prova() -> R {
        let mut json = serde_json::json!({
            "regra": "divida-liquida-instrumento", "inicio": "2021-02-10",
            "interrupcoes": [{"causa": "despacho_citacao", "data": "2026-03-20", "ultimo_ato": "2026-09-15"}]
        });
        let Resposta::FaltaProva { falta } = calcular(&fatos(json.clone())?)? else {
            return Err("devia pedir a data da ação".into());
        };
        assert!(falta[0].contains("proposta"), "{falta:?}");
        // Proposta depois do último dia: não interrompe.
        json["interrupcoes"][0]["propositura"] = "2026-02-11".into();
        let c = conta(json.clone())?;
        assert_eq!((c.ultimo_dia, c.interrompido), (dia("2026-02-10")?, false));
        json["interrupcoes"][0]["propositura"] = "2026-03-21".into();
        assert_eq!(
            calcular(&fatos(json)?),
            Err(ErroPrescricao::PeriodoInvertido)
        );
        Ok(())
    }

    #[test]
    fn vicio_que_apareceu_tarde_demais_vai_ao_juiz() -> R {
        let (motivos, _) = juiz(serde_json::json!({
            "regra": "vicio-oculto-movel", "inicio": "2025-02-01", "ciencia": "2025-09-10"
        }))?;
        assert!(motivos[0].contains("445"), "{motivos:?}");
        Ok(())
    }

    #[test]
    fn relatorio_abre_com_a_resposta_e_termina_com_o_aviso() -> R {
        let r = calcular(&fatos(
            serde_json::json!({"regra": "alugueis", "inicio": "2021-03-10"}),
        )?)?;
        let t = relatorio(&r);
        assert!(t.starts_with("# Prazo calculado"));
        assert!(t.contains("10/03/2024"));
        assert!(t.contains("Estimativa: confira"));
        Ok(())
    }
}
