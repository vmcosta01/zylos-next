//! F52.1 no laço: o agente aprende os fatos do projeto ao fim de cada execução (guardados por
//! bot na pasta de `com_fatos_projeto`) e, com `ZYLOS_F52_FATOS=1`, manda o bloco ao modelo no
//! início. Arquivo próprio porque mexe em variável de ambiente (processo separado).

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
    UsoConversa,
};
use zylos_pensar::linguas::ErroProvedor;

/// Um teste por vez: as variáveis `ZYLOS_F52_*` valem para o processo inteiro. Sem isto, o
/// `ZYLOS_F52_FATOS=0` de um teste fazia a execução de outro não ser aprendida (falhava às
/// vezes, mais no Windows).
static AMBIENTE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Cérebro roteirizado: devolve as respostas na ordem e guarda o que viu.
struct Roteiro {
    respostas: Mutex<VecDeque<RespostaConversa>>,
    vistos: Mutex<Vec<Vec<Mensagem>>>,
    /// Nomes das ferramentas oferecidas em cada chamada.
    ofertas: Mutex<Vec<Vec<String>>>,
}

#[async_trait]
impl Cerebro for Roteiro {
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
        ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        self.vistos.lock().unwrap().push(mensagens.to_vec());
        self.ofertas
            .lock()
            .unwrap()
            .push(ferramentas.iter().map(|d| d.nome.clone()).collect());
        Ok(self
            .respostas
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| texto("fim")))
    }
}

fn uso() -> Option<UsoConversa> {
    Some(UsoConversa {
        entrada: 1000,
        saida: 100,
        ..Default::default()
    })
}

fn texto(t: &str) -> RespostaConversa {
    RespostaConversa {
        partes: vec![Parte::texto(t)],
        chamadas: vec![],
        motivo_parada: MotivoParada::Fim,
        uso: uso(),
    }
}

fn bash(id: &str, codigo: &str) -> RespostaConversa {
    RespostaConversa {
        partes: vec![],
        chamadas: vec![ChamadaFerramenta {
            id: id.into(),
            nome: "codigo.executar".into(),
            argumentos: json!({"linguagem": "bash", "codigo": codigo}),
        }],
        motivo_parada: MotivoParada::Ferramenta,
        uso: uso(),
    }
}

/// Um terminal falso em que `pytest` não existe e `python -m pytest` funciona.
struct Terminal(Perfil);

#[async_trait]
impl Ferramenta for Terminal {
    fn perfil(&self) -> &Perfil {
        &self.0
    }
    async fn executar(&self, a: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        let c = a["codigo"].as_str().unwrap_or_default();
        if c.starts_with("pytest") {
            Err(ErroFerramenta::falhou("bash: pytest: command not found"))
        } else if c.starts_with("cargo test") {
            // Saída diferente a cada vez (não conta como volta sem fato novo), mesmo erro normalizado.
            Err(ErroFerramenta::falhou(format!(
                "test {} ... FAILED\nassertion `left == right` failed",
                c.len() * 7
            )))
        } else {
            Ok(Saida::texto("3 passed"))
        }
    }
}

fn registro() -> Registro {
    let mut r = Registro::novo();
    r.registrar(Terminal(Perfil::novo(
        "codigo.executar",
        "terminal falso",
        json!({"type": "object", "properties": {"linguagem": {"type": "string"}, "codigo": {"type": "string"}}}),
        Efeito::EscritaLocal,
    )))
    .unwrap();
    r
}

fn pedido() -> PedidoExecucao {
    PedidoExecucao {
        bot: "teste".into(),
        sistema: "Você é um teste.".into(),
        tarefa: "rode os testes".into(),
        historico: vec![],
        limites: Limites::default(),
        aprovacao: SecaoAprovacao::default(),
        conversa_id: None,
        espaco_modo: Default::default(),
    }
}

async fn rodar(pasta: &std::path::Path) -> (Execucao, Vec<Vec<Mensagem>>) {
    let c = Arc::new(Roteiro {
        respostas: Mutex::new(
            vec![
                bash("1", "pytest tests/"),
                bash("2", "python -m pytest tests/"),
                texto("pronto"),
            ]
            .into(),
        ),
        vistos: Mutex::new(vec![]),
        ofertas: Mutex::new(vec![]),
    });
    let e = Agente::novo(c.clone(), registro())
        .com_fatos_projeto(pasta)
        .executar(pedido(), CancellationToken::new())
        .await;
    let vistos = c.vistos.lock().unwrap().clone();
    (e, vistos)
}

