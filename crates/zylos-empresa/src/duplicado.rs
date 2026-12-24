//! Detecção de trabalho duplicado: itens do plano no título e na descrição,
//! ação pedida pelo título e comparação de títulos sem item do plano.

use std::collections::{BTreeSet, HashSet};

/// Onde o trabalho já existe: uma conversa do quadro ou um PR aberto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Onde {
    Conversa(u64),
    Pr { numero: u64, url: String },
}

/// Um trabalho que já existe, para comparar com o pedido novo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trabalho {
    pub onde: Onde,
    pub titulo: String,
    /// Descrição do trabalho; pode ser vazia.
    pub texto: String,
}

/// Um duplicado encontrado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Duplicado {
    pub onde: Onde,
    pub titulo: String,
    pub motivo: String,
}

/// A ação que o título pede: revisar/auditar, testar/medir, documentar/analisar/estudar,
/// ou fazer (o resto).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Acao {
    Revisar,
    Testar,
    Documentar,
    Fazer,
}

fn acao_do_titulo(titulo: &str) -> Acao {
    let t = normalizar(titulo);
    let palavras: Vec<&str> = t.split_whitespace().collect();
    let tem = |palavras_lista: &[&str]| palavras.iter().any(|p| palavras_lista.contains(p));
    if tem(&["revisar", "revisao", "auditar", "auditoria"]) {
        Acao::Revisar
    } else if tem(&["testar", "teste", "testes", "medir", "medicao"]) {
        Acao::Testar
    } else if tem(&[
        "documentar",
        "documentacao",
        "analisar",
        "analise",
        "estudar",
        "estudo",
    ]) {
        Acao::Documentar
    } else {
        Acao::Fazer
    }
}

/// A ação de um trabalho existente: PR conta como "fazer", exceto se o título começar
/// por docs/documentar.
fn acao_do_trabalho(t: &Trabalho) -> Acao {
    match &t.onde {
        Onde::Pr { .. } => {
            let t = normalizar(&t.titulo);
            if t.starts_with("docs") || t.starts_with("documentar") {
                Acao::Documentar
            } else {
                Acao::Fazer
            }
        }
        Onde::Conversa(_) => acao_do_titulo(&t.titulo),
    }
}

/// O assunto de um pedido: os itens do plano no título; se vazio, na primeira linha
/// não vazia do texto.
fn assunto(titulo: &str, texto: &str) -> BTreeSet<String> {
    let no_titulo = itens_do_plano(titulo);
    if !no_titulo.is_empty() {
        return no_titulo;
    }
    let primeira = texto.lines().find(|l| !l.trim().is_empty());
    itens_do_plano(primeira.unwrap_or_default())
}

/// Procura um trabalho duplicado entre os existentes. O primeiro que bate ganha.
pub fn procurar(titulo: &str, texto: &str, existentes: &[Trabalho]) -> Option<Duplicado> {
    let assunto_novo = assunto(titulo, texto);
    let acao_nova = acao_do_titulo(titulo);
    for t in existentes {
        let assunto_t = assunto(&t.titulo, &t.texto);
        if !assunto_novo.is_empty() && !assunto_t.is_empty() {
            let comum = assunto_novo.intersection(&assunto_t).next().cloned();
            if let Some(item) = comum {
                if acao_nova == acao_do_trabalho(t) {
                    return Some(Duplicado {
                        onde: t.onde.clone(),
                        titulo: t.titulo.clone(),
                        motivo: format!("os dois tratam do item {item} do plano"),
                    });
                }
            }
            continue;
        }
        if let Some(motivo) = sem_item(titulo, texto, t) {
            return Some(Duplicado {
                onde: t.onde.clone(),
                titulo: t.titulo.clone(),
                motivo,
            });
        }
    }
    None
}

