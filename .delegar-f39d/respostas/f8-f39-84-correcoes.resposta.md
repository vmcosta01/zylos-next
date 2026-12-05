### EDITAR: examples/tests/ensaio.rs
<<<<<<< ANTES
use std::sync::Arc;
=======
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
>>>>>>> DEPOIS

### EDITAR: examples/tests/ensaio.rs
/// Cérebro que sempre falha com erro de rede.
struct CerebroFalha;

#[async_trait]
impl zylos_agente::Cerebro for CerebroFalha {
    fn provedor(&self) -> &str {
        "falha"
    }
    fn modelo(&self) -> &str {
        "falha"
    }
    async fn pensar(
        &self,
        _sistema: &str,
        _mensagens: &[Mensagem],
        _ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        Err(ErroProvedor::Rede {
            motivo: "ensaio".into(),
        })
    }
}
/// Cérebro que sempre falha com erro de rede.
struct CerebroFalha {
    chamadas: Arc<AtomicUsize>,
}

#[async_trait]
impl zylos_agente::Cerebro for CerebroFalha {
    fn provedor(&self) -> &str {
        "falha"
    }
    fn modelo(&self) -> &str {
        "falha"
    }
    async fn pensar(
        &self,
        _sistema: &str,
        _mensagens: &[Mensagem],
        _ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        self.chamadas.fetch_add(1, Ordering::SeqCst);
        Err(ErroProvedor::Rede {
            motivo: "ensaio".into(),
        })
    }
}
### EDITAR: examples/tests/ensaio.rs
#[tokio::test]
async fn falha_do_provedor() {
    sem_chave_real();
    let registro = Registro::com_embutidas();
    let a = Agente::novo(Arc::new(CerebroFalha), registro);

    let e = a
        .executar(
            PedidoExecucao {
                bot: "falha".into(),
                sistema: "Teste de falha.".into(),
                tarefa: "Execute algo.".into(),
                historico: vec![],
                limites: limites(),
                aprovacao: SecaoAprovacao::default(),
                conversa_id: None,
            },
            CancellationToken::new(),
        )
        .await;

    assert_eq!(e.estado, EstadoExecucao::Falhou);
    assert!(e.erro.is_some());
    assert!(e.erro.as_ref().unwrap().contains("ensaio"));
}
=======
#[tokio::test]
async fn falha_do_provedor() {
    sem_chave_real();
    let chamadas = Arc::new(AtomicUsize::new(0));
    let cerebro = Arc::new(CerebroFalha { chamadas: chamadas.clone() });
    let registro = Registro::com_embutidas();
    let a = Agente::novo(cerebro, registro);

    let e = a
        .executar(
            PedidoExecucao {
                bot: "falha".into(),
                sistema: "Teste de falha.".into(),
                tarefa: "Execute algo.".into(),
                historico: vec![],
                limites: limites(),
                aprovacao: SecaoAprovacao::default(),
                conversa_id: None,
            },
            CancellationToken::new(),
        )
        .await;

    assert_eq!(e.estado, EstadoExecucao::Falhou);
    assert!(e.erro.is_some());
    assert!(e.erro.as_ref().unwrap().contains("ensaio"));
    assert!(chamadas.load(Ordering::SeqCst) <= 5);
}
### EDITAR: examples/tests/ensaio.rs
            0 => Volta::Ferramenta {
                nome: "plano.escrever".into(),
                argumentos: json!({
                    "itens": [
                        {"id": "1", "descricao": "ler"},
                        {"id": "2", "descricao": "escrever"}
                    ]
            },
            1 => Volta::Ferramenta {
                nome: "plano.atualizar".into(),
                argumentos: json!({"id": "1", "estado": "feito"}),
            },
=======
            0 => Volta::Ferramenta {
                nome: zylos_ferramentas::PLANO_ESCREVER.into(),
                argumentos: json!({
                    "itens": [
                        {"id": "1", "descricao": "ler"},
                        {"id": "2", "descricao": "escrever"}
                    ]
            },
            1 => Volta::Ferramenta {
                nome: zylos_ferramentas::PLANO_ATUALIZAR.into(),
                argumentos: json!({"id": "1", "estado": "feito"}),
            },
Constantes `PLANO_ESCREVER`/`PLANO_ATUALIZAR` importadas via prefixo `zylos_ferramentas::` (já em uso). Contador `AtomicUsize` compartilhado via `Arc` para verificar limite de 5 chamadas sem bloquear o loop de orquestração.