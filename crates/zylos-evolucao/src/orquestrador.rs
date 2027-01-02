//! Orquestrador da melhoria automática de skills: escolhe sozinho qual skill atacar agora.
//!
//! Lê o registro de falhas (`crate::falhas`: conversas em que a pessoa corrigiu o bot depois
//! de ele ler uma skill), monta casos e alvo com `crate::casos_auto` e guarda quando cada
//! skill foi tentada, para respeitar o descanso e o limite do dia. Nunca mexe em skills
//! instaladas pela pessoa.

use std::collections::BTreeMap;
use std::path::PathBuf;

use chrono::{DateTime, Duration, Utc};

use crate::arquivo::{gravar_json, ler_json};
use crate::casos_auto::{alvo_auto, casos_das_falhas};
use crate::erro::Resultado;
use crate::falhas::{Falha, RegistroFalhas};
use crate::proponente::{Alvo, CasoHeldout};

/// Mínimo de falhas recentes (sem pergunta repetida) para valer a pena atacar a skill.
pub const SUPORTE_MINIMO: usize = 3;
/// Janela das falhas consideradas: 30 dias.
pub const JANELA_DIAS: i64 = 30;
/// Uma skill tentada não volta antes de 7 dias (deu certo ou não).
pub const DESCANSO_DIAS: i64 = 7;
/// No máximo 3 tentativas (de skills diferentes) em 24 horas.
pub const MAX_POR_DIA: usize = 3;
/// Tentativas mais velhas que isso são esquecidas.
const GUARDA_DIAS: i64 = 90;

/// O que o orquestrador decidiu atacar agora.
#[derive(Debug, Clone, PartialEq)]
pub struct Escolha {
    pub skill: String,
    /// Bot que mais falhou nessa skill na janela (empate: o de menor nome); é quem roda a prova.
    pub bot: String,
    pub alvo: Alvo,
    pub casos: Vec<CasoHeldout>,
    /// Quantas falhas na janela (antes de tirar perguntas repetidas).
    pub falhas: usize,
}

/// `<estado>/orquestrador.json`: quando cada skill foi tentada pela última vez.
pub struct EstadoOrquestrador {
    arquivo: PathBuf,
    tentativas: BTreeMap<String, DateTime<Utc>>,
}

impl EstadoOrquestrador {
    /// Arquivo ausente ou estragado = estado vazio (o orquestrador não pode parar por isso).
    pub fn abrir(arquivo: impl Into<PathBuf>) -> Self {
        let arquivo = arquivo.into();
        let tentativas = ler_json(&arquivo).ok().flatten().unwrap_or_default();
        Self {
            arquivo,
            tentativas,
        }
    }

    pub fn ultima(&self, skill: &str) -> Option<DateTime<Utc>> {
        self.tentativas.get(skill).copied()
    }

    /// Quantas tentativas nas últimas 24 h antes de `agora`.
    pub fn tentativas_em_24h(&self, agora: DateTime<Utc>) -> usize {
        let desde = agora - Duration::hours(24);
        self.tentativas
            .values()
            .filter(|t| **t > desde && **t <= agora)
            .count()
    }

    /// Marca e grava. Também esquece tentativas com mais de 90 dias.
    pub fn marcar(&mut self, skill: &str, agora: DateTime<Utc>) -> Resultado<()> {
        self.tentativas.insert(skill.to_string(), agora);
        let limite = agora - Duration::days(GUARDA_DIAS);
        self.tentativas.retain(|_, t| *t >= limite);
        gravar_json(&self.arquivo, &self.tentativas)
    }
}

/// Bot que mais aparece nas falhas (empate → menor nome).
fn bot_mais_frequente(falhas: &[Falha]) -> String {
    let mut contagem: BTreeMap<&str, usize> = BTreeMap::new();
    for f in falhas {
        *contagem.entry(f.bot.as_str()).or_default() += 1;
    }
    contagem
        .into_iter()
        .max_by_key(|(bot, n)| (*n, std::cmp::Reverse(*bot)))
        .map(|(bot, _)| bot.to_string())
        .unwrap_or_default()
}

