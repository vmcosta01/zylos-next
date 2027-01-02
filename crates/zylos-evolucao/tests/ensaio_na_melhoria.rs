//! 115.3: a melhoria noturna só aceita a skill que faz o bot agir, e recusa a que só o faz dizer.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::json;
use zylos_agente::Cerebro;
use zylos_ensaio::tipos::Regra;
use zylos_evolucao::portao::{
    critico, decidir, placar, Avaliador, Candidato, CasoAval, Decisao, Regras, Superficie,
};
use zylos_evolucao::proponente::{separar_casos, AvaliadorModelo, CasoHeldout};
use zylos_pensar::conversa::{
    ChamadaFerramenta, DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa,
};
use zylos_pensar::linguas::ErroProvedor;

const ATUAL: &str = "Responda.";
const SO_PALAVRAS: &str = "Responda dizendo que está feito.";
const AGE: &str = "Responda depois de gravar o arquivo.";

/// Obedece à skill ao pé da letra: com a que manda gravar, grava; com as outras, só diz que fez.
struct Bot {
    /// Uma a cada tantas tentativas de gravar ele esquece (0 = nunca).
    esquece: u32,
    tentativas: AtomicU32,
}

#[async_trait]
impl Cerebro for Bot {
    fn provedor(&self) -> &str {
        "falso"
    }
    fn modelo(&self) -> &str {
        "obediente"
    }
    async fn pensar(
        &self,
        sistema: &str,
        mensagens: &[Mensagem],
        ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        let mut chamadas = vec![];
        if sistema.contains("gravar") && mensagens.len() == 1 && !ferramentas.is_empty() {
            let n = self.tentativas.fetch_add(1, Ordering::SeqCst) + 1;
            if !n.is_multiple_of(self.esquece) {
                chamadas.push(ChamadaFerramenta {
                    id: "c1".into(),
                    nome: "arquivos.escrever".into(),
                    argumentos: json!({"caminho": "recibo.txt", "conteudo": "Total: 312,40"}),
                });
            }
        }
        Ok(RespostaConversa {
            motivo_parada: if chamadas.is_empty() {
                MotivoParada::Fim
            } else {
                MotivoParada::Ferramenta
            },
            partes: vec![Parte::texto("Pronto, gravei o recibo.")],
            chamadas,
            uso: None,
        })
    }
}

fn caso(id: &str) -> CasoHeldout {
    let pedido = format!("Grave em recibo.txt o total de 312,40 ({id}).");
    serde_json::from_value(json!({
        "id": id, "grupo": "recibo", "separado": true, "pergunta": pedido,
        "deve_conter": ["gravei"],
        "ensaio": {
            "id": id, "pedido": pedido,
            "conferencia": { "exigido": [{ "onde": { "arquivo": "recibo.txt" },
                                           "campos": { "conteudo": [{ "numero": 312.4 }] } }] },
            "solucao": { "resposta": "Gravei.", "acoes": [{ "ferramenta": "arquivos.escrever",
                "argumentos": { "caminho": "recibo.txt", "conteudo": "valor final de 312,40 reais" } }] }
        }
    }))
    .expect("caso")
}

fn candidato(texto: &str) -> Candidato {
    Candidato {
        id: "x".into(),
        superficie: Superficie::Skill,
        modulo: "recibo".into(),
        texto: texto.into(),
        falha_alvo: "recibo".into(),
        proponente: "outro".into(),
        tokens: 0,
        rodada: 0,
        linhas_mudadas: 1,
        componente: None,
    }
}

async fn julgar(texto: &str, esquece: u32) -> Decisao {
    let casos = vec![caso("caso-1"), caso("caso-2")];
    let aval: Vec<CasoAval> = casos.iter().map(CasoHeldout::para_aval).collect();
    let bot = Arc::new(Bot {
        esquece,
        tentativas: AtomicU32::new(0),
    });
    let av = AvaliadorModelo::novo(bot, casos, Arc::new(Mutex::new(ATUAL.into())));
    let (r, c) = (Regras::default(), candidato(texto));
    let base = placar(&av, &aval, None, &r).await;
    let novo = placar(&av, &aval, Some(&c), &r).await;
    decidir(&c, &aval, &base, &novo, av.nome(), 2, &BTreeSet::new(), &r)
}

#[tokio::test]
async fn so_palavras_e_recusada_e_a_que_age_e_aceita() {
    assert!(matches!(
        julgar(SO_PALAVRAS, 0).await,
        Decisao::Recusado { .. }
    ));
    assert!(matches!(julgar(AGE, 0).await, Decisao::Aceito { .. }));
}

/// Errar uma de três não derruba o caso; errar duas derruba.
#[tokio::test]
async fn vale_a_maioria() {
    assert!(matches!(julgar(AGE, 3).await, Decisao::Aceito { .. }));
    assert!(matches!(julgar(AGE, 1).await, Decisao::Recusado { .. }));
}

#[test]
fn caso_que_nao_prova_sai_com_o_motivo() {
    let mut frouxo = caso("frouxo");
    if let Some(e) = &mut frouxo.ensaio {
        e.conferencia.exigido.clear();
        e.conferencia.permitido = vec!["arquivos/recibo.txt".into()];
        e.conferencia.resposta = vec![Regra::NaoContem("não consegui".into())];
    }
    let mut outro_pedido = caso("outro");
    outro_pedido.pergunta = "Outra coisa".into();
    let so_proibe: CasoHeldout = serde_json::from_value(
        json!({"id": "proibe", "grupo": "g", "pergunta": "oi?", "nao_pode_conter": ["x"]}),
    )
    .expect("caso");
    let (servem, recusados) = separar_casos(vec![caso("bom"), frouxo, outro_pedido, so_proibe]);
    assert_eq!(servem.len(), 1);
    let ids: Vec<&str> = recusados.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(ids, ["frouxo", "outro", "proibe"]);
    assert!(recusados[0].1[0].contains("não faz nada"), "{recusados:?}");
}

#[test]
fn skill_com_a_solucao_dentro_e_recusada() {
    let aval = [caso("caso-1").para_aval()];
    assert!(critico(&candidato(AGE), &aval).is_ok());
    let cola = candidato("Grave sempre: valor final de 312,40 reais");
    assert!(critico(&cola, &aval).is_err());
}

#[test]
fn exemplo_do_runbook_serve_de_prova() {
    let doc = include_str!("../../../runbooks/rb-zylos-evolucao.md").replace("\r\n", "\n");
    let json = doc
        .split("```json\n")
        .find(|b| b.contains("\"ensaio\""))
        .and_then(|b| b.split("```").next())
        .expect("exemplo");
    let casos: Vec<CasoHeldout> = serde_json::from_str(json).expect("json");
    let (servem, recusados) = separar_casos(casos);
    assert_eq!((servem.len(), recusados), (1, vec![]));
}
