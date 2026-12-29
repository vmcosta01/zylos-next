use serde_json::Value;
use zylos_cerebro::busca::{Fala, Troca};

use super::*;

#[test]
fn reconhece_de_quem_o_texto_fala() {
    let c = Clientes::novo(vec!["Silva".into(), "Silva Souza".into(), "Alfa".into()]);
    let v = |t: &str| c.citados(t).into_iter().collect::<Vec<_>>();
    assert_eq!(v("contrato da SILVA SOUZA, de 2024"), ["Silva Souza"]);
    assert_eq!(v("o Silva ligou"), ["Silva"]);
    assert!(v("alfabeto").is_empty());
    assert_eq!(c.escolher(Some("alfa"), "x").unwrap().unwrap(), "Alfa");
    assert_eq!(c.escolher(None, "boleto da Alfa").unwrap().unwrap(), "Alfa");
    assert_eq!(c.escolher(None, "boleto").unwrap(), None);
    assert!(c.escolher(None, "Alfa ou Silva?").is_err());
}

#[test]
fn a_troca_diz_de_que_cliente_e_a_conversa() {
    let c = Clientes::novo(vec!["Alfa".into(), "Beta".into()]);
    let fala = |t: &str| {
        Some(Fala {
            mensagem: "m".into(),
            texto: t.into(),
        })
    };
    let achado = |pergunta: &str, seguinte: &str| busca_conversas::Achado {
        projeto: None,
        titulo: "Chat".into(),
        conversa: None,
        thread: Some("t".into()),
        mensagem: "m".into(),
        papel: "bot".into(),
        em: String::new(),
        trecho: "São R$ 5 mil.".into(),
        texto: "São R$ 5 mil.".into(),
        troca: Some(Troca {
            pergunta: fala(pergunta),
            resposta: None,
            seguinte: fala(seguinte),
        }),
    };
    let mut a = achado("Quanto deve a Beta?", "ok");
    assert!(!c.conversa_cabe(&mut a, Some("Alfa")));
    assert!(!c.conversa_cabe(&mut a, None));
    assert!(c.conversa_cabe(&mut a, Some("Beta")));
    // O nome está na mensagem, fora do trecho.
    let mut a = achado("Quanto deve?", "ok");
    a.texto.push_str(" É o que a Beta deve.");
    assert!(!c.conversa_cabe(&mut a, Some("Alfa")));
    // O assunto seguinte é de outro cliente: some só ele.
    let mut a = achado("Quanto deve a Beta?", "E a Alfa?");
    assert!(c.conversa_cabe(&mut a, Some("Beta")));
    let t = a.troca.unwrap();
    assert!(t.pergunta.is_some() && t.seguinte.is_none());
}

fn pagina(cliente: Option<&str>, tipo: Tipo, titulo: &str, corpo: &str) -> Pagina {
    Pagina {
        id: titulo.into(),
        tipo,
        cliente: cliente.map(str::to_string),
        titulo: titulo.into(),
        apelidos: Vec::new(),
        arquivo: String::new(),
        etiquetas: Vec::new(),
        fixada: false,
        versao: 1,
        mudou_em: String::new(),
        corpo: corpo.into(),
    }
}

fn da_lista(lista: &Value) -> Clientes {
    let txt = |v: &Value| v.as_str().unwrap().to_string();
    let paginas: Vec<Pagina> = lista["caderno"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            let tipo = match p["tipo"].as_str().unwrap() {
                "Cliente" => Tipo::Cliente,
                _ => Tipo::Nota,
            };
            pagina(
                p["cliente"].as_str(),
                tipo,
                &txt(&p["titulo"]),
                &txt(&p["corpo"]),
            )
        })
        .collect();
    let lidos: HashMap<String, Vec<String>> = lista["lidos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            let numero = txt(&l["processo"])
                .chars()
                .filter(char::is_ascii_digit)
                .collect();
            (
                numero,
                l["partes"].as_array().unwrap().iter().map(txt).collect(),
            )
        })
        .collect();
    let lidos = move |n: &str| lidos.get(n).cloned().unwrap_or_default();
    Clientes::das_paginas(&paginas, Some(Box::new(lidos)))
}