/// Escolhe a skill a atacar agora, ou `None`.
///
/// `tipo_da_skill(nome)` diz de onde a skill vem: `Some(true)` = escrita pela própria
/// evolução (melhoria aplicada direto), `Some(false)` = embutida no zylos (melhoria vira
/// proposta para a pessoa aprovar), `None` = instalada pela pessoa ou não achada (nunca mexer).
/// `ensaios(nome)` traz os ensaios da skill que a pessoa aprovou (115.4).
pub fn escolher(
    reg: &RegistroFalhas,
    estado: &EstadoOrquestrador,
    agora: DateTime<Utc>,
    tipo_da_skill: &dyn Fn(&str) -> Option<bool>,
    ensaios: &dyn Fn(&str) -> Vec<CasoHeldout>,
) -> Resultado<Option<Escolha>> {
    if estado.tentativas_em_24h(agora) >= MAX_POR_DIA {
        return Ok(None);
    }
    let descanso = agora - Duration::days(DESCANSO_DIAS);
    let janela = agora - Duration::days(JANELA_DIAS);
    let mut melhor: Option<Escolha> = None;
    for skill in reg.skills()? {
        let Some(propria) = tipo_da_skill(&skill) else {
            continue;
        };
        if estado.ultima(&skill).is_some_and(|t| t > descanso) {
            continue;
        }
        let falhas = match reg.recentes(&skill, janela) {
            Ok(f) => f,
            Err(e) => {
                tracing::warn!(skill = %skill, erro = %e, "falhas da skill ilegíveis; pulada");
                continue;
            }
        };
        let (mut casos, exemplos) = casos_das_falhas(&skill, &falhas);
        casos.extend(ensaios(&skill));
        if casos.len() < SUPORTE_MINIMO || !casos.iter().any(|c| c.separado) || exemplos.is_empty()
        {
            continue;
        }
        // Mais casos; empate → mais falhas; empate → menor nome (a ordem de `skills()`).
        let ganha = melhor
            .as_ref()
            .is_none_or(|m| (casos.len(), falhas.len()) > (m.casos.len(), m.falhas));
        if ganha {
            let escolha = Escolha {
                bot: bot_mais_frequente(&falhas),
                alvo: alvo_auto(&skill, propria, exemplos),
                skill,
                casos,
                falhas: falhas.len(),
            };
            melhor = Some(escolha);
        }
    }
    Ok(melhor)
}

#[cfg(test)]
mod testes {
    use super::*;
    use chrono::TimeZone;

    fn momento(seg: i64) -> DateTime<Utc> {
        Utc.timestamp_opt(1_700_000_000 + seg, 0)
            .single()
            .expect("data")
    }

    fn agora() -> DateTime<Utc> {
        momento(1_000_000)
    }

    fn falha(seg: i64, bot: &str, pergunta: &str) -> Falha {
        Falha {
            quando: momento(seg),
            bot: bot.into(),
            execucao: "e".into(),
            pergunta: pergunta.into(),
            resposta: "r".into(),
            correcao: "c".into(),
        }
    }

    /// 12 perguntas distintas: dá casos separados e não separados (conferido no teste).
    fn falhas_distintas(seg0: i64, bot: &str) -> Vec<Falha> {
        (0..12)
            .map(|i| falha(seg0 + i, bot, &format!("pergunta {i}?")))
            .collect()
    }

    fn anotar(reg: &RegistroFalhas, skill: &str, fs: &[Falha]) {
        for f in fs {
            reg.anotar(skill, f).expect("anotar");
        }
    }

    fn registro(dir: &tempfile::TempDir) -> RegistroFalhas {
        RegistroFalhas::abrir(dir.path().join("falhas"))
    }

    fn estado(dir: &tempfile::TempDir, nome: &str) -> EstadoOrquestrador {
        EstadoOrquestrador::abrir(dir.path().join(nome))
    }

    #[test]
    fn escolhe_mais_casos_e_bot_mais_frequente() {
        let dir = tempfile::tempdir().expect("tempdir");
        let reg = registro(&dir);
        let mut a = falhas_distintas(0, "beta");
        a.push(falha(20, "alfa", "outra?"));
        anotar(&reg, "skill-a", &a);
        anotar(&reg, "skill-b", &falhas_distintas(0, "alfa"));
        let e = escolher(
            &reg,
            &estado(&dir, "o.json"),
            agora(),
            &|_| Some(true),
            &|_| vec![],
        )
        .expect("ok")
        .expect("escolha");
        assert_eq!((e.skill.as_str(), e.bot.as_str()), ("skill-a", "beta"));
        assert_eq!(e.falhas, 13);
        assert!(e.alvo.propria);
        assert!(e.casos.iter().any(|c| c.separado) && e.casos.iter().any(|c| !c.separado));
        assert!(!e.alvo.exemplos.is_empty());
    }

    #[test]
    fn empate_de_casos_vai_para_mais_falhas_e_de_bot_para_menor_nome() {
        let dir = tempfile::tempdir().expect("tempdir");
        let reg = registro(&dir);
        anotar(&reg, "skill-a", &falhas_distintas(0, "b"));
        let mut b = falhas_distintas(0, "zulu");
        for f in &mut b[..6] {
            f.bot = "alfa".into();
        }
        b.push(falha(50, "x", "pergunta 1?")); // repetida: mesma quantidade de casos
        b.push(falha(51, "x", "pergunta 2?"));
        anotar(&reg, "skill-b", &b);
        let e = escolher(
            &reg,
            &estado(&dir, "o.json"),
            agora(),
            &|_| Some(false),
            &|_| vec![],
        )
        .expect("ok")
        .expect("escolha");
        assert_eq!((e.skill.as_str(), e.bot.as_str()), ("skill-b", "alfa"));
        assert!(!e.alvo.propria);
    }