fn com_bloco(ms: &[Mensagem]) -> bool {
    ms.iter().any(|m| match m {
        Mensagem::Usuario { partes } => partes.iter().any(
            |p| matches!(p, Parte::Texto { texto } if texto.starts_with(f52_fatos::CABECALHO)),
        ),
        _ => false,
    })
}

#[tokio::test]
async fn aprende_em_sombra_e_so_injeta_quando_ligado() {
    let _vez = AMBIENTE.lock().await;
    let d = tempfile::tempdir().unwrap();
    // Sombra (padrão): aprende três vezes, nada vai ao modelo.
    std::env::remove_var("ZYLOS_F52_FATOS");
    for _ in 0..3 {
        let (e, vistos) = rodar(d.path()).await;
        assert_eq!(e.estado, EstadoExecucao::Concluida);
        assert!(
            vistos.iter().all(|ms| !com_bloco(ms)),
            "em sombra nada vai ao modelo"
        );
    }
    let ap = f52_armazem::carregar(d.path(), "teste").await;
    assert_eq!(ap.execucoes, 3);
    let bloco = ap.fatos.bloco().expect("fato ativo na 3ª");
    assert!(bloco.contains("python -m pytest"), "{bloco}");

    // Em sombra, a 4ª anuncia o que teria evitado e segue sem o bloco.
    let (e, vistos) = rodar(d.path()).await;
    assert!(vistos.iter().all(|ms| !com_bloco(ms)));
    let linhas: Vec<String> = e
        .passos
        .iter()
        .filter(|p| p.tipo == TipoPasso::Coordenacao)
        .flat_map(|p| p.detalhe["f52"].as_array().cloned().unwrap_or_default())
        .filter_map(|v| v.as_str().map(String::from))
        .collect();
    assert!(
        linhas
            .iter()
            .any(|l| l.starts_with("[sombra 52.1] faria: avisar")),
        "{linhas:?}"
    );

    // Ligado: o bloco vai na primeira chamada ao modelo, com anúncio de uma linha.
    std::env::set_var("ZYLOS_F52_FATOS", "1");
    let (e, vistos) = rodar(d.path()).await;
    assert!(com_bloco(&vistos[0]), "bloco no início");
    assert!(e
        .passos
        .iter()
        .any(|p| p.detalhe["f52"][0].as_str() == Some("[52.1] 1 fato(s) do projeto no início")));

    // Desligado: não aprende nem injeta.
    std::env::set_var("ZYLOS_F52_FATOS", "0");
    let (_, vistos) = rodar(d.path()).await;
    assert!(vistos.iter().all(|ms| !com_bloco(ms)));
    assert_eq!(f52_armazem::carregar(d.path(), "teste").await.execucoes, 5);
    std::env::remove_var("ZYLOS_F52_FATOS");
}

fn veredito(preso: bool) -> RespostaConversa {
    texto(&format!(
        "{{\"preso\": {preso}, \"certeza\": 0.9, \"motivo\": \"o mesmo teste falhando\"}}"
    ))
}

fn acoes(e: &Execucao) -> Vec<Value> {
    e.passos
        .iter()
        .filter_map(|p| p.detalhe.get("f52_juiz").map(|j| j["acao"].clone()))
        .collect()
}

