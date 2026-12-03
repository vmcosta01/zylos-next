//! A porta de entrada: toda mudança da evolução passa por [`Evolucao::propor`], que consulta
//! a autonomia, grava no conhecimento, registra no livro de evidências (F14) ou guarda como
//! proposta para a pessoa aprovar.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::arquivo::{gravar_json, ler_json};
use crate::autonomia::{Acao, Decisao, Politica};
use crate::conhecimento::{Commit, Conhecimento, Mudanca, Origem};
use crate::erro::{ErroEvolucao, Resultado};
use crate::orcamento::{OrcamentoDiario, TETO_PADRAO_USD};

/// Onde as coisas moram.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pastas {
    /// Repositório git do conhecimento (`~/.zylos/conhecimento`).
    pub conhecimento: PathBuf,
    /// Estado fora do git (`~/.zylos/evolucao`): orçamento, contadores, propostas e o
    /// `heldout` do portão, que fica fora da área gravável de propósito.
    pub estado: PathBuf,
}

impl Pastas {
    /// As pastas dentro da casa do zylos (`~/.zylos`).
    pub fn na_casa(casa: &Path) -> Self {
        Self {
            conhecimento: casa.join("conhecimento"),
            estado: casa.join("evolucao"),
        }
    }

    pub fn orcamento(&self) -> PathBuf {
        self.estado.join("orcamento.json")
    }

    pub fn contadores(&self) -> PathBuf {
        self.estado.join("contadores.json")
    }

    pub fn propostas(&self) -> PathBuf {
        self.estado.join("propostas")
    }

    pub fn pauta(&self) -> PathBuf {
        self.estado.join("pauta.json")
    }

    pub fn heldout(&self) -> PathBuf {
        self.estado.join("heldout")
    }
}

/// O que vai para o livro de evidências a cada mudança aplicada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RegistroEvolucao {
    pub commit: String,
    pub motivo: String,
    pub origem: Origem,
    pub acao: Option<String>,
    pub arquivos: Vec<String>,
}

/// Tipo das entradas no livro.
pub const TIPO_EVIDENCIA: &str = "evolucao.mudanca";

/// Quem guarda as evidências. O gateway liga o `zylos-evidence-ledger`.
#[async_trait]
pub trait LivroEvolucao: Send + Sync {
    /// Registra e devolve o id da entrada.
    async fn registrar(&self, r: &RegistroEvolucao) -> Result<String, String>;
}

/// Livro em memória (testes e quem roda sem persistência).
#[derive(Debug, Default)]
pub struct LivroEmMemoria {
    pub entradas: Mutex<Vec<RegistroEvolucao>>,
}

#[async_trait]
impl LivroEvolucao for LivroEmMemoria {
    async fn registrar(&self, r: &RegistroEvolucao) -> Result<String, String> {
        let mut g = self.entradas.lock().unwrap_or_else(|e| e.into_inner());
        g.push(r.clone());
        Ok(format!("mem-{}", g.len()))
    }
}

/// Estado de uma proposta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoProposta {
    Pendente,
    Aprovada,
    Rejeitada,
}

/// Uma mudança esperando a pessoa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Proposta {
    pub id: String,
    pub criada_em: DateTime<Utc>,
    pub acao: Acao,
    pub mudanca: Mudanca,
    pub estado: EstadoProposta,
    #[serde(default)]
    pub decidida_por: Option<String>,
    #[serde(default)]
    pub commit: Option<String>,
}

/// O que aconteceu com um pedido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Desfecho {
    /// Gravada e registrada.
    Aplicada { commit: Commit, evidencia: String },
    /// Nada mudou de fato (o conteúdo já era aquele).
    SemMudanca,
    /// Espera a pessoa.
    Pendente { proposta: String },
    /// Não feita.
    Recusada { motivo: String },
}

/// A evolução.
pub struct Evolucao {
    pastas: Pastas,
    conhecimento: Conhecimento,
    politica: Politica,
    orcamento: OrcamentoDiario,
    livro: Arc<dyn LivroEvolucao>,
}

impl Evolucao {
    /// Abre tudo com o teto padrão (US$ 0,30).
    pub fn abrir(
        pastas: Pastas,
        politica: Politica,
        livro: Arc<dyn LivroEvolucao>,
    ) -> Resultado<Self> {
        Self::abrir_com_teto(pastas, politica, livro, TETO_PADRAO_USD)
    }

    /// Abre com outro teto.
    pub fn abrir_com_teto(
        pastas: Pastas,
        politica: Politica,
        livro: Arc<dyn LivroEvolucao>,
        teto_usd: f64,
    ) -> Resultado<Self> {
        std::fs::create_dir_all(&pastas.estado).map_err(|e| ErroEvolucao::io(&pastas.estado, e))?;
        let conhecimento = Conhecimento::abrir(&pastas.conhecimento)?;
        let orcamento = OrcamentoDiario::abrir(pastas.orcamento(), teto_usd)?;
        Ok(Self {
            pastas,
            conhecimento,
            politica,
            orcamento,
            livro,
        })
    }

    pub fn pastas(&self) -> &Pastas {
        &self.pastas
    }

    pub fn conhecimento(&self) -> &Conhecimento {
        &self.conhecimento
    }

    pub fn orcamento(&self) -> &OrcamentoDiario {
        &self.orcamento
    }

    pub fn politica(&self) -> Politica {
        self.politica
    }

