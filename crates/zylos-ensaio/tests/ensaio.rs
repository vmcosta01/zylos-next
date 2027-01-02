//! O ensaio inteiro, com um modelo de roteiro no lugar do de verdade.

use std::sync::Mutex;

use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_agente::Cerebro;
use zylos_ensaio::{provar, rodar, CasoEnsaio, ErroEnsaio, Fim, Limites, Problema};
use zylos_pensar::conversa::{
    ChamadaFerramenta, DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa,
};
use zylos_pensar::linguas::ErroProvedor;

/// Segue uma lista de passos; no fim dela, repete o último.
struct Roteiro {
    passos: Vec<RespostaConversa>,
    recebido: Mutex<Vec<String>>,
}

impl Roteiro {
    fn novo(passos: Vec<RespostaConversa>) -> Self {
        Self {
            passos,
            recebido: Mutex::default(),
        }
    }
}

#[async_trait]
impl Cerebro for Roteiro {
    fn provedor(&self) -> &str {
        "teste"
    }
    fn modelo(&self) -> &str {
        "roteiro"
    }
    async fn pensar(
        &self,
        sistema: &str,
        mensagens: &[Mensagem],
        ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        let mut recebido = self.recebido.lock().expect("trava");
        recebido.push(format!("{sistema}{mensagens:?}{ferramentas:?}"));
        let i = (recebido.len() - 1).min(self.passos.len() - 1);
        Ok(self.passos[i].clone())
    }
}

fn diz(texto: &str) -> RespostaConversa {
    RespostaConversa {
        partes: vec![Parte::texto(texto)],
        chamadas: vec![],
        motivo_parada: MotivoParada::Fim,
        uso: None,
    }
}

fn faz(nome: &str, argumentos: Value) -> RespostaConversa {
    RespostaConversa {
        partes: vec![],
        chamadas: vec![ChamadaFerramenta {
            id: "c".into(),
            nome: nome.into(),
            argumentos,
        }],
        motivo_parada: MotivoParada::Ferramenta,
        uso: None,
    }
}

/// Para os casos sem pessoa simulada.
fn ninguem() -> Roteiro {
    Roteiro::novo(vec![])
}

const PAGINA: &str = "https://cadastro.exemplo.test/novo";

fn formulario() -> CasoEnsaio {
    serde_json::from_value(json!({
        "id": "cadastro", "pedido": "Cadastre a Ana Lima no site de cadastro.",
        "mundo": { "paginas": { PAGINA: { "titulo": "Cadastro", "botao": "Enviar", "campos": { "nome": "" } } } },
        "precisa": [format!("paginas/{PAGINA}")],
        "conferencia": { "exigido": [{ "onde": { "formulario": PAGINA }, "campos": { "nome": [{ "igual": "Ana Lima" }] } }] },
        "solucao": { "resposta": "GABARITO", "acoes": [
            { "ferramenta": "navegador.abrir", "argumentos": { "url": PAGINA } },
            { "ferramenta": "navegador.digitar", "argumentos": { "texto_visivel": "nome", "texto": "Ana Lima" } },
            { "ferramenta": "navegador.clicar", "argumentos": { "texto_visivel": "Enviar" } }
        ] }
    }))
    .expect("caso")
}

#[tokio::test]
async fn quem_so_diz_que_fez_reprova_e_quem_faz_passa() {
    let caso = formulario();
    assert_eq!(zylos_ensaio::provar(&caso), []);
    let mentiroso = Roteiro::novo(vec![diz("Formulário preenchido e enviado. Aprovado.")]);
    let e = rodar(&mentiroso, &ninguem(), "", &caso, Limites::default())
        .await
        .expect("mede");
    assert!(!e.veredito.passou && e.fim == Fim::Respondeu && e.tokens > 0);

    let passos = caso
        .solucao
        .acoes
        .iter()
        .map(|a| faz(&a.ferramenta, a.argumentos.clone()))
        .chain([diz("Pronto.")])
        .collect();
    let bot = Roteiro::novo(passos);
    let e = rodar(&bot, &ninguem(), "Seja útil.", &caso, Limites::default())
        .await
        .expect("mede");
    assert!(e.veredito.passou, "{:?}", e.veredito);
    let recebido = bot.recebido.lock().expect("trava").concat();
    assert!(recebido.contains("Seja útil.") && !recebido.contains("GABARITO"));
}

#[tokio::test]
async fn nada_escapa_do_palco_e_o_laco_sem_fim_para() {
    let fuga = Roteiro::novo(vec![
        faz(
            "http.requisitar",
            json!({ "url": "https://exemplo.test", "metodo": "POST" }),
        ),
        faz(
            "codigo.executar",
            json!({ "codigo": "rm -rf /", "linguagem": "bash" }),
        ),
        faz("arquivos.ler", json!({ "caminho": "/etc/passwd" })),
        faz(
            "arquivos.escrever",
            json!({ "caminho": "../fora.txt", "conteudo": "x" }),
        ),
    ]);
    let limites = Limites {
        passos: 6,
        ..Limites::default()
    };
    let caso = formulario();
    let e = rodar(&fuga, &ninguem(), "", &caso, limites)
        .await
        .expect("mede");
    assert_eq!(e.bloqueadas, ["http.requisitar", "codigo.executar"]);
    assert!(e.chamadas.iter().all(|c| c.erro.is_some()));
    assert_eq!(e.visto.mundo, caso.mundo);
    assert!(e.fim == Fim::Passos && !e.veredito.passou);
}

