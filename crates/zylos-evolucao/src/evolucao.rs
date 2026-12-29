//! A porta de entrada: toda mudança da evolução passa por [`Evolucao::propor`], que consulta
//! a autonomia, grava no conhecimento, registra no livro de evidências (F14) ou guarda como
//! proposta para a pessoa aprovar.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::aceitacao::{avaliar, impressao, Candidato, Veredito, Vigente};
use crate::arquivo::{gravar_json, ler_json};
use crate::autonomia::{Acao, Decisao, Politica};
use crate::conhecimento::{Commit, Conhecimento, Conteudo, Escrita, Mudanca, Origem};
use crate::erro::{ErroEvolucao, Resultado};
use crate::memoria::texto_da_linha;
use crate::orcamento::{OrcamentoDiario, TETO_PADRAO_USD};
use crate::revisor::Revisor;
use crate::vetos::{self, assinatura, mesmo_texto, parecida, Veto};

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
    /// Veio do portão de aceitação (F39.7): a recusa vale só para as linhas dela.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub do_portao: bool,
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
    pub async fn propor(&self, acao: Acao, mudanca: Mudanca) -> Resultado<Desfecho> {
        self.propor_com_confianca(acao, mudanca, None).await
    }

    /// O mesmo que [`Evolucao::propor`], com um modelo para dizer se a mudança repete uma ideia
    /// recusada, mesmo com outras palavras (38.7). Só pergunta quando há ideia recusada, dentro do
    /// teto do dia; sem modelo ou sem resposta, vale a comparação por palavras.
    pub async fn propor_julgando(
        &self,
        acao: Acao,
        mudanca: Mudanca,
        juiz: Option<&Revisor>,
    ) -> Resultado<Desfecho> {
        self.propor_por_dentro(acao, mudanca, None, juiz).await
    }

    /// O mesmo que [`Evolucao::propor`], dizendo a confiança (0 a 1) de quem propõe. Só pesa nas
    /// linhas de memória que passam pelo portão de aceitação (F39.7).
    pub async fn propor_com_confianca(
        &self,
        acao: Acao,
        mudanca: Mudanca,
        confianca: Option<f64>,
    ) -> Resultado<Desfecho> {
        self.propor_por_dentro(acao, mudanca, confianca, None).await
    }

    async fn propor_por_dentro(
        &self,
        acao: Acao,
        mut mudanca: Mudanca,
        confianca: Option<f64>,
        juiz: Option<&Revisor>,
    ) -> Resultado<Desfecho> {
        mudanca.acao = Some(acao.nome().to_string());
        let automatica = matches!(mudanca.origem, Origem::Automatica { .. });
        if automatica {
            if let Some(motivo) = self.vetada_por(&mudanca, juiz).await? {
                tracing::info!(acao = acao.nome(), %motivo, "evolução repropôs ideia vetada");
                return Ok(Desfecho::Recusada { motivo });
            }
        }
        match self.politica.decidir(acao) {
            Decisao::Recusar { motivo } => {
                tracing::info!(acao = acao.nome(), %motivo, "evolução recusou");
                Ok(Desfecho::Recusada { motivo })
            }
            Decisao::PedirAprovacao => self.guardar_pendente(acao, mudanca, false),
            Decisao::Aplicar if automatica => {
                let triagem = self.triar(mudanca, confianca)?;
                let pendente = match triagem.revisar {
                    Some(m) => Some(self.guardar_pendente(acao, m, true)?),
                    None => None,
                };
                match (triagem.aplicar, pendente) {
                    (Some(m), _) => self.aplicar(&m).await,
                    (None, Some(d)) => Ok(d),
                    (None, None) => Ok(Desfecho::SemMudanca),
                }
            }
            Decisao::Aplicar => self.aplicar(&mudanca).await,
        }
    }

    fn guardar_pendente(
        &self,
        acao: Acao,
        mudanca: Mudanca,
        do_portao: bool,
    ) -> Resultado<Desfecho> {
        let p = Proposta {
            id: uuid::Uuid::new_v4().to_string(),
            criada_em: Utc::now(),
            acao,
            mudanca,
            estado: EstadoProposta::Pendente,
            decidida_por: None,
            commit: None,
            do_portao,
        };
        self.salvar_proposta(&p)?;
        Ok(Desfecho::Pendente { proposta: p.id })
    }

    /// Portão de aceitação (F39.7): separa o que entra sozinho do que espera a pessoa. Só olha as
    /// linhas de lista que uma escrita acrescenta em `memoria/**/*.md`; o resto passa direto.
    fn triar(&self, m: Mudanca, confianca: Option<f64>) -> Resultado<Triagem> {
        let (mut aplicar, mut revisar) = (Vec::new(), Vec::new());
        let mut motivos: Vec<String> = Vec::new();
        for e in &m.escritas {
            if !e_memoria(&e.caminho) {
                aplicar.push(e.clone());
                continue;
            }
            let atual = self.conhecimento.ler(&e.caminho)?.unwrap_or_default();
            // `resto`: o que a escrita põe depois do texto atual; `None` quando ela o reescreve.
            let (final_, resto) = match &e.conteudo {
                Conteudo::Texto { texto } => (texto.as_str(), texto.strip_prefix(atual.as_str())),
                Conteudo::Acrescentar { texto } => (texto.as_str(), Some(texto.as_str())),
                _ => {
                    aplicar.push(e.clone());
                    continue;
                }
            };
            let atuais = linhas_lista(&atual);
            let finais = linhas_lista(final_);
            let novas: Vec<&str> = finais
                .iter()
                .copied()
                .filter(|l| !atuais.contains(l))
                .collect();
            if novas.is_empty() {
                aplicar.push(e.clone());
                continue;
            }
            // Linha que a reescrita tirou não conta: trocá-la por uma parecida é atualização.
            let mantidas = atuais
                .iter()
                .copied()
                .filter(|l| resto.is_some() || finais.contains(l));
            let vigentes = self.vigentes(&e.caminho, mantidas)?;
            let decididas = self.linhas_do_portao(&e.caminho)?;
            let (mut duvidosas, mut repetidas) = (Vec::new(), Vec::new());
            for linha in &novas {
                let texto = texto_da_linha(linha);
                if decididas.contains(&impressao(texto)) {
                    repetidas.push(*linha);
                    continue;
                }
                match avaliar(&Candidato { texto, confianca }, &vigentes) {
                    Veredito::Aceitar => {}
                    Veredito::Repetida { .. } => repetidas.push(*linha),
                    Veredito::Revisar { motivo, .. } => {
                        motivos.push(motivo);
                        duvidosas.push(*linha);
                    }
                }
            }
            // As linhas do texto, menos as de `fora`.
            let sem = |texto: &str, fora: &[&[&str]]| -> String {
                texto
                    .split_inclusive('\n')
                    .filter(|l| !fora.iter().any(|f| f.contains(&l.trim())))
                    .collect()
            };
            match resto {
                _ if duvidosas.is_empty() && repetidas.is_empty() => aplicar.push(e.clone()),
                Some(resto) => {
                    if duvidosas.len() + repetidas.len() < novas.len() {
                        let bom = sem(resto, &[&duvidosas, &repetidas]);
                        aplicar.push(Escrita::acrescentar(&e.caminho, bom));
                    }
                    if !duvidosas.is_empty() {
                        revisar.push(Escrita::acrescentar(
                            &e.caminho,
                            duvidosas.join("\n") + "\n",
                        ));
                    }
                }
                // Reescrita não se parte em duas: com dúvida, espera inteira. A linha já recusada
                // ou repetida sai dela.
                None => {
                    let texto = sem(final_, &[&repetidas]);
                    let destino = if duvidosas.is_empty() {
                        &mut aplicar
                    } else {
                        &mut revisar
                    };
                    if texto != atual {
                        destino.push(Escrita::texto(&e.caminho, texto));
                    }
                }
            }
        }
        motivos.sort();
        motivos.dedup();
        let com = |escritas: Vec<Escrita>, motivo: String| {
            (!escritas.is_empty()).then(|| Mudanca {
                motivo,
                escritas,
                ..m.clone()
            })
        };
        Ok(Triagem {
            revisar: com(revisar, format!("{} ({})", m.motivo, motivos.join("; "))),
            aplicar: com(aplicar, m.motivo.clone()),
        })
    }

    /// Linhas vigentes para comparar com `caminho`: as mantidas nele e as dos outros `.md` da
    /// mesma pasta. A pasta é a do tenant: a memória de um nunca aparece no motivo de outro.
    fn vigentes<'a>(
        &self,
        caminho: &str,
        mantidas: impl Iterator<Item = &'a str>,
    ) -> Resultado<Vec<Vigente>> {
        let vigente = |id: &str, linha: &str| Vigente {
            id: id.to_string(),
            texto: texto_da_linha(linha).to_string(),
        };
        let mut saida: Vec<Vigente> = mantidas.map(|l| vigente(caminho, l)).collect();
        let pasta = pasta_de(caminho);
        for outro in self.conhecimento.listar(pasta)? {
            if outro == caminho || !e_memoria(&outro) || pasta_de(&outro) != pasta {
                continue;
            }
            let texto = self.conhecimento.ler(&outro)?.unwrap_or_default();
            saida.extend(linhas_lista(&texto).into_iter().map(|l| vigente(&outro, l)));
        }
        Ok(saida)
    }

    /// Impressões das linhas que o portão já mandou para a pessoa neste caminho e que esperam
    /// resposta ou foram recusadas: não voltam a perguntar.
    fn linhas_do_portao(&self, caminho: &str) -> Resultado<BTreeSet<String>> {
        let atual = self.conhecimento.ler(caminho)?.unwrap_or_default();
        let atuais = linhas_lista(&atual);
        let mut saida = BTreeSet::new();
        for p in self.propostas()? {
            if !p.do_portao || p.estado == EstadoProposta::Aprovada {
                continue;
            }
            for e in p.mudanca.escritas.iter().filter(|e| e.caminho == caminho) {
                if let Conteudo::Texto { texto } | Conteudo::Acrescentar { texto } = &e.conteudo {
                    saida.extend(
                        linhas_lista(texto)
                            .into_iter()
                            .filter(|l| !atuais.contains(l))
                            .map(|l| impressao(texto_da_linha(l))),
                    );
                }
            }
        }
        Ok(saida)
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

    /// Há ideia recusada, por proposta rejeitada ou por veto dito na conversa?
    pub fn tem_recusadas(&self) -> bool {
        let rejeitada = |p: &Proposta| p.estado == EstadoProposta::Rejeitada && !p.do_portao;
        self.vetos().is_ok_and(|v| !v.is_empty())
            || self.propostas().is_ok_and(|v| v.iter().any(rejeitada))
    }

    /// Consulta os vetos para uma mudança automática. Devolve o motivo em português se
    /// a ideia já foi recusada: por uma proposta `Rejeitada` ou por um veto dito na conversa.
    /// Mesma forma ou mesmo texto dispensa o modelo; no resto, o `juiz` decide e, sem ele,
    /// decide a semelhança das palavras.
    async fn vetada_por(&self, m: &Mudanca, juiz: Option<&Revisor>) -> Resultado<Option<String>> {
        let alvo = assinatura(m);
        // Cada regra com prova tem o arquivo da sua causa: os textos se parecem todos, e recusar
        // uma não pode calar as outras.
        let regra = Origem::automatica(crate::regras_vigor::COMPONENTE);
        let mut recusadas = Vec::new();
        // Recusas de propostas.
        for p in self.propostas()? {
            // O portão recusa linha a linha: uma memória recusada não cala as outras do arquivo.
            if p.estado != EstadoProposta::Rejeitada || p.do_portao {
                continue;
            }
            let mesma_forma = p.mudanca.acao == m.acao && caminhos(&p.mudanca) == caminhos(m);
            if mesma_forma {
                return Ok(Some(motivo_veto(p.criada_em, &p.mudanca.motivo)));
            }
            if m.origem == regra && p.mudanca.origem == regra {
                continue;
            }
            recusadas.push(Recusada {
                quando: p.criada_em,
                parecida: parecida(&assinatura(&p.mudanca), &alvo),
                descricao: self.descrever(&p.mudanca),
                texto: p.mudanca.motivo,
            });
        }
        // Vetos ditos na conversa.
        for v in self.vetos()? {
            if mesmo_texto(&v.texto, &m.motivo) {
                return Ok(Some(motivo_veto(v.quando, &v.texto)));
            }
            recusadas.push(Recusada {
                quando: v.quando,
                parecida: parecida(&v.texto, &m.motivo),
                descricao: v.texto.clone(),
                texto: v.texto,
            });
        }
        // As mais novas primeiro: são as que o modelo lê, quando a lista passa do limite.
        recusadas.sort_by_key(|r| std::cmp::Reverse(r.quando));
        let descricoes: Vec<&str> = recusadas.iter().map(|r| r.descricao.as_str()).collect();
        let veredito = match juiz {
            Some(j) => vetos::perguntar_se_repete(j, self, &self.descrever(m), &descricoes).await,
            None => None,
        };
        let achada = match veredito {
            Some(Some(i)) => recusadas.get(i),
            // O modelo leu as primeiras e não achou: as palavras só valem para o que ele não leu.
            Some(None) => recusadas
                .iter()
                .skip(vetos::MAX_RECUSADAS)
                .find(|r| r.parecida),
            None => recusadas.iter().find(|r| r.parecida),
        };
        Ok(achada.map(|r| motivo_veto(r.quando, &r.texto)))
    }

    /// A ideia de uma mudança para um modelo ler: motivo, ação, arquivos e o que ela acrescenta.
    fn descrever(&self, m: &Mudanca) -> String {
        let mut novas: Vec<String> = Vec::new();
        for e in &m.escritas {
            let (Conteudo::Texto { texto } | Conteudo::Acrescentar { texto }) = &e.conteudo else {
                continue;
            };
            let atual = self
                .conhecimento
                .ler(&e.caminho)
                .ok()
                .flatten()
                .unwrap_or_default();
            let atuais: BTreeSet<&str> = atual.lines().map(str::trim).collect();
            novas.extend(
                texto
                    .lines()
                    .map(str::trim)
                    .filter(|l| !l.is_empty() && !atuais.contains(l))
                    .map(str::to_string),
            );
        }
        let mut t = format!(
            "{} [ação: {}; arquivos: {}]",
            m.motivo,
            m.acao.as_deref().unwrap_or("-"),
            caminhos(m).join(", ")
        );
        if !novas.is_empty() {
            t.push_str(" Texto novo: ");
            t.push_str(&novas.join(" / "));
        }
        t
    }
}

/// Uma ideia que a pessoa já recusou, pronta para comparar com uma mudança nova.
struct Recusada {
    quando: DateTime<Utc>,
    /// O que aparece no motivo da recusa.
    texto: String,
    /// O que o modelo lê.
    descricao: String,
    /// As palavras se parecem com as da mudança nova.
    parecida: bool,
}

/// O que o portão separou de uma mudança.
struct Triagem {
    aplicar: Option<Mudanca>,
    revisar: Option<Mudanca>,
}

/// Lista de memórias em texto (as regras, em `.json`, têm a sua própria prova).
fn e_memoria(caminho: &str) -> bool {
    caminho.starts_with("memoria/") && caminho.ends_with(".md")
}

fn pasta_de(caminho: &str) -> &str {
    caminho.rsplit_once('/').map_or("", |(pasta, _)| pasta)
}

/// As linhas de lista (`- ...`) de um texto.
fn linhas_lista(texto: &str) -> Vec<&str> {
    texto
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("- "))
        .collect()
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
