//! Um decisor por ponto sobre um geral (F77.11): o mesmo modelo base com um adaptador para cada
//! ponto em que o adaptador venceu a comparação.

use std::collections::BTreeMap;
use std::sync::Arc;

use async_trait::async_trait;

use crate::{Caso, Decisor, Distribuicao, ErroDecisor, Ponto};

/// Manda cada caso ao especialista do ponto, ou ao geral quando não há um.
pub struct Especialistas {
    nome: String,
    geral: Arc<dyn Decisor>,
    por_ponto: BTreeMap<Ponto, Arc<dyn Decisor>>,
}

impl Especialistas {
    pub fn novo(geral: Arc<dyn Decisor>, por_ponto: BTreeMap<Ponto, Arc<dyn Decisor>>) -> Self {
        let pontos: Vec<&str> = por_ponto.keys().map(Ponto::rotulo).collect();
        Self {
            nome: format!("{}+especialistas({})", geral.nome(), pontos.join(",")),
            geral,
            por_ponto,
        }
    }
}

#[async_trait]
impl Decisor for Especialistas {
    fn nome(&self) -> &str {
        &self.nome
    }

    /// Especialista que não responde não deixa o ponto sem decisor: o geral atende.
    async fn decidir(&self, caso: &Caso) -> Result<Distribuicao, ErroDecisor> {
        if let Some(especialista) = self.por_ponto.get(&caso.ponto) {
            match especialista.decidir(caso).await {
                Err(ErroDecisor::Indisponivel(_)) => {}
                resposta => return resposta,
            }
        }
        self.geral.decidir(caso).await
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::Opcao;

    /// Modelo de mentira: escolhe sempre a mesma opção, ou está fora do ar.
    struct Fixo(&'static str, Option<&'static str>);

    #[async_trait]
    impl Decisor for Fixo {
        fn nome(&self) -> &str {
            self.0
        }

        async fn decidir(&self, caso: &Caso) -> Result<Distribuicao, ErroDecisor> {
            let escolha = self
                .1
                .ok_or_else(|| ErroDecisor::Indisponivel("fora do ar".to_string()))?;
            Distribuicao::nova(vec![(escolha.to_string(), 1.0)], &caso.opcoes)
        }
    }

    #[tokio::test]
    async fn cada_ponto_vai_ao_seu_especialista_e_a_falta_cai_no_geral() {
        let por_ponto: BTreeMap<Ponto, Arc<dyn Decisor>> = BTreeMap::from([
            (
                Ponto::Injecao,
                Arc::new(Fixo("inj", Some("do_ponto"))) as Arc<dyn Decisor>,
            ),
            (Ponto::Juiz, Arc::new(Fixo("juiz", None))),
        ]);
        let decisor = Especialistas::novo(Arc::new(Fixo("base", Some("do_geral"))), por_ponto);
        assert_eq!(decisor.nome(), "base+especialistas(juiz,injecao)");

        for (ponto, esperada) in [
            (Ponto::Injecao, "do_ponto"),
            (Ponto::Juiz, "do_geral"),
            (Ponto::RiscoComando, "do_geral"),
        ] {
            let caso = Caso {
                id: "1".to_string(),
                ponto,
                estado: String::new(),
                opcoes: ["do_ponto", "do_geral"]
                    .map(|id| Opcao {
                        id: id.to_string(),
                        descricao: String::new(),
                    })
                    .to_vec(),
            };
            let escolha = decisor.decidir(&caso).await.unwrap();
            assert_eq!(escolha.escolha(), esperada, "{ponto:?}");
        }
    }
}
