//! F16.2: toda rota recebe a [`Identidade`](zylos_gateway::identidade::Identidade).
//!
//! Lê o código dos módulos do gateway, acha cada handler montado com `.route(...)` e confere
//! se ele pede a identidade. O que ainda não pede fica em `tests/rotas_sem_identidade.txt`,
//! com o motivo: rota nova sem identidade, ou rota da lista que passou a pedir, falham aqui.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// O texto entre o `(` em `ini` e o `)` que fecha (sem os dois).
fn ate_fechar(s: &str, ini: usize) -> Option<&str> {
    let mut nivel = 0i32;
    for (i, c) in s[ini..].char_indices() {
        match c {
            '(' => nivel += 1,
            ')' => {
                nivel -= 1;
                if nivel == 0 {
                    return Some(&s[ini + 1..ini + i]);
                }
            }
            _ => {}
        }
    }
    None
}

fn sem_testes(s: &str) -> &str {
    match s.find("#[cfg(test)]") {
        Some(i) => &s[..i],
        None => s,
    }
}

/// Nomes dos handlers citados dentro das chamadas `.route(...)`.
fn handlers(codigo: &str) -> BTreeSet<String> {
    let mut v = BTreeSet::new();
    let mut resto = codigo;
    while let Some(i) = resto.find(".route(") {
        let ini = i + ".route".len();
        let Some(dentro) = ate_fechar(resto, ini) else {
            break;
        };
        for metodo in ["get(", "post(", "put(", "patch(", "delete("] {
            let mut d = dentro;
            while let Some(j) = d.find(metodo) {
                let antes = d[..j].chars().last();
                let depois = &d[j + metodo.len()..];
                d = depois;
                if antes.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                    continue;
                }
                let nome: String = depois
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == ':')
                    .collect();
                if !nome.is_empty() && depois[nome.len()..].starts_with(')') {
                    let ultimo = nome.rsplit("::").next().unwrap_or(&nome).to_string();
                    v.insert(ultimo);
                }
            }
        }
        resto = &resto[ini + dentro.len()..];
    }
    v
}

/// Os parâmetros de `fn nome(...)` no código, se houver.
fn parametros<'a>(codigo: &'a str, nome: &str) -> Option<&'a str> {
    let alvo = format!("fn {nome}");
    let mut resto = codigo;
    let mut base = 0;
    while let Some(i) = resto.find(&alvo) {
        let depois = &resto[i + alvo.len()..];
        let abre = depois.find(['(', '<'])?;
        let nome_certo = depois[..abre].trim().is_empty();
        if nome_certo {
            let ini = base + i + alvo.len() + depois.find('(')?;
            return ate_fechar(codigo, ini);
        }
        base += i + alvo.len();
        resto = &resto[i + alvo.len()..];
    }
    None
}

#[test]
fn toda_rota_pede_a_identidade_ou_esta_na_lista() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut fontes: BTreeMap<String, String> = BTreeMap::new();
    for e in std::fs::read_dir(raiz.join("src")).unwrap().flatten() {
        let p = e.path();
        if p.extension().is_some_and(|x| x == "rs") {
            let nome = p.file_stem().unwrap().to_string_lossy().into_owned();
            let codigo = std::fs::read_to_string(&p).unwrap();
            fontes.insert(nome, sem_testes(&codigo).to_string());
        }
    }

    let mut sem: BTreeSet<String> = BTreeSet::new();
    let mut com = 0usize;
    for (arquivo, codigo) in &fontes {
        for h in handlers(codigo) {
            // O handler costuma estar no mesmo arquivo; se não, em algum outro.
            let params =
                parametros(codigo, &h).or_else(|| fontes.values().find_map(|c| parametros(c, &h)));
            match params {
                Some(p) if p.contains("Identidade") => com += 1,
                _ => {
                    sem.insert(format!("{arquivo}::{h}"));
                }
            }
        }
    }

    let lista_txt = std::fs::read_to_string(raiz.join("tests/rotas_sem_identidade.txt")).unwrap();
    let lista: BTreeSet<String> = lista_txt
        .lines()
        .map(|l| l.split('#').next().unwrap_or("").trim())
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect();

    let novas: Vec<_> = sem.difference(&lista).collect();
    let velhas: Vec<_> = lista.difference(&sem).collect();
    assert!(
        novas.is_empty(),
        "rotas sem `quem: Identidade` fora da lista (peça a identidade ou ponha em \
         tests/rotas_sem_identidade.txt com o motivo): {novas:#?}"
    );
    assert!(
        velhas.is_empty(),
        "estas já pedem a identidade (ou sumiram): tire de tests/rotas_sem_identidade.txt: \
         {velhas:#?}"
    );
    assert!(
        com >= 40,
        "só {com} handlers com identidade: o leitor de código quebrou?"
    );
}

#[test]
fn o_leitor_acha_handlers_e_parametros() {
    let codigo = r#"
        Router::new()
            .route("/a/:id", get(ler).post(modulo::gravar))
            .route(
                "/b",
                patch(mudar).delete(apagar),
            )
            .with_state(x);
        async fn ler(State(s): State<X>, quem: Identidade, Path(id): Path<String>) -> R {}
        async fn mudar(State(s): State<X>) -> R { s.get(id) }
    "#;
    let h = handlers(codigo);
    assert_eq!(
        h.into_iter().collect::<Vec<_>>(),
        vec!["apagar", "gravar", "ler", "mudar"]
    );
    assert!(parametros(codigo, "ler").unwrap().contains("Identidade"));
    assert!(!parametros(codigo, "mudar").unwrap().contains("Identidade"));
    assert!(parametros(codigo, "le").is_none());
}
