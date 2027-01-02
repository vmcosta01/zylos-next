//! 33.4 — Portão de avaliação = laço da 34.18 (o harness melhora a si mesmo com portão).
//!
//! O que vem dos artigos (`docs/reverse-engineering/artigos-harness-report.md`):
//!
//! | Regra | Fonte | Onde |
//! |---|---|---|
//! | Um módulo por vez, superfície editável declarada | Shah 2611.22299; §4.14 | [`Superficie`], [`Candidato::superficie`] |
//! | Edição ligada a um grupo de falhas com suporte ≥ 2 | Zhang 2606.09498; §4.14 | [`Regras::suporte_minimo`] |
//! | Zero regressão no conjunto conhecido **e** no separado (`heldout`) | Zhang; 34.18 | [`decidir`] |
//! | Ganho fora da banda de ruído ε | Xia 2609.24972 Eq. 5; §4.11 | [`Regras::ruido`] |
//! | Teto de edições decrescente (cosseno) | Xia, `rrsi/schedule.py` | [`teto_de_edicoes`] |
//! | Teto de tokens por candidato | Shah | [`Regras::teto_tokens`] |
//! | Crítico contra regra específica de benchmark | Xia `critic.py` | [`critico`] |
//! | Juiz diferente do proponente | F33 | [`decidir`] |
//! | Não repetir o que já foi recusado (auditoria de impacto) | Tang 2608.27454; §4.13 | [`Laco`] + `wiki/skill-impact.md` |
//! | Parar quando a melhoria some (3 rodadas sem ganho) | Lee 2607.15524; §4.10 | [`Laco::deve_parar`] |
//! | Não gastar evolução onde o sinal é ralo | Zhou 2608.08466; §4.8 | [`Regras::fidelidade_minima`] |
//! | Separar falha do harness de falha do modelo | Shah §II; §4.6 | [`zylos_agente::julgamento::tipos_falha`] |
//! | Avaliar com pass^k (acertar k de k) | CS 329Z | [`Avaliador`] + [`Regras::k`] |
//!
//! Os dados de avaliação moram em `~/.zylos/evolucao/heldout` (fora da área gravável do
//! conhecimento: [`crate::conhecimento::validar`] recusa esse caminho). Os casos herméticos
//! da 34.2 (`zylos-regressao`) entram pelo trait [`Avaliador`].

use std::collections::{BTreeMap, BTreeSet};

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use zylos_agente::coorte::{Cobertura, Coorte};

use crate::anti_sorte::{self, Evidencia, Medida, RegrasAntiSorte, Veredito};

/// As partes do harness que a evolução pode editar (uma por candidato).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Superficie {
    /// Texto de uma skill própria.
    Skill,
    /// Memória e wiki (contexto).
    Contexto,
    /// Instrução (`ALMA.md`): sempre nível 2.
    Instrucao,
    /// Quais ferramentas o bot vê e como são descritas: sempre nível 2.
    Ferramentas,
    /// Verificação antes de parar e laço de repetição (hooks de ciclo de vida, §4.15).
    Verificacao,
}

/// Uma proposta de edição.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Candidato {
    pub id: String,
    pub superficie: Superficie,
    /// O módulo tocado (nome da skill, arquivo de memória, bot...). Um só.
    pub modulo: String,
    /// O texto novo (para o crítico).
    pub texto: String,
    /// Grupo de falhas que a edição quer corrigir (assinatura da 34.2).
    pub falha_alvo: String,
    /// Quem propôs (modelo ou componente).
    pub proponente: String,
    /// Tokens gastos para propor.
    pub tokens: u64,
    /// Rodada do laço (0, 1, ...), para o teto decrescente.
    pub rodada: u32,
    /// Quantas linhas mudam (o tamanho da edição).
    pub linhas_mudadas: u32,
    /// Id do componente no manifesto da superfície (36.7). `None` = nome da `superficie`.
    #[serde(default)]
    pub componente: Option<String>,
}

/// Um caso de avaliação.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CasoAval {
    pub id: String,
    /// Assinatura do grupo de falhas de onde veio.
    pub grupo: String,
    /// `true` = separado (`heldout`); o proponente nunca vê.
    pub separado: bool,
    /// Texto que identifica o caso (pergunta, saída esperada), para o crítico.
    pub marcas: Vec<String>,
}

