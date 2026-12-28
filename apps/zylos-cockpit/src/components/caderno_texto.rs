//! As contas de texto do editor do caderno (F89.3), sem tocar no navegador.

/// O que os botões do editor fazem com a seleção.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Acao {
    Negrito,
    Titulo,
    Lista,
    Tarefa,
}

/// O texto e a seleção depois de uma ação. Posições em unidades UTF-16, como o navegador dá.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edicao {
    pub texto: String,
    pub inicio: u32,
    pub fim: u32,
}

/// Posição do navegador → índice de byte, presa ao fim do texto.
fn em_bytes(texto: &str, posicao: u32) -> usize {
    let mut unidades = 0;
    for (i, c) in texto.char_indices() {
        if unidades >= posicao {
            return i;
        }
        unidades += c.len_utf16() as u32;
    }
    texto.len()
}

/// `antes` + `meio` + `depois`, com o meio selecionado.
fn com_meio(antes: &str, meio: &str, depois: &str) -> Edicao {
    let largura = |t: &str| t.encode_utf16().count() as u32;
    let inicio = largura(antes);
    Edicao {
        texto: format!("{antes}{meio}{depois}"),
        inicio,
        fim: inicio + largura(meio),
    }
}

/// Põe `trecho` no lugar da seleção; o cursor fica depois dele.
pub fn inserir(texto: &str, inicio: u32, fim: u32, trecho: &str) -> Edicao {
    let (i, f) = (em_bytes(texto, inicio), em_bytes(texto, fim));
    com_meio(&format!("{}{trecho}", &texto[..i]), "", &texto[f..])
}

pub fn aplicar(texto: &str, inicio: u32, fim: u32, acao: Acao) -> Edicao {
    let (i, f) = (em_bytes(texto, inicio), em_bytes(texto, fim));
    match acao {
        Acao::Negrito => negrito(&texto[..i], &texto[i..f], &texto[f..]),
        Acao::Titulo => marcar_linhas(texto, i, f, "## "),
        Acao::Lista => marcar_linhas(texto, i, f, "- "),
        Acao::Tarefa => marcar_linhas(texto, i, f, "- [ ] "),
    }
}

fn negrito(antes: &str, meio: &str, depois: &str) -> Edicao {
    if let (Some(a), Some(d)) = (antes.strip_suffix("**"), depois.strip_prefix("**")) {
        return com_meio(a, meio, d);
    }
    if let Some(m) = meio.strip_prefix("**").and_then(|m| m.strip_suffix("**")) {
        return com_meio(antes, m, depois);
    }
    com_meio(&format!("{antes}**"), meio, &format!("**{depois}"))
}

/// A linha sem a marca de título, tarefa ou lista.
fn sem_marca(linha: &str) -> &str {
    ["## ", "- [ ] ", "- [x] ", "- "]
        .iter()
        .find_map(|m| linha.strip_prefix(m))
        .unwrap_or(linha)
}

/// Põe a marca nas linhas que a seleção toca ou, se todas já têm, tira.
fn marcar_linhas(texto: &str, i: usize, f: usize, marca: &str) -> Edicao {
    let comeco = texto[..i].rfind('\n').map_or(0, |p| p + 1);
    // Seleção que acaba na quebra de linha não toca a linha de baixo.
    let f = f - usize::from(f > i && texto[..f].ends_with('\n'));
    let fim = texto[f..].find('\n').map_or(texto.len(), |p| f + p);
    let linhas: Vec<&str> = texto[comeco..fim].split('\n').collect();
    // A linha sozinha e vazia também recebe: é como se começa uma lista.
    let conta = |l: &str| linhas.len() == 1 || !l.trim().is_empty();
    let tem = |l: &str| l.len() - sem_marca(l).len() == marca.len() && l.starts_with(marca);
    let tirar = linhas.iter().filter(|l| conta(l)).all(|l| tem(l));
    let novas: Vec<String> = linhas
        .iter()
        .map(|l| match (conta(l), tirar) {
            (false, _) => l.to_string(),
            (true, true) => sem_marca(l).to_string(),
            (true, false) => format!("{marca}{}", sem_marca(l)),
        })
        .collect();
    let mut edicao = com_meio(&texto[..comeco], &novas.join("\n"), &texto[fim..]);
    if i == f {
        edicao.inicio = edicao.fim;
    }
    edicao
}

