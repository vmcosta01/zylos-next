//! F92.2 e F92.3 em 10 autos fictícios (`dados/autos-ficticios.jsonl`).

use serde::Deserialize;
use zylos_juridico::cobertura::{conferir, partes, Entrega, Estado, PecaAutos};
use zylos_juridico::roteiro_leitura::{montar, ordem_de_base, papel, Papel, Sugestao};

#[derive(Deserialize)]
struct Caso {
    caso: String,
    pecas: Vec<PecaDoCaso>,
}

#[derive(Deserialize)]
struct PecaDoCaso {
    id: String,
    titulo: String,
    data: Option<String>,
    paginas: Vec<String>,
    /// O trecho só dela; ausente na peça digitalizada.
    frase: Option<String>,
}

fn casos() -> Vec<Caso> {
    let v: Vec<Caso> = include_str!("dados/autos-ficticios.jsonl")
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(v.len(), 10);
    v
}

fn pecas(c: &Caso) -> Vec<PecaAutos> {
    c.pecas
        .iter()
        .map(|p| PecaAutos {
            id: p.id.clone(),
            titulo: Some(p.titulo.clone()),
            data: p.data.clone(),
            pagina_inicio: 1,
            paginado: true,
            paginas: p.paginas.clone(),
            ..Default::default()
        })
        .collect()
}

/// A resposta que cita todas as peças legíveis, menos a de índice `menos`.
fn resposta(c: &Caso, menos: Option<usize>) -> String {
    c.pecas
        .iter()
        .enumerate()
        .filter(|(i, _)| Some(*i) != menos)
        .filter_map(|(_, p)| Some((p.frase.as_deref()?, &p.id)))
        .map(|(f, id)| format!("Consta que \"{f}\" ({id}).\n\n"))
        .collect()
}

#[test]
fn toda_peca_retirada_e_acusada_e_nenhuma_usada_e_acusada() {
    let mut retiradas = 0;
    for c in casos() {
        let ps = pecas(&c);
        // "Cite-se." tem menos de três palavras e não serve de prova de uso.
        let citavel = |i: usize| {
            c.pecas[i]
                .frase
                .as_deref()
                .is_some_and(|f| f.split_whitespace().count() >= 3)
        };
        for menos in std::iter::once(None).chain((0..ps.len()).map(Some)) {
            let estados = conferir(&ps, &[], &resposta(&c, menos));
            for (i, e) in estados.iter().enumerate() {
                let usada = citavel(i) && Some(i) != menos;
                assert_eq!(
                    *e == Estado::Usada,
                    usada,
                    "{}: {} sem {menos:?}: {e:?}",
                    c.caso,
                    ps[i].id
                );
            }
            retiradas += usize::from(menos.is_some());
        }
    }
    assert!(retiradas >= 60, "{retiradas}");
}

#[test]
fn peca_sem_texto_e_sempre_nao_lida_e_a_lida_inteira_sai_da_lista() {
    for c in casos() {
        let ps = pecas(&c);
        // O modelo diz que leu tudo, inclusive a digitalizada, e a "cita".
        let entregas: Vec<Entrega> = ps
            .iter()
            .map(|p| Entrega {
                peca: p.id.clone(),
                parte: 1,
                de: partes(p).len().max(1),
            })
            .collect();
        let digitalizada = c.pecas.iter().position(|p| p.frase.is_none()).unwrap();
        let r = format!(
            "Li tudo. \"PESSOA DE EXEMPLO assinou eletronicamente\" ({})",
            ps[digitalizada].id
        );
        for (i, e) in conferir(&ps, &entregas, &r).iter().enumerate() {
            if i == digitalizada {
                assert!(matches!(e, Estado::NaoLida(m) if m.contains("sem texto")));
            } else {
                assert_eq!(*e, Estado::LidaSemAproveitar, "{}: {}", c.caso, ps[i].id);
            }
        }
    }
}

#[test]
fn inicial_defesa_e_decisoes_na_ordem_e_sem_data_no_fim() {
    for c in casos() {
        let ps = pecas(&c);
        let ordem = ordem_de_base(&ps);
        assert_eq!(ordem.len(), ps.len());
        let titulo = |i: usize| ps[i].titulo.as_deref().unwrap();
        assert_eq!(papel(titulo(ordem[0])), Papel::Inicial, "{}", c.caso);
        assert!(ps[*ordem.last().unwrap()].data.is_none(), "{}", c.caso);
        let datas: Vec<_> = ordem
            .iter()
            .filter(|&&i| {
                matches!(
                    papel(titulo(i)),
                    Papel::Inicial | Papel::Defesa | Papel::Decisao
                )
            })
            .map(|&i| ps[i].data.clone())
            .collect();
        assert!(
            datas.len() >= 2 && datas.is_sorted(),
            "{}: {datas:?}",
            c.caso
        );
        // Sugestão com peça e página inventadas não muda o roteiro.
        let r = montar(
            &ps,
            &[
                Sugestao {
                    peca: "id-1".into(),
                    motivo: None,
                    pagina: None,
                },
                Sugestao {
                    peca: ps[0].id.clone(),
                    motivo: None,
                    pagina: Some(99),
                },
            ],
        );
        assert_eq!(r.recusas.len(), 2, "{:?}", r.recusas);
        assert_eq!(r.itens.iter().map(|i| i.peca).collect::<Vec<_>>(), ordem);
        for i in &r.itens {
            assert!((1..=ps[i.peca].paginas.len()).contains(&i.pagina.unwrap()));
        }
    }
}

#[derive(Deserialize)]
struct Esperada {
    caso: String,
    ordem: Vec<String>,
}

/// A ordem esperada foi escrita por outro modelo (`claude-gpt-6.3-astra`), que recebeu só tipo e
/// data das peças, embaralhadas, sem ver o código nem a ordem do zylos. A inicial, a defesa e as
/// decisões têm de bater em todos os casos. Na ordem inteira há três divergências conhecidas: em
/// `execucao` e `inventario`, duas peças de apoio têm a mesma data e o zylos segue a ordem dos
/// autos; em `plano_saude`, o outro modelo pôs a contestação antes do agravo, que é uma semana
/// mais antigo.
#[test]
fn a_ordem_bate_com_a_que_outro_modelo_escreveu() {
    let esperadas: Vec<Esperada> = include_str!("dados/autos-ordem-esperada.jsonl")
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(esperadas.len(), 10);
    let mut diferentes = Vec::new();
    for (c, e) in casos().iter().zip(&esperadas) {
        assert_eq!(c.caso, e.caso);
        let ps = pecas(c);
        let ordem: Vec<String> = ordem_de_base(&ps)
            .into_iter()
            .map(|i| ps[i].id.clone())
            .collect();
        let historia = |ids: &[String]| -> Vec<String> {
            ids.iter()
                .filter(|id| {
                    let p = ps.iter().find(|p| p.id == **id).unwrap();
                    matches!(
                        papel(p.titulo.as_deref().unwrap()),
                        Papel::Inicial | Papel::Defesa | Papel::Decisao
                    )
                })
                .cloned()
                .collect()
        };
        assert_eq!(historia(&ordem), historia(&e.ordem), "{}", c.caso);
        if ordem != e.ordem {
            diferentes.push(e.caso.as_str());
        }
    }
    assert_eq!(diferentes, ["execucao", "inventario", "plano_saude"]);
}
