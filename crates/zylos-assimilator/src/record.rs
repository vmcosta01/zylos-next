//! Gravação do comportamento do original.
//!
//! Cada entrada roda **duas vezes**: se as duas respostas não batem, o caso é instável (hora,
//! número aleatório, ordem de dicionário) e fica fora da gravação com aviso, em vez de virar
//! um caso que nenhum porte consegue passar.
//!
//! Na pasta da skill ficam `recording.json` (casos visíveis, entregues a quem porta) e
//! `heldout.json` (casos de fuzz, que só o portão lê). A impressão digital FNV-1a cobre os dois
//! e as regras HTTP, então qualquer edição à mão é pega pelo portão.

use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::effects::{Efeito, HttpResponseRule};
use crate::fuzz;
use crate::original::Original;
use crate::valor::{canonico, fnv1a};
use crate::{ErroAssimilador, Res};

pub const ARQ_GRAVACAO: &str = "recording.json";
pub const ARQ_HELDOUT: &str = "heldout.json";
const VERSAO: u32 = 1;

/// O que uma chamada devolveu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Resultado {
    Ok { valor: Value },
    Erro { erro: String, mensagem: String },
}

impl Resultado {
    pub fn ok(valor: Value) -> Self {
        Resultado::Ok { valor }
    }
    pub fn erro(erro: &str, mensagem: &str) -> Self {
        Resultado::Erro {
            erro: erro.into(),
            mensagem: mensagem.into(),
        }
    }
    pub fn e_erro(&self) -> bool {
        matches!(self, Resultado::Erro { .. })
    }
}

/// Um caso gravado: entrada, resposta e efeitos, na ordem em que aconteceram.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Case {
    pub id: String,
    pub entrada: Value,
    pub resultado: Resultado,
    #[serde(default)]
    pub efeitos: Vec<Efeito>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Recording {
    pub versao: u32,
    pub skill: String,
    /// O que rodou (vai para a auditoria e para o `drift`).
    pub original: String,
    /// SHA-256 do código de fora no momento da gravação (ver [`crate::entrada`]).
    #[serde(default)]
    pub origem_sha256: Option<String>,
    pub regras_http: Vec<HttpResponseRule>,
    pub cases: Vec<Case>,
    /// Casos de fuzz. Nunca vão para `recording.json`.
    #[serde(skip)]
    pub heldout: Vec<Case>,
    /// Entradas que deram respostas diferentes em duas rodadas.
    #[serde(default)]
    pub instaveis: Vec<Value>,
    pub fingerprint: String,
    pub gravado_em: String,
}

#[derive(Debug, Clone)]
pub struct OpcoesGravacao {
    pub skill: String,
    pub regras_http: Vec<HttpResponseRule>,
    /// Quantos casos de fuzz gerar a partir das entradas dadas.
    pub fuzz: usize,
    pub semente: u64,
    pub origem_sha256: Option<String>,
}

impl OpcoesGravacao {
    pub fn nova(skill: &str) -> Self {
        OpcoesGravacao {
            skill: skill.into(),
            regras_http: Vec::new(),
            fuzz: 16,
            semente: 0x005a_1705,
            origem_sha256: None,
        }
    }
}

/// Roda o original nas entradas dadas e nas geradas por fuzz e grava tudo.
pub fn record(original: &dyn Original, entradas: &[Value], op: &OpcoesGravacao) -> Res<Recording> {
    let mut instaveis = Vec::new();
    let mut cases = Vec::new();
    let mut vistos = std::collections::BTreeSet::new();
    for e in entradas {
        if !vistos.insert(canonico(e)) {
            continue;
        }
        match gravar_um(original, e, &op.regras_http)? {
            Some((r, ef)) => cases.push(Case {
                id: format!("c{:03}", cases.len() + 1),
                entrada: e.clone(),
                resultado: r,
                efeitos: ef,
            }),
            None => instaveis.push(e.clone()),
        }
    }
    let gerados = fuzz::gerar(entradas, op.fuzz, op.semente);
    let mut heldout = Vec::new();
    for e in gerados {
        if !vistos.insert(canonico(&e)) {
            continue;
        }
        match gravar_um(original, &e, &op.regras_http)? {
            Some((r, ef)) => heldout.push(Case {
                id: format!("f{:03}", heldout.len() + 1),
                entrada: e,
                resultado: r,
                efeitos: ef,
            }),
            None => instaveis.push(e),
        }
    }
    let mut rec = Recording {
        versao: VERSAO,
        skill: op.skill.clone(),
        original: original.descricao(),
        origem_sha256: op.origem_sha256.clone(),
        regras_http: op.regras_http.clone(),
        cases,
        heldout,
        instaveis,
        fingerprint: String::new(),
        gravado_em: chrono::Utc::now().to_rfc3339(),
    };
    rec.fingerprint = rec.calcular_fingerprint();
    Ok(rec)
}