/// O juiz (ou a infraestrutura dele) falhou: timeout, modelo fora, sandbox quebrado.
/// Nunca é falha do candidato (36.2): o caso sai do denominador.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
#[error("avaliador indisponível: {motivo}")]
pub struct AvaliadorIndisponivel {
    pub motivo: String,
}

impl AvaliadorIndisponivel {
    pub fn new(motivo: impl Into<String>) -> Self {
        Self {
            motivo: motivo.into(),
        }
    }
}

/// Como o avaliador roda o candidato (36.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Execucao {
    /// Não executa código do candidato (texto lido por modelo, replay hermético).
    SemCodigo,
    /// Executa código do candidato só pelo executor do `zylos-sandbox` (ambiente limpo).
    Sandbox,
    /// Executa código do candidato direto no processo: o portão recusa.
    Direto,
}

/// Quem roda um caso com ou sem o candidato e diz se passou. Para casos herméticos (34.2)
/// é o replay sem rede; para skills e contexto, uma execução com modelo (custa).
#[async_trait]
pub trait Avaliador: Send + Sync {
    /// Nome do juiz (tem de ser diferente do proponente).
    fn nome(&self) -> &str;
    /// Roda o caso uma vez. `candidato = None` = harness atual. `Err` = o juiz falhou
    /// (não o candidato).
    async fn rodar(
        &self,
        caso: &CasoAval,
        candidato: Option<&Candidato>,
    ) -> Result<Rodagem, AvaliadorIndisponivel>;
    /// Roda o caso sem a skill (conjunto vazio). Padrão: indisponível.
    async fn rodar_vazio(&self, _caso: &CasoAval) -> Result<Rodagem, AvaliadorIndisponivel> {
        Err(AvaliadorIndisponivel::new(
            "este avaliador não mede sem a skill",
        ))
    }
    /// 115.3: o caso passa com a maioria das k rodadas, e não com todas. Só para ensaio com
    /// ferramentas, em que um passo a mais ou a menos muda o resultado sem mudar o bot.
    fn por_maioria(&self, _caso: &CasoAval) -> bool {
        false
    }
    /// Como o código do candidato é executado. Quem executa código tem de dizer `Sandbox`.
    fn execucao(&self) -> Execucao {
        Execucao::SemCodigo
    }
}

/// Uma rodada de um caso.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rodagem {
    pub passou: bool,
    pub tokens: u64,
    /// Disse "pronto" sem diff nem teste rodado (34.18: tem de ser zero).
    pub pronto_sem_prova: bool,
    /// O rastro mostra que o resultado pode ter sido fabricado (70.8): passar assim não conta.
    #[serde(default)]
    pub contaminada: bool,
}

/// Limites do portão.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Regras {
    /// Rodadas por caso (pass^k: passa só se passa nas k).
    pub k: u32,
    /// Banda de ruído (fração de casos). Xia mede 0,017 em código.
    pub ruido: f64,
    /// Teto de tokens por candidato (proposta + avaliação).
    pub teto_tokens: u64,
    /// Suporte mínimo do grupo de falhas alvo.
    pub suporte_minimo: usize,
    /// Linhas por edição: começa em `b_max` e cai até `b_min` em `rodadas_total`.
    pub b_min: u32,
    pub b_max: u32,
    pub rodadas_total: u32,
    /// Rodadas seguidas sem ganho para parar.
    pub paciencia: u32,
    /// Taxa mínima de acerto do harness atual no grupo alvo para valer evoluir.
    /// Abaixo disso o sinal é ralo demais (Zhou: nenhum ganho onde o modelo base não alcança).
    pub fidelidade_minima: f64,
    /// F44.12: depois do aceite do portão, o candidato ainda passa pelo portão anti-sorte
    /// (fatia selada = casos separados, segundo conjunto = os demais). Desligado por
    /// padrão até uma rodada real medir quanto ele recusa; `ZYLOS_ANTI_SORTE=1` liga
    /// no laço do gateway ([`RegrasAntiSorte::do_ambiente`]).
    #[serde(default)]
    pub anti_sorte: Option<RegrasAntiSorte>,
    /// 71.33: mede o conjunto vazio (sem a skill) uma vez e recusa o candidato que não o
    /// supera, inclusive o que empata: skill que só acrescenta texto não entra. Desligado por
    /// padrão, porque recusa propostas neutras; `ZYLOS_PORTAO_VAZIO=1` liga no laço do gateway
    /// ([`Regras::vazio_do_ambiente`]).
    #[serde(default)]
    pub exigir_ganho_sobre_vazio: bool,
}