/// 52.5 ligado: a espiral (mesmo erro 3x) abre o juiz, que manda um recado; seguindo preso,
/// o segundo julgamento vira aviso à pessoa, e a execução continua até o fim.
#[tokio::test]
async fn juiz_manda_um_recado_e_depois_avisa_a_pessoa() {
    let _vez = AMBIENTE.lock().await;
    std::env::set_var("ZYLOS_F52_JUIZ", "1");
    let mut roteiro: Vec<RespostaConversa> = (1..=3)
        .map(|i| bash(&i.to_string(), &format!("cargo test t{i}")))
        .collect();
    roteiro.push(veredito(true)); // 1º julgamento
    roteiro.extend((4..=6).map(|i| bash(&i.to_string(), &format!("cargo test t{i}"))));
    roteiro.push(veredito(true)); // 2º julgamento
    roteiro.push(texto("pronto"));
    let c = Arc::new(Roteiro {
        respostas: Mutex::new(roteiro.into()),
        vistos: Mutex::new(vec![]),
        ofertas: Mutex::new(vec![]),
    });
    let e = Agente::novo(c.clone(), registro())
        .executar(pedido(), CancellationToken::new())
        .await;
    std::env::remove_var("ZYLOS_F52_JUIZ");
    assert_eq!(
        e.estado,
        EstadoExecucao::Concluida,
        "o juiz nunca para a execução: {:?} {:?}",
        e.motivo_fim,
        e.erro
    );
    let a = acoes(&e);
    assert_eq!(a.len(), 2, "{a:?}");
    assert!(a[0].get("Recado").is_some(), "{a:?}");
    assert!(a[1].get("AvisarPessoa").is_some(), "{a:?}");
    let recados = e
        .mensagens
        .iter()
        .filter(|m| matches!(m, Mensagem::Usuario { partes } if partes.iter().any(|p| matches!(p, Parte::Texto { texto } if texto.starts_with("[zylos] Você parece estar repetindo")))))
        .count();
    assert_eq!(recados, 1, "um recado só");
    // O custo dos dois julgamentos entra na conta (cada resposta do roteiro gasta 1100 tokens).
    let chamadas = c.vistos.lock().unwrap().len() as u64;
    assert_eq!(e.gasto.tokens_entrada, chamadas * 1000);
}

fn registro_com_calc() -> Registro {
    let mut r = registro();
    r.registrar(Terminal(Perfil::novo(
        "calc.pi",
        "devolve pi",
        json!({"type": "object", "properties": {}}),
        Efeito::Leitura,
    )))
    .unwrap();
    r
}

fn calc(id: &str) -> RespostaConversa {
    RespostaConversa {
        partes: vec![],
        chamadas: vec![ChamadaFerramenta {
            id: id.into(),
            nome: "calc.pi".into(),
            argumentos: json!({}),
        }],
        motivo_parada: MotivoParada::Ferramenta,
        uso: uso(),
    }
}

async fn rodar_calc(
    pasta: &std::path::Path,
    respostas: Vec<RespostaConversa>,
) -> (Execucao, Vec<Vec<String>>) {
    let c = Arc::new(Roteiro {
        respostas: Mutex::new(respostas.into()),
        vistos: Mutex::new(vec![]),
        ofertas: Mutex::new(vec![]),
    });
    let e = Agente::novo(c.clone(), registro_com_calc())
        .com_fatos_projeto(pasta)
        .executar(pedido(), CancellationToken::new())
        .await;
    let ofertas = c.ofertas.lock().unwrap().clone();
    (e, ofertas)
}

fn linhas_f52(e: &Execucao) -> Vec<String> {
    e.passos
        .iter()
        .flat_map(|p| p.detalhe["f52"].as_array().cloned().unwrap_or_default())
        .filter_map(|v| v.as_str().map(String::from))
        .collect()
}

/// 52.3: ferramenta sem uso em 5 execuções é anunciada em sombra e sai da lista quando
/// ligada; o terminal (protegido) fica; chamar a podada traz todas de volta.
#[tokio::test]
async fn poda_ferramenta_sem_uso_e_devolve_se_chamada() {
    let _vez = AMBIENTE.lock().await;
    let d = tempfile::tempdir().unwrap();
    std::env::set_var("ZYLOS_F52_PODA", "sombra");
    for _ in 0..5 {
        let (e, _) = rodar_calc(d.path(), vec![texto("pronto")]).await;
        assert!(linhas_f52(&e).iter().all(|l| !l.contains("52.3")));
    }
    // Sombra: anuncia e manda tudo.
    let (e, ofertas) = rodar_calc(d.path(), vec![texto("pronto")]).await;
    let l = linhas_f52(&e);
    assert!(
        l.iter()
            .any(|l| l.starts_with("[sombra 52.3] faria: tirar 1 ferramenta(s) sem uso (calc.pi)")),
        "{l:?}"
    );
    assert!(ofertas[0].iter().any(|n| n.contains("pi")), "{ofertas:?}");

    // Ligada: calc.pi não vai; o terminal vai. O modelo chama mesmo assim: voltam todas.
    std::env::set_var("ZYLOS_F52_PODA", "1");
    let (e, ofertas) = rodar_calc(d.path(), vec![calc("1"), texto("pronto")]).await;
    std::env::set_var("ZYLOS_F52_PODA", "sombra");
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    assert!(!ofertas[0].iter().any(|n| n.contains("pi")), "{ofertas:?}");
    assert!(
        ofertas[0].iter().any(|n| n.contains("executar")),
        "{ofertas:?}"
    );
    assert!(ofertas[1].iter().any(|n| n.contains("pi")), "{ofertas:?}");
    assert!(linhas_f52(&e).iter().any(|l| l.contains("voltam todas")));

    // Usada uma vez, não sai mais.
    let (e, _) = rodar_calc(d.path(), vec![texto("pronto")]).await;
    assert!(linhas_f52(&e).iter().all(|l| !l.contains("52.3")));
}

