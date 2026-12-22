//! 63.10 — Número de processo só vai para modelo local.
//!
//! Número de processo no padrão CNJ (`NNNNNNN-DD.AAAA.J.TR.OOOO`, com ou sem pontuação) e
//! com o dígito verificador certo (ISO 7064, módulo 97) identifica uma causa e as partes.
//! Texto com um desses não sai para provedor remoto: [`exigir_local`] recusa, e quem chama
//! usa um modelo nesta máquina ou tira o número antes.

use std::sync::LazyLock;

use regex::Regex;

static CNJ: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(\d{7})-?(\d{2})\.?(\d{4})\.?(\d)\.?(\d{2})\.?(\d{4})\b").unwrap()
});

/// Resto de um número decimal grande (em texto) por 97.
pub(crate) fn mod97(digitos: &str) -> u32 {
    digitos
        .bytes()
        .fold(0u32, |r, b| (r * 10 + u32::from(b - b'0')) % 97)
}

/// O dígito verificador confere? `NNNNNNN AAAA J TR OOOO DD` tem de dar resto 1 por 97.
fn valido(n: &str, dd: &str, a: &str, j: &str, tr: &str, o: &str) -> bool {
    mod97(&format!("{n}{a}{j}{tr}{o}{dd}")) == 1
}

/// Onde estão os números de processo CNJ válidos: `(início, fim)` em bytes.
pub fn processos_cnj(texto: &str) -> Vec<(usize, usize)> {
    CNJ.captures_iter(texto)
        .filter(|c| valido(&c[1], &c[2], &c[3], &c[4], &c[5], &c[6]))
        .map(|c| {
            let m = c.get(0).expect("captura 0 sempre existe");
            (m.start(), m.end())
        })
        .collect()
}

/// O endereço do provedor é desta máquina (`localhost`, `127.*`, `::1`)?
pub fn endereco_local(endereco: &str) -> bool {
    let sem_esquema = endereco.split_once("://").map_or(endereco, |(_, r)| r);
    let autoridade = sem_esquema.split(['/', '?', '#']).next().unwrap_or("");
    let autoridade = autoridade.rsplit_once('@').map_or(autoridade, |(_, h)| h);
    let host = if let Some(r) = autoridade.strip_prefix('[') {
        r.split(']').next().unwrap_or("")
    } else {
        autoridade.split(':').next().unwrap_or("")
    };
    let host = host.to_ascii_lowercase();
    host == "localhost"
        || host.ends_with(".localhost")
        || host == "::1"
        || host == "0.0.0.0"
        || host.strip_prefix("127.").is_some_and(|r| {
            r.split('.').count() == 3 && r.split('.').all(|p| p.parse::<u8>().is_ok())
        })
}

/// Recusa mandar a um provedor remoto um texto com número de processo.
pub fn exigir_local(texto: &str, provedor_local: bool) -> Result<(), String> {
    if provedor_local {
        return Ok(());
    }
    let n = processos_cnj(texto).len();
    if n == 0 {
        return Ok(());
    }
    Err(format!(
        "o texto tem {n} número(s) de processo (padrão CNJ): só vai para um modelo local \
         nesta máquina (63.10)"
    ))
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Monta um número CNJ válido calculando o dígito.
    fn cnj(n: &str, a: &str, j: &str, tr: &str, o: &str) -> String {
        let dd = 98 - mod97(&format!("{n}{a}{j}{tr}{o}00"));
        format!("{n}-{dd:02}.{a}.{j}.{tr}.{o}")
    }

    #[test]
    fn acha_so_numero_com_digito_certo() {
        let bom = cnj("0001234", "2024", "8", "26", "0100");
        let texto = format!("Ver o processo {bom} amanhã.");
        assert_eq!(processos_cnj(&texto).len(), 1, "{bom}");
        let sem_pontos: String = bom.chars().filter(char::is_ascii_digit).collect();
        assert_eq!(processos_cnj(&sem_pontos).len(), 1);
        // Mesmo formato, dígito errado: não é processo.
        let mut errado = bom.clone();
        let i = errado.find('-').unwrap() + 1;
        let d = if &errado[i..i + 2] == "00" {
            "01"
        } else {
            "00"
        };
        errado.replace_range(i..i + 2, d);
        assert!(processos_cnj(&errado).is_empty(), "{errado}");
    }

    #[test]
    fn remoto_recusa_e_local_deixa() {
        let t = format!("resuma {}", cnj("1000001", "2023", "5", "02", "0001"));
        assert!(exigir_local(&t, false).unwrap_err().contains("63.10"));
        assert!(exigir_local(&t, true).is_ok());
        assert!(exigir_local("nada aqui 12345", false).is_ok());
    }

    #[test]
    fn enderecos_locais() {
        for e in [
            "http://localhost:11434/v1",
            "http://0.0.0.0:8000/v1",
            "http://127.0.0.1:8000/v1",
            "http://[::1]:1234/v1",
            "http://ollama.localhost/v1",
        ] {
            assert!(endereco_local(e), "{e}");
        }
        for e in [
            "https://api.openai.com/v1",
            "http://localhost.evil.com/v1",
            "http://127.0.0.1.evil.com/v1",
            "http://192.168.0.5:11434/v1",
            "http://u@evil.com/localhost",
        ] {
            assert!(!endereco_local(e), "{e}");
        }
    }
}
