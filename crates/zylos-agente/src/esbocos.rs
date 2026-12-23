//! Esboço no código barra o "terminei" (CÓRTEX C6). Quando o agente quer encerrar, os arquivos
//! que ele editou nesta execução são lidos de novo; `todo!()`, `unimplemented!()`,
//! `raise NotImplementedError`, `throw new Error("not implemented")` ou `TODO: implementar`
//! devolvem o trabalho com arquivo e linha. Na 4ª insistência a execução termina, com aviso
//! no rastro e na resposta.

use std::sync::LazyLock;

use regex::Regex;

/// Devolve (número da linha a partir de 1, linha sem espaços nas pontas) de cada
/// linha que é um esboço (stub) deixado pelo agente, conforme a extensão de
/// `caminho`. A função é pura: não toca o disco nem o ambiente.
///
/// Regras:
/// - `.rs`: `todo!(` ou `unimplemented!(`; a procura para na primeira linha que,
///   sem espaços nas pontas, começa com `#[cfg(test)]`.
/// - `.py`: `raise NotImplementedError`.
/// - `.js`, `.ts`, `.tsx`, `.jsx`: `throw new Error("not implemented")` ou
///   `throw new Error('not implemented')` (sem diferenciar maiúsculas).
/// - Qualquer extensão: comentário com `TODO: implementar` ou `TODO: implement`
///   (sem diferenciar maiúsculas).
///
/// Uma linha cujo início (sem espaços) é `//` nunca conta para a regra da
/// extensão: nela só vale a regra do comentário `TODO:`.
pub fn stubs_no_texto(caminho: &str, texto: &str) -> Vec<(usize, String)> {
    let ext = extensao_de(caminho);
    let mut achados = Vec::new();
    for (indice, bruta) in texto.lines().enumerate() {
        let numero = indice + 1;
        let linha = bruta.trim();
        if ext == "rs" && linha.starts_with("#[cfg(test)]") {
            break;
        }
        let comentario = linha.starts_with("//")
            || linha.starts_with('#')
            || linha.starts_with("/*")
            || linha.starts_with('*')
            || linha.starts_with("<!--")
            || linha.starts_with("--");
        let minuscula = linha.to_lowercase();
        let mut stub = false;
        if !comentario {
            stub = match ext.as_str() {
                "rs" => minuscula.contains("todo!(") || minuscula.contains("unimplemented!("),
                "py" => linha.contains("raise NotImplementedError"),
                "js" | "ts" | "tsx" | "jsx" => {
                    minuscula.contains("throw new error(\"not implemented\")")
                        || minuscula.contains("throw new error('not implemented')")
                }
                _ => false,
            };
        }
        if !stub
            && comentario
            && (minuscula.contains("todo: implementar") || minuscula.contains("todo: implement"))
        {
            stub = true;
        }
        if stub {
            achados.push((numero, linha.to_string()));
        }
    }
    achados
}
fn extensao_de(caminho: &str) -> String {
    let nome = caminho.rsplit(['/', '\\']).next().unwrap_or("");
    match nome.rsplit_once('.') {
        Some((_, e)) => e.to_lowercase(),
        None => String::new(),
    }
}

/// O nome de um esboço no pedido da pessoa.
const NOME_DE_ESBOCO: &str = r"esbo[çc]os?|esqueletos?|stubs?|assinaturas?|todo!|unimplemented!?|notimplementederror|not implemented";

/// A pessoa pediu só o esboço ("só com `throw new Error("not implemented")`. Não implemente")?
/// Falar em esboço não basta: tem de pedir só ele, ou dizer para não implementar.
pub fn pediu_so_esboco(tarefa: &str) -> bool {
    static SO_ESBOCO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(
            r"(?i)(^|[^\w])(s[óo]|somente|apenas|only|just)\s([^.!?;\n]{{0,40}}[^\w])?({NOME_DE_ESBOCO})"
        ))
        .expect("regex de esboço pedido")
    });
    static FALA_EM_ESBOCO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(&format!(r"(?i)({NOME_DE_ESBOCO})")).expect("regex de esboço"));
    static NAO_IMPLEMENTE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)\b(n[ãa]o|sem|don't|do not|without)\s+(o\s+|a\s+)?implement(e|es|ar|ing)?\b",
        )
        .expect("regex de não implemente")
    });
    // "não deixe só o esboço" pede o contrário.
    static NEGADO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(n[ãa]o|nunca|sem|nada de|not|don't|never|without)\b[^.!?;\n]{0,25}$")
            .expect("regex de esboço negado")
    });
    if NAO_IMPLEMENTE.is_match(tarefa) && FALA_EM_ESBOCO.is_match(tarefa) {
        return true;
    }
    SO_ESBOCO
        .find_iter(tarefa)
        .any(|m| !NEGADO.is_match(&tarefa[..m.start()]))
}

