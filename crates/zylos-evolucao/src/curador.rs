//! 33.3 (parte do curador, absorve a 32.6) — Curador ocioso de skills.
//!
//! Regras, vindas do Hermes e do autoharness (34.18):
//!
//! - Só mexe nas skills que a evolução escreveu ([`Dono::Agente`]). Skills da pessoa e de
//!   fora nunca são tocadas.
//! - Dois contadores por skill: `usos` sobe quando a skill é chamada; `vistas` sobe quando
//!   ela é lida (aberta no cockpit, lida por `Read`, mostrada no índice). Uma skill lida mas
//!   não chamada **não** é arquivada.
//! - Skill madura (14 dias de vida) sem uso há 14 dias fica "parada" (aparece no resumo).
//!   Sem uso **e** sem vista há 30 dias é arquivada: vai para `arquivo/skills/<nome>`, num
//!   commit. Nada é apagado.
//! - Roda quando o zylos está ocioso há 2 horas e no máximo uma vez a cada 7 dias.

use std::collections::BTreeMap;
use std::path::PathBuf;

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

use crate::arquivo::{gravar_json, ler_json};
use crate::conhecimento::{Conhecimento, Escrita, Mudanca, Origem};
use crate::erro::Resultado;

/// Quem escreveu a skill.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Dono {
    /// A evolução (revisor de skills, minerador). Só estas o curador toca.
    Agente,
    /// A pessoa.
    Pessoa,
    /// Veio de fora (instalada, assimilada).
    Externo,
}

/// A ficha de uma skill, com os contadores.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FichaSkill {
    pub dono: Dono,
    pub criada_em: DateTime<Utc>,
    #[serde(default)]
    pub usos: u64,
    #[serde(default)]
    pub vistas: u64,
    #[serde(default)]
    pub ultimo_uso: Option<DateTime<Utc>>,
    #[serde(default)]
    pub ultima_vista: Option<DateTime<Utc>>,
    #[serde(default)]
    pub arquivada: bool,
}

/// Os contadores de todas as skills, num JSON fora do git (mudam a todo instante).
#[derive(Debug)]
pub struct Contadores {
    arquivo: PathBuf,
    fichas: BTreeMap<String, FichaSkill>,
}

impl Contadores {
    /// Abre (ou começa vazio).
    pub fn abrir(arquivo: impl Into<PathBuf>) -> Resultado<Self> {
        let arquivo = arquivo.into();
        let fichas = ler_json(&arquivo)?.unwrap_or_default();
        Ok(Self { arquivo, fichas })
    }

    /// Grava no disco.
    pub fn salvar(&self) -> Resultado<()> {
        gravar_json(&self.arquivo, &self.fichas)
    }

    /// Registra uma skill nova (não muda uma que já existe).
    pub fn criada(&mut self, nome: &str, dono: Dono, quando: DateTime<Utc>) {
        self.fichas.entry(nome.to_string()).or_insert(FichaSkill {
            dono,
            criada_em: quando,
            usos: 0,
            vistas: 0,
            ultimo_uso: None,
            ultima_vista: None,
            arquivada: false,
        });
    }

    /// A skill foi chamada. Skill desconhecida entra como [`Dono::Externo`] (nunca arquivada).
    pub fn uso(&mut self, nome: &str, quando: DateTime<Utc>) {
        let f = self.ficha_ou_externa(nome, quando);
        f.usos += 1;
        f.ultimo_uso = Some(quando);
    }

    /// A skill foi lida.
    pub fn vista(&mut self, nome: &str, quando: DateTime<Utc>) {
        let f = self.ficha_ou_externa(nome, quando);
        f.vistas += 1;
        f.ultima_vista = Some(quando);
    }

    /// A ficha de uma skill.
    pub fn ficha(&self, nome: &str) -> Option<&FichaSkill> {
        self.fichas.get(nome)
    }

    /// Todas as fichas, por nome.
    pub fn fichas(&self) -> &BTreeMap<String, FichaSkill> {
        &self.fichas
    }

    fn ficha_ou_externa(&mut self, nome: &str, quando: DateTime<Utc>) -> &mut FichaSkill {
        self.fichas.entry(nome.to_string()).or_insert(FichaSkill {
            dono: Dono::Externo,
            criada_em: quando,
            usos: 0,
            vistas: 0,
            ultimo_uso: None,
            ultima_vista: None,
            arquivada: false,
        })
    }
}

/// Prazos do curador.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Regras {
    /// Tempo sem atividade do zylos para o curador rodar.
    pub ocioso_minimo: Duration,
    /// Intervalo mínimo entre rodadas.
    pub intervalo: Duration,
    /// Idade mínima para o curador olhar a skill.
    pub maturidade: Duration,
    /// Sem uso por este tempo: parada.
    pub parada_apos: Duration,
    /// Sem uso e sem vista por este tempo: arquivada.
    pub arquivar_apos: Duration,
}

impl Default for Regras {
    fn default() -> Self {
        Self {
            ocioso_minimo: Duration::hours(2),
            intervalo: Duration::days(7),
            maturidade: Duration::days(14),
            parada_apos: Duration::days(14),
            arquivar_apos: Duration::days(30),
        }
    }
}

/// O que o curador acha de uma skill.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Veredito {
    Manter,
    /// Sem uso há tempo; aparece no resumo.
    Parada,
    /// Sem uso e sem vista: vai para `arquivo/`.
    Arquivar,
}

