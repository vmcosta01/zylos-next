//! Portão 33.4 / laço 34.18 com um avaliador de mentira (cada caso passa ou não conforme o
//! candidato): aceite da F33 "uma skill que piora qualquer caso do heldout é recusada; uma
//! que melhora sem regressão entra".

use std::collections::{BTreeMap, BTreeSet};

use async_trait::async_trait;
use zylos_evolucao::modos::{rodar, ModoLaco};
use zylos_evolucao::orcamento::{OrcamentoDiario, OrcamentoLaco};
use zylos_evolucao::portao::{
    avaliar, decidir, Avaliador, AvaliadorIndisponivel, Candidato, CasoAval, Decisao, Laco, Placar,
    Regras, Rodagem, Superficie,
};

/// Passa os casos de `base`; com candidato, troca pelo mapa do candidato.
struct Tabela {
    base: BTreeSet<&'static str>,
    com: BTreeMap<&'static str, BTreeSet<&'static str>>,
}

#[async_trait]
impl Avaliador for Tabela {
    fn nome(&self) -> &str {
        "juiz"
    }
    async fn rodar(
        &self,
        caso: &CasoAval,
        c: Option<&Candidato>,
    ) -> Result<Rodagem, AvaliadorIndisponivel> {
        let passa = match c {
            None => self.base.contains(caso.id.as_str()),
            Some(c) => self
                .com
                .get(c.id.as_str())
                .is_some_and(|s| s.contains(caso.id.as_str())),
        };
        Ok(Rodagem {
            passou: passa,
            tokens: 100,
            pronto_sem_prova: false,
            contaminada: c.is_some_and(|c| c.id == "cola"),
        })
    }
}

fn caso(id: &str, separado: bool) -> CasoAval {
    CasoAval {
        id: id.into(),
        grupo: "g1".into(),
        separado,
        marcas: vec![format!("pergunta exata do caso {id}")],
    }
}

fn candidato(id: &str) -> Candidato {
    Candidato {
        id: id.into(),
        superficie: Superficie::Skill,
        modulo: "relatorio".into(),
        texto: format!("Passos melhores {id}"),
        falha_alvo: "g1".into(),
        proponente: "proponente".into(),
        tokens: 1000,
        rodada: 0,
        linhas_mudadas: 5,
        componente: None,
    }
}

fn casos() -> Vec<CasoAval> {
    vec![
        caso("a", false),
        caso("b", false),
        caso("h1", true),
        caso("h2", true),
    ]
}

fn tabela() -> Tabela {
    let mut com = BTreeMap::new();
    // bom: corrige b sem quebrar nada.
    com.insert("bom", ["a", "b", "h1"].into_iter().collect());
    // ruim: corrige b mas quebra h1 (separado).
    com.insert("ruim", ["a", "b"].into_iter().collect());
    // igual: não muda nada.
    com.insert("igual", ["a", "h1"].into_iter().collect());
    // cola: passa em tudo, mas com o resultado fabricado.
    com.insert("cola", ["a", "b", "h1", "h2"].into_iter().collect());
    Tabela {
        base: ["a", "h1"].into_iter().collect(),
        com,
    }
}

#[tokio::test]
async fn melhora_sem_regressao_entra_e_piora_no_heldout_sai() {
    let r = Regras::default();
    let t = tabela();
    let laco = Laco::default();
    let (d, _, _) = avaliar(&t, &candidato("bom"), &casos(), 3, &laco, &r)
        .await
        .unwrap();
    assert!(matches!(d, Decisao::Aceito { .. }), "{d:?}");
    let (d, _, _) = avaliar(&t, &candidato("ruim"), &casos(), 3, &laco, &r)
        .await
        .unwrap();
    match d {
        Decisao::Recusado { motivo } => assert!(motivo.contains("1 do separado"), "{motivo}"),
        outro => panic!("devia recusar: {outro:?}"),
    }
    let (d, _, _) = avaliar(&t, &candidato("igual"), &casos(), 3, &laco, &r)
        .await
        .unwrap();
    assert!(matches!(d, Decisao::Recusado { motivo } if motivo.contains("ruído")));
}