/// Falta item do plano em um dos dois: compara títulos e descrições.
fn sem_item(titulo: &str, texto: &str, t: &Trabalho) -> Option<String> {
    let novo = normalizar(titulo);
    let velho = normalizar(&t.titulo);
    if !novo.is_empty() && novo == velho && novo.split_whitespace().count() >= 2 {
        return Some("os dois têm o mesmo título".into());
    }
    let desc_nova = normalizar(texto);
    let desc_velha = normalizar(&t.texto);
    if desc_nova.len() >= 40 && desc_nova == desc_velha {
        return Some("o pedido é o mesmo texto".into());
    }
    let palavras_novas: Vec<&str> = novo.split_whitespace().collect();
    let palavras_velhas: Vec<&str> = velho.split_whitespace().collect();
    if palavras_novas.len() >= 4 && palavras_velhas.len() >= 4 {
        let novas: HashSet<&str> = palavras_novas.into_iter().collect();
        let velhas: HashSet<&str> = palavras_velhas.into_iter().collect();
        // Um número diferente muda o assunto: "PR 12" e "PR 13".
        let muda_numero = novas
            .symmetric_difference(&velhas)
            .any(|p| p.chars().all(|c| c.is_ascii_digit()));
        let comuns = novas.intersection(&velhas).count() as f64;
        if !muda_numero && comuns / novas.union(&velhas).count() as f64 >= 0.8 {
            return Some("os títulos são quase iguais".into());
        }
    }
    None
}

/// Os números do plano no texto: `79.5`, `F79.5`, `F79` (fase sozinha → "F79").
pub fn itens_do_plano(texto: &str) -> BTreeSet<String> {
    let palavras: Vec<&str> = texto
        .split(|c: char| c.is_whitespace() || "()[]{}«»\"'`,;:/".contains(c))
        .collect();
    let mut achados = BTreeSet::new();
    for (i, palavra) in palavras.iter().enumerate() {
        let palavra = palavra.trim_matches(|c: char| ".!-?".contains(c));
        if let Some(item) = item(
            palavra,
            palavras.get(i.wrapping_sub(1)),
            palavras.get(i + 1),
        ) {
            achados.insert(item);
        }
    }
    achados
}

/// Um item do plano numa palavra: `F79` → "F79", `F79.5` → "79.5",
/// `F79.17b` → "79.17b", `79.5` → "79.5". A palavra seguinte e a anterior
/// decidem se é unidade, versão ou dinheiro.
fn item(palavra: &str, anterior: Option<&&str>, seguinte: Option<&&str>) -> Option<String> {
    let (com_f, resto) = match palavra.strip_prefix(['F', 'f']) {
        Some(r) => (true, r),
        None => (false, palavra),
    };
    let (fase, sub) = match resto.split_once('.') {
        Some((f, s)) => (f, Some(s)),
        None => (resto, None),
    };
    if fase.is_empty() || fase.len() > 3 || !fase.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let fase: u32 = fase.parse().ok()?;
    if !(13..=999).contains(&fase) {
        return None;
    }
    if let Some(sub) = sub {
        let (digitos, letra) =
            sub.split_at(sub.find(|c: char| !c.is_ascii_digit()).unwrap_or(sub.len()));
        if digitos.is_empty() || digitos.len() > 3 || !digitos.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        if !letra.is_empty()
            && !(letra.len() == 1 && letra.chars().next().is_some_and(|c| c.is_ascii_lowercase()))
        {
            return None;
        }
        if seguinte.is_some_and(|s| e_unidade(s)) {
            return None;
        }
        if let Some(a) = anterior {
            let a = a.trim_matches(|c: char| ".!-?".contains(c));
            if a == "v" || a == "V" || a == "$" || a == "R$" {
                return None;
            }
        }
        return Some(format!("{fase}.{digitos}{letra}"));
    }
    if !com_f {
        return None;
    }
    Some(format!("F{fase}"))
}

/// A palavra depois do número diz que ele é medida, não item do plano.
fn e_unidade(palavra: &str) -> bool {
    let p = palavra
        .trim_matches(|c: char| ".!-?".contains(c))
        .to_lowercase();
    ["gb", "mb", "ms", "s", "h", "min", "dias", "mil"].contains(&p.as_str())
}

