//! F60.1: plano em tarefas a partir da spec aprovada, e retomada.
//!
//! Depois que uma mudança do `zylos spec` é aprovada, `zylos spec tarefas` escreve
//! `mudancas/<nome>/tarefas.md`: uma tarefa por cenário acrescentado ou alterado e uma por
//! requisito removido, cada uma ligada ao que atende. Uma linha:
//!
//! ```text
//! - [ ] T001 [P] (busca › Buscar sem acento › sem acento) Provar o cenário com teste e código — TESTE: busca::sem_acento
//! - [x] T002 [P] (busca › Buscar por nome) Remover o requisito e os testes dele — RECIBO: commit abc123
//! ```
//!
//! `[P]` = pode rodar em paralelo (requisitos diferentes não dependem um do outro; cenários do
//! mesmo requisito vão em sequência). A caixinha não prova nada: a tarefa só está feita quando o
//! teste dela passou ou quando tem recibo. Rodar de novo **converge**: as tarefas que existem
//! ficam como estão e só entram as que faltam (alvo da mudança ainda sem tarefa).

use std::collections::BTreeSet;

use serde::Serialize;

use crate::especificacao::{teste_passou as passou, Delta};

const PROVAR: &str = "Provar o cenário com teste e código";
const REMOVER: &str = "Remover o requisito e os testes dele";
const MARCA_TESTE: &str = " — TESTE: ";
const MARCA_RECIBO: &str = " — RECIBO: ";

/// Uma tarefa, ligada a capacidade › requisito › cenário.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Tarefa {
    pub numero: usize,
    pub paralela: bool,
    /// A caixinha `[x]`; sozinha não conta como feita.
    pub marcada: bool,
    pub capacidade: String,
    pub requisito: String,
    /// `None` na tarefa de remover um requisito.
    pub cenario: Option<String>,
    pub texto: String,
    pub teste: Option<String>,
    pub recibo: Option<String>,
}

impl Tarefa {
    fn mesmo_alvo(&self, outra: &Tarefa) -> bool {
        self.capacidade == outra.capacidade
            && self.requisito == outra.requisito
            && self.cenario == outra.cenario
    }
}

/// Onde está uma tarefa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Situacao {
    /// O teste dela passou, ou ela tem recibo.
    Feita,
    Pendente,
    /// Caixinha marcada sem teste que passou nem recibo.
    MarcadaSemProva,
}

/// As tarefas da mudança, numeradas na ordem das capacidades e dos requisitos.
pub fn gerar(deltas: &[(String, Delta)]) -> Vec<Tarefa> {
    let mut out: Vec<Tarefa> = Vec::new();
    let mut nova = |capacidade: &str,
                    requisito: &str,
                    cenario: Option<&str>,
                    paralela,
                    texto: &str,
                    teste: Option<&String>| {
        out.push(Tarefa {
            numero: out.len() + 1,
            paralela,
            marcada: false,
            capacidade: capacidade.to_string(),
            requisito: requisito.to_string(),
            cenario: cenario.map(String::from),
            texto: texto.to_string(),
            teste: teste.cloned(),
            recibo: None,
        });
    };
    for (cap, d) in deltas {
        for r in d.acrescenta.iter().chain(&d.altera) {
            for (i, c) in r.cenarios.iter().enumerate() {
                nova(
                    cap,
                    &r.nome,
                    Some(&c.nome),
                    i == 0,
                    PROVAR,
                    c.teste.as_ref(),
                );
            }
        }
        for nome in &d.remove {
            nova(cap, nome, None, true, REMOVER, None);
        }
    }
    out
}

fn linha(t: &Tarefa) -> String {
    let caixa = if t.marcada { "[x]" } else { "[ ]" };
    let paralela = if t.paralela { " [P]" } else { "" };
    let mut alvo = format!("{} › {}", t.capacidade, t.requisito);
    if let Some(c) = &t.cenario {
        alvo.push_str(&format!(" › {c}"));
    }
    let mut l = format!("- {caixa} T{:03}{paralela} ({alvo}) {}", t.numero, t.texto);
    if let Some(teste) = &t.teste {
        l.push_str(&format!("{MARCA_TESTE}{teste}"));
    }
    if let Some(recibo) = &t.recibo {
        l.push_str(&format!("{MARCA_RECIBO}{recibo}"));
    }
    l
}

/// O texto de `tarefas.md`.
pub fn escrever(titulo: &str, tarefas: &[Tarefa]) -> String {
    let mut texto = format!("# Tarefas: {titulo}\n\n");
    for t in tarefas {
        texto.push_str(&linha(t));
        texto.push('\n');
    }
    texto
}

/// Separa `texto` em (antes, depois) da `marca`, ou (texto, None).
fn separar<'a>(texto: &'a str, marca: &str) -> (&'a str, Option<String>) {
    match texto.split_once(marca) {
        Some((antes, depois)) => (antes, Some(depois.trim().to_string())),
        None => (texto, None),
    }
}

