//! A parte do pacote de método da 34.9 que o ciclo de correção usa:
//!
//! - **interrogate**: um achado só vale com a execução que o prova (comando, saída e código de
//!   saída). Achado sem execução é recusado e fica registrado como recusado.
//! - **show-me-your-work**: cada decisão do ciclo vira uma linha TSV (`ts`, `ciclo`, `fase`,
//!   `decisao`, `porque`, `evidencia`, `resultado`) e uma entrada assinada no livro de evidências
//!   (`zylos-evidence-ledger`, Ed25519 com cadeia de hashes).
//!
//! `arena` e os playbooks de método ficam com a 34.9 completa (crate `zylos-method`).

use std::future::Future;
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Fase do ciclo de correção.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fase {
    Achar,
    Executar,
    Verificar,
    Corrigir,
    Portao,
    Aplicar,
    PosIncidente,
}

impl Fase {
    pub fn nome(self) -> &'static str {
        match self {
            Fase::Achar => "achar",
            Fase::Executar => "executar",
            Fase::Verificar => "verificar",
            Fase::Corrigir => "corrigir",
            Fase::Portao => "portao",
            Fase::Aplicar => "aplicar",
            Fase::PosIncidente => "pos_incidente",
        }
    }
}

/// Uma linha do log de decisões.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decisao {
    pub ts: DateTime<Utc>,
    /// Id do ciclo (o id do incidente).
    pub ciclo: String,
    pub fase: Fase,
    pub decisao: String,
    pub porque: String,
    /// SHA-256 da evidência (saída do comando, conteúdo proposto), quando há.
    pub evidencia: Option<String>,
    pub resultado: String,
    /// Id da entrada no livro, depois de registrada.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entrada: Option<String>,
}

fn sem_tab(s: &str) -> String {
    s.replace(['\t', '\n', '\r'], " ")
}

impl Decisao {
    pub fn nova(
        ciclo: &str,
        fase: Fase,
        decisao: impl Into<String>,
        porque: impl Into<String>,
    ) -> Self {
        Decisao {
            ts: Utc::now(),
            ciclo: ciclo.to_string(),
            fase,
            decisao: decisao.into(),
            porque: porque.into(),
            evidencia: None,
            resultado: String::new(),
            entrada: None,
        }
    }

    pub fn com_evidencia(mut self, conteudo: &str) -> Self {
        self.evidencia = Some(hash(conteudo));
        self
    }

    pub fn resultado(mut self, r: impl Into<String>) -> Self {
        self.resultado = r.into();
        self
    }

    /// Linha TSV canônica (show-me-your-work).
    pub fn linha_tsv(&self) -> String {
        format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}",
            self.ts.to_rfc3339(),
            sem_tab(&self.ciclo),
            self.fase.nome(),
            sem_tab(&self.decisao),
            sem_tab(&self.porque),
            self.evidencia.as_deref().unwrap_or("-"),
            sem_tab(&self.resultado)
        )
    }
}

/// Cabeçalho do TSV.
pub const CABECALHO_TSV: &str = "ts\tciclo\tfase\tdecisao\tporque\tevidencia\tresultado";

/// SHA-256 em hex.
pub fn hash(conteudo: &str) -> String {
    hex::encode(Sha256::digest(conteudo.as_bytes()))
}

/// Onde as decisões ficam registradas.
pub trait Registro: Send + Sync {
    /// Registra e devolve o id da entrada.
    fn registrar(&self, d: &Decisao) -> impl Future<Output = Result<String, String>> + Send;
}

/// Registro em memória (testes e quando o livro está desligado).
#[derive(Debug, Clone, Default)]
pub struct RegistroEmMemoria(pub Arc<Mutex<Vec<Decisao>>>);

impl RegistroEmMemoria {
    pub fn decisoes(&self) -> Vec<Decisao> {
        self.0.lock().map(|v| v.clone()).unwrap_or_default()
    }
}

impl Registro for RegistroEmMemoria {
    async fn registrar(&self, d: &Decisao) -> Result<String, String> {
        let mut v = self
            .0
            .lock()
            .map_err(|_| "registro envenenado".to_string())?;
        v.push(d.clone());
        Ok(format!("memoria:{}", v.len()))
    }
}

