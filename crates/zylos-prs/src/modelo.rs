//! Tipos comuns da fila: o pull request como o zylos o enxerga.

use serde::{Deserialize, Serialize};

/// Quem pediu a mudança. Decide quais regras de merge automático podem valer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "tipo", content = "nome")]
pub enum Origem {
    /// F33 trilha D: o zylos mexendo no próprio código.
    TrilhaD,
    /// Um bot de código do zylos.
    Bot(String),
    /// O próprio Victor.
    Victor,
    /// Qualquer outro autor (nunca entra na fila sozinho).
    Outro(String),
}

/// Como o arquivo mudou no PR.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "tipo")]
pub enum StatusArquivo {
    Adicionado,
    Modificado,
    Removido,
    Renomeado { de: String },
}

/// Um arquivo do diff, como a API do GitHub devolve.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArquivoMudado {
    pub caminho: String,
    pub adicionadas: u32,
    pub removidas: u32,
    pub status: StatusArquivo,
}

/// Um pull request aberto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pr {
    pub numero: u64,
    pub titulo: String,
    /// Ramo do PR (no mesmo repositório).
    pub ramo: String,
    /// Ramo de destino (o master).
    pub base: String,
    /// Commit da ponta do ramo quando a lista foi lida.
    pub sha: String,
    /// Login de quem abriu.
    pub autor: String,
    pub rascunho: bool,
    /// O ramo vem de outro repositório (fork). Nunca entra na fila.
    pub de_fork: bool,
    /// Ordem de chegada na fila (ISO 8601). Mais antigo entra primeiro.
    pub criado_em: String,
}

/// Estado de um check (job de CI) de um commit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoCheck {
    Rodando,
    Verde,
    Vermelho,
    Cancelado,
    TempoEsgotado,
    /// Pulado ou neutro: não conta nem a favor nem contra.
    Neutro,
}

/// Um check de CI de um commit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Check {
    /// Id do check run (no GitHub Actions é o id do job).
    pub id: u64,
    pub nome: String,
    pub estado: EstadoCheck,
    /// Id da execução do workflow (para rodar de novo), quando for do GitHub Actions.
    pub execucao: Option<u64>,
}

/// Resumo do CI de um commit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SituacaoCi {
    /// Nenhum check ainda.
    SemChecks,
    Rodando,
    Verde,
    Vermelho,
}

/// Junta os checks de um commit numa situação só.
pub fn situacao(checks: &[Check]) -> SituacaoCi {
    let contam: Vec<&Check> = checks
        .iter()
        .filter(|c| c.estado != EstadoCheck::Neutro)
        .collect();
    if contam.is_empty() {
        return SituacaoCi::SemChecks;
    }
    if contam.iter().any(|c| {
        matches!(
            c.estado,
            EstadoCheck::Vermelho | EstadoCheck::Cancelado | EstadoCheck::TempoEsgotado
        )
    }) {
        return SituacaoCi::Vermelho;
    }
    if contam.iter().any(|c| c.estado == EstadoCheck::Rodando) {
        return SituacaoCi::Rodando;
    }
    SituacaoCi::Verde
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(estado: EstadoCheck) -> Check {
        Check {
            id: 1,
            nome: "ci".into(),
            estado,
            execucao: None,
        }
    }

    #[test]
    fn situacao_junta_os_checks() {
        assert_eq!(situacao(&[]), SituacaoCi::SemChecks);
        assert_eq!(situacao(&[c(EstadoCheck::Neutro)]), SituacaoCi::SemChecks);
        assert_eq!(
            situacao(&[c(EstadoCheck::Verde), c(EstadoCheck::Rodando)]),
            SituacaoCi::Rodando
        );
        assert_eq!(
            situacao(&[c(EstadoCheck::Rodando), c(EstadoCheck::Cancelado)]),
            SituacaoCi::Vermelho
        );
        assert_eq!(
            situacao(&[c(EstadoCheck::Verde), c(EstadoCheck::Neutro)]),
            SituacaoCi::Verde
        );
    }
}
