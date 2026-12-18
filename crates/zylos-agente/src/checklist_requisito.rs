//! F60.4: checklist do texto do requisito.
//!
//! Antes de aprovar uma mudança do `zylos spec`, o zylos pergunta ao **texto** de cada requisito
//! acrescentado ou alterado (não ao código):
//!
//! 1. `obrigacao`: o requisito diz o que o sistema DEVE fazer?
//! 2. `medir`: dá para medir? (palavra vaga sem número no mesmo trecho)
//! 3. `erro`: algum cenário cobre o caso de erro?
//! 4. `ambiguo`: está sem ambiguidade? (etc, e/ou, talvez, a definir, `[ESCLARECER`...)
//!
//! Cada item sai numerado (`CHK001`...) e aponta a seção. Uma linha `Aceito: <código> — <motivo>`
//! no texto do requisito dispensa aquela pergunta naquele requisito (o motivo é obrigatório).
//! Só aprova com o checklist limpo.

use serde::Serialize;

use crate::especificacao::{Cenario, Delta, Requisito};

/// As perguntas, na ordem em que são feitas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Pergunta {
    Obrigacao,
    Medir,
    CasoDeErro,
    Ambiguo,
}

impl Pergunta {
    /// O código usado na linha `Aceito:` e na saída.
    pub fn codigo(self) -> &'static str {
        match self {
            Pergunta::Obrigacao => "obrigacao",
            Pergunta::Medir => "medir",
            Pergunta::CasoDeErro => "erro",
            Pergunta::Ambiguo => "ambiguo",
        }
    }

    /// A pergunta em português.
    pub fn texto(self) -> &'static str {
        match self {
            Pergunta::Obrigacao => "O requisito diz o que o sistema DEVE fazer?",
            Pergunta::Medir => "Dá para medir?",
            Pergunta::CasoDeErro => "Tem cenário para o caso de erro?",
            Pergunta::Ambiguo => "Está sem ambiguidade?",
        }
    }
}

/// Uma pergunta que o texto ainda não responde.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Item {
    /// Começa em 1, na ordem da saída.
    pub numero: usize,
    pub pergunta: Pergunta,
    /// `especificacoes/<capacidade>/spec.md › Requisito: <nome>`.
    pub secao: String,
    pub motivo: String,
}

const VAGAS: &[&str] = &[
    "rápido",
    "rapidamente",
    "lento",
    "fácil",
    "facilmente",
    "intuitivo",
    "amigável",
    "robusto",
    "adequado",
    "adequadamente",
    "eficiente",
    "simples",
    "bom",
    "boa",
    "escalável",
    "fast",
    "quickly",
    "easy",
    "intuitive",
    "robust",
    "efficient",
    "user-friendly",
];

const DE_ERRO: &[&str] = &[
    "erro",
    "falha",
    "falhar",
    "inválido",
    "inválida",
    "recusa",
    "recusar",
    "negado",
    "negada",
    "rejeita",
    "rejeitar",
    "bloqueia",
    "bloquear",
    "sem permissão",
    "error",
    "fail",
    "invalid",
    "reject",
    "deny",
];

const AMBIGUOS: &[&str] = &[
    "etc",
    "e/ou",
    "and/or",
    "talvez",
    "possivelmente",
    "se possível",
    "a definir",
    "tbd",
    "???",
    "[esclarecer",
    "[needs clarification",
];

/// Acha `termo` em `texto` (já em minúsculas): palavra inteira quando o termo é uma palavra só
/// (letras, números e `-`), trecho qualquer quando tem espaço ou outro sinal.
fn contem(texto: &str, termo: &str) -> bool {
    let palavra_so = termo.chars().all(|c| c.is_alphanumeric() || c == '-');
    if !palavra_so {
        return texto.contains(termo);
    }
    texto
        .split(|c: char| !(c.is_alphanumeric() || c == '-'))
        .any(|p| p == termo)
}

fn primeiro_termo<'a>(texto: &str, termos: &[&'a str]) -> Option<&'a str> {
    let baixo = texto.to_lowercase();
    termos.iter().copied().find(|t| contem(&baixo, t))
}

