//! O painel do dia do advogado (F85.6): o que chegou do DJEN e do PJe já lido, o prazo sugerido e
//! o que a pessoa conferiu, por tenant, em `<casa>/painel-dia/<tenant>/`. As regras de ordem estão
//! em `zylos_juridico::painel_dia`. Só a pessoa confere um prazo: não há ferramenta de bot aqui.

use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{bail, Result};
use chrono::{DateTime, FixedOffset, Local, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use crate::consulta_djen::Api;
use crate::pje::{self, estado, Lido};
use crate::{calendario_tjes, certidao_djen, contratos, djen};
use zylos_juridico::aviso_cliente;
use zylos_juridico::calendario::Calendario;
use zylos_juridico::djen::Comunicacao;
use zylos_juridico::movimentacoes::{self, Movimentacao, Sugestao};
use zylos_juridico::painel_dia::{self, Conferido, Fonte, Item, Origem, Painel, ProcessoVisto};

use crate::certidao_djen::Certidao;

use guarda::Dados;

pub use aviso::{Pedido, Preparo};

mod aviso;
mod entrada;
pub(crate) mod guarda;
mod processos;
mod republicacao;

const TEMPO_DA_CONSULTA: Duration = Duration::from_secs(600);
/// Até onde a consulta volta, igual à do `zylos djen`.
const JANELA_MAXIMA: i64 = zylos_juridico::djen::JANELA_MAXIMA as i64;
/// Do teor, para a tela.
const TEOR_MAX: usize = 30_000;

#[cfg(test)]
mod testes;

#[derive(Clone)]
pub struct Dia {
    casa: PathBuf,
    tenant: String,
    pasta: PathBuf,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub oab: String,
    pub uf: String,
    pub sufixos: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Registro {
    pub id: String,
    pub origem: Origem,
    pub processo: String,
    pub tribunal: String,
    pub orgao: String,
    pub classe: String,
    pub titulo: String,
    pub nome: String,
    pub texto: Option<String>,
    pub link: Option<String>,
    pub data: NaiveDate,
    pub hash: Option<String>,
    pub id_djen: Option<u64>,
    pub cancelada: bool,
    pub chegou_em: DateTime<Utc>,
    pub visto: bool,
    pub conferido: Option<Conferido>,
    pub concluido_em: Option<DateTime<Utc>>,
    /// A OAB da consulta que trouxe a publicação, como "ES 12345".
    #[serde(default)]
    pub oab: Option<String>,
    /// Por quais consultas a publicação veio: "OAB ES 12345", "número do processo".
    #[serde(default)]
    pub vias: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProcessoGuardado {
    pub tribunal: String,
    pub ultima: NaiveDate,
    pub baixado: bool,
    pub ignorado: bool,
    #[serde(default)]
    pub djen_ultima_boa: Option<DateTime<Utc>>,
    #[serde(default)]
    pub djen_erro: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FontesGuardadas {
    /// A OAB da última consulta: a hora da consulta boa só vale para ela.
    pub djen_config: Option<Config>,
    /// Os finais da OAB procurados: com um final novo, o período é lido de novo.
    pub djen_finais: Vec<String>,
    pub djen_ultima_boa: Option<DateTime<Utc>>,
    pub djen_erro: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Acontecimento {
    pub quando: DateTime<Utc>,
    pub quem: String,
    pub acao: String,
    pub id: String,
    pub vencimento: Option<NaiveDate>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(tag = "acao", rename_all = "snake_case", deny_unknown_fields)]
pub enum Acao {
    Visto,
    Conferir { vencimento: NaiveDate },
    Desfazer,
    Concluir,
    Reabrir,
}

impl Registro {
    fn sugestao(&self, calendario: &Calendario) -> Sugestao {
        let movimentacao = Movimentacao {
            nome: &self.nome,
            teor: self.texto.as_deref(),
            tribunal: &self.tribunal,
            orgao: &self.orgao,
            classe: &self.classe,
        };
        movimentacoes::sugerir(&movimentacao, self.data, calendario)
    }

    /// O que a certidão precisa saber da publicação.
    fn comunicacao(&self) -> Comunicacao {
        Comunicacao {
            id: self.id_djen,
            hash: self.hash.clone(),
            ..Default::default()
        }
    }
}

impl Config {
    /// Sem espaços e com a UF em maiúsculas; erro se não é uma inscrição da OAB.
    pub fn conferida(&self) -> Result<Self> {
        let c = Self {
            oab: self.oab.trim().to_string(),
            uf: self.uf.trim().to_uppercase(),
            sufixos: self
                .sufixos
                .iter()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
        };
        if !(1..=8).contains(&c.oab.len()) || !c.oab.bytes().all(|b| b.is_ascii_digit()) {
            bail!("o número da OAB tem de 1 a 8 dígitos, sem letras");
        }
        if c.uf.len() != 2 || !c.uf.bytes().all(|b| b.is_ascii_uppercase()) {
            bail!("a UF da OAB são duas letras, como ES");
        }
        Ok(c)
    }
}

impl Config {
    /// "ES 12345", para dizer de qual inscrição veio cada publicação.
    fn rotulo(&self) -> String {
        format!("{} {}", self.uf, self.oab)
    }
}

impl FontesGuardadas {
    /// O que se sabe do DJEN para esta OAB; se a última consulta foi de outra ou com menos
    /// finais, nada.
    fn da_oab(self, c: &Config) -> Self {
        let finais = djen::finais(&c.sufixos);
        if self.djen_config.as_ref() == Some(c) && self.djen_finais == finais {
            return self;
        }
        Self {
            djen_config: Some(c.clone()),
            djen_finais: finais,
            ..Self::default()
        }
    }
}

impl Dia {
    pub fn novo(casa: &Path, tenant: &str) -> Self {
        let pasta = estado::pasta_do_tenant(casa, "painel-dia", tenant);
        Self {
            casa: casa.to_path_buf(),
            tenant: tenant.to_string(),
            pasta,
        }
    }

    pub fn config(&self) -> Result<Option<Config>> {
        estado::ler_json(&self.pasta.join("config.json"))
    }

    pub fn gravar_config(&self, c: &Config) -> Result<Config> {
        let c = c.conferida()?;
        estado::gravar_json(&self.pasta.join("config.json"), &c)?;
        Ok(c)
    }

    pub fn atualizando(&self) -> bool {
        let caminho = self.pasta.join("atualizacao.lock");
        caminho.exists() && guarda::abrir_trava(&caminho).is_ok_and(|t| t.try_lock().is_err())
    }

    /// Consulta o DJEN e relê o que há do PJe no disco. `false`: outra atualização está em
    /// andamento. Falha de uma fonte fica guardada nela e aparece no painel.
    pub async fn atualizar(&self, api: &Api, config: Option<Config>) -> Result<bool> {
        estado::criar_pasta(&self.pasta)?;
        let trava = guarda::abrir_trava(&self.pasta.join("atualizacao.lock"))?;
        if trava.try_lock().is_err() {
            return Ok(false);
        }
        let hoje = Local::now().date_naive();
        let mut do_tjes = false;
        if let Some(config) = config {
            do_tjes = self.atualizar_djen(api, &config).await?;
        }
        // O erro de leitura não se perde: `painel` lê de novo e o mostra na fonte.
        if let Ok(lidos) = pje::lidos(&self.casa, &self.tenant) {
            let calendario = self.calendario();
            guarda::mudar(&self.pasta, |dados| {
                entrada::incorporar_pje(dados, &lidos, Utc::now(), hoje, &calendario);
                Ok(())
            })?;
        }
        // Por último: a OAB e o PJe trazem processos novos para acompanhar.
        do_tjes |= self.atualizar_processos(api).await?;
        if do_tjes {
            calendario_tjes::renovar(&self.pasta, hoje).await;
            calendario_tjes::renovar_municipais(&self.pasta).await?;
        }
        Ok(true)
    }

    async fn atualizar_djen(&self, api: &Api, c: &Config) -> Result<bool> {
        let hoje = Local::now().date_naive();
        let ultima_boa = guarda::ler(&self.pasta)?.fontes.da_oab(c).djen_ultima_boa;
        let inicio = janela(hoje, ultima_boa);
        let consulta = djen::consultar(api, &c.sufixos, &c.oab, &c.uf, inicio, hoje);
        let comunicacoes = match tokio::time::timeout(TEMPO_DA_CONSULTA, consulta).await {
            Ok(Ok(v)) => v.itens,
            Ok(Err(e)) => return self.djen_falhou(c, format!("{e:#}")),
            Err(_) => return self.djen_falhou(c, "tempo esgotado".into()),
        };
        let calendario = self.calendario();
        guarda::mudar(&self.pasta, |dados| {
            let agora = Utc::now();
            entrada::incorporar_djen(
                dados,
                &comunicacoes,
                Some(&c.rotulo()),
                agora,
                hoje,
                &calendario,
            );
            dados.fontes = FontesGuardadas {
                djen_config: Some(c.clone()),
                djen_finais: djen::finais(&c.sufixos),
                djen_ultima_boa: Some(agora),
                djen_erro: None,
            };
            Ok(())
        })?;
        Ok(tem_do_tjes(&comunicacoes))
    }

    fn djen_falhou(&self, c: &Config, erro: String) -> Result<bool> {
        guarda::mudar(&self.pasta, |dados| {
            dados.fontes = std::mem::take(&mut dados.fontes).da_oab(c);
            dados.fontes.djen_erro = Some(erro);
            Ok(())
        })?;
        Ok(false)
    }

    fn calendario(&self) -> Calendario {
        Calendario::default().com_tjes(calendario_tjes::salvo(&self.pasta))
    }

    /// Os processos que já apareceram no Diário ou no PJe.
    pub fn processos(&self) -> Result<Vec<ProcessoVisto>> {
        guarda::ler(&self.pasta).map(vistos)
    }

    /// O processo, a data e o texto de cada publicação guardada.
    pub(crate) fn textos(&self) -> Result<Vec<(String, NaiveDate, String)>> {
        let registros = guarda::ler(&self.pasta)?.registros;
        Ok(registros
            .into_iter()
            .filter_map(|r| {
                let texto = pje::html::texto(&r.texto?);
                Some((r.processo, r.data, texto))
            })
            .collect())
    }

    /// `config`: a OAB em uso, ou `None` se não há nenhuma.
    pub fn painel(&self, agora: DateTime<FixedOffset>, config: Option<&Config>) -> Result<Painel> {
        let mut dados = guarda::ler(&self.pasta)?;
        if let Some(c) = config {
            dados.fontes = dados.fontes.da_oab(c);
        }
        let calendario = self.calendario();
        let lista_municipais = calendario_tjes::municipais(&self.pasta);
        let avisos = aviso::ler(&self.pasta)?;
        let mut itens: Vec<Item> = dados
            .registros
            .iter()
            .map(|r| {
                self.item(
                    r,
                    &calendario,
                    &lista_municipais,
                    &avisos,
                    agora.date_naive(),
                )
            })
            .collect();
        republicacao::ligar(&dados.registros, &mut itens);
        let mut fontes = vec![Fonte {
            nome: "DJEN".to_string(),
            configurada: config.is_some(),
            ultima_boa: dados.fontes.djen_ultima_boa,
            erro: dados.fontes.djen_erro.clone(),
        }];
        let mut nao_consultados: Vec<painel_dia::NaoConsultado> = Vec::new();
        if let Some((fonte, nao)) = processos::fonte(&dados.processos) {
            fontes.push(fonte);
            nao_consultados = nao;
        }
        fontes.extend(fonte_pje(pje::lidos(&self.casa, &self.tenant), &dados));
        let contratos = match contratos::avisos(&self.casa, &self.tenant, agora.date_naive()) {
            Ok(v) => v,
            // Arquivo de contratos estragado não pode esconder os prazos.
            Err(e) => {
                fontes.push(Fonte {
                    nome: "Contratos".to_string(),
                    configurada: true,
                    ultima_boa: None,
                    erro: Some(format!("{e:#}")),
                });
                Vec::new()
            }
        };
        let processos = vistos(dados);
        let proximo_util = calendario.proximo_util(agora.date_naive());
        let mut painel = painel_dia::montar(agora, proximo_util, itens, processos, fontes);
        painel.nao_consultados = nao_consultados;
        painel.nada_a_fazer &= contratos.is_empty();
        painel.contratos = contratos;
        Ok(painel)
    }

    fn item(
        &self,
        r: &Registro,
        calendario: &Calendario,
        lista_municipais: &calendario_tjes::ListaMunicipal,
        avisos: &aviso::Avisos,
        hoje: NaiveDate,
    ) -> Item {
        let mut sugestao = r.sugestao(calendario);
        if r.tribunal.eq_ignore_ascii_case("TJES") && !sugestao.contas.is_empty() {
            let fim = sugestao
                .contas
                .iter()
                .map(|c| c.vencimento)
                .max()
                .unwrap_or(r.data);
            let cal = calendario.do_tribunal(&r.tribunal, &r.orgao);
            sugestao.avisos.extend(calendario_tjes::avisos_municipais(
                lista_municipais,
                &r.orgao,
                r.data,
                fim,
                &cal,
            ));
        }
        if r.cancelada {
            sugestao.contas.clear();
            sugestao.audiencias.clear();
            sugestao.avisos.clear();
            sugestao.sem_sugestao = Some("o tribunal cancelou esta publicação".to_string());
        }
        let tem_certidao = matches!(
            certidao_djen::guardada(&self.certidoes(), &r.comunicacao()),
            Ok(Some(_))
        );
        Item {
            id: r.id.clone(),
            origem: r.origem,
            processo: r.processo.clone(),
            tribunal: r.tribunal.clone(),
            orgao: r.orgao.clone(),
            titulo: r.titulo.clone(),
            link: r.link.clone(),
            data: r.data,
            chegou_em: r.chegou_em,
            visto: r.visto,
            cancelada: r.cancelada,
            pode_aviso: !r.cancelada
                && aviso_cliente::pode_avisar(sugestao.tipo)
                && (hoje - r.data).num_days() <= aviso_cliente::RECENTE_DIAS,
            sugestao,
            conferido: r.conferido.clone(),
            concluido_em: r.concluido_em,
            tem_certidao,
            pode_certidao: r.hash.is_some(),
            oab: r.oab.clone(),
            republicacoes: Vec::new(),
            vias: if r.vias.is_empty() {
                r.oab
                    .as_ref()
                    .map(|oab| vec![format!("OAB {oab}")])
                    .unwrap_or_default()
            } else {
                r.vias.clone()
            },
            teor: r
                .texto
                .as_deref()
                .map(|t| pje::html::texto(t).chars().take(TEOR_MAX).collect()),
            aviso: aviso::do_item(avisos, r).cloned(),
        }
    }

    fn certidoes(&self) -> PathBuf {
        self.pasta.join("certidoes")
    }

    fn registro(&self, id: &str) -> Result<Option<Registro>> {
        let dados = guarda::ler(&self.pasta)?;
        Ok(dados.registros.into_iter().find(|r| r.id == id))
    }

    /// `false`: não há item com esse id.
    pub fn agir(&self, id: &str, acao: Acao, quem: &str) -> Result<bool> {
        let agora = Utc::now();
        let vencimento = match &acao {
            Acao::Conferir { vencimento } => Some(*vencimento),
            _ => None,
        };
        let nome_acao = match &acao {
            Acao::Visto => "visto",
            Acao::Conferir { .. } => "conferir",
            Acao::Desfazer => "desfazer",
            Acao::Concluir => "concluir",
            Acao::Reabrir => "reabrir",
        };
        guarda::mudar(&self.pasta, |dados| {
            let Some(registro) = dados.registros.iter_mut().find(|r| r.id == id) else {
                return Ok(false);
            };
            match &acao {
                Acao::Visto => registro.visto = true,
                Acao::Conferir { vencimento } => {
                    registro.conferido = Some(Conferido {
                        vencimento: *vencimento,
                        por: quem.to_string(),
                        em: agora,
                    });
                    registro.visto = true;
                }
                Acao::Desfazer => registro.conferido = None,
                Acao::Concluir => {
                    registro.concluido_em = Some(agora);
                    registro.visto = true;
                }
                Acao::Reabrir => registro.concluido_em = None,
            }
            guarda::anotar(
                &self.pasta,
                &Acontecimento {
                    quando: agora,
                    quem: quem.to_string(),
                    acao: nome_acao.to_string(),
                    id: id.to_string(),
                    vencimento,
                },
            )?;
            Ok(true)
        })
    }

    pub fn ignorar(&self, processo: &str, ignorar: bool, quem: &str) -> Result<bool> {
        let agora = Utc::now();
        guarda::mudar(&self.pasta, |dados| {
            let Some(p) = dados.processos.get_mut(processo) else {
                return Ok(false);
            };
            p.ignorado = ignorar;
            guarda::anotar(
                &self.pasta,
                &Acontecimento {
                    quando: agora,
                    quem: quem.to_string(),
                    acao: if ignorar { "ignorar" } else { "designorar" }.to_string(),
                    id: processo.to_string(),
                    vencimento: None,
                },
            )?;
            Ok(true)
        })
    }

    /// `None`: não há item com esse id.
    pub async fn guardar_certidao(&self, api: &Api, id: &str) -> Result<Option<Certidao>> {
        let Some(r) = self.registro(id)? else {
            return Ok(None);
        };
        let guardada = certidao_djen::guardar(api, &self.certidoes(), &r.comunicacao()).await?;
        Ok(Some(guardada.certidao))
    }

    /// O PDF guardado, já conferido com o SHA-256.
    pub fn certidao(&self, id: &str) -> Result<Option<PathBuf>> {
        let Some(r) = self.registro(id)? else {
            return Ok(None);
        };
        let guardada = certidao_djen::guardada(&self.certidoes(), &r.comunicacao())?;
        Ok(guardada.map(|g| g.caminho))
    }
}

fn vistos(dados: Dados) -> Vec<ProcessoVisto> {
    dados
        .processos
        .into_iter()
        .map(|(processo, p)| ProcessoVisto {
            processo,
            tribunal: p.tribunal,
            ultima: p.ultima,
            baixado: p.baixado,
            ignorado: p.ignorado,
        })
        .collect()
}

/// De quando consultar: desde a última consulta boa, com um dia de folga.
fn janela(hoje: NaiveDate, ultima_boa: Option<DateTime<Utc>>) -> NaiveDate {
    let dias = ultima_boa.map_or(JANELA_MAXIMA, |d| {
        let desde = hoje - d.with_timezone(&Local).date_naive();
        (desde.num_days() + 1).clamp(2, JANELA_MAXIMA)
    });
    hoje - chrono::Duration::days(dias)
}

fn tem_do_tjes(comunicacoes: &[Comunicacao]) -> bool {
    let sigla = |c: &Comunicacao| c.sigla_tribunal.as_deref().map(|s| s.trim().to_uppercase());
    comunicacoes
        .iter()
        .any(|c| sigla(c).as_deref() == Some("TJES"))
}

/// O PJe só é fonte quando já se leu algum processo. Vale a leitura mais antiga entre os que
/// ainda são acompanhados.
fn fonte_pje(lidos: Result<Vec<Lido>>, dados: &Dados) -> Option<Fonte> {
    let fonte = |ultima_boa, erro| Fonte {
        nome: "PJe".to_string(),
        configurada: true,
        ultima_boa,
        erro,
    };
    let lidos = match lidos {
        Ok(v) => v,
        Err(e) => return Some(fonte(None, Some(format!("{e:#}")))),
    };
    let acompanhado = |l: &&Lido| {
        dados
            .processos
            .get(&entrada::formatado(&l.processo.numero))
            .is_none_or(|p| !p.ignorado && !p.baixado)
    };
    let mais_antiga = lidos.iter().filter(acompanhado).map(|l| l.lido_em).min()?;
    Some(fonte(Some(mais_antiga), None))
}
