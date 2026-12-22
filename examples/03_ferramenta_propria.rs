//! 03 — Uma ferramenta sua: implemente o trait `Ferramenta` e registre.
//!
//! `cargo run -p zylos-exemplos --example 03_ferramenta_propria`

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::{EstadoExecucao, PedidoExecucao};
use zylos_exemplos::{agente, limites, modelo_real, ultimo_resultado, CerebroRoteiro, Volta};
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro, Saida};

/// Consulta o estoque de um produto (aqui, uma tabela fixa).
struct Estoque {
    perfil: Perfil,
}

#[async_trait]
impl Ferramenta for Estoque {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, args: Value, _ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        // Os argumentos já chegam validados pelo esquema do perfil.
        let produto = args["produto"].as_str().unwrap_or_default();
        let quantidade = match produto {
            "caneta" => 120,
            "caderno" => 8,
            _ => {
                return Err(ErroFerramenta::falhou(format!(
                    "produto {produto} não existe"
                )))
            }
        };
        Ok(Saida::texto(format!("{produto}: {quantidade} unidades")))
    }
}

#[tokio::main]
async fn main() {
    let mut registro = Registro::novo();
    registro
        .registrar(Estoque {
            perfil: Perfil::novo(
                "loja.estoque",
                "Quantas unidades de um produto há no estoque.",
                json!({
                    "type": "object",
                    "properties": {"produto": {"type": "string"}},
                    "required": ["produto"],
                    "additionalProperties": false
                }),
                // Só lê: não pede aprovação e pode rodar em paralelo.
                Efeito::Leitura,
            ),
        })
        .expect("perfil válido");

    let roteiro = CerebroRoteiro::novo(|msgs| match ultimo_resultado(msgs) {
        None => Volta::Ferramenta {
            nome: "loja.estoque".into(),
            argumentos: json!({"produto": "caderno"}),
        },
        Some(r) => Volta::Texto(format!("Temos {r}.")),
    });
    let agente = agente(roteiro, registro);
    let e = agente
        .executar(
            PedidoExecucao {
                espaco_modo: Default::default(),
                bot: "loja".into(),
                sistema: "Você atende a loja.".into(),
                tarefa: "Quantos cadernos temos?".into(),
                historico: vec![],
                limites: limites(),
                aprovacao: Default::default(),
                conversa_id: None,
            },
            CancellationToken::new(),
        )
        .await;
    println!("resposta: {}", e.resposta.clone().unwrap_or_default());
    assert_eq!(e.estado, EstadoExecucao::Concluida, "erro: {:?}", e.erro);
    if !modelo_real() {
        assert!(e.resposta.unwrap().contains("8 unidades"));
    }
}
