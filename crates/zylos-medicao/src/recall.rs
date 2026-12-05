fn eh_palavra(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

pub fn contem_palavra(texto: &str, termo: &str) -> bool {
    if termo.contains("::") || termo.contains('.') {
        for pos in texto.match_indices(termo).map(|(i, _)| i) {
            let antes_ok = pos == 0 || !eh_palavra(texto[..pos].chars().next_back().unwrap_or(' '));
            let fim = pos + termo.len();
            let depois_ok =
                fim >= texto.len() || !eh_palavra(texto[fim..].chars().next().unwrap_or(' '));
            if antes_ok && depois_ok {
                return true;
            }
        }
        return false;
    }

    for (i, _) in texto.match_indices(termo) {
        let antes_ok = i == 0 || !eh_palavra(texto[..i].chars().next_back().unwrap_or(' '));
        let fim = i + termo.len();
        let depois_ok =
            fim >= texto.len() || !eh_palavra(texto[fim..].chars().next().unwrap_or(' '));
        if antes_ok && depois_ok {
            return true;
        }
    }
    false
}

pub fn recall(resposta: &str, esperados: &[String]) -> (usize, usize) {
    let achados = esperados
        .iter()
        .filter(|t| contem_palavra(resposta, t))
        .count();
    (achados, esperados.len())
}

pub fn taxa(achados: usize, total: usize) -> f64 {
    if total == 0 {
        return 1.0;
    }
    achados as f64 / total as f64
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn fronteira_de_palavra() {
        assert!(!contem_palavra("login", "log"));
        assert!(!contem_palavra("log_in", "log"));
        assert!(!contem_palavra("dialog", "log"));
        assert!(contem_palavra("log.", "log"));
        assert!(contem_palavra("(log)", "log"));
        assert!(contem_palavra("Grafo::abrir()", "Grafo::abrir"));
        assert!(!contem_palavra("xGrafo::abrir", "Grafo::abrir"));
        assert!(contem_palavra("veja mod.rs aqui", "mod.rs"));
        // termo composto no fim da frase
        assert!(contem_palavra("use Grafo::abrir", "Grafo::abrir"));
    }

    #[test]
    fn calcula_recall() {
        let esp = vec!["log".to_string(), "erro".to_string()];
        assert_eq!(recall("o log falhou", &esp), (1, 2));
    }
}
