//! Consulta do DJEN pelo número de cada processo acompanhado e a fonte do painel.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use anyhow::Result;
use chrono::{DateTime, Local, NaiveDate, Utc};
use zylos_juridico::cnj;
use zylos_juridico::djen::Comunicacao;
use zylos_juridico::painel_dia::{Fonte, NaoConsultado};

use crate::consulta_djen::{Api, Limite};
use crate::djen;

use super::{entrada, guarda, Dia, ProcessoGuardado};

/// As consultas saem espaçadas e não podem prender a atualização para sempre.
const TEMPO_DOS_PROCESSOS: Duration = Duration::from_secs(30 * 60);

fn consultavel(numero: &str, p: &ProcessoGuardado) -> bool {
    !p.ignorado && !p.baixado && cnj::ler(numero).is_some()
}

impl Dia {
    /// Consulta o DJEN pelo número de cada processo acompanhado, do que está há mais tempo sem
    /// consulta para o mais recente. Devolve se veio alguma comunicação do TJES. Processo que não
    /// foi consultado fica sempre com o motivo.
    pub(super) async fn atualizar_processos(&self, api: &Api) -> Result<bool> {
        let hoje = Local::now().date_naive();
        let mut pendentes: Vec<(String, Option<DateTime<Utc>>)> = guarda::ler(&self.pasta)?
            .processos
            .into_iter()
            .filter(|(numero, p)| consultavel(numero, p))
            .map(|(numero, p)| (numero, p.djen_ultima_boa))
            .collect();
        pendentes.sort_by_key(|(_, ultima)| *ultima);
        let comeco = Instant::now();
        let mut do_tjes = false;
        for (i, (numero, ultima_boa)) in pendentes.iter().enumerate() {
            if i > 0 {
                api.pausar().await;
            }
            let restante = TEMPO_DOS_PROCESSOS.saturating_sub(comeco.elapsed());
            let inicio = super::janela(hoje, *ultima_boa);
            let consulta = djen::consultar_processo(api, numero, inicio, hoje);
            let (motivo, parar) = match tokio::time::timeout(restante, consulta).await {
                Ok(Ok(comunicacoes)) => {
                    do_tjes |= super::tem_do_tjes(&comunicacoes);
                    self.guardar_consulta(numero, &comunicacoes, hoje)?;
                    continue;
                }
                Ok(Err(e)) => (format!("{e:#}"), e.downcast_ref::<Limite>().is_some()),
                Err(_) => ("tempo esgotado".to_string(), true),
            };
            let sem_consulta = if parar {
                &pendentes[i..]
            } else {
                &pendentes[i..=i]
            };
            guarda::mudar(&self.pasta, |dados| {
                for (numero, _) in sem_consulta {
                    if let Some(p) = dados.processos.get_mut(numero) {
                        p.djen_erro = Some(motivo.clone());
                    }
                }
                Ok(())
            })?;
            if parar {
                break;
            }
        }
        Ok(do_tjes)
    }

    fn guardar_consulta(
        &self,
        numero: &str,
        comunicacoes: &[Comunicacao],
        hoje: NaiveDate,
    ) -> Result<()> {
        let calendario = self.calendario();
        guarda::mudar(&self.pasta, |dados| {
            let agora = Utc::now();
            entrada::incorporar_djen(dados, comunicacoes, None, agora, hoje, &calendario);
            if let Some(p) = dados.processos.get_mut(numero) {
                p.djen_ultima_boa = Some(agora);
                p.djen_erro = None;
            }
            Ok(())
        })
    }
}

/// A fonte "DJEN por processo" e os processos que ela não consultou; `None` sem nenhum processo.
pub(super) fn fonte(
    processos: &BTreeMap<String, ProcessoGuardado>,
) -> Option<(Fonte, Vec<NaoConsultado>)> {
    let acompanhados: Vec<_> = processos
        .iter()
        .filter(|(numero, p)| consultavel(numero, p))
        .collect();
    // `None`, o nunca consultado, vem antes de qualquer hora.
    let ultima_boa = acompanhados.iter().map(|(_, p)| p.djen_ultima_boa).min()?;
    let com_erro = acompanhados
        .iter()
        .filter(|(_, p)| p.djen_erro.is_some())
        .count();
    let total = acompanhados.len();
    let fonte = Fonte {
        nome: "DJEN por processo".to_string(),
        configurada: true,
        ultima_boa,
        erro: (com_erro > 0).then(|| format!("{com_erro} de {total} processos")),
    };
    let nao_consultados = acompanhados
        .into_iter()
        .filter(|(_, p)| p.djen_erro.is_some() || p.djen_ultima_boa.is_none())
        .map(|(numero, p)| NaoConsultado {
            processo: numero.clone(),
            motivo: p
                .djen_erro
                .clone()
                .unwrap_or_else(|| "ainda não consultado".to_string()),
            ultima_boa: p.djen_ultima_boa,
        })
        .collect();
    Some((fonte, nao_consultados))
}
