//! Revisor com um modelo de roteiro: a correção de uma conversa vira memória no começo da
//! próxima (aceite da F33).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chrono::Utc;
use zylos_agente::Cerebro;
use zylos_evolucao::curador::Contadores;
use zylos_evolucao::{
    memoria, Conversa, Desfecho, Evolucao, Fala, LivroEmMemoria, Nivel, Pastas, Politica, Revisor,
};
use zylos_pensar::conversa::{
    DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa, UsoConversa,
};
use zylos_pensar::linguas::ErroProvedor;

struct Roteiro {
    texto: String,
    chamadas: AtomicUsize,
}

#[async_trait]
impl Cerebro for Roteiro {
    fn provedor(&self) -> &str {
        "falso"
    }
    fn modelo(&self) -> &str {
        "roteiro"
    }
    async fn pensar(
        &self,
        _sistema: &str,
        _mensagens: &[Mensagem],
        _ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        self.chamadas.fetch_add(1, Ordering::SeqCst);
        Ok(RespostaConversa {
            partes: vec![Parte::texto(self.texto.clone())],
            chamadas: vec![],
            motivo_parada: MotivoParada::Fim,
            uso: Some(UsoConversa {
                entrada: 1000,
                saida: 100,
                cache_lido: 0,
                cache_escrito: 0,
                rapido: false,
                cache_fora_da_entrada: false,
            }),
        })
    }
}

fn revisor(texto: &str, preco: Option<f64>) -> (Revisor, Arc<Roteiro>) {
    let r = Arc::new(Roteiro {
        texto: texto.into(),
        chamadas: AtomicUsize::new(0),
    });
    (
        Revisor {
            cerebro: r.clone(),
            tarifa: Arc::new(move |_, _, _, _| preco),
        },
        r,
    )
}

fn conversa(id: &str, falas: &[(&str, &str)], chamadas_ok: usize) -> Conversa {
    Conversa {
        execucao_id: id.into(),
        tenant: "local".into(),
        bot: "ajudante".into(),
        quando: Utc::now(),
        falas: falas
            .iter()
            .map(|(p, t)| Fala {
                papel: (*p).into(),
                texto: (*t).into(),
            })
            .collect(),
        chamadas_ok,
        concluida: true,
    }
}