    #[test]
    fn pouca_falha_ou_skill_da_pessoa_nao_sao_escolhidas() {
        let dir = tempfile::tempdir().expect("tempdir");
        let reg = registro(&dir);
        anotar(
            &reg,
            "poucas",
            &[falha(0, "b", "p1?"), falha(1, "b", "p2?")],
        );
        anotar(&reg, "da-pessoa", &falhas_distintas(0, "b"));
        let tipo = |s: &str| (s == "poucas").then_some(true);
        assert_eq!(
            escolher(&reg, &estado(&dir, "o.json"), agora(), &tipo, &|_| vec![]).expect("ok"),
            None
        );
    }

    #[test]
    fn falhas_velhas_nao_contam() {
        let dir = tempfile::tempdir().expect("tempdir");
        let reg = registro(&dir);
        anotar(&reg, "skill-a", &falhas_distintas(0, "b"));
        let est = estado(&dir, "o.json");
        let fora = momento(0) + Duration::days(JANELA_DIAS + 1);
        assert_eq!(
            escolher(&reg, &est, fora, &|_| Some(true), &|_| vec![]).expect("ok"),
            None
        );
        let dentro = momento(0) + Duration::days(JANELA_DIAS - 1);
        assert!(escolher(&reg, &est, dentro, &|_| Some(true), &|_| vec![])
            .expect("ok")
            .is_some());
    }

    #[test]
    fn descanso_bloqueia_a_mesma_skill_mas_nao_outra() {
        let dir = tempfile::tempdir().expect("tempdir");
        let reg = registro(&dir);
        anotar(&reg, "skill-a", &falhas_distintas(0, "b"));
        anotar(&reg, "skill-b", &falhas_distintas(0, "b"));
        let mut est = estado(&dir, "o.json");
        est.marcar("skill-a", agora()).expect("marcar");
        let e = escolher(&reg, &est, agora(), &|_| Some(true), &|_| vec![]).expect("ok");
        assert_eq!(e.map(|e| e.skill), Some("skill-b".into()));
        est.marcar("skill-b", agora()).expect("marcar");
        assert_eq!(
            escolher(&reg, &est, agora(), &|_| Some(true), &|_| vec![]).expect("ok"),
            None
        );
        let depois = agora() + Duration::days(DESCANSO_DIAS) + Duration::hours(1);
        let e = escolher(&reg, &est, depois, &|_| Some(true), &|_| vec![]).expect("ok");
        assert_eq!(e.map(|e| e.skill), Some("skill-a".into()));
    }

    #[test]
    fn limite_de_tres_por_dia() {
        let dir = tempfile::tempdir().expect("tempdir");
        let reg = registro(&dir);
        anotar(&reg, "skill-a", &falhas_distintas(0, "b"));
        let mut est = estado(&dir, "cheio.json");
        for i in 0..MAX_POR_DIA {
            est.marcar(&format!("outra-{i}"), agora() - Duration::hours(1))
                .expect("marcar");
        }
        assert_eq!(
            escolher(&reg, &est, agora(), &|_| Some(true), &|_| vec![]).expect("ok"),
            None
        );
        let mut velho = estado(&dir, "velho.json");
        for i in 0..MAX_POR_DIA {
            velho
                .marcar(&format!("outra-{i}"), agora() - Duration::hours(25))
                .expect("marcar");
        }
        assert!(
            escolher(&reg, &velho, agora(), &|_| Some(true), &|_| vec![])
                .expect("ok")
                .is_some()
        );
    }

    #[test]
    fn estado_grava_rele_esquece_e_aguenta_arquivo_estragado() {
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = dir.path().join("orquestrador.json");
        let mut est = EstadoOrquestrador::abrir(&caminho);
        assert_eq!((est.ultima("a"), est.tentativas_em_24h(agora())), (None, 0));
        est.marcar("velha", agora() - Duration::days(GUARDA_DIAS + 1))
            .expect("marcar");
        est.marcar("a", agora()).expect("marcar");
        let relido = EstadoOrquestrador::abrir(&caminho);
        assert_eq!(relido.ultima("a"), Some(agora()));
        assert_eq!(relido.ultima("velha"), None);
        assert_eq!(relido.tentativas_em_24h(agora()), 1);
        std::fs::write(&caminho, "{isto não é json").expect("escrever");
        assert_eq!(EstadoOrquestrador::abrir(&caminho).ultima("a"), None);
    }
}
