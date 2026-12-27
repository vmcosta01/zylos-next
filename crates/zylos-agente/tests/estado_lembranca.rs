//! F44.5 e F44.6 ligados no laço: depois de compactar, o modelo recebe o estado de 2 KB e a
//! lembrança do trecho arquivado que casa com o pedido novo. Binário próprio porque liga
//! variáveis de ambiente que os outros testes não podem ver.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::json;
use tokio_util::sync::CancellationToken;
use zylos_agente::*;
use zylos_ferramentas::Registro;
use zylos_pensar::bots::SecaoAprovacao;
use zylos_pensar::conversa::{
    ChamadaFerramenta, DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa,
};
use zylos_pensar::linguas::ErroProvedor;

#[derive(Default)]
struct Olho {
    vistos: Mutex<Vec<Vec<Mensagem>>>,
}

#[async_trait]
impl Cerebro for Olho {
    fn provedor(&self) -> &str {
        "falso"
    }
    fn modelo(&self) -> &str {
        "modelo-falso"
    }
    async fn pensar(
        &self,
        _sistema: &str,
        mensagens: &[Mensagem],
        _ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        self.vistos.lock().expect("trava").push(mensagens.to_vec());
        Ok(RespostaConversa {
            partes: vec![Parte::texto("fim")],
            chamadas: vec![],
            motivo_parada: MotivoParada::Fim,
            uso: None,
        })
    }
}

fn texto(m: &Mensagem) -> String {
    match m {
        Mensagem::Usuario { partes } | Mensagem::ResultadoFerramenta { partes, .. } => partes
            .iter()
            .filter_map(|p| match p {
                Parte::Texto { texto } => Some(texto.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

#[tokio::test]
async fn compactacao_traz_estado_e_lembranca() {
    // O estado (F44.5) vem ligado de fábrica; só a lembrança (F44.6) precisa da chave.
    std::env::remove_var("ZYLOS_ESTADO_COMPACTO");
    std::env::set_var("ZYLOS_LEMBRANCA", "1");
    std::env::set_var("ZYLOS_DOBRAS", "0");
    std::env::set_var("ZYLOS_GRAFO_TRABALHO", "0");
    // Ordem de posição: o resultado mais velho (com a senha) sai primeiro.
    std::env::set_var("ZYLOS_ESTIMADOR", "0");

    let mut e = Execucao::nova(PedidoExecucao {
        bot: "teste".into(),
        sistema: "Você é um teste.".into(),
        tarefa: "leia os registros e arrume config.toml".into(),
        historico: vec![],
        limites: Limites {
            max_tokens_contexto: 100_000,
            ..Limites::default()
        },
        aprovacao: SecaoAprovacao::default(),
        conversa_id: None,
        espaco_modo: Default::default(),
    });
    let mut chamada = |id: &str, nome: &str, args: serde_json::Value, r: String, erro: bool| {
        e.mensagens.push(Mensagem::Assistente {
            partes: vec![],
            chamadas: vec![ChamadaFerramenta {
                id: id.into(),
                nome: nome.into(),
                argumentos: args,
            }],
        });
        e.mensagens.push(Mensagem::ResultadoFerramenta {
            id_chamada: id.into(),
            partes: vec![Parte::texto(r)],
            erro,
        });
    };
    for i in 0..5 {
        let mut r: String = (0..200)
            .map(|j| format!("registro {i}-{j}: normal\n"))
            .collect();
        if i == 0 {
            r.push_str("registro especial: senha do cofre zebra-quartzo-7731\n");
        }
        chamada(&format!("c{i}"), "dados.ler", json!({"n": i}), r, false);
    }
    chamada(
        "w",
        "arquivos.escrever",
        json!({"caminho": "./config.toml", "conteudo": "a=1"}),
        "ok".into(),
        false,
    );
    chamada(
        "t",
        "codigo.executar",
        json!({"comando": "cargo test"}),
        "falhou: teste_cofre".into(),
        true,
    );
    e.mensagens
        .push(Mensagem::usuario("qual era a senha do cofre zebra?"));

    let olho = Arc::new(Olho::default());
    let a = Agente::novo(olho.clone(), Registro::com_embutidas());
    a.pedir_compactacao(&e.id, None);
    a.executar_existente(&mut e, CancellationToken::new()).await;

    let vistos = olho.vistos.lock().expect("trava");
    let primeiro = vistos.first().expect("o modelo foi chamado");
    let tudo: Vec<String> = primeiro.iter().map(texto).collect();
    let estado = tudo
        .iter()
        .find(|t| t.starts_with(estado_compacto::NOTA_ESTADO))
        .unwrap_or_else(|| panic!("sem estado: {tudo:#?}"));
    assert!(estado.len() <= estado_compacto::ORCAMENTO);
    assert!(
        estado.contains("- qual era a senha do cofre zebra?"),
        "{estado}"
    );
    assert!(estado.contains("- editado config.toml (1x)"), "{estado}");
    assert!(
        estado.contains("erro codigo.executar: falhou: teste_cofre"),
        "{estado}"
    );
    let lembranca = tudo
        .iter()
        .find(|t| t.starts_with(lembranca::NOTA_LEMBRANCA))
        .unwrap_or_else(|| panic!("sem lembrança: {tudo:#?}"));
    assert!(lembranca.contains("zebra-quartzo-7731"), "{lembranca}");
    assert_eq!(
        tudo.iter()
            .filter(|t| t.starts_with(lembranca::NOTA_LEMBRANCA))
            .count(),
        1
    );
}