impl Default for Regras {
    fn default() -> Self {
        Self {
            k: 3,
            ruido: 0.017,
            teto_tokens: 60_000,
            suporte_minimo: 2,
            b_min: 4,
            b_max: 40,
            rodadas_total: 10,
            paciencia: 3,
            fidelidade_minima: 0.0,
            anti_sorte: None,
            exigir_ganho_sobre_vazio: false,
        }
    }
}

impl Regras {
    /// `ZYLOS_PORTAO_VAZIO=1` liga a medição contra o conjunto vazio (F71.33).
    pub fn vazio_do_ambiente() -> bool {
        std::env::var("ZYLOS_PORTAO_VAZIO").is_ok_and(|v| v == "1")
    }
}

/// `b_t = ceil(b_min + (b_max − b_min) · ½ · (1 + cos(π t / T)))` (RRSI, `schedule.py`).
pub fn teto_de_edicoes(t: u32, r: &Regras) -> u32 {
    let tt = r.rodadas_total.max(1) as f64;
    let t = (t as f64).min(tt);
    let b = r.b_min as f64
        + (r.b_max.saturating_sub(r.b_min)) as f64
            * 0.5
            * (1.0 + (std::f64::consts::PI * t / tt).cos());
    b.ceil() as u32
}

/// Crítico (pré-checagem): recusa candidato que cita um caso de avaliação (id ou marca),
/// ou que embute regra feita para passar num caso específico.
pub fn critico(c: &Candidato, casos: &[CasoAval]) -> Result<(), String> {
    let texto = c.texto.to_lowercase();
    for caso in casos {
        // Ids curtos dariam falso positivo ("a" está em qualquer texto).
        if caso.id.chars().count() >= 6 && texto.contains(&caso.id.to_lowercase()) {
            return Err(format!("cita o caso {}", caso.id));
        }
        for m in &caso.marcas {
            let m = m.trim().to_lowercase();
            if m.chars().count() >= 12 && texto.contains(&m) {
                return Err(format!("copia texto do caso {}", caso.id));
            }
        }
    }
    for proibido in [
        "heldout",
        "caso de teste",
        "test case",
        "if the task is",
        "se a tarefa for exatamente",
    ] {
        if texto.contains(proibido) {
            return Err(format!("regra específica de avaliação (`{proibido}`)"));
        }
    }
    crate::isolamento::tripwire_gabarito(&c.texto, crate::isolamento::MARCADORES_VEREDITO)
}

/// Resultado por caso (pass^k).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Placar {
    /// caso → passou nas k rodadas (ou na maioria, [`Avaliador::por_maioria`]).
    pub passou: BTreeMap<String, bool>,
    pub tokens: u64,
    /// Rodadas feitas (o caso que falha para cedo, então tokens/rodagens é o custo justo).
    #[serde(default)]
    pub rodagens: u32,
    pub prontos_sem_prova: u32,
    /// Casos em que o juiz falhou (36.2): fora do denominador.
    #[serde(default)]
    pub indisponiveis: BTreeSet<String>,
    /// Motivo de cada caso indisponível, por id do caso.
    #[serde(default)]
    pub motivos_indisponiveis: BTreeMap<String, String>,
    /// Casos que passaram de forma suspeita (70.8): contam como falha e aparecem à parte.
    #[serde(default)]
    pub contaminados: BTreeSet<String>,
    /// Quantas tarefas da coorte foram de fato medidas (70.1).
    #[serde(default)]
    pub cobertura: Option<Cobertura>,
}

impl Placar {
    /// Soma uma rodada do caso e diz se ela vale como vitória.
    fn somar(&mut self, caso: &str, g: &Rodagem) -> bool {
        self.tokens += g.tokens;
        self.rodagens += 1;
        if g.pronto_sem_prova {
            self.prontos_sem_prova += 1;
        }
        if g.passou && g.contaminada {
            self.contaminados.insert(caso.to_string());
        }
        g.passou && !g.contaminada
    }