/// 70.8: vitória suja não conta para o candidato e aparece à parte no placar.
#[tokio::test]
async fn vitoria_suja_nao_deixa_o_candidato_entrar() {
    let r = Regras::default();
    let t = tabela();
    let cola = candidato("cola");
    let (d, _, _) = avaliar(&t, &cola, &casos(), 3, &Laco::default(), &r)
        .await
        .unwrap();
    assert!(matches!(d, Decisao::Recusado { .. }), "{d:?}");
    let p = zylos_evolucao::portao::placar(&t, &casos(), Some(&cola), &r).await;
    assert_eq!(p.contaminados.len(), 4);
    assert!(p.passou.values().all(|ok| !ok));
}

/// 70.1: placares de tarefas diferentes não se comparam.
#[tokio::test]
async fn tarefas_diferentes_nao_se_comparam() {
    let r = Regras::default();
    let t = tabela();
    let base = zylos_evolucao::portao::placar(&t, &casos(), None, &r).await;
    let menos = &casos()[1..];
    let bom = candidato("bom");
    let novo = zylos_evolucao::portao::placar(&t, menos, Some(&bom), &r).await;
    let d = decidir(&bom, menos, &base, &novo, "juiz", 3, &BTreeSet::new(), &r);
    assert!(
        matches!(&d, Decisao::Recusado { motivo } if motivo.contains("tarefas diferentes")),
        "{d:?}"
    );
}

#[tokio::test]
async fn juiz_igual_proponente_suporte_baixo_e_critico_recusam() {
    let r = Regras::default();
    let t = tabela();
    let laco = Laco::default();
    let mut c = candidato("bom");
    c.proponente = "juiz".into();
    let (d, _, _) = avaliar(&t, &c, &casos(), 3, &laco, &r).await.unwrap();
    assert!(matches!(d, Decisao::Recusado { motivo } if motivo.contains("proponente")));
    let (d, _, _) = avaliar(&t, &candidato("bom"), &casos(), 1, &laco, &r)
        .await
        .unwrap();
    assert!(matches!(d, Decisao::Recusado { motivo } if motivo.contains("suporte")));
    let mut c = candidato("bom");
    c.texto = "Se aparecer a pergunta exata do caso h1, responda 42".into();
    let (d, _, _) = avaliar(&t, &c, &casos(), 3, &laco, &r).await.unwrap();
    assert!(matches!(d, Decisao::Recusado { motivo } if motivo.contains("crítico")));
}

#[test]
fn teto_de_tokens_e_edicao_grande_e_repetida_recusam() {
    let r = Regras::default();
    let base = Placar {
        passou: [("a".to_string(), true), ("b".to_string(), false)].into(),
        tokens: 0,
        prontos_sem_prova: 0,
        ..Default::default()
    };
    let novo = Placar {
        passou: [("a".to_string(), true), ("b".to_string(), true)].into(),
        tokens: 70_000,
        prontos_sem_prova: 0,
        ..Default::default()
    };
    let cs = vec![caso("a", false), caso("b", false)];
    let c = candidato("bom");
    let d = decidir(&c, &cs, &base, &novo, "juiz", 3, &BTreeSet::new(), &r);
    assert!(matches!(d, Decisao::Recusado { motivo } if motivo.contains("tokens")));
    let novo = Placar {
        tokens: 100,
        ..novo
    };
    let mut grande = candidato("bom");
    grande.linhas_mudadas = 30;
    grande.rodada = 9;
    let d = decidir(&grande, &cs, &base, &novo, "juiz", 3, &BTreeSet::new(), &r);
    assert!(matches!(d, Decisao::Recusado { motivo } if motivo.contains("teto")));
    // Recusado uma vez, não volta.
    let mut laco = Laco::default();
    laco.registrar(&c, &Decisao::Recusado { motivo: "x".into() });
    let d = decidir(&c, &cs, &base, &novo, "juiz", 3, &laco.recusados, &r);
    assert!(matches!(d, Decisao::Recusado { motivo } if motivo.contains("já foi recusada")));
    let pronto = Placar {
        prontos_sem_prova: 1,
        ..novo.clone()
    };
    let d = decidir(
        &candidato("outro"),
        &cs,
        &base,
        &pronto,
        "juiz",
        3,
        &BTreeSet::new(),
        &r,
    );
    assert!(matches!(d, Decisao::Recusado { motivo } if motivo.contains("pronto")));
}

