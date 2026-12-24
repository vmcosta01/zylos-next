//! Item 70.4: recibo de prova e "não sei".
//!
//! Checagem sem modelo, antes de gastar tokens com o juiz: confirma que a
//! execução tem rastro citável, tarefa, fim e causa, e que a leitura não
//! omitiu passos. Também guarda o placar dos critérios julgados.

use super::{Conclusao, Evidencia, PassoEvidencia};
use crate::Execucao;
use serde::{Deserialize, Serialize};

/// O que falta para o juiz ter prova suficiente para julgar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "falta", rename_all = "snake_case")]
pub enum Falta {
    /// Nenhum passo citável: não há nada para o juiz citar.
    SemRastro,
    /// A tarefa está em branco.
    SemTarefa,
    /// A execução ainda não terminou.
    NaoTerminou,
    /// Terminou sem motivo de fim, sem erro e sem resposta.
    SemCausaDoFim,
    /// Passos de ferramenta citáveis com texto vazio, apagados pela compactação.
    ResultadoPerdido {
        /// Números dos passos de ferramenta sem texto.
        passos: Vec<u32>,
    },
    /// A leitura omitiu passos inteiros.
    LeituraIncompleta {
        /// Quantos passos foram omitidos.
        omitidos: usize,
    },
}

/// Confere se a execução tem prova para julgar, listando as faltas encontradas.
pub fn conferir(e: &Execucao, ev: &Evidencia) -> Vec<Falta> {
    let mut faltas = Vec::new();

    if !ev.passos.iter().any(|p| p.citavel) {
        faltas.push(Falta::SemRastro);
    }

    if e.tarefa.trim().is_empty() {
        faltas.push(Falta::SemTarefa);
    }

    if !e.estado.terminou() {
        faltas.push(Falta::NaoTerminou);
    } else if e.motivo_fim.is_none() && e.erro.is_none() && e.resposta.is_none() {
        faltas.push(Falta::SemCausaDoFim);
    }

    let tem_compactacao = e
        .passos
        .iter()
        .any(|p| p.tipo == crate::TipoPasso::Compactacao);
    if tem_compactacao {
        let ferramentas: Vec<&PassoEvidencia> = ev
            .passos
            .iter()
            .filter(|p| p.citavel && p.tipo == crate::TipoPasso::Ferramenta)
            .collect();
        let perdidos: Vec<u32> = ferramentas
            .iter()
            .filter(|p| p.texto.is_empty())
            .map(|p| p.numero)
            .collect();
        if !ferramentas.is_empty() && perdidos.len() * 2 > ferramentas.len() {
            faltas.push(Falta::ResultadoPerdido { passos: perdidos });
        }
    }

    faltas
}

/// Confere se a leitura omitiu passos inteiros; cortes de texto sozinhos não contam.
pub fn conferir_leitura(r: &super::janelas::Recibo) -> Option<Falta> {
    let omitidos: usize = r
        .omitidos
        .iter()
        .map(|f| f.ate.saturating_sub(f.de) as usize + 1)
        .sum();
    if omitidos > 0 {
        Some(Falta::LeituraIncompleta { omitidos })
    } else {
        None
    }
}

impl std::fmt::Display for Falta {
    /// Escreve a falta como uma frase curta em português para a pessoa.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Falta::SemRastro => write!(f, "sem rastro citável para julgar"),
            Falta::SemTarefa => write!(f, "tarefa em branco"),
            Falta::NaoTerminou => write!(f, "execução ainda não terminou"),
            Falta::SemCausaDoFim => {
                write!(f, "terminou sem causa do fim, erro ou resposta")
            }
            Falta::ResultadoPerdido { passos } => write!(
                f,
                "resultado de {} passo(s) de ferramenta perdido(s) pela compactação",
                passos.len()
            ),
            Falta::LeituraIncompleta { omitidos } => {
                write!(f, "leitura omitiu {} passo(s)", omitidos)
            }
        }
    }
}