fn gravar_um(
    original: &dyn Original,
    entrada: &Value,
    regras: &[HttpResponseRule],
) -> Res<Option<(Resultado, Vec<Efeito>)>> {
    let (r1, e1) = original.executar(entrada, regras)?;
    let (r2, e2) = original.executar(entrada, regras)?;
    let estavel =
        crate::diff::resultados_iguais(&r1, &r2, true) && crate::diff::efeitos_iguais(&e1, &e2);
    Ok(estavel.then(|| (r1, e1.iter().map(Efeito::normalizado).collect())))
}

impl Recording {
    /// Todos os casos gravados deram erro: quase sempre é o programa que nem começou (script ou
    /// módulo que não foi junto), e não o comportamento da skill.
    pub fn tudo_falhou(&self) -> bool {
        let mut casos = self.cases.iter().chain(&self.heldout).peekable();
        casos.peek().is_some() && casos.all(|c| c.resultado.e_erro())
    }

    pub fn calcular_fingerprint(&self) -> String {
        let corpo = serde_json::json!({
            "skill": self.skill,
            "regras_http": self.regras_http,
            "cases": self.cases,
            "heldout": self.heldout,
        });
        fnv1a(canonico(&corpo).as_bytes())
    }

    pub fn integra(&self) -> bool {
        self.fingerprint == self.calcular_fingerprint()
    }

    pub fn tem_caso_de_erro(&self) -> bool {
        self.cases
            .iter()
            .chain(&self.heldout)
            .any(|c| c.resultado.e_erro())
    }

    pub fn tem_efeito(&self) -> bool {
        self.cases
            .iter()
            .chain(&self.heldout)
            .any(|c| !c.efeitos.is_empty())
    }

    /// Grava `recording.json` e `heldout.json` na pasta da skill.
    pub fn salvar(&self, pasta: &Path) -> Res<()> {
        std::fs::create_dir_all(pasta)?;
        std::fs::write(
            pasta.join(ARQ_GRAVACAO),
            serde_json::to_string_pretty(self)?,
        )?;
        std::fs::write(
            pasta.join(ARQ_HELDOUT),
            serde_json::to_string_pretty(&self.heldout)?,
        )?;
        Ok(())
    }

    pub fn carregar(pasta: &Path) -> Res<Recording> {
        let mut rec: Recording =
            serde_json::from_str(&std::fs::read_to_string(pasta.join(ARQ_GRAVACAO))?)?;
        if rec.versao != VERSAO {
            return Err(ErroAssimilador::Gravacao(format!(
                "versão {} não suportada",
                rec.versao
            )));
        }
        let h = pasta.join(ARQ_HELDOUT);
        if h.exists() {
            rec.heldout = serde_json::from_str(&std::fs::read_to_string(h)?)?;
        }
        Ok(rec)
    }
}

/// O original mudou desde a gravação? Roda de novo os casos e lista o que não bate mais.
pub fn drift(original: &dyn Original, rec: &Recording) -> Res<Vec<crate::diff::Mismatch>> {
    let mut saida = Vec::new();
    for (conjunto, casos) in [
        (crate::diff::Conjunto::Gravado, &rec.cases),
        (crate::diff::Conjunto::Fuzz, &rec.heldout),
    ] {
        for c in casos {
            let (r, ef) = original.executar(&c.entrada, &rec.regras_http)?;
            let ef: Vec<Efeito> = ef.iter().map(Efeito::normalizado).collect();
            saida.extend(crate::diff::comparar_caso(c, conjunto, &r, &ef, true));
        }
    }
    Ok(saida)
}
