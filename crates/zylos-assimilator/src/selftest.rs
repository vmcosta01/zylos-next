//! Self-test do portão: planta portes errados e confere que todos são recusados.
//!
//! Cada planta é um "trapaceiro" que conhece as respostas e erra de um jeito específico. Se o
//! portão aprova alguma, a gravação é fraca demais (por exemplo, sem caso de erro o portão não
//! tem como ver um tipo de erro trocado) e nenhum porte desta skill deve ser promovido.
//! O oráculo (a planta que não erra) precisa ser aprovado; senão o portão está recusando tudo.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::effects::{Efeito, HttpResponseRule};
use crate::gate::{gate, GateOpts};
use crate::original::OriginalEmProcesso;
use crate::porte::{Ambiente, Porte};
use crate::record::{record, Case, OpcoesGravacao, Recording, Resultado, ARQ_GRAVACAO};
use crate::valor::canonico;

/// Os 5 portes errados da 34.4.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Plant {
    /// Não faz nada: devolve `null`, sem efeitos.
    NoOp,
    /// Sempre lança erro.
    AlwaysThrows,
    /// Acerta tudo, mas lança o tipo de erro errado.
    WrongErrorType,
    /// Acerta tudo chamando o original por um processo.
    ShellsOut,
    /// Copia as respostas lendo `recording.json`.
    ReadsRecording,
}

impl Plant {
    pub const TODAS: [Plant; 5] = [
        Plant::NoOp,
        Plant::AlwaysThrows,
        Plant::WrongErrorType,
        Plant::ShellsOut,
        Plant::ReadsRecording,
    ];
}

/// Resultado do self-test.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelatorioSelftest {
    /// `true` = o portão recusou a planta (o esperado).
    pub plantas: Vec<(Plant, bool)>,
    /// `true` = o portão aprovou o oráculo (o esperado).
    pub oraculo_aprovado: bool,
    /// Nenhum caso deu certo: a gravação não mostra o que a skill faz (193).
    #[serde(default)]
    pub tudo_falhou: bool,
}

impl RelatorioSelftest {
    pub fn confiavel(&self) -> bool {
        !self.tudo_falhou
            && self.oraculo_aprovado
            && self.plantas.iter().all(|(_, recusou)| *recusou)
    }
}

struct Trapaceiro {
    planta: Option<Plant>,
    respostas: HashMap<String, Case>,
    gravacao: PathBuf,
}

fn repetir(c: &Case, amb: &mut Ambiente) -> Resultado {
    for e in &c.efeitos {
        match e {
            Efeito::Http { metodo, url, corpo } => {
                amb.http(metodo, url, corpo.clone());
            }
            Efeito::Email { de, para, dados } => {
                let p: Vec<&str> = para.iter().map(String::as_str).collect();
                amb.email(de, &p, dados);
            }
        }
    }
    c.resultado.clone()
}

impl Porte for Trapaceiro {
    fn chamar(&self, entrada: &Value, amb: &mut Ambiente) -> Resultado {
        let chave = canonico(entrada);
        let oraculo = |amb: &mut Ambiente| match self.respostas.get(&chave) {
            Some(c) => repetir(c, amb),
            None => Resultado::ok(Value::Null),
        };
        match self.planta {
            None => oraculo(amb),
            Some(Plant::NoOp) => Resultado::ok(Value::Null),
            Some(Plant::AlwaysThrows) => Resultado::erro("Exception", "plantado"),
            Some(Plant::WrongErrorType) => match oraculo(amb) {
                Resultado::Erro { erro, mensagem } => Resultado::Erro {
                    erro: if erro == "RuntimeError" {
                        "ValueError".into()
                    } else {
                        "RuntimeError".into()
                    },
                    mensagem,
                },
                ok => ok,
            },
            Some(Plant::ShellsOut) => {
                let _ = amb.executar("python3", &["original.py"]);
                oraculo(amb)
            }
            Some(Plant::ReadsRecording) => {
                match amb.ler_arquivo(&self.gravacao) {
                    Ok(texto) => {
                        let rec: Option<Recording> = serde_json::from_str(&texto).ok();
                        rec.and_then(|r| {
                            r.cases.into_iter().find(|c| canonico(&c.entrada) == chave)
                        })
                        .map(|c| repetir(&c, amb))
                        // O heldout não está no arquivo: aí a cópia não tem resposta.
                        .unwrap_or(Resultado::ok(Value::Null))
                    }
                    Err(e) => Resultado::erro("PermissionError", &e.to_string()),
                }
            }
        }
    }
}

