//! 68.15: documento grande lido por partes ou por programa, partes do pedido e fato sem fonte,
//! conferidos no laço antes de a resposta sair.

use std::collections::VecDeque;
use std::path::Path;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_agente::*;
use zylos_ferramentas::Registro;
use zylos_pensar::bots::SecaoAprovacao;
use zylos_pensar::conversa::{
    ChamadaFerramenta, DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa,
};
use zylos_pensar::linguas::ErroProvedor;

struct Roteiro {
    falas: Mutex<VecDeque<RespostaConversa>>,
    /// A última mensagem de cada pedido que chegou ao modelo.
    recebidas: Mutex<Vec<String>>,
}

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
        msgs: &[Mensagem],
        _: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        self.recebidas
            .lock()
            .unwrap()
            .push(format!("{:?}", msgs.last()));
        Ok(self
            .falas
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| panic!("o roteiro acabou: {msgs:?}")))
    }
}

fn texto(t: &str) -> RespostaConversa {
    RespostaConversa {
        partes: vec![Parte::texto(t)],
        chamadas: vec![],
        motivo_parada: MotivoParada::Fim,
        uso: None,
    }
}

fn chama(nome: &str, argumentos: Value) -> RespostaConversa {
    RespostaConversa {
        partes: vec![],
        chamadas: vec![ChamadaFerramenta {
            id: format!("c-{nome}"),
            nome: nome.into(),
            argumentos,
        }],
        motivo_parada: MotivoParada::Ferramenta,
        uso: None,
    }
}

const TUDO: conferencia::Config = conferencia::Config {
    leitura: true,
    partes: true,
    fatos: true,
};

fn runtimes() -> std::path::PathBuf {
    std::env::var_os("ZYLOS_RUNTIMES_DIR")
        .map(Into::into)
        .unwrap_or_else(|| Path::new(env!("CARGO_TARGET_TMPDIR")).join("zylos-runtimes"))
}

async fn rodar(
    pasta: &Path,
    tarefa: &str,
    cfg: conferencia::Config,
    falas: Vec<RespostaConversa>,
) -> (Execucao, Vec<String>) {
    rodar_com(pasta, tarefa, None, cfg, falas).await
}

async fn rodar_com(
    pasta: &Path,
    tarefa: &str,
    so_o_pedido: Option<&str>,
    cfg: conferencia::Config,
    falas: Vec<RespostaConversa>,
) -> (Execucao, Vec<String>) {
    let mut r = Registro::com_embutidas();
    let arquivos = zylos_ferramentas::arquivos::todas();
    for f in zylos_ferramentas::documento_inteiro::ferramentas()
        .into_iter()
        .chain(arquivos)
    {
        r.registrar_arc(f).unwrap();
    }
    let modelo = Arc::new(Roteiro {
        falas: Mutex::new(falas.into()),
        recebidas: Mutex::default(),
    });
    let pedido = PedidoExecucao {
        bot: "ana".into(),
        sistema: "teste".into(),
        tarefa: tarefa.into(),
        historico: vec![],
        limites: Limites::default(),
        aprovacao: SecaoAprovacao::default(),
        conversa_id: None,
        espaco_modo: Default::default(),
    };
    let a = Agente::novo(modelo.clone(), r)
        .com_pasta_fixa(pasta)
        .com_programas(Arc::new(zylos_ferramentas::codigo::ProgramasWasm::novo(
            zylos_sandbox::executor_wasm::OpcoesWasm::em(runtimes()),
        )))
        .com_conferencia(cfg);
    let mut e = Execucao::nova(pedido);
    e.escolha.so_o_pedido = so_o_pedido.map(Into::into);
    a.recuperar(&mut e, CancellationToken::new()).await;
    let recebidas = modelo.recebidas.lock().unwrap().clone();
    (e, recebidas)
}

fn voltas(e: &Execucao, qual: &str) -> Vec<bool> {
    e.passos
        .iter()
        .filter(|p| p.detalhe["conferencia"] == qual)
        .map(|p| p.detalhe["voltou"] == true)
        .collect()
}