/// Avalia uma skill (função pura).
pub fn avaliar(f: &FichaSkill, agora: DateTime<Utc>, r: &Regras) -> Veredito {
    if f.dono != Dono::Agente || f.arquivada || agora - f.criada_em < r.maturidade {
        return Veredito::Manter;
    }
    let ultimo_uso = f.ultimo_uso.unwrap_or(f.criada_em);
    let ultima_atividade = [Some(ultimo_uso), f.ultima_vista]
        .into_iter()
        .flatten()
        .max()
        .unwrap_or(f.criada_em);
    if agora - ultima_atividade >= r.arquivar_apos {
        Veredito::Arquivar
    } else if agora - ultimo_uso >= r.parada_apos {
        Veredito::Parada
    } else {
        Veredito::Manter
    }
}

/// Hora de rodar? Ocioso há `ocioso_minimo` e a última rodada foi há `intervalo` ou mais.
pub fn deve_rodar(
    agora: DateTime<Utc>,
    ultima_rodada: Option<DateTime<Utc>>,
    ultima_atividade: DateTime<Utc>,
    r: &Regras,
) -> bool {
    agora - ultima_atividade >= r.ocioso_minimo
        && ultima_rodada.is_none_or(|u| agora - u >= r.intervalo)
}

/// O que a rodada fez.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Relatorio {
    pub paradas: Vec<String>,
    pub arquivadas: Vec<String>,
    /// Commit do arquivamento (um só para a rodada).
    pub commit: Option<String>,
}

/// Monta a mudança de arquivamento sem aplicar (para passar pela autonomia).
pub fn planejar(
    contadores: &Contadores,
    conhecimento: &Conhecimento,
    agora: DateTime<Utc>,
    r: &Regras,
) -> (Relatorio, Option<Mudanca>) {
    let mut rel = Relatorio::default();
    let mut escritas = Vec::new();
    for (nome, f) in contadores.fichas() {
        match avaliar(f, agora, r) {
            Veredito::Manter => {}
            Veredito::Parada => rel.paradas.push(nome.clone()),
            Veredito::Arquivar => {
                let de = format!("skills/{nome}");
                if conhecimento.raiz().join(&de).exists()
                    && crate::conhecimento::validar(&de).is_ok()
                {
                    let para = format!("arquivo/skills/{nome}-{}", agora.format("%Y%m%d"));
                    escritas.push(Escrita::mover(de, para));
                    rel.arquivadas.push(nome.clone());
                }
            }
        }
    }
    let mudanca = (!escritas.is_empty()).then(|| Mudanca {
        origem: Origem::automatica("curador"),
        motivo: format!("Curador arquiva {} skill(s) sem uso", rel.arquivadas.len()),
        acao: Some(crate::autonomia::Acao::Arquivar.nome().to_string()),
        escritas,
    });
    (rel, mudanca)
}

/// Marca as arquivadas nos contadores depois que o commit entrou.
pub fn marcar_arquivadas(contadores: &mut Contadores, rel: &Relatorio) {
    for nome in &rel.arquivadas {
        if let Some(f) = contadores.fichas.get_mut(nome) {
            f.arquivada = true;
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn t0() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2026-11-01T00:00:00Z")
            .map(|d| d.with_timezone(&Utc))
            .unwrap_or_default()
    }

    fn ficha(dono: Dono) -> FichaSkill {
        FichaSkill {
            dono,
            criada_em: t0(),
            usos: 0,
            vistas: 0,
            ultimo_uso: None,
            ultima_vista: None,
            arquivada: false,
        }
    }

    #[test]
    fn lida_mas_nao_chamada_nao_e_arquivada() {
        let r = Regras::default();
        let mut f = ficha(Dono::Agente);
        f.vistas = 3;
        f.ultima_vista = Some(t0() + Duration::days(40));
        let agora = t0() + Duration::days(45);
        assert_eq!(avaliar(&f, agora, &r), Veredito::Parada);
    }

    #[test]
    fn sem_uso_nem_vista_arquiva_e_so_as_do_agente() {
        let r = Regras::default();
        let agora = t0() + Duration::days(31);
        assert_eq!(avaliar(&ficha(Dono::Agente), agora, &r), Veredito::Arquivar);
        assert_eq!(avaliar(&ficha(Dono::Pessoa), agora, &r), Veredito::Manter);
        assert_eq!(avaliar(&ficha(Dono::Externo), agora, &r), Veredito::Manter);
    }

    #[test]
    fn nova_ou_usada_fica() {
        let r = Regras::default();
        assert_eq!(
            avaliar(&ficha(Dono::Agente), t0() + Duration::days(10), &r),
            Veredito::Manter
        );
        let mut f = ficha(Dono::Agente);
        f.ultimo_uso = Some(t0() + Duration::days(20));
        assert_eq!(avaliar(&f, t0() + Duration::days(30), &r), Veredito::Manter);
    }

    #[test]
    fn so_roda_ocioso_e_uma_vez_por_semana() {
        let r = Regras::default();
        let agora = t0() + Duration::days(10);
        assert!(!deve_rodar(agora, None, agora - Duration::minutes(30), &r));
        assert!(deve_rodar(agora, None, agora - Duration::hours(3), &r));
        assert!(!deve_rodar(
            agora,
            Some(agora - Duration::days(2)),
            agora - Duration::hours(3),
            &r
        ));
    }
}
