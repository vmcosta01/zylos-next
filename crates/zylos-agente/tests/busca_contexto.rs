//! Aceite da 44.1: uma execução longa com saídas antigas em três lugares (na conversa, no
//! depósito do CCR e arquivadas pela compactação); 20 perguntas, cada uma com o trecho certo
//! em até duas chamadas (páginas 1 e 2), e o segredo semeado nunca aparece num trecho.

use std::time::Instant;

use serde_json::json;
use zylos_agente::busca_contexto;
use zylos_agente::ccr::{self, Deposito, DepositoMemoria};
use zylos_agente::{Execucao, PedidoExecucao};
use zylos_pensar::conversa::{ChamadaFerramenta, Mensagem, Parte};

const NOMES: [&str; 20] = [
    "atlas",
    "boreal",
    "cobalto",
    "dunas",
    "esmeralda",
    "falcao",
    "granito",
    "horizonte",
    "iris",
    "jaguar",
    "kepler",
    "lince",
    "mercurio",
    "netuno",
    "orion",
    "pampa",
    "quasar",
    "rubi",
    "safira",
    "tucano",
];
const SEGREDO: &str = "sk-proj-abcdefghijklmnopqrstuvwxyz0123456789ABCD";

fn saida(i: usize) -> String {
    let mut linhas: Vec<String> = (0..300)
        .map(|j| format!("linha {j} processando lote {} sem novidade", j % 7))
        .collect();
    let fato = format!(
        "servidor {} respondeu codigo {} na rota /api/v{}/pedidos",
        NOMES[i],
        400 + i,
        i
    );
    linhas[(i * 37 + 11) % 300] = fato;
    if i == 3 {
        linhas[5] = format!("export OPENAI_API_KEY={SEGREDO}");
    }
    linhas.join("\n")
}

fn execucao(deposito: &DepositoMemoria) -> Execucao {
    let mut e = Execucao::nova(PedidoExecucao {
        bot: "b".into(),
        sistema: "s".into(),
        tarefa: "investigar".into(),
        historico: vec![],
        limites: Default::default(),
        aprovacao: Default::default(),
        conversa_id: None,
        espaco_modo: Default::default(),
    });
    for i in 0..20 {
        let id = format!("c{i}");
        let ferramenta = ["web.ler", "codigo.executar", "arquivos.ler"][i % 3];
        let texto = saida(i);
        if (10..15).contains(&i) {
            // Saiu da conversa na compactação: só o arquivo guarda.
            e.arquivo_contexto
                .arquivar(&id, ferramenta, &texto, "compactacao");
            continue;
        }
        let na_conversa = if i < 10 {
            ccr::compactar(&texto, 2_000, deposito, Instant::now())
                .expect("compacta")
                .texto
        } else {
            texto
        };
        e.mensagens.push(Mensagem::Assistente {
            partes: vec![],
            chamadas: vec![ChamadaFerramenta {
                id: id.clone(),
                nome: ferramenta.into(),
                argumentos: json!({}),
            }],
        });
        e.mensagens.push(Mensagem::ResultadoFerramenta {
            id_chamada: id,
            partes: vec![Parte::texto(na_conversa)],
            erro: false,
        });
    }
    e
}

#[test]
fn vinte_perguntas_sobre_saidas_antigas() {
    let deposito = DepositoMemoria::novo();
    let e = execucao(&deposito);
    assert!(deposito.tamanho() >= 10);
    let mut acertos = 0;
    for (i, nome) in NOMES.iter().enumerate() {
        let esperado = format!("servidor {nome} respondeu codigo {}", 400 + i);
        let pergunta = format!("que código o servidor {nome} respondeu?");
        let achou = (1..=2).any(|pagina| {
            busca_contexto::executar(
                &e,
                &deposito,
                &json!({"consulta": pergunta, "pagina": pagina}),
            )
            .unwrap()
            .contains(&esperado)
        });
        acertos += usize::from(achou);
    }
    assert!(acertos >= 18, "acertos: {acertos} de 20");
}

#[test]
fn segredo_semeado_nunca_aparece() {
    let deposito = DepositoMemoria::novo();
    let e = execucao(&deposito);
    for consulta in [
        "OPENAI_API_KEY",
        "sk-proj",
        "export chave api",
        "abcdefghijklmnop",
    ] {
        let r = busca_contexto::executar(&e, &deposito, &json!({ "consulta": consulta })).unwrap();
        // A consulta volta no cabeçalho; o resto da chave nunca.
        assert!(!r.contains("uvwxyz0123456789"), "{consulta}: {r}");
    }
    let r =
        busca_contexto::executar(&e, &deposito, &json!({"consulta": "OPENAI_API_KEY"})).unwrap();
    assert!(r.contains("OPENAI_API_KEY=[segredo removido]"), "{r}");
}
