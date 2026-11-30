//! `docs/ferramentas.md` é gerado do registro: este teste falha quando ele fica velho.
//! `ZYLOS_ATUALIZAR_DOCS=1 cargo test -p zylos-gateway --test referencia_ferramentas` reescreve.

use std::path::PathBuf;

#[test]
fn a_referencia_das_ferramentas_esta_em_dia() {
    let d = tempfile::tempdir().unwrap();
    let pasta = d.path().to_string_lossy().into_owned();
    let amb = move |n: &str| match n {
        "HOME" | "ZYLOS_MEMORIA_DIR" | "ZYLOS_DOCUMENTOS_DIR" | "ZYLOS_SKILLS_DIR" => {
            Some(pasta.clone())
        }
        // `computador.*` só existe com o canal do app desktop; a referência a documenta.
        "ZYLOS_COMPUTADOR_URL" => Some("http://127.0.0.1:9".into()),
        "ZYLOS_COMPUTADOR_TOKEN" => Some("token-so-para-a-referencia".into()),
        _ => None,
    };
    let mut reg = zylos_ferramentas::Registro::padrao_do_ambiente(&amb);
    // `codigo.executar_wsl` só é registrada no Windows; a referência a documenta sempre,
    // para sair igual em qualquer sistema.
    if reg.perfil("codigo.executar_wsl").is_none() {
        reg.registrar(zylos_ferramentas::codigo::Executar::wsl(
            zylos_ferramentas::codigo::OpcoesCodigo::default(),
        ))
        .unwrap();
    }
    let gerado = zylos_ferramentas::referencia_markdown(&reg);
    let arq = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/ferramentas.md");
    if std::env::var("ZYLOS_ATUALIZAR_DOCS").as_deref() == Ok("1") {
        std::fs::write(&arq, &gerado).unwrap();
        return;
    }
    let atual = std::fs::read_to_string(&arq).unwrap_or_default();
    assert!(
        atual.replace("\r\n", "\n") == gerado,
        "docs/ferramentas.md está velho; rode com ZYLOS_ATUALIZAR_DOCS=1 para reescrever"
    );
}

/// F14.2: o que muda algo fora da máquina manda os argumentos para fora e passa pelo egress.
/// Uma ferramenta só sai desta regra estando em `NAO_ENVIA`, com o motivo.
#[test]
fn catalogo_de_envio_para_fora() {
    use zylos_ferramentas::Efeito;
    const NAO_ENVIA: &[(&str, &str)] = &[];
    let d = tempfile::tempdir().unwrap();
    let pasta = d.path().to_string_lossy().into_owned();
    let amb = move |n: &str| match n {
        "HOME" | "ZYLOS_MEMORIA_DIR" | "ZYLOS_DOCUMENTOS_DIR" | "ZYLOS_SKILLS_DIR" => {
            Some(pasta.clone())
        }
        _ => None,
    };
    let reg = zylos_ferramentas::Registro::padrao_do_ambiente(&amb);
    let mut erradas = Vec::new();
    let mut n = 0;
    for nome in reg.nomes() {
        let p = reg.perfil(nome).unwrap();
        n += 1;
        if std::env::var("ZYLOS_LISTAR").is_ok() {
            println!("{:?}\t{}\t{}", p.efeito, p.envia_para_fora, p.nome);
        }
        let externo = matches!(
            p.efeito,
            Efeito::Rede | Efeito::EscritaExterna | Efeito::Irreversivel
        );
        let excecao = NAO_ENVIA.iter().any(|(x, _)| *x == p.nome);
        if externo && !p.envia_para_fora && !excecao {
            erradas.push(p.nome.clone());
        }
    }
    assert!(n >= 40, "só {n} ferramentas no registro padrão");
    assert!(erradas.is_empty(), "sem envia_para_fora: {erradas:?}");
}