/// Defeito 234: a podada aparece pelo nome em `ferramentas.abrir`; o modelo abre, usa, e as
/// outras podadas continuam fora.
#[tokio::test]
async fn podada_e_aberta_e_usada_sem_trazer_o_resto() {
    let _vez = AMBIENTE.lock().await;
    let d = tempfile::tempdir().unwrap();
    std::env::set_var("ZYLOS_F52_PODA", "1");
    for _ in 0..5 {
        rodar_calc(d.path(), vec![texto("pronto")]).await;
    }
    let abrir = RespostaConversa {
        chamadas: vec![ChamadaFerramenta {
            id: "0".into(),
            nome: "ferramentas.abrir".into(),
            argumentos: json!({"ferramentas": ["calc.pi"]}),
        }],
        ..calc("0")
    };
    let (e, ofertas) = rodar_calc(d.path(), vec![abrir, calc("1"), texto("pronto")]).await;
    std::env::set_var("ZYLOS_F52_PODA", "sombra");
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    let tem = |volta: usize, nome: &str| ofertas[volta].iter().any(|n| n.ends_with(nome));
    assert!(!tem(0, "pi") && tem(0, "abrir"), "{ofertas:?}");
    assert!(tem(1, "pi"), "{ofertas:?}");
    let usou = e
        .passos
        .iter()
        .any(|p| p.tipo == TipoPasso::Ferramenta && p.detalhe["nome"] == "calc.pi");
    assert!(usou, "{:?}", e.passos);
    assert!(
        linhas_f52(&e).iter().all(|l| !l.contains("voltam todas")),
        "{:?}",
        linhas_f52(&e)
    );
}

/// 52.4: com envelope (5 execuções curtas que deram certo), uma execução que passa de 2,5x o
/// típico é anunciada em sombra e, ligada, para com o motivo no erro.
#[tokio::test]
async fn limite_duro_do_envelope_para_so_quando_ligado() {
    let _vez = AMBIENTE.lock().await;
    let d = tempfile::tempdir().unwrap();
    std::env::remove_var("ZYLOS_F52_ENVELOPE");
    for _ in 0..5 {
        let (e, _) = rodar_calc(d.path(), vec![texto("pronto")]).await;
        assert_eq!(e.estado, EstadoExecucao::Concluida);
    }
    let longa = || {
        let mut r: Vec<RespostaConversa> = (1..=6)
            .map(|i| bash(&i.to_string(), &format!("echo {i}")))
            .collect();
        r.push(texto("pronto"));
        r
    };
    // Ligado: para (e, falha, não entra no envelope).
    std::env::set_var("ZYLOS_F52_ENVELOPE", "1");
    let (e, _) = rodar_calc(d.path(), longa()).await;
    std::env::remove_var("ZYLOS_F52_ENVELOPE");
    assert_eq!(e.estado, EstadoExecucao::Falhou);
    assert!(
        e.erro
            .as_deref()
            .is_some_and(|t| t.contains("terminam em ~")),
        "{:?}",
        e.erro
    );
    // Sombra: anuncia e segue até o fim (concluída, entra no envelope).
    let (e, _) = rodar_calc(d.path(), longa()).await;
    assert_eq!(e.estado, EstadoExecucao::Concluida);
    assert!(
        linhas_f52(&e)
            .iter()
            .any(|l| l.starts_with("[sombra 52.4] faria: parar em")),
        "{:?}",
        linhas_f52(&e)
    );
}
