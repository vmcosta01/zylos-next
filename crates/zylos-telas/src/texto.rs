//! Do texto do agente ao texto do programa: tira as cercas de markdown (seção 1.2).

/// O programa dentro de `texto`. Sem cerca, é o texto inteiro.
pub fn preparar(texto: &str) -> String {
    let (mut blocos, mut fora) = (Vec::<String>::new(), String::new());
    // `Some(true)` = dentro de um bloco que vale; `Some(false)` = de um que não vale.
    let mut dentro: Option<bool> = None;
    let mut aspas = false;
    for linha in texto.split_inclusive('\n') {
        if linha.starts_with("]]>openui:") {
            continue;
        }
        let mut codigo = linha;
        if let Some(resto) = cerca(linha).filter(|_| !aspas) {
            if dentro.take().is_some() {
                continue;
            }
            let fim = resto.find(char::is_whitespace).unwrap_or(resto.len());
            let vale = &resto[..fim] != "openui-js";
            dentro = Some(vale);
            if vale {
                blocos.push(String::new());
            }
            codigo = resto[fim..].trim_start_matches([' ', '\t']);
        }
        match (dentro, blocos.last_mut()) {
            (Some(false), _) => continue,
            (Some(true), Some(b)) => b.push_str(codigo),
            _ => fora.push_str(codigo),
        }
        // Fora de um bloco, aspas em prosa não contam.
        if aspas || dentro.is_some() || comeca_linha(codigo) {
            aspas = termina_em_aspas(codigo, aspas);
        }
    }
    let programa = |b: &String| {
        b.lines()
            .map(str::trim)
            .find(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with("//"))
            .is_some_and(comeca_linha)
    };
    if blocos.iter().any(programa) {
        blocos.join("\n")
    } else {
        fora
    }
}

/// Um pedaço da resposta do agente.
#[derive(Debug, Clone, PartialEq)]
pub enum Pedaco {
    Prosa(String),
    /// O programa de uma cerca ```openui, e se ela já fechou.
    Tela(String, bool),
}

/// Separa as telas do resto da resposta, na ordem. Outra cerca qualquer é prosa.
pub fn pedacos(resposta: &str) -> Vec<Pedaco> {
    let mut saida: Vec<Pedaco> = Vec::new();
    let (mut aspas, mut outra_cerca) = (false, false);
    for linha in resposta.split_inclusive('\n') {
        let crases = cerca(linha);
        if let Some(Pedaco::Tela(programa, fechada @ false)) = saida.last_mut() {
            if crases.is_some() && !aspas {
                *fechada = true;
            } else {
                programa.push_str(linha);
                aspas = termina_em_aspas(linha, aspas);
            }
            continue;
        }
        if crases.is_some_and(|r| r.trim() == "openui") && !outra_cerca {
            saida.push(Pedaco::Tela(String::new(), false));
            aspas = false;
            continue;
        }
        // Dentro de outra cerca, só as crases sozinhas fecham.
        outra_cerca = match crases {
            Some(r) => !outra_cerca || !r.trim().is_empty(),
            None => outra_cerca,
        };
        match saida.last_mut() {
            Some(Pedaco::Prosa(p)) => p.push_str(linha),
            _ => saida.push(Pedaco::Prosa(linha.to_string())),
        }
    }
    saida
}

/// O que vem depois das três crases, se a linha for uma cerca (e não código no meio do texto).
fn cerca(linha: &str) -> Option<&str> {
    linha
        .trim_start()
        .strip_prefix("```")
        .filter(|r| !r.contains("```"))
}

/// A linha começa com `nome =`.
fn comeca_linha(linha: &str) -> bool {
    let l = linha.trim_start();
    let l = l.strip_prefix('$').unwrap_or(l);
    let nome = l.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '_');
    let depois = nome.trim_start();
    nome.len() < l.len()
        && !l.starts_with(|c: char| c.is_ascii_digit())
        && depois.starts_with('=')
        && !depois.starts_with("==")
}

/// Se, no fim da linha, ainda há aspas duplas abertas.
fn termina_em_aspas(linha: &str, mut aberta: bool) -> bool {
    let mut simples = false;
    let mut cs = linha.chars().peekable();
    while let Some(c) = cs.next() {
        match c {
            '\\' if aberta || simples => {
                cs.next();
            }
            '"' if !simples => aberta = !aberta,
            '\'' if !aberta => simples = !simples,
            '#' if !aberta && !simples => return false,
            '/' if !aberta && !simples && cs.peek() == Some(&'/') => return false,
            _ => {}
        }
    }
    aberta
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cerca_dentro_de_aspas_faz_parte_do_texto() {
        let t = "```openui\na = Text(\"x\n```\ny\")\n```\nfim";
        assert_eq!(preparar(t).trim(), "a = Text(\"x\n```\ny\")");
    }

    #[test]
    fn bloco_openui_js_e_prosa_ficam_de_fora() {
        let t = "Pronto, \"veja:\n```openui-js\nx = 1\n```\n```openui root = Stack([\n])\n```\n";
        assert_eq!(preparar(t), "root = Stack([\n])\n");
    }

    #[test]
    fn a_tela_sai_da_prosa_e_o_exemplo_em_outra_cerca_fica() {
        let r = "Veja:\n```openui\na = Texto(\"x\n```\n\")\n```\nFim.\n```text\n```openui\n```\n```openui\nb";
        let prosa = |t: &str| Pedaco::Prosa(t.to_string());
        let tela = |t: &str, f| Pedaco::Tela(t.to_string(), f);
        let certo = [
            prosa("Veja:\n"),
            tela("a = Texto(\"x\n```\n\")\n", true),
            prosa("Fim.\n```text\n```openui\n```\n"),
            tela("b", false),
        ];
        assert_eq!(pedacos(r), certo);
    }

    #[test]
    fn cerca_de_fechar_perdida_nao_apaga_o_programa() {
        assert_eq!(preparar("a = Text(\"x\")\n```\n"), "a = Text(\"x\")\n");
    }
}
