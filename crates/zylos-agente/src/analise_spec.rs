//! F60.3: conferência de consistência entre spec, tarefas e regras do projeto.
//!
//! Só leitura. `zylos spec analisar` cruza o delta de uma mudança com o `tarefas.md` dela (60.1)
//! e com as regras do projeto (`especificacoes/regras.md`, linhas `- NUNCA <frase>`):
//!
//! 1. **crítico**: cenário acrescentado ou alterado sem tarefa; requisito removido sem tarefa de
//!    remoção;
//! 2. **médio**: tarefa que aponta para algo que não está no delta;
//! 3. **médio**: dois requisitos com o mesmo nome escrito de jeitos diferentes (maiúsculas,
//!    acentos, espaços);
//! 4. **crítico**: texto de requisito ou ENTÃO de cenário que faz o que uma regra NUNCA proíbe.
//!
//! Achado crítico impede começar a programar (`zylos spec analisar` sai com código 2, como o
//! portão da 48.3).

use serde::Serialize;

use crate::especificacao::{Delta, Requisito};
use crate::tarefas_spec::Tarefa;

/// Nível do achado; a ordem das variantes vai do menos para o mais grave.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum Nivel {
    Baixo,
    Medio,
    Critico,
}

impl Nivel {
    pub fn nome(self) -> &'static str {
        match self {
            Nivel::Baixo => "baixo",
            Nivel::Medio => "médio",
            Nivel::Critico => "crítico",
        }
    }
}

/// Uma inconsistência, com o lugar onde ela está.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Achado {
    pub nivel: Nivel,
    /// `especificacoes/<cap>/spec.md › Requisito: X` ou `tarefas.md › T003`.
    pub onde: String,
    pub texto: String,
}

/// As regras `- NUNCA <frase>` do arquivo de regras: (linha, a partir de 1; frase em minúsculas,
/// sem ponto final).
pub fn ler_regras(texto: &str) -> Vec<(usize, String)> {
    texto
        .lines()
        .enumerate()
        .filter_map(|(i, linha)| {
            let item = linha.trim().strip_prefix('-')?.trim();
            let (palavra, frase) = item.split_once(' ')?;
            if !palavra.eq_ignore_ascii_case("nunca") {
                return None;
            }
            let frase = frase.trim().trim_end_matches('.').to_lowercase();
            (!frase.is_empty()).then_some((i + 1, frase))
        })
        .collect()
}

fn onde_requisito(cap: &str, requisito: &str) -> String {
    format!("especificacoes/{cap}/spec.md › Requisito: {requisito}")
}

fn tem_tarefa(tarefas: &[Tarefa], cap: &str, requisito: &str, cenario: Option<&str>) -> bool {
    tarefas
        .iter()
        .any(|t| t.capacidade == cap && t.requisito == requisito && t.cenario.as_deref() == cenario)
}

fn requisitos(d: &Delta) -> impl Iterator<Item = &Requisito> {
    d.acrescenta.iter().chain(&d.altera)
}

fn sem_tarefa(deltas: &[(String, Delta)], tarefas: &[Tarefa], out: &mut Vec<Achado>) {
    for (cap, d) in deltas {
        for r in requisitos(d) {
            for c in &r.cenarios {
                if !tem_tarefa(tarefas, cap, &r.nome, Some(&c.nome)) {
                    out.push(Achado {
                        nivel: Nivel::Critico,
                        onde: onde_requisito(cap, &r.nome),
                        texto: format!("cenário \"{}\" sem tarefa", c.nome),
                    });
                }
            }
        }
        for nome in &d.remove {
            if !tem_tarefa(tarefas, cap, nome, None) {
                out.push(Achado {
                    nivel: Nivel::Critico,
                    onde: onde_requisito(cap, nome),
                    texto: "requisito removido sem tarefa de remoção".into(),
                });
            }
        }
    }
}

