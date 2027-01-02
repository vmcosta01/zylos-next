//! F92.2: a ferramenta usada acrescenta à resposta final o que conferiu por código, e fica
//! sabendo quando o modelo não recebeu a saída inteira.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::*;
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Registro, Saida};
use zylos_pensar::bots::SecaoAprovacao;
use zylos_pensar::conversa::{
    ChamadaFerramenta, DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa,
};
use zylos_pensar::linguas::ErroProvedor;

struct Roteiro(Mutex<VecDeque<RespostaConversa>>);

#[async_trait]
impl Cerebro for Roteiro {
    fn provedor(&self) -> &str {
        "falso"
    }
    fn modelo(&self) -> &str {
        "m"
    }
    async fn pensar(
        &self,
        _: &str,
        _: &[Mensagem],
        _: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        Ok(self.0.lock().unwrap().pop_front().expect("roteiro acabou"))
    }
}

/// Lê `tamanho` letras e, no fim, conta o que viu nos rastros.
struct Leitor(Perfil);

#[async_trait]
impl Ferramenta for Leitor {
    fn perfil(&self) -> &Perfil {
        &self.0
    }
    async fn executar(&self, a: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        let n = a["tamanho"].as_u64().unwrap_or(0) as usize;
        if n == 0 {
            return Err(ErroFerramenta::falhou("nada a ler"));
        }
        Ok(Saida::texto("letra ".repeat(n / 6)).com_dados(json!({"rastro": {"tamanho": n}})))
    }
    async fn ao_iniciar(&self, pedido: &str, _: &Contexto) -> Option<String> {
        (pedido == "leia").then(|| "preparo do pedido".to_string())
    }
    async fn ao_concluir(&self, resposta: &str, rastros: &[Value], _: &Contexto) -> Option<String> {
        let cortadas = rastros.iter().filter(|r| r["cortada"] == true).count();
        Some(format!(
            "{} leitura(s), {cortadas} cortada(s), resposta com {} letras",
            rastros.len(),
            resposta.len()
        ))
    }
}

async fn rodar(tamanhos: &[usize]) -> Execucao {
    let mut r = Registro::com_embutidas();
    r.registrar(Leitor(Perfil::novo(
        "teste.ler",
        "lê",
        json!({"type": "object", "properties": {"tamanho": {"type": "integer"}}}),
        Efeito::Leitura,
    )))
    .unwrap();
    let mut v: VecDeque<RespostaConversa> = tamanhos
        .iter()
        .enumerate()
        .map(|(i, n)| RespostaConversa {
            partes: vec![],
            chamadas: vec![ChamadaFerramenta {
                id: format!("c{i}"),
                nome: "teste.ler".into(),
                argumentos: json!({"tamanho": n}),
            }],
            motivo_parada: MotivoParada::Ferramenta,
            uso: None,
        })
        .collect();
    v.push_back(RespostaConversa {
        partes: vec![Parte::texto("Pronto.")],
        chamadas: vec![],
        motivo_parada: MotivoParada::Fim,
        uso: None,
    });
    let pedido = PedidoExecucao {
        bot: "ana".into(),
        sistema: "teste".into(),
        tarefa: "leia".into(),
        historico: vec![],
        limites: Limites::default(),
        aprovacao: SecaoAprovacao::default(),
        conversa_id: None,
        espaco_modo: Default::default(),
    };
    Agente::novo(Arc::new(Roteiro(Mutex::new(v))), r)
        .executar(pedido, CancellationToken::new())
        .await
}

#[tokio::test]
async fn acrescimo_entra_na_resposta_e_a_saida_cortada_vai_marcada() {
    // 9 mil letras cabem; 60 mil são encurtadas; a que falhou não conta.
    let e = rodar(&[9_000, 60_000, 0]).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
    assert_eq!(
        e.resposta.as_deref(),
        Some("Pronto.\n\n2 leitura(s), 1 cortada(s), resposta com 7 letras")
    );
}

#[tokio::test]
async fn sem_usar_a_ferramenta_a_resposta_fica_igual() {
    let e = rodar(&[]).await;
    assert_eq!(e.resposta.as_deref(), Some("Pronto."));
}

#[tokio::test]
async fn o_preparo_da_ferramenta_entra_antes_da_primeira_volta() {
    let e = rodar(&[9_000]).await;
    let textos: Vec<String> = e.mensagens.iter().map(|m| format!("{m:?}")).collect();
    let preparo = textos.iter().position(|t| t.contains("preparo do pedido"));
    let leitura = textos.iter().position(|t| t.contains("letra letra"));
    assert!(preparo.is_some() && preparo < leitura, "{textos:?}");
}