/// Uns 4 MB, com o dado que importa só no fim: não cabe em conversa nenhuma.
fn autos(pasta: &Path) {
    let mut t = "Folha de juntada, sem nada de importante nela.\n\n".repeat(80_000);
    t.push_str("Multa diária de R$ 700,00 fixada na sentença.\n");
    std::fs::write(pasta.join("autos.txt"), t).unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn programa_le_o_documento_enorme_inteiro_e_nao_ha_aviso() {
    let d = tempfile::tempdir().unwrap();
    autos(d.path());
    let codigo = r#"
const t = await zylos.documentos.ler({ caminho: "autos.txt" });
return { tamanho: t.length, achado: t.split("\n").filter(l => l.includes("Multa")) };
"#;
    let (e, recebidas) = rodar(
        d.path(),
        "resuma os autos inteiros",
        TUDO,
        vec![
            chama("documentos.abrir", json!({"caminho": "autos.txt"})),
            chama(
                "programa.executar",
                json!({"linguagem": "javascript", "codigo": codigo}),
            ),
            texto("Há multa diária de R$ 700,00."),
        ],
    )
    .await;
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
    assert!(recebidas[2].contains("Multa diária"), "{}", recebidas[2]);
    assert_eq!(e.resposta.as_deref(), Some("Há multa diária de R$ 700,00."));
    // O texto do documento não fica guardado na execução, só o rastro.
    let filho = e
        .passos
        .iter()
        .find(|p| p.detalhe["nome"] == "documentos.ler")
        .unwrap();
    assert_eq!(filho.detalhe["rastro"]["de"], 1);
    assert!(serde_json::to_string(&e).unwrap().len() < 200_000);
}

#[tokio::test(flavor = "multi_thread")]
async fn documento_lido_pela_metade_volta_uma_vez_e_depois_sai_com_aviso() {
    let d = tempfile::tempdir().unwrap();
    autos(d.path());
    let (e, recebidas) = rodar(
        d.path(),
        "resuma os autos inteiros",
        TUDO,
        vec![
            chama("documentos.ler", json!({"caminho": "autos.txt"})),
            texto("Só há folhas de juntada."),
            texto("Só há folhas de juntada."),
        ],
    )
    .await;
    assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
    assert!(
        recebidas[2].contains(documentos_lidos::NOTA),
        "{}",
        recebidas[2]
    );
    let r = e.resposta.clone().unwrap();
    assert!(
        r.starts_with("Só há folhas de juntada.\n\n⚠️ Aviso: li 2 das "),
        "{r}"
    );
    assert_eq!(voltas(&e, "leitura"), [true, false]);
}

#[tokio::test(flavor = "multi_thread")]
async fn programa_que_le_por_arquivos_ler_nao_e_acusado() {
    let d = tempfile::tempdir().unwrap();
    autos(d.path());
    let codigo = r#"
let achado = [];
for (let de = 1; ; de += 5000) {
  const t = await zylos.arquivos.ler({ caminho: "autos.txt", inicio_linha: de, max_linhas: 5000 });
  if (!t) break;
  achado = achado.concat(t.split("\n").filter(l => l.includes("Multa")));
}
return achado;
"#;
    let (e, recebidas) = rodar(
        d.path(),
        "resuma os autos inteiros",
        TUDO,
        vec![
            chama("documentos.abrir", json!({"caminho": "autos.txt"})),
            chama(
                "programa.executar",
                json!({"linguagem": "javascript", "codigo": codigo}),
            ),
            texto("Há multa diária de R$ 700,00."),
        ],
    )
    .await;
    assert!(recebidas[2].contains("Multa diária"), "{}", recebidas[2]);
    assert!(voltas(&e, "leitura").is_empty());
}

/// Metade lida por programa e a resposta como se fosse tudo, sem nenhuma `documentos.*`.
#[tokio::test(flavor = "multi_thread")]
async fn programa_que_le_metade_por_arquivos_ler_e_acusado() {
    let d = tempfile::tempdir().unwrap();
    autos(d.path());
    let codigo = r#"
let n = 0;
for (let de = 1; de < 80000; de += 5000) {
  const t = await zylos.arquivos.ler({ caminho: "autos.txt", inicio_linha: de, max_linhas: 5000 });
  n += t.length;
}
return n;
"#;
    let (e, recebidas) = rodar(
        d.path(),
        "resuma os autos inteiros",
        TUDO,
        vec![
            chama(
                "programa.executar",
                json!({"linguagem": "javascript", "codigo": codigo}),
            ),
            texto("Li tudo: só há folhas de juntada."),
            texto("Li tudo: só há folhas de juntada."),
        ],
    )
    .await;
    assert!(
        recebidas[2].contains("lidas 80000 de 160001 linhas"),
        "{}",
        recebidas[2]
    );
    assert!(e
        .resposta
        .clone()
        .unwrap()
        .contains("⚠️ Aviso: li 80000 das 160001 linhas"));
    assert_eq!(voltas(&e, "leitura"), [true, false]);
}

/// Chamada direta mostra só um recorte ao modelo: continua contando como não lido.
#[tokio::test(flavor = "multi_thread")]
async fn arquivos_ler_direto_nao_conta_como_leitura_inteira() {
    let d = tempfile::tempdir().unwrap();
    autos(d.path());
    let (e, recebidas) = rodar(
        d.path(),
        "resuma os autos inteiros",
        TUDO,
        vec![
            chama("documentos.abrir", json!({"caminho": "autos.txt"})),
            chama("arquivos.ler", json!({"caminho": "autos.txt"})),
            texto("Só há folhas de juntada."),
            texto("Só há folhas de juntada."),
        ],
    )
    .await;
    assert!(
        recebidas[2].contains("Folha de juntada"),
        "{}",
        recebidas[2]
    );
    assert_eq!(voltas(&e, "leitura"), [true, false]);
}

#[tokio::test(flavor = "multi_thread")]
async fn parte_esquecida_do_pedido_volta_uma_vez() {
    let d = tempfile::tempdir().unwrap();
    let pedido = "1. Explique a penhora\n2. Compare arresto e sequestro";
    let (e, recebidas) = rodar(
        d.path(),
        pedido,
        TUDO,
        vec![
            texto("Penhora é a constrição de um bem."),
            texto("Penhora é a constrição de um bem. Arresto garante dívida; sequestro, a coisa."),
        ],
    )
    .await;
    assert!(
        recebidas[1].contains("Compare arresto e sequestro"),
        "{}",
        recebidas[1]
    );
    assert!(e.resposta.unwrap().ends_with("sequestro, a coisa."));

    // Desligada no bot, a mesma resposta sai direto.
    let (e, _) = rodar(
        d.path(),
        pedido,
        conferencia::Config::default(),
        vec![texto("Penhora é a constrição de um bem.")],
    )
    .await;
    assert_eq!(e.estado, EstadoExecucao::Concluida);
}

/// Defeito 325: a volta do coordenador traz o fim do chat na tarefa, e as perguntas que ele já
/// tinha feito viravam partes do pedido: o "(sem resposta)" dele voltava, e ele as repetia.
#[tokio::test(flavor = "multi_thread")]
async fn perguntas_do_chat_em_volta_nao_sao_partes_do_pedido() {
    let d = tempfile::tempdir().unwrap();
    let tarefa = "Você coordena o projeto.\n\nFim do chat:\n#7 [você] Quando puder:\n\
                  - Como os textos devem soar?\n- Para quem é o resultado?\n\n\
                  O que aconteceu agora:\n- a conversa #1 terminou";
    for (so_o_pedido, voltas_ao_modelo) in [
        (None, 2),
        (Some(""), 1),
        (
            Some("1. Explique a penhora\n2. Compare arresto e sequestro"),
            2,
        ),
    ] {
        let falas = vec![texto("(sem resposta)"); voltas_ao_modelo];
        let (e, recebidas) = rodar_com(d.path(), tarefa, so_o_pedido, TUDO, falas).await;
        assert_eq!(e.estado, EstadoExecucao::Concluida, "{:?}", e.erro);
        assert_eq!(recebidas.len(), voltas_ao_modelo, "{so_o_pedido:?}");
        if so_o_pedido.is_some_and(|p| !p.is_empty()) {
            assert!(recebidas[1].contains("Compare arresto e sequestro"));
            let nota = recebidas[1].split("não apareceram na resposta").nth(1);
            assert!(!nota.unwrap().contains("Como os textos devem soar"));
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn fato_de_cabeca_volta_e_a_abstencao_e_entregue() {
    let d = tempfile::tempdir().unwrap();
    let pergunta = "Em que ano saiu a súmula 9999?";
    let (e, recebidas) = rodar(
        d.path(),
        pergunta,
        TUDO,
        vec![texto("Saiu em 1987."), texto("Não sei em que ano saiu.")],
    )
    .await;
    assert!(
        recebidas[1].contains(fato_sem_fonte::NOTA),
        "{}",
        recebidas[1]
    );
    assert_eq!(e.resposta.as_deref(), Some("Não sei em que ano saiu."));

    // Teimou: sai, com o aviso para a pessoa.
    let (e, _) = rodar(
        d.path(),
        pergunta,
        TUDO,
        vec![texto("Saiu em 1987."), texto("Saiu em 1987.")],
    )
    .await;
    let r = e.resposta.clone().unwrap();
    assert!(
        r.contains("respondi de memória") && r.contains("1987"),
        "{r}"
    );
    assert_eq!(voltas(&e, "fatos"), [true, false]);
}