/// A tarefa aponta para um cenário do delta, ou para um requisito removido.
fn alvo_existe(deltas: &[(String, Delta)], t: &Tarefa) -> bool {
    deltas
        .iter()
        .filter(|(cap, _)| *cap == t.capacidade)
        .any(|(_, d)| match &t.cenario {
            None => d.remove.contains(&t.requisito),
            Some(cen) => requisitos(d)
                .filter(|r| r.nome == t.requisito)
                .any(|r| r.cenarios.iter().any(|c| &c.nome == cen)),
        })
}

fn sem_requisito(deltas: &[(String, Delta)], tarefas: &[Tarefa], out: &mut Vec<Achado>) {
    for t in tarefas.iter().filter(|t| !alvo_existe(deltas, t)) {
        let mut alvo = format!("{} › {}", t.capacidade, t.requisito);
        if let Some(c) = &t.cenario {
            alvo.push_str(&format!(" › {c}"));
        }
        out.push(Achado {
            nivel: Nivel::Medio,
            onde: format!("tarefas.md › T{:03}", t.numero),
            texto: format!("tarefa aponta para {alvo}, que não está na mudança"),
        });
    }
}

/// Minúsculas, sem acentos e com um espaço só entre palavras.
fn normalizar(nome: &str) -> String {
    let sem_acento: String = nome
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            outro => outro,
        })
        .collect();
    sem_acento.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn nomes_parecidos(deltas: &[(String, Delta)], out: &mut Vec<Achado>) {
    let todos: Vec<(&str, &str)> = deltas
        .iter()
        .flat_map(|(cap, d)| requisitos(d).map(move |r| (cap.as_str(), r.nome.as_str())))
        .collect();
    for (i, (cap, nome)) in todos.iter().enumerate() {
        for (outra_cap, outro) in &todos[i + 1..] {
            if nome != outro && normalizar(nome) == normalizar(outro) {
                out.push(Achado {
                    nivel: Nivel::Medio,
                    onde: onde_requisito(cap, nome),
                    texto: format!(
                        "mesmo nome escrito de outro jeito: \"{outro}\" em {outra_cap}; use um só"
                    ),
                });
            }
        }
    }
}

/// As palavras do texto em minúsculas, separadas por um espaço e com espaço nas pontas, para
/// a frase da regra só casar com palavras inteiras.
fn palavras(texto: &str) -> String {
    let lista: Vec<&str> = texto
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .collect();
    format!(" {} ", lista.join(" ").to_lowercase())
}

fn choques_com_regras(
    deltas: &[(String, Delta)],
    regras: &[(usize, String)],
    out: &mut Vec<Achado>,
) {
    for (cap, d) in deltas {
        for r in requisitos(d) {
            let mut trechos = vec![palavras(&r.texto)];
            trechos.extend(
                r.cenarios
                    .iter()
                    .flat_map(|c| &c.entao)
                    .map(|e| palavras(e)),
            );
            for (linha, frase) in regras {
                let procurada = palavras(frase);
                if trechos.iter().any(|t| t.contains(&procurada)) {
                    out.push(Achado {
                        nivel: Nivel::Critico,
                        onde: onde_requisito(cap, &r.nome),
                        texto: format!("vai contra regras.md linha {linha}: NUNCA {frase}"),
                    });
                }
            }
        }
    }
}

/// Os achados, do mais grave para o menos (na ordem de checagem dentro do mesmo nível).
pub fn analisar(
    deltas: &[(String, Delta)],
    tarefas: &[Tarefa],
    regras: &[(usize, String)],
) -> Vec<Achado> {
    let mut out = Vec::new();
    sem_tarefa(deltas, tarefas, &mut out);
    sem_requisito(deltas, tarefas, &mut out);
    nomes_parecidos(deltas, &mut out);
    choques_com_regras(deltas, regras, &mut out);
    out.sort_by_key(|a| std::cmp::Reverse(a.nivel));
    out
}

/// Há achado crítico: não comece a programar.
pub fn impede_comecar(achados: &[Achado]) -> bool {
    achados.iter().any(|a| a.nivel == Nivel::Critico)
}