/// Placar dos critérios julgados: quantos foram observados, não observados e insuficientes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Placar {
    /// Critérios observados.
    pub observados: u32,
    /// Critérios não observados.
    pub nao_observados: u32,
    /// Critérios sem prova suficiente.
    pub insuficientes: u32,
}

impl Placar {
    /// Soma uma conclusão ao placar.
    pub fn somar(&mut self, c: Conclusao) {
        match c {
            Conclusao::Observado => self.observados += 1,
            Conclusao::NaoObservado => self.nao_observados += 1,
            Conclusao::Insuficiente => self.insuficientes += 1,
        }
    }

    /// Taxa de acerto: observados sobre julgados; insuficiente não entra.
    pub fn taxa(&self) -> Option<f64> {
        let julgados = self.observados + self.nao_observados;
        if julgados == 0 {
            None
        } else {
            Some(self.observados as f64 / julgados as f64)
        }
    }
}

#[cfg(test)]
mod testes {
    use super::super::{evidencia::projetar, Escopo};
    use super::*;
    use crate::TipoPasso;
    use serde_json::json;

    /// Execução mínima com um passo de ferramenta citável e fim com causa.
    fn execucao() -> Execucao {
        Execucao::nova(crate::PedidoExecucao {
            bot: "b".into(),
            sistema: String::new(),
            tarefa: "some 2 e 2".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        })
    }

    /// Fecha um passo de ferramenta com texto, para a evidência ter prova.
    fn passo_ferramenta(e: &mut Execucao) {
        let i = e.novo_passo(
            TipoPasso::Ferramenta,
            json!({
              "nome": "terminal.rodar",
              "id_chamada": "c1",
              "argumentos": { "comando": "echo 4" },
              "erro": false,
            }),
        );
        e.fechar_passo(i);
    }

    /// Execução boa: terminou com causa e tem passo citável.
    #[test]
    fn execucao_boa_sem_faltas() {
        let mut e = execucao();
        passo_ferramenta(&mut e);
        e.estado = crate::EstadoExecucao::Concluida;
        e.motivo_fim = Some(crate::MotivoFim::Resposta);
        e.resposta = Some("4".into());
        let ev = projetar(&e, Escopo::ComResultado);
        assert_eq!(conferir(&e, &ev), Vec::<Falta>::new());
    }

    /// Sem passos citáveis, a falta é SemRastro.
    #[test]
    fn execucao_vazia_da_sem_rastro() {
        let mut e = execucao();
        e.estado = crate::EstadoExecucao::Concluida;
        e.motivo_fim = Some(crate::MotivoFim::Resposta);
        e.resposta = Some("4".into());
        let ev = projetar(&e, Escopo::ComResultado);
        assert_eq!(conferir(&e, &ev), vec![Falta::SemRastro]);
    }

    /// Execução ainda rodando dá NaoTerminou.
    #[test]
    fn rodando_da_nao_terminou() {
        let mut e = execucao();
        passo_ferramenta(&mut e);
        e.estado = crate::EstadoExecucao::Rodando;
        let ev = projetar(&e, Escopo::ComResultado);
        assert_eq!(conferir(&e, &ev), vec![Falta::NaoTerminou]);
    }

    /// Terminou sem motivo, erro ou resposta dá SemCausaDoFim.
    #[test]
    fn terminou_sem_causa() {
        let mut e = execucao();
        passo_ferramenta(&mut e);
        e.estado = crate::EstadoExecucao::Concluida;
        let ev = projetar(&e, Escopo::ComResultado);
        assert_eq!(conferir(&e, &ev), vec![Falta::SemCausaDoFim]);
    }

    /// Um observado, um não observado e oito insuficientes dão taxa 0,5.
    #[test]
    fn placar_taxa_ignora_insuficientes() {
        let mut p = Placar::default();
        p.somar(Conclusao::Observado);
        p.somar(Conclusao::NaoObservado);
        for _ in 0..8 {
            p.somar(Conclusao::Insuficiente);
        }
        assert_eq!(p.taxa(), Some(0.5));
    }
}