fn texto_do_cenario(c: &Cenario) -> String {
    let mut partes = vec![c.nome.as_str()];
    partes.extend(c.quando.iter().map(String::as_str));
    partes.extend(c.entao.iter().map(String::as_str));
    partes.join("\n")
}

/// Linhas do texto do requisito sem as linhas `Aceito:`.
fn texto_sem_aceites(r: &Requisito) -> String {
    r.texto
        .lines()
        .filter(|l| aceite_em(l).is_none())
        .collect::<Vec<_>>()
        .join("\n")
}

/// `Aceito: <código> — <motivo>` (aceita `—`, `-` ou `:` antes do motivo) → o código, se houver
/// motivo.
fn aceite_em(linha: &str) -> Option<String> {
    let linha = linha.trim().trim_start_matches(['-', '*']).trim_start();
    let resto = linha
        .get(..7)
        .filter(|p| p.eq_ignore_ascii_case("aceito:"))
        .map(|_| linha[7..].trim())?;
    let (codigo, motivo) = resto.split_once(['—', '-', ':'])?;
    let motivo_ok = !motivo.trim().is_empty();
    motivo_ok.then(|| codigo.trim().to_lowercase())
}

fn dispensada(r: &Requisito, p: Pergunta) -> bool {
    r.texto
        .lines()
        .filter_map(aceite_em)
        .any(|codigo| codigo == p.codigo())
}

fn sem_obrigacao(texto: &str) -> Option<String> {
    let tem = texto
        .split(|c: char| !c.is_alphanumeric())
        .any(|p| p == "DEVE" || p == "MUST");
    (!tem).then(|| "o texto não tem DEVE nem MUST".to_string())
}

fn sem_medida(texto: &str, r: &Requisito) -> Option<String> {
    let mut trechos = vec![texto.to_string()];
    trechos.extend(r.cenarios.iter().map(|c| c.entao.join("\n")));
    trechos.iter().find_map(|t| {
        let vaga = primeiro_termo(t, VAGAS)?;
        let tem_numero = t.chars().any(|c| c.is_ascii_digit());
        (!tem_numero).then(|| format!("palavra vaga sem número: \"{vaga}\""))
    })
}

fn sem_caso_de_erro(r: &Requisito) -> Option<String> {
    let coberto = r
        .cenarios
        .iter()
        .any(|c| primeiro_termo(&texto_do_cenario(c), DE_ERRO).is_some());
    (!coberto).then(|| "nenhum cenário fala de erro, falha ou recusa".to_string())
}

fn ambiguo(texto: &str, r: &Requisito) -> Option<String> {
    let mut trechos = vec![texto.to_string()];
    trechos.extend(r.cenarios.iter().map(texto_do_cenario));
    trechos
        .iter()
        .find_map(|t| primeiro_termo(t, AMBIGUOS))
        .map(|termo| format!("trecho ambíguo: \"{termo}\""))
}

fn conferir_requisito(cap: &str, r: &Requisito, itens: &mut Vec<Item>) {
    let texto = texto_sem_aceites(r);
    let respostas = [
        (Pergunta::Obrigacao, sem_obrigacao(&texto)),
        (Pergunta::Medir, sem_medida(&texto, r)),
        (Pergunta::CasoDeErro, sem_caso_de_erro(r)),
        (Pergunta::Ambiguo, ambiguo(&texto, r)),
    ];
    for (pergunta, falta) in respostas {
        let Some(motivo) = falta else { continue };
        if dispensada(r, pergunta) {
            continue;
        }
        itens.push(Item {
            numero: itens.len() + 1,
            pergunta,
            secao: format!("especificacoes/{cap}/spec.md › Requisito: {}", r.nome),
            motivo,
        });
    }
}

/// Confere os requisitos acrescentados e alterados de cada capacidade, na ordem dada.
pub fn conferir(deltas: &[(String, Delta)]) -> Vec<Item> {
    let mut itens = Vec::new();
    for (cap, d) in deltas {
        for r in d.acrescenta.iter().chain(&d.altera) {
            conferir_requisito(cap, r, &mut itens);
        }
    }
    itens
}