/// Uma linha por achado (`[crítico] onde: texto`), ou `sem achados`.
pub fn escrever(achados: &[Achado]) -> String {
    if achados.is_empty() {
        return "sem achados".to_string();
    }
    achados
        .iter()
        .map(|a| format!("[{}] {}: {}", a.nivel.nome(), a.onde, a.texto))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::especificacao::ler_delta;
    use crate::tarefas_spec::gerar;

    fn deltas() -> Vec<(String, Delta)> {
        let a =
            "## ACRESCENTA Requisitos\n### Requisito: Exportar Dados\nO sistema DEVE exportar.\n\
#### Cenário: csv\n- QUANDO pede\n- ENTÃO grava o arquivo\n";
        let b = "## ACRESCENTA Requisitos\n### Requisito: Entrar\nO sistema DEVE validar.\n\
#### Cenário: senha\n- QUANDO entra\n- ENTÃO valida\n## REMOVE Requisitos\n### Requisito: Velho\n";
        vec![("a".into(), ler_delta(a)), ("b".into(), ler_delta(b))]
    }

    #[test]
    fn tarefas_geradas_cobrem_tudo() {
        let ds = deltas();
        let achados = analisar(&ds, &gerar(&ds), &[]);
        assert_eq!(escrever(&achados), "sem achados");
        assert!(!impede_comecar(&achados));
    }

    #[test]
    fn sem_tarefas_cada_cenario_e_remocao_e_critico() {
        let achados = analisar(&deltas(), &[], &[]);
        assert_eq!(
            escrever(&achados),
            "[crítico] especificacoes/a/spec.md › Requisito: Exportar Dados: cenário \"csv\" sem tarefa\n\
[crítico] especificacoes/b/spec.md › Requisito: Entrar: cenário \"senha\" sem tarefa\n\
[crítico] especificacoes/b/spec.md › Requisito: Velho: requisito removido sem tarefa de remoção"
        );
        assert!(impede_comecar(&achados));
    }

    #[test]
    fn tarefa_sem_requisito_e_media_e_vem_depois_do_critico() {
        let ds = deltas();
        let mut tarefas = gerar(&ds);
        tarefas[0].cenario = Some("xml".into());
        let achados = analisar(&ds, &tarefas, &[]);
        let resumo: Vec<(Nivel, &str)> =
            achados.iter().map(|a| (a.nivel, a.onde.as_str())).collect();
        assert_eq!(
            resumo,
            [
                (
                    Nivel::Critico,
                    "especificacoes/a/spec.md › Requisito: Exportar Dados"
                ),
                (Nivel::Medio, "tarefas.md › T001"),
            ]
        );
    }

    #[test]
    fn mesmo_nome_escrito_de_outro_jeito_e_medio() {
        let mut ds = deltas();
        ds[1].1.acrescenta[0].nome = "exportar  dádos".into();
        let achados = analisar(&ds, &gerar(&ds), &[]);
        assert_eq!(achados.len(), 1);
        assert_eq!(achados[0].nivel, Nivel::Medio);
        assert_eq!(
            achados[0].texto,
            "mesmo nome escrito de outro jeito: \"exportar  dádos\" em b; use um só"
        );
    }

    #[test]
    fn regra_nunca_vira_critico() {
        let regras = ler_regras(
            "# Regras\n- NUNCA guardar senha em texto puro.\n- sempre testar\n- Nunca apagar sem backup\n",
        );
        assert_eq!(
            regras,
            [
                (2, "guardar senha em texto puro".to_string()),
                (4, "apagar sem backup".to_string())
            ]
        );
        let mut ds = deltas();
        ds[0].1.acrescenta[0].cenarios[0].entao = vec!["vai guardar senhas em texto puro".into()];
        ds[1].1.acrescenta[0].cenarios[0].entao = vec!["vai Guardar senha em texto puro.".into()];
        let achados = analisar(&ds, &gerar(&ds), &regras);
        assert_eq!(
            escrever(&achados),
            "[crítico] especificacoes/b/spec.md › Requisito: Entrar: vai contra regras.md linha 2: \
NUNCA guardar senha em texto puro"
        );
    }
}