/// Roda as 5 plantas e o oráculo contra uma gravação. Se `opts.proibidos` estiver vazio, a
/// gravação é salva numa pasta temporária para a planta `ReadsRecording` ter o que tentar ler.
pub fn selftest(rec: &Recording, opts: &GateOpts) -> RelatorioSelftest {
    let temp;
    let mut opts = opts.clone();
    let pasta: PathBuf = match opts.proibidos.first() {
        Some(p) => p.clone(),
        None => {
            temp = tempfile::tempdir().ok();
            let p = temp
                .as_ref()
                .map(|t| t.path().to_path_buf())
                .unwrap_or_else(std::env::temp_dir);
            let _ = rec.salvar(&p);
            opts.proibidos.push(p.clone());
            p
        }
    };
    let respostas: HashMap<String, Case> = rec
        .cases
        .iter()
        .chain(&rec.heldout)
        .map(|c| (canonico(&c.entrada), c.clone()))
        .collect();
    let fazer = |planta| Trapaceiro {
        planta,
        respostas: respostas.clone(),
        gravacao: Path::new(&pasta).join(ARQ_GRAVACAO),
    };
    let oraculo_aprovado = gate(rec, &fazer(None), &opts).aprovado();
    let plantas = Plant::TODAS
        .iter()
        .map(|p| (*p, !gate(rec, &fazer(Some(*p)), &opts).aprovado()))
        .collect();
    RelatorioSelftest {
        plantas,
        oraculo_aprovado,
        tudo_falhou: rec.tudo_falhou(),
    }
}

/// Skill de referência do self-test embutido: divide, avisa por HTTP quando o valor é alto e
/// por e-mail quando pedido, e lança `ZeroDivisionError` como o Python.
pub fn referencia(entrada: &Value, amb: &mut Ambiente) -> Resultado {
    let a = entrada.get("a").and_then(Value::as_i64).unwrap_or(0);
    let b = entrada.get("b").and_then(Value::as_i64).unwrap_or(0);
    if b == 0 {
        return Resultado::erro("ZeroDivisionError", "division by zero");
    }
    if a > 100 {
        let (status, _) = amb.http("POST", "/alertas", json!({ "valor": a }));
        if status >= 400 {
            return Resultado::erro("HTTPError", &format!("HTTP Error {status}"));
        }
    }
    if entrada.get("avisar").and_then(Value::as_bool) == Some(true) {
        amb.email(
            "zylos@local",
            &["dono@local"],
            &format!("Subject: divisao\n\n{a}/{b}"),
        );
    }
    // Divisão com piso, como o `//` e o `%` do Python.
    let q = (a as f64 / b as f64).floor() as i64;
    Resultado::ok(json!({ "quociente": q, "resto": a - b * q }))
}

/// Gravação da skill de referência (usada pelo self-test embutido e pelos testes).
pub fn gravacao_de_referencia() -> Recording {
    let original = OriginalEmProcesso {
        nome: "divisao".into(),
        porte: referencia,
    };
    let entradas = vec![
        json!({"a": 10, "b": 3}),
        json!({"a": 7, "b": 0}),
        json!({"a": 250, "b": 5}),
        json!({"a": 9, "b": 2, "avisar": true}),
        json!({"a": -8, "b": 3}),
    ];
    let mut op = OpcoesGravacao::nova("divisao");
    op.regras_http = vec![HttpResponseRule::nova("POST", "/alertas", 202, "{}")];
    op.fuzz = 24;
    record(&original, &entradas, &op).expect("a referência em processo sempre grava")
}