/// O aviso que fecha a resposta quando a pessoa pediu só o esboço.
pub fn aviso_esboco_pedido(achados: &[String]) -> String {
    format!("ficou só o esboço, como você pediu: {}", resumo(achados))
}

fn resumo(achados: &[String]) -> String {
    let lista: Vec<&str> = achados
        .iter()
        .take(TETO_LISTA)
        .map(String::as_str)
        .collect();
    lista.join(", ")
}

/// O que fazer quando há esboços nos arquivos editados e o agente quer terminar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Esbocos {
    /// Devolve o trabalho ao modelo com esta nota.
    Barra(String),
    /// Deixa terminar, com este aviso para o rastro e para a pessoa.
    Libera(String),
}

/// Máximo de avisos (barras) antes de liberar o término com esboço.
pub const MAX_INSISTENCIAS_ESBOCO: u32 = 3;

/// Marca fixa que abre a nota devolvida ao modelo.
pub const NOTA_ESBOCO: &str = "[esboço no código]";

/// Quantos achados entram na lista da barra e no resumo da liberação.
const TETO_LISTA: usize = 10;

/// Confere esboços nos arquivos que a execução editou.
///
/// `achados` traz linhas no formato `arquivo:linha: texto`. Sem achados, devolve
/// `None` e não mexe em `insistencias`. Com achados, soma 1 em `*insistencias`:
/// enquanto o total for ≤ `MAX_INSISTENCIAS_ESBOCO` devolve `Barra` com a lista;
/// da quarta vez em diante devolve `Libera` com o aviso final.
pub fn conferir_esbocos(insistencias: &mut u32, achados: &[String]) -> Option<Esbocos> {
    if achados.is_empty() {
        return None;
    }

    *insistencias = insistencias.saturating_add(1);

    if *insistencias <= MAX_INSISTENCIAS_ESBOCO {
        let mut nota = String::from(NOTA_ESBOCO);
        nota.push_str(" Ainda não pode terminar: há esboço nos arquivos que você editou:\n");
        for achado in achados.iter().take(TETO_LISTA) {
            nota.push_str("- ");
            nota.push_str(achado);
            nota.push('\n');
        }
        if achados.len() > TETO_LISTA {
            nota.push_str("- … e mais ");
            nota.push_str(&(achados.len() - TETO_LISTA).to_string());
            nota.push('\n');
        }
        nota.push_str("Termine a implementação (ou tire o esboço) e rode os testes. Tentativa ");
        nota.push_str(&insistencias.to_string());
        nota.push_str(" de ");
        nota.push_str(&MAX_INSISTENCIAS_ESBOCO.to_string());
        nota.push('.');
        return Some(Esbocos::Barra(nota));
    }

    Some(Esbocos::Libera(format!(
        "terminou com esboço no código depois de {} avisos: {}",
        MAX_INSISTENCIAS_ESBOCO,
        resumo(achados)
    )))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_o_esboco_pedido_pela_pessoa_passa() {
        for t in [
            "Crie triplo.js só com throw new Error(\"not implemented\"). Não implemente.",
            "escreva apenas o esqueleto do módulo",
            "faça a função com todo!() por enquanto, sem implementar",
            "write only the stub for parse()",
        ] {
            assert!(pediu_so_esboco(t), "{t}");
        }
        for t in [
            "implemente triplo.js",
            "não deixe só o esboço, termine a função",
            "troque o todo!() de soma.rs pela conta de verdade",
            "implemente o login; não implemente o cadastro ainda",
            "tire os stubs e só depois rode os testes",
        ] {
            assert!(!pediu_so_esboco(t), "{t}");
        }
    }

    #[test]
    fn rs_com_todo() {
        let texto = "fn a() {\n todo!(\"a\")\n}\n";
        assert_eq!(
            stubs_no_texto("x.rs", texto),
            vec![(2, "todo!(\"a\")".to_string())]
        );
    }
    #[test]
    fn rs_com_unimplemented() {
        let texto = "fn b() -> u8 {\n  unimplemented!()\n}\n";
        assert_eq!(
            stubs_no_texto("b.rs", texto),
            vec![(2, "unimplemented!()".to_string())]
        );
    }
    #[test]
    fn rs_todo_so_depois_de_cfg_test() {
        let texto = "#[cfg(test)]\nmod t {\n fn c() {\n   todo!();\n }\n}\n";
        assert!(stubs_no_texto("c.rs", texto).is_empty());
    }
    #[test]
    fn py_com_not_implemented_error() {
        let texto = "def f():\n raise NotImplementedError\n";
        assert_eq!(
            stubs_no_texto("m.py", texto),
            vec![(2, "raise NotImplementedError".to_string())]
        );
    }
    #[test]
    fn ts_com_throw_new_error() {
        let texto = "export const f = () => throw new Error('Not Implemented');\n";
        let espera = vec![(
            1,
            "export const f = () => throw new Error('Not Implemented');".to_string(),
        )];
        assert_eq!(stubs_no_texto("f.ts", texto), espera);
    }
    #[test]
    fn comentario_todo_em_go() {
        let texto = "package main\n// TODO: implementar aqui\nfunc g() {}\n";
        assert_eq!(
            stubs_no_texto("a.go", texto),
            vec![(2, "// TODO: implementar aqui".to_string())]
        );
    }

    /// Sem achados a função não barra e não conta nenhuma insistência.
    #[test]
    fn sem_achados_nao_conta() {
        let mut insistencias = 2;
        assert_eq!(conferir_esbocos(&mut insistencias, &[]), None);
        assert_eq!(insistencias, 2);
    }

    /// Da primeira à terceira vez barra, sempre com a lista completa.
    #[test]
    fn primeira_a_terceira_barram_com_a_lista() {
        let mut insistencias = 0;
        let achados = vec![
            "src/a.rs:10: todo!()".to_string(),
            "src/b.rs:3: todo!()".to_string(),
        ];
        for tentativa in 1..=MAX_INSISTENCIAS_ESBOCO {
            let esperado = format!(
 "{NOTA_ESBOCO} Ainda não pode terminar: há esboço nos arquivos que você editou:\n- src/a.rs:10: todo!()\n- src/b.rs:3: todo!()\nTermine a implementação (ou tire o esboço) e rode os testes. Tentativa {tentativa} de {MAX_INSISTENCIAS_ESBOCO}."
);
            assert_eq!(
                conferir_esbocos(&mut insistencias, &achados),
                Some(Esbocos::Barra(esperado))
            );
        }
        assert_eq!(insistencias, MAX_INSISTENCIAS_ESBOCO);
    }

    /// Na quarta vez libera, com aviso citando o máximo de avisos e os achados.
    #[test]
    fn quarta_libera_com_aviso() {
        let mut insistencias = 3;
        let achados = vec![
            "src/a.rs:10: todo!()".to_string(),
            "src/b.rs:3: todo!()".to_string(),
        ];
        assert_eq!(
  conferir_esbocos(&mut insistencias, &achados),
 Some(Esbocos::Libera(
  "terminou com esboço no código depois de 3 avisos: src/a.rs:10: todo!(), src/b.rs:3: todo!()".to_string()
  ))
);
        assert_eq!(insistencias, 4);
    }

    /// Passando de dez, a barra lista só dez e informa o restante.
    #[test]
    fn mais_de_dez_achados_mostram_e_mais() {
        let mut insistencias = 0;
        let achados: Vec<String> = (0..13).map(|i| format!("src/f.rs:{i}: todo!()")).collect();
        match conferir_esbocos(&mut insistencias, &achados) {
            Some(Esbocos::Barra(nota)) => {
                assert_eq!(nota.matches("- src/f.rs:").count(), TETO_LISTA);
                assert!(nota.contains("- src/f.rs:9: todo!()\n"));
                assert!(nota.contains("- … e mais 3\n"));
                assert!(nota.ends_with("Tentativa 1 de 3."));
                assert!(!nota.contains("- src/f.rs:10"));
            }
            outro => panic!("esperava uma barra, veio {outro:?}"),
        }
    }
}
