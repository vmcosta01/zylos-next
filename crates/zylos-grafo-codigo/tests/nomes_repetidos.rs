//! F92.5: quem usa cada método quando o nome se repete. Os 20 casos de `nomes_repetidos/` foram
//! escritos antes do código: o comentário de cada um diz de quem é o método chamado, ou
//! `possivel`, quando a leitura do texto não garante.

use std::path::PathBuf;

use zylos_grafo_codigo::{Confianca, GrafoCodigo, OpcoesGrafo};

const NOMES: [&str; 3] = ["abrir", "trancar", "trocar"];

#[test]
fn o_tipo_de_quem_recebe_a_chamada_separa_nomes_iguais() {
    let pasta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/nomes_repetidos");
    let casos = std::fs::read_to_string(pasta.join("src/casos.rs")).unwrap();
    let esperados: Vec<&str> = casos
        .lines()
        .filter_map(|l| l.trim().strip_prefix("// ESPERADO: ")?.split(' ').next())
        .collect();
    assert_eq!(esperados.len(), 20);

    let g = GrafoCodigo::construir(&pasta, &OpcoesGrafo::default()).unwrap();
    let mut certos = 0;
    for (i, esperado) in esperados.iter().enumerate() {
        let nome = format!("caso_{:02}", i + 1);
        let de = g.simbolos.iter().find(|s| s.nome == nome).unwrap().id;
        let chamadas: Vec<_> = g
            .arestas
            .iter()
            .filter(|a| a.de == de && NOMES.contains(&a.nome_alvo.as_str()))
            .collect();
        assert_eq!(chamadas.len(), 1, "{nome}: {chamadas:?}");
        let donos: Vec<&str> = chamadas[0]
            .para
            .iter()
            .filter_map(|&p| g.simbolos[p].dono.as_deref())
            .collect();
        let achado = match chamadas[0].confianca {
            Confianca::Baixa => "possivel",
            _ => donos[0],
        };
        // Palpite dado como certo é o erro que não pode acontecer nunca.
        assert!(
            achado == "possivel" || achado == *esperado,
            "{nome}: deu {achado} como certo, e era {esperado}"
        );
        if achado == *esperado {
            certos += 1;
        } else {
            eprintln!("[nomes] {nome}: {achado} em vez de {esperado}, {donos:?}");
        }
    }
    eprintln!("[nomes] {certos} de 20");
    assert!(certos >= 18, "{certos} de 20");
}