fn abrir() -> (tempfile::TempDir, Evolucao) {
    let t = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let ev = Evolucao::abrir(
        Pastas::na_casa(t.path()),
        Politica {
            nivel: Nivel::Sozinho,
        },
        Arc::new(LivroEmMemoria::default()),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    (t, ev)
}

#[tokio::test]
async fn correcao_vira_memoria_da_proxima_conversa() {
    let (_t, ev) = abrir();
    let (rv, modelo) = revisor(
        "{\"memorias\":[{\"tipo\":\"correcao\",\"texto\":\"A pessoa usa vírgula como separador decimal\"}],\"skill\":null}",
        Some(0.002),
    );
    let c = conversa(
        "e1",
        &[
            ("usuario", "some 1,5 e 2"),
            ("assistente", "1.5 + 2 = 3.5"),
            ("usuario", "Não, aqui a gente escreve 3,5"),
        ],
        0,
    );
    let rel = rv
        .revisar(&ev, None, &c)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(rel.chamou_modelo);
    assert_eq!(modelo.chamadas.load(Ordering::SeqCst), 1);
    assert_eq!(rel.memorias.len(), 1);
    assert!((rel.custo_usd - 0.002).abs() < 1e-9);
    // bruto + memória, os dois aplicados (nível 1).
    assert_eq!(rel.desfechos.len(), 2);
    assert!(rel
        .desfechos
        .iter()
        .all(|d| matches!(d, Desfecho::Aplicada { .. })));
    let trecho = memoria::para_prompt(ev.conhecimento(), "local")
        .unwrap_or_else(|e| panic!("{e}"))
        .unwrap_or_else(|| panic!("devia ter memória"));
    assert!(trecho.contains("vírgula como separador decimal"));
    // Outro tenant não vê.
    assert!(memoria::para_prompt(ev.conhecimento(), "acme")
        .unwrap_or_else(|e| panic!("{e}"))
        .is_none());
}

#[tokio::test]
async fn conversa_sem_sinal_grava_so_o_bruto_e_nao_gasta() {
    let (_t, ev) = abrir();
    let (rv, modelo) = revisor("{}", Some(0.01));
    let c = conversa("e2", &[("usuario", "oi"), ("assistente", "olá")], 0);
    let rel = rv
        .revisar(&ev, None, &c)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(!rel.chamou_modelo);
    assert_eq!(modelo.chamadas.load(Ordering::SeqCst), 0);
    let bruto = ev
        .conhecimento()
        .listar("bruto/local")
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(bruto.len(), 1);
    assert!(bruto[0].ends_with("/e2.json"));
}

#[tokio::test]
async fn sem_orcamento_nao_chama_o_modelo_e_avisa() {
    let t = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let ev = Evolucao::abrir_com_teto(
        Pastas::na_casa(t.path()),
        Politica::default(),
        Arc::new(LivroEmMemoria::default()),
        0.001,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let (rv, modelo) = revisor("{}", Some(0.01));
    let c = conversa("e3", &[("usuario", "lembre que prefiro tabelas")], 0);
    let rel = rv
        .revisar(&ev, None, &c)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(rel.sem_orcamento && rel.esgotou_agora);
    assert_eq!(modelo.chamadas.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn procedimento_vira_skill_da_evolucao_sem_sobrescrever() {
    let (_t, ev) = abrir();
    let cont =
        Mutex::new(Contadores::abrir(ev.pastas().contadores()).unwrap_or_else(|e| panic!("{e}")));
    let (rv, _m) = revisor(
        "{\"memorias\":[],\"skill\":{\"nome\":\"Relatório de vendas\",\"descricao\":\"Monta o relatório mensal\",\"passos\":[\"baixar planilha\",\"somar\",\"enviar\"]}}",
        None,
    );
    let c = conversa(
        "e4",
        &[("usuario", "faz o relatório"), ("assistente", "feito")],
        3,
    );
    let rel = rv
        .revisar(&ev, Some(&cont), &c)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(rel.skill.as_deref(), Some("relat-rio-de-vendas"));
    let md = ev
        .conhecimento()
        .ler("skills/relat-rio-de-vendas/SKILL.md")
        .unwrap_or_else(|e| panic!("{e}"))
        .unwrap_or_default();
    assert!(md.contains("dono: agente") && md.contains("2. somar"));
    {
        let g = cont.lock().unwrap_or_else(|e| e.into_inner());
        assert!(g.ficha("relat-rio-de-vendas").is_some());
    }
    // Sem preço na tabela: reserva o padrão.
    assert!((rel.custo_usd - zylos_evolucao::revisor::CUSTO_SEM_PRECO_USD).abs() < 1e-9);
    // De novo: a skill já existe e não é tocada.
    let c = conversa(
        "e5",
        &[("usuario", "faz o relatório"), ("assistente", "feito")],
        3,
    );
    let rel = rv
        .revisar(&ev, Some(&cont), &c)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(rel.skill, None);
}

#[tokio::test]
async fn duvida_do_bot_vai_para_a_pauta() {
    let (_t, ev) = abrir();
    let (rv, _m) = revisor(
        "{\"memorias\":[],\"skill\":null,\"pesquisar\":[\"Qual o prazo de entrega do IRPF 2027?\",\"x\"]}",
        Some(0.001),
    );
    let c = conversa(
        "e6",
        &[
            ("usuario", "qual o prazo do IRPF 2027?"),
            ("assistente", "Não sei, ainda não saiu."),
        ],
        0,
    );
    let rel = rv
        .revisar(&ev, None, &c)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(rel.sinais.contains(&zylos_evolucao::Sinal::Duvida));
    assert_eq!(
        rel.pesquisar,
        vec!["Qual o prazo de entrega do IRPF 2027?".to_string()]
    );
}