    fn indisponivel(&mut self, caso: &str, e: AvaliadorIndisponivel) {
        tracing::warn!(caso, "{e}");
        self.indisponiveis.insert(caso.to_string());
        self.motivos_indisponiveis
            .insert(caso.to_string(), e.motivo);
    }

    pub fn taxa(&self, filtro: impl Fn(&str) -> bool) -> f64 {
        let v: Vec<bool> = self
            .passou
            .iter()
            .filter(|(id, _)| filtro(id))
            .map(|(_, p)| *p)
            .collect();
        if v.is_empty() {
            0.0
        } else {
            v.iter().filter(|p| **p).count() as f64 / v.len() as f64
        }
    }
}

/// 70.1: a coorte destes casos e quantos deles o placar mediu. `None` sem casos ou com dois
/// casos diferentes de mesmo id.
fn cobertura(casos: &[CasoAval], p: &Placar) -> Option<Cobertura> {
    let tarefas = casos.iter().map(|c| {
        let conteudo = [c.grupo.as_str(), c.marcas.join("\0").as_str()].join("\0");
        (c.id.clone(), conteudo)
    });
    match Coorte::declarar(tarefas, 0, None) {
        Ok(c) => Some(c.cobertura(p.passou.keys().map(String::as_str))),
        Err(e) => {
            tracing::warn!("placar sem coorte: {e}");
            None
        }
    }
}

/// O placar do conjunto vazio, ou `None` quando o avaliador não sabe medir sem a skill: aí o
/// portão decide como antes, e o log diz.
pub async fn medir_vazio(av: &dyn Avaliador, casos: &[CasoAval], r: &Regras) -> Option<Placar> {
    let v = placar_vazio(av, casos, r).await;
    if v.passou.is_empty() {
        tracing::warn!("conjunto vazio sem medida: o portão segue sem ele");
        return None;
    }
    Some(v)
}

/// Roda todos os casos k vezes sem a skill (F71.33). Caso em que o juiz falha vai
/// para `indisponiveis`.
pub async fn placar_vazio(av: &dyn Avaliador, casos: &[CasoAval], r: &Regras) -> Placar {
    medir(av, casos, Quem::SemSkill, r).await
}

/// Roda todos os casos k vezes. Caso em que o juiz falha vai para `indisponiveis`.
pub async fn placar(
    av: &dyn Avaliador,
    casos: &[CasoAval],
    candidato: Option<&Candidato>,
    r: &Regras,
) -> Placar {
    medir(av, casos, Quem::Skill(candidato), r).await
}

#[derive(Clone, Copy)]
enum Quem<'a> {
    SemSkill,
    /// `None` = a skill atual.
    Skill(Option<&'a Candidato>),
}

async fn medir(av: &dyn Avaliador, casos: &[CasoAval], quem: Quem<'_>, r: &Regras) -> Placar {
    let mut p = Placar::default();
    let k = r.k.max(1);
    'casos: for caso in casos {
        let precisa = if av.por_maioria(caso) { k / 2 + 1 } else { k };
        let (mut certas, mut erradas) = (0, 0);
        // Para assim que o resultado do caso está decidido.
        while certas < precisa && erradas <= k - precisa {
            let g = match quem {
                Quem::SemSkill => av.rodar_vazio(caso).await,
                Quem::Skill(c) => av.rodar(caso, c).await,
            };
            match g {
                Ok(g) if p.somar(&caso.id, &g) => certas += 1,
                Ok(_) => erradas += 1,
                Err(e) => {
                    p.indisponivel(&caso.id, e);
                    continue 'casos;
                }
            }
        }
        p.passou.insert(caso.id.clone(), certas >= precisa);
    }
    p.cobertura = cobertura(casos, &p);
    p
}

/// A decisão do portão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "veredito", rename_all = "snake_case")]
pub enum Decisao {
    Aceito {
        ganho: f64,
    },
    Recusado {
        motivo: String,
    },
    /// O juiz falhou em mais da metade dos casos: nada se conclui (36.2).
    Indecisivo {
        razao: String,
        casos_afetados: usize,
    },
}

