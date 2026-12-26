//! Ligações `[[nome#seção|rótulo]]`, na forma do Obsidian.

use std::ops::Range;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ligacao {
    pub alvo: String,
    /// Onde o alvo está no corpo, sem os espaços em volta.
    pub alvo_em: Range<usize>,
    pub secao: Option<String>,
    pub rotulo: Option<String>,
    /// `![[anexo]]`.
    pub embutida: bool,
}

/// As ligações do corpo, na ordem. O que está em bloco de código ou entre crases não conta,
/// nem `[[#seção]]`, que aponta para a própria página.
pub fn achar(corpo: &str) -> Vec<Ligacao> {
    let mut achadas = Vec::new();
    let mut cerca: Option<&str> = None;
    let mut inicio = 0;
    for linha in corpo.split_inclusive('\n') {
        match (cerca, marca_de_cerca(linha)) {
            (None, Some(marca)) => cerca = Some(marca),
            (None, None) => achar_na_linha(linha, inicio, &mut achadas),
            // Fecha com o mesmo caractere, em quantidade igual ou maior, e nada depois.
            (Some(aberta), Some(marca)) if marca.starts_with(aberta) && linha.trim() == marca => {
                cerca = None;
            }
            (Some(_), _) => {}
        }
        inicio += linha.len();
    }
    achadas
}

/// Troca só o alvo das ligações para as quais `novo` devolve `Some`.
pub fn trocar(corpo: &str, novo: impl Fn(&Ligacao) -> Option<String>) -> String {
    let mut saida = String::with_capacity(corpo.len());
    let mut copiado = 0;
    for ligacao in achar(corpo) {
        if let Some(alvo) = novo(&ligacao) {
            saida.push_str(&corpo[copiado..ligacao.alvo_em.start]);
            saida.push_str(&alvo);
            copiado = ligacao.alvo_em.end;
        }
    }
    saida.push_str(&corpo[copiado..]);
    saida
}

/// As crases ou tis que abrem ou fecham um bloco de código nesta linha.
fn marca_de_cerca(linha: &str) -> Option<&str> {
    let texto = linha.trim_start_matches(' ');
    if linha.len() - texto.len() > 3 {
        return None;
    }
    let marca = texto.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let tamanho = texto.len() - texto.trim_start_matches(marca).len();
    // "```a```" na mesma linha é código em linha, não abertura de bloco.
    let so_abre = marca == '~' || !texto[tamanho..].contains('`');
    (tamanho >= 3 && so_abre).then(|| &texto[..tamanho])
}

fn achar_na_linha(linha: &str, inicio: usize, achadas: &mut Vec<Ligacao>) {
    let mut i = 0;
    while let Some(passo) = linha[i..].find(['`', '[']) {
        i += passo;
        let resto = &linha[i..];
        if resto.starts_with('`') {
            i += pular_codigo(resto);
            continue;
        }
        let dentro = resto
            .strip_prefix("[[")
            .and_then(|r| r.find("]]").map(|fim| &r[..fim]))
            .filter(|d| !d.contains(['[', ']']));
        let Some(dentro) = dentro else {
            i += 1;
            continue;
        };
        achadas.extend(ler(dentro, inicio + i + 2, linha[..i].ends_with('!')));
        i += dentro.len() + 4;
    }
}

/// Quanto andar a partir de uma crase: até depois do código, ou só das crases se ele não fecha.
fn pular_codigo(resto: &str) -> usize {
    let crases = |s: &str| s.len() - s.trim_start_matches('`').len();
    let abre = crases(resto);
    let mut i = abre;
    while let Some(passo) = resto[i..].find('`') {
        i += passo;
        let fecha = crases(&resto[i..]);
        i += fecha;
        if fecha == abre {
            return i;
        }
    }
    abre
}

fn ler(dentro: &str, inicio: usize, embutida: bool) -> Option<Ligacao> {
    let (destino, rotulo) = match dentro.split_once('|') {
        // Dentro de tabela o separador vem escapado: `[[a\|b]]`.
        Some((d, r)) => (d.strip_suffix('\\').unwrap_or(d), Some(r)),
        None => (dentro, None),
    };
    let (alvo, secao) = match destino.split_once('#') {
        Some((a, s)) => (a, Some(s)),
        None => (destino, None),
    };
    let comeca = inicio + alvo.len() - alvo.trim_start().len();
    let alvo = alvo.trim();
    let aparado = |s: &str| s.trim().to_string();
    (!alvo.is_empty()).then(|| Ligacao {
        alvo: alvo.to_string(),
        alvo_em: comeca..comeca + alvo.len(),
        secao: secao.map(aparado),
        rotulo: rotulo.map(aparado),
        embutida,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn alvos(corpo: &str) -> Vec<String> {
        achar(corpo).into_iter().map(|l| l.alvo).collect()
    }

    #[test]
    fn le_as_formas_do_obsidian() {
        let corpo = "🏠 [[ Lúcia Távora # Contato | a sócia ]] e ![[foto.png]]";
        let achadas = achar(corpo);
        assert_eq!(&corpo[achadas[0].alvo_em.clone()], "Lúcia Távora");
        assert_eq!(achadas[0].secao.as_deref(), Some("Contato"));
        assert_eq!(achadas[0].rotulo.as_deref(), Some("a sócia"));
        assert!(!achadas[0].embutida);
        assert_eq!(achadas[1].alvo, "foto.png");
        assert!(achadas[1].embutida);
        let tabela = achar(r"| [[a\|b]] |");
        assert_eq!(tabela[0].alvo, "a");
        assert_eq!(tabela[0].rotulo.as_deref(), Some("b"));
    }

    #[test]
    fn codigo_nao_tem_ligacao() {
        assert_eq!(alvos("`[[a]]` [[b]] ``x ` [[c]]`` [[d]]"), ["b", "d"]);
        assert_eq!(alvos("crase solta ` e [[a]]"), ["a"]);
        assert_eq!(alvos("```rust\n[[a]]\n```\n[[b]]"), ["b"]);
        assert_eq!(alvos("~~~~\n[[a]]\n~~~\n```\n[[b]]\n~~~~~\n[[c]]"), ["c"]);
        assert_eq!(alvos("```\n[[a]]\nsem fim"), [""; 0]);
        assert_eq!(alvos("```[[a]]``` e [[b]]"), ["b"]);
    }

    #[test]
    fn o_que_nao_e_ligacao() {
        assert_eq!(
            alvos("[[]] [[ ]] [[#seção]] [[a [b]] [a](b) [[sem fim\n]]"),
            [""; 0]
        );
        assert_eq!(alvos("[[[a]]] [[x [[b]]"), ["a", "b"]);
    }

    #[test]
    fn trocar_so_mexe_no_alvo() {
        let corpo = "[[ Lu # x | é ]], `[[Lu]]`, [[Outra]] e ![[Lu]]\n";
        let novo = trocar(corpo, |l| (l.alvo == "Lu").then(|| "Lúcia".to_string()));
        assert_eq!(
            novo,
            "[[ Lúcia # x | é ]], `[[Lu]]`, [[Outra]] e ![[Lúcia]]\n"
        );
    }
}
