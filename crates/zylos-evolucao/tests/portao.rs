//! Portão 33.4 / laço 34.18 com um avaliador de mentira (cada caso passa ou não conforme o
//! candidato): aceite da F33 "uma skill que piora qualquer caso do heldout é recusada; uma
//! que melhora sem regressão entra".

use std::collections::{BTreeMap, BTreeSet};

use async_trait::async_trait;
use zylos_evolucao::portao::{
    avaliar, decidir, Avaliador, Candidato, CasoAval, Decisao, Laco, Placar, Regras, Rodagem,
    Superficie,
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
    async fn rodar(&self, caso: &CasoAval, c: Option<&Candidato>) -> Result<Rodagem, String> {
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
    };
    let novo = Placar {
        passou: [("a".to_string(), true), ("b".to_string(), true)].into(),
        tokens: 70_000,
        prontos_sem_prova: 0,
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