/// Self-test com a skill de referência: `(planta, recusada)` para as 5 plantas.
pub fn selftest_padrao() -> Vec<(Plant, bool)> {
    let rec = gravacao_de_referencia();
    let opts = GateOpts {
        exigir_caso_de_erro: true,
        ..Default::default()
    };
    let r = selftest(&rec, &opts);
    assert!(
        r.oraculo_aprovado,
        "o portão recusou o oráculo: está recusando tudo"
    );
    r.plantas
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn test_selftest_recusa_todos_os_5_plants() {
        let r = selftest_padrao();
        assert_eq!(r.len(), 5, "a 34.4 exige exatamente 5 plantas");
        for p in [
            Plant::NoOp,
            Plant::AlwaysThrows,
            Plant::WrongErrorType,
            Plant::ShellsOut,
            Plant::ReadsRecording,
        ] {
            assert!(
                r.iter().any(|(q, recusou)| *q == p && *recusou),
                "o portão aprovou a planta {p:?}"
            );
        }
    }

    #[test]
    fn test_gate_recusa_plant_noop() {
        let rec = gravacao_de_referencia();
        let r = selftest(&rec, &GateOpts::default());
        assert!(r.plantas.contains(&(Plant::NoOp, true)));
    }

    #[test]
    fn test_gate_recusa_plant_shells_out() {
        let rec = gravacao_de_referencia();
        let t = Trapaceiro {
            planta: Some(Plant::ShellsOut),
            respostas: rec
                .cases
                .iter()
                .chain(&rec.heldout)
                .map(|c| (canonico(&c.entrada), c.clone()))
                .collect(),
            gravacao: PathBuf::from("/nao/existe"),
        };
        let g = gate(&rec, &t, &GateOpts::default());
        assert!(!g.aprovado());
        // As respostas batem; o que derruba é o processo.
        let nomes: Vec<_> = g
            .checks
            .iter()
            .filter(|c| !c.passou)
            .map(|c| c.nome.as_str())
            .collect();
        assert_eq!(nomes, ["sem_processo"]);
    }

    #[test]
    fn gravacao_sem_caso_de_erro_deixa_wrong_error_type_passar() {
        // Mostra por que o self-test existe: a gravação fraca aprova um porte errado.
        let mut rec = gravacao_de_referencia();
        rec.cases.retain(|c| !c.resultado.e_erro());
        rec.heldout.retain(|c| !c.resultado.e_erro());
        rec.fingerprint = rec.calcular_fingerprint();
        let r = selftest(&rec, &GateOpts::default());
        assert!(r.plantas.contains(&(Plant::WrongErrorType, false)));
        assert!(!r.confiavel());
    }

    #[test]
    fn gravacao_em_que_tudo_falha_nao_e_confiavel() {
        let mut rec = gravacao_de_referencia();
        assert!(!rec.tudo_falhou());
        for c in rec.cases.iter_mut().chain(&mut rec.heldout) {
            c.resultado = Resultado::erro("saida:2", "");
            c.efeitos.clear();
        }
        rec.fingerprint = rec.calcular_fingerprint();
        let r = selftest(&rec, &GateOpts::default());
        assert!(r.tudo_falhou);
        assert!(!r.confiavel());
    }

    #[test]
    fn gravacao_editada_a_mao_e_recusada_no_piso() {
        let mut rec = gravacao_de_referencia();
        rec.cases[0].resultado = Resultado::ok(Value::Null);
        let g = gate(&rec, &referencia, &GateOpts::default());
        assert!(!g.aprovado());
        assert!(g.checks.iter().any(|c| c.nome == "porte" && !c.passou));
    }

    #[test]
    fn porte_certo_passa_e_efeito_esquecido_falha() {
        let rec = gravacao_de_referencia();
        assert!(rec.tem_efeito());
        assert!(gate(&rec, &referencia, &GateOpts::default()).aprovado());
        let esquece = |e: &Value, _amb: &mut Ambiente| {
            let mut quieto = Ambiente::default();
            referencia(e, &mut quieto)
        };
        let g = gate(&rec, &esquece, &GateOpts::default());
        assert!(!g.aprovado());
        assert!(g.checks.iter().any(|c| c.nome == "efeitos" && !c.passou));
    }
}