/// Decide um candidato (função pura sobre os placares).
#[allow(
    clippy::too_many_arguments,
    reason = "decidir é função pura sobre o contexto completo do laço"
)]
pub fn decidir(
    c: &Candidato,
    casos: &[CasoAval],
    base: &Placar,
    novo: &Placar,
    juiz: &str,
    suporte_do_alvo: usize,
    recusados: &BTreeSet<String>,
    r: &Regras,
) -> Decisao {
    decidir_com_vazio(
        c,
        casos,
        base,
        novo,
        None,
        juiz,
        suporte_do_alvo,
        recusados,
        r,
    )
}

/// Decide um candidato com o placar do conjunto vazio (F71.33), quando medido.
/// Sem vazio, é o comportamento de hoje.
#[allow(
    clippy::too_many_arguments,
    reason = "decidir_com_vazio é função pura sobre o contexto completo do laço"
)]
pub fn decidir_com_vazio(
    c: &Candidato,
    casos: &[CasoAval],
    base: &Placar,
    novo: &Placar,
    vazio: Option<&Placar>,
    juiz: &str,
    suporte_do_alvo: usize,
    recusados: &BTreeSet<String>,
    r: &Regras,
) -> Decisao {
    let recusa = |m: String| Decisao::Recusado { motivo: m };
    if juiz == c.proponente {
        return recusa("o juiz é o próprio proponente".into());
    }
    if recusados.contains(&chave(c)) {
        return recusa("a mesma edição já foi recusada antes".into());
    }
    if suporte_do_alvo < r.suporte_minimo {
        return recusa(format!(
            "o grupo de falhas alvo tem suporte {suporte_do_alvo} (< {})",
            r.suporte_minimo
        ));
    }
    let teto = teto_de_edicoes(c.rodada, r);
    if c.linhas_mudadas > teto {
        return recusa(format!(
            "edição de {} linhas passa do teto de {teto} nesta rodada",
            c.linhas_mudadas
        ));
    }
    if let Err(m) = critico(c, casos) {
        return recusa(format!("crítico: {m}"));
    }
    if c.tokens + novo.tokens > r.teto_tokens {
        return recusa(format!(
            "gastou {} tokens (teto {})",
            c.tokens + novo.tokens,
            r.teto_tokens
        ));
    }
    if novo.prontos_sem_prova > 0 {
        return recusa(format!(
            "{} \"pronto\" sem diff nem teste",
            novo.prontos_sem_prova
        ));
    }
    if let (Some(b), Some(n)) = (&base.cobertura, &novo.cobertura) {
        if b.coorte != n.coorte {
            return recusa("a base e o candidato foram medidos em tarefas diferentes".into());
        }
    }
    // 36.2: caso em que o juiz falhou sai do denominador. Exceção: se passava na base e o
    // juiz só falha com o candidato, quem quebrou pode ter sido o candidato (travou o
    // juiz): conta como regressão, não some.
    let induzidos: BTreeSet<&String> = novo
        .indisponiveis
        .iter()
        .filter(|id| base.passou.get(*id) == Some(&true))
        .collect();
    let fora: BTreeSet<&String> = base
        .indisponiveis
        .iter()
        .chain(novo.indisponiveis.iter())
        .filter(|id| !induzidos.contains(id))
        .collect();
    if !casos.is_empty() && fora.len() * 2 > casos.len() {
        return Decisao::Indecisivo {
            razao: format!(
                "o avaliador falhou em {} de {} casos",
                fora.len(),
                casos.len()
            ),
            casos_afetados: fora.len(),
        };
    }
    let comuns: BTreeSet<&String> = base
        .passou
        .keys()
        .filter(|id| novo.passou.contains_key(*id) && !fora.contains(id))
        .collect();
    let regressoes: Vec<&String> = base
        .passou
        .iter()
        .filter(|(id, passou)| {
            **passou
                && (induzidos.contains(id)
                    || (comuns.contains(id) && novo.passou.get(*id) != Some(&true)))
        })
        .map(|(id, _)| id)
        .collect();
    if !regressoes.is_empty() {
        let separados = casos
            .iter()
            .filter(|k| k.separado && regressoes.contains(&&k.id))
            .count();
        return recusa(format!(
            "regrediu {} caso(s) ({} do separado)",
            regressoes.len(),
            separados
        ));
    }
    let so_comuns = |id: &str| comuns.iter().any(|c| c.as_str() == id);
    let ganho = novo.taxa(so_comuns) - base.taxa(so_comuns);
    if ganho <= r.ruido {
        return recusa(format!(
            "ganho {ganho:.3} dentro da banda de ruído {:.3}",
            r.ruido
        ));
    }
    // F71.33: a taxa a bater é o maior entre o vazio e o atual; empate não basta.
    if let Some(v) = vazio {
        let taxa_vazio = v.taxa(so_comuns);
        if novo.taxa(so_comuns) <= taxa_vazio {
            return recusa(format!(
                "não supera o conjunto vazio: {taxa_vazio:.3} contra {:.3}",
                novo.taxa(so_comuns)
            ));
        }
    }
    Decisao::Aceito { ganho }
}