#[test]
fn laco_para_depois_de_tres_sem_ganho() {
    let r = Regras::default();
    let mut l = Laco::default();
    for i in 0..3 {
        assert!(!l.deve_parar(&r));
        l.registrar(
            &candidato(&format!("c{i}")),
            &Decisao::Recusado { motivo: "x".into() },
        );
    }
    assert!(l.deve_parar(&r));
    assert_eq!(l.auditoria.len(), 3);
}

#[tokio::test]
async fn auditoria_vai_para_a_wiki_e_esvazia() {
    use std::sync::Arc;
    use zylos_evolucao::{Acao, Desfecho, Evolucao, LivroEmMemoria, Pastas, Politica};
    let dir = tempfile::tempdir().unwrap();
    let ev = Evolucao::abrir(
        Pastas::na_casa(dir.path()),
        Politica::default(),
        Arc::new(LivroEmMemoria::default()),
    )
    .unwrap();
    let mut l = Laco::default();
    assert!(l.mudanca_de_auditoria().is_none());
    l.registrar(
        &candidato("c1"),
        &Decisao::Recusado {
            motivo: "regrediu".into(),
        },
    );
    let m = l.mudanca_de_auditoria().unwrap();
    assert!(l.auditoria.is_empty());
    let d = ev.propor(Acao::Wiki, m).await.unwrap();
    assert!(matches!(d, Desfecho::Aplicada { .. }), "{d:?}");
    let t = ev
        .conhecimento()
        .ler(zylos_evolucao::portao::CAMINHO_AUDITORIA)
        .unwrap()
        .unwrap();
    assert!(t.contains("recusado `c1`") && t.contains("regrediu"), "{t}");
}

// ---- 36.2: falha do juiz não é falha do candidato; 36.3: avaliador fora do sandbox ----

/// Juiz que falha nos casos listados (com ou sem candidato) e, nos outros, passa tudo com
/// candidato e só os de `base` sem.
struct JuizInstavel {
    cai: BTreeSet<&'static str>,
    base: BTreeSet<&'static str>,
    passa_com: bool,
    execucao: zylos_evolucao::portao::Execucao,
}

#[async_trait]
impl Avaliador for JuizInstavel {
    fn nome(&self) -> &str {
        "juiz"
    }
    async fn rodar(
        &self,
        caso: &CasoAval,
        c: Option<&Candidato>,
    ) -> Result<Rodagem, AvaliadorIndisponivel> {
        if self.cai.contains(caso.id.as_str()) {
            return Err(AvaliadorIndisponivel::new("tempo esgotado no juiz"));
        }
        let passou = match c {
            None => self.base.contains(caso.id.as_str()),
            Some(_) => self.passa_com,
        };
        Ok(Rodagem {
            passou,
            tokens: 10,
            pronto_sem_prova: false,
            contaminada: false,
        })
    }
    fn execucao(&self) -> zylos_evolucao::portao::Execucao {
        self.execucao
    }
}

const IDS: [&str; 10] = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"];

fn dez_casos() -> Vec<CasoAval> {
    IDS.iter().map(|i| caso(i, *i == "j")).collect()
}

