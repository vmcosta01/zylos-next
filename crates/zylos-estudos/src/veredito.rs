use crate::{CoberturaDaParte, Mapa, Palavra, Rastro, Trecho};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// Quanto de cada parte citada precisa ter sido lido para o estudo se chamar "analisado".
pub const MINIMO_LIDO_PCT: u64 = 80;

/// O trecho citado existe, é o daquela linha e foi mesmo entregue na leitura.
pub fn conferir_trecho(
    raiz: &Path,
    mapa: &Mapa,
    rastro: &Rastro,
    t: &Trecho,
) -> Result<(), String> {
    let entrada = mapa
        .arquivos
        .iter()
        .find(|a| a.caminho == t.arquivo)
        .ok_or_else(|| format!("{}:{}: arquivo fora do mapa", t.arquivo, t.linha))?;
    if !entrada.legivel {
        return Err(format!(
            "{}:{}: arquivo que não dá para ler",
            t.arquivo, t.linha
        ));
    }
    let conteudo = fs::read_to_string(raiz.join(&entrada.caminho))
        .map_err(|e| format!("{}:{}: não consegui ler: {}", t.arquivo, t.linha, e))?;
    // Com a quebra junto, para a conta de bytes valer também em arquivo com \r\n.
    let linhas: Vec<&str> = conteudo.split_inclusive('\n').collect();
    if t.linha == 0 || t.linha > linhas.len() {
        return Err(format!("{}:{}: a linha não existe", t.arquivo, t.linha));
    }
    let linha = linhas[t.linha - 1].trim_end_matches(['\r', '\n']);
    let de = linhas[..t.linha - 1].iter().map(|l| l.len()).sum::<usize>() as u64;
    let ate = de + linha.len() as u64;
    if !rastro.leu(&t.arquivo, de, ate) {
        return Err(format!(
            "{}:{}: a linha não foi lida por inteiro",
            t.arquivo, t.linha
        ));
    }
    if t.texto.trim().is_empty() {
        return Err(format!("{}:{}: texto vazio", t.arquivo, t.linha));
    }
    if !linha.contains(t.texto.trim()) {
        return Err(format!(
            "{}:{}: o texto não aparece na linha",
            t.arquivo, t.linha
        ));
    }
    Ok(())
}

/// "Analisado" só com cada parte citada lida em [`MINIMO_LIDO_PCT`] e um arquivo inteiro de toda parte.
pub fn palavra(cobertura: &[CoberturaDaParte], partes_citadas: &BTreeSet<String>) -> Palavra {
    if partes_citadas.is_empty() {
        return Palavra::Triagem;
    }
    for citada in partes_citadas {
        let alguma = cobertura.iter().find(|c| &c.parte == citada);
        match alguma {
            Some(c)
                if c.bytes_lidos.saturating_mul(100) >= c.bytes.saturating_mul(MINIMO_LIDO_PCT) => {
            }
            _ => return Palavra::Triagem,
        }
    }
    for c in cobertura {
        if c.arquivos_inteiros == 0 {
            return Palavra::Triagem;
        }
    }
    Palavra::Analisado
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::{ArquivoDeCodigo, Mapa};
    use std::collections::BTreeSet;
    use tempfile::TempDir;

    fn mapa_com(arquivos: Vec<ArquivoDeCodigo>) -> Mapa {
        Mapa {
            arquivos,
            sha256: String::new(),
        }
    }

    fn arquivo(caminho: &str, parte: &str, bytes: u64, legivel: bool) -> ArquivoDeCodigo {
        ArquivoDeCodigo {
            caminho: caminho.to_string(),
            bytes,
            parte: parte.to_string(),
            legivel,
        }
    }

    fn cobertura_de(parte: &str, bytes: u64, lidos: u64, inteiros: usize) -> CoberturaDaParte {
        CoberturaDaParte {
            parte: parte.to_string(),
            arquivos: 1,
            arquivos_inteiros: inteiros,
            bytes,
            bytes_lidos: lidos,
        }
    }

    #[test]
    fn setenta_e_nove_por_cento_da_triagem() {
        let cob = vec![cobertura_de("alfa", 100, 79, 1)];
        let citadas: BTreeSet<String> = ["alfa".to_string()].into_iter().collect();
        assert_eq!(palavra(&cob, &citadas), Palavra::Triagem);
    }

    #[test]
    fn oitenta_por_cento_da_analisado() {
        let cob = vec![cobertura_de("alfa", 100, 80, 1)];
        let citadas: BTreeSet<String> = ["alfa".to_string()].into_iter().collect();
        assert_eq!(palavra(&cob, &citadas), Palavra::Analisado);
    }

    #[test]
    fn parte_esquecida_da_triagem() {
        let cob = vec![
            cobertura_de("alfa", 100, 100, 1),
            cobertura_de("beta", 100, 100, 0),
        ];
        let citadas: BTreeSet<String> = ["alfa".to_string()].into_iter().collect();
        assert_eq!(palavra(&cob, &citadas), Palavra::Triagem);
    }

    #[test]
    fn trecho_de_linha_nao_lida_e_recusado() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("a.rs"), "fn a() {}\nfn b() {}\n").unwrap();
        let mapa = mapa_com(vec![arquivo("a.rs", "(raiz)", 22, true)]);
        let mut rastro = Rastro::default();
        rastro.anotar("a.rs", 0, 11);
        let trecho = Trecho {
            arquivo: "a.rs".to_string(),
            linha: 2,
            texto: "fn b() {}".to_string(),
        };
        let erro = conferir_trecho(dir.path(), &mapa, &rastro, &trecho).unwrap_err();
        assert!(erro.contains("a.rs:2"));
        assert!(erro.contains("não foi lida"));
    }

    #[test]
    fn trecho_valido_e_aceito() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("a.rs"), "fn a() {}\r\nfn b() {}\r\n").unwrap();
        let mapa = mapa_com(vec![arquivo("a.rs", "(raiz)", 22, true)]);
        let mut rastro = Rastro::default();
        rastro.anotar("a.rs", 11, 20);
        let trecho = Trecho {
            arquivo: "a.rs".to_string(),
            linha: 2,
            texto: "  fn b() {}  ".to_string(),
        };
        assert!(conferir_trecho(dir.path(), &mapa, &rastro, &trecho).is_ok());
    }

    #[test]
    fn trecho_fora_do_mapa_e_recusado() {
        let dir = TempDir::new().unwrap();
        let mapa = mapa_com(vec![]);
        let rastro = Rastro::default();
        let trecho = Trecho {
            arquivo: "x.rs".to_string(),
            linha: 1,
            texto: "fn x() {}".to_string(),
        };
        let erro = conferir_trecho(dir.path(), &mapa, &rastro, &trecho).unwrap_err();
        assert!(erro.contains("x.rs:1"));
        assert!(erro.contains("fora do mapa"));
    }
}