/// Identidade de uma edição para a auditoria de impacto (módulo + texto).
pub fn chave(c: &Candidato) -> String {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    c.texto.trim().hash(&mut h);
    format!("{:?}:{}:{:016x}", c.superficie, c.modulo, h.finish())
}

/// Onde a auditoria de impacto mora no conhecimento.
pub const CAMINHO_AUDITORIA: &str = "wiki/skill-impact.md";

/// Estado do laço entre rodadas.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Laco {
    pub rodada: u32,
    pub sem_ganho: u32,
    pub recusados: BTreeSet<String>,
    /// Linhas para `wiki/skill-impact.md`.
    pub auditoria: Vec<String>,
    /// O placar sem a skill (71.33), medido uma vez por laço.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vazio: Option<Placar>,
}

impl Laco {
    /// Registra a decisão de uma rodada.
    pub fn registrar(&mut self, c: &Candidato, d: &Decisao) {
        match d {
            Decisao::Aceito { ganho } => {
                self.sem_ganho = 0;
                self.auditoria.push(format!(
                    "- aceito `{}` {:?}/{} (+{ganho:.3}) alvo {}",
                    c.id, c.superficie, c.modulo, c.falha_alvo
                ));
            }
            Decisao::Recusado { motivo } => {
                self.sem_ganho += 1;
                self.recusados.insert(chave(c));
                self.auditoria.push(format!(
                    "- recusado `{}` {:?}/{}: {motivo}",
                    c.id, c.superficie, c.modulo
                ));
            }
            Decisao::Indecisivo {
                razao,
                casos_afetados,
            } => {
                // Infra quebrada não pune o candidato nem conta para a paciência.
                self.auditoria.push(format!(
                    "- indeciso `{}` {:?}/{}: {razao} ({casos_afetados} caso(s))",
                    c.id, c.superficie, c.modulo
                ));
            }
        }
        self.rodada += 1;
    }

    /// Esvazia a auditoria pendente numa mudança que acrescenta as linhas em
    /// `wiki/skill-impact.md` (ação [`crate::Acao::Wiki`], nível 1). `None` se não há nada.
    pub fn mudanca_de_auditoria(&mut self) -> Option<crate::Mudanca> {
        if self.auditoria.is_empty() {
            return None;
        }
        let linhas = std::mem::take(&mut self.auditoria);
        Some(crate::Mudanca {
            origem: crate::Origem::automatica("portao"),
            motivo: format!(
                "auditoria de impacto: {} decisão(ões) do portão",
                linhas.len()
            ),
            acao: None,
            escritas: vec![crate::Escrita::acrescentar(
                CAMINHO_AUDITORIA,
                format!("{}\n", linhas.join("\n")),
            )],
        })
    }

    /// Parar: `paciencia` rodadas seguidas sem ganho, ou fim das rodadas.
    pub fn deve_parar(&self, r: &Regras) -> bool {
        self.sem_ganho >= r.paciencia || self.rodada >= r.rodadas_total
    }
}