fn ler_linha(bruta: &str) -> Option<Tarefa> {
    let resto = bruta.trim().strip_prefix("- ")?;
    let (marcada, resto) = if let Some(r) = resto.strip_prefix("[x]") {
        (true, r)
    } else {
        (false, resto.strip_prefix("[ ]")?)
    };
    let resto = resto.trim_start().strip_prefix('T')?;
    let digitos = resto.chars().take_while(char::is_ascii_digit).count();
    let numero = resto[..digitos].parse().ok()?;
    let resto = resto[digitos..].trim_start();
    let (paralela, resto) = match resto.strip_prefix("[P]") {
        Some(r) => (true, r.trim_start()),
        None => (false, resto),
    };
    let (alvo, resto) = resto.strip_prefix('(')?.split_once(')')?;
    let mut partes = alvo.splitn(3, " › ");
    let capacidade = partes.next()?.trim().to_string();
    let requisito = partes.next()?.trim().to_string();
    let cenario = partes.next().map(|c| c.trim().to_string());
    let (resto, recibo) = separar(resto, MARCA_RECIBO);
    let (texto, teste) = separar(resto, MARCA_TESTE);
    Some(Tarefa {
        numero,
        paralela,
        marcada,
        capacidade,
        requisito,
        cenario,
        texto: texto.trim().to_string(),
        teste,
        recibo,
    })
}

/// Lê as tarefas de `tarefas.md`; as outras linhas são ignoradas.
pub fn ler(texto: &str) -> Vec<Tarefa> {
    texto.lines().filter_map(ler_linha).collect()
}

/// As tarefas que existem, sem mudança, mais as geradas cujo alvo ainda não tem tarefa,
/// numeradas depois da maior. (Uma acrescentada cujo teste já passa aparece como feita.)
pub fn convergir(existentes: &[Tarefa], geradas: &[Tarefa]) -> Vec<Tarefa> {
    let mut out = existentes.to_vec();
    let mut numero = existentes.iter().map(|t| t.numero).max().unwrap_or(0);
    for g in geradas {
        if existentes.iter().any(|t| t.mesmo_alvo(g)) {
            continue;
        }
        numero += 1;
        out.push(Tarefa {
            numero,
            ..g.clone()
        });
    }
    out
}

/// Feita só com teste que passou ou recibo; a caixinha sozinha é "marcada sem prova".
pub fn situacao(t: &Tarefa, passaram: &BTreeSet<String>) -> Situacao {
    let tem_recibo = t.recibo.as_deref().is_some_and(|r| !r.trim().is_empty());
    let teste_passou = t.teste.as_deref().is_some_and(|x| passou(x, passaram));
    if tem_recibo || teste_passou {
        Situacao::Feita
    } else if t.marcada {
        Situacao::MarcadaSemProva
    } else {
        Situacao::Pendente
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::especificacao::ler_delta;

    const DELTA: &str = "## ACRESCENTA Requisitos\n### Requisito: X\nO sistema DEVE y.\n\
#### Cenário: c1\n- QUANDO a\n- ENTÃO b\n- TESTE: m::t\n\
#### Cenário: c2\n- QUANDO a\n- ENTÃO b\n\
## REMOVE Requisitos\n### Requisito: Z\n";

    const ESCRITO: &str = "# Tarefas: troca\n\n\
- [ ] T001 [P] (busca › X › c1) Provar o cenário com teste e código — TESTE: m::t\n\
- [ ] T002 (busca › X › c2) Provar o cenário com teste e código\n\
- [ ] T003 [P] (busca › Z) Remover o requisito e os testes dele\n";

    fn geradas() -> Vec<Tarefa> {
        gerar(&[("busca".to_string(), ler_delta(DELTA))])
    }

    fn passaram(nomes: &[&str]) -> BTreeSet<String> {
        nomes.iter().map(|n| n.to_string()).collect()
    }

    #[test]
    fn gera_uma_por_cenario_e_uma_por_remocao() {
        assert_eq!(escrever("troca", &geradas()), ESCRITO);
    }

    #[test]
    fn le_o_que_escreve_sem_perder_nada() {
        let mut ts = geradas();
        ts[1].marcada = true;
        ts[1].teste = Some("m::outro".into());
        ts[1].recibo = Some("commit abc123".into());
        let texto = format!("{}\nlinha solta\n- item qualquer\n", escrever("troca", &ts));
        assert_eq!(ler(&texto), ts);
    }

    #[test]
    fn convergir_mantem_as_existentes_e_acrescenta_so_o_que_falta() {
        let mut existente = geradas()[0].clone();
        existente.numero = 7;
        existente.marcada = true;
        existente.texto = "texto editado à mão".into();
        let out = convergir(&[existente.clone()], &geradas());
        let resumo: Vec<(usize, Option<&str>)> = out
            .iter()
            .map(|t| (t.numero, t.cenario.as_deref()))
            .collect();
        assert_eq!(resumo, [(7, Some("c1")), (8, Some("c2")), (9, None)]);
        assert_eq!(out[0], existente);

        assert_eq!(
            convergir(&out, &geradas()),
            out,
            "rodar de novo não muda nada"
        );
    }

    #[test]
    fn so_conta_como_feita_com_prova() {
        let mut t = geradas().remove(0);
        let ok = passaram(&["crate::m::t"]);
        assert_eq!(situacao(&t, &passaram(&[])), Situacao::Pendente);
        t.marcada = true;
        assert_eq!(situacao(&t, &passaram(&[])), Situacao::MarcadaSemProva);
        assert_eq!(situacao(&t, &ok), Situacao::Feita);
        t.teste = None;
        t.recibo = Some(" ".into());
        assert_eq!(situacao(&t, &ok), Situacao::MarcadaSemProva);
        t.recibo = Some("commit abc123".into());
        assert_eq!(situacao(&t, &passaram(&[])), Situacao::Feita);
    }
}
