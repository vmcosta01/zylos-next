//! Aceite da F85.10: um projeto pequeno em cada linguagem nova, indexado com as chamadas certas,
//! e o caminho entre duas funções achado. Projetos inventados, em `projetos/mod.rs`.

mod projetos;

use zylos_grafo_codigo::caminho::caminho;
use zylos_grafo_codigo::{GrafoCodigo, OpcoesGrafo, TipoAresta, TipoSimbolo};

/// O grafo do projeto, gravado numa pasta que some no fim.
fn grafo(projeto: &[(&str, &str)]) -> GrafoCodigo {
    let raiz = tempfile::tempdir().unwrap();
    for (arquivo, texto) in projeto {
        std::fs::write(raiz.path().join(arquivo), texto).unwrap();
    }
    GrafoCodigo::construir(raiz.path(), &OpcoesGrafo::default()).unwrap()
}

fn nome(g: &GrafoCodigo, id: usize) -> String {
    let s = &g.simbolos[id];
    match &s.dono {
        Some(d) => format!("{d}::{}", s.nome),
        None => s.nome.clone(),
    }
}

/// `de -> para` de cada ligação do tipo com um alvo só, em ordem.
fn ligacoes(g: &GrafoCodigo, tipo: TipoAresta) -> Vec<String> {
    let mut v: Vec<String> = g
        .arestas
        .iter()
        .filter(|a| a.tipo == tipo)
        .filter_map(|a| match a.para[..] {
            [p] => Some(format!("{} -> {}", nome(g, a.de), nome(g, p))),
            _ => None,
        })
        .collect();
    v.sort();
    v.dedup();
    v
}

/// Tipos do projeto, sem os módulos.
fn tipos(g: &GrafoCodigo, tipo: TipoSimbolo) -> Vec<String> {
    let mut v: Vec<String> = g
        .simbolos
        .iter()
        .filter(|s| s.tipo == tipo)
        .map(|s| nome(g, s.id))
        .collect();
    v.sort();
    v
}

/// Os nomes por onde o caminho passa.
fn passos(g: &GrafoCodigo, de: &str, ate: &str) -> Vec<String> {
    let ids = |n: &str| g.buscar(n).iter().map(|s| s.id).collect::<Vec<_>>();
    let c = caminho(g, &ids(de), &ids(ate)).expect("sem caminho");
    let mut v = vec![nome(g, c[0].de)];
    v.extend(c.iter().map(|p| nome(g, p.para)));
    v
}

#[test]
fn java() {
    let g = grafo(projetos::JAVA);
    assert_eq!(
        ligacoes(&g, TipoAresta::Chama),
        [
            "Conta::anotar -> Moeda::sigla",
            "Conta::depositar -> Base::conferir",
            "Conta::depositar -> Conta::anotar",
            "Conta::depositar -> Juros::aplicar",
            "Juros::aplicar -> Juros::arredondar",
            "Principal::main -> Conta::depositar",
        ]
    );
    assert_eq!(
        ligacoes(&g, TipoAresta::Implementa),
        ["Conta -> Base", "Conta -> Registro"]
    );
    assert_eq!(
        ligacoes(&g, TipoAresta::UsaTipo),
        ["Principal::main -> Conta"]
    );
    assert_eq!(tipos(&g, TipoSimbolo::Enum), ["Moeda"]);
    assert_eq!(tipos(&g, TipoSimbolo::Interface), ["Registro"]);
    assert!(tipos(&g, TipoSimbolo::Metodo).contains(&"Resumo::dobro".to_string()));
    assert_eq!(
        passos(&g, "main", "arredondar"),
        [
            "Principal::main",
            "Conta::depositar",
            "Juros::aplicar",
            "Juros::arredondar"
        ]
    );
}

