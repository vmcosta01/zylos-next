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
use crate::vetos::{assinatura, parecida, Veto};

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

    /// Onde ficam os vetos feitos na conversa (38.7).
    pub fn vetos(&self) -> PathBuf {
        self.estado.join("vetos")
    }

    /// Falhas por skill em que a pessoa corrigiu o bot (insumo do orquestrador).
    pub fn falhas(&self) -> PathBuf {
        self.estado.join("falhas")
    }

    /// Checkpoints dos laços de melhoria em andamento (36.9).
    pub fn lacos(&self) -> PathBuf {
        self.estado.join("laco")
    }

    /// Manifesto da superfície editável (36.7): `evolucao/estado/superficie.toml`.
    pub fn superficie(&self) -> PathBuf {
        self.estado.join("superficie.toml")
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

    /// 63.2: freio das janelas de cota. Primeiro grava o `cota.json` com a cota que as
    /// últimas respostas dos provedores informaram (se houver leva recente). Sem o arquivo,
    /// ninguém mede a cota desta instalação e o freio fica solto; com o arquivo, ilegível ou
    /// velho bloqueia, menos a medida automática velha: ela só envelheceu porque ninguém chamou
    /// o provedor desde então, e prender a evolução aí a deixaria presa para sempre.
    pub fn freio_cota(&self) -> crate::cota::Freio {
        self.freio_cota_em(chrono::Utc::now(), &zylos_pensar::limites::ultimas())
    }

    /// [`Self::freio_cota`] com a hora e as levas de cabeçalhos dadas (para testar).
    pub fn freio_cota_em(
        &self,
        agora: chrono::DateTime<chrono::Utc>,
        levas: &[zylos_pensar::limites::Leva],
    ) -> crate::cota::Freio {
        use crate::cota::{
            decidir, gravar, medida_dos_cabecalhos, Medida, MedidorArquivo, MedidorCota, ARQUIVO,
            LIMIAR_PADRAO,
        };
        let caminho = self.pastas.estado.join(ARQUIVO);
        if let Some(m) = medida_dos_cabecalhos(levas, agora) {
            if let Err(e) = gravar(&caminho, &m) {
                tracing::warn!(%e, "não gravei a medida de cota");
            }
        }
        if !caminho.exists() {
            return crate::cota::Freio::Livre;
        }
        let medida = MedidorArquivo {
            caminho: caminho.clone(),
            agora,
        }
        .medir();
        if medida.is_err()
            && std::fs::read(&caminho)
                .ok()
                .and_then(|b| serde_json::from_slice::<Medida>(&b).ok())
                .is_some_and(|m| m.automatica && m.medido_em <= agora)
        {
            return crate::cota::Freio::Livre;
        }
        decidir(medida, LIMIAR_PADRAO)
    }

    pub fn politica(&self) -> Politica {
        self.politica
    }

    /// Pede uma mudança. Antes de qualquer decisão da política, uma proposta automática
    /// consulta os vetos: recusas de propostas e vetos feitos na conversa (38.7, parte H).
    /// Mudança com origem `Pessoa` nunca é barrada: a pessoa manda.
    pub async fn propor(&self, acao: Acao, mut mudanca: Mudanca) -> Resultado<Desfecho> {
        mudanca.acao = Some(acao.nome().to_string());
        if matches!(mudanca.origem, Origem::Automatica { .. }) {
            if let Some(motivo) = self.vetada_por(&mudanca)? {
                tracing::info!(acao = acao.nome(), %motivo, "evolução repropôs ideia vetada");
                return Ok(Desfecho::Recusada { motivo });
            }
        }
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

impl Evolucao {
    /// A pessoa veta uma ideia na conversa (fora do fluxo de propostas). Fica guardado e
    /// passa a ser consultado antes de qualquer proposta automática.
    pub fn vetar_ideia(&self, texto: &str, quem: &str) -> Resultado<String> {
        let v = Veto {
            id: uuid::Uuid::new_v4().to_string(),
            texto: texto.to_string(),
            quem: quem.to_string(),
            quando: Utc::now(),
        };
        gravar_json(&self.pastas.vetos().join(format!("{}.json", v.id)), &v)?;
        Ok(v.id)
    }

    /// Todos os vetos da conversa, das mais novas para as mais velhas.
    pub fn vetos(&self) -> Resultado<Vec<Veto>> {
        let dir = self.pastas.vetos();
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
                if let Some(veto) = ler_json::<Veto>(&p)? {
                    v.push(veto);
                }
            }
        }
        v.sort_by_key(|x| std::cmp::Reverse(x.quando));
        Ok(v)
    }

    /// Retira um veto da conversa. Veto de proposta rejeitada não tem volta: ela fica
    /// no histórico.
    pub fn retirar_veto(&self, id: &str) -> Resultado<()> {
        if uuid::Uuid::parse_str(id).is_err() {
            return Err(ErroEvolucao::PropostaDesconhecida(id.to_string()));
        }
        let caminho = self.pastas.vetos().join(format!("{id}.json"));
        match std::fs::remove_file(&caminho) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                Err(ErroEvolucao::PropostaDesconhecida(id.to_string()))
            }
            Err(e) => Err(ErroEvolucao::io(&caminho, e)),
        }
    }

    /// Consulta os vetos para uma mudança automática. Devolve o motivo em português se
    /// a ideia já foi recusada: ou uma proposta `Rejeitada` parecida (pela assinatura), ou
    /// um veto dito na conversa parecido com o motivo.
    fn vetada_por(&self, m: &Mudanca) -> Resultado<Option<String>> {
        let alvo = assinatura(m);
        // Cada regra com prova tem o arquivo da sua causa: os textos se parecem todos, e recusar
        // uma não pode calar as outras.
        let regra = Origem::automatica(crate::regras_vigor::COMPONENTE);
        // Recusas de propostas.
        for p in self.propostas()? {
            if p.estado != EstadoProposta::Rejeitada {
                continue;
            }
            let mesma_forma = p.mudanca.acao == m.acao && caminhos(&p.mudanca) == caminhos(m);
            let duas_regras = m.origem == regra && p.mudanca.origem == regra;
            if mesma_forma || (!duas_regras && parecida(&assinatura(&p.mudanca), &alvo)) {
                return Ok(Some(motivo_veto(p.criada_em, &p.mudanca.motivo)));
            }
        }
        // Vetos ditos na conversa.
        for v in self.vetos()? {
            if parecida(&v.texto, &m.motivo) {
                return Ok(Some(motivo_veto(v.quando, &v.texto)));
            }
        }
        Ok(None)
    }
}

/// Os caminhos das escritas de uma mudança.
fn caminhos(m: &Mudanca) -> Vec<String> {
    m.escritas.iter().map(|e| e.caminho.clone()).collect()
}

/// Motivo da recusa: data e um trecho do que já foi recusado.
fn motivo_veto(quando: DateTime<Utc>, texto: &str) -> String {
    let trecho: String = texto.chars().take(80).collect();
    format!(
        "ideia parecida já foi vetada em {} (\"{}\")",
        quando.format("%d/%m/%Y"),
        trecho
    )
}
