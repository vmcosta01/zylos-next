//! A busca única sobre o caderno (F89.4).

use std::path::Path;
use std::sync::Arc;

use async_trait::async_trait;
use zylos_cerebro::busca::{buscar, Achado, Lugar, Resultado};
use zylos_cerebro::cabecalho::Tipo;
use zylos_cerebro::cofre::{Autor, Cerebro, Nova, Pagina};
use zylos_cerebro::paginas::Paginas;
use zylos_rag::Hash;

fn nota(c: &Cerebro, cliente: Option<&str>, titulo: &str, corpo: &str) -> Pagina {
    let nova = Nova {
        autor: Autor::Pessoa,
        tipo: Tipo::Nota,
        cliente,
        caderno: "",
        titulo,
        corpo,
    };
    c.criar(&nova).unwrap()
}

fn caderno(pasta: &Path) -> (Arc<Cerebro>, Vec<Arc<dyn Lugar>>) {
    let cerebro = Arc::new(Cerebro::abrir(pasta).unwrap());
    let indice = pasta.join(".zylos/busca.db");
    let paginas = Paginas::abrir(cerebro.clone(), &indice, Arc::new(Hash::default())).unwrap();
    (cerebro, vec![Arc::new(paginas)])
}

fn titulos(r: &Resultado) -> Vec<&str> {
    r.achados.iter().map(|a| a.titulo.as_str()).collect()
}

#[tokio::test]
async fn acompanha_o_caderno() {
    let d = tempfile::tempdir().unwrap();
    let (c, lugares) = caderno(d.path());
    let ata = nota(&c, None, "Ata", "O contador novo é Otávio Brandt.");
    let r = buscar(&lugares, "quem é o contador", None, 5).await;
    assert_eq!(r.achados[0].id, ata.id);
    assert!(r.achados[0].trecho.contains("Otávio Brandt"));

    c.gravar(
        &ata.id,
        "O contador novo é Rui Salles.",
        ata.versao,
        Autor::Pessoa,
    )
    .unwrap();
    let r = buscar(&lugares, "quem é o contador", None, 5).await;
    assert!(r.achados[0].trecho.contains("Rui Salles"));
    assert!(!r.achados.iter().any(|a| a.trecho.contains("Otávio")));

    let ata = c.ler(&ata.id).unwrap();
    c.apagar(&ata.id, ata.versao).unwrap();
    assert!(buscar(&lugares, "quem é o contador", None, 5)
        .await
        .achados
        .is_empty());
}

#[tokio::test]
async fn cada_cliente_ve_o_seu_e_o_geral() {
    let d = tempfile::tempdir().unwrap();
    let (c, lugares) = caderno(d.path());
    nota(
        &c,
        Some("alfa"),
        "Aluguel de alfa",
        "O aluguel vence dia 5.",
    );
    nota(
        &c,
        Some("beta"),
        "Aluguel de beta",
        "O aluguel vence dia 9.",
    );
    nota(
        &c,
        None,
        "Tabela de aluguel",
        "O aluguel segue o índice do ano.",
    );
    let r = buscar(&lugares, "aluguel", Some("alfa"), 5).await;
    let mut vistos = titulos(&r);
    vistos.sort_unstable();
    assert_eq!(vistos, ["Aluguel de alfa", "Tabela de aluguel"]);
    let r = buscar(&lugares, "aluguel", None, 5).await;
    assert_eq!(titulos(&r), ["Tabela de aluguel"]);
}

#[tokio::test]
async fn traz_a_pagina_vizinha() {
    let d = tempfile::tempdir().unwrap();
    let (c, lugares) = caderno(d.path());
    nota(&c, None, "Obra", "A reforma da cozinha é com [[Ana]].");
    nota(&c, None, "Ana", "Telefone na agenda.");
    let r = buscar(&lugares, "reforma da cozinha", None, 5).await;
    assert_eq!(titulos(&r), ["Obra", "Ana"]);
}

struct Fixo(&'static str, Result<Vec<Achado>, String>);

#[async_trait]
impl Lugar for Fixo {
    fn nome(&self) -> &str {
        self.0
    }
    async fn buscar(&self, _: &str, _: Option<&str>, _: usize) -> Result<Vec<Achado>, String> {
        self.1.clone()
    }
}

fn achado(id: &str, trecho: &str, data: &str, importante: bool) -> Achado {
    Achado {
        lugar: "fixo".into(),
        id: id.into(),
        titulo: String::new(),
        trecho: trecho.into(),
        data: Some(data.into()),
        importante,
        troca: None,
    }
}

#[tokio::test]
async fn lugar_que_falha_e_dito_e_os_outros_respondem() {
    let bom = Fixo(
        "bom",
        Ok(vec![achado(
            "a",
            "o boleto vence dia 5",
            "2026-01-01",
            false,
        )]),
    );
    let lugares: Vec<Arc<dyn Lugar>> = vec![
        Arc::new(Fixo("quebrado", Err("sem disco".into()))),
        Arc::new(bom),
    ];
    let r = buscar(&lugares, "boleto", None, 5).await;
    assert_eq!(r.achados.len(), 1);
    assert_eq!(r.sem_resposta, ["quebrado"]);
}

#[tokio::test]
async fn a_regua_e_uma_so_e_o_empate_vai_para_o_marcado_e_o_mais_novo() {
    let um = Fixo(
        "um",
        Ok(vec![achado("fora", "assunto nenhum", "2026-09-01", false)]),
    );
    let dois = Fixo(
        "dois",
        Ok(vec![
            achado("outro", "nada a ver", "2026-01-01", false),
            achado("certo", "o boleto vence dia 5", "2026-01-01", false),
        ]),
    );
    let r = buscar(&[Arc::new(um) as _, Arc::new(dois) as _], "boleto", None, 1).await;
    assert_eq!(r.achados[0].id, "certo");

    let um = |id, trecho, data, importante| -> Arc<dyn Lugar> {
        Arc::new(Fixo("um", Ok(vec![achado(id, trecho, data, importante)])))
    };
    let lugares = [
        um("velho", "boleto do sul", "2026-01-01", false),
        um("novo", "boleto do mar", "2026-05-01", false),
        um("marcado", "boleto do rio", "2025-01-01", true),
        um("repetido", "boleto  do mar", "2026-05-01", false),
    ];
    let r = buscar(&lugares, "boleto", None, 9).await;
    let ids: Vec<&str> = r.achados.iter().map(|a| a.id.as_str()).collect();
    assert_eq!(ids, ["marcado", "novo", "velho"]);
}