    /// Pede uma mudança. A autonomia decide se aplica, guarda como proposta ou recusa.
    pub async fn propor(&self, acao: Acao, mut mudanca: Mudanca) -> Resultado<Desfecho> {
        mudanca.acao = Some(acao.nome().to_string());
        match self.politica.decidir(acao) {
            Decisao::Recusar { motivo } => {
                tracing::info!(acao = acao.nome(), %motivo, "evolução recusou");
                Ok(Desfecho::Recusada { motivo })
            }
            Decisao::PedirAprovacao => {
                let p = Proposta {
                    id: uuid::Uuid::new_v4().to_string(),
                    criada_em: Utc::now(),
                    acao,
                    mudanca,
                    estado: EstadoProposta::Pendente,
                    decidida_por: None,
                    commit: None,
                };
                self.salvar_proposta(&p)?;
                Ok(Desfecho::Pendente { proposta: p.id })
            }
            Decisao::Aplicar => self.aplicar(&mudanca).await,
        }
    }

    /// Aprova uma proposta pendente: aplica com origem `Aprovada`.
    pub async fn aprovar(&self, id: &str, quem: &str) -> Resultado<Desfecho> {
        let mut p = self.proposta_pendente(id)?;
        let componente = match &p.mudanca.origem {
            Origem::Automatica { componente } => componente.clone(),
            outra => format!("{outra:?}"),
        };
        let mut m = p.mudanca.clone();
        m.origem = Origem::Aprovada {
            componente,
            aprovado_por: quem.to_string(),
        };
        let d = self.aplicar(&m).await?;
        p.estado = EstadoProposta::Aprovada;
        p.decidida_por = Some(quem.to_string());
        if let Desfecho::Aplicada { commit, .. } = &d {
            p.commit = Some(commit.id.clone());
        }
        self.salvar_proposta(&p)?;
        Ok(d)
    }

    /// Rejeita uma proposta pendente (fica guardada como rejeitada, para o proponente não
    /// repetir: 34.20, auditoria de impacto).
    pub fn rejeitar(&self, id: &str, quem: &str) -> Resultado<Proposta> {
        let mut p = self.proposta_pendente(id)?;
        p.estado = EstadoProposta::Rejeitada;
        p.decidida_por = Some(quem.to_string());
        self.salvar_proposta(&p)?;
        Ok(p)
    }

    /// Todas as propostas, das mais novas para as mais velhas.
    pub fn propostas(&self) -> Resultado<Vec<Proposta>> {
        let dir = self.pastas.propostas();
        let mut v = Vec::new();
        let ler = match std::fs::read_dir(&dir) {
            Ok(l) => l,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(v),
            Err(e) => return Err(ErroEvolucao::io(&dir, e)),
        };
        for item in ler {
            let item = item.map_err(|e| ErroEvolucao::io(&dir, e))?;
            let p = item.path();
            if p.extension().is_some_and(|x| x == "json") {
                if let Some(prop) = ler_json::<Proposta>(&p)? {
                    v.push(prop);
                }
            }
        }
        v.sort_by_key(|p| std::cmp::Reverse(p.criada_em));
        Ok(v)
    }

    /// Volta atrás tudo que mudou sozinho desde `desde` e registra cada volta no livro.
    pub async fn desfazer_automaticas(&self, desde: DateTime<Utc>) -> Resultado<Vec<Commit>> {
        let feitos = self.conhecimento.desfazer_automaticas(desde)?;
        for c in &feitos {
            self.registrar(c).await?;
        }
        Ok(feitos)
    }

    /// Volta atrás um commit e registra.
    pub async fn desfazer(&self, id: &str) -> Resultado<Commit> {
        let c = self.conhecimento.desfazer(id)?;
        self.registrar(&c).await?;
        Ok(c)
    }

    async fn aplicar(&self, m: &Mudanca) -> Resultado<Desfecho> {
        match self.conhecimento.gravar(m)? {
            None => Ok(Desfecho::SemMudanca),
            Some(commit) => {
                let evidencia = self.registrar(&commit).await?;
                Ok(Desfecho::Aplicada { commit, evidencia })
            }
        }
    }

    async fn registrar(&self, c: &Commit) -> Resultado<String> {
        let (origem, acao) = match &c.meta {
            Some(m) => (m.origem.clone(), m.acao.clone()),
            None => (Origem::Pessoa, None),
        };
        let r = RegistroEvolucao {
            commit: c.id.clone(),
            motivo: c.motivo.clone(),
            origem,
            acao,
            arquivos: c.arquivos.clone(),
        };
        self.livro.registrar(&r).await.map_err(ErroEvolucao::Livro)
    }

    fn proposta_pendente(&self, id: &str) -> Resultado<Proposta> {
        if uuid::Uuid::parse_str(id).is_err() {
            return Err(ErroEvolucao::PropostaDesconhecida(id.to_string()));
        }
        let caminho = self.pastas.propostas().join(format!("{id}.json"));
        match ler_json::<Proposta>(&caminho)? {
            Some(p) if p.estado == EstadoProposta::Pendente => Ok(p),
            _ => Err(ErroEvolucao::PropostaDesconhecida(id.to_string())),
        }
    }

    fn salvar_proposta(&self, p: &Proposta) -> Resultado<()> {
        gravar_json(&self.pastas.propostas().join(format!("{}.json", p.id)), p)
    }
}