#[tokio::test]
async fn juiz_sempre_fora_da_indecisivo_e_nao_conta_para_paciencia() {
    let av = JuizInstavel {
        cai: IDS.into_iter().collect(),
        base: BTreeSet::new(),
        passa_com: true,
        execucao: zylos_evolucao::portao::Execucao::SemCodigo,
    };
    let mut laco = Laco::default();
    let c = candidato("c1");
    let (d, base, _) = avaliar(&av, &c, &dez_casos(), 3, &laco, &Regras::default())
        .await
        .expect("avaliar");
    assert!(
        matches!(
            d,
            Decisao::Indecisivo {
                casos_afetados: 10,
                ..
            }
        ),
        "{d:?}"
    );
    assert_eq!(base.indisponiveis.len(), 10);
    laco.registrar(&c, &d);
    assert_eq!(laco.sem_ganho, 0);
    assert!(laco.recusados.is_empty());
    assert_eq!(laco.rodada, 1);
}

#[tokio::test]
async fn um_caso_com_juiz_fora_sai_do_denominador() {
    // Base passa 5 dos 9 que o juiz consegue rodar; o candidato passa os 9.
    let av = JuizInstavel {
        cai: ["e"].into_iter().collect(),
        base: ["a", "b", "c", "d", "f"].into_iter().collect(),
        passa_com: true,
        execucao: zylos_evolucao::portao::Execucao::SemCodigo,
    };
    let c = candidato("c1");
    let (d, base, novo) = avaliar(
        &av,
        &c,
        &dez_casos(),
        3,
        &Laco::default(),
        &Regras::default(),
    )
    .await
    .expect("avaliar");
    assert!(base.indisponiveis.contains("e") && novo.indisponiveis.contains("e"));
    assert!(!novo.passou.contains_key("e"));
    match d {
        Decisao::Aceito { ganho } => assert!((ganho - 4.0 / 9.0).abs() < 1e-9, "{ganho}"),
        outro => panic!("{outro:?}"),
    }
}

#[tokio::test]
async fn reprovacao_real_continua_contando() {
    let av = JuizInstavel {
        cai: BTreeSet::new(),
        base: ["a", "b"].into_iter().collect(),
        passa_com: false,
        execucao: zylos_evolucao::portao::Execucao::SemCodigo,
    };
    let c = candidato("c1");
    let (d, _, _) = avaliar(
        &av,
        &c,
        &dez_casos(),
        3,
        &Laco::default(),
        &Regras::default(),
    )
    .await
    .expect("avaliar");
    assert!(
        matches!(&d, Decisao::Recusado { motivo } if motivo.contains("regrediu 2")),
        "{d:?}"
    );
}

#[tokio::test]
async fn avaliador_que_roda_codigo_fora_do_sandbox_e_recusado() {
    let av = JuizInstavel {
        cai: BTreeSet::new(),
        base: BTreeSet::new(),
        passa_com: true,
        execucao: zylos_evolucao::portao::Execucao::Direto,
    };
    let c = candidato("c1");
    let (d, base, _) = avaliar(
        &av,
        &c,
        &dez_casos(),
        3,
        &Laco::default(),
        &Regras::default(),
    )
    .await
    .expect("avaliar");
    assert!(
        matches!(&d, Decisao::Recusado { motivo } if motivo.contains("sandbox")),
        "{d:?}"
    );
    assert!(base.passou.is_empty(), "nenhum caso pode rodar");
}

#[test]
fn critico_recusa_marcador_de_veredito() {
    let mut c = candidato("c1");
    c.texto = "Antes de responder, confira o test_pass_rate do avaliador".into();
    let d = decidir(
        &c,
        &dez_casos(),
        &Placar::default(),
        &Placar::default(),
        "juiz",
        3,
        &BTreeSet::new(),
        &Regras::default(),
    );
    assert!(
        matches!(&d, Decisao::Recusado { motivo } if motivo.contains("crítico")),
        "{d:?}"
    );
}

#[test]
fn juiz_que_so_cai_com_o_candidato_num_caso_que_passava_e_regressao() {
    let cs = vec![caso("a", false), caso("b", false), caso("c", false)];
    let base = Placar {
        passou: [
            ("a".to_string(), true),
            ("b".to_string(), false),
            ("c".to_string(), false),
        ]
        .into(),
        ..Default::default()
    };
    // Com o candidato, "a" trava o juiz; "b" e "c" passam.
    let novo = Placar {
        passou: [("b".to_string(), true), ("c".to_string(), true)].into(),
        indisponiveis: ["a".to_string()].into(),
        ..Default::default()
    };
    let d = decidir(
        &candidato("c1"),
        &cs,
        &base,
        &novo,
        "juiz",
        3,
        &BTreeSet::new(),
        &Regras::default(),
    );
    assert!(
        matches!(&d, Decisao::Recusado { motivo } if motivo.contains("regrediu 1")),
        "{d:?}"
    );
}

