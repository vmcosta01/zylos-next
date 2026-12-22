//! F52.2: detectores sem modelo. Dos passos `codigo.executar*` em bash (fora de programa)
//! saem candidatos a fato do projeto (F52.1): programa ausente, forma de comando que falhou
//! × forma que funcionou como digitada, grafia de teste, host recusado e variável de ambiente
//! ausente. Cada candidato traz um [`Detector`] (trechos de texto) que o zylos confere depois
//! sem chamar modelo. Os candidatos nunca corrigem comando sozinhos, e a falha do código
//! testado (assert, panic, traceback) não vira fato. Ideias do TokenEconomizer (Microsoft,
//! MIT); nada copiado.

use std::collections::BTreeSet;
use std::sync::OnceLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::tipos::{Execucao, TipoPasso};

/// Texto máximo de um fato candidato.
pub const MAX_TEXTO: usize = 120;

/// O tipo de fato que o detector achou.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tipo {
    ComandoAlternativo,
    GrafiaDeTeste,
    VariavelAmbiente,
    HostRecusado,
    FerramentaAusente,
}

/// Trechos (em minúsculas) que o zylos confere sem modelo: `falha` aparece no comando ou no
/// erro de uma chamada que o fato teria evitado; `sucesso` é a forma que funcionou.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Detector {
    pub falha: String,
    pub sucesso: Option<String>,
}

/// Um fato candidato.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Candidato {
    pub tipo: Tipo,
    /// Fato curto e descritivo (nunca manda pular verificação), até [`MAX_TEXTO`] caracteres.
    pub texto: String,
    /// Chave estável entre execuções (ex.: `comando:pytest->python -m pytest`).
    pub chave: String,
    pub detector: Detector,
}

const AUSENTE: &[&str] = &[
    "command not found",
    "not recognized",
    "no module named",
    "não encontrado",
    "not found",
];
const HOST: &[&str] = &[
    "host not in allowlist",
    "could not resolve host",
    "connection refused",
    "403",
];
const VARIAVEL: &[&str] = &["environment variable", "variável de ambiente", "not set"];
const SEM_TESTES: &[&str] = &[
    "no tests ran",
    "no test files",
    "no tests found",
    "0 passed",
    "not found: ",
];
const CODIGO: &[&str] = &["assert", "failed", "panicked", "traceback"];

fn re_host() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"[a-z0-9-]+(?:\.[a-z0-9-]+)*\.[a-z]{2,}").expect("regex fixa"))
}

fn re_variavel() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\b[A-Z][A-Z0-9_]{2,}\b").expect("regex fixa"))
}

/// Uma chamada bash como os detectores a veem.
struct Bash {
    comando: String,
    programa: String,
    erro: bool,
    /// Texto do erro como veio (a variável de ambiente precisa das maiúsculas).
    texto: String,
}

fn chamadas(e: &Execucao) -> Vec<Bash> {
    e.passos
        .iter()
        .filter(|p| p.tipo == TipoPasso::Ferramenta && p.detalhe["pai"].is_null())
        .filter_map(|p| {
            let d = &p.detalhe;
            if !d["nome"].as_str()?.starts_with("codigo.executar")
                || d["argumentos"]["linguagem"].as_str() != Some("bash")
            {
                return None;
            }
            let comando: String = d["argumentos"]["codigo"]
                .as_str()?
                .lines()
                .map(str::trim)
                .find(|l| !l.is_empty())?
                .chars()
                .take(MAX_TEXTO)
                .collect();
            let programa = comando.split_whitespace().next()?.to_string();
            Some(Bash {
                programa,
                erro: d["erro"].as_bool().unwrap_or(false),
                texto: d["erro_texto"].as_str().unwrap_or("").to_string(),
                comando,
            })
        })
        .collect()
}

fn tem(t: &str, marcas: &[&str]) -> bool {
    marcas.iter().any(|m| t.contains(m))
}

