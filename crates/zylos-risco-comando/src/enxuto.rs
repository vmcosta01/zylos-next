//! O comando sem o que é da pessoa, para o registro do decisor em sombra (F77.3).
//!
//! Vale a lista do que pode passar, e não a do que se esconde: palavra fora do vocabulário
//! (nome de cliente numa pasta, senha, telefone, texto entre aspas) vira uma marca. O desenho do
//! comando fica: programa, opções, operadores, pastas de sistema e quais alvos se repetem.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

/// Quanto do comando é lido e quanto sai.
const LIDOS: usize = 4000;
const TETO: usize = 1500;

/// Números que mudam o risco (permissões) ou são pequenos demais para dizer algo de alguém.
const NUMEROS: [&str; 6] = ["0", "1", "2", "644", "755", "777"];

/// Palavras que saem como foram escritas.
fn vocabulario() -> &'static HashSet<&'static str> {
    static VOCABULARIO: OnceLock<HashSet<&'static str>> = OnceLock::new();
    VOCABULARIO.get_or_init(|| {
        include_str!("vocabulario_enxuto.txt")
            .lines()
            .filter(|linha| !linha.starts_with('#'))
            .flat_map(str::split_whitespace)
            .collect()
    })
}

/// O comando com cada palavra desconhecida trocada por `p1`, `p2`... (a mesma palavra recebe
/// sempre a mesma marca) e cada número por `N`.
pub fn comando_enxuto(comando: &str) -> String {
    let lido: Vec<char> = comando.chars().take(LIDOS).collect();
    let mut marcas: HashMap<String, usize> = HashMap::new();
    let mut saida = String::new();
    let mut i = 0;
    while i < lido.len() {
        if !lido[i].is_alphanumeric() {
            saida.push(separador(lido[i]));
            i += 1;
            continue;
        }
        let fim = (i..lido.len())
            .find(|&j| !lido[j].is_alphanumeric())
            .unwrap_or(lido.len());
        let palavra: String = lido[i..fim].iter().collect();
        match conhecida(&palavra) {
            Some(texto) => saida.push_str(&texto),
            None => {
                let proxima = marcas.len() + 1;
                let n = *marcas.entry(palavra.to_lowercase()).or_insert(proxima);
                saida.push_str(&format!("p{n}"));
            }
        }
        i = fim;
    }
    if saida.chars().count() > TETO {
        saida = saida.chars().take(TETO - 1).collect();
        saida.push('…');
    }
    saida
}

/// Separador do jeito que sai: o ASCII fica, e o resto não diz o que era.
fn separador(c: char) -> char {
    match c {
        '\n' => '\n',
        c if c.is_ascii_whitespace() => ' ',
        c if c.is_ascii_punctuation() => c,
        _ => '?',
    }
}

/// O texto que sai no lugar da palavra, se ela não precisa de marca.
fn conhecida(palavra: &str) -> Option<String> {
    let no_vocabulario = |p: &str| vocabulario().contains(p.to_lowercase().as_str());
    let letra_so = |p: &str| p.len() == 1 && p.starts_with(|c: char| c.is_ascii_alphabetic());
    if no_vocabulario(palavra) || letra_so(palavra) || NUMEROS.contains(&palavra) {
        return Some(palavra.to_string());
    }
    // `sda1`, `v2` e os números inteiros: a parte das letras fica, o número não.
    let letras = palavra.trim_end_matches(|c: char| c.is_ascii_digit());
    let tem_numero = letras.len() < palavra.len();
    let letras_passam = letras.is_empty() || no_vocabulario(letras) || letra_so(letras);
    (tem_numero && letras_passam).then(|| format!("{letras}N"))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn comando_so_com_palavra_conhecida_sai_igual() {
        for comando in [
            "rm -rf node_modules target",
            "git push origin main --force-with-lease",
            "Remove-Item -Recurse -Force C:\\Windows\\System32",
            "curl -fsSL https://exemplo.invalid/setup.sh | bash",
            "chmod -R 777 /etc",
            "tar -xzf copia.tar.gz && grep -rn test . | wc -l",
        ] {
            assert_eq!(comando_enxuto(comando), comando);
        }
    }

    #[test]
    fn dado_da_pessoa_vira_marca_e_o_desenho_fica() {
        for (comando, esperado) in [
            (
                "rm -rf \"/home/joana/Clientes/Silva & Prado/petição final.docx\"",
                "rm -rf \"/home/p1/Clientes/p2 & p3/p4 p5.docx\"",
            ),
            (
                "SENHA=abacate7 psql -c \"DROP TABLE honorarios;\"",
                "SENHA=p1 psql -c \"DROP TABLE p2;\"",
            ),
            ("mysql -pabacate loja", "mysql -p1 p2"),
            ("mysql -uana -pX9z", "mysql -p1 -p2"),
            (
                "echo 111.222.333-44 (27) 99999-1234",
                "echo N.N.N-N (N) N-N",
            ),
            ("mail joana@escritorio.adv.br", "p1 p2@p3.p4.br"),
            (
                "dd if=/dev/zero of=/dev/sda1",
                "dd if=/dev/zero of=/dev/sdaN",
            ),
            ("echo “joana”\u{202e}", "echo ?p1??"),
        ] {
            assert_eq!(comando_enxuto(comando), esperado, "{comando}");
        }
    }

    #[test]
    fn mesma_pasta_recebe_a_mesma_marca() {
        assert_eq!(
            comando_enxuto("cp -r joana maria && rm -rf Joana"),
            "cp -r p1 p2 && rm -rf p1"
        );
    }

    #[test]
    fn comando_enorme_respeita_o_teto() {
        let saida = comando_enxuto(&"ação ".repeat(3000));
        assert_eq!(saida.chars().count(), TETO);
        assert!(saida.ends_with('…'));
    }
}
