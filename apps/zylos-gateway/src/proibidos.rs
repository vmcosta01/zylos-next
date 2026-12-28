//! F45.7: confere a saída de uma etapa contra a lista de termos proibidos da pessoa.
//!
//! A lista fica em `proibidos.txt` na pasta de dados, um termo por linha, em claro ou como
//! `sha256:...`. Sem arquivo, nada muda. Arquivo que existe mas não pode ser lido faz a etapa
//! falhar: não se passa adiante sem conferir.

use std::path::Path;

/// Lê a lista de termos proibidos e confere cada texto.
///
/// `saidas` são (nome do lugar, texto). Com achado, devolve `Err` com mensagem para a pessoa
/// que diz o lugar e os números das linhas, e nunca o termo.
pub(crate) fn conferir_saidas(lista: &Path, saidas: &[(&str, &str)]) -> Result<(), String> {
    let texto = match std::fs::read_to_string(lista) {
        Ok(texto) => texto,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => {
            return Err(format!(
                "não consegui ler a lista de termos proibidos ({}): {e}",
                lista.display()
            ))
        }
    };
    let lista = zylos_documentos::proibidos::Lista::ler(&texto);
    let mut mensagens = Vec::new();
    for (lugar, texto) in saidas {
        let achados = lista.conferir(texto);
        if achados.is_empty() {
            continue;
        }
        let linhas: Vec<String> = achados.iter().map(|a| a.linha.to_string()).collect();
        mensagens.push(format!(
            "termo proibido em {lugar}, linha(s) {}",
            linhas.join(", ")
        ));
    }
    if mensagens.is_empty() {
        Ok(())
    } else {
        Err(mensagens.join("; "))
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn pasta_temporaria(nome: &str) -> PathBuf {
        let pasta =
            std::env::temp_dir().join(format!("zylos-proibidos-{nome}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&pasta);
        fs::create_dir_all(&pasta).unwrap();
        pasta
    }

    #[test]
    fn sem_arquivo_passa() {
        let pasta = pasta_temporaria("sem-arquivo");
        let lista = pasta.join("proibidos.txt");
        assert_eq!(
            conferir_saidas(&lista, &[("resposta", "texto qualquer")]),
            Ok(())
        );
        fs::remove_dir_all(&pasta).unwrap();
    }

    #[test]
    fn termo_em_claro_barra_e_mensagem_tem_linha_sem_o_termo() {
        let pasta = pasta_temporaria("claro");
        let lista = pasta.join("proibidos.txt");
        fs::write(&lista, "segredo\n").unwrap();
        let erro =
            conferir_saidas(&lista, &[("resposta", "linha um\nsegredo aqui\n")]).unwrap_err();
        assert!(erro.contains("resposta"), "mensagem: {erro}");
        assert!(erro.contains("2"), "mensagem: {erro}");
        assert!(!erro.contains("segredo"), "mensagem: {erro}");
        fs::remove_dir_all(&pasta).unwrap();
    }

    #[test]
    fn lista_com_impressao_barra() {
        let pasta = pasta_temporaria("impressao");
        let lista = pasta.join("proibidos.txt");
        let impressao = zylos_documentos::proibidos::impressao("palavra secreta");
        fs::write(&lista, format!("{impressao}\n")).unwrap();
        let erro = conferir_saidas(&lista, &[("resposta", "a palavra secreta vazou")]).unwrap_err();
        assert!(erro.contains("resposta"), "mensagem: {erro}");
        assert!(erro.contains("1"), "mensagem: {erro}");
        assert!(!erro.contains("palavra secreta"), "mensagem: {erro}");
        fs::remove_dir_all(&pasta).unwrap();
    }
}