#[test]
fn csharp() {
    let g = grafo(projetos::CSHARP);
    assert_eq!(
        ligacoes(&g, TipoAresta::Chama),
        [
            "Conta::Conta -> Conta::Anotar",
            "Conta::Depositar -> Base::Conferir",
            "Conta::Depositar -> Juros::Aplicar",
            "Conta::Depositar -> Local",
            "Conta::Saldo -> Juros::Aplicar",
            "Juros::Aplicar -> Juros::Arredondar",
            "Principal::Main -> Conta::Depositar",
        ]
    );
    assert_eq!(
        ligacoes(&g, TipoAresta::Implementa),
        ["Conta -> Base", "Conta -> IRegistro"]
    );
    assert_eq!(
        ligacoes(&g, TipoAresta::UsaTipo),
        ["Principal::Main -> Conta"]
    );
    assert_eq!(tipos(&g, TipoSimbolo::Struct), ["Valor"]);
    assert_eq!(tipos(&g, TipoSimbolo::Funcao), ["Local"]);
    assert_eq!(
        passos(&g, "Main", "Arredondar"),
        [
            "Principal::Main",
            "Conta::Depositar",
            "Juros::Aplicar",
            "Juros::Arredondar"
        ]
    );
}

#[test]
fn kotlin() {
    let g = grafo(projetos::KOTLIN);
    assert_eq!(
        ligacoes(&g, TipoAresta::Chama),
        [
            "Conta::depositar -> Base::conferir",
            "Conta::depositar -> Conta::anotar",
            "Conta::depositar -> Juros::aplicar",
            "Conta::dobrar -> Conta::depositar",
            "Juros::aplicar -> Juros::arredondar",
            "main -> Conta::depositar",
            "main -> Conta::dobrar",
            "main -> Conta::nova",
        ]
    );
    assert_eq!(
        ligacoes(&g, TipoAresta::Implementa),
        ["Conta -> Base", "Conta -> Registro"]
    );
    assert_eq!(ligacoes(&g, TipoAresta::UsaTipo), ["Conta::nova -> Conta"]);
    assert_eq!(tipos(&g, TipoSimbolo::Enum), ["Moeda"]);
    assert_eq!(tipos(&g, TipoSimbolo::Tipo), ["Centavos"]);
    assert_eq!(
        passos(&g, "main", "arredondar"),
        [
            "main",
            "Conta::depositar",
            "Juros::aplicar",
            "Juros::arredondar"
        ]
    );
}

#[test]
fn php() {
    let g = grafo(projetos::PHP);
    assert_eq!(
        ligacoes(&g, TipoAresta::Chama),
        [
            "Conta::anotar -> formatar",
            "Conta::depositar -> Conferencia::conferir",
            "Conta::depositar -> Conta::anotar",
            "Conta::depositar -> Juros::aplicar",
            "Juros::aplicar -> Juros::arredondar",
            "principal -> Conta::depositar",
            "principal -> formatar",
        ]
    );
    assert_eq!(
        ligacoes(&g, TipoAresta::Implementa),
        ["Conta -> Base", "Conta -> Conferencia", "Conta -> Registro"]
    );
    assert_eq!(ligacoes(&g, TipoAresta::UsaTipo), ["principal -> Conta"]);
    assert_eq!(tipos(&g, TipoSimbolo::Trait), ["Conferencia"]);
    assert_eq!(tipos(&g, TipoSimbolo::Enum), ["Moeda"]);
    assert_eq!(
        passos(&g, "principal", "arredondar"),
        [
            "principal",
            "Conta::depositar",
            "Juros::aplicar",
            "Juros::arredondar"
        ]
    );
}

#[test]
fn sem_caminho_e_o_mais_curto() {
    let g = grafo(projetos::JAVA);
    let ids = |n: &str| g.buscar(n).iter().map(|s| s.id).collect::<Vec<_>>();
    // A ligação tem direção: `arredondar` não chega em `main`.
    assert!(caminho(&g, &ids("arredondar"), &ids("main")).is_none());
    let c = caminho(&g, &ids("depositar"), &ids("aplicar")).unwrap();
    assert_eq!(c.len(), 1);
    assert_eq!((c[0].arquivo.as_str(), c[0].linha), ("Conta.java", 41));
}
