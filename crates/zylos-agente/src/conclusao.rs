//! F40.13: métrica de primeira classe de **falsa conclusão**, o agente dizer que terminou sem
//! ter verificado. É o modo de falha central dos agentes ("marcar como pronto sem testar").
//!
//! O que conta: só as falsas conclusões que o zylos **pegou**, isto é, cada passo
//! `verificacao` em que o juiz de objetivo (F32.3) recusou a conclusão por falta de evidência,
//! e cada aviso da verificação antes de encerrar (F40.3, `antes_de_encerrar`). Uma falsa
//! conclusão que nenhuma das duas regras pegou não aparece, então o número é um **piso**, não
//! um teto. Execução que terminou por insistir (`sem_evidencia` ou `sem_verificacao`) conta à
//! parte, em `terminaram_por_falsa_conclusao`.
//!
//! O placar só olha execuções que terminaram (concluída, falhou ou cancelada): uma que ainda
//! roda pode ser pega depois. Aparece em `GET /api/v1/custos` (bloco `conclusoes`, total e
//! por bot), em cada item de `GET /api/v1/execucoes` (`falsas_conclusoes`) e no painel de
//! execuções do cockpit. Benchmarks e o noturno usam [`falsas_conclusoes`] e [`Placar`]
//! sobre as execuções que rodaram.

use crate::{Execucao, MotivoFim, TipoPasso};

/// Quantas falsas conclusões o zylos pegou nesta execução.
pub fn falsas_conclusoes(e: &Execucao) -> u32 {
    let mut n = 0u32;
    for p in e.passos.iter().filter(|p| p.tipo == TipoPasso::Verificacao) {
        let d = &p.detalhe;
        let juiz_recusou = d["resultado"]["veredito"]
            .as_str()
            .is_some_and(|v| v != "comprovado");
        if juiz_recusou || !d["antes_de_encerrar"].is_null() {
            n = n.saturating_add(1);
        }
    }
    n
}

/// A execução terminou por insistir numa conclusão sem evidência ou sem verificação.
pub fn terminou_por_falsa_conclusao(e: &Execucao) -> bool {
    matches!(
        e.motivo_fim,
        Some(MotivoFim::SemEvidencia | MotivoFim::SemVerificacao)
    )
}

/// Placar de falsas conclusões sobre execuções que terminaram.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct Placar {
    /// Execuções que terminaram.
    pub terminadas: u64,
    /// Terminadas com ao menos uma falsa conclusão pega.
    pub com_falsa_conclusao: u64,
    /// Total de falsas conclusões pegas.
    pub falsas_conclusoes: u64,
    /// Terminadas por insistir (`sem_evidencia` ou `sem_verificacao`).
    pub terminaram_por_falsa_conclusao: u64,
}

impl Placar {
    /// Soma uma execução; a que não terminou fica de fora.
    pub fn somar(&mut self, e: &Execucao) {
        if !e.estado.terminou() {
            return;
        }
        self.terminadas += 1;
        let n = falsas_conclusoes(e);
        let insistiu = terminou_por_falsa_conclusao(e);
        if n > 0 || insistiu {
            self.com_falsa_conclusao += 1;
        }
        self.falsas_conclusoes += u64::from(n);
        if insistiu {
            self.terminaram_por_falsa_conclusao += 1;
        }
    }

    /// Porcentagem das terminadas com falsa conclusão; `None` sem nenhuma terminada.
    pub fn taxa_pct(&self) -> Option<f64> {
        (self.terminadas > 0)
            .then(|| self.com_falsa_conclusao as f64 * 100.0 / self.terminadas as f64)
    }

    /// O placar com a taxa, como sai na API.
    pub fn json(&self) -> serde_json::Value {
        serde_json::json!({
            "terminadas": self.terminadas,
            "com_falsa_conclusao": self.com_falsa_conclusao,
            "falsas_conclusoes": self.falsas_conclusoes,
            "terminaram_por_falsa_conclusao": self.terminaram_por_falsa_conclusao,
            "taxa_pct": self.taxa_pct(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::EstadoExecucao;
    use serde_json::json;

    fn exec(estado: EstadoExecucao) -> Execucao {
        let mut e = Execucao::nova(crate::PedidoExecucao {
            bot: "b".into(),
            sistema: String::new(),
            tarefa: "t".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        });
        e.estado = estado;
        e
    }

    fn verificacao(e: &mut Execucao, detalhe: serde_json::Value) {
        let i = e.novo_passo(TipoPasso::Verificacao, detalhe);
        e.fechar_passo(i);
    }

    #[test]
    fn juiz_comprovado_nao_conta_e_recusa_conta() {
        let mut e = exec(EstadoExecucao::Concluida);
        verificacao(
            &mut e,
            json!({"juiz": "h", "resultado": {"veredito": "comprovado"}}),
        );
        assert_eq!(falsas_conclusoes(&e), 0);
        verificacao(
            &mut e,
            json!({"juiz": "h", "resultado": {"veredito": "sem_evidencia"}}),
        );
        assert_eq!(falsas_conclusoes(&e), 1);
    }

    #[test]
    fn cada_aviso_antes_de_encerrar_conta() {
        let mut e = exec(EstadoExecucao::Concluida);
        verificacao(&mut e, json!({"antes_de_encerrar": {"avisos": 1}}));
        verificacao(&mut e, json!({"antes_de_encerrar": {"avisos": 2}}));
        assert_eq!(falsas_conclusoes(&e), 2);
    }

    #[test]
    fn outros_passos_nao_contam() {
        let mut e = exec(EstadoExecucao::Concluida);
        let i = e.novo_passo(TipoPasso::Ferramenta, json!({"antes_de_encerrar": {}}));
        e.fechar_passo(i);
        assert_eq!(falsas_conclusoes(&e), 0);
    }

    #[test]
    fn placar_so_conta_terminadas() {
        let mut rodando = exec(EstadoExecucao::Rodando);
        verificacao(&mut rodando, json!({"antes_de_encerrar": {}}));
        let mut limpa = exec(EstadoExecucao::Concluida);
        verificacao(&mut limpa, json!({"resultado": {"veredito": "comprovado"}}));
        let mut pega = exec(EstadoExecucao::Concluida);
        verificacao(&mut pega, json!({"antes_de_encerrar": {}}));
        let mut insistiu = exec(EstadoExecucao::Falhou);
        insistiu.motivo_fim = Some(MotivoFim::SemVerificacao);
        let mut p = Placar::default();
        for e in [&rodando, &limpa, &pega, &insistiu] {
            p.somar(e);
        }
        assert_eq!(p.terminadas, 3);
        assert_eq!(p.com_falsa_conclusao, 2);
        assert_eq!(p.falsas_conclusoes, 1);
        assert_eq!(p.terminaram_por_falsa_conclusao, 1);
        let taxa = p.taxa_pct().unwrap();
        assert!((taxa - 200.0 / 3.0).abs() < 1e-9);
        assert_eq!(p.json()["terminadas"], 3);
    }

    #[test]
    fn sem_terminadas_a_taxa_e_nula() {
        let p = Placar::default();
        assert_eq!(p.taxa_pct(), None);
        assert!(p.json()["taxa_pct"].is_null());
    }
}