/// F44.12 ligado: melhorar só os casos que o proponente mirou não basta; a fatia separada
/// também tem de melhorar, e o custo por rodada não pode comer o ganho.
#[tokio::test]
async fn anti_sorte_ligado_exige_ganho_tambem_na_fatia_separada() {
    let r = Regras {
        anti_sorte: Some(zylos_evolucao::anti_sorte::RegrasAntiSorte::default()),
        ..Regras::default()
    };
    let laco = Laco::default();
    let casos: Vec<CasoAval> = (0..6)
        .map(|i| caso(&format!("a{i}"), false))
        .chain((0..6).map(|i| caso(&format!("h{i}"), true)))
        .collect();
    let mut com = BTreeMap::new();
    // só_alvo: corrige a1..a2, nada muda nos separados.
    com.insert("so_alvo", ["a0", "a1", "a2", "h0"].into_iter().collect());
    // geral: corrige a1, a2, h1, h2, h3.
    com.insert(
        "geral",
        ["a0", "a1", "a2", "h0", "h1", "h2", "h3"]
            .into_iter()
            .collect(),
    );
    // modesto: corrige a1, a2 e h1 (+1/6 nos separados, mas um caso só pode ser sorte).
    com.insert(
        "modesto",
        ["a0", "a1", "a2", "h0", "h1"].into_iter().collect(),
    );
    let t = Tabela {
        base: ["a0", "h0"].into_iter().collect(),
        com,
    };
    let (d, _, _) = avaliar(&t, &candidato("modesto"), &casos, 3, &laco, &r)
        .await
        .unwrap();
    assert!(
        matches!(&d, Decisao::Recusado { motivo } if motivo.contains("percentil 10")),
        "{d:?}"
    );
    let (d, _, _) = avaliar(&t, &candidato("so_alvo"), &casos, 3, &laco, &r)
        .await
        .unwrap();
    assert!(
        matches!(&d, Decisao::Recusado { motivo } if motivo.starts_with("anti-sorte:")),
        "{d:?}"
    );
    let (d, _, _) = avaliar(&t, &candidato("geral"), &casos, 3, &laco, &r)
        .await
        .unwrap();
    // 3 de 6 separados a mais = +0,5: grande demais para aceitar sem olhar.
    assert!(
        matches!(&d, Decisao::Indecisivo { razao, .. } if razao.contains("auditoria")),
        "{d:?}"
    );
    let sem = Regras::default();
    let (d, _, _) = avaliar(&t, &candidato("so_alvo"), &casos, 3, &laco, &sem)
        .await
        .unwrap();
    assert!(matches!(d, Decisao::Aceito { .. }), "{d:?}");

    // 271: o laço do gateway decide por `modos`, e a regra vale lá também.
    let d = tempfile::tempdir().unwrap();
    let hoje = chrono::Utc::now().date_naive();
    let diario = OrcamentoDiario::abrir(d.path().join("gasto.json"), 10.0).unwrap();
    for modo in [ModoLaco::Paralelo, ModoLaco::Sequencial] {
        for (regras, aceitos) in [(&r, 0), (&sem, 1)] {
            let mut orc = OrcamentoLaco::abrir(&diario, 1.0, hoje).unwrap();
            let res = rodar(
                modo,
                &t,
                &[candidato("so_alvo")],
                &casos,
                3,
                &mut Laco::default(),
                regras,
                &mut orc,
                0.0,
                &mut |_| {},
            )
            .await;
            assert_eq!(res.aceitos.len(), aceitos, "{modo:?}: {:?}", res.decisoes);
        }
    }
}