/// Onde começa o que foi digitado depois de um `[[` ainda aberto na linha do cursor.
fn depois_do_colchete(antes_do_cursor: &str) -> Option<usize> {
    let linha = antes_do_cursor.rfind('\n').map_or(0, |p| p + 1);
    let comeco = linha + antes_do_cursor[linha..].rfind("[[")? + 2;
    (!antes_do_cursor[comeco..].contains("]]")).then_some(comeco)
}

/// O que a pessoa já digitou depois de um `[[` aberto. `None` fora dele.
pub fn ligacao_aberta(texto: &str, cursor: u32) -> Option<&str> {
    let antes = &texto[..em_bytes(texto, cursor)];
    depois_do_colchete(antes).map(|c| &antes[c..])
}

/// Troca o `[[...` aberto antes do cursor por `ligacao`; o cursor fica depois dela.
pub fn completar(texto: &str, cursor: u32, ligacao: &str) -> Edicao {
    let c = em_bytes(texto, cursor);
    let comeco = depois_do_colchete(&texto[..c]).map_or(c, |d| d - 2);
    com_meio(&format!("{}{ligacao}", &texto[..comeco]), "", &texto[c..])
}

/// `casa, obra , ,Casa` → `casa` e `obra`.
pub fn etiquetas(digitado: &str) -> Vec<String> {
    let mut unicas: Vec<String> = Vec::new();
    for e in digitado.split(',').map(str::trim).filter(|e| !e.is_empty()) {
        if !unicas.iter().any(|u| u.to_lowercase() == e.to_lowercase()) {
            unicas.push(e.to_string());
        }
    }
    unicas
}

/// O caderno de um arquivo: `geral/Casa/Obra.md` → `Casa`; `geral/Obra.md` → vazio.
pub fn caderno_de(arquivo: &str) -> &str {
    let sem_nome = arquivo.rsplit_once('/').map_or("", |(pasta, _)| pasta);
    sem_nome.split_once('/').map_or("", |(_, caderno)| caderno)
}

/// O texto com cada `[[...]]` trocado pelo que `f(alvo, rótulo)` devolver. O que está em cerca
/// de código ou entre crases fica como está.
fn trocar_ligacoes(texto: &str, mut f: impl FnMut(&str, &str) -> String) -> String {
    let mut saida = String::new();
    let mut em_cerca = false;
    for linha in texto.split_inclusive('\n') {
        let cerca = linha.trim_start().starts_with("```");
        em_cerca ^= cerca;
        if cerca || em_cerca {
            saida.push_str(linha);
            continue;
        }
        for (n, pedaco) in linha.split('`').enumerate() {
            if n > 0 {
                saida.push('`');
            }
            if n % 2 == 1 {
                saida.push_str(pedaco);
                continue;
            }
            let mut resto = pedaco;
            while let Some((antes, dentro, depois)) = resto.find("[[").and_then(|a| {
                let (dentro, depois) = resto[a + 2..].split_once("]]")?;
                Some((&resto[..a], dentro, depois))
            }) {
                let (alvo, rotulo) = dentro
                    .split_once('|')
                    .unwrap_or((dentro, dentro.rsplit('/').next().unwrap_or(dentro)));
                saida.push_str(antes.strip_suffix('!').unwrap_or(antes));
                saida.push_str(&f(alvo.trim(), rotulo));
                resto = depois;
            }
            saida.push_str(resto);
        }
    }
    saida
}

