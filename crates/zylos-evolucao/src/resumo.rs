//! 33.7 (parte do resumo) — Resumo diário do que a evolução fez sozinha.
//!
//! O nível 1 de autonomia só vale com este resumo: tudo que mudou sem a pessoa pedir
//! aparece aqui, com o commit (para desfazer), as propostas que esperam e o gasto do dia.

use chrono::{DateTime, Duration, NaiveDate, TimeZone, Utc};
use serde::{Deserialize, Serialize};

use crate::conhecimento::{Commit, Origem};
use crate::erro::Resultado;
use crate::evolucao::{EstadoProposta, Evolucao};
use crate::nota_mudanca::NotaMudanca;
use crate::orcamento::Situacao;

/// O resumo de um dia.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResumoDiario {
    pub dia: NaiveDate,
    /// Mudanças feitas sozinha (nível 1), da mais nova para a mais velha.
    pub sozinhas: Vec<Commit>,
    /// Mudanças aprovadas pela pessoa no dia.
    pub aprovadas: Vec<Commit>,
    /// Desfeitas no dia.
    pub desfeitas: Vec<Commit>,
    /// Notas de qualidade das mudanças do dia, da mais nova para a mais velha.
    #[serde(default)]
    pub notas: Vec<NotaMudanca>,
    /// Propostas esperando a pessoa (todas, não só do dia).
    pub pendentes: usize,
    pub orcamento: Situacao,
}

impl ResumoDiario {
    /// Monta o resumo do dia local `dia` (fuso `fuso`).
    pub fn montar<Tz: TimeZone>(ev: &Evolucao, dia: NaiveDate, fuso: &Tz) -> Resultado<Self> {
        let (ini, fim) = limites_do_dia(dia, fuso);
        let commits: Vec<Commit> = ev
            .conhecimento()
            .desde(ini)?
            .into_iter()
            .filter(|c| c.quando < fim)
            .collect();
        let mut r = ResumoDiario {
            dia,
            sozinhas: Vec::new(),
            aprovadas: Vec::new(),
            desfeitas: Vec::new(),
            notas: crate::nota_mudanca::ultimas(&ev.pastas().estado, 200)
                .into_iter()
                .filter(|n| n.quando >= ini && n.quando < fim)
                .take(20)
                .collect(),
            pendentes: ev
                .propostas()?
                .iter()
                .filter(|p| p.estado == EstadoProposta::Pendente)
                .count(),
            orcamento: ev.orcamento().situacao(dia)?,
        };
        for c in commits {
            match c.meta.as_ref().map(|m| &m.origem) {
                Some(Origem::Automatica { componente }) if componente != "inicio" => {
                    r.sozinhas.push(c)
                }
                Some(Origem::Aprovada { .. }) => r.aprovadas.push(c),
                Some(Origem::Desfazer { .. }) => r.desfeitas.push(c),
                _ => {}
            }
        }
        Ok(r)
    }

    /// Algo mudou ou espera a pessoa (vale mandar o resumo pelo canal).
    pub fn tem_novidade(&self) -> bool {
        !(self.sozinhas.is_empty()
            && self.aprovadas.is_empty()
            && self.desfeitas.is_empty()
            && self.pendentes == 0)
    }

    /// Texto para o canal ou o cockpit.
    pub fn para_markdown(&self) -> String {
        let mut s = format!("## Evolução em {}\n\n", self.dia.format("%d/%m/%Y"));
        if self.sozinhas.is_empty() && self.aprovadas.is_empty() && self.desfeitas.is_empty() {
            s.push_str("Nada mudou neste dia.\n");
        }
        secao(&mut s, "Fiz sozinho", &self.sozinhas);
        secao(&mut s, "Aprovado por você", &self.aprovadas);
        secao(&mut s, "Desfeito", &self.desfeitas);
        if !self.notas.is_empty() {
            s.push_str("\n### Qualidade das mudanças\n\n");
            for nota in &self.notas {
                s.push_str(&format!("- {}\n", nota.linha()));
            }
        }
        if self.pendentes > 0 {
            s.push_str(&format!(
                "\n{} proposta(s) esperam sua aprovação.\n",
                self.pendentes
            ));
        }
        let o = &self.orcamento;
        s.push_str(&format!(
            "\nGasto: US$ {:.4} de US$ {:.2}{}.\n",
            o.gasto_usd,
            o.teto_usd,
            if o.esgotado {
                " (teto atingido: a evolução parou até amanhã)"
            } else {
                ""
            }
        ));
        if !self.sozinhas.is_empty() {
            s.push_str(&format!(
                "\nPara desfazer uma mudança: `zylos evolucao desfazer <commit>`; tudo que mudou sozinho desde esse dia: `zylos evolucao desfazer --desde {}`.\n",
                self.dia.format("%Y-%m-%d")
            ));
        }
        s
    }
}

fn secao(s: &mut String, titulo: &str, v: &[Commit]) {
    if v.is_empty() {
        return;
    }
    s.push_str(&format!("\n### {titulo}\n\n"));
    for c in v {
        let curto: String = c.id.chars().take(8).collect();
        s.push_str(&format!("- {} (`{curto}`)\n", c.motivo));
    }
}

/// Começo e fim (em UTC) de um dia local.
pub fn limites_do_dia<Tz: TimeZone>(dia: NaiveDate, fuso: &Tz) -> (DateTime<Utc>, DateTime<Utc>) {
    let meia_noite = dia.and_hms_opt(0, 0, 0).unwrap_or_default();
    let ini = fuso
        .from_local_datetime(&meia_noite)
        .earliest()
        .map(|d| d.with_timezone(&Utc))
        .unwrap_or_else(|| Utc.from_utc_datetime(&meia_noite));
    (ini, ini + Duration::days(1))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::{nota_mudanca, LivroEmMemoria, Pastas, Politica};
    use chrono::Utc;

    #[test]
    fn duas_mudancas_do_mesmo_tamanho_aparecem_com_notas_diferentes() {
        let dir = tempfile::tempdir().unwrap();
        let ev = Evolucao::abrir(
            Pastas::na_casa(dir.path()),
            Politica::default(),
            std::sync::Arc::new(LivroEmMemoria::default()),
        )
        .unwrap();
        let agora = Utc::now();
        let vazio = ResumoDiario::montar(&ev, agora.date_naive(), &Utc).unwrap();
        assert!(!vazio.para_markdown().contains("Qualidade das mudanças"));
        for (alvo, cobertura) in [("relatorio", 0.9), ("prazos", 0.2)] {
            let nota = NotaMudanca {
                quando: agora,
                alvo: alvo.into(),
                cobertura,
                especificidade: 0.5,
                caracteres: 100,
            };
            nota_mudanca::guardar(&ev.pastas().estado, &nota).unwrap();
        }
        let md = ResumoDiario::montar(&ev, agora.date_naive(), &Utc)
            .unwrap()
            .para_markdown();
        assert!(md.contains("### Qualidade das mudanças"), "{md}");
        assert!(md.contains("- relatorio: cobertura 90%"), "{md}");
        assert!(md.contains("- prazos: cobertura 20%"), "{md}");
    }
}