fn cortar(t: String) -> String {
    t.chars().take(MAX_TEXTO).collect()
}

/// Depois da falha, um sucesso que usa o programa como argumento (`python -m pytest`) ou
/// repete o alvo do comando falho (as palavras depois do programa, se não forem triviais).
fn alternativa(falho: &Bash, depois: &[Bash]) -> Option<String> {
    let resto = falho.comando[falho.programa.len()..].trim();
    depois
        .iter()
        .filter(|c| !c.erro && c.programa != falho.programa)
        .find(|c| {
            c.comando.split_whitespace().any(|p| p == falho.programa)
                || (resto.len() >= 4 && c.comando.contains(resto))
        })
        .map(|c| c.comando.clone())
}

/// Os candidatos a fato de uma execução, sem repetir chave, em ordem de chave.
pub fn detectar(e: &Execucao) -> Vec<Candidato> {
    let cs = chamadas(e);
    let mut vistos = BTreeSet::new();
    let mut v = Vec::new();
    let mut por = |tipo, texto: String, chave: String, falha: String, sucesso: Option<String>| {
        if vistos.insert(chave.clone()) {
            v.push(Candidato {
                tipo,
                texto: cortar(texto),
                chave,
                detector: Detector { falha, sucesso },
            });
        }
    };
    for (i, c) in cs.iter().enumerate() {
        let t = c.texto.to_lowercase();
        if !c.erro || t.is_empty() {
            continue;
        }
        let ambiente =
            tem(&t, AUSENTE) || tem(&t, HOST) || tem(&t, VARIAVEL) || tem(&t, SEM_TESTES);
        let do_ambiente = tem(&t, AUSENTE) || tem(&t, HOST) || tem(&t, VARIAVEL);
        // "0 passed" junto de "failed" é teste que falhou, não grafia errada.
        if !ambiente || (tem(&t, CODIGO) && !do_ambiente) {
            // Falha do código testado: assunto da tarefa, não do ambiente.
            continue;
        }
        let depois = &cs[i + 1..];
        if tem(&t, HOST) {
            if let Some(h) = re_host().find(&t) {
                let h = h.as_str();
                por(
                    Tipo::HostRecusado,
                    format!("o host {h} é recusado aqui"),
                    format!("host:{h}"),
                    h.to_string(),
                    None,
                );
                continue;
            }
        }
        if tem(&t, VARIAVEL) {
            if let Some(var) = re_variavel().find(&c.texto) {
                let var = var.as_str();
                por(
                    Tipo::VariavelAmbiente,
                    format!("a variável {var} não está definida aqui"),
                    format!("variavel:{var}"),
                    var.to_lowercase(),
                    None,
                );
                continue;
            }
        }
        if tem(&t, SEM_TESTES) {
            let ok = depois
                .iter()
                .find(|d| !d.erro && d.programa == c.programa && d.comando != c.comando);
            if let Some(ok) = ok {
                por(
                    Tipo::GrafiaDeTeste,
                    format!(
                        "testes: {} não acha testes; funcionou: {}",
                        c.comando, ok.comando
                    ),
                    format!("testes:{}->{}", c.comando, ok.comando),
                    c.comando.to_lowercase(),
                    Some(ok.comando.to_lowercase()),
                );
                continue;
            }
        }
        if tem(&t, AUSENTE) && t.contains(&c.programa.to_lowercase()) {
            let p = &c.programa;
            match alternativa(c, depois) {
                Some(ok) => por(
                    Tipo::ComandoAlternativo,
                    format!("{} falha aqui ({p} ausente); funcionou: {ok}", c.comando),
                    format!("comando:{p}->{ok}"),
                    p.to_lowercase(),
                    Some(ok.to_lowercase()),
                ),
                None => por(
                    Tipo::FerramentaAusente,
                    format!("{p} não está instalado aqui"),
                    format!("ausente:{p}"),
                    p.to_lowercase(),
                    None,
                ),
            }
        }
    }
    v.sort_by(|a, b| a.chave.cmp(&b.chave));
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn exec(passos: &[Value]) -> Execucao {
        let mut e = Execucao::nova(crate::PedidoExecucao {
            bot: "b".into(),
            sistema: String::new(),
            tarefa: "t".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        });
        for d in passos {
            let i = e.novo_passo(TipoPasso::Ferramenta, d.clone());
            e.fechar_passo(i);
        }
        e
    }

    fn bash(codigo: &str, erro: Option<&str>) -> Value {
        let mut d = json!({
            "nome": "codigo.executar",
            "argumentos": {"linguagem": "bash", "codigo": codigo},
            "erro": erro.is_some(),
        });
        if let Some(t) = erro {
            d["erro_texto"] = json!(t);
        }
        d
    }

    #[test]
    fn pytest_ausente_e_python_m_pytest_ok_vira_um_fato() {
        let e = exec(&[
            bash("pytest tests/", Some("bash: pytest: command not found")),
            bash("python -m pytest tests/", None),
        ]);
        let v = detectar(&e);
        assert_eq!(v.len(), 1, "{v:?}");
        assert_eq!(v[0].tipo, Tipo::ComandoAlternativo);
        assert_eq!(v[0].chave, "comando:pytest->python -m pytest tests/");
        assert_eq!(v[0].detector.falha, "pytest");
        assert!(v[0].texto.chars().count() <= MAX_TEXTO);
    }

    #[test]
    fn ausente_sem_alternativa() {
        let e = exec(&[bash("rg foo", Some("bash: rg: command not found"))]);
        let v = detectar(&e);
        assert_eq!(v[0].tipo, Tipo::FerramentaAusente);
        assert_eq!(v[0].texto, "rg não está instalado aqui");
    }

    #[test]
    fn falha_do_codigo_testado_nao_vira_fato() {
        let e = exec(&[
            bash(
                "cargo test",
                Some("thread 'x' panicked: assertion failed: a == b"),
            ),
            bash(
                "pytest",
                Some("FAILED tests/test_a.py::test_x - AssertionError"),
            ),
        ]);
        assert!(detectar(&e).is_empty());
    }

    #[test]
    fn host_recusado_e_variavel() {
        let e = exec(&[
            bash(
                "curl https://api.exemplo.com/x",
                Some("curl: (6) Could not resolve host: api.exemplo.com"),
            ),
            bash("./rodar.sh", Some("erro: CHAVE_DE_TESTE is not set")),
        ]);
        let v = detectar(&e);
        let tipos: Vec<_> = v.iter().map(|c| c.tipo).collect();
        assert!(tipos.contains(&Tipo::HostRecusado), "{v:?}");
        assert!(tipos.contains(&Tipo::VariavelAmbiente), "{v:?}");
        assert!(v.iter().any(|c| c.texto.contains("CHAVE_DE_TESTE")));
    }

    #[test]
    fn grafia_de_teste() {
        let e = exec(&[
            bash(
                "cargo test nome_errado",
                Some("running 0 tests\nno tests found"),
            ),
            bash("cargo test -p zylos-agente nome", None),
        ]);
        let v = detectar(&e);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].tipo, Tipo::GrafiaDeTeste);
    }

    #[test]
    fn nao_repete_chave() {
        let e = exec(&[
            bash("pytest", Some("bash: pytest: command not found")),
            bash("pytest", Some("bash: pytest: command not found")),
            bash("python -m pytest", None),
        ]);
        assert_eq!(detectar(&e).len(), 1);
    }

    #[test]
    fn chamadas_de_programa_e_outras_linguagens_ficam_fora() {
        let mut d = bash("pytest", Some("bash: pytest: command not found"));
        d["pai"] = json!("p1");
        let py = json!({"nome": "codigo.executar", "argumentos": {"linguagem": "python", "codigo": "import x"}, "erro": true, "erro_texto": "No module named x"});
        assert!(detectar(&exec(&[d, py])).is_empty());
    }
}