/// Para a leitura: `[[alvo|rótulo]]` vira o rótulo em negrito.
pub fn ligacoes_para_leitura(texto: &str) -> String {
    trocar_ligacoes(texto, |_, rotulo| format!("**{rotulo}**"))
}

/// Os arquivos anexados que o texto cita, sem repetir.
pub fn anexos(texto: &str) -> Vec<String> {
    let mut achados: Vec<String> = Vec::new();
    trocar_ligacoes(texto, |alvo, _| {
        if alvo.contains("/anexos/") && !achados.iter().any(|a| a == alvo) {
            achados.push(alvo.to_string());
        }
        String::new()
    });
    achados
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ed(texto: &str, inicio: u32, fim: u32) -> Edicao {
        Edicao {
            texto: texto.into(),
            inicio,
            fim,
        }
    }

    #[test]
    fn negrito_poe_e_tira() {
        assert_eq!(
            aplicar("é 😀 oi", 5, 7, Acao::Negrito),
            ed("é 😀 **oi**", 7, 9)
        );
        assert_eq!(
            aplicar("é 😀 **oi**", 7, 9, Acao::Negrito),
            ed("é 😀 oi", 5, 7)
        );
        assert_eq!(aplicar("**oi**", 0, 6, Acao::Negrito), ed("oi", 0, 2));
        assert_eq!(aplicar("", 0, 0, Acao::Negrito), ed("****", 2, 2));
        assert_eq!(aplicar("****", 2, 2, Acao::Negrito), ed("", 0, 0));
        assert_eq!(aplicar("oi", 9, 9, Acao::Negrito), ed("oi****", 4, 4));
    }

    #[test]
    fn marcas_valem_para_a_linha_inteira() {
        assert_eq!(
            aplicar("a\n\nb\nc", 0, 4, Acao::Lista),
            ed("- a\n\n- b\nc", 0, 8)
        );
        assert_eq!(aplicar("- a\n- b", 0, 7, Acao::Lista), ed("a\nb", 0, 3));
        assert_eq!(aplicar("a\nb", 0, 2, Acao::Lista), ed("- a\nb", 0, 3));
        assert_eq!(
            aplicar("- a\nb", 0, 5, Acao::Tarefa),
            ed("- [ ] a\n- [ ] b", 0, 15)
        );
        assert_eq!(aplicar("- [ ] a", 7, 7, Acao::Lista), ed("- a", 3, 3));
        assert_eq!(aplicar("", 0, 0, Acao::Titulo), ed("## ", 3, 3));
        assert_eq!(aplicar("x\ny", 2, 2, Acao::Titulo), ed("x\n## y", 6, 6));
    }

    #[test]
    fn colchete_aberto_e_completado() {
        assert_eq!(ligacao_aberta("😀 [[An", 7), Some("An"));
        assert_eq!(ligacao_aberta("[[Ana]] x", 9), None);
        assert_eq!(ligacao_aberta("[[Ana\nx", 7), None);
        assert_eq!(
            completar("😀 [[An fim", 7, "[[Ana]]"),
            ed("😀 [[Ana]] fim", 10, 10)
        );
        assert_eq!(inserir("abc", 1, 2, "[["), ed("a[[c", 3, 3));
    }

    #[test]
    fn etiquetas_e_caderno() {
        assert_eq!(etiquetas("casa, obra , ,Casa"), ["casa", "obra"]);
        assert_eq!(caderno_de("geral/Casa/Obra.md"), "Casa");
        assert_eq!(caderno_de("geral/Obra.md"), "");
    }

    #[test]
    fn leitura_e_anexos() {
        let texto = "[[geral/Ana|ela]] e ![[geral/anexos/foto.png]] `[[a]]`\n```\n[[b]]\n```\n[[x";
        assert_eq!(
            ligacoes_para_leitura(texto),
            "**ela** e **foto.png** `[[a]]`\n```\n[[b]]\n```\n[[x"
        );
        assert_eq!(anexos(texto), ["geral/anexos/foto.png"]);
    }
}