/// Uma linha por item (`CHK001 [medir] <seção>: <pergunta> — <motivo>`), ou `checklist limpo`.
pub fn escrever(itens: &[Item]) -> String {
    if itens.is_empty() {
        return "checklist limpo".to_string();
    }
    itens
        .iter()
        .map(|i| {
            format!(
                "CHK{:03} [{}] {}: {} — {}",
                i.numero,
                i.pergunta.codigo(),
                i.secao,
                i.pergunta.texto(),
                i.motivo
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::especificacao::ler_delta;

    fn delta(nome: &str, texto: &str, cenario: &str) -> Delta {
        ler_delta(&format!(
            "## ACRESCENTA Requisitos\n### Requisito: {nome}\n{texto}\n#### Cenário: {cenario}\n"
        ))
    }

    const ERRO: &str = "entrada inválida\n- QUANDO a entrada é inválida\n- ENTÃO recusa o pedido";
    const NORMAL: &str = "normal\n- QUANDO tudo certo\n- ENTÃO acontece";

    fn um(d: Delta) -> Vec<Item> {
        conferir(&[("cap".to_string(), d)])
    }

    #[test]
    fn requisito_bom_da_checklist_limpo() {
        let itens = um(delta("Bom", "O sistema DEVE responder em 200 ms.", ERRO));
        assert!(itens.is_empty());
        assert_eq!(escrever(&itens), "checklist limpo");
    }

    #[test]
    fn requisito_ruim_da_as_quatro_perguntas_numeradas() {
        let itens = um(delta("Ruim", "O sistema deveria ser rápido, etc.", NORMAL));
        let codigos: Vec<(usize, &str)> = itens
            .iter()
            .map(|i| (i.numero, i.pergunta.codigo()))
            .collect();
        assert_eq!(
            codigos,
            [(1, "obrigacao"), (2, "medir"), (3, "erro"), (4, "ambiguo")]
        );
        assert_eq!(
            escrever(&itens).lines().next().unwrap(),
            "CHK001 [obrigacao] especificacoes/cap/spec.md › Requisito: Ruim: \
O requisito diz o que o sistema DEVE fazer? — o texto não tem DEVE nem MUST"
        );
        assert_eq!(itens[1].motivo, "palavra vaga sem número: \"rápido\"");
    }

    #[test]
    fn palavra_vaga_com_numero_no_mesmo_trecho_passa() {
        let itens = um(delta("R", "O sistema DEVE responder rápido, em 2 s.", ERRO));
        assert!(itens.is_empty());
    }

    #[test]
    fn so_palavra_inteira_conta() {
        let itens = um(delta("S", "O sistema DEVE fazer simplesmente isso.", ERRO));
        assert!(itens.is_empty());
    }

    #[test]
    fn aceite_dispensa_so_a_pergunta_dele_e_so_com_motivo() {
        let itens = um(delta(
            "L",
            "O sistema DEVE listar.\nAceito: erro — só leitura",
            NORMAL,
        ));
        assert!(itens.is_empty());

        let itens = um(delta("L", "O sistema DEVE listar.\nAceito: erro —", NORMAL));
        assert_eq!(itens.len(), 1);
        assert_eq!(itens[0].pergunta, Pergunta::CasoDeErro);

        let itens = um(delta(
            "L",
            "O sistema deve listar.\n- Aceito: erro - só leitura",
            NORMAL,
        ));
        assert_eq!(itens.len(), 1);
        assert_eq!(itens[0].pergunta, Pergunta::Obrigacao);
    }

    #[test]
    fn numeracao_continua_entre_capacidades() {
        let sem_deve = || delta("A", "Texto sem obrigação.", ERRO);
        let itens = conferir(&[("um".into(), sem_deve()), ("dois".into(), sem_deve())]);
        let secoes: Vec<(usize, &str)> =
            itens.iter().map(|i| (i.numero, i.secao.as_str())).collect();
        assert_eq!(
            secoes,
            [
                (1, "especificacoes/um/spec.md › Requisito: A"),
                (2, "especificacoes/dois/spec.md › Requisito: A"),
            ]
        );
    }
}