/// Avalia um candidato do começo ao fim: fidelidade, placar atual e novo, decisão.
pub async fn avaliar(
    av: &dyn Avaliador,
    c: &Candidato,
    casos: &[CasoAval],
    suporte_do_alvo: usize,
    laco: &Laco,
    r: &Regras,
) -> Result<(Decisao, Placar, Placar), String> {
    if av.execucao() == Execucao::Direto {
        return Ok((
            Decisao::Recusado {
                motivo: "o avaliador roda código do candidato fora do sandbox".into(),
            },
            Placar::default(),
            Placar::default(),
        ));
    }
    let base = placar(av, casos, None, r).await;
    let vazio = match &laco.vazio {
        None if r.exigir_ganho_sobre_vazio => medir_vazio(av, casos, r).await,
        medido => medido.clone(),
    };
    let do_alvo: BTreeSet<&str> = casos
        .iter()
        .filter(|k| k.grupo == c.falha_alvo)
        .map(|k| k.id.as_str())
        .collect();
    if !do_alvo.is_empty() && r.fidelidade_minima > 0.0 {
        let total = casos
            .iter()
            .filter(|k| k.grupo == c.falha_alvo)
            .count()
            .max(1) as f64;
        let ok = base
            .passou
            .iter()
            .filter(|(id, p)| do_alvo.contains(id.as_str()) && **p)
            .count() as f64;
        if ok / total < r.fidelidade_minima {
            return Ok((
                Decisao::Recusado {
                    motivo: "sinal ralo no grupo alvo: não vale evoluir aqui".into(),
                },
                base.clone(),
                base,
            ));
        }
    }
    let novo = placar(av, casos, Some(c), r).await;
    let d = decidir_com_vazio(
        c,
        casos,
        &base,
        &novo,
        vazio.as_ref(),
        av.nome(),
        suporte_do_alvo,
        &laco.recusados,
        r,
    );
    let d = conferir_sorte(d, casos, &base, &novo, laco.recusados.len() + 1, r);
    Ok((d, base, novo))
}

/// F44.12: com [`Regras::anti_sorte`], o aceite ainda passa pelo portão anti-sorte.
/// `variantes`: quantas já foram tentadas, contando esta e as que competem com ela.
pub(crate) fn conferir_sorte(
    d: Decisao,
    casos: &[CasoAval],
    base: &Placar,
    novo: &Placar,
    variantes: usize,
    r: &Regras,
) -> Decisao {
    match (&d, &r.anti_sorte) {
        (Decisao::Aceito { .. }, Some(regras)) => {
            sem_sorte(casos, base, novo, variantes, regras).unwrap_or(d)
        }
        _ => d,
    }
}

/// O veredito do portão anti-sorte. `None` quando não há como julgar
/// (faltam casos separados ou casos de fora deles), e então vale a decisão do portão.
fn sem_sorte(
    casos: &[CasoAval],
    base: &Placar,
    novo: &Placar,
    variantes: usize,
    regras: &RegrasAntiSorte,
) -> Option<Decisao> {
    let nota = |p: &Placar, id: &str| p.passou.get(id).map(|ok| f64::from(u8::from(*ok)));
    let medida = |separado: bool| {
        let mut m = Medida::default();
        for k in casos.iter().filter(|k| k.separado == separado) {
            if let (Some(b), Some(n)) = (nota(base, &k.id), nota(novo, &k.id)) {
                m.base.push(b);
                m.novo.push(n);
            }
        }
        m
    };
    let evidencia = Evidencia {
        selada: medida(true),
        segundo: medida(false),
        vizinhos: vec![],
        variantes: u32::try_from(variantes).unwrap_or(u32::MAX),
        tokens_base: base.tokens / u64::from(base.rodagens.max(1)),
        tokens_novo: novo.tokens / u64::from(novo.rodagens.max(1)),
    };
    if evidencia.selada.base.is_empty() || evidencia.segundo.base.is_empty() {
        return None;
    }
    Some(match anti_sorte::decidir(&evidencia, regras) {
        Veredito::Aceito { ganho, .. } => Decisao::Aceito { ganho },
        Veredito::Recusado { motivo } => Decisao::Recusado {
            motivo: format!("anti-sorte: {motivo}"),
        },
        Veredito::Auditoria { ganho } => Decisao::Indecisivo {
            razao: format!("anti-sorte: ganho {ganho:.3} grande demais, pede auditoria humana"),
            casos_afetados: 0,
        },
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn teto_cai_de_bmax_a_bmin() {
        let r = Regras::default();
        assert_eq!(teto_de_edicoes(0, &r), 40);
        assert_eq!(teto_de_edicoes(10, &r), 4);
        assert!(teto_de_edicoes(5, &r) < 40 && teto_de_edicoes(5, &r) > 4);
        let mut ant = u32::MAX;
        for t in 0..=10 {
            let b = teto_de_edicoes(t, &r);
            assert!(b <= ant);
            ant = b;
        }
    }
}