/// Registro no livro de evidências: entrada assinada `metodo_decisao`.
#[derive(Clone)]
pub struct RegistroNoLivro {
    pub livro: Arc<zylos_evidence_ledger::EvidenceLedger>,
    pub chaves: Arc<zylos_evidence_ledger::LedgerKeys>,
}

/// Tipo de evidência das decisões do método.
pub const EVIDENCIA_DECISAO: &str = "metodo_decisao";

impl Registro for RegistroNoLivro {
    async fn registrar(&self, d: &Decisao) -> Result<String, String> {
        let req = zylos_evidence_ledger::AppendRequest {
            evidence_type: EVIDENCIA_DECISAO.into(),
            actor: "zylos-documentos".into(),
            description: format!("{}: {}", d.fase.nome(), d.decisao),
            payload: serde_json::to_value(d).map_err(|e| e.to_string())?,
            tags: vec![
                "f33".into(),
                "correcao".into(),
                format!("ciclo:{}", d.ciclo),
                format!("fase:{}", d.fase.nome()),
            ],
        };
        self.livro
            .append(&req, &self.chaves)
            .await
            .map(|e| e.id)
            .map_err(|e| e.to_string())
    }
}

/// Um achado do juiz.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Achado {
    pub titulo: String,
    /// O comando que prova o achado.
    #[serde(default)]
    pub comando: String,
    /// A saída do comando.
    #[serde(default)]
    pub saida: String,
    /// Código de saída; `None` = o comando não rodou.
    #[serde(default)]
    pub codigo: Option<i32>,
}

impl Achado {
    /// Interrogate: só vale com execução.
    pub fn provado(&self) -> bool {
        !self.comando.trim().is_empty() && self.codigo.is_some()
    }
}

/// Separa os achados provados dos recusados.
pub fn interrogar(achados: Vec<Achado>) -> (Vec<Achado>, Vec<Achado>) {
    achados.into_iter().partition(Achado::provado)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn interrogate_recusa_achado_sem_execucao() {
        let (ok, fora) = interrogar(vec![
            Achado {
                titulo: "passo 3 usa binário que não existe".into(),
                comando: "cargo run -p zylos-sandbox --bin pool-status".into(),
                saida: "error: no bin target named `pool-status`".into(),
                codigo: Some(101),
            },
            Achado {
                titulo: "acho que o passo 4 está errado".into(),
                comando: String::new(),
                saida: String::new(),
                codigo: None,
            },
        ]);
        assert_eq!(ok.len(), 1);
        assert_eq!(fora.len(), 1);
        assert!(fora[0].titulo.starts_with("acho"));
    }

    #[test]
    fn tsv_tem_sete_colunas_sem_tab_no_texto() {
        let d = Decisao::nova("inc-1", Fase::Achar, "runbook\tX", "linha\nquebrada")
            .com_evidencia("saida")
            .resultado("ok");
        let l = d.linha_tsv();
        assert_eq!(l.split('\t').count(), CABECALHO_TSV.split('\t').count());
        assert!(l.contains(&hash("saida")));
    }

    #[tokio::test]
    async fn decisao_no_livro_e_assinada_e_encadeada() {
        let livro = zylos_evidence_ledger::EvidenceLedger::open(":memory:")
            .await
            .expect("livro");
        let reg = RegistroNoLivro {
            livro: Arc::new(livro),
            chaves: Arc::new(zylos_evidence_ledger::LedgerKeys::generate()),
        };
        let a = reg
            .registrar(&Decisao::nova(
                "inc-1",
                Fase::Achar,
                "runbook X",
                "maior pontuação",
            ))
            .await
            .expect("registra");
        let b = reg
            .registrar(&Decisao::nova("inc-1", Fase::Executar, "rodou", "SOAR"))
            .await
            .expect("registra");
        assert_ne!(a, b);
        let todas = reg.livro.verify_full_chain().await.expect("cadeia");
        assert_eq!(todas.len(), 2);
        assert!(todas.iter().all(|v| v.valid), "{todas:?}");
        let e = reg.livro.get_entry(&a).await.expect("ler").expect("existe");
        assert_eq!(e.evidence_type, EVIDENCIA_DECISAO);
    }
}
