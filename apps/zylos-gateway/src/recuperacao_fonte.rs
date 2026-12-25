//! F71.1 e F71.2: a fonte de recuperação do gateway.
//!
//! A recuperação no arranque já existe no agente (`zylos_agente::recuperacao`): o
//! envelope entra na primeira volta e fica em `Execucao.recuperacao`. A fonte de
//! dados é a execução mais nova já terminada da mesma conversa, do mesmo tenant,
//! dono e bot. Este módulo monta os `Dados` a partir dela, sem tocar no agente.

use async_trait::async_trait;
use zylos_agente::estado_compacto::{candidatos, Secao};
use zylos_agente::recuperacao::{Dados, Fonte};
use zylos_agente::Execucao;

/// Máximo de erros que o envelope carrega (os mais novos).
const MAX_ERROS: usize = 5;

/// A fonte de recuperação de uma execução nova: os dados já montados da execução
/// anterior.
pub(crate) struct UltimaExecucao {
    dados: Dados,
}

impl UltimaExecucao {
    /// Fonte com os dados de `anterior`.
    pub(crate) fn de(anterior: &Execucao) -> Self {
        Self {
            dados: dados_da(anterior),
        }
    }
}

#[async_trait]
impl Fonte for UltimaExecucao {
    async fn carregar(&self) -> Result<Dados, String> {
        Ok(self.dados.clone())
    }
}

/// Os dados de recuperação de uma execução terminada: o pedido é a tarefa dela; o
/// próximo passo é o primeiro item do plano ainda não feito (em andamento ganha do
/// pendente); as pendências são os outros itens abertos do plano; os erros são o erro
/// final dela e os candidatos de erro das mensagens, até 5, os mais novos.
pub(crate) fn dados_da(e: &Execucao) -> Dados {
    let (proximo_passo, pendencias) = proximo_e_pendencias(&e.plano);
    // Os candidatos vêm na ordem das mensagens: os mais novos primeiro, depois do erro final.
    let candidatos = candidatos(&e.mensagens, &e.arquivo_contexto);
    let erros = e
        .erro
        .iter()
        .cloned()
        .chain(
            candidatos
                .into_iter()
                .rev()
                .filter(|c| c.secao == Secao::Erro)
                .map(|c| c.texto),
        )
        .take(MAX_ERROS)
        .collect();
    Dados {
        pedido: Some(e.tarefa.clone()),
        proximo_passo,
        erros,
        pendencias,
        memorias: Vec::new(),
        complemento: None,
    }
}

/// O primeiro item ainda não feito do plano (em andamento ganha do pendente) e os
/// outros itens abertos, na ordem do plano. Itens feitos ou cancelados não entram.
fn proximo_e_pendencias(plano: &[zylos_agente::ItemPlano]) -> (Option<String>, Vec<String>) {
    let abertos: Vec<&zylos_agente::ItemPlano> = plano
        .iter()
        .filter(|i| i.estado == "fazendo" || i.estado == "pendente")
        .collect();
    let proximo = abertos
        .iter()
        .find(|i| i.estado == "fazendo")
        .or_else(|| abertos.first())
        .map(|i| i.descricao.clone());
    let pendencias = abertos
        .iter()
        .filter(|i| Some(&i.descricao) != proximo.as_ref())
        .map(|i| i.descricao.clone())
        .collect();
    (proximo, pendencias)
}

#[cfg(test)]
mod tests {
    use super::*;
    use zylos_agente::{ItemPlano, PedidoExecucao};

    fn execucao_com_plano() -> Execucao {
        let mut e = Execucao::nova(PedidoExecucao {
            bot: "b".into(),
            sistema: "s".into(),
            tarefa: "refatorar o módulo de login".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: Some("conversa-1".into()),
            espaco_modo: Default::default(),
        });
        e.plano = vec![
            ItemPlano {
                id: "1".into(),
                descricao: "mapear o fluxo atual".into(),
                estado: "feito".into(),
            },
            ItemPlano {
                id: "2".into(),
                descricao: "reescrever o login".into(),
                estado: "fazendo".into(),
            },
            ItemPlano {
                id: "3".into(),
                descricao: "rodar os testes".into(),
                estado: "pendente".into(),
            },
        ];
        e.erro = Some("falhou ao compilar".into());
        e
    }

    #[test]
    fn plano_com_erro_vira_pedido_proximo_passo_pendencia_e_erro() {
        let d = dados_da(&execucao_com_plano());
        assert_eq!(d.pedido.as_deref(), Some("refatorar o módulo de login"));
        assert_eq!(d.proximo_passo.as_deref(), Some("reescrever o login"));
        assert_eq!(d.pendencias, vec!["rodar os testes".to_string()]);
        assert_eq!(d.erros, vec!["falhou ao compilar".to_string()]);
        assert!(d.memorias.is_empty());
        assert_eq!(d.complemento, None);
    }

    #[test]
    fn sem_item_em_andamento_o_primeiro_pendente_e_o_proximo() {
        let mut e = execucao_com_plano();
        e.plano[1].estado = "pendente".into();
        let d = dados_da(&e);
        assert_eq!(d.proximo_passo.as_deref(), Some("reescrever o login"));
        assert_eq!(d.pendencias, vec!["rodar os testes".to_string()]);
    }

    #[test]
    fn plano_vazio_e_sem_erro_nao_tem_proximo_nem_pendencia() {
        let mut e = execucao_com_plano();
        e.plano.clear();
        e.erro = None;
        let d = dados_da(&e);
        assert_eq!(d.pedido.as_deref(), Some("refatorar o módulo de login"));
        assert_eq!(d.proximo_passo, None);
        assert!(d.pendencias.is_empty());
        assert!(d.erros.is_empty());
    }
}