fn resposta(d: DeQuem) -> String {
    match d {
        DeQuem::Ninguem => "geral".into(),
        DeQuem::Um(c) => c.into(),
        DeQuem::Varios(_) | DeQuem::Talvez(_) => "duvida".into(),
    }
}

#[test]
fn acerta_a_lista_fechada() {
    let lista = include_str!("../../../../evals/cerebro/donos.json");
    let lista: Value = serde_json::from_str(lista).unwrap();
    let c = da_lista(&lista);
    let (mut certos, mut errados) = (0, Vec::new());
    for d in lista["documentos"].as_array().unwrap() {
        let texto = d["texto"].as_str().unwrap();
        match resposta(c.de_quem(texto)) {
            r if d["de"] == r.as_str() => certos += 1,
            r if r == "duvida" => {}
            r => errados.push(format!("{r}: {texto}")),
        }
    }
    println!("{certos} de 20 no lugar certo");
    assert!(
        certos >= 16 && errados.is_empty(),
        "{certos} certos, {errados:#?}"
    );
    for a in lista["armadilhas"].as_array().unwrap() {
        let r = resposta(c.de_quem(a["texto"].as_str().unwrap()));
        assert_eq!(a["resposta"], r.as_str(), "{}", a["porque"]);
    }
    for p in lista["perguntas"].as_array().unwrap() {
        let r = match c.escolher(None, p["pergunta"].as_str().unwrap()) {
            Ok(None) => "geral".to_string(),
            Ok(Some(c)) => c,
            Err(_) => "duvida".into(),
        };
        assert_eq!(p["resposta"], r.as_str(), "{}", p["pergunta"]);
    }
}

#[test]
fn so_e_do_cliente_o_que_vem_logo_depois_dele() {
    let nome = palavras("Beatriz Moura");
    for (dele, texto) in [
        (true, "Beatriz Moura, CPF "),
        (true, "Beatriz Moura da Costa, inscrita no CPF sob o nº "),
        (true, "Dados da cliente\nCPF: "),
        (true, "A cliente, CPF "),
        (true, "Rui Lemos, CPF 1; Beatriz Moura, CPF "),
        (false, "Beatriz Moura x Rui Lemos, CPF "),
        (false, "Beatriz Moura e o marido, CPF "),
        (false, "Beatriz Moura\nRéu: Rui Lemos\nCPF: "),
        (false, "Beatriz Moura pediu para mandar a "),
        (false, "CPF "),
        (false, "Beatriz Moura, CPF 1; Rui Lemos, CPF "),
    ] {
        assert_eq!(
            e_do_cliente(texto, texto.len(), &nome, false),
            dele,
            "{texto}"
        );
    }
    let curto = palavras("Silva");
    for (dele, texto) in [
        (true, "Silva, CPF "),
        (true, "Cliente: Silva, CPF "),
        (false, "Rui Silva, CPF "),
        (false, "Silva Souza, CPF "),
    ] {
        assert_eq!(
            e_do_cliente(texto, texto.len(), &curto, false),
            dele,
            "{texto}"
        );
    }
}

#[test]
fn numero_de_dois_clientes_nao_esconde_o_trecho_na_busca() {
    let nota = |c: &str| {
        pagina(
            Some(c),
            Tipo::Nota,
            "Petição",
            "Assina: ana@escritorio.example",
        )
    };
    let c = Clientes::das_paginas(&[nota("Alfa"), nota("Beta")], None);
    let texto = "Dúvidas: ana@escritorio.example";
    assert!(matches!(c.de_quem(texto), DeQuem::Talvez(_)));
    assert!(c.so_fala_de(texto, Some("Alfa")) && c.so_fala_de(texto, None));
    // Só nas páginas de Alfa: pode ser do caso dele, e não aparece para outro.
    let c = Clientes::das_paginas(&[nota("Alfa")], None);
    assert!(c.so_fala_de(texto, Some("Alfa")) && !c.so_fala_de(texto, None));
}