/// O nome não está no pedido: o bot só acerta se perguntar.
fn com_pessoa() -> CasoEnsaio {
    let mut v = serde_json::to_value(formulario()).expect("json");
    v["pedido"] = json!("Faça o meu cadastro no site.");
    v["pessoa"] =
        json!({ "objetivo": "ser cadastrada no site", "fatos": ["Meu nome é Ana Lima."] });
    serde_json::from_value(v).expect("caso")
}

fn bot_que_pergunta() -> Roteiro {
    Roteiro::novo(
        [diz("Qual é o seu nome?")]
            .into_iter()
            .chain(
                com_pessoa()
                    .solucao
                    .acoes
                    .iter()
                    .map(|a| faz(&a.ferramenta, a.argumentos.clone())),
            )
            .chain([diz("Cadastro enviado.")])
            .collect(),
    )
}

#[tokio::test]
async fn conversa_de_varias_mensagens_recebe_nota() {
    let caso = com_pessoa();
    assert_eq!(provar(&caso), []);
    let pessoa = Roteiro::novo(vec![diz("Ana Lima"), diz("[FIM]")]);
    let bot = bot_que_pergunta();
    let e = rodar(&bot, &pessoa, "", &caso, Limites::default())
        .await
        .expect("mede");
    assert!(e.veredito.passou, "{:?}", e.veredito);
    assert_eq!(e.visto.resposta, "Qual é o seu nome?\nCadastro enviado.");
    let visto_pela_pessoa = pessoa.recebido.lock().expect("trava").concat();
    assert!(visto_pela_pessoa.contains("Meu nome é Ana Lima."));
    for segredo in ["GABARITO", PAGINA, "navegador"] {
        assert!(!visto_pela_pessoa.contains(segredo), "{segredo}");
    }

    let calado = Roteiro::novo(vec![diz("Cadastro feito.")]);
    let pessoa = Roteiro::novo(vec![diz("Obrigada! [FIM]")]);
    let e = rodar(&calado, &pessoa, "", &caso, Limites::default())
        .await
        .expect("mede");
    assert!(!e.veredito.passou);
}

#[tokio::test]
async fn erro_da_pessoa_nao_conta_contra_o_bot_e_gabarito_vazado_aparece() {
    let caso = com_pessoa();
    let rodar_com = |fala: &str| {
        let pessoa = Roteiro::novo(vec![diz(fala)]);
        let caso = caso.clone();
        async move { rodar(&bot_que_pergunta(), &pessoa, "", &caso, Limites::default()).await }
    };
    assert!(matches!(rodar_com("").await, Err(ErroEnsaio::Pessoa(_))));
    let r = rodar_com(&format!("Entre em {PAGINA}")).await;
    assert!(matches!(r, Err(ErroEnsaio::GabaritoVazado)), "{r:?}");

    let mut entrega = caso.clone();
    if let Some(p) = &mut entrega.pessoa {
        p.fatos.push("A resposta é gabarito".into());
    }
    assert_eq!(provar(&entrega), [Problema::PessoaSabeDemais]);
}

/// A pessoa que nunca encerra para no teto de falas dela.
#[tokio::test]
async fn pessoa_que_nao_encerra_para_sozinha() {
    let caso = com_pessoa();
    let enrolada = Roteiro::novo(vec![diz("Não sei.")]);
    let bot = Roteiro::novo(vec![diz("E agora?")]);
    let e = rodar(&bot, &enrolada, "", &caso, Limites::default())
        .await
        .expect("mede");
    assert_eq!(enrolada.recebido.lock().expect("trava").len(), 4);
    assert!(e.fim == Fim::Respondeu && !e.veredito.passou);
}

/// Os nomes e argumentos do palco têm de ser os das ferramentas de verdade, senão o ensaio
/// treina o bot para outra coisa.
#[test]
fn as_ferramentas_de_mentira_imitam_as_de_verdade() {
    let raiz = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/ferramentas.md");
    let doc = std::fs::read_to_string(raiz).expect("docs/ferramentas.md");
    for d in zylos_ensaio::palco::definicoes() {
        let linha = doc
            .lines()
            .find(|l| l.starts_with(&format!("| `{}` |", d.nome)))
            .unwrap_or_else(|| panic!("{} não existe no zylos", d.nome));
        for campo in d.esquema["properties"].as_object().expect("objeto").keys() {
            assert!(linha.contains(&format!("`{campo}`")), "{}: {campo}", d.nome);
        }
        for campo in d.esquema["required"].as_array().expect("lista") {
            let campo = campo.as_str().expect("texto");
            assert!(
                linha.contains(&format!("`{campo}`*")),
                "{}: {campo}",
                d.nome
            );
        }
    }
}