/// Normaliza para comparar: minúsculas, sem acento, sem pontuação, sem palavras vazias.
fn normalizar(texto: &str) -> String {
    let mut saida = String::new();
    for c in texto.to_lowercase().chars() {
        let c = match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            _ => c,
        };
        saida.push(if c.is_alphanumeric() { c } else { ' ' });
    }
    let vazias = [
        "de", "da", "do", "a", "o", "e", "em", "para", "no", "na", "um", "uma", "com",
    ];
    saida
        .split_whitespace()
        .filter(|p| !vazias.contains(p))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod testes {
    use super::*;

    fn trabalho(titulo: &str, texto: &str) -> Trabalho {
        Trabalho {
            onde: Onde::Conversa(1),
            titulo: titulo.into(),
            texto: texto.into(),
        }
    }

    #[test]
    fn mesmo_item_com_palavras_diferentes() {
        let d = procurar(
            "Implementar a 79.5",
            "fazer o aviso de duplicado",
            &[trabalho("F79.5: avisar de trabalho duplicado", "")],
        )
        .unwrap();
        assert_eq!(d.motivo, "os dois tratam do item 79.5 do plano");
    }

    #[test]
    fn f79_5_e_79_5_batem() {
        let d = procurar(
            "F79.5: trabalho duplicado",
            "",
            &[trabalho("Implementar a 79.5", "")],
        )
        .unwrap();
        assert_eq!(d.motivo, "os dois tratam do item 79.5 do plano");
    }

    #[test]
    fn pedido_so_parecido_nao_e_barrado() {
        // Item vizinho.
        assert!(procurar(
            "Implementar a 79.6",
            "",
            &[trabalho("Implementar a 79.5", "")]
        )
        .is_none());
        // Mesmo verbo, outro objeto.
        assert!(procurar("Revisar o PR 12", "", &[trabalho("Revisar o PR 13", "")]).is_none());
        // "depende da 79.2" no meio do texto não é o assunto.
        assert!(procurar(
            "Implementar a 79.5",
            "depende da 79.2 e da 79.3",
            &[trabalho("Implementar a 79.2", "")]
        )
        .is_none());
    }

    #[test]
    fn fase_igual() {
        let d = procurar("F79: trabalho", "", &[trabalho("F79: outro", "")]).unwrap();
        assert_eq!(d.motivo, "os dois tratam do item F79 do plano");
    }

    #[test]
    fn revisar_e_implementar_nao_batem() {
        assert!(procurar("Revisar a 79.5", "", &[trabalho("Implementar a 79.5", "")]).is_none());
    }

    #[test]
    fn versoes_dinheiro_tamanhos_e_datas_nao_viram_item() {
        assert!(itens_do_plano("versão 36.0.24").is_empty());
        assert!(itens_do_plano("custa R$ 79.5").is_empty());
        assert!(itens_do_plano("79.5 GB").is_empty());
        assert!(itens_do_plano("22.12.2026").is_empty());
        assert!(itens_do_plano("79.5%").is_empty());
        assert!(itens_do_plano("79.5 ms").is_empty());
        assert!(itens_do_plano("79.5 dias").is_empty());
        assert!(itens_do_plano("79.5 mil").is_empty());
        assert!(itens_do_plano("79.5 s").is_empty());
        assert!(itens_do_plano("79.5 h").is_empty());
        assert!(itens_do_plano("79.5 min").is_empty());
        assert!(itens_do_plano("79.5 MB").is_empty());
        assert!(itens_do_plano("v79.5").is_empty());
        assert!(itens_do_plano("$79.5").is_empty());
        assert_eq!(itens_do_plano("79.5"), BTreeSet::from(["79.5".to_string()]));
        assert_eq!(
            itens_do_plano("F79.5"),
            BTreeSet::from(["79.5".to_string()])
        );
        assert_eq!(itens_do_plano("F79"), BTreeSet::from(["F79".to_string()]));
        assert_eq!(
            itens_do_plano("F79 item 5"),
            BTreeSet::from(["F79".to_string()])
        );
        assert_eq!(
            itens_do_plano("F79.17b"),
            BTreeSet::from(["79.17b".to_string()])
        );
    }

    #[test]
    fn titulos_iguais_sem_item() {
        let d = procurar("Revisar o PR 12", "", &[trabalho("Revisar o PR 12", "")]).unwrap();
        assert_eq!(d.motivo, "os dois têm o mesmo título");
    }

    #[test]
    fn descricao_identica() {
        let texto = "implementar o aviso de trabalho duplicado antes de abrir a conversa";
        let d = procurar("Trabalho novo", texto, &[trabalho("Outro título", texto)]).unwrap();
        assert_eq!(d.motivo, "o pedido é o mesmo texto");
    }

    #[test]
    fn titulos_quase_iguais() {
        let d = procurar(
            "Melhorar a busca de memória do bot pessoal",
            "",
            &[trabalho("Melhorar a busca de memória do bot", "")],
        )
        .unwrap();
        assert_eq!(d.motivo, "os títulos são quase iguais");
    }

    #[test]
    fn titulos_diferentes_nao_batem() {
        assert!(procurar(
            "Melhorar a busca de memória do bot pessoal",
            "",
            &[trabalho("Melhorar a tela de memória do celular", "")],
        )
        .is_none());
    }
}
